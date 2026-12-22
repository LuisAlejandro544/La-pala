# Hoja de Ruta (ROADMAP) — La pala

Este documento describe la evolución planificada del juego. **Actualmente apenas estamos en la v1.0** para jugadores (como indica la pantalla **«Más del juego»**), y **el juego se seguirá mejorando de forma continua**, iterando sobre gráficos, sonido, jugabilidad, rendimiento en Android de 64 bits y fidelidad cómica al meme de **«agarrar la pala»**.

---

## v1.0 — Versión actual (Completado)
Todo lo implementado hasta el lanzamiento inicial jugable en Android (`arm64-v8a`, **Vulkan 1.1 estricto**, sin OpenGL ES):
- **Motor y arquitectura:** motor propio en **Rust 1.100.1** (edición 2024) modularizado en `game/`, `lua_ui/` y `vulkan/`, sin Google Play Services, licencias permisivas y cero marcas registradas.
- **Historia y mundo 3D:** despertar a las 3:33 AM, casa de **3 niveles** (planta baja, planta alta y **ático habitable**), patio cercado, silla gamer sentable, 2 armarios abribles, celular 3D azul con llamada entrante, **4 palas** avanzando por el jardín, apagón total, **Solicitud de Empleo** con colisiones reales, **ventanas batientes animadas (`window_sash.glb`)**, cinemática realista de carrera/tropiezo/caída (`look_at_rh_roll`), susto en primer plano, **ciudad nocturna extensa (`city.glb`)** con tiendas/estantes/casas vecinas y **3 finales** con reinicio. Diálogos sin spoilers.
- **Gráficos Vulkan 1.1 y audio:** **PBR real (Cook-Torrance GGX)** con normal maps y mapas metallic-roughness, **AO horneado (`COLOR_0`)**, **Shadow Map `1024×1024` + PCF 3×3** para la linterna, bloom gaussiano separable en 2 pasadas, **ACES Filmic**, split-toning *Terror 3:33*, nitidez adaptativa, dithering anti-banding y 8 audios WAV reales (`cpal` + `hound`) con barra de volumen + soporte para botones físicos de Android (`STREAM_MUSIC`).
- **Interfaz comercial responsiva:** **7 pantallas separadas** en **Lua 5.5.1** (`title`, `hud`, `pause`, `settings`, `filters`, `controls`, `more`) con **anclajes + márgenes seguros + Flexbox** (`layout_solver.rs`), **7 paneles/sombras 9-slice SVG 2** con degradados (`resvg 0.51.0`, `UiPush` de 32 B), **atlas tipográfico anti-aliased multi-peso** (`1024×512`, 468 glifos en `title`/`button`/`normal`/`small`, caché LRU de 160 entradas), **animaciones declarativas** (`animations.lua` + `anim.rs`) y subtítulos con efecto máquina de escribir.
- **Empaquetado y CI/CD:** Gradle **`9.9.4`** / AGP **`9.5.0`**, exclusión automática de `assets/textures/` y `models/*.obj`/`.mtl` en `debug` y `release`, **firma compartida** entre `debug` y `release` mediante *GitHub Secrets*, workflow automático `.github/workflows/android-release.yml` (etiquetas `>= v1.0`) y notas tomadas desde [`CHANGELOG.md`](CHANGELOG.md).

---

## v1.1 — Pulido táctil, optimización Vulkan 1.1 y preparación para tiendas de terceros (Próximo)
- **Icono oficial del APK y splash:** agregar `mipmap-*` y `ic_launcher` sin marcas registradas.
- **Feedback táctil y vibración:** pulso háptico opcional al tocar la puerta, abrir la caja, vibración real cuando suena el celular y en el susto final.
- **Animación de solapas de caja:** transición suave de solapas en `box_closed` → `box_open`.
- **Botones de diagnóstico y localización extra:** variantes regionales de `.txt` (rioplatense, neutro, etc.).
- **Completar `assets/audio/LICENSES.txt`** documentando `phone_ring.wav` y `power_out.wav`.
- **Detalles urbanos:** eliminar el solapamiento de líneas amarillas discontinuas en los cruces de `build_city.py`, añadir más interiores interactivos en las tiendas y eventos inquietantes en la ciudad.
- **Pre-rotación nativa opcional en shaders:** evitar rotación en el compositor en GPUs donde `pre_transform = current_transform` ahorre batería y ancho de banda.
- **Evaluación opcional de `taffy` (MIT):** si en el futuro se requieren layouts complejos con CSS Grid o wrapping automático, sustituir `layout_solver.rs` manteniendo `layout.lua` intacto.
- **Frustum culling y batching** para reducir draw calls en la ciudad extensa y sus interiores.
- **Guía de publicación en Uptodown** (metadatos, capturas y política de privacidad offline).

---

## v2.0 — Ideas a largo plazo
- **Nuevas habitaciones / patio:** jardín exterior con tierra para cavar (opcional después del paseo libre) o segundo final humorístico.
- **Soporte de gamepads Bluetooth** en Android.
- **Modo captura de pantalla / foto** para compartir reacciones del meme.

> Todas las mejoras buscarán mantener los pilares del proyecto: **motor propio en Rust + Vulkan 1.1 estricto + 64 bits (`arm64-v8a`) + Lua 5.5.1 + SVG 2 + `.txt`**, cero OpenGL ES, cero marcas registradas y dependencias de licencia permisiva.
