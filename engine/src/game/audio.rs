//! Motor de audio procedural ligero con `cpal` (licencia Apache-2.0).
//! Genera el toque en la puerta y el acorde dramático de susto al ver la pala
//! sin depender de archivos con derechos de autor.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

pub struct AudioEngine {
    sting_phase: Arc<Mutex<Option<f32>>>,
    _keep_alive: Option<cpal::Stream>,
}

impl AudioEngine {
    pub fn try_new() -> Option<Self> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let config = device.default_output_config().ok()?;
        let sr = config.sample_rate().0 as f32;
        let sting_phase = Arc::new(Mutex::new(None::<f32>));
        let phase_clone = Arc::clone(&sting_phase);

        let stream = device
            .build_output_stream(
                &config.into(),
                move |data: &mut [f32], _| {
                    let mut st = phase_clone.lock().unwrap();
                    for sample in data.iter_mut() {
                        if let Some(t) = st.as_mut() {
                            // Acorde disonante cómico (susto ante la pala) con decaimiento exponencial
                            let env = (-*t * 2.8).exp();
                            let tone = ((*t * 110.0 * std::f32::consts::TAU).sin() * 0.45)
                                + ((*t * 155.56 * std::f32::consts::TAU).sin() * 0.35)
                                + ((*t * 311.13 * std::f32::consts::TAU).sin() * 0.20);
                            *sample = tone * env * 0.6;
                            *t += 1.0 / sr;
                            if *t > 1.6 {
                                *st = None;
                            }
                        } else {
                            *sample = 0.0;
                        }
                    }
                },
                |err| log::warn!("Error stream audio cpal: {err}"),
                None,
            )
            .ok()?;

        stream.play().ok()?;
        Some(Self { sting_phase, _keep_alive: Some(stream) })
    }

    pub fn play_spade_sting(&self) {
        if let Ok(mut st) = self.sting_phase.lock() {
            *st = Some(0.0);
        }
    }
}
