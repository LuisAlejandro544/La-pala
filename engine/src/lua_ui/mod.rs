//! Capa de diseño y guión en Lua 5.5.1 (`mlua`), textos `.txt` e iconos SVG 2 (`resvg`).

pub mod svg_atlas;
pub mod text_table;

use crate::game::{StoryEvent, StoryStage};
use mlua::{Function, Lua, Table};
use std::collections::HashMap;
use text_table::TextTable;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiKind {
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
    pub svg_textures: HashMap<String, svg_atlas::RgbaImage>,
}

pub fn normalize_asset_key(raw: &str) -> String {
    if raw.starts_with("ui/") {
        raw.to_string()
    } else {
        format!("ui/{raw}")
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
        texts: TextTable,
    ) -> mlua::Result<Self> {
        let lua = Lua::new();
        let theme: Table = lua.load(theme_src).set_name("theme.lua").eval()?;
        let layout: Table = lua.load(layout_src).set_name("layout.lua").eval()?;
        let story: Table = lua.load(story_src).set_name("story_flow.lua").eval()?;
        lua.globals().set("Theme", theme)?;
        lua.globals().set("Layout", layout.clone())?;
        lua.globals().set("Story", story.clone())?;

        let screens = parse_screens(&layout).unwrap_or_default();
        let stages = parse_stages(&story).unwrap_or_default();

        Ok(Self {
            lua: Some(lua),
            texts,
            current_stage: "WAKE_UP_KNOCK".to_string(),
            screens,
            stages,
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

        let mut rt = Self::from_sources(&theme_src, &layout_src, &story_src, texts)
            .map_err(|e| e.to_string())?;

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
        ] {
            let cpath = CString::new(svg).map_err(|e| e.to_string())?;
            if let Some(mut asset) = am.open(&cpath) {
                if let Ok(buf) = asset.buffer() {
                    if let Err(err) = rt.load_svg(svg, buf, w, h) {
                        log::warn!("No se pudo rasterizar SVG {svg}: {err}");
                    }
                }
            }
        }
        Ok(rt)
    }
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
                let kind_str: String = t.get::<Option<String>>("kind")?.unwrap_or_default();
                let kind = match kind_str.as_str() {
                    "svg" => UiKind::Svg,
                    "button" => UiKind::Button,
                    "panel" => UiKind::Panel,
                    "text" => UiKind::Text,
                    "toggle" => UiKind::Toggle,
                    "slider" => UiKind::Slider,
                    _ => continue,
                };
                elements.push(UiElement {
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
                });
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
