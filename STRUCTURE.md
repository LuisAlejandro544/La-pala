# Estructura del Proyecto (`STRUCTURE.md`)

Mapa real de carpetas y archivos del repositorio **El Golpe de la Pala**, explicando la responsabilidad de cada módulo.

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
│   ├── scene_manifest.json            # Coordenadas en metros, spawn, bisagras, cajas, pala, 4 luces y colisionadores AABB
│   ├── models/                        # Modelos 3D generados por Python (.glb con PNG embebidos + .obj/.mtl de referencia)
│   │   ├── house.glb / .obj / .mtl
│   │   ├── house_cutaway.obj / .mtl   # Versión con techo cortado solo para inspección cenital
│   │   ├── door_bedroom.glb / .obj / .mtl
│   │   ├── door_front.glb / .obj / .mtl
│   │   ├── box_closed.glb / .obj / .mtl
│   │   ├── box_open.glb / .obj / .mtl
│   │   └── spade.glb / .obj / .mtl
│   ├── textures/                      # 18 texturas PNG procedurales (sin marcas registradas)
│   │   ├── blanket_fabric.png
│   │   ├── box_flyer.png              # Folleto genérico rojo/crema dentro de la caja abierta
│   │   ├── cardboard_edge.png
│   │   ├── cardboard_inner.png
│   │   ├── cardboard_outer.png
│   │   ├── cardboard_taped.png
│   │   ├── countertop.png
│   │   ├── doormat.png
│   │   ├── floor_kitchen_tile.png
│   │   ├── floor_wood.png
│   │   ├── forged_steel.png
│   │   ├── handle_wood.png
│   │   ├── shipping_label.png         # Etiqueta genérica con código de barras (caja cerrada)
│   │   ├── spade_blade.png            # Hoja metálica oscura con aviso amarillo genérico
│   │   ├── wall_art.png
│   │   ├── wall_kitchen.png
│   │   ├── wall_plaster.png
│   │   └── walnut_wood.png
│   └── ui/
│       ├── theme.lua                  # Paleta de colores, métricas táctiles y tiempos de animación (Lua 5.5.1)
│       ├── layout.lua                 # 5 pantallas independientes (title, hud, pause, settings, controls)
│       ├── story_flow.lua             # Etapas narrativas y función Story.next_stage(current, event)
│       ├── svg/                       # 15 archivos SVG 2 (logo, botones, joystick, retícula e iconos)
│       │   ├── logo_pala.svg
│       │   ├── btn_play.svg
│       │   ├── btn_settings.svg
│       │   ├── btn_controls.svg
│       │   ├── btn_pause.svg
│       │   ├── btn_back.svg
│       │   ├── btn_interact.svg
│       │   ├── joystick_base.svg
│       │   ├── joystick_knob.svg
│       │   ├── crosshair.svg
│       │   ├── icon_box.svg
│       │   ├── icon_door.svg
│       │   ├── icon_spade_alert.svg
│       │   ├── icon_audio_on.svg
│       │   └── icon_audio_off.svg
│       └── texts/                     # Tablas editables UTF-8 (clave=valor) en español
│           ├── es_ui.txt
│           ├── es_objectives.txt
│           ├── es_dialogues.txt
│           └── es_controls.txt
├── engine/
│   ├── Cargo.toml                     # Rust 1.100.1 (edición 2024), crates MIT/Apache-2.0 únicamente
│   ├── build.rs                       # Compila GLSL 450 → SPIR-V Vulkan 1.1 con glslc
│   ├── shaders/
│   │   ├── mesh.vert                  # Vertex shader 3D PBR (viewProj en UBO; push constants de 96 B)
│   │   ├── mesh.frag                  # Fragment shader 3D PBR ligero + tone mapping sRGB
│   │   ├── ui.vert                    # Vertex shader 2D normalizado [0..1]
│   │   └── ui.frag                    # Fragment shader 2D con alfa premultiplicado
│   └── src/
│       ├── lib.rs                     # Punto de entrada android_main, carga assets, ciclo de eventos y render loop
│       ├── assets/
│       │   └── mod.rs                 # Carga glTF 2.0 (.glb) con imágenes RGBA8 y deserializa scene_manifest.json
│       ├── game/
│       │   ├── mod.rs                 # Simulación, animaciones de puertas/pala, knocks y entrada multitáctil
│       │   ├── state.rs               # Máquina de estados pura de la historia (testeable sin GPU)
│       │   ├── physics.rs             # Colisiones AABB horizontales con deslizamiento suave
│       │   └── audio.rs               # Audio procedural cpal (golpes en puerta y acorde dramático de susto)
│       ├── lua_ui/
│       │   ├── mod.rs                 # VM Lua 5.5.1 (mlua), parseo de pantallas/etapas y caché de SVGs
│       │   ├── svg_atlas.rs           # Rasterización SVG 2 → RGBA8 con resvg 0.51.0
│       │   └── text_table.rs          # Parser clave=valor para archivos .txt
│       └── vulkan/
│           ├── mod.rs                 # Fachada VulkanEngine (completa en Android, mínima en host Linux)
│           ├── device.rs              # Instancia, superficie, swapchain (IDENTITY en Android), profundidad y render pass
│           ├── renderer.rs            # Pipelines 3D/2D, UBO de luces, modelos GLB, UI SVG/Lua y presentación
│           └── font.rs                # Fuente bitmap 5×7 UTF-8 con acentos españoles (sin dependencias)
├── tools/
│   ├── mesh_lib.py                    # Geometría procedural + exportadores OBJ/MTL y glTF 2.0 binario (.glb)
│   ├── textures.py                    # Generador PNG sin dependencias externas (18 texturas)
│   ├── build_spade.py                 # Modelado 3D de la pala curva con mango de madera y empuñadura en D
│   ├── build_boxes.py                 # Modelado 3D de caja cerrada y caja abierta con 4 solapas y folleto
│   ├── build_house.py                 # Modelado 3D de dormitorio, pasillo, puerta principal, cocina y muebles
│   ├── build_assets.py                # Orquesta generación de modelos y scene_manifest.json
│   ├── rasterizer.c                   # Rasterizador C11 con Z-buffer y clipping near-plane para capturas locales
│   ├── render_preview.py              # Genera láminas PNG de inspección en renders/
│   └── test_assets.py                 # Suite unittest (6 pruebas de GLB, manifiesto, marcas, SVG, Lua/TXT y Android)
├── renders/                           # Hojas visuales generadas por consola (spade_sheet, boxes_sheet, house_*)
├── src/                               # Solo Hello World web para mantener activo el entorno de previsualización
│   ├── App.tsx
│   ├── index.css
│   └── main.tsx
├── index.html                         # Entrada web mínima
├── metadata.json                      # Metadatos del entorno
├── package.json                       # Configuración Vite/React del entorno web
├── README.md                          # Guía general y arranque rápido
├── ROADMAP.md                         # Plan de mejoras futuras
├── STRUCTURE.md                       # Este documento
├── AI_CONTEXT.md                      # Contexto técnico para IA
├── AGENTS.md                          # Reglas para agentes de código
├── README_AI.md                       # Entrada rápida para asistentes IA
└── MEME_AGARRAR_LA_PALA.md            # Investigación cultural del meme
```

## Separación de responsabilidades
- **Rust (`engine/`):** lógica pesada, física, cámara, Vulkan 1.1, entrada multitáctil y audio.
- **Lua + SVG + `.txt` (`assets/ui/`):** diseño visual, estructura de 5 pantallas, colores, diálogos y flujo narrativo.
- **Python + C11 (`tools/`):** creación y validación visual de los modelos 3D antes de subir a compilación Android.
- **Kotlin mínimo (`android/`):** contenedor `NativeActivity` con corrutinas para barras inmersivas y recorte de cámara.
