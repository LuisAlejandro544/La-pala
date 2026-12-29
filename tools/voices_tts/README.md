# Generador de voces con MsEdgeTTS (`tools/generate_voices.cjs`)

Este directorio documenta cómo regenerar o añadir nuevas voces de diálogo en **Opus (`.ogg`)** para `assets/audio/voices/` usando **`msedge-tts`** (sin contaminar el `package.json` de la raíz ni meter `node_modules/` en el repositorio).

- **Voz del juego:** `es-MX-JorgeNeural` (distinta a `es-AR-TomasNeural`, usada en el video de la rama `vídeo`).
- **Formato de salida:** Ogg Opus mono (`32 kbps` VBR, `48 kHz`), decodificado en Rust puro con `ogg` (BSD-3-Clause) + `opus-decoder` (MIT/Apache-2.0).
- **Entonación:** el mapa `MOOD_OVERRIDES` dentro de `tools/generate_voices.cjs` ajusta velocidad (`rate`) y tono (`pitch`) según la emoción de cada frase.

## Requisitos
- Node.js y `npm`
- `ffmpeg` (compilado con `libopus`) y `ffprobe`

## Regenerar todas las voces
```bash
npm --prefix /tmp/edge_work install --no-audit --no-fund msedge-tts
node tools/generate_voices.cjs
rm -rf /tmp/edge_work
```

## Regenerar solo líneas específicas
```bash
node tools/generate_voices.cjs --only dlg_chapala_insult,dlg_work_full
```

## Probar otra voz o bitrate
```bash
node tools/generate_voices.cjs --voice es-MX-JorgeNeural --bitrate 32k
```

> Nota: `msedge-tts` se ejecuta solo de forma externa para generar los `.ogg` que se guardan en el repositorio. El APK de Android **no** llama a ningún servicio TTS online.
