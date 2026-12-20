"""
Generador 3D procedural de la pala basada en la silueta y materiales de la
referencia visual:
- Hoja curva forjada en acero negro satinado con punta redondeada y nervadura central.
- Rebordes superiores planos (apoyo del pie).
- Casquillo cónico negro conectado a la nervadura con remaches metálicos.
- Tramo intermedio de madera barnizada color miel/ocre.
- Empuñadura ergonómica tipo "D" en negro satinado con barra cilíndrica de agarre.
- Calcomanía amarilla circular GENÉRICA de precaución (sin marcas ni logotipos).

Orientación local: eje longitudinal a lo largo de +Y (punta en Y=0, empuñadura D
en Y≈0.84 m). La cara cóncava (frontal) mira hacia +Z.
"""

from __future__ import annotations

import math
from typing import Dict, List, Tuple

from mesh_lib import Material, SceneModel, Vec3, v_add, v_cross, v_norm, v_sub


def _blade_half_width(t: float) -> float:
    """
    Perfil de ancho de la hoja:
    t = 0.0 -> punta redondeada
    t = 1.0 -> borde superior (hombros)
    """
    if t < 0.34:
        u = t / 0.34
        return 0.106 * math.pow(max(0.0, u), 0.56)
    return 0.106 + 0.008 * math.sin(((t - 0.34) / 0.66) * math.pi * 0.65)


def _blade_surface_z(u: float, t: float) -> float:
    """
    Profundidad Z de la superficie principal de la hoja:
    - Curvatura cóncava transversal (forma de cuchara).
    - Curvatura longitudinal sutil hacia adelante en la punta.
    - Nervadura central estampada que se funde hacia el cuello metálico.
    """
    dish = 0.022 * (u * u) * (0.35 + 0.65 * t)
    scoop = 0.018 * (1.0 - t) ** 1.7
    # Nervadura central sobresaliente hacia atrás (-Z) y leve relieve hacia adelante (+Z)
    rib_env = math.exp(-((u / 0.20) ** 2)) * max(0.0, (t - 0.18) / 0.82) ** 0.75
    rib = -0.013 * rib_env
    return dish + scoop + rib


def build_spade(tex: Dict[str, str]) -> SceneModel:
    model = SceneModel("pala")

    model.ensure_material(Material(
        name="spade_blade_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.58,
        roughness=0.40,
        texture_path=tex["spade_blade"],
        double_sided=True,
    ))
    model.ensure_material(Material(
        name="forged_steel_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.68,
        roughness=0.34,
        texture_path=tex["forged_steel"],
    ))
    model.ensure_material(Material(
        name="handle_wood_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.04,
        roughness=0.46,
        texture_path=tex["handle_wood"],
    ))
    model.ensure_material(Material(
        name="rivet_steel_mat",
        base_color=(0.76, 0.78, 0.82, 1.0),
        metallic=0.92,
        roughness=0.22,
    ))

    # 1. Hoja forjada con espesor real (caras frontal, trasera y borde perimetral)
    blade_len = 0.275
    thickness = 0.0042
    nt = 18
    nu = 18

    sm_blade = model.mesh("spade_blade_mat")
    front_pts: List[List[Vec3]] = []
    back_pts: List[List[Vec3]] = []
    uvs: List[List[Tuple[float, float]]] = []

    for it in range(nt + 1):
        t = it / nt
        y = t * blade_len
        hw = _blade_half_width(t)
        f_row: List[Vec3] = []
        b_row: List[Vec3] = []
        uv_row: List[Tuple[float, float]] = []
        for iu in range(nu + 1):
            u = -1.0 + 2.0 * (iu / nu)
            x = u * hw
            # Redondea el borde superior cerca de las esquinas
            y_adj = y
            if t > 0.88:
                y_adj -= 0.006 * (u * u) * ((t - 0.88) / 0.12)
            z_mid = _blade_surface_z(u, t)
            # Adelgaza ligeramente el filo en la punta
            half_th = thickness * 0.5 * (0.35 + 0.65 * min(1.0, t / 0.25))
            f_row.append((x, y_adj, z_mid + half_th))
            b_row.append((x, y_adj, z_mid - half_th))
            uv_row.append((0.5 + u * 0.48, t))
        front_pts.append(f_row)
        back_pts.append(b_row)
        uvs.append(uv_row)

    # Calcula normales suaves de las rejillas frontal y trasera
    def grid_normals(grid: List[List[Vec3]], flip: bool) -> List[List[Vec3]]:
        norms: List[List[Vec3]] = []
        for it in range(nt + 1):
            row: List[Vec3] = []
            for iu in range(nu + 1):
                i0 = max(0, iu - 1)
                i1 = min(nu, iu + 1)
                j0 = max(0, it - 1)
                j1 = min(nt, it + 1)
                du = v_sub(grid[it][i1], grid[it][i0])
                dt = v_sub(grid[j1][iu], grid[j0][iu])
                n = v_cross(du, dt)
                if flip:
                    n = (-n[0], -n[1], -n[2])
                row.append(v_norm(n))
            norms.append(row)
        return norms

    f_norms = grid_normals(front_pts, flip=False)
    b_norms = grid_normals(back_pts, flip=True)

    f_idx = [[sm_blade.add_vertex(front_pts[j][i], f_norms[j][i], uvs[j][i]) for i in range(nu + 1)] for j in range(nt + 1)]
    b_idx = [[sm_blade.add_vertex(back_pts[j][i], b_norms[j][i], (uvs[j][i][0], 0.90)) for i in range(nu + 1)] for j in range(nt + 1)]

    for j in range(nt):
        for i in range(nu):
            sm_blade.add_tri(f_idx[j][i], f_idx[j][i + 1], f_idx[j + 1][i + 1])
            sm_blade.add_tri(f_idx[j][i], f_idx[j + 1][i + 1], f_idx[j + 1][i])
            sm_blade.add_tri(b_idx[j][i], b_idx[j + 1][i + 1], b_idx[j][i + 1])
            sm_blade.add_tri(b_idx[j][i], b_idx[j + 1][i], b_idx[j + 1][i + 1])

    # Cierre del perímetro lateral y superior de la hoja
    sm_steel = model.mesh("forged_steel_mat")
    for j in range(nt):
        # Borde izquierdo
        sm_steel.add_flat_quad(back_pts[j][0], front_pts[j][0], front_pts[j + 1][0], back_pts[j + 1][0])
        # Borde derecho
        sm_steel.add_flat_quad(front_pts[j][nu], back_pts[j][nu], back_pts[j + 1][nu], front_pts[j + 1][nu])
    for i in range(nu):
        # Borde punta y borde superior
        sm_steel.add_flat_quad(front_pts[0][i], back_pts[0][i], back_pts[0][i + 1], front_pts[0][i + 1])
        sm_steel.add_flat_quad(back_pts[nt][i], front_pts[nt][i], front_pts[nt][i + 1], back_pts[nt][i + 1])

    # 2. Rebordes superiores planos (apoyapié en ambos hombros de la hoja)
    for side in (-1.0, 1.0):
        model.add_box(
            "forged_steel_mat",
            center=(side * 0.068, blade_len - 0.002, 0.015),
            size=(0.072, 0.006, 0.022),
            rx=-0.10,
            rz=side * -0.05,
        )

    # 3. Nervadura central / cuello forjado que nace en la hoja y sube hasta el casquillo
    neck_pts: List[Vec3] = [
        (0.0, 0.135, 0.002),
        (0.0, 0.195, 0.000),
        (0.0, 0.255, 0.006),
        (0.0, 0.295, 0.016),
        (0.0, 0.345, 0.022),
        (0.0, 0.420, 0.024),
        (0.0, 0.495, 0.024),
    ]
    neck_radii = [
        (0.012, 0.007),
        (0.016, 0.012),
        (0.019, 0.016),
        (0.020, 0.018),
        (0.0195, 0.0195),
        (0.0185, 0.0185),
        (0.0180, 0.0180),
    ]
    model.add_swept_tube("forged_steel_mat", neck_pts, neck_radii, segments=18)

    # Anillo de refuerzo y remache en la unión casquillo-madera
    model.add_cylinder("forged_steel_mat", (0.0, 0.486, 0.024), (0.0, 0.498, 0.024), 0.019, 0.0188, segments=18)
    model.add_sphere("rivet_steel_mat", (0.0, 0.462, 0.041), (0.0038, 0.0038, 0.0028), rings=6, segments=10)
    model.add_sphere("rivet_steel_mat", (0.0, 0.462, 0.007), (0.0038, 0.0038, 0.0028), rings=6, segments=10)

    # 4. Tramo de mango de madera barnizada color miel/ocre
    model.add_cylinder(
        "handle_wood_mat",
        (0.0, 0.490, 0.024),
        (0.0, 0.678, 0.024),
        0.0170,
        0.0168,
        segments=22,
        uv_repeat_u=1.0,
        uv_repeat_v=1.5,
    )

    # 5. Collar negro de la empuñadura D + remache brillante
    model.add_cylinder("forged_steel_mat", (0.0, 0.668, 0.024), (0.0, 0.724, 0.024), 0.0192, 0.022, segments=18)
    model.add_sphere("rivet_steel_mat", (0.0, 0.696, 0.044), (0.0042, 0.0042, 0.0030), rings=6, segments=10)
    model.add_sphere("rivet_steel_mat", (0.0, 0.696, 0.004), (0.0042, 0.0042, 0.0030), rings=6, segments=10)

    # 6. Brazos curvos de la empuñadura tipo "D" (plano XY, barra horizontal a lo largo de X)
    for side in (-1.0, 1.0):
        arm_pts = [
            (side * 0.010, 0.712, 0.024),
            (side * 0.028, 0.738, 0.024),
            (side * 0.048, 0.768, 0.024),
            (side * 0.056, 0.805, 0.024),
            (side * 0.055, 0.838, 0.024),
            (side * 0.048, 0.858, 0.024),
        ]
        arm_radii = [
            (0.013, 0.014),
            (0.0115, 0.013),
            (0.010, 0.0115),
            (0.0095, 0.011),
            (0.0095, 0.011),
            (0.011, 0.012),
        ]
        model.add_swept_tube("forged_steel_mat", arm_pts, arm_radii, segments=14)

    # Barra transversal cilíndrica ergonómica de la empuñadura D
    model.add_cylinder(
        "forged_steel_mat",
        (-0.054, 0.858, 0.024),
        (0.054, 0.858, 0.024),
        0.0138,
        0.0138,
        segments=18,
    )
    # Tapones laterales redondeados del agarre
    model.add_sphere("forged_steel_mat", (-0.054, 0.858, 0.024), (0.007, 0.0142, 0.0142), rings=8, segments=12)
    model.add_sphere("forged_steel_mat", (0.054, 0.858, 0.024), (0.007, 0.0142, 0.0142), rings=8, segments=12)

    return model
