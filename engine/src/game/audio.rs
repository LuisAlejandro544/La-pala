//! Motor de audio multicapa real con `cpal` (Apache-2.0) y decodificación
//! WAV PCM con `hound` (Apache-2.0).
//! Reproduce grabaciones reales CC0 / Dominio Público y pasos realistas por
//! superficie (madera, baldosa, alfombra, escalera, concreto y césped) al caminar
//! y correr ubicados en `assets/audio/`.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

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
    pub samples: Arc<Vec<f32>>,
    pub sample_rate: f32,
}

impl AudioClip {
    /// Decodifica bytes WAV PCM (mono o estéreo, 8/16/24/32 bits o float) a mono `f32`.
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
            mono.push(sum / (chunk.len().max(1) as f32));
        }

        Ok(Self {
            samples: Arc::new(mono),
            sample_rate,
        })
    }

    /// Decodifica bytes Ogg Opus (`.ogg`, RFC 7845 / RFC 6716) a mono `f32` a 24 kHz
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
        let pre_skip_48k = u16::from_le_bytes([head[10], head[11]]) as u64;

        // 24 kHz conserva toda la nitidez de la voz con la mitad de RAM que 48 kHz.
        const TARGET_SR: u32 = 24_000;
        let mut decoder = opus_decoder::OpusDecoder::new(TARGET_SR, channels)
            .map_err(|e| format!("Error creando OpusDecoder: {e}"))?;

        // Máximo de un paquete Opus: 120 ms = 2880 muestras por canal a 24 kHz.
        let mut scratch = vec![0.0_f32; 2880 * channels];
        let mut mono = Vec::with_capacity(TARGET_SR as usize * 3);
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
                mono.extend_from_slice(&scratch[..decoded_per_ch]);
            } else {
                for frame in scratch[..decoded_per_ch * 2].chunks_exact(2) {
                    mono.push((frame[0] + frame[1]) * 0.5);
                }
            }
            let g = pkt.absgp_page();
            if g != 0 && g != u64::MAX {
                last_granule_48k = g;
            }
        }

        // Recorta el retardo inicial del codificador (pre_skip) y el relleno final (granule).
        let skip_samples = ((pre_skip_48k * TARGET_SR as u64) / 48_000) as usize;
        if skip_samples > 0 && skip_samples < mono.len() {
            mono.drain(0..skip_samples);
        }
        if last_granule_48k > pre_skip_48k {
            let valid_samples =
                (((last_granule_48k - pre_skip_48k) * TARGET_SR as u64) / 48_000) as usize;
            if valid_samples > 0 && valid_samples < mono.len() {
                mono.truncate(valid_samples);
            }
        }

        Ok(Self {
            samples: Arc::new(mono),
            sample_rate: TARGET_SR as f32,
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
    /// Voces exactas de cada línea de diálogo (`clave -> AudioClip`), cargadas desde `assets/audio/voices/`.
    pub dialogue_voices: HashMap<String, AudioClip>,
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
    muted: Arc<Mutex<bool>>,
    master_volume: Arc<Mutex<f32>>,
    step_counter: AtomicU32,
    bank: AudioBank,
    _keep_alive: Option<cpal::Stream>,
}

impl AudioEngine {
    pub fn try_new() -> Option<Self> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let config = device.default_output_config().ok()?;
        let out_sr = config.sample_rate() as f32;
        let channels = config.channels().max(1) as usize;

        let voices: Arc<Mutex<Vec<ActiveVoice>>> = Arc::new(Mutex::new(Vec::with_capacity(12)));
        let muted = Arc::new(Mutex::new(false));
        let master_volume = Arc::new(Mutex::new(0.85_f32));
        let v_clone = Arc::clone(&voices);
        let m_clone = Arc::clone(&muted);
        let vol_clone = Arc::clone(&master_volume);

        let stream = device
            .build_output_stream(
                config.into(),
                move |data: &mut [f32], _| {
                    let is_muted = *m_clone.lock().unwrap_or_else(|e| e.into_inner());
                    let gain_master = *vol_clone.lock().unwrap_or_else(|e| e.into_inner());
                    let mut list = v_clone.lock().unwrap_or_else(|e| e.into_inner());

                    for frame in data.chunks_mut(channels) {
                        let mut mix = 0.0_f32;
                        if !is_muted && gain_master > 0.001 {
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
                                let i1 = if i0 + 1 < len {
                                    i0 + 1
                                } else if v.looping {
                                    0
                                } else {
                                    i0
                                };
                                let frac = v.cursor - i0 as f32;
                                let s = v.clip.samples[i0] * (1.0 - frac) + v.clip.samples[i1] * frac;
                                mix += s * v.gain;
                                v.cursor += (v.clip.sample_rate / out_sr.max(1.0)) * v.playback_rate;
                                idx += 1;
                            }
                        }
                        let clipped = (mix * gain_master).tanh();
                        for out in frame.iter_mut() {
                            *out = clipped;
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
            step_counter: AtomicU32::new(0),
            bank: AudioBank::default(),
            _keep_alive: Some(stream),
        })
    }

    pub fn set_bank(&mut self, bank: AudioBank) {
        self.bank = bank;
        self.ensure_ambient_running();
    }

    pub fn set_muted(&self, muted: bool) {
        if let Ok(mut m) = self.muted.lock() {
            *m = muted;
        }
    }

    pub fn set_volume(&self, volume: f32) {
        if let Ok(mut v) = self.master_volume.lock() {
            *v = volume.clamp(0.0, 1.0);
        }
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
                    gain: 0.34,
                    playback_rate: 1.0,
                    looping: true,
                    tag: VoiceTag::Ambient,
                });
            }
        }
    }

    /// Ajusta en vivo el volumen de la radio en bucle de Carnicería Chapala.
    /// Si `gain <= 0.002` la silencia sin perder la sincronía del bucle.
    pub fn set_radio_gain(&self, gain: f32) {
        let clamped = gain.clamp(0.0, 0.95);
        if let Ok(mut list) = self.voices.lock() {
            if let Some(v) = list.iter_mut().find(|v| v.tag == VoiceTag::Radio) {
                v.gain = clamped;
                return;
            }
            if clamped > 0.002 {
                if let Some(clip) = self.bank.chapala_radio.clone() {
                    list.push(ActiveVoice {
                        clip,
                        cursor: 0.0,
                        gain: clamped,
                        playback_rate: 1.0,
                        looping: true,
                        tag: VoiceTag::Radio,
                    });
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
                gain: gain.clamp(0.0, 1.5),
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
        self.spawn(self.bank.scream.as_ref(), 1.05);
    }

    pub fn play_door_creak(&self) {
        self.spawn(self.bank.door_creak.as_ref(), 0.72);
    }

    pub fn play_light_switch(&self) {
        self.spawn(self.bank.light_switch.as_ref(), 0.75);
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
        self.spawn(self.bank.power_out.as_ref(), 0.95);
    }

    /// Reproduce la voz exacta de una clave de diálogo (ej. `dlg_wake_up`),
    /// cortando cualquier voz anterior para evitar superposiciones.
    pub fn play_dialogue_voice(&self, dialogue_key: &str) {
        let Some(clip) = self.bank.dialogue_voices.get(dialogue_key).cloned() else {
            return;
        };
        if let Ok(mut list) = self.voices.lock() {
            list.retain(|v| v.tag != VoiceTag::Dialogue);
            list.push(ActiveVoice {
                clip,
                cursor: 0.0,
                gain: 1.08,
                playback_rate: 1.0,
                looping: false,
                tag: VoiceTag::Dialogue,
            });
        }
    }

    /// Detiene la línea de voz activa (al reiniciar o volver al menú principal).
    pub fn stop_dialogue_voice(&self) {
        if let Ok(mut list) = self.voices.lock() {
            list.retain(|v| v.tag != VoiceTag::Dialogue);
        }
    }
}
