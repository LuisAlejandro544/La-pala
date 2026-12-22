"""
Generador del atlas tipográfico anti-aliased multi-peso para "La pala".
Usa ImageMagick (`convert`) y fuentes con licencia permisiva (DejaVu Sans / Bold,
licencia Bitstream Vera / DejaVu, sin copyleft) para generar 4 pesos reales
en un único atlas RGBA8:
- title  : DejaVu Sans Bold 52 pt (títulos, encabezados y finales)
- button : DejaVu Sans Bold 40 pt (botones, badges de acción y toggles)
- normal : DejaVu Sans Book 36 pt (objetivos, diálogos y lectura cómoda)
- small  : DejaVu Sans Book 26 pt (pistas, versión, licencia y notas)

Salidas:
- assets/ui/font_atlas.png
- assets/ui/font_atlas.txt (cabecera META + filas STYLE + glifos G|style|cp|x|y|w|h|xoff|yoff|adv)
- assets/ui/FONT_LICENSE.txt
"""

from __future__ import annotations

import os
import shutil
import struct
import subprocess
import tempfile
import zlib
from typing import Dict, List, Tuple

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONT_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FONT_BOOK = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONT_LICENSE_SRC = "/usr/share/doc/fonts-dejavu-core/copyright"

CELL_PADDING = 4
ATLAS_WIDTH = 1024

# (role, font_path, point_size, line_height, baseline_ascent, space_adv)
FONT_STYLES: List[Tuple[str, str, int, int, int, int]] = [
    ("title", FONT_BOLD, 52, 66, 52, 18),
    ("button", FONT_BOLD, 40, 52, 40, 14),
    ("normal", FONT_BOOK, 36, 46, 36, 12),
    ("small", FONT_BOOK, 26, 34, 26, 9),
]

# ASCII imprimible + caracteres en español y puntuación de UI.
CHARS: List[str] = [chr(c) for c in range(32, 127)] + list(
    "¡¿ÁÉÍÓÚÜÑáéíóúüñ·—«»°…"
)


def read_rgba_file(path: str, w: int, h: int) -> bytes:
    with open(path, "rb") as f:
        data = f.read()
    expected = w * h * 4
    if len(data) != expected:
        raise ValueError(f"Tamaño RGBA inesperado {len(data)} != {expected}")
    return data


def write_png_rgba(path: str, width: int, height: int, rgba: bytes) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(rgba[y * stride : (y + 1) * stride])

    def chunk(ctype: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=9)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", ihdr))
        f.write(chunk(b"IDAT", idat))
        f.write(chunk(b"IEND", b""))


def render_glyph(
    ch: str,
    font_path: str,
    point_size: int,
    baseline_ascent: int,
    space_adv: int,
    tmp_dir: str,
) -> Tuple[int, int, int, int, int, bytes]:
    canvas_w = max(84, int(point_size * 2.15))
    canvas_h = max(72, int(point_size * 1.85))
    baseline_y = int(round(canvas_h * 0.72))
    origin_x = 12
    if ch == " ":
        return (0, 0, 0, 0, space_adv, b"")

    out_raw = os.path.join(tmp_dir, "glyph.rgba")
    escaped = ch.replace("\\", "\\\\").replace("'", "\\'")
    cmd = [
        "convert",
        "-size",
        f"{canvas_w}x{canvas_h}",
        "xc:none",
        "-font",
        font_path,
        "-pointsize",
        str(point_size),
        "-fill",
        "white",
        "-antialias",
        "-draw",
        f"text {origin_x},{baseline_y} '{escaped}'",
        "-depth",
        "8",
        f"rgba:{out_raw}",
    ]
    res = subprocess.run(cmd, capture_output=True)
    if res.returncode != 0:
        txt_file = os.path.join(tmp_dir, "ch.txt")
        with open(txt_file, "w", encoding="utf-8") as tf:
            tf.write(ch)
        cmd2 = [
            "convert",
            "-size",
            f"{canvas_w}x{canvas_h}",
            "xc:none",
            "-font",
            font_path,
            "-pointsize",
            str(point_size),
            "-fill",
            "white",
            "-antialias",
            "-annotate",
            f"+{origin_x}+{baseline_y}",
            f"@{txt_file}",
            "-depth",
            "8",
            f"rgba:{out_raw}",
        ]
        subprocess.run(cmd2, check=True)

    raw = read_rgba_file(out_raw, canvas_w, canvas_h)

    min_x, min_y = canvas_w, canvas_h
    max_x, max_y = -1, -1
    for y in range(canvas_h):
        row = y * canvas_w * 4
        for x in range(canvas_w):
            if raw[row + x * 4 + 3] > 2:
                if x < min_x:
                    min_x = x
                if x > max_x:
                    max_x = x
                if y < min_y:
                    min_y = y
                if y > max_y:
                    max_y = y

    if max_x < min_x or max_y < min_y:
        return (0, 0, 0, 0, space_adv, b"")

    bw = max_x - min_x + 1
    bh = max_y - min_y + 1
    cropped = bytearray(bw * bh * 4)
    for y in range(bh):
        src_off = ((min_y + y) * canvas_w + min_x) * 4
        dst_off = y * bw * 4
        cropped[dst_off : dst_off + bw * 4] = raw[src_off : src_off + bw * 4]

    xoff = max(-4, min_x - origin_x)
    yoff = min_y - (baseline_y - baseline_ascent)
    pad_adv = max(2, int(round(point_size * 0.085)))
    advance = bw + pad_adv
    if ch in (".", ",", ":", ";", "!", "¡", "i", "l", "I", "í", "Í", "·", "|", "'"):
        advance = max(max(7, int(round(point_size * 0.24))), bw + max(3, pad_adv))
    return (bw, bh, xoff, yoff, advance, bytes(cropped))


def main() -> None:
    for path in (FONT_BOLD, FONT_BOOK):
        if not os.path.exists(path):
            raise FileNotFoundError(f"No se encontró la fuente {path}")

    ui_dir = os.path.join(ROOT, "assets", "ui")
    os.makedirs(ui_dir, exist_ok=True)

    # Renderiza todos los pesos y los ordena por altura para compactar el shelf packing.
    all_items: List[Tuple[str, str, int, int, int, int, int, bytes]] = []
    with tempfile.TemporaryDirectory() as tmp_dir:
        for role, font_path, pt, _lh, base, sp_adv in FONT_STYLES:
            for ch in CHARS:
                bw, bh, xoff, yoff, adv, pixels = render_glyph(
                    ch, font_path, pt, base, sp_adv, tmp_dir
                )
                all_items.append((role, ch, bw, bh, xoff, yoff, adv, pixels))

    # Empaquetado por filas (shelf packing) ordenado por altura descendente.
    pack_order = sorted(
        (item for item in all_items if item[2] > 0 and item[3] > 0),
        key=lambda it: it[3],
        reverse=True,
    )
    x = CELL_PADDING
    y = CELL_PADDING
    row_h = 0
    placements: Dict[Tuple[str, str], Tuple[int, int, int, int, int, int, int, bytes]] = {}
    for role, ch, bw, bh, xoff, yoff, adv, pixels in all_items:
        if bw == 0 or bh == 0:
            placements[(role, ch)] = (0, 0, 0, 0, xoff, yoff, adv, b"")

    for role, ch, bw, bh, xoff, yoff, adv, pixels in pack_order:
        if x + bw + CELL_PADDING > ATLAS_WIDTH:
            x = CELL_PADDING
            y += row_h + CELL_PADDING
            row_h = 0
        placements[(role, ch)] = (x, y, bw, bh, xoff, yoff, adv, pixels)
        x += bw + CELL_PADDING
        if bh > row_h:
            row_h = bh

    raw_h = y + row_h + CELL_PADDING
    atlas_h = 1
    while atlas_h < raw_h:
        atlas_h *= 2

    atlas = bytearray(ATLAS_WIDTH * atlas_h * 4)
    lines = [
        "# Atlas tipográfico multi-peso anti-aliased (DejaVu Sans Bold / Book, licencia permisiva Bitstream Vera/DejaVu)",
        f"# weights=title,button,normal,small|glyphs_per_weight={len(CHARS)}|total={len(all_items)}",
        f"META|{ATLAS_WIDTH}|{atlas_h}|46|36",
    ]
    for role, _font_path, pt, lh, base, _sp_adv in FONT_STYLES:
        lines.append(f"STYLE|{role}|{lh}|{base}|{pt}")

    for role, ch, _bw, _bh, _xoff, _yoff, _adv, _pixels in all_items:
        gx, gy, bw, bh, xoff, yoff, adv, pixels = placements[(role, ch)]
        if bw > 0 and bh > 0:
            for row in range(bh):
                src_off = row * bw * 4
                dst_off = ((gy + row) * ATLAS_WIDTH + gx) * 4
                atlas[dst_off : dst_off + bw * 4] = pixels[src_off : src_off + bw * 4]
        lines.append(f"G|{role}|{ord(ch)}|{gx}|{gy}|{bw}|{bh}|{xoff}|{yoff}|{adv}")

    atlas_png = os.path.join(ui_dir, "font_atlas.png")
    atlas_txt = os.path.join(ui_dir, "font_atlas.txt")
    write_png_rgba(atlas_png, ATLAS_WIDTH, atlas_h, bytes(atlas))
    with open(atlas_txt, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")

    if os.path.exists(FONT_LICENSE_SRC):
        shutil.copyfile(FONT_LICENSE_SRC, os.path.join(ui_dir, "FONT_LICENSE.txt"))

    print(
        f"Atlas multi-peso generado: {atlas_png} ({ATLAS_WIDTH}x{atlas_h}, {len(FONT_STYLES)} pesos, {len(all_items)} glifos)"
    )


if __name__ == "__main__":
    main()
