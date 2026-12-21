"""
Generador procedural 3D del teléfono azul metálico (sin marcas comerciales)
inspirado en la referencia visual del jugador (cámara trasera dual vertical,
sensor de huella circular, botones laterales, bisel negro y notch en gota)
y de la hoja flotante de Solicitud de Empleo que persigue al jugador.
"""

from __future__ import annotations

from typing import Dict

from mesh_lib import Material, SceneModel


def build_phone(tex: Dict[str, str]) -> SceneModel:
    """Construye `phone.glb` centrado en el origen mirando hacia +Z."""
    model = SceneModel("celular_azul")
    model.ensure_material(Material("phone_blue_mat", texture_path=tex["phone_back"], metallic=0.55, roughness=0.22))
    model.ensure_material(Material("phone_bezel_mat", base_color=(0.05, 0.06, 0.08, 1.0), metallic=0.35, roughness=0.28))
    model.ensure_material(Material("phone_lens_mat", base_color=(0.02, 0.03, 0.06, 1.0), metallic=0.80, roughness=0.10))
    model.ensure_material(Material("phone_flash_mat", base_color=(0.98, 0.94, 0.80, 1.0), roughness=0.20, emissive=(0.45, 0.42, 0.30)))
    model.ensure_material(Material("phone_fp_mat", base_color=(0.08, 0.24, 0.56, 1.0), metallic=0.65, roughness=0.24))
    model.ensure_material(Material("phone_screen_mat", texture_path=tex["phone_screen"], roughness=0.14, emissive=(0.78, 0.84, 0.80)))

    # Cuerpo principal de smartphone moderno (7.6 cm x 16.0 cm x 0.9 cm)
    w, h, d = 0.078, 0.162, 0.010
    model.add_box(
        "phone_blue_mat",
        (0.0, 0.0, 0.0),
        (w, h, d),
        uv_per_face=True,
        face_materials={"front": "phone_bezel_mat"},
    )

    # Pantalla encendida frontal con llamada entrante de La Pala (mirando a +Z)
    model.add_box("phone_screen_mat", (0.0, 0.0, d * 0.5 + 0.0008), (w - 0.004, h - 0.005, 0.0012), uv_per_face=True)

    # Módulo de cámara trasera dual vertical (esquina superior izquierda al ver la espalda -Z)
    cam_x, cam_y, cam_z = 0.020, 0.048, -d * 0.5 - 0.0018
    model.add_box("phone_bezel_mat", (cam_x, cam_y, cam_z), (0.016, 0.036, 0.0036))
    # Dos lentes oscuros verticales
    model.add_box("phone_lens_mat", (cam_x, cam_y + 0.009, cam_z - 0.0015), (0.010, 0.010, 0.0018))
    model.add_box("phone_lens_mat", (cam_x, cam_y - 0.008, cam_z - 0.0015), (0.010, 0.010, 0.0018))
    # Flash LED justo debajo del módulo de cámara
    model.add_box("phone_flash_mat", (cam_x, cam_y - 0.024, -d * 0.5 - 0.0008), (0.006, 0.006, 0.0016))

    # Sensor de huella circular en la espalda azul
    model.add_box("phone_fp_mat", (0.0, 0.026, -d * 0.5 - 0.0008), (0.017, 0.017, 0.0014))

    # Botones laterales (volumen y encendido en el borde derecho)
    model.add_box("phone_blue_mat", (w * 0.5 + 0.0012, 0.028, 0.0), (0.0024, 0.026, 0.004))
    model.add_box("phone_blue_mat", (w * 0.5 + 0.0012, -0.002, 0.0), (0.0024, 0.014, 0.004))

    return model


def build_job_app(tex: Dict[str, str]) -> SceneModel:
    """Construye `job_app.glb`: hoja flotante PNG de Solicitud de Empleo que persigue al jugador."""
    model = SceneModel("solicitud_empleo")
    model.ensure_material(Material("job_app_mat", texture_path=tex["job_app"], roughness=0.55, double_sided=True, emissive=(0.72, 0.56, 0.54)))
    # Hoja doble cara vertical (0.86m x 1.16m) centrada en el origen
    model.add_box("job_app_mat", (0.0, 0.0, 0.0), (0.86, 1.16, 0.012), uv_per_face=True)
    return model
