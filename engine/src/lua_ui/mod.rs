//! Capa de diseño y guión en Lua 5.5.1 (`mlua`), tablas de texto `.txt`,
//! animaciones declarativas (`animations.lua`), layout responsivo (anclajes/Flexbox)
//! e iconos / paneles 9-slice SVG 2 (`resvg`).

pub mod anim;
pub mod layout_solver;
pub mod svg_atlas;
pub mod text_table;

use crate::game::{StoryEvent, StoryStage};
use anim::AnimSpec;
use mlua::{Function, Lua, Table};
use std::collections::HashMap;
use text_table::TextTable;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiKind {
    Container,
    Svg,
    Button,
    Panel,
    Text,
    Toggle,
    Slider,
}

#[derive(Debug, Clone)]
pub struct UiElement {
    pub id: String,
    pub kind: UiKind,
    pub key: Option<String>,
    pub bind: Option<String>,
    pub asset: Option<String>,
    pub svg: Option<String>,
    pub svg_on: Option<String>,
    pub svg_off: Option<String>,
    pub action: Option<String>,
    pub visible_if: Option<String>,
    pub align: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub size: f32,
    pub min: f32,
    pub max: f32,
    pub keep_aspect: bool,
    // Layout responsivo (anclajes + Flexbox)
    pub anchor: Option<String>,
    pub offset_x: f32,
    pub offset_y: f32,
    pub flex_direction: Option<String>,
    pub justify: Option<String>,
    pub align_items: Option<String>,
    pub gap: f32,
    pub padding: [f32; 4],
    pub flex_grow: f32,
    pub children: Vec<UiElement>,
    // Estilo comercial (9-slice + sombra)
    pub nine_slice: Option<String>,
    pub shadow: bool,
    // Jerarquía tipográfica multi-peso ("title" | "button" | "normal" | "small")
    pub font_weight: String,
    // Preset de animación declarativa definida en `animations.lua`
    pub anim_preset: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UiScreen {
    pub backdrop: String,
    pub elements: Vec<UiElement>,
}

#[derive(Debug, Clone)]
pub struct StageMeta {
    pub objective_key: String,
    pub dialogue_key: String,
    pub objective_icon: String,
}

pub struct LuaUiRuntime {
    lua: Option<Lua>,
    pub texts: TextTable,
    pub current_stage: String,
    pub screens: HashMap<String, UiScreen>,
    pub stages: HashMap<String, StageMeta>,
    pub anim_presets: HashMap<String, AnimSpec>,
    pub safe_insets: [f32; 4],
    pub svg_textures: HashMap<String, svg_atlas::RgbaImage>,
}

pub fn normalize_asset_key(raw: &str) -> String {
    if raw.starts_with("ui/") {
        raw.to_string()
    } else {
        format!("ui/{raw}")
    }
}

/// Resuelve un estilo 9-slice declarado en Lua (ej. `"kraft"`) a la clave de textura SVG cargada.
pub fn nine_slice_asset_key(style: &str) -> Option<&'static str> {
    match style {
        "kraft" => Some("ui/svg/panel_kraft_9s.svg"),
        "dark" => Some("ui/svg/panel_dark_9s.svg"),
        "steel" => Some("ui/svg/panel_steel_9s.svg"),
        "danger" => Some("ui/svg/panel_danger_9s.svg"),
        "success" => Some("ui/svg/panel_success_9s.svg"),
        "amber" => Some("ui/svg/badge_amber_9s.svg"),
        "shadow" => Some("ui/svg/ui_shadow_9s.svg"),
        _ => None,
    }
}

pub fn stage_to_lua_name(stage: StoryStage) -> &'static str {
    match stage {
        StoryStage::WakeUpKnock => "WAKE_UP_KNOCK",
        StoryStage::OpenFrontDoor => "OPEN_FRONT_DOOR",
        StoryStage::PickupBox => "PICKUP_BOX",
        StoryStage::GoToKitchen => "GO_TO_KITCHEN",
        StoryStage::OpenBoxReveal => "OPEN_BOX_REVEAL",
        StoryStage::SpadeShock => "SPADE_SHOCK",
        StoryStage::PhoneRinging => "PHONE_RINGING",
        StoryStage::HangUpCall => "HANG_UP_CALL",
        StoryStage::CloseFrontDoor => "CLOSE_FRONT_DOOR",
        StoryStage::DoorCloseCutscene => "DOOR_CLOSE_CUTSCENE",
        StoryStage::EscapeWindow => "ESCAPE_WINDOW",
        StoryStage::WindowTripCinematic => "WINDOW_TRIP_CINEMATIC",
        StoryStage::NightmareJumpscare => "NIGHTMARE_JUMPSCARE",
        StoryStage::DreamCityRoam => "DREAM_CITY_ROAM",
        StoryStage::ChapalaEnterCutscene => "CHAPALA_ENTER_CUTSCENE",
        StoryStage::ChapalaEscape => "CHAPALA_ESCAPE",
        StoryStage::ChapalaScreamer => "CHAPALA_SCREAMER",
        StoryStage::WorkMeterFull => "WORK_METER_FULL",
        StoryStage::CaughtByShovels => "CAUGHT_BY_SHOVELS",
        StoryStage::CaughtByJob => "CAUGHT_BY_JOB",
        StoryStage::Escaped => "ESCAPED",
        StoryStage::FreeRoam => "FREE_ROAM",
    }
}

impl LuaUiRuntime {
    pub fn from_sources(
        theme_src: &str,
        layout_src: &str,
        story_src: &str,
        anim_src: Option<&str>,
        texts: TextTable,
    ) -> mlua::Result<Self> {
        let lua = Lua::new();
        let theme: Table = lua.load(theme_src).set_name("theme.lua").eval()?;
        let layout: Table = lua.load(layout_src).set_name("layout.lua").eval()?;
        let story: Table = lua.load(story_src).set_name("story_flow.lua").eval()?;
        lua.globals().set("Theme", theme.clone())?;
        lua.globals().set("Layout", layout.clone())?;
        lua.globals().set("Story", story.clone())?;

        let anim_presets = if let Some(src) = anim_src {
            match lua.load(src).set_name("animations.lua").eval::<Table>() {
                Ok(anim_tbl) => {
                    let _ = lua.globals().set("Animations", anim_tbl.clone());
                    parse_anim_presets(&anim_tbl).unwrap_or_default()
                }
                Err(err) => {
                    log::warn!("No se pudo evaluar animations.lua: {err}");
                    HashMap::new()
                }
            }
        } else {
            HashMap::new()
        };

        let safe_insets = parse_safe_insets(&theme).unwrap_or(layout_solver::DEFAULT_SAFE_INSETS);
        let screens = parse_screens(&layout).unwrap_or_default();
        let stages = parse_stages(&story).unwrap_or_default();

        Ok(Self {
            lua: Some(lua),
            texts,
            current_stage: "WAKE_UP_KNOCK".to_string(),
            screens,
            stages,
            anim_presets,
            safe_insets,
            svg_textures: HashMap::new(),
        })
    }

    /// Respaldo mínimo en caso de error leyendo algún script Lua para evitar pantalla negra.
    pub fn fallback() -> Self {
        let mut texts = TextTable::new();
        texts.parse_and_merge(
            "title_tagline=Te tocaron la puerta...\nbtn_play=JUGAR\nbtn_settings=AJUSTES\nbtn_controls=CONTROLES\nbtn_back=VOLVER\nbtn_resume=SEGUIR\nbtn_restart=REINICIAR\nbtn_title=INICIO\nbtn_interact=USAR\npause_title=PAUSA\nsettings_title=AJUSTES\ncontrols_title=CONTROLES\n",
        );
        Self {
            lua: None,
            texts,
            current_stage: "WAKE_UP_KNOCK".to_string(),
            screens: HashMap::new(),
            stages: HashMap::new(),
            anim_presets: HashMap::new(),
            safe_insets: layout_solver::DEFAULT_SAFE_INSETS,
            svg_textures: HashMap::new(),
        }
    }

    /// Reenvía un evento del motor Rust a `Story.next_stage(current, event)` en Lua 5.5.1.
    pub fn dispatch_story_event(&mut self, event: StoryEvent) -> mlua::Result<String> {
        let ev_name = match event {
            StoryEvent::BedroomDoorOpened => "bedroom_door_opened",
            StoryEvent::FrontDoorOpened => "front_door_opened",
            StoryEvent::BoxPickedUp => "box_picked_up",
            StoryEvent::BoxPlacedKitchen => "box_placed_kitchen",
            StoryEvent::BoxOpened => "box_opened",
            StoryEvent::BackstepFinished => "backstep_finished",
            StoryEvent::PhonePickedUp => "phone_picked_up",
            StoryEvent::CallHungUp => "call_hung_up",
            StoryEvent::FrontDoorSlamStarted => "front_door_slam_started",
            StoryEvent::CaughtByShovels => "caught_by_shovels",
            StoryEvent::DoorCutsceneFinished => "door_cutscene_finished",
            StoryEvent::CaughtByJob => "caught_by_job",
            StoryEvent::WindowEscaped => "window_escaped",
            StoryEvent::TripJumpscareTriggered => "trip_jumpscare_triggered",
            StoryEvent::JumpscareRecovered => "jumpscare_recovered",
            StoryEvent::EnteredChapala => "entered_chapala",
            StoryEvent::ChapalaCutsceneFinished => "chapala_cutscene_finished",
            StoryEvent::ChapalaCaughtScreamer => "chapala_caught_screamer",
            StoryEvent::ChapalaScreamerEnded => "chapala_screamer_ended",
            StoryEvent::WorkMeterDepleted => "work_meter_depleted",
        };
        if let Some(lua) = &self.lua {
            let story: Table = lua.globals().get("Story")?;
            let next_fn: Function = story.get("next_stage")?;
            let next: String = next_fn.call((self.current_stage.clone(), ev_name))?;
            self.current_stage = next.clone();
            Ok(next)
        } else {
            Ok(self.current_stage.clone())
        }
    }

    pub fn stage_meta(&self, stage: StoryStage) -> Option<&StageMeta> {
        self.stages.get(stage_to_lua_name(stage))
    }

    pub fn anim_spec(&self, el: &UiElement) -> Option<&AnimSpec> {
        let preset = el.anim_preset.as_deref()?;
        self.anim_presets.get(preset)
    }

    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.texts.get(key)
    }

    pub fn load_svg(
        &mut self,
        key: &str,
        svg_bytes: &[u8],
        width: u32,
        height: u32,
    ) -> Result<(), String> {
        let img = svg_atlas::rasterize_svg(svg_bytes, width, height)?;
        self.svg_textures.insert(key.to_string(), img);
        Ok(())
    }

    #[cfg(target_os = "android")]
    pub fn from_android_assets(app: &android_activity::AndroidApp) -> Result<Self, String> {
        Self::from_android_assets_cached(app, None)
    }

    #[cfg(target_os = "android")]
    pub fn from_android_assets_cached(
        app: &android_activity::AndroidApp,
        cache_dir: Option<&std::path::Path>,
    ) -> Result<Self, String> {
        use std::ffi::CString;
        let am = app.asset_manager();
        let read_str = |path: &str| -> Result<String, String> {
            let cpath = CString::new(path).map_err(|e| e.to_string())?;
            let mut asset = am
                .open(&cpath)
                .ok_or_else(|| format!("Asset no encontrado: {path}"))?;
            let bytes = asset.buffer().map_err(|e| e.to_string())?;
            String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())
        };

        let theme_src = read_str("ui/theme.lua")?;
        let layout_src = read_str("ui/layout.lua")?;
        let story_src = read_str("ui/story_flow.lua")?;
        let anim_src = read_str("ui/animations.lua").ok();

        let mut texts = TextTable::new();
        for tf in [
            "ui/texts/es_ui.txt",
            "ui/texts/es_objectives.txt",
            "ui/texts/es_dialogues.txt",
            "ui/texts/es_controls.txt",
        ] {
            match read_str(tf) {
                Ok(content) => texts.parse_and_merge(&content),
                Err(err) => log::warn!("No se pudo leer {tf}: {err}"),
            }
        }

        let mut rt = Self::from_sources(
            &theme_src,
            &layout_src,
            &story_src,
            anim_src.as_deref(),
            texts,
        )
        .map_err(|e| e.to_string())?;

        let mut cache_hits = 0usize;
        let mut cache_misses = 0usize;

        for (svg, w, h) in [
            ("ui/svg/logo_pala.svg", 512, 256),
            ("ui/svg/btn_play.svg", 240, 84),
            ("ui/svg/btn_settings.svg", 240, 84),
            ("ui/svg/btn_controls.svg", 240, 84),
            ("ui/svg/btn_pause.svg", 96, 96),
            ("ui/svg/btn_back.svg", 240, 84),
            ("ui/svg/btn_interact.svg", 128, 128),
            ("ui/svg/btn_flashlight.svg", 128, 128),
            ("ui/svg/btn_flashlight_off.svg", 128, 128),
            ("ui/svg/btn_run.svg", 128, 128),
            ("ui/svg/btn_run_active.svg", 128, 128),
            ("ui/svg/joystick_base.svg", 180, 180),
            ("ui/svg/joystick_knob.svg", 96, 96),
            ("ui/svg/crosshair.svg", 48, 48),
            ("ui/svg/icon_box.svg", 96, 96),
            ("ui/svg/icon_door.svg", 96, 96),
            ("ui/svg/icon_phone.svg", 96, 96),
            ("ui/svg/icon_window.svg", 96, 96),
            ("ui/svg/icon_spade_alert.svg", 256, 160),
            ("ui/svg/icon_audio_on.svg", 96, 96),
            ("ui/svg/icon_audio_off.svg", 96, 96),
            // Paneles 9-slice SVG 2 con degradados y sombra suave universal
            ("ui/svg/panel_kraft_9s.svg", 192, 192),
            ("ui/svg/panel_dark_9s.svg", 192, 192),
            ("ui/svg/panel_steel_9s.svg", 192, 192),
            ("ui/svg/panel_danger_9s.svg", 192, 192),
            ("ui/svg/panel_success_9s.svg", 192, 192),
            ("ui/svg/badge_amber_9s.svg", 192, 192),
            ("ui/svg/ui_shadow_9s.svg", 192, 192),
        ] {
            let cpath = CString::new(svg).map_err(|e| e.to_string())?;
            if let Some(mut asset) = am.open(&cpath) {
                if let Ok(buf) = asset.buffer() {
                    let hash = crate::assets::cache::fnv1a_64(buf);
                    if let Some(pixels) =
                        cache_dir.and_then(|d| crate::assets::cache::load_svg_cache(d, svg, w, h, hash))
                    {
                        rt.svg_textures.insert(
                            svg.to_string(),
                            svg_atlas::RgbaImage {
                                width: w,
                                height: h,
                                pixels,
                            },
                        );
                        cache_hits += 1;
                        continue;
                    }
                    match rt.load_svg(svg, buf, w, h) {
                        Ok(()) => {
                            cache_misses += 1;
                            if let (Some(d), Some(img)) = (cache_dir, rt.svg_textures.get(svg)) {
                                let _ = crate::assets::cache::save_svg_cache(
                                    d,
                                    svg,
                                    w,
                                    h,
                                    hash,
                                    &img.pixels,
                                );
                            }
                        }
                        Err(err) => {
                            log::warn!("No se pudo rasterizar SVG {svg}: {err}");
                        }
                    }
                }
            }
        }
        if cache_dir.is_some() {
            log::info!("Caché SVG: {cache_hits} aciertos, {cache_misses} rasterizados.");
        }
        Ok(rt)
    }
}

fn parse_safe_insets(theme: &Table) -> mlua::Result<[f32; 4]> {
    let sa: Table = theme.get("safe_area")?;
    Ok([
        sa.get::<Option<f32>>("left")?.unwrap_or(0.022),
        sa.get::<Option<f32>>("top")?.unwrap_or(0.026),
        sa.get::<Option<f32>>("right")?.unwrap_or(0.022),
        sa.get::<Option<f32>>("bottom")?.unwrap_or(0.028),
    ])
}

fn parse_anim_presets(anim_tbl: &Table) -> mlua::Result<HashMap<String, AnimSpec>> {
    let mut out = HashMap::new();
    let presets: Table = anim_tbl.get("presets")?;
    for pair in presets.pairs::<String, Table>() {
        let (name, t) = pair?;
        out.insert(
            name,
            AnimSpec {
                enter: t
                    .get::<Option<String>>("enter")?
                    .unwrap_or_else(|| "none".to_string()),
                duration: t.get::<Option<f32>>("duration")?.unwrap_or(0.24),
                delay: t.get::<Option<f32>>("delay")?.unwrap_or(0.0),
                easing: t
                    .get::<Option<String>>("easing")?
                    .unwrap_or_else(|| "out_cubic".to_string()),
                idle: t
                    .get::<Option<String>>("idle")?
                    .unwrap_or_else(|| "none".to_string()),
                idle_speed: t.get::<Option<f32>>("idle_speed")?.unwrap_or(0.0),
                idle_amp: t.get::<Option<f32>>("idle_amp")?.unwrap_or(0.0),
                press_scale: t.get::<Option<f32>>("press_scale")?.unwrap_or(1.0),
            },
        );
    }
    Ok(out)
}

fn parse_padding(t: &Table) -> [f32; 4] {
    if let Ok(Some(pt)) = t.get::<Option<Table>>("padding") {
        let mut arr = [0.0_f32; 4];
        for (i, v) in pt.sequence_values::<f32>().take(4).enumerate() {
            if let Ok(f) = v {
                arr[i] = f.max(0.0);
            }
        }
        arr
    } else {
        [0.0; 4]
    }
}

fn parse_element(t: &Table) -> mlua::Result<Option<UiElement>> {
    let kind_str: String = t.get::<Option<String>>("kind")?.unwrap_or_default();
    let kind = match kind_str.as_str() {
        "container" => UiKind::Container,
        "svg" => UiKind::Svg,
        "button" => UiKind::Button,
        "panel" => UiKind::Panel,
        "text" => UiKind::Text,
        "toggle" => UiKind::Toggle,
        "slider" => UiKind::Slider,
        _ => return Ok(None),
    };

    let mut children = Vec::new();
    if let Ok(Some(ch_tbl)) = t.get::<Option<Table>>("children") {
        for item in ch_tbl.sequence_values::<Table>() {
            let ct = item?;
            if let Some(child) = parse_element(&ct)? {
                children.push(child);
            }
        }
    }

    let default_weight = match kind {
        UiKind::Button | UiKind::Toggle => "button",
        _ => "normal",
    };

    Ok(Some(UiElement {
        id: t.get::<Option<String>>("id")?.unwrap_or_default(),
        kind,
        key: t.get::<Option<String>>("key")?,
        bind: t.get::<Option<String>>("bind")?,
        asset: t.get::<Option<String>>("asset")?,
        svg: t.get::<Option<String>>("svg")?,
        svg_on: t.get::<Option<String>>("svg_on")?,
        svg_off: t.get::<Option<String>>("svg_off")?,
        action: t.get::<Option<String>>("action")?,
        visible_if: t.get::<Option<String>>("visible_if")?,
        align: t
            .get::<Option<String>>("align")?
            .unwrap_or_else(|| "center".to_string()),
        x: t.get::<Option<f32>>("x")?.unwrap_or(0.5),
        y: t.get::<Option<f32>>("y")?.unwrap_or(0.5),
        w: t.get::<Option<f32>>("w")?.unwrap_or(0.1),
        h: t.get::<Option<f32>>("h")?.unwrap_or(0.1),
        size: t.get::<Option<f32>>("size")?.unwrap_or(0.03),
        min: t.get::<Option<f32>>("min")?.unwrap_or(0.4),
        max: t.get::<Option<f32>>("max")?.unwrap_or(2.2),
        keep_aspect: t.get::<Option<bool>>("keep_aspect")?.unwrap_or(false),
        anchor: t.get::<Option<String>>("anchor")?,
        offset_x: t.get::<Option<f32>>("offset_x")?.unwrap_or(0.0),
        offset_y: t.get::<Option<f32>>("offset_y")?.unwrap_or(0.0),
        flex_direction: t.get::<Option<String>>("flex_direction")?,
        justify: t.get::<Option<String>>("justify")?,
        align_items: t.get::<Option<String>>("align_items")?,
        gap: t.get::<Option<f32>>("gap")?.unwrap_or(0.0),
        padding: parse_padding(t),
        flex_grow: t.get::<Option<f32>>("flex_grow")?.unwrap_or(0.0),
        children,
        nine_slice: t.get::<Option<String>>("nine_slice")?,
        shadow: t.get::<Option<bool>>("shadow")?.unwrap_or(false),
        font_weight: t
            .get::<Option<String>>("font_weight")?
            .unwrap_or_else(|| default_weight.to_string()),
        anim_preset: t.get::<Option<String>>("anim")?,
    }))
}

fn parse_screens(layout: &Table) -> mlua::Result<HashMap<String, UiScreen>> {
    let mut out = HashMap::new();
    let screens_tbl: Table = layout.get("screens")?;
    for pair in screens_tbl.pairs::<String, Table>() {
        let (name, scr_tbl) = pair?;
        let backdrop: String = scr_tbl
            .get::<Option<String>>("backdrop")?
            .unwrap_or_else(|| "none".to_string());
        let mut elements = Vec::new();
        if let Ok(el_tbl) = scr_tbl.get::<Table>("elements") {
            for item in el_tbl.sequence_values::<Table>() {
                let t = item?;
                if let Some(el) = parse_element(&t)? {
                    elements.push(el);
                }
            }
        }
        out.insert(name, UiScreen { backdrop, elements });
    }
    Ok(out)
}

fn parse_stages(story: &Table) -> mlua::Result<HashMap<String, StageMeta>> {
    let mut out = HashMap::new();
    let stages_tbl: Table = story.get("stages")?;
    for pair in stages_tbl.pairs::<String, Table>() {
        let (name, st) = pair?;
        out.insert(
            name,
            StageMeta {
                objective_key: st.get::<Option<String>>("objective_key")?.unwrap_or_default(),
                dialogue_key: st.get::<Option<String>>("dialogue_key")?.unwrap_or_default(),
                objective_icon: st
                    .get::<Option<String>>("objective_icon")?
                    .unwrap_or_else(|| "svg/icon_box.svg".to_string()),
            },
        );
    }
    Ok(out)
}
