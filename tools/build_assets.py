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

from build_boxes import build_box_closed, build_box_open
from build_city import build_city
from build_house import (
    build_attic_ladder,
    build_door,
    build_house,
    build_wardrobe_door,
    build_window_sash,
)
from build_phone import build_job_app, build_phone
from build_spade import build_spade
from textures import generate_all_textures


def main() -> None:
    tex_dir = os.path.join(ROOT, "assets", "textures")
    models_dir = os.path.join(ROOT, "assets", "models")
    os.makedirs(models_dir, exist_ok=True)

    print("[1/7] Generando texturas PBR procedurales...")
    tex = generate_all_textures(tex_dir)
    print(f"      {len(tex)} texturas escritas en {tex_dir}")

    print("[2/7] Generando modelo 3D: Pala (sin marcas comerciales)...")
    spade = build_spade(tex)
    spade.export_glb(models_dir, "spade")
    spade.export_obj(models_dir, "spade")
    print("      spade:", spade.stats(), "bounds:", spade.bounds())

    print("[3/7] Generando modelos 3D: Caja cerrada y Caja abierta...")
    box_closed = build_box_closed(tex)
    box_closed.export_glb(models_dir, "box_closed")
    box_closed.export_obj(models_dir, "box_closed")
    print("      box_closed:", box_closed.stats(), "bounds:", box_closed.bounds())

    box_open = build_box_open(tex)
    box_open.export_glb(models_dir, "box_open")
    box_open.export_obj(models_dir, "box_open")
    print("      box_open:", box_open.stats(), "bounds:", box_open.bounds())

    print("[4/7] Generando celular azul 3D y hoja de Solicitud de Empleo...")
    phone = build_phone(tex)
    phone.export_glb(models_dir, "phone")
    phone.export_obj(models_dir, "phone")
    print("      phone:", phone.stats(), "bounds:", phone.bounds())

    job_app = build_job_app(tex)
    job_app.export_glb(models_dir, "job_app")
    job_app.export_obj(models_dir, "job_app")
    print("      job_app:", job_app.stats(), "bounds:", job_app.bounds())

    print("[5/7] Generando puertas móviles (dormitorio, principal, patio y armario)...")
    door_bed = build_door(tex, "puerta_dormitorio", width=0.92, height=2.12, dark=False)
    door_bed.export_glb(models_dir, "door_bedroom")
    door_bed.export_obj(models_dir, "door_bedroom")

    door_front = build_door(tex, "puerta_principal", width=0.92, height=2.12, dark=True)
    door_front.export_glb(models_dir, "door_front")
    door_front.export_obj(models_dir, "door_front")

    door_patio = build_door(tex, "puerta_patio", width=0.92, height=2.12, dark=True)
    door_patio.export_glb(models_dir, "door_patio")
    door_patio.export_obj(models_dir, "door_patio")

    door_wardrobe = build_wardrobe_door(tex, width=0.65, height=2.04)
    door_wardrobe.export_glb(models_dir, "door_wardrobe")
    door_wardrobe.export_obj(models_dir, "door_wardrobe")

    window_sash = build_window_sash(tex, width=0.80, height=1.24)
    window_sash.export_glb(models_dir, "window_sash")
    window_sash.export_obj(models_dir, "window_sash")

    attic_ladder = build_attic_ladder(tex)
    attic_ladder.export_glb(models_dir, "attic_ladder")
    attic_ladder.export_obj(models_dir, "attic_ladder")

    print("[6/7] Generando casa completa (3 niveles incl. ático)...")
    house_full, manifest = build_house(tex, include_ceiling=True)
    house_full.export_glb(models_dir, "house")
    house_full.export_obj(models_dir, "house")

    # Versión sin techo ni ático únicamente para la captura isométrica de corte
    house_cut, _ = build_house(tex, include_ceiling=False, cutaway=True)
    house_cut.export_obj(models_dir, "house_cutaway")
    print("      house:", house_full.stats(), "bounds:", house_full.bounds())

    print("[7/7] Generando ciudad extensa de pesadilla (negocios, estantes y casas)...")
    city_model, city_manifest = build_city(tex)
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
