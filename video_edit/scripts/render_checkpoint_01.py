#!/usr/bin/env python3
"""
Ensambla el Checkpoint 1 (Introducción) del video editado de "La pala":
  Salida: video_edit/checkpoints/checkpoint_01_intro.mp4 (1280x720, 30 fps, H.264 + AAC)

Combina:
- 5 tarjetas visuales animadas (zoom Ken Burns suave + transiciones xfade)
- Locución neuronal en español rioplatense (assets_overlays/voice/*.mp3)
- Efectos reales del juego (assets/audio/: ambient_horror, door_knock, phone_ring,
  light_switch, power_out)
"""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SLIDES_DIR = ROOT / "video_edit" / "assets_overlays" / "slides"
VOICE_DIR = ROOT / "video_edit" / "assets_overlays" / "voice"
AUDIO_DIR = ROOT / "assets" / "audio"
OUT_DIR = ROOT / "video_edit" / "checkpoints"
TMP_DIR = Path("/tmp/pala_cp01")

OUT_DIR.mkdir(parents=True, exist_ok=True)
TMP_DIR.mkdir(parents=True, exist_ok=True)

FPS = 30
W, H = 1280, 720
XFADE = 0.50


def run(cmd):
    print(">", " ".join(str(c) for c in cmd[:10]), "...")
    subprocess.run(cmd, check=True)


def render_clip(slide_png: Path, duration_s: float, mode: str, out_mp4: Path):
    """Convierte una tarjeta PNG estática en clip animado 1280x720 con Ken Burns."""
    frames = max(1, int(round(duration_s * FPS)))
    # Renderizamos primero en mayor resolución temporal para evitar vibración del zoompan.
    if mode == "zoom_in":
        z_expr = f"min(1.07,1.0+0.07*on/{frames})"
        x_expr = "iw/2-(iw/zoom/2)"
        y_expr = "ih/2-(ih/zoom/2)"
    elif mode == "zoom_out":
        z_expr = f"max(1.0,1.07-0.07*on/{frames})"
        x_expr = "iw/2-(iw/zoom/2)"
        y_expr = "ih/2-(ih/zoom/2)"
    elif mode == "pan_right":
        z_expr = "1.05"
        x_expr = f"(iw-iw/zoom)*on/{frames}"
        y_expr = "ih/2-(ih/zoom/2)"
    else:
        z_expr = f"min(1.06,1.0+0.06*on/{frames})"
        x_expr = "iw/2-(iw/zoom/2)"
        y_expr = "ih/2-(ih/zoom/2)"

    vf = (
        f"scale={W*2}:{H*2},"
        f"zoompan=z='{z_expr}':x='{x_expr}':y='{y_expr}':d={frames}:s={W}x{H}:fps={FPS},"
        "format=yuv420p"
    )
    run([
        "ffmpeg", "-y", "-loglevel", "error",
        "-loop", "1", "-i", str(slide_png),
        "-vf", vf,
        "-t", f"{duration_s:.3f}",
        "-c:v", "libx264", "-preset", "veryfast", "-crf", "18",
        "-r", str(FPS),
        str(out_mp4),
    ])


def main():
    manifest = json.loads((VOICE_DIR / "manifest.json").read_text(encoding="utf-8"))
    v_durs = {m["id"]: float(m["duration"]) for m in manifest}

    # Duraciones por escena (incluyen respiro inicial/final + margen para crossfade).
    scenes = [
        ("slide_01_hook",  "v01_hook",  0.85, 0.90, "zoom_in"),
        ("slide_02_title", "v02_title", 0.35, 0.85, "zoom_out"),
        ("slide_03_story", "v03_story", 0.35, 0.85, "pan_right"),
        ("slide_04_phase", "v04_phase", 0.35, 0.85, "zoom_in"),
        ("slide_05_start", "v05_start", 0.45, 1.35, "zoom_in"),
    ]

    clips = []
    scene_starts = []
    voice_starts = []
    cursor = 0.0

    for i, (slide_name, voice_id, pre_pad, post_pad, mode) in enumerate(scenes):
        dur = pre_pad + v_durs[voice_id] + post_pad
        clip_path = TMP_DIR / f"clip_{i+1:02d}.mp4"
        render_clip(SLIDES_DIR / f"{slide_name}.png", dur, mode, clip_path)
        clips.append((clip_path, dur))
        scene_starts.append(cursor)
        voice_starts.append(cursor + pre_pad)
        # El siguiente clip se solapa XFADE segundos con el actual
        cursor += dur - (XFADE if i < len(scenes) - 1 else 0.0)

    total_dur = cursor
    print(f"Duración total Checkpoint 1: {total_dur:.2f} s")

    # Concatenar video con transiciones xfade (fadeblack/dissolve para vibra de terror)
    v_inputs = []
    for p, _ in clips:
        v_inputs += ["-i", str(p)]

    transitions = ["fadeblack", "dissolve", "fadeblack", "fadeblack"]
    filter_parts = []
    prev = "[0:v]"
    offset = clips[0][1] - XFADE
    for i in range(1, len(clips)):
        out_label = f"[v{i}]"
        filter_parts.append(
            f"{prev}[{i}:v]xfade=transition={transitions[i-1]}:duration={XFADE}:offset={offset:.3f}{out_label}"
        )
        prev = out_label
        if i < len(clips) - 1:
            offset += clips[i][1] - XFADE

    # Fade-in inicial (0.45 s) y fade-out final (0.75 s) + grano cinematográfico sutil
    final_v = "[vout]"
    filter_parts.append(
        f"{prev}fade=t=in:st=0:d=0.45,"
        f"fade=t=out:st={total_dur - 0.75:.3f}:d=0.75,"
        f"format=yuv420p{final_v}"
    )

    video_only = TMP_DIR / "cp01_video.mp4"
    run([
        "ffmpeg", "-y", "-loglevel", "error",
        *v_inputs,
        "-filter_complex", ";".join(filter_parts),
        "-map", final_v,
        "-c:v", "libx264", "-preset", "medium", "-crf", "18",
        "-pix_fmt", "yuv420p", "-r", str(FPS),
        str(video_only),
    ])

    # Mezcla de audio: locuciones + atmósfera en bucle + SFX reales del juego
    sfx_files = [
        ("ambient", AUDIO_DIR / "ambient_horror.wav"),
        ("knock",   AUDIO_DIR / "door_knock.wav"),
        ("switch",  AUDIO_DIR / "light_switch.wav"),
        ("phone",   AUDIO_DIR / "phone_ring.wav"),
        ("power",   AUDIO_DIR / "power_out.wav"),
    ]
    a_inputs = ["-i", str(video_only)]
    for _, p in sfx_files:
        if p == AUDIO_DIR / "ambient_horror.wav":
            a_inputs += ["-stream_loop", "-1", "-i", str(p)]
        else:
            a_inputs += ["-i", str(p)]

    for _, voice_id, *_ in scenes:
        a_inputs += ["-i", str(VOICE_DIR / f"{voice_id}.mp3")]

    # Índices de entrada: 0=video, 1=ambient, 2=knock, 3=switch, 4=phone, 5=power, 6..10=voces
    a_filters = []
    # Atmósfera grave en fondo con fade in/out
    a_filters.append(
        f"[1:a]atrim=0:{total_dur:.3f},aresample=48000,aformat=channel_layouts=stereo,"
        f"volume=0.22,afade=t=in:st=0:d=0.6,afade=t=out:st={total_dur-1.2:.3f}:d=1.2[amb]"
    )

    def delay_sfx(in_idx: int, label: str, start_s: float, vol: float, trim_s: float = None):
        ms = max(0, int(round(start_s * 1000)))
        chain = f"[{in_idx}:a]aresample=48000,aformat=channel_layouts=stereo"
        if trim_s is not None:
            chain += f",atrim=0:{trim_s:.3f},afade=t=out:st={max(0, trim_s-0.35):.3f}:d=0.35"
        chain += f",volume={vol},adelay={ms}|{ms}[{label}]"
        a_filters.append(chain)

    # Toc-toc al inicio de la escena 1 (cuando suena el reloj 3:33 AM)
    delay_sfx(2, "knock1", 0.10, 0.72, 1.5)
    # Click de interruptor entrando a la tarjeta de estado v1.0
    delay_sfx(3, "sw1", scene_starts[1] - 0.10, 0.55)
    delay_sfx(3, "sw2", scene_starts[3] - 0.10, 0.55)
    # Timbre suave del celular durante la escena 3 (mientras menciona "una llamada imposible")
    delay_sfx(4, "ph1", voice_starts[2] + 3.60, 0.28, 2.2)
    # Golpe de apagón al entrar a la cortinilla final
    delay_sfx(5, "pw1", scene_starts[4] - 0.15, 0.65, 2.4)

    voice_labels = []
    for i, vst in enumerate(voice_starts):
        ms = max(0, int(round(vst * 1000)))
        lbl = f"vo{i}"
        a_filters.append(
            f"[{6+i}:a]aresample=48000,aformat=channel_layouts=stereo,"
            f"highpass=f=85,acompressor=threshold=-18dB:ratio=3:attack=5:release=60,"
            f"volume=1.18,adelay={ms}|{ms}[{lbl}]"
        )
        voice_labels.append(f"[{lbl}]")

    mix_inputs = ["[amb]", "[knock1]", "[sw1]", "[sw2]", "[ph1]", "[pw1]"] + voice_labels
    a_filters.append(
        f"{''.join(mix_inputs)}amix=inputs={len(mix_inputs)}:duration=first:dropout_transition=0:normalize=0,"
        f"loudnorm=I=-14:TP=-1.0:LRA=7,"
        f"alimiter=limit=0.95[aout]"
    )

    out_mp4 = OUT_DIR / "checkpoint_01_intro.mp4"
    run([
        "ffmpeg", "-y", "-loglevel", "error",
        *a_inputs,
        "-filter_complex", ";".join(a_filters),
        "-map", "0:v", "-map", "[aout]",
        "-c:v", "copy",
        "-c:a", "aac", "-b:a", "192k", "-ar", "48000",
        "-t", f"{total_dur:.3f}",
        "-movflags", "+faststart",
        str(out_mp4),
    ])

    # Guardamos metadata del checkpoint y hoja de verificación
    cp_meta = {
        "checkpoint": "01_intro",
        "file": str(out_mp4.relative_to(ROOT)),
        "width": W,
        "height": H,
        "fps": FPS,
        "duration_s": round(total_dur, 3),
        "raw_video_used": None,
        "scenes": [
            {
                "slide": scenes[i][0],
                "voice": scenes[i][1],
                "scene_start_s": round(scene_starts[i], 3),
                "voice_start_s": round(voice_starts[i], 3),
                "duration_s": round(clips[i][1], 3),
            }
            for i in range(len(scenes))
        ],
    }
    (OUT_DIR / "checkpoint_01_intro.json").write_text(
        json.dumps(cp_meta, indent=2, ensure_ascii=False), encoding="utf-8"
    )
    print(f"[LISTO] {out_mp4} ({out_mp4.stat().st_size // 1024} KB, {total_dur:.2f} s)")


if __name__ == "__main__":
    main()
