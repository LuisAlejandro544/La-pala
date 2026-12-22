# Hoja de Ruta (ROADMAP) — La pala

Este documento describe la evolución planificada del juego. **Actualmente apenas estamos en la v1.0** para jugadores (como indica la pantalla **«Más del juego»**), y **el juego se seguirá mejorando de forma continua**, iterando sobre gráficos, sonido, jugabilidad, rendimiento en Android de 64 bits y fidelidad cómica al meme de **«agarrar la pala»**.

---

## v1.0 — Base jugable funcional (Completado)
- Motor propio en **Rust 1.100.1** con **Vulkan 1.1 estricto** (`arm64-v8a`, sin OpenGL ES).
- Renderizado 3D real de `house.glb`, puertas batientes (`door_bedroom`, `door_front`), caja cerrada (`box_closed`), caja abierta (`box_open`) y pala (`spade`) con texturas PNG embebidas.
- Flujo narrativo completo: despertar con golpes → abrir dormitorio → abrir puerta principal → recoger caja (dejando la puerta abierta) → llevar a la isla de cocina → abrir y ver la pala → susto y retroceso automático → paseo libre.
- 5 pantallas independientes definidas en **Lua 5.5.1** (`layout.lua`, `theme.lua`, `story_flow.lua`), iconos **SVG 2** (`resvg 0.51.0`) y textos en `.txt`.
- Audio procedural básico en `cpal` (golpes en puerta y acorde dramático de susto).
- Orientación horizontal corregida (`pre_transform = IDENTITY` + `layoutInDisplayCutoutMode = shortEdges`).
- Pipeline automático de compilación APK en GitHub Actions con **Gradle `9.9.4` / AGP `9.5.0`**.

---

## v1.1 — Casa de 2 pisos, audio WAV, controles y optimización (Completado)
- **Casa de 2 pisos + patio trasero:** dormitorio gamer con reloj `3:33 AM`, monitor en directo con el meme de la pala en el chat, escalera, sala con TV estática, cocina con isla y patio cercado.
- **6 pantallas y filtros Vulkan 1.1:** calidad gráfica (`PATATA`..`MAX`), filtro fijo *Terror 3:33* y extras opcionales (VHS, Bloom, Visión Nocturna, Contraste cine).
- **Botón exclusivo de linterna:** separado de `USAR` (`btn_flashlight.svg` / `btn_flashlight_off.svg`).
- **Audio multicapa WAV:** `door_knock`, `scream`, `door_creak`, `light_switch`, `footstep`, `ambient_horror`, `phone_ring` y `power_out`.
- **Optimización de rendimiento:** `poll_events` sin espera de 8 ms, UBO persistente, corte de luces lejanas en `mesh.frag`, gating de bloom/grano y preferencia `FIFO`.

---

## v1.2 — La llamada de la pala, apagón y persecución (Completado)
- **Zoom dramático al abrir la caja** (~2,4 s enfocado en la pala antes del retroceso).
- **Celular 3D azul cobalto (`phone.glb`):** sin marcas registradas, con cámara dual vertical, huella circular y notch en gota; suena bajo la almohada mostrando la llamada entrante estática de «La Pala».
- **Sin linterna tras el susto:** el celular se queda apagado hasta colgar la llamada, obligando a caminar en la oscuridad.
- **Horda de palas y portazo:** al recordar cerrar la puerta principal aparecen 4 palas acercándose en el jardín y se ejecuta la animación de portazo.
- **Apagón total y persecución:** se va la luz y una hoja PNG de **Solicitud de Empleo (`job_app.glb`)** se mete por la ventana para perseguirte.
- **Correr, barra de energía y finales:** botón mantener para correr (`btn_run`), barra de `stamina` y 2 finales (atrapado / escapado por ventana) con reinicio.

---

## v1.3 — Corrección Vulkan, escaleras, diálogos e interactividad (Completado)
- **Fix de renderizado Vulkan 1.1 (`FrontFace::COUNTER_CLOCKWISE`):** corrige las caras invertidas/transparentes en cajas, muebles y escaleras manteniendo el *back-face culling* óptimo.
- **Escaleras optimizadas y grieta sellada:** peldaños compactos sin solapamiento ni z-fighting, losa cerámica elevada sobre la madera, paredes superiores extendidas hasta `WALL_H_GF` y hueco real de la ventana este del descanso.
- **Retícula interactiva y nombre del objeto:** el punto central se colorea (ámbar/rojo urgente) al apuntar a algo interactuable y muestra su etiqueta debajo (`prompt_bg` / `prompt_text`).
- **Diálogos letra por letra:** efecto máquina de escribir con doble slot persistente en GPU (sin fugas de descriptores ni límite de caché).
- **Persecución con colisiones reales y derrota por palas:** la Solicitud de Empleo respeta paredes y rodea obstáculos (`advance_chaser`), y no cerrar la puerta principal a tiempo permite que las palas entren (`¡¡AGARRASTE LA PALA!!`).
- **Chiste de la linterna de Temu:** incluido al sonar el celular y al intentar encender la linterna dañada.
- **Silla gamer sentable y armarios abribles:** puedes sentarte/levantarte en la silla de tu PC y abrir/cerrar los 2 armarios huecos (`door_wardrobe.glb`).
- **Controles completos:** añadida la fila `row_run` (`CORRER`) en la pantalla de controles.

---

## v1.4 — Modularización, volumen real, ático, cinemática y ciudad de pesadilla (Completado)
- **Desarrollo modular en Rust:** `game/` dividido en `mod.rs`, `state.rs`, `physics.rs`, `audio.rs`, `tick.rs`, `interact.rs` e `input.rs`; `vulkan/` dividido en `mod.rs`, `device.rs`, `font.rs`, `types.rs`, `gpu_resources.rs`, `pipelines.rs`, `scene_pass.rs`, `ui_text.rs` y `renderer.rs`.
- **Barra de volumen (`sld_vol`, `0%..100%`):** control real conectado al mezclador `cpal` (`AudioEngine::set_volume`) junto al botón silenciar (`btn_audio`) en `settings`.
- **Ático habitable (3.er nivel, `Y = 6.00..9.35 m`):** escalera `attic_stairs`, puerta `attic_hatch`, interruptor `"attic"`, bombilla (luz 12), ventana oeste del hastial, cajas, baúl y pala polvorienta.
- **Cinemática de escape y jumpscare:** al salir por la ventana (`WindowTripCinematic`, `4.8 s`), el jugador corre, se tropieza accidentalmente y la Solicitud de Empleo lo alcanza con un jumpscare aterrador (`NightmareJumpscare`, `1.65 s` con flash estroboscópico, primer plano y grito).
- **Ciudad extensa de pesadilla (`city.glb`, `124 × 120 m`):** tras el susto despiertas en el exterior —en secreto, todo es un sueño— con **Tu casa**, **3 tiendas abiertas con estantes** (Almacén 24H, Ferretería Nocturna, Café de Madrugada), **7 negocios cerrados** con persianas metálicas, **3 casas vecinas accesibles** y parque nocturno.
- **Identidad «La pala», licencia y pantalla «Más del juego»:** juego renombrado a **«La pala»** (`logo_pala.svg`, `renderer.rs`, `AndroidManifest.xml`, documentación `.md`), archivo [`LICENSE`](LICENSE) con derechos reservados y 7.ª pantalla `more` informando que apenas estamos en la **v1.0**.
- **Ventanas batientes animadas y cinemática realista:** `window_sash.glb` anima las dos hojas al escapar, y `look_at_rh_roll` aporta zancada figura-8 con inclinación al correr, vistazo atrás, tropiezo, caída libre con gravedad y rebote al impactar el asfalto (`6.45 s`).

---

## v1.5 — Gráficos comerciales, sombras reales, PBR, post-procesado y tipografía (Completado)
- **Diálogos sin spoilers del sueño:** se ajustaron `dlg_dream_city`, `dlg_shelf_market` y `dlg_shelf_cafe` en `es_dialogues.txt`.
- **Sombras reales en la linterna (Shadow Map `1024×1024` + PCF 3×3):** pase depth-only (`shadow.vert`) compatible 100% con Vulkan 1.1.
- **AO horneado desde Python (`tools/bake_ao.py`):** oclusión ambiental por vértice (`COLOR_0`) integrada en `box_open`, `house` y `city`.
- **PBR real (Cook-Torrance GGX) + mapas de relieve y rugosidad (`tools/pbr_maps.py`):** 29 normal maps (`*_n.png`) y 29 mapas glTF 2.0 `*_mr.png` (`G=roughness`, `B=metallic`, charcos húmedos en asfalto y cinta brillante en cartón).
- **Post-procesado de nivel comercial:** bloom gaussiano separable en 2 pasadas (`1/4` res), ACES Filmic, split-toning *Terror 3:33*, unsharp mask adaptativo y dithering anti-banding para pantallas AMOLED de 8 bits.
- **Tipografía anti-aliased:** atlas `font_atlas.png` + `font_atlas.txt` (DejaVu Sans Bold, licencia permisiva Bitstream Vera / DejaVu, 117 glifos ASCII + español) con respaldo automático al bitmap `5×7`.
- **Caché de texto LRU y volumen de sistema Android:** evicción LRU de 160 entradas en `renderer.rs` (sin textos desaparecidos en Ajustes/Game Over) y botones físicos de volumen funcionales (`STREAM_MUSIC`).

---

## v1.6 — Interfaz comercial responsiva, 9-slice SVG 2, tipografía multi-peso y animaciones Lua (Completado)
- **Layout responsivo con anclajes y Flexbox (`layout_solver.rs`):** las 7 pantallas de `assets/ui/layout.lua` combinan `anchor`/`offset_x`/`offset_y`, márgenes seguros (`Theme.safe_area`) y contenedores Flexbox anidados (`row`/`column`, `justify`, `align_items`, `gap`, `padding`, `flex_grow`, `keep_aspect`). Renderizado y hit-testing táctil comparten exactamente el mismo solucionador.
- **Estilo visual comercial en SVG 2 (`resvg 0.51.0`):** 7 paneles/sombras **9-slice** (`panel_{kraft,dark,steel,danger,success}_9s.svg`, `badge_amber_9s.svg`, `ui_shadow_9s.svg`) y botones principales con degradados (`btn_{play,settings,controls,back}.svg`), renderizados con malla 3×3 en `ui_vb`/`ui_ib` sin cambiar shaders (`UiPush` se mantiene en **32 B**).
- **Tipografía con jerarquía multi-peso (`1024×512`, 468 glifos):** atlas anti-aliased con **4 pesos reales** (`title` Bold 52 pt, `button` Bold 40 pt, `normal` Book 36 pt, `small` Book 26 pt) generados desde fuentes permisivas DejaVu, alineación real `left`/`center` y `FontRole` integrado en la caché LRU de texto.
- **Animaciones declarativas (`assets/ui/animations.lua` + `anim.rs`):** 11 presets con entradas, curvas de easing (`out_quad`, `out_cubic`, `out_back`, `in_out_sine`, `spring_soft`), ciclos `idle` (`pulse`, `breathe`, `float`, `glow`, `flicker_horror`) y compresión táctil al presionar (`pressed_element_id`).

---

## v1.7 — Pulido táctil, optimización Vulkan 1.1 y preparación para tiendas de terceros (Próximo)
- **Icono oficial del APK y splash:** agregar `mipmap-*` y `ic_launcher` sin marcas registradas.
- **Feedback táctil y vibración:** pulso háptico opcional al tocar la puerta, abrir la caja, vibración real cuando suena el celular y en el susto final.
- **Animación de solapas de caja:** transición suave de solapas en `box_closed` → `box_open`.
- **Botones de diagnóstico y localización extra:** variantes regionales de `.txt` (rioplatense, neutro, etc.).
- **Completar `assets/audio/LICENSES.txt`** documentando `phone_ring.wav` y `power_out.wav`.
- **Detalles urbanos:** eliminar el solapamiento de líneas amarillas discontinuas en los cruces de `build_city.py`, añadir más interiores interactivos en las tiendas y eventos inquietantes en la ciudad.
- **Pre-rotación nativa opcional en shaders:** evitar rotación en el compositor en GPUs donde `pre_transform = current_transform` ahorre batería y ancho de banda.
- **Evaluación opcional de `taffy` (MIT):** si en el futuro se requieren layouts complejos con CSS Grid o wrapping automático, sustituir `layout_solver.rs` manteniendo `layout.lua` intacto.
- **Frustum culling y batching** para reducir draw calls en la ciudad extensa y sus interiores.
- **Firma release del APK (`assembleRelease`)** y guía de publicación en Uptodown (metadatos, capturas y política de privacidad offline).

---

## v2.0 — Ideas a largo plazo
- **Nuevas habitaciones / patio:** jardín exterior con tierra para cavar (opcional después del paseo libre) o segundo final humorístico.
- **Soporte de gamepads Bluetooth** en Android.
- **Modo captura de pantalla / foto** para compartir reacciones del meme.

> Todas las mejoras buscarán mantener los pilares del proyecto: **motor propio en Rust + Vulkan 1.1 estricto + 64 bits (`arm64-v8a`) + Lua 5.5.1 + SVG 2 + `.txt`**, cero OpenGL ES, cero marcas registradas y dependencias de licencia permisiva.
