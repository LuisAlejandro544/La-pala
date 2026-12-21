//! Bucle de simulación por frame (`tick`) para "El Golpe de la Pala".
//! Gestiona animaciones de puertas y ático, audios ambientales con atenuación,
//! cinemática de tropiezo al escapar por la ventana, jumpscare de la solicitud
//! de empleo y exploración de la ciudad de pesadilla (sueño secreto).

use super::{audio, physics, state, GameSimulation, ScreenId, StoryEvent, StoryStage};
use glam::{Vec2, Vec3};

pub const TRIP_CINEMATIC_SECS: f32 = 4.8;
pub const JUMPSCARE_SECS: f32 = 1.65;

impl GameSimulation {
    pub fn tick(&mut self, dt: f32) -> Vec<StoryEvent> {
        self.time_sec += dt;
        let mut emitted = std::mem::take(&mut self.pending_events);

        // Decaimiento suave de flash de susto y zoom dramático
        self.scare_flash = (self.scare_flash - dt * 1.45).max(0.0);
        self.camera_fov_boost = (self.camera_fov_boost - dt * 14.0).max(0.0);

        // Animación suave de las 3 puertas + puerta del ático
        let (bed_closed, bed_open, front_closed, front_open, patio_closed, patio_open, attic_closed, attic_open) =
            if let Some(m) = &self.manifest {
                let (pc, po) = m
                    .doors
                    .patio
                    .as_ref()
                    .map(|p| (p.closed_yaw_deg, p.open_yaw_deg))
                    .unwrap_or((0.0, -98.0));
                let (ac, ao) = m
                    .props
                    .attic_hatch
                    .as_ref()
                    .map(|a| (a.closed_yaw_deg, a.open_yaw_deg))
                    .unwrap_or((-90.0, -15.0));
                (
                    m.doors.bedroom.closed_yaw_deg,
                    m.doors.bedroom.open_yaw_deg,
                    m.doors.front.closed_yaw_deg,
                    m.doors.front.open_yaw_deg,
                    pc,
                    po,
                    ac,
                    ao,
                )
            } else {
                (-90.0, 5.0, 0.0, 102.0, 0.0, -98.0, -90.0, -15.0)
            };

        let lerp_t = (dt * if self.story.stage == StoryStage::DoorCloseCutscene { 9.0 } else { 4.2 }).min(1.0);
        self.bedroom_door_yaw_deg +=
            ((if self.bedroom_door_open { bed_open } else { bed_closed }) - self.bedroom_door_yaw_deg) * lerp_t;
        self.front_door_yaw_deg +=
            ((if self.front_door_open { front_open } else { front_closed }) - self.front_door_yaw_deg) * lerp_t;
        self.patio_door_yaw_deg +=
            ((if self.patio_door_open { patio_open } else { patio_closed }) - self.patio_door_yaw_deg) * lerp_t;
        self.attic_door_yaw_deg +=
            ((if self.attic_hatch_open { attic_open } else { attic_closed }) - self.attic_door_yaw_deg) * lerp_t;

        // Animación suave de las puertas de los armarios
        let ward_lerp = (dt * 4.5).min(1.0);
        for (i, anim) in self.wardrobe_anim.iter_mut().enumerate() {
            let target = if self.wardrobe_open.get(i).copied().unwrap_or(false) { 1.0 } else { 0.0 };
            *anim += (target - *anim) * ward_lerp;
        }

        if self.story.spade_revealed {
            self.spade_reveal_progress = (self.spade_reveal_progress + dt * 2.4).min(1.0);
        }

        if self.screen != ScreenId::Hud {
            return emitted;
        }

        if matches!(
            self.story.stage,
            StoryStage::CaughtByJob | StoryStage::CaughtByShovels | StoryStage::Escaped
        ) {
            self.running = false;
            self.active_prompt = None;
            return emitted;
        }

        if self.dialogue_timer > 0.0 {
            let key = self
                .custom_dialogue_key
                .clone()
                .unwrap_or_else(|| format!("stage:{:?}", self.story.stage));
            if key != self.dialogue_track_key {
                self.dialogue_elapsed = 0.0;
                self.dialogue_track_key = key;
            } else {
                self.dialogue_elapsed += dt;
            }
            self.dialogue_timer = (self.dialogue_timer - dt).max(0.0);
            if self.dialogue_timer == 0.0 {
                self.custom_dialogue_key = None;
                self.dialogue_track_key.clear();
            }
        } else {
            self.dialogue_track_key.clear();
        }

        // Golpes reales en la puerta principal con atenuación por distancia
        if self.audio_enabled
            && matches!(self.story.stage, StoryStage::WakeUpKnock | StoryStage::OpenFrontDoor)
            && !self.front_door_open
        {
            self.knock_timer -= dt;
            if self.knock_timer <= 0.0 {
                if let Some(a) = &self.audio {
                    let door_pos = self
                        .manifest
                        .as_ref()
                        .map(|m| Vec3::from_array(m.doors.front.hinge))
                        .unwrap_or(state::FRONT_DOOR_POS);
                    let dist = self.player_pos.distance(door_pos);
                    let vol = (1.0 / (1.0 + dist * 0.14)).clamp(0.28, 1.0);
                    a.play_door_knock(vol);
                }
                self.knock_timer = 3.6;
            }
        }

        // Timbre del celular bajo la almohada durante PhoneRinging
        if self.story.stage == StoryStage::PhoneRinging {
            self.phone_ring_timer -= dt;
            if self.phone_ring_timer <= 0.0 {
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        let phone_pos = self
                            .manifest
                            .as_ref()
                            .and_then(|m| m.props.phone_spot.as_ref())
                            .map(|p| Vec3::from_array(p.position))
                            .unwrap_or(state::PHONE_SPOT_POS);
                        let dist = self.player_pos.distance(phone_pos);
                        let vol = (1.0 / (1.0 + dist * 0.12)).clamp(0.32, 1.0);
                        a.play_phone_ring(vol);
                    }
                }
                self.phone_ring_timer = 2.3;
            }
        }

        // Zoom dramático al abrir la caja + retroceso al final -> pasa a PhoneRinging
        if self.story.stage == StoryStage::SpadeShock {
            self.spade_zoom_timer = (self.spade_zoom_timer - dt).max(0.0);
            if self.spade_zoom_timer <= 1.0 && self.backstep_timer > 0.0 {
                let step_speed = 1.15;
                let proposed = self.player_pos + self.backstep_dir * (step_speed * dt);
                let mut next =
                    physics::resolve_horizontal(proposed, self.player_radius, &self.colliders);
                next.y = physics::sample_floor_height(next, &self.walk_surfaces);
                self.player_pos = next;
                self.backstep_timer = (self.backstep_timer - dt).max(0.0);
            }
            if self.spade_zoom_timer == 0.0 {
                let ev = StoryEvent::BackstepFinished;
                self.story.apply_event(ev);
                self.flashlight_on = false;
                self.flashlight_available = false;
                self.phone_ring_timer = 0.25;
                self.set_dialogue(None, 8.5);
                emitted.push(ev);
            }
            self.active_prompt = None;
            return emitted;
        }

        // Cinemática al salir por la ventana: corre -> tropieza -> la solicitud lo alcanza
        if self.story.stage == StoryStage::WindowTripCinematic {
            self.trip_timer = (self.trip_timer + dt).min(TRIP_CINEMATIC_SECS);
            self.running = false;
            self.active_prompt = None;

            let t = self.trip_timer;
            if t < 2.15 {
                // Sprint por la calle frente al porche
                self.player_pos.z += dt * 4.4;
                self.player_yaw_deg = 0.0;
                self.player_pitch_deg = -4.0;
                self.job_pos = self.player_pos + Vec3::new(0.15, 0.25, -4.6 + t * 1.15);
                self.job_active = true;
                if self.audio_enabled {
                    self.footstep_timer -= dt;
                    if self.footstep_timer <= 0.0 {
                        if let Some(a) = &self.audio {
                            a.play_footstep();
                        }
                        self.footstep_timer = 0.22;
                    }
                }
            } else if t < 3.4 {
                // Tropiezo accidental y caída al asfalto
                let p = ((t - 2.15) / 1.25).clamp(0.0, 1.0);
                if self.custom_dialogue_key.as_deref() != Some("dlg_trip_fall") {
                    self.set_dialogue(Some("dlg_trip_fall"), 2.6);
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_knock(0.95);
                        }
                    }
                }
                self.player_pos.z += dt * 1.6 * (1.0 - p);
                self.player_yaw_deg = p * 175.0; // gira en el piso para ver la solicitud venir
                self.job_pos = self.player_pos + Vec3::new(0.0, 0.35, -3.2 * (1.0 - p * 0.65));
                self.job_active = true;
            } else {
                // La solicitud de empleo se lanza directo hacia la cara del jugador
                let p = ((t - 3.4) / (TRIP_CINEMATIC_SECS - 3.4)).clamp(0.0, 1.0);
                self.player_yaw_deg = 178.0;
                self.job_pos = self.player_pos + Vec3::new(0.0, 0.55, -1.12 * (1.0 - p * 0.72));
                self.job_active = true;
                self.scare_flash = p * 0.45;
            }

            if self.trip_timer >= TRIP_CINEMATIC_SECS {
                self.jumpscare_timer = JUMPSCARE_SECS;
                self.scare_flash = 1.0;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_spade_scream();
                    }
                }
                let ev = StoryEvent::TripJumpscareTriggered;
                self.story.apply_event(ev);
                self.set_dialogue(Some("dlg_jumpscare"), 2.2);
                emitted.push(ev);
            }
            return emitted;
        }

        // Jumpscare intenso de la solicitud de empleo -> despierta en la ciudad de pesadilla
        if self.story.stage == StoryStage::NightmareJumpscare {
            self.jumpscare_timer = (self.jumpscare_timer - dt).max(0.0);
            self.active_prompt = None;
            self.scare_flash = (0.65 + (self.time_sec * 42.0).sin().abs() * 0.35).clamp(0.0, 1.0);
            self.job_active = true;
            if self.jumpscare_timer == 0.0 {
                let (wake_pos, wake_yaw) = self
                    .manifest
                    .as_ref()
                    .and_then(|m| m.city.as_ref())
                    .map(|c| (Vec3::from_array(c.wake_up_pos), c.wake_up_yaw_deg))
                    .unwrap_or((state::CITY_WAKE_UP_POS, 180.0));
                self.player_pos = wake_pos;
                self.player_yaw_deg = wake_yaw;
                self.player_pitch_deg = -4.0;
                self.job_active = false;
                self.city_unlocked = true;
                self.flashlight_available = true;
                self.flashlight_on = true;
                self.power_out = false;
                self.stamina = 1.0;
                self.exhausted = false;
                self.scare_flash = 0.55;
                self.rebuild_world_collision();
                let ev = StoryEvent::JumpscareRecovered;
                self.story.apply_event(ev);
                self.set_dialogue(Some("dlg_dream_city"), 9.5);
                emitted.push(ev);
            }
            return emitted;
        }

        // Avance siniestro de las palas afuera
        if self.story.stage == StoryStage::CloseFrontDoor {
            let door_pos = self
                .manifest
                .as_ref()
                .map(|m| Vec3::from_array(m.doors.front.hinge))
                .unwrap_or(state::FRONT_DOOR_POS);
            let rate = if self.player_pos.distance(door_pos) < 4.5 { 0.11 } else { 0.045 };
            self.shovel_approach_progress = (self.shovel_approach_progress + dt * rate).min(1.0);
            if self.shovel_approach_progress >= 1.0 {
                self.sitting_on_chair = false;
                self.running = false;
                self.run_held = false;
                self.run_pointer = None;
                self.scare_flash = 1.0;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_spade_scream();
                    }
                }
                let ev = StoryEvent::CaughtByShovels;
                self.story.apply_event(ev);
                self.set_dialogue(None, 8.0);
                self.active_prompt = None;
                emitted.push(ev);
                return emitted;
            }
        }

        // Cinemática de portazo ante las palas -> apagón total + persecución
        if self.story.stage == StoryStage::DoorCloseCutscene {
            self.shovel_approach_progress = (self.shovel_approach_progress + dt * 0.65).min(1.0);
            self.door_close_timer = (self.door_close_timer - dt).max(0.0);
            self.active_prompt = None;
            if self.door_close_timer == 0.0 {
                self.power_out = true;
                for st in &mut self.switch_states {
                    *st = false;
                }
                self.job_pos = self
                    .manifest
                    .as_ref()
                    .and_then(|m| m.props.job_app_spawn.as_ref())
                    .map(|j| Vec3::from_array(j.position))
                    .unwrap_or(state::JOB_APP_SPAWN_POS);
                self.job_active = true;
                self.scare_flash = 0.85;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_power_out();
                    }
                }
                let ev = StoryEvent::DoorCutsceneFinished;
                self.story.apply_event(ev);
                self.set_dialogue(None, 8.0);
                emitted.push(ev);
            }
            return emitted;
        }

        // Mientras mira la llamada entrante de La Pala, se concentra en colgar
        if self.story.stage == StoryStage::HangUpCall {
            self.running = false;
            self.active_prompt = Some(super::InteractTarget::HangUpPhone);
            return emitted;
        }

        // Movimiento manual del jugador
        let yaw_rad = self.player_yaw_deg.to_radians();
        let forward = Vec3::new(yaw_rad.sin(), 0.0, yaw_rad.cos());
        let right = Vec3::new(-yaw_rad.cos(), 0.0, yaw_rad.sin());
        let wish = forward * self.move_input.y + right * self.move_input.x;
        let is_moving = !self.sitting_on_chair && wish.length_squared() > 0.001;

        if self.sitting_on_chair {
            self.running = false;
            self.stamina = (self.stamina + dt * 0.22).min(1.0);
            if self.exhausted && self.stamina >= 0.25 {
                self.exhausted = false;
            }
            self.footstep_timer = 0.12;
        } else if self.run_held && is_moving && !self.exhausted {
            self.running = true;
            self.stamina = (self.stamina - dt * 0.28).max(0.0);
            if self.stamina <= 0.001 {
                self.exhausted = true;
                self.running = false;
            }
        } else {
            self.running = false;
            self.stamina = (self.stamina + dt * 0.18).min(1.0);
            if self.exhausted && self.stamina >= 0.25 {
                self.exhausted = false;
            }
        }

        if is_moving {
            let speed = if self.running {
                self.walk_speed * 1.75
            } else {
                self.walk_speed
            };
            let proposed = self.player_pos + wish.clamp_length_max(1.0) * (speed * dt);
            let mut next =
                physics::resolve_horizontal(proposed, self.player_radius, &self.colliders);
            if self.city_unlocked {
                if let Some(city) = self.manifest.as_ref().and_then(|m| m.city.as_ref()) {
                    next.x = next.x.clamp(city.bounds.min_x + 0.6, city.bounds.max_x - 0.6);
                    next.z = next.z.clamp(city.bounds.min_z + 0.6, city.bounds.max_z - 0.6);
                }
            }
            let target_y = physics::sample_floor_height(next, &self.walk_surfaces);
            let rate = if target_y > next.y { 18.0 } else { 12.0 };
            next.y += (target_y - next.y) * (dt * rate).min(1.0);
            self.player_pos = next;

            if self.audio_enabled {
                self.footstep_timer -= dt;
                if self.footstep_timer <= 0.0 {
                    if let Some(a) = &self.audio {
                        a.play_footstep();
                    }
                    self.footstep_timer = if self.running { 0.27 } else { 0.46 };
                }
            }
        } else if !self.sitting_on_chair {
            self.footstep_timer = 0.12;
        }

        // Persecución de la solicitud de empleo dentro de la casa
        if self.story.stage == StoryStage::EscapeWindow && self.job_active {
            self.job_pos = physics::advance_chaser(
                self.job_pos,
                self.player_pos,
                2.65,
                dt,
                0.28,
                &self.colliders,
                &self.walk_surfaces,
            );
            let horiz_dist = Vec2::new(
                self.player_pos.x - self.job_pos.x,
                self.player_pos.z - self.job_pos.z,
            )
            .length();

            if horiz_dist < 0.85 && (self.job_pos.y - self.player_pos.y).abs() < 1.15 {
                self.job_active = false;
                self.sitting_on_chair = false;
                self.running = false;
                self.run_held = false;
                self.run_pointer = None;
                self.scare_flash = 1.0;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_spade_scream();
                    }
                }
                let ev = StoryEvent::CaughtByJob;
                self.story.apply_event(ev);
                self.set_dialogue(None, 8.0);
                emitted.push(ev);
                self.active_prompt = None;
                return emitted;
            }
        }

        self.active_prompt = self.compute_nearest_interaction();
        emitted
    }
}

#[allow(dead_code)]
fn _keep_audio_import_used(_: Option<&audio::AudioEngine>) {}
