"""
Generador de mapas PBR complementarios (Normal Map en espacio tangente +
Metallic/Roughness empaquetado estándar glTF 2.0: G=roughness, B=metallic)
en Python puro (sin dependencias externas) a partir de las texturas albedo
generadas por `tools/textures.py`.
"""

from __future__ import annotations

import math
import os
import struct
import zlib
from typing import Dict, List, Tuple


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def read_png_rgba(path: str) -> Tuple[int, int, bytes]:
    """Lector PNG ligero para imágenes RGBA8/RGB8 no entrelazadas."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"PNG inválido: {path}")
    pos = 8
    w = h = 0
    color_type = 6
    idat = bytearray()
    while pos < len(data):
        length = struct.unpack_from(">I", data, pos)[0]
        ctype = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            w, h, bit_depth, color_type, comp, flt, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
            if bit_depth != 8 or interlace != 0:
                raise ValueError(f"Formato PNG no soportado en {path}")
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break

    bpp = 4 if color_type == 6 else 3
    raw = zlib.decompress(bytes(idat))
    stride = w * bpp
    out = bytearray(w * h * 4)
    prev = bytearray(stride)
    cur = bytearray(stride)
    rpos = 0
    for y in range(h):
        ftype = raw[rpos]
        rpos += 1
        row_src = raw[rpos : rpos + stride]
        rpos += stride
        if ftype == 0:
            cur[:] = row_src
        elif ftype == 1:
            for i in range(stride):
                left = cur[i - bpp] if i >= bpp else 0
                cur[i] = (row_src[i] + left) & 0xFF
        elif ftype == 2:
            for i in range(stride):
                cur[i] = (row_src[i] + prev[i]) & 0xFF
        elif ftype == 3:
            for i in range(stride):
                left = cur[i - bpp] if i >= bpp else 0
                cur[i] = (row_src[i] + ((left + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:
            for i in range(stride):
                left = cur[i - bpp] if i >= bpp else 0
                up = prev[i]
                up_left = prev[i - bpp] if i >= bpp else 0
                cur[i] = (row_src[i] + _paeth(left, up, up_left)) & 0xFF
        prev[:] = cur
        dst = y * w * 4
        if bpp == 4:
            out[dst : dst + w * 4] = cur
        else:
            for x in range(w):
                out[dst + x * 4] = cur[x * 3]
                out[dst + x * 4 + 1] = cur[x * 3 + 1]
                out[dst + x * 4 + 2] = cur[x * 3 + 2]
                out[dst + x * 4 + 3] = 255
    return w, h, bytes(out)


def _write_png_bytes(path: str, w: int, h: int, rgba: bytes) -> str:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    stride = w * 4
    raw = bytearray()
    for y in range(h):
        raw.append(0)
        raw.extend(rgba[y * stride : (y + 1) * stride])

    def chunk(ctype: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(ctype + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + ctype + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=6)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", ihdr))
        f.write(chunk(b"IDAT", idat))
        f.write(chunk(b"IEND", b""))
    return path


def _clamp8(v: float) -> int:
    if v <= 0.0:
        return 0
    if v >= 255.0:
        return 255
    return int(v)


def _downsample_luma(w: int, h: int, rgba: bytes, max_dim: int = 256) -> Tuple[int, int, List[float]]:
    step = 1
    while max(w // step, h // step) > max_dim:
        step *= 2
    nw = max(1, w // step)
    nh = max(1, h // step)
    luma = [0.0] * (nw * nh)
    for y in range(nh):
        sy = min(h - 1, y * step)
        row = sy * w * 4
        dst_row = y * nw
        for x in range(nw):
            sx = min(w - 1, x * step)
            i = row + sx * 4
            luma[dst_row + x] = (
                0.2126 * rgba[i] + 0.7152 * rgba[i + 1] + 0.0722 * rgba[i + 2]
            ) / 255.0
    return nw, nh, luma


# Perfil físico por textura: (fuerza_relieve, roughness_min, roughness_max, metallic_base, charcos)
MATERIAL_PROFILES: Dict[str, Tuple[float, float, float, float, bool]] = {
    "brick_wall": (4.6, 0.72, 0.96, 0.0, False),
    "wall_plaster": (2.2, 0.78, 0.95, 0.0, False),
    "wall_kitchen": (2.0, 0.42, 0.78, 0.0, False),
    "floor_wood": (3.2, 0.28, 0.62, 0.0, False),
    "floor_kitchen_tile": (3.4, 0.14, 0.72, 0.0, False),
    "walnut_wood": (2.6, 0.30, 0.60, 0.0, False),
    "handle_wood": (2.8, 0.45, 0.78, 0.0, False),
    "fence_wood": (3.8, 0.68, 0.94, 0.0, False),
    "countertop": (2.1, 0.18, 0.46, 0.0, False),
    "patio_concrete": (3.6, 0.56, 0.92, 0.0, False),
    "sidewalk_concrete": (3.4, 0.54, 0.92, 0.0, False),
    "asphalt_road": (4.2, 0.22, 0.92, 0.0, True),
    "forged_steel": (3.0, 0.18, 0.48, 0.92, False),
    "spade_blade": (3.4, 0.20, 0.55, 0.88, False),
    "shop_shutter": (5.2, 0.28, 0.62, 0.78, False),
    "cardboard_outer": (2.8, 0.76, 0.95, 0.0, False),
    "cardboard_inner": (2.6, 0.80, 0.96, 0.0, False),
    "cardboard_taped": (2.5, 0.22, 0.92, 0.0, False),
    "cardboard_edge": (3.0, 0.84, 0.98, 0.0, False),
    "blanket_fabric": (3.6, 0.84, 0.98, 0.0, False),
    "doormat": (4.4, 0.86, 0.99, 0.0, False),
    "stool_top": (2.2, 0.34, 0.62, 0.0, False),
    "shelf_goods": (2.4, 0.32, 0.72, 0.15, False),
    "pc_vent_mesh": (4.2, 0.30, 0.62, 0.75, False),
    "pc_rear_vent": (4.0, 0.32, 0.64, 0.75, False),
    "pc_rad_side": (3.8, 0.28, 0.55, 0.82, False),
    "pc_mobo": (2.8, 0.26, 0.64, 0.35, False),
    "pc_keyboard": (3.0, 0.30, 0.62, 0.12, False),
    "phone_back": (1.4, 0.12, 0.28, 0.30, False),
    "butcher_tile": (2.8, 0.18, 0.56, 0.0, False),
    "butcher_counter": (2.0, 0.12, 0.42, 0.45, False),
    "radio_wood": (2.8, 0.26, 0.58, 0.0, False),
}


def _wet_puddle_mask(x: int, y: int, w: int, h: int) -> float:
    u = x / max(1, w)
    v = y / max(1, h)
    wave = (
        math.sin(u * math.tau * 2.0 + 0.7) * math.cos(v * math.tau * 2.0 - 0.4)
        + 0.55 * math.sin((u + v) * math.tau * 3.0)
        + 0.35 * math.cos((u * 2.0 - v * 3.0) * math.tau)
    )
    # Máscara suave en [0..1] donde > 0.45 se forman charcos brillantes de madrugada
    t = max(0.0, min(1.0, (wave - 0.18) / 0.72))
    return t * t * (3.0 - 2.0 * t)


def generate_pbr_companion_maps(
    tex_dir: str, albedo_paths: Dict[str, str]
) -> Tuple[Dict[str, str], Dict[str, str]]:
    """
    Genera normal maps (`*_n.png`) y metallic-roughness maps (`*_mr.png`)
    para los materiales con relieve definido. Devuelve `(normal_map, mr_map)`.
    """
    normals: Dict[str, str] = {}
    mr_maps: Dict[str, str] = {}

    for key, profile in MATERIAL_PROFILES.items():
        albedo_path = albedo_paths.get(key)
        if not albedo_path or not os.path.exists(albedo_path):
            continue
        strength, r_min, r_max, metallic, puddles = profile
        w, h, rgba = read_png_rgba(albedo_path)
        nw, nh, luma = _downsample_luma(w, h, rgba, max_dim=256)

        n_bytes = bytearray(nw * nh * 4)
        mr_bytes = bytearray(nw * nh * 4)

        for y in range(nh):
            ym = (y - 1) % nh
            yp = (y + 1) % nh
            for x in range(nw):
                xm = (x - 1) % nw
                xp = (x + 1) % nw

                # Gradiente Sobel toroidal (sin costuras en texturas tileables)
                tl = luma[ym * nw + xm]
                tc = luma[ym * nw + x]
                tr = luma[ym * nw + xp]
                ml = luma[y * nw + xm]
                mc = luma[y * nw + x]
                mr = luma[y * nw + xp]
                bl = luma[yp * nw + xm]
                bc = luma[yp * nw + x]
                br = luma[yp * nw + xp]

                gx = (tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl)
                gy = (bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr)

                puddle = _wet_puddle_mask(x, y, nw, nh) if puddles else 0.0
                local_strength = strength * (1.0 - 0.85 * puddle)

                nx = -gx * local_strength
                ny = gy * local_strength
                nz = 1.0
                inv_len = 1.0 / math.sqrt(nx * nx + ny * ny + nz * nz)
                nx *= inv_len
                ny *= inv_len
                nz *= inv_len

                idx = (y * nw + x) * 4
                n_bytes[idx] = _clamp8((nx * 0.5 + 0.5) * 255.0)
                n_bytes[idx + 1] = _clamp8((ny * 0.5 + 0.5) * 255.0)
                n_bytes[idx + 2] = _clamp8((nz * 0.5 + 0.5) * 255.0)
                n_bytes[idx + 3] = 255

                # Zonas oscuras (juntas/poros) más rugosas; crestas ligeramente más pulidas.
                rough = r_max - (r_max - r_min) * mc
                if puddles:
                    rough = rough * (1.0 - puddle) + 0.09 * puddle
                metal_val = metallic * (0.75 + 0.25 * mc)
                if key == "cardboard_taped":
                    # La cinta transparente vertical en el centro del cartón brilla mucho más
                    u = x / max(1, nw)
                    if 0.42 < u < 0.58:
                        rough = 0.20
                mr_bytes[idx] = 255
                mr_bytes[idx + 1] = _clamp8(rough * 255.0)
                mr_bytes[idx + 2] = _clamp8(metal_val * 255.0)
                mr_bytes[idx + 3] = 255

        n_path = os.path.join(tex_dir, f"{key}_n.png")
        mr_path = os.path.join(tex_dir, f"{key}_mr.png")
        _write_png_bytes(n_path, nw, nh, bytes(n_bytes))
        _write_png_bytes(mr_path, nw, nh, bytes(mr_bytes))
        normals[key] = n_path
        mr_maps[key] = mr_path

    return normals, mr_maps


def attach_pbr_maps(
    model,
    albedo_paths: Dict[str, str],
    normal_paths: Dict[str, str],
    mr_paths: Dict[str, str],
) -> None:
    """Asocia mapas `_n.png` y `_mr.png` a cada material cuyo albedo coincida."""
    inv_albedo = {os.path.normpath(p): k for k, p in albedo_paths.items()}
    for mat in model.materials.values():
        if not mat.texture_path:
            continue
        key = inv_albedo.get(os.path.normpath(mat.texture_path))
        if not key:
            continue
        if key in normal_paths:
            mat.normal_path = normal_paths[key]
        if key in mr_paths:
            mat.mr_path = mr_paths[key]
