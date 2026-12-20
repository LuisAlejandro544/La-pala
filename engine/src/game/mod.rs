//! Módulo principal de simulación: integra estado narrativo, colisiones, audio y controles táctiles.

pub mod audio;
pub mod physics;
pub mod state;

use crate::assets::SceneManifest;
use crate::lua_ui::{LuaUiRuntime, UiKind};
use glam::{Vec2, Vec3};
pub use state::{InteractTarget, ScreenId, StoryEvent, StoryStage};

pub fn screen_lua_name(screen: ScreenId) -> &'static str {
    match screen {
        ScreenId::Title => "title",
        ScreenId::Hud => "hud",
        ScreenId::Pause => "pause",
        ScreenId::Settings => "settings",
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
    pub bedroom_door_open: bool,
    pub front_door_open: bool,
    pub bedroom_door_yaw_deg: f32,
    pub front_door_yaw_deg: f32,
    pub spade_reveal_progress: f32,
    pub time_sec: f32,
    pub knock_timer: f32,
    pub dialogue_timer: f32,
    pub colliders: Vec<physics::Aabb>,
    pub manifest: Option<SceneManifest>,
    pub backstep_timer: f32,
    pub backstep_dir: Vec3,
    pub active_prompt: Option<InteractTarget>,
    pub pending_events: Vec<StoryEvent>,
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
            player_pos: Vec3::new(-2.15, 0.0, 1.52),
            player_yaw_deg: 90.0,
            player_pitch_deg: -4.0,
            player_radius: 0.28,
            eye_height: 1.62,
            walk_speed: 2.4,
            move_input: Vec2::ZERO,
            joystick_offset: Vec2::ZERO,
            sensitivity: 1.0,
            audio_enabled: true,
            bedroom_door_open: false,
            front_door_open: false,
            bedroom_door_yaw_deg: -90.0,
            front_door_yaw_deg: 0.0,
            spade_reveal_progress: 0.0,
            time_sec: 0.0,
            knock_timer: 0.6,
            dialogue_timer: 6.5,
            colliders: Vec::new(),
            manifest: None,
            backstep_timer: 0.0,
            backstep_dir: Vec3::ZERO,
            active_prompt: None,
            pending_events: Vec::new(),
            audio: audio::AudioEngine::try_new(),
            joy_pointer: None,
            look_pointer: None,
            look_last: Vec2::ZERO,
            slider_pointer: None,
        }
    }

    /// Aplica posiciones, ángulos de puertas, luces y colisionadores desde `scene_manifest.json`.
    pub fn apply_manifest(&mut self, manifest: SceneManifest) {
        self.player_pos = Vec3::from_array(manifest.player.spawn);
        self.player_yaw_deg = manifest.player.yaw_deg;
        self.player_pitch_deg = manifest.player.pitch_deg;
        self.player_radius = manifest.player.radius;
        self.eye_height = manifest.player.eye_height;
        self.walk_speed = manifest.player.walk_speed;
        self.bedroom_door_yaw_deg = manifest.doors.bedroom.closed_yaw_deg;
        self.front_door_yaw_deg = manifest.doors.front.closed_yaw_deg;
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
        } else {
            self.player_pos = Vec3::new(-2.15, 0.0, 1.52);
            self.player_yaw_deg = 90.0;
            self.player_pitch_deg = -4.0;
            self.bedroom_door_yaw_deg = -90.0;
            self.front_door_yaw_deg = 0.0;
        }
        self.bedroom_door_open = false;
        self.front_door_open = false;
        self.spade_reveal_progress = 0.0;
        self.backstep_timer = 0.0;
        self.knock_timer = 0.4;
        self.dialogue_timer = 6.5;
        self.move_input = Vec2::ZERO;
        self.joystick_offset = Vec2::ZERO;
        self.joy_pointer = None;
        self.look_pointer = None;
        self.active_prompt = None;
        self.screen = ScreenId::Hud;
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
                    self.dialogue_timer = 6.5;
                    self.knock_timer = 0.25;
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
                self.prev_screen = self.screen;
                self.screen = ScreenId::Settings;
            }
            "open_controls" => {
                self.prev_screen = self.screen;
                self.screen = ScreenId::Controls;
            }
            "back_screen" => {
                let target = if self.prev_screen == self.screen {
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

        // Anima suavemente puertas y aparición de la pala
        let (bed_closed, bed_open, front_closed, front_open) = if let Some(m) = &self.manifest {
            (
                m.doors.bedroom.closed_yaw_deg,
                m.doors.bedroom.open_yaw_deg,
                m.doors.front.closed_yaw_deg,
                m.doors.front.open_yaw_deg,
            )
        } else {
            (-90.0, 5.0, 0.0, 102.0)
        };
        let bed_target = if self.bedroom_door_open {
            bed_open
        } else {
            bed_closed
        };
        let front_target = if self.front_door_open {
            front_open
        } else {
            front_closed
        };
        let lerp_t = (dt * 4.5).min(1.0);
        self.bedroom_door_yaw_deg += (bed_target - self.bedroom_door_yaw_deg) * lerp_t;
        self.front_door_yaw_deg += (front_target - self.front_door_yaw_deg) * lerp_t;

        if self.story.spade_revealed {
            self.spade_reveal_progress = (self.spade_reveal_progress + dt * 2.2).min(1.0);
        }

        if self.screen != ScreenId::Hud {
            return emitted;
        }

        if self.dialogue_timer > 0.0 {
            self.dialogue_timer = (self.dialogue_timer - dt).max(0.0);
        }

        // Golpes periódicos en la puerta principal al despertar
        if self.audio_enabled && self.story.stage == StoryStage::WakeUpKnock {
            self.knock_timer -= dt;
            if self.knock_timer <= 0.0 {
                if let Some(a) = &self.audio {
                    a.play_door_knock();
                }
                self.knock_timer = 2.8;
            }
        }

        // Secuencia automática de susto: retrocede unos pasos al ver LA PALA
        if self.story.stage == StoryStage::SpadeShock && self.backstep_timer > 0.0 {
            let step_speed = 1.28;
            let proposed = self.player_pos + self.backstep_dir * (step_speed * dt);
            self.player_pos =
                physics::resolve_horizontal(proposed, self.player_radius, &self.colliders);
            self.backstep_timer = (self.backstep_timer - dt).max(0.0);
            if self.backstep_timer == 0.0 {
                let ev = StoryEvent::BackstepFinished;
                self.story.apply_event(ev);
                self.dialogue_timer = 5.5;
                emitted.push(ev);
            }
            return emitted;
        }

        // Movimiento manual del jugador (regla de mano derecha consistente con la cámara)
        let yaw_rad = self.player_yaw_deg.to_radians();
        let forward = Vec3::new(yaw_rad.sin(), 0.0, yaw_rad.cos());
        let right = Vec3::new(-yaw_rad.cos(), 0.0, yaw_rad.sin());
        let wish = forward * self.move_input.y + right * self.move_input.x;
        if wish.length_squared() > 0.001 {
            let next =
                self.player_pos + wish.clamp_length_max(1.0) * (self.walk_speed * dt);
            self.player_pos =
                physics::resolve_horizontal(next, self.player_radius, &self.colliders);
        }

        self.active_prompt = self.story.nearest_interaction(
            self.player_pos,
            self.bedroom_door_open,
            self.front_door_open,
        );
        emitted
    }

    pub fn trigger_interact(&mut self) -> Option<StoryEvent> {
        let target = self.active_prompt?;
        let event = match target {
            InteractTarget::BedroomDoor => {
                self.bedroom_door_open = true;
                StoryEvent::BedroomDoorOpened
            }
            InteractTarget::FrontDoor => {
                self.front_door_open = true;
                StoryEvent::FrontDoorOpened
            }
            InteractTarget::PorchBox => StoryEvent::BoxPickedUp,
            InteractTarget::KitchenIslandDrop => StoryEvent::BoxPlacedKitchen,
            InteractTarget::KitchenBoxOpen => {
                let away = (self.player_pos - Vec3::new(3.35, 0.0, 1.72)).normalize_or_zero();
                self.backstep_dir = if away.length_squared() > 0.1 {
                    Vec3::new(away.x, 0.0, away.z).normalize()
                } else {
                    Vec3::new(-1.0, 0.0, 0.0)
                };
                self.backstep_timer = 0.85;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_spade_sting();
                    }
                }
                StoryEvent::BoxOpened
            }
        };
        if self.story.apply_event(event) {
            self.dialogue_timer = 5.5;
            Some(event)
        } else {
            None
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
        let action = motion.action();

        match action {
            MotionAction::Down | MotionAction::PointerDown => {
                let idx = motion.pointer_index();
                let ptr = motion.pointer_at_index(idx);
                let pid = ptr.pointer_id();
                let nx = (ptr.x() / w).clamp(0.0, 1.0);
                let ny = (ptr.y() / h).clamp(0.0, 1.0);

                // Comprueba primero hit-test contra botones/controles de layout.lua
                if let Some(action_name) = self.hit_test_ui(ui, nx, ny) {
                    if action_name == "set_sensitivity" {
                        self.slider_pointer = Some(pid);
                        self.update_sensitivity_slider(ui, nx);
                    } else {
                        self.execute_action(&action_name);
                    }
                    return;
                }

                // En HUD: mitad izquierda = joystick virtual; mitad derecha = rotación de cámara
                if self.screen == ScreenId::Hud {
                    if nx < 0.45 && self.joy_pointer.is_none() {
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
                        let sens = 190.0 * self.sensitivity;
                        self.player_yaw_deg -= delta.x * sens;
                        self.player_pitch_deg =
                            (self.player_pitch_deg - delta.y * sens * 0.7).clamp(-68.0, 68.0);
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
        let center = Vec2::new(0.14, 0.74);
        let max_r = 0.085;
        let diff = Vec2::new(nx - center.x, ny - center.y);
        let len = diff.length();
        let clamped = if len > max_r { diff / len * max_r } else { diff };
        self.joystick_offset = clamped;
        // Arriba en pantalla (-Y) avanza hacia delante (+move_input.y)
        self.move_input = Vec2::new(clamped.x / max_r, -clamped.y / max_r);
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
        // Recorre en orden inverso para priorizar botones dibujados encima
        for el in scr.elements.iter().rev() {
            if !matches!(el.kind, UiKind::Button | UiKind::Toggle | UiKind::Slider) {
                continue;
            }
            if !self.is_visible(el.visible_if.as_deref()) {
                continue;
            }
            let half_w = el.w * 0.55;
            let half_h = el.h * 0.55;
            if (nx - el.x).abs() <= half_w && (ny - el.y).abs() <= half_h {
                return el.action.clone();
            }
        }
        // Respaldo de botones básicos si layout.lua faltara
        None
    }
}
