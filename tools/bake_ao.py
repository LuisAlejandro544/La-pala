"""
Horneador de oclusión ambiental (AO) por vértice en Python puro para "La pala".
Usa una rejilla espacial de cajas de colisión/geometría y muestreo rápido en
hemisferio (esquinas, zócalos, techos, debajo de muebles y aceras) para exportar
`COLOR_0` en glTF 2.0 (`.glb`) con costo prácticamente nulo en GPU móvil.
"""

from __future__ import annotations

import math
from typing import Dict, List, Tuple

Vec3 = Tuple[float, float, float]
Box = Tuple[float, float, float, float, float, float]  # x0, y0, z0, x1, y1, z1

# Direcciones del hemisferio local (z = normal) con pesos de coseno aproximados.
_HEMI_DIRS: List[Tuple[float, float, float]] = [
    (0.0, 0.0, 1.0),
    (0.68, 0.0, 0.73),
    (-0.68, 0.0, 0.73),
    (0.0, 0.68, 0.73),
    (0.0, -0.68, 0.73),
    (0.48, 0.48, 0.73),
    (-0.48, 0.48, 0.73),
    (0.48, -0.48, 0.73),
    (-0.48, -0.48, 0.73),
]


def _build_basis(n: Vec3) -> Tuple[Vec3, Vec3, Vec3]:
    nx, ny, nz = n
    if abs(ny) < 0.9:
        ux, uy, uz = 0.0, 1.0, 0.0
    else:
        ux, uy, uz = 1.0, 0.0, 0.0
    # t = normalize(u x n)
    tx = uy * nz - uz * ny
    ty = uz * nx - ux * nz
    tz = ux * ny - uy * nx
    tl = math.sqrt(tx * tx + ty * ty + tz * tz)
    if tl < 1e-6:
        return (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), (nx, ny, nz)
    tx, ty, tz = tx / tl, ty / tl, tz / tl
    # b = n x t
    bx = ny * tz - nz * ty
    by = nz * tx - nx * tz
    bz = nx * ty - ny * tx
    return (tx, ty, tz), (bx, by, bz), (nx, ny, nz)


def _ray_hits_box(
    ox: float,
    oy: float,
    oz: float,
    dx: float,
    dy: float,
    dz: float,
    box: Box,
    max_t: float,
) -> float:
    x0, y0, z0, x1, y1, z1 = box
    tmin = 0.0
    tmax = max_t

    if abs(dx) > 1e-6:
        inv = 1.0 / dx
        t1 = (x0 - ox) * inv
        t2 = (x1 - ox) * inv
        if t1 > t2:
            t1, t2 = t2, t1
        if t1 > tmin:
            tmin = t1
        if t2 < tmax:
            tmax = t2
        if tmin > tmax:
            return -1.0
    elif ox < x0 or ox > x1:
        return -1.0

    if abs(dy) > 1e-6:
        inv = 1.0 / dy
        t1 = (y0 - oy) * inv
        t2 = (y1 - oy) * inv
        if t1 > t2:
            t1, t2 = t2, t1
        if t1 > tmin:
            tmin = t1
        if t2 < tmax:
            tmax = t2
        if tmin > tmax:
            return -1.0
    elif oy < y0 or oy > y1:
        return -1.0

    if abs(dz) > 1e-6:
        inv = 1.0 / dz
        t1 = (z0 - oz) * inv
        t2 = (z1 - oz) * inv
        if t1 > t2:
            t1, t2 = t2, t1
        if t1 > tmin:
            tmin = t1
        if t2 < tmax:
            tmax = t2
        if tmin > tmax:
            return -1.0
    elif oz < z0 or oz > z1:
        return -1.0

    return tmin if 0.02 < tmin < max_t else -1.0


def _build_occluder_grid(
    model, cell_size: float = 2.0
) -> Tuple[List[Box], Dict[Tuple[int, int, int], List[int]]]:
    """Agrupa triángulos grandes opacos como cajas delgadas en una rejilla 3D."""
    boxes: List[Box] = []
    grid: Dict[Tuple[int, int, int], List[int]] = {}
    skip_mats = ("glass", "lamp", "glow", "emissive", "water", "sign")

    for mname, sm in model.submeshes.items():
        low = mname.lower()
        if any(tok in low for tok in skip_mats):
            continue
        mat = model.materials.get(mname)
        if mat and (mat.base_color[3] < 0.95 or any(c > 0.25 for c in mat.emissive)):
            continue
        pos = sm.positions
        idx = sm.indices
        for k in range(0, len(idx), 3):
            p0 = pos[idx[k]]
            p1 = pos[idx[k + 1]]
            p2 = pos[idx[k + 2]]
            x0 = min(p0[0], p1[0], p2[0])
            y0 = min(p0[1], p1[1], p2[1])
            z0 = min(p0[2], p1[2], p2[2])
            x1 = max(p0[0], p1[0], p2[0])
            y1 = max(p0[1], p1[1], p2[1])
            z1 = max(p0[2], p1[2], p2[2])
            # Ignora triángulos diminutos para acelerar el horneado sin perder esquinas
            dx, dy, dz = x1 - x0, y1 - y0, z1 - z0
            if max(dx, dy, dz) < 0.22:
                continue
            # Evita oclusores excesivamente planos degenerados
            pad = 0.015
            box = (x0 - pad, y0 - pad, z0 - pad, x1 + pad, y1 + pad, z1 + pad)
            bi = len(boxes)
            boxes.append(box)
            gx0 = math.floor(box[0] / cell_size)
            gx1 = math.floor(box[3] / cell_size)
            gy0 = math.floor(box[1] / cell_size)
            gy1 = math.floor(box[4] / cell_size)
            gz0 = math.floor(box[2] / cell_size)
            gz1 = math.floor(box[5] / cell_size)
            # Limita span extremo en techos/suelos muy extensos
            if (gx1 - gx0 + 1) * (gy1 - gy0 + 1) * (gz1 - gz0 + 1) > 128:
                continue
            for gx in range(gx0, gx1 + 1):
                for gy in range(gy0, gy1 + 1):
                    for gz in range(gz0, gz1 + 1):
                        grid.setdefault((gx, gy, gz), []).append(bi)
    return boxes, grid


def bake_model_ao(
    model,
    radius: float = 0.95,
    min_ao: float = 0.32,
    strength: float = 0.85,
) -> None:
    """
    Calcula AO por vértice para un `SceneModel` y lo guarda en `sm.aos`.
    - Materiales emisivos o cristales conservan `ao = 1.0`.
    """
    cell_size = max(1.5, radius * 2.0)
    boxes, grid = _build_occluder_grid(model, cell_size=cell_size)
    emissive_skip = ("glass", "lamp", "glow", "sign", "screen", "clock", "tv_static")

    # Caché por posición+normal redondeada para no recalcular vértices duplicados
    cache: Dict[Tuple[int, int, int, int, int, int], float] = {}

    for mname, sm in model.submeshes.items():
        n_verts = len(sm.positions)
        if n_verts == 0:
            sm.aos = []
            continue
        mat = model.materials.get(mname)
        low = mname.lower()
        if any(tok in low for tok in emissive_skip) or (
            mat and (any(c > 0.2 for c in mat.emissive) or mat.base_color[3] < 0.95)
        ):
            sm.aos = [1.0] * n_verts
            continue

        aos: List[float] = [1.0] * n_verts
        for i in range(n_verts):
            p = sm.positions[i]
            n = sm.normals[i]
            ckey = (
                int(round(p[0] * 12.0)),
                int(round(p[1] * 12.0)),
                int(round(p[2] * 12.0)),
                int(round(n[0] * 4.0)),
                int(round(n[1] * 4.0)),
                int(round(n[2] * 4.0)),
            )
            cached = cache.get(ckey)
            if cached is not None:
                aos[i] = cached
                continue

            ox = p[0] + n[0] * 0.04
            oy = p[1] + n[1] * 0.04
            oz = p[2] + n[2] * 0.04
            gx = math.floor(ox / cell_size)
            gy = math.floor(oy / cell_size)
            gz = math.floor(oz / cell_size)

            seen: set[int] = set()
            candidates: List[int] = []
            for dx_c in (-1, 0, 1):
                for dy_c in (-1, 0, 1):
                    for dz_c in (-1, 0, 1):
                        lst = grid.get((gx + dx_c, gy + dy_c, gz + dz_c))
                        if lst:
                            for bi in lst:
                                if bi not in seen:
                                    seen.add(bi)
                                    candidates.append(bi)

            if not candidates:
                cache[ckey] = 1.0
                aos[i] = 1.0
                continue

            t, b, nn = _build_basis(n)
            occ = 0.0
            total = float(len(_HEMI_DIRS))
            # Acota candidatos extremos para mantener el pipeline rápido
            if len(candidates) > 96:
                candidates = candidates[:96]
            for lx, ly, lz in _HEMI_DIRS:
                rx = t[0] * lx + b[0] * ly + nn[0] * lz
                ry = t[1] * lx + b[1] * ly + nn[1] * lz
                rz = t[2] * lx + b[2] * ly + nn[2] * lz
                best = radius
                for bi in candidates:
                    hit = _ray_hits_box(ox, oy, oz, rx, ry, rz, boxes[bi], best)
                    if hit > 0.0:
                        best = hit
                if best < radius:
                    occ += (1.0 - best / radius)

            val = 1.0 - (occ / total) * strength
            # Contacto sutil cerca de planos de piso y techo
            if abs(n[1]) < 0.35:
                y_mod = p[1] % 3.0
                if y_mod < 0.35:
                    val *= 0.80 + 0.20 * (y_mod / 0.35)
                elif y_mod > 2.65:
                    val *= 0.84 + 0.16 * ((3.0 - y_mod) / 0.35)
            val = max(min_ao, min(1.0, val))
            cache[ckey] = val
            aos[i] = val
        sm.aos = aos
