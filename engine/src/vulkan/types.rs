//! Estructuras compartidas del renderizador Vulkan 1.1 (uniformes std140,
//! push constants <= 128 B, recursos GPU con sub-asignación y modelos de escena cargados).

#[cfg(target_os = "android")]
use super::gpu_alloc::GpuAllocation;
#[cfg(target_os = "android")]
use crate::assets::LoadedModel;
#[cfg(target_os = "android")]
use crate::game::physics::Aabb;
#[cfg(target_os = "android")]
use ash::vk;
#[cfg(target_os = "android")]
use std::collections::HashMap;

#[cfg(target_os = "android")]
pub(crate) const FRAMES_IN_FLIGHT: usize = 2;

/// Uniforme std140 compartido con `shadow.vert`, `mesh.vert` y `mesh.frag` (592 bytes exactos).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SceneUniform {
    pub(crate) view_proj: [[f32; 4]; 4],       // 0..64
    pub(crate) light_view_proj: [[f32; 4]; 4], // 64..128
    pub(crate) cam_pos: [f32; 4],              // 128..144
    pub(crate) cam_dir: [f32; 4],              // 144..160
    pub(crate) fog_params: [f32; 4],           // 160..176
    pub(crate) render_flags: [f32; 4],         // 176..192
    pub(crate) shadow_params: [f32; 4],        // 192..208
    pub(crate) light_pos: [[f32; 4]; 12],      // 208..400
    pub(crate) light_col: [[f32; 4]; 12],      // 400..592
}

/// Push constants del pase de sombras (64 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct ShadowPush {
    pub(crate) model: [[f32; 4]; 4],
}

/// Push constants 3D PBR (112 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct ObjectPush {
    pub(crate) model: [[f32; 4]; 4],
    pub(crate) base_color: [f32; 4],
    pub(crate) params: [f32; 4],
    pub(crate) pbr_flags: [f32; 4],
}

/// Push constants de bloom gaussiano separable HDR en 1/4 res (32 bytes <= 128 B).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct BloomPush {
    pub(crate) texel_and_thresh: [f32; 4],
    pub(crate) dir_and_mode: [f32; 4],
}

/// Push constants de post-procesado + pre-rotación nativa (64 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct PostPush {
    pub(crate) params0: [f32; 4],
    pub(crate) flags: [f32; 4],
    pub(crate) screen_size: [f32; 4],
    pub(crate) pre_rot: [f32; 4],
}

/// Push constants 2D de interfaz + pre-rotación nativa (48 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct UiPush {
    pub(crate) rect: [f32; 4],
    pub(crate) tint: [f32; 4],
    pub(crate) pre_rot: [f32; 4],
}

#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct UiVertex {
    pub(crate) pos: [f32; 2],
    pub(crate) uv: [f32; 2],
}

#[cfg(target_os = "android")]
pub(crate) struct GpuTexture {
    pub(crate) image: vk::Image,
    pub(crate) alloc: GpuAllocation,
    pub(crate) view: vk::ImageView,
    pub(crate) desc_set: vk::DescriptorSet,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

#[cfg(target_os = "android")]
pub(crate) struct GpuPrimitive {
    pub(crate) vertex_buffer: vk::Buffer,
    pub(crate) vertex_alloc: GpuAllocation,
    pub(crate) index_buffer: vk::Buffer,
    pub(crate) index_alloc: GpuAllocation,
    pub(crate) index_count: u32,
    /// Descriptor set PBR (set=1: binding 0=albedo, 1=normal, 2=metallic-roughness).
    pub(crate) material_set: vk::DescriptorSet,
    pub(crate) has_normal: bool,
    pub(crate) has_mr: bool,
    pub(crate) base_color: [f32; 4],
    pub(crate) metallic: f32,
    pub(crate) roughness: f32,
    pub(crate) emissive_strength: f32,
    pub(crate) bounds: Aabb,
}

#[cfg(target_os = "android")]
pub(crate) struct GpuModel {
    pub(crate) primitives: Vec<GpuPrimitive>,
    pub(crate) textures: Vec<GpuTexture>,
}

#[cfg(target_os = "android")]
pub(crate) struct ShadowTarget {
    pub(crate) depth_image: vk::Image,
    pub(crate) depth_memory: vk::DeviceMemory,
    pub(crate) depth_view: vk::ImageView,
    pub(crate) framebuffer: vk::Framebuffer,
    pub(crate) extent: vk::Extent2D,
}

#[cfg(target_os = "android")]
pub(crate) struct OffscreenTarget {
    pub(crate) color_image: vk::Image,
    pub(crate) color_memory: vk::DeviceMemory,
    pub(crate) color_view: vk::ImageView,
    pub(crate) depth_image: vk::Image,
    pub(crate) depth_memory: vk::DeviceMemory,
    pub(crate) depth_view: vk::ImageView,
    pub(crate) framebuffer: vk::Framebuffer,
    pub(crate) extent: vk::Extent2D,
}

#[cfg(target_os = "android")]
pub(crate) struct BloomTarget {
    pub(crate) color_image: vk::Image,
    pub(crate) color_memory: vk::DeviceMemory,
    pub(crate) color_view: vk::ImageView,
    pub(crate) framebuffer: vk::Framebuffer,
    pub(crate) extent: vk::Extent2D,
}

#[cfg(target_os = "android")]
#[derive(Default)]
pub struct SceneModels {
    pub house: Option<LoadedModel>,
    pub door_bedroom: Option<LoadedModel>,
    pub door_front: Option<LoadedModel>,
    pub door_patio: Option<LoadedModel>,
    pub door_wardrobe: Option<LoadedModel>,
    pub window_sash: Option<LoadedModel>,
    pub attic_ladder: Option<LoadedModel>,
    pub box_closed: Option<LoadedModel>,
    pub box_open: Option<LoadedModel>,
    pub spade: Option<LoadedModel>,
    pub phone: Option<LoadedModel>,
    pub job_app: Option<LoadedModel>,
    pub job_app_chapala: Option<LoadedModel>,
    pub vintage_radio: Option<LoadedModel>,
    pub city: Option<LoadedModel>,
    /// Texturas GPU comprimidas (KTX1 ASTC/ETC2) indexadas por nombre base (ej. `asphalt_road`).
    pub compressed_ktx: HashMap<String, Vec<u8>>,
}
