//! Motor de audio multicapa real con `cpal` (Apache-2.0), WAV PCM (`hound`) y
//! voces de diálogo Ogg Opus (`ogg` + `opus-decoder` en Rust puro).
//!
//! Mejoras de calidad, latencia y caché:
//! - Decodificación Opus nativa a **48 kHz** (coincide 1:1 con los `.ogg` y con AAudio en Android).
//! - Almacenamiento interno en **`i16` mono** (la mitad de RAM que `f32` y 1:1 con la caché en disco).
//! - **Sin distorsión `.tanh()`**: limitador transparente (`soft_limit`) 100% lineal hasta `0.88`,
//!   auto-ducking suave cuando hablan las voces y ganancia equilibrada (`0.80`).
//! - **Interpolación cúbica Hermite (4 puntos)** cuando hay cambio de tono/frecuencia y lectura
//!   directa 1:1 cuando coincide con la frecuencia de salida.
//! - **Controles lock-free** (`AtomicBool`/`AtomicU32`) para evitar bloqueos en el callback real-time.
//! - **Carga instantánea con caché PCM en `cacheDir` + decodificación diferida en segundo plano**:
//!   no congela la pantalla de carga esperando a los 44 `.ogg`.

use crate::assets::cache;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const INV_I16: f32 = 1.0 / 32768.0;
const OPUS_TARGET_SR: u32 = 48_000;

/// Convierte `f32` en `[-1.0, 1.0]` a muestra `i16` con saturación segura.
#[inline]
fn to_i16_clamped(sample: f32) -> i16 {
    if !sample.is_finite() {
        return 0;
    }
    let scaled = (sample.clamp(-1.0, 1.0) * 32767.0).round();
    scaled as i16
}

/// Limitador suave transparente: 100% lineal en `[-0.88, 0.88]` (cero distorsión armónica en voz),
/// y curva asintótica hacia `0.98` únicamente para evitar clipping digital en picos extremos.
#[inline]
pub(crate) fn soft_limit(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    let a = x.abs();
    if a <= 0.88 {
        x
    } else {
        let excess = a - 0.88;
        let limited = 0.88 + 0.10 * (excess / (excess + 0.10));
        limited.copysign(x)
    }
}

/// Lee una muestra normalizada en `[-1.0, 1.0]` usando interpolación cúbica Catmull-Rom / Hermite
/// de 4 puntos para evitar aliasing metálico al cambiar frecuencia o velocidad.
#[inline]
pub(crate) fn hermite_sample(samples: &[i16], cursor: f32, looping: bool) -> f32 {
    let len = samples.len();
    if len == 0 {
        return 0.0;
    }
    let i1 = (cursor as usize).min(len - 1);
    let frac = (cursor - i1 as f32).clamp(0.0, 1.0);
    let fetch = |idx: isize| -> f32 {
        let resolved = if looping {
            idx.rem_euclid(len as isize) as usize
        } else {
            idx.clamp(0, (len - 1) as isize) as usize
        };
        samples[resolved] as f32 * INV_I16
    };
    let i = i1 as isize;
    let p0 = fetch(i - 1);
    let p1 = fetch(i);
    let p2 = fetch(i + 1);
    let p3 = fetch(i + 2);
    let c0 = p1;
    let c1 = 0.5 * (p2 - p0);
    let c2 = p0 - 2.5 * p1 + 2.0 * p2 - 0.5 * p3;
    let c3 = 0.5 * (p3 - p0) + 1.5 * (p1 - p2);
    ((c3 * frac + c2) * frac + c1) * frac + c0
}

/// Tipo de superficie física para elegir el timbre y volumen real del paso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FootstepSurface {
    Wood,
    Tile,
    Rug,
    Stairs,
    Concrete,
    Grass,
}

/// Dos tomas para caminar y dos para correr por cada superficie.
#[derive(Clone, Default)]
pub struct SurfaceSteps {
    pub walk: [Option<AudioClip>; 2],
    pub run: [Option<AudioClip>; 2],
}

#[derive(Clone)]
pub struct AudioClip {
    /// Muestras PCM mono en `i16` (mitad de RAM que `f32`, mismo formato que la caché en disco).
    pub samples: Arc<Vec<i16>>,
    pub sample_rate: f32,
}

impl AudioClip {
    /// Construye un clip desde muestras PCM `i16` ya decodificadas (por ejemplo desde `cacheDir`).
    pub fn from_pcm_i16(samples: Vec<i16>, sample_rate: u32) -> Self {
        Self {
            samples: Arc::new(samples),
            sample_rate: sample_rate.max(1) as f32,
        }
    }

    /// Decodifica bytes WAV PCM (mono o estéreo, 8/16/24/32 bits o float) a mono `i16`.
    pub fn from_wav_bytes(bytes: &[u8]) -> Result<Self, String> {
        let reader = hound::WavReader::new(Cursor::new(bytes))
            .map_err(|e| format!("Error leyendo WAV: {e}"))?;
        let spec = reader.spec();
        let channels = spec.channels.max(1) as usize;
        let sample_rate = spec.sample_rate.max(1) as f32;

        let raw: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => reader
                .into_samples::<f32>()
                .filter_map(|s| s.ok())
                .collect(),
            hound::SampleFormat::Int => {
                let max_val = match spec.bits_per_sample {
                    8 => 128.0_f32,
                    16 => 32768.0_f32,
                    24 => 8_388_608.0_f32,
                    _ => 2_147_483_648.0_f32,
                };
                reader
                    .into_samples::<i32>()
                    .filter_map(|s| s.ok())
                    .map(|v| (v as f32) / max_val)
                    .collect()
            }
        };

        let mut mono = Vec::with_capacity(raw.len() / channels + 1);
        for chunk in raw.chunks(channels) {
            let sum: f32 = chunk.iter().sum();
            mono.push(to_i16_clamped(sum / (chunk.len().max(1) as f32)));
        }

        Ok(Self {
            samples: Arc::new(mono),
            sample_rate,
        })
    }

    /// Decodifica bytes Ogg Opus (`.ogg`, RFC 7845 / RFC 6716) a mono `i16` a **48 kHz**
    /// usando `ogg` (BSD-3-Clause) y `opus-decoder` (MIT/Apache-2.0) en Rust puro.
    /// Respeta `pre_skip` de `OpusHead` y la duración exacta de `granule` al final del stream.
    pub fn from_ogg_opus_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut reader = ogg::reading::PacketReader::new(Cursor::new(bytes));

        let head_pkt = reader
            .read_packet()
            .map_err(|e| format!("Error leyendo cabecera Ogg: {e}"))?
            .ok_or_else(|| "Archivo Ogg vacío (sin OpusHead)".to_string())?;
        let head = &head_pkt.data;
        if head.len() < 19 || &head[0..8] != b"OpusHead" {
            return Err("Cabecera OpusHead inválida en archivo .ogg".to_string());
        }
        let channels = head[9] as usize;
        if channels != 1 && channels != 2 {
            return Err(format!("Canales Opus no soportados: {channels}"));
        }
        let pre_skip_48k = u16::from_le_bytes([head[10], head[11]]) as usize;

        // 48 kHz coincide de forma nativa con los `.ogg` y con AAudio en Android (sin upsampling).
        let mut decoder = opus_decoder::OpusDecoder::new(OPUS_TARGET_SR, channels)
            .map_err(|e| format!("Error creando OpusDecoder: {e}"))?;

        // Máximo de un paquete Opus: 120 ms = 5760 muestras por canal a 48 kHz.
        let mut scratch = vec![0.0_f32; 5760 * channels];
        let mut mono = Vec::with_capacity(OPUS_TARGET_SR as usize * 3);
        let mut last_granule_48k: u64 = 0;

        while let Some(pkt) = reader
            .read_packet()
            .map_err(|e| format!("Error leyendo paquete Ogg Opus: {e}"))?
        {
            if pkt.data.starts_with(b"OpusTags") || pkt.data.starts_with(b"OpusHead") {
                continue;
            }
            if pkt.data.is_empty() {
                continue;
            }
            let decoded_per_ch = decoder
                .decode_float(&pkt.data, &mut scratch, false)
                .map_err(|e| format!("Error decodificando paquete Opus: {e}"))?;
            if channels == 1 {
                mono.extend(scratch[..decoded_per_ch].iter().map(|&s| to_i16_clamped(s)));
            } else {
                for frame in scratch[..decoded_per_ch * 2].chunks_exact(2) {
                    mono.push(to_i16_clamped((frame[0] + frame[1]) * 0.5));
                }
            }
            let g = pkt.absgp_page();
            if g != 0 && g != u64::MAX {
                last_granule_48k = g;
            }
        }

        // Recorta el retardo inicial (pre_skip) y el relleno final (granule) exactos a 48 kHz.
        if pre_skip_48k > 0 && pre_skip_48k < mono.len() {
            mono.drain(0..pre_skip_48k);
        }
        if last_granule_48k > pre_skip_48k as u64 {
            let valid_samples = (last_granule_48k - pre_skip_48k as u64) as usize;
            if valid_samples > 0 && valid_samples < mono.len() {
                mono.truncate(valid_samples);
            }
        }

        Ok(Self {
            samples: Arc::new(mono),
            sample_rate: OPUS_TARGET_SR as f32,
        })
    }
}

#[derive(Default)]
pub struct AudioBank {
    pub door_knock: Option<AudioClip>,
    pub scream: Option<AudioClip>,
    pub door_creak: Option<AudioClip>,
    pub light_switch: Option<AudioClip>,
    pub footstep: Option<AudioClip>,
    pub ambient_horror: Option<AudioClip>,
    pub chapala_radio: Option<AudioClip>,
    pub phone_ring: Option<AudioClip>,
    pub power_out: Option<AudioClip>,
    pub steps_wood: SurfaceSteps,
    pub steps_tile: SurfaceSteps,
    pub steps_rug: SurfaceSteps,
    pub steps_stairs: SurfaceSteps,
    pub steps_concrete: SurfaceSteps,
    pub steps_grass: SurfaceSteps,
    /// Voces ya decodificadas (p. ej. `dlg_wake_up` para arranque inmediato).
    pub dialogue_voices: HashMap<String, AudioClip>,
    /// Bytes `.ogg` crudos (657.6 KB total) para decodificación diferida + caché PCM en segundo plano.
    pub dialogue_opus: HashMap<String, Vec<u8>>,
    /// Directorio real `cacheDir` de Android donde persistir `audio_pcm/*.pcm`.
    pub cache_dir: Option<PathBuf>,
}

impl AudioBank {
    pub fn pick_footstep(
        &self,
        surface: FootstepSurface,
        running: bool,
        variant: usize,
    ) -> Option<&AudioClip> {
        let group = match surface {
            FootstepSurface::Wood => &self.steps_wood,
            FootstepSurface::Tile => &self.steps_tile,
            FootstepSurface::Rug => &self.steps_rug,
            FootstepSurface::Stairs => &self.steps_stairs,
            FootstepSurface::Concrete => &self.steps_concrete,
            FootstepSurface::Grass => &self.steps_grass,
        };
        let list = if running { &group.run } else { &group.walk };
        list[variant % 2]
            .as_ref()
            .or_else(|| list[(variant + 1) % 2].as_ref())
            .or_else(|| group.walk[0].as_ref())
            .or_else(|| self.footstep.as_ref())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VoiceTag {
    OneShot,
    Ambient,
    Radio,
    Dialogue,
}

struct ActiveVoice {
    clip: AudioClip,
    cursor: f32,
    gain: f32,
    playback_rate: f32,
    looping: bool,
    tag: VoiceTag,
}

pub struct AudioEngine {
    voices: Arc<Mutex<Vec<ActiveVoice>>>,
    muted: Arc<AtomicBool>,
    master_volume: Arc<AtomicU32>,
    radio_gain: Arc<AtomicU32>,
    radio_spawned: Arc<AtomicBool>,
    step_counter: AtomicU32,
    dialogue_request_seq: Arc<AtomicU64>,
    decoded_voices: Arc<Mutex<HashMap<String, AudioClip>>>,
    dialogue_raw: HashMap<String, Vec<u8>>,
    cache_dir: Option<PathBuf>,
    prewarm_started: bool,
    bank: AudioBank,
    _keep_alive: Option<cpal::Stream>,
}

impl AudioEngine {
    pub fn try_new() -> Option<Self> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let config = device.default_output_config().ok()?;
        let out_sr = config.sample_rate().max(1) as f32;
        let channels = config.channels().max(1) as usize;

        let voices: Arc<Mutex<Vec<ActiveVoice>>> = Arc::new(Mutex::new(Vec::with_capacity(14)));
        let muted = Arc::new(AtomicBool::new(false));
        let master_volume = Arc::new(AtomicU32::new(0.85_f32.to_bits()));
        let radio_gain = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let radio_spawned = Arc::new(AtomicBool::new(false));
        let v_clone = Arc::clone(&voices);
        let m_clone = Arc::clone(&muted);
        let vol_clone = Arc::clone(&master_volume);
        let rg_clone = Arc::clone(&radio_gain);

        let stream = device
            .build_output_stream(
                config.into(),
                move |data: &mut [f32], _| {
                    let is_muted = m_clone.load(Ordering::Relaxed);
                    let gain_master = f32::from_bits(vol_clone.load(Ordering::Relaxed));
                    let current_radio_gain = f32::from_bits(rg_clone.load(Ordering::Relaxed));

                    if is_muted || gain_master <= 0.001 {
                        data.fill(0.0);
                        return;
                    }

                    let mut list = v_clone.lock().unwrap_or_else(|e| e.into_inner());
                    let dialogue_active = list.iter().any(|v| v.tag == VoiceTag::Dialogue);

                    for frame in data.chunks_mut(channels) {
                        let mut mix = 0.0_f32;
                        let mut idx = 0;
                        while idx < list.len() {
                            let v = &mut list[idx];
                            let len = v.clip.samples.len();
                            if len == 0 {
                                list.swap_remove(idx);
                                continue;
                            }
                            let i0 = v.cursor as usize;
                            if i0 >= len {
                                if v.looping {
                                    v.cursor -= len as f32;
                                    idx += 1;
                                    continue;
                                } else {
                                    list.swap_remove(idx);
                                    continue;
                                }
                            }

                            let eff_gain = match v.tag {
                                VoiceTag::Radio => {
                                    if dialogue_active {
                                        current_radio_gain * 0.55
                                    } else {
                                        current_radio_gain
                                    }
                                }
                                VoiceTag::Ambient => {
                                    if dialogue_active {
                                        v.gain * 0.55
                                    } else {
                                        v.gain
                                    }
                                }
                                VoiceTag::OneShot => {
                                    if dialogue_active {
                                        v.gain * 0.85
                                    } else {
                                        v.gain
                                    }
                                }
                                VoiceTag::Dialogue => v.gain,
                            };

                            let step = (v.clip.sample_rate / out_sr) * v.playback_rate;
                            if eff_gain > 0.0005 {
                                let s = if (step - 1.0).abs() < 1e-4 {
                                    // Ruta exacta 1:1 sin resampleo (48 kHz nativo en Android).
                                    v.clip.samples[i0] as f32 * INV_I16
                                } else {
                                    hermite_sample(&v.clip.samples, v.cursor, v.looping)
                                };
                                mix += s * eff_gain;
                            }
                            v.cursor += step;
                            idx += 1;
                        }
                        let out_sample = soft_limit(mix * gain_master);
                        for out in frame.iter_mut() {
                            *out = out_sample;
                        }
                    }
                },
                |err| log::warn!("Error stream audio cpal: {err}"),
                None,
            )
            .ok()?;

        stream.play().ok()?;
        Some(Self {
            voices,
            muted,
            master_volume,
            radio_gain,
            radio_spawned,
            step_counter: AtomicU32::new(0),
            dialogue_request_seq: Arc::new(AtomicU64::new(0)),
            decoded_voices: Arc::new(Mutex::new(HashMap::new())),
            dialogue_raw: HashMap::new(),
            cache_dir: None,
            prewarm_started: false,
            bank: AudioBank::default(),
            _keep_alive: Some(stream),
        })
    }

    pub fn set_bank(&mut self, mut bank: AudioBank) {
        self.cache_dir = bank.cache_dir.take();
        self.dialogue_raw = std::mem::take(&bank.dialogue_opus);
        let ready = std::mem::take(&mut bank.dialogue_voices);
        if let Ok(mut map) = self.decoded_voices.lock() {
            map.extend(ready);
        }
        self.bank = bank;
        self.ensure_ambient_running();
        self.start_background_voice_cache();
    }

    /// Precalienta en segundo plano (sin bloquear `ScreenId::Loading`) las voces Opus restantes,
    /// leyendo primero desde `cacheDir/audio_pcm/` y guardando las nuevas decodificadas en disco.
    fn start_background_voice_cache(&mut self) {
        if self.prewarm_started || self.dialogue_raw.is_empty() {
            return;
        }
        self.prewarm_started = true;
        let raw_entries: Vec<(String, Vec<u8>)> = self
            .dialogue_raw
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let decoded = Arc::clone(&self.decoded_voices);
        let cache_dir = self.cache_dir.clone();

        let _ = std::thread::Builder::new()
            .name("la-pala-audio-cache".to_string())
            .spawn(move || {
                let mut hits = 0usize;
                let mut decoded_count = 0usize;
                for (key, bytes) in raw_entries {
                    let already = decoded
                        .lock()
                        .map(|m| m.contains_key(&key))
                        .unwrap_or(false);
                    if already {
                        continue;
                    }
                    if let Some(clip) = load_or_decode_voice(&key, &bytes, cache_dir.as_deref(), &mut hits, &mut decoded_count) {
                        if let Ok(mut m) = decoded.lock() {
                            m.entry(key).or_insert(clip);
                        }
                    }
                }
                log::info!(
                    "Voces Opus listas en segundo plano: {hits} desde caché PCM, {decoded_count} decodificadas."
                );
            });
    }

    pub fn set_muted(&self, muted: bool) {
        self.muted.store(muted, Ordering::Relaxed);
    }

    pub fn set_volume(&self, volume: f32) {
        self.master_volume
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn ensure_ambient_running(&self) {
        let Some(clip) = self.bank.ambient_horror.clone() else {
            return;
        };
        if let Ok(mut list) = self.voices.lock() {
            if !list.iter().any(|v| v.tag == VoiceTag::Ambient) {
                list.push(ActiveVoice {
                    clip,
                    cursor: 0.0,
                    gain: 0.30,
                    playback_rate: 1.0,
                    looping: true,
                    tag: VoiceTag::Ambient,
                });
            }
        }
    }

    /// Ajusta en vivo el volumen de la radio de Carnicería Chapala sin bloquear el hilo de audio.
    pub fn set_radio_gain(&self, gain: f32) {
        let clamped = gain.clamp(0.0, 0.85);
        self.radio_gain.store(clamped.to_bits(), Ordering::Relaxed);
        if clamped > 0.002 && !self.radio_spawned.load(Ordering::Relaxed) {
            if let Some(clip) = self.bank.chapala_radio.clone() {
                if let Ok(mut list) = self.voices.lock() {
                    if !list.iter().any(|v| v.tag == VoiceTag::Radio) {
                        list.push(ActiveVoice {
                            clip,
                            cursor: 0.0,
                            gain: 1.0,
                            playback_rate: 1.0,
                            looping: true,
                            tag: VoiceTag::Radio,
                        });
                    }
                    self.radio_spawned.store(true, Ordering::Relaxed);
                }
            }
        }
    }

    fn spawn_with_rate(&self, clip: Option<&AudioClip>, gain: f32, playback_rate: f32) {
        let Some(clip) = clip.cloned() else {
            return;
        };
        if let Ok(mut list) = self.voices.lock() {
            if list.len() >= 14 {
                if let Some(pos) = list.iter().position(|v| v.tag == VoiceTag::OneShot) {
                    list.swap_remove(pos);
                }
            }
            list.push(ActiveVoice {
                clip,
                cursor: 0.0,
                gain: gain.clamp(0.0, 1.2),
                playback_rate: playback_rate.clamp(0.7, 1.4),
                looping: false,
                tag: VoiceTag::OneShot,
            });
        }
    }

    fn spawn(&self, clip: Option<&AudioClip>, gain: f32) {
        self.spawn_with_rate(clip, gain, 1.0);
    }

    pub fn play_door_knock(&self, volume: f32) {
        self.spawn(self.bank.door_knock.as_ref(), volume);
    }

    pub fn play_spade_scream(&self) {
        self.spawn(self.bank.scream.as_ref(), 0.88);
    }

    pub fn play_door_creak(&self) {
        self.spawn(self.bank.door_creak.as_ref(), 0.68);
    }

    pub fn play_light_switch(&self) {
        self.spawn(self.bank.light_switch.as_ref(), 0.72);
    }

    /// Reproduce un paso realista según la superficie actual y si está corriendo,
    /// alternando pie izquierdo/derecho y aplicando una ligera variación de tono.
    pub fn play_footstep_surface(&self, surface: FootstepSurface, running: bool, gain_scale: f32) {
        let step_idx = self.step_counter.fetch_add(1, Ordering::Relaxed);
        let variant = (step_idx as usize) % 2;
        // Variación determinista pseudoaleatoria sin depender de crates externos
        let jitter = (((step_idx.wrapping_mul(1_664_525).wrapping_add(1_013_904_223)) >> 16) % 100)
            as f32
            / 100.0;
        let rate = 0.94 + jitter * 0.12 + if running { 0.03 } else { 0.0 };
        let base_gain = match surface {
            FootstepSurface::Wood => if running { 0.62 } else { 0.44 },
            FootstepSurface::Tile => if running { 0.64 } else { 0.46 },
            FootstepSurface::Rug => if running { 0.40 } else { 0.27 },
            FootstepSurface::Stairs => if running { 0.70 } else { 0.50 },
            FootstepSurface::Concrete => if running { 0.66 } else { 0.48 },
            FootstepSurface::Grass => if running { 0.52 } else { 0.36 },
        };
        let clip = self.bank.pick_footstep(surface, running, variant);
        self.spawn_with_rate(clip, base_gain * gain_scale, rate);
    }

    pub fn play_footstep(&self) {
        self.play_footstep_surface(FootstepSurface::Wood, false, 1.0);
    }

    pub fn play_phone_ring(&self, volume: f32) {
        self.spawn(self.bank.phone_ring.as_ref(), volume);
    }

    pub fn play_power_out(&self) {
        self.spawn(self.bank.power_out.as_ref(), 0.86);
    }

    /// Reproduce la voz exacta de una clave de diálogo (ej. `dlg_wake_up`),
    /// cortando cualquier voz anterior. Si aún no se ha decodificado, la decodifica
    /// bajo demanda en un hilo secundario (usando caché PCM si existe) y la dispara.
    pub fn play_dialogue_voice(&self, dialogue_key: &str) {
        let my_seq = self.dialogue_request_seq.fetch_add(1, Ordering::AcqRel) + 1;
        if let Ok(mut list) = self.voices.lock() {
            list.retain(|v| v.tag != VoiceTag::Dialogue);
        }

        if let Some(clip) = self
            .decoded_voices
            .lock()
            .ok()
            .and_then(|m| m.get(dialogue_key).cloned())
        {
            if let Ok(mut list) = self.voices.lock() {
                list.retain(|v| v.tag != VoiceTag::Dialogue);
                list.push(ActiveVoice {
                    clip,
                    cursor: 0.0,
                    gain: 0.80,
                    playback_rate: 1.0,
                    looping: false,
                    tag: VoiceTag::Dialogue,
                });
            }
            return;
        }

        let Some(raw_bytes) = self.dialogue_raw.get(dialogue_key).cloned() else {
            return;
        };
        let key = dialogue_key.to_string();
        let req_seq = Arc::clone(&self.dialogue_request_seq);
        let decoded = Arc::clone(&self.decoded_voices);
        let voices = Arc::clone(&self.voices);
        let cache_dir = self.cache_dir.clone();

        let _ = std::thread::Builder::new()
            .name("la-pala-voice-ondemand".to_string())
            .spawn(move || {
                let mut hits = 0usize;
                let mut decs = 0usize;
                let Some(clip) = load_or_decode_voice(&key, &raw_bytes, cache_dir.as_deref(), &mut hits, &mut decs) else {
                    return;
                };
                if let Ok(mut m) = decoded.lock() {
                    m.entry(key).or_insert_with(|| clip.clone());
                }
                if req_seq.load(Ordering::Acquire) == my_seq {
                    if let Ok(mut list) = voices.lock() {
                        list.retain(|v| v.tag != VoiceTag::Dialogue);
                        list.push(ActiveVoice {
                            clip,
                            cursor: 0.0,
                            gain: 0.80,
                            playback_rate: 1.0,
                            looping: false,
                            tag: VoiceTag::Dialogue,
                        });
                    }
                }
            });
    }

    /// Detiene la línea de voz activa y cancela cualquier decodificación pendiente.
    pub fn stop_dialogue_voice(&self) {
        self.dialogue_request_seq.fetch_add(1, Ordering::AcqRel);
        if let Ok(mut list) = self.voices.lock() {
            list.retain(|v| v.tag != VoiceTag::Dialogue);
        }
    }
}

/// Intenta leer la voz ya decodificada desde `cacheDir/audio_pcm/`; si no existe,
/// la decodifica con `opus-decoder` a 48 kHz y la guarda atómicamente en caché.
pub(crate) fn load_or_decode_voice(
    key: &str,
    ogg_bytes: &[u8],
    cache_dir: Option<&std::path::Path>,
    hits: &mut usize,
    decoded_count: &mut usize,
) -> Option<AudioClip> {
    let hash = cache::fnv1a_64(ogg_bytes);
    if let Some(dir) = cache_dir {
        if let Some((samples, sr)) = cache::load_pcm_cache(dir, key, hash) {
            *hits += 1;
            return Some(AudioClip::from_pcm_i16(samples, sr));
        }
    }
    match AudioClip::from_ogg_opus_bytes(ogg_bytes) {
        Ok(clip) => {
            *decoded_count += 1;
            if let Some(dir) = cache_dir {
                let _ = cache::save_pcm_cache(
                    dir,
                    key,
                    hash,
                    clip.sample_rate as u32,
                    &clip.samples,
                );
            }
            Some(clip)
        }
        Err(err) => {
            log::warn!("No se pudo decodificar voz Opus {key}: {err}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_limit_es_lineal_en_rango_normal_y_no_clipea() {
        assert_eq!(soft_limit(0.0), 0.0);
        assert_eq!(soft_limit(0.5), 0.5);
        assert_eq!(soft_limit(-0.85), -0.85);
        assert!(soft_limit(1.5) > 0.88 && soft_limit(1.5) < 0.99);
        assert!(soft_limit(-2.0) < -0.88 && soft_limit(-2.0) > -0.99);
        assert_eq!(soft_limit(f32::NAN), 0.0);
    }

    #[test]
    fn hermite_sample_interpola_sin_salir_de_rango() {
        let wave = vec![0i16, 16384, 32767, 16384, 0];
        let mid = hermite_sample(&wave, 1.5, false);
        assert!(mid > 0.6 && mid < 1.05, "valor inesperado: {mid}");
        assert_eq!(hermite_sample(&[], 0.0, false), 0.0);
    }

    #[test]
    fn to_i16_clamped_satura_sin_overflow() {
        assert_eq!(to_i16_clamped(2.0), 32767);
        assert_eq!(to_i16_clamped(-2.0), -32767);
        assert_eq!(to_i16_clamped(f32::INFINITY), 0);
    }
}
