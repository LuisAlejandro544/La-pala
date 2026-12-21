"""
Constructor modular 3D del setup gamer icónico de "El Golpe de la Pala":
- Banquito de plástico moldeado ("la verdadera silla gamer" del meme del
  setup humilde), con patas cónicas redondeadas, cuatro recortes inferiores
  en arco, travesaños perimetrales, superficie waffle antideslizante y
  orificio central de agarre.
- Gabinete/torre de PC panorámica tipo pecera (sin marcas ni logotipos), con
  base mallada perforada para la fuente de poder, 3 ventiladores RGB arcoíris
  frontales apilados, 1 ventilador trasero RGB de escape, rejilla posterior
  perforada, placa madre oscura, 2 módulos verticales de RAM RGB, bomba AIO
  circular iluminada con dos mangueras curvas hacia un radiador superior triple
  y tarjeta gráfica horizontal negra con disipador metálico.

Convención: Y arriba (+Y), caras exteriores en orden antihorario (CCW),
compatible con el pipeline opaco Vulkan 1.1 sin usar cristales alpha que
oculten los componentes internos.
"""

from __future__ import annotations

import math
from typing import Dict, List, Tuple

from mesh_lib import Material, SceneModel, Vec3, v_add, v_cross, v_dot, v_scale, v_sub


def register_setup_materials(model: SceneModel, tex: Dict[str, str]) -> None:
    """Registra los materiales PBR compartidos del banquito plástico y la torre PC."""
    mats = [
        # Banquito de plástico azul pizarra / gris verdoso moldeado
        Material(
            "stool_plastic_mat",
            base_color=(0.25, 0.37, 0.40, 1.0),
            metallic=0.04,
            roughness=0.40,
        ),
        Material(
            "stool_top_mat",
            texture_path=tex["stool_top"],
            metallic=0.04,
            roughness=0.44,
        ),
        Material(
            "stool_hole_mat",
            base_color=(0.07, 0.10, 0.11, 1.0),
            metallic=0.0,
            roughness=0.90,
        ),
        # Torre PC panorámica RGB (sin marcas comerciales)
        Material(
            "pc_frame_mat",
            base_color=(0.10, 0.11, 0.13, 1.0),
            metallic=0.70,
            roughness=0.38,
        ),
        Material(
            "pc_edge_trim_mat",
            base_color=(0.28, 0.30, 0.35, 1.0),
            metallic=0.82,
            roughness=0.22,
        ),
        Material(
            "pc_rubber_mat",
            base_color=(0.06, 0.06, 0.08, 1.0),
            metallic=0.0,
            roughness=0.92,
        ),
        Material(
            "pc_vent_mesh_mat",
            texture_path=tex["pc_vent_mesh"],
            metallic=0.55,
            roughness=0.48,
        ),
        Material(
            "pc_rear_vent_mat",
            texture_path=tex["pc_rear_vent"],
            metallic=0.60,
            roughness=0.44,
        ),
        Material(
            "pc_mobo_mat",
            texture_path=tex["pc_mobo"],
            metallic=0.35,
            roughness=0.52,
        ),
        Material(
            "pc_rgb_fan_mat",
            texture_path=tex["pc_rgb_fan"],
            roughness=0.22,
            emissive=(0.14, 0.12, 0.18),
        ),
        Material(
            "pc_aio_pump_mat",
            texture_path=tex["pc_aio_pump"],
            roughness=0.18,
            emissive=(0.12, 0.10, 0.16),
        ),
        Material(
            "pc_ram_rgb_mat",
            texture_path=tex["pc_ram_rgb"],
            roughness=0.18,
            emissive=(0.20, 0.22, 0.36),
        ),
        Material(
            "pc_rad_side_mat",
            texture_path=tex["pc_rad_side"],
            roughness=0.30,
            emissive=(0.06, 0.05, 0.08),
        ),
        Material(
            "pc_gpu_mat",
            base_color=(0.13, 0.14, 0.17, 1.0),
            metallic=0.64,
            roughness=0.32,
        ),
        Material(
            "pc_heatsink_mat",
            base_color=(0.74, 0.77, 0.82, 1.0),
            metallic=0.88,
            roughness=0.24,
        ),
        Material(
            "pc_hose_mat",
            base_color=(0.08, 0.09, 0.11, 1.0),
            metallic=0.10,
            roughness=0.60,
        ),
        # Monitor clásico de oficina 60 Hz ("el monitor de los verdaderos gamers", sin marca)
        Material(
            "mon_plastic_mat",
            base_color=(0.17, 0.18, 0.20, 1.0),
            metallic=0.06,
            roughness=0.56,
        ),
        Material(
            "mon_dark_mat",
            base_color=(0.08, 0.09, 0.10, 1.0),
            metallic=0.08,
            roughness=0.64,
        ),
        Material(
            "mon_led_mat",
            base_color=(0.24, 0.92, 0.42, 1.0),
            roughness=0.20,
            emissive=(0.16, 0.62, 0.26),
        ),
        Material(
            "mon_vga_blue_mat",
            base_color=(0.14, 0.34, 0.78, 1.0),
            metallic=0.10,
            roughness=0.52,
        ),
    ]
    for m in mats:
        model.ensure_material(m)


def _add_oriented_quad(
    model: SceneModel,
    mat_name: str,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    outward_hint: Vec3,
    uv0: Tuple[float, float] = (0.0, 0.0),
    uv1: Tuple[float, float] = (1.0, 0.0),
    uv2: Tuple[float, float] = (1.0, 1.0),
    uv3: Tuple[float, float] = (0.0, 1.0),
) -> None:
    """Agrega un quad asegurando orden antihorario (CCW) respecto al vector exterior."""
    sm = model.mesh(mat_name)
    n = v_cross(v_sub(p1, p0), v_sub(p2, p0))
    if v_dot(n, outward_hint) >= 0.0:
        sm.add_flat_quad(p0, p1, p2, p3, uv0, uv1, uv2, uv3)
    else:
        sm.add_flat_quad(p0, p3, p2, p1, uv0, uv3, uv2, uv1)


def _add_strut(
    model: SceneModel,
    mat_name: str,
    p0: Vec3,
    p1: Vec3,
    thick_a: float,
    thick_b: float,
) -> None:
    """
    Construye un prisma rectangular alineado entre dos puntos 3D (útil para
    travesaños inclinados, faldones del asiento y nervaduras moldeadas).
    """
    axis = v_sub(p1, p0)
    center = v_scale(v_add(p0, p1), 0.5)
    length = math.sqrt(axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2])
    if length < 1e-5:
        return
    dx, dy, dz = axis[0] / length, axis[1] / length, axis[2] / length
    # Base local donde el eje principal del prisma es X
    tx, ty, tz = dx, dy, dz
    if abs(ty) > 0.9:
        rx, ry, rz = 0.0, 0.0, 1.0
    else:
        rx, ry, rz = 0.0, 1.0, 0.0
    # normal = normalize(cross(t, ref))
    nx, ny, nz = (
        ty * rz - tz * ry,
        tz * rx - tx * rz,
        tx * ry - ty * rx,
    )
    nlen = math.sqrt(nx * nx + ny * ny + nz * nz)
    nx, ny, nz = nx / nlen, ny / nlen, nz / nlen
    # binormal = cross(n, t)
    bx, by, bz = (
        ny * tz - nz * ty,
        nz * tx - nx * tz,
        nx * ty - ny * tx,
    )

    hl = length * 0.5
    ha = thick_a * 0.5
    hb = thick_b * 0.5

    def corner(sx: float, sn: float, sb: float) -> Vec3:
        return (
            center[0] + sx * hl * tx + sn * ha * nx + sb * hb * bx,
            center[1] + sx * hl * ty + sn * ha * ny + sb * hb * by,
            center[2] + sx * hl * tz + sn * ha * nz + sb * hb * bz,
        )

    c000 = corner(-1, -1, -1)
    c100 = corner(1, -1, -1)
    c110 = corner(1, 1, -1)
    c010 = corner(-1, 1, -1)
    c001 = corner(-1, -1, 1)
    c101 = corner(1, -1, 1)
    c111 = corner(1, 1, 1)
    c011 = corner(-1, 1, 1)

    _add_oriented_quad(model, mat_name, c000, c100, c110, c010, (-bx, -by, -bz))
    _add_oriented_quad(model, mat_name, c001, c101, c111, c011, (bx, by, bz))
    _add_oriented_quad(model, mat_name, c010, c110, c111, c011, (nx, ny, nz))
    _add_oriented_quad(model, mat_name, c000, c100, c101, c001, (-nx, -ny, -nz))
    _add_oriented_quad(model, mat_name, c000, c010, c011, c001, (-tx, -ty, -tz))
    _add_oriented_quad(model, mat_name, c100, c110, c111, c101, (tx, ty, tz))


def _add_hex_prism(
    model: SceneModel,
    mat_name: str,
    b0: Vec3,
    b1: Vec3,
    b2: Vec3,
    b3: Vec3,
    t0: Vec3,
    t1: Vec3,
    t2: Vec3,
    t3: Vec3,
) -> None:
    """Agrega un prisma convexo de 8 vértices calculando su centro para orientar CCW."""
    pts = (b0, b1, b2, b3, t0, t1, t2, t3)
    cx = sum(p[0] for p in pts) / 8.0
    cy = sum(p[1] for p in pts) / 8.0
    cz = sum(p[2] for p in pts) / 8.0

    def face(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> None:
        fc = (
            (a[0] + b[0] + c[0] + d[0]) * 0.25 - cx,
            (a[1] + b[1] + c[1] + d[1]) * 0.25 - cy,
            (a[2] + b[2] + c[2] + d[2]) * 0.25 - cz,
        )
        _add_oriented_quad(model, mat_name, a, b, c, d, fc)

    face(b0, b1, b2, b3)
    face(t0, t1, t2, t3)
    face(b0, b1, t1, t0)
    face(b1, b2, t2, t1)
    face(b2, b3, t3, t2)
    face(b3, b0, t0, t3)


def add_plastic_stool(
    model: SceneModel,
    center_xz: Tuple[float, float],
    floor_y: float = 0.0,
) -> None:
    """
    Construye el banquito de plástico moldeado ("la verdadera silla gamer").
    Altura total ~0.46 m, huella superior ~0.31 m x 0.31 m y base abierta ~0.38 m x 0.38 m.
    """
    cx, cz = center_xz
    h = 0.458
    top_r = 0.132     # centro de las patas en la parte superior
    bot_r = 0.172     # centro de las patas al llegar al suelo (abertura cónica)
    leg_r_top = 0.029
    leg_r_bot = 0.024

    def p(lx: float, ly: float, lz: float) -> Vec3:
        return (cx + lx, floor_y + ly, cz + lz)

    def lerp_r(y: float) -> float:
        t = max(0.0, min(1.0, y / (h - 0.028)))
        return bot_r + (top_r - bot_r) * t

    # 1. Asiento moldeado superior con bordes redondeados y cara superior waffle
    seat_half = top_r + 0.022  # ~0.154 m (0.308 m de ancho)
    # Bloque central del asiento (deja hueco arriba para el panel texturizado)
    model.add_box("stool_plastic_mat", p(0.0, h - 0.020, 0.0), (seat_half * 1.98, 0.036, seat_half * 1.98))
    # Bordes redondeados perimetrales (cilindros horizontales en los 4 cantos del asiento)
    rim_r = 0.016
    rim_y = h - 0.015
    for s in (-1.0, 1.0):
        model.add_cylinder(
            "stool_plastic_mat",
            p(-seat_half + 0.008, rim_y, s * seat_half),
            p(seat_half - 0.008, rim_y, s * seat_half),
            rim_r, rim_r, segments=10,
        )
        model.add_cylinder(
            "stool_plastic_mat",
            p(s * seat_half, rim_y, -seat_half + 0.008),
            p(s * seat_half, rim_y, seat_half - 0.008),
            rim_r, rim_r, segments=10,
        )
    # Esquinas redondeadas esféricas del borde del asiento
    for sx in (-1.0, 1.0):
        for sz in (-1.0, 1.0):
            model.add_sphere(
                "stool_plastic_mat",
                p(sx * seat_half, rim_y, sz * seat_half),
                (rim_r, rim_r, rim_r),
                rings=6, segments=10,
            )

    # Tapa waffle antideslizante ligeramente hundida en el centro + orificio circular
    model.add_box(
        "stool_top_mat",
        p(0.0, h + 0.001, 0.0),
        (seat_half * 1.92, 0.004, seat_half * 1.92),
        uv_per_face=True,
        skip_faces={"bottom", "front", "back", "left", "right"},
    )
    # Anillo oscuro del orificio de agarre (visible desde arriba y ligeramente desde abajo)
    model.add_cylinder(
        "stool_hole_mat",
        p(0.0, h - 0.039, 0.0),
        p(0.0, h + 0.0036, 0.0),
        0.0165, 0.0165, segments=14,
    )

    # 2. Cuatro patas cónicas redondeadas abiertas hacia afuera + pestañas moldeadas
    y_leg_top = h - 0.024
    for sx in (-1.0, 1.0):
        for sz in (-1.0, 1.0):
            p_bot = p(sx * bot_r, 0.0, sz * bot_r)
            p_top = p(sx * top_r, y_leg_top, sz * top_r)
            # Costilla cilíndrica exterior gruesa característica del banco plástico
            model.add_cylinder(
                "stool_plastic_mat",
                p_bot, p_top, leg_r_bot, leg_r_top, segments=12,
            )
            # Pequeño zapato/borde de apoyo plano en el suelo
            model.add_cylinder(
                "stool_plastic_mat",
                p(sx * bot_r, 0.0, sz * bot_r),
                p(sx * bot_r, 0.016, sz * bot_r),
                leg_r_bot + 0.003, leg_r_bot + 0.001, segments=12,
            )
            # Aletas estructurales internas de cada pata (dan el perfil angular de inyección)
            flange_t = 0.018
            _add_strut(
                model, "stool_plastic_mat",
                p(sx * (bot_r - 0.018), 0.010, sz * (bot_r - 0.004)),
                p(sx * (top_r - 0.018), y_leg_top, sz * (top_r - 0.004)),
                0.026, flange_t,
            )
            _add_strut(
                model, "stool_plastic_mat",
                p(sx * (bot_r - 0.004), 0.010, sz * (bot_r - 0.018)),
                p(sx * (top_r - 0.004), y_leg_top, sz * (top_r - 0.018)),
                flange_t, 0.026,
            )

    # 3. Cuatro faldones superiores (con ligera curva en arco hacia las esquinas)
    #    y cuatro travesaños inferiores que dejan pasar la luz por los 4 lados
    y_apron_hi = h - 0.024
    y_apron_lo_mid = h - 0.072
    y_apron_lo_end = h - 0.094
    y_bar_lo = 0.112
    y_bar_hi = 0.156
    wall_t = 0.017

    # Lados paralelos a X (z = ±r) y paralelos a Z (x = ±r)
    for axis in ("x", "z"):
        for sign in (-1.0, 1.0):
            # Travesaño inferior continuo ligeramente inclinado según la conicidad
            r_bl = lerp_r(y_bar_lo)
            r_bh = lerp_r(y_bar_hi)
            x0l, x1l = -r_bl, r_bl
            x0h, x1h = -r_bh, r_bh
            if axis == "x":
                _add_hex_prism(
                    model, "stool_plastic_mat",
                    p(x0l, y_bar_lo, sign * (r_bl - wall_t)),
                    p(x1l, y_bar_lo, sign * (r_bl - wall_t)),
                    p(x1l, y_bar_lo, sign * r_bl),
                    p(x0l, y_bar_lo, sign * r_bl),
                    p(x0h, y_bar_hi, sign * (r_bh - wall_t)),
                    p(x1h, y_bar_hi, sign * (r_bh - wall_t)),
                    p(x1h, y_bar_hi, sign * r_bh),
                    p(x0h, y_bar_hi, sign * r_bh),
                )
            else:
                _add_hex_prism(
                    model, "stool_plastic_mat",
                    p(sign * (r_bl - wall_t), y_bar_lo, x0l),
                    p(sign * (r_bl - wall_t), y_bar_lo, x1l),
                    p(sign * r_bl, y_bar_lo, x1l),
                    p(sign * r_bl, y_bar_lo, x0l),
                    p(sign * (r_bh - wall_t), y_bar_hi, x0h),
                    p(sign * (r_bh - wall_t), y_bar_hi, x1h),
                    p(sign * r_bh, y_bar_hi, x1h),
                    p(sign * r_bh, y_bar_hi, x0h),
                )

            # Faldón superior dividido en 3 segmentos para formar un arco limpio
            segs = 3
            for i in range(segs):
                u0 = -1.0 + 2.0 * (i / segs)
                u1 = -1.0 + 2.0 * ((i + 1) / segs)
                # Curva parabólica suave: más baja en los extremos, más alta en el centro
                lo0 = y_apron_lo_mid - (y_apron_lo_mid - y_apron_lo_end) * (u0 * u0)
                lo1 = y_apron_lo_mid - (y_apron_lo_mid - y_apron_lo_end) * (u1 * u1)
                r_hi = lerp_r(y_apron_hi) + 0.008
                r_l0 = lerp_r(lo0) + 0.008
                r_l1 = lerp_r(lo1) + 0.008
                a0_hi, a1_hi = u0 * r_hi, u1 * r_hi
                a0_lo, a1_lo = u0 * r_l0, u1 * r_l1
                if axis == "x":
                    _add_hex_prism(
                        model, "stool_plastic_mat",
                        p(a0_lo, lo0, sign * (r_l0 - wall_t)),
                        p(a1_lo, lo1, sign * (r_l1 - wall_t)),
                        p(a1_lo, lo1, sign * r_l1),
                        p(a0_lo, lo0, sign * r_l0),
                        p(a0_hi, y_apron_hi, sign * (r_hi - wall_t)),
                        p(a1_hi, y_apron_hi, sign * (r_hi - wall_t)),
                        p(a1_hi, y_apron_hi, sign * r_hi),
                        p(a0_hi, y_apron_hi, sign * r_hi),
                    )
                else:
                    _add_hex_prism(
                        model, "stool_plastic_mat",
                        p(sign * (r_l0 - wall_t), lo0, a0_lo),
                        p(sign * (r_l1 - wall_t), lo1, a1_lo),
                        p(sign * r_l1, lo1, a1_lo),
                        p(sign * r_l0, lo0, a0_lo),
                        p(sign * (r_hi - wall_t), y_apron_hi, a0_hi),
                        p(sign * (r_hi - wall_t), y_apron_hi, a1_hi),
                        p(sign * r_hi, y_apron_hi, a1_hi),
                        p(sign * r_hi, y_apron_hi, a0_hi),
                    )


def _add_curved_hose(
    model: SceneModel,
    mat_name: str,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    radius: float = 0.0085,
    steps: int = 12,
) -> None:
    """Genera una manguera suave de refrigeración líquida AIO usando una curva Bézier cúbica."""
    pts: List[Vec3] = []
    for i in range(steps + 1):
        t = i / steps
        mt = 1.0 - t
        b0 = mt * mt * mt
        b1 = 3.0 * mt * mt * t
        b2 = 3.0 * mt * t * t
        b3 = t * t * t
        pts.append((
            b0 * p0[0] + b1 * p1[0] + b2 * p2[0] + b3 * p3[0],
            b0 * p0[1] + b1 * p1[1] + b2 * p2[1] + b3 * p3[1],
            b0 * p0[2] + b1 * p1[2] + b2 * p2[2] + b3 * p3[2],
        ))
    radii = [(radius, radius)] * len(pts)
    model.add_swept_tube(mat_name, pts, radii, segments=8, closed=False, cap_ends=True)


def add_pc_tower(
    model: SceneModel,
    center_xz: Tuple[float, float],
    desk_top_y: float,
    scale: float = 1.0,
) -> None:
    """
    Construye la torre/gabinete PC gamer panorámica tipo pecera (sin logos ni marcas),
    con vista abierta en el lateral izquierdo (-X) y frontal (+Z) para mostrar los
    ventiladores RGB arcoíris, GPU, RAM RGB, placa madre y mangueras AIO en Vulkan 1.1.
    """
    cx, cz = center_xz
    hw = 0.135 * scale  # ancho total 0.27 m
    hd = 0.245 * scale  # profundidad total 0.49 m
    h = 0.515 * scale   # alto total ~0.515 m

    def p(lx: float, ly: float, lz: float) -> Vec3:
        return (cx + lx * scale, desk_top_y + ly * scale, cz + lz * scale)

    def sz(sx: float, sy: float, sz_: float) -> Vec3:
        return (sx * scale, sy * scale, sz_ * scale)

    # 1. Cuatro patas de goma biseladas apoyadas en el escritorio
    for sx in (-1.0, 1.0):
        for s_z in (-1.0, 1.0):
            model.add_cylinder(
                "pc_rubber_mat",
                p(sx * 0.102, 0.0, s_z * 0.195),
                p(sx * 0.102, 0.022, s_z * 0.195),
                0.024 * scale, 0.021 * scale, segments=10,
            )

    # 2. Base/túnel inferior de la fuente de poder (PSU shroud) con malla perforada SIN logos
    shroud_y0 = 0.022
    shroud_h = 0.106
    shroud_yc = shroud_y0 + shroud_h * 0.5
    shroud_top = shroud_y0 + shroud_h  # 0.128 m
    model.add_box("pc_frame_mat", p(0.0, shroud_yc, 0.0), sz(0.270, shroud_h, 0.490))
    # Panel perforado lateral izquierdo (-X)
    model.add_box(
        "pc_vent_mesh_mat",
        p(-0.136, shroud_yc + 0.002, 0.0),
        sz(0.005, 0.088, 0.462),
        uv_per_face=True,
        skip_faces={"top", "bottom", "front", "back", "right"},
    )
    # Panel perforado frontal (+Z) sin marcas
    model.add_box(
        "pc_vent_mesh_mat",
        p(0.0, shroud_yc + 0.002, 0.246),
        sz(0.244, 0.088, 0.005),
        uv_per_face=True,
        skip_faces={"top", "bottom", "left", "right", "back"},
    )
    # Línea sutil de separación metálica en la parte alta del PSU shroud
    model.add_box("pc_edge_trim_mat", p(-0.134, shroud_top + 0.002, 0.0), sz(0.006, 0.005, 0.490))
    model.add_box("pc_edge_trim_mat", p(0.0, shroud_top + 0.002, 0.244), sz(0.270, 0.005, 0.006))

    # 3. Chasis superior (pared derecha +X para placa madre, techo y marcos delgados)
    cham_y0 = shroud_top
    cham_y1 = 0.492
    cham_h = cham_y1 - cham_y0  # 0.364 m
    cham_yc = (cham_y0 + cham_y1) * 0.5

    # Pared derecha opaca (+X) donde monta la bandeja de la motherboard
    model.add_box("pc_frame_mat", p(0.125, cham_yc, 0.0), sz(0.020, cham_h, 0.490))
    # Techo sólido con bisel metálico y ventilación superior
    model.add_box("pc_frame_mat", p(0.0, 0.503, 0.0), sz(0.270, 0.024, 0.490))
    model.add_box("pc_edge_trim_mat", p(-0.133, 0.494, 0.0), sz(0.008, 0.008, 0.490))
    model.add_box("pc_edge_trim_mat", p(0.0, 0.494, 0.243), sz(0.270, 0.008, 0.008))
    # Filtro superior sutil
    model.add_box("pc_rubber_mat", p(-0.012, 0.516, -0.020), sz(0.145, 0.004, 0.360))

    # Columnas verticales finas en la pared trasera (-Z) y borde metálico de unión
    # en la esquina panorámica (-X, +Z) imitando el encuentro de los dos cristales
    model.add_box("pc_frame_mat", p(-0.126, cham_yc, -0.236), sz(0.018, cham_h, 0.018))
    model.add_box("pc_frame_mat", p(0.124, cham_yc, 0.236), sz(0.022, cham_h, 0.018))
    model.add_box("pc_edge_trim_mat", p(-0.133, cham_yc, 0.243), sz(0.006, cham_h, 0.006))

    # Panel trasero (-Z): parte baja con rejilla perforada clara y parte alta para fan
    model.add_box("pc_frame_mat", p(0.0, cham_yc, -0.240), sz(0.264, cham_h, 0.012))
    # Rejilla metálica trasera inferior (visible desde atrás y a través del vidrio lateral -X)
    model.add_box(
        "pc_rear_vent_mat",
        p(-0.015, 0.232, -0.228),
        sz(0.148, 0.192, 0.008),
        uv_per_face=True,
        skip_faces={"top", "bottom", "left", "right"},
    )
    # Ranuras PCIe metálicas brillantes junto al borde trasero bajo la GPU
    for i in range(6):
        sy_pos = 0.146 + i * 0.014
        model.add_box("pc_heatsink_mat", p(-0.010, sy_pos, -0.214), sz(0.110, 0.004, 0.016))

    # 4. Ventilador trasero RGB arcoíris de escape (arriba en la pared -Z)
    rear_fan_y = 0.408
    model.add_box("pc_frame_mat", p(-0.012, rear_fan_y, -0.221), sz(0.122, 0.122, 0.024))
    model.add_box(
        "pc_rgb_fan_mat",
        p(-0.012, rear_fan_y, -0.207),
        sz(0.116, 0.116, 0.005),
        uv_per_face=True,
        skip_faces={"top", "bottom", "left", "right", "back"},
    )
    # También visible por detrás (-Z)
    model.add_box(
        "pc_rgb_fan_mat",
        p(-0.012, rear_fan_y, -0.247),
        sz(0.116, 0.116, 0.005),
        uv_per_face=True,
        skip_faces={"top", "bottom", "left", "right", "front"},
    )

    # 5. Tres ventiladores RGB arcoíris frontales apilados verticalmente (mirando a +Z)
    #    con marco metálico oscuro y aros visibles desde la vista 3/4 de referencia
    fan_x = 0.032
    fan_z = 0.216
    fan_size = 0.110
    fan_ys = (0.194, 0.312, 0.430)
    # Columna/marco que sostiene los 3 ventiladores frontales
    model.add_box("pc_frame_mat", p(0.098, cham_yc, 0.214), sz(0.032, cham_h, 0.036))
    for fy in fan_ys:
        # Carcasa de ventilador de 24 mm de espesor
        model.add_box("pc_frame_mat", p(fan_x, fy, fan_z - 0.012), sz(fan_size + 0.008, fan_size + 0.008, 0.024))
        # Cara frontal (+Z) brillante RGB arcoíris
        model.add_box(
            "pc_rgb_fan_mat",
            p(fan_x, fy, fan_z + 0.002),
            sz(fan_size, fan_size, 0.005),
            uv_per_face=True,
            skip_faces={"top", "bottom", "left", "right", "back"},
        )
        # Cara interior (-Z) también iluminada para dar volumen desde la ventana -X
        model.add_box(
            "pc_rgb_fan_mat",
            p(fan_x, fy, fan_z - 0.026),
            sz(fan_size, fan_size, 0.005),
            uv_per_face=True,
            skip_faces={"top", "bottom", "left", "right", "front"},
        )
        # Pequeña franja RGB en el canto izquierdo (-X) del marco para reflejar la luz lateral
        model.add_box(
            "pc_rad_side_mat",
            p(fan_x - fan_size * 0.505, fy, fan_z - 0.012),
            sz(0.004, fan_size * 0.72, 0.012),
            uv_per_face=True,
            skip_faces={"top", "bottom", "front", "back", "right"},
        )

    # 6. Placa madre (Motherboard) montada sobre la pared derecha (+X) mirando a -X
    model.add_box("pc_frame_mat", p(0.111, 0.312, -0.048), sz(0.012, 0.316, 0.285))
    model.add_box(
        "pc_mobo_mat",
        p(0.103, 0.312, -0.048),
        sz(0.005, 0.308, 0.278),
        uv_per_face=True,
        skip_faces={"top", "bottom", "front", "back", "right"},
    )
    # Disipador VRM trasero metálico elevado cerca del panel -Z
    model.add_box("pc_gpu_mat", p(0.088, 0.376, -0.156), sz(0.026, 0.095, 0.048))

    # 7. Dos módulos verticales de memoria RAM RGB brillantes (junto a la bomba AIO)
    for rz in (-0.018, 0.004):
        model.add_box("pc_frame_mat", p(0.089, 0.348, rz), sz(0.022, 0.132, 0.009))
        model.add_box(
            "pc_ram_rgb_mat",
            p(0.076, 0.348, rz),
            sz(0.006, 0.128, 0.008),
            uv_per_face=True,
            skip_faces={"top", "bottom", "right"},
        )

    # 8. Radiador superior triple AIO con brillo RGB sutil hacia el interior
    model.add_box("pc_frame_mat", p(0.008, 0.474, -0.012), sz(0.132, 0.032, 0.352))
    model.add_box(
        "pc_rad_side_mat",
        p(-0.059, 0.468, -0.012),
        sz(0.004, 0.028, 0.348),
        uv_per_face=True,
        skip_faces={"top", "bottom", "front", "back", "right"},
    )
    model.add_box(
        "pc_rad_side_mat",
        p(0.008, 0.456, -0.012),
        sz(0.126, 0.004, 0.344),
        uv_per_face=True,
        skip_faces={"top", "front", "back", "left", "right"},
    )

    # 9. Bomba circular AIO del CPU iluminada + 2 mangueras curvas hacia el radiador
    pump_y = 0.338
    pump_z = -0.095
    model.add_cylinder(
        "pc_frame_mat",
        p(0.100, pump_y, pump_z),
        p(0.068, pump_y, pump_z),
        0.035 * scale, 0.034 * scale, segments=16,
    )
    model.add_box(
        "pc_aio_pump_mat",
        p(0.066, pump_y, pump_z),
        sz(0.004, 0.062, 0.062),
        uv_per_face=True,
        skip_faces={"top", "bottom", "front", "back", "right"},
    )

    # Manguera superior: sale del lado derecho/arriba de la bomba y arquea hacia el frente del radiador
    _add_curved_hose(
        model, "pc_hose_mat",
        p(0.072, pump_y + 0.022, pump_z + 0.018),
        p(0.018, pump_y + 0.088, pump_z + 0.072),
        p(0.006, 0.430, 0.095),
        p(0.018, 0.464, 0.142),
        radius=0.0075 * scale,
    )
    # Manguera inferior: sale un poco más abajo de la bomba formando un arco elegante como en ref 2
    _add_curved_hose(
        model, "pc_hose_mat",
        p(0.072, pump_y + 0.006, pump_z + 0.026),
        p(0.004, pump_y + 0.068, pump_z + 0.098),
        p(-0.008, 0.415, 0.122),
        p(-0.004, 0.464, 0.156),
        radius=0.0075 * scale,
    )

    # 10. Tarjeta gráfica (GPU) horizontal negra con aletas de disipador metálicas finas
    gpu_y = 0.242
    model.add_box("pc_gpu_mat", p(0.022, gpu_y, -0.068), sz(0.160, 0.050, 0.275))
    # Backplate superior sutil
    model.add_box("pc_edge_trim_mat", p(0.022, gpu_y + 0.026, -0.068), sz(0.158, 0.004, 0.273))
    # Aletas de aluminio delgadas en el flanco visible (-X) para realismo de disipador
    for fy_off in (-0.012, -0.004, 0.004, 0.012):
        model.add_box("pc_heatsink_mat", p(-0.059, gpu_y + fy_off, -0.045), sz(0.004, 0.003, 0.128))
    # Acabado biselado oscuro del frente de la GPU
    model.add_box("pc_frame_mat", p(-0.059, gpu_y, -0.148), sz(0.004, 0.038, 0.072))
    model.add_box("pc_frame_mat", p(-0.059, gpu_y, 0.046), sz(0.004, 0.038, 0.046))
    # Cable trenzado negro de alimentación PCIe saliendo hacia abajo al shroud
    _add_curved_hose(
        model, "pc_hose_mat",
        p(-0.022, gpu_y - 0.010, -0.025),
        p(-0.038, gpu_y - 0.055, -0.020),
        p(0.028, 0.155, -0.018),
        p(0.055, shroud_top + 0.004, -0.018),
        radius=0.0065 * scale,
        steps=8,
    )


def add_office_monitor(
    model: SceneModel,
    center_xz: Tuple[float, float],
    desk_top_y: float,
    scale: float = 1.0,
) -> None:
    """
    Construye el clásico monitor de oficina de 60 Hz (sin marcas ni logotipos)
    del meme del "setup humilde": biseles gruesos redondeados, 4 botones físicos
    verticales en la esquina inferior derecha, LED diminuto de encendido, peana
    plana rectangular ancha, cuello rígido y joroba trasera con conector VGA azul.
    Utiliza el material existente `pc_monitor_mat` para conservar la pantalla del directo.
    """
    cx, cz = center_xz

    def p(lx: float, ly: float, lz: float) -> Vec3:
        return (cx + lx * scale, desk_top_y + ly * scale, cz + lz * scale)

    def sz(sx: float, sy: float, sz_: float) -> Vec3:
        return (sx * scale, sy * scale, sz_ * scale)

    # 1. Base rectangular plana ancha con borde inferior escalonado y cantos redondeados
    base_w = 0.370
    base_d = 0.210
    model.add_box("mon_dark_mat", p(0.0, 0.005, -0.012), sz(base_w - 0.018, 0.010, base_d - 0.018))
    model.add_box("mon_plastic_mat", p(0.0, 0.016, -0.012), sz(base_w, 0.014, base_d))
    # Pequeños chaflanes laterales redondeados de la base (referencia)
    for sx in (-1.0, 1.0):
        model.add_cylinder(
            "mon_plastic_mat",
            p(sx * (base_w * 0.5), 0.016, -0.012 - base_d * 0.45),
            p(sx * (base_w * 0.5), 0.016, -0.012 + base_d * 0.45),
            0.008 * scale, 0.008 * scale, segments=8,
        )
    # Plataforma central elevada donde ancla el cuello vertical
    model.add_box("mon_dark_mat", p(0.0, 0.024, -0.048), sz(0.132, 0.006, 0.082))

    # 2. Cuello rígido corporativo ancho (sin articulación gamer)
    model.add_box("mon_plastic_mat", p(0.0, 0.105, -0.056), sz(0.112, 0.168, 0.032), rx=-0.06)
    model.add_box("mon_dark_mat", p(0.0, 0.175, -0.048), sz(0.140, 0.062, 0.024))

    # 3. Carcasa gruesa del panel LCD (mirando hacia +Z)
    pan_w = 0.680
    pan_h = 0.405
    pan_y = 0.305
    pan_z = -0.006
    pan_d = 0.030

    # Cuerpo principal detrás del bisel
    model.add_box("mon_plastic_mat", p(0.0, pan_y, pan_z), sz(pan_w, pan_h, pan_d))

    # Joroba trasera clásica de la electrónica + ranuras de ventilación
    model.add_box("mon_plastic_mat", p(0.0, pan_y - 0.010, pan_z - 0.028), sz(0.420, 0.258, 0.032))
    model.add_box("mon_dark_mat", p(0.0, pan_y + 0.098, pan_z - 0.026), sz(0.320, 0.010, 0.020))
    for i in range(4):
        vy = pan_y + 0.072 - i * 0.014
        model.add_box("mon_dark_mat", p(0.0, vy, pan_z - 0.044), sz(0.280, 0.005, 0.005))

    # Conector VGA azul clásico discreto en la parte inferior trasera (guiño al meme)
    model.add_box("mon_vga_blue_mat", p(0.036, pan_y - 0.118, pan_z - 0.046), sz(0.034, 0.018, 0.018))
    model.add_cylinder(
        "mon_dark_mat",
        p(0.036, pan_y - 0.126, pan_z - 0.050),
        p(0.036, 0.024, pan_z - 0.088),
        0.0055 * scale, 0.0055 * scale, segments=8,
    )

    # 4. Biseles frontales gruesos que hunden ligeramente la pantalla LCD
    bez_top = 0.028
    bez_bot = 0.042
    bez_left = 0.028
    bez_right = 0.036  # más ancho para los 4 botones verticales
    bez_z = pan_z + pan_d * 0.5 + 0.007  # sobresale 14 mm frente al panel trasero
    bez_d = 0.014

    y_top = pan_y + pan_h * 0.5
    y_bot = pan_y - pan_h * 0.5
    x_left = -pan_w * 0.5
    x_right = pan_w * 0.5

    # Tiras del bisel exterior mate (sin ningún logo en el bisel inferior)
    model.add_box("mon_plastic_mat", p(0.0, y_top - bez_top * 0.5, bez_z), sz(pan_w - 0.018, bez_top, bez_d))
    model.add_box("mon_plastic_mat", p(0.0, y_bot + bez_bot * 0.5, bez_z), sz(pan_w - 0.018, bez_bot, bez_d))
    model.add_box("mon_plastic_mat", p(x_left + bez_left * 0.5, pan_y, bez_z), sz(bez_left, pan_h - 0.018, bez_d))
    model.add_box("mon_plastic_mat", p(x_right - bez_right * 0.5, pan_y, bez_z), sz(bez_right, pan_h - 0.018, bez_d))

    # Esquinas suavemente redondeadas del marco exterior
    cr = 0.013
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            model.add_cylinder(
                "mon_plastic_mat",
                p(sx * (pan_w * 0.5 - cr), pan_y + sy * (pan_h * 0.5 - cr), pan_z - pan_d * 0.5),
                p(sx * (pan_w * 0.5 - cr), pan_y + sy * (pan_h * 0.5 - cr), bez_z + bez_d * 0.5),
                cr * scale, cr * scale, segments=10,
            )

    # Marco interior oscuro muy fino alrededor del LCD
    scr_w = pan_w - bez_left - bez_right  # 0.616 m
    scr_h = pan_h - bez_top - bez_bot     # 0.335 m
    scr_x = (bez_left - bez_right) * 0.5  # -0.004 m
    scr_y = pan_y + (bez_bot - bez_top) * 0.5  # +0.007 m arriba del centro geométrico
    scr_z = pan_z + pan_d * 0.5 + 0.004
    model.add_box("mon_dark_mat", p(scr_x, scr_y, scr_z - 0.002), sz(scr_w + 0.008, scr_h + 0.008, 0.004))

    # Pantalla LCD activa (conserva la textura actual del directo 3:33 AM con el chat meme)
    model.add_box(
        "pc_monitor_mat",
        p(scr_x, scr_y, scr_z + 0.001),
        sz(scr_w, scr_h, 0.004),
        uv_per_face=True,
        skip_faces={"top", "bottom", "left", "right", "back"},
    )

    # 5. Cuatro botones físicos verticales en el bisel derecho inferior + LED verde diminuto
    btn_x = x_right - bez_right * 0.48
    btn_z = bez_z + bez_d * 0.5 + 0.002
    for i in range(4):
        by = y_bot + bez_bot + 0.018 + i * 0.022
        model.add_box("mon_dark_mat", p(btn_x, by, btn_z), sz(0.011, 0.012, 0.004))
    # Diminuto LED verde de encendido en la esquina inferior derecha
    model.add_box("mon_led_mat", p(btn_x, y_bot + bez_bot * 0.52, btn_z), sz(0.010, 0.006, 0.003))
