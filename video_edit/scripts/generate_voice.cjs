/**
 * Generador de locución en español (voz neuronal rioplatense es-AR-TomasNeural)
 * para los checkpoints del video promocional de "La pala".
 *
 * Uso:
 *   node video_edit/scripts/generate_voice.js
 *
 * Dependencia temporal instalada en /tmp/tts_tool (no modifica package.json):
 *   npm --prefix /tmp/tts_tool install msedge-tts
 */

const fs = require("fs");
const path = require("path");
const { execSync } = require("child_process");
const { MsEdgeTTS, OUTPUT_FORMAT } = require("/tmp/tts_tool/node_modules/msedge-tts");

const VOICE_DIR = path.resolve(__dirname, "../assets_overlays/voice");
fs.mkdirSync(VOICE_DIR, { recursive: true });

// Líneas de la Parte 1 (Introducción)
const LINES = [
  {
    id: "v01_hook",
    rate: "-4%",
    pitch: "-6Hz",
    text: "Son las tres y treinta y tres de la mañana... y alguien toca la puerta.",
  },
  {
    id: "v02_title",
    rate: "+2%",
    pitch: "-4Hz",
    text: "Esto es La Pala: el juego tres D de terror y comedia basado en el meme viral de... agarrar la pala.",
  },
  {
    id: "v03_story",
    rate: "+4%",
    pitch: "-2Hz",
    text: "Sos un streamer en su banquito gamer. Una caja misteriosa, una llamada imposible... y una solicitud de empleo dispuesta a contratarte a la fuerza.",
  },
  {
    id: "v04_phase",
    rate: "+4%",
    pitch: "-2Hz",
    text: "Actualmente estamos en la versión uno punto cero: motor propio para Android, hecho totalmente desde un teléfono... y se sigue mejorando.",
  },
  {
    id: "v05_start",
    rate: "-2%",
    pitch: "-8Hz",
    text: "Apagá las luces... subí el volumen... y que empiece la partida.",
  },
];

async function synthLine(item) {
  const outMp3 = path.join(VOICE_DIR, `${item.id}.mp3`);
  const tts = new MsEdgeTTS();
  await tts.setMetadata(
    "es-AR-TomasNeural",
    OUTPUT_FORMAT.AUDIO_24KHZ_96KBITRATE_MONO_MP3
  );
  const { audioStream } = tts.toStream(item.text, {
    rate: item.rate,
    pitch: item.pitch,
  });

  await new Promise((resolve, reject) => {
    const ws = fs.createWriteStream(outMp3);
    audioStream.pipe(ws);
    ws.on("finish", resolve);
    ws.on("error", reject);
    audioStream.on("error", reject);
  });

  try {
    tts.close();
  } catch (_) {}

  const durStr = execSync(
    `ffprobe -v error -show_entries format=duration -of csv=p=0 "${outMp3}"`
  )
    .toString()
    .trim();
  const dur = parseFloat(durStr) || 0;
  console.log(`[OK] ${item.id}.mp3 -> ${dur.toFixed(2)} s`);
  return { id: item.id, file: outMp3, duration: dur, text: item.text };
}

(async () => {
  const results = [];
  for (const item of LINES) {
    results.push(await synthLine(item));
  }
  const manifestPath = path.join(VOICE_DIR, "manifest.json");
  fs.writeFileSync(manifestPath, JSON.stringify(results, null, 2));
  console.log(`Manifest guardado en ${manifestPath}`);
  process.exit(0);
})().catch((err) => {
  console.error("ERROR TTS:", err);
  process.exit(1);
});
