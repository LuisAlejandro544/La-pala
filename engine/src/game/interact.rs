//! Detección del objeto interactuable más cercano y ejecución de interacciones
//! (puertas, puerta del ático, interruptores, armarios, caja, pala, teléfono,
//! ventanas de escape y puntos de interés de la ciudad de pesadilla).

use super::{physics, state, GameSimulation, InteractTarget, StoryEvent, StoryStage};
use glam::{Vec2, Vec3};

impl GameSimulation {
    pub(crate) fn compute_nearest_interaction(&self) -> Option<InteractTarget> {
        if self.story.stage == StoryStage::HangUpCall {
            return Some(InteractTarget::HangUpPhone);
        }
        if matches!(
            self.story.stage,
            StoryStage::WindowTripCinematic
                | StoryStage::NightmareJumpscare
                | StoryStage::ChapalaEnterCutscene
                | StoryStage::ChapalaScreamer
        ) {
            return None;
        }
        if self.sitting_on_chair {
            return Some(InteractTarget::GamingChair);
        }

        let eye = self.player_pos + Vec3::Y * self.eye_height;
        let yaw = self.player_yaw_deg.to_radians();
        let pitch = self.player_pitch_deg.to_radians();
        let cam_forward = Vec3::new(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        )
        .normalize_or_zero();

        let mut best: Option<(f32, InteractTarget)> = None;
        // Selección precisa por retícula + oclusión física (sin zona ciega por proximidad).
        let mut consider_ex = |target_pos: Vec3,
                               max_r: f32,
                               bonus: f32,
                               min_dot: f32,
                               max_perp: f32,
                               los_tol: f32,
                               target: InteractTarget| {
            let offset = target_pos - eye;
            let dist = offset.length();
            if dist > max_r || dist <= 0.05 {
                return;
            }
            let along = offset.dot(cam_forward);
            if along <= 0.0 {
                return;
            }
            let dot = along / dist;
            if dot < min_dot {
                return;
            }
            let perp = (offset - cam_forward * along).length();
            if perp > max_perp {
                return;
            }
            if !physics::is_line_of_sight_clear(eye, target_pos, &self.colliders, los_tol) {
                return;
            }
            let score = (1.0 - dot) * 6.0 + perp * 1.4 + dist * 0.28 - bonus;
            if best.map(|(bs, _)| score < bs).unwrap_or(true) {
                best = Some((score, target));
            }
        };
        let mut consider = |target_pos: Vec3, max_r: f32, bonus: f32, target: InteractTarget| {
            match target {
                // Interruptores en pared: requieren apuntar con precisión
                InteractTarget::LightSwitch(_) => {
                    consider_ex(target_pos, max_r, bonus, 0.90, 0.36, 0.10, target);
                }
                // Celular apoyado sobre el colchón junto a la almohada
                InteractTarget::BedroomPhone => {
                    consider_ex(target_pos + Vec3::Y * 0.08, max_r, bonus, 0.80, 0.52, 0.28, target);
                }
                // Monitor PC situado sobre el escritorio (evita que el borde frontal del mueble lo tape)
                InteractTarget::InspectPc => {
                    consider_ex(target_pos, max_r, bonus, 0.78, 0.65, 0.40, target);
                }
                // Puertas, ventanas y muebles grandes: tolerancia cómoda sobre su silueta
                _ => {
                    consider_ex(target_pos, max_r, bonus, 0.72, 0.75, 0.22, target);
                }
            }
        };

        let (bed_pos, front_pos, patio_pos, attic_pos, attic_r, box_pos, island_pos, pc_pos, chair_pos, chair_r) =
            if let Some(m) = &self.manifest {
                let (cpos, cr) = m
                    .props
                    .gaming_chair
                    .as_ref()
                    .map(|c| (Vec3::from_array(c.position), c.interact_radius))
                    .unwrap_or((state::GAMING_CHAIR_POS, 1.65));
                let (apos, ar) = m
                    .props
                    .attic_hatch
                    .as_ref()
                    .map(|a| (Vec3::from_array(a.position), a.interact_radius))
                    .unwrap_or((state::ATTIC_HATCH_POS, 1.95));
                (
                    Vec3::from_array(m.doors.bedroom.hinge) + Vec3::new(0.0, 1.0, 0.46),
                    Vec3::from_array(m.doors.front.hinge) + Vec3::new(0.46, 1.0, 0.0),
                    m.doors
                        .patio
                        .as_ref()
                        .map(|d| Vec3::from_array(d.hinge) + Vec3::new(0.46, 1.0, 0.0))
                        .unwrap_or(state::PATIO_DOOR_POS + Vec3::Y),
                    apos,
                    ar,
                    Vec3::from_array(m.props.box_porch.position) + Vec3::Y * 0.35,
                    Vec3::from_array(m.props.kitchen_drop_spot.position),
                    m.props
                        .gaming_pc
                        .as_ref()
                        .map(|pc| Vec3::from_array(pc.position))
                        .unwrap_or(state::GAMING_PC_POS + Vec3::Y),
                    cpos,
                    cr,
                )
            } else {
                (
                    state::BEDROOM_DOOR_POS + Vec3::Y,
                    state::FRONT_DOOR_POS + Vec3::Y,
                    state::PATIO_DOOR_POS + Vec3::Y,
                    state::ATTIC_HATCH_POS,
                    1.95,
                    state::PORCH_BOX_POS + Vec3::Y * 0.35,
                    state::KITCHEN_ISLAND_POS + Vec3::Y * 0.88,
                    state::GAMING_PC_POS + Vec3::Y,
                    state::GAMING_CHAIR_POS,
                    1.65,
                )
            };

        match self.story.stage {
            StoryStage::WakeUpKnock if !self.bedroom_door_open => {
                consider(bed_pos, 2.05, 0.25, InteractTarget::BedroomDoor);
            }
            StoryStage::OpenFrontDoor if !self.front_door_open => {
                consider(front_pos, 2.15, 0.25, InteractTarget::FrontDoor);
            }
            StoryStage::PickupBox => {
                consider(box_pos, 2.10, 0.30, InteractTarget::PorchBox);
            }
            StoryStage::GoToKitchen => {
                consider(island_pos, 2.25, 0.30, InteractTarget::KitchenIslandDrop);
            }
            StoryStage::OpenBoxReveal => {
                consider(island_pos, 2.25, 0.30, InteractTarget::KitchenBoxOpen);
            }
            StoryStage::PhoneRinging => {
                let (phone_pos, phone_r) = self
                    .manifest
                    .as_ref()
                    .and_then(|m| m.props.phone_spot.as_ref())
                    .map(|ps| (Vec3::from_array(ps.position), ps.interact_radius))
                    .unwrap_or((state::PHONE_SPOT_POS, 2.05));
                consider(phone_pos, phone_r + 0.35, 0.45, InteractTarget::BedroomPhone);
            }
            StoryStage::CloseFrontDoor => {
                consider(front_pos, 2.45, 0.45, InteractTarget::FrontDoor);
            }
            StoryStage::EscapeWindow => {
                if let Some(m) = &self.manifest {
                    if !m.props.escape_windows.is_empty() {
                        for (idx, win) in m.props.escape_windows.iter().enumerate() {
                            consider(
                                Vec3::from_array(win.position),
                                win.radius + 0.25,
                                0.45,
                                InteractTarget::EscapeWindow(idx),
                            );
                        }
                    } else {
                        consider(Vec3::new(-4.35, 1.25, 0.65), 2.25, 0.45, InteractTarget::EscapeWindow(0));
                        consider(Vec3::new(-4.35, 4.25, 1.65), 2.25, 0.45, InteractTarget::EscapeWindow(1));
                    }
                } else {
                    consider(Vec3::new(-4.35, 1.25, 0.65), 2.25, 0.45, InteractTarget::EscapeWindow(0));
                    consider(Vec3::new(-4.35, 4.25, 1.65), 2.25, 0.45, InteractTarget::EscapeWindow(1));
                }
            }
            StoryStage::FreeRoam | StoryStage::DreamCityRoam | StoryStage::ChapalaEscape => {
                consider(bed_pos, 1.95, 0.0, InteractTarget::BedroomDoor);
                consider(front_pos, 2.05, 0.05, InteractTarget::FrontDoor);
                consider(island_pos, 1.95, 0.0, InteractTarget::InspectSpade);
            }
            _ => {}
        }

        // Puerta al patio trasero y puerta del ático disponibles al explorar
        consider(patio_pos, 2.00, 0.0, InteractTarget::PatioDoor);
        consider(attic_pos, attic_r, 0.12, InteractTarget::AtticHatch);

        // PC gamer y silla gamer
        consider(pc_pos, 1.75, 0.05, InteractTarget::InspectPc);
        if !self.story.carrying_box {
            consider(chair_pos, chair_r, 0.08, InteractTarget::GamingChair);
        }

        if let Some(m) = &self.manifest {
            for (idx, ward) in m.props.wardrobes.iter().enumerate() {
                consider(
                    Vec3::from_array(ward.position),
                    ward.interact_radius,
                    0.05,
                    InteractTarget::Wardrobe(idx),
                );
            }
            for (idx, sw) in m.switches.iter().enumerate() {
                consider(
                    Vec3::from_array(sw.pos),
                    sw.radius,
                    0.12,
                    InteractTarget::LightSwitch(idx),
                );
            }
            if self.city_unlocked {
                if let Some(city) = &m.city {
                    for (idx, poi) in city.pois.iter().enumerate() {
                        consider(
                            Vec3::from_array(poi.position),
                            poi.radius,
                            0.08,
                            InteractTarget::CityPoi(idx),
                        );
                    }
                }
            }
        }

        best.map(|(_, t)| t)
    }

    pub fn trigger_interact(&mut self) -> Option<StoryEvent> {
        let target = self.active_prompt?;
        match target {
            InteractTarget::GamingChair => {
                if self.sitting_on_chair {
                    self.sitting_on_chair = false;
                    self.player_pos = self.saved_stand_pos;
                    self.set_dialogue(Some("dlg_stand_chair"), 3.2);
                } else {
                    self.saved_stand_pos = self.player_pos;
                    let (seat_eye, yaw) = self
                        .manifest
                        .as_ref()
                        .and_then(|m| m.props.gaming_chair.as_ref())
                        .map(|c| (Vec3::from_array(c.seat_eye_pos), c.yaw_deg))
                        .unwrap_or((state::GAMING_CHAIR_EYE_POS, 172.0));
                    self.player_pos.x = seat_eye.x;
                    self.player_pos.z = seat_eye.z;
                    self.player_yaw_deg = yaw;
                    self.player_pitch_deg = -4.0;
                    self.sitting_on_chair = true;
                    self.move_input = Vec2::ZERO;
                    self.joystick_offset = Vec2::ZERO;
                    self.joy_pointer = None;
                    self.running = false;
                    self.run_held = false;
                    self.run_pointer = None;
                    self.set_dialogue(Some("dlg_sit_chair"), 5.5);
                }
                None
            }
            InteractTarget::AtticHatch => {
                self.attic_hatch_open = !self.attic_hatch_open;
                self.rebuild_world_collision();
                self.set_dialogue(
                    Some(if self.attic_hatch_open {
                        "dlg_attic_open"
                    } else {
                        "dlg_attic_close"
                    }),
                    4.2,
                );
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                None
            }
            InteractTarget::Wardrobe(idx) => {
                let toggled = self.wardrobe_open.get_mut(idx).map(|open| {
                    *open = !*open;
                    *open
                });
                if let Some(is_open) = toggled {
                    self.set_dialogue(
                        Some(if is_open { "dlg_wardrobe_open" } else { "dlg_wardrobe_close" }),
                        3.5,
                    );
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_creak();
                        }
                    }
                }
                None
            }
            InteractTarget::LightSwitch(idx) => {
                if self.power_out {
                    self.set_dialogue(Some("dlg_power_out"), 3.0);
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_light_switch();
                        }
                    }
                    return None;
                }
                let toggled = self.switch_states.get_mut(idx).map(|st| {
                    *st = !*st;
                    *st
                });
                if let Some(is_on) = toggled {
                    self.set_dialogue(
                        Some(if is_on { "dlg_light_on" } else { "dlg_light_off" }),
                        2.8,
                    );
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_light_switch();
                        }
                    }
                }
                None
            }
            InteractTarget::PatioDoor => {
                self.patio_door_open = !self.patio_door_open;
                self.rebuild_world_collision();
                self.set_dialogue(Some("dlg_door_toggle"), 2.8);
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                None
            }
            InteractTarget::CityPoi(idx) => {
                let (poi_id, dkey) = self
                    .manifest
                    .as_ref()
                    .and_then(|m| m.city.as_ref())
                    .and_then(|c| c.pois.get(idx))
                    .map(|p| (p.id.clone(), p.dialogue_key.clone()))
                    .unwrap_or_default();
                if poi_id == "carniceria_chapala" && self.story.stage == StoryStage::DreamCityRoam {
                    return self.start_chapala_cutscene();
                }
                if !dkey.is_empty() {
                    self.set_dialogue(Some(&dkey), 5.2);
                }
                None
            }
            InteractTarget::InspectPc => {
                self.set_dialogue(Some("dlg_pc_bait"), 4.8);
                None
            }
            InteractTarget::InspectSpade => {
                self.set_dialogue(Some("dlg_spade_again"), 3.8);
                None
            }
            InteractTarget::BedroomDoor => {
                if matches!(
                    self.story.stage,
                    StoryStage::FreeRoam | StoryStage::DreamCityRoam | StoryStage::EscapeWindow
                ) {
                    self.bedroom_door_open = !self.bedroom_door_open;
                    self.rebuild_world_collision();
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_creak();
                        }
                    }
                    return None;
                }
                self.bedroom_door_open = true;
                self.rebuild_world_collision();
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                if self.story.apply_event(StoryEvent::BedroomDoorOpened) {
                    self.set_dialogue(None, 6.0);
                    return Some(StoryEvent::BedroomDoorOpened);
                }
                None
            }
            InteractTarget::FrontDoor => {
                if self.story.stage == StoryStage::CloseFrontDoor {
                    self.front_door_open = false;
                    self.rebuild_world_collision();
                    self.door_close_timer = 1.9;
                    self.shovel_approach_progress = self.shovel_approach_progress.max(0.45);
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_creak();
                            a.play_spade_scream();
                        }
                    }
                    if self.story.apply_event(StoryEvent::FrontDoorSlamStarted) {
                        self.set_dialogue(None, 3.5);
                        return Some(StoryEvent::FrontDoorSlamStarted);
                    }
                    return None;
                }
                if matches!(self.story.stage, StoryStage::FreeRoam | StoryStage::DreamCityRoam) {
                    self.front_door_open = !self.front_door_open;
                    self.rebuild_world_collision();
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_creak();
                        }
                    }
                    return None;
                }
                self.front_door_open = true;
                self.rebuild_world_collision();
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                if self.story.apply_event(StoryEvent::FrontDoorOpened) {
                    self.set_dialogue(None, 6.0);
                    return Some(StoryEvent::FrontDoorOpened);
                }
                None
            }
            InteractTarget::PorchBox => {
                if self.story.apply_event(StoryEvent::BoxPickedUp) {
                    self.set_dialogue(None, 6.0);
                    return Some(StoryEvent::BoxPickedUp);
                }
                None
            }
            InteractTarget::KitchenIslandDrop => {
                if self.story.apply_event(StoryEvent::BoxPlacedKitchen) {
                    self.set_dialogue(None, 4.5);
                    return Some(StoryEvent::BoxPlacedKitchen);
                }
                None
            }
            InteractTarget::KitchenBoxOpen => {
                self.sitting_on_chair = false;
                let island = self
                    .manifest
                    .as_ref()
                    .map(|m| Vec3::from_array(m.props.kitchen_drop_spot.position))
                    .unwrap_or(state::KITCHEN_ISLAND_POS);
                let away = (self.player_pos - island).normalize_or_zero();
                self.backstep_dir = if away.length_squared() > 0.1 {
                    Vec3::new(away.x, 0.0, away.z).normalize()
                } else {
                    Vec3::new(-1.0, 0.0, 0.0)
                };
                self.spade_zoom_timer = 2.4;
                self.backstep_timer = 1.0;
                self.scare_flash = 1.0;
                self.camera_fov_boost = 0.0;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_spade_scream();
                    }
                }
                if self.story.apply_event(StoryEvent::BoxOpened) {
                    self.set_dialogue(None, 6.0);
                    return Some(StoryEvent::BoxOpened);
                }
                None
            }
            InteractTarget::BedroomPhone => {
                self.sitting_on_chair = false;
                self.holding_phone = true;
                self.call_active = true;
                self.flashlight_on = false;
                self.flashlight_available = false;
                self.move_input = Vec2::ZERO;
                self.joystick_offset = Vec2::ZERO;
                self.joy_pointer = None;
                self.running = false;
                self.run_held = false;
                self.run_pointer = None;
                if self.story.apply_event(StoryEvent::PhonePickedUp) {
                    self.set_dialogue(None, 7.0);
                    return Some(StoryEvent::PhonePickedUp);
                }
                None
            }
            InteractTarget::HangUpPhone => {
                self.call_active = false;
                self.flashlight_on = false;
                self.flashlight_available = false;
                self.shovel_approach_progress = 0.15;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_light_switch();
                    }
                }
                if self.story.apply_event(StoryEvent::CallHungUp) {
                    self.set_dialogue(None, 7.0);
                    return Some(StoryEvent::CallHungUp);
                }
                None
            }
            InteractTarget::EscapeWindow(idx) => {
                // Inicia la animación física de abrir la ventana y saltar -> correr -> tropezar -> jumpscare -> ciudad
                self.sitting_on_chair = false;
                self.window_open = Some(idx);
                self.window_open_progress = 0.0;
                self.window_start_pos = self.player_pos;
                self.window_start_yaw_deg = self.player_yaw_deg;
                self.window_start_pitch_deg = self.player_pitch_deg;
                self.trip_timer = 0.0;
                self.vault_thud_played = false;
                self.trip_thud_played = false;
                self.city_unlocked = true;
                self.rebuild_world_collision();
                self.job_pos = Vec3::new(-10.6, 0.25, -0.8);
                self.job_active = true;
                self.move_input = Vec2::ZERO;
                self.joystick_offset = Vec2::ZERO;
                self.joy_pointer = None;
                self.running = false;
                self.run_held = false;
                self.run_pointer = None;
                self.sprint_blend = 0.0;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                if self.story.apply_event(StoryEvent::WindowEscaped) {
                    self.set_dialogue(Some("dlg_window_open"), 3.0);
                    return Some(StoryEvent::WindowEscaped);
                }
                None
            }
        }
    }
}
