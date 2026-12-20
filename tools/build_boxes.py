"""
Generador 3D procedural de la caja de cartón corrugado en dos estados:
1. box_closed: Caja sellada con solapas superiores cerradas, costura central y cinta ámbar.
2. box_open: Caja abierta basada en la referencia visual (4 solapas gruesas abiertas
   hacia afuera con ángulos naturales, interior sombreado y folleto genérico rojo/crema
   en el fondo — sin ninguna marca registrada ni logotipo protegido).

Origen local: centro de la base en (0, 0, 0), caja apoyada sobre el plano Y=0.
"""

from __future__ import annotations

import math
from typing import Dict

from mesh_lib import Material, SceneModel, xform_point


def _register_box_materials(model: SceneModel, tex: Dict[str, str]) -> None:
    model.ensure_material(Material(
        name="cardboard_outer_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.0,
        roughness=0.88,
        texture_path=tex["cardboard_outer"],
    ))
    model.ensure_material(Material(
        name="cardboard_taped_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.02,
        roughness=0.72,
        texture_path=tex["cardboard_taped"],
    ))
    model.ensure_material(Material(
        name="cardboard_inner_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.0,
        roughness=0.92,
        texture_path=tex["cardboard_inner"],
    ))
    model.ensure_material(Material(
        name="cardboard_edge_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.0,
        roughness=0.94,
        texture_path=tex["cardboard_edge"],
    ))
    model.ensure_material(Material(
        name="box_flyer_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.02,
        roughness=0.58,
        texture_path=tex["box_flyer"],
        double_sided=True,
    ))
    model.ensure_material(Material(
        name="shipping_label_mat",
        base_color=(1.0, 1.0, 1.0, 1.0),
        metallic=0.0,
        roughness=0.78,
        texture_path=tex["shipping_label"],
    ))


def _add_flap(
    model: SceneModel,
    hinge_pos,
    hinge_axis: str,
    width: float,
    length: float,
    thickness: float,
    angle: float,
) -> None:
    """
    Construye una solapa con grosor corrugado real pivotando desde su bisagra.
    hinge_axis: 'front' (+Z), 'back' (-Z), 'left' (-X), 'right' (+X).
    angle > 0 abre hacia afuera/arriba (0 = vertical hacia arriba, pi/2 = horizontal afuera).
    """
    ht = thickness * 0.5
    if hinge_axis == "front":
        local_center = (0.0, length * 0.5, 0.0)
        size = (width, length, thickness)
        rx, rz = angle, 0.0
        fmap = {
            "front": "cardboard_outer_mat",
            "back": "cardboard_inner_mat",
            "top": "cardboard_edge_mat",
            "bottom": "cardboard_edge_mat",
            "left": "cardboard_edge_mat",
            "right": "cardboard_edge_mat",
        }
        offset = xform_point(local_center, rx=rx, rz=rz)
        model.add_box("cardboard_outer_mat", (hinge_pos[0] + offset[0], hinge_pos[1] + offset[1], hinge_pos[2] + offset[2]), size, uv_per_face=True, rx=rx, rz=rz, face_materials=fmap)
    elif hinge_axis == "back":
        local_center = (0.0, length * 0.5, 0.0)
        size = (width, length, thickness)
        rx, rz = -angle, 0.0
        fmap = {
            "back": "cardboard_outer_mat",
            "front": "cardboard_inner_mat",
            "top": "cardboard_edge_mat",
            "bottom": "cardboard_edge_mat",
            "left": "cardboard_edge_mat",
            "right": "cardboard_edge_mat",
        }
        offset = xform_point(local_center, rx=rx, rz=rz)
        model.add_box("cardboard_outer_mat", (hinge_pos[0] + offset[0], hinge_pos[1] + offset[1], hinge_pos[2] + offset[2]), size, uv_per_face=True, rx=rx, rz=rz, face_materials=fmap)
    elif hinge_axis == "right":
        local_center = (0.0, length * 0.5, 0.0)
        size = (thickness, length, width)
        rx, rz = 0.0, -angle
        fmap = {
            "right": "cardboard_outer_mat",
            "left": "cardboard_inner_mat",
            "top": "cardboard_edge_mat",
            "bottom": "cardboard_edge_mat",
            "front": "cardboard_edge_mat",
            "back": "cardboard_edge_mat",
        }
        offset = xform_point(local_center, rx=rx, rz=rz)
        model.add_box("cardboard_outer_mat", (hinge_pos[0] + offset[0], hinge_pos[1] + offset[1], hinge_pos[2] + offset[2]), size, uv_per_face=True, rx=rx, rz=rz, face_materials=fmap)
    elif hinge_axis == "left":
        local_center = (0.0, length * 0.5, 0.0)
        size = (thickness, length, width)
        rx, rz = 0.0, angle
        fmap = {
            "left": "cardboard_outer_mat",
            "right": "cardboard_inner_mat",
            "top": "cardboard_edge_mat",
            "bottom": "cardboard_edge_mat",
            "front": "cardboard_edge_mat",
            "back": "cardboard_edge_mat",
        }
        offset = xform_point(local_center, rx=rx, rz=rz)
        model.add_box("cardboard_outer_mat", (hinge_pos[0] + offset[0], hinge_pos[1] + offset[1], hinge_pos[2] + offset[2]), size, uv_per_face=True, rx=rx, rz=rz, face_materials=fmap)


def build_box_closed(tex: Dict[str, str], w: float = 0.44, d: float = 0.40, h: float = 0.42) -> SceneModel:
    """Caja sellada sobre el felpudo o la mesada de la cocina."""
    model = SceneModel("caja_cerrada")
    _register_box_materials(model, tex)

    model.add_box(
        "cardboard_outer_mat",
        center=(0.0, h * 0.5, 0.0),
        size=(w, h, d),
        uv_per_face=True,
        face_materials={
            "top": "cardboard_taped_mat",
            "front": "cardboard_taped_mat",
            "back": "cardboard_taped_mat",
            "left": "cardboard_outer_mat",
            "right": "cardboard_outer_mat",
            "bottom": "cardboard_inner_mat",
        },
    )
    # Tira de cinta sutilmente elevada sobre la tapa para dar relieve real
    model.add_box(
        "cardboard_taped_mat",
        center=(0.0, h + 0.0018, 0.0),
        size=(0.068, 0.0036, d + 0.004),
        uv_per_face=True,
    )
    # Etiqueta genérica blanca de envío con código de barras (sin datos reales ni marcas)
    model.add_box(
        "shipping_label_mat",
        center=(w * 0.24, h + 0.0024, d * 0.14),
        size=(0.115, 0.002, 0.088),
        uv_per_face=True,
    )
    return model


def build_box_open(tex: Dict[str, str], w: float = 0.44, d: float = 0.40, h: float = 0.42) -> SceneModel:
    """
    Caja de cartón corrugado abierta basada en la referencia visual:
    - 4 paredes con espesor real (interior más oscuro y borde corrugado visible).
    - 4 solapas abiertas hacia afuera con ángulos ligeramente asimétricos.
    - Folleto genérico rojo/crema inclinado en el fondo de la caja.
    """
    model = SceneModel("caja_abierta")
    _register_box_materials(model, tex)

    t = 0.011  # grosor corrugado
    hw, hd = w * 0.5, d * 0.5

    # Piso interior + exterior
    model.add_box(
        "cardboard_inner_mat",
        center=(0.0, t * 0.5, 0.0),
        size=(w - t * 2.0, t, d - t * 2.0),
        uv_per_face=True,
        face_materials={"bottom": "cardboard_outer_mat", "top": "cardboard_inner_mat"},
    )

    # 4 paredes verticales con caras diferenciadas interior/exterior/borde
    model.add_box(
        "cardboard_outer_mat",
        center=(0.0, h * 0.5, hd - t * 0.5),
        size=(w, h, t),
        uv_per_face=True,
        face_materials={"front": "cardboard_outer_mat", "back": "cardboard_inner_mat", "top": "cardboard_edge_mat"},
    )
    model.add_box(
        "cardboard_outer_mat",
        center=(0.0, h * 0.5, -hd + t * 0.5),
        size=(w, h, t),
        uv_per_face=True,
        face_materials={"back": "cardboard_outer_mat", "front": "cardboard_inner_mat", "top": "cardboard_edge_mat"},
    )
    model.add_box(
        "cardboard_outer_mat",
        center=(hw - t * 0.5, h * 0.5, 0.0),
        size=(t, h, d - t * 2.0),
        uv_per_face=True,
        face_materials={"right": "cardboard_outer_mat", "left": "cardboard_inner_mat", "top": "cardboard_edge_mat"},
    )
    model.add_box(
        "cardboard_outer_mat",
        center=(-hw + t * 0.5, h * 0.5, 0.0),
        size=(t, h, d - t * 2.0),
        uv_per_face=True,
        face_materials={"left": "cardboard_outer_mat", "right": "cardboard_inner_mat", "top": "cardboard_edge_mat"},
    )

    # 4 solapas abiertas (ángulos fieles a la referencia)
    flap_len_z = d * 0.50
    flap_len_x = w * 0.48
    _add_flap(model, (0.0, h,  hd - t * 0.5), "front", w - 0.008, flap_len_z, t, math.radians(56.0))
    _add_flap(model, (0.0, h, -hd + t * 0.5), "back",  w - 0.008, flap_len_z, t, math.radians(48.0))
    _add_flap(model, ( hw - t * 0.5, h, 0.0), "right", d - 0.012, flap_len_x, t, math.radians(60.0))
    _add_flap(model, (-hw + t * 0.5, h, 0.0), "left",  d - 0.012, flap_len_x, t, math.radians(50.0))

    # Folleto rojo/crema genérico descansando dentro de la caja (sin marcas)
    model.add_box(
        "box_flyer_mat",
        center=(0.01, 0.14, 0.01),
        size=(w - 0.07, 0.006, d - 0.07),
        uv_per_face=True,
        rx=math.radians(8.0),
        rz=math.radians(-6.0),
    )

    return model
