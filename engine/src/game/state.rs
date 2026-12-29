//! Máquina de estados pura para "La pala" (casa de 3 niveles incl. ático, 3:33 AM).
//! Desacoplada de Vulkan y Android para permitir pruebas unitarias rápidas.

use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenId {
    Loading,
    Title,
    Hud,
    Pause,
    Settings,
    Filters,
    Controls,
    More,
}

/// Modo de la pantalla de carga (arranque inicial, nueva partida o reinicio).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadingMode {
    Startup,
    MatchStart,
    MatchRestart,
}

/// Presets de calidad gráfica seleccionables en Ajustes.
/// De menor a mayor: Patata -> Bajos -> Medio -> Altos -> Max.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsQuality {
    Patata,
    Bajos,
    Medio,
    Altos,
    Max,
}

impl GraphicsQuality {
    pub fn label(self) -> &'static str {
        match self {
            Self::Patata => "PATATA",
            Self::Bajos => "BAJOS",
            Self::Medio => "MEDIO",
            Self::Altos => "ALTOS",
            Self::Max => "MAX",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Patata => Self::Bajos,
            Self::Bajos => Self::Medio,
            Self::Medio => Self::Altos,
            Self::Altos => Self::Max,
            Self::Max => Self::Patata,
        }
    }

    /// Escala real de resolución interna del pase 3D offscreen Vulkan 1.1.
    pub fn render_scale(self) -> f32 {
        match self {
            Self::Patata => 0.48,
            Self::Bajos => 0.60,
            Self::Medio => 0.72,
            Self::Altos => 0.86,
            Self::Max => 1.00,
        }
    }

    /// Cantidad máxima de luces dinámicas activas evaluadas por píxel en `mesh.frag`.
    pub fn max_lights(self) -> u32 {
        match self {
            Self::Patata => 3,
            Self::Bajos => 4,
            Self::Medio => 6,
            Self::Altos => 9,
            Self::Max => 12,
        }
    }

    /// Nivel numérico pasado a los shaders Vulkan 1.1 (`0..4`).
    pub fn shader_level(self) -> f32 {
        match self {
            Self::Patata => 0.0,
            Self::Bajos => 1.0,
            Self::Medio => 2.0,
            Self::Altos => 3.0,
            Self::Max => 4.0,
        }
    }
}

/// Límite de cuadros por segundo elegible en Ajustes (30 / 45 / 60 FPS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetFps {
    Fps30,
    Fps45,
    Fps60,
}

impl Default for TargetFps {
    fn default() -> Self {
        Self::Fps60
    }
}

impl TargetFps {
    pub fn value(self) -> u32 {
        match self {
            Self::Fps30 => 30,
            Self::Fps45 => 45,
            Self::Fps60 => 60,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fps30 => "30 FPS",
            Self::Fps45 => "45 FPS",
            Self::Fps60 => "60 FPS",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Fps30 => Self::Fps45,
            Self::Fps45 => Self::Fps60,
            Self::Fps60 => Self::Fps30,
        }
    }

    /// Duración objetivo por cuadro para el limitador del bucle principal.
    pub fn frame_duration(self) -> std::time::Duration {
        std::time::Duration::from_secs_f64(1.0 / (self.value() as f64))
    }
}

/// Filtros de post-procesado Vulkan 1.1.
/// Nota: el filtro predeterminado "Terror 3:33" SIEMPRE está activo y no puede apagarse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostFilters {
    pub vhs: bool,
    pub bloom: bool,
    pub night_vision: bool,
    pub cinematic: bool,
}

impl Default for PostFilters {
    fn default() -> Self {
        Self {
            vhs: false,
            bloom: true,
            night_vision: false,
            cinematic: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryStage {
    WakeUpKnock,
    OpenFrontDoor,
    PickupBox,
    GoToKitchen,
    OpenBoxReveal,
    SpadeShock,
    PhoneRinging,
    HangUpCall,
    CloseFrontDoor,
    DoorCloseCutscene,
    EscapeWindow,
    WindowTripCinematic,
    NightmareJumpscare,
    DreamCityRoam,
    ChapalaEnterCutscene,
    ChapalaEscape,
    ChapalaScreamer,
    WorkMeterFull,
    CaughtByShovels,
    CaughtByJob,
    Escaped,
    FreeRoam,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryEvent {
    BedroomDoorOpened,
    FrontDoorOpened,
    BoxPickedUp,
    BoxPlacedKitchen,
    BoxOpened,
    BackstepFinished,
    PhonePickedUp,
    CallHungUp,
    FrontDoorSlamStarted,
    CaughtByShovels,
    DoorCutsceneFinished,
    CaughtByJob,
    WindowEscaped,
    TripJumpscareTriggered,
    JumpscareRecovered,
    EnteredChapala,
    ChapalaCutsceneFinished,
    ChapalaCaughtScreamer,
    ChapalaScreamerEnded,
    WorkMeterDepleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractTarget {
    BedroomDoor,
    FrontDoor,
    PatioDoor,
    AtticHatch,
    PorchBox,
    KitchenIslandDrop,
    KitchenBoxOpen,
    BedroomPhone,
    HangUpPhone,
    EscapeWindow(usize),
    LightSwitch(usize),
    InspectSpade,
    InspectPc,
    GamingChair,
    Wardrobe(usize),
    CityPoi(usize),
}

/// Posiciones de respaldo sincronizadas con `assets/scene_manifest.json` (casa de 2 pisos).
pub const BEDROOM_DOOR_POS: Vec3 = Vec3::new(1.0, 3.0, 2.01);
pub const FRONT_DOOR_POS: Vec3 = Vec3::new(0.80, 0.0, 4.60);
pub const PATIO_DOOR_POS: Vec3 = Vec3::new(-2.44, 0.0, -3.40);
pub const PORCH_BOX_POS: Vec3 = Vec3::new(0.80, 0.0, 5.22);
pub const KITCHEN_ISLAND_POS: Vec3 = Vec3::new(1.55, 0.0, -1.15);
pub const GAMING_PC_POS: Vec3 = Vec3::new(-1.78, 3.0, -0.18);
pub const GAMING_CHAIR_POS: Vec3 = Vec3::new(-2.16, 3.55, 0.64);
pub const GAMING_CHAIR_EYE_POS: Vec3 = Vec3::new(-2.16, 4.14, 0.64);
pub const PHONE_SPOT_POS: Vec3 = Vec3::new(-3.98, 3.50, 3.72);
pub const JOB_APP_SPAWN_POS: Vec3 = Vec3::new(-4.25, 0.0, 0.55);
pub const ATTIC_HATCH_POS: Vec3 = Vec3::new(2.35, 4.55, 3.15);
pub const CITY_WAKE_UP_POS: Vec3 = Vec3::new(-8.2, 0.0, 2.2);
pub const CHAPALA_WALK_START: Vec3 = Vec3::new(1.25, 0.0, 25.5);
pub const CHAPALA_WALK_TARGET: Vec3 = Vec3::new(1.25, 0.0, 33.4);
pub const CHAPALA_SHELF_JOB_POS: Vec3 = Vec3::new(1.25, 1.50, 35.58);
pub const CHAPALA_RADIO_POS: Vec3 = Vec3::new(-2.55, 0.90, 29.0);
pub const CHAPALA_CHASER_SPAWN: Vec3 = Vec3::new(1.25, 1.38, 34.4);

#[derive(Debug, Clone)]
pub struct StoryState {
    pub stage: StoryStage,
    pub carrying_box: bool,
    pub front_door_left_open: bool,
    pub spade_revealed: bool,
    pub backstep_triggered: bool,
    pub phone_picked_up: bool,
    pub power_out: bool,
}

impl Default for StoryState {
    fn default() -> Self {
        Self::new()
    }
}

impl StoryState {
    pub fn new() -> Self {
        Self {
            stage: StoryStage::WakeUpKnock,
            carrying_box: false,
            front_door_left_open: false,
            spade_revealed: false,
            backstep_triggered: false,
            phone_picked_up: false,
            power_out: false,
        }
    }

    /// Transición determinista de etapa ante un evento del mundo.
    pub fn apply_event(&mut self, event: StoryEvent) -> bool {
        let next = match (self.stage, event) {
            (StoryStage::WakeUpKnock, StoryEvent::BedroomDoorOpened) => StoryStage::OpenFrontDoor,
            (StoryStage::OpenFrontDoor, StoryEvent::FrontDoorOpened) => {
                self.front_door_left_open = true;
                StoryStage::PickupBox
            }
            (StoryStage::PickupBox, StoryEvent::BoxPickedUp) => {
                self.carrying_box = true;
                self.front_door_left_open = true;
                StoryStage::GoToKitchen
            }
            (StoryStage::GoToKitchen, StoryEvent::BoxPlacedKitchen) => {
                self.carrying_box = false;
                StoryStage::OpenBoxReveal
            }
            (StoryStage::OpenBoxReveal, StoryEvent::BoxOpened) => {
                self.spade_revealed = true;
                self.backstep_triggered = true;
                StoryStage::SpadeShock
            }
            (StoryStage::SpadeShock, StoryEvent::BackstepFinished) => StoryStage::PhoneRinging,
            (StoryStage::PhoneRinging, StoryEvent::PhonePickedUp) => {
                self.phone_picked_up = true;
                StoryStage::HangUpCall
            }
            (StoryStage::HangUpCall, StoryEvent::CallHungUp) => StoryStage::CloseFrontDoor,
            (StoryStage::CloseFrontDoor, StoryEvent::FrontDoorSlamStarted) => {
                self.front_door_left_open = false;
                StoryStage::DoorCloseCutscene
            }
            (StoryStage::CloseFrontDoor, StoryEvent::CaughtByShovels) => StoryStage::CaughtByShovels,
            (StoryStage::DoorCloseCutscene, StoryEvent::DoorCutsceneFinished) => {
                self.power_out = true;
                StoryStage::EscapeWindow
            }
            (StoryStage::EscapeWindow, StoryEvent::CaughtByJob) => StoryStage::CaughtByJob,
            (StoryStage::EscapeWindow, StoryEvent::WindowEscaped) => StoryStage::WindowTripCinematic,
            (StoryStage::WindowTripCinematic, StoryEvent::TripJumpscareTriggered) => {
                StoryStage::NightmareJumpscare
            }
            (StoryStage::NightmareJumpscare, StoryEvent::JumpscareRecovered) => {
                self.power_out = true;
                StoryStage::DreamCityRoam
            }
            (StoryStage::DreamCityRoam, StoryEvent::EnteredChapala) => {
                StoryStage::ChapalaEnterCutscene
            }
            (StoryStage::ChapalaEnterCutscene, StoryEvent::ChapalaCutsceneFinished) => {
                StoryStage::ChapalaEscape
            }
            (StoryStage::ChapalaEscape, StoryEvent::ChapalaCaughtScreamer) => {
                StoryStage::ChapalaScreamer
            }
            (StoryStage::ChapalaEscape, StoryEvent::WorkMeterDepleted) => StoryStage::WorkMeterFull,
            (StoryStage::ChapalaScreamer, StoryEvent::ChapalaScreamerEnded) => {
                StoryStage::ChapalaEscape
            }
            (StoryStage::ChapalaScreamer, StoryEvent::WorkMeterDepleted) => {
                StoryStage::WorkMeterFull
            }
            _ => return false,
        };
        self.stage = next;
        true
    }

    /// Calcula la distancia 3D al cuadrado para no activar objetos del otro piso.
    pub fn dist3_sq(a: Vec3, b: Vec3) -> f32 {
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        let dz = a.z - b.z;
        dx * dx + dy * dy * 2.25 + dz * dz
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historia_completa_con_llamada_apagon_y_escape() {
        let mut s = StoryState::new();
        assert!(s.apply_event(StoryEvent::BedroomDoorOpened));
        assert!(s.apply_event(StoryEvent::FrontDoorOpened));
        assert!(s.front_door_left_open);
        assert!(s.apply_event(StoryEvent::BoxPickedUp));
        assert!(s.carrying_box);
        assert!(s.apply_event(StoryEvent::BoxPlacedKitchen));
        assert!(!s.carrying_box);
        assert!(s.apply_event(StoryEvent::BoxOpened));
        assert!(s.spade_revealed);
        assert!(s.backstep_triggered);
        assert!(s.apply_event(StoryEvent::BackstepFinished));
        assert_eq!(s.stage, StoryStage::PhoneRinging);
        assert!(s.apply_event(StoryEvent::PhonePickedUp));
        assert!(s.phone_picked_up);
        assert_eq!(s.stage, StoryStage::HangUpCall);
        assert!(s.apply_event(StoryEvent::CallHungUp));
        assert_eq!(s.stage, StoryStage::CloseFrontDoor);
        assert!(s.apply_event(StoryEvent::FrontDoorSlamStarted));
        assert!(!s.front_door_left_open);
        assert_eq!(s.stage, StoryStage::DoorCloseCutscene);
        assert!(s.apply_event(StoryEvent::DoorCutsceneFinished));
        assert!(s.power_out);
        assert_eq!(s.stage, StoryStage::EscapeWindow);
        assert!(s.apply_event(StoryEvent::WindowEscaped));
        assert_eq!(s.stage, StoryStage::WindowTripCinematic);
        assert!(s.apply_event(StoryEvent::TripJumpscareTriggered));
        assert_eq!(s.stage, StoryStage::NightmareJumpscare);
        assert!(s.apply_event(StoryEvent::JumpscareRecovered));
        assert_eq!(s.stage, StoryStage::DreamCityRoam);
    }

    #[test]
    fn persecucion_puede_terminar_atrapado_por_la_solicitud() {
        let mut s = StoryState::new();
        s.apply_event(StoryEvent::BedroomDoorOpened);
        s.apply_event(StoryEvent::FrontDoorOpened);
        s.apply_event(StoryEvent::BoxPickedUp);
        s.apply_event(StoryEvent::BoxPlacedKitchen);
        s.apply_event(StoryEvent::BoxOpened);
        s.apply_event(StoryEvent::BackstepFinished);
        s.apply_event(StoryEvent::PhonePickedUp);
        s.apply_event(StoryEvent::CallHungUp);
        s.apply_event(StoryEvent::FrontDoorSlamStarted);
        s.apply_event(StoryEvent::DoorCutsceneFinished);
        assert!(s.apply_event(StoryEvent::CaughtByJob));
        assert_eq!(s.stage, StoryStage::CaughtByJob);
        assert!(!s.apply_event(StoryEvent::WindowEscaped));
    }

    #[test]
    fn ciclo_de_calidad_grafica_recorre_patata_hasta_max() {
        let q = GraphicsQuality::Patata;
        assert_eq!(q.label(), "PATATA");
        assert_eq!(q.next(), GraphicsQuality::Bajos);
        assert_eq!(q.next().next(), GraphicsQuality::Medio);
        assert_eq!(q.next().next().next(), GraphicsQuality::Altos);
        assert_eq!(q.next().next().next().next(), GraphicsQuality::Max);
        assert_eq!(q.next().next().next().next().next(), GraphicsQuality::Patata);
    }

    #[test]
    fn ciclo_de_fps_recorre_30_45_y_60() {
        let fps = TargetFps::Fps30;
        assert_eq!(fps.value(), 30);
        assert_eq!(fps.label(), "30 FPS");
        let fps45 = fps.next();
        assert_eq!(fps45.value(), 45);
        assert_eq!(fps45.label(), "45 FPS");
        let fps60 = fps45.next();
        assert_eq!(fps60.value(), 60);
        assert_eq!(fps60.label(), "60 FPS");
        assert_eq!(fps60.next(), TargetFps::Fps30);
        assert!(fps.frame_duration() > fps45.frame_duration());
        assert!(fps45.frame_duration() > fps60.frame_duration());
    }

    #[test]
    fn no_cerrar_puerta_permite_que_entren_las_palas() {
        let mut s = StoryState::new();
        s.apply_event(StoryEvent::BedroomDoorOpened);
        s.apply_event(StoryEvent::FrontDoorOpened);
        s.apply_event(StoryEvent::BoxPickedUp);
        s.apply_event(StoryEvent::BoxPlacedKitchen);
        s.apply_event(StoryEvent::BoxOpened);
        s.apply_event(StoryEvent::BackstepFinished);
        s.apply_event(StoryEvent::PhonePickedUp);
        s.apply_event(StoryEvent::CallHungUp);
        assert_eq!(s.stage, StoryStage::CloseFrontDoor);
        assert!(s.apply_event(StoryEvent::CaughtByShovels));
        assert_eq!(s.stage, StoryStage::CaughtByShovels);
        assert!(!s.apply_event(StoryEvent::FrontDoorSlamStarted));
    }

    #[test]
    fn secuencia_chapala_con_screamer_no_letal_y_derrota_al_100() {
        let mut s = StoryState::new();
        s.apply_event(StoryEvent::BedroomDoorOpened);
        s.apply_event(StoryEvent::FrontDoorOpened);
        s.apply_event(StoryEvent::BoxPickedUp);
        s.apply_event(StoryEvent::BoxPlacedKitchen);
        s.apply_event(StoryEvent::BoxOpened);
        s.apply_event(StoryEvent::BackstepFinished);
        s.apply_event(StoryEvent::PhonePickedUp);
        s.apply_event(StoryEvent::CallHungUp);
        s.apply_event(StoryEvent::FrontDoorSlamStarted);
        s.apply_event(StoryEvent::DoorCutsceneFinished);
        s.apply_event(StoryEvent::WindowEscaped);
        s.apply_event(StoryEvent::TripJumpscareTriggered);
        s.apply_event(StoryEvent::JumpscareRecovered);
        assert_eq!(s.stage, StoryStage::DreamCityRoam);

        assert!(s.apply_event(StoryEvent::EnteredChapala));
        assert_eq!(s.stage, StoryStage::ChapalaEnterCutscene);
        assert!(s.apply_event(StoryEvent::ChapalaCutsceneFinished));
        assert_eq!(s.stage, StoryStage::ChapalaEscape);

        // Screamer sin llegar al 100%: vuelve a ChapalaEscape para seguir corriendo
        assert!(s.apply_event(StoryEvent::ChapalaCaughtScreamer));
        assert_eq!(s.stage, StoryStage::ChapalaScreamer);
        assert!(s.apply_event(StoryEvent::ChapalaScreamerEnded));
        assert_eq!(s.stage, StoryStage::ChapalaEscape);

        // Al llegar al 100% de ganas de chambear se pierde la partida
        assert!(s.apply_event(StoryEvent::WorkMeterDepleted));
        assert_eq!(s.stage, StoryStage::WorkMeterFull);
        assert!(!s.apply_event(StoryEvent::ChapalaCaughtScreamer));
    }
}
