# La pala

Juego móvil 3D basado en el meme viral argentino/latinoamericano de **«agarrar la pala»**, desarrollado con un motor propio a medida en **Rust 1.100.1** (edición 2024), renderizador estricto **Vulkan 1.1** (sin OpenGL ES), arquitectura exclusiva de **64 bits (`arm64-v8a`)**, interfaz responsiva en **Lua 5.5.1 (anclajes + Flexbox + animaciones declarativas)**, paneles **9-slice SVG 2** con degradados y sombras suaves, tipografía anti-aliased **multi-peso** y textos editables en `.txt`.

> **Estado del proyecto:** trabajamos actualmente en la **v1.1 (en desarrollo)** sobre la base **v1.0** jugable en Android horizontal (ver [`CHANGELOG.md`](CHANGELOG.md) y [`ROADMAP.md`](ROADMAP.md)). Se siguen añadiendo nuevos eventos, locales, audio y mejoras continuas.

## Requisitos técnicos
- **Sistema operativo:** Android 10 o superior (**API 29+**, `compileSdk = 35`, `targetSdk = 35`).
- **Arquitectura:** exclusivamente **64 bits (`arm64-v8a`)**. No se incluyen binarios de 32 bits.
- **Gráficos:** GPU con soporte obligatorio de **Vulkan 1.1** (`0x00401000`, hardware level 1). **No existe respaldo OpenGL / OpenGL ES.**
- **Distribución:** APK directo pensado para **Uptodown y tiendas de terceros** (sin Google Play Services).
- **Licencias:** todas las dependencias del motor usan exclusivamente licencias permisivas (**MIT / Apache-2.0**).
- **Marcas:** cero nombres, logos o etiquetas comerciales protegidas por derechos de autor.

## Historia implementada
1. Despiertas a las **3:33 AM** en el dormitorio gamer (con PC panorámica RGB, **monitor grueso de oficina a 60 Hz**, **banquito de plástico «verdadera silla gamer» en el que puedes sentarte** y armarios abribles) escuchando golpes en la puerta principal (*toc, toc, toc* con atenuación 3D).
2. Abres la puerta del dormitorio, bajas las escaleras (optimizadas sin solapamientos ni parpadeo de textura) y abres la puerta principal: no hay nadie, solo una caja cerrada en el felpudo.
3. Recoges la caja (**olvidando cerrar la puerta principal**) y la llevas hasta la isla de la cocina.
4. Abres la caja: **¡es una pala!** Zoom dramático de cámara (~2,4 s), grito, flash y retroceso automático del susto.
5. **Tu celular 3D azul suena bajo la almohada del dormitorio** y se te **daña la linterna** (*«¡no debí comprarla en Temu!»*).
6. Al encontrarlo ves la **llamada entrante estática de «La Pala»**; la cuelgas y recuerdas que dejaste la puerta principal abierta.
7. Al volver a cerrarla ves **4 palas acercándose por el jardín**: si **no cierras la puerta a tiempo** (o te quedas parado enfrente), **las palas entran a la casa y pierdes** (*¡¡AGARRASTE LA PALA!!*). Si alcanzas a cerrarla, se dispara la animación de portazo... **¡y se va la luz en toda la casa!**
8. Una **hoja PNG de Solicitud de Empleo** se mete por la ventana de la sala y te persigue **respetando paredes y rodeando muebles**. Usa el botón **`CORRER`** (con barra de energía) para abrir una ventana y escapar antes de que te atrape.
9. **Al abrir una ventana de escape** se ejecuta una **animación física de apertura de doble hoja (`window_sash.glb`)** y salto al exterior, seguida de una **cinemática realista (`6,45 s`)** donde corres con balanceo/inclinación de cámara y vistazo hacia atrás, **te tropiezas y caes con gravedad, impacto y rebote al asfalto**, y la **Solicitud de Empleo** te alcanza con un **jumpscare aterrador** (flash estroboscópico, primer plano y grito). Al despertar descubres que estás atrapado en una **ciudad extensa y oscura** con **Tu casa**, **negocios cerrados** con persianas metálicas, **tiendas abiertas con estantes** (Almacén 24H, Ferretería Nocturna, Café de Madrugada), **casas vecinas en las que puedes entrar** y un parque nocturno (los diálogos del jugador mantienen el misterio sin revelar la verdad).
10. Dentro de tu casa ahora también hay un **ático habitable** (3.er nivel, `Y = 6.00..9.35 m`) con puerta, escalera, interruptor propio, cajas, baúl y una pala polvorienta escondida.
11. **En la v1.1 (en desarrollo):** al despertar en la ciudad recibes la misión de entrar a la **Carnicería Chapala** (cruzando frente a tu casa), donde suena una **radio vintage AM/FM** en bucle espacial (`chapala_radio.wav`). Al entrar se reproduce una cinemática hacia el estante del fondo con la **solicitud de empleo de Carnicería Chapala**, el jugador suelta un insulto, reaparece la solicitud original y se activan **5 solicitudes patrullando la ciudad** junto con la barra **«Ganas de chambear» (0% → 100%)**: mirar una solicitud sube **+1% cada 3 s**, que te atrape lanza un **screamer de pie (+5%, sin tirarte al piso)** y llegar al **100%** termina la partida (**`¡100% CHAMBEADOR!`**).

## Tecnologías y versiones objetivo
| Componente | Versión | Rol |
| --- | --- | --- |
| Rust | `1.100.1` (edición 2024) | Motor propio, Vulkan 1.1, física de 2 pisos/escalera, audio, persecución y multitáctil |
| `ash` | `0.38.0` | Bindings Vulkan 1.1 de bajo nivel |
| `glam` | `0.33` | Álgebra lineal 3D |
| Lua (`mlua`) | `5.5.1` (`mlua 0.12.3`, `vendored`) | Tema (`theme.lua`), pantallas con anclajes/Flexbox (`layout.lua`), animaciones declarativas (`animations.lua`) y máquina narrativa (`story_flow.lua`) |
| `taffy` | `0.17` (MIT) | Motor CSS Flexbox y Grid real en Rust puro dentro de `layout_solver.rs` (preservando el diseño actual hasta futuros cambios) |
| SVG 2 (`resvg`) | `0.51.0` | Iconos, botones con degradados, **7 paneles/sombras 9-slice** (`*_9s.svg`) rasterizados a RGBA sin deformar esquinas |
| `.txt` | UTF-8 (`clave=valor`) | Textos en español editables desde el teléfono |
| `cpal` + `hound` + `ogg` + `opus-decoder` | `0.18.2` + `3.5` + `0.9.2` + `0.1.1` | Audio multicapa WAV PCM (9 SFX incl. `chapala_radio.wav` + 24 pasos CC0) + **44 voces Opus `.ogg`** en Rust puro (BSD/MIT/Apache-2.0, `657.6 KB`, `es-MX-JorgeNeural`) |
| `ruzstd` + `tar` | `0.9` + `0.4` (MIT / Apache-2.0) | Descompresión en memoria de `assets/game_pack.tar.zst` (modelos `.glb` y audios `.wav`/`.ogg`) |
| `gltf` + `image` | `1.4` + `0.25` | Modelos 3D `.glb` (AO en `COLOR_0`, normal y MR), texturas PNG y atlas tipográfico anti-aliased multi-peso |
| Tipografía | DejaVu Sans Bold / Book | Atlas anti-aliased **`1024×512`** con **4 pesos** (`title`, `button`, `normal`, `small`, 468 glifos; licencia permisiva Bitstream Vera / DejaVu, respaldo `5×7`) |
| Gráficos 3D | Vulkan 1.1 estricto | **HDR lineal real** (`B10G11R11`/`RGBA16F`) antes del bloom, **PBR Cook-Torrance GGX**, **Hardware PCF** (`sampler2DShadow`), **anisotropía ≤ 8×** (solo 3D), **Specialization Constants** (`PATATA`..`MAX`), **frustum culling** en ambos pases, **pre-rotación nativa**, **`VkPipelineCache` en disco**, **`GpuMemoryPool` (slabs 16 MB)**, **ACES Filmic** post-bloom y **ASTC KTX1** con respaldo PNG |
| Depuración (solo Debug) | Khronos Validation | `VK_LAYER_KHRONOS_validation` (`arm64-v8a`, Apache-2.0) + `VK_EXT_debug_utils` + botón flotante `LOG` y pantalla `DebugLogActivity` (filtros, copia, compartir `.txt`, interruptor `Khronos`) |
| Gradle / `gradlew` | `9.9.4` | Empaquetado Android |
| Android Gradle Plugin | `9.5.0` | Kotlin integrado nativamente (`jvmToolchain(17)`) |
| Android NDK | `28.0.13004108` | Compilación `aarch64-linux-android` y `glslc --target-env=vulkan1.1` |
| Python | `3.11+` (stdlib) | Generación procedural 3D (casa de 3 niveles + ciudad + Carnicería Chapala + radio vintage), 51 albedos + 32 mapas normales + 32 mapas MR + AO horneado + atlas de fuente + compresión KTX1 (`compress_textures.py`) + empaquetado `.tar.zst` (`pack_assets.py`) + previews y tests |

## Instalación y pruebas rápidas (modelos y assets)
```bash
python3 tools/build_assets.py
python3 tools/render_preview.py
python3 -m unittest tools/test_assets.py -v
```

## Compilar el APK desde el teléfono (GitHub Actions)
- **APK Debug (en cada `push` a `main` o ejecución manual):** workflow **Compilar APK Android 64 bits (Vulkan 1.1)** (`android-build.yml`). Incluye compresión de texturas **ASTC KTX1** (`astcenc 5.2.0`), la capa **Khronos Vulkan Validation Layers** (`arm64-v8a`, feature `debug-validation`), la pantalla de registros **`DebugLogActivity`** (botón flotante `LOG`) y la misma firma del *Release* si están configurados los secrets en GitHub.
- **APK Release firmado (solo al publicar un GitHub Release con etiqueta `>= v1.0`, ej. `v1.0`, `v1.1`, `v2.0` o `release-v1.0`):** workflow **Publicar APK Release Android 64 bits (Vulkan 1.1)** (`android-release.yml`). Incluye **ASTC KTX1**, **excluye por completo** las capas de validación y la pantalla de logs Debug, toma las notas desde [`CHANGELOG.md`](CHANGELOG.md), verifica la firma con `apksigner` y adjunta el APK al Release.
- **APK más ligero:** tanto en `debug` como en `release`, Gradle excluye `assets/textures/` y `assets/models/*.obj`/`.mtl` porque las texturas ya van comprimidas en `assets/textures_gpu/*.ktx` (y con respaldo PNG incrustado en los `.glb`).

### Secrets de GitHub para firmar el APK (`Settings → Secrets and variables → Actions`)
- `ANDROID_KEYSTORE_BASE64` — archivo `.jks`/`.keystore` convertido a Base64 en una sola línea.
- `ANDROID_KEYSTORE_PASSWORD` — contraseña del keystore.
- `ANDROID_KEY_ALIAS` — alias de la llave.
- `ANDROID_KEY_PASSWORD` — contraseña de la llave.

## Pantallas del juego
La interfaz está separada en **8 pantallas declarativas y responsivas** definidas en `assets/ui/layout.lua` (anclajes + márgenes seguros + contenedores Flexbox + presets de `animations.lua` + paneles 9-slice SVG 2):
- **Carga (`loading`):** pantalla inicial asíncrona (quita al instante el splash screen de Android mientras un hilo secundario descomprime `game_pack.tar.zst`, decodifica audios `.wav`/`.ogg` Opus y parsea los `.glb`, subiendo 1 modelo por frame a GPU) y transición breve antes de iniciar o reiniciar partida, con barra de progreso real, porcentaje, estado y consejos rotativos.
- **Inicio (`title`):** logo **«LA PALA»** de cartón y acero, subtítulo, `JUGAR`, `AJUSTES`, `CONTROLES` y `MÁS DEL JUEGO` sobre el cuarto gamer a las 3:33 AM.
- **Juego (`hud`):** objetivo con icono dinámico, barra de energía (`stamina`), barra **«Ganas de chambear»** (`0–100%`, activa tras entrar a Carnicería Chapala), botón exclusivo de linterna (`btn_flash`, bloqueado tras el susto de la pala), botón mantener para correr (`btn_run`), pausa, **retícula reactiva** (se colorea en ámbar/rojo al apuntar a un objeto interactuable y muestra su nombre debajo), joystick virtual izquierdo, cámara derecha, botón contextual `USAR` / `COLGAR`, **subtítulos con efecto máquina de escribir** (letra por letra) y panel con **4 finales** (`¡¡CONTRATADO!!` / `¡¡AGARRASTE LA PALA!!` / `¡100% CHAMBEADOR!` / `¡ESCAPASTE!`) con reinicio.
- **Pausa (`pause`):** continuar, ajustes, reiniciar o volver al inicio.
- **Ajustes (`settings`):** botón silenciar audio + **barra de volumen (`0%..100%`)** conectada en tiempo real a `cpal`, sensibilidad de cámara, calidad gráfica (`PATATA`..`MAX`), acceso a filtros Vulkan y detalles técnicos.
- **Filtros (`filters`):** filtro fijo *Terror 3:33* más extras activables (VHS, Bloom, Visión Nocturna, Contraste cine).
- **Controles (`controls`):** guía rápida de movimiento, cámara, uso, linterna y carrera (`row_run`).
- **Más del juego (`more`):** apartado dedicado que indica que actualmente apenas estamos en la **v1.0**, que más adelante se irán añadiendo más cosas y el aviso de derechos reservados.

## Licencia
El código propio, arte 3D, texturas, SVGs, guión y textos de **La pala** están protegidos bajo **todos los derechos reservados** (ver [`LICENSE`](LICENSE)). Las dependencias de terceros del motor mantienen sus licencias permisivas originales (`MIT / Apache-2.0 / BSD / Zlib`).

## Documentación del proyecto
| Archivo | Propósito |
| --- | --- |
| [`CHANGELOG.md`](CHANGELOG.md) | Notas de cambios de **v1.1 (en desarrollo)** y **v1.0** usadas automáticamente por GitHub Releases. |
| [`LICENSE`](LICENSE) | Licencia de todos los derechos reservados del juego **La pala**. |
| [`ROADMAP.md`](ROADMAP.md) | Estado actual (**v1.1 en desarrollo**) y plan de mejoras futuras. |
| [`STRUCTURE.md`](STRUCTURE.md) | Árbol completo de archivos y función de cada módulo. |
| [`MEME_AGARRAR_LA_PALA.md`](MEME_AGARRAR_LA_PALA.md) | Investigación detallada y contexto cultural del meme. |
| [`AI_CONTEXT.md`](AI_CONTEXT.md) | Contexto técnico profundo y bugs ya resueltos para asistentes IA. |
| [`AGENTS.md`](AGENTS.md) | Reglas obligatorias para agentes de código que editen el repo. |
| [`README_AI.md`](README_AI.md) | Punto de entrada rápido para cualquier IA que continúe el proyecto. |

## Nota sobre la web
El archivo `src/App.tsx` muestra intencionalmente solo un `Hello World` para mantener activo el entorno de previsualización web mientras el desarrollo real del juego ocurre en `tools/`, `assets/`, `engine/` y `android/`.
