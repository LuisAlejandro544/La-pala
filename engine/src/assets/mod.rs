//! Cargador de modelos 3D glTF 2.0 binarios (`.glb`), texturas PNG embebidas
//! y manifiesto `scene_manifest.json` generados por `tools/build_assets.py`.

pub mod cache;
pub mod ktx;
pub mod pack;

use crate::game::physics::Aabb;
use glam::{Vec2, Vec3};
use serde::Deserialize;

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub ao: f32,
}

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>, // RGBA8
}

#[derive(Debug, Clone)]
pub struct LoadedPrimitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub base_color: [f32; 4],
    pub base_color_image: Option<usize>,
    pub normal_image: Option<usize>,
    pub mr_image: Option<usize>,
    pub metallic: f32,
    pub roughness: f32,
    pub emissive_strength: f32,
    /// Caja envolvente local para frustum culling y culling del pase de sombras.
    pub bounds: Aabb,
}

#[derive(Debug, Clone)]
pub struct LoadedModel {
    pub primitives: Vec<LoadedPrimitive>,
    pub images: Vec<DecodedImage>,
    /// Nombre base de cada imagen (para emparejar con `assets/textures_gpu/<stem>.ktx`).
    pub image_names: Vec<String>,
    /// `true` para mapas lineales (normal / metallic-roughness) que deben subirse como UNORM.
    pub is_linear_image: Vec<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SceneManifest {
    pub units: String,
    pub up_axis: String,
    #[serde(default = "default_floor_height")]
    pub floor_height: f32,
    pub player: PlayerManifest,
    pub doors: DoorsManifest,
    pub props: PropsManifest,
    #[serde(default)]
    pub switches: Vec<SwitchManifest>,
    #[serde(default)]
    pub walk_surfaces: Vec<WalkSurface>,
    pub lights: Vec<LightManifest>,
    pub colliders: Vec<Aabb>,
    #[serde(default)]
    pub city: Option<CityManifest>,
}

fn default_floor_height() -> f32 {
    3.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlayerManifest {
    pub spawn: [f32; 3],
    pub eye_height: f32,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub radius: f32,
    pub walk_speed: f32,
    pub backstep_distance: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DoorsManifest {
    pub bedroom: DoorSpec,
    pub front: DoorSpec,
    #[serde(default)]
    pub patio: Option<DoorSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DoorSpec {
    pub hinge: [f32; 3],
    pub closed_yaw_deg: f32,
    pub open_yaw_deg: f32,
    #[serde(default = "default_door_radius")]
    pub interact_radius: f32,
}

fn default_door_radius() -> f32 {
    1.80
}

#[derive(Debug, Clone, Deserialize)]
pub struct PropsManifest {
    pub box_porch: PropSpot,
    pub kitchen_drop_spot: DropSpot,
    pub spade_reveal: SpadeRevealSpec,
    #[serde(default)]
    pub gaming_pc: Option<DropSpot>,
    #[serde(default)]
    pub gaming_chair: Option<GamingChairSpec>,
    #[serde(default)]
    pub wardrobes: Vec<WardrobeSpec>,
    #[serde(default)]
    pub phone_spot: Option<PhoneSpot>,
    #[serde(default)]
    pub escape_windows: Vec<EscapeWindowSpec>,
    #[serde(default)]
    pub shovel_horde: Vec<ShovelHordeEntry>,
    #[serde(default)]
    pub job_app_spawn: Option<DropSpot>,
    #[serde(default)]
    pub attic_hatch: Option<AtticHatchSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PropSpot {
    pub position: [f32; 3],
    pub yaw_deg: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DropSpot {
    pub position: [f32; 3],
}

#[derive(Debug, Clone, Deserialize)]
pub struct GamingChairSpec {
    pub position: [f32; 3],
    pub seat_eye_pos: [f32; 3],
    #[serde(default = "default_chair_yaw")]
    pub yaw_deg: f32,
    #[serde(default = "default_chair_radius")]
    pub interact_radius: f32,
}

fn default_chair_yaw() -> f32 {
    172.0
}

fn default_chair_radius() -> f32 {
    1.65
}

#[derive(Debug, Clone, Deserialize)]
pub struct WardrobeSpec {
    pub id: String,
    #[serde(default)]
    pub label: String,
    pub position: [f32; 3],
    #[serde(default = "default_wardrobe_radius")]
    pub interact_radius: f32,
    pub left_hinge: [f32; 3],
    pub left_closed_yaw_deg: f32,
    pub left_open_yaw_deg: f32,
    pub right_hinge: [f32; 3],
    pub right_closed_yaw_deg: f32,
    pub right_open_yaw_deg: f32,
}

fn default_wardrobe_radius() -> f32 {
    1.85
}

#[derive(Debug, Clone, Deserialize)]
pub struct PhoneSpot {
    pub position: [f32; 3],
    #[serde(default = "default_phone_radius")]
    pub interact_radius: f32,
}

fn default_phone_radius() -> f32 {
    2.05
}

#[derive(Debug, Clone, Deserialize)]
pub struct EscapeWindowSpec {
    pub id: String,
    #[serde(default)]
    pub label: String,
    pub position: [f32; 3],
    #[serde(default)]
    pub glass_pos: [f32; 3],
    #[serde(default = "default_window_radius")]
    pub radius: f32,
}

fn default_window_radius() -> f32 {
    2.05
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShovelHordeEntry {
    pub start: [f32; 3],
    pub end: [f32; 3],
    #[serde(default)]
    pub yaw_deg: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SpadeRevealSpec {
    pub position: [f32; 3],
    pub pitch_deg: f32,
    pub yaw_deg: f32,
    pub roll_deg: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SwitchManifest {
    pub id: String,
    pub label: String,
    pub pos: [f32; 3],
    #[serde(default = "default_switch_radius")]
    pub radius: f32,
    #[serde(default)]
    pub light_indices: Vec<usize>,
    #[serde(default)]
    pub default_on: bool,
}

fn default_switch_radius() -> f32 {
    1.95
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalkSurface {
    pub name: String,
    pub kind: String, // "flat" | "ramp_z"
    pub min_x: f32,
    pub max_x: f32,
    pub min_z: f32,
    pub max_z: f32,
    pub y0: f32,
    pub y1: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LightManifest {
    #[serde(default)]
    pub name: String,
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub intensity: f32,
    #[serde(default)]
    pub base_intensity: f32,
    #[serde(default)]
    pub switch: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AtticHatchSpec {
    pub position: [f32; 3],
    pub hinge: [f32; 3],
    #[serde(default)]
    pub closed_yaw_deg: f32,
    #[serde(default = "default_attic_open_yaw")]
    pub open_yaw_deg: f32,
    #[serde(default = "default_door_radius")]
    pub interact_radius: f32,
    #[serde(default)]
    pub blocker: Option<Aabb>,
}

fn default_attic_open_yaw() -> f32 {
    98.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct CityBounds {
    pub min_x: f32,
    pub max_x: f32,
    pub min_z: f32,
    pub max_z: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CityPoi {
    pub id: String,
    #[serde(default)]
    pub label: String,
    pub kind: String,
    pub position: [f32; 3],
    #[serde(default = "default_poi_radius")]
    pub radius: f32,
    #[serde(default)]
    pub dialogue_key: String,
}

fn default_poi_radius() -> f32 {
    2.4
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChapalaManifest {
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub entry_trigger_min: [f32; 3],
    pub entry_trigger_max: [f32; 3],
    pub walk_start: [f32; 3],
    pub walk_target: [f32; 3],
    pub shelf_job_pos: [f32; 3],
    pub radio_pos: [f32; 3],
    pub chaser_spawn: [f32; 3],
}

#[derive(Debug, Clone, Deserialize)]
pub struct PatrolSpawn {
    pub points: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CityManifest {
    pub bounds: CityBounds,
    pub home_pos: [f32; 3],
    pub wake_up_pos: [f32; 3],
    #[serde(default = "default_wake_yaw")]
    pub wake_up_yaw_deg: f32,
    pub walk_surface: WalkSurface,
    #[serde(default)]
    pub pois: Vec<CityPoi>,
    #[serde(default)]
    pub lights: Vec<LightManifest>,
    #[serde(default)]
    pub colliders: Vec<Aabb>,
    #[serde(default)]
    pub chapala: Option<ChapalaManifest>,
    #[serde(default)]
    pub patrol_spawns: Vec<PatrolSpawn>,
}

fn default_wake_yaw() -> f32 {
    180.0
}

/// Convierte cualquier formato de `gltf::image::Data` a RGBA8 compacto.
fn to_rgba8(img: &gltf::image::Data) -> DecodedImage {
    let pixel_count = (img.width as usize) * (img.height as usize);
    let mut pixels = Vec::with_capacity(pixel_count * 4);
    match img.format {
        gltf::image::Format::R8G8B8A8 => {
            pixels.extend_from_slice(&img.pixels);
        }
        gltf::image::Format::R8G8B8 => {
            for chunk in img.pixels.chunks_exact(3) {
                pixels.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
        }
        gltf::image::Format::R8G8 => {
            for chunk in img.pixels.chunks_exact(2) {
                pixels.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
        }
        gltf::image::Format::R8 => {
            for &v in &img.pixels {
                pixels.extend_from_slice(&[v, v, v, 255]);
            }
        }
        _ => {
            // R16/R32 u otros no generados por nuestro pipeline Python: relleno seguro.
            pixels.resize(pixel_count * 4, 255);
        }
    }
    DecodedImage {
        width: img.width,
        height: img.height,
        pixels,
    }
}

/// Carga un archivo `.glb` completo (geometría + materiales + imágenes RGBA8 embebidas).
pub fn load_glb_model(glb_bytes: &[u8]) -> Result<LoadedModel, String> {
    let (doc, buffers, raw_images) =
        gltf::import_slice(glb_bytes).map_err(|e| format!("Error leyendo GLB: {e}"))?;
    let images: Vec<DecodedImage> = raw_images.iter().map(to_rgba8).collect();
    let image_names: Vec<String> = doc
        .images()
        .map(|im| im.name().unwrap_or("").to_string())
        .collect();
    let mut is_linear_image = vec![false; images.len()];
    let mut primitives = Vec::new();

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
            let aos: Vec<f32> = reader
                .read_colors(0)
                .map(|c| c.into_rgba_f32().map(|rgba| rgba[0].clamp(0.25, 1.0)).collect())
                .unwrap_or_else(|| vec![1.0; positions.len()]);
            let indices: Vec<u32> = reader
                .read_indices()
                .ok_or_else(|| "Primitiva sin índices".to_string())?
                .into_u32()
                .collect();

            let mut bmin = [f32::INFINITY; 3];
            let mut bmax = [f32::NEG_INFINITY; 3];
            for p in &positions {
                for c in 0..3 {
                    bmin[c] = bmin[c].min(p[c]);
                    bmax[c] = bmax[c].max(p[c]);
                }
            }
            let bounds = if bmin[0].is_finite() {
                Aabb {
                    min: bmin,
                    max: bmax,
                }
            } else {
                Aabb {
                    min: [0.0; 3],
                    max: [0.0; 3],
                }
            };

            let vertices = positions
                .into_iter()
                .zip(normals)
                .zip(uvs)
                .zip(aos)
                .map(|(((pos, normal), uv), ao)| Vertex {
                    pos,
                    normal,
                    uv,
                    ao,
                })
                .collect();

            let mat = prim.material();
            let pbr = mat.pbr_metallic_roughness();
            let emissive = mat.emissive_factor();
            let emissive_strength = (emissive[0] + emissive[1] + emissive[2]) / 3.0;
            let base_color_image = pbr
                .base_color_texture()
                .map(|info| info.texture().source().index());
            let normal_image = mat
                .normal_texture()
                .map(|info| info.texture().source().index());
            let mr_image = pbr
                .metallic_roughness_texture()
                .map(|info| info.texture().source().index());

            if let Some(idx) = normal_image {
                if let Some(flag) = is_linear_image.get_mut(idx) {
                    *flag = true;
                }
            }
            if let Some(idx) = mr_image {
                if let Some(flag) = is_linear_image.get_mut(idx) {
                    *flag = true;
                }
            }

            primitives.push(LoadedPrimitive {
                vertices,
                indices,
                base_color: pbr.base_color_factor(),
                base_color_image,
                normal_image,
                mr_image,
                metallic: pbr.metallic_factor(),
                roughness: pbr.roughness_factor(),
                emissive_strength,
                bounds,
            });
        }
    }

    Ok(LoadedModel {
        primitives,
        images,
        image_names,
        is_linear_image,
    })
}
