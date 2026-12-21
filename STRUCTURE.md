# Estructura del Proyecto (`STRUCTURE.md`)

Mapa real de carpetas y archivos del repositorio **La pala**, explicando la responsabilidad de cada módulo.

```text
.
├── .github/
│   └── workflows/
│       └── android-build.yml          # CI en GitHub Actions: Python assets + cargo check/test/clean + cargo-ndk + Gradle 9.9.4 APK
├── android/
│   ├── build.gradle.kts               # Plugin AGP 9.5.0 (Kotlin nativo integrado)
│   ├── settings.gradle.kts            # Repositorios (google, mavenCentral, gradlePluginPortal) y módulo :app
│   ├── gradle.properties              # JVM heap y android.useAndroidX=true
│   ├── gradle/wrapper/
│   │   └── gradle-wrapper.properties  # Pin de Gradle 9.9.4
│   └── app/
│       ├── build.gradle.kts           # arm64-v8a exclusivo, minSdk 29, assets.srcDirs("../../assets"), jvmToolchain(17)
│       └── src/main/
│           ├── AndroidManifest.xml    # Exige Vulkan 1.1 (0x00401000, level 1), sensorLandscape y NativeActivity
│           └── java/com/golpedelapala/game/
│               └── MainActivity.kt    # Host mínimo en Kotlin con corrutinas, fullscreen inmersivo y cutout shortEdges
├── assets/
│   ├── scene_manifest.json            # Coordenadas 3 niveles (incl. ático), interruptores, escaleras, city y AABBs
│   ├── audio/                         # 8 efectos WAV PCM reales (LICENSES.txt)
│   │   ├── ambient_horror.wav
│   │   ├── door_creak.wav
│   │   ├── door_knock.wav
│   │   ├── footstep.wav
│   │   ├── light_switch.wav
│   │   ├── phone_ring.wav
│   │   ├── power_out.wav
│   │   └── scream.wav
│   ├── models/                        # Modelos 3D generados por Python (.glb con PNG embebidos + .obj/.mtl)
│   │   ├── house.glb / .obj / .mtl
│   │   ├── house_cutaway.obj / .mtl
│   │   ├── door_bedroom.glb / .obj / .mtl
│   │   ├── door_front.glb / .obj / .mtl
│   │   ├── door_patio.glb / .obj / .mtl
│   │   ├── door_wardrobe.glb / .obj / .mtl # Hoja reutilizable de armario (dormitorio y pasillo)
│   │   ├── window_sash.glb / .obj / .mtl # Hoja batiente animada para ventanas oeste de escape
│   │   ├── box_closed.glb / .obj / .mtl
│   │   ├── box_open.glb / .obj / .mtl
│   │   ├── phone.glb / .obj / .mtl    # Celular azul cobalto 3D (sin marcas comerciales)
│   │   ├── job_app.glb / .obj / .mtl  # Hoja flotante PNG doble cara de Solicitud de Empleo
│   │   ├── city.glb / .obj / .mtl     # Ciudad de pesadilla 124×120 m (tiendas, estantes, casas vecinas, parque)
│   │   └── spade.glb / .obj / .mtl
│   ├── textures/                      # 45 texturas PNG procedurales (casa, setup RGB, teléfono, empleo y ciudad)
│   │   ├── phone_back.png             # Espalda azul metálica sin logo
│   │   ├── phone_screen.png           # Pantalla con notch de gota y llamada entrante de La Pala
│   │   ├── job_app.png                # Solicitud de empleo recortada con borde carmesí
│   │   ├── pc_monitor.png             # Directo 3:33 AM con meme de la pala en el chat
│   │   ├── stool_top.png              # Superficie waffle antideslizante del banquito de plástico
│   │   ├── pc_rgb_fan.png             # Ventilador arcoíris RGB saturado (sin marcas)
│   │   ├── asphalt_road.png / sidewalk_concrete.png / brick_wall.png
│   │   ├── shop_shutter.png / shop_sign_open.png / shop_sign_closed.png / shelf_goods.png
│   │   └── ...                        # Resto de texturas PBR de la casa, muebles, caja, PC y pala
│   └── ui/
│       ├── theme.lua                  # Paleta de colores, métricas táctiles y tiempos (Lua 5.5.1)
│       ├── layout.lua                 # 7 pantallas (title, hud, pause, settings, filters, controls, more)
│       ├── story_flow.lua             # Flujo completo hasta llamada, apagón, persecución y finales
│       ├── svg/                       # 21 archivos SVG 2 (incl. linterna ON/OFF, correr ON/OFF, teléfono, ventana)
│       │   ├── logo_pala.svg
│       │   ├── btn_play.svg / btn_settings.svg / btn_controls.svg / btn_pause.svg / btn_back.svg
│       │   ├── btn_interact.svg
│       │   ├── btn_flashlight.svg / btn_flashlight_off.svg
│       │   ├── btn_run.svg / btn_run_active.svg
│       │   ├── joystick_base.svg / joystick_knob.svg / crosshair.svg
│       │   ├── icon_box.svg / icon_door.svg / icon_phone.svg / icon_window.svg
│       │   └── icon_spade_alert.svg / icon_audio_on.svg / icon_audio_off.svg
│       └── texts/                     # Tablas editables UTF-8 (clave=valor) en español
│           ├── es_ui.txt
│           ├── es_objectives.txt
│           ├── es_dialogues.txt
│           └── es_controls.txt
├── engine/
│   ├── Cargo.toml                     # Rust 1.100.1 (edición 2024), crates MIT/Apache-2.0 únicamente
│   ├── build.rs                       # Compila GLSL 450 → SPIR-V Vulkan 1.1 con glslc
│   ├── shaders/
│   │   ├── mesh.vert / mesh.frag      # Pipeline 3D PBR con corte por distancia y 12 luces dinámicas
│   │   ├── post.vert / post.frag      # Post-procesado Terror 3:33 + VHS / Bloom / Visión Nocturna / Cine
│   │   └── ui.vert / ui.frag          # Pipeline 2D con alfa premultiplicado
│   └── src/
│       ├── lib.rs                     # Entrada android_main, carga GLB/WAV, poll sin bloqueo y bucle Vulkan 1.1
│       ├── assets/mod.rs              # Carga glTF 2.0 (.glb) y deserializa manifiesto extendido
│       ├── game/
│       │   ├── mod.rs                 # Orquestador GameState, linterna, volumen, colisiones mundo/ciudad y reset
│       │   ├── state.rs               # Máquina de estados pura (incl. WindowTripCinematic, NightmareJumpscare, DreamCityRoam, AtticHatch, CityPoi) + tests
│       │   ├── tick.rs                # Bucle por frame: animaciones, cinemática de tropiezo, jumpscare, persecución y límites de ciudad
│       │   ├── interact.rs            # Interacciones contextuales (puertas, ático, silla, armarios, ventanas y POIs de ciudad)
│       │   ├── input.rs               # Entrada multitáctil Android y arrastre de sliders (set_volume y set_sensitivity)
│       │   ├── physics.rs             # Colisiones AABB (Copy), advance_chaser y muestreo de 3 pisos/escaleras
│       │   └── audio.rs               # Motor WAV multicapa cpal + hound con master_volume (set_volume)
│       ├── lua_ui/
│       │   ├── mod.rs                 # VM Lua 5.5.1 (mlua), parseo de pantallas/etapas y SVGs
│       │   ├── svg_atlas.rs           # Rasterización SVG 2 → RGBA8 con resvg 0.51.0
│       │   └── text_table.rs          # Parser clave=valor para archivos .txt
│       └── vulkan/
│           ├── mod.rs                 # Fachada VulkanEngine y re-exports
│           ├── device.rs              # Instancia, swapchain (IDENTITY + FIFO preferente), profundidad y render pass
│           ├── types.rs               # Uniformes std140, push constants <= 128 B, SceneModels y recursos GPU
│           ├── gpu_resources.rs       # Creación/subida de buffers, texturas, offscreen/bloom targets y modelos GLB
│           ├── pipelines.rs           # Layouts y pipelines Vulkan 1.1 (mesh CCW, bloom, post, UI)
│           ├── scene_pass.rs          # Cámaras con roll 3D (correr, abrir ventana, caída y jumpscare) y luces
│           ├── ui_text.rs             # Construcción de textos dinámicos (prompts, volumen y Más del juego)
│           ├── renderer.rs            # Grabación de comandos, city.glb, window_sash.glb, ático, flash y sliders
│           └── font.rs                # Fuente bitmap 5×7 UTF-8 con acentos españoles
├── tools/
│   ├── mesh_lib.py                    # Geometría procedural + exportadores OBJ/MTL y glTF 2.0 binario (.glb)
│   ├── textures.py                    # Generador PNG sin dependencias externas (45 texturas)
│   ├── build_setup.py                 # Banquito plástico, torre PC panorámica RGB y monitor de oficina 60 Hz (sin marcas)
│   ├── chat_meme_rgba.bin             # Meme del chat empaquetado para el monitor de la PC gamer
│   ├── phone_call_rgba.bin            # Imagen estática de llamada entrante de La Pala
│   ├── job_app_rgba.bin               # Hoja de solicitud de empleo sin logos comerciales
│   ├── build_spade.py                 # Modelado 3D de la pala curva (sin marcas)
│   ├── build_boxes.py                 # Modelado 3D de caja cerrada y caja abierta
│   ├── build_phone.py                 # Modelado 3D del celular azul y la hoja de Solicitud de Empleo
│   ├── build_house.py                 # Casa de 3 niveles (incl. ático), escaleras, patio y manifiesto extendido
│   ├── build_city.py                  # Ciudad extensa de pesadilla (calles, tiendas abiertas/cerradas, estantes, casas vecinas y parque)
│   ├── build_assets.py                # Orquesta generación de modelos (incluida city.glb) y scene_manifest.json
│   ├── rasterizer.c                   # Rasterizador C11 con Z-buffer para capturas locales
│   ├── render_preview.py              # Genera láminas PNG de inspección en renders/ (incl. attic_city_sheet.png)
│   └── test_assets.py                 # Suite unittest (7 pruebas: GLB, city, ático, WAV, marcas, SVG, Lua/TXT y Android)
├── renders/                           # Hojas visuales generadas por consola (spade_sheet, boxes_sheet, house_*, attic_city_sheet)
├── src/                               # Solo Hello World web para mantener activo el entorno de previsualización
│   ├── App.tsx
│   ├── index.css
│   └── main.tsx
├── index.html                         # Entrada web mínima
├── metadata.json                      # Metadatos del entorno
├── package.json                       # Configuración Vite/React del entorno web
├── LICENSE                            # Licencia de todos los derechos reservados de "La pala"
├── README.md                          # Guía general y arranque rápido
├── ROADMAP.md                         # Plan de mejoras futuras
├── STRUCTURE.md                       # Este documento
├── AI_CONTEXT.md                      # Contexto técnico para IA
├── AGENTS.md                          # Reglas para agentes de código
├── README_AI.md                       # Entrada rápida para asistentes IA
└── MEME_AGARRAR_LA_PALA.md            # Investigación cultural del meme
```

## Separación de responsabilidades
- **Rust (`engine/`):** lógica pesada, física, cámara con roll 3D, Vulkan 1.1, entrada multitáctil y audio.
- **Lua + SVG + `.txt` (`assets/ui/`):** diseño visual, estructura de 7 pantallas (`title`, `hud`, `pause`, `settings`, `filters`, `controls`, `more`), colores, diálogos y flujo narrativo.
- **Python + C11 (`tools/`):** creación y validación visual de los modelos 3D antes de subir a compilación Android.
- **Kotlin mínimo (`android/`):** contenedor `NativeActivity` con corrutinas para barras inmersivas y recorte de cámara.
