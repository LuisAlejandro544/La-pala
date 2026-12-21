# README_AI — Guía rápida para asistentes IA

Punto de entrada rápido si eres una IA ayudando a continuar o mejorar **La pala**.

## Qué es este proyecto
Un juego móvil 3D para Android (`arm64-v8a`, **Vulkan 1.1 estricto**) basado en el meme viral **«agarrar la pala»**. El motor propio está hecho en **Rust 1.100.1**, con diseño y guión en **Lua 5.5.1 + SVG 2 + `.txt`**, modelos 3D generados por **Python**, y compilación del APK vía **GitHub Actions** (**Gradle `9.9.4` / AGP `9.5.0`**).

**Estado actual:** públicamente se presenta como **v1.0** en la nueva pantalla dedicada **«Más del juego»** (`more` en `layout.lua`), con licencia propietaria de todos los derechos reservados en [`LICENSE`](LICENSE). A nivel técnico, el motor modulariza `engine/src/game/` y `engine/src/vulkan/`, incluye el **ático habitable** (`Y = 6.00..9.35 m`), la **ciudad extensa de pesadilla** (`city.glb`), **ventanas de escape con doble hoja animada (`window_sash.glb`)**, y una **animación realista de carrera y caída al asfalto** con rotación lateral de cámara (`look_at_rh_roll`). **El juego se seguirá mejorando progresivamente** (ver [`ROADMAP.md`](ROADMAP.md)).

## Orden de lectura recomendado
1. **[`AGENTS.md`](AGENTS.md)** — reglas obligatorias (64 bits, Vulkan 1.1, cero marcas, licencias permisivas, CI).
2. **[`LICENSE`](LICENSE)** — licencia de derechos reservados del juego **La pala**.
3. **[`AI_CONTEXT.md`](AI_CONTEXT.md)** — versiones exactas, convenciones de coordenadas y lista de bugs ya corregidos para no repetirlos.
4. **[`STRUCTURE.md`](STRUCTURE.md)** — árbol real de archivos y qué hace cada módulo.
5. **[`ROADMAP.md`](ROADMAP.md)** — siguientes mejoras priorizadas.
6. **[`MEME_AGARRAR_LA_PALA.md`](MEME_AGARRAR_LA_PALA.md)** — investigación cultural del meme y cómo mantener fiel el humor.

## Comprobación rápida de estado
- **Web (`src/App.tsx`):** debe seguir siendo solo `Hello World`.
- **Assets locales:**
  ```bash
  python3 -m unittest tools/test_assets.py -v
  ```
- **Rust / Android APK:** se compila en GitHub Actions (`.github/workflows/android-build.yml`) con `cargo check --all-targets`, `cargo test --lib`, `cargo clean`, `cargo ndk -t arm64-v8a --platform 29` y `./gradlew assembleDebug`.

## Antes de responder al usuario
- Recuerda que el usuario trabaja **desde su teléfono (sin PC)**.
- Razona el impacto de cada cambio antes de editar y mantén los cambios modulares, claros y explicados en español sencillo.
- No cambies el diseño, iconos ni lógica existente salvo que el usuario lo pida o sea necesario para corregir un bug real.
