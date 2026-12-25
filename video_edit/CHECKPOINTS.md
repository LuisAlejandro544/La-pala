# Checkpoints de Edición de Video — *La pala*

Registro persistente de progreso para poder retomar la edición por partes sin perder cortes, assets ni contexto.

---

## Video crudo original
- **Ruta:** `video_edit/video_crudo/2026_12_24_14_35_04_1.mp4`
- **Duración:** `176.59 s` (`00:02:56.59`)
- **Resolución:** `860 × 388` (horizontal ~2.22:1), H.264, ~64.68 fps
- **Audio:** AAC estéreo 48 kHz (255 kbps), pico `-2.3 dB`, media `-25.5 dB`

### Mapa de escenas detectadas en el video crudo
| Tramo | Qué ocurre | Acción prevista |
| --- | --- | --- |
| `00:00:00 – 00:00:11` | Menú inicio + ajustes + filtros (con barra Android al borde) | **Cortar** (o usar 1 s rápido solo si aporta) |
| `00:00:12 – 00:00:29` | Despertar 3:33 AM, setup gamer RGB, monitor 60 Hz y banquito plástico | **Usar en Checkpoint 2** |
| `00:00:30 – 00:00:52` | Baja las escaleras encendiendo luces | **Usar (acortar tramos lentos) en Checkpoint 2** |
| `00:00:53 – 00:01:01` | Puerta principal abierta, caja en el porche, llevarla a la cocina | **Usar en Checkpoint 2** |
| `00:01:02 – 00:01:17` | Desvío al patio trasero antes de abrir la caja | **Cortar** (ritmo muerto) |
| `00:01:18 – 00:01:23` | **Revelación: ¡ES UNA PALA!** | **Clímax Checkpoint 2** (zoom + hit de audio) |
| `00:01:24 – 00:01:35` | Sube al cuarto, suena el celular azul, llamada de «La Pala» | **Usar en Checkpoint 3** |
| `00:01:36 – 00:01:46` | Baja y ve **4 palas afuera** por la puerta abierta | **Usar en Checkpoint 3** |
| `00:01:47 – 00:01:55` | Apagón, luz roja, **Solicitud de Empleo** y escape por la ventana | **Usar en Checkpoint 3** |
| `00:01:56 – 00:02:05` | Carrera nocturna, tropiezo y **jumpscare «FIRMA AQUÍ»** | **Clímax Checkpoint 3 / 4** |
| `00:02:06 – 00:02:20` | Despertar en la ciudad oscura *(revisar glitch visual en `00:02:09`)* | **Usar con recorte limpio en Checkpoint 4** |
| `00:02:21 – 00:02:51` | Regreso a casa y **ático habitable** con pala escondida | **Usar en Checkpoint 4** |
| `00:02:52 – 00:02:56` | Barra de notificaciones personal de Android | **Cortar obligatorio** |

---

## Checkpoints completados

### Checkpoint 01 — Introducción (`COMPLETADO`)
- **Archivo:** `video_edit/checkpoints/checkpoint_01_intro.mp4`
- **Metadata:** `video_edit/checkpoints/checkpoint_01_intro.json`
- **Hoja de verificación:** `video_edit/checkpoints/cp01_verify_sheet.jpg`
- **Formato:** `1280 × 720`, `30 fps`, H.264 + AAC 48 kHz estéreo, **`37.70 s`**, ~8.2 MB
- **Contenido:**
  1. `00:00.0 – 00:06.5` — Gancho `3:33 AM · TOCAN A TU PUERTA...` + `door_knock.wav` + voz rioplatense.
  2. `00:06.0 – 00:13.5` — Logo oficial `la_pala_store_logo_1024.png` + `LA PALA` + 3 badges SVG.
  3. `00:13.0 – 00:23.4` — Historia en 3 tarjetas con capturas reales del crudo (cuarto gamer, caja con pala, apagón + Solicitud de Empleo) + `phone_ring.wav`.
  4. `00:22.9 – 00:31.8` — Estado del proyecto: **`v1.0 ya jugable`**, Android 64 bits/Vulkan 1.1, Rust+Lua+SVG, **`100% desde un teléfono`**, próxima fase `v1.1` + captura de las 4 palas.
  5. `00:31.3 – 00:37.7` — Cortinilla `QUE EMPIECE LA PARTIDA` + `power_out.wav` + fade-out limpio listo para pegar Checkpoint 2.
- **Scripts reproducibles:**
  - `video_edit/scripts/generate_voice.cjs` (voz neuronal `es-AR-TomasNeural`)
  - `video_edit/scripts/build_slides.py` (5 tarjetas 1280×720 vía `playwright-cli`)
  - `video_edit/scripts/render_checkpoint_01.py` (Ken Burns + `xfade` + mezcla de audio)

### Checkpoint 02 — Video Completo (`COMPLETADO`)
- **Archivo:** `video_edit/checkpoints/checkpoint_02_completo.mp4`
- **Metadata:** `video_edit/checkpoints/checkpoint_02_completo.json`
- **Hoja de verificación:** `video_edit/checkpoints/cp02_verify_sheet.jpg`
- **Formato:** `1280 × 720`, `30 fps`, H.264 + AAC 48 kHz estéreo, **`191.50 s` (`3:11.5`)**, **`54.8 MB`**
- **Audio normalizado:** media `-18.2 dB`, pico `-1.0 dB`
- **Incluye Checkpoint 01 completo al inicio** + todo el gameplay limpio en 4 actos + Outro con voz:
  1. `00:00.0 – 00:37.7` — **Checkpoint 01 (Introducción)** intacto.
  2. `00:37.7 – 01:26.6` — **Acto I** (`12.6 → 61.5 s` del crudo): 3:33 AM, setup gamer RGB, bajar escaleras y caja en cocina.
  3. `01:26.6 – 01:56.3` — **Acto II** (`78.8 → 108.5 s` del crudo): **`¡ES UNA PALA!`** (con micro-zoom dramático), llamada de «La Pala» y las 4 palas afuera.
  4. `01:56.3 – 02:12.8` — **Acto III** (`108.5 → 125.0 s` del crudo): Apagón, fuga por ventana, tropiezo y jumpscare `¡¡¡FIRMA AQUÍ!!!`.
  5. `02:12.8 – 02:58.6` — **Acto IV** (`125.0 → 170.8 s` del crudo): Ciudad nocturna y descubrimiento del ático secreto.
  6. `02:58.6 – 03:11.5` — **Outro** (`slide_06_outro.png` + voz rioplatense `v06_outro.mp3` + ambiente + `door_knock.wav` final).
- **Cortes aplicados sobre el crudo:**
  - `00:00.0 – 00:12.6` (menús / ajustes / filtros, reemplazado por la Intro).
  - `01:01.5 – 01:18.8` (desvío vacío al patio trasero antes de abrir la caja).
  - `02:50.8 – 02:56.6` (barra Android y notificaciones personales).
- **Estética aplicada:** fondo cinematográfico difuminado 16:9, líneas ámbar, etiquetas de acto en franja superior (sin tapar HUD ni subtítulos) y placa `LA PALA v1.0` cubriendo `LOG W:1` de debug.
- **Scripts reproducibles:**
  - `video_edit/scripts/build_outro_slide.py`
  - `video_edit/scripts/render_checkpoint_02.py`

---

## Próximos pasos opcionales
- **Versión vertical 9:16 (`1080×1920`)** de 20–30 s para TikTok / YouTube Shorts / Reels (ej. gancho `¡ES UNA PALA!` + llamada + jumpscare).
- **Ajustes finos** si quieres cambiar alguna voz, recortar pasillos más rápido o añadir música/memes puntuales.
