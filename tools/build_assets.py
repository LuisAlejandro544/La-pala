"""
Orquestador principal del pipeline Python 3D para "La pala".
Genera todas las texturas PNG procedurales, todos los modelos 3D en formato
glTF 2.0 binario (.glb) para el motor Rust/Vulkan 1.1 y en (.obj/.mtl) para
previsualización y edición externa, además de `assets/scene_manifest.json`.
"""

from __future__ import annotations

import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from bake_ao import bake_model_ao
from build_boxes import build_box_closed, build_box_open
from build_city import build_city
from build_house import (
    build_attic_ladder,
    build_door,
    build_house,
    build_wardrobe_door,
    build_window_sash,
)
from build_phone import build_job_app, build_job_app_chapala, build_phone, build_vintage_radio
from build_spade import build_spade
from pbr_maps import attach_pbr_maps, generate_pbr_companion_maps
from textures import generate_all_textures


def main() -> None:
    tex_dir = os.path.join(ROOT, "assets", "textures")
    models_dir = os.path.join(ROOT, "assets", "models")
    os.makedirs(models_dir, exist_ok=True)

    print("[1/7] Generando texturas PBR (albedo + normal + metallic/roughness)...")
    tex = generate_all_textures(tex_dir)
    normal_maps, mr_maps = generate_pbr_companion_maps(tex_dir, tex)
    print(
        f"      {len(tex)} albedos, {len(normal_maps)} normal maps, {len(mr_maps)} maps MR en {tex_dir}"
    )

    def finalize_model(model, bake_ao: bool = False, ao_radius: float = 0.95) -> None:
        attach_pbr_maps(model, tex, normal_maps, mr_maps)
        if bake_ao:
            bake_model_ao(model, radius=ao_radius)

    print("[2/7] Generando modelo 3D: Pala (sin marcas comerciales)...")
    spade = build_spade(tex)
    finalize_model(spade, bake_ao=False)
    spade.export_glb(models_dir, "spade")
    spade.export_obj(models_dir, "spade")
    print("      spade:", spade.stats(), "bounds:", spade.bounds())

    print("[3/7] Generando modelos 3D: Caja cerrada y Caja abierta...")
    box_closed = build_box_closed(tex)
    finalize_model(box_closed, bake_ao=False)
    box_closed.export_glb(models_dir, "box_closed")
    box_closed.export_obj(models_dir, "box_closed")
    print("      box_closed:", box_closed.stats(), "bounds:", box_closed.bounds())

    box_open = build_box_open(tex)
    finalize_model(box_open, bake_ao=True, ao_radius=0.35)
    box_open.export_glb(models_dir, "box_open")
    box_open.export_obj(models_dir, "box_open")
    print("      box_open:", box_open.stats(), "bounds:", box_open.bounds())

    print("[4/7] Generando celular azul 3D y hoja de Solicitud de Empleo...")
    phone = build_phone(tex)
    finalize_model(phone, bake_ao=False)
    phone.export_glb(models_dir, "phone")
    phone.export_obj(models_dir, "phone")
    print("      phone:", phone.stats(), "bounds:", phone.bounds())

    job_app = build_job_app(tex)
    finalize_model(job_app, bake_ao=False)
    job_app.export_glb(models_dir, "job_app")
    job_app.export_obj(models_dir, "job_app")
    print("      job_app:", job_app.stats(), "bounds:", job_app.bounds())

    job_app_chapala = build_job_app_chapala(tex)
    finalize_model(job_app_chapala, bake_ao=False)
    job_app_chapala.export_glb(models_dir, "job_app_chapala")
    job_app_chapala.export_obj(models_dir, "job_app_chapala")
    print("      job_app_chapala:", job_app_chapala.stats(), "bounds:", job_app_chapala.bounds())

    vintage_radio = build_vintage_radio(tex)
    finalize_model(vintage_radio, bake_ao=False)
    vintage_radio.export_glb(models_dir, "vintage_radio")
    vintage_radio.export_obj(models_dir, "vintage_radio")
    print("      vintage_radio:", vintage_radio.stats(), "bounds:", vintage_radio.bounds())

    print("[5/7] Generando puertas móviles (dormitorio, principal, patio y armario)...")
    door_bed = build_door(tex, "puerta_dormitorio", width=0.92, height=2.12, dark=False)
    finalize_model(door_bed, bake_ao=False)
    door_bed.export_glb(models_dir, "door_bedroom")
    door_bed.export_obj(models_dir, "door_bedroom")

    door_front = build_door(tex, "puerta_principal", width=0.92, height=2.12, dark=True)
    finalize_model(door_front, bake_ao=False)
    door_front.export_glb(models_dir, "door_front")
    door_front.export_obj(models_dir, "door_front")

    door_patio = build_door(tex, "puerta_patio", width=0.92, height=2.12, dark=True)
    finalize_model(door_patio, bake_ao=False)
    door_patio.export_glb(models_dir, "door_patio")
    door_patio.export_obj(models_dir, "door_patio")

    door_wardrobe = build_wardrobe_door(tex, width=0.65, height=2.04)
    finalize_model(door_wardrobe, bake_ao=False)
    door_wardrobe.export_glb(models_dir, "door_wardrobe")
    door_wardrobe.export_obj(models_dir, "door_wardrobe")

    window_sash = build_window_sash(tex, width=0.80, height=1.24)
    finalize_model(window_sash, bake_ao=False)
    window_sash.export_glb(models_dir, "window_sash")
    window_sash.export_obj(models_dir, "window_sash")

    attic_ladder = build_attic_ladder(tex)
    finalize_model(attic_ladder, bake_ao=False)
    attic_ladder.export_glb(models_dir, "attic_ladder")
    attic_ladder.export_obj(models_dir, "attic_ladder")

    print("[6/7] Generando casa completa (3 niveles incl. ático) con AO horneado...")
    house_full, manifest = build_house(tex, include_ceiling=True)
    finalize_model(house_full, bake_ao=True, ao_radius=0.95)
    house_full.export_glb(models_dir, "house")
    house_full.export_obj(models_dir, "house")

    # Versión sin techo ni ático únicamente para la captura isométrica de corte
    house_cut, _ = build_house(tex, include_ceiling=False, cutaway=True)
    house_cut.export_obj(models_dir, "house_cutaway")
    print("      house:", house_full.stats(), "bounds:", house_full.bounds())

    print("[7/7] Generando ciudad extensa (negocios, estantes y casas) con AO horneado...")
    city_model, city_manifest = build_city(tex)
    finalize_model(city_model, bake_ao=True, ao_radius=1.35)
    city_model.export_glb(models_dir, "city")
    city_model.export_obj(models_dir, "city")
    manifest["city"] = city_manifest
    print("      city:", city_model.stats(), "bounds:", city_model.bounds())

    manifest_path = os.path.join(ROOT, "assets", "scene_manifest.json")
    with open(manifest_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2, ensure_ascii=False)
    print(f"      manifiesto guardado en {manifest_path}")
    print("Listo: todos los assets 3D fueron generados correctamente.")


if __name__ == "__main__":
    main()
