# Hoja de Ruta (ROADMAP) — La pala

Este documento describe la evolución planificada del juego. **Actualmente apenas estamos en la v1.0** para jugadores (como indica la pantalla **«Más del juego»**), y **el juego se seguirá mejorando de forma continua**, iterando sobre gráficos, sonido, jugabilidad, rendimiento en Android de 64 bits y fidelidad cómica al meme de **«agarrar la pala»**.

---

## v1.0 — Versión actual (Completado)
Todo lo implementado hasta el lanzamiento inicial jugable en Android (`arm64-v8a`, **Vulkan 1.1 estricto**, sin OpenGL ES):
- **Motor y arquitectura:** motor propio en **Rust 1.100.1** (edición 2024) modularizado en `game/`, `lua_ui/` y `vulkan/`, sin Google Play Services, licencias permisivas y cero marcas registradas.
- **Historia y mundo 3D:** despertar a las 3:33 AM, casa de **3 niveles** (planta baja, planta alta y **ático habitable**), patio cercado, silla gamer sentable, 2 armarios abribles, celular 3D azul con llamada entrante, **4 palas** avanzando por el jardín, apagón total, **Solicitud de Empleo** con colisiones reales, **ventanas batientes animadas (`window_sash.glb`)**, cinemática realista de carrera/tropiezo/caída (`look_at_rh_roll`), susto en primer plano, **ciudad nocturna extensa (`city.glb`)** con tiendas/estantes/casas vecinas y **3 finales** con reinicio. Diálogos sin spoilers.
- **Gráficos Vulkan 1.1 y audio:** **HDR lineal real** (`B10G11R11`/`RGBA16F`) antes del bloom separable con **ACES Filmic** en `post.frag`, **PBR Cook-Torrance GGX**, **Hardware PCF** (`sampler2DShadow`), **anisotropía ≤ 8×**, **Specialization Constants** (`PATATA`..`MAX`), **frustum culling por primitiva** en sombras y pase principal, **pre-rotación nativa TBDR**, **`VkPipelineCache` en disco**, **`GpuMemoryPool`**, **destrucción diferida de texturas**, **compresión ASTC KTX1 en CI** (con respaldo PNG), AO horneado (`COLOR_0`), split-toning *Terror 3:33*, dithering anti-banding y audios WAV reales (`cpal` + `hound`).
- **Interfaz comercial responsiva:** **7 pantallas separadas** en **Lua 5.5.1** (`title`, `hud`, `pause`, `settings`, `filters`, `controls`, `more`) con **anclajes + márgenes seguros + Flexbox** (`layout_solver.rs`), **7 paneles/sombras 9-slice SVG 2** con degradados (`resvg 0.51.0`, `UiPush` de 48 B), **atlas tipográfico anti-aliased multi-peso** (`1024×512`, 468 glifos en `title`/`button`/`normal`/`small`, caché LRU de 160 entradas), **animaciones declarativas** (`animations.lua` + `anim.rs`) y subtítulos con efecto máquina de escribir.
- **Empaquetado, depuración y CI/CD:** Gradle **`9.9.4`** / AGP **`9.5.0`**, exclusión automática de `assets/textures/` y `models/*.obj`/`.mtl` (conservando `assets/textures_gpu/*.ktx`), **firma compartida** entre `debug` y `release`, workflow automático `.github/workflows/android-release.yml` (sin capas ni logs Debug) y **Khronos Vulkan Validation Layers + visor `DebugLogActivity` solo en el APK Debug** (`android-build.yml`, feature `debug-validation`).

---

## v1.1 — Carnicería Chapala, mecánica de chamba, voces y pulido (En desarrollo)

### Implementado en esta versión
- **Nuevo edificio transitable — Carnicería Chapala:** fachada/zócalo rojo, toldo rojiblanco con faldón frontal, letrero luminoso, interior en azulejo cerámico, vitrina refrigerada, mesa lateral y estante trasero con **`job_app_chapala.glb`**.
- **Radio vintage AM/FM (`vintage_radio.glb`):** modelo 3D detallado sobre la mesa oeste reproduciendo `assets/audio/chapala_radio.wav` (convertido desde el audio aportado por el usuario con filtro AM, compresión y fundidos de bucle) con atenuación espacial real (`VoiceTag::Radio`).
- **Misión, cinemática e insulto:** `ChapalaEnterCutscene` camina hacia el estante del fondo, el protagonista insulta la solicitud y reaparece la solicitud original iniciando `ChapalaEscape`.
- **Solicitudes patrullando la ciudad y screamer de pie:** **5 solicitudes** patrullan las avenidas y persiguen al jugador (`14.5 m`). Al atraparte lanzan `ChapalaScreamer` (sin tirarte al piso, **+5%**, cooldown `2.6 s`).
- **Barra de «Ganas de chambear» (`0% → 100%`):** se activa solo al entrar a Carnicería Chapala, sube **+1% cada 3 s** mirando solicitudes con línea de visión despejada y termina la partida al llegar al **100%** (`WorkMeterFull` / `¡100% CHAMBEADOR!`, sin animación de muerte aún).
- **Motor CSS Flexbox/Grid real (`taffy 0.17`, MIT):** conectado a `engine/src/lua_ui/layout_solver.rs` manteniendo intacto el diseño visual actual de `assets/ui/layout.lua` (listo para `Display::Grid` en futuros rediseños).
- **Voces de diálogo en español en Opus (44 clips, 657.6 KB):** `assets/audio/voices/dlg_*.ogg` generados con **MsEdgeTTS** (`es-MX-JorgeNeural`, script guardado en `tools/generate_voices.cjs`) y decodificados en Rust puro con `ogg 0.9.2` (BSD-3-Clause) + `opus-decoder 0.1.1` (MIT/Apache-2.0), sin solapamientos (`VoiceTag::Dialogue`).
- **Empaquetado sólido `.tar.zst`:** `assets/game_pack.tar.zst` (`ruzstd 0.9` + `tar 0.4`) agrupa `.glb`, `.wav` y `.ogg` (incluyendo `chapala_radio.wav` y `audio/voices/*.ogg`) y excluye los archivos sueltos del APK.
- **Pantalla de carga asíncrona (`ScreenId::Loading`, pantalla `loading`):** abre al instante sobre Vulkan 1.1 quitando el splash screen de Android; descomprime `game_pack.tar.zst`, decodifica `.wav`/`.ogg` Opus y parsea los 15 `.glb` en un hilo secundario (`la-pala-loader`), sube **1 modelo por frame** a GPU y también se muestra al iniciar/reiniciar cada partida para precalentar escena y colisiones.
- **Lámina de preview y pruebas:** `renders/chapala_sheet.png` en `render_preview.py` y nuevas validaciones en `tools/test_assets.py`.

### Pendiente dentro de v1.1
- **Actualizar el texto visible de «Más del juego»** (`more_version`) a `v1.1` cuando se publique el lanzamiento.
- **Animación de derrota al 100% de ganas de chambear** (pendiente para después del primer release v1.1).
- **Icono oficial del APK y splash:** agregar `mipmap-*` y `ic_launcher` sin marcas registradas.
- **Feedback táctil y vibración:** pulso háptico opcional al tocar la puerta, abrir la caja, vibración real cuando suena el celular y en los screamers.
- **Animación de solapas de caja:** transición suave de solapas en `box_closed` → `box_open`.
- **Localización extra:** variantes regionales de `.txt` (rioplatense, neutro, etc.).
- **Completar `assets/audio/LICENSES.txt`** documentando `phone_ring.wav` y `power_out.wav`.
- **Detalles urbanos:** eliminar el solapamiento de líneas amarillas discontinuas en los cruces de `build_city.py`, añadir más interiores interactivos en las tiendas y eventos inquietantes en la ciudad.
- **Instancing / batching avanzado** para reducir aún más los draw calls en la ciudad extensa y sus interiores.
- **Guía de publicación en Uptodown** (metadatos, capturas y política de privacidad offline).

---

## v2.0 — Ideas a largo plazo
- **Nuevas habitaciones / patio:** jardín exterior con tierra para cavar (opcional después del paseo libre) o segundo final humorístico.
- **Soporte de gamepads Bluetooth** en Android.
- **Modo captura de pantalla / foto** para compartir reacciones del meme.

> Todas las mejoras buscarán mantener los pilares del proyecto: **motor propio en Rust + Vulkan 1.1 estricto + 64 bits (`arm64-v8a`) + Lua 5.5.1 + SVG 2 + `.txt`**, cero OpenGL ES, cero marcas registradas y dependencias de licencia permisiva.
