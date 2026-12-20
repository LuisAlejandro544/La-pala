# Reglas para Agentes de Código (`AGENTS.md`)

Instrucciones obligatorias para cualquier agente o asistente automatizado que trabaje en este repositorio.

---

## 1. Restricciones técnicas innegociables
1. **Exclusivo 64 bits (`arm64-v8a`):** nunca agregar `armeabi-v7a`, `x86` ni `x86_64` al APK Android.
2. **Vulkan 1.1 obligatorio (`0x00401000`, level 1):** nunca agregar OpenGL, OpenGL ES, ANGLE ni fallbacks gráficos alternativos.
3. **Respetar el stack:**
   - Lógica pesada, motor 3D, física, audio y entrada táctil en **Rust (`1.100.1`, edición 2024)**.
   - Diseño visual, pantallas, tema y flujo narrativo en **Lua (`5.5.1`)**, **SVG 2** y **`.txt`**.
   - Generación de modelos/texturas 3D y previews en **Python (`tools/`)** + rasterizador C11.
   - Contenedor Android mínimo en **Kotlin** con **corrutinas** fuera del hilo principal.
   - **Gradle / `gradlew` `9.9.4` + AGP `9.5.0`** (Kotlin integrado; no reintroducir `org.jetbrains.kotlin.android`).
4. **Sin marcas protegidas:** prohibido incluir nombres, logotipos o etiquetas comerciales (ej. marcas de herramientas o tiendas) en nombres de archivo, texturas, SVGs, textos o código.
5. **Solo licencias permisivas:** usar únicamente dependencias **MIT / Apache-2.0 / BSD / Zlib**. No recomendar ni agregar librerías copyleft (GPL/LGPL/MPL) ni que obliguen a abrir el código.
6. **Sin Google Play Services:** el APK apunta a **Uptodown / instalación directa**.
7. **Entorno web:** mantener `src/App.tsx` únicamente como `Hello World`.

---

## 2. Reglas de arquitectura y calidad
- **Desarrollo modular:** no concentrar toda la lógica en un solo archivo (`device.rs`, `renderer.rs`, `font.rs`, `state.rs`, `physics.rs`, `audio.rs`, etc.).
- **Interfaces multipantalla:** mantener pantallas separadas (`title`, `hud`, `pause`, `settings`, `controls` en `assets/ui/layout.lua`) con botones claros de navegación; nunca mezclar todo en una sola vista.
- **No cambiar diseño, iconos ni lógica sin necesidad:** realizar cambios quirúrgicos y respetar lo que ya funciona.
- **Comentarios explicativos:** cada archivo de código debe documentar claramente para qué sirve su lógica.
- **Push constants ≤ 128 bytes** en shaders Vulkan 1.1 (`mesh.vert` / `mesh.frag` usan 96 B).
- **Pre-transform en Android:** conservar `VK_SURFACE_TRANSFORM_IDENTITY` (y ajuste de `extent` horizontal) salvo que se implemente rotación completa en shaders.
- **No tocar `commit_message.txt`** si llegara a existir (y mantenerlo en español si el usuario pide actualizarlo).

---

## 3. Flujo de trabajo y pruebas
- El usuario **no tiene PC** (solo teléfono). Todo cambio en Rust o Android debe mantenerse compatible con `.github/workflows/android-build.yml`, incluyendo:
  - `cargo check --all-targets`
  - `cargo test --lib`
  - `cargo clean`
  - `cargo ndk -t arm64-v8a --platform 29 -o ../android/app/src/main/jniLibs build --release`
- Antes de terminar cualquier tarea:
  - Si se modifican `tools/` o `assets/`, ejecutar `python3 tools/build_assets.py` y `python3 -m unittest tools/test_assets.py -v`.
  - Si se cambian modelos 3D, regenerar y revisar visualmente las capturas en `renders/` con `python3 tools/render_preview.py`.
  - No leer archivos irrelevantes ni usar `cd` en comandos de consola.
  - Verificar que las dependencias agregadas funcionen realmente (sin soluciones frágiles sin librerías cuando corresponda usar una dependencia sólida).
- **Mejora continua:** al proponer o aplicar nuevas funciones, seguir las prioridades y espíritu de [`ROADMAP.md`](ROADMAP.md) sin romper la versión jugable actual.

---

## 4. Documentación de referencia antes de editar
1. [`README_AI.md`](README_AI.md)
2. [`AI_CONTEXT.md`](AI_CONTEXT.md)
3. [`STRUCTURE.md`](STRUCTURE.md)
4. [`ROADMAP.md`](ROADMAP.md)
