//! Motor propio 3D "El Golpe de la Pala"
//! Arquitectura modular en Rust 1.100.1 (edición 2024):
//! - `vulkan`: inicialización y renderizado estricto en Vulkan 1.1 (sin OpenGL).
//! - `lua_ui`: VM de Lua 5.5.1, tablas de texto `.txt` y rasterización SVG 2 (`resvg`).
//! - `assets`: carga de modelos `.glb` (glTF 2.0) y manifiesto de escena JSON.
//! - `game`: máquina de estados narrativa, física AABB y audio procedural.

pub mod assets;
pub mod game;
pub mod lua_ui;
pub mod vulkan;

#[cfg(target_os = "android")]
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
#[cfg(target_os = "android")]
use std::time::Instant;

/// Punto de entrada nativo para Android 64 bits (`arm64-v8a`).
/// Ejecuta exclusivamente el bucle Vulkan 1.1 + Lua 5.5.1 sin ninguna llamada a OpenGL.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_tag("ElGolpeDeLaPala")
            .with_max_level(log::LevelFilter::Info),
    );
    log::info!("Iniciando motor Rust + Vulkan 1.1 + Lua 5.5.1 + SVG 2 (64 bits)...");

    let mut ui_runtime = match lua_ui::LuaUiRuntime::from_android_assets(&app) {
        Ok(rt) => rt,
        Err(err) => {
            log::error!("Error cargando Lua/SVG/TXT desde assets: {err}");
            return;
        }
    };

    let mut sim = game::GameSimulation::new();
    let mut renderer: Option<vulkan::VulkanEngine> = None;
    let mut last_tick = Instant::now();
    let mut running = true;

    while running {
        app.poll_events(Some(std::time::Duration::from_millis(8)), |event| match event {
            PollEvent::Main(MainEvent::InitWindow { .. }) => {
                if let Some(window) = app.native_window() {
                    match vulkan::VulkanEngine::new_strict_vulkan_11(&window) {
                        Ok(eng) => {
                            log::info!("Vulkan 1.1 inicializado correctamente.");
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

        // Actualiza simulación narrativa y avanza eventos en Lua 5.5.1
        let events = sim.tick(dt);
        for ev in events {
            let _ = ui_runtime.dispatch_story_event(ev);
        }

        // Procesa eventos táctiles (joystick virtual izquierdo, cámara derecha, botón USAR)
        if let Ok(mut iter) = app.input_events_iter() {
            while iter.next(|event| {
                sim.handle_android_input(event);
                InputStatus::Handled
            }) {}
        }

        if let Some(eng) = renderer.as_mut() {
            if let Err(err) = eng.render_frame(&sim, &ui_runtime) {
                log::warn!("Fallo al renderizar frame Vulkan 1.1: {err}");
            }
        }
    }
}
