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
fn load_asset_pack(app: &AndroidApp) -> Option<assets::pack::AssetPack> {
    let raw = match read_asset_bytes(app, "game_pack.tar.zst") {
        Ok(b) => b,
        Err(_) => {
            log::info!("Sin game_pack.tar.zst; usando archivos .glb/.wav sueltos.");
            return None;
        }
    };
    let compressed_kb = raw.len() as f32 / 1024.0;
    match assets::pack::AssetPack::from_tar_zst_bytes(&raw) {
        Ok(pack) => {
            log::info!(
                "Paquete game_pack.tar.zst descomprimido: {} archivos ({:.1} KB -> {:.1} KB).",
                pack.len(),
                compressed_kb,
                pack.total_bytes() as f32 / 1024.0
            );
            Some(pack)
        }
        Err(err) => {
            log::warn!("No se pudo descomprimir game_pack.tar.zst (usando respaldo suelto): {err}");
            None
        }
    }
}

#[cfg(target_os = "android")]
enum StartupMsg {
    Progress(f32, &'static str),
    AudioReady(Box<game::audio::AudioBank>),
    ModelsReady(Box<vulkan::renderer::SceneModels>),
}

#[cfg(target_os = "android")]
fn load_scene_models_with_progress(
    app: &AndroidApp,
    pack: Option<&assets::pack::AssetPack>,
    tx: &std::sync::mpsc::Sender<StartupMsg>,
) -> vulkan::renderer::SceneModels {
    let mut done = 0usize;
    let total = 15usize;
    let mut load = |path: &str| -> Option<assets::LoadedModel> {
        let model_res = match pack.and_then(|p| p.get(path)) {
            Some(bytes) => assets::load_glb_model(bytes),
            None => read_asset_bytes(app, path).and_then(|b| assets::load_glb_model(&b)),
        };
        done += 1;
        let p = 0.62 + (done as f32 / total as f32) * 0.22;
        let _ = tx.send(StartupMsg::Progress(p, "loading_step_models"));
        match model_res {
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
fn load_audio_bank_with_progress(
    app: &AndroidApp,
    pack: Option<&assets::pack::AssetPack>,
    dialogue_keys: &[String],
    cache_dir: Option<&std::path::Path>,
    tx: &std::sync::mpsc::Sender<StartupMsg>,
) -> game::audio::AudioBank {
    use std::collections::HashMap;
    let load_clip = |path: &str| -> Option<game::audio::AudioClip> {
        let clip_res = match pack.and_then(|p| p.get(path)) {
            Some(bytes) => game::audio::AudioClip::from_wav_bytes(bytes),
            None => read_asset_bytes(app, path)
                .and_then(|b| game::audio::AudioClip::from_wav_bytes(&b)),
        };
        match clip_res {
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

    // Guardamos los bytes `.ogg` crudos (657.6 KB total) en lugar de decodificar las 44 voces
    // en secuencia durante la pantalla de carga; `AudioEngine` las lee/guarda en `cacheDir/audio_pcm/`
    // en segundo plano o bajo demanda.
    let mut dialogue_opus: HashMap<String, Vec<u8>> = HashMap::new();
    if let Some(p) = pack {
        for rel in p.keys_with_prefix("audio/voices/") {
            if let Some(stem) = rel
                .strip_prefix("audio/voices/")
                .and_then(|s| s.strip_suffix(".ogg"))
            {
                if let Some(bytes) = p.get(rel) {
                    dialogue_opus.insert(stem.to_string(), bytes.to_vec());
                }
            }
        }
    }
    if dialogue_opus.is_empty() {
        for key in dialogue_keys {
            if key.is_empty() || dialogue_opus.contains_key(key) {
                continue;
            }
            let rel = format!("audio/voices/{key}.ogg");
            if let Ok(bytes) = read_asset_bytes(app, &rel) {
                dialogue_opus.insert(key.clone(), bytes);
            }
        }
    }

    // Pre-decodificamos únicamente la primera línea (`dlg_wake_up`) para arranque instantáneo.
    let mut dialogue_voices: HashMap<String, game::audio::AudioClip> = HashMap::new();
    if let Some(bytes) = dialogue_opus.get("dlg_wake_up") {
        let mut hits = 0usize;
        let mut decs = 0usize;
        if let Some(clip) =
            game::audio::load_or_decode_voice("dlg_wake_up", bytes, cache_dir, &mut hits, &mut decs)
        {
            dialogue_voices.insert("dlg_wake_up".to_string(), clip);
        }
    }
    let _ = tx.send(StartupMsg::Progress(0.50, "loading_step_voices"));
    log::info!(
        "Voces de diálogo Opus indexadas: {} clips ({} precalentada).",
        dialogue_opus.len(),
        dialogue_voices.len()
    );

    let _ = tx.send(StartupMsg::Progress(0.56, "loading_step_audio"));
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
        dialogue_voices,
        dialogue_opus,
        cache_dir: cache_dir.map(|p| p.to_path_buf()),
    }
}

/// Punto de entrada nativo para Android 64 bits (`arm64-v8a`).
/// Abre la pantalla de carga Vulkan 1.1 al instante y delega el trabajo pesado a un hilo secundario
/// para evitar bloqueos en el splash screen de Android.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    debug_log::init(app.internal_data_path().as_deref());
    log::info!("Iniciando motor Rust + Vulkan 1.1 + Lua 5.5.1 + SVG 2 (64 bits)...");

    // Carga ligera inicial: atlas tipográfico, scripts Lua/SVG y manifiesto JSON (~decenas de ms).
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

    let cache_dir = assets::cache::resolve_cache_dir(app.internal_data_path().as_deref());
    if let Some(ref cd) = cache_dir {
        assets::cache::ensure_cache_version(cd, "v1.1-cache-1");
        log::info!("Directorio real de caché activo: {}", cd.display());
    }

    let mut ui_runtime = match lua_ui::LuaUiRuntime::from_android_assets_cached(
        &app,
        cache_dir.as_deref(),
    ) {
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
    let mut dialogue_keys: Vec<String> = ui_runtime
        .stages
        .values()
        .map(|s| s.dialogue_key.clone())
        .collect();
    if let Some(m) = &sim.manifest {
        if let Some(city) = &m.city {
            for poi in &city.pois {
                if !poi.dialogue_key.is_empty() {
                    dialogue_keys.push(poi.dialogue_key.clone());
                }
            }
        }
    }

    // Arrancamos inmediatamente en pantalla de carga para quitar el splash screen de Android.
    sim.begin_startup_loading();
    let (tx, rx) = std::sync::mpsc::channel::<StartupMsg>();
    let bg_app = app.clone();
    let bg_cache_dir = cache_dir.clone();
    std::thread::Builder::new()
        .name("la-pala-loader".to_string())
        .spawn(move || {
            let _ = tx.send(StartupMsg::Progress(0.10, "loading_step_pack"));
            let asset_pack = load_asset_pack(&bg_app);

            let _ = tx.send(StartupMsg::Progress(0.28, "loading_step_voices"));
            let audio_bank = load_audio_bank_with_progress(
                &bg_app,
                asset_pack.as_ref(),
                &dialogue_keys,
                bg_cache_dir.as_deref(),
                &tx,
            );
            let _ = tx.send(StartupMsg::AudioReady(Box::new(audio_bank)));

            let _ = tx.send(StartupMsg::Progress(0.62, "loading_step_models"));
            let models = load_scene_models_with_progress(&bg_app, asset_pack.as_ref(), &tx);
            // Liberamos el buffer descomprimido de .glb/.wav/.ogg antes de subir a GPU.
            drop(asset_pack);
            let _ = tx.send(StartupMsg::ModelsReady(Box::new(models)));
        })
        .expect("No se pudo crear el hilo secundario de carga");

    let empty_models = vulkan::renderer::SceneModels::default();
    let mut loaded_models: Option<vulkan::renderer::SceneModels> = None;
    let mut gpu_upload_cursor: usize = 0;
    let mut renderer: Option<vulkan::VulkanEngine> = None;
    let mut last_tick = Instant::now();
    let mut last_voiced_seq: u64 = 0;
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
                    // Si ya terminamos la carga inicial (reapertura desde segundo plano), subimos todo;
                    // en el primer arranque usamos `empty_models` para presentar la pantalla de carga al instante.
                    let init_models = if sim.loading_ready {
                        loaded_models.as_ref().unwrap_or(&empty_models)
                    } else {
                        &empty_models
                    };
                    match vulkan::VulkanEngine::new_strict_vulkan_11(
                        &window,
                        init_models,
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
            PollEvent::Main(MainEvent::Pause) => {
                if let Some(eng) = renderer.as_ref() {
                    eng.save_pipeline_cache();
                }
            }
            PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                if let Some(eng) = renderer.as_ref() {
                    eng.save_pipeline_cache();
                }
                renderer = None;
            }
            PollEvent::Main(MainEvent::Destroy) => {
                running = false;
            }
            _ => {}
        });

        // Recibe progreso real y recursos ya decodificados desde el hilo secundario.
        while let Ok(msg) = rx.try_recv() {
            match msg {
                StartupMsg::Progress(p, key) => {
                    if !sim.loading_ready {
                        sim.set_loading_progress(p, key);
                    }
                }
                StartupMsg::AudioReady(bank) => {
                    sim.set_audio_bank(*bank);
                }
                StartupMsg::ModelsReady(models) => {
                    loaded_models = Some(*models);
                    gpu_upload_cursor = 0;
                    sim.set_loading_progress(0.85, "loading_step_gpu");
                }
            }
        }

        // Subida incremental a VRAM: 1 modelo por frame para que la barra de carga siga fluida.
        if !sim.loading_ready {
            if let (Some(eng), Some(models)) = (renderer.as_mut(), loaded_models.as_ref()) {
                if gpu_upload_cursor < vulkan::VulkanEngine::TOTAL_SCENE_MODELS {
                    eng.upload_next_model(models, gpu_upload_cursor);
                    gpu_upload_cursor += 1;
                    let frac = gpu_upload_cursor as f32
                        / vulkan::VulkanEngine::TOTAL_SCENE_MODELS as f32;
                    sim.set_loading_progress(0.85 + frac * 0.14, "loading_step_gpu");
                } else {
                    sim.finish_startup_loading();
                }
            }
        }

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
        // Dispara la voz exacta cuando comienza un nuevo diálogo visible en el HUD
        if sim.screen == game::ScreenId::Hud
            && sim.dialogue_timer > 0.0
            && sim.dialogue_seq != last_voiced_seq
        {
            last_voiced_seq = sim.dialogue_seq;
            let voice_key = sim
                .custom_dialogue_key
                .as_deref()
                .or_else(|| {
                    ui_runtime
                        .stage_meta(sim.story.stage)
                        .map(|m| m.dialogue_key.as_str())
                });
            if let Some(key) = voice_key {
                sim.play_dialogue_voice(key);
            }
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
