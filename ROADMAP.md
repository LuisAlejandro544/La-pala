# Hoja de Ruta (ROADMAP) — El Golpe de la Pala

Este documento describe la evolución planificada del juego. **El juego se intentará mejorar de forma continua**, iterando sobre gráficos, sonido, jugabilidad, rendimiento en Android de 64 bits y fidelidad cómica al meme de **«agarrar la pala»**.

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

## v1.1 — Pulido visual, tipografía y experiencia de inicio (Próximo)
- **Tipografía de mayor resolución:** reemplazar el mapa de bits `5×7` por una fuente rasterizada más nítida (atlas SDF o TTF embebido con licencia permisiva SIL OFL/Apache-2.0) para que `logo_pala.svg`, subtítulos y botones luzcan profesionales sin escalonado.
- **Mejor encuadre en pantalla de título:** ajustar cámara y luz cálida del inicio para mostrar mejor la profundidad del pasillo y la puerta.
- **Resaltado interactivo (outline / brillo suave):** indicar visualmente cuando el jugador mira o se acerca a una puerta, la caja del porche o la isla de cocina.
- **Icono oficial del APK y splash:** agregar `mipmap-*` y `ic_launcher` vectorizado/PNG sin marcas registradas.
- **Feedback táctil y vibración:** pulso háptico opcional al tocar la puerta, abrir la caja y en el susto de la pala.

---

## v1.2 — Audio inmersivo y animaciones mejoradas
- **Nuevos efectos procedurales:** pasos sobre madera vs. cerámica de cocina, crujido de puerta, roce de cartón al recoger/apoyar la caja y sonido de apertura de solapas.
- **Animación de solapas abriéndose:** transición suave entre `box_closed.glb` y `box_open.glb` en lugar de un intercambio instantáneo.
- **Secuencia de susto mejorada:** pequeño zoom de FOV + leve rotación de cámara hacia la pala antes de retroceder.
- **Ambiente de hogar:** leve sonido ambiental de mañana (viento suave cuando la puerta principal queda abierta).

---

## v1.3 — Más contenido en la casa y guías del meme
- **Interacciones extra en paseo libre:** cerrar (al fin) la puerta principal con un diálogo cómico, examinar muebles de la cocina/dormitorio, volver a mirar la pala (con reacciones distintas en `es_dialogues.txt`).
- **Easter eggs del meme:** hoja impresa dentro de la caja (estilo «solicitud de empleo / currículum ficticio» genérico sin marcas), reloj marcando la hora de entrada laboral y nota en el refrigerador.
- **Localización sencilla:** soporte para alternar variantes de español (rioplatense, neutro, etc.) editando archivos `.txt` adicionales en `assets/ui/texts/`.
- **Selector de calidad gráfica (Ajustes):** sombras simples / resolución interna dinámica para teléfonos modestos con Vulkan 1.1.

---

## v1.4 — Optimización Vulkan 1.1 y preparación para tiendas de terceros
- **Pre-rotación nativa opcional en shaders:** evitar rotación en el compositor en GPUs donde `pre_transform = current_transform` ahorre batería y ancho de banda.
- **Sombras suaves proyectadas** y mapas de oclusión ambiental ligeros horneados desde Python (`tools/`).
- **Frustum culling y batching** para reducir draw calls en escenas más grandes.
- **Firma release del APK (`assembleRelease`)** y guía de publicación en Uptodown (metadatos, capturas y política de privacidad offline).

---

## v2.0 — Ideas a largo plazo
- **Nuevas habitaciones / patio:** jardín exterior con tierra para cavar (opcional después del paseo libre) o segundo final humorístico.
- **Soporte de gamepads Bluetooth** en Android.
- **Modo captura de pantalla / foto** para compartir reacciones del meme.

> Todas las mejoras buscarán mantener los pilares del proyecto: **motor propio en Rust + Vulkan 1.1 estricto + 64 bits (`arm64-v8a`) + Lua 5.5.1 + SVG 2 + `.txt`**, cero OpenGL ES, cero marcas registradas y dependencias de licencia permisiva.
