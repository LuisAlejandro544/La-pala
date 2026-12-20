//! Módulo principal de simulación (2 pisos, 3:33 AM): integra estado narrativo,
//! física de escaleras, interruptores de luz, linterna, audio real multicapa,
//! calidad gráfica (Patata..Max), filtros Vulkan 1.1 y controles táctiles sin estiramiento.

pub mod audio;
pub mod physics;
pub mod state;

use crate::assets::SceneManifest;
use crate::lua_ui::{LuaUiRuntime, UiKind};
use glam::{Vec2, Vec3};
pub use state::{GraphicsQuality, InteractTarget, PostFilters, ScreenId, StoryEvent, StoryStage};

pub fn screen_lua_name(screen: ScreenId) -> &'static str {
    match screen {
        ScreenId::Title => "title",
        ScreenId::Hud => "hud",
        ScreenId::Pause => "pause",
        ScreenId::Settings => "settings",
        ScreenId::Filters => "filters",
        ScreenId::Controls => "controls",
    }
}

/// Estado vivo de una partida en ejecución.
pub struct GameSimulation {
    pub screen: ScreenId,
    pub prev_screen: ScreenId,
    pub story: state::StoryState,
    pub player_pos: Vec3,
    pub player_yaw_deg: f32,
    pub player_pitch_deg: f32,
    pub player_radius: f32,
    pub eye_height: f32,
    pub walk_speed: f32,
    pub move_input: Vec2,
    pub joystick_offset: Vec2,
    pub sensitivity: f32,
    pub audio_enabled: bool,
    pub flashlight_on: bool,
    pub quality: GraphicsQuality,
    pub filters: PostFilters,
    pub bedroom_door_open: bool,
    pub front_door_open: bool,
    pub patio_door_open: bool,
    pub bedroom_door_yaw_deg: f32,
    pub front_door_yaw_deg: f32,
    pub patio_door_yaw_deg: f32,
    pub switch_states: Vec<bool>,
    pub spade_reveal_progress: f32,
    pub scare_flash: f32,
    pub camera_fov_boost: f32,
    pub time_sec: f32,
    pub knock_timer: f32,
    pub footstep_timer: f32,
    pub dialogue_timer: f32,
    pub custom_dialogue_key: Option<String>,
    pub colliders: Vec<physics::Aabb>,
    pub manifest: Option<SceneManifest>,
    pub backstep_timer: f32,
    pub backstep_dir: Vec3,
    pub active_prompt: Option<InteractTarget>,
    pub pending_events: Vec<StoryEvent>,
    pub last_aspect: f32,
    audio: Option<audio::AudioEngine>,
    joy_pointer: Option<i32>,
    look_pointer: Option<i32>,
    look_last: Vec2,
    slider_pointer: Option<i32>,
}

impl Default for GameSimulation {
    fn default() -> Self {
        Self::new()
    }
}

impl GameSimulation {
    pub fn new() -> Self {
        Self {
            screen: ScreenId::Title,
            prev_screen: ScreenId::Title,
            story: state::StoryState::new(),
            player_pos: Vec3::new(-2.55, 3.0, 2.25),
            player_yaw_deg: 122.0,
            player_pitch_deg: -5.0,
            player_radius: 0.28,
            eye_height: 1.60,
            walk_speed: 2.55,
            move_input: Vec2::ZERO,
            joystick_offset: Vec2::ZERO,
            sensitivity: 1.0,
            audio_enabled: true,
            flashlight_on: true,
            quality: GraphicsQuality::Medio,
            filters: PostFilters::default(),
            bedroom_door_open: false,
            front_door_open: false,
            patio_door_open: false,
            bedroom_door_yaw_deg: -90.0,
            front_door_yaw_deg: 0.0,
            patio_door_yaw_deg: 0.0,
            switch_states: Vec::new(),
            spade_reveal_progress: 0.0,
            scare_flash: 0.0,
            camera_fov_boost: 0.0,
            time_sec: 0.0,
            knock_timer: 0.5,
            footstep_timer: 0.0,
            dialogue_timer: 7.0,
            custom_dialogue_key: None,
            colliders: Vec::new(),
            manifest: None,
            backstep_timer: 0.0,
            backstep_dir: Vec3::ZERO,
            active_prompt: None,
            pending_events: Vec::new(),
            last_aspect: 16.0 / 9.0,
            audio: audio::AudioEngine::try_new(),
            joy_pointer: None,
            look_pointer: None,
            look_last: Vec2::ZERO,
            slider_pointer: None,
        }
    }

    pub fn set_audio_bank(&mut self, bank: audio::AudioBank) {
        if let Some(a) = self.audio.as_mut() {
            a.set_bank(bank);
            a.set_muted(!self.audio_enabled);
        }
    }

    /// Aplica posiciones, puertas, interruptores, superficies caminables y luces desde JSON.
    pub fn apply_manifest(&mut self, manifest: SceneManifest) {
        self.player_pos = Vec3::from_array(manifest.player.spawn);
        self.player_yaw_deg = manifest.player.yaw_deg;
        self.player_pitch_deg = manifest.player.pitch_deg;
        self.player_radius = manifest.player.radius;
        self.eye_height = manifest.player.eye_height;
        self.walk_speed = manifest.player.walk_speed;
        self.bedroom_door_yaw_deg = manifest.doors.bedroom.closed_yaw_deg;
        self.front_door_yaw_deg = manifest.doors.front.closed_yaw_deg;
        if let Some(patio) = &manifest.doors.patio {
            self.patio_door_yaw_deg = patio.closed_yaw_deg;
        }
        self.switch_states = manifest.switches.iter().map(|s| s.default_on).collect();
        self.colliders = manifest.colliders.clone();
        self.manifest = Some(manifest);
    }

    pub fn restart(&mut self) {
        self.story = state::StoryState::new();
        if let Some(m) = &self.manifest {
            self.player_pos = Vec3::from_array(m.player.spawn);
            self.player_yaw_deg = m.player.yaw_deg;
            self.player_pitch_deg = m.player.pitch_deg;
            self.bedroom_door_yaw_deg = m.doors.bedroom.closed_yaw_deg;
            self.front_door_yaw_deg = m.doors.front.closed_yaw_deg;
            if let Some(p) = &m.doors.patio {
                self.patio_door_yaw_deg = p.closed_yaw_deg;
            }
            self.switch_states = m.switches.iter().map(|s| s.default_on).collect();
        } else {
            self.player_pos = Vec3::new(-2.55, 3.0, 2.25);
            self.player_yaw_deg = 122.0;
            self.player_pitch_deg = -5.0;
            self.bedroom_door_yaw_deg = -90.0;
            self.front_door_yaw_deg = 0.0;
            self.patio_door_yaw_deg = 0.0;
            self.switch_states.iter_mut().for_each(|v| *v = false);
        }
        self.bedroom_door_open = false;
        self.front_door_open = false;
        self.patio_door_open = false;
        self.flashlight_on = true;
        self.spade_reveal_progress = 0.0;
        self.scare_flash = 0.0;
        self.camera_fov_boost = 0.0;
        self.backstep_timer = 0.0;
        self.knock_timer = 0.35;
        self.dialogue_timer = 7.0;
        self.custom_dialogue_key = None;
        self.move_input = Vec2::ZERO;
        self.joystick_offset = Vec2::ZERO;
        self.joy_pointer = None;
        self.look_pointer = None;
        self.active_prompt = None;
        self.screen = ScreenId::Hud;
    }

    pub fn is_switch_on(&self, id: &str) -> bool {
        let Some(m) = &self.manifest else {
            return false;
        };
        m.switches
            .iter()
            .position(|s| s.id == id)
            .and_then(|idx| self.switch_states.get(idx).copied())
            .unwrap_or(false)
    }

    pub fn is_visible(&self, cond: Option<&str>) -> bool {
        match cond {
            None => true,
            Some("can_interact") => self.active_prompt.is_some(),
            Some("carrying_box") => self.story.carrying_box,
            Some("spade_shock") => self.story.stage == StoryStage::SpadeShock,
            Some("has_dialogue") => self.dialogue_timer > 0.0,
            _ => true,
        }
    }

    pub fn execute_action(&mut self, action: &str) {
        match action {
            "start_game" => {
                if self.story.stage == StoryStage::WakeUpKnock && !self.bedroom_door_open {
                    self.dialogue_timer = 7.0;
                    self.custom_dialogue_key = None;
                    self.knock_timer = 0.20;
                }
                self.screen = ScreenId::Hud;
            }
            "open_pause" => {
                self.prev_screen = self.screen;
                self.screen = ScreenId::Pause;
                self.move_input = Vec2::ZERO;
                self.joystick_offset = Vec2::ZERO;
                self.joy_pointer = None;
                self.look_pointer = None;
            }
            "resume_game" => {
                self.screen = ScreenId::Hud;
            }
            "open_settings" => {
                if self.screen != ScreenId::Filters {
                    self.prev_screen = self.screen;
                }
                self.screen = ScreenId::Settings;
            }
            "open_filters" => {
                self.screen = ScreenId::Filters;
            }
            "open_controls" => {
                self.prev_screen = self.screen;
                self.screen = ScreenId::Controls;
            }
            "back_screen" => {
                let target = if self.prev_screen == self.screen || self.prev_screen == ScreenId::Filters {
                    ScreenId::Title
                } else {
                    self.prev_screen
                };
                self.screen = target;
            }
            "restart_game" => self.restart(),
            "go_title" => {
                self.screen = ScreenId::Title;
                self.move_input = Vec2::ZERO;
                self.joystick_offset = Vec2::ZERO;
                self.joy_pointer = None;
                self.look_pointer = None;
            }
            "toggle_audio" => {
                self.audio_enabled = !self.audio_enabled;
                if let Some(a) = &self.audio {
                    a.set_muted(!self.audio_enabled);
                }
            }
            "toggle_flashlight" => {
                self.flashlight_on = !self.flashlight_on;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_light_switch();
                    }
                }
            }
            "cycle_quality" => {
                self.quality = self.quality.next();
            }
            "toggle_filter_vhs" => {
                self.filters.vhs = !self.filters.vhs;
            }
            "toggle_filter_bloom" => {
                self.filters.bloom = !self.filters.bloom;
            }
            "toggle_filter_nv" => {
                self.filters.night_vision = !self.filters.night_vision;
            }
            "toggle_filter_cine" => {
                self.filters.cinematic = !self.filters.cinematic;
            }
            "noop_locked" => {
                // El filtro predeterminado Terror 3:33 no se puede desactivar.
            }
            "interact" => {
                if let Some(ev) = self.trigger_interact() {
                    self.pending_events.push(ev);
                }
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, dt: f32) -> Vec<StoryEvent> {
        self.time_sec += dt;
        let mut emitted = std::mem::take(&mut self.pending_events);

        // Decaimiento suave de flash de susto y zoom dramático
        self.scare_flash = (self.scare_flash - dt * 1.45).max(0.0);
        self.camera_fov_boost = (self.camera_fov_boost - dt * 14.0).max(0.0);

        // Animación suave de las 3 puertas
        let (bed_closed, bed_open, front_closed, front_open, patio_closed, patio_open) =
            if let Some(m) = &self.manifest {
                let (pc, po) = m
                    .doors
                    .patio
                    .as_ref()
                    .map(|p| (p.closed_yaw_deg, p.open_yaw_deg))
                    .unwrap_or((0.0, -98.0));
                (
                    m.doors.bedroom.closed_yaw_deg,
                    m.doors.bedroom.open_yaw_deg,
                    m.doors.front.closed_yaw_deg,
                    m.doors.front.open_yaw_deg,
                    pc,
                    po,
                )
            } else {
                (-90.0, 5.0, 0.0, 102.0, 0.0, -98.0)
            };

        let lerp_t = (dt * 4.2).min(1.0);
        self.bedroom_door_yaw_deg +=
            ((if self.bedroom_door_open { bed_open } else { bed_closed }) - self.bedroom_door_yaw_deg) * lerp_t;
        self.front_door_yaw_deg +=
            ((if self.front_door_open { front_open } else { front_closed }) - self.front_door_yaw_deg) * lerp_t;
        self.patio_door_yaw_deg +=
            ((if self.patio_door_open { patio_open } else { patio_closed }) - self.patio_door_yaw_deg) * lerp_t;

        if self.story.spade_revealed {
            self.spade_reveal_progress = (self.spade_reveal_progress + dt * 2.4).min(1.0);
        }

        if self.screen != ScreenId::Hud {
            return emitted;
        }

        if self.dialogue_timer > 0.0 {
            self.dialogue_timer = (self.dialogue_timer - dt).max(0.0);
            if self.dialogue_timer == 0.0 {
                self.custom_dialogue_key = None;
            }
        }

        // Golpes reales en la puerta principal con atenuación por distancia (se oyen lejos arriba y fuertes abajo)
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

        // Secuencia automática de susto: retrocede unos pasos al ver LA PALA
        if self.story.stage == StoryStage::SpadeShock && self.backstep_timer > 0.0 {
            let step_speed = 1.35;
            let proposed = self.player_pos + self.backstep_dir * (step_speed * dt);
            let mut next =
                physics::resolve_horizontal(proposed, self.player_radius, &self.colliders);
            if let Some(m) = &self.manifest {
                next.y = physics::sample_floor_height(next, &m.walk_surfaces);
            }
            self.player_pos = next;
            self.backstep_timer = (self.backstep_timer - dt).max(0.0);
            if self.backstep_timer == 0.0 {
                let ev = StoryEvent::BackstepFinished;
                self.story.apply_event(ev);
                self.dialogue_timer = 6.0;
                self.custom_dialogue_key = None;
                emitted.push(ev);
            }
            return emitted;
        }

        // Movimiento manual del jugador + escalera / altura de piso
        let yaw_rad = self.player_yaw_deg.to_radians();
        let forward = Vec3::new(yaw_rad.sin(), 0.0, yaw_rad.cos());
        let right = Vec3::new(-yaw_rad.cos(), 0.0, yaw_rad.sin());
        let wish = forward * self.move_input.y + right * self.move_input.x;
        if wish.length_squared() > 0.001 {
            let proposed =
                self.player_pos + wish.clamp_length_max(1.0) * (self.walk_speed * dt);
            let mut next =
                physics::resolve_horizontal(proposed, self.player_radius, &self.colliders);
            if let Some(m) = &self.manifest {
                let target_y = physics::sample_floor_height(next, &m.walk_surfaces);
                next.y += (target_y - next.y) * (dt * 12.0).min(1.0);
            }
            self.player_pos = next;

            // Pasos reales suaves al caminar
            if self.audio_enabled {
                self.footstep_timer -= dt;
                if self.footstep_timer <= 0.0 {
                    if let Some(a) = &self.audio {
                        a.play_footstep();
                    }
                    self.footstep_timer = 0.46;
                }
            }
        } else {
            self.footstep_timer = 0.12;
        }

        self.active_prompt = self.compute_nearest_interaction();
        emitted
    }

    fn compute_nearest_interaction(&self) -> Option<InteractTarget> {
        let p = self.player_pos + Vec3::Y * 0.9;
        let mut best: Option<(f32, InteractTarget)> = None;
        let mut consider = |dist_sq: f32, max_r: f32, target: InteractTarget| {
            if dist_sq <= max_r * max_r {
                if best.map(|(bd, _)| dist_sq < bd).unwrap_or(true) {
                    best = Some((dist_sq, target));
                }
            }
        };

        let (bed_pos, front_pos, patio_pos, box_pos, island_pos, pc_pos) =
            if let Some(m) = &self.manifest {
                (
                    Vec3::from_array(m.doors.bedroom.hinge) + Vec3::new(0.0, 1.0, 0.46),
                    Vec3::from_array(m.doors.front.hinge) + Vec3::new(0.46, 1.0, 0.0),
                    m.doors
                        .patio
                        .as_ref()
                        .map(|d| Vec3::from_array(d.hinge) + Vec3::new(0.46, 1.0, 0.0))
                        .unwrap_or(state::PATIO_DOOR_POS + Vec3::Y),
                    Vec3::from_array(m.props.box_porch.position) + Vec3::Y * 0.35,
                    Vec3::from_array(m.props.kitchen_drop_spot.position),
                    m.props
                        .gaming_pc
                        .as_ref()
                        .map(|pc| Vec3::from_array(pc.position))
                        .unwrap_or(state::GAMING_PC_POS + Vec3::Y),
                )
            } else {
                (
                    state::BEDROOM_DOOR_POS + Vec3::Y,
                    state::FRONT_DOOR_POS + Vec3::Y,
                    state::PATIO_DOOR_POS + Vec3::Y,
                    state::PORCH_BOX_POS + Vec3::Y * 0.35,
                    state::KITCHEN_ISLAND_POS + Vec3::Y * 0.88,
                    state::GAMING_PC_POS + Vec3::Y,
                )
            };

        // Prioridad: objetivo de historia cercano
        match self.story.stage {
            StoryStage::WakeUpKnock if !self.bedroom_door_open => {
                consider(state::StoryState::dist3_sq(p, bed_pos) - 0.15, 2.05, InteractTarget::BedroomDoor);
            }
            StoryStage::OpenFrontDoor if !self.front_door_open => {
                consider(state::StoryState::dist3_sq(p, front_pos) - 0.15, 2.15, InteractTarget::FrontDoor);
            }
            StoryStage::PickupBox => {
                consider(state::StoryState::dist3_sq(p, box_pos) - 0.20, 2.10, InteractTarget::PorchBox);
            }
            StoryStage::GoToKitchen => {
                consider(state::StoryState::dist3_sq(p, island_pos) - 0.20, 2.25, InteractTarget::KitchenIslandDrop);
            }
            StoryStage::OpenBoxReveal => {
                consider(state::StoryState::dist3_sq(p, island_pos) - 0.20, 2.25, InteractTarget::KitchenBoxOpen);
            }
            StoryStage::FreeRoam => {
                consider(state::StoryState::dist3_sq(p, bed_pos), 1.95, InteractTarget::BedroomDoor);
                consider(state::StoryState::dist3_sq(p, front_pos), 2.00, InteractTarget::FrontDoor);
                consider(state::StoryState::dist3_sq(p, island_pos), 1.95, InteractTarget::InspectSpade);
            }
            _ => {}
        }

        // Puerta al patio trasero disponible siempre al acercarse
        consider(state::StoryState::dist3_sq(p, patio_pos), 2.00, InteractTarget::PatioDoor);

        // PC gamer con comentarios ragebait
        consider(state::StoryState::dist3_sq(p, pc_pos), 1.65, InteractTarget::InspectPc);

        // Interruptores de luz disponibles en TODO momento (casa oscura a las 3:33 AM!)
        if let Some(m) = &self.manifest {
            for (idx, sw) in m.switches.iter().enumerate() {
                let spos = Vec3::from_array(sw.pos);
                consider(
                    state::StoryState::dist3_sq(p, spos) - 0.08,
                    sw.radius,
                    InteractTarget::LightSwitch(idx),
                );
            }
        }

        best.map(|(_, t)| t)
    }

    pub fn trigger_interact(&mut self) -> Option<StoryEvent> {
        let target = self.active_prompt?;
        match target {
            InteractTarget::LightSwitch(idx) => {
                if let Some(st) = self.switch_states.get_mut(idx) {
                    *st = !*st;
                    self.custom_dialogue_key = Some(
                        if *st { "dlg_light_on" } else { "dlg_light_off" }.to_string(),
                    );
                    self.dialogue_timer = 2.6;
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_light_switch();
                        }
                    }
                }
                return None;
            }
            InteractTarget::PatioDoor => {
                self.patio_door_open = !self.patio_door_open;
                self.custom_dialogue_key = Some("dlg_door_toggle".to_string());
                self.dialogue_timer = 2.8;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                return None;
            }
            InteractTarget::InspectPc => {
                self.custom_dialogue_key = Some("dlg_pc_bait".to_string());
                self.dialogue_timer = 4.2;
                return None;
            }
            InteractTarget::InspectSpade => {
                self.custom_dialogue_key = Some("dlg_spade_again".to_string());
                self.dialogue_timer = 3.8;
                return None;
            }
            InteractTarget::BedroomDoor => {
                if self.story.stage == StoryStage::FreeRoam {
                    self.bedroom_door_open = !self.bedroom_door_open;
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_creak();
                        }
                    }
                    return None;
                }
                self.bedroom_door_open = true;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                if self.story.apply_event(StoryEvent::BedroomDoorOpened) {
                    self.custom_dialogue_key = None;
                    self.dialogue_timer = 6.0;
                    return Some(StoryEvent::BedroomDoorOpened);
                }
                return None;
            }
            InteractTarget::FrontDoor => {
                if self.story.stage == StoryStage::FreeRoam {
                    self.front_door_open = !self.front_door_open;
                    if self.audio_enabled {
                        if let Some(a) = &self.audio {
                            a.play_door_creak();
                        }
                    }
                    return None;
                }
                self.front_door_open = true;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_door_creak();
                    }
                }
                if self.story.apply_event(StoryEvent::FrontDoorOpened) {
                    self.custom_dialogue_key = None;
                    self.dialogue_timer = 6.0;
                    return Some(StoryEvent::FrontDoorOpened);
                }
                return None;
            }
            InteractTarget::PorchBox => {
                if self.story.apply_event(StoryEvent::BoxPickedUp) {
                    self.custom_dialogue_key = None;
                    self.dialogue_timer = 6.0;
                    return Some(StoryEvent::BoxPickedUp);
                }
                return None;
            }
            InteractTarget::KitchenIslandDrop => {
                if self.story.apply_event(StoryEvent::BoxPlacedKitchen) {
                    self.custom_dialogue_key = None;
                    self.dialogue_timer = 4.5;
                    return Some(StoryEvent::BoxPlacedKitchen);
                }
                return None;
            }
            InteractTarget::KitchenBoxOpen => {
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
                self.backstep_timer = 0.95;
                self.scare_flash = 1.0;
                self.camera_fov_boost = 14.0;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_spade_scream();
                    }
                }
                if self.story.apply_event(StoryEvent::BoxOpened) {
                    self.custom_dialogue_key = None;
                    self.dialogue_timer = 6.0;
                    return Some(StoryEvent::BoxOpened);
                }
                return None;
            }
        }
    }

    #[cfg(target_os = "android")]
    pub fn handle_android_input(
        &mut self,
        event: &android_activity::input::InputEvent,
        ui: &LuaUiRuntime,
        viewport_w: f32,
        viewport_h: f32,
    ) {
        use android_activity::input::{InputEvent, MotionAction};

        let InputEvent::MotionEvent(motion) = event else {
            return;
        };
        let w = viewport_w.max(1.0);
        let h = viewport_h.max(1.0);
        self.last_aspect = w / h;
        let action = motion.action();

        match action {
            MotionAction::Down | MotionAction::PointerDown => {
                let idx = motion.pointer_index();
                let ptr = motion.pointer_at_index(idx);
                let pid = ptr.pointer_id();
                let nx = (ptr.x() / w).clamp(0.0, 1.0);
                let ny = (ptr.y() / h).clamp(0.0, 1.0);

                if let Some(action_name) = self.hit_test_ui(ui, nx, ny) {
                    if action_name == "set_sensitivity" {
                        self.slider_pointer = Some(pid);
                        self.update_sensitivity_slider(ui, nx);
                    } else {
                        self.execute_action(&action_name);
                    }
                    return;
                }

                if self.screen == ScreenId::Hud {
                    if nx < 0.42 && self.joy_pointer.is_none() {
                        self.joy_pointer = Some(pid);
                        self.update_joystick(nx, ny);
                    } else if self.look_pointer.is_none() {
                        self.look_pointer = Some(pid);
                        self.look_last = Vec2::new(nx, ny);
                    }
                }
            }
            MotionAction::Move => {
                for ptr in motion.pointers() {
                    let pid = ptr.pointer_id();
                    let nx = (ptr.x() / w).clamp(0.0, 1.0);
                    let ny = (ptr.y() / h).clamp(0.0, 1.0);
                    if self.slider_pointer == Some(pid) {
                        self.update_sensitivity_slider(ui, nx);
                    } else if self.joy_pointer == Some(pid) {
                        self.update_joystick(nx, ny);
                    } else if self.look_pointer == Some(pid) {
                        let delta = Vec2::new(nx, ny) - self.look_last;
                        self.look_last = Vec2::new(nx, ny);
                        let sens = 195.0 * self.sensitivity;
                        self.player_yaw_deg -= delta.x * sens;
                        self.player_pitch_deg =
                            (self.player_pitch_deg - delta.y * sens * 0.72).clamp(-70.0, 70.0);
                    }
                }
            }
            MotionAction::Up | MotionAction::PointerUp | MotionAction::Cancel => {
                let idx = motion.pointer_index();
                let pid = if action == MotionAction::Cancel {
                    None
                } else {
                    Some(motion.pointer_at_index(idx).pointer_id())
                };
                if pid.is_none() || self.joy_pointer == pid {
                    self.joy_pointer = None;
                    self.move_input = Vec2::ZERO;
                    self.joystick_offset = Vec2::ZERO;
                }
                if pid.is_none() || self.look_pointer == pid {
                    self.look_pointer = None;
                }
                if pid.is_none() || self.slider_pointer == pid {
                    self.slider_pointer = None;
                }
            }
            _ => {}
        }
    }

    #[cfg(target_os = "android")]
    fn update_joystick(&mut self, nx: f32, ny: f32) {
        let center = Vec2::new(0.13, 0.74);
        let aspect = self.last_aspect.max(0.5);
        // Corrige el radio en espacio cuadrado para que el joystick sea 100% circular
        let max_r_y = 0.095;
        let dx_sq = (nx - center.x) * aspect;
        let dy_sq = ny - center.y;
        let diff = Vec2::new(dx_sq, dy_sq);
        let len = diff.length();
        let clamped = if len > max_r_y { diff / len * max_r_y } else { diff };
        self.joystick_offset = Vec2::new(clamped.x / aspect, clamped.y);
        self.move_input = Vec2::new(clamped.x / max_r_y, -clamped.y / max_r_y);
    }

    #[cfg(target_os = "android")]
    fn update_sensitivity_slider(&mut self, ui: &LuaUiRuntime, nx: f32) {
        if let Some(scr) = ui.screens.get("settings") {
            if let Some(el) = scr.elements.iter().find(|e| e.kind == UiKind::Slider) {
                let left = el.x - el.w * 0.5;
                let t = ((nx - left) / el.w.max(0.01)).clamp(0.0, 1.0);
                self.sensitivity = el.min + (el.max - el.min) * t;
            }
        }
    }

    #[cfg(target_os = "android")]
    fn hit_test_ui(&self, ui: &LuaUiRuntime, nx: f32, ny: f32) -> Option<String> {
        let scr_name = screen_lua_name(self.screen);
        let scr = ui.screens.get(scr_name)?;
        let aspect = self.last_aspect.max(0.5);
        for el in scr.elements.iter().rev() {
            if !matches!(el.kind, UiKind::Button | UiKind::Toggle | UiKind::Slider) {
                continue;
            }
            if !self.is_visible(el.visible_if.as_deref()) {
                continue;
            }
            let draw_w = if el.keep_aspect {
                let svg_aspect = el
                    .svg
                    .as_deref()
                    .and_then(|s| ui.svg_textures.get(&crate::lua_ui::normalize_asset_key(s)))
                    .map(|t| (t.width.max(1) as f32) / (t.height.max(1) as f32))
                    .unwrap_or(1.0);
                (el.h * svg_aspect / aspect).min(el.w.max(0.05) * 1.4)
            } else {
                el.w
            };
            let half_w = draw_w * 0.56;
            let half_h = el.h * 0.56;
            if (nx - el.x).abs() <= half_w && (ny - el.y).abs() <= half_h {
                return el.action.clone();
            }
        }
        None
    }
}
