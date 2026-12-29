# Estructura del Proyecto (`STRUCTURE.md`)

Mapa real de carpetas y archivos del repositorio **La pala**, explicando la responsabilidad de cada módulo.

```text
.
├── .github/
│   └── workflows/
│       ├── android-build.yml          # CI Debug en push/manual: ASTC KTX1 + Khronos Validation (arm64-v8a) + feature debug-validation + firma compartida
│       └── android-release.yml        # CI Release (tags >= v1.0): ASTC KTX1, SIN capas/logs Debug, APK firmado + notas de CHANGELOG.md
├── android/
│   ├── build.gradle.kts               # Plugin AGP 9.5.0 (Kotlin nativo integrado)
│   ├── settings.gradle.kts            # Repositorios (google, mavenCentral, gradlePluginPortal) y módulo :app
│   ├── gradle.properties              # JVM heap y android.useAndroidX=true
│   ├── gradle/wrapper/
│   │   └── gradle-wrapper.properties  # Pin de Gradle 9.9.4
│   └── app/
│       ├── build.gradle.kts           # arm64-v8a, minSdk 29, excluye textures/.obj/.mtl (conserva textures_gpu/), firma compartida debug/release
│       └── src/
│           ├── main/
│           │   ├── AndroidManifest.xml # Exige Android 10+ (minSdk 29), Vulkan 1.1, sensorLandscape, ícono WebP y NativeActivity
│           │   ├── res/               # Adaptive Icon, mipmaps WebP y file_paths.xml (solo updates/ en Release)
│           │   └── java/com/golpedelapala/game/
│           │       ├── MainActivity.kt # Host mínimo en Kotlin con corrutinas, barras inmersivas y hook DebugHooks
│           │       └── AppUpdater.kt   # Comprobación y descarga de Releases desde GitHub (Apache-2.0 OkHttp)
│           ├── debug/                  # Exclusivo APK Debug (no entra en Release)
│           │   ├── AndroidManifest.xml # Registra DebugLogActivity
│           │   ├── jniLibs/arm64-v8a/  # [Generado en CI] libVkLayer_khronos_validation.so (Apache-2.0)
│           │   ├── res/xml/file_paths.xml # Habilita compartir debug_logs/ con FileProvider
│           │   └── java/com/golpedelapala/game/
│           │       ├── DebugHooks.kt   # Botón flotante "LOG" (PopupWindow) con contador E:/W: en Dispatchers.IO
│           │       └── DebugLogActivity.kt # Pantalla de registros (filtros, interruptor Khronos, copiar, compartir .txt, limpiar)
│           └── release/
│               └── java/com/golpedelapala/game/
│                   └── DebugHooks.kt   # Stub vacío (cero sobrecarga en Release)
├── assets/
│   ├── scene_manifest.json            # [Generado por build_assets.py / limpiable con clean_assets.py] Coordenadas 3 niveles, interruptores, escaleras, city y AABBs
│   ├── audio/                         # 33 WAV PCM (9 base incl. chapala_radio.wav + 24 pasos CC0) + 44 voces Opus .ogg + LICENSES.txt — NO se borra con clean_assets.py
│   │   ├── ambient_horror.wav
│   │   ├── chapala_radio.wav          # Bucle espacial AM/FM de Carnicería Chapala
│   │   ├── door_creak.wav
│   │   ├── door_knock.wav
│   │   ├── footstep.wav
│   │   ├── step_*_{walk,run}_{1,2}.wav # 24 pasos CC0 (wood, tile, rug, stairs, concrete, grass)
│   │   ├── light_switch.wav
│   │   ├── phone_ring.wav
│   │   ├── power_out.wav
│   │   ├── scream.wav
│   │   └── voices/                    # 44 voces de diálogo en español Opus .ogg (657.6 KB, MsEdgeTTS es-MX-JorgeNeural)
│   ├── models/                        # [Generado por build_assets.py / limpiable con clean_assets.py] .glb con PNG embebidos + .obj/.mtl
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
│   │   ├── job_app_chapala.glb        # Solicitud de empleo de Carnicería Chapala en el estante
│   │   ├── vintage_radio.glb          # Radio vintage AM/FM de madera en Carnicería Chapala
│   │   ├── city.glb / .obj / .mtl     # Ciudad de pesadilla 124×120 m (tiendas, Chapala, casas vecinas, parque)
│   │   └── spade.glb / .obj / .mtl
│   ├── textures/                      # [Generado por build_assets.py / limpiable con clean_assets.py] 51 albedos + 32 *_n.png + 32 *_mr.png
│   │   ├── phone_back.png             # Espalda azul metálica sin logo
│   │   ├── phone_screen.png           # Pantalla con notch de gota y llamada entrante de La Pala
│   │   ├── job_app.png                # Solicitud de empleo recortada con borde carmesí
│   │   ├── pc_monitor.png             # Directo 3:33 AM con meme de la pala en el chat
│   │   ├── stool_top.png              # Superficie waffle antideslizante del banquito de plástico
│   │   ├── pc_rgb_fan.png             # Ventilador arcoíris RGB saturado (sin marcas)
│   │   ├── asphalt_road.png / sidewalk_concrete.png / brick_wall.png
│   │   ├── shop_shutter.png / shop_sign_open.png / shop_sign_closed.png / shelf_goods.png
│   │   └── *_n.png / *_mr.png         # Mapas lineales de relieve y metallic-roughness glTF 2.0
│   ├── textures_gpu/                  # [Generado en CI por compress_textures.py / limpiable] *.ktx (ASTC 6×6 SRGB / 4×4 UNORM) + manifest.json
│   └── ui/
│       ├── font_atlas.png / .txt      # Atlas tipográfico anti-aliased multi-peso (1024×512, 4 pesos, 468 glifos)
│       ├── FONT_LICENSE.txt           # Licencia permisiva Bitstream Vera / DejaVu (DejaVu Sans Bold / Book)
│       ├── theme.lua                  # Paleta, márgenes seguros (safe_area), 9-slice, jerarquía y tiempos (Lua 5.5.1)
│       ├── animations.lua             # 11 presets declarativos de entrada, easing, idle y pulsación táctil (Lua 5.5.1)
│       ├── layout.lua                 # 8 pantallas responsivas (loading + 7 existentes: anclajes + Flexbox + 9-slice + font_weight + anim)
│       ├── story_flow.lua             # Flujo completo hasta llamada, apagón, persecución y finales
│       ├── svg/                       # 28 archivos SVG 2 (iconos, botones con degradados y 7 paneles/sombras 9-slice)
│       │   ├── logo_pala.svg
│       │   ├── btn_play.svg / btn_settings.svg / btn_controls.svg / btn_pause.svg / btn_back.svg
│       │   ├── btn_interact.svg
│       │   ├── btn_flashlight.svg / btn_flashlight_off.svg
│       │   ├── btn_run.svg / btn_run_active.svg
│       │   ├── panel_kraft_9s.svg / panel_dark_9s.svg / panel_steel_9s.svg
│       │   ├── panel_danger_9s.svg / panel_success_9s.svg / badge_amber_9s.svg / ui_shadow_9s.svg
│       │   ├── joystick_base.svg / joystick_knob.svg / crosshair.svg
│       │   ├── icon_box.svg / icon_door.svg / icon_phone.svg / icon_window.svg
│       │   └── icon_spade_alert.svg / icon_audio_on.svg / icon_audio_off.svg
│       └── texts/                     # Tablas editables UTF-8 (clave=valor) en español
│           ├── es_ui.txt
│           ├── es_objectives.txt
│           ├── es_dialogues.txt
│           └── es_controls.txt
├── engine/
│   ├── Cargo.toml                     # Rust 1.100.1 (edición 2024), crates MIT/Apache-2.0, feature opcional debug-validation
│   ├── build.rs                       # Compila GLSL 450 → SPIR-V Vulkan 1.1 con glslc
│   ├── shaders/
│   │   ├── shadow.vert                # Shadow Map solo-profundidad para la linterna (Vulkan 1.1)
│   │   ├── mesh.vert / mesh.frag      # HDR lineal PBR Cook-Torrance GGX, Hardware PCF, 7 Specialization Constants
│   │   ├── bloom.frag                 # Extracción HDR soft-knee + blur gaussiano separable en 2 pasadas (1/4 res)
│   │   ├── post.vert                  # Fullscreen triangle para bloom (BloomPush 32 B)
│   │   ├── post_swap.vert             # Fullscreen triangle con pre-rotación nativa hacia swapchain (PostPush 64 B)
│   │   ├── post.frag                  # 4 Specialization Constants, ACES Filmic post-bloom, Terror 3:33 y dithering
│   │   └── ui.vert / ui.frag          # Pipeline 2D con alfa premultiplicado y pre-rotación nativa (UiPush 48 B)
│   └── src/
│       ├── lib.rs                     # Entrada android_main, pantalla de carga inmediata, hilo la-pala-loader, subida 1 modelo/frame y bucle Vulkan 1.1
│       ├── debug_log.rs               # Buffer circular + deduplicación + archivo debug_logs.txt (solo feature debug-validation)
│       ├── assets/
│       │   ├── mod.rs                 # Carga glTF 2.0 (.glb), nombres de imagen, AABB local y manifiesto extendido
│       │   ├── ktx.rs                 # Parser KTX1 sin dependencias (ASTC 4×4/6×6 y ETC2, UNORM/SRGB) + tests
│       │   └── pack.rs                # Desempaquetador en memoria de game_pack.tar.zst (ruzstd 0.9 + tar 0.4) + tests
│       ├── game/
│       │   ├── mod.rs                 # Orquestador GameState, linterna, volumen, dialogue_seq, estado Chapala, colisiones mundo/ciudad y reset
│       │   ├── state.rs               # Máquina de estados pura (incl. ChapalaEnterCutscene, ChapalaEscape, ChapalaScreamer, WorkMeterFull) + tests
│       │   ├── chapala.rs             # Lógica modular de Carnicería Chapala: patrullas, radio espacial y barra de ganas de chambear (+ tests)
│       │   ├── tick.rs                # Bucle por frame: animaciones, cinemática de tropiezo, Chapala, screamer, patrullas y límites
│       │   ├── interact.rs            # Interacciones contextuales (puertas, ático, silla, armarios, ventanas y POIs de ciudad/Chapala)
│       │   ├── input.rs               # Entrada multitáctil Android y arrastre de sliders (set_volume y set_sensitivity)
│       │   ├── physics.rs             # Colisiones AABB (Copy), advance_chaser y muestreo de 3 pisos/escaleras
│       │   └── audio.rs               # Motor cpal + hound (WAV) + ogg/opus-decoder (Opus .ogg) con VoiceTag::{OneShot, Ambient, Radio, Dialogue}
│       ├── lua_ui/
│       │   ├── mod.rs                 # VM Lua 5.5.1 (mlua), parseo recursivo Flexbox, presets de animaciones y SVGs 9-slice
│       │   ├── layout_solver.rs       # Solucionador responsivo compartido con taffy 0.17 (MIT, Flexbox/Grid real) + tests unitarios
│       │   ├── anim.rs                # Evaluador de animaciones declarativas (easing, entradas, idle, pulsación + tests unitarios)
│       │   ├── svg_atlas.rs           # Rasterización SVG 2 → RGBA8 con resvg 0.51.0
│       │   └── text_table.rs          # Parser clave=valor para archivos .txt
│       └── vulkan/
│           ├── mod.rs                 # Fachada VulkanEngine y re-exports
│           ├── debug_validation.rs    # Khronos VK_LAYER_KHRONOS_validation + VK_EXT_debug_utils (solo debug-validation)
│           ├── device.rs              # Instancia, HDR/PCF/aniso/ASTC, pre-rotación nativa (current_transform), FIFO y Drop ordenado
│           ├── gpu_alloc.rs           # Sub-asignador GpuMemoryPool (slabs 16 MB + free-list + coalescencia)
│           ├── types.rs               # Uniformes std140, push constants <= 128 B, SceneModels (+ compressed_ktx) y recursos GPU
│           ├── gpu_resources.rs       # Buffers/texturas en pool, carga KTX1 con respaldo PNG, HDR/bloom/shadow targets
│           ├── pipelines.rs           # 5 pipelines mesh/post especializados (Specialization Constants) + VkPipelineCache
│           ├── scene_pass.rs          # Cámaras con roll 3D, luces y frustum culling AABB (is_aabb_visible)
│           ├── ui_text.rs             # Jerarquía FontRole, estilos 9-slice de toggles y textos dinámicos
│           ├── renderer.rs            # Grabación Shadow+HDR+Bloom2P+Post+UI, destrucción diferida y persistencia de pipeline cache
│           └── font.rs                # Atlas tipográfico anti-aliased multi-peso (title/button/normal/small) + respaldo 5×7
├── tools/
│   ├── mesh_lib.py                    # Geometría procedural + exportadores OBJ/MTL y glTF 2.0 (.glb con COLOR_0/normal/MR)
│   ├── textures.py                    # Generador PNG sin dependencias externas (51 albedos, incl. Carnicería Chapala y radio vintage)
│   ├── pbr_maps.py                    # Genera 32 normal maps (*_n.png) y 32 mapas metallic-roughness (*_mr.png)
│   ├── bake_ao.py                     # Baking de AO por vértice (9 rayos + oclusión piso/techo)
│   ├── build_font_atlas.py            # Genera font_atlas.png/.txt multi-peso (1024×512) y FONT_LICENSE.txt (DejaVu Bold/Book)
│   ├── build_setup.py                 # Banquito plástico, torre PC panorámica RGB y monitor de oficina 60 Hz (sin marcas)
│   ├── chat_meme_rgba.bin             # Meme del chat empaquetado para el monitor de la PC gamer
│   ├── phone_call_rgba.bin            # Imagen estática de llamada entrante de La Pala
│   ├── job_app_rgba.bin               # Hoja de solicitud de empleo sin logos comerciales
│   ├── build_spade.py                 # Modelado 3D de la pala curva (sin marcas)
│   ├── build_boxes.py                 # Modelado 3D de caja cerrada y caja abierta
│   ├── build_phone.py                 # Modelado 3D del celular azul, solicitudes de empleo (original y Chapala) y radio vintage AM/FM
│   ├── build_house.py                 # Casa de 3 niveles (incl. ático), escaleras, patio y manifiesto extendido
│   ├── build_city.py                  # Ciudad extensa (calles, Carnicería Chapala, tiendas, casas vecinas, parque y patrol_spawns)
│   ├── build_assets.py                # Orquesta modelos (.glb/.obj/.mtl), mapas PBR, baking de AO y scene_manifest.json
│   ├── compress_textures.py           # Comprime texturas a KTX1 ASTC/ETC2 con mipmaps (envuelve astcenc / toktx)
│   ├── pack_assets.py                 # Empaqueta recursivamente .glb, .wav y .ogg (incl. voices/*.ogg) en assets/game_pack.tar.zst
│   ├── generate_voices.cjs            # Generador reutilizable MsEdgeTTS (es-MX-JorgeNeural -> Opus .ogg 32 kbps)
│   ├── voices_tts/README.md           # Guía rápida para regenerar o añadir nuevas voces con MsEdgeTTS
│   ├── clean_assets.py                # Elimina assets/models/, textures/, textures_gpu/, scene_manifest.json y game_pack.tar.zst (preserva audio/ y ui/)
│   ├── rasterizer.c                   # Rasterizador C11 con Z-buffer para capturas locales
│   ├── render_preview.py              # Genera láminas PNG de inspección en renders/ (incl. attic_city_sheet.png y chapala_sheet.png)
│   └── test_assets.py                 # Suite unittest (11 pruebas: GLB+PBR+AO, Chapala, KTX1, tar.zst, 44 voces Opus, taffy, shaders Vulkan 1.1, Debug Khronos, WAV, marcas, SVG, Lua, fuente)
├── renders/                           # Hojas visuales generadas por consola (spade_sheet, boxes_sheet, house_*, attic_city_sheet, chapala_sheet)
├── store_assets/                      # Ícono WebP sin pérdida actual y logo limpio 512/1024 px para tiendas (fuera del APK)
├── src/                               # Solo Hello World web para mantener activo el entorno de previsualización
│   ├── App.tsx
│   ├── index.css
│   └── main.tsx
├── index.html                         # Entrada web mínima
├── metadata.json                      # Metadatos del entorno
├── package.json                       # Configuración Vite/React del entorno web
├── CHANGELOG.md                       # Notas de lanzamiento (v1.1 en desarrollo + v1.0) usadas por GitHub Releases
├── LICENSE                            # Licencia de todos los derechos reservados de "La pala"
├── README.md                          # Guía general y arranque rápido (v1.1 en desarrollo)
├── ROADMAP.md                         # Estado actual (v1.1 en desarrollo) y plan de mejoras futuras
├── STRUCTURE.md                       # Este documento
├── AI_CONTEXT.md                      # Contexto técnico para IA
├── AGENTS.md                          # Reglas para agentes de código
├── README_AI.md                       # Entrada rápida para asistentes IA
└── MEME_AGARRAR_LA_PALA.md            # Investigación cultural del meme
```

## Separación de responsabilidades
- **Rust (`engine/`):** lógica pesada, física, cámara con roll 3D, Vulkan 1.1, entrada multitáctil y audio.
- **Lua + SVG + `.txt` (`assets/ui/`):** diseño visual, estructura de 8 pantallas (`loading`, `title`, `hud`, `pause`, `settings`, `filters`, `controls`, `more`), colores, diálogos y flujo narrativo.
- **Python + C11 (`tools/`):** creación y validación visual de los modelos 3D antes de subir a compilación Android.
- **Kotlin mínimo (`android/`):** contenedor `NativeActivity` con corrutinas para barras inmersivas y recorte de cámara.
