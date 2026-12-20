//! Cargador de modelos 3D glTF 2.0 binarios (`.glb`) y manifiesto `scene_manifest.json`
//! generados por `tools/build_assets.py`.

use crate::game::physics::Aabb;
use glam::{Vec2, Vec3};
use serde::Deserialize;

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

#[derive(Debug, Clone)]
pub struct LoadedPrimitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive_strength: f32,
}

#[derive(Debug, Deserialize)]
pub struct SceneManifest {
    pub units: String,
    pub up_axis: String,
    pub player: PlayerManifest,
    pub colliders: Vec<Aabb>,
}

#[derive(Debug, Deserialize)]
pub struct PlayerManifest {
    pub spawn: [f32; 3],
    pub eye_height: f32,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub radius: f32,
    pub walk_speed: f32,
    pub backstep_distance: f32,
}

pub fn load_glb_primitives(glb_bytes: &[u8]) -> Result<Vec<LoadedPrimitive>, String> {
    let (doc, buffers, _images) =
        gltf::import_slice(glb_bytes).map_err(|e| format!("Error leyendo GLB: {e}"))?;
    let mut out = Vec::new();

    for mesh in doc.meshes() {
        for prim in mesh.primitives() {
            let reader = prim.reader(|buffer| Some(&buffers[buffer.index()]));
            let positions: Vec<[f32; 3]> = reader
                .read_positions()
                .ok_or_else(|| "Primitiva sin POSITION".to_string())?
                .collect();
            let normals: Vec<[f32; 3]> = reader
                .read_normals()
                .map(|it| it.collect())
                .unwrap_or_else(|| vec![Vec3::Y.to_array(); positions.len()]);
            let uvs: Vec<[f32; 2]> = reader
                .read_tex_coords(0)
                .map(|tc| tc.into_f32().collect())
                .unwrap_or_else(|| vec![Vec2::ZERO.to_array(); positions.len()]);
            let indices: Vec<u32> = reader
                .read_indices()
                .ok_or_else(|| "Primitiva sin índices".to_string())?
                .into_u32()
                .collect();

            let vertices = positions
                .into_iter()
                .zip(normals)
                .zip(uvs)
                .map(|((pos, normal), uv)| Vertex { pos, normal, uv })
                .collect();

            let mat = prim.material();
            let pbr = mat.pbr_metallic_roughness();
            let emissive = mat.emissive_factor();
            let emissive_strength = (emissive[0] + emissive[1] + emissive[2]) / 3.0;

            out.push(LoadedPrimitive {
                vertices,
                indices,
                base_color: pbr.base_color_factor(),
                metallic: pbr.metallic_factor(),
                roughness: pbr.roughness_factor(),
                emissive_strength,
            });
        }
    }
    Ok(out)
}
