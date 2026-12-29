//! Módulo principal de simulación (3 niveles incl. ático + ciudad de pesadilla, 3:33 AM).
//! Modularizado en:
//! - `state`: máquina de estados narrativa, enums y pruebas unitarias puras.
//! - `physics`: colisiones AABB, escaleras y persecución.
//! - `audio`: mezclador real `cpal` + ganancia maestra de volumen (`0.0..=1.0`).
//! - `tick`: actualización por frame, cinemática de tropiezo y jumpscare.
//! - `interact`: detección e interacción con objetos, ático y negocios/estantes.
//! - `input`: controles táctiles Android, joystick y sliders de volumen/sensibilidad.

pub mod audio;
pub mod chapala;
pub mod input;
pub mod interact;
pub mod physics;
pub mod state;
pub mod tick;

use crate::assets::{SceneManifest, WalkSurface};
use glam::{Vec2, Vec3};
pub use state::{
    GraphicsQuality, InteractTarget, LoadingMode, PostFilters, ScreenId, StoryEvent, StoryStage,
    TargetFps,
};

pub fn screen_lua_name(screen: ScreenId) -> &'static str {
    match screen {
        ScreenId::Loading => "loading",
        ScreenId::Title => "title",
        ScreenId::Hud => "hud",
        ScreenId::Pause => "pause",
        ScreenId::Settings => "settings",
        ScreenId::Filters => "filters",
        ScreenId::Controls => "controls",
        ScreenId::More => "more",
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
    pub fov_deg: f32,
    pub volume: f32,
    pub audio_enabled: bool,
    pub flashlight_on: bool,
    pub flashlight_available: bool,
    pub quality: GraphicsQuality,
    pub target_fps: TargetFps,
    pub filters: PostFilters,
    pub bedroom_door_open: bool,
    pub front_door_open: bool,
    pub patio_door_open: bool,
    pub attic_hatch_open: bool,
    pub bedroom_door_yaw_deg: f32,
    pub front_door_yaw_deg: f32,
    pub patio_door_yaw_deg: f32,
    pub attic_door_yaw_deg: f32,
    pub switch_states: Vec<bool>,
    pub wardrobe_open: Vec<bool>,
    pub wardrobe_anim: Vec<f32>,
    pub sitting_on_chair: bool,
    pub(crate) saved_stand_pos: Vec3,
    pub spade_reveal_progress: f32,
    pub spade_zoom_timer: f32,
    pub holding_phone: bool,
    pub call_active: bool,
    pub phone_ring_timer: f32,
    pub door_close_timer: f32,
    pub trip_timer: f32,
    pub jumpscare_timer: f32,
    pub city_unlocked: bool,
    pub power_out: bool,
    pub shovel_approach_progress: f32,
    pub job_pos: Vec3,
    pub job_active: bool,
    pub chapala_active: bool,
    pub work_meter: f32,
    pub chapala_cutscene_timer: f32,
    pub chapala_screamer_timer: f32,
    pub chapala_screamer_cooldown: f32,
    pub chapala_insult_shown: bool,
    pub chapala_walk_start_pos: Vec3,
    pub chapala_screamer_idx: Option<usize>,
    pub roaming_jobs: Vec<chapala::RoamingJob>,
    pub stamina: f32,
    pub running: bool,
    pub sprint_blend: f32,
    pub run_bob_phase: f32,
    pub exhausted: bool,
    pub run_held: bool,
    pub window_open: Option<usize>,
    pub window_open_progress: f32,
    pub window_start_pos: Vec3,
    pub window_start_yaw_deg: f32,
    pub window_start_pitch_deg: f32,
    pub(crate) vault_thud_played: bool,
    pub(crate) trip_thud_played: bool,
    pub scare_flash: f32,
    pub camera_fov_boost: f32,
    pub time_sec: f32,
    pub knock_timer: f32,
    pub footstep_timer: f32,
    pub dialogue_timer: f32,
    pub dialogue_elapsed: f32,
    pub(crate) dialogue_track_key: String,
    pub dialogue_seq: u64,
    pub custom_dialogue_key: Option<String>,
    pub colliders: Vec<physics::Aabb>,
    pub walk_surfaces: Vec<WalkSurface>,
    pub manifest: Option<SceneManifest>,
    pub backstep_timer: f32,
    pub backstep_dir: Vec3,
    pub active_prompt: Option<InteractTarget>,
    pub pending_events: Vec<StoryEvent>,
    pub last_aspect: f32,
    pub(crate) audio: Option<audio::AudioEngine>,
    pub(crate) joy_pointer: Option<i32>,
    pub(crate) look_pointer: Option<i32>,
    pub(crate) run_pointer: Option<i32>,
    pub(crate) look_last: Vec2,
    pub(crate) slider_pointer: Option<i32>,
    pub(crate) active_slider_action: Option<String>,
    pub screen_elapsed: f32,
    pub pressed_element_id: Option<String>,
    // Estado de pantalla de carga (arranque asíncrono + transición antes de cada partida)
    pub loading_mode: LoadingMode,
    pub loading_progress: f32,
    pub loading_status_key: String,
    pub loading_ready: bool,
    pub(crate) loading_elapsed: f32,
    pub(crate) match_reset_applied: bool,
}

impl Default for GameSimulation {
    fn default() -> Self {
        Self::new()
    }
}

impl GameSimulation {
    pub fn new() -> Self {
        let audio = audio::AudioEngine::try_new();
        let default_vol = 0.85_f32;
        if let Some(a) = &audio {
            a.set_volume(default_vol);
        }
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
            fov_deg: 68.0,
            volume: default_vol,
            audio_enabled: true,
            flashlight_on: true,
            flashlight_available: true,
            quality: GraphicsQuality::Medio,
            target_fps: TargetFps::Fps60,
            filters: PostFilters::default(),
            bedroom_door_open: false,
            front_door_open: false,
            patio_door_open: false,
            attic_hatch_open: false,
            bedroom_door_yaw_deg: -90.0,
            front_door_yaw_deg: 0.0,
            patio_door_yaw_deg: 0.0,
            attic_door_yaw_deg: -90.0,
            switch_states: Vec::new(),
            wardrobe_open: Vec::new(),
            wardrobe_anim: Vec::new(),
            sitting_on_chair: false,
            saved_stand_pos: Vec3::new(-2.55, 3.0, 2.25),
            spade_reveal_progress: 0.0,
            spade_zoom_timer: 0.0,
            holding_phone: false,
            call_active: false,
            phone_ring_timer: 0.3,
            door_close_timer: 0.0,
            trip_timer: 0.0,
            jumpscare_timer: 0.0,
            city_unlocked: false,
            power_out: false,
            shovel_approach_progress: 0.0,
            job_pos: state::JOB_APP_SPAWN_POS,
            job_active: false,
            chapala_active: false,
            work_meter: 0.0,
            chapala_cutscene_timer: 0.0,
            chapala_screamer_timer: 0.0,
            chapala_screamer_cooldown: 0.0,
            chapala_insult_shown: false,
            chapala_walk_start_pos: state::CHAPALA_WALK_START,
            chapala_screamer_idx: None,
            roaming_jobs: Vec::new(),
            stamina: 1.0,
            running: false,
            sprint_blend: 0.0,
            run_bob_phase: 0.0,
            exhausted: false,
            run_held: false,
            window_open: None,
            window_open_progress: 0.0,
            window_start_pos: Vec3::ZERO,
            window_start_yaw_deg: -90.0,
            window_start_pitch_deg: 0.0,
            vault_thud_played: false,
            trip_thud_played: false,
            scare_flash: 0.0,
            camera_fov_boost: 0.0,
            time_sec: 0.0,
            knock_timer: 0.5,
            footstep_timer: 0.0,
            dialogue_timer: 7.0,
            dialogue_elapsed: 0.0,
            dialogue_track_key: String::new(),
            dialogue_seq: 0,
            custom_dialogue_key: None,
            colliders: Vec::new(),
            walk_surfaces: Vec::new(),
            manifest: None,
            backstep_timer: 0.0,
            backstep_dir: Vec3::ZERO,
            active_prompt: None,
            pending_events: Vec::new(),
            last_aspect: 16.0 / 9.0,
            audio,
            joy_pointer: None,
            look_pointer: None,
            run_pointer: None,
            look_last: Vec2::ZERO,
            slider_pointer: None,
            active_slider_action: None,
            screen_elapsed: 0.0,
            pressed_element_id: None,
            loading_mode: LoadingMode::Startup,
            loading_progress: 0.0,
            loading_status_key: "loading_step_init".to_string(),
            loading_ready: true,
            loading_elapsed: 0.0,
            match_reset_applied: false,
        }
    }

    pub fn set_audio_bank(&mut self, bank: audio::AudioBank) {
        if let Some(a) = self.audio.as_mut() {
            a.set_bank(bank);
            a.set_volume(self.volume);
            a.set_muted(!self.audio_enabled || self.volume <= 0.001);
        }
    }

    /// Ajusta el volumen maestro real (`0.0..=1.0`) y sincroniza el estado de silencio.
    pub fn set_volume(&mut self, volume: f32) {
        let v = volume.clamp(0.0, 1.0);
        self.volume = v;
        if v <= 0.001 {
            self.audio_enabled = false;
        } else {
            self.audio_enabled = true;
        }
        if let Some(a) = &self.audio {
            a.set_volume(v);
            a.set_muted(!self.audio_enabled);
        }
    }

    /// Reconstruye colisionadores y superficies caminables según puertas cerradas, ático y ciudad.
    pub fn rebuild_world_collision(&mut self) {
        let Some(m) = &self.manifest else {
            return;
        };
        let mut cols = m.colliders.clone();
        if !self.bedroom_door_open {
            cols.push(physics::closed_door_aabb(
                m.doors.bedroom.hinge,
                m.doors.bedroom.closed_yaw_deg,
            ));
        }
        if !self.front_door_open {
            cols.push(physics::closed_door_aabb(
                m.doors.front.hinge,
                m.doors.front.closed_yaw_deg,
            ));
        }
        if !self.patio_door_open {
            if let Some(patio) = &m.doors.patio {
                cols.push(physics::closed_door_aabb(
                    patio.hinge,
                    patio.closed_yaw_deg,
                ));
            }
        }
        if !self.attic_hatch_open {
            if let Some(blocker) = m.props.attic_hatch.as_ref().and_then(|a| a.blocker) {
                cols.push(blocker);
            }
        }
        let mut surfaces: Vec<WalkSurface> = m
            .walk_surfaces
            .iter()
            .filter(|s| s.name != "attic_stairs" || self.attic_hatch_open)
            .cloned()
            .collect();
        if self.city_unlocked {
            if let Some(city) = &m.city {
                cols.extend(city.colliders.iter().copied());
                surfaces.push(city.walk_surface.clone());
            }
        }
        self.colliders = cols;
        self.walk_surfaces = surfaces;
    }

    /// Aplica posiciones, puertas, interruptores, superficies caminables y ciudad desde JSON.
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
        if let Some(attic) = &manifest.props.attic_hatch {
            self.attic_door_yaw_deg = attic.closed_yaw_deg;
        }
        self.switch_states = manifest.switches.iter().map(|s| s.default_on).collect();
        self.wardrobe_open = vec![false; manifest.props.wardrobes.len()];
        self.wardrobe_anim = vec![0.0; manifest.props.wardrobes.len()];
        self.sitting_on_chair = false;
        self.saved_stand_pos = self.player_pos;
        self.manifest = Some(manifest);
        self.rebuild_world_collision();
    }

    pub fn chair_eye_pos(&self) -> Vec3 {
        self.manifest
            .as_ref()
            .and_then(|m| m.props.gaming_chair.as_ref())
            .map(|c| Vec3::from_array(c.seat_eye_pos))
            .unwrap_or(state::GAMING_CHAIR_EYE_POS)
    }

    pub(crate) fn set_dialogue(&mut self, custom_key: Option<&str>, duration: f32) {
        self.custom_dialogue_key = custom_key.map(|s| s.to_string());
        self.dialogue_timer = duration;
        self.dialogue_elapsed = 0.0;
        self.dialogue_track_key.clear();
    }

    /// Reproduce el clip de voz exacto para una clave de diálogo (ej. `dlg_wake_up`).
    pub fn play_dialogue_voice(&self, key: &str) {
        if let Some(a) = &self.audio {
            a.play_dialogue_voice(key);
        }
    }

    /// Detiene la voz de diálogo activa (al reiniciar o volver al menú principal).
    pub fn stop_dialogue_voice(&self) {
        if let Some(a) = &self.audio {
            a.stop_dialogue_voice();
        }
    }

    /// Activa la pantalla de carga inicial mientras el hilo secundario descomprime assets y audios.
    pub fn begin_startup_loading(&mut self) {
        self.loading_mode = LoadingMode::Startup;
        self.loading_progress = 0.04;
        self.loading_status_key = "loading_step_init".to_string();
        self.loading_ready = false;
        self.loading_elapsed = 0.0;
        self.match_reset_applied = false;
        self.set_screen(ScreenId::Loading);
    }

    /// Actualiza el progreso real reportado por el cargador asíncrono o subida incremental a GPU.
    pub fn set_loading_progress(&mut self, progress: f32, status_key: &str) {
        self.loading_progress = progress.clamp(0.0, 1.0);
        if !status_key.is_empty() {
            self.loading_status_key = status_key.to_string();
        }
    }

    /// Marca los assets iniciales como listos y pasa al menú principal si seguía en carga inicial.
    pub fn finish_startup_loading(&mut self) {
        self.loading_ready = true;
        self.loading_progress = 1.0;
        self.loading_status_key = "loading_step_ready".to_string();
        if self.screen == ScreenId::Loading && self.loading_mode == LoadingMode::Startup {
            self.set_screen(ScreenId::Title);
        }
    }

    /// Abre la pantalla de carga previa a entrar o reiniciar una partida.
    pub fn begin_match_loading(&mut self, mode: LoadingMode) {
        self.stop_dialogue_voice();
        self.move_input = Vec2::ZERO;
        self.joystick_offset = Vec2::ZERO;
        self.joy_pointer = None;
        self.look_pointer = None;
        self.run_pointer = None;
        self.run_held = false;
        self.running = false;
        self.loading_mode = mode;
        self.loading_progress = 0.08;
        self.loading_status_key = "loading_step_scene".to_string();
        self.loading_elapsed = 0.0;
        self.match_reset_applied = false;
        self.set_screen(ScreenId::Loading);
    }

    /// Prepara el estado del mundo durante la pantalla de carga previa a la partida.
    pub(crate) fn apply_match_start_prep(&mut self) {
        if self.match_reset_applied {
            return;
        }
        self.match_reset_applied = true;
        match self.loading_mode {
            LoadingMode::MatchRestart => self.reset_match_state(),
            LoadingMode::MatchStart => {
                if self.story.stage == StoryStage::WakeUpKnock && !self.bedroom_door_open {
                    self.set_dialogue(None, 7.0);
                    self.knock_timer = 0.20;
                }
                self.rebuild_world_collision();
            }
            LoadingMode::Startup => {}
        }
    }

    /// Reinicia todas las variables narrativas y físicas de la partida sin cambiar de pantalla.
    pub(crate) fn reset_match_state(&mut self) {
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
            if let Some(a) = &m.props.attic_hatch {
                self.attic_door_yaw_deg = a.closed_yaw_deg;
            }
            self.switch_states = m.switches.iter().map(|s| s.default_on).collect();
            self.wardrobe_open = vec![false; m.props.wardrobes.len()];
            self.wardrobe_anim = vec![0.0; m.props.wardrobes.len()];
        } else {
            self.player_pos = Vec3::new(-2.55, 3.0, 2.25);
            self.player_yaw_deg = 122.0;
            self.player_pitch_deg = -5.0;
            self.bedroom_door_yaw_deg = -90.0;
            self.front_door_yaw_deg = 0.0;
            self.patio_door_yaw_deg = 0.0;
            self.attic_door_yaw_deg = -90.0;
            self.switch_states.iter_mut().for_each(|v| *v = false);
            self.wardrobe_open.iter_mut().for_each(|v| *v = false);
            self.wardrobe_anim.iter_mut().for_each(|v| *v = 0.0);
        }
        self.sitting_on_chair = false;
        self.saved_stand_pos = self.player_pos;
        self.bedroom_door_open = false;
        self.front_door_open = false;
        self.patio_door_open = false;
        self.attic_hatch_open = false;
        self.flashlight_on = true;
        self.flashlight_available = true;
        self.spade_reveal_progress = 0.0;
        self.spade_zoom_timer = 0.0;
        self.holding_phone = false;
        self.call_active = false;
        self.phone_ring_timer = 0.3;
        self.door_close_timer = 0.0;
        self.trip_timer = 0.0;
        self.jumpscare_timer = 0.0;
        self.city_unlocked = false;
        self.power_out = false;
        self.shovel_approach_progress = 0.0;
        self.job_pos = self
            .manifest
            .as_ref()
            .and_then(|m| m.props.job_app_spawn.as_ref())
            .map(|j| Vec3::from_array(j.position))
            .unwrap_or(state::JOB_APP_SPAWN_POS);
        self.job_active = false;
        self.chapala_active = false;
        self.work_meter = 0.0;
        self.chapala_cutscene_timer = 0.0;
        self.chapala_screamer_timer = 0.0;
        self.chapala_screamer_cooldown = 0.0;
        self.chapala_insult_shown = false;
        self.chapala_walk_start_pos = state::CHAPALA_WALK_START;
        self.chapala_screamer_idx = None;
        self.roaming_jobs.clear();
        if let Some(a) = &self.audio {
            a.set_radio_gain(0.0);
        }
        self.stamina = 1.0;
        self.running = false;
        self.sprint_blend = 0.0;
        self.run_bob_phase = 0.0;
        self.exhausted = false;
        self.run_held = false;
        self.window_open = None;
        self.window_open_progress = 0.0;
        self.window_start_pos = self.player_pos;
        self.window_start_yaw_deg = self.player_yaw_deg;
        self.window_start_pitch_deg = self.player_pitch_deg;
        self.vault_thud_played = false;
        self.trip_thud_played = false;
        self.scare_flash = 0.0;
        self.camera_fov_boost = 0.0;
        self.backstep_timer = 0.0;
        self.knock_timer = 0.35;
        self.stop_dialogue_voice();
        self.set_dialogue(None, 7.0);
        self.move_input = Vec2::ZERO;
        self.joystick_offset = Vec2::ZERO;
        self.joy_pointer = None;
        self.look_pointer = None;
        self.run_pointer = None;
        self.slider_pointer = None;
        self.active_slider_action = None;
        self.active_prompt = None;
        self.pending_events.clear();
        self.rebuild_world_collision();
    }

    pub fn restart(&mut self) {
        self.reset_match_state();
        self.set_screen(ScreenId::Hud);
    }

    pub fn set_screen(&mut self, next: ScreenId) {
        if self.screen != next {
            if next == ScreenId::Title {
                self.stop_dialogue_voice();
            }
            self.screen = next;
            self.screen_elapsed = 0.0;
            self.pressed_element_id = None;
        }
    }

    pub fn is_switch_on(&self, id: &str) -> bool {
        if self.power_out {
            return false;
        }
        let Some(m) = &self.manifest else {
            return false;
        };
        m.switches
            .iter()
            .position(|s| s.id == id)
            .and_then(|idx| self.switch_states.get(idx).copied())
            .unwrap_or(false)
    }

    pub fn chapala_shelf_pos(&self) -> Vec3 {
        self.manifest
            .as_ref()
            .and_then(|m| m.city.as_ref())
            .and_then(|c| c.chapala.as_ref())
            .map(|ch| Vec3::from_array(ch.shelf_job_pos))
            .unwrap_or(state::CHAPALA_SHELF_JOB_POS)
    }

    pub fn chapala_radio_pos(&self) -> Vec3 {
        self.manifest
            .as_ref()
            .and_then(|m| m.city.as_ref())
            .and_then(|c| c.chapala.as_ref())
            .map(|ch| Vec3::from_array(ch.radio_pos))
            .unwrap_or(state::CHAPALA_RADIO_POS)
    }

    pub fn start_chapala_cutscene(&mut self) -> Option<StoryEvent> {
        if self.story.stage != StoryStage::DreamCityRoam {
            return None;
        }
        self.sitting_on_chair = false;
        self.move_input = Vec2::ZERO;
        self.joystick_offset = Vec2::ZERO;
        self.joy_pointer = None;
        self.look_pointer = None;
        self.run_pointer = None;
        self.run_held = false;
        self.running = false;
        self.chapala_walk_start_pos = self.player_pos;
        self.chapala_cutscene_timer = 0.0;
        self.chapala_insult_shown = false;
        self.job_active = false;
        self.active_prompt = None;
        let ev = StoryEvent::EnteredChapala;
        if self.story.apply_event(ev) {
            self.set_dialogue(Some("dlg_chapala_spot"), 2.8);
            return Some(ev);
        }
        None
    }

    pub fn is_visible(&self, cond: Option<&str>) -> bool {
        let is_ending = matches!(
            self.story.stage,
            StoryStage::CaughtByJob
                | StoryStage::CaughtByShovels
                | StoryStage::WorkMeterFull
                | StoryStage::Escaped
        );
        let is_cutscene = matches!(
            self.story.stage,
            StoryStage::DoorCloseCutscene
                | StoryStage::WindowTripCinematic
                | StoryStage::NightmareJumpscare
                | StoryStage::ChapalaEnterCutscene
                | StoryStage::ChapalaScreamer
        );
        match cond {
            None => true,
            Some("can_interact") => self.active_prompt.is_some() && !is_ending && !is_cutscene,
            Some("carrying_box") => self.story.carrying_box,
            Some("spade_shock") => self.story.stage == StoryStage::SpadeShock,
            Some("has_dialogue") => self.dialogue_timer > 0.0 && !is_ending,
            Some("flashlight_available") => self.flashlight_available && !is_ending && !is_cutscene,
            Some("can_run") => {
                !is_ending
                    && !is_cutscene
                    && !self.sitting_on_chair
                    && !matches!(
                        self.story.stage,
                        StoryStage::HangUpCall | StoryStage::SpadeShock
                    )
            }
            Some("show_stamina") => {
                !is_ending
                    && !is_cutscene
                    && (self.stamina < 0.99
                        || self.running
                        || matches!(
                            self.story.stage,
                            StoryStage::EscapeWindow | StoryStage::ChapalaEscape
                        ))
            }
            Some("show_work_meter") => self.chapala_active && !is_ending && !is_cutscene,
            Some("is_ending") => is_ending,
            Some("not_ending") => !is_ending,
            _ => true,
        }
    }

    pub fn execute_action(&mut self, action: &str) {
        match action {
            "start_game" => {
                if self.loading_ready {
                    self.begin_match_loading(LoadingMode::MatchStart);
                }
            }
            "open_pause" => {
                if self.screen == ScreenId::Loading {
                    return;
                }
                self.prev_screen = self.screen;
                self.set_screen(ScreenId::Pause);
                self.move_input = Vec2::ZERO;
                self.joystick_offset = Vec2::ZERO;
                self.joy_pointer = None;
                self.look_pointer = None;
                self.run_pointer = None;
                self.run_held = false;
                self.running = false;
            }
            "resume_game" => {
                self.set_screen(ScreenId::Hud);
            }
            "open_settings" => {
                if self.screen != ScreenId::Filters {
                    self.prev_screen = self.screen;
                }
                self.set_screen(ScreenId::Settings);
            }
            "open_filters" => {
                self.set_screen(ScreenId::Filters);
            }
            "open_controls" => {
                self.prev_screen = self.screen;
                self.set_screen(ScreenId::Controls);
            }
            "open_more" => {
                self.prev_screen = self.screen;
                self.set_screen(ScreenId::More);
            }
            "back_screen" => {
                let target =
                    if self.prev_screen == self.screen || self.prev_screen == ScreenId::Filters {
                        ScreenId::Title
                    } else {
                        self.prev_screen
                    };
                self.set_screen(target);
            }
            "restart_game" => {
                if self.loading_ready {
                    self.begin_match_loading(LoadingMode::MatchRestart);
                }
            }
            "go_title" => {
                self.set_screen(ScreenId::Title);
                self.move_input = Vec2::ZERO;
                self.joystick_offset = Vec2::ZERO;
                self.joy_pointer = None;
                self.look_pointer = None;
                self.run_pointer = None;
                self.run_held = false;
                self.running = false;
            }
            "toggle_audio" => {
                self.audio_enabled = !self.audio_enabled;
                if self.audio_enabled && self.volume < 0.05 {
                    self.volume = 0.50;
                }
                if let Some(a) = &self.audio {
                    a.set_volume(self.volume);
                    a.set_muted(!self.audio_enabled);
                }
            }
            "toggle_flashlight" => {
                if !self.flashlight_available {
                    self.flashlight_on = false;
                    self.set_dialogue(Some("dlg_no_flashlight"), 4.2);
                    return;
                }
                self.flashlight_on = !self.flashlight_on;
                if self.audio_enabled {
                    if let Some(a) = &self.audio {
                        a.play_light_switch();
                    }
                }
            }
            "hold_run" | "set_sensitivity" | "set_volume" | "set_fov" => {}
            "cycle_quality" => {
                self.quality = self.quality.next();
            }
            "cycle_fps" => {
                self.target_fps = self.target_fps.next();
            }
            "toggle_filter_vhs" => self.filters.vhs = !self.filters.vhs,
            "toggle_filter_bloom" => self.filters.bloom = !self.filters.bloom,
            "toggle_filter_nv" => self.filters.night_vision = !self.filters.night_vision,
            "toggle_filter_cine" => self.filters.cinematic = !self.filters.cinematic,
            "noop_locked" => {}
            "interact" => {
                if let Some(ev) = self.trigger_interact() {
                    self.pending_events.push(ev);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pantalla_de_carga_arranque_y_pre_partida() {
        let mut sim = GameSimulation::new();
        sim.begin_startup_loading();
        assert_eq!(sim.screen, ScreenId::Loading);
        assert_eq!(sim.loading_mode, LoadingMode::Startup);
        assert!(!sim.loading_ready);
        sim.execute_action("start_game");
        assert_eq!(sim.screen, ScreenId::Loading);

        sim.set_loading_progress(0.55, "loading_step_audio");
        assert!((sim.loading_progress - 0.55).abs() < 1e-4);
        assert_eq!(sim.loading_status_key, "loading_step_audio");

        sim.finish_startup_loading();
        assert!(sim.loading_ready);
        assert_eq!(sim.screen, ScreenId::Title);

        sim.execute_action("start_game");
        assert_eq!(sim.screen, ScreenId::Loading);
        assert_eq!(sim.loading_mode, LoadingMode::MatchStart);
        for _ in 0..20 {
            sim.tick(0.05);
        }
        assert_eq!(sim.screen, ScreenId::Hud);
        assert_eq!(screen_lua_name(ScreenId::Loading), "loading");
    }
}
