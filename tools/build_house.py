"""
Generador 3D de la casa de 2 PISOS con atmósfera de terror (3:33 AM) para "La pala":

PLANTA ALTA (Y = 3.00 .. 5.80):
- Dormitorio gamer ampliado (X: -4.8 a 1.0, Z: -0.8 a 4.6 — 5.8m x 5.4m):
  cama, velador con reloj digital rojo marcando 3:33 AM (emisivo), escritorio con
  PC GAMER (gabinete panorámico RGB con ventiladores arcoíris, monitor con comentarios
  ragebait, teclado RGB, mouse y banquito de plástico "verdadera silla gamer"), póster retro, armario, ventana de noche y puerta.
- Baño superior (cerrado, para realismo de casa común) y pasillo/descanso superior.
- Escalera de madera amplia (X: 4.10 a 5.86, Z: -1.50 a 3.00) con baranda.

PLANTA BAJA (Y = 0.00 .. 2.88):
- Sala de estar (X: -4.8 a -0.6, Z: -3.4 a 4.6): sofá en L, mesa ratona,
  alfombra, televisor con estática de madrugada, librero, lámpara de pie y
  puerta al patio trasero.
- Entrada y pasillo (X: -0.6 a 3.9, Z: 1.2 a 4.6): cuadro, perchero, puerta
  principal hacia el porche donde aparece la caja cerrada.
- Cocina (X: -0.6 a 3.9, Z: -3.4 a 1.2): piso ajedrezado, refrigerador,
  encimera en L, estufa con campana, fregadero, isla central donde se abre la caja
  y aparece la pala, banquetas y lámpara colgante.

EXTERIORES:
- Porche delantero (X: -1.4 a 3.0, Z: 4.6 a 6.5) y jardín frontal oscuro.
- Patio trasero cercado (X: -4.8 a 6.0, Z: -9.4 a -3.4): piso de concreto,
  mesa de patio, cerca de madera, parterres con montículo de tierra misterioso,
  árboles sombríos y farol exterior.

Exporta puertas móviles (door_bedroom, door_front, door_patio) y genera
`assets/scene_manifest.json` con alturas de piso/escalera (`walk_surfaces`),
interruptores de luz (`switches`), 12 luces dinámicas, interactuables y AABBs.
"""

from __future__ import annotations

import math
from typing import Dict, List, Tuple

from build_setup import add_office_monitor, add_pc_tower, add_plastic_stool, register_setup_materials
from mesh_lib import Material, SceneModel

FLOOR_H = 3.00
ATTIC_Y = 6.00
WALL_H_GF = 2.88
WALL_H_UF = 2.88
WALL_H_ATTIC_KNEE = 1.35
ATTIC_PEAK_Y = ATTIC_Y + 3.35
SLAB_T = 0.12
WALL_T = 0.16


def _register_house_materials(model: SceneModel, tex: Dict[str, str]) -> None:
    mats = [
        Material("floor_wood_mat", texture_path=tex["floor_wood"], roughness=0.72),
        Material("floor_tile_mat", texture_path=tex["floor_kitchen_tile"], roughness=0.48),
        Material("wall_plaster_mat", texture_path=tex["wall_plaster"], base_color=(0.76, 0.74, 0.70, 1.0), roughness=0.90),
        Material("wall_kitchen_mat", texture_path=tex["wall_kitchen"], base_color=(0.78, 0.78, 0.74, 1.0), roughness=0.74),
        Material("wall_exterior_mat", base_color=(0.34, 0.34, 0.37, 1.0), roughness=0.94),
        Material("ceiling_mat", base_color=(0.68, 0.66, 0.64, 1.0), roughness=0.96),
        Material("trim_white_mat", base_color=(0.76, 0.74, 0.71, 1.0), roughness=0.66),
        Material("walnut_mat", texture_path=tex["walnut_wood"], roughness=0.60),
        Material("countertop_mat", texture_path=tex["countertop"], roughness=0.38),
        Material("blanket_mat", texture_path=tex["blanket_fabric"], roughness=0.92),
        Material("pillow_mat", base_color=(0.82, 0.80, 0.78, 1.0), roughness=0.90),
        Material("rug_mat", base_color=(0.42, 0.24, 0.22, 1.0), roughness=0.96),
        Material("sofa_mat", base_color=(0.24, 0.26, 0.32, 1.0), roughness=0.94),
        Material("steel_mat", base_color=(0.64, 0.66, 0.70, 1.0), metallic=0.85, roughness=0.30),
        Material("brass_mat", base_color=(0.76, 0.60, 0.28, 1.0), metallic=0.88, roughness=0.28),
        Material("dark_metal_mat", base_color=(0.12, 0.12, 0.15, 1.0), metallic=0.65, roughness=0.42),
        Material("gamer_red_mat", base_color=(0.68, 0.14, 0.18, 1.0), roughness=0.55),
        Material("porch_stone_mat", base_color=(0.40, 0.39, 0.38, 1.0), roughness=0.92),
        Material("patio_mat", texture_path=tex["patio_concrete"], roughness=0.90),
        Material("fence_mat", texture_path=tex["fence_wood"], roughness=0.94),
        Material("dirt_mat", base_color=(0.24, 0.17, 0.11, 1.0), roughness=0.98),
        Material("lawn_mat", base_color=(0.14, 0.22, 0.14, 1.0), roughness=0.98),
        Material("tree_dark_mat", base_color=(0.09, 0.13, 0.09, 1.0), roughness=0.96),
        Material("doormat_mat", texture_path=tex["doormat"], roughness=0.96),
        Material("wall_art_mat", texture_path=tex["wall_art"], roughness=0.65),
        Material("poster_gamer_mat", texture_path=tex["poster_gamer"], roughness=0.62),
        Material("glass_night_mat", texture_path=tex["night_sky_window"], roughness=0.14, emissive=(0.14, 0.18, 0.30)),
        Material("lamp_glow_mat", base_color=(1.0, 0.88, 0.68, 1.0), roughness=0.20, emissive=(0.85, 0.72, 0.45)),
        Material("lamp_shade_mat", base_color=(0.80, 0.74, 0.62, 1.0), roughness=0.78),
        Material("switch_plate_mat", base_color=(0.86, 0.84, 0.80, 1.0), roughness=0.52),
        Material("switch_led_mat", base_color=(0.35, 0.95, 0.55, 1.0), roughness=0.20, emissive=(0.28, 0.88, 0.46)),
        # Elementos emisivos icónicos del dormitorio gamer a las 3:33 AM
        Material("clock_333_mat", texture_path=tex["clock_333"], roughness=0.18, emissive=(0.98, 0.18, 0.16)),
        Material("pc_monitor_mat", texture_path=tex["pc_monitor"], roughness=0.22, emissive=(0.55, 0.65, 0.92)),
        Material("pc_keyboard_mat", texture_path=tex["pc_keyboard"], roughness=0.35, emissive=(0.52, 0.62, 0.88)),
        Material("rgb_panel_mat", texture_path=tex["rgb_panel"], roughness=0.20, emissive=(0.68, 0.44, 0.92)),
        Material("tv_static_mat", texture_path=tex["tv_static"], roughness=0.25, emissive=(0.56, 0.62, 0.72)),
        Material("roof_shingle_mat", base_color=(0.18, 0.19, 0.23, 1.0), roughness=0.95),
        Material("crate_wood_mat", base_color=(0.48, 0.36, 0.22, 1.0), roughness=0.88),
        Material("dusty_steel_mat", base_color=(0.34, 0.36, 0.40, 1.0), metallic=0.65, roughness=0.58),
    ]
    for m in mats:
        model.ensure_material(m)
    register_setup_materials(model, tex)


def _add_wall_segment(
    model: SceneModel,
    x0: float,
    z0: float,
    x1: float,
    z1: float,
    h0: float,
    h1: float,
    thick: float,
    mat_name: str,
    colliders: List[dict],
    add_collider: bool = True,
    add_baseboard: bool = True,
    floor_base: float = 0.0,
) -> None:
    cx, cz = (x0 + x1) * 0.5, (z0 + z1) * 0.5
    cy = (h0 + h1) * 0.5
    dx, dz = abs(x1 - x0), abs(z1 - z0)
    sx = dx if dx > dz else thick
    sz = dz if dz >= dx else thick
    model.add_box(mat_name, (cx, cy, cz), (sx, h1 - h0, sz), uv_scale=0.50)
    if add_baseboard and abs(h0 - floor_base) <= 0.02:
        model.add_box("trim_white_mat", (cx, floor_base + 0.055, cz), (sx + 0.016, 0.11, sz + 0.016), uv_scale=1.0)
    if add_collider:
        colliders.append({
            "min": [round(cx - sx * 0.5, 4), round(h0, 4), round(cz - sz * 0.5, 4)],
            "max": [round(cx + sx * 0.5, 4), round(h1, 4), round(cz + sz * 0.5, 4)],
        })


def _add_light_switch(model: SceneModel, pos: Tuple[float, float, float], axis: str = "x") -> None:
    """Interruptor de pared visible en la oscuridad con diminuto piloto LED verde."""
    x, y, z = pos
    if axis == "x":
        model.add_box("switch_plate_mat", (x, y, z), (0.028, 0.15, 0.10))
        model.add_box("dark_metal_mat", (x, y + 0.01, z), (0.036, 0.055, 0.032))
        model.add_box("switch_led_mat", (x, y - 0.042, z), (0.038, 0.016, 0.016))
    else:
        model.add_box("switch_plate_mat", (x, y, z), (0.10, 0.15, 0.028))
        model.add_box("dark_metal_mat", (x, y + 0.01, z), (0.032, 0.055, 0.036))
        model.add_box("switch_led_mat", (x, y - 0.042, z), (0.016, 0.016, 0.038))


def build_door(
    tex: Dict[str, str],
    name: str,
    width: float = 0.92,
    height: float = 2.12,
    dark: bool = False,
) -> SceneModel:
    """
    Puerta con bisagra en X=0, Z=0 (hoja se extiende hacia +X en reposo).
    Se exporta separada para rotación en eje Y desde el motor Rust/Vulkan.
    """
    model = SceneModel(name)
    _register_house_materials(model, tex)
    mat_body = "walnut_mat" if dark else "trim_white_mat"
    thick = 0.055

    model.add_box(mat_body, (width * 0.5, height * 0.5, 0.0), (width, height, thick), uv_scale=0.7)
    for py, ph in ((0.56, 0.72), (1.48, 0.74)):
        panel_mat = "walnut_mat" if dark else "wall_plaster_mat"
        model.add_box(panel_mat, (width * 0.5, py, thick * 0.52), (width * 0.66, ph, 0.012), uv_per_face=True)
        model.add_box(panel_mat, (width * 0.5, py, -thick * 0.52), (width * 0.66, ph, 0.012), uv_per_face=True)
    for sz in (-1.0, 1.0):
        model.add_cylinder("brass_mat", (width - 0.11, 1.00, sz * 0.025), (width - 0.11, 1.00, sz * 0.068), 0.014, 0.014, segments=12)
        model.add_box("brass_mat", (width - 0.155, 1.00, sz * 0.072), (0.115, 0.024, 0.018))
    if dark:
        model.add_cylinder("brass_mat", (width * 0.5, 1.56, -0.032), (width * 0.5, 1.56, 0.032), 0.015, 0.015, segments=12)
    return model


def build_wardrobe_door(
    tex: Dict[str, str],
    width: float = 0.65,
    height: float = 2.04,
) -> SceneModel:
    """
    Puerta reutilizable de armario con bisagra en X=0, Z=0 (hoja se extiende hacia +X).
    Permite abrir y cerrar ambos armarios (dormitorio y entrada) desde Rust/Vulkan.
    """
    model = SceneModel("puerta_armario")
    _register_house_materials(model, tex)
    thick = 0.036
    model.add_box("walnut_mat", (width * 0.5, height * 0.5, 0.0), (width, height, thick), uv_scale=0.85)
    # Molduras decorativas sutiles en ambas caras
    for py, ph in ((0.54, 0.72), (1.46, 0.76)):
        model.add_box("trim_white_mat", (width * 0.5, py, thick * 0.54), (width * 0.70, ph, 0.008))
        model.add_box("walnut_mat", (width * 0.5, py, thick * 0.62), (width * 0.60, ph - 0.08, 0.008))
    # Tirador metálico en el borde libre (X cercano a width)
    for sz in (-1.0, 1.0):
        model.add_box("brass_mat", (width - 0.07, 1.02, sz * 0.030), (0.022, 0.18, 0.022))
    return model


def build_window_sash(
    tex: Dict[str, str],
    width: float = 0.80,
    height: float = 1.24,
) -> SceneModel:
    """
    Hoja reutilizable de ventana batiente con bisagra en X=0, Z=0 (se extiende hacia +X).
    Permite animar la apertura física de las ventanas de escape desde Rust/Vulkan 1.1.
    """
    model = SceneModel("hoja_ventana")
    _register_house_materials(model, tex)
    frame_t = 0.055
    frame_d = 0.055
    # Marco blanco perimetral (montantes verticales y travesaños)
    model.add_box("trim_white_mat", (frame_t * 0.5, height * 0.5, 0.0), (frame_t, height, frame_d))
    model.add_box("trim_white_mat", (width - frame_t * 0.5, height * 0.5, 0.0), (frame_t, height, frame_d))
    model.add_box("trim_white_mat", (width * 0.5, frame_t * 0.5, 0.0), (width, frame_t, frame_d))
    model.add_box("trim_white_mat", (width * 0.5, height - frame_t * 0.5, 0.0), (width, frame_t, frame_d))
    # Cruceta central horizontal para lectura clara al abrir
    model.add_box("trim_white_mat", (width * 0.5, height * 0.5, 0.0), (width - frame_t * 1.4, 0.038, 0.042))
    # Cristal nocturno embebido en el centro de la hoja
    model.add_box(
        "glass_night_mat",
        (width * 0.5, height * 0.5, 0.0),
        (width - frame_t * 1.6, height - frame_t * 1.6, 0.018),
        uv_per_face=True,
    )
    # Picaporte de latón en el borde libre (lado interior +Z y exterior -Z)
    for sz in (-1.0, 1.0):
        model.add_box("brass_mat", (width - 0.06, height * 0.46, sz * 0.036), (0.020, 0.11, 0.020))
    return model


def build_attic_ladder(tex: Dict[str, str]) -> SceneModel:
    """
    Escalera retráctil de madera para la trampilla del ático en el nicho sur del
    pasillo alto (X: 2.04..2.96, Z: 4.00 Y=3.00 -> Z: 2.60 Y=6.00).
    Se exporta separada para dibujarla únicamente cuando la trampilla está abierta.
    """
    model = SceneModel("escalera_atico")
    _register_house_materials(model, tex)
    x_left, x_right = 2.12, 2.88
    cx = (x_left + x_right) * 0.5
    z_bot, y_bot = 4.00, FLOOR_H
    z_top, y_top = 2.60, ATTIC_Y
    # Largueros laterales inclinados de nogal
    for lx in (x_left, x_right):
        model.add_cylinder("walnut_mat", (lx, y_bot, z_bot), (lx, y_top, z_top), 0.042, 0.042, segments=8)
        # Soportes metálicos en la base y el borde superior
        model.add_box("dark_metal_mat", (lx, y_bot + 0.03, z_bot), (0.09, 0.06, 0.12))
        model.add_box("brass_mat", (lx, y_top - 0.06, z_top), (0.08, 0.10, 0.10))
    # 10 peldaños planos de madera con huella contrastada
    rungs = 10
    for i in range(rungs):
        t = (i + 0.5) / rungs
        ry = y_bot + (y_top - y_bot) * t
        rz = z_bot + (z_top - z_bot) * t
        model.add_box("walnut_mat", (cx, ry, rz), (x_right - x_left - 0.02, 0.042, 0.16), uv_scale=0.85)
        model.add_box("floor_wood_mat", (cx, ry + 0.024, rz), (x_right - x_left - 0.04, 0.012, 0.14), uv_scale=0.85)
    return model



def build_house(tex: Dict[str, str], include_ceiling: bool = False, cutaway: bool = False) -> Tuple[SceneModel, dict]:
    """Construye la casa de 2 pisos completa y su manifiesto de escena."""
    model = SceneModel("casa_2pisos")
    _register_house_materials(model, tex)
    colliders: List[dict] = []
    walk_surfaces: List[dict] = []

    X0, X1 = -4.8, 6.0
    Z0, Z1 = -3.4, 4.6
    Y1 = FLOOR_H

    # ==================================================================
    # SUPERFICIES CAMINABLES (altura Y por zona + rampa de escalera)
    # ==================================================================
    # Planta baja completa + porche + jardín frontal + patio trasero
    walk_surfaces.append({
        "name": "ground_and_yards",
        "kind": "flat",
        "min_x": -5.4,
        "max_x": 6.4,
        "min_z": -9.8,
        "max_z": 10.6,
        "y0": 0.0,
        "y1": 0.0,
    })
    # Planta alta sólida (todo excepto hueco de escalera X: 4.05..5.95, Z: -1.50..4.55)
    walk_surfaces.append({
        "name": "upper_west",
        "kind": "flat",
        "min_x": -4.8,
        "max_x": 4.05,
        "min_z": -3.4,
        "max_z": 4.6,
        "y0": Y1,
        "y1": Y1,
    })
    walk_surfaces.append({
        "name": "upper_north_landing",
        "kind": "flat",
        "min_x": 4.05,
        "max_x": 6.0,
        "min_z": -3.4,
        "max_z": -1.50,
        "y0": Y1,
        "y1": Y1,
    })
    # Escalera rampa: alineada exactamente con la cara superior de cada escalón
    # (Z = -1.50 -> Y = 3.00 ; Z = 3.00 -> Y = 0.00)
    walk_surfaces.append({
        "name": "main_stairs",
        "kind": "ramp_z",
        "min_x": 4.10,
        "max_x": 5.92,
        "min_z": -1.50,
        "max_z": 3.00,
        "y0": Y1,  # altura en min_z (-1.50)
        "y1": 0.0, # altura en max_z (3.00)
    })
    # Ático (Y = 6.00) con hueco de trampilla en nicho sur (X: 2.04..2.96, Z: 2.60..4.00)
    walk_surfaces.append({
        "name": "attic_west",
        "kind": "flat",
        "min_x": -4.8,
        "max_x": 2.04,
        "min_z": -3.4,
        "max_z": 4.6,
        "y0": ATTIC_Y,
        "y1": ATTIC_Y,
    })
    walk_surfaces.append({
        "name": "attic_east",
        "kind": "flat",
        "min_x": 2.96,
        "max_x": 6.0,
        "min_z": -3.4,
        "max_z": 4.6,
        "y0": ATTIC_Y,
        "y1": ATTIC_Y,
    })
    walk_surfaces.append({
        "name": "attic_north",
        "kind": "flat",
        "min_x": 2.04,
        "max_x": 2.96,
        "min_z": -3.4,
        "max_z": 2.60,
        "y0": ATTIC_Y,
        "y1": ATTIC_Y,
    })
    walk_surfaces.append({
        "name": "attic_south",
        "kind": "flat",
        "min_x": 2.04,
        "max_x": 2.96,
        "min_z": 4.00,
        "max_z": 4.6,
        "y0": ATTIC_Y,
        "y1": ATTIC_Y,
    })
    # Escalera retráctil del ático: Z = 4.00 (Y=3.00) sube hacia el norte hasta Z = 2.60 (Y=6.00)
    walk_surfaces.append({
        "name": "attic_stairs",
        "kind": "ramp_z",
        "min_x": 2.04,
        "max_x": 2.96,
        "min_z": 2.60,
        "max_z": 4.00,
        "y0": ATTIC_Y,
        "y1": Y1,
    })

    # ==================================================================
    # PISOS FÍSICOS (sin solapamientos z-fighting)
    # ==================================================================
    # Planta baja: sala/pasillo madera + cocina baldosa sin superponer caras superiores
    model.add_box("floor_wood_mat", (-2.7, -0.05, 0.6), (4.2, 0.10, 8.0), uv_scale=0.60)
    model.add_box("floor_wood_mat", (1.65, -0.05, 2.9), (4.5, 0.10, 3.4), uv_scale=0.60)
    model.add_box("floor_wood_mat", (4.95, -0.05, 0.6), (2.1, 0.10, 8.0), uv_scale=0.60)
    model.add_box("floor_tile_mat", (1.65, -0.046, -1.1), (4.5, 0.10, 4.6), uv_scale=0.65)

    # Porche delantero + jardín frontal oscuro + felpudo
    model.add_box("porch_stone_mat", (0.80, -0.06, 5.55), (4.4, 0.12, 1.9), uv_scale=0.55)
    model.add_box("lawn_mat", (0.60, -0.14, 7.8), (16.0, 0.10, 7.0), uv_scale=0.28)
    model.add_box("doormat_mat", (0.80, 0.008, 5.22), (0.90, 0.016, 0.54), uv_per_face=True)

    # Patio trasero (X: -4.8..6.0, Z: -9.4..-3.4)
    model.add_box("patio_mat", (-1.5, -0.06, -5.8), (6.8, 0.12, 4.8), uv_scale=0.45)
    model.add_box("lawn_mat", (3.6, -0.08, -6.4), (4.8, 0.10, 6.0), uv_scale=0.32)
    model.add_box("lawn_mat", (-1.5, -0.08, -8.8), (6.8, 0.10, 1.2), uv_scale=0.32)

    # Losa del segundo piso (con hueco exacto para escalera en X:4.05..6.0, Z:-1.50..4.6)
    if not cutaway:
        model.add_box("floor_wood_mat", (-0.375, Y1 - SLAB_T * 0.5, 0.6), (8.85, SLAB_T, 8.0), uv_scale=0.60)
        model.add_box("floor_wood_mat", (5.025, Y1 - SLAB_T * 0.5, -2.45), (1.95, SLAB_T, 1.90), uv_scale=0.60)

    # Losa del ático / techo del 2do piso (con hueco de trampilla X:2.04..2.96, Z:2.60..4.00)
    if include_ceiling and not cutaway:
        sy = ATTIC_Y - SLAB_T * 0.5
        # Oeste (X: -4.8..2.04, Z: -3.4..4.6)
        model.add_box("floor_wood_mat", (-1.38, sy, 0.6), (6.84, SLAB_T, 8.0), uv_scale=0.58)
        # Este (X: 2.96..6.0, Z: -3.4..4.6)
        model.add_box("floor_wood_mat", (4.48, sy, 0.6), (3.04, SLAB_T, 8.0), uv_scale=0.58)
        # Norte sobre pasillo y baño (X: 2.04..2.96, Z: -3.4..2.60)
        model.add_box("floor_wood_mat", (2.50, sy, -0.40), (0.92, SLAB_T, 6.00), uv_scale=0.58)
        # Sur junto a pared exterior (X: 2.04..2.96, Z: 4.00..4.6)
        model.add_box("floor_wood_mat", (2.50, sy, 4.30), (0.92, SLAB_T, 0.60), uv_scale=0.58)

    # ==================================================================
    # PAREDES PERIMETRALES PLANTA BAJA (Y: 0 .. 2.88)
    # ==================================================================
    # Sur (Z = 4.6) con puerta principal en X: 0.34..1.26
    _add_wall_segment(model, X0, Z1, 0.34, Z1, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, 1.26, Z1, X1, Z1, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, 0.34, Z1, 1.26, Z1, 2.12, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False)
    model.add_box("walnut_mat", (0.32, 1.06, Z1), (0.07, 2.14, 0.22))
    model.add_box("walnut_mat", (1.28, 1.06, Z1), (0.07, 2.14, 0.22))
    model.add_box("walnut_mat", (0.80, 2.14, Z1), (1.04, 0.07, 0.22))

    # Columnas y techo del porche delantero
    for px in (-1.15, 2.75):
        model.add_box("trim_white_mat", (px, 1.38, 6.32), (0.18, 2.76, 0.18))
    model.add_box("wall_exterior_mat", (0.80, 2.78, 5.55), (4.4, 0.14, 1.9))

    # Norte (Z = -3.4) con puerta al patio en X: -2.90..-1.98
    _add_wall_segment(model, X0, Z0, -2.90, Z0, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -1.98, Z0, -0.60, Z0, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -2.90, Z0, -1.98, Z0, 2.12, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False)
    model.add_box("walnut_mat", (-2.92, 1.06, Z0), (0.07, 2.14, 0.22))
    model.add_box("walnut_mat", (-1.96, 1.06, Z0), (0.07, 2.14, 0.22))
    model.add_box("walnut_mat", (-2.44, 2.14, Z0), (1.04, 0.07, 0.22))
    _add_wall_segment(model, -0.60, Z0, X1, Z0, 0.0, WALL_H_GF, WALL_T, "wall_kitchen_mat", colliders)

    # Oeste (X = -4.8) con ventana oscura de madrugada en la sala (hojas animadas en window_sash.glb)
    _add_wall_segment(model, X0, Z0, X0, 0.2, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, X0, 1.8, X0, Z1, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, X0, 0.2, X0, 1.8, 0.0, 0.92, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, X0, 0.2, X0, 1.8, 2.15, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False)
    model.add_box("trim_white_mat", (X0 + 0.08, 0.92, 1.0), (0.24, 0.05, 1.68))

    # Este (X = 6.0) con ventana oscura junto a la escalera
    _add_wall_segment(model, X1, Z0, X1, -2.0, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, X1, -0.6, X1, Z1, 0.0, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, X1, -2.0, X1, -0.6, 0.0, 1.05, WALL_T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, X1, -2.0, X1, -0.6, 2.18, WALL_H_GF, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False)
    model.add_box("glass_night_mat", (X1 + 0.02, 1.61, -1.3), (0.04, 1.12, 1.40), uv_per_face=True)

    # Tabique sala / cocina-entrada (X = -0.6) con arco enorme en Z: -0.9..2.9
    _add_wall_segment(model, -0.6, Z0, -0.6, -0.9, 0.0, WALL_H_GF, 0.14, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -0.6, 2.9, -0.6, Z1, 0.0, WALL_H_GF, 0.14, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -0.6, -0.9, -0.6, 2.9, 2.32, WALL_H_GF, 0.14, "wall_plaster_mat", colliders, add_baseboard=False)
    model.add_box("trim_white_mat", (-0.6, 1.16, -0.9), (0.18, 2.32, 0.06))
    model.add_box("trim_white_mat", (-0.6, 1.16, 2.9), (0.18, 2.32, 0.06))

    # Interruptores de luz planta baja
    _add_light_switch(model, (-0.12, 1.25, 4.49), axis="z")   # entrada
    _add_light_switch(model, (-0.49, 1.25, 2.96), axis="x")   # cocina
    _add_light_switch(model, (-0.71, 1.25, 2.96), axis="x")   # sala
    _add_light_switch(model, (-1.66, 1.25, -3.28), axis="z")  # patio

    # ==================================================================
    # ESCALERA DE MADERA OPTIMIZADA (Y: 3.00 en Z=-1.50 -> Y: 0.00 en Z=3.00)
    # Escalones individuales sin solaparse en Z/X ni extenderse hasta Y=0
    # para eliminar z-fighting y reducir drásticamente el overdraw en móvil.
    # ==================================================================
    num_steps = 15
    sx_center = 5.015
    sw = 1.81  # va rasante desde X=4.11 hasta pared este X=5.92
    step_d = 4.50 / num_steps
    step_h = Y1 / num_steps
    tread_t = 0.042
    for i in range(num_steps):
        top_y = Y1 - i * step_h
        sz = -1.50 + (i + 0.5) * step_d
        # Contrahuelta compacta (solo cubre el salto del escalón, sin cajas gigantes apiladas)
        riser_bot = max(0.0, top_y - step_h)
        riser_h = max(top_y - tread_t - riser_bot, 0.01)
        model.add_box("walnut_mat", (sx_center, riser_bot + riser_h * 0.5, sz), (sw - 0.01, riser_h, step_d), uv_scale=0.8)
        # Huella superior limpia, exacta en Z (cero z-fighting con escalones vecinos)
        model.add_box("floor_wood_mat", (sx_center, top_y - tread_t * 0.5, sz), (sw, tread_t, step_d), uv_scale=0.85)
    # Cierre lateral limpio bajo el hueco oeste (1 sola pared liviana en lugar de 15 cajas)
    model.add_box("wall_plaster_mat", (4.06, 1.50, 0.35), (0.08, 3.00, 3.70), uv_scale=0.50)
    # Postes de baranda de la escalera abajo
    model.add_box("walnut_mat", (4.05, 1.5, -1.50), (0.12, 3.0, 0.12))
    model.add_box("walnut_mat", (4.05, 0.55, 3.00), (0.12, 1.1, 0.12))
    # Evita entrar de lado bajo o por la mitad de la escalera desde planta baja
    colliders.append({"min": [3.98, 0.0, -1.52], "max": [4.12, Y1, 2.20]})
    colliders.append({"min": [3.98, 0.0, 2.20], "max": [4.12, 1.05, 2.94]})
    # Baranda superior rodeando el hueco (evita caer al vacío)
    model.add_box("walnut_mat", (4.05, Y1 + 0.92, 1.52), (0.10, 0.08, 6.05))
    for bz in (-1.2, -0.2, 0.8, 1.8, 2.8, 3.8):
        model.add_box("walnut_mat", (4.05, Y1 + 0.46, bz), (0.06, 0.92, 0.06))
    # Moldura limpia para tapar el canto de la losa sobre el hueco de la escalera
    model.add_box("trim_white_mat", (4.04, Y1 - SLAB_T * 0.5, 1.52), (0.06, SLAB_T + 0.02, 6.10))
    colliders.append({"min": [3.98, Y1, -1.52], "max": [4.12, Y1 + 1.2, 4.6]})

    # ==================================================================
    # PAREDES PLANTA ALTA (Y: 3.00 .. 5.80)
    # ==================================================================
    if not cutaway:
        top_y = Y1 + WALL_H_UF
        # Sur (Z = 4.6): extiende el tramo sobre la escalera hasta WALL_H_GF para cerrar grieta de 0.12m
        _add_wall_segment(model, X0, Z1, 4.05, Z1, Y1, top_y, WALL_T, "wall_plaster_mat", colliders, floor_base=Y1)
        _add_wall_segment(model, 4.05, Z1, X1, Z1, WALL_H_GF, top_y, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False, floor_base=Y1)
        # Norte (Z = -3.4)
        _add_wall_segment(model, X0, Z0, X1, Z0, Y1, top_y, WALL_T, "wall_plaster_mat", colliders, floor_base=Y1)
        # Oeste (X = -4.8) con ventana oscura de madrugada del dormitorio (hojas animadas en window_sash.glb)
        _add_wall_segment(model, X0, Z0, X0, 1.0, Y1, top_y, WALL_T, "wall_plaster_mat", colliders, floor_base=Y1)
        _add_wall_segment(model, X0, 2.6, X0, Z1, Y1, top_y, WALL_T, "wall_plaster_mat", colliders, floor_base=Y1)
        _add_wall_segment(model, X0, 1.0, X0, 2.6, Y1, Y1 + 0.92, WALL_T, "wall_plaster_mat", colliders, floor_base=Y1)
        _add_wall_segment(model, X0, 1.0, X0, 2.6, Y1 + 2.18, top_y, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False, floor_base=Y1)
        model.add_box("trim_white_mat", (X0 + 0.08, Y1 + 0.92, 1.8), (0.24, 0.05, 1.68))

        # Este (X = 6.0) con hueco REAL para la ventana de la escalera y unión sellada en Y=2.88
        _add_wall_segment(model, X1, Z0, X1, 0.0, WALL_H_GF, top_y, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False, floor_base=Y1)
        _add_wall_segment(model, X1, 1.6, X1, Z1, WALL_H_GF, top_y, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False, floor_base=Y1)
        _add_wall_segment(model, X1, 0.0, X1, 1.6, WALL_H_GF, Y1 + 0.96, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False, floor_base=Y1)
        _add_wall_segment(model, X1, 0.0, X1, 1.6, Y1 + 2.26, top_y, WALL_T, "wall_plaster_mat", colliders, add_baseboard=False, floor_base=Y1)
        model.add_box("glass_night_mat", (X1 + 0.02, Y1 + 1.61, 0.8), (0.04, 1.30, 1.60), uv_per_face=True)
        model.add_box("trim_white_mat", (X1 - 0.08, Y1 + 0.96, 0.8), (0.24, 0.05, 1.68))

        # Tabique dormitorio / baño (Z = -0.8, X: -4.8..1.0)
        _add_wall_segment(model, X0, -0.8, 1.0, -0.8, Y1, top_y, 0.14, "wall_plaster_mat", colliders, floor_base=Y1)
        # Tabique este dormitorio y baño (X = 1.0) con puerta dormitorio en Z: 1.55..2.47
        _add_wall_segment(model, 1.0, Z0, 1.0, 1.55, Y1, top_y, 0.14, "wall_plaster_mat", colliders, floor_base=Y1)
        _add_wall_segment(model, 1.0, 2.47, 1.0, Z1, Y1, top_y, 0.14, "wall_plaster_mat", colliders, floor_base=Y1)
        _add_wall_segment(model, 1.0, 1.55, 1.0, 2.47, Y1 + 2.12, top_y, 0.14, "wall_plaster_mat", colliders, add_baseboard=False, floor_base=Y1)
        model.add_box("trim_white_mat", (1.0, Y1 + 1.06, 1.53), (0.19, 2.14, 0.06))
        model.add_box("trim_white_mat", (1.0, Y1 + 1.06, 2.49), (0.19, 2.14, 0.06))
        model.add_box("trim_white_mat", (1.0, Y1 + 2.14, 2.01), (0.19, 0.06, 1.02))
        # Puerta cerrada decorativa del baño superior
        model.add_box("trim_white_mat", (1.06, Y1 + 1.04, -2.05), (0.06, 2.08, 0.86))
        model.add_box("brass_mat", (1.12, Y1 + 0.98, -1.72), (0.06, 0.03, 0.11))

        # Interruptores planta alta
        _add_light_switch(model, (0.89, Y1 + 1.25, 2.75), axis="x")  # dormitorio
        _add_light_switch(model, (1.12, Y1 + 1.25, 1.18), axis="x")  # pasillo alto

        # Lámpara colgante dormitorio + pasillo alto (fuera del hueco de la escalera al ático)
        for lx, lz in ((-1.9, 2.0), (1.80, 2.00)):
            model.add_cylinder("dark_metal_mat", (lx, top_y, lz), (lx, top_y - 0.50, lz), 0.012, 0.012, segments=8)
            model.add_cylinder("lamp_shade_mat", (lx, top_y - 0.62, lz), (lx, top_y - 0.46, lz), 0.20, 0.07, segments=16)
            model.add_sphere("lamp_glow_mat", (lx, top_y - 0.62, lz), (0.055, 0.055, 0.055), rings=8, segments=10)

        # Cuadro inquietante en pasillo superior
        model.add_box("walnut_mat", (2.55, Y1 + 1.56, -3.28), (0.92, 0.72, 0.04))
        model.add_box("wall_art_mat", (2.55, Y1 + 1.56, -3.255), (0.82, 0.62, 0.01), uv_per_face=True)

        # ==============================================================
        # MOBILIARIO DORMITORIO GAMER AMPLIADO (Y = 3.00)
        # ==============================================================
        # Cama amplia (X: -4.58..-2.48, Z: 3.10..4.35)
        model.add_box("walnut_mat", (-3.53, Y1 + 0.18, 3.72), (2.10, 0.24, 1.32))
        model.add_box("walnut_mat", (-4.58, Y1 + 0.58, 3.72), (0.09, 0.96, 1.36))
        model.add_box("pillow_mat", (-3.53, Y1 + 0.38, 3.72), (1.98, 0.20, 1.22))
        model.add_box("blanket_mat", (-3.14, Y1 + 0.44, 3.72), (1.32, 0.20, 1.26))
        model.add_box("pillow_mat", (-4.22, Y1 + 0.56, 3.72), (0.44, 0.16, 0.84), rz=-0.08)
        # Colisionadores separados (colchón bajo y cabecera) para no bloquear la línea de visión al celular
        colliders.append({"min": [-4.64, Y1, 3.06], "max": [-2.42, Y1 + 0.52, 4.38]})
        colliders.append({"min": [-4.64, Y1, 3.04], "max": [-4.50, Y1 + 1.06, 4.40]})

        # Mesa de noche con RELOJ DIGITAL 3:33 AM (brilla rojo en la oscuridad)
        model.add_box("walnut_mat", (-4.26, Y1 + 0.28, 2.52), (0.52, 0.56, 0.48))
        model.add_box("brass_mat", (-3.99, Y1 + 0.38, 2.52), (0.02, 0.03, 0.12))
        # Cuerpo del reloj digital
        model.add_box("dark_metal_mat", (-4.24, Y1 + 0.635, 2.52), (0.13, 0.14, 0.27))
        # Pantalla frontal roja mirando hacia +X (la cama / jugador)
        model.add_box("clock_333_mat", (-4.172, Y1 + 0.635, 2.52), (0.008, 0.115, 0.24), uv_per_face=True)
        colliders.append({"min": [-4.54, Y1, 2.24], "max": [-3.98, Y1 + 0.85, 2.78]})

        # Alfombra grande en el dormitorio
        model.add_box("rug_mat", (-1.85, Y1 + 0.008, 2.05), (2.30, 0.016, 1.90))

        # Armario hueco abrible en pared oeste del dormitorio (con puertas móviles door_wardrobe.glb)
        model.add_box("walnut_mat", (-4.69, Y1 + 1.06, 0.12), (0.04, 2.12, 1.38))   # espalda
        model.add_box("walnut_mat", (-4.39, Y1 + 1.06, -0.55), (0.64, 2.12, 0.04))  # lateral norte
        model.add_box("walnut_mat", (-4.39, Y1 + 1.06, 0.79), (0.64, 2.12, 0.04))   # lateral sur
        model.add_box("walnut_mat", (-4.39, Y1 + 2.10, 0.12), (0.64, 0.04, 1.38))   # techo
        model.add_box("walnut_mat", (-4.39, Y1 + 0.02, 0.12), (0.64, 0.04, 1.38))   # base
        model.add_box("walnut_mat", (-4.44, Y1 + 1.56, 0.12), (0.52, 0.03, 1.30))   # repisa interior
        model.add_cylinder("dark_metal_mat", (-4.36, Y1 + 1.42, -0.53), (-4.36, Y1 + 1.42, 0.77), 0.016, 0.016, segments=10)
        colliders.append({"min": [-4.72, Y1, -0.58], "max": [-4.16, Y1 + 2.15, 0.82]})

        # SETUP PC GAMER (escritorio + monitor ragebait + torre RGB + teclado RGB + silla gamer)
        dx, dz = -1.78, -0.32
        # Tablero oscuro del escritorio gamer y patas metálicas
        model.add_box("dark_metal_mat", (dx, Y1 + 0.74, dz), (1.82, 0.05, 0.72))
        for lx in (-0.82, 0.82):
            for lz in (-0.28, 0.28):
                model.add_box("dark_metal_mat", (dx + lx, Y1 + 0.37, dz + lz), (0.05, 0.74, 0.05))
        # Alfombrilla XL
        model.add_box("dark_metal_mat", (dx - 0.14, Y1 + 0.77, dz + 0.10), (0.86, 0.01, 0.34))
        # Monitor clásico de oficina 60 Hz ("el monitor de los verdaderos gamers", sin marca)
        add_office_monitor(model, (dx - 0.18, dz - 0.18), Y1 + 0.765)
        # Torre PC Gamer panorámica tipo pecera con ventiladores RGB (sin marcas)
        add_pc_tower(model, (dx + 0.62, dz - 0.06), Y1 + 0.765)
        # Teclado mecánico RGB + mouse gamer
        model.add_box("pc_keyboard_mat", (dx - 0.24, Y1 + 0.782, dz + 0.12), (0.44, 0.022, 0.16), uv_per_face=True)
        model.add_box("dark_metal_mat", (dx + 0.12, Y1 + 0.785, dz + 0.12), (0.07, 0.032, 0.11))
        model.add_box("rgb_panel_mat", (dx + 0.12, Y1 + 0.802, dz + 0.12), (0.03, 0.005, 0.04))
        # Tira LED RGB sutil detrás del escritorio gamer (destaca en la oscuridad de las 3:33 AM)
        model.add_box("rgb_panel_mat", (dx, Y1 + 0.78, dz - 0.35), (1.76, 0.03, 0.02), uv_per_face=True)
        # Póster gamer retro sobre el escritorio
        model.add_box("poster_gamer_mat", (dx - 0.18, Y1 + 1.76, -0.71), (0.72, 0.90, 0.02), uv_per_face=True)
        colliders.append({"min": [dx - 0.94, Y1, dz - 0.42], "max": [dx + 0.94, Y1 + 1.35, dz + 0.40]})

        # "Verdadera silla gamer": banquito de plástico moldeado desplazado para no tapar el setup
        cx, cz = dx - 0.38, dz + 0.96
        add_plastic_stool(model, (cx, cz), Y1)
        colliders.append({"min": [cx - 0.22, Y1, cz - 0.22], "max": [cx + 0.22, Y1 + 0.50, cz + 0.22]})

        # ==============================================================
        # TRAMPILLA DEL ÁTICO EN EL TECHO DEL NICHO SUR (pasillo despejado)
        # ==============================================================
        # Marco de nogal alrededor del hueco X: 2.04..2.96, Z: 2.60..4.00
        hy = ATTIC_Y - SLAB_T * 0.5
        model.add_box("walnut_mat", (2.01, hy, 3.30), (0.06, SLAB_T + 0.05, 1.52))
        model.add_box("walnut_mat", (2.99, hy, 3.30), (0.06, SLAB_T + 0.05, 1.52))
        model.add_box("walnut_mat", (2.50, hy, 2.57), (1.04, SLAB_T + 0.05, 0.06))
        model.add_box("walnut_mat", (2.50, hy, 4.03), (1.04, SLAB_T + 0.05, 0.06))
        # Cordón de latón colgante en el borde oeste del marco (despejado de la escalera)
        model.add_cylinder("brass_mat", (2.01, ATTIC_Y - SLAB_T - 0.02, 2.90), (2.01, Y1 + 1.66, 2.90), 0.008, 0.008, segments=6)
        model.add_sphere("brass_mat", (2.01, Y1 + 1.63, 2.90), (0.036, 0.044, 0.036), rings=6, segments=8)
        # Interruptor de luz del ático en la pared sur del pasillo
        _add_light_switch(model, (2.50, Y1 + 1.25, 4.49), axis="z")

        # ==============================================================
        # ÁTICO EXPLORABLE (3ER NIVEL, Y = 6.00 .. 9.35)
        # ==============================================================
        if include_ceiling:
            # Muros laterales bajos (rodilla) norte y sur
            _add_wall_segment(model, X0, Z0, X1, Z0, ATTIC_Y, ATTIC_Y + WALL_H_ATTIC_KNEE, WALL_T, "wall_plaster_mat", colliders, floor_base=ATTIC_Y)
            _add_wall_segment(model, X0, Z1, X1, Z1, ATTIC_Y, ATTIC_Y + WALL_H_ATTIC_KNEE, WALL_T, "wall_plaster_mat", colliders, floor_base=ATTIC_Y)
            # Hastiales este y oeste escalonados (encajan bajo el tejado a dos aguas)
            _add_wall_segment(model, X0, Z0, X0, 0.0, ATTIC_Y, ATTIC_Y + WALL_H_ATTIC_KNEE, WALL_T, "wall_plaster_mat", colliders, floor_base=ATTIC_Y)
            _add_wall_segment(model, X0, 1.2, X0, Z1, ATTIC_Y, ATTIC_Y + WALL_H_ATTIC_KNEE, WALL_T, "wall_plaster_mat", colliders, floor_base=ATTIC_Y)
            _add_wall_segment(model, X0, 0.0, X0, 1.2, ATTIC_Y, ATTIC_Y + 0.85, WALL_T, "wall_plaster_mat", colliders, floor_base=ATTIC_Y)
            model.add_box("glass_night_mat", (X0 - 0.02, ATTIC_Y + 1.42, 0.60), (0.04, 1.12, 1.18), uv_per_face=True)
            model.add_box("trim_white_mat", (X0 + 0.08, ATTIC_Y + 0.85, 0.60), (0.22, 0.05, 1.24))
            _add_wall_segment(model, X1, Z0, X1, Z1, ATTIC_Y, ATTIC_Y + WALL_H_ATTIC_KNEE, WALL_T, "wall_plaster_mat", colliders, floor_base=ATTIC_Y)
            # Triángulos escalonados de ambos hastiales para cerrar la pared hasta la cumbrera
            band_h_raw = (ATTIC_PEAK_Y - (ATTIC_Y + WALL_H_ATTIC_KNEE)) / 5.0
            for band in range(5):
                t0 = (band + 0.5) / 5.0
                by = ATTIC_Y + WALL_H_ATTIC_KNEE + (band + 0.5) * band_h_raw
                bh = band_h_raw + 0.06
                half_span = 4.0 * (1.0 - t0 * 0.90)
                z_min_b = 0.60 - half_span
                z_max_b = 0.60 + half_span
                for gx in (X0, X1):
                    if gx == X0 and band in (0, 1):
                        # Deja exactamente el hueco Z: 0.0..1.2 para la ventana del hastial oeste
                        l_len = max(0.0, 0.0 - z_min_b)
                        r_len = max(0.0, z_max_b - 1.2)
                        if l_len > 0.05:
                            model.add_box("wall_plaster_mat", (gx, by, z_min_b + l_len * 0.5), (WALL_T, bh, l_len), uv_scale=0.5)
                        if r_len > 0.05:
                            model.add_box("wall_plaster_mat", (gx, by, 1.2 + r_len * 0.5), (WALL_T, bh, r_len), uv_scale=0.5)
                        if band == 1:
                            model.add_box("trim_white_mat", (gx + 0.04, ATTIC_Y + 1.98, 0.60), (0.20, 0.06, 1.26))
                    else:
                        model.add_box("wall_plaster_mat", (gx, by, 0.60), (WALL_T, bh, half_span * 2.0), uv_scale=0.5)

            # Tejado a dos aguas (ridge E-W en Z = 0.60, Y = ATTIC_PEAK_Y)
            dx_roof = X1 - X0 + 0.9
            rise = ATTIC_PEAK_Y - (ATTIC_Y + WALL_H_ATTIC_KNEE)
            run = 4.25
            slope_len = math.hypot(rise, run)
            slope_ang = math.atan2(rise, run)
            mid_y = (ATTIC_Y + WALL_H_ATTIC_KNEE + ATTIC_PEAK_Y) * 0.5 + 0.06
            # Faldón norte (-Z) y sur (+Z)
            model.add_box("roof_shingle_mat", (0.60, mid_y, 0.60 - run * 0.5), (dx_roof, 0.14, slope_len), rx=-slope_ang, uv_scale=0.35)
            model.add_box("roof_shingle_mat", (0.60, mid_y, 0.60 + run * 0.5), (dx_roof, 0.14, slope_len), rx=slope_ang, uv_scale=0.35)
            # Viga de cumbrera interior de nogal
            model.add_box("walnut_mat", (0.60, ATTIC_PEAK_Y - 0.10, 0.60), (dx_roof - 0.6, 0.22, 0.20))

            # Baranda rodeando la trampilla del ático (deja abierto el norte Z = 2.56)
            model.add_box("walnut_mat", (2.00, ATTIC_Y + 0.90, 3.30), (0.08, 0.08, 1.48))
            model.add_box("walnut_mat", (3.00, ATTIC_Y + 0.90, 3.30), (0.08, 0.08, 1.48))
            model.add_box("walnut_mat", (2.50, ATTIC_Y + 0.90, 4.04), (1.08, 0.08, 0.08))
            for bz in (2.68, 3.30, 3.92):
                model.add_box("walnut_mat", (2.00, ATTIC_Y + 0.45, bz), (0.06, 0.90, 0.06))
                model.add_box("walnut_mat", (3.00, ATTIC_Y + 0.45, bz), (0.06, 0.90, 0.06))
            colliders.append({"min": [1.94, ATTIC_Y, 2.56], "max": [2.06, ATTIC_Y + 1.15, 4.08]})
            colliders.append({"min": [2.94, ATTIC_Y, 2.56], "max": [3.06, ATTIC_Y + 1.15, 4.08]})
            colliders.append({"min": [1.96, ATTIC_Y, 3.98], "max": [3.04, ATTIC_Y + 1.15, 4.10]})

            # Bombilla colgante del ático (índice de luz 12)
            model.add_cylinder("dark_metal_mat", (-1.10, ATTIC_PEAK_Y - 0.14, 0.60), (-1.10, ATTIC_Y + 2.38, 0.60), 0.012, 0.012, segments=8)
            model.add_sphere("lamp_glow_mat", (-1.10, ATTIC_Y + 2.32, 0.60), (0.068, 0.068, 0.068), rings=8, segments=10)

            # Cajas viejas, baúl polvoriento y recuerdo de una pala olvidada
            for cx, cz, sx, sy, sz in (
                (-2.85, -1.65, 0.85, 0.68, 0.82),
                (-2.10, -1.78, 0.62, 0.54, 0.62),
                (-3.45, 2.35, 0.90, 0.72, 0.78),
                (-2.40, 2.55, 0.58, 0.48, 0.56),
                (0.95, 2.40, 0.82, 0.62, 0.74),
                (4.95, -1.40, 0.78, 0.66, 0.80),
                (4.85, 2.05, 0.74, 0.58, 0.72),
            ):
                model.add_box("crate_wood_mat", (cx, ATTIC_Y + sy * 0.5, cz), (sx, sy, sz), uv_scale=0.9)
                colliders.append({"min": [cx - sx * 0.52, ATTIC_Y, cz - sz * 0.52], "max": [cx + sx * 0.52, ATTIC_Y + sy, cz + sz * 0.52]})
            # Baúl oscuro bajo la ventana del hastial oeste
            model.add_box("walnut_mat", (-4.10, ATTIC_Y + 0.34, 0.60), (0.72, 0.68, 1.44))
            model.add_box("brass_mat", (-3.74, ATTIC_Y + 0.46, 0.60), (0.04, 0.12, 0.22))
            colliders.append({"min": [-4.50, ATTIC_Y, -0.14], "max": [-3.70, ATTIC_Y + 0.72, 1.34]})
            # Pala vieja apoyada en una caja (guiño de terror)
            model.add_cylinder("walnut_mat", (-1.45, ATTIC_Y + 0.05, -2.55), (-1.45, ATTIC_Y + 1.28, -2.95), 0.024, 0.024, segments=8)
            model.add_box("dusty_steel_mat", (-1.45, ATTIC_Y + 0.14, -2.58), (0.24, 0.28, 0.028), rx=0.30)

    # ==================================================================
    # MOBILIARIO DE LA SALA DE ESTAR (Planta baja, X: -4.8..-0.6)
    # ==================================================================
    # Sofá en L
    model.add_box("sofa_mat", (-3.85, 0.26, 2.25), (1.05, 0.44, 2.50))
    model.add_box("sofa_mat", (-4.30, 0.62, 2.25), (0.22, 0.56, 2.50))
    model.add_box("sofa_mat", (-3.25, 0.26, 3.45), (1.20, 0.44, 0.90))
    model.add_box("sofa_mat", (-3.25, 0.62, 3.82), (1.20, 0.56, 0.22))
    colliders.append({"min": [-4.45, 0.0, 0.95], "max": [-3.25, 0.95, 3.55]})
    colliders.append({"min": [-3.95, 0.0, 2.98], "max": [-2.62, 0.95, 3.98]})

    # Alfombra + mesa ratona
    model.add_box("rug_mat", (-2.45, 0.008, 1.85), (1.90, 0.016, 2.20))
    model.add_box("walnut_mat", (-2.55, 0.36, 1.85), (0.72, 0.06, 1.18))
    for lx in (-0.28, 0.28):
        for lz in (-0.48, 0.48):
            model.add_box("dark_metal_mat", (-2.55 + lx, 0.18, 1.85 + lz), (0.05, 0.36, 0.05))
    colliders.append({"min": [-2.94, 0.0, 1.24], "max": [-2.16, 0.45, 2.46]})

    # Mueble y TV encendida con ESTÁTICA en madrugada
    model.add_box("walnut_mat", (-1.15, 0.28, 1.65), (0.48, 0.56, 1.62))
    model.add_box("dark_metal_mat", (-1.12, 0.98, 1.65), (0.07, 0.72, 1.32))
    model.add_box("tv_static_mat", (-1.16, 0.98, 1.65), (0.01, 0.64, 1.24), uv_per_face=True)
    colliders.append({"min": [-1.42, 0.0, 0.80], "max": [-0.88, 1.40, 2.50]})

    # Lámpara de pie en esquina de la sala
    model.add_cylinder("dark_metal_mat", (-4.25, 0.0, -2.65), (-4.25, 1.68, -2.65), 0.03, 0.02, segments=10)
    model.add_cylinder("lamp_shade_mat", (-4.25, 1.56, -2.65), (-4.25, 1.86, -2.65), 0.22, 0.14, segments=16)
    model.add_sphere("lamp_glow_mat", (-4.25, 1.66, -2.65), (0.06, 0.06, 0.06), rings=8, segments=10)

    # ==================================================================
    # MOBILIARIO DE LA COCINA (Planta baja, X: -0.6..3.9, Z: -3.4..1.2)
    # ==================================================================
    # Refrigerador plateado
    model.add_box("steel_mat", (0.05, 0.96, -2.92), (0.82, 1.92, 0.76))
    model.add_box("dark_metal_mat", (0.05, 1.24, -2.53), (0.80, 0.025, 0.015))
    colliders.append({"min": [-0.40, 0.0, -3.32], "max": [0.48, 1.94, -2.52]})

    # Encimera norte + estufa + campana
    model.add_box("walnut_mat", (2.15, 0.43, -2.96), (3.10, 0.86, 0.68))
    model.add_box("countertop_mat", (2.15, 0.88, -2.95), (3.14, 0.05, 0.72), uv_scale=0.9)
    model.add_box("dark_metal_mat", (1.65, 0.915, -2.95), (0.72, 0.02, 0.56))
    for bx in (1.46, 1.84):
        for bz in (-3.10, -2.80):
            model.add_cylinder("steel_mat", (bx, 0.925, bz), (bx, 0.942, bz), 0.085, 0.075, segments=14)
    model.add_box("steel_mat", (1.65, 1.78, -3.00), (0.78, 0.14, 0.54))
    model.add_box("steel_mat", (1.65, 2.34, -3.12), (0.28, 1.00, 0.28))
    colliders.append({"min": [0.58, 0.0, -3.32], "max": [3.72, 0.94, -2.58]})

    # Isla central de cocina (donde se abre la caja y aparece LA PALA)
    island_x, island_z, island_h = 1.55, -1.15, 0.86
    model.add_box("walnut_mat", (island_x, 0.41, island_z), (1.28, 0.82, 0.82))
    model.add_box("countertop_mat", (island_x, island_h, island_z), (1.42, 0.05, 0.96), uv_scale=0.9)
    colliders.append({"min": [island_x - 0.72, 0.0, island_z - 0.50], "max": [island_x + 0.72, island_h + 0.04, island_z + 0.50]})

    # Dos banquetas
    for sx in (1.22, 1.88):
        model.add_cylinder("walnut_mat", (sx, 0.56, -0.45), (sx, 0.61, -0.45), 0.17, 0.17, segments=14)
        model.add_cylinder("dark_metal_mat", (sx, 0.0, -0.45), (sx, 0.56, -0.45), 0.025, 0.025, segments=8)

    # Lámpara colgante de la cocina sobre la isla
    model.add_cylinder("dark_metal_mat", (island_x, WALL_H_GF, island_z), (island_x, 2.15, island_z), 0.013, 0.013, segments=8)
    model.add_cylinder("lamp_shade_mat", (island_x, 2.00, island_z), (island_x, 2.16, island_z), 0.25, 0.07, segments=18)
    model.add_sphere("lamp_glow_mat", (island_x, 2.00, island_z), (0.06, 0.06, 0.06), rings=8, segments=10)

    # Lámpara colgante entrada / pasillo planta baja
    model.add_cylinder("dark_metal_mat", (0.80, WALL_H_GF, 3.00), (0.80, 2.34, 3.00), 0.012, 0.012, segments=8)
    model.add_cylinder("lamp_shade_mat", (0.80, 2.24, 3.00), (0.80, 2.38, 3.00), 0.19, 0.06, segments=16)
    model.add_sphere("lamp_glow_mat", (0.80, 2.24, 3.00), (0.055, 0.055, 0.055), rings=8, segments=10)

    # Segundo armario hueco abrible en la entrada (pared sur X: 2.07..3.43, Z: 3.92..4.51)
    model.add_box("walnut_mat", (2.75, 1.06, 4.49), (1.36, 2.12, 0.04))    # espalda
    model.add_box("walnut_mat", (2.09, 1.06, 4.215), (0.04, 2.12, 0.59))   # lateral oeste
    model.add_box("walnut_mat", (3.41, 1.06, 4.215), (0.04, 2.12, 0.59))   # lateral este
    model.add_box("walnut_mat", (2.75, 2.10, 4.215), (1.36, 0.04, 0.59))   # techo
    model.add_box("walnut_mat", (2.75, 0.02, 4.215), (1.36, 0.04, 0.59))   # base
    model.add_box("walnut_mat", (2.75, 1.56, 4.26), (1.28, 0.03, 0.48))    # repisa interior
    model.add_cylinder("dark_metal_mat", (2.11, 1.42, 4.19), (3.39, 1.42, 4.19), 0.016, 0.016, segments=10)
    colliders.append({"min": [2.06, 0.0, 4.02], "max": [3.44, 2.15, 4.52]})

    # ==================================================================
    # PATIO TRASERO CERCADO (Z: -9.4..-3.4)
    # ==================================================================
    # Cerca perimetral de madera
    _add_wall_segment(model, -4.8, -9.4, 6.0, -9.4, 0.0, 2.15, 0.12, "fence_mat", colliders, add_baseboard=False)
    _add_wall_segment(model, -4.8, -9.4, -4.8, -3.4, 0.0, 2.15, 0.12, "fence_mat", colliders, add_baseboard=False)
    _add_wall_segment(model, 6.0, -9.4, 6.0, -3.4, 0.0, 2.15, 0.12, "fence_mat", colliders, add_baseboard=False)
    # Mesa y sillas de patio
    model.add_box("walnut_mat", (-1.4, 0.72, -5.8), (1.40, 0.06, 0.90))
    for lx in (-0.58, 0.58):
        for lz in (-0.34, 0.34):
            model.add_box("dark_metal_mat", (-1.4 + lx, 0.36, -5.8 + lz), (0.05, 0.72, 0.05))
    colliders.append({"min": [-2.12, 0.0, -6.28], "max": [-0.68, 0.80, -5.32]})
    # Montículo inquietante de tierra recién removida (guiño humorístico a la pala!)
    model.add_sphere("dirt_mat", (3.6, -0.05, -6.8), (1.35, 0.36, 0.95), rings=8, segments=12)
    # Árboles oscuros del patio
    for tx, tz in ((4.8, -8.4), (-3.8, -8.4), (5.0, -4.8)):
        model.add_cylinder("walnut_mat", (tx, 0.0, tz), (tx, 2.6, tz), 0.16, 0.11, segments=10)
        model.add_sphere("tree_dark_mat", (tx, 3.1, tz), (1.15, 1.35, 1.15), rings=8, segments=10)
    # Farol exterior en la pared trasera
    model.add_box("dark_metal_mat", (-1.65, 2.25, -3.54), (0.18, 0.24, 0.18))
    model.add_sphere("lamp_glow_mat", (-1.65, 2.18, -3.54), (0.065, 0.065, 0.065), rings=8, segments=10)

    # ==================================================================
    # MANIFIESTO DE ESCENA COMPLETO
    # ==================================================================
    switches = [
        {"id": "bedroom", "label": "Luz dormitorio", "pos": [0.89, Y1 + 1.25, 2.75], "radius": 1.85, "light_indices": [0], "default_on": False},
        {"id": "hall_up", "label": "Luz pasillo alto", "pos": [1.12, Y1 + 1.25, 1.18], "radius": 1.90, "light_indices": [3], "default_on": False},
        {"id": "hall_down", "label": "Luz entrada", "pos": [-0.12, 1.25, 4.49], "radius": 1.95, "light_indices": [4], "default_on": False},
        {"id": "kitchen", "label": "Luz cocina", "pos": [-0.49, 1.25, 2.96], "radius": 2.00, "light_indices": [5], "default_on": False},
        {"id": "living", "label": "Luz sala", "pos": [-0.71, 1.25, 2.96], "radius": 2.00, "light_indices": [6], "default_on": False},
        {"id": "patio", "label": "Luz patio", "pos": [-1.66, 1.25, -3.28], "radius": 1.95, "light_indices": [8], "default_on": False},
        {"id": "attic", "label": "Luz ático", "pos": [2.50, Y1 + 1.25, 4.49], "radius": 1.95, "light_indices": [12], "default_on": False},
    ]

    lights = [
        # 0: Luz techo dormitorio (apagada al iniciar a las 3:33 AM!)
        {"name": "bedroom_ceiling", "pos": [-1.90, Y1 + 2.08, 2.00], "color": [1.0, 0.84, 0.62], "intensity": 0.0, "base_intensity": 5.2, "switch": "bedroom"},
        # 1: Resplandor rojo constante del reloj digital 3:33 AM
        {"name": "clock_333_glow", "pos": [-4.02, Y1 + 0.72, 2.52], "color": [1.0, 0.14, 0.12], "intensity": 1.8, "base_intensity": 1.8, "switch": "always"},
        # 2: Resplandor RGB constante de la PC Gamer
        {"name": "pc_rgb_glow", "pos": [-1.68, Y1 + 1.12, 0.10], "color": [0.42, 0.78, 1.0], "intensity": 2.6, "base_intensity": 2.6, "switch": "always"},
        # 3: Luz pasillo alto / escalera (apagada al iniciar)
        {"name": "hall_up_lamp", "pos": [1.80, Y1 + 2.08, 2.00], "color": [1.0, 0.82, 0.56], "intensity": 0.0, "base_intensity": 4.8, "switch": "hall_up"},
        # 4: Luz entrada / pasillo planta baja (apagada al iniciar)
        {"name": "hall_down_lamp", "pos": [0.80, 2.18, 3.00], "color": [1.0, 0.84, 0.58], "intensity": 0.0, "base_intensity": 5.0, "switch": "hall_down"},
        # 5: Luz cocina sobre la isla (apagada al iniciar)
        {"name": "kitchen_pendant", "pos": [island_x, 1.96, island_z], "color": [1.0, 0.90, 0.72], "intensity": 0.0, "base_intensity": 6.4, "switch": "kitchen"},
        # 6: Lámpara de pie de la sala (apagada al iniciar)
        {"name": "living_lamp", "pos": [-4.25, 1.72, -2.65], "color": [1.0, 0.78, 0.48], "intensity": 0.0, "base_intensity": 4.8, "switch": "living"},
        # 7: Estática fría constante de la TV en la sala
        {"name": "tv_static_glow", "pos": [-1.42, 1.00, 1.65], "color": [0.68, 0.78, 1.0], "intensity": 1.6, "base_intensity": 1.6, "switch": "always"},
        # 8: Farol del patio trasero (apagado al iniciar)
        {"name": "patio_lantern", "pos": [-1.65, 2.18, -3.95], "color": [1.0, 0.80, 0.52], "intensity": 0.0, "base_intensity": 5.6, "switch": "patio"},
        # 9: Luz de luna muy tenue en el porche delantero
        {"name": "moon_porch", "pos": [0.80, 3.60, 7.60], "color": [0.42, 0.56, 0.88], "intensity": 2.4, "base_intensity": 2.4, "switch": "always"},
        # 10: Luz de luna sobre el patio trasero
        {"name": "moon_patio", "pos": [1.50, 4.80, -7.80], "color": [0.36, 0.50, 0.82], "intensity": 2.1, "base_intensity": 2.1, "switch": "always"},
        # 11: Linterna / luz del celular del jugador (se actualiza dinámicamente en Rust)
        {"name": "player_flashlight", "pos": [-2.55, Y1 + 1.55, 2.25], "color": [0.96, 0.94, 0.88], "intensity": 1.6, "base_intensity": 2.8, "switch": "flashlight"},
        # 12: Bombilla colgante del ático (apagada al iniciar)
        {"name": "attic_bulb", "pos": [-1.10, ATTIC_Y + 2.24, 0.60], "color": [1.0, 0.82, 0.52], "intensity": 0.0, "base_intensity": 5.8, "switch": "attic"},
    ]

    manifest = {
        "units": "meters",
        "up_axis": "Y",
        "floor_height": FLOOR_H,
        "player": {
            "spawn": [-2.55, Y1, 2.25],
            "eye_height": 1.60,
            "yaw_deg": 122.0,   # enmarca PC gamer RGB + puerta del dormitorio
            "pitch_deg": -5.0,
            "radius": 0.28,
            "walk_speed": 2.55,
            "backstep_distance": 1.10,
        },
        "doors": {
            "bedroom": {
                "asset": "assets/models/door_bedroom.glb",
                "hinge": [1.0, Y1, 1.55],
                "closed_yaw_deg": -90.0,
                "open_yaw_deg": 5.0,
                "interact_radius": 1.75,
            },
            "front": {
                "asset": "assets/models/door_front.glb",
                "hinge": [0.34, 0.0, Z1],
                "closed_yaw_deg": 0.0,
                "open_yaw_deg": 102.0,
                "interact_radius": 1.85,
            },
            "patio": {
                "asset": "assets/models/door_patio.glb",
                "hinge": [-2.90, 0.0, Z0],
                "closed_yaw_deg": 0.0,
                "open_yaw_deg": -98.0,
                "interact_radius": 1.85,
            },
        },
        "props": {
            "box_porch": {
                "asset": "assets/models/box_closed.glb",
                "position": [0.80, 0.016, 5.22],
                "yaw_deg": 12.0,
                "interact_radius": 1.75,
            },
            "kitchen_drop_spot": {
                "position": [island_x, island_h + 0.025, island_z],
                "interact_radius": 1.95,
            },
            "spade_reveal": {
                "asset": "assets/models/spade.glb",
                "position": [island_x, island_h + 0.14, island_z],
                "pitch_deg": -38.0,
                "yaw_deg": -135.0,
                "roll_deg": -14.0,
            },
            "clock_333": {
                "position": [-4.17, Y1 + 0.64, 2.52],
                "time_text": "3:33 AM",
            },
            "gaming_pc": {
                "position": [-1.78, Y1 + 1.08, -0.18],
            },
            "gaming_chair": {
                "position": [-2.16, Y1 + 0.44, 0.64],
                "seat_eye_pos": [-2.16, Y1 + 1.08, 0.64],
                "yaw_deg": 172.0,
                "interact_radius": 1.65,
            },
            "wardrobes": [
                {
                    "id": "bedroom_wardrobe",
                    "label": "Armario del cuarto",
                    "position": [-4.08, Y1 + 1.05, 0.12],
                    "interact_radius": 1.85,
                    "left_hinge": [-4.08, Y1 + 0.04, -0.53],
                    "left_closed_yaw_deg": -90.0,
                    "left_open_yaw_deg": 20.0,
                    "right_hinge": [-4.08, Y1 + 0.04, 0.77],
                    "right_closed_yaw_deg": 90.0,
                    "right_open_yaw_deg": -20.0,
                },
                {
                    "id": "hall_wardrobe",
                    "label": "Armario de entrada",
                    "position": [2.75, 1.05, 3.93],
                    "interact_radius": 1.85,
                    "left_hinge": [2.10, 0.04, 3.93],
                    "left_closed_yaw_deg": 0.0,
                    "left_open_yaw_deg": 108.0,
                    "right_hinge": [3.40, 0.04, 3.93],
                    "right_closed_yaw_deg": 180.0,
                    "right_open_yaw_deg": 72.0,
                },
            ],
            "phone_spot": {
                "asset": "assets/models/phone.glb",
                "position": [-3.98, Y1 + 0.50, 3.72],
                "interact_radius": 2.05,
            },
            "escape_windows": [
                {
                    "id": "living_west",
                    "label": "Ventana sala",
                    "position": [-4.35, 1.25, 0.65],
                    "glass_pos": [X0 - 0.02, 1.54, 1.0],
                    "radius": 2.05,
                },
                {
                    "id": "bedroom_west",
                    "label": "Ventana cuarto",
                    "position": [-4.35, Y1 + 1.25, 1.65],
                    "glass_pos": [X0 - 0.02, Y1 + 1.55, 1.8],
                    "radius": 2.05,
                },
            ],
            "shovel_horde": [
                {"start": [-0.25, 0.0, 9.2], "end": [0.15, 0.0, 5.65], "yaw_deg": 180.0},
                {"start": [0.50, 0.0, 9.6], "end": [0.75, 0.0, 5.45], "yaw_deg": 175.0},
                {"start": [1.20, 0.0, 9.1], "end": [1.25, 0.0, 5.68], "yaw_deg": 185.0},
                {"start": [1.90, 0.0, 9.8], "end": [1.75, 0.0, 5.90], "yaw_deg": 192.0},
            ],
            "job_app_spawn": {
                "asset": "assets/models/job_app.glb",
                "position": [-4.25, 0.0, 0.55],
            },
            "attic_hatch": {
                "position": [2.35, Y1 + 1.55, 3.15],
                "hinge": [2.04, ATTIC_Y - SLAB_T, 4.00],
                "closed_yaw_deg": -90.0,
                "open_yaw_deg": -15.0,
                "interact_radius": 2.05,
                "blocker": None,
            },
        },
        "switches": switches,
        "walk_surfaces": walk_surfaces,
        "lights": lights,
        "colliders": colliders,
    }
    return model, manifest
