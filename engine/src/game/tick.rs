//! Bucle de simulación por frame (`tick`) para "La pala".
//! Gestiona animaciones de puertas, ventanas y ático, audios ambientales con atenuación,
//! cinemática realista de apertura de ventana, carrera y caída al asfalto, jumpscare
//! de la solicitud de empleo y exploración de la ciudad de pesadilla (sueño secreto).

use super::{audio, chapala, physics, state, GameSimulation, ScreenId, StoryEvent, StoryStage};
use glam::{Vec2, Vec3};

pub const WINDOW_OPEN_SECS: f32 = 1.35;
pub const SPRINT_END_SECS: f32 = 3.65;
pub const FALL_END_SECS: f32 = 5.25;
pub const TRIP_CINEMATIC_SECS: f32 = 6.45;
pub const JUMPSCARE_SECS: f32 = 1.65;

impl GameSimulation {
    pub fn tick(&mut self, dt: f32) -> Vec<StoryEvent> {
        self.time_sec += dt;
        self.screen_elapsed += dt;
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
            if let Some(a) = &self.audio {
                a.set_radio_gain(0.0);
            }
            if self.screen == ScreenId::Loading {
                self.loading_elapsed += dt;
                if self.loading_mode != state::LoadingMode::Startup {
                    const MATCH_LOAD_SECS: f32 = 0.62;
                    let ratio = (self.loading_elapsed / MATCH_LOAD_SECS).clamp(0.0, 1.0);
                    self.loading_progress = self.loading_progress.max(0.08 + ratio * 0.92);
                    if self.loading_elapsed >= 0.20 && !self.match_reset_applied {
                        self.apply_match_start_prep();
                        self.loading_status_key = "loading_step_world".to_string();
                    } else if self.loading_elapsed >= 0.42 {
                        self.loading_status_key = "loading_step_ready".to_string();
                    }
                    if self.loading_elapsed >= MATCH_LOAD_SECS && self.match_reset_applied {
                        self.loading_progress = 1.0;
                        self.set_screen(ScreenId::Hud);
                    }
                }
            }
            return emitted;
        }

        if matches!(
            self.story.stage,
            StoryStage::CaughtByJob
                | StoryStage::CaughtByShovels
                | StoryStage::WorkMeterFull
                | StoryStage::Escaped
        ) {
            if let Some(a) = &self.audio {
                a.set_radio_gain(0.0);
            }
            self.running = false;
            self.active_prompt = None;
            return emitted;
        }

        // Ganancia espacial en vivo de la radio AM vintage dentro de Carnicería Chapala
        if let Some(a) = &self.audio {
            let radio_on = self.audio_enabled
                && self.city_unlocked
                && matches!(
                    self.story.stage,
                    StoryStage::DreamCityRoam
                        | StoryStage::ChapalaEnterCutscene
                        | StoryStage::ChapalaEscape
                        | StoryStage::ChapalaScreamer
                );
            if radio_on {
                let dist = self.player_pos.distance(self.chapala_radio_pos());
                a.set_radio_gain(chapala::radio_gain_for_distance(dist));
            } else {
                a.set_radio_gain(0.0);
            }
        }

        if self.dialogue_timer > 0.0 {
            let key = self
                .custom_dialogue_key
                .clone()
                .unwrap_or_else(|| format!("stage:{:?}", self.story.stage));
            if key != self.dialogue_track_key {
                self.dialogue_elapsed = 0.0;
                self.dialogue_track_key = key;
                self.dialogue_seq = self.dialogue_seq.wrapping_add(1);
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

        // Cinemática al escapar: abrir ventana + saltar -> correr -> tropezar y caer -> jumpscare
        if self.story.stage == StoryStage::WindowTripCinematic {
            self.trip_timer = (self.trip_timer + dt).min(TRIP_CINEMATIC_SECS);
            self.running = false;
            self.active_prompt = None;

            let t = self.trip_timer;
            if t < WINDOW_OPEN_SECS {
                // Fase A: empuja y abre físicamente las dos hojas de la ventana y salta al exterior
                let p = (t / WINDOW_OPEN_SECS).clamp(0.0, 1.0);
                // Hojas abriéndose con ligera resistencia inicial al destrabar el pestillo
                let raw_open = ((p - 0.14) / 0.56).clamp(0.0, 1.0);
                self.window_open_progress = 1.0 - (1.0 - raw_open).powi(3);
                let win_pos = self
                    .window_open
                    .and_then(|idx| {
                        self.manifest
                            .as_ref()
                            .and_then(|m| m.props.escape_windows.get(idx))
                            .map(|w| Vec3::from_array(w.position))
                    })
                    .unwrap_or(Vec3::new(-4.35, 1.25, 0.65));
                let outside_land = Vec3::new(-10.8, 0.0, 4.0);
                if p < 0.62 {
                    // Se acerca al alféizar mientras abre las hojas
                    let k = (p / 0.62).clamp(0.0, 1.0);
                    let smooth = k * k * (3.0 - 2.0 * k);
                    self.player_pos = self.window_start_pos.lerp(
                        Vec3::new(win_pos.x + 0.35, (win_pos.y - 1.25).max(0.0), win_pos.z),
                        smooth,
                    );
                    self.player_yaw_deg = -90.0;
                    self.player_pitch_deg = -2.0;
                    self.job_active = false;
                } else {
                    // Salta fuera hacia el callejón/acera oeste
                    let k = ((p - 0.62) / 0.38).clamp(0.0, 1.0);
                    let smooth = k * k * (3.0 - 2.0 * k);
                    let sill = Vec3::new(win_pos.x - 0.55, (win_pos.y - 0.85).max(0.0), win_pos.z);
                    let mut pos = sill.lerp(outside_land, smooth);
                    // Arco parabólico de caída real por gravedad
                    pos.y += (k * std::f32::consts::PI).sin() * 0.42;
                    self.player_pos = pos;
                    self.player_yaw_deg = -90.0 + smooth * 90.0;
                    self.player_pitch_deg = -10.0 - k * 14.0;
                    self.job_pos = Vec3::new(-10.6, 0.25, -0.8);
                    self.job_active = true;
                    if k > 0.86 && !self.vault_thud_played {
                        self.vault_thud_played = true;
                        self.camera_fov_boost = 4.5;
                        if self.audio_enabled {
                            if let Some(a) = &self.audio {
                                a.play_footstep_surface(audio::FootstepSurface::Concrete, true, 1.25);
                            }
                        }
                    }
                }
            } else if t < SPRINT_END_SECS {
                // Fase B: aceleración y sprint desesperado por la calle con zancada realista
                self.window_open_progress = 1.0;
                if self.custom_dialogue_key.as_deref() == Some("dlg_window_open") {
                    self.set_dialogue(Some("dlg_window_trip"), 3.2);
                }
                let st = t - WINDOW_OPEN_SECS;
                let s_dur = (SPRINT_END_SECS - WINDOW_OPEN_SECS).max(0.01);
                let sp = (st / s_dur).clamp(0.0, 1.0);
                // Aceleración realista desde la recepción del salto hasta velocidad máxima
                let accel = 1.0 - (-st * 2.8).exp();
                let speed = 2.6 + accel * 2.8;
                self.player_pos.z += dt * speed;
                self.player_pos.y = 0.0;
                self.player_yaw_deg = 0.0;
                self.player_pitch_deg = -4.0 - accel * 3.0;
                self.run_bob_phase += dt * (8.5 + accel * 4.8);
                // La solicitud acorta distancia amenazadoramente por detrás
                self.job_pos = self.player_pos + Vec3::new(0.18 * (st * 2.1).sin(), 0.25, -5.6 + sp * 2.4);
                self.job_active = true;
                if self.audio_enabled {
                    self.footstep_timer -= dt;
                    if self.footstep_timer <= 0.0 {
                        if let Some(a) = &self.audio {
                            a.play_footstep_surface(audio::FootstepSurface::Concrete, true, 1.0);
                        }
                        self.footstep_timer = (0.31 - accel * 0.10).max(0.19);
                    }
                }
            } else if t < FALL_END_SECS {
                // Fase C: tropiezo en el borde -> caída libre acelerada -> impacto duro -> giro en el piso
                let p = ((t - SPRINT_END_SECS) / (FALL_END_SECS - SPRINT_END_SECS)).clamp(0.0, 1.0);
                if self.custom_dialogue_key.as_deref() != Some("dlg_trip_fall") {
                    self.set_dialogue(Some("dlg_trip_fall"), 2.8);
                }
                // La inercia te sigue arrastrando hacia adelante antes del golpe contra el asfalto
                let slide_speed = if p < 0.44 {
                    3.2 * (1.0 - p * 0.9)
                } else {
                    1.2 * (1.0 - ((p - 0.44) / 0.56).clamp(0.0, 1.0)).powi(2)
                };
                self.player_pos.z += dt * slide_speed;
                self.player_pos.y = 0.0;

                // Sonido de golpe seco exacto al impactar el asfalto
                if p >= 0.44 && !self.trip_thud_played {
                    self.trip_thud_played = true;
                    self.scare_flash = 0.28;
                    self.camera_fov_boost = 7.5;
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_knock(1.0);
                        }
                    }
                }

                // Gira boca arriba después del impacto para ver cómo se acerca la solicitud
                let turn_p = ((p - 0.42) / 0.58).clamp(0.0, 1.0);
                let turn_smooth = turn_p * turn_p * (3.0 - 2.0 * turn_p);
                self.player_yaw_deg = turn_smooth * 176.0;
                self.job_pos = self.player_pos + Vec3::new(0.08 * (1.0 - p), 0.34, -3.2 * (1.0 - p * 0.62));
                self.job_active = true;
            } else {
                // Fase D: tirado en el asfalto mientras la solicitud se abalanza directo hacia la cara
                let p = ((t - FALL_END_SECS) / (TRIP_CINEMATIC_SECS - FALL_END_SECS)).clamp(0.0, 1.0);
                let lunge = p * p;
                self.player_yaw_deg = 178.0;
                self.job_pos = self.player_pos + Vec3::new(0.0, 0.55 - lunge * 0.08, -1.24 * (1.0 - lunge * 0.76));
                self.job_active = true;
                self.scare_flash = lunge * 0.55;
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

        // Cinemática al entrar a Carnicería Chapala: camina al estante -> insulto -> reaparece solicitud
        if self.story.stage == StoryStage::ChapalaEnterCutscene {
            self.chapala_cutscene_timer += dt;
            self.running = false;
            self.active_prompt = None;
            let ch_meta = self
                .manifest
                .as_ref()
                .and_then(|m| m.city.as_ref())
                .and_then(|c| c.chapala.as_ref());
            let walk_target = ch_meta
                .map(|c| Vec3::from_array(c.walk_target))
                .unwrap_or(state::CHAPALA_WALK_TARGET);
            let shelf_pos = ch_meta
                .map(|c| Vec3::from_array(c.shelf_job_pos))
                .unwrap_or(state::CHAPALA_SHELF_JOB_POS);
            let chaser_spawn = ch_meta
                .map(|c| Vec3::from_array(c.chaser_spawn))
                .unwrap_or(state::CHAPALA_CHASER_SPAWN);

            // Camina suave hacia el estante durante los primeros 2.2 segundos
            let walk_k = (self.chapala_cutscene_timer / 2.2).clamp(0.0, 1.0);
            let smooth = walk_k * walk_k * (3.0 - 2.0 * walk_k);
            self.player_pos = self.chapala_walk_start_pos.lerp(walk_target, smooth);
            if walk_k < 1.0 {
                self.run_bob_phase += dt * 7.2;
            }
            let look_dir = (shelf_pos - (self.player_pos + Vec3::Y * self.eye_height)).normalize_or_zero();
            self.player_yaw_deg = look_dir.x.atan2(look_dir.z).to_degrees();
            self.player_pitch_deg = look_dir.y.clamp(-0.9, 0.9).asin().to_degrees();

            if self.chapala_cutscene_timer >= chapala::CHAPALA_INSULT_AT_SECS
                && !self.chapala_insult_shown
            {
                self.chapala_insult_shown = true;
                self.job_pos = chaser_spawn;
                self.job_active = true;
                self.scare_flash = 0.65;
                self.camera_fov_boost = 6.0;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_spade_scream();
                    }
                }
                self.set_dialogue(Some("dlg_chapala_insult"), 3.2);
            }

            if self.chapala_cutscene_timer >= chapala::CHAPALA_CUTSCENE_SECS {
                self.chapala_active = true;
                self.work_meter = 0.0;
                self.chapala_screamer_cooldown = 1.6;
                let spawns = self
                    .manifest
                    .as_ref()
                    .and_then(|m| m.city.as_ref())
                    .filter(|c| !c.patrol_spawns.is_empty())
                    .map(|c| c.patrol_spawns.clone())
                    .unwrap_or_else(chapala::default_patrol_spawns);
                self.roaming_jobs = chapala::RoamingJob::from_spawns(&spawns);
                let ev = StoryEvent::ChapalaCutsceneFinished;
                self.story.apply_event(ev);
                self.set_dialogue(Some("dlg_chapala_run"), 5.5);
                emitted.push(ev);
            }
            return emitted;
        }

        // Screamer de pie en toda la cara (NO tira al suelo; suma +5% ganas de chambear)
        if self.story.stage == StoryStage::ChapalaScreamer {
            self.chapala_screamer_timer = (self.chapala_screamer_timer - dt).max(0.0);
            self.running = false;
            self.active_prompt = None;
            self.scare_flash = (0.55 + (self.time_sec * 44.0).sin().abs() * 0.45).clamp(0.0, 1.0);
            if self.chapala_screamer_timer == 0.0 {
                // Empuja un poco al atacante para evitar bucles instantáneos
                if let Some(idx) = self.chapala_screamer_idx.take() {
                    if let Some(job) = self.roaming_jobs.get_mut(idx) {
                        job.pos = chapala::push_away_after_screamer(
                            job.pos,
                            self.player_pos,
                            &self.colliders,
                        );
                    }
                } else {
                    self.job_pos = chapala::push_away_after_screamer(
                        self.job_pos,
                        self.player_pos,
                        &self.colliders,
                    );
                }
                self.chapala_screamer_cooldown = chapala::CHAPALA_SCREAMER_COOLDOWN;
                let ev = if self.work_meter >= chapala::WORK_METER_MAX {
                    StoryEvent::WorkMeterDepleted
                } else {
                    StoryEvent::ChapalaScreamerEnded
                };
                self.story.apply_event(ev);
                if ev == StoryEvent::WorkMeterDepleted {
                    self.set_dialogue(Some("dlg_work_full"), 7.0);
                } else {
                    self.set_dialogue(Some("dlg_chapala_after_scream"), 3.2);
                }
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

        let target_sprint = if self.running && is_moving { 1.0 } else { 0.0 };
        let sprint_rate = if target_sprint > self.sprint_blend { 6.5 } else { 8.0 };
        self.sprint_blend += (target_sprint - self.sprint_blend) * (dt * sprint_rate).min(1.0);

        if is_moving {
            // Velocidad con rampa de aceleración suave entre caminar y correr
            let speed = self.walk_speed * (1.0 + 0.78 * self.sprint_blend);
            let mag = wish.clamp_length_max(1.0);
            let delta = mag * (speed * dt);
            let mut next =
                physics::move_with_sliding(self.player_pos, delta, self.player_radius, &self.colliders);
            if self.city_unlocked {
                if let Some(city) = self.manifest.as_ref().and_then(|m| m.city.as_ref()) {
                    next.x = next.x.clamp(city.bounds.min_x + 0.6, city.bounds.max_x - 0.6);
                    next.z = next.z.clamp(city.bounds.min_z + 0.6, city.bounds.max_z - 0.6);
                }
            }
            let target_y = physics::sample_floor_height(next, &self.walk_surfaces);
            let rate = if target_y > next.y { 28.0 } else { 18.0 };
            next.y += (target_y - next.y) * (dt * rate).min(1.0);
            self.player_pos = next;

            // Fase continua de zancada sincronizada con los pasos reales
            let cadence = (6.8 + self.sprint_blend * 4.6) * mag.length().clamp(0.35, 1.0);
            self.run_bob_phase += dt * cadence;

            if self.audio_enabled {
                self.footstep_timer -= dt;
                if self.footstep_timer <= 0.0 {
                    if let Some(a) = &self.audio {
                        let surface = physics::detect_surface(self.player_pos, self.city_unlocked);
                        let is_running = self.running || self.sprint_blend > 0.45;
                        a.play_footstep_surface(surface, is_running, 1.0);
                    }
                    self.footstep_timer = 0.46 - self.sprint_blend * 0.20;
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

        // Entrada automática al cruzar la puerta de Carnicería Chapala durante DreamCityRoam
        if self.story.stage == StoryStage::DreamCityRoam {
            let ch_meta = self
                .manifest
                .as_ref()
                .and_then(|m| m.city.as_ref())
                .and_then(|c| c.chapala.as_ref());
            if chapala::is_inside_trigger(self.player_pos, ch_meta) {
                if let Some(ev) = self.start_chapala_cutscene() {
                    emitted.push(ev);
                    return emitted;
                }
            }
        }

        // Persecución en ciudad tras Carnicería Chapala + barra "Ganas de chambear" (0..100%)
        if self.story.stage == StoryStage::ChapalaEscape {
            self.chapala_screamer_cooldown = (self.chapala_screamer_cooldown - dt).max(0.0);

            if self.job_active {
                self.job_pos = physics::advance_chaser(
                    self.job_pos,
                    self.player_pos,
                    chapala::CHASE_SPEED,
                    dt,
                    0.28,
                    &self.colliders,
                    &self.walk_surfaces,
                );
            }
            for job in &mut self.roaming_jobs {
                chapala::advance_roaming_job(
                    job,
                    self.player_pos,
                    dt,
                    &self.colliders,
                    &self.walk_surfaces,
                );
            }

            // Mirar cualquier solicitud visible sube +1% cada 3 segundos
            let eye = self.player_pos + Vec3::Y * self.eye_height;
            let yaw = self.player_yaw_deg.to_radians();
            let pitch = self.player_pitch_deg.to_radians();
            let fwd = Vec3::new(
                yaw.sin() * pitch.cos(),
                pitch.sin(),
                yaw.cos() * pitch.cos(),
            )
            .normalize_or_zero();
            let mut looking_at_any = false;
            if self.job_active
                && chapala::is_looking_at_job(
                    eye,
                    fwd,
                    self.job_pos + Vec3::Y * 1.1,
                    &self.colliders,
                )
            {
                looking_at_any = true;
            }
            if !looking_at_any
                && chapala::is_looking_at_job(eye, fwd, self.chapala_shelf_pos(), &self.colliders)
            {
                looking_at_any = true;
            }
            if !looking_at_any {
                for job in &self.roaming_jobs {
                    if chapala::is_looking_at_job(
                        eye,
                        fwd,
                        job.pos + Vec3::Y * 1.1,
                        &self.colliders,
                    ) {
                        looking_at_any = true;
                        break;
                    }
                }
            }
            if looking_at_any {
                let (next_val, full) =
                    chapala::add_work_meter(self.work_meter, dt * chapala::WORK_GAIN_PER_SEC);
                self.work_meter = next_val;
                if full {
                    self.running = false;
                    self.run_held = false;
                    self.run_pointer = None;
                    self.active_prompt = None;
                    let ev = StoryEvent::WorkMeterDepleted;
                    self.story.apply_event(ev);
                    self.set_dialogue(Some("dlg_work_full"), 7.0);
                    emitted.push(ev);
                    return emitted;
                }
            }

            // Captura -> screamer de pie en la cara (+5% ganas de chambear, sin caer al suelo)
            if self.chapala_screamer_cooldown <= 0.0 {
                let mut caught: Option<Option<usize>> = None;
                if self.job_active {
                    let d = Vec2::new(
                        self.player_pos.x - self.job_pos.x,
                        self.player_pos.z - self.job_pos.z,
                    )
                    .length();
                    if d < chapala::CATCH_RADIUS {
                        caught = Some(None);
                    }
                }
                if caught.is_none() {
                    for (i, job) in self.roaming_jobs.iter().enumerate() {
                        let d = Vec2::new(
                            self.player_pos.x - job.pos.x,
                            self.player_pos.z - job.pos.z,
                        )
                        .length();
                        if d < chapala::CATCH_RADIUS {
                            caught = Some(Some(i));
                            break;
                        }
                    }
                }
                if let Some(which) = caught {
                    let (next_val, full) =
                        chapala::add_work_meter(self.work_meter, chapala::SCREAMER_WORK_PENALTY);
                    self.work_meter = next_val;
                    self.chapala_screamer_idx = which;
                    self.chapala_screamer_timer = chapala::CHAPALA_SCREAMER_SECS;
                    self.running = false;
                    self.run_held = false;
                    self.run_pointer = None;
                    self.scare_flash = 1.0;
                    self.active_prompt = None;
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_spade_scream();
                        }
                    }
                    let ev = if full {
                        StoryEvent::WorkMeterDepleted
                    } else {
                        StoryEvent::ChapalaCaughtScreamer
                    };
                    self.story.apply_event(ev);
                    if full {
                        self.set_dialogue(Some("dlg_work_full"), 7.0);
                    } else {
                        self.set_dialogue(Some("dlg_jumpscare"), 1.5);
                    }
                    emitted.push(ev);
                    return emitted;
                }
            }
        }

        self.active_prompt = self.compute_nearest_interaction();
        emitted
    }
}

#[allow(dead_code)]
fn _keep_audio_import_used(_: Option<&audio::AudioEngine>) {}
