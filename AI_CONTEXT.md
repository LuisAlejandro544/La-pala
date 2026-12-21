# AI Context (`AI_CONTEXT.md`)

Contexto técnico consolidado del proyecto **El Golpe de la Pala** para que cualquier asistente de IA pueda continuar el desarrollo con precisión sin reintroducir errores previos.

> **Nota clave:** el juego ya funciona en un teléfono Android real (horizontal, 3D Vulkan 1.1, UI Lua/SVG y texto en español), pero **se intentará mejorar continuamente** en próximas iteraciones (`ROADMAP.md`).

---

## 1. Contexto del usuario y flujo de trabajo
- **El usuario trabaja únicamente desde un teléfono móvil (sin PC).**
- La compilación del motor Rust y del `.apk` ocurre en **GitHub Actions** (`.github/workflows/android-build.yml`, runner `ubuntu-latest` / `ubuntu26`).
- **Distribución:** APK directo para **Uptodown / tiendas de terceros**, nunca Google Play Services.
- **Idioma:** responder siempre en español claro y directo.

---

## 2. Stack exacto y dependencias (licencias permisivas MIT / Apache-2.0)
- **Rust:** `1.100.1` (`edition = "2024"`, `rust-version = "1.100"`), crate `el_golpe_de_la_pala` (`cdylib` + `rlib`).
- **Crates principales (`engine/Cargo.toml`):**
  - `ash = "0.38.0"` — bindings Vulkan 1.1 de bajo nivel (`ash::khr::{surface, android_surface, swapchain}`).
  - `glam = "0.33"` — álgebra lineal (en `renderer.rs` usamos helpers propios `perspective_vk` y `look_at_rh` para evitar deprecaciones y controlar clip-space Vulkan `[0..1]` con Y invertida).
  - `mlua = { version = "0.12.3", features = ["lua55", "vendored", "send"] }` — Lua **5.5.1** embebido (`global Theme = ...`, `global Layout = ...`, `global Story = ...`).
  - `resvg = "0.51.0"` — SVG 2 (re-exporta su propia `tiny_skia 0.12` y `usvg 0.51`; **no** agregar `tiny-skia 0.11` separado).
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
8. **Push constants de Vulkan 1.1:** el límite mínimo garantizado es **128 bytes**. `viewProj` se movió al UBO `SceneLights` (`set = 0, binding = 0`, 208 B) para dejar `ObjectPush` en **96 B**.
9. **Juego girado 90° en horizontal:** usar `pre_transform = IDENTITY` (cuando esté soportado) y cambiar `extent` de vertical a horizontal si `caps.current_transform` es `ROTATE_90`/`ROTATE_270` y `extent.height > extent.width`.
10. **Texto invisible en `logo_pala.svg`:** `resvg` no tiene fuentes del sistema cargadas, por lo que `renderer.rs` dibuja `"EL GOLPE"` y `"DE LA PALA"` encima de la tarjeta SVG usando `font.rs`.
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
17. **Celular 3D sin marcas y persecución:** `phone.glb` (azul cobalto con cámara dual vertical, sensor de huella y notch en gota, **cero logos**) + `job_app.glb` (recortado sin icono inferior izquierdo).

---

## 4. Limitaciones actuales conocidas (oportunidades de mejora)
- `font.rs` usa mapa de bits `5×7` (funcional y sin dependencias, pero mejorable con una fuente TTF/SDF permisiva).
- El entorno contenedor local **no** tiene `rustc`, `cargo`, `blender` ni Android NDK; la compilación Rust/APK se verifica en GitHub Actions.
- El contenedor local sí tiene `python3` (stdlib), `gcc`, `ImageMagick`, `node`, `npm` y `playwright-cli`.
- La app compila la librería Rust en `--release`, mientras Gradle aún empaqueta con `assembleDebug`; la firma release para Uptodown está en `ROADMAP.md`.

---

## 5. Convenciones de coordenadas y escena (`assets/scene_manifest.json`)
- Unidades: **metros**, eje vertical **`+Y`**, mano derecha. Casa de **2 pisos** (`Y = 0.0` planta baja, `Y = 3.0` planta alta).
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
- Horda de palas (`shovel_horde`): 4 palas avanzando desde `Z = 9.1..9.8` hacia `Z = 5.45..5.90` frente a la puerta principal.
- Velocidades: caminar `2.55 m/s`, correr `4.46 m/s` (`btn_run` + energía), persecución solicitud de empleo `2.65 m/s`.
- Regla de cámara/movimiento: `forward = (sin(yaw), 0, cos(yaw))`, `right = (-cos(yaw), 0, sin(yaw))`.
