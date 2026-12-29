#!/usr/bin/env node
/**
 * Generador reutilizable de voces de diálogo en español para "La pala".
 *
 * Qué hace:
 *   - Lee todas las líneas `clave=texto` desde `assets/ui/texts/es_dialogues.txt`.
 *   - Sintetiza cada línea con `msedge-tts` usando una voz neuronal natural
 *     (`es-MX-JorgeNeural`, distinta a `es-AR-TomasNeural` usada en el video).
 *   - Aplica entonación (`rate`/`pitch`) acorde a la emoción de cada momento y
 *     normalización de pronunciación solo para voz (sin alterar `es_dialogues.txt`).
 *   - Convierte cada clip con `ffmpeg` a Opus dentro de Ogg (`assets/audio/voices/<clave>.ogg`,
 *     32 kbps mono VBR, ~90% más liviano que WAV PCM) para que el motor Rust lo decodifique
 *     con `ogg` (BSD-3-Clause) + `opus-decoder` (MIT/Apache-2.0).
 *
 * Uso (sin contaminar el `package.json` de la app):
 *   npm --prefix /tmp/edge_work install --no-audit --no-fund msedge-tts
 *   node tools/generate_voices.cjs
 *
 * Opciones:
 *   --voice es-MX-JorgeNeural    Cambia la voz neuronal de Edge TTS
 *   --only dlg_wake_up,dlg_x     Regenera únicamente las claves indicadas
 *   --bitrate 32k                Bitrate Opus (por defecto 32k mono VBR)
 */

const fs = require("fs");
const os = require("os");
const path = require("path");
const { execFileSync, spawnSync } = require("child_process");

function loadMsEdgeTTS() {
  const candidates = [
    "msedge-tts",
    path.join(__dirname, "voices_tts", "node_modules", "msedge-tts"),
    path.join(os.tmpdir(), "edge_work", "node_modules", "msedge-tts"),
    "/tmp/edge_work/node_modules/msedge-tts",
  ];
  for (const mod of candidates) {
    try {
      return require(mod);
    } catch (_) {
      // Siguiente ruta candidata
    }
  }
  console.error(
    "No se encontró 'msedge-tts'. Instálalo en una carpeta temporal y vuelve a ejecutar:\n" +
      "  npm --prefix /tmp/edge_work install --no-audit --no-fund msedge-tts\n" +
      "  node tools/generate_voices.cjs"
  );
  process.exit(1);
}

const { MsEdgeTTS, OUTPUT_FORMAT } = loadMsEdgeTTS();

const ROOT = path.resolve(__dirname, "..");
const DLG_PATH = path.join(ROOT, "assets", "ui", "texts", "es_dialogues.txt");
const OUT_DIR = path.join(ROOT, "assets", "audio", "voices");

// Dirección actoral sutil por línea (velocidad y tono) sin deformar la voz natural.
const MOOD_OVERRIDES = {
  dlg_wake_up: { rate: "-4%", pitch: "-4Hz" },
  dlg_hallway_knock: { rate: "-6%", pitch: "-6Hz" },
  dlg_empty_porch: { rate: "-5%", pitch: "-3Hz" },
  dlg_forgot_door: { rate: "+2%", pitch: "+0Hz" },
  dlg_open_kitchen_box: { rate: "-2%", pitch: "+2Hz" },
  dlg_its_a_shovel: { rate: "+12%", pitch: "+14Hz" },
  dlg_free_roam: { rate: "-2%", pitch: "-2Hz" },
  dlg_light_on: { rate: "-4%", pitch: "-2Hz" },
  dlg_light_off: { rate: "-6%", pitch: "-5Hz" },
  dlg_door_toggle: { rate: "-8%", pitch: "-6Hz" },
  dlg_spade_again: { rate: "+3%", pitch: "+3Hz" },
  dlg_pc_bait: { rate: "+4%", pitch: "+2Hz" },
  dlg_phone_ringing: { rate: "+10%", pitch: "+8Hz" },
  dlg_spade_calling: { rate: "+10%", pitch: "+10Hz" },
  dlg_remember_door: { rate: "+8%", pitch: "+6Hz" },
  dlg_shovels_closing: { rate: "+18%", pitch: "+14Hz" },
  dlg_caught_shovels: { rate: "+10%", pitch: "+8Hz" },
  dlg_job_app_blackout: { rate: "+16%", pitch: "+12Hz" },
  dlg_caught_job: { rate: "+10%", pitch: "+10Hz" },
  dlg_escaped_window: { rate: "+8%", pitch: "+5Hz" },
  dlg_power_out: { rate: "-8%", pitch: "-6Hz" },
  dlg_no_flashlight: { rate: "+2%", pitch: "-2Hz" },
  dlg_sit_chair: { rate: "+0%", pitch: "+2Hz" },
  dlg_stand_chair: { rate: "+2%", pitch: "+0Hz" },
  dlg_wardrobe_open: { rate: "-4%", pitch: "-3Hz" },
  dlg_wardrobe_close: { rate: "-2%", pitch: "-3Hz" },
  dlg_attic_open: { rate: "+4%", pitch: "+4Hz" },
  dlg_attic_close: { rate: "-2%", pitch: "-3Hz" },
  dlg_window_open: { rate: "+16%", pitch: "+12Hz" },
  dlg_window_trip: { rate: "+18%", pitch: "+12Hz" },
  dlg_trip_fall: { rate: "+14%", pitch: "+12Hz" },
  dlg_jumpscare: { rate: "+6%", pitch: "-18Hz" },
  dlg_dream_city: { rate: "-6%", pitch: "-5Hz" },
  dlg_shop_closed: { rate: "-6%", pitch: "-4Hz" },
  dlg_shelf_market: { rate: "-5%", pitch: "-4Hz" },
  dlg_shelf_hardware: { rate: "+2%", pitch: "+4Hz" },
  dlg_shelf_cafe: { rate: "-6%", pitch: "-4Hz" },
  dlg_home_marker: { rate: "-7%", pitch: "-6Hz" },
  dlg_chapala_sign: { rate: "-4%", pitch: "-3Hz" },
  dlg_chapala_spot: { rate: "+10%", pitch: "+9Hz" },
  dlg_chapala_insult: { rate: "+12%", pitch: "+8Hz" },
  dlg_chapala_run: { rate: "+16%", pitch: "+12Hz" },
  dlg_chapala_after_scream: { rate: "+12%", pitch: "+10Hz" },
  dlg_work_full: { rate: "-6%", pitch: "-8Hz" },
};

// Ajustes solo para pronunciación natural (no modifica es_dialogues.txt).
function normalizeForSpeech(key, raw) {
  if (key === "dlg_its_a_shovel") return "¡Noooo! ¡Es una pala!";
  if (key === "dlg_caught_job")
    return "¡No! ¡Te obligó a firmar una solicitud de empleo a las tres y treinta y tres de la madrugada!";
  if (key === "dlg_chapala_run")
    return "¡No, regresó la de antes! ¡Corre y no las mires o te dan ganas de chambear!";
  if (key === "dlg_jumpscare") return "¡Firma aquí!";

  return raw
    .replaceAll("3:33 AM", "tres y treinta y tres de la madrugada")
    .replaceAll("PC", "pecé")
    .replaceAll("COLGAR", "colgar")
    .replaceAll("CORRE", "corre")
    .replaceAll("CIERRA", "cierra")
    .replaceAll("SE FUE LA LUZ", "se fue la luz")
    .replaceAll("+5%", "más cinco por ciento")
    .replaceAll("100%", "cien por ciento")
    .replaceAll("¿¡", "¿")
    .replaceAll("¡¿", "¿")
    .replaceAll("¡¡¡", "¡")
    .replaceAll("¡¡", "¡")
    .replaceAll("!!!", "!")
    .replaceAll("!!", "!")
    .replaceAll("—", ",")
    .replace(/\s+/g, " ")
    .trim();
}

function parseArgs(argv) {
  const opts = {
    voice: "es-MX-JorgeNeural",
    bitrate: "32k",
    only: null,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--voice" && argv[i + 1]) {
      opts.voice = argv[++i];
    } else if (a === "--bitrate" && argv[i + 1]) {
      opts.bitrate = argv[++i];
    } else if (a === "--only" && argv[i + 1]) {
      opts.only = new Set(
        argv[++i]
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean)
      );
    }
  }
  return opts;
}

function readDialogues() {
  const txt = fs.readFileSync(DLG_PATH, "utf8");
  const rows = [];
  for (const line of txt.split(/\r?\n/)) {
    const s = line.trim();
    if (!s || s.startsWith("#") || !s.includes("=")) continue;
    const eq = s.indexOf("=");
    const key = s.slice(0, eq).trim();
    const val = s.slice(eq + 1).trim();
    if (key && val) rows.push({ key, text: val });
  }
  return rows;
}

async function synthesizeToOggOpus(item, voice, bitrate, tmpDir) {
  const mp3Path = path.join(tmpDir, `${item.key}.mp3`);
  const oggPath = path.join(OUT_DIR, `${item.key}.ogg`);
  const spoken = normalizeForSpeech(item.key, item.text);
  const mood = MOOD_OVERRIDES[item.key] || { rate: "+0%", pitch: "+0Hz" };

  let lastErr = null;
  for (let attempt = 1; attempt <= 3; attempt++) {
    const tts = new MsEdgeTTS();
    try {
      await tts.setMetadata(
        voice,
        OUTPUT_FORMAT.AUDIO_24KHZ_96KBITRATE_MONO_MP3
      );
      const { audioStream } = tts.toStream(spoken, {
        rate: mood.rate,
        pitch: mood.pitch,
      });
      await new Promise((resolve, reject) => {
        const ws = fs.createWriteStream(mp3Path);
        audioStream.pipe(ws);
        ws.on("finish", resolve);
        ws.on("error", reject);
        audioStream.on("error", reject);
      });
      try {
        tts.close();
      } catch (_) {}
      if (fs.existsSync(mp3Path) && fs.statSync(mp3Path).size > 512) {
        lastErr = null;
        break;
      }
      lastErr = new Error(`Audio MP3 vacío para ${item.key}`);
    } catch (err) {
      lastErr = err;
      try {
        tts.close();
      } catch (_) {}
      if (attempt < 3) {
        await new Promise((r) => setTimeout(r, 800 * attempt));
      }
    }
  }
  if (lastErr) throw lastErr;

  const trimmedWav = path.join(tmpDir, `${item.key}_trim.wav`);
  execFileSync(
    "ffmpeg",
    [
      "-y",
      "-hide_banner",
      "-loglevel",
      "error",
      "-i",
      mp3Path,
      "-af",
      "highpass=f=80,silenceremove=start_periods=1:start_threshold=-48dB:start_silence=0.04,areverse,silenceremove=start_periods=1:start_threshold=-48dB:start_silence=0.07,areverse",
      "-ar",
      "48000",
      "-ac",
      "1",
      "-c:a",
      "pcm_s16le",
      trimmedWav,
    ],
    { stdio: "inherit" }
  );

  // Normalización determinista de pico (-1.5 dB) para evitar clips bajos en frases cortas.
  let maxVolDb = 0;
  const detect = spawnSync(
    "ffmpeg",
    ["-hide_banner", "-i", trimmedWav, "-af", "volumedetect", "-f", "null", "-"],
    { encoding: "utf8" }
  );
  const detectText = `${detect.stdout || ""}\n${detect.stderr || ""}`;
  const m = detectText.match(/max_volume:\s*(-?\d+(?:\.\d+)?)\s*dB/);
  if (m) maxVolDb = parseFloat(m[1]);
  const gainDb = Math.max(-12, Math.min(28, -1.5 - maxVolDb));

  execFileSync(
    "ffmpeg",
    [
      "-y",
      "-hide_banner",
      "-loglevel",
      "error",
      "-i",
      trimmedWav,
      "-af",
      `volume=${gainDb.toFixed(2)}dB,alimiter=limit=0.92`,
      "-c:a",
      "libopus",
      "-b:a",
      bitrate,
      "-application",
      "voip",
      "-vbr",
      "on",
      "-ac",
      "1",
      "-ar",
      "48000",
      oggPath,
    ],
    { stdio: "inherit" }
  );

  try {
    fs.unlinkSync(trimmedWav);
    fs.unlinkSync(mp3Path);
  } catch (_) {}

  const size = fs.statSync(oggPath).size;
  const durStr = execFileSync("ffprobe", [
    "-v",
    "error",
    "-show_entries",
    "format=duration",
    "-of",
    "csv=p=0",
    oggPath,
  ])
    .toString()
    .trim();
  const dur = parseFloat(durStr) || 0;
  return { key: item.key, size, dur };
}

(async () => {
  const opts = parseArgs(process.argv.slice(2));
  fs.mkdirSync(OUT_DIR, { recursive: true });
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "lapala-tts-"));

  try {
    const allRows = readDialogues();
    const targetRows = opts.only
      ? allRows.filter((r) => opts.only.has(r.key))
      : allRows;

    if (targetRows.length === 0) {
      console.error("No hay diálogos coincidentes para generar.");
      process.exit(1);
    }

    console.log(
      `Generando ${targetRows.length} voces con ${opts.voice} (Opus ${opts.bitrate} mono .ogg)...`
    );

    let totalBytes = 0;
    let totalSec = 0;
    for (const item of targetRows) {
      const res = await synthesizeToOggOpus(
        item,
        opts.voice,
        opts.bitrate,
        tmpDir
      );
      totalBytes += res.size;
      totalSec += res.dur;
      console.log(
        `[OK] ${res.key}.ogg | ${res.dur.toFixed(2)}s | ${(res.size / 1024).toFixed(1)} KB`
      );
    }

    console.log(
      `Listo: ${targetRows.length} voces | ${totalSec.toFixed(1)}s | ${(totalBytes / 1024).toFixed(1)} KB totales en ${OUT_DIR}`
    );
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
})().catch((err) => {
  console.error("ERROR generando voces MsEdgeTTS:", err);
  process.exit(1);
});
