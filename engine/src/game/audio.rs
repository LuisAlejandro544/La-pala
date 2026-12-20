//! Motor de audio procedural ligero con `cpal` (licencia Apache-2.0).
//! Genera el toque en la puerta y el acorde dramático de susto al ver la pala
//! sin depender de archivos con derechos de autor.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy)]
enum SoundEffect {
    DoorKnock(f32),
    SpadeSting(f32),
}

pub struct AudioEngine {
    active_fx: Arc<Mutex<Option<SoundEffect>>>,
    _keep_alive: Option<cpal::Stream>,
}

impl AudioEngine {
    pub fn try_new() -> Option<Self> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let config = device.default_output_config().ok()?;
        let sr = config.sample_rate() as f32;
        let channels = config.channels() as usize;
        let active_fx = Arc::new(Mutex::new(None::<SoundEffect>));
        let fx_clone = Arc::clone(&active_fx);

        let stream = device
            .build_output_stream(
                config.into(),
                move |data: &mut [f32], _| {
                    let mut st = fx_clone.lock().unwrap();
                    let ch = channels.max(1);
                    for frame in data.chunks_mut(ch) {
                        let sample = match st.as_mut() {
                            Some(SoundEffect::SpadeSting(t)) => {
                                // Acorde disonante cómico (susto ante la pala) con decaimiento exponencial
                                let env = (-*t * 2.8).exp();
                                let tone = ((*t * 110.0 * std::f32::consts::TAU).sin() * 0.45)
                                    + ((*t * 155.56 * std::f32::consts::TAU).sin() * 0.35)
                                    + ((*t * 311.13 * std::f32::consts::TAU).sin() * 0.20);
                                *t += 1.0 / sr;
                                if *t > 1.6 {
                                    *st = None;
                                }
                                tone * env * 0.55
                            }
                            Some(SoundEffect::DoorKnock(t)) => {
                                // Tres golpes suaves en madera ("toc, toc, toc")
                                let mut out = 0.0_f32;
                                for offset in [0.0_f32, 0.24, 0.48] {
                                    let lt = *t - offset;
                                    if (0.0..0.14).contains(&lt) {
                                        let env = (-lt * 46.0).exp();
                                        let body = (lt * 135.0 * std::f32::consts::TAU).sin() * 0.72
                                            + (lt * 290.0 * std::f32::consts::TAU).sin() * 0.28;
                                        out += body * env * 0.65;
                                    }
                                }
                                *t += 1.0 / sr;
                                if *t > 0.78 {
                                    *st = None;
                                }
                                out
                            }
                            None => 0.0,
                        };
                        for out in frame.iter_mut() {
                            *out = sample;
                        }
                    }
                },
                |err| log::warn!("Error stream audio cpal: {err}"),
                None,
            )
            .ok()?;

        stream.play().ok()?;
        Some(Self {
            active_fx,
            _keep_alive: Some(stream),
        })
    }

    pub fn play_spade_sting(&self) {
        if let Ok(mut st) = self.active_fx.lock() {
            *st = Some(SoundEffect::SpadeSting(0.0));
        }
    }

    pub fn play_door_knock(&self) {
        if let Ok(mut st) = self.active_fx.lock() {
            if st.is_none() {
                *st = Some(SoundEffect::DoorKnock(0.0));
            }
        }
    }
}
