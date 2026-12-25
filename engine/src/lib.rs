//! Motor propio 3D "La pala"
//! Arquitectura modular en Rust 1.100.1 (edición 2024):
//! - `vulkan`: renderizado real y estricto en Vulkan 1.1 (sin OpenGL).
//! - `lua_ui`: VM de Lua 5.5.1, tablas de texto `.txt` y rasterización SVG 2 (`resvg`).
//! - `assets`: carga de modelos `.glb` (glTF 2.0 + texturas PNG) y manifiesto JSON.
//! - `game`: máquina de estados narrativa, física AABB, audio procedural y táctil.

pub mod assets;
pub mod debug_log;
pub mod game;
pub mod lua_ui;
pub mod vulkan;

#[cfg(target_os = "android")]
use android_activity::input::InputEvent;
#[cfg(target_os = "android")]
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
#[cfg(target_os = "android")]
use std::ffi::CString;
#[cfg(target_os = "android")]
use std::time::Instant;

#[cfg(target_os = "android")]
fn read_asset_bytes(app: &AndroidApp, path: &str) -> Result<Vec<u8>, String> {
    let am = app.asset_manager();
    let cpath = CString::new(path).map_err(|e| e.to_string())?;
    let mut asset = am
        .open(&cpath)
        .ok_or_else(|| format!("Asset no encontrado: {path}"))?;
    let bytes = asset.buffer().map_err(|e| e.to_string())?;
    Ok(bytes.to_vec())
}

#[cfg(target_os = "android")]
fn load_compressed_textures(app: &AndroidApp) -> std::collections::HashMap<String, Vec<u8>> {
    use std::collections::HashMap;
    #[derive(serde::Deserialize)]
    struct TexEntry {
        file: String,
    }
    #[derive(serde::Deserialize)]
    struct TexManifest {
        format: String,
        textures: HashMap<String, TexEntry>,
    }

    let mut out = HashMap::new();
    let raw_manifest = match read_asset_bytes(app, "textures_gpu/manifest.json") {
        Ok(b) => b,
        Err(_) => {
            log::info!("Sin textures_gpu/manifest.json; usando PNG embebidos en .glb.");
            return out;
        }
    };
    let manifest: TexManifest = match serde_json::from_slice(&raw_manifest) {
        Ok(m) => m,
        Err(e) => {
            log::warn!("Manifiesto KTX1 inválido (respaldo a PNG): {e}");
            return out;
        }
    };

    let mut total_bytes = 0usize;
    for (stem, entry) in manifest.textures {
        let asset_path = format!("textures_gpu/{}", entry.file);
        if let Ok(bytes) = read_asset_bytes(app, &asset_path) {
            total_bytes += bytes.len();
            out.insert(stem, bytes);
        }
    }
    log::info!(
        "Texturas GPU comprimidas cargadas ({}): {} archivos ({:.1} KB).",
        manifest.format.to_uppercase(),
        out.len(),
        total_bytes as f32 / 1024.0
    );
    out
}

#[cfg(target_os = "android")]
fn load_scene_models(app: &AndroidApp) -> vulkan::renderer::SceneModels {
    let load = |path: &str| -> Option<assets::LoadedModel> {
        match read_asset_bytes(app, path).and_then(|b| assets::load_glb_model(&b)) {
            Ok(model) => {
                log::info!(
                    "Modelo cargado: {path} ({} primitivas, {} texturas)",
                    model.primitives.len(),
                    model.images.len()
                );
                Some(model)
            }
            Err(err) => {
                log::warn!("No se pudo cargar {path}: {err}");
                None
            }
        }
    };

    vulkan::renderer::SceneModels {
        house: load("models/house.glb"),
        door_bedroom: load("models/door_bedroom.glb"),
        door_front: load("models/door_front.glb"),
        door_patio: load("models/door_patio.glb"),
        door_wardrobe: load("models/door_wardrobe.glb"),
        window_sash: load("models/window_sash.glb"),
        attic_ladder: load("models/attic_ladder.glb"),
        box_closed: load("models/box_closed.glb"),
        box_open: load("models/box_open.glb"),
        spade: load("models/spade.glb"),
        phone: load("models/phone.glb"),
        job_app: load("models/job_app.glb"),
        job_app_chapala: load("models/job_app_chapala.glb"),
        vintage_radio: load("models/vintage_radio.glb"),
        city: load("models/city.glb"),
        compressed_ktx: load_compressed_textures(app),
    }
}

#[cfg(target_os = "android")]
fn load_audio_bank(app: &AndroidApp) -> game::audio::AudioBank {
    let load_clip = |path: &str| -> Option<game::audio::AudioClip> {
        match read_asset_bytes(app, path).and_then(|b| game::audio::AudioClip::from_wav_bytes(&b)) {
            Ok(clip) => {
                log::info!("Audio real cargado: {path} ({} muestras)", clip.samples.len());
                Some(clip)
            }
            Err(err) => {
                log::warn!("No se pudo cargar audio {path}: {err}");
                None
            }
        }
    };

    let load_surface_steps = |surface: &str| -> game::audio::SurfaceSteps {
        game::audio::SurfaceSteps {
            walk: [
                load_clip(&format!("audio/step_{surface}_walk_1.wav")),
                load_clip(&format!("audio/step_{surface}_walk_2.wav")),
            ],
            run: [
                load_clip(&format!("audio/step_{surface}_run_1.wav")),
                load_clip(&format!("audio/step_{surface}_run_2.wav")),
            ],
        }
    };

    game::audio::AudioBank {
        door_knock: load_clip("audio/door_knock.wav"),
        scream: load_clip("audio/scream.wav"),
        door_creak: load_clip("audio/door_creak.wav"),
        light_switch: load_clip("audio/light_switch.wav"),
        footstep: load_clip("audio/footstep.wav"),
        ambient_horror: load_clip("audio/ambient_horror.wav"),
        chapala_radio: load_clip("audio/chapala_radio.wav"),
        phone_ring: load_clip("audio/phone_ring.wav"),
        power_out: load_clip("audio/power_out.wav"),
        steps_wood: load_surface_steps("wood"),
        steps_tile: load_surface_steps("tile"),
        steps_rug: load_surface_steps("rug"),
        steps_stairs: load_surface_steps("stairs"),
        steps_concrete: load_surface_steps("concrete"),
        steps_grass: load_surface_steps("grass"),
    }
}

/// Punto de entrada nativo para Android 64 bits (`arm64-v8a`).
/// Ejecuta exclusivamente el bucle Vulkan 1.1 + Lua 5.5.1 sin ninguna llamada a OpenGL.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    debug_log::init(app.internal_data_path().as_deref());
    log::info!("Iniciando motor Rust + Vulkan 1.1 + Lua 5.5.1 + SVG 2 (64 bits)...");

    // Carga atlas tipográfico anti-aliased (si falta, font.rs cae al respaldo 5×7 sin error fatal).
    match (
        read_asset_bytes(&app, "ui/font_atlas.png"),
        read_asset_bytes(&app, "ui/font_atlas.txt")
            .and_then(|b| String::from_utf8(b).map_err(|e| e.to_string())),
    ) {
        (Ok(png), Ok(txt)) => match vulkan::font::init_font_atlas(&png, &txt) {
            Ok(()) => log::info!("Atlas tipográfico multi-peso anti-aliased cargado (title/button/normal/small)."),
            Err(err) => log::warn!("Atlas tipográfico inválido (usando respaldo 5×7): {err}"),
        },
        _ => log::warn!("No se encontró ui/font_atlas.png / ui/font_atlas.txt; usando respaldo 5×7."),
    }

    let mut ui_runtime = match lua_ui::LuaUiRuntime::from_android_assets(&app) {
        Ok(rt) => rt,
        Err(err) => {
            log::error!("Error cargando Lua/SVG/TXT desde assets (usando respaldo): {err}");
            lua_ui::LuaUiRuntime::fallback()
        }
    };

    let mut sim = game::GameSimulation::new();
    match read_asset_bytes(&app, "scene_manifest.json")
        .and_then(|b| serde_json::from_slice::<assets::SceneManifest>(&b).map_err(|e| e.to_string()))
    {
        Ok(manifest) => {
            log::info!("Manifiesto cargado ({} colisionadores).", manifest.colliders.len());
            sim.apply_manifest(manifest);
        }
        Err(err) => log::warn!("No se pudo cargar scene_manifest.json: {err}"),
    }
    sim.set_audio_bank(load_audio_bank(&app));

    let models = load_scene_models(&app);
    let mut renderer: Option<vulkan::VulkanEngine> = None;
    let mut last_tick = Instant::now();
    let mut running = true;

    while running {
        let frame_start = Instant::now();
        let poll_wait = if renderer.is_some() {
            std::time::Duration::ZERO
        } else {
            std::time::Duration::from_millis(8)
        };
        app.poll_events(Some(poll_wait), |event| match event {
            PollEvent::Main(MainEvent::InitWindow { .. }) => {
                if let Some(window) = app.native_window() {
                    let cache_dir = app.internal_data_path();
                    match vulkan::VulkanEngine::new_strict_vulkan_11(
                        &window,
                        &models,
                        &ui_runtime,
                        cache_dir.as_deref(),
                    ) {
                        Ok(eng) => {
                            log::info!("Vulkan 1.1 inicializado y presentando frames correctamente.");
                            renderer = Some(eng);
                        }
                        Err(err) => {
                            // Regla estricta: nunca degradar a OpenGL ES.
                            log::error!("Este dispositivo no soporta Vulkan 1.1 requerido: {err}");
                            running = false;
                        }
                    }
                }
            }
            PollEvent::Main(MainEvent::WindowResized { .. }) => {
                if let (Some(eng), Some(window)) = (renderer.as_mut(), app.native_window()) {
                    eng.notify_resized(window.width().max(1) as u32, window.height().max(1) as u32);
                }
            }
            PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                renderer = None;
            }
            PollEvent::Main(MainEvent::Destroy) => {
                running = false;
            }
            _ => {}
        });

        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f32().min(0.05);
        last_tick = now;

        // Procesa eventos táctiles (pantallas Lua + joystick virtual + cámara + botón USAR)
        let (vp_w, vp_h) = renderer
            .as_ref()
            .map(|e| e.viewport_size())
            .unwrap_or((1920.0, 1080.0));
        if let Ok(mut iter) = app.input_events_iter() {
            while iter.next(|event| match event {
                InputEvent::MotionEvent(_) => {
                    sim.handle_android_input(event, &ui_runtime, vp_w, vp_h);
                    InputStatus::Handled
                }
                // Deja pasar teclas de hardware (volumen, silencio, atrás) para que Android
                // muestre la barra de volumen del sistema y ajuste el canal multimedia.
                _ => InputStatus::Unhandled,
            }) {}
        }

        // Actualiza simulación narrativa y avanza eventos en Lua 5.5.1
        let events = sim.tick(dt);
        for ev in events {
            let _ = ui_runtime.dispatch_story_event(ev);
        }

        if let Some(eng) = renderer.as_mut() {
            if let Err(err) = eng.render_frame(&sim, &ui_runtime) {
                log::warn!("Fallo al renderizar frame Vulkan 1.1: {err}");
            }
            // En 60 FPS dejamos que FIFO vsync marque el ritmo para evitar oversleep en Android;
            // en 30/45 FPS dormimos dejando 1 ms de margen para el planificador.
            if sim.target_fps != game::TargetFps::Fps60 {
                let target_dt = sim.target_fps.frame_duration();
                if let Some(remaining) = target_dt.checked_sub(frame_start.elapsed()) {
                    let margin = std::time::Duration::from_millis(1);
                    if remaining > std::time::Duration::from_millis(4) {
                        std::thread::sleep(remaining - margin);
                    }
                }
            }
        }
    }
}
