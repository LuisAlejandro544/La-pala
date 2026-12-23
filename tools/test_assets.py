"""
Suite de pruebas unitarias para validar los assets 3D (.glb, .obj, scene_manifest.json),
scripts Lua 5.5.1, gráficos SVG 2 y archivos de texto .txt de "La pala".
"""

from __future__ import annotations

import json
import os
import struct
import unittest
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FORBIDDEN_BRANDS = ("tramontina", "stanley", "fiskars", "bosch", "google play")


class TestGeneratedAssets(unittest.TestCase):
    def _read_glb(self, path: str):
        with open(path, "rb") as f:
            raw = f.read()
        self.assertGreater(len(raw), 28, f"GLB demasiado pequeño: {path}")
        magic, version, total_len = struct.unpack_from("<III", raw, 0)
        self.assertEqual(magic, 0x46546C67, "Magic glTF inválido")
        self.assertEqual(version, 2, "Versión glTF distinta de 2")
        self.assertEqual(total_len, len(raw), "Longitud total GLB inconsistente")
        jlen, jtype = struct.unpack_from("<II", raw, 12)
        self.assertEqual(jtype, 0x4E4F534A, "Primer chunk no es JSON")
        doc = json.loads(raw[20 : 20 + jlen].decode("utf-8"))
        return doc, raw

    def test_todos_los_glb_son_validos_y_tienen_geometria(self):
        expected = [
            "spade.glb",
            "box_closed.glb",
            "box_open.glb",
            "phone.glb",
            "job_app.glb",
            "door_bedroom.glb",
            "door_front.glb",
            "door_patio.glb",
            "door_wardrobe.glb",
            "window_sash.glb",
            "attic_ladder.glb",
            "house.glb",
            "city.glb",
        ]
        for name in expected:
            path = os.path.join(ROOT, "assets", "models", name)
            self.assertTrue(os.path.exists(path), f"Falta modelo {name}")
            doc, _ = self._read_glb(path)
            self.assertGreater(len(doc["meshes"][0]["primitives"]), 0)
            self.assertIn("images", doc, f"{name} debería embeber texturas PNG")

    def test_manifiesto_y_puerta_principal_no_golpea_caja(self):
        manifest_path = os.path.join(ROOT, "assets", "scene_manifest.json")
        with open(manifest_path, "r", encoding="utf-8") as f:
            m = json.load(f)
        self.assertEqual(m["units"], "meters")
        self.assertEqual(m["up_axis"], "Y")
        # Con rot_y positivo la hoja (+X) gira hacia -Z (adentro del pasillo), lejos de la caja en el porche
        self.assertGreater(m["doors"]["front"]["open_yaw_deg"], 60.0)
        self.assertIn("patio", m["doors"])
        self.assertGreater(m["props"]["box_porch"]["position"][2], 4.8)
        self.assertIn("clock_333", m["props"])
        self.assertEqual(m["props"]["clock_333"]["time_text"], "3:33 AM")
        self.assertIn("phone_spot", m["props"])
        self.assertIn("gaming_chair", m["props"])
        self.assertIn("wardrobes", m["props"])
        self.assertGreaterEqual(len(m["props"]["wardrobes"]), 2)
        self.assertIn("escape_windows", m["props"])
        self.assertGreaterEqual(len(m["props"]["escape_windows"]), 2)
        self.assertIn("shovel_horde", m["props"])
        self.assertGreaterEqual(len(m["props"]["shovel_horde"]), 3)
        self.assertIn("job_app_spawn", m["props"])
        self.assertIn("attic_hatch", m["props"])
        self.assertIsNone(m["props"]["attic_hatch"]["blocker"])
        self.assertGreaterEqual(len(m["switches"]), 7)
        self.assertGreaterEqual(len(m["lights"]), 12)
        ws_names = {w["name"] for w in m["walk_surfaces"]}
        self.assertIn("attic_stairs", ws_names)
        self.assertIn("attic_west", ws_names)
        self.assertGreaterEqual(len(m["colliders"]), 20)
        self.assertIn("city", m)
        self.assertIn("home_pos", m["city"])
        self.assertIn("wake_up_pos", m["city"])
        self.assertGreaterEqual(len(m["city"]["pois"]), 8)
        poi_kinds = {p["kind"] for p in m["city"]["pois"]}
        self.assertIn("shelf", poi_kinds)
        self.assertIn("closed_shop", poi_kinds)
        self.assertIn("home", poi_kinds)

    def test_audios_reales_wav_validos(self):
        audio_dir = os.path.join(ROOT, "assets", "audio")
        expected = [
            "door_knock.wav",
            "scream.wav",
            "door_creak.wav",
            "light_switch.wav",
            "footstep.wav",
            "ambient_horror.wav",
            "phone_ring.wav",
            "power_out.wav",
        ]
        for surface in ("wood", "tile", "rug", "stairs", "concrete", "grass"):
            for mode in ("walk", "run"):
                for variant in (1, 2):
                    expected.append(f"step_{surface}_{mode}_{variant}.wav")
        for name in expected:
            path = os.path.join(audio_dir, name)
            self.assertTrue(os.path.exists(path), f"Falta audio real {name}")
            size = os.path.getsize(path)
            self.assertGreater(size, 4096, f"Audio demasiado pequeño: {name}")
            with open(path, "rb") as f:
                hdr = f.read(12)
            self.assertEqual(hdr[:4], b"RIFF", f"{name} no es RIFF válido")
            self.assertEqual(hdr[8:12], b"WAVE", f"{name} no es WAVE válido")

    def test_sin_marcas_protegidas_en_assets_ni_nombres(self):
        check_roots = [
            os.path.join(ROOT, "assets"),
            os.path.join(ROOT, "tools"),
            os.path.join(ROOT, "engine", "src"),
        ]
        for base in check_roots:
            for dp, _, files in os.walk(base):
                for fn in files:
                    low_name = fn.lower()
                    for brand in FORBIDDEN_BRANDS:
                        self.assertNotIn(brand, low_name, f"Nombre protegido detectado en archivo: {fn}")
                    if fn.endswith((".lua", ".svg", ".txt", ".json", ".mtl")):
                        with open(os.path.join(dp, fn), "r", encoding="utf-8", errors="ignore") as f:
                            txt = f.read().lower()
                        for brand in FORBIDDEN_BRANDS:
                            self.assertNotIn(brand, txt, f"Marca '{brand}' detectada en {fn}")

    def test_todos_los_svg_son_xml_validos(self):
        svg_dir = os.path.join(ROOT, "assets", "ui", "svg")
        svgs = [f for f in os.listdir(svg_dir) if f.endswith(".svg")]
        self.assertGreaterEqual(len(svgs), 19)
        for req_9s in (
            "panel_kraft_9s.svg",
            "panel_dark_9s.svg",
            "panel_steel_9s.svg",
            "panel_danger_9s.svg",
            "panel_success_9s.svg",
            "badge_amber_9s.svg",
            "ui_shadow_9s.svg",
        ):
            self.assertIn(req_9s, svgs, f"Falta panel/sombra 9-slice SVG 2: {req_9s}")
        for fn in svgs:
            tree = ET.parse(os.path.join(svg_dir, fn))
            root = tree.getroot()
            self.assertTrue(root.tag.endswith("svg"), f"Raíz no SVG en {fn}")

    def test_tablas_txt_y_scripts_lua_existen_y_estan_completos(self):
        ui_dir = os.path.join(ROOT, "assets", "ui")
        for rel in (
            "theme.lua",
            "layout.lua",
            "story_flow.lua",
            "animations.lua",
            "texts/es_ui.txt",
            "texts/es_objectives.txt",
            "texts/es_dialogues.txt",
            "texts/es_controls.txt",
        ):
            path = os.path.join(ui_dir, rel)
            self.assertTrue(os.path.exists(path), f"Falta archivo UI: {rel}")
            with open(path, "r", encoding="utf-8") as f:
                self.assertGreater(len(f.read().strip()), 80)

        with open(os.path.join(ui_dir, "animations.lua"), "r", encoding="utf-8") as f:
            anims = f.read()
        self.assertIn("presets", anims)
        self.assertIn("return Animations", anims)

        with open(os.path.join(ui_dir, "layout.lua"), "r", encoding="utf-8") as f:
            layout = f.read()
        for key in (
            "filters",
            "btn_quality",
            "keep_aspect",
            "sld_vol",
            "set_volume",
            "btn_fps",
            "cycle_fps",
            "sld_fov",
            "set_fov",
            "more",
            "btn_more",
            "open_more",
            "container",
            "flex_direction",
            "anchor",
            "nine_slice",
            "font_weight",
            "anim",
        ):
            self.assertIn(key, layout, f"Falta clave '{key}' en layout.lua")

        with open(os.path.join(ui_dir, "texts", "es_ui.txt"), "r", encoding="utf-8") as f:
            es_ui = f.read()
        self.assertIn("title_name=La pala", es_ui)
        self.assertIn("more_title=MÁS DEL JUEGO", es_ui)
        self.assertIn("v1.0", es_ui)

        # Verifica que los diálogos visibles no revelen que es un sueño
        with open(os.path.join(ui_dir, "texts", "es_dialogues.txt"), "r", encoding="utf-8") as f:
            dlg_txt = f.read().lower()
        for spoiler in ("soñando", "sueño", "dormido", "pesadilla"):
            self.assertNotIn(spoiler, dlg_txt, f"Spoiler narrativo '{spoiler}' detectado en es_dialogues.txt")

        # Atlas tipográfico anti-aliased multi-peso + licencia permisiva
        for rel in ("font_atlas.png", "font_atlas.txt", "FONT_LICENSE.txt"):
            fpath = os.path.join(ui_dir, rel)
            self.assertTrue(os.path.exists(fpath), f"Falta archivo tipográfico: {rel}")
            self.assertGreater(os.path.getsize(fpath), 128, f"Archivo tipográfico demasiado pequeño: {rel}")
        with open(os.path.join(ui_dir, "font_atlas.txt"), "r", encoding="utf-8") as f:
            atlas_meta = f.read()
        for role in ("title", "button", "normal", "small"):
            self.assertIn(f"STYLE|{role}|", atlas_meta, f"Falta peso '{role}' en font_atlas.txt")

        # Verifica PBR (normalTexture + metallicRoughnessTexture) y AO horneado (COLOR_0) en house.glb
        house_doc, _ = self._read_glb(os.path.join(ROOT, "assets", "models", "house.glb"))
        self.assertTrue(
            any("COLOR_0" in p.get("attributes", {}) for p in house_doc["meshes"][0]["primitives"]),
            "house.glb debería incluir AO horneado en COLOR_0",
        )
        self.assertTrue(
            any("normalTexture" in m for m in house_doc.get("materials", [])),
            "house.glb debería incluir mapas de relieve (normalTexture)",
        )
        self.assertTrue(
            any(
                "metallicRoughnessTexture" in m.get("pbrMetallicRoughness", {})
                for m in house_doc.get("materials", [])
            ),
            "house.glb debería incluir mapas metallicRoughnessTexture",
        )

        license_path = os.path.join(ROOT, "LICENSE")
        self.assertTrue(os.path.exists(license_path), "Falta archivo LICENSE")
        with open(license_path, "r", encoding="utf-8") as f:
            lic = f.read().lower()
        self.assertIn("derechos reservados", lic)
        self.assertIn("la pala", lic)

    def test_shaders_vulkan_y_android_64_bits(self):
        shader_dir = os.path.join(ROOT, "engine", "shaders")
        for sh in (
            "shadow.vert",
            "mesh.vert",
            "mesh.frag",
            "bloom.frag",
            "post.vert",
            "post.frag",
            "ui.vert",
            "ui.frag",
        ):
            self.assertTrue(os.path.exists(os.path.join(shader_dir, sh)), f"Falta shader {sh}")

        with open(os.path.join(ROOT, "android", "app", "build.gradle.kts"), "r", encoding="utf-8") as f:
            gradle = f.read()
        self.assertIn("arm64-v8a", gradle)
        self.assertNotIn("armeabi-v7a", gradle)
        self.assertIn("minSdk = 29", gradle)
        self.assertIn("!<dir>textures", gradle)
        with open(os.path.join(ROOT, "android", "app", "src", "main", "AndroidManifest.xml"), "r", encoding="utf-8") as f:
            manifest = f.read()
        self.assertIn("android.hardware.vulkan.version", manifest)
        self.assertIn("0x00401000", manifest)
        self.assertIn('android:required="true"', manifest)
        self.assertIn('android:icon="@mipmap/ic_launcher"', manifest)
        self.assertIn('android:roundIcon="@mipmap/ic_launcher_round"', manifest)

        res_dir = os.path.join(ROOT, "android", "app", "src", "main", "res")
        for rel in (
            "mipmap-anydpi-v26/ic_launcher.xml",
            "mipmap-anydpi-v26/ic_launcher_round.xml",
            "mipmap-mdpi/ic_launcher.webp",
            "mipmap-hdpi/ic_launcher.webp",
            "mipmap-xhdpi/ic_launcher.webp",
            "mipmap-xxhdpi/ic_launcher.webp",
            "mipmap-xxxhdpi/ic_launcher.webp",
            "mipmap-xxxhdpi/ic_launcher_foreground.webp",
            "values/ic_launcher_background.xml",
        ):
            self.assertTrue(os.path.exists(os.path.join(res_dir, rel)), f"Falta recurso de ícono: {rel}")

        for rel in (
            "app_icon_actual.webp",
            "la_pala_store_logo_512.png",
            "la_pala_store_logo_512.webp",
            "la_pala_store_logo_1024.png",
        ):
            self.assertTrue(os.path.exists(os.path.join(ROOT, "store_assets", rel)), f"Falta asset de tienda: {rel}")


if __name__ == "__main__":
    unittest.main()
