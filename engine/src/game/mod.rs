//! Módulo principal de simulación: integra estado narrativo, colisiones y audio.

pub mod audio;
pub mod physics;
pub mod state;

use glam::{Vec2, Vec3};
pub use state::{InteractTarget, ScreenId, StoryEvent, StoryStage};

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
    pub move_input: Vec2,
    pub sensitivity: f32,
    pub audio_enabled: bool,
    pub bedroom_door_open: bool,
    pub front_door_open: bool,
    pub colliders: Vec<physics::Aabb>,
    pub backstep_timer: f32,
    pub backstep_dir: Vec3,
    pub active_prompt: Option<InteractTarget>,
    audio: Option<audio::AudioEngine>,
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
            move_input: Vec2::ZERO,
            sensitivity: 1.0,
            audio_enabled: true,
            bedroom_door_open: false,
            front_door_open: false,
            colliders: Vec::new(),
            backstep_timer: 0.0,
            backstep_dir: Vec3::ZERO,
            active_prompt: None,
            audio: audio::AudioEngine::try_new(),
        }
    }

    pub fn restart(&mut self) {
        self.story = state::StoryState::new();
        self.player_pos = Vec3::new(-2.15, 0.0, 1.52);
        self.player_yaw_deg = 90.0;
        self.player_pitch_deg = -4.0;
        self.bedroom_door_open = false;
        self.front_door_open = false;
        self.backstep_timer = 0.0;
        self.active_prompt = None;
        self.screen = ScreenId::Hud;
    }

    pub fn tick(&mut self, dt: f32) -> Vec<StoryEvent> {
        let mut emitted = Vec::new();
        if self.screen != ScreenId::Hud {
            return emitted;
        }

        // Secuencia automática de susto: retrocede unos pasos al ver LA PALA
        if self.story.stage == StoryStage::SpadeShock && self.backstep_timer > 0.0 {
            let step_speed = 1.28;
            let proposed = self.player_pos + self.backstep_dir * (step_speed * dt);
            self.player_pos = physics::resolve_horizontal(proposed, self.player_radius, &self.colliders);
            self.backstep_timer = (self.backstep_timer - dt).max(0.0);
            if self.backstep_timer == 0.0 {
                let ev = StoryEvent::BackstepFinished;
                self.story.apply_event(ev);
                emitted.push(ev);
            }
            return emitted;
        }

        // Movimiento manual del jugador (bloqueado únicamente durante el retroceso automático)
        let yaw_rad = self.player_yaw_deg.to_radians();
        let forward = Vec3::new(yaw_rad.sin(), 0.0, yaw_rad.cos());
        let right = Vec3::new(yaw_rad.cos(), 0.0, -yaw_rad.sin());
        let wish = forward * self.move_input.y + right * self.move_input.x;
        if wish.length_squared() > 0.001 {
            let speed = 2.4;
            let next = self.player_pos + wish.clamp_length_max(1.0) * (speed * dt);
            self.player_pos = physics::resolve_horizontal(next, self.player_radius, &self.colliders);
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
                // Calcula dirección opuesta hacia atrás desde la isla de cocina (3.35, 0, 1.72)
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
        self.story.apply_event(event);
        Some(event)
    }

    #[cfg(target_os = "android")]
    pub fn handle_android_input(&mut self, _event: &android_activity::input::InputEvent) {
        // El mapeo táctil completo (joystick izquierdo + arrastre de cámara derecho
        // + hit-test de botones definidos en layout.lua) se invoca desde aquí.
    }
}
