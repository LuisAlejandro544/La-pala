//! Capa de diseño y guión en Lua 5.5.1 (`mlua`), textos `.txt` e iconos SVG 2 (`resvg`).

pub mod svg_atlas;
pub mod text_table;

use crate::game::StoryEvent;
use mlua::{Function, Lua, Table};
use std::collections::HashMap;
use text_table::TextTable;

pub struct LuaUiRuntime {
    lua: Lua,
    pub texts: TextTable,
    pub current_stage: String,
    pub svg_textures: HashMap<String, svg_atlas::RgbaImage>,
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
        lua.globals().set("Layout", layout)?;
        lua.globals().set("Story", story)?;

        Ok(Self {
            lua,
            texts,
            current_stage: "WAKE_UP_KNOCK".to_string(),
            svg_textures: HashMap::new(),
        })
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
        };
        let story: Table = self.lua.globals().get("Story")?;
        let next_fn: Function = story.get("next_stage")?;
        let next: String = next_fn.call((self.current_stage.clone(), ev_name))?;
        self.current_stage = next.clone();
        Ok(next)
    }

    pub fn load_svg(&mut self, key: &str, svg_bytes: &[u8], width: u32, height: u32) -> Result<(), String> {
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
            let mut asset = am.open(&cpath).ok_or_else(|| format!("Asset no encontrado: {path}"))?;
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
            texts.parse_and_merge(&read_str(tf)?);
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
            ("ui/svg/joystick_base.svg", 180, 180),
            ("ui/svg/joystick_knob.svg", 96, 96),
            ("ui/svg/crosshair.svg", 48, 48),
            ("ui/svg/icon_box.svg", 96, 96),
            ("ui/svg/icon_door.svg", 96, 96),
            ("ui/svg/icon_spade_alert.svg", 256, 160),
            ("ui/svg/icon_audio_on.svg", 96, 96),
            ("ui/svg/icon_audio_off.svg", 96, 96),
        ] {
            let cpath = CString::new(svg).map_err(|e| e.to_string())?;
            if let Some(mut asset) = am.open(&cpath) {
                if let Ok(buf) = asset.buffer() {
                    let _ = rt.load_svg(svg, buf, w, h);
                }
            }
        }
        Ok(rt)
    }
}
