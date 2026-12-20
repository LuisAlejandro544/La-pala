"""
Script Python que compila el rasterizador por software (tools/rasterizer.c),
renderiza capturas multi-ángulo de la pala, la caja cerrada, la caja abierta
(sola y revelando la pala), la vista isométrica de la casa sin techo y 4 vistas
en primera persona de la historia del juego, guardando hojas PNG en renders/.
"""

from __future__ import annotations

import math
import os
import struct
import subprocess
import sys
import tempfile
from typing import Dict, List, Tuple

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from build_boxes import build_box_closed, build_box_open
from build_house import build_door, build_house
from build_spade import build_spade
from mesh_lib import Material, SceneModel
from textures import generate_all_textures

RASTER_SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "rasterizer.c")
RASTER_BIN = os.path.join(tempfile.gettempdir(), "pala_rasterizer")


def ensure_rasterizer() -> str:
    if not os.path.exists(RASTER_BIN) or os.path.getmtime(RASTER_SRC) > os.path.getmtime(RASTER_BIN):
        subprocess.run(["gcc", "-O2", "-std=c11", RASTER_SRC, "-lm", "-o", RASTER_BIN], check=True)
    return RASTER_BIN


def decode_png_rgba(path: str) -> Tuple[int, int, bytes]:
    """Usa ImageMagick convert para decodificar PNG a RGBA crudo."""
    out = subprocess.check_output(["convert", path, "-depth", "8", "rgba:-"])
    ident = subprocess.check_output(["identify", "-format", "%w %h", path], text=True).strip()
    w, h = map(int, ident.split())
    expected = w * h * 4
    if len(out) != expected:
        raise RuntimeError(f"Tamaño RGBA inesperado para {path}: {len(out)} != {expected}")
    return w, h, out


def render_view(
    scene: SceneModel,
    out_png: str,
    width: int,
    height: int,
    cam_pos: Tuple[float, float, float],
    cam_target: Tuple[float, float, float],
    fov_deg: float = 46.0,
    lights: List[Tuple[Tuple[float, float, float], Tuple[float, float, float], float]] | None = None,
    bg_top: Tuple[float, float, float] = (0.86, 0.88, 0.92),
    bg_bot: Tuple[float, float, float] = (0.58, 0.62, 0.68),
    ambient: float = 0.55,
    cam_up: Tuple[float, float, float] = (0.0, 1.0, 0.0),
) -> str:
    exe = ensure_rasterizer()
    if lights is None:
        lights = [
            ((2.4, 3.2, 2.8), (1.0, 0.97, 0.92), 18.0),
            ((-2.8, 1.8, -1.6), (0.76, 0.85, 1.0), 10.0),
            ((0.0, -0.5, 2.5), (0.96, 0.90, 0.80), 4.0),
        ]

    tex_list: List[Tuple[int, int, bytes]] = []
    tex_map: Dict[str, int] = {}
    mat_list: List[Material] = []
    mat_idx_map: Dict[str, int] = {}

    for mname, sm in scene.submeshes.items():
        if not sm.indices:
            continue
        mat = scene.materials[mname]
        if mat.texture_path and os.path.exists(mat.texture_path) and mat.texture_path not in tex_map:
            tex_map[mat.texture_path] = len(tex_list)
            tex_list.append(decode_png_rgba(mat.texture_path))
        mat_idx_map[mname] = len(mat_list)
        mat_list.append(mat)

    os.makedirs(os.path.dirname(out_png), exist_ok=True)
    with tempfile.NamedTemporaryFile(suffix=".bin", delete=False) as tf:
        bin_path = tf.name
        tf.write(struct.pack("<ii", width, height))
        tf.write(struct.pack("<fff", *cam_pos))
        tf.write(struct.pack("<fff", *cam_target))
        tf.write(struct.pack("<fff", *cam_up))
        tf.write(struct.pack("<ff", fov_deg, ambient))
        tf.write(struct.pack("<fff", *bg_top))
        tf.write(struct.pack("<fff", *bg_bot))

        tf.write(struct.pack("<i", len(tex_list)))
        for tw, th, rgba in tex_list:
            tf.write(struct.pack("<ii", tw, th))
            tf.write(rgba)

        tf.write(struct.pack("<i", len(mat_list)))
        for mat in mat_list:
            tidx = tex_map.get(mat.texture_path, -1) if mat.texture_path else -1
            tf.write(struct.pack(
                "<fffff fff ii",
                mat.base_color[0], mat.base_color[1], mat.base_color[2],
                mat.metallic, mat.roughness,
                mat.emissive[0], mat.emissive[1], mat.emissive[2],
                tidx, 1 if mat.double_sided else 0,
            ))

        tf.write(struct.pack("<i", len(lights)))
        for lpos, lcol, lint in lights:
            tf.write(struct.pack("<fffffff", lpos[0], lpos[1], lpos[2], lcol[0], lcol[1], lcol[2], lint))

        total_tris = sum(len(sm.indices) // 3 for sm in scene.submeshes.values() if sm.indices)
        tf.write(struct.pack("<i", total_tris))
        for mname, sm in scene.submeshes.items():
            if not sm.indices:
                continue
            midx = mat_idx_map[mname]
            for k in range(0, len(sm.indices), 3):
                i0, i1, i2 = sm.indices[k], sm.indices[k + 1], sm.indices[k + 2]
                p0, p1, p2 = sm.positions[i0], sm.positions[i1], sm.positions[i2]
                n0, n1, n2 = sm.normals[i0], sm.normals[i1], sm.normals[i2]
                uv0, uv1, uv2 = sm.uvs[i0], sm.uvs[i1], sm.uvs[i2]
                tf.write(struct.pack(
                    "<fffffffff fffffffff fff fff i",
                    p0[0], p0[1], p0[2], p1[0], p1[1], p1[2], p2[0], p2[1], p2[2],
                    n0[0], n0[1], n0[2], n1[0], n1[1], n1[2], n2[0], n2[1], n2[2],
                    uv0[0], uv1[0], uv2[0], uv0[1], uv1[1], uv2[1],
                    midx,
                ))

    ppm_path = bin_path.replace(".bin", ".ppm")
    try:
        subprocess.run([exe, bin_path, ppm_path], check=True)
        subprocess.run(["convert", ppm_path, out_png], check=True)
    finally:
        for p in (bin_path, ppm_path):
            if os.path.exists(p):
                os.remove(p)
    return out_png


def make_grid(images: List[str], out_png: str, tile: str = "2x2", bg: str = "#1c1f26") -> None:
    subprocess.run(
        ["montage", *images, "-tile", tile, "-geometry", "+6+6", "-background", bg, out_png],
        check=True,
    )


def add_studio_floor(scene: SceneModel, size: float = 3.0, color=(0.88, 0.87, 0.85, 1.0)) -> SceneModel:
    s = SceneModel(scene.name + "_studio")
    s.ensure_material(Material("studio_floor_mat", base_color=color, roughness=0.92))
    s.add_box("studio_floor_mat", (0.0, -0.02, 0.0), (size, 0.04, size))
    s.merge(scene)
    return s


def main() -> None:
    tex_dir = os.path.join(ROOT, "assets", "textures")
    out_dir = os.path.join(ROOT, "renders")
    tmp_dir = os.path.join(out_dir, "_frames")
    os.makedirs(tmp_dir, exist_ok=True)

    tex = generate_all_textures(tex_dir)
    spade = build_spade(tex)
    box_closed = build_box_closed(tex)
    box_open = build_box_open(tex)
    door_bed = build_door(tex, "door_bed", dark=False)
    door_front = build_door(tex, "door_front", dark=True)

    studio_lights = [
        ((2.2, 3.0, 2.6), (1.0, 0.96, 0.90), 5.6),
        ((-2.6, 2.4, 1.6), (0.84, 0.90, 1.0), 3.0),
        ((0.0, 1.8, -2.6), (0.96, 0.92, 0.88), 3.4),
    ]

    # 1. Hoja de vistas de la PALA (horizontal como la referencia + 3/4 + dorso + detalle)
    print("Renderizando hoja de la pala...")
    spade_horiz = SceneModel("spade_horiz")
    spade_horiz.merge(spade, pos=(-0.44, 0.0, 0.0), rz=-math.pi * 0.5)
    f1 = render_view(spade_horiz, os.path.join(tmp_dir, "spade_front.png"), 560, 420, (0.0, 0.02, 1.24), (0.0, 0.0, 0.0), 42.0, studio_lights, (0.94, 0.94, 0.95), (0.82, 0.84, 0.87), 0.52)
    f2 = render_view(spade_horiz, os.path.join(tmp_dir, "spade_back.png"), 560, 420, (0.0, 0.02, -1.24), (0.0, 0.0, 0.0), 42.0, studio_lights, (0.94, 0.94, 0.95), (0.82, 0.84, 0.87), 0.52)
    f3 = render_view(spade_horiz, os.path.join(tmp_dir, "spade_34.png"), 560, 420, (0.68, 0.40, 0.82), (-0.04, 0.0, 0.0), 44.0, studio_lights, (0.94, 0.94, 0.95), (0.82, 0.84, 0.87), 0.52)
    f4 = render_view(spade_horiz, os.path.join(tmp_dir, "spade_detail.png"), 560, 420, (-0.28, 0.14, 0.50), (-0.28, 0.0, 0.01), 40.0, studio_lights, (0.94, 0.94, 0.95), (0.82, 0.84, 0.87), 0.52)
    make_grid([f1, f2, f3, f4], os.path.join(out_dir, "spade_sheet.png"), "2x2", "#20242c")

    # 2. Hoja de vistas de las CAJAS (cerrada, abierta estilo ref, lado, y revelación con pala)
    print("Renderizando hoja de cajas (cerrada, abierta y revelación)...")
    bc_s = add_studio_floor(box_closed, color=(0.76, 0.76, 0.78, 1.0))
    bo_s = add_studio_floor(box_open, color=(0.76, 0.76, 0.78, 1.0))
    bo_spade = add_studio_floor(box_open, color=(0.76, 0.76, 0.78, 1.0))
    bo_spade.merge(spade, pos=(0.0, 0.24, -0.02), rx=0.22, ry=0.45, rz=-0.16)

    b1 = render_view(bc_s, os.path.join(tmp_dir, "box_closed_34.png"), 560, 420, (0.68, 0.72, 0.84), (0.0, 0.21, 0.0), 44.0, studio_lights, (0.92, 0.92, 0.94), (0.80, 0.81, 0.84), 0.36)
    b2 = render_view(bo_s, os.path.join(tmp_dir, "box_open_ref.png"), 560, 420, (0.56, 0.98, 0.72), (0.0, 0.26, 0.0), 46.0, studio_lights, (0.92, 0.92, 0.94), (0.80, 0.81, 0.84), 0.36)
    b3 = render_view(bo_s, os.path.join(tmp_dir, "box_open_side.png"), 560, 420, (1.02, 0.42, 0.22), (0.0, 0.26, 0.0), 44.0, studio_lights, (0.92, 0.92, 0.94), (0.80, 0.81, 0.84), 0.36)
    b4 = render_view(bo_spade, os.path.join(tmp_dir, "box_reveal.png"), 560, 420, (0.68, 1.08, 0.96), (0.0, 0.44, 0.0), 46.0, studio_lights, (0.92, 0.92, 0.94), (0.80, 0.81, 0.84), 0.36)
    make_grid([b1, b2, b3, b4], os.path.join(out_dir, "boxes_sheet.png"), "2x2", "#20242c")

    # 3. Vista isométrica de la casa de 2 pisos sin techo (layout completo + patio)
    print("Renderizando vista isométrica de la casa de 2 pisos...")
    house_cut, manifest = build_house(tex, include_ceiling=False, cutaway=True)
    door_patio = build_door(tex, "door_patio", dark=True)
    house_cut.merge(door_front, pos=tuple(manifest["doors"]["front"]["hinge"]), ry=math.radians(96.0))
    house_cut.merge(door_patio, pos=tuple(manifest["doors"]["patio"]["hinge"]), ry=math.radians(-70.0))
    house_cut.merge(box_closed, pos=tuple(manifest["props"]["box_porch"]["position"]), ry=math.radians(12.0))
    house_lights = [
        ((0.80, 4.5, 6.2), (0.62, 0.74, 1.0), 8.5),
        ((-2.0, 6.5, -5.5), (0.58, 0.72, 0.98), 10.5),
        ((1.55, 2.2, -1.15), (1.0, 0.88, 0.68), 6.2),
        ((-3.8, 2.2, 1.8), (1.0, 0.82, 0.56), 5.0),
        ((4.9, 5.5, 2.0), (0.76, 0.84, 1.0), 9.0),
    ]
    render_view(
        house_cut,
        os.path.join(out_dir, "house_cutaway.png"),
        960, 620,
        (0.8, 12.2, 12.4),
        (0.6, 0.6, -1.2),
        48.0,
        house_lights,
        (0.05, 0.08, 0.16),
        (0.10, 0.14, 0.24),
        0.26,
    )

    # 4. Cuatro vistas en primera persona siguiendo el terror de las 3:33 AM
    print("Renderizando 4 vistas en primera persona de la casa de 2 pisos...")
    def make_story_house(bed_open: bool, front_open: bool, box_state: str) -> SceneModel:
        h, _ = build_house(tex, include_ceiling=True, cutaway=False)
        h.merge(door_bed, pos=(1.0, 3.0, 1.55), ry=math.radians(5.0 if bed_open else -90.0))
        h.merge(door_front, pos=(0.34, 0.0, 4.6), ry=math.radians(102.0 if front_open else 0.0))
        h.merge(door_patio, pos=(-2.90, 0.0, -3.4), ry=math.radians(-85.0))
        if box_state == "porch":
            h.merge(box_closed, pos=(0.80, 0.016, 5.22), ry=math.radians(12.0))
        elif box_state == "kitchen_open_spade":
            h.merge(box_open, pos=(1.55, 0.885, -1.15), ry=math.radians(18.0))
            h.merge(spade, pos=(1.55, 1.04, -1.15), rx=0.22, ry=-0.82, rz=-0.18)
        return h

    night_lights = [
        ((-4.02, 3.72, 2.52), (1.0, 0.14, 0.12), 2.8),    # reloj 3:33 AM rojo
        ((-1.68, 4.15, 0.18), (0.45, 0.80, 1.0), 4.0),    # monitor/RGB PC gamer
        ((-1.90, 5.05, 2.00), (1.0, 0.84, 0.62), 2.6),    # luz dormitorio tenue
        ((1.55, 1.98, -1.15), (1.0, 0.88, 0.68), 4.8),    # isla cocina
        ((-1.42, 1.02, 1.65), (0.68, 0.78, 1.0), 2.6),    # estática TV
        ((0.80, 3.4, 7.2), (0.48, 0.62, 0.96), 4.8),      # luna porche
        ((-1.65, 2.18, -4.0), (1.0, 0.80, 0.52), 4.6),    # farol patio
    ]

    v1 = render_view(make_story_house(False, False, "porch"), os.path.join(tmp_dir, "fp1_bedroom_pc.png"), 560, 380, (-3.15, 4.42, 2.55), (-1.45, 4.05, -0.25), 66.0, night_lights, (0.02, 0.03, 0.06), (0.03, 0.03, 0.05), 0.16)
    v2 = render_view(make_story_house(False, False, "porch"), os.path.join(tmp_dir, "fp2_clock_333.png"), 560, 380, (-3.25, 3.92, 2.55), (-4.20, 3.63, 2.52), 54.0, night_lights, (0.02, 0.03, 0.06), (0.03, 0.03, 0.05), 0.16)
    v3 = render_view(make_story_house(True, True, "kitchen_open_spade"), os.path.join(tmp_dir, "fp3_kitchen_spade.png"), 560, 380, (0.45, 1.72, 0.10), (1.55, 1.25, -1.15), 62.0, night_lights, (0.02, 0.03, 0.07), (0.04, 0.04, 0.06), 0.15)
    v4 = render_view(make_story_house(True, True, "porch"), os.path.join(tmp_dir, "fp4_patio_living.png"), 560, 380, (-2.65, 1.55, -2.10), (1.20, 0.65, -6.40), 66.0, night_lights, (0.03, 0.05, 0.11), (0.05, 0.06, 0.10), 0.18)
    make_grid([v1, v2, v3, v4], os.path.join(out_dir, "house_gameplay.png"), "2x2", "#0b0d14")

    print("Capturas completadas en:", out_dir)


if __name__ == "__main__":
    main()
