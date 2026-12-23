# README_AI — Guía rápida para asistentes IA

Punto de entrada rápido si eres una IA ayudando a continuar o mejorar **La pala**.

## Qué es este proyecto
Un juego móvil 3D para Android (`arm64-v8a`, **Vulkan 1.1 estricto**) basado en el meme viral **«agarrar la pala»**. El motor propio está hecho en **Rust 1.100.1**, con diseño y guión en **Lua 5.5.1 + SVG 2 + `.txt`**, modelos 3D generados por **Python**, y compilación del APK vía **GitHub Actions** (**Gradle `9.9.4` / AGP `9.5.0`**).

**Estado actual:** públicamente se presenta como **v1.0** en la pantalla dedicada **«Más del juego»** (`more` en `layout.lua`), con licencia propietaria de todos los derechos reservados en [`LICENSE`](LICENSE). A nivel técnico, el motor modulariza `engine/src/game/`, `engine/src/lua_ui/` y `engine/src/vulkan/`, incluye **sombras reales en la linterna (Shadow Map `1024×1024` + PCF 3×3)**, **AO horneado por vértice (`COLOR_0`)**, **PBR real (Cook-Torrance GGX) con mapas de relieve (`*_n.png`) y metallic-roughness (`*_mr.png`)**, **post-procesado comercial** (bloom gaussiano separable en 2 pasadas, ACES Filmic, split-toning *Terror 3:33*, nitidez adaptativa y dithering anti-banding), **interfaz responsiva de nivel comercial** (**Lua 5.5.1 + anclajes/márgenes seguros/Flexbox** en `layout_solver.rs`, **7 paneles/sombras 9-slice SVG 2** con degradados en `resvg`, **atlas tipográfico anti-aliased multi-peso `1024×512`** con 4 pesos `title`/`button`/`normal`/`small` y respaldo `5×7`, y **animaciones declarativas** en `animations.lua` + `anim.rs`), diálogos sin spoilers del sueño, el **ático habitable** (`Y = 6.00..9.35 m`), la **ciudad extensa** (`city.glb`), **ventanas de escape batientes (`window_sash.glb`)**, y una **animación realista de carrera y caída al asfalto** (`look_at_rh_roll`). **El juego se seguirá mejorando progresivamente** (ver [`ROADMAP.md`](ROADMAP.md)).

## Orden de lectura recomendado
1. **[`AGENTS.md`](AGENTS.md)** — reglas obligatorias (64 bits, Vulkan 1.1, cero marcas, licencias permisivas, CI).
2. **[`CHANGELOG.md`](CHANGELOG.md)** — resumen completo de todo lo que ofrece la **v1.0** (usado por GitHub Releases).
3. **[`LICENSE`](LICENSE)** — licencia de derechos reservados del juego **La pala**.
4. **[`AI_CONTEXT.md`](AI_CONTEXT.md)** — versiones exactas, convenciones de coordenadas y lista de bugs ya corregidos para no repetirlos.
5. **[`STRUCTURE.md`](STRUCTURE.md)** — árbol real de archivos y qué hace cada módulo.
6. **[`ROADMAP.md`](ROADMAP.md)** — estado actual (**v1.0**) y siguientes mejoras priorizadas (`v1.1`+).
7. **[`MEME_AGARRAR_LA_PALA.md`](MEME_AGARRAR_LA_PALA.md)** — investigación cultural del meme y cómo mantener fiel el humor.

## Comprobación rápida de estado
- **Web (`src/App.tsx`):** debe seguir siendo solo `Hello World`.
- **Assets locales (generar → probar → limpiar):**
  ```bash
  python3 tools/build_assets.py
  python3 -m unittest tools/test_assets.py -v
  python3 tools/clean_assets.py
  ```
  `tools/clean_assets.py` elimina únicamente `assets/models/` (`.glb`/`.obj`/`.mtl`), `assets/textures/` y `assets/scene_manifest.json` para mantener liviano el repositorio y el explorador (sin crear `.gitignore`); preserva intactos `assets/audio/` y `assets/ui/`.
- **Rust / Android APK:** `debug` se compila en `.github/workflows/android-build.yml` y `release` firmado (solo en releases `>= v1.0`) en `.github/workflows/android-release.yml`; ambos regeneran los assets con `python3 tools/build_assets.py`, excluyen `assets/textures/` y `models/*.obj`/`.mtl` del APK y comparten la misma firma.

## Antes de responder al usuario
- Recuerda que el usuario trabaja **desde su teléfono (sin PC)**.
- Razona el impacto de cada cambio antes de editar y mantén los cambios modulares, claros y explicados en español sencillo.
- No cambies el diseño, iconos ni lógica existente salvo que el usuario lo pida o sea necesario para corregir un bug real.
