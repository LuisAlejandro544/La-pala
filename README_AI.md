# README_AI — Guía rápida para asistentes IA

Punto de entrada rápido si eres una IA ayudando a continuar o mejorar **La pala**.

## Qué es este proyecto
Un juego móvil 3D para Android (`arm64-v8a`, **Vulkan 1.1 estricto**) basado en el meme viral **«agarrar la pala»**. El motor propio está hecho en **Rust 1.100.1**, con diseño y guión en **Lua 5.5.1 + SVG 2 + `.txt`**, modelos 3D generados por **Python**, y compilación del APK vía **GitHub Actions** (**Gradle `9.9.4` / AGP `9.5.0`**).

**Estado actual:** públicamente el último release es **v1.0** en la pantalla **«Más del juego»** (`more` en `layout.lua`), y actualmente trabajamos en la **v1.1 (en desarrollo)**: **pantalla de carga animada (`ScreenId::Loading`, 8 pantallas totales)** en arranque (hilo secundario `la-pala-loader`, omisión de pases 3D iniciales y subida incremental de 1 modelo/frame a GPU) y **antes de cada partida** (`0.62 s` calentando shaders), **Carnicería Chapala**, **radio vintage AM/FM (`chapala_radio.wav`, bucle espacial)**, **solicitud en el estante (`job_app_chapala.glb`)**, cinemática de entrada con insulto, **5 solicitudes patrullando la ciudad** (`engine/src/game/chapala.rs`), **screamer de pie (+5%)**, barra de **«Ganas de chambear» (0–100%, +1% cada 3 s al mirar solicitudes → derrota `WorkMeterFull`)**, **`taffy 0.17` (MIT)** en `layout_solver.rs`, **44 voces en español Opus (`.ogg`, `657.6 KB`, `es-MX-JorgeNeural`)** en `assets/audio/voices/` (decodificadas en Rust puro con `ogg 0.9.2` + `opus-decoder 0.1.1`; generador guardado en `tools/generate_voices.cjs`) y empaquetado sólido **`assets/game_pack.tar.zst`** (`ruzstd 0.9` + `tar 0.4`). La base técnica modulariza `engine/src/game/`, `engine/src/lua_ui/` y `engine/src/vulkan/`, incluye **HDR lineal real** (`B10G11R11` → `RGBA16F` → `RGBA8`) antes del bloom separable con **ACES Filmic** en `post.frag`, **Hardware PCF** (`sampler2DShadow`) en el Shadow Map `1024×1024`, **filtrado anisotrópico ≤ 8×** (solo 3D), **Specialization Constants** (5 pipelines `PATATA`..`MAX`), **frustum culling por primitiva** en pase principal y sombras, **pre-rotación nativa** (`post_swap.vert` / `ui.vert`), **`VkPipelineCache` en disco**, **`GpuMemoryPool`** (slabs 16 MB), **destrucción diferida de texturas**, **texturas comprimidas ASTC KTX1** con respaldo PNG embebido, **AO horneado por vértice (`COLOR_0`)**, **PBR Cook-Torrance GGX**, **interfaz responsiva** (**Lua 5.5.1 + `taffy` Flexbox/Grid + anclajes/márgenes seguros**, **7 paneles/sombras 9-slice SVG 2**, **atlas tipográfico multi-peso `1024×512`**, y **animaciones declarativas**), **ático habitable**, **ciudad extensa** y **ventanas batientes animadas**. En el **APK Debug únicamente** se incluye **Khronos Vulkan Validation Layers** (`VK_LAYER_KHRONOS_validation`, `arm64-v8a`, Apache-2.0, feature Cargo `debug-validation`) junto a un **visor interno de registros (`DebugLogActivity`)** accesible desde el botón flotante `LOG` (Release no incluye nada de depuración).

## Orden de lectura recomendado
1. **[`AGENTS.md`](AGENTS.md)** — reglas obligatorias (64 bits, Vulkan 1.1, cero marcas, licencias permisivas, CI).
2. **[`CHANGELOG.md`](CHANGELOG.md)** — resumen completo de **v1.1 (en desarrollo)** y **v1.0** (usado por GitHub Releases).
3. **[`LICENSE`](LICENSE)** — licencia de derechos reservados del juego **La pala**.
4. **[`AI_CONTEXT.md`](AI_CONTEXT.md)** — versiones exactas, convenciones de coordenadas y lista de bugs ya corregidos para no repetirlos.
5. **[`STRUCTURE.md`](STRUCTURE.md)** — árbol real de archivos y qué hace cada módulo.
6. **[`ROADMAP.md`](ROADMAP.md)** — estado actual (**v1.1 en desarrollo**) y siguientes mejoras priorizadas (`v1.1` / `v2.0`).
7. **[`MEME_AGARRAR_LA_PALA.md`](MEME_AGARRAR_LA_PALA.md)** — investigación cultural del meme y cómo mantener fiel el humor.

## Comprobación rápida de estado
- **Web (`src/App.tsx`):** debe seguir siendo solo `Hello World`.
- **Assets locales (generar → probar → limpiar):**
  ```bash
  python3 tools/build_assets.py
  python3 -m unittest tools/test_assets.py -v
  python3 tools/compress_textures.py --format astc --optional
  python3 tools/clean_assets.py
  ```
  `tools/clean_assets.py` elimina únicamente `assets/models/` (`.glb`/`.obj`/`.mtl`), `assets/textures/`, `assets/textures_gpu/` y `assets/scene_manifest.json` para mantener liviano el repositorio y el explorador (sin crear `.gitignore`); preserva intactos `assets/audio/` y `assets/ui/`.
- **Rust / Android APK:** `debug` se compila en `.github/workflows/android-build.yml` (con **ASTC KTX1**, feature **`debug-validation`**, **`libVkLayer_khronos_validation.so`** `arm64-v8a` y pantalla **`DebugLogActivity`**) y `release` firmado (solo en releases `>= v1.0`) en `.github/workflows/android-release.yml` (con **ASTC KTX1**, sin capas ni logs Debug); ambos regeneran los assets, excluyen `assets/textures/` y `models/*.obj`/`.mtl` del APK y comparten la misma firma.

## Antes de responder al usuario
- Recuerda que el usuario trabaja **desde su teléfono (sin PC)**.
- Razona el impacto de cada cambio antes de editar y mantén los cambios modulares, claros y explicados en español sencillo.
- No cambies el diseño, iconos ni lógica existente salvo que el usuario lo pida o sea necesario para corregir un bug real.
