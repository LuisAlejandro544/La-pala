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
            "job_app_chapala.glb",
            "vintage_radio.glb",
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
        self.assertIn("chapala", m["city"])
        self.assertIn("shelf_job_pos", m["city"]["chapala"])
        self.assertIn("radio_pos", m["city"]["chapala"])
        self.assertIn("entry_trigger_min", m["city"]["chapala"])
        self.assertIn("patrol_spawns", m["city"])
        self.assertGreaterEqual(len(m["city"]["patrol_spawns"]), 5)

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
            "chapala_radio.wav",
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
            "work_bg",
            "work_fill",
            "work_label",
            "show_work_meter",
            "loading",
            "loading_bg",
            "loading_fill",
            "loading_status",
        ):
            self.assertIn(key, layout, f"Falta clave '{key}' en layout.lua")

        with open(os.path.join(ui_dir, "story_flow.lua"), "r", encoding="utf-8") as f:
            story = f.read()
        for st in (
            "CHAPALA_ENTER_CUTSCENE",
            "CHAPALA_ESCAPE",
            "CHAPALA_SCREAMER",
            "WORK_METER_FULL",
            "entered_chapala",
            "work_meter_depleted",
        ):
            self.assertIn(st, story, f"Falta transición/etapa '{st}' en story_flow.lua")

        with open(os.path.join(ui_dir, "texts", "es_ui.txt"), "r", encoding="utf-8") as f:
            es_ui = f.read()
        self.assertIn("title_name=La pala", es_ui)
        self.assertIn("more_title=MÁS DEL JUEGO", es_ui)
        self.assertIn("v1.0", es_ui)
        self.assertIn("work_meter_label=GANAS DE CHAMBEAR", es_ui)
        self.assertIn("ending_work_title=", es_ui)
        self.assertIn("loading_title_startup=", es_ui)
        self.assertIn("loading_step_voices=", es_ui)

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
            "post_swap.vert",
            "post.frag",
            "ui.vert",
            "ui.frag",
        ):
            self.assertTrue(os.path.exists(os.path.join(shader_dir, sh)), f"Falta shader {sh}")

        with open(os.path.join(shader_dir, "mesh.frag"), "r", encoding="utf-8") as f:
            mesh_frag = f.read()
        self.assertIn("sampler2DShadow", mesh_frag)
        self.assertIn("SPEC_USE_GGX", mesh_frag)
        self.assertNotIn("acesFilm", mesh_frag)

        with open(os.path.join(shader_dir, "post.frag"), "r", encoding="utf-8") as f:
            post_frag = f.read()
        self.assertIn("acesFilm", post_frag)
        self.assertIn("SPEC_USE_BLOOM", post_frag)
        self.assertIn("preRot", post_frag)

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

    def test_compresion_ktx1_nombres_gltf_y_workflows_ci(self):
        import sys
        import tempfile

        tools_dir = os.path.join(ROOT, "tools")
        if tools_dir not in sys.path:
            sys.path.insert(0, tools_dir)
        import compress_textures as ct

        self.assertEqual(ct.classify_texture("wood_oak_n"), "normal")
        self.assertEqual(ct.classify_texture("metal_mr"), "mr")
        self.assertEqual(ct.classify_texture("asphalt_road"), "albedo")

        # Verifica escritura KTX1 little-endian compatible con engine/src/assets/ktx.rs
        with tempfile.NamedTemporaryFile(suffix=".ktx", delete=False) as tf:
            tmp_ktx = tf.name
        try:
            ct.write_ktx1(tmp_ktx, ct.GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR, 6, 6, [b"\xaa" * 16, b"\xbb" * 16])
            with open(tmp_ktx, "rb") as f:
                blob = f.read()
            self.assertEqual(blob[:12], ct.KTX1_MAGIC)
            endian, gl_type, _, _, gl_ifmt, _, w, h, _, _, _, mips, _ = struct.unpack_from("<13I", blob, 12)
            self.assertEqual(endian, 0x04030201)
            self.assertEqual(gl_type, 0)
            self.assertEqual(gl_ifmt, ct.GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR)
            self.assertEqual((w, h, mips), (6, 6, 2))
        finally:
            if os.path.exists(tmp_ktx):
                os.remove(tmp_ktx)

        # Verifica que house.glb conserva el campo "name" en imágenes para emparejar .ktx
        house_doc, _ = self._read_glb(os.path.join(ROOT, "assets", "models", "house.glb"))
        self.assertTrue(
            all(isinstance(im.get("name"), str) and len(im["name"]) > 0 for im in house_doc.get("images", [])),
            "Todas las imágenes de house.glb deben incluir 'name' para emparejar assets/textures_gpu/*.ktx",
        )

        # Verifica que ambos workflows (Debug y Release) ejecuten compress_textures.py
        for wf in ("android-build.yml", "android-release.yml"):
            with open(os.path.join(ROOT, ".github", "workflows", wf), "r", encoding="utf-8") as f:
                txt = f.read()
            self.assertIn("compress_textures.py --format astc", txt, f"Falta compresión ASTC en {wf}")
            self.assertIn("astcenc-5.2.0-linux-x64.zip", txt, f"Falta descarga astcenc en {wf}")

    def test_validacion_khronos_y_logs_solo_en_debug(self):
        # Feature explícito en Cargo.toml (desactivado por defecto en Release)
        with open(os.path.join(ROOT, "engine", "Cargo.toml"), "r", encoding="utf-8") as f:
            cargo_toml = f.read()
        self.assertIn("default = []", cargo_toml)
        self.assertIn("debug-validation = []", cargo_toml)

        # Archivos Rust y Android obligatorios para validación y visor de registros
        required_paths = [
            ("engine", "src", "debug_log.rs"),
            ("engine", "src", "vulkan", "debug_validation.rs"),
            ("android", "app", "src", "debug", "AndroidManifest.xml"),
            ("android", "app", "src", "debug", "res", "xml", "file_paths.xml"),
            ("android", "app", "src", "debug", "java", "com", "golpedelapala", "game", "DebugHooks.kt"),
            ("android", "app", "src", "debug", "java", "com", "golpedelapala", "game", "DebugLogActivity.kt"),
            ("android", "app", "src", "release", "java", "com", "golpedelapala", "game", "DebugHooks.kt"),
        ]
        for parts in required_paths:
            full = os.path.join(ROOT, *parts)
            self.assertTrue(os.path.exists(full), f"Falta archivo de diagnóstico Debug/Release: {'/'.join(parts)}")

        # El stub de Release no debe referenciar DebugLogActivity ni el logger de archivo
        release_hooks_path = os.path.join(
            ROOT, "android", "app", "src", "release", "java", "com", "golpedelapala", "game", "DebugHooks.kt"
        )
        with open(release_hooks_path, "r", encoding="utf-8") as f:
            release_hooks = f.read()
        self.assertNotIn("DebugLogActivity", release_hooks)
        self.assertNotIn("debug_logs.txt", release_hooks)

        # El FileProvider de Release/main debe seguir limitado a updates/
        main_fp_path = os.path.join(ROOT, "android", "app", "src", "main", "res", "xml", "file_paths.xml")
        with open(main_fp_path, "r", encoding="utf-8") as f:
            main_fp = f.read()
        self.assertNotIn("debug_logs", main_fp)

        # CI Debug descarga, enlaza y verifica la capa de Khronos solo para arm64-v8a
        with open(os.path.join(ROOT, ".github", "workflows", "android-build.yml"), "r", encoding="utf-8") as f:
            debug_wf = f.read()
        for token in (
            "KhronosGroup/Vulkan-ValidationLayers",
            "libVkLayer_khronos_validation.so",
            "arm64-v8a",
            "--features debug-validation",
        ):
            self.assertIn(token, debug_wf, f"Falta '{token}' en android-build.yml")

        # CI Release permanece libre de validación y librerías de depuración
        with open(os.path.join(ROOT, ".github", "workflows", "android-release.yml"), "r", encoding="utf-8") as f:
            release_wf = f.read()
        self.assertNotIn("debug-validation", release_wf)
        self.assertNotIn("libVkLayer_khronos_validation.so", release_wf)

    def test_empaquetado_tar_zst_glb_y_wav(self):
        import io
        import sys
        import tarfile

        tools_dir = os.path.join(ROOT, "tools")
        if tools_dir not in sys.path:
            sys.path.insert(0, tools_dir)
        import pack_assets as pa

        entries = pa.collect_pack_entries(os.path.join(ROOT, "assets"))
        arcnames = [name for name, _ in entries]
        self.assertTrue(all(n.endswith((".glb", ".wav", ".ogg")) for n in arcnames))
        self.assertIn("audio/door_knock.wav", arcnames)
        self.assertIn("audio/chapala_radio.wav", arcnames)
        self.assertIn("audio/voices/dlg_wake_up.ogg", arcnames)
        self.assertIn("audio/voices/dlg_chapala_sign.ogg", arcnames)
        self.assertNotIn("audio/LICENSES.txt", arcnames)
        self.assertIn("models/house.glb", arcnames)
        self.assertIn("models/vintage_radio.glb", arcnames)
        self.assertIn("models/job_app_chapala.glb", arcnames)

        tar_bytes, raw_bytes = pa.build_tar_bytes(entries)
        self.assertGreater(raw_bytes, 0)
        with tarfile.open(fileobj=io.BytesIO(tar_bytes), mode="r:") as tf:
            names_in_tar = tf.getnames()
        self.assertEqual(names_in_tar, arcnames)

        # Verifica Gradle: excluye .glb/.wav/.ogg sueltos y evita recomprimir .zst
        with open(os.path.join(ROOT, "android", "app", "build.gradle.kts"), "r", encoding="utf-8") as f:
            gradle = f.read()
        self.assertIn("!*.glb", gradle)
        self.assertIn("!*.wav", gradle)
        self.assertIn("!*.ogg", gradle)
        self.assertIn('noCompress += "zst"', gradle)

        # Verifica dependencias Rust puras y permisivas en Cargo.toml
        with open(os.path.join(ROOT, "engine", "Cargo.toml"), "r", encoding="utf-8") as f:
            cargo_toml = f.read()
        self.assertIn('ruzstd = "0.9"', cargo_toml)
        self.assertIn('tar = "0.4"', cargo_toml)
        self.assertIn('ogg = "0.9.2"', cargo_toml)
        self.assertIn('opus-decoder = "0.1.1"', cargo_toml)

        # Verifica módulo desempaquetador y ambos workflows de GitHub Actions
        self.assertTrue(os.path.exists(os.path.join(ROOT, "engine", "src", "assets", "pack.rs")))
        for wf in ("android-build.yml", "android-release.yml"):
            with open(os.path.join(ROOT, ".github", "workflows", wf), "r", encoding="utf-8") as f:
                txt = f.read()
            self.assertIn("tools/pack_assets.py", txt, f"Falta pack_assets.py en {wf}")
            self.assertIn("assets/game_pack.tar.zst", txt, f"Falta verificación game_pack.tar.zst en {wf}")

    def test_taffy_y_voces_de_dialogo(self):
        # Verifica taffy (MIT) en Cargo.toml y layout_solver.rs
        with open(os.path.join(ROOT, "engine", "Cargo.toml"), "r", encoding="utf-8") as f:
            cargo_toml = f.read()
        self.assertIn('taffy = "0.17"', cargo_toml)

        with open(os.path.join(ROOT, "engine", "src", "lua_ui", "layout_solver.rs"), "r", encoding="utf-8") as f:
            solver = f.read()
        self.assertIn("TaffyTree", solver)
        self.assertIn("disable_rounding", solver)

        # Verifica script reutilizable de MsEdgeTTS guardado en tools/
        tts_script = os.path.join(ROOT, "tools", "generate_voices.cjs")
        self.assertTrue(os.path.exists(tts_script), "Falta tools/generate_voices.cjs")
        with open(tts_script, "r", encoding="utf-8") as f:
            tts_src = f.read()
        self.assertIn('voice: "es-MX-JorgeNeural"', tts_src)
        self.assertNotIn('voice: "es-AR-TomasNeural"', tts_src)

        # Verifica que cada clave de es_dialogues.txt tenga su archivo de voz Opus (.ogg) válido
        dlg_path = os.path.join(ROOT, "assets", "ui", "texts", "es_dialogues.txt")
        voices_dir = os.path.join(ROOT, "assets", "audio", "voices")
        keys = []
        with open(dlg_path, "r", encoding="utf-8") as f:
            for line in f:
                s = line.strip()
                if s and not s.startswith("#") and "=" in s:
                    keys.append(s.split("=", 1)[0].strip())
        self.assertGreaterEqual(len(keys), 44)
        for key in keys:
            ogg_path = os.path.join(voices_dir, f"{key}.ogg")
            self.assertTrue(os.path.exists(ogg_path), f"Falta voz Opus para diálogo {key}: {ogg_path}")
            self.assertGreater(os.path.getsize(ogg_path), 1500, f"Voz Opus demasiado pequeña: {key}.ogg")
            with open(ogg_path, "rb") as vf:
                hdr = vf.read(64)
            self.assertEqual(hdr[:4], b"OggS", f"{key}.ogg no es contenedor Ogg válido")
            self.assertIn(b"OpusHead", hdr, f"{key}.ogg no contiene cabecera OpusHead")
        # Verifica que no queden .wav antiguos de voces duplicados
        leftover_wavs = [fn for fn in os.listdir(voices_dir) if fn.endswith(".wav")]
        self.assertEqual(leftover_wavs, [], f"Quedan archivos .wav duplicados en voices/: {leftover_wavs}")

        # Verifica decodificador Opus en Rust
        with open(os.path.join(ROOT, "engine", "src", "game", "audio.rs"), "r", encoding="utf-8") as f:
            audio_rs = f.read()
        self.assertIn("from_ogg_opus_bytes", audio_rs)
        self.assertIn("OpusDecoder", audio_rs)

        # Verifica registro de v1.1 en CHANGELOG.md
        with open(os.path.join(ROOT, "CHANGELOG.md"), "r", encoding="utf-8") as f:
            changelog = f.read()
        self.assertIn("## [v1.1]", changelog)
        self.assertIn("taffy", changelog.lower())
        self.assertIn("opus", changelog.lower())


if __name__ == "__main__":
    unittest.main()
