# Registro de cambios (`CHANGELOG.md`) — La pala

Todos los cambios relevantes del juego **La pala** se documentan en este archivo.
Las notas de cada lanzamiento en GitHub Release se toman automáticamente desde la sección correspondiente.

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
