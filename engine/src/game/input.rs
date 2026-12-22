//! Procesamiento de entrada táctil en Android (joystick circular, mirada,
//! botones UI de Lua, botón correr y sliders independientes de volumen, sensibilidad y FOV).
//! Usa el mismo `layout_solver::resolve_screen_layout` que el renderizador Vulkan 1.1
//! para que el área táctil coincida exactamente en 16:9, 19.5:9, 20:9 y 21:9.

use super::{screen_lua_name, GameSimulation, ScreenId};
#[cfg(target_os = "android")]
use crate::lua_ui::{layout_solver::resolve_screen_layout, normalize_asset_key, LuaUiRuntime, UiElement, UiKind};
#[cfg(target_os = "android")]
use glam::Vec2;

#[cfg(target_os = "android")]
fn lookup_svg_aspect(ui: &LuaUiRuntime, el: &UiElement) -> Option<f32> {
    el.svg
        .as_deref()
        .or(el.svg_on.as_deref())
        .or(el.svg_off.as_deref())
        .or(el.asset.as_deref())
        .and_then(|s| ui.svg_textures.get(&normalize_asset_key(s)))
        .map(|t| (t.width.max(1) as f32) / (t.height.max(1) as f32))
}

impl GameSimulation {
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

                if let Some((el_id, action_name)) = self.hit_test_ui(ui, nx, ny) {
                    self.pressed_element_id = Some(el_id);
                    if action_name == "set_sensitivity"
                        || action_name == "set_volume"
                        || action_name == "set_fov"
                    {
                        self.slider_pointer = Some(pid);
                        self.active_slider_action = Some(action_name.clone());
                        self.update_slider_by_action(ui, &action_name, nx);
                    } else if action_name == "hold_run" {
                        self.run_pointer = Some(pid);
                        self.run_held = true;
                    } else {
                        self.execute_action(&action_name);
                    }
                    return;
                }

                if self.screen == ScreenId::Hud {
                    if nx < 0.42 && self.joy_pointer.is_none() {
                        self.joy_pointer = Some(pid);
                        self.update_joystick(ui, nx, ny);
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
                        if let Some(act) = self.active_slider_action.clone() {
                            self.update_slider_by_action(ui, &act, nx);
                        }
                    } else if self.joy_pointer == Some(pid) {
                        self.update_joystick(ui, nx, ny);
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
                self.pressed_element_id = None;
                if pid.is_none() || self.joy_pointer == pid {
                    self.joy_pointer = None;
                    self.move_input = Vec2::ZERO;
                    self.joystick_offset = Vec2::ZERO;
                }
                if pid.is_none() || self.look_pointer == pid {
                    self.look_pointer = None;
                }
                if pid.is_none() || self.run_pointer == pid {
                    self.run_pointer = None;
                    self.run_held = false;
                }
                if pid.is_none() || self.slider_pointer == pid {
                    self.slider_pointer = None;
                    self.active_slider_action = None;
                }
            }
            _ => {}
        }
    }

    #[cfg(target_os = "android")]
    fn joystick_center(&self, ui: &LuaUiRuntime) -> Vec2 {
        if let Some(scr) = ui.screens.get("hud") {
            let aspect = self.last_aspect.max(0.5);
            let resolved = resolve_screen_layout(
                scr,
                aspect,
                ui.safe_insets,
                |cond| self.is_visible(cond),
                |el| lookup_svg_aspect(ui, el),
            );
            if let Some(joy) = resolved.iter().find(|r| r.element.id == "joy_base") {
                return Vec2::new(joy.rect.x, joy.rect.y);
            }
        }
        Vec2::new(0.13, 0.74)
    }

    #[cfg(target_os = "android")]
    fn update_joystick(&mut self, ui: &LuaUiRuntime, nx: f32, ny: f32) {
        let center = self.joystick_center(ui);
        let aspect = self.last_aspect.max(0.5);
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
    fn update_slider_by_action(&mut self, ui: &LuaUiRuntime, action: &str, nx: f32) {
        let Some(scr) = ui.screens.get("settings") else {
            return;
        };
        let aspect = self.last_aspect.max(0.5);
        let resolved = resolve_screen_layout(
            scr,
            aspect,
            ui.safe_insets,
            |cond| self.is_visible(cond),
            |el| lookup_svg_aspect(ui, el),
        );
        let Some(item) = resolved
            .iter()
            .find(|r| r.element.kind == UiKind::Slider && r.element.action.as_deref() == Some(action))
        else {
            return;
        };
        let left = item.rect.left();
        let t = ((nx - left) / item.rect.w.max(0.01)).clamp(0.0, 1.0);
        let val = item.element.min + (item.element.max - item.element.min) * t;
        match action {
            "set_volume" => self.set_volume(val),
            "set_sensitivity" => self.sensitivity = val,
            "set_fov" => self.fov_deg = val.clamp(60.0, 120.0),
            _ => {}
        }
    }

    #[cfg(target_os = "android")]
    fn hit_test_ui(&self, ui: &LuaUiRuntime, nx: f32, ny: f32) -> Option<(String, String)> {
        let scr_name = screen_lua_name(self.screen);
        let scr = ui.screens.get(scr_name)?;
        let aspect = self.last_aspect.max(0.5);
        let resolved = resolve_screen_layout(
            scr,
            aspect,
            ui.safe_insets,
            |cond| self.is_visible(cond),
            |el| lookup_svg_aspect(ui, el),
        );
        for item in resolved.iter().rev() {
            let el = item.element;
            if !matches!(el.kind, UiKind::Button | UiKind::Toggle | UiKind::Slider) {
                continue;
            }
            let draw_w = if el.keep_aspect {
                lookup_svg_aspect(ui, el)
                    .map(|svg_aspect| (item.rect.h * svg_aspect / aspect).min(item.rect.w.max(0.05) * 1.4))
                    .unwrap_or(item.rect.w)
            } else {
                item.rect.w
            };
            let half_w = draw_w * 0.56;
            let half_h = item.rect.h * 0.56;
            if (nx - item.rect.x).abs() <= half_w && (ny - item.rect.y).abs() <= half_h {
                if let Some(act) = el.action.clone() {
                    return Some((el.id.clone(), act));
                }
            }
        }
        None
    }
}

#[allow(dead_code)]
fn _keep_helpers_used() {
    let _ = (screen_lua_name(ScreenId::Title),);
}
