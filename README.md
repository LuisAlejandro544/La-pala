# El Golpe de la Pala

Juego móvil 3D basado en el meme viral argentino/latinoamericano de **«agarrar la pala»**, desarrollado con un motor propio a medida en **Rust 1.100.1** (edición 2024), renderizador estricto **Vulkan 1.1** (sin OpenGL ES), arquitectura exclusiva de **64 bits (`arm64-v8a`)**, interfaz y guión declarativos en **Lua 5.5.1**, gráficos vectoriales **SVG 2** y textos editables en `.txt`.

> **Estado del proyecto:** versión jugable `1.0.0` funcional en Android horizontal. **El juego se seguirá mejorando de forma continua** (visuales, iluminación, audio, animaciones, interacciones, optimización y contenido) siguiendo el plan en [`ROADMAP.md`](ROADMAP.md).

## Requisitos técnicos
- **Sistema operativo:** Android 10 o superior (**API 29+**, `compileSdk = 35`, `targetSdk = 35`).
- **Arquitectura:** exclusivamente **64 bits (`arm64-v8a`)**. No se incluyen binarios de 32 bits.
- **Gráficos:** GPU con soporte obligatorio de **Vulkan 1.1** (`0x00401000`, hardware level 1). **No existe respaldo OpenGL / OpenGL ES.**
- **Distribución:** APK directo pensado para **Uptodown y tiendas de terceros** (sin Google Play Services).
- **Licencias:** todas las dependencias del motor usan exclusivamente licencias permisivas (**MIT / Apache-2.0**).
- **Marcas:** cero nombres, logos o etiquetas comerciales protegidas por derechos de autor.

## Historia implementada
1. Despiertas en el dormitorio escuchando golpes en la puerta principal (*toc, toc, toc* procedural).
2. Abres la puerta del dormitorio y caminas por el pasillo hasta la puerta principal.
3. Abres la puerta principal: no hay nadie, solo una caja cerrada en el felpudo.
4. Recoges la caja (**olvidando cerrar la puerta principal**).
5. Llevas la caja hasta la isla de la cocina y la abres.
6. **¡Es una pala!** El personaje retrocede automáticamente varios pasos del susto con sonido dramático y vibración de cámara.
7. Se desbloquea el **paseo libre** por toda la casa (la puerta principal queda abierta).

## Tecnologías y versiones objetivo
| Componente | Versión | Rol |
| --- | --- | --- |
| Rust | `1.100.1` (edición 2024) | Motor propio, Vulkan 1.1, colisiones AABB, audio, entrada táctil |
| `ash` | `0.38.0` | Bindings Vulkan 1.1 de bajo nivel |
| `glam` | `0.33` | Álgebra lineal 3D |
| Lua (`mlua`) | `5.5.1` (`mlua 0.12.3`, `vendored`) | Tema, pantallas (`layout.lua`) y máquina narrativa (`story_flow.lua`) |
| SVG 2 (`resvg`) | `0.51.0` | Rasterización vectorial de iconos y botones a texturas RGBA |
| `.txt` | UTF-8 (`clave=valor`) | Textos en español editables desde el teléfono |
| `cpal` | `0.18.2` | Audio procedural sin archivos con copyright |
| `gltf` + `image` | `1.4` + `0.25` | Modelos 3D `.glb` con texturas PNG embebidas |
| Gradle / `gradlew` | `9.9.4` | Empaquetado Android |
| Android Gradle Plugin | `9.5.0` | Kotlin integrado nativamente (`jvmToolchain(17)`) |
| Android NDK | `28.0.13004108` | Compilación `aarch64-linux-android` y `glslc --target-env=vulkan1.1` |
| Python | `3.11+` (stdlib) | Generación procedural 3D, texturas, capturas de consola y tests |

## Instalación y pruebas rápidas (modelos y assets)
```bash
python3 tools/build_assets.py
python3 tools/render_preview.py
python3 -m unittest tools/test_assets.py -v
```

## Compilar el APK desde el teléfono (GitHub Actions)
1. Sube este repositorio a la rama `main` en GitHub.
2. Abre la pestaña **Actions** y ejecuta **Compilar APK Android 64 bits (Vulkan 1.1)**.
3. El workflow ejecuta automáticamente:
   - Regeneración y validación de assets 3D, Lua, SVG y `.txt`.
   - `cargo check --all-targets`, `cargo test --lib` y `cargo clean`.
   - `cargo ndk -t arm64-v8a --platform 29 -o ../android/app/src/main/jniLibs build --release`.
   - Generación del wrapper `9.9.4` y `./gradlew assembleDebug`.
4. Descarga el artefacto `ElGolpeDeLaPala-arm64-vulkan11-apk`.

## Pantallas del juego
La interfaz está separada en **5 pantallas declarativas** definidas en `assets/ui/layout.lua`:
- **Inicio (`title`):** logo de cartón y acero, subtítulo, `JUGAR`, `AJUSTES` y `CONTROLES` sobre la casa 3D en vivo.
- **Juego (`hud`):** objetivo actual con icono dinámico, pausa, retícula, joystick virtual izquierdo, cámara arrastrando a la derecha, botón `USAR`, insignia de caja cargada, alerta de pala y subtítulos.
- **Pausa (`pause`):** seguir, ajustes, reiniciar o volver al inicio.
- **Ajustes (`settings`):** activar/desactivar audio, deslizador de sensibilidad de cámara e info de Vulkan 1.1.
- **Controles (`controls`):** guía rápida de movimiento, cámara e interacción.

## Documentación del proyecto
| Archivo | Propósito |
| --- | --- |
| [`ROADMAP.md`](ROADMAP.md) | Plan de mejoras y próximas versiones del juego. |
| [`STRUCTURE.md`](STRUCTURE.md) | Árbol completo de archivos y función de cada módulo. |
| [`MEME_AGARRAR_LA_PALA.md`](MEME_AGARRAR_LA_PALA.md) | Investigación detallada y contexto cultural del meme. |
| [`AI_CONTEXT.md`](AI_CONTEXT.md) | Contexto técnico profundo y bugs ya resueltos para asistentes IA. |
| [`AGENTS.md`](AGENTS.md) | Reglas obligatorias para agentes de código que editen el repo. |
| [`README_AI.md`](README_AI.md) | Punto de entrada rápido para cualquier IA que continúe el proyecto. |

## Nota sobre la web
El archivo `src/App.tsx` muestra intencionalmente solo un `Hello World` para mantener activo el entorno de previsualización web mientras el desarrollo real del juego ocurre en `tools/`, `assets/`, `engine/` y `android/`.
