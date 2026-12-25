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


def build_job_app_chapala(tex: Dict[str, str]) -> SceneModel:
    """Construye `job_app_chapala.glb`: versión Carnicería Chapala apoyada sobre el estante."""
    model = SceneModel("solicitud_empleo_chapala")
    model.ensure_material(Material(
        "job_app_chapala_mat",
        texture_path=tex["job_app_chapala"],
        roughness=0.50,
        double_sided=True,
        emissive=(0.62, 0.44, 0.38),
    ))
    # Tamaño de hoja visible sobre el estante (0.64m x 0.84m)
    model.add_box("job_app_chapala_mat", (0.0, 0.0, 0.0), (0.64, 0.84, 0.012), uv_per_face=True)
    return model


def build_vintage_radio(tex: Dict[str, str]) -> SceneModel:
    """
    Construye `vintage_radio.glb`: radio clásica de sobremesa AM/FM con gabinete
    de madera nogal, rejilla de tela, dial ámbar iluminado, dos perillas giratorias,
    patas pequeñas, asa superior y antena telescópica inclinada.
    Mira hacia +Z en su espacio local.
    """
    model = SceneModel("radio_vintage_amfm")
    model.ensure_material(Material("radio_wood_mat", texture_path=tex["radio_wood"], roughness=0.52))
    model.ensure_material(Material(
        "radio_front_mat",
        texture_path=tex["radio_front"],
        roughness=0.38,
        emissive=(0.48, 0.32, 0.12),
    ))
    model.ensure_material(Material("radio_brass_mat", base_color=(0.82, 0.66, 0.30, 1.0), metallic=0.86, roughness=0.28))
    model.ensure_material(Material("radio_bakelite_mat", base_color=(0.14, 0.10, 0.08, 1.0), metallic=0.10, roughness=0.30))
    model.ensure_material(Material("radio_chrome_mat", base_color=(0.76, 0.78, 0.82, 1.0), metallic=0.92, roughness=0.20))

    # 4 patitas de goma/latón (base Y = 0)
    for fx in (-0.17, 0.17):
        for fz in (-0.075, 0.075):
            model.add_cylinder("radio_bakelite_mat", (fx, 0.0, fz), (fx, 0.022, fz), 0.018, 0.015, segments=8)

    # Gabinete principal de madera nogal (0.44m ancho x 0.24m alto x 0.20m fondo)
    model.add_box("radio_wood_mat", (0.0, 0.142, 0.0), (0.44, 0.24, 0.20), uv_per_face=True)

    # Panel frontal con rejilla acústica y dial analógico ámbar (+Z)
    model.add_box("radio_front_mat", (0.0, 0.142, 0.102), (0.41, 0.21, 0.008), uv_per_face=True)

    # Moldura superior fina de latón
    model.add_box("radio_brass_mat", (0.0, 0.264, 0.0), (0.446, 0.008, 0.206))

    # Dos perillas giratorias inferiores (VOL y TUN) en frente derecha
    for kx in (0.082, 0.148):
        model.add_cylinder("radio_bakelite_mat", (kx, 0.088, 0.105), (kx, 0.088, 0.128), 0.020, 0.018, segments=12)
        model.add_cylinder("radio_brass_mat", (kx, 0.088, 0.128), (kx, 0.088, 0.132), 0.014, 0.014, segments=12)

    # Asa superior cromada de transporte
    model.add_box("radio_chrome_mat", (-0.095, 0.278, 0.0), (0.014, 0.028, 0.020))
    model.add_box("radio_chrome_mat", (0.095, 0.278, 0.0), (0.014, 0.028, 0.020))
    model.add_box("radio_bakelite_mat", (0.0, 0.292, 0.0), (0.204, 0.016, 0.022))

    # Antena telescópica cromada inclinada hacia atrás y arriba
    model.add_cylinder("radio_chrome_mat", (0.165, 0.262, -0.068), (0.265, 0.54, -0.14), 0.006, 0.003, segments=8)
    model.add_sphere("radio_chrome_mat", (0.265, 0.54, -0.14), (0.010, 0.010, 0.010), rings=6, segments=8)

    return model
