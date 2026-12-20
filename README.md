# El Golpe de la Pala

Juego móvil 3D basado en el meme viral de agarrar la pala, con motor propio escrito en **Rust 1.100.1** (edición 2024), renderizador estricto **Vulkan 1.1** (sin OpenGL ES), arquitectura exclusiva de **64 bits** (`arm64-v8a`), interfaz y guión en **Lua 5.5.1**, gráficos vectoriales **SVG 2** y textos editables en `.txt`.

## Requisitos técnicos
- **Android 10+ (API 29)** en arquitectura **64 bits (`arm64-v8a`)**.
- GPU con soporte obligatorio de **Vulkan 1.1 (`0x00401000`, hardware level 1)**.
- Licencias de dependencias estrictamente permisivas (**MIT / Apache-2.0**).
- Distribución pensada para **APK directo / Uptodown** (sin Google Play Services).

## Flujo de historia implementado
1. Despiertas en el dormitorio porque tocan la puerta principal.
2. Abres la puerta del dormitorio y caminas hacia la puerta principal.
3. Abres la puerta principal: no hay nadie, solo una caja cerrada en el felpudo.
4. Recoges la caja (olvidando cerrar la puerta principal).
5. Llevas la caja a la isla de la cocina y la abres.
6. ¡Es una pala! El personaje retrocede automáticamente varios pasos del susto.
7. Se desbloquea el paseo libre por toda la casa.

## Estructura del proyecto
| Carpeta | Contenido |
| --- | --- |
| `tools/` | Scripts Python 3D sin dependencias (`build_spade.py`, `build_boxes.py`, `build_house.py`, `build_assets.py`), rasterizador C11 (`rasterizer.c`), capturas (`render_preview.py`) y pruebas (`test_assets.py`). |
| `assets/models/` | Modelos `.glb` (glTF 2.0 con texturas PNG embebidas) y `.obj`/`.mtl`. |
| `assets/textures/` | Texturas PBR procedurales sin marcas protegidas. |
| `assets/ui/` | Scripts `theme.lua`, `layout.lua`, `story_flow.lua`, iconos `svg/*.svg` y textos `texts/*.txt`. |
| `engine/` | Motor nativo Rust 1.100.1 + Vulkan 1.1 (`ash`) + Lua 5.5.1 (`mlua`) + SVG 2 (`resvg`) + `cpal`. |
| `android/` | Proyecto APK 64 bits (`arm64-v8a`) con `minSdk = 29` y Vulkan 1.1 obligatorio. |
| `.github/workflows/` | Compilación remota automática (`cargo check`, `cargo test --lib`, `cargo clean` y generación del APK). |
| `renders/` | Hojas de inspección visual generadas desde consola. |

## Generar modelos 3D y tomar capturas (Python)
```bash
python3 tools/build_assets.py
python3 tools/render_preview.py
python3 -m unittest tools/test_assets.py
```

## Compilar el APK desde el teléfono (GitHub Actions)
1. Sube este repositorio a GitHub.
2. Entra a la pestaña **Actions** y ejecuta **Compilar APK Android 64 bits (Vulkan 1.1)**.
3. Al finalizar, descarga el artefacto `ElGolpeDeLaPala-arm64-vulkan11-apk`.

## Nota sobre la web
El archivo `src/App.tsx` muestra intencionalmente solo un `Hello World` para mantener activo el entorno de previsualización mientras el desarrollo real ocurre en `tools/`, `assets/`, `engine/` y `android/`.
