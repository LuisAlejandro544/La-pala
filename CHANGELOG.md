# Registro de cambios (`CHANGELOG.md`) — La pala

Todos los cambios relevantes del juego **La pala** se documentan en este archivo.
Las notas de cada lanzamiento en GitHub Release se toman automáticamente desde la sección correspondiente.

## [v1.1] — En desarrollo (Carnicería Chapala, voces y Ganas de chambear)

Actualización narrativa, sonora y técnica que amplía el capítulo de la ciudad nocturna en **Android 64 bits (`arm64-v8a`)** con **Vulkan 1.1** estricto.

### Historia y jugabilidad
- **Nuevo local transitable — Carnicería Chapala:** ubicado frente a tu casa cruzando la Calle Principal (`X: -6.0..8.5, Z: 24.5..38.5`), con fachada y zócalo rojo, toldo rojiblanco con faldón frontal, letrero luminoso (`CARNICERIA CHAPALA — OFERTAS DE MADRUGADA - ABIERTO`), interior de azulejo cerámico blanco con cenefa roja, vitrina refrigerada, mesa lateral de madera y estante de acero en el fondo.
- **Nueva misión y cinemática de entrada (`ChapalaEnterCutscene`):** al despertar en la ciudad (`DreamCityRoam`), el objetivo te guía hacia la **Carnicería Chapala**. Al entrar (o interactuar con su puerta), caminas hacia el estante del fondo, descubres la **solicitud de empleo de Carnicería Chapala** (`job_app_chapala.glb`), el protagonista suelta un insulto y reaparece la solicitud original para iniciar la persecución (`ChapalaEscape`).
- **Radio vintage AM/FM con audio espacial (`vintage_radio.glb`):** modelo 3D de madera con rejilla de tela, dial ámbar iluminado, perillas doradas, asa superior y antena telescópica sobre la mesa oeste. Reproduce `assets/audio/chapala_radio.wav` en bucle (`VoiceTag::Radio`) con atenuación real por distancia (audible fuerte dentro del local y silenciosa al alejarse).
- **Barra de «Ganas de chambear» (`0% → 100%`):** aparece en el HUD únicamente **después** de entrar a la carnicería (no durante el inicio en casa). Mirar cualquier solicitud visible con línea de visión despejada sube **+1% cada 3 segundos** (`1.0 / 3.0` por segundo); al llegar al **100%** pierdes la partida con el nuevo final **`¡100% CHAMBEADOR!`** (`WorkMeterFull`, sin animación de muerte por ahora).
- **Solicitudes patrullando la ciudad y screamer de pie (`ChapalaScreamer`):** tras la cinemática, **5 solicitudes de empleo** patrullan las avenidas y persiguen al jugador cuando se acerca (`14.5 m`). Si una te atrapa, aparece de golpe frente a tu cara **sin tirarte al suelo**, suma **+5%**, activa un flash estroboscópico y retrocede con un tiempo de gracia (`2.6 s`) para evitar bucles instantáneos.

### Gráficos, audio, interfaz y layout
- **Nuevos modelos y texturas PBR procedurales (`tools/`):** `job_app_chapala.glb`, `vintage_radio.glb`, 6 texturas nuevas (`chapala_sign`, `butcher_tile`, `butcher_counter`, `radio_wood`, `radio_front`, `job_app_chapala`) y mapas PBR asociados (total: **51 albedos, 32 normal maps y 32 mapas MR**).
- **Audio de radio real (`assets/audio/chapala_radio.wav`):** convertido desde `carniceria-chapala-avi.mp3` a **WAV PCM 22050 Hz mono 16 bits** (`7.03 s`) con filtro suave de radio AM, compresión, nivel balanceado y fundidos de entrada/salida para bucle limpio.
- **44 voces reales en español en formato Opus (`.ogg`, `assets/audio/voices/dlg_*.ogg`):** incluidas las 6 líneas de Carnicería Chapala, generadas con **MsEdgeTTS** usando la voz neuronal **`es-MX-JorgeNeural`** (distinta a `es-AR-TomasNeural` del video), con entonación por emoción (`rate`/`pitch`), normalización exacta de pico (`-1.5 dB`) y codificación **Ogg Opus mono 32 kbps VBR** (**657.6 KB** en total frente a 4.90 MB en WAV, ~87% menos peso). El generador reutilizable queda guardado en **`tools/generate_voices.cjs`** (`tools/voices_tts/README.md`).
- **Decodificación Ogg Opus en Rust puro:** el motor incorpora `ogg 0.9.2` (BSD-3-Clause) y `opus-decoder 0.1.1` (MIT/Apache-2.0, sin `unsafe` ni FFI) con recorte RFC 7845 (`pre_skip`/`granule`) a 24 kHz mono. `AudioEngine` (`VoiceTag::Dialogue`) reproduce exactamente el clip de cada subtítulo sin solapamientos y lo detiene al reiniciar o volver al inicio.
- **Motor CSS Flexbox / Grid real (`taffy 0.17`, licencia MIT):** integrado en `engine/src/lua_ui/layout_solver.rs` en reemplazo del cálculo manual de Flexbox, manteniendo sin cambios el diseño visual actual de las 7 pantallas (`assets/ui/layout.lua`) y dejando listo soporte para CSS Grid cuando se solicite rediseñar vistas.
- **UI Lua y textos actualizados:** 4 nuevas etapas en `story_flow.lua` (`CHAPALA_ENTER_CUTSCENE`, `CHAPALA_ESCAPE`, `CHAPALA_SCREAMER`, `WORK_METER_FULL`), barra `work_label`/`work_bg`/`work_fill` en `layout.lua` con cambio de color (ámbar → naranja → rojo parpadeante al `≥ 75%`), diálogos sin spoilers en `es_dialogues.txt`, lámina `renders/chapala_sheet.png` y pruebas ampliadas en `tools/test_assets.py`.

### Empaquetado y optimización
- **Paquete sólido `assets/game_pack.tar.zst` (`ruzstd 0.9` MIT + `tar 0.4` MIT/Apache-2.0):** empaqueta todos los modelos `.glb` (incluidos `job_app_chapala.glb` y `vintage_radio.glb`) y audios `.wav`/`.ogg` (incluidos `chapala_radio.wav` y las 44 voces Opus de `audio/voices/`) en un solo frame Zstandard nivel 19 descomprimido en memoria al iniciar y liberado antes de abrir el renderizador; Gradle excluye los `.glb`/`.wav`/`.ogg` sueltos y evita recomprimir `.zst`.
- **Pantalla de carga asíncrona (arranque y pre-partida, `ScreenId::Loading`):** corrige el bloqueo en el splash screen de Android. Al abrir la app, Vulkan 1.1 presenta inmediatamente la pantalla `loading` (saltando los pases 3D para correr a 60 FPS) mientras un hilo secundario (`la-pala-loader`) descomprime `game_pack.tar.zst`, decodifica los audios `.wav` y las 44 voces Opus `.ogg`, y parsea los 15 modelos `.glb`; luego el hilo principal sube **1 modelo por frame** a VRAM con barra de progreso real, porcentaje y consejos rotativos. También aparece brevemente al pulsar **`JUGAR`** o **`REINICIAR`** precalentando la escena 3D y las colisiones antes de entrar al HUD.

---

## [v1.0] — Lanzamiento inicial

Primera versión jugable de **La pala** para Android de **64 bits (`arm64-v8a`)** con motor propio en **Rust 1.100.1** y renderizador estricto **Vulkan 1.1** (sin OpenGL ES ni Google Play Services).

### Historia y jugabilidad
- **Experiencia de humor y terror a las 3:33 AM:** despiertas en tu cuarto gamer (PC panorámica RGB, monitor de oficina a 60 Hz, banquito plástico en el que puedes sentarte y armarios abribles) mientras golpean la puerta principal.
- **Casa de 3 niveles explorables:** planta baja (sala con TV estática, cocina con isla y patio cercado), planta alta (dormitorio y escalera optimizada) y **ático habitable** con puerta propia, interruptor, baúl y cajas.
- **Secuencia narrativa completa:** abrir puertas, recoger la caja misteriosa del porche, abrirla en la isla de la cocina (**¡una pala!**), atender la llamada entrante en tu celular 3D azul, recordar cerrar la puerta principal antes de que entren las **4 palas** del jardín, sobrevivir al apagón y escapar de la **Solicitud de Empleo** con colisiones reales por paredes y muebles.
- **Ventanas de escape animadas y cinemática:** apertura física de doble hoja (`window_sash.glb`), carrera con balanceo/inclinación de cámara (`look_at_rh_roll`), vistazo atrás, tropiezo con caída al asfalto y susto en primer plano.
- **Ciudad nocturna extensa:** al despertar afuera puedes recorrer **Tu casa**, **3 tiendas abiertas con estantes** (Almacén 24H, Ferretería Nocturna, Café de Madrugada), **7 negocios cerrados**, **3 casas vecinas accesibles** y un parque nocturno.
- **3 finales con reinicio rápido:** `¡¡CONTRATADO!!`, `¡¡AGARRASTE LA PALA!!` y `¡ESCAPASTE!`.
- **Controles táctiles completos:** joystick virtual izquierdo, cámara derecha, botón contextual `USAR`/`COLGAR`, botón exclusivo de linterna, botón `CORRER` con barra de energía y retícula reactiva con el nombre de cada objeto.

### Gráficos Vulkan 1.1 y audio
- **PBR real (Cook-Torrance GGX):** mapas de relieve (`normal`), rugosidad/metalicidad (`metallic-roughness`) y **oclusión ambiental (AO) horneada** por vértice en los modelos `.glb`.
- **Sombras reales en la linterna:** Shadow Map `1024×1024` con filtrado suave **PCF 3×3** (Vulkan 1.1 puro).
- **Post-procesado de nivel comercial:** bloom gaussiano separable en 2 pasadas, **ACES Filmic**, split-toning *Terror 3:33*, nitidez adaptativa y dithering anti-banding; más filtros extra opcionales (VHS, Bloom, Visión Nocturna, Contraste cine).
- **Audio multicapa WAV real (`cpal` + `hound`):** 8 efectos (`door_knock`, `scream`, `door_creak`, `light_switch`, `footstep`, `ambient_horror`, `phone_ring`, `power_out`), control de silencio y **barra de volumen (`0%..100%`)** en ajustes, además de compatibilidad con los botones físicos de volumen de Android (`STREAM_MUSIC`).

### Interfaz responsiva y experiencia de usuario
- **7 pantallas separadas y declarativas (Lua 5.5.1):** `Inicio`, `Juego (HUD)`, `Pausa`, `Ajustes`, `Filtros`, `Controles` y `Más del juego`.
- **Layout responsivo (anclajes + márgenes seguros + Flexbox):** se adapta a pantallas `16:9`, `19.5:9`, `20:9` y `21:9`, compartiendo el mismo solucionador entre dibujo y toque.
- **Estilo visual comercial SVG 2 (`resvg 0.51.0`):** 7 paneles/sombras **9-slice** con degradados y sombras suaves sin deformar esquinas.
- **Tipografía anti-aliased multi-peso:** atlas `1024×512` con 4 pesos reales (`título`, `botón`, `normal`, `pequeño`, 468 glifos con soporte de español y caché LRU de 160 entradas).
- **Animaciones declarativas en Lua:** transiciones de entrada, curvas de easing, movimientos suaves continuos y compresión táctil al pulsar.
- **Diálogos con efecto máquina de escribir** (doble buffer persistente en GPU) y sin adelantar sorpresas de la historia.

### Empaquetado y distribución
- **APK más ligero:** se excluyen del APK las carpetas/archivos exclusivos de desarrollo (`assets/textures/` y `assets/models/*.obj` / `*.mtl`), que ya van incrustados dentro de los `.glb`.
- **Firma compartida `debug`/`release`:** ambos APKs usan la misma llave configurada vía *GitHub Secrets*.
- **Licencia de derechos reservados** (`LICENSE`) y cero marcas registradas o dependencias copyleft.
- **Publicación automática:** GitHub Actions genera el APK `Release` firmado y adjunta estas notas al publicar una etiqueta a partir de `v1.0`.
