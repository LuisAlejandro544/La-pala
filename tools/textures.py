"""
Generador procedural de texturas PNG (sin dependencias externas) para todos los
modelos 3D: cartón corrugado, metal forjado, madera barnizada, etiqueta genérica
de advertencia, folleto interior sin marcas, pisos y paredes de la casa.

IMPORTANTE: Ninguna textura incluye nombres o logotipos protegidos por derechos de autor.
"""

from __future__ import annotations

import math
import os
import struct
import zlib
from typing import Callable, Dict, Tuple

RGBA = Tuple[int, int, int, int]


def clamp8(v: float) -> int:
    if v <= 0.0:
        return 0
    if v >= 255.0:
        return 255
    return int(v)


def hash2(x: int, y: int, seed: int = 13) -> float:
    n = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def value_noise(x: float, y: float, seed: int = 13) -> float:
    ix, iy = math.floor(x), math.floor(y)
    fx, fy = x - ix, y - iy
    ux = fx * fx * (3.0 - 2.0 * fx)
    uy = fy * fy * (3.0 - 2.0 * fy)
    a = hash2(ix, iy, seed)
    b = hash2(ix + 1, iy, seed)
    c = hash2(ix, iy + 1, seed)
    d = hash2(ix + 1, iy + 1, seed)
    return a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy


def fbm(x: float, y: float, octaves: int = 3, seed: int = 7) -> float:
    total = 0.0
    amp = 0.5
    freq = 1.0
    norm = 0.0
    for i in range(octaves):
        total += value_noise(x * freq, y * freq, seed + i * 31) * amp
        norm += amp
        amp *= 0.5
        freq *= 2.02
    return total / norm


def write_png(path: str, width: int, height: int, pixel_fn: Callable[[int, int], RGBA]) -> str:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filtro PNG: None
        for x in range(width):
            r, g, b, a = pixel_fn(x, y)
            raw.extend((r, g, b, a))

    def chunk(ctype: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=6)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", ihdr))
        f.write(chunk(b"IDAT", idat))
        f.write(chunk(b"IEND", b""))
    return path


def generate_all_textures(tex_dir: str) -> Dict[str, str]:
    """Genera todas las texturas PBR base en assets/textures y devuelve sus rutas."""
    os.makedirs(tex_dir, exist_ok=True)
    paths: Dict[str, str] = {}

    # 1. Cartón corrugado exterior (kraft cálido más profundo, fiel a la referencia)
    def cardboard_outer(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        flute = 0.5 + 0.5 * math.sin(v * math.tau * 42.0)
        grain = fbm(u * 28.0, v * 10.0, 3, seed=11)
        speck = (hash2(x, y, 5) - 0.5) * 14.0
        r = 176 + (grain - 0.5) * 28 + (flute - 0.5) * 8 + speck
        g = 122 + (grain - 0.5) * 22 + (flute - 0.5) * 6 + speck * 0.8
        b = 78 + (grain - 0.5) * 18 + (flute - 0.5) * 5 + speck * 0.6
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["cardboard_outer"] = write_png(os.path.join(tex_dir, "cardboard_outer.png"), 256, 256, cardboard_outer)

    # 2. Cartón corrugado con cinta de embalar vertical (cara frontal/superior caja cerrada)
    def cardboard_taped(x: int, y: int) -> RGBA:
        r, g, b, a = cardboard_outer(x, y)
        u, v = x / 256.0, y / 256.0
        # Cinta adhesiva ámbar translúcida en el centro
        if 0.42 < u < 0.58:
            sheen = 8.0 * math.sin(v * 25.0 + u * 6.0)
            r = clamp8(r * 0.85 + 32 + sheen)
            g = clamp8(g * 0.83 + 22 + sheen * 0.8)
            b = clamp8(b * 0.70 + 6)
            if abs(u - 0.42) < 0.008 or abs(u - 0.58) < 0.008:
                r, g, b = clamp8(r - 26), clamp8(g - 20), clamp8(b - 14)
        # Costura central sutil
        if abs(u - 0.5) < 0.005:
            r, g, b = clamp8(r * 0.58), clamp8(g * 0.58), clamp8(b * 0.58)
        # Sello genérico de manejo (dos flechas hacia arriba en esquina inferior derecha)
        if 0.72 < u < 0.88 and 0.72 < v < 0.86:
            in_left_arrow = (abs(u - 0.77) < 0.009 and v > 0.75 and v < 0.84) or (0.74 < v < 0.78 and abs(u - 0.77) < (v - 0.735) * 0.65)
            in_right_arrow = (abs(u - 0.83) < 0.009 and v > 0.75 and v < 0.84) or (0.74 < v < 0.78 and abs(u - 0.83) < (v - 0.735) * 0.65)
            in_bar = 0.842 < v < 0.858 and 0.73 < u < 0.87
            if in_left_arrow or in_right_arrow or in_bar:
                return (54, 34, 22, 255)
        return (r, g, b, a)

    paths["cardboard_taped"] = write_png(os.path.join(tex_dir, "cardboard_taped.png"), 256, 256, cardboard_taped)

    # 3. Cartón corrugado interior (más oscuro por sombra de cavidad)
    def cardboard_inner(x: int, y: int) -> RGBA:
        r, g, b, _ = cardboard_outer(x, y)
        return (clamp8(r * 0.62), clamp8(g * 0.58), clamp8(b * 0.54), 255)

    paths["cardboard_inner"] = write_png(os.path.join(tex_dir, "cardboard_inner.png"), 256, 256, cardboard_inner)

    # 4. Borde corrugado (onda sinusoidal visible en el grosor de las solapas)
    def cardboard_edge(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 64.0
        wave = 0.5 + 0.5 * math.sin(u * math.tau * 24.0)
        dist = abs(v - (0.2 + 0.6 * wave))
        liner = v < 0.14 or v > 0.86
        if liner:
            return (176, 128, 86, 255)
        if dist < 0.14:
            return (156, 108, 70, 255)
        return (72, 48, 30, 255)

    paths["cardboard_edge"] = write_png(os.path.join(tex_dir, "cardboard_edge.png"), 128, 64, cardboard_edge)

    # 5. Folleto genérico rojo/crema dentro de la caja abierta (sin marca registrada)
    def box_flyer(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        # Mitad superior / derecha rojo intenso con líneas gráficas; esquina crema doblada
        if (u + (1.0 - v)) < 0.68:
            # esquina de papel blanco/crema doblado como en la referencia
            shade = 236 - int((0.68 - (u + (1.0 - v))) * 28)
            return (clamp8(shade), clamp8(shade - 2), clamp8(shade - 6), 255)
        # Borde oscuro
        if u > 0.94 or v < 0.05:
            return (28, 22, 22, 255)
        grad = 1.0 - 0.25 * u
        r, g, b = clamp8(212 * grad), clamp8(34 * grad), clamp8(28 * grad)
        # Líneas informativas genéricas en blanco
        for ly in (0.36, 0.43, 0.50, 0.57, 0.64):
            if abs(v - ly) < 0.011 and 0.14 < u < 0.48:
                r, g, b = 246, 232, 224
        # Icono circular de exclamación genérico (sin logos de marcas)
        dx, dy = u - 0.66, v - 0.34
        d = math.sqrt(dx * dx + dy * dy)
        if 0.09 < d < 0.115:
            return (248, 240, 232, 255)
        if d < 0.09:
            if abs(dx) < 0.018 and -0.055 < dy < 0.022:
                return (248, 240, 232, 255)
            if abs(dx) < 0.020 and 0.036 < dy < 0.064:
                return (248, 240, 232, 255)
        return (r, g, b, 255)

    paths["box_flyer"] = write_png(os.path.join(tex_dir, "box_flyer.png"), 256, 256, box_flyer)

    # 5b. Etiqueta blanca genérica de envío (código de barras ficticio, sin marcas)
    def shipping_label(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        if u < 0.04 or u > 0.96 or v < 0.04 or v > 0.96:
            return (160, 152, 140, 255)
        # Líneas de dirección genéricas arriba
        for ly, wmax in ((0.18, 0.65), (0.27, 0.52), (0.36, 0.72)):
            if abs(v - ly) < 0.018 and 0.12 < u < wmax:
                return (58, 58, 62, 255)
        # Código de barras genérico abajo
        if 0.56 < v < 0.86 and 0.12 < u < 0.88:
            bar = int(u * 48)
            if hash2(bar, 3, 91) > 0.42:
                return (24, 24, 26, 255)
        return (236, 232, 224, 255)

    paths["shipping_label"] = write_png(os.path.join(tex_dir, "shipping_label.png"), 128, 128, shipping_label)

    # 6. Metal forjado negro satinado para la hoja, cuello y empuñadura D de la pala
    def forged_steel(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        brush = fbm(u * 6.0, v * 46.0, 3, seed=29)
        hammer = fbm(u * 14.0, v * 14.0, 2, seed=41)
        val = 14 + brush * 12 + (hammer - 0.5) * 6
        return (clamp8(val), clamp8(val + 1), clamp8(val + 3), 255)

    paths["forged_steel"] = write_png(os.path.join(tex_dir, "forged_steel.png"), 256, 256, forged_steel)

    # 7. Hoja de pala con calcomanía amarilla genérica en el lateral (SIN marca comercial)
    def spade_blade(x: int, y: int) -> RGBA:
        r, g, b, _ = forged_steel(x, y)
        u, v = x / 256.0, y / 256.0
        # Calcomanía desplazada al flanco superior izquierdo (u=0.25) para que la nervadura central NO la tape
        dx, dy = u - 0.25, v - 0.44
        d = math.sqrt(dx * dx + dy * dy)
        if d < 0.088:
            if d > 0.075:
                return (26, 28, 22, 255)
            # Triángulo de advertencia
            if -0.044 < dy < 0.040:
                half_w = (dy + 0.044) * 0.64
                if abs(dx) < half_w:
                    if abs(dx) < 0.0085 and -0.015 < dy < 0.018:
                        return (226, 206, 48, 255)
                    if abs(dx) < 0.0095 and 0.023 < dy < 0.034:
                        return (226, 206, 48, 255)
                    return (22, 24, 18, 255)
            return (224, 204, 54, 255)
        return (r, g, b, 255)

    paths["spade_blade"] = write_png(os.path.join(tex_dir, "spade_blade.png"), 256, 256, spade_blade)

    # 8. Madera barnizada cálida (mango de la pala, color miel/ocre fiel a la referencia)
    def handle_wood(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        warp = fbm(u * 6.0, v * 3.0, 2, seed=53) * 0.45
        rings = 0.5 + 0.5 * math.sin((u * 10.0 + warp * 5.0) * math.tau)
        fine = fbm(u * 40.0, v * 6.0, 2, seed=67)
        r = 198 + (rings - 0.5) * 28 + (fine - 0.5) * 14
        g = 128 + (rings - 0.5) * 22 + (fine - 0.5) * 10
        b = 70 + (rings - 0.5) * 14 + (fine - 0.5) * 8
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["handle_wood"] = write_png(os.path.join(tex_dir, "handle_wood.png"), 256, 256, handle_wood)

    # 9. Piso de tablones de roble (dormitorio y pasillo)
    def floor_wood(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        plank_h = 0.25
        row = int(v / plank_h)
        local_v = (v % plank_h) / plank_h
        offset = (row % 2) * 0.5
        plank_u = (u + offset) % 1.0
        tint = hash2(row, int((u + offset) * 2.0), 71) - 0.5
        grain = fbm(plank_u * 6.0 + row * 1.7, local_v * 24.0, 3, seed=79)
        seam = local_v < 0.035 or local_v > 0.965 or plank_u < 0.014 or plank_u > 0.986
        if seam:
            return (74, 50, 32, 255)
        r = 152 + tint * 24 + (grain - 0.5) * 26
        g = 110 + tint * 18 + (grain - 0.5) * 20
        b = 72 + tint * 12 + (grain - 0.5) * 14
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["floor_wood"] = write_png(os.path.join(tex_dir, "floor_wood.png"), 256, 256, floor_wood)

    # 10. Baldosas ajedrezadas crema / terracota (cocina)
    def floor_kitchen_tile(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        gx, gy = int(u * 4), int(v * 4)
        lu, lv = (u * 4) % 1.0, (v * 4) % 1.0
        if lu < 0.04 or lu > 0.96 or lv < 0.04 or lv > 0.96:
            return (112, 102, 92, 255)
        n = (fbm(u * 14.0, v * 14.0, 2, seed=97) - 0.5) * 14.0
        if (gx + gy) % 2 == 0:
            return (clamp8(224 + n), clamp8(216 + n), clamp8(200 + n), 255)
        return (clamp8(158 + n), clamp8(94 + n * 0.7), clamp8(72 + n * 0.6), 255)

    paths["floor_kitchen_tile"] = write_png(os.path.join(tex_dir, "floor_kitchen_tile.png"), 256, 256, floor_kitchen_tile)

    # 11. Pared de yeso cálido con textura suave
    def wall_plaster(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        n = (fbm(u * 10.0, v * 10.0, 3, seed=101) - 0.5) * 12.0
        return (clamp8(196 + n), clamp8(186 + n), clamp8(168 + n), 255)

    paths["wall_plaster"] = write_png(os.path.join(tex_dir, "wall_plaster.png"), 256, 256, wall_plaster)

    # 12. Pared de cocina (salpicadero azulejo verde salvia/crema)
    def wall_kitchen(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        if v < 0.45:
            gx, gy = u * 8.0, v * 14.0
            lu, lv = gx % 1.0, gy % 1.0
            if lu < 0.05 or lv < 0.07:
                return (142, 140, 132, 255)
            n = (hash2(int(gx), int(gy), 113) - 0.5) * 10.0
            return (clamp8(152 + n), clamp8(178 + n), clamp8(162 + n), 255)
        n = (fbm(u * 10.0, v * 10.0, 2, seed=127) - 0.5) * 10.0
        return (clamp8(198 + n), clamp8(192 + n), clamp8(176 + n), 255)

    paths["wall_kitchen"] = write_png(os.path.join(tex_dir, "wall_kitchen.png"), 256, 256, wall_kitchen)

    # 13. Madera nogal oscura (muebles, puertas, mesada de cocina)
    def walnut_wood(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        warp = fbm(u * 5.0, v * 4.0, 2, seed=131)
        gline = 0.5 + 0.5 * math.sin((u * 14.0 + warp * 4.0) * math.tau)
        return (
            clamp8(92 + (gline - 0.5) * 20),
            clamp8(62 + (gline - 0.5) * 14),
            clamp8(40 + (gline - 0.5) * 10),
            255,
        )

    paths["walnut_wood"] = write_png(os.path.join(tex_dir, "walnut_wood.png"), 256, 256, walnut_wood)

    # 14. Manta azul marino / tejido para la cama
    def blanket_fabric(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        weave = ((x + y) % 4 < 2) * 8.0
        n = (fbm(u * 12.0, v * 12.0, 2, seed=149) - 0.5) * 14.0
        return (clamp8(52 + n + weave), clamp8(76 + n + weave), clamp8(116 + n + weave), 255)

    paths["blanket_fabric"] = write_png(os.path.join(tex_dir, "blanket_fabric.png"), 128, 128, blanket_fabric)

    # 15. Felpudo de fibra de coco en la entrada
    def doormat(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 128.0
        n = (hash2(x, y, 163) - 0.5) * 28.0
        border = u < 0.06 or u > 0.94 or v < 0.11 or v > 0.89
        if border:
            return (clamp8(68 + n * 0.4), clamp8(46 + n * 0.4), clamp8(30 + n * 0.4), 255)
        return (clamp8(152 + n), clamp8(112 + n * 0.8), clamp8(68 + n * 0.6), 255)

    paths["doormat"] = write_png(os.path.join(tex_dir, "doormat.png"), 256, 128, doormat)

    # 16. Cuadro decorativo de pasillo (silueta minimalista de montaña/sol)
    def wall_art(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        if u < 0.08 or u > 0.92 or v < 0.08 or v > 0.92:
            return (242, 236, 224, 255)
        # Cielo degradado cálido
        r = 224 - int(v * 65)
        g = 176 - int(v * 48)
        b = 128 + int(v * 10)
        # Sol
        if (u - 0.62) ** 2 + (v - 0.34) ** 2 < 0.016:
            return (248, 224, 152, 255)
        # Montaña
        ridge = 0.68 - 0.24 * math.exp(-((u - 0.36) * 5.2) ** 2) - 0.17 * math.exp(-((u - 0.72) * 4.5) ** 2)
        if v > ridge:
            return (64, 78, 86, 255)
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["wall_art"] = write_png(os.path.join(tex_dir, "wall_art.png"), 128, 128, wall_art)

    # 17. Encimera cálida de granito/cuarzo gris claro para la cocina
    def countertop(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        n = (fbm(u * 18.0, v * 18.0, 3, seed=179) - 0.5) * 24.0
        sp = (hash2(x, y, 181) - 0.5) * 24.0
        val = 178 + n + sp * 0.6
        return (clamp8(val), clamp8(val - 4), clamp8(val - 10), 255)

    paths["countertop"] = write_png(os.path.join(tex_dir, "countertop.png"), 128, 128, countertop)

    return paths
