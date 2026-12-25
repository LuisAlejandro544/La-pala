"""
Generador 3D modular de la ciudad extensa de pesadilla (124 m × 120 m)
para "La pala":
- Avenida 3:33 (N-S) y Calle Principal (E-W) rodeando la casa del protagonista.
- 3 negocios ABIERTOS a los que puedes entrar con estantes llenos (Almacén 24H,
  Ferretería Nocturna con estante de palas y Café de Madrugada).
- 7 negocios CERRADOS con cortinas metálicas corrugadas y letreros oscuros.
- 3 casas vecinas huecas y accesibles con mobiliario interior básico.
- Plaza nocturna con bancos, árboles sombríos, farolas y fuente seca.

IMPORTANTE: Cero marcas comerciales ni nombres protegidos.
"""

from __future__ import annotations

from typing import Dict, List, Tuple

from mesh_lib import Material, SceneModel


def _register_city_materials(model: SceneModel, tex: Dict[str, str]) -> None:
    mats = [
        Material("city_asphalt_mat", texture_path=tex["asphalt_road"], roughness=0.58),
        Material("city_sidewalk_mat", texture_path=tex["sidewalk_concrete"], roughness=0.88),
        Material("city_brick_mat", texture_path=tex["brick_wall"], roughness=0.92),
        Material("city_shutter_mat", texture_path=tex["shop_shutter"], metallic=0.65, roughness=0.52),
        Material("city_sign_open_mat", texture_path=tex["shop_sign_open"], roughness=0.28, emissive=(0.38, 0.92, 0.56)),
        Material("city_sign_closed_mat", texture_path=tex["shop_sign_closed"], roughness=0.55, emissive=(0.42, 0.10, 0.10)),
        Material("city_shelf_goods_mat", texture_path=tex["shelf_goods"], roughness=0.72),
        Material("city_wall_light_mat", base_color=(0.56, 0.54, 0.52, 1.0), roughness=0.92),
        Material("city_wall_warm_mat", base_color=(0.54, 0.44, 0.36, 1.0), roughness=0.90),
        Material("city_wall_blue_mat", base_color=(0.32, 0.36, 0.44, 1.0), roughness=0.90),
        Material("city_roof_mat", base_color=(0.20, 0.21, 0.25, 1.0), roughness=0.95),
        Material("city_floor_wood_mat", texture_path=tex["floor_wood"], roughness=0.76),
        Material("city_floor_tile_mat", texture_path=tex["floor_kitchen_tile"], roughness=0.50),
        Material("city_walnut_mat", texture_path=tex["walnut_wood"], roughness=0.64),
        Material("city_dark_metal_mat", base_color=(0.14, 0.15, 0.18, 1.0), metallic=0.70, roughness=0.45),
        Material("city_lamp_glow_mat", base_color=(1.0, 0.84, 0.54, 1.0), roughness=0.18, emissive=(1.0, 0.80, 0.42)),
        Material("city_grass_mat", base_color=(0.11, 0.17, 0.11, 1.0), roughness=0.98),
        Material("city_tree_mat", base_color=(0.08, 0.12, 0.09, 1.0), roughness=0.96),
        Material("city_water_dark_mat", base_color=(0.12, 0.18, 0.26, 1.0), roughness=0.20),
        Material("city_glass_dark_mat", texture_path=tex["night_sky_window"], roughness=0.18, emissive=(0.06, 0.09, 0.16)),
        Material("city_shovel_hint_mat", base_color=(0.22, 0.24, 0.28, 1.0), metallic=0.75, roughness=0.38),
        Material("city_handle_mat", base_color=(0.55, 0.36, 0.20, 1.0), roughness=0.70),
        Material("city_chapala_sign_mat", texture_path=tex["chapala_sign"], roughness=0.22, emissive=(0.82, 0.42, 0.28)),
        Material("city_butcher_tile_mat", texture_path=tex["butcher_tile"], roughness=0.34),
        Material("city_butcher_counter_mat", texture_path=tex["butcher_counter"], roughness=0.26, emissive=(0.14, 0.16, 0.18)),
        Material("city_chapala_red_mat", base_color=(0.66, 0.12, 0.11, 1.0), roughness=0.72),
        Material("city_chapala_cream_mat", base_color=(0.88, 0.84, 0.74, 1.0), roughness=0.80),
        Material("city_steel_mat", base_color=(0.62, 0.65, 0.70, 1.0), metallic=0.85, roughness=0.32),
    ]
    for m in mats:
        model.ensure_material(m)


def _add_box_col(
    model: SceneModel,
    mat: str,
    center: Tuple[float, float, float],
    size: Tuple[float, float, float],
    colliders: List[dict],
    uv_scale: float = 0.5,
    collide: bool = True,
) -> None:
    model.add_box(mat, center, size, uv_scale=uv_scale)
    if collide:
        cx, cy, cz = center
        sx, sy, sz = size
        colliders.append({
            "min": [round(cx - sx * 0.5, 3), round(cy - sy * 0.5, 3), round(cz - sz * 0.5, 3)],
            "max": [round(cx + sx * 0.5, 3), round(cy + sy * 0.5, 3), round(cz + sz * 0.5, 3)],
        })


def _add_streetlamp(model: SceneModel, x: float, z: float, lights: List[dict], name: str) -> None:
    """Farola urbana de vapor de sodio con poste metálico oscuro."""
    model.add_cylinder("city_dark_metal_mat", (x, 0.0, z), (x, 4.9, z), 0.10, 0.07, segments=8)
    model.add_box("city_dark_metal_mat", (x, 4.92, z), (0.85, 0.10, 0.18))
    model.add_box("city_lamp_glow_mat", (x, 4.82, z), (0.48, 0.10, 0.22))
    lights.append({
        "name": name,
        "pos": [round(x, 2), 4.45, round(z, 2)],
        "color": [1.0, 0.78, 0.44],
        "intensity": 6.2,
        "base_intensity": 6.2,
        "switch": "always",
    })


def _add_shelf_unit(
    model: SceneModel,
    cx: float,
    cz: float,
    length: float,
    axis: str,
    colliders: List[dict],
    with_shovels: bool = False,
) -> None:
    """Estante de negocio con cajas/productos genéricos (o palas en la ferretería)."""
    depth = 0.62
    height = 2.05
    sx, sz = (length, depth) if axis == "x" else (depth, length)
    _add_box_col(model, "city_dark_metal_mat", (cx, height * 0.5, cz), (sx, height, sz), colliders, uv_scale=0.6)
    if axis == "x":
        model.add_box("city_shelf_goods_mat", (cx, 1.02, cz + depth * 0.51), (length * 0.92, 1.72, 0.04), uv_per_face=True)
        model.add_box("city_shelf_goods_mat", (cx, 1.02, cz - depth * 0.51), (length * 0.92, 1.72, 0.04), uv_per_face=True)
    else:
        model.add_box("city_shelf_goods_mat", (cx + depth * 0.51, 1.02, cz), (0.04, 1.72, length * 0.92), uv_per_face=True)
        model.add_box("city_shelf_goods_mat", (cx - depth * 0.51, 1.02, cz), (0.04, 1.72, length * 0.92), uv_per_face=True)
    if with_shovels:
        # Guiño cómico de pesadilla: una fila de palas en exhibición en la ferretería
        for i in range(4):
            off = -length * 0.34 + i * (length * 0.22)
            px = cx + (off if axis == "x" else depth * 0.62)
            pz = cz + (depth * 0.62 if axis == "x" else off)
            model.add_cylinder("city_handle_mat", (px, 0.35, pz), (px, 1.55, pz), 0.025, 0.022, segments=6)
            model.add_box("city_shovel_hint_mat", (px, 0.22, pz), (0.22, 0.28, 0.04))


def _add_closed_shop(
    model: SceneModel,
    x0: float,
    x1: float,
    z0: float,
    z1: float,
    h: float,
    front_side: str,
    wall_mat: str,
    colliders: List[dict],
    pois: List[dict],
    shop_id: str,
    label: str,
) -> None:
    cx, cz = (x0 + x1) * 0.5, (z0 + z1) * 0.5
    sx, sz = x1 - x0, z1 - z0
    _add_box_col(model, wall_mat, (cx, h * 0.5, cz), (sx, h, sz), colliders, uv_scale=0.25)
    model.add_box("city_roof_mat", (cx, h + 0.14, cz), (sx + 0.35, 0.28, sz + 0.35), uv_scale=0.4)
    # Cortina metálica y cartel "CERRADO"
    if front_side == "north":
        model.add_box("city_shutter_mat", (cx, 1.45, z0 - 0.05), (sx * 0.62, 2.75, 0.10), uv_per_face=True)
        model.add_box("city_sign_closed_mat", (cx, h - 0.65, z0 - 0.09), (sx * 0.54, 0.68, 0.12), uv_per_face=True)
        pois.append({"id": shop_id, "label": label, "kind": "closed_shop", "position": [round(cx, 2), 1.3, round(z0 - 1.0, 2)], "radius": 2.4, "dialogue_key": "dlg_shop_closed"})
    elif front_side == "south":
        model.add_box("city_shutter_mat", (cx, 1.45, z1 + 0.05), (sx * 0.62, 2.75, 0.10), uv_per_face=True)
        model.add_box("city_sign_closed_mat", (cx, h - 0.65, z1 + 0.09), (sx * 0.54, 0.68, 0.12), uv_per_face=True)
        pois.append({"id": shop_id, "label": label, "kind": "closed_shop", "position": [round(cx, 2), 1.3, round(z1 + 1.0, 2)], "radius": 2.4, "dialogue_key": "dlg_shop_closed"})
    elif front_side == "west":
        model.add_box("city_shutter_mat", (x0 - 0.05, 1.45, cz), (0.10, 2.75, sz * 0.62), uv_per_face=True)
        model.add_box("city_sign_closed_mat", (x0 - 0.09, h - 0.65, cz), (0.12, 0.68, sz * 0.54), uv_per_face=True)
        pois.append({"id": shop_id, "label": label, "kind": "closed_shop", "position": [round(x0 - 1.0, 2), 1.3, round(cz, 2)], "radius": 2.4, "dialogue_key": "dlg_shop_closed"})
    else:
        model.add_box("city_shutter_mat", (x1 + 0.05, 1.45, cz), (0.10, 2.75, sz * 0.62), uv_per_face=True)
        model.add_box("city_sign_closed_mat", (x1 + 0.09, h - 0.65, cz), (0.12, 0.68, sz * 0.54), uv_per_face=True)
        pois.append({"id": shop_id, "label": label, "kind": "closed_shop", "position": [round(x1 + 1.0, 2), 1.3, round(cz, 2)], "radius": 2.4, "dialogue_key": "dlg_shop_closed"})


def _add_enterable_building(
    model: SceneModel,
    x0: float,
    x1: float,
    z0: float,
    z1: float,
    h: float,
    door_side: str,
    wall_mat: str,
    floor_mat: str,
    colliders: List[dict],
) -> None:
    """Construye un edificio hueco (casa o tienda abierta) con puerta real transitable."""
    t = 0.24
    dw = 2.60
    dh = 2.45
    cx, cz = (x0 + x1) * 0.5, (z0 + z1) * 0.5
    sx, sz = x1 - x0, z1 - z0
    model.add_box(floor_mat, (cx, 0.01, cz), (sx, 0.04, sz), uv_scale=0.5)
    model.add_box("city_roof_mat", (cx, h + 0.12, cz), (sx + 0.30, 0.24, sz + 0.30), uv_scale=0.4)

    # Muro Norte (z0)
    if door_side == "north":
        seg = (sx - dw) * 0.5
        _add_box_col(model, wall_mat, (x0 + seg * 0.5, h * 0.5, z0), (seg, h, t), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (x1 - seg * 0.5, h * 0.5, z0), (seg, h, t), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (cx, dh + (h - dh) * 0.5, z0), (dw, h - dh, t), colliders, uv_scale=0.35, collide=False)
    else:
        _add_box_col(model, wall_mat, (cx, h * 0.5, z0), (sx, h, t), colliders, uv_scale=0.35)

    # Muro Sur (z1)
    if door_side == "south":
        seg = (sx - dw) * 0.5
        _add_box_col(model, wall_mat, (x0 + seg * 0.5, h * 0.5, z1), (seg, h, t), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (x1 - seg * 0.5, h * 0.5, z1), (seg, h, t), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (cx, dh + (h - dh) * 0.5, z1), (dw, h - dh, t), colliders, uv_scale=0.35, collide=False)
    else:
        _add_box_col(model, wall_mat, (cx, h * 0.5, z1), (sx, h, t), colliders, uv_scale=0.35)

    # Muro Oeste (x0)
    if door_side == "west":
        seg = (sz - dw) * 0.5
        _add_box_col(model, wall_mat, (x0, h * 0.5, z0 + seg * 0.5), (t, h, seg), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (x0, h * 0.5, z1 - seg * 0.5), (t, h, seg), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (x0, dh + (h - dh) * 0.5, cz), (t, h - dh, dw), colliders, uv_scale=0.35, collide=False)
    else:
        _add_box_col(model, wall_mat, (x0, h * 0.5, cz), (t, h, sz), colliders, uv_scale=0.35)

    # Muro Este (x1)
    if door_side == "east":
        seg = (sz - dw) * 0.5
        _add_box_col(model, wall_mat, (x1, h * 0.5, z0 + seg * 0.5), (t, h, seg), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (x1, h * 0.5, z1 - seg * 0.5), (t, h, seg), colliders, uv_scale=0.35)
        _add_box_col(model, wall_mat, (x1, dh + (h - dh) * 0.5, cz), (t, h - dh, dw), colliders, uv_scale=0.35, collide=False)
    else:
        _add_box_col(model, wall_mat, (x1, h * 0.5, cz), (t, h, sz), colliders, uv_scale=0.35)


def build_city(tex: Dict[str, str]) -> Tuple[SceneModel, dict]:
    """Genera la ciudad extensa nocturna (sin solapar el lote de nuestra casa)."""
    model = SceneModel("ciudad_pesadilla")
    _register_city_materials(model, tex)
    colliders: List[dict] = []
    lights: List[dict] = []
    pois: List[dict] = []

    # Suelo urbano base (ligeramente bajo Y=0 para cero z-fighting con nuestra casa)
    model.add_box("city_sidewalk_mat", (0.0, -0.14, 8.0), (126.0, 0.12, 122.0), uv_scale=0.14)

    # Red de avenidas asfaltadas alrededor de la casa (-4.8..6.0, -9.4..10.6)
    model.add_box("city_asphalt_mat", (-14.0, -0.055, 8.0), (11.0, 0.05, 118.0), uv_scale=0.14)   # Avenida 3:33 (N-S)
    model.add_box("city_asphalt_mat", (0.0, -0.050, 16.1), (122.0, 0.05, 11.0), uv_scale=0.14)    # Calle Principal (E-W)
    model.add_box("city_asphalt_mat", (0.0, -0.050, -21.0), (122.0, 0.05, 10.0), uv_scale=0.14)   # Calle Norte (E-W)
    model.add_box("city_asphalt_mat", (0.0, -0.050, 49.0), (122.0, 0.05, 10.0), uv_scale=0.14)    # Calle Sur (E-W)

    # Muros invisibles de borde urbano (124m x 120m)
    colliders.append({"min": [-63.0, 0.0, -53.0], "max": [-61.5, 5.0, 69.0]})
    colliders.append({"min": [61.5, 0.0, -53.0], "max": [63.0, 5.0, 69.0]})
    colliders.append({"min": [-63.0, 0.0, -53.0], "max": [63.0, 5.0, -51.5]})
    colliders.append({"min": [-63.0, 0.0, 67.5], "max": [63.0, 5.0, 69.0]})

    # Farolas de Avenida 3:33 y Calle Principal (marcando el camino a casa)
    for i, z in enumerate((-34.0, -10.0, 6.0, 26.0, 42.0)):
        _add_streetlamp(model, -7.8, z, lights, f"streetlamp_ave_{i}")
    for i, x in enumerate((-42.0, -26.0, 10.0, 28.0, 46.0)):
        _add_streetlamp(model, x, 22.8, lights, f"streetlamp_main_{i}")

    # ==================================================================
    # 1. NEGOCIOS ABIERTOS CON ESTANTES (puedes entrar y explorarlos)
    # ==================================================================
    # Almacén 24H (frente a Calle Principal, lado sur)
    _add_enterable_building(model, 13.0, 28.0, 24.5, 38.5, 4.1, "north", "city_wall_light_mat", "city_floor_tile_mat", colliders)
    model.add_box("city_sign_open_mat", (20.5, 3.35, 24.38), (5.6, 0.72, 0.14), uv_per_face=True)
    model.add_box("city_lamp_glow_mat", (20.5, 3.92, 31.5), (1.8, 0.08, 0.45))
    _add_shelf_unit(model, 17.0, 31.2, 5.6, "z", colliders)
    _add_shelf_unit(model, 20.5, 31.2, 5.6, "z", colliders)
    _add_shelf_unit(model, 24.0, 31.2, 5.6, "z", colliders)
    _add_box_col(model, "city_walnut_mat", (16.5, 0.52, 26.8), (3.4, 1.04, 0.9), colliders)
    lights.append({"name": "shop_market_glow", "pos": [20.5, 3.45, 31.0], "color": [0.82, 0.98, 0.88], "intensity": 8.0, "base_intensity": 8.0, "switch": "always"})
    pois.append({"id": "shelf_market", "label": "Estante de almacén", "kind": "shelf", "position": [20.5, 1.2, 29.0], "radius": 2.4, "dialogue_key": "dlg_shelf_market"})

    # Ferretería Nocturna (con guiño de estante lleno de palas!)
    _add_enterable_building(model, -36.5, -23.0, 24.5, 38.0, 4.0, "north", "city_brick_mat", "city_sidewalk_mat", colliders)
    model.add_box("city_sign_open_mat", (-29.75, 3.30, 24.38), (5.4, 0.70, 0.14), uv_per_face=True)
    model.add_box("city_lamp_glow_mat", (-29.75, 3.82, 31.2), (1.6, 0.08, 0.40))
    _add_shelf_unit(model, -32.8, 31.4, 5.0, "z", colliders)
    _add_shelf_unit(model, -26.8, 31.4, 5.0, "z", colliders, with_shovels=True)
    lights.append({"name": "shop_hardware_glow", "pos": [-29.75, 3.35, 31.2], "color": [1.0, 0.88, 0.66], "intensity": 7.5, "base_intensity": 7.5, "switch": "always"})
    pois.append({"id": "shelf_hardware", "label": "Estante de palas", "kind": "shelf", "position": [-26.8, 1.2, 30.2], "radius": 2.5, "dialogue_key": "dlg_shelf_hardware"})

    # Café de Madrugada (este de nuestra casa)
    _add_enterable_building(model, 13.5, 25.5, -10.5, 2.0, 3.9, "south", "city_wall_warm_mat", "city_floor_wood_mat", colliders)
    model.add_box("city_sign_open_mat", (19.5, 3.25, 2.12), (4.8, 0.68, 0.14), uv_per_face=True)
    model.add_box("city_lamp_glow_mat", (19.5, 3.72, -4.0), (1.4, 0.08, 0.36))
    _add_shelf_unit(model, 19.5, -9.5, 7.6, "x", colliders)
    _add_box_col(model, "city_walnut_mat", (19.5, 0.54, -7.2), (6.4, 1.08, 0.85), colliders)
    for tx, tz in ((16.8, -2.5), (22.2, -2.5)):
        _add_box_col(model, "city_walnut_mat", (tx, 0.42, tz), (1.3, 0.84, 1.1), colliders)
    lights.append({"name": "shop_cafe_glow", "pos": [19.5, 3.20, -4.0], "color": [1.0, 0.78, 0.50], "intensity": 7.2, "base_intensity": 7.2, "switch": "always"})
    pois.append({"id": "shelf_cafe", "label": "Estante del café", "kind": "shelf", "position": [19.5, 1.2, -6.5], "radius": 2.5, "dialogue_key": "dlg_shelf_cafe"})

    # Carnicería Chapala (frente a Calle Principal, lado sur, cruzando desde Tu casa)
    ch_x0, ch_x1, ch_z0, ch_z1, ch_h = -6.0, 8.5, 24.5, 38.5, 4.3
    ch_cx, ch_cz = (ch_x0 + ch_x1) * 0.5, (ch_z0 + ch_z1) * 0.5
    _add_enterable_building(
        model,
        ch_x0, ch_x1, ch_z0, ch_z1, ch_h,
        "north",
        "city_chapala_cream_mat",
        "city_butcher_tile_mat",
        colliders,
    )
    # Zócalo rojo clásico en fachada y franjas de toldo rojiblanco sobre la entrada
    model.add_box("city_chapala_red_mat", (-2.6, 0.55, ch_z0 - 0.14), (6.7, 1.10, 0.08))
    model.add_box("city_chapala_red_mat", (5.1, 0.55, ch_z0 - 0.14), (6.7, 1.10, 0.08))
    for i in range(9):
        ax = ch_x0 + 0.85 + i * 1.60
        amat = "city_chapala_red_mat" if (i % 2 == 0) else "city_chapala_cream_mat"
        model.add_box(amat, (ax, 2.78, ch_z0 - 0.48), (1.58, 0.14, 0.96))
        model.add_box(amat, (ax, 2.60, ch_z0 - 0.92), (1.58, 0.28, 0.08))
    # Letrero luminoso principal "CARNICERIA CHAPALA"
    model.add_box("city_chapala_sign_mat", (ch_cx, 3.62, ch_z0 - 0.22), (7.6, 1.32, 0.16), uv_per_face=True)
    # Revestimiento interior de azulejo cerámico blanco con cenefa roja
    model.add_box("city_butcher_tile_mat", (ch_cx, 1.35, ch_z1 - 0.15), (ch_x1 - ch_x0 - 0.5, 2.65, 0.05), uv_scale=0.6)
    model.add_box("city_butcher_tile_mat", (ch_x0 + 0.15, 1.35, ch_cz), (0.05, 2.65, ch_z1 - ch_z0 - 0.5), uv_scale=0.6)
    model.add_box("city_butcher_tile_mat", (ch_x1 - 0.15, 1.35, ch_cz), (0.05, 2.65, ch_z1 - ch_z0 - 0.5), uv_scale=0.6)
    # Lámpara fluorescente cálida interior
    model.add_box("city_lamp_glow_mat", (ch_cx, ch_h - 0.16, 30.5), (2.8, 0.08, 0.42))
    model.add_box("city_lamp_glow_mat", (ch_cx, ch_h - 0.16, 35.0), (2.4, 0.08, 0.36))
    # Vitrina refrigerada de carnicería (lado este interior, mirando al pasillo -X)
    _add_box_col(model, "city_steel_mat", (5.8, 0.58, 31.4), (1.25, 1.16, 7.2), colliders)
    model.add_box("city_butcher_counter_mat", (5.16, 0.62, 31.4), (0.04, 1.06, 7.0), uv_per_face=True)
    # Barra/mesita lateral oeste donde va la radio vintage AM/FM
    _add_box_col(model, "city_walnut_mat", (-2.6, 0.45, 29.0), (1.20, 0.90, 2.30), colliders)
    # Estante principal de acero y madera en el fondo sur (donde reposa la solicitud Chapala)
    _add_box_col(model, "city_steel_mat", (ch_cx, 0.96, 36.2), (5.2, 1.92, 0.72), colliders)
    model.add_box("city_walnut_mat", (ch_cx, 1.04, 35.72), (5.0, 0.08, 0.46))
    model.add_box("city_shelf_goods_mat", (ch_cx - 1.55, 1.48, 35.84), (1.50, 0.78, 0.06), uv_per_face=True)
    model.add_box("city_shelf_goods_mat", (ch_cx + 1.55, 1.48, 35.84), (1.50, 0.78, 0.06), uv_per_face=True)
    lights.append({
        "name": "chapala_sign_glow",
        "pos": [round(ch_cx, 2), 3.35, round(ch_z0 - 1.4, 2)],
        "color": [1.0, 0.48, 0.32],
        "intensity": 8.6,
        "base_intensity": 8.6,
        "switch": "always",
    })
    lights.append({
        "name": "chapala_interior_glow",
        "pos": [round(ch_cx, 2), 3.45, 32.2],
        "color": [1.0, 0.90, 0.80],
        "intensity": 7.2,
        "base_intensity": 7.2,
        "switch": "always",
    })
    pois.append({
        "id": "carniceria_chapala",
        "label": "Carnicería Chapala",
        "kind": "chapala",
        "position": [round(ch_cx, 2), 1.35, round(ch_z0 + 1.4, 2)],
        "radius": 2.8,
        "dialogue_key": "dlg_chapala_sign",
    })

    # ==================================================================
    # 2. NEGOCIOS CERRADOS (cortina metálica bajada)
    # ==================================================================
    _add_closed_shop(model, 30.5, 41.5, 24.5, 37.5, 4.4, "north", "city_brick_mat", colliders, pois, "shop_bakery", "Panadería cerrada")
    _add_closed_shop(model, 43.5, 55.0, 24.5, 37.5, 4.8, "north", "city_wall_blue_mat", colliders, pois, "shop_books", "Librería cerrada")
    _add_closed_shop(model, -49.5, -38.5, 24.5, 37.5, 4.2, "north", "city_wall_light_mat", colliders, pois, "shop_pharmacy", "Farmacia cerrada")
    _add_closed_shop(model, -36.5, -24.5, -40.5, -29.0, 4.6, "south", "city_wall_blue_mat", colliders, pois, "shop_workshop", "Taller cerrado")
    _add_closed_shop(model, 29.0, 40.0, -10.5, -1.0, 3.8, "south", "city_brick_mat", colliders, pois, "shop_kiosk", "Quiosco cerrado")
    _add_closed_shop(model, 13.5, 24.5, 56.5, 65.0, 4.5, "north", "city_wall_warm_mat", colliders, pois, "shop_stationery", "Papelería cerrada")
    _add_closed_shop(model, -36.5, -24.5, 56.5, 65.0, 4.9, "north", "city_brick_mat", colliders, pois, "shop_clothes", "Tienda cerrada")

    # ==================================================================
    # 3. CASAS VECINAS A LAS QUE PUEDES ENTRAR
    # ==================================================================
    # Casa Norte 1
    _add_enterable_building(model, 15.0, 25.5, -40.5, -29.5, 3.6, "south", "city_wall_warm_mat", "city_floor_wood_mat", colliders)
    _add_box_col(model, "city_walnut_mat", (18.0, 0.40, -37.2), (1.8, 0.80, 1.0), colliders)
    _add_box_col(model, "city_wall_blue_mat", (22.6, 0.44, -37.8), (2.2, 0.88, 1.2), colliders)
    lights.append({"name": "house_north_lamp", "pos": [20.2, 2.9, -35.0], "color": [0.78, 0.84, 1.0], "intensity": 4.2, "base_intensity": 4.2, "switch": "always"})

    # Casa Norte 2
    _add_enterable_building(model, 31.0, 42.0, -40.5, -29.5, 3.6, "south", "city_wall_light_mat", "city_floor_tile_mat", colliders)
    _add_box_col(model, "city_walnut_mat", (34.2, 0.38, -37.0), (2.0, 0.76, 1.3), colliders)
    _add_box_col(model, "city_dark_metal_mat", (39.2, 0.96, -38.8), (1.6, 1.92, 0.65), colliders)
    lights.append({"name": "house_east_lamp", "pos": [36.5, 2.9, -35.0], "color": [1.0, 0.84, 0.64], "intensity": 4.0, "base_intensity": 4.0, "switch": "always"})

    # Casa Noroeste
    _add_enterable_building(model, -52.0, -41.5, -40.5, -29.5, 3.6, "south", "city_wall_blue_mat", "city_floor_wood_mat", colliders)
    _add_box_col(model, "city_walnut_mat", (-46.5, 0.42, -37.5), (1.8, 0.84, 0.95), colliders)
    lights.append({"name": "house_west_lamp", "pos": [-46.7, 2.9, -35.0], "color": [0.92, 0.78, 0.98], "intensity": 3.8, "base_intensity": 3.8, "switch": "always"})

    # ==================================================================
    # 4. PLAZA / PARQUE NOCTURNO (al oeste de Avenida 3:33)
    # ==================================================================
    model.add_box("city_grass_mat", (-38.5, -0.02, -2.0), (26.0, 0.04, 18.0), uv_scale=0.18)
    # Fuente central oscura
    _add_box_col(model, "city_sidewalk_mat", (-38.5, 0.36, -2.0), (4.6, 0.72, 4.6), colliders)
    model.add_box("city_water_dark_mat", (-38.5, 0.68, -2.0), (3.8, 0.14, 3.8))
    model.add_cylinder("city_sidewalk_mat", (-38.5, 0.72, -2.0), (-38.5, 1.95, -2.0), 0.34, 0.24, segments=10)
    # Bancos y árboles oscuros del parque
    for bx, bz in ((-31.5, -6.5), (-31.5, 2.5), (-45.5, -6.5), (-45.5, 2.5)):
        _add_box_col(model, "city_walnut_mat", (bx, 0.36, bz), (2.2, 0.52, 0.68), colliders)
    for tx, tz in ((-48.0, -8.2), (-29.0, -8.2), (-48.0, 4.4), (-29.0, 4.4)):
        model.add_cylinder("city_walnut_mat", (tx, 0.0, tz), (tx, 3.1, tz), 0.22, 0.15, segments=8)
        model.add_sphere("city_tree_mat", (tx, 3.8, tz), (1.85, 2.1, 1.85), rings=8, segments=10)

    # Edificios de silueta lejana en los bordes para profundidad urbana
    for x0, x1, z0, z1, h in (
        (-59.0, -52.5, 24.5, 39.0, 9.5),
        (56.5, 61.5, 24.5, 40.0, 10.5),
        (46.0, 58.0, -12.0, 4.0, 8.8),
        (46.0, 58.0, -42.0, -29.0, 9.2),
    ):
        _add_box_col(model, "city_brick_mat", ((x0 + x1) * 0.5, h * 0.5, (z0 + z1) * 0.5), (x1 - x0, h, z1 - z0), colliders, uv_scale=0.18)

    # Marcador de "Tu casa" frente al porche para no perderse
    pois.append({"id": "home_marker", "label": "Tu casa (3:33 AM)", "kind": "home", "position": [0.8, 1.2, 6.2], "radius": 2.3, "dialogue_key": "dlg_home_marker"})

    city_manifest = {
        "bounds": {"min_x": -61.5, "max_x": 61.5, "min_z": -51.5, "max_z": 67.5},
        "home_pos": [0.80, 0.0, 5.22],
        "wake_up_pos": [-8.2, 0.0, 2.2],
        "wake_up_yaw_deg": 180.0,
        "walk_surface": {
            "name": "city_ground",
            "kind": "flat",
            "min_x": -62.0,
            "max_x": 62.0,
            "min_z": -52.0,
            "max_z": 68.0,
            "y0": 0.0,
            "y1": 0.0,
        },
        "pois": pois,
        "lights": lights,
        "colliders": colliders,
        "chapala": {
            "bounds_min": [ch_x0, 0.0, ch_z0],
            "bounds_max": [ch_x1, ch_h, ch_z1],
            "entry_trigger_min": [-0.3, 0.0, 24.8],
            "entry_trigger_max": [2.8, 3.0, 29.0],
            "walk_start": [1.25, 0.0, 25.5],
            "walk_target": [1.25, 0.0, 33.4],
            "shelf_job_pos": [1.25, 1.50, 35.58],
            "radio_pos": [-2.55, 0.90, 29.0],
            "chaser_spawn": [1.25, 1.38, 34.4],
        },
        "patrol_spawns": [
            {"points": [[-14.0, 1.38, 16.0], [-14.0, 1.38, 46.0], [-14.0, 1.38, -20.0]]},
            {"points": [[18.0, 1.38, 16.0], [42.0, 1.38, 16.0], [18.0, 1.38, 48.0]]},
            {"points": [[-28.0, 1.38, 16.0], [-48.0, 1.38, 16.0], [-28.0, 1.38, -16.0]]},
            {"points": [[-38.0, 1.38, -2.0], [-20.0, 1.38, -21.0], [12.0, 1.38, -21.0]]},
            {"points": [[10.0, 1.38, 49.0], [-14.0, 1.38, 49.0], [34.0, 1.38, 49.0]]},
        ],
    }
    return model, city_manifest
