#!/usr/bin/env python3
"""
Ensambla el Checkpoint 2 (VIDEO COMPLETO) de "La pala":
  Salida: video_edit/checkpoints/checkpoint_02_completo.mp4 (1280x720, 30 fps, H.264 + AAC)

Estructura:
  1. Checkpoint 01 intacto (Introducción con voz, logo, historia y fase v1.0)
  2. Acto I   (12.60 -> 61.50 s del crudo): 3:33 AM, setup gamer, escaleras, caja en cocina
     [CORTA 61.50 -> 78.80 s: desvío vacío al patio trasero]
  3. Acto II  (78.80 -> 108.50 s): ¡ES UNA PALA! (zoom), llamada de La Pala y 4 palas afuera
  4. Acto III (108.50 -> 125.00 s): Apagón, fuga por ventana, tropiezo y jumpscare FIRMA AQUÍ
  5. Acto IV  (125.00 -> 170.80 s): Ciudad nocturna y descubrimiento del ático secreto
     [CORTA 170.80 -> 176.59 s: barra Android y notificaciones personales]
  6. Outro    (slide_06_outro.png + voz v06_outro.mp3 + ambiente + golpe de puerta final)
"""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "video_edit" / "video_crudo" / "2026_12_24_14_35_04_1.mp4"
CP01 = ROOT / "video_edit" / "checkpoints" / "checkpoint_01_intro.mp4"
OUTRO_PNG = ROOT / "video_edit" / "assets_overlays" / "slides" / "slide_06_outro.png"
OUTRO_VO = ROOT / "video_edit" / "assets_overlays" / "voice" / "v06_outro.mp3"
AUDIO_DIR = ROOT / "assets" / "audio"
OUT_DIR = ROOT / "video_edit" / "checkpoints"
TMP_DIR = Path("/tmp/pala_cp02")

OUT_DIR.mkdir(parents=True, exist_ok=True)
TMP_DIR.mkdir(parents=True, exist_ok=True)

FPS = 30
W, H = 1280, 720
FONT_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FONT_MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"


def run(cmd):
    print(">", " ".join(str(c) for c in cmd[:10]), "...")
    subprocess.run(cmd, check=True)


def probe_dur(p: Path) -> float:
    out = subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(p)]
    ).decode().strip()
    return float(out)


def esc_dt(s: str) -> str:
    """Escapa caracteres especiales para el filtro drawtext de FFmpeg."""
    return s.replace("\\", "\\\\").replace(":", "\\:").replace("'", "\\'")


def render_gameplay_act(
    act_id: str,
    start_s: float,
    end_s: float,
    title: str,
    fade_in_s: float,
    fade_out_s: float,
    punch_zoom: tuple | None = None,
    out_mp4: Path = None,
):
    """
    Recorta un tramo del video crudo y lo compone en 1280x720:
    - Fondo cinematográfico desenfocado y oscurecido con el propio gameplay
    - Gameplay nítido centrado (1280x578) con micro-zoom opcional en momentos clave
    - Etiqueta del acto en la franja superior (nunca tapa HUD ni subtítulos)
    - Etiqueta discreta "LA PALA · v1.0" en la esquina superior derecha para tapar LOG W:1
    """
    dur = end_s - start_s
    t_esc = esc_dt(title)
    badge_end = min(3.8, max(2.0, dur - 0.5))

    # Micro-zoom opcional (ej. al revelar ¡ES UNA PALA!)
    if punch_zoom is not None:
        z0, z1, z_amt = punch_zoom
        fg_scale = (
            f"[fg_raw]scale=w='if(between(t,{z0},{z1}),1280*(1+{z_amt}*sin(PI*(t-{z0})/({z1}-{z0}))),1280)':"
            f"h='if(between(t,{z0},{z1}),578*(1+{z_amt}*sin(PI*(t-{z0})/({z1}-{z0}))),578)':eval=frame,"
            f"crop=1280:578[fg]"
        )
    else:
        fg_scale = "[fg_raw]scale=1280:578[fg]"

    vf_parts = [
        "[0:v]split=2[bg_raw][fg_raw]",
        # Fondo difuminado 16:9 para llenar sin barras negras vacías
        "[bg_raw]scale=1280:720:force_original_aspect_ratio=increase,crop=1280:720,"
        "boxblur=22:2,eq=brightness=-0.38:saturation=0.85[bg]",
        fg_scale,
        "[bg][fg]overlay=(W-w)/2:(H-h)/2[comp]",
        # Líneas finas ámbar delimitando el cuadro cinematográfico
        "[comp]drawbox=x=0:y=70:w=1280:h=2:color=0xd89c4e@0.48:t=fill,"
        "drawbox=x=0:y=649:w=1280:h=2:color=0xd89c4e@0.48:t=fill,"
        # Etiqueta discreta que cubre el botón flotante LOG W:1 (solo presente en APK Debug)
        "drawbox=x=1146:y=76:w=124:h=34:color=0x110e0c@0.94:t=fill,"
        "drawbox=x=1146:y=76:w=124:h=34:color=0xd89c4e@0.75:t=1,"
        f"drawtext=fontfile={FONT_MONO}:text='LA PALA v1.0':x=1157:y=86:fontsize=14:fontcolor=0xf4d29b,"
        # Etiqueta del acto en la franja superior (sin tapar objetivo ni subtítulos)
        f"drawbox=x=28:y=16:w=560:h=38:color=0x14100d@0.88:t=fill:enable='between(t,0.15,{badge_end:.2f})',"
        f"drawbox=x=28:y=16:w=5:h=38:color=0xe89b4a@1.0:t=fill:enable='between(t,0.15,{badge_end:.2f})',"
        f"drawtext=fontfile={FONT_BOLD}:text='{t_esc}':x=46:y=25:fontsize=19:fontcolor=0xfff4e2:"
        f"enable='between(t,0.15,{badge_end:.2f})',"
        # Etiqueta sutil inferior derecha en franja oscura
        f"drawtext=fontfile={FONT_MONO}:text='GAMEPLAY REAL · ANDROID 64 BITS':x=915:y=676:fontsize=14:fontcolor=0xcabca8@0.72",
    ]

    fades = []
    if fade_in_s > 0:
        fades.append(f"fade=t=in:st=0:d={fade_in_s:.2f}")
    if fade_out_s > 0:
        fades.append(f"fade=t=out:st={max(0, dur - fade_out_s):.2f}:d={fade_out_s:.2f}")
    if fades:
        vf_parts[-1] += "," + ",".join(fades)
    vf_parts[-1] += ",format=yuv420p[vout]"

    af_chain = "aresample=48000,aformat=channel_layouts=stereo,volume=1.35,alimiter=limit=0.95"
    if fade_in_s > 0:
        af_chain += f",afade=t=in:st=0:d={fade_in_s:.2f}"
    if fade_out_s > 0:
        af_chain += f",afade=t=out:st={max(0, dur - fade_out_s):.2f}:d={fade_out_s:.2f}"

    run([
        "ffmpeg", "-y", "-loglevel", "error",
        "-ss", f"{start_s:.3f}", "-t", f"{dur:.3f}",
        "-i", str(RAW),
        "-filter_complex", ";".join(vf_parts) + f";[0:a]{af_chain}[aout]",
        "-map", "[vout]", "-map", "[aout]",
        "-c:v", "libx264", "-preset", "medium", "-crf", "18",
        "-pix_fmt", "yuv420p", "-r", str(FPS),
        "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2",
        str(out_mp4),
    ])
    print(f"[OK] {act_id}: {start_s:.1f}s -> {end_s:.1f}s ({dur:.2f} s)")


def render_outro(out_mp4: Path):
    """Renderiza el cierre con Ken Burns suave, voz argentina, ambiente y golpe final."""
    vo_dur = probe_dur(OUTRO_VO)
    dur = vo_dur + 2.20
    frames = max(1, int(round(dur * FPS)))

    vf = (
        f"scale={W*2}:{H*2},"
        f"zoompan=z='min(1.06,1.0+0.06*on/{frames})':x='iw/2-(iw/zoom/2)':y='ih/2-(ih/zoom/2)':"
        f"d={frames}:s={W}x{H}:fps={FPS},"
        f"fade=t=in:st=0:d=0.45,fade=t=out:st={dur - 0.85:.2f}:d=0.85,"
        "format=yuv420p"
    )
    knock_ms = int(round((vo_dur + 0.55) * 1000))
    af = (
        f"[1:a]atrim=0:{dur:.3f},aresample=48000,aformat=channel_layouts=stereo,"
        f"volume=0.22,afade=t=in:st=0:d=0.5,afade=t=out:st={dur - 1.1:.2f}:d=1.1[amb];"
        f"[2:a]aresample=48000,aformat=channel_layouts=stereo,"
        f"highpass=f=85,acompressor=threshold=-18dB:ratio=3:attack=5:release=60,"
        f"volume=1.15,adelay=450|450[vo];"
        f"[3:a]atrim=0:1.4,aresample=48000,aformat=channel_layouts=stereo,"
        f"afade=t=out:st=1.0:d=0.4,volume=0.65,adelay={knock_ms}|{knock_ms}[kn];"
        f"[amb][vo][kn]amix=inputs=3:duration=first:dropout_transition=0:normalize=0,"
        f"loudnorm=I=-14:TP=-1.0:LRA=7,alimiter=limit=0.95[aout]"
    )
    run([
        "ffmpeg", "-y", "-loglevel", "error",
        "-loop", "1", "-i", str(OUTRO_PNG),
        "-stream_loop", "-1", "-i", str(AUDIO_DIR / "ambient_horror.wav"),
        "-i", str(OUTRO_VO),
        "-i", str(AUDIO_DIR / "door_knock.wav"),
        "-vf", vf,
        "-filter_complex", af,
        "-map", "0:v", "-map", "[aout]",
        "-t", f"{dur:.3f}",
        "-c:v", "libx264", "-preset", "medium", "-crf", "18",
        "-pix_fmt", "yuv420p", "-r", str(FPS),
        "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2",
        str(out_mp4),
    ])
    print(f"[OK] outro: {dur:.2f} s")
    return dur


def main():
    assert CP01.exists(), "Falta checkpoint_01_intro.mp4 — ejecuta primero Checkpoint 1."
    assert OUTRO_PNG.exists(), "Falta slide_06_outro.png — ejecuta build_outro_slide.py."
    assert OUTRO_VO.exists(), "Falta v06_outro.mp3."

    act1 = TMP_DIR / "act_01.mp4"
    act2 = TMP_DIR / "act_02.mp4"
    act3 = TMP_DIR / "act_03.mp4"
    act4 = TMP_DIR / "act_04.mp4"
    outro = TMP_DIR / "outro.mp4"

    # Cortes precisos basados en la inspección segundo a segundo del video crudo
    render_gameplay_act("act_01", 12.6,  61.5, "ACTO I · 3:33 AM — La caja misteriosa", 0.35, 0.25, out_mp4=act1)
    # Salto 61.5 -> 78.8 omite el desvío vacío al patio trasero
    render_gameplay_act("act_02", 78.8, 108.5, "ACTO II · ¡ES UNA PALA! Y LA LLAMADA", 0.25, 0.15, punch_zoom=(1.0, 3.8, 0.08), out_mp4=act2)
    render_gameplay_act("act_03", 108.5, 125.0, "ACTO III · Apagón, escape y jumpscare", 0.10, 0.20, out_mp4=act3)
    render_gameplay_act("act_04", 125.0, 170.8, "ACTO IV · La ciudad y el ático secreto", 0.25, 0.55, out_mp4=act4)
    # Corte obligatorio antes de 171.0 omite barra Android y notificaciones personales
    outro_dur = render_outro(outro)

    # Concatenar Checkpoint 1 + 4 Actos + Outro con re-encode final de audio uniforme
    parts = [CP01, act1, act2, act3, act4, outro]
    concat_list = TMP_DIR / "concat.txt"
    concat_list.write_text("\n".join(f"file '{p.resolve()}'" for p in parts) + "\n", encoding="utf-8")

    # Primero unimos stream-copy de video (ya todos son 1280x720 30fps libx264 yuv420p) y re-encode de audio limpio
    out_mp4 = OUT_DIR / "checkpoint_02_completo.mp4"
    run([
        "ffmpeg", "-y", "-loglevel", "error",
        "-f", "concat", "-safe", "0", "-i", str(concat_list),
        "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuv420p", "-r", str(FPS),
        "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2",
        "-af", "loudnorm=I=-14:TP=-1.0:LRA=8",
        "-movflags", "+faststart",
        str(out_mp4),
    ])

    cp01_dur = probe_dur(CP01)
    total_dur = probe_dur(out_mp4)
    meta = {
        "checkpoint": "02_completo",
        "file": str(out_mp4.relative_to(ROOT)),
        "includes_checkpoint_01": True,
        "width": W,
        "height": H,
        "fps": FPS,
        "duration_s": round(total_dur, 3),
        "segments": [
            {"id": "checkpoint_01_intro", "duration_s": round(cp01_dur, 3)},
            {"id": "act_01_caja", "raw_range_s": [12.6, 61.5], "duration_s": round(61.5 - 12.6, 3)},
            {"id": "act_02_pala_llamada", "raw_range_s": [78.8, 108.5], "duration_s": round(108.5 - 78.8, 3)},
            {"id": "act_03_apagon_jumpscare", "raw_range_s": [108.5, 125.0], "duration_s": round(125.0 - 108.5, 3)},
            {"id": "act_04_ciudad_atico", "raw_range_s": [125.0, 170.8], "duration_s": round(170.8 - 125.0, 3)},
            {"id": "outro", "duration_s": round(outro_dur, 3)},
        ],
        "cut_sections_raw_s": [
            {"range": [0.0, 12.6], "reason": "Menú inicio/ajustes/filtros (reemplazado por Intro Checkpoint 1)"},
            {"range": [61.5, 78.8], "reason": "Desvío vacío al patio trasero antes de abrir la caja"},
            {"range": [170.8, 176.59], "reason": "Barra Android y notificaciones personales"},
        ],
    }
    (OUT_DIR / "checkpoint_02_completo.json").write_text(
        json.dumps(meta, indent=2, ensure_ascii=False), encoding="utf-8"
    )
    print(f"[LISTO] {out_mp4} ({out_mp4.stat().st_size // (1024*1024)} MB, {total_dur:.2f} s)")


if __name__ == "__main__":
    main()
