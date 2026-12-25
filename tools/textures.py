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

    # Helper para dibujar texto pixel 5x7 nítido directamente en texturas procedurales
    _FONT5X7 = {
        "A": ["01110","10001","10001","11111","10001","10001","10001"],
        "B": ["11110","10001","10001","11110","10001","10001","11110"],
        "C": ["01110","10001","10000","10000","10000","10001","01110"],
        "D": ["11110","10001","10001","10001","10001","10001","11110"],
        "E": ["11111","10000","10000","11110","10000","10000","11111"],
        "F": ["11111","10000","10000","11110","10000","10000","10000"],
        "G": ["01110","10001","10000","10111","10001","10001","01110"],
        "H": ["10001","10001","10001","11111","10001","10001","10001"],
        "I": ["01110","00100","00100","00100","00100","00100","01110"],
        "J": ["00111","00010","00010","00010","10010","10010","01100"],
        "K": ["10001","10010","10100","11000","10100","10010","10001"],
        "L": ["10000","10000","10000","10000","10000","10000","11111"],
        "M": ["10001","11011","10101","10101","10001","10001","10001"],
        "N": ["10001","11001","10101","10011","10001","10001","10001"],
        "O": ["01110","10001","10001","10001","10001","10001","01110"],
        "P": ["11110","10001","10001","11110","10000","10000","10000"],
        "Q": ["01110","10001","10001","10001","10101","10010","01101"],
        "R": ["11110","10001","10001","11110","10100","10010","10001"],
        "S": ["01111","10000","10000","01110","00001","00001","11110"],
        "T": ["11111","00100","00100","00100","00100","00100","00100"],
        "U": ["10001","10001","10001","10001","10001","10001","01110"],
        "V": ["10001","10001","10001","10001","10001","01010","00100"],
        "W": ["10001","10001","10001","10101","10101","11011","10001"],
        "X": ["10001","10001","01010","00100","01010","10001","10001"],
        "Y": ["10001","10001","01010","00100","00100","00100","00100"],
        "Z": ["11111","00001","00010","00100","01000","10000","11111"],
        "0": ["01110","10001","10011","10101","11001","10001","01110"],
        "1": ["00100","01100","00100","00100","00100","00100","01110"],
        "2": ["01110","10001","00001","00110","01000","10000","11111"],
        "3": ["11110","00001","00001","01110","00001","00001","11110"],
        "4": ["00010","00110","01010","10010","11111","00010","00010"],
        "5": ["11111","10000","11110","00001","00001","10001","01110"],
        "6": ["01110","10000","11110","10001","10001","10001","01110"],
        "7": ["11111","00001","00010","00100","01000","01000","01000"],
        "8": ["01110","10001","10001","01110","10001","10001","01110"],
        "9": ["01110","10001","10001","01111","00001","00010","01100"],
        ":": ["00000","00100","00100","00000","00100","00100","00000"],
        "!": ["00100","00100","00100","00100","00100","00000","00100"],
        "?": ["01110","10001","00001","00110","00100","00000","00100"],
        ">": ["10000","01000","00100","00010","00100","01000","10000"],
        "@": ["01110","10001","10111","10101","10111","10000","01110"],
        "_": ["00000","00000","00000","00000","00000","00000","11111"],
        "-": ["00000","00000","00000","11111","00000","00000","00000"],
        " ": ["00000","00000","00000","00000","00000","00000","00000"],
    }

    def blit_text(buf: list, w: int, h: int, text: str, x0: int, y0: int, color: RGBA, scale: int = 1) -> None:
        cx = x0
        for ch in text.upper():
            glyph = _FONT5X7.get(ch, _FONT5X7[" "])
            for ry, row in enumerate(glyph):
                for rx, bit in enumerate(row):
                    if bit == "1":
                        for sy in range(scale):
                            for sx in range(scale):
                                px, py = cx + rx * scale + sx, y0 + ry * scale + sy
                                if 0 <= px < w and 0 <= py < h:
                                    buf[py * w + px] = color
            cx += 6 * scale

    # 18. Reloj digital de mesa de noche marcando 3:33 AM en rojo brillante
    def clock_333(x: int, y: int) -> RGBA:
        return (10, 6, 8, 255)

    def make_clock_333() -> str:
        w, h = 256, 128
        buf = [(10, 5, 7, 255)] * (w * h)
        # Borde interior sutil
        for x in range(w):
            for yy in (0, 1, 2, h - 3, h - 2, h - 1):
                buf[yy * w + x] = (28, 12, 16, 255)
        for y in range(h):
            for xx in (0, 1, 2, w - 3, w - 2, w - 1):
                buf[y * w + xx] = (28, 12, 16, 255)

        def draw_seg(x0: int, y0: int, x1: int, y1: int) -> None:
            for py in range(max(0, y0 - 4), min(h, y1 + 5)):
                for px in range(max(0, x0 - 4), min(w, x1 + 5)):
                    in_core = x0 <= px <= x1 and y0 <= py <= y1
                    if in_core:
                        buf[py * w + px] = (255, 42, 36, 255)
                    else:
                        # Halo rojo suave
                        dx = max(x0 - px, 0, px - x1)
                        dy = max(y0 - py, 0, py - y1)
                        d = math.sqrt(dx * dx + dy * dy)
                        if d < 4.5:
                            g = (1.0 - d / 4.5) * 0.65
                            pr, pg, pb, _ = buf[py * w + px]
                            buf[py * w + px] = (clamp8(pr + 255 * g), clamp8(pg + 22 * g), clamp8(pb + 18 * g), 255)

        def draw_digit_3(ox: int, oy: int) -> None:
            draw_seg(ox + 6, oy + 0, ox + 36, oy + 6)    # top
            draw_seg(ox + 32, oy + 6, ox + 38, oy + 32)  # top-right
            draw_seg(ox + 8, oy + 32, ox + 36, oy + 38)  # mid
            draw_seg(ox + 32, oy + 38, ox + 38, oy + 64) # bot-right
            draw_seg(ox + 6, oy + 64, ox + 36, oy + 70)  # bot

        draw_digit_3(32, 28)
        # Dos puntos ':'
        draw_seg(86, 44, 94, 52)
        draw_seg(86, 72, 94, 80)
        draw_digit_3(110, 28)
        draw_digit_3(162, 28)
        # Indicador "AM" pequeño en rojo
        blit_text(buf, w, h, "AM", 214, 34, (255, 68, 52, 255), scale=2)
        # Indicador alarma encendida
        draw_seg(16, 26, 22, 32)
        return write_png(os.path.join(tex_dir, "clock_333.png"), w, h, lambda x, y: buf[y * w + x])

    paths["clock_333"] = make_clock_333()

    # 19. Pantalla de PC de YouTuber/streamer en directo con el meme de la pala en el chat
    def make_pc_monitor() -> str:
        w, h = 512, 288
        buf = [(12, 14, 24, 255)] * (w * h)

        def fill_rect(x0: int, y0: int, x1: int, y1: int, col: RGBA) -> None:
            for yy in range(max(0, y0), min(h, y1)):
                row_off = yy * w
                for xx in range(max(0, x0), min(w, x1)):
                    buf[row_off + xx] = col

        def draw_border(x0: int, y0: int, x1: int, y1: int, col: RGBA) -> None:
            fill_rect(x0, y0, x1, y0 + 1, col)
            fill_rect(x0, y1 - 1, x1, y1, col)
            fill_rect(x0, y0, x0 + 1, y1, col)
            fill_rect(x1 - 1, y0, x1, y1, col)

        # Barra superior de plataforma de directo genérica (sin marcas)
        fill_rect(0, 0, w, 30, (24, 19, 36, 255))
        fill_rect(0, 30, w, 32, (72, 48, 118, 255))
        # Indicador rojo EN VIVO
        fill_rect(12, 9, 24, 21, (245, 58, 52, 255))
        blit_text(buf, w, h, "EN VIVO - DIRECTO 3:33 AM", 32, 12, (255, 118, 178, 255), scale=1)
        blit_text(buf, w, h, "128 VIENDO", 422, 12, (165, 232, 255, 255), scale=1)

        # Panel izquierdo: ventana del video del YouTuber
        fill_rect(10, 42, 286, 224, (19, 22, 34, 255))
        draw_border(10, 42, 286, 224, (58, 66, 98, 255))
        # Vista oscura estilizada del directo (sin marcas)
        fill_rect(18, 50, 278, 184, (24, 18, 32, 255))
        # Webcam pequeña del streamer en esquina superior izquierda
        fill_rect(26, 58, 86, 102, (34, 42, 62, 255))
        draw_border(26, 58, 86, 102, (235, 172, 72, 255))
        fill_rect(48, 68, 64, 82, (218, 180, 148, 255))
        fill_rect(42, 83, 70, 101, (54, 78, 126, 255))
        # Texto central del video
        blit_text(buf, w, h, "NOCHE TRANQUILA EN CASA", 96, 80, (242, 246, 255, 255), scale=1)
        blit_text(buf, w, h, "ESPERANDO MI GRAFICA", 104, 98, (112, 235, 255, 255), scale=1)
        # Barra de reproducción roja genérica
        fill_rect(24, 170, 272, 176, (56, 52, 68, 255))
        fill_rect(24, 170, 238, 176, (238, 52, 56, 255))
        fill_rect(235, 167, 243, 179, (255, 255, 255, 255))
        # Título del directo y barra de estado debajo del video
        blit_text(buf, w, h, "JUGANDO A LAS 3:33 AM - 999 FPS", 18, 194, (255, 224, 98, 255), scale=1)
        blit_text(buf, w, h, "SUSCRIBETE  LIKE  COMPARTIR", 18, 210, (175, 188, 214, 255), scale=1)

        # Caja inferior izquierda: respuesta del YouTuber
        fill_rect(10, 232, 286, 278, (24, 28, 44, 255))
        draw_border(10, 232, 286, 278, (76, 86, 120, 255))
        blit_text(buf, w, h, "TU - YOUTUBER:", 18, 242, (255, 192, 92, 255), scale=1)
        blit_text(buf, w, h, "NO LABURO NI LOCO BRO", 18, 258, (238, 244, 255, 255), scale=1)

        # Panel derecho: CHAT EN VIVO del directo con el meme adjunto
        fill_rect(294, 42, 502, 278, (20, 22, 34, 255))
        draw_border(294, 42, 502, 278, (78, 86, 122, 255))
        fill_rect(294, 42, 502, 62, (32, 28, 48, 255))
        blit_text(buf, w, h, "CHAT EN VIVO", 358, 49, (255, 224, 96, 255), scale=1)

        # Mensaje 1
        blit_text(buf, w, h, "MOD: MIRA LO QUE", 304, 68, (124, 242, 168, 255), scale=1)
        blit_text(buf, w, h, "TE MANDARON BRO", 304, 79, (226, 232, 248, 255), scale=1)

        # Burbuja de mensaje con la imagen del meme de la pala enviada al chat
        bx0, by0, bx1, by1 = 304, 91, 492, 258
        fill_rect(bx0, by0, bx1, by1, (34, 38, 56, 255))
        draw_border(bx0, by0, bx1, by1, (240, 184, 68, 255))
        blit_text(buf, w, h, "EL_PRO: FOTO", 312, 97, (255, 198, 86, 255), scale=1)

        # Carga del meme embebido en tools/chat_meme_rgba.bin (sin dependencias externas)
        meme_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "chat_meme_rgba.bin")
        if os.path.exists(meme_path):
            with open(meme_path, "rb") as mf:
                raw_bin = mf.read()
            mw, mh = struct.unpack_from("<II", raw_bin, 0)
            rgba_bytes = zlib.decompress(raw_bin[8:])
            # Ajuste limpio dentro del recuadro (max 176x144) preservando relación de aspecto
            avail_w, avail_h = 176, 144
            scale_f = min(avail_w / max(1, mw), avail_h / max(1, mh))
            dw = max(1, int(round(mw * scale_f)))
            dh = max(1, int(round(mh * scale_f)))
            ox = (bx0 + bx1 - dw) // 2
            oy = 110 + (avail_h - dh) // 2
            fill_rect(ox - 2, oy - 2, ox + dw + 2, oy + dh + 2, (255, 255, 255, 255))
            for dy in range(dh):
                sy = min(mh - 1, int(dy * mh / dh))
                s_row = sy * mw * 4
                d_row = (oy + dy) * w + ox
                for dx in range(dw):
                    sx = min(mw - 1, int(dx * mw / dw))
                    si = s_row + sx * 4
                    buf[d_row + dx] = (
                        rgba_bytes[si],
                        rgba_bytes[si + 1],
                        rgba_bytes[si + 2],
                        255,
                    )

        # Mensaje final debajo de la imagen
        blit_text(buf, w, h, "ANON: TE DOMARON JAJA", 304, 264, (255, 118, 118, 255), scale=1)

        return write_png(os.path.join(tex_dir, "pc_monitor.png"), w, h, lambda x, y: buf[y * w + x])

    paths["pc_monitor"] = make_pc_monitor()

    # 20. Teclado mecánico RGB
    def pc_keyboard(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 64.0
        # Hue arcoíris RGB a lo ancho
        phase = u * math.tau
        rr = clamp8(120 + 135 * (0.5 + 0.5 * math.sin(phase)))
        gg = clamp8(120 + 135 * (0.5 + 0.5 * math.sin(phase + 2.09)))
        bb = clamp8(120 + 135 * (0.5 + 0.5 * math.sin(phase + 4.18)))
        # Rejilla de teclas oscuras con borde luminoso RGB
        kx = (u * 14.0) % 1.0
        ky = (v * 5.0) % 1.0
        if kx < 0.14 or kx > 0.86 or ky < 0.16 or ky > 0.84:
            return (rr, gg, bb, 255)
        return (18, 20, 28, 255)

    paths["pc_keyboard"] = write_png(os.path.join(tex_dir, "pc_keyboard.png"), 128, 64, pc_keyboard)

    # 21. Panel lateral de torre PC gamer con ventiladores RGB
    def rgb_panel(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        r, g, b = 16.0, 18.0, 26.0
        # Dos ventiladores circulares RGB (magenta y cian)
        for cy, col in ((0.30, (255, 60, 190)), (0.72, (40, 235, 255))):
            d = math.sqrt((u - 0.5) ** 2 + (v - cy) ** 2)
            ring = math.exp(-((d - 0.16) / 0.035) ** 2)
            core = math.exp(-((d) / 0.06) ** 2) * 0.65
            r += col[0] * (ring + core)
            g += col[1] * (ring + core)
            b += col[2] * (ring + core)
        # Borde LED lateral
        if u < 0.05 or u > 0.95:
            r += 160 * v
            g += 80 + 140 * (1.0 - v)
            b += 240
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["rgb_panel"] = write_png(os.path.join(tex_dir, "rgb_panel.png"), 128, 128, rgb_panel)

    # 22. Estática de televisor de madrugada en la sala
    def tv_static(x: int, y: int) -> RGBA:
        n = hash2(x, y, 333)
        band = 0.72 + 0.28 * math.sin(y * 0.45)
        scan = 0.78 if (y % 3 == 0) else 1.0
        v = (48 + n * 195) * band * scan
        return (clamp8(v * 0.90), clamp8(v * 0.96), clamp8(v * 1.05), 255)

    paths["tv_static"] = write_png(os.path.join(tex_dir, "tv_static.png"), 128, 128, tv_static)

    # 23. Concreto oscuro desgastado para el patio trasero
    def patio_concrete(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        n = (fbm(u * 12.0, v * 12.0, 3, seed=211) - 0.5) * 32.0
        gx, gy = (u * 2.0) % 1.0, (v * 2.0) % 1.0
        seam = gx < 0.025 or gy < 0.025
        if seam:
            return (48, 54, 46, 255)
        base = 96 + n
        return (clamp8(base - 4), clamp8(base), clamp8(base - 6), 255)

    paths["patio_concrete"] = write_png(os.path.join(tex_dir, "patio_concrete.png"), 256, 256, patio_concrete)

    # 24. Cerca de madera envejecida para el patio
    def fence_wood(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        plank = int(u * 6.0)
        lu = (u * 6.0) % 1.0
        if lu < 0.05 or lu > 0.95:
            return (30, 22, 16, 255)
        tint = (hash2(plank, 1, 223) - 0.5) * 20.0
        g = (fbm(u * 24.0, v * 8.0, 2, seed=227) - 0.5) * 18.0
        return (clamp8(76 + tint + g), clamp8(56 + tint * 0.8 + g * 0.8), clamp8(40 + tint * 0.6 + g * 0.6), 255)

    paths["fence_wood"] = write_png(os.path.join(tex_dir, "fence_wood.png"), 128, 128, fence_wood)

    # 25. Póster gamer retro genérico en la pared del cuarto (sin marcas)
    def make_poster_gamer() -> str:
        w, h = 128, 160
        buf = [(22, 16, 36, 255)] * (w * h)
        for y in range(h):
            for x in range(w):
                if x < 5 or x >= w - 5 or y < 5 or y >= h - 5:
                    buf[y * w + x] = (90, 48, 128, 255)
                elif y > 105:
                    buf[y * w + x] = (34, 20, 52, 255)
                else:
                    # Luna llena sombría + rejilla retro
                    d = math.sqrt((x - 64) ** 2 + (y - 58) ** 2)
                    if d < 26:
                        buf[y * w + x] = (255, 86, 130, 255) if y % 4 < 3 else (22, 16, 36, 255)
        blit_text(buf, w, h, "LEVEL 99", 18, 114, (110, 240, 255, 255), scale=2)
        blit_text(buf, w, h, "NO SLEEP", 18, 136, (255, 224, 96, 255), scale=2)
        return write_png(os.path.join(tex_dir, "poster_gamer.png"), w, h, lambda x, y: buf[y * w + x])

    paths["poster_gamer"] = make_poster_gamer()

    # 26. Ventana de madrugada (cielo azul muy oscuro con luna llena y árboles)
    def night_sky_window(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        r = 10 + (1.0 - v) * 8
        g = 14 + (1.0 - v) * 14
        b = 30 + (1.0 - v) * 28
        # Luna
        d = math.sqrt((u - 0.72) ** 2 + (v - 0.28) ** 2)
        if d < 0.11:
            return (220, 232, 255, 255)
        elif d < 0.24:
            glow = (1.0 - (d - 0.11) / 0.13) * 0.45
            r += 160 * glow
            g += 180 * glow
            b += 240 * glow
        # Siluetas de árboles sombríos abajo
        tree = 0.74 - 0.12 * math.sin(u * 14.0) - 0.08 * math.cos(u * 31.0)
        if v > tree:
            return (6, 8, 12, 255)
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["night_sky_window"] = write_png(os.path.join(tex_dir, "night_sky_window.png"), 128, 128, night_sky_window)

    # 27. Reverso azul metálico del celular 3D (inspirado en referencia, SIN marcas)
    def phone_back(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 512.0
        # Gradiente azul cobalto brillante con reflejo vertical metálico
        sheen = math.exp(-((u - 0.34) / 0.24) ** 2) * 0.45 + math.exp(-((u - 0.78) / 0.14) ** 2) * 0.22
        edge = max(0.0, 1.0 - min(u, 1.0 - u) * 7.5)
        r = 12 + sheen * 42 + v * 12 - edge * 10
        g = 62 + sheen * 110 + (1.0 - v) * 28 - edge * 24
        b = 158 + sheen * 95 + (1.0 - v) * 32 - edge * 40
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["phone_back"] = write_png(os.path.join(tex_dir, "phone_back.png"), 256, 512, phone_back)

    # 28. Pantalla frontal del celular con notch de gota + llamada entrante de "La Pala"
    def make_phone_screen() -> str:
        w, h = 256, 512
        buf = [(10, 12, 16, 255)] * (w * h)

        def fill_rect(x0: int, y0: int, x1: int, y1: int, col: RGBA) -> None:
            for yy in range(max(0, y0), min(h, y1)):
                row = yy * w
                for xx in range(max(0, x0), min(w, x1)):
                    buf[row + xx] = col

        # Marco azul sutil exterior + bisel negro redondeado
        fill_rect(0, 0, w, h, (10, 58, 152, 255))
        fill_rect(6, 6, w - 6, h - 6, (8, 9, 12, 255))
        # Zona activa de pantalla
        sx0, sy0, sx1, sy1 = 14, 18, w - 14, h - 24
        fill_rect(sx0, sy0, sx1, sy1, (22, 24, 28, 255))

        # Barra de estado verde superior (3:33 AM)
        fill_rect(sx0, sy0, sx1, sy0 + 36, (34, 96, 36, 255))
        blit_text(buf, w, h, "3:33 AM", sx0 + 10, sy0 + 12, (238, 250, 238, 255), scale=1)
        blit_text(buf, w, h, "4G  9%", sx1 - 54, sy0 + 12, (255, 198, 92, 255), scale=1)

        # Imagen estática de la llamada entrante ("La Pala") cargada desde tools/phone_call_rgba.bin
        call_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "phone_call_rgba.bin")
        if os.path.exists(call_path):
            with open(call_path, "rb") as cf:
                raw_bin = cf.read()
            cw, ch = struct.unpack_from("<II", raw_bin, 0)
            rgba = zlib.decompress(raw_bin[8:])
            target_w = sx1 - sx0
            target_h = 340
            ox = sx0
            oy = sy0 + 48
            for dy in range(target_h):
                sy = min(ch - 1, int(dy * ch / target_h))
                srow = sy * cw * 4
                drow = (oy + dy) * w + ox
                for dx in range(target_w):
                    sx = min(cw - 1, int(dx * cw / target_w))
                    si = srow + sx * 4
                    buf[drow + dx] = (rgba[si], rgba[si + 1], rgba[si + 2], 255)

        # Pie de pantalla oscuro con botones virtuales Android clásicos
        fill_rect(sx0, sy0 + 388, sx1, sy1, (10, 10, 14, 255))
        blit_text(buf, w, h, "TOCA USAR - COLGAR", sx0 + 52, sy0 + 408, (255, 118, 104, 255), scale=1)
        # Barra de navegación clásica inferior
        fill_rect(sx0, sy1 - 28, sx1, sy1, (6, 6, 8, 255))
        fill_rect(w // 2 - 48, sy1 - 15, w // 2 - 38, sy1 - 13, (175, 180, 190, 255))
        fill_rect(w // 2 - 6, sy1 - 19, w // 2 + 6, sy1 - 9, (175, 180, 190, 255))
        fill_rect(w // 2 + 38, sy1 - 19, w // 2 + 48, sy1 - 9, (175, 180, 190, 255))

        # Notch en forma de gota en el borde superior central
        nx, ny = w // 2, sy0 + 6
        for yy in range(sy0 - 2, sy0 + 22):
            for xx in range(nx - 16, nx + 16):
                dx = xx - nx
                dy = yy - ny
                if dx * dx + dy * dy <= 11 * 11 or (yy < sy0 + 8 and abs(dx) < 14):
                    buf[yy * w + xx] = (6, 7, 10, 255)
        # Lente frontal en el notch
        for yy in range(ny - 4, ny + 5):
            for xx in range(nx - 4, nx + 5):
                if (xx - nx) ** 2 + (yy - ny) ** 2 <= 12:
                    buf[yy * w + xx] = (24, 38, 66, 255)

        return write_png(os.path.join(tex_dir, "phone_screen.png"), w, h, lambda x, y: buf[y * w + x])

    paths["phone_screen"] = make_phone_screen()

    # 29. PNG de la Solicitud de Empleo (sin logos en esquinas) para el enemigo perseguidor
    def make_job_app() -> str:
        w, h = 384, 480
        buf = [(248, 246, 240, 255)] * (w * h)
        job_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "job_app_rgba.bin")
        if os.path.exists(job_path):
            with open(job_path, "rb") as jf:
                raw_bin = jf.read()
            jw, jh = struct.unpack_from("<II", raw_bin, 0)
            rgba = zlib.decompress(raw_bin[8:])
            for dy in range(h):
                sy = min(jh - 1, int(dy * jh / h))
                srow = sy * jw * 4
                drow = dy * w
                for dx in range(w):
                    sx = min(jw - 1, int(dx * jw / w))
                    si = srow + sx * 4
                    buf[drow + dx] = (rgba[si], rgba[si + 1], rgba[si + 2], 255)
        # Borde inquietante oscuro/carmesí para hacerlo visible en el apagón
        for y in range(h):
            for x in range(w):
                if x < 5 or x >= w - 5 or y < 5 or y >= h - 5:
                    buf[y * w + x] = (176, 36, 32, 255)
        return write_png(os.path.join(tex_dir, "job_app.png"), w, h, lambda x, y: buf[y * w + x])

    paths["job_app"] = make_job_app()

    # 30. Tapa superior del banquito de plástico (rejilla waffle antideslizante + orificio central)
    def stool_top(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        # Color base azul pizarra / gris verdoso moldeado (fiel a referencia)
        n = (fbm(u * 18.0, v * 18.0, 2, seed=307) - 0.5) * 10.0
        r = 74.0 + n
        g = 104.0 + n
        b = 110.0 + n

        # Marco exterior liso ligeramente elevado con bisel
        edge = min(u, 1.0 - u, v, 1.0 - v)
        if edge < 0.055:
            shade = 1.08 - (0.055 - edge) * 2.2
            r, g, b = r * shade, g * shade, b * shade
        elif 0.055 <= edge < 0.072:
            r, g, b = r * 0.80, g * 0.80, b * 0.80
        else:
            # Zona central lisa alrededor del agujero de agarre
            in_center_pad = abs(u - 0.5) < 0.13 and abs(v - 0.5) < 0.13
            if in_center_pad:
                r, g, b = r * 1.04, g * 1.04, b * 1.04
            else:
                # Rejilla waffle 8x8 antideslizante
                gu = ((u - 0.072) / (1.0 - 0.144)) * 8.0
                gv = ((v - 0.072) / (1.0 - 0.144)) * 8.0
                lu = gu % 1.0
                lv = gv % 1.0
                if 0.14 < lu < 0.86 and 0.14 < lv < 0.86:
                    # Cuadro hundido con sombreado sutil arriba-izquierda
                    bevel = 0.84
                    if lu < 0.24 or lv < 0.24:
                        bevel = 0.72
                    elif lu > 0.76 or lv > 0.76:
                        bevel = 0.94
                    r, g, b = r * bevel, g * bevel, b * bevel
                else:
                    # Costilla elevada entre cuadros
                    r, g, b = r * 1.08, g * 1.08, b * 1.08

        # Orificio circular central para transportar el banco
        du, dv = u - 0.5, v - 0.5
        d = math.sqrt(du * du + dv * dv)
        if d < 0.056:
            return (16, 22, 24, 255)
        if d < 0.072:
            t = (d - 0.056) / 0.016
            r = r * (0.48 + 0.52 * t)
            g = g * (0.48 + 0.52 * t)
            b = b * (0.48 + 0.52 * t)
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["stool_top"] = write_png(os.path.join(tex_dir, "stool_top.png"), 256, 256, stool_top)

    # 31. Rejilla perforada de la fuente de poder (PSU shroud) del gabinete PC (SIN logos ni marcas)
    def pc_vent_mesh(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 128.0
        n = (hash2(x, y, 401) - 0.5) * 6.0
        # Marco metálico perimetral negro mate
        if u < 0.035 or u > 0.965 or v < 0.12 or v > 0.88:
            val = 34.0 + n
            return (clamp8(val), clamp8(val + 2), clamp8(val + 5), 255)
        # Rejilla densa de puntos perforados
        cols, rows = 36.0, 12.0
        pu = (u * cols) % 1.0 - 0.5
        pv = (v * rows) % 1.0 - 0.5
        d = math.sqrt(pu * pu + pv * pv)
        if d < 0.28:
            return (8, 9, 12, 255)
        if d < 0.36:
            val = 22.0 + n * 0.5
            return (clamp8(val), clamp8(val + 1), clamp8(val + 3), 255)
        val = 40.0 + n
        return (clamp8(val), clamp8(val + 2), clamp8(val + 5), 255)

    paths["pc_vent_mesh"] = write_png(os.path.join(tex_dir, "pc_vent_mesh.png"), 256, 128, pc_vent_mesh)

    # 32. Rejilla trasera metálica perforada de escape de la torre PC
    def pc_rear_vent(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 256.0
        # Marco oscuro perimetral
        if u < 0.06 or u > 0.94 or v < 0.04 or v > 0.96:
            return (24, 26, 30, 255)
        cols, rows = 10.0, 22.0
        pu = (u * cols) % 1.0
        pv = (v * rows) % 1.0
        # Ranuras rectangulares con fondo claro simulando luz pasando desde atrás
        if 0.18 < pu < 0.82 and 0.20 < pv < 0.80:
            return (176, 182, 194, 255)
        return (28, 30, 36, 255)

    paths["pc_rear_vent"] = write_png(os.path.join(tex_dir, "pc_rear_vent.png"), 128, 256, pc_rear_vent)

    # 33. Placa madre (motherboard PCB oscuro con trazas y disipadores sutiles)
    def pc_mobo(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        r, g, b = 18.0, 20.0, 26.0
        # Trazas sutiles del PCB
        if (x % 16 == 0 and 0.1 < v < 0.9) or (y % 20 == 0 and 0.15 < u < 0.85):
            r, g, b = 34.0, 38.0, 48.0
        # Disipadores VRM metálicos arriba e izquierda
        if u < 0.18 and 0.14 < v < 0.56:
            r, g, b = 46.0, 50.0, 58.0
        if 0.22 < u < 0.68 and v < 0.14:
            r, g, b = 42.0, 46.0, 54.0
        # Disipador chipset abajo derecha
        if 0.58 < u < 0.90 and 0.62 < v < 0.86:
            r, g, b = 38.0, 42.0, 52.0
        # Ranuras PCIe horizontales plateadas
        for sy in (0.58, 0.72):
            if 0.18 < u < 0.74 and abs(v - sy) < 0.020:
                r, g, b = 136.0, 142.0, 152.0
        # Capacitores/detalles metálicos puntuales
        if (x % 24 < 4) and (y % 32 < 4) and hash2(x // 24, y // 32, 421) > 0.62:
            r, g, b = 152.0, 158.0, 168.0
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["pc_mobo"] = write_png(os.path.join(tex_dir, "pc_mobo.png"), 256, 256, pc_mobo)

    # 34. Ventilador RGB arcoíris de la torre PC panorámica (referencia 2)
    def pc_rgb_fan(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        dx, dy = u - 0.5, v - 0.5
        d = math.sqrt(dx * dx + dy * dy)
        ang = math.atan2(dy, dx)  # -pi..pi

        # Marco cuadrado negro mate del ventilador
        if d > 0.455:
            # 4 tornillos metálicos en las esquinas
            for sx in (0.09, 0.91):
                for sy in (0.09, 0.91):
                    sd = math.sqrt((u - sx) ** 2 + (v - sy) ** 2)
                    if sd < 0.032:
                        return (110, 116, 126, 255)
            return (10, 12, 16, 255)

        # Paleta arcoíris saturada (lima, cian, magenta, amarillo-naranja)
        phase = ang + 0.9
        rr = 0.5 + 0.5 * math.sin(phase)
        gg = 0.5 + 0.5 * math.sin(phase + 2.094)
        bb = 0.5 + 0.5 * math.sin(phase + 4.188)
        # Aumentar saturación (curva gamma en canales)
        rr = rr ** 1.35
        gg = gg ** 1.35
        bb = bb ** 1.35

        # Aro exterior brillante RGB
        if 0.395 < d <= 0.455:
            return (clamp8(rr * 255), clamp8(gg * 255), clamp8(bb * 255), 255)

        # Rotor central oscuro metálico con borde brillante
        if d < 0.145:
            if d > 0.122:
                return (clamp8(230 * rr + 25), clamp8(230 * gg + 25), clamp8(230 * bb + 25), 255)
            sheen = 12.0 + 18.0 * math.exp(-((d - 0.05) / 0.045) ** 2)
            return (clamp8(sheen), clamp8(sheen + 2), clamp8(sheen + 6), 255)

        # 9 aspas curvas translúcidas iluminadas con contraste alto
        blade_wave = 0.5 + 0.5 * math.sin(ang * 9.0 + d * 8.5)
        shade = 0.24 + 0.78 * (blade_wave ** 1.25)
        radial_boost = 0.85 + 0.28 * math.exp(-((d - 0.22) / 0.09) ** 2)
        r = rr * 255.0 * shade * radial_boost
        g = gg * 255.0 * shade * radial_boost
        b = bb * 255.0 * shade * radial_boost
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["pc_rgb_fan"] = write_png(os.path.join(tex_dir, "pc_rgb_fan.png"), 256, 256, pc_rgb_fan)

    # 35. Bomba circular AIO del CPU con anillo arcoíris sobre fondo negro
    def pc_aio_pump(x: int, y: int) -> RGBA:
        u, v = x / 128.0, y / 128.0
        dx, dy = u - 0.5, v - 0.5
        d = math.sqrt(dx * dx + dy * dy)
        ang = math.atan2(dy, dx)
        if d > 0.46:
            return (10, 11, 14, 255)
        rr = (0.5 + 0.5 * math.sin(ang + 0.5)) ** 1.35
        gg = (0.5 + 0.5 * math.sin(ang + 2.59)) ** 1.35
        bb = (0.5 + 0.5 * math.sin(ang + 4.68)) ** 1.35
        ring1 = math.exp(-((d - 0.36) / 0.055) ** 2)
        ring2 = math.exp(-((d - 0.22) / 0.032) ** 2)
        intensity = ring1 * 1.10 + ring2 * 0.80
        r = 10.0 + rr * 245.0 * intensity
        g = 11.0 + gg * 245.0 * intensity
        b = 14.0 + bb * 245.0 * intensity
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["pc_aio_pump"] = write_png(os.path.join(tex_dir, "pc_aio_pump.png"), 128, 128, pc_aio_pump)

    # 36. Módulo vertical de RAM RGB (gradiente cian -> magenta vibrante)
    def pc_ram_rgb(x: int, y: int) -> RGBA:
        u, v = x / 32.0, y / 128.0
        if u < 0.14 or u > 0.86:
            return (14, 16, 22, 255)
        rr = clamp8(60 + 195 * (1.0 - v))
        gg = clamp8(85 + 160 * math.sin(v * math.pi))
        bb = clamp8(215 + 40 * math.sin(v * math.pi))
        return (rr, gg, bb, 255)

    paths["pc_ram_rgb"] = write_png(os.path.join(tex_dir, "pc_ram_rgb.png"), 32, 128, pc_ram_rgb)

    # 37. Radiador AIO superior con cuerpo negro de aletas y 3 focos RGB saturados
    def pc_rad_side(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 64.0
        fins = 0.65 + 0.35 * math.sin(u * math.tau * 38.0)
        glow = 0.0
        for cx in (0.19, 0.50, 0.81):
            glow += math.exp(-((u - cx) / 0.12) ** 2)
        phase = u * math.tau * 1.15
        rr = (0.5 + 0.5 * math.sin(phase)) ** 1.35
        gg = (0.5 + 0.5 * math.sin(phase + 2.09)) ** 1.35
        bb = (0.5 + 0.5 * math.sin(phase + 4.18)) ** 1.35
        if v < 0.52:
            val = 20.0 * fins
            return (clamp8(val), clamp8(val + 1), clamp8(val + 3), 255)
        t = min(1.0, glow * 0.90)
        return (
            clamp8(14.0 + rr * 238.0 * t),
            clamp8(15.0 + gg * 238.0 * t),
            clamp8(18.0 + bb * 242.0 * t),
            255,
        )

    paths["pc_rad_side"] = write_png(os.path.join(tex_dir, "pc_rad_side.png"), 256, 64, pc_rad_side)

    # 38. Asfalto mojado nocturno con líneas amarillas discontinuas
    def asphalt_road(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        n = fbm(u * 22.0, v * 22.0, 3, seed=91)
        speck = (hash2(x, y, 47) - 0.5) * 18.0
        wet = math.exp(-((fbm(u * 5.0, v * 5.0, 2, seed=103) - 0.62) / 0.14) ** 2) * 18.0
        base = 28.0 + n * 16.0 + speck + wet
        # Raya central amarilla tenue
        if 0.482 < u < 0.518 and (v % 0.25) < 0.14:
            return (clamp8(192 + speck * 0.4), clamp8(152 + speck * 0.4), clamp8(46 + speck * 0.2), 255)
        return (clamp8(base), clamp8(base + 2), clamp8(base + 6), 255)

    paths["asphalt_road"] = write_png(os.path.join(tex_dir, "asphalt_road.png"), 256, 256, asphalt_road)

    # 39. Acera / vereda de losas de concreto con juntas y desgaste
    def sidewalk_concrete(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        n = fbm(u * 14.0, v * 14.0, 3, seed=117)
        gx, gy = (u * 4.0) % 1.0, (v * 4.0) % 1.0
        joint = 1.0 if (gx < 0.03 or gy < 0.03) else 0.0
        base = 92.0 + (n - 0.5) * 28.0 - joint * 36.0
        return (clamp8(base), clamp8(base - 2), clamp8(base - 6), 255)

    paths["sidewalk_concrete"] = write_png(os.path.join(tex_dir, "sidewalk_concrete.png"), 256, 256, sidewalk_concrete)

    # 40. Pared de ladrillo urbano oscuro para edificios y negocios
    def brick_wall(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        row = int(v * 12.0)
        offset = 0.5 if (row % 2 == 1) else 0.0
        bx = (u * 6.0 + offset) % 1.0
        by = (v * 12.0) % 1.0
        mortar = (bx < 0.06 or by < 0.12)
        n = fbm(u * 18.0, v * 18.0, 2, seed=131)
        if mortar:
            m = 68.0 + (n - 0.5) * 16.0
            return (clamp8(m), clamp8(m - 2), clamp8(m - 4), 255)
        tone = hash2(int(u * 6.0 + offset), row, 211)
        r = 104.0 + tone * 34.0 + (n - 0.5) * 18.0
        g = 58.0 + tone * 20.0 + (n - 0.5) * 12.0
        b = 48.0 + tone * 16.0 + (n - 0.5) * 10.0
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["brick_wall"] = write_png(os.path.join(tex_dir, "brick_wall.png"), 256, 256, brick_wall)

    # 41. Cortina metálica corrugada para negocios cerrados
    def shop_shutter(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        rib = 0.5 + 0.5 * math.sin(v * math.tau * 26.0)
        rust = fbm(u * 8.0, v * 6.0, 3, seed=157)
        base = 76.0 + rib * 34.0
        r = base + max(0.0, rust - 0.55) * 65.0
        g = base + 2.0 + max(0.0, rust - 0.60) * 18.0
        b = base + 6.0 - max(0.0, rust - 0.55) * 28.0
        # Marco lateral oscuro
        if u < 0.04 or u > 0.96 or v > 0.94:
            r, g, b = r * 0.42, g * 0.42, b * 0.42
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["shop_shutter"] = write_png(os.path.join(tex_dir, "shop_shutter.png"), 256, 256, shop_shutter)

    # 42. Cartel luminoso "ABIERTO" (sin marcas comerciales)
    def shop_sign_open(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 64.0
        if u < 0.03 or u > 0.97 or v < 0.08 or v > 0.92:
            return (24, 34, 32, 255)
        stripe = 1.0 if (0.18 < v < 0.82 and 0.08 < u < 0.92) else 0.0
        if stripe > 0.0 and ((int(u * 14.0) % 2 == 0 and 0.30 < v < 0.70) or (0.38 < v < 0.62)):
            return (110, 245, 168, 255)
        return (26, 98, 66, 255)

    paths["shop_sign_open"] = write_png(os.path.join(tex_dir, "shop_sign_open.png"), 256, 64, shop_sign_open)

    # 43. Cartel oscuro "CERRADO" (sin marcas comerciales)
    def shop_sign_closed(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 64.0
        if u < 0.03 or u > 0.97 or v < 0.08 or v > 0.92:
            return (36, 18, 18, 255)
        if 0.36 < v < 0.64 and 0.14 < u < 0.86 and (int(u * 12.0) % 2 == 0):
            return (195, 62, 58, 255)
        return (56, 22, 22, 255)

    paths["shop_sign_closed"] = write_png(os.path.join(tex_dir, "shop_sign_closed.png"), 256, 64, shop_sign_closed)

    # 44. Estante genérico lleno de productos / cajas de colores (sin marcas)
    def shelf_goods(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 128.0
        row = int(v * 3.0)
        rv = (v * 3.0) % 1.0
        if rv > 0.82:
            return (88, 68, 52, 255)  # tabla del estante
        col_i = int(u * 9.0)
        cu = (u * 9.0) % 1.0
        if cu < 0.08 or cu > 0.92 or rv < 0.14:
            return (26, 26, 30, 255)  # fondo oscuro del estante
        h = hash2(col_i, row, 307)
        if h < 0.25:
            return (188, 66, 56, 255)
        elif h < 0.50:
            return (64, 134, 186, 255)
        elif h < 0.75:
            return (206, 164, 62, 255)
        return (86, 166, 98, 255)

    paths["shelf_goods"] = write_png(os.path.join(tex_dir, "shelf_goods.png"), 256, 128, shelf_goods)

    # 45. Letrero retro luminoso de la "CARNICERIA CHAPALA" (sin teléfonos ni marcas reales)
    def make_chapala_sign() -> str:
        w, h = 512, 128
        buf: list = [(178, 24, 24, 255)] * (w * h)
        for y in range(h):
            for x in range(w):
                # Marco dorado/crema y franjas laterales tipo carnicería clásica
                if x < 8 or x >= w - 8 or y < 8 or y >= h - 8:
                    buf[y * w + x] = (242, 206, 98, 255)
                elif x < 14 or x >= w - 14 or y < 14 or y >= h - 14:
                    buf[y * w + x] = (248, 242, 224, 255)
                elif y >= 86:
                    buf[y * w + x] = (242, 232, 204, 255)
                else:
                    # Sutil degradado cálido iluminado desde atrás
                    cy = abs(y - 48) / 48.0
                    glow = 1.0 - 0.18 * cy
                    buf[y * w + x] = (clamp8(196 * glow), clamp8(28 * glow), clamp8(24 * glow), 255)
        # Sombra y texto principal centrado (18 chars * 18 px = 324 px)
        blit_text(buf, w, h, "CARNICERIA CHAPALA", 96, 26, (72, 12, 10, 255), scale=3)
        blit_text(buf, w, h, "CARNICERIA CHAPALA", 94, 24, (255, 244, 198, 255), scale=3)
        # Subtítulo inferior humorístico sin datos reales
        blit_text(buf, w, h, "OFERTAS DE MADRUGADA - ABIERTO", 76, 98, (162, 22, 20, 255), scale=2)
        return write_png(os.path.join(tex_dir, "chapala_sign.png"), w, h, lambda x, y: buf[y * w + x])

    paths["chapala_sign"] = make_chapala_sign()

    # 46. Azulejo cerámico blanco/crema de carnicería con cenefa roja
    def butcher_tile(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        gx, gy = (u * 4.0) % 1.0, (v * 4.0) % 1.0
        n = fbm(u * 12.0, v * 12.0, 2, seed=401)
        if gx < 0.04 or gy < 0.04:
            g = 166.0 + (n - 0.5) * 18.0
            return (clamp8(g), clamp8(g - 4), clamp8(g - 8), 255)
        # Cenefa decorativa roja discreta en una fila horizontal
        if 0.44 < v < 0.50:
            return (clamp8(168 + (n - 0.5) * 16), clamp8(38 + (n - 0.5) * 10), clamp8(36 + (n - 0.5) * 10), 255)
        base = 228.0 + (n - 0.5) * 16.0
        return (clamp8(base), clamp8(base - 4), clamp8(base - 10), 255)

    paths["butcher_tile"] = write_png(os.path.join(tex_dir, "butcher_tile.png"), 256, 256, butcher_tile)

    # 47. Vitrina refrigerada de carnicería (bandejas genéricas tras cristal frío)
    def butcher_counter(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 128.0
        # Base metálica y marco superior/inferior
        if v < 0.10 or v > 0.88 or u < 0.03 or u > 0.97:
            return (176, 182, 190, 255)
        if v > 0.62:
            # Zócalo esmaltado blanco/rojo
            stripe = 1 if (0.72 < v < 0.78) else 0
            if stripe:
                return (178, 34, 30, 255)
            return (222, 224, 226, 255)
        # Interior iluminado frío con charolas genéricas
        r, g, b = 198.0, 224.0, 232.0
        tray_i = int(u * 4.0)
        tu = (u * 4.0) % 1.0
        if 0.12 < tu < 0.88 and 0.28 < v < 0.58:
            tone = hash2(tray_i, 1, 509)
            if v > 0.50:
                r, g, b = 226.0, 228.0, 232.0  # borde de charola blanca
            else:
                r = 186.0 + tone * 34.0
                g = 62.0 + tone * 28.0
                b = 64.0 + tone * 22.0
        # Reflejo diagonal del vidrio
        glare = math.exp(-(((u * 1.1 + v * 0.8) - 0.72) / 0.09) ** 2) * 42.0
        return (clamp8(r + glare), clamp8(g + glare), clamp8(b + glare), 255)

    paths["butcher_counter"] = write_png(os.path.join(tex_dir, "butcher_counter.png"), 256, 128, butcher_counter)

    # 48. Madera nogal cálida para gabinete de la radio vintage AM/FM
    def radio_wood(x: int, y: int) -> RGBA:
        u, v = x / 256.0, y / 256.0
        grain = fbm(u * 5.0, v * 24.0, 3, seed=613)
        rings = 0.5 + 0.5 * math.sin((v * 18.0 + grain * 3.8) * math.tau)
        r = 98.0 + rings * 38.0 + (grain - 0.5) * 18.0
        g = 52.0 + rings * 22.0 + (grain - 0.5) * 12.0
        b = 26.0 + rings * 12.0 + (grain - 0.5) * 8.0
        return (clamp8(r), clamp8(g), clamp8(b), 255)

    paths["radio_wood"] = write_png(os.path.join(tex_dir, "radio_wood.png"), 256, 256, radio_wood)

    # 49. Frente clásico de radio AM/FM: rejilla de tela (izq) + dial ámbar iluminado (der)
    def make_radio_front() -> str:
        w, h = 256, 128
        buf: list = [(118, 70, 36, 255)] * (w * h)
        for y in range(h):
            for x in range(w):
                # Marco exterior de madera nogal con bisel dorado
                if x < 10 or x >= w - 10 or y < 10 or y >= h - 10:
                    buf[y * w + x] = (92, 48, 22, 255)
                elif x < 13 or x >= w - 13 or y < 13 or y >= h - 13:
                    buf[y * w + x] = (214, 174, 92, 255)
                elif 18 <= x < 132 and 20 <= y < 108:
                    # Rejilla acústica de tela beige/marrón tejida
                    wx = (x // 2) % 2
                    wy = (y // 2) % 2
                    weave = 18 if (wx ^ wy) else -14
                    rib = 10 if (y % 6 == 0) else 0
                    buf[y * w + x] = (clamp8(152 + weave + rib), clamp8(126 + weave + rib), clamp8(88 + weave + rib), 255)
                elif 144 <= x < 238 and 24 <= y < 68:
                    # Dial analógico ámbar retroiluminado
                    dy = abs(y - 46) / 22.0
                    glow = 1.0 - 0.25 * dy
                    col = (clamp8(255 * glow), clamp8(192 * glow), clamp8(86 * glow), 255)
                    # Líneas de escala AM / FM
                    if y in (36, 56):
                        col = (56, 36, 18, 255)
                    elif (x - 148) % 8 == 0 and (32 <= y <= 40 or 52 <= y <= 60):
                        col = (56, 36, 18, 255)
                    # Aguja sintonizadora roja
                    if 194 <= x <= 196 and 26 <= y <= 66:
                        col = (216, 38, 26, 255)
                    buf[y * w + x] = col
                elif 142 <= x < 240 and 22 <= y < 70:
                    buf[y * w + x] = (212, 172, 92, 255)
                else:
                    # Zona inferior oscura de los dos controles giratorios
                    buf[y * w + x] = (54, 34, 20, 255)
        blit_text(buf, w, h, "AM", 150, 26, (68, 36, 14, 255), scale=1)
        blit_text(buf, w, h, "FM", 216, 26, (68, 36, 14, 255), scale=1)
        blit_text(buf, w, h, "VOL", 156, 102, (232, 198, 128, 255), scale=1)
        blit_text(buf, w, h, "TUN", 206, 102, (232, 198, 128, 255), scale=1)
        return write_png(os.path.join(tex_dir, "radio_front.png"), w, h, lambda x, y: buf[y * w + x])

    paths["radio_front"] = make_radio_front()

    # 50. Variante de la Solicitud de Empleo: CARNICERIA CHAPALA (meme sobre el estante)
    def make_job_app_chapala() -> str:
        w, h = 384, 480
        buf: list = [(250, 244, 234, 255)] * (w * h)
        job_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "job_app_rgba.bin")
        if os.path.exists(job_path):
            with open(job_path, "rb") as jf:
                raw_bin = jf.read()
            jw, jh = struct.unpack_from("<II", raw_bin, 0)
            rgba = zlib.decompress(raw_bin[8:])
            for dy in range(h):
                sy = min(jh - 1, int(dy * jh / h))
                srow = sy * jw * 4
                drow = dy * w
                for dx in range(w):
                    sx = min(jw - 1, int(dx * jw / w))
                    si = srow + sx * 4
                    # Mezcla cálida crema-papel para diferenciarla de la solicitud original
                    buf[drow + dx] = (
                        clamp8(rgba[si] * 0.94 + 14),
                        clamp8(rgba[si + 1] * 0.89 + 12),
                        clamp8(rgba[si + 2] * 0.84 + 8),
                        255,
                    )
        # Encabezado oficial rojo de carnicería (sin datos ni teléfonos reales)
        for y in range(h):
            for x in range(w):
                if x < 6 or x >= w - 6 or y < 6 or y >= h - 6:
                    buf[y * w + x] = (176, 22, 22, 255)
                elif 12 <= y < 96 and 12 <= x < w - 12:
                    buf[y * w + x] = (186, 26, 24, 255)
                elif 96 <= y < 102 and 12 <= x < w - 12:
                    buf[y * w + x] = (242, 202, 86, 255)
                elif 102 <= y < 126 and 12 <= x < w - 12:
                    buf[y * w + x] = (246, 236, 210, 255)
        blit_text(buf, w, h, "CARNICERIA", 72, 24, (255, 244, 198, 255), scale=4)
        blit_text(buf, w, h, "CHAPALA", 108, 60, (255, 212, 86, 255), scale=4)
        blit_text(buf, w, h, "SOLICITUD DE EMPLEO", 78, 107, (152, 20, 20, 255), scale=2)
        # Sello rojo inferior "URGENTE"
        for y in range(412, 456):
            for x in range(214, 356):
                if x < 218 or x >= 352 or y < 416 or y >= 452:
                    buf[y * w + x] = (196, 24, 24, 255)
        blit_text(buf, w, h, "URGENTE", 242, 426, (196, 24, 24, 255), scale=2)
        return write_png(os.path.join(tex_dir, "job_app_chapala.png"), w, h, lambda x, y: buf[y * w + x])

    paths["job_app_chapala"] = make_job_app_chapala()

    return paths
