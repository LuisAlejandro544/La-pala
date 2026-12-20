//! Máquina de estados pura para la historia de "El Golpe de la Pala".
//! Desacoplada del renderizado Vulkan y de Android para permitir pruebas unitarias rápidas.

use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenId {
    Title,
    Hud,
    Pause,
    Settings,
    Controls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryStage {
    WakeUpKnock,
    OpenFrontDoor,
    PickupBox,
    GoToKitchen,
    OpenBoxReveal,
    SpadeShock,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractTarget {
    BedroomDoor,
    FrontDoor,
    PorchBox,
    KitchenIslandDrop,
    KitchenBoxOpen,
}

/// Posiciones clave sincronizadas con `assets/scene_manifest.json`.
pub const BEDROOM_DOOR_POS: Vec3 = Vec3::new(-0.60, 0.0, 1.51);
pub const FRONT_DOOR_POS: Vec3 = Vec3::new(0.60, 0.0, 3.80);
pub const PORCH_BOX_POS: Vec3 = Vec3::new(0.60, 0.0, 4.38);
pub const KITCHEN_ISLAND_POS: Vec3 = Vec3::new(3.35, 0.0, 1.72);

#[derive(Debug, Clone)]
pub struct StoryState {
    pub stage: StoryStage,
    pub carrying_box: bool,
    pub front_door_left_open: bool,
    pub spade_revealed: bool,
    pub backstep_triggered: bool,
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
                // Por diseño del meme, el jugador se olvida de cerrar la puerta principal.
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
            (StoryStage::SpadeShock, StoryEvent::BackstepFinished) => StoryStage::FreeRoam,
            _ => return false,
        };
        self.stage = next;
        true
    }

    /// Devuelve la interacción válida más cercana a la posición del jugador.
    pub fn nearest_interaction(
        &self,
        player_pos: Vec3,
        bedroom_door_open: bool,
        front_door_open: bool,
    ) -> Option<InteractTarget> {
        let dist2 = |p: Vec3| (player_pos.x - p.x).powi(2) + (player_pos.z - p.z).powi(2);

        match self.stage {
            StoryStage::WakeUpKnock if !bedroom_door_open && dist2(BEDROOM_DOOR_POS) <= 1.75_f32.powi(2) => {
                Some(InteractTarget::BedroomDoor)
            }
            StoryStage::OpenFrontDoor if !front_door_open && dist2(FRONT_DOOR_POS) <= 1.85_f32.powi(2) => {
                Some(InteractTarget::FrontDoor)
            }
            StoryStage::PickupBox if dist2(PORCH_BOX_POS) <= 1.75_f32.powi(2) => {
                Some(InteractTarget::PorchBox)
            }
            StoryStage::GoToKitchen if dist2(KITCHEN_ISLAND_POS) <= 1.95_f32.powi(2) => {
                Some(InteractTarget::KitchenIslandDrop)
            }
            StoryStage::OpenBoxReveal if dist2(KITCHEN_ISLAND_POS) <= 1.95_f32.powi(2) => {
                Some(InteractTarget::KitchenBoxOpen)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historia_completa_hasta_paseo_libre_deja_puerta_abierta_y_retrocede() {
        let mut s = StoryState::new();
        assert_eq!(s.stage, StoryStage::WakeUpKnock);
        assert!(s.apply_event(StoryEvent::BedroomDoorOpened));
        assert_eq!(s.stage, StoryStage::OpenFrontDoor);
        assert!(s.apply_event(StoryEvent::FrontDoorOpened));
        assert_eq!(s.stage, StoryStage::PickupBox);
        assert!(s.front_door_left_open);
        assert!(s.apply_event(StoryEvent::BoxPickedUp));
        assert!(s.carrying_box);
        assert!(s.front_door_left_open);
        assert!(s.apply_event(StoryEvent::BoxPlacedKitchen));
        assert!(!s.carrying_box);
        assert_eq!(s.stage, StoryStage::OpenBoxReveal);
        assert!(s.apply_event(StoryEvent::BoxOpened));
        assert!(s.spade_revealed);
        assert!(s.backstep_triggered);
        assert_eq!(s.stage, StoryStage::SpadeShock);
        assert!(s.apply_event(StoryEvent::BackstepFinished));
        assert_eq!(s.stage, StoryStage::FreeRoam);
        assert!(s.front_door_left_open);
    }

    #[test]
    fn eventos_fuera_de_orden_son_ignorados() {
        let mut s = StoryState::new();
        assert!(!s.apply_event(StoryEvent::BoxOpened));
        assert!(!s.apply_event(StoryEvent::BoxPickedUp));
        assert_eq!(s.stage, StoryStage::WakeUpKnock);
    }

    #[test]
    fn interaccion_de_puerta_se_habilita_por_proximidad() {
        let s = StoryState::new();
        assert_eq!(s.nearest_interaction(Vec3::new(-3.5, 0.0, 1.5), false, false), None);
        assert_eq!(
            s.nearest_interaction(Vec3::new(-1.2, 0.0, 1.5), false, false),
            Some(InteractTarget::BedroomDoor)
        );
    }
}
