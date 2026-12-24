# AI Context (`AI_CONTEXT.md`)

Contexto técnico consolidado del proyecto **La pala** para que cualquier asistente de IA pueda continuar el desarrollo con precisión sin reintroducir errores previos.

> **Nota clave:** el juego se distribuye bajo derechos reservados ([`LICENSE`](LICENSE)) y se presenta actualmente como **v1.0** en la pantalla **«Más del juego»**. Funciona en Android real (horizontal, 3D Vulkan 1.1, UI Lua/SVG y texto en español) y **se seguirá mejorando continuamente** (`ROADMAP.md`).

---

## 1. Contexto del usuario y flujo de trabajo
- **El usuario trabaja únicamente desde un teléfono móvil (sin PC).**
- La compilación del motor Rust y del `.apk` ocurre en **GitHub Actions** (`.github/workflows/android-build.yml`, runner `ubuntu-latest` / `ubuntu26`).
- **Distribución:** APK directo para **Uptodown / tiendas de terceros**, nunca Google Play Services.
- **Idioma:** responder siempre en español claro y directo.

---

## 2. Stack exacto y dependencias (licencias permisivas MIT / Apache-2.0)
- **Rust:** `1.100.1` (`edition = "2024"`, `rust-version = "1.100"`), crate interno `el_golpe_de_la_pala` (`cdylib` + `rlib`, conservado por compatibilidad binaria con Android; título visible del juego: **«La pala»**, `tag` logcat `LaPala`).
- **Crates principales (`engine/Cargo.toml`):**
  - `ash = "0.38.0"` — bindings Vulkan 1.1 de bajo nivel (`ash::khr::{surface, android_surface, swapchain}`).
  - `glam = "0.33"` — álgebra lineal (en `renderer.rs` usamos helpers propios `perspective_vk` y `look_at_rh` para evitar deprecaciones y controlar clip-space Vulkan `[0..1]` con Y invertida).
  - `mlua = { version = "0.12.3", features = ["lua55", "vendored", "send"] }` — Lua **5.5.1** embebido (`global Theme = ...`, `global Layout = ...`, `global Story = ...`, `global Animations = ...`).
  - `resvg = "0.51.0"` — SVG 2 (re-exporta su propia `tiny_skia 0.12` y `usvg 0.51`; **no** agregar `tiny-skia 0.11` separado). Rasteriza también los 7 paneles/sombras `*_9s.svg` a `192×192`.
  - `gltf = "1.4"` + `image = { version = "0.25", default-features = false, features = ["png"] }` — modelos `.glb` con texturas PNG embebidas decodificadas a RGBA8.
  - `serde = { version = "1.0", features = ["derive"] }` + `serde_json = "1.0"` — carga de `assets/scene_manifest.json`.
  - `cpal = "0.18.2"` — audio procedural (golpes en puerta y acorde de susto).
  - Solo Android: `android-activity = { version = "0.6.1", features = ["native-activity"] }`, `android_logger = "0.15"`, `ndk = "0.9"`, `raw-window-handle = "0.6"`.
- **Android / Gradle:**
  - **Gradle / `gradlew` `9.9.4`** + **AGP `9.5.0`** (Kotlin integrado nativamente: **NO** aplicar `org.jetbrains.kotlin.android`; usar `kotlin { jvmToolchain(17) }`).
  - `minSdk = 29`, `compileSdk = 35`, `targetSdk = 35`, `build-tools;36.0.0`, `ndkVersion = "28.0.13004108"`.
  - ABI exclusiva: **`arm64-v8a`** (64 bits únicamente).
  - `AndroidManifest.xml`: `android.hardware.vulkan.version="0x00401000"` y `vulkan.level="1"` con `android:required="true"`.
  - `MainActivity.kt`: extiende `NativeActivity`, usa corrutinas y `LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES`.
- **Web (solo entorno host):** `src/App.tsx` debe permanecer únicamente como `Hello World`.

---

## 3. Errores históricos ya resueltos (NO reintroducir)
1. **`alsa-sys` en Linux CI:** requiere `libasound2-dev pkg-config` en el workflow antes de `cargo check` / `cargo test`.
2. **`resvg 0.51` / `tiny-skia`:** usar `resvg::tiny_skia::Pixmap` y pasar **3 argumentos** a `usvg::Tree::from_data(data, &opt, &Resolvers::default())`.
3. **`cpal 0.18.2`:** `config.sample_rate()` devuelve `u32` directo (sin `.0`) y `build_output_stream(config.into(), ...)` toma `StreamConfig` por valor.
4. **`cargo-ndk 4.1.2`:** `-p 29` se interpreta como `--package 29` y entra en pánico. Usar **`--platform 29`** (necesario para `libaaudio.so`, API 26+).
5. **Ruta de assets en Gradle:** `android/app/build.gradle.kts` debe usar `assets.srcDirs("../../assets")` (no `../assets`).
6. **Variables NDK en GitHub runner:** exportar `ANDROID_NDK`, `ANDROID_NDK_HOME` y `ANDROID_NDK_ROOT` apuntando a `28.0.13004108`, e incluir `shader-tools/linux-x86_64` en `$GITHUB_PATH` para `glslc`.
7. **Pantalla negra inicial:** `VulkanContext` inicialmente no creaba superficie, swapchain, pipelines ni presentaba frames; hoy `device.rs` + `renderer.rs` ejecutan todo el pipeline real Vulkan 1.1.
8. **Push constants y UBO de Vulkan 1.1:** el límite mínimo garantizado es **128 bytes**. `viewProj` y `lightViewProj` viven en el UBO `SceneLights` (`set = 0, binding = 0`, **592 B**) junto a `uShadowMap` (`set = 0, binding = 1`, `sampler2DShadow`). Push constants: `ShadowPush` **64 B**, `ObjectPush` **112 B** (incluye `pbr_flags`), `BloomPush` **32 B**, `PostPush` **64 B** (incluye `preRot`, compartido entre `post_swap.vert` y `post.frag`), `UiPush` **48 B** (incluye `preRot`).
9. **Pre-rotación nativa en Android (TBDR):** evolucionó desde `IDENTITY` a `pre_transform = current_transform`, rotando en `post_swap.vert` y `ui.vert` con `preRot.xy = (cos, sin)` y usando `ctx.logical_extent()` para aspecto/viewport/offscreen.
10. **Texto invisible en `logo_pala.svg`:** `resvg` no tiene fuentes del sistema cargadas, por lo que `renderer.rs` dibuja `"LA PALA"` encima de la tarjeta SVG usando `font.rs`.
11. **Acentos españoles en `font.rs`:** `char::to_ascii_uppercase()` no transforma `á, é, í, ó, ú, ü, ñ`; `normalize_glyph_char()` los normaliza primero.
12. **Lifetimes en `LuaUiRuntime::text`:** debe tener `pub fn text<'a>(&'a self, key: &'a str) -> &'a str` para coincidir con `TextTable::get`.
13. **Dirección de giro de puerta principal:** `open_yaw_deg: 102.0` gira hacia adentro del pasillo (`-Z`), evitando golpear la caja del porche (`Z = 5.22`).
14. **Optimización de rendimiento en móvil:**
    - `lib.rs` usa `Duration::ZERO` en `poll_events` mientras el renderer está vivo (evita espera artificial de 8 ms por frame).
    - `renderer.rs` mantiene mapeados de forma persistente los `SceneUniform` buffers (`scene_ptrs`), evitando `map_memory`/`unmap_memory` en cada frame (se liberan con `unmap_memory` en `Drop`).
    - `mesh.frag` añade corte por distancia cuadrada (`maxD2 = intensity * 42.0`) para descartar luces lejanas.
    - `post.frag` desactiva bloom/grano en calidad `PATATA` (`qLevel >= 1.0`).
    - `device.rs` prefiere `FIFO` sobre `MAILBOX` para evitar sobrecarga térmica/batería en Android.
15. **Botón exclusivo de linterna y deshabilitación narrativa:** `btn_flash` (`btn_flashlight.svg` / `btn_flashlight_off.svg`) está separado de `USAR` y se oculta/bloquea (`flashlight_available = false`) al sonar el celular tras abrir la caja.
16. **Textura del monitor PC gamer:** `make_pc_monitor()` (512×288) renderiza una interfaz de directo en vivo con el meme del chat empaquetado en `tools/chat_meme_rgba.bin`.
17. **Celular 3D sin marcas y persecución:** `phone.glb` (azul cobalto con cámara dual vertical, sensor de huella y notch en gota, **cero logos**) + `job_app.glb` (recortado sin icono inferior izquierdo, con `double_sided=True`).
18. **Objetos transparentes / caras invertidas en Vulkan 1.1:** `perspective_vk` invierte Y (`-f`), cancelando el eje Y hacia abajo del framebuffer Vulkan, por lo que los triángulos CCW generados por `tools/mesh_lib.py` siguen siendo `VK_FRONT_FACE_COUNTER_CLOCKWISE`. `create_mesh_pipeline` usaba `CLOCKWISE` y descartaba todas las caras frontales. Corregido a **`vk::FrontFace::COUNTER_CLOCKWISE`**.
19. **Lag, z-fighting y rendija brillante en las escaleras:** se reemplazaron los 15 bloques solapados de altura completa por contrahuellas y huellas compactas sin solapamiento (`riser_bot..top_y - tread_t`, `depth=step_d`), se elevó `floor_tile_mat` a `-0.046` sobre la madera, se extendieron las paredes superiores hasta `WALL_H_GF` (`2.88`) para cerrar la grieta de `0.12 m` y se cortó el hueco real de la ventana este del descanso (`glass_night_mat` en `X1 + 0.02`).
20. **Retícula reactiva y selección por dirección de cámara:** `compute_nearest_interaction` ahora prioriza el objeto hacia el que apunta la cámara (producto punto con `cam_forward`, con fallback cercano ≤ `1.35 m`). El `crosshair` se tiñe ámbar (o rojo en acciones urgentes) y escala `1.24×`, mostrando `prompt_bg` + `prompt_text` debajo con el nombre localizado (`prompt_*`).
21. **Diálogos y caché de texto sin desbordar ni filtrar descriptores:** los subtítulos `subtitle_txt` usan 2 slots persistentes (`dialogue_desc_sets[2]` + `dialogue_tex[2]`), actualizados tras `wait_for_fences` mediante `upload_texture_with_set`. Además, `text_cache` (`160` entradas máx.) usa evicción LRU por `text_frame_counter` y reutiliza descriptores (`free_text_desc_sets` + `device_wait_idle` + `upload_texture_with_set`) para que nunca desaparezcan textos de Ajustes, Game Over ni HUD.
22. **Solicitud de Empleo con colisiones AABB:** `physics::advance_chaser` resuelve intersecciones contra `self.colliders`, intenta bordear paredes lateralmente cuando el paso directo queda bloqueado y sigue la rampa de escaleras (`sample_floor_height`).
23. **Derrota real si entran las palas (`CaughtByShovels`):** durante `CloseFrontDoor`, `shovel_approach_progress` ya no se detiene en `0.86`; avanza hasta `1.0` (más rápido si estás cerca de la puerta abierta) e irrumpen en el pasillo mostrando el final `¡¡AGARRASTE LA PALA!!`.
24. **Silla gamer sentable y 2 armarios abribles:** `gaming_chair` en el dormitorio permite sentarse/levantarse ajustando la cámara a `seat_eye_pos`, y `wardrobes` (dormitorio y pasillo inferior) son muebles huecos que reutilizan `door_wardrobe.glb` con puertas batientes animadas.
25. **Barra de volumen real (`sld_vol` → `cpal`):** antes solo existía `btn_audio` (silenciar). Se añadió `sld_vol` (`0.0..1.0`, `action="set_volume"`) en `layout.lua`, `master_volume: Arc<Mutex<f32>>` (por defecto `0.85`) y `AudioEngine::set_volume` con saturación suave `.tanh()` en `audio.rs`, más lectura porcentual en `ui_text.rs` y soporte para ambos sliders (`set_volume` y `set_sensitivity`) en `input.rs` y `renderer.rs`.
26. **Modularización de `game/` y `vulkan/`:** `game/mod.rs` (512 líneas) delega en `tick.rs`, `interact.rs` e `input.rs` junto a `state.rs`, `physics.rs` y `audio.rs`. `vulkan/renderer.rs` se redujo de 3 668 a 2 062 líneas extrayendo `types.rs` (con `PostPush.params0` en `pub(crate)`), `gpu_resources.rs`, `pipelines.rs`, `scene_pass.rs` y `ui_text.rs`.
27. **Ático habitable (3.er nivel) y ventana oeste del hastial:** `build_house.py` añade el ático en `Y = 6.00..9.35` con rampa `attic_stairs`, puerta `attic_hatch` (reutiliza `door_bedroom.glb`, bisagra `[2.78, 3.0, 1.40]`, `open_yaw_deg: 98.0`), interruptor `"attic"`, bombilla (luz 12, 13 luces totales), cajas, baúl y pala polvorienta. En el hastial oeste (`X0`), las bandas 0 y 1 se dividen alrededor de `Z: 0.0..1.2` con dintel en `Y = ATTIC_Y + 1.98` para evitar huecos en T o tapar el cristal.
28. **Cinemática de escape, tropiezo, jumpscare y ciudad de pesadilla (`city.glb`):** al escapar por una ventana (`EscapeWindow`) transiciona a `WindowTripCinematic` (`4.8 s`: carrera → tropiezo → arremetida de `job_app.glb`), luego a `NightmareJumpscare` (`1.65 s`: flash estroboscópico, primer plano y grito) y finalmente despierta en `DreamCityRoam` en `city.wake_up_pos` (`[-8.2, 0.0, 2.2]`), desbloqueando `city.glb`, `city.lights` (16), `city.colliders` (65) y `city.pois` (11).
29. **Pool de descriptores ampliado para PBR + ciudad + casa + texto:** `renderer.rs` amplía el `descriptor_pool` a `1536` samplers / `1200` sets (con `material_set_layout` de 3 bindings por material: albedo SRGB + normal UNORM + MR UNORM), ajusta `z_far = 155.0` y `fog_density = 0.022` en exterior, libera `self.city.take()` y recursos de sombra/bloom en `Drop`, y deriva `Copy` en `physics::Aabb` para `rebuild_world_collision()`.
30. **Renombre a «La pala», pantalla «Más del juego» y `LICENSE`:** el título visible se actualizó a **«La pala»** (`AndroidManifest.xml`, `logo_pala.svg`, `renderer.rs`, `device.rs`, `es_ui.txt`, `settings.gradle.kts`, `android-build.yml`, `index.html` y documentación `.md`). Se añadió la 7.ª pantalla `more` (`ScreenId::More`, acción `open_more`) indicando que apenas estamos en la **v1.0** y que más adelante se añadirán mejoras, y se creó [`LICENSE`](LICENSE) con derechos reservados.
31. **Ventanas de escape con apertura animada (`window_sash.glb`):** se retiró el cristal estático de las ventanas oeste (`living_west` y `bedroom_west`) en `build_house.py` y se exportó `window_sash.glb` (doble hoja batiente con marco blanco, cruceta, cristal nocturno y picaporte). Al escapar, las hojas giran físicamente hacia afuera (`-90° -> -198°` y `+90° -> +198°`) guiadas por `window_open_progress` antes del salto.
32. **Carrera y caída cinemática realistas con roll 3D (`look_at_rh_roll`):** `compute_camera` ahora devuelve un 5.º ángulo `roll_rad` usado por `look_at_rh_roll`. Correr usa zancada asimétrica figura-8 (`run_bob_phase` + `sprint_blend`), roll lateral, FOV progresivo y respiración agitada. `WindowTripCinematic` (`6.45 s`) encadena 4 fases: abrir ventana y saltar con arco parabólico (`0..1.35 s`), sprint con vistazo rápido atrás (`1.35..3.65 s`), tropiezo + caída libre cuadrática + impacto seco con rebote (`3.65..5.25 s`) y arremetida final (`5.25..6.45 s`).
33. **Botones físicos y barra de volumen de Android:** `lib.rs` devolvía `InputStatus::Handled` para todos los `InputEvent` (incluidos `KeyEvent` de volumen). Ahora solo consume `InputEvent::MotionEvent(_)` y devuelve `InputStatus::Unhandled` para el resto; además `MainActivity.kt` fija `volumeControlStream = AudioManager.STREAM_MUSIC` para que los botones abran la barra de volumen multimedia del sistema.
34. **Diálogos sin spoilers del sueño:** en `assets/ui/texts/es_dialogues.txt` se reescribieron `dlg_dream_city`, `dlg_shelf_market` y `dlg_shelf_cafe` para que el jugador no sepa que está soñando (validado en `tools/test_assets.py`).
35. **Sombras reales en la linterna (Shadow Map + PCF 3×3):** nuevo pase depth-only (`engine/shaders/shadow.vert`, `1024×1024`, `D32_SFLOAT` con respaldo `D16_UNORM`, `compare_enable = false` compatible 100% con Vulkan 1.1, `depth_bias` `1.5`/`2.0`). Se omite si la linterna está apagada o en calidad `< MEDIO`, excluye la caja/celular sostenidos en mano y aplica transición inicial a `DEPTH_STENCIL_READ_ONLY_OPTIMAL`. En `mesh.frag`, filtrado suave PCF de 9 taps (3×3).
36. **AO horneado + PBR real (GGX) + mapas normal/metallic-roughness:** `tools/bake_ao.py` hornea oclusión ambiental por vértice (`COLOR_0` -> `location = 3 inAO`) en `box_open`, `house` y `city`. `tools/pbr_maps.py` genera `29` mapas de relieve (`*_n.png` vía Sobel toroidal) y `29` mapas glTF 2.0 `*_mr.png` (`G=roughness`, `B=metallic`, con charcos húmedos en asfalto y cinta brillante en cartón). En `mesh.frag`: Cook-Torrance GGX + Schlick-GGX + Fresnel Schlick + marco cotangente `dFdx`/`dFdy` (albedo en `SRGB`, normal y MR en `UNORM` lineal).
37. **Post-procesado comercial y tipografía anti-aliased:** `bloom.frag` pasa a blur gaussiano separable de 2 pasadas (`bloom_tmp` + `bloom_target` en 1/4 res); `mesh.frag` aplica **ACES Filmic** lineal y `post.frag` aplica split-toning *Terror 3:33*, curva S, unsharp mask adaptativo y dithering de gradiente entrelazado contra banding de 8 bits en AMOLED. `tools/build_font_atlas.py` genera `assets/ui/font_atlas.png` + `font_atlas.txt` + `FONT_LICENSE.txt` usando fuentes permisivas DejaVu (Bitstream Vera / DejaVu); `font.rs` lo carga con `image` y mantiene el bitmap `5×7` solo como respaldo seguro.
38. **Interfaz comercial responsiva (Anclajes/Flexbox + 9-slice SVG 2 + multi-peso + animaciones Lua):**
    - **Layout responsivo (`engine/src/lua_ui/layout_solver.rs`):** las 7 pantallas de `assets/ui/layout.lua` usan `anchor`/`offset_x`/`offset_y`, márgenes seguros (`Theme.safe_area`) y contenedores Flexbox anidados (`kind = "container"`, `flex_direction`, `justify`, `align_items`, `gap`, `padding`, `flex_grow`, `keep_aspect`). El mismo solver alimenta el renderizado (`renderer.rs`) y el hit-testing táctil/joystick/sliders (`game/input.rs`) para eliminar desfases en `16:9`..`21:9`. Incluye tests unitarios en Rust. *(Nota: no se agregó `taffy` sin compilador local para evitar riesgo de API `0.x` en CI; queda anotado como mejora futura opcional MIT si algún día se requiere CSS Grid/wrapping complejo.)*
    - **Estilo 9-slice SVG 2 sin cambios de shader:** se crearon `panel_{kraft,dark,steel,danger,success}_9s.svg`, `badge_amber_9s.svg` y `ui_shadow_9s.svg`, y se mejoraron con `<linearGradient>` los botones `btn_{play,settings,controls,back}.svg`. `ui_vb`/`ui_ib` se ampliaron a 10 quads (quad 0 = UV completo; quads 1..=9 = malla 3×3 con cortes `[0.0, 0.25, 0.75, 1.0]`), manteniendo intactos `ui.vert`/`ui.frag` y `UiPush` en **32 B**.
    - **Tipografía con jerarquía multi-peso (`1024×512`, 468 glifos):** `tools/build_font_atlas.py` empaqueta 4 pesos reales (`title` Bold 52 pt, `button` Bold 40 pt, `normal` Book 36 pt, `small` Book 26 pt) con cabecera `STYLE|role|lh|base|pt` y filas `G|role|...` (conservando compatibilidad con el formato legado de 8 campos). `ui_text.rs` asigna `FontRole` por elemento (`element_font_role`) y `text_cache_key(text, role, wrap)` evita colisiones en la caché LRU de 160 entradas.
    - **Animaciones declarativas (`assets/ui/animations.lua` + `engine/src/lua_ui/anim.rs`):** 11 presets (`hero_logo`, `screen_title`, `panel_card`, `button_primary`, `button_secondary`, `control_row`, `hud_badge`, `hud_action_pulse`, `hud_action`, `alert_spade`, `text_soft`) con entradas, curvas de easing, ciclos `idle` y compresión táctil. `GameSimulation::set_screen` reinicia `screen_elapsed` y limpia `pressed_element_id`; `tick.rs` avanza `screen_elapsed` incluso fuera de HUD.
    - `LuaUiRuntime::from_sources` ahora recibe un 5.º parámetro `anim_src: Option<&str>`.
39. **Empaquetado ligero, firma compartida y Release automático (v1.0):**
    - `android/app/build.gradle.kts` usa `androidResources.ignoreAssetsPattern` con `!<dir>textures:!*.obj:!*.mtl` (manteniendo los patrones por defecto) para excluir ~5,9 MB no usados en tiempo de ejecución en **debug** y **release**, sin borrarlos del repo (los usa `tools/`).
    - `signingConfigs.create("sharedRelease")` se asigna **tanto a `debug` como a `release`** leyendo `KEYSTORE_FILE`, `KEYSTORE_PASSWORD`, `KEY_ALIAS` y `KEY_PASSWORD` desde entorno/propiedades.
    - `.github/workflows/android-release.yml` se activa **solo** en `release: [published]` con etiqueta `>= v1.0` (`v1.0`, `v1.0.0`, `v1.1`, `release-v1.0`, etc.), exige los 4 secrets (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`), verifica con `apksigner` y `unzip -l`, extrae notas de `CHANGELOG.md` y adjunta el APK al Release.
    - `.github/workflows/android-build.yml` también carga los mismos secrets para firmar el APK `debug` con la misma llave (con aviso si aún no están configurados).
40. **Pase avanzado Vulkan 1.1, TBDR y texturas comprimidas GPU (ASTC KTX1):**
    - **HDR lineal real antes del bloom:** `find_hdr_color_format()` selecciona `B10G11R11_UFLOAT_PACK32` → `R16G16B16A16_SFLOAT` → `R8G8B8A8_UNORM`; `mesh.frag` emite HDR lineal y **ACES Filmic** vive en `post.frag` tras el bloom gaussiano separable (`* 0.48`).
    - **Hardware PCF & anisotropía:** `uShadowMap` es `sampler2DShadow` con `compare_enable(true)` y `LESS_OR_EQUAL` (4 taps rotados); anisotropía ≤ 8× solo en samplers 3D (`sampler_clamp` UI/post/bloom queda en `0.0`).
    - **Specialization Constants:** `mesh.frag` (7 constantes, IDs `0..6`) y `post.frag` (4 constantes, IDs `0..3`) generan 5 pipelines especializados (`PATATA`..`MAX`).
    - **Frustum culling + memoria TBDR:** `is_aabb_visible()` descarta primitivas fuera del frustum tanto en sombras como en el pase principal; `VkPipelineCache` se persiste en `<cache_dir>/vk_pipeline_cache.bin`; `GpuMemoryPool` sub-asigna en slabs de 16 MB con free-list y coalescencia (fallback dedicado `> 8 MB`); `deferred_destroy_textures` evita stalls de `device_wait_idle()` al eviccionar texto.
    - **Compresión ASTC KTX1 en CI (Debug y Release):** `tools/compress_textures.py` envuelve Arm `astcenc 5.2.0` (`-cs` ASTC 6×6 SRGB para albedos, `-cl` ASTC 4×4 UNORM para `*_n`/`*_mr`, evitando `-normal` porque re-empaqueta `rrrg`) generando `assets/textures_gpu/*.ktx` y `manifest.json`; `engine/src/assets/ktx.rs` los parsea sin dependencias con respaldo automático al PNG embebido en `.glb`.
41. **Khronos Vulkan Validation Layers y visor interno de registros (SOLO APK Debug):**
    - **Feature Cargo `debug-validation`** (`engine/Cargo.toml`, `default = []`): desactivada en `android-release.yml` (cero sobrecarga y cero archivos extra en Release) y activada en `android-build.yml` (`cargo check/test` con y sin feature + `cargo ndk ... --release --features debug-validation`).
    - **Logger persistente (`engine/src/debug_log.rs`):** usa `.format(...)` de `android_logger 0.15` para seguir escribiendo a `logcat` (`tag: LaPala`), deduplicar mensajes consecutivos `(xN)`, mantener buffer circular (1000 líneas) y guardar en `<filesDir>/debug_logs.txt` (rotación ~768 KB). Lee `<filesDir>/vulkan_validation.cfg` para permitir activar/desactivar Khronos sin recompilar.
    - **Validación Vulkan (`engine/src/vulkan/debug_validation.rs`):** habilita `VK_LAYER_KHRONOS_validation` y `VK_EXT_debug_utils` (`ash::ext::debug_utils`) solo si ambos están disponibles y la preferencia está activa; encadena `DebugUtilsMessengerCreateInfoEXT` vía `push_next` y destruye el messenger antes de `destroy_instance`.
    - **UI separada solo en Debug (`android/app/src/debug/`):** `DebugHooks.kt` usa un `PopupWindow` no-focalizable sobre `NativeActivity` con botón flotante `LOG` y contador `E:`/`W:` actualizado en `Dispatchers.IO`; `DebugLogActivity.kt` es una pantalla independiente con filtros (`TODO`/`ERROR`/`WARN`/`INFO`/`VULKAN`), interruptor `Khronos`, copiar, compartir `.txt` (vía `FileProvider` exclusivo de `src/debug/res/xml/file_paths.xml`) y limpiar. `src/release/java/.../DebugHooks.kt` es un stub vacío.
    - **CI Debug (`android-build.yml`):** descarga `android-binaries-*.zip` de `KhronosGroup/Vulkan-ValidationLayers` (Apache-2.0), copia únicamente `arm64-v8a/libVkLayer_khronos_validation.so` a `android/app/src/debug/jniLibs/arm64-v8a/` y verifica que el APK Debug la incluya sin ninguna ABI de 32 bits.

---

## 4. Limitaciones actuales conocidas (oportunidades de mejora)
- El entorno contenedor local **no** tiene `rustc`, `cargo`, `glslc`, `astcenc` ni Android NDK; la compilación Rust/SPIR-V/KTX1/APK se verifica en GitHub Actions.
- El contenedor local sí tiene `python3` (stdlib), `gcc`, `ImageMagick`, `node`, `npm` y `playwright-cli`.
- La versión actual del juego es **`v1.0`** en toda la documentación (`CHANGELOG.md`, `README.md`, `ROADMAP.md`, `STRUCTURE.md`, `README_AI.md`, `AI_CONTEXT.md`).
- Los artefactos 3D regenerables (`assets/models/` con `.glb`/`.obj`/`.mtl`, `assets/textures/`, `assets/textures_gpu/` y `assets/scene_manifest.json`) se eliminan tras validar con `python3 tools/clean_assets.py` para mantener liviano el repo/explorador (sin `.gitignore`); `assets/audio/` y `assets/ui/` nunca se borran y CI (`android-build.yml` / `android-release.yml`) vuelve a ejecutar `python3 tools/build_assets.py` y `python3 tools/compress_textures.py` antes de `gradlew`.

---

## 5. Convenciones de coordenadas y escena (`assets/scene_manifest.json`)
- Unidades: **metros**, eje vertical **`+Y`**, mano derecha. Casa de **3 niveles** (`Y = 0.0` planta baja, `Y = 3.0` planta alta, `Y = 6.0..9.35` ático) rodeada por la ciudad de pesadilla (`city.glb`, `124 × 120 m`, límites jugables `X: -61.5..61.5, Z: -51.5..67.5`).
- Spawn jugador: `[-2.55, 3.0, 2.25]`, `yaw_deg: 122.0` (encuadra PC gamer RGB y puerta del dormitorio).
- Puerta dormitorio: bisagra `[1.0, 3.0, 1.55]`, `closed: -90°`, `open: 5°`.
- Celular 3D bajo la almohada (`phone_spot`): `[-3.98, 3.50, 3.72]`.
- Puerta principal: bisagra `[0.34, 0.0, 4.60]`, `closed: 0°`, `open: 102°`.
- Puerta patio trasero: bisagra `[-2.90, 0.0, -3.40]`, `closed: 0°`, `open: -98°`.
- Caja en porche: `[0.80, 0.016, 5.22]`.
- Isla de cocina (dejar/abrir caja): `[1.55, 0.885, -1.15]`.
- Pala revelada: `[1.55, 1.00, -1.15]`, `pitch: -38°`, `yaw: -135°`, `roll: -14°`.
- Ventanas de escape (`escape_windows`): sala oeste `[-4.35, 1.25, 0.65]` y cuarto oeste `[-4.35, 4.25, 1.65]`.
- Spawn solicitud de empleo (`job_app_spawn`): `[-4.25, 0.0, 0.55]`.
- Horda de palas (`shovel_horde`): 4 palas avanzando desde `Z = 9.1..9.8` hacia `Z = 5.45..5.90` (y entrando al pasillo en `Z = 3.25..4.20` si ocurre `CaughtByShovels`).
- Silla gamer (`gaming_chair`): asiento `[-2.16, 3.55, 0.64]`, altura de ojos sentada `[-2.16, 4.14, 0.64]`, `yaw_deg: 172.0`.
- Armarios (`wardrobes`): `bedroom_wardrobe` (arriba, `X: -4.71..-4.07, Z: -0.57..0.81`) y `hall_wardrobe` (abajo, `X: 2.07..3.43, Z: 3.92..4.51`), ambos con `door_wardrobe.glb`.
- Ático (`attic_hatch`): bisagra `[2.78, 3.0, 1.40]`, `closed: 0°`, `open: 98°`, bloqueador `[2.52, 3.0, 1.28]..[3.95, 5.2, 1.50]`, escalera `attic_stairs` (`X: 2.55..3.92, Z: -2.20..1.40`).
- Ciudad de pesadilla (`city`): `wake_up_pos: [-8.2, 0.0, 2.2]`, `16` luces (`city.lights`), `65` colisionadores (`city.colliders`), `11` POIs (`3` `shelf` en tiendas abiertas, `7` `closed_shop` con persianas, `1` `home` en Tu casa) y 3 casas vecinas huecas accesibles.
- Velocidades: caminar `2.55 m/s`, correr `4.46 m/s` (`btn_run` + energía), persecución solicitud de empleo `2.65 m/s`.
- Regla de cámara/movimiento: `forward = (sin(yaw), 0, cos(yaw))`, `right = (-cos(yaw), 0, sin(yaw))`.
- Nota sobre verificación local: en este contenedor se validan `python3 tools/build_assets.py`, `python3 -m unittest tools/test_assets.py -v` (9/9 OK), `python3 tools/compress_textures.py --format astc --optional` y al final `python3 tools/clean_assets.py` (nunca antes de `test_assets.py`); la compilación Rust/Vulkan/APK se verifica en GitHub Actions (`cargo check --all-targets`, `cargo test --lib`, con y sin `--features debug-validation`, y `cargo ndk`).
