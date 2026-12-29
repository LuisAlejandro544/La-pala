//! Resolución de textos, jerarquía tipográfica (`FontRole`), etiquetas dinámicas,
//! ajustes de línea, colores/estilos 9-slice de toggles y subtítulos.

#[cfg(target_os = "android")]
use super::font::FontRole;
#[cfg(target_os = "android")]
use crate::game::{GameSimulation, InteractTarget, StoryStage};
#[cfg(target_os = "android")]
use crate::lua_ui::{LuaUiRuntime, UiElement, UiKind};

#[cfg(target_os = "android")]
pub(crate) const DEFAULT_TEXT_WRAP: usize = 38;

#[cfg(target_os = "android")]
pub(crate) fn element_wrap_chars(id: &str) -> usize {
    match id {
        "obj_text" => 28,
        "subtitle_txt" => 48,
        "prompt_text" => 26,
        "ending_desc" => 34,
        "more_version" => 32,
        "more_body" => 44,
        "more_roadmap" => 44,
        "more_license" => 42,
        "work_label" => 32,
        "loading_status" => 40,
        "loading_tip" => 48,
        _ => DEFAULT_TEXT_WRAP,
    }
}

#[cfg(target_os = "android")]
pub(crate) fn element_font_role(el: &UiElement) -> FontRole {
    match el.id.as_str() {
        "logo" | "heading" | "ending_title" => FontRole::Title,
        "btn_flash" | "btn_run" | "work_label" => FontRole::Small,
        _ => FontRole::from_name(&el.font_weight),
    }
}

#[cfg(target_os = "android")]
pub(crate) fn text_cache_key(text: &str, role: FontRole, wrap_chars: usize) -> String {
    format!("{}|{wrap_chars}|{text}", role.as_key())
}

#[cfg(target_os = "android")]
pub(crate) fn toggle_nine_slice_style(id: &str, sim: &GameSimulation) -> &'static str {
    let active = match id {
        "btn_audio" => sim.audio_enabled,
        "btn_quality" | "btn_fps" => true,
        "lbl_fixed" => return "danger",
        "flt_vhs" => sim.filters.vhs,
        "flt_bloom" => sim.filters.bloom,
        "flt_nv" => sim.filters.night_vision,
        "flt_cine" => sim.filters.cinematic,
        _ => false,
    };
    if active { "amber" } else { "steel" }
}

#[cfg(target_os = "android")]
pub(crate) fn toggle_colors(id: &str, sim: &GameSimulation) -> ([f32; 4], [f32; 4]) {
    let active = match id {
        "btn_audio" => sim.audio_enabled,
        "btn_quality" | "btn_fps" => true,
        "lbl_fixed" => return ([0.78, 0.24, 0.22, 0.95], [0.22, 0.08, 0.08, 0.94]),
        "flt_vhs" => sim.filters.vhs,
        "flt_bloom" => sim.filters.bloom,
        "flt_nv" => sim.filters.night_vision,
        "flt_cine" => sim.filters.cinematic,
        _ => false,
    };
    if active {
        ([0.90, 0.64, 0.24, 0.96], [0.24, 0.16, 0.09, 0.94])
    } else {
        ([0.44, 0.36, 0.30, 0.90], [0.12, 0.10, 0.09, 0.90])
    }
}

#[cfg(target_os = "android")]
pub(crate) fn resolve_dialogue_text(sim: &GameSimulation, ui: &LuaUiRuntime) -> Option<String> {
    let full = if let Some(custom_key) = sim.custom_dialogue_key.as_deref() {
        ui.text(custom_key)
    } else {
        let meta = ui.stage_meta(sim.story.stage)?;
        ui.text(&meta.dialogue_key)
    };
    if full.is_empty() {
        return None;
    }
    Some(full.to_string())
}

#[cfg(target_os = "android")]
pub(crate) fn resolve_prompt_name(sim: &GameSimulation, ui: &LuaUiRuntime) -> Option<String> {
    let prompt = sim.active_prompt?;
    let name = match prompt {
        InteractTarget::BedroomDoor => ui.text("prompt_bedroom_door").to_string(),
        InteractTarget::FrontDoor => ui.text("prompt_front_door").to_string(),
        InteractTarget::PatioDoor => ui.text("prompt_patio_door").to_string(),
        InteractTarget::PorchBox => ui.text("prompt_porch_box").to_string(),
        InteractTarget::KitchenIslandDrop => ui.text("prompt_kitchen_drop").to_string(),
        InteractTarget::KitchenBoxOpen => ui.text("prompt_kitchen_open").to_string(),
        InteractTarget::BedroomPhone => ui.text("prompt_phone").to_string(),
        InteractTarget::HangUpPhone => ui.text("prompt_hangup").to_string(),
        InteractTarget::EscapeWindow(idx) => sim
            .manifest
            .as_ref()
            .and_then(|m| m.props.escape_windows.get(idx))
            .filter(|w| !w.label.is_empty())
            .map(|w| w.label.clone())
            .unwrap_or_else(|| ui.text("prompt_window").to_string()),
        InteractTarget::LightSwitch(idx) => sim
            .manifest
            .as_ref()
            .and_then(|m| m.switches.get(idx))
            .filter(|s| !s.label.is_empty())
            .map(|s| s.label.clone())
            .unwrap_or_else(|| "Interruptor".to_string()),
        InteractTarget::InspectSpade => ui.text("prompt_spade").to_string(),
        InteractTarget::InspectPc => ui.text("prompt_pc").to_string(),
        InteractTarget::GamingChair => {
            if sim.sitting_on_chair {
                ui.text("prompt_chair_stand").to_string()
            } else {
                ui.text("prompt_chair_sit").to_string()
            }
        }
        InteractTarget::Wardrobe(idx) => {
            let is_open = sim.wardrobe_open.get(idx).copied().unwrap_or(false);
            let key = if is_open { "prompt_wardrobe_close" } else { "prompt_wardrobe_open" };
            ui.text(key).to_string()
        }
        InteractTarget::AtticHatch => {
            let key = if sim.attic_hatch_open { "prompt_attic_close" } else { "prompt_attic_open" };
            ui.text(key).to_string()
        }
        InteractTarget::CityPoi(idx) => sim
            .manifest
            .as_ref()
            .and_then(|m| m.city.as_ref())
            .and_then(|c| c.pois.get(idx))
            .map(|p| {
                if !p.label.is_empty() {
                    p.label.clone()
                } else {
                    match p.kind.as_str() {
                        "closed_shop" => ui.text("prompt_shop_closed").to_string(),
                        "home" => ui.text("prompt_home_door").to_string(),
                        _ => ui.text("prompt_shelf").to_string(),
                    }
                }
            })
            .unwrap_or_else(|| ui.text("prompt_shelf").to_string()),
    };
    if name.is_empty() { None } else { Some(name) }
}

#[cfg(target_os = "android")]
pub(crate) fn resolve_element_text(
    el: &UiElement,
    sim: &GameSimulation,
    ui: &LuaUiRuntime,
) -> Option<String> {
    if let Some(bind) = el.bind.as_deref() {
        let raw = match bind {
            "objective" => {
                let meta = ui.stage_meta(sim.story.stage)?;
                ui.text(&meta.objective_key).to_string()
            }
            "dialogue" => return resolve_dialogue_text(sim, ui),
            "prompt_name" => return resolve_prompt_name(sim, ui),
            "work_label" => {
                let lbl = ui.text("work_meter_label");
                let prefix = if lbl.is_empty() { "GANAS DE CHAMBEAR" } else { lbl };
                format!("{prefix}: {}%", sim.work_meter.round() as i32)
            }
            "loading_title" => {
                let key = if sim.loading_mode == crate::game::LoadingMode::Startup {
                    "loading_title_startup"
                } else {
                    "loading_title_match"
                };
                let t = ui.text(key);
                if t.is_empty() { "CARGANDO...".to_string() } else { t.to_string() }
            }
            "loading_status" => {
                let t = ui.text(&sim.loading_status_key);
                if t.is_empty() { "Preparando motor Vulkan 1.1...".to_string() } else { t.to_string() }
            }
            "loading_pct" => {
                format!("{}%", (sim.loading_progress.clamp(0.0, 1.0) * 100.0).round() as i32)
            }
            "loading_tip" => {
                let tips = [
                    "loading_tip_1",
                    "loading_tip_2",
                    "loading_tip_3",
                    "loading_tip_4",
                ];
                let idx = ((sim.time_sec / 3.2) as usize) % tips.len();
                let t = ui.text(tips[idx]);
                if t.is_empty() {
                    "Usa audífonos para escuchar lo que se acerca.".to_string()
                } else {
                    t.to_string()
                }
            }
            "ending_title" => match sim.story.stage {
                StoryStage::CaughtByJob => ui.text("ending_caught_title").to_string(),
                StoryStage::CaughtByShovels => ui.text("ending_shovels_title").to_string(),
                StoryStage::WorkMeterFull => ui.text("ending_work_title").to_string(),
                _ => ui.text("ending_escaped_title").to_string(),
            },
            "ending_desc" => match sim.story.stage {
                StoryStage::CaughtByJob => ui.text("ending_caught_desc").to_string(),
                StoryStage::CaughtByShovels => ui.text("ending_shovels_desc").to_string(),
                StoryStage::WorkMeterFull => ui.text("ending_work_desc").to_string(),
                _ => ui.text("ending_escaped_desc").to_string(),
            },
            _ => return None,
        };
        if raw.is_empty() {
            return None;
        }
        return Some(raw);
    }
    if let Some(k) = el.key.as_deref() {
        let base = ui.text(k);
        match k {
            "opt_audio" if el.kind == UiKind::Toggle => {
                let st = if sim.audio_enabled { "SI" } else { "NO" };
                return Some(format!("{base}: {st}"));
            }
            "opt_sensitivity" if el.kind == UiKind::Slider => {
                return Some(format!("{base}: {:.1}x", sim.sensitivity));
            }
            "opt_volume" if el.kind == UiKind::Slider => {
                let pct = (sim.volume * 100.0).round() as i32;
                return Some(format!("{base}: {pct}%"));
            }
            "opt_fov" if el.kind == UiKind::Slider => {
                return Some(format!("{base}: {}", sim.fov_deg.round() as i32));
            }
            "opt_quality" => {
                return Some(format!("{base}: {}", sim.quality.label()));
            }
            "opt_fps" => {
                return Some(format!("{base}: {}", sim.target_fps.value()));
            }
            "opt_filter_default" => {
                return Some(format!("{base}: FIJO"));
            }
            "opt_filter_vhs" => {
                return Some(format!("{base}: {}", if sim.filters.vhs { "SI" } else { "NO" }));
            }
            "opt_filter_bloom" => {
                return Some(format!("{base}: {}", if sim.filters.bloom { "SI" } else { "NO" }));
            }
            "opt_filter_nv" => {
                return Some(format!(
                    "{base}: {}",
                    if sim.filters.night_vision { "SI" } else { "NO" }
                ));
            }
            "opt_filter_cine" => {
                return Some(format!(
                    "{base}: {}",
                    if sim.filters.cinematic { "SI" } else { "NO" }
                ));
            }
            "btn_flashlight" => {
                return Some(if sim.flashlight_on {
                    "LUZ: ON".to_string()
                } else {
                    "LUZ: OFF".to_string()
                });
            }
            "btn_interact" => {
                if sim.active_prompt == Some(InteractTarget::HangUpPhone) {
                    let hang = ui.text("btn_hangup");
                    return Some(if hang.is_empty() { "COLGAR".to_string() } else { hang.to_string() });
                }
            }
            "btn_run" => {
                return Some(if sim.exhausted {
                    "AGOTADO".to_string()
                } else {
                    "CORRER".to_string()
                });
            }
            _ => {}
        }
        if !base.is_empty() {
            return Some(base.to_string());
        }
    }
    None
}
