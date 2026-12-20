"""
Generador 3D de la casa completa de "El Golpe de la Pala":
- Dormitorio (X: -4.2 a -0.6, Z: 0.4 a 3.8): cama con manta/almohada, velador,
  lámpara cálida, armario, ventana matutina y alfombra.
- Pasillo y Entrada (X: -0.6 a 1.8, Z: -0.6 a 3.8): cuadro decorativo, perchero,
  interruptor, lámpara colgante y puerta principal hacia el porche.
- Porche exterior (X: -1.6 a 2.8, Z: 3.8 a 5.6): escalón, felpudo (donde aparece
  la caja cerrada), columnas y fondo exterior soleado.
- Cocina (X: 1.8 a 5.2, Z: -0.6 a 3.8): piso ajedrezado, encimera en L con
  fregadero/grifo, estufa con campana, refrigerador, alacenas superiores, ventana,
  lámpara colgante y mesa/isla central donde se abre la caja y aparece la pala.

También exporta puertas separadas (door_bedroom, door_front) para animarlas en
tiempo real desde Rust/Vulkan y genera un manifiesto `scene_manifest.json` con
las posiciones exactas, bisagras, colisiones AABB y zonas interactivas.
"""

from __future__ import annotations

import math
from typing import Dict, List, Tuple

from mesh_lib import Material, SceneModel


def _register_house_materials(model: SceneModel, tex: Dict[str, str]) -> None:
    mats = [
        Material("floor_wood_mat", texture_path=tex["floor_wood"], roughness=0.68),
        Material("floor_tile_mat", texture_path=tex["floor_kitchen_tile"], roughness=0.45),
        Material("wall_plaster_mat", texture_path=tex["wall_plaster"], roughness=0.88),
        Material("wall_kitchen_mat", texture_path=tex["wall_kitchen"], roughness=0.72),
        Material("wall_exterior_mat", base_color=(0.82, 0.78, 0.71, 1.0), roughness=0.92),
        Material("ceiling_mat", base_color=(0.94, 0.92, 0.88, 1.0), roughness=0.95),
        Material("trim_white_mat", base_color=(0.92, 0.90, 0.86, 1.0), roughness=0.62),
        Material("walnut_mat", texture_path=tex["walnut_wood"], roughness=0.58),
        Material("countertop_mat", texture_path=tex["countertop"], roughness=0.35),
        Material("blanket_mat", texture_path=tex["blanket_fabric"], roughness=0.92),
        Material("pillow_mat", base_color=(0.95, 0.94, 0.91, 1.0), roughness=0.90),
        Material("rug_mat", base_color=(0.62, 0.42, 0.34, 1.0), roughness=0.96),
        Material("steel_mat", base_color=(0.74, 0.76, 0.79, 1.0), metallic=0.85, roughness=0.28),
        Material("brass_mat", base_color=(0.82, 0.66, 0.30, 1.0), metallic=0.88, roughness=0.25),
        Material("dark_metal_mat", base_color=(0.16, 0.16, 0.18, 1.0), metallic=0.65, roughness=0.40),
        Material("porch_stone_mat", base_color=(0.66, 0.64, 0.60, 1.0), roughness=0.90),
        Material("lawn_mat", base_color=(0.34, 0.50, 0.28, 1.0), roughness=0.96),
        Material("doormat_mat", texture_path=tex["doormat"], roughness=0.96),
        Material("wall_art_mat", texture_path=tex["wall_art"], roughness=0.60),
        Material("glass_sky_mat", base_color=(0.68, 0.84, 0.96, 1.0), roughness=0.10, emissive=(0.38, 0.48, 0.62)),
        Material("lamp_glow_mat", base_color=(1.0, 0.94, 0.76, 1.0), roughness=0.20, emissive=(0.95, 0.80, 0.50)),
        Material("lamp_shade_mat", base_color=(0.92, 0.86, 0.72, 1.0), roughness=0.75),
    ]
    for m in mats:
        model.ensure_material(m)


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
) -> None:
    cx, cz = (x0 + x1) * 0.5, (z0 + z1) * 0.5
    cy = (h0 + h1) * 0.5
    dx, dz = abs(x1 - x0), abs(z1 - z0)
    sx = dx if dx > dz else thick
    sz = dz if dz >= dx else thick
    model.add_box(mat_name, (cx, cy, cz), (sx, h1 - h0, sz), uv_scale=0.55)
    if add_baseboard and h0 <= 0.01:
        model.add_box("trim_white_mat", (cx, 0.055, cz), (sx + 0.016, 0.11, sz + 0.016), uv_scale=1.0)
    if add_collider:
        colliders.append({
            "min": [cx - sx * 0.5, h0, cz - sz * 0.5],
            "max": [cx + sx * 0.5, h1, cz + sz * 0.5],
        })


def build_door(tex: Dict[str, str], name: str, width: float = 0.92, height: float = 2.12, dark: bool = False) -> SceneModel:
    """
    Puerta con bisagra en X=0, Z=0 (hoja se extiende hacia +X en reposo).
    Se exporta separada para rotación en eje Y desde el motor Rust/Vulkan.
    """
    model = SceneModel(name)
    _register_house_materials(model, tex)
    mat_body = "walnut_mat" if dark else "trim_white_mat"
    thick = 0.055

    # Hoja principal
    model.add_box(mat_body, (width * 0.5, height * 0.5, 0.0), (width, height, thick), uv_scale=0.7)
    # Molduras decorativas de dos paneles
    for py, ph in ((0.56, 0.72), (1.48, 0.74)):
        model.add_box("walnut_mat" if dark else "wall_plaster_mat", (width * 0.5, py, thick * 0.52), (width * 0.66, ph, 0.012), uv_per_face=True)
        model.add_box("walnut_mat" if dark else "wall_plaster_mat", (width * 0.5, py, -thick * 0.52), (width * 0.66, ph, 0.012), uv_per_face=True)
    # Picaportes de latón en ambos lados
    for sz in (-1.0, 1.0):
        model.add_cylinder("brass_mat", (width - 0.11, 1.00, sz * 0.025), (width - 0.11, 1.00, sz * 0.068), 0.014, 0.014, segments=12)
        model.add_box("brass_mat", (width - 0.155, 1.00, sz * 0.072), (0.115, 0.024, 0.018))
    if dark:
        # Mirilla metálica en la puerta principal
        model.add_cylinder("brass_mat", (width * 0.5, 1.56, -0.032), (width * 0.5, 1.56, 0.032), 0.015, 0.015, segments=12)
    return model


def build_house(tex: Dict[str, str], include_ceiling: bool = False, cutaway: bool = False) -> Tuple[SceneModel, dict]:
    """Construye la casa completa y el manifiesto de escena para el motor Vulkan."""
    model = SceneModel("casa")
    _register_house_materials(model, tex)
    colliders: List[dict] = []
    H = 2.72
    T = 0.16

    # ------------------------------------------------------------------
    # PISOS
    # ------------------------------------------------------------------
    # Dormitorio + Pasillo (roble cálido)
    model.add_box("floor_wood_mat", (-1.2, -0.04, 1.6), (6.0, 0.08, 4.4), uv_scale=0.68)
    # Cocina (baldosas ajedrezadas crema/terracota)
    model.add_box("floor_tile_mat", (3.5, -0.04, 1.6), (3.4, 0.08, 4.4), uv_scale=0.65)
    # Porche exterior
    model.add_box("porch_stone_mat", (0.6, -0.06, 4.70), (4.8, 0.12, 1.85), uv_scale=0.5)
    # Césped alrededor del porche
    model.add_box("lawn_mat", (0.6, -0.14, 7.2), (14.0, 0.10, 6.2), uv_scale=0.25)
    # Felpudo justo afuera de la puerta principal (donde aparece la caja cerrada)
    model.add_box("doormat_mat", (0.6, 0.008, 4.38), (0.86, 0.016, 0.52), uv_per_face=True)

    # Techo (opcional; desactivado en la vista isométrica de corte)
    if include_ceiling:
        model.add_box("ceiling_mat", (0.5, H + 0.05, 1.6), (9.6, 0.10, 4.6), uv_scale=0.5)

    # ------------------------------------------------------------------
    # PAREDES PERIMETRALES
    # ------------------------------------------------------------------
    # Pared norte completa (Z = -0.6)
    _add_wall_segment(model, -4.2, -0.6, 1.8, -0.6, 0.0, H, T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, 1.8, -0.6, 5.2, -0.6, 0.0, H, T, "wall_kitchen_mat", colliders)

    # Pared oeste del dormitorio (X = -4.2) con ventana matutina
    _add_wall_segment(model, -4.2, -0.6, -4.2, 1.15, 0.0, H, T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -4.2, 2.55, -4.2, 3.8, 0.0, H, T, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -4.2, 1.15, -4.2, 2.55, 0.0, 0.92, T, "wall_plaster_mat", colliders, add_baseboard=True)
    _add_wall_segment(model, -4.2, 1.15, -4.2, 2.55, 2.15, H, T, "wall_plaster_mat", colliders, add_baseboard=False)
    # Ventana del dormitorio
    model.add_box("glass_sky_mat", (-4.24, 1.54, 1.85), (0.04, 1.20, 1.36))
    model.add_box("trim_white_mat", (-4.12, 0.92, 1.85), (0.24, 0.05, 1.48))
    model.add_box("trim_white_mat", (-4.16, 1.54, 1.85), (0.06, 1.22, 0.05))
    model.add_box("trim_white_mat", (-4.16, 1.54, 1.85), (0.06, 0.05, 1.40))

    # Pared este de la cocina (X = 5.2) con ventana
    _add_wall_segment(model, 5.2, -0.6, 5.2, 0.95, 0.0, H, T, "wall_kitchen_mat", colliders)
    _add_wall_segment(model, 5.2, 2.35, 5.2, 3.8, 0.0, H, T, "wall_kitchen_mat", colliders)
    _add_wall_segment(model, 5.2, 0.95, 5.2, 2.35, 0.0, 1.05, T, "wall_kitchen_mat", colliders)
    _add_wall_segment(model, 5.2, 0.95, 5.2, 2.35, 2.18, H, T, "wall_kitchen_mat", colliders, add_baseboard=False)
    model.add_box("glass_sky_mat", (5.24, 1.61, 1.65), (0.04, 1.12, 1.36))
    model.add_box("trim_white_mat", (5.12, 1.05, 1.65), (0.24, 0.05, 1.48))
    model.add_box("trim_white_mat", (5.16, 1.61, 1.65), (0.06, 1.12, 0.05))

    # Pared sur exterior (Z = 3.8) con vano de la PUERTA PRINCIPAL en X: 0.14 a 1.06
    if not cutaway:
        _add_wall_segment(model, -4.2, 3.8, 0.14, 3.8, 0.0, H, T, "wall_plaster_mat", colliders)
        _add_wall_segment(model, 1.06, 3.8, 5.2, 3.8, 0.0, H, T, "wall_plaster_mat", colliders)
        _add_wall_segment(model, 0.14, 3.8, 1.06, 3.8, 2.12, H, T, "wall_plaster_mat", colliders, add_baseboard=False)
        # Columnas del porche exterior
        for px in (-1.35, 2.55):
            model.add_box("trim_white_mat", (px, 1.32, 5.38), (0.18, 2.64, 0.18))
        # Techo pequeño del porche
        model.add_box("wall_exterior_mat", (0.60, 2.64, 4.70), (4.6, 0.14, 1.85))
    else:
        # En vista cutaway solo dejamos zócalos bajos para ver todas las habitaciones con claridad
        _add_wall_segment(model, -4.2, 3.8, 0.14, 3.8, 0.0, 0.35, T, "wall_plaster_mat", colliders)
        _add_wall_segment(model, 1.06, 3.8, 5.2, 3.8, 0.0, 0.35, T, "wall_plaster_mat", colliders)
    # Marco de la puerta principal
    model.add_box("walnut_mat", (0.12, 1.06, 3.8), (0.07, 2.14, 0.22))
    model.add_box("walnut_mat", (1.08, 1.06, 3.8), (0.07, 2.14, 0.22))
    model.add_box("walnut_mat", (0.60, 2.14, 3.8), (1.04, 0.07, 0.22))

    # ------------------------------------------------------------------
    # TABIQUES INTERIORES
    # ------------------------------------------------------------------
    # División dormitorio / pasillo (X = -0.6) con puerta en Z: 1.05 a 1.97
    _add_wall_segment(model, -0.6, -0.6, -0.6, 1.05, 0.0, H, 0.14, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -0.6, 1.97, -0.6, 3.8, 0.0, H, 0.14, "wall_plaster_mat", colliders)
    _add_wall_segment(model, -0.6, 1.05, -0.6, 1.97, 2.12, H, 0.14, "wall_plaster_mat", colliders, add_baseboard=False)
    # Marco de puerta del dormitorio
    model.add_box("trim_white_mat", (-0.6, 1.06, 1.03), (0.19, 2.14, 0.06))
    model.add_box("trim_white_mat", (-0.6, 1.06, 1.99), (0.19, 2.14, 0.06))
    model.add_box("trim_white_mat", (-0.6, 2.14, 1.51), (0.19, 0.06, 1.02))

    # División pasillo / cocina (X = 1.8) con arco amplio en Z: 0.70 a 2.65
    _add_wall_segment(model, 1.8, -0.6, 1.8, 0.70, 0.0, H, 0.14, "wall_plaster_mat", colliders)
    _add_wall_segment(model, 1.8, 2.65, 1.8, 3.8, 0.0, H, 0.14, "wall_plaster_mat", colliders)
    _add_wall_segment(model, 1.8, 0.70, 1.8, 2.65, 2.24, H, 0.14, "wall_plaster_mat", colliders, add_baseboard=False)
    # Moldura del arco
    model.add_box("trim_white_mat", (1.8, 1.12, 0.70), (0.18, 2.24, 0.06))
    model.add_box("trim_white_mat", (1.8, 1.12, 2.65), (0.18, 2.24, 0.06))
    model.add_box("trim_white_mat", (1.8, 2.26, 1.675), (0.18, 0.06, 2.02))

    # ------------------------------------------------------------------
    # MOBILIARIO DEL DORMITORIO
    # ------------------------------------------------------------------
    # Cama individual apoyada en esquina oeste/norte (X: -3.95..-1.95, Z: 2.35..3.55)
    model.add_box("walnut_mat", (-2.95, 0.18, 2.95), (2.06, 0.24, 1.24))
    model.add_box("walnut_mat", (-3.96, 0.56, 2.95), (0.09, 0.92, 1.28))  # cabecero
    model.add_box("pillow_mat", (-2.95, 0.38, 2.95), (1.96, 0.20, 1.14))  # colchón
    model.add_box("blanket_mat", (-2.58, 0.43, 2.95), (1.28, 0.20, 1.20))  # manta
    model.add_box("pillow_mat", (-3.62, 0.56, 2.95), (0.42, 0.16, 0.78), rz=-0.08)  # almohada
    colliders.append({"min": [-4.02, 0.0, 2.32], "max": [-1.92, 0.95, 3.60]})

    # Alfombra junto a la cama
    model.add_box("rug_mat", (-2.35, 0.008, 1.85), (1.50, 0.016, 1.05))

    # Velador y lámpara de noche
    model.add_box("walnut_mat", (-3.62, 0.28, 1.92), (0.50, 0.56, 0.46))
    model.add_box("brass_mat", (-3.36, 0.38, 1.92), (0.02, 0.03, 0.12))
    model.add_cylinder("dark_metal_mat", (-3.62, 0.56, 1.92), (-3.62, 0.74, 1.92), 0.06, 0.025, segments=14)
    model.add_cylinder("lamp_shade_mat", (-3.62, 0.72, 1.92), (-3.62, 0.92, 1.92), 0.14, 0.09, segments=16)
    model.add_sphere("lamp_glow_mat", (-3.62, 0.78, 1.92), (0.04, 0.045, 0.04), rings=6, segments=10)
    colliders.append({"min": [-3.90, 0.0, 1.66], "max": [-3.34, 0.95, 2.18]})

    # Armario en pared norte del dormitorio
    model.add_box("walnut_mat", (-2.45, 1.05, -0.22), (1.38, 2.10, 0.58))
    model.add_box("brass_mat", (-2.52, 1.08, 0.08), (0.02, 0.20, 0.03))
    model.add_box("brass_mat", (-2.38, 1.08, 0.08), (0.02, 0.20, 0.03))
    colliders.append({"min": [-3.16, 0.0, -0.55], "max": [-1.74, 2.12, 0.12]})

    # ------------------------------------------------------------------
    # DETALLES DEL PASILLO
    # ------------------------------------------------------------------
    # Cuadro en la pared norte del pasillo
    model.add_box("walnut_mat", (0.60, 1.56, -0.49), (0.86, 0.68, 0.04))
    model.add_box("wall_art_mat", (0.60, 1.56, -0.465), (0.76, 0.58, 0.01), uv_per_face=True)
    # Lámpara colgante del pasillo
    model.add_cylinder("dark_metal_mat", (0.60, H, 1.65), (0.60, 2.28, 1.65), 0.012, 0.012, segments=8)
    model.add_cylinder("lamp_shade_mat", (0.60, 2.20, 1.65), (0.60, 2.34, 1.65), 0.18, 0.06, segments=16)
    model.add_sphere("lamp_glow_mat", (0.60, 2.20, 1.65), (0.05, 0.05, 0.05), rings=8, segments=10)
    # Interruptor junto a la puerta del dormitorio
    model.add_box("trim_white_mat", (-0.51, 1.24, 2.22), (0.02, 0.13, 0.09))

    # ------------------------------------------------------------------
    # MOBILIARIO DE LA COCINA
    # ------------------------------------------------------------------
    # Refrigerador plateado en pared norte-oeste de cocina
    model.add_box("steel_mat", (2.38, 0.96, -0.14), (0.78, 1.92, 0.72))
    model.add_box("dark_metal_mat", (2.38, 1.24, 0.228), (0.76, 0.025, 0.015))
    model.add_box("dark_metal_mat", (2.70, 1.50, 0.255), (0.025, 0.26, 0.04))
    model.add_box("dark_metal_mat", (2.70, 0.95, 0.255), (0.025, 0.26, 0.04))
    colliders.append({"min": [1.96, 0.0, -0.52], "max": [2.80, 1.94, 0.26]})

    # Encimera norte + estufa
    model.add_box("walnut_mat", (3.95, 0.43, -0.18), (2.28, 0.86, 0.66))
    model.add_box("countertop_mat", (3.95, 0.88, -0.17), (2.32, 0.05, 0.70), uv_scale=0.9)
    # Estufa negra empotrada
    model.add_box("dark_metal_mat", (3.65, 0.915, -0.17), (0.68, 0.02, 0.56))
    for bx in (3.48, 3.82):
        for bz in (-0.32, -0.02):
            model.add_cylinder("steel_mat", (bx, 0.925, bz), (bx, 0.942, bz), 0.085, 0.075, segments=14)
    # Campana extractora
    model.add_box("steel_mat", (3.65, 1.78, -0.22), (0.76, 0.14, 0.54))
    model.add_box("steel_mat", (3.65, 2.28, -0.34), (0.28, 0.92, 0.28))
    # Alacena superior derecha
    model.add_box("walnut_mat", (4.58, 1.96, -0.30), (0.98, 0.72, 0.36))
    colliders.append({"min": [2.80, 0.0, -0.52], "max": [5.12, 0.94, 0.20]})

    # Encimera este + fregadero bajo la ventana
    model.add_box("walnut_mat", (4.76, 0.43, 1.75), (0.66, 0.86, 3.30))
    model.add_box("countertop_mat", (4.75, 0.88, 1.75), (0.70, 0.05, 3.34), uv_scale=0.9)
    # Fregadero acero inoxidable + grifo curvado
    model.add_box("steel_mat", (4.76, 0.908, 1.65), (0.48, 0.016, 0.64))
    model.add_cylinder("steel_mat", (4.94, 0.91, 1.65), (4.94, 1.18, 1.65), 0.016, 0.014, segments=10)
    model.add_cylinder("steel_mat", (4.94, 1.18, 1.65), (4.78, 1.16, 1.65), 0.014, 0.012, segments=10)
    colliders.append({"min": [4.40, 0.0, 0.18], "max": [5.14, 0.94, 3.45]})

    # Isla / mesa central de cocina (donde se abre la caja y aparece LA PALA)
    island_x, island_z, island_h = 3.35, 1.72, 0.86
    model.add_box("walnut_mat", (island_x, 0.41, island_z), (1.16, 0.82, 0.78))
    model.add_box("countertop_mat", (island_x, island_h, island_z), (1.30, 0.05, 0.92), uv_scale=0.9)
    colliders.append({"min": [island_x - 0.66, 0.0, island_z - 0.48], "max": [island_x + 0.66, island_h + 0.04, island_z + 0.48]})

    # Dos banquetas de madera al lado sur de la isla
    for sx in (3.02, 3.68):
        model.add_cylinder("walnut_mat", (sx, 0.56, 2.38), (sx, 0.61, 2.38), 0.17, 0.17, segments=16)
        for lx in (-0.11, 0.11):
            for lz in (-0.11, 0.11):
                model.add_cylinder("dark_metal_mat", (sx + lx, 0.0, 2.38 + lz), (sx + lx * 0.78, 0.56, 2.38 + lz * 0.78), 0.014, 0.012, segments=8)

    # Lámpara colgante focal iluminando la isla de la cocina
    model.add_cylinder("dark_metal_mat", (island_x, H, island_z), (island_x, 2.12, island_z), 0.013, 0.013, segments=8)
    model.add_cylinder("lamp_shade_mat", (island_x, 1.98, island_z), (island_x, 2.14, island_z), 0.24, 0.07, segments=20)
    model.add_sphere("lamp_glow_mat", (island_x, 1.98, island_z), (0.06, 0.06, 0.06), rings=8, segments=10)

    # Manifiesto de escena para el motor Rust + Vulkan 1.1
    manifest = {
        "units": "meters",
        "up_axis": "Y",
        "player": {
            "spawn": [-2.15, 0.0, 1.52],
            "eye_height": 1.62,
            "yaw_deg": 90.0,   # mirando hacia +X (puerta del dormitorio)
            "pitch_deg": -4.0,
            "radius": 0.28,
            "walk_speed": 2.4,
            "backstep_distance": 1.05,
        },
        "doors": {
            "bedroom": {
                "asset": "assets/models/door_bedroom.glb",
                "hinge": [-0.6, 0.0, 1.05],
                "closed_yaw_deg": -90.0,
                "open_yaw_deg": 5.0,
                "interact_radius": 1.65,
            },
            "front": {
                "asset": "assets/models/door_front.glb",
                "hinge": [0.14, 0.0, 3.80],
                "closed_yaw_deg": 0.0,
                "open_yaw_deg": 102.0,
                "interact_radius": 1.75,
            },
        },
        "props": {
            "box_porch": {
                "asset": "assets/models/box_closed.glb",
                "position": [0.60, 0.016, 4.38],
                "yaw_deg": 12.0,
                "interact_radius": 1.65,
            },
            "kitchen_drop_spot": {
                "position": [island_x, island_h + 0.025, island_z],
                "interact_radius": 1.75,
            },
            "spade_reveal": {
                "asset": "assets/models/spade.glb",
                "position": [island_x, island_h + 0.14, island_z],
                "pitch_deg": -38.0,
                "yaw_deg": -135.0,
                "roll_deg": -14.0,
            },
        },
        "lights": [
            {"name": "bedroom_lamp", "pos": [-3.62, 0.88, 1.92], "color": [1.0, 0.82, 0.56], "intensity": 3.2},
            {"name": "hall_pendant", "pos": [0.60, 2.15, 1.65], "color": [1.0, 0.90, 0.74], "intensity": 4.2},
            {"name": "kitchen_pendant", "pos": [island_x, 1.94, island_z], "color": [1.0, 0.95, 0.84], "intensity": 6.5},
            {"name": "morning_sun", "pos": [0.60, 4.2, 7.5], "color": [0.92, 0.95, 1.0], "intensity": 5.5},
        ],
        "colliders": colliders,
    }
    return model, manifest
