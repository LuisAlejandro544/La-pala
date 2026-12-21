//! Motor de audio multicapa real con `cpal` (Apache-2.0) y decodificación
//! WAV PCM con `hound` (Apache-2.0).
//! Reproduce grabaciones reales CC0 / Dominio Público ubicadas en `assets/audio/`:
//! - `door_knock.wav` (golpes reales en madera, con atenuación por distancia)
//! - `scream.wav` (grito real al descubrir la pala)
//! - `door_creak.wav` (crujido real de puerta)
//! - `light_switch.wav` (click real de interruptor)
//! - `footstep.wav` (pasos suaves en madera)
//! - `ambient_horror.wav` (ambiente oscuro continuo a las 3:33 AM)

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::io::Cursor;
use std::sync::{Arc, Mutex};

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
}

#[derive(Default)]
pub struct AudioBank {
    pub door_knock: Option<AudioClip>,
    pub scream: Option<AudioClip>,
    pub door_creak: Option<AudioClip>,
    pub light_switch: Option<AudioClip>,
    pub footstep: Option<AudioClip>,
    pub ambient_horror: Option<AudioClip>,
    pub phone_ring: Option<AudioClip>,
    pub power_out: Option<AudioClip>,
}

struct ActiveVoice {
    clip: AudioClip,
    cursor: f32,
    gain: f32,
    looping: bool,
}

pub struct AudioEngine {
    voices: Arc<Mutex<Vec<ActiveVoice>>>,
    muted: Arc<Mutex<bool>>,
    master_volume: Arc<Mutex<f32>>,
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

        let voices: Arc<Mutex<Vec<ActiveVoice>>> = Arc::new(Mutex::new(Vec::with_capacity(8)));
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
                                v.cursor += v.clip.sample_rate / out_sr.max(1.0);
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
            if !list.iter().any(|v| v.looping) {
                list.push(ActiveVoice {
                    clip,
                    cursor: 0.0,
                    gain: 0.34,
                    looping: true,
                });
            }
        }
    }

    fn spawn(&self, clip: Option<&AudioClip>, gain: f32) {
        let Some(clip) = clip.cloned() else {
            return;
        };
        if let Ok(mut list) = self.voices.lock() {
            if list.len() >= 10 {
                if let Some(pos) = list.iter().position(|v| !v.looping) {
                    list.swap_remove(pos);
                }
            }
            list.push(ActiveVoice {
                clip,
                cursor: 0.0,
                gain: gain.clamp(0.0, 1.5),
                looping: false,
            });
        }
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

    pub fn play_footstep(&self) {
        self.spawn(self.bank.footstep.as_ref(), 0.38);
    }

    pub fn play_phone_ring(&self, volume: f32) {
        self.spawn(self.bank.phone_ring.as_ref(), volume);
    }

    pub fn play_power_out(&self) {
        self.spawn(self.bank.power_out.as_ref(), 0.95);
    }
}
