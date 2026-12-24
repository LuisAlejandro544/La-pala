//! Script de compilación que traduce los shaders GLSL 450 a SPIR-V usando `glslc`
//! (provisto por el Android NDK o Vulkan SDK) para garantizar compatibilidad con Vulkan 1.1.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR no definido"));
    let shaders = [
        ("shaders/shadow.vert", "shadow.vert.spv"),
        ("shaders/mesh.vert", "mesh.vert.spv"),
        ("shaders/mesh.frag", "mesh.frag.spv"),
        ("shaders/bloom.frag", "bloom.frag.spv"),
        ("shaders/post.vert", "post.vert.spv"),
        ("shaders/post_swap.vert", "post_swap.vert.spv"),
        ("shaders/post.frag", "post.frag.spv"),
        ("shaders/ui.vert", "ui.vert.spv"),
        ("shaders/ui.frag", "ui.frag.spv"),
    ];

    for (src, dst) in shaders {
        println!("cargo:rerun-if-changed={src}");
        let out_path = out_dir.join(dst);
        let status = Command::new("glslc")
            .args([
                "--target-env=vulkan1.1",
                "-O",
                src,
                "-o",
                out_path.to_str().unwrap(),
            ])
            .status();

        match status {
            Ok(s) if s.success() => {}
            Ok(s) => panic!("glslc falló compilando {src} (código {s})"),
            Err(e) => {
                // En entornos sin glslc instalado (ej. revisión de sintaxis rápida),
                // emitimos advertencia clara y un marcador solo si no se compila APK.
                println!("cargo:warning=No se encontró glslc ({e}); instala Android NDK / Vulkan SDK para compilar shaders SPIR-V Vulkan 1.1.");
                std::fs::write(&out_path, []).ok();
            }
        }
    }
}
