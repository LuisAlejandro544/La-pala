//! Estructuras compartidas del renderizador Vulkan 1.1 (uniformes std140,
//! push constants <= 128 B, recursos GPU y modelos de escena cargados).

#[cfg(target_os = "android")]
use crate::assets::LoadedModel;
#[cfg(target_os = "android")]
use ash::vk;

#[cfg(target_os = "android")]
pub(crate) const FRAMES_IN_FLIGHT: usize = 2;

/// Uniforme std140 compartido con `mesh.vert` y `mesh.frag` (512 bytes exactos).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SceneUniform {
    pub(crate) view_proj: [[f32; 4]; 4],
    pub(crate) cam_pos: [f32; 4],
    pub(crate) cam_dir: [f32; 4],
    pub(crate) fog_params: [f32; 4],
    pub(crate) render_flags: [f32; 4],
    pub(crate) light_pos: [[f32; 4]; 12],
    pub(crate) light_col: [[f32; 4]; 12],
}

/// Push constants 3D (96 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct ObjectPush {
    pub(crate) model: [[f32; 4]; 4],
    pub(crate) base_color: [f32; 4],
    pub(crate) params: [f32; 4],
}

/// Push constants de bloom en 1/4 de resolución (16 bytes <= 128 B).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct BloomPush {
    pub(crate) texel_and_thresh: [f32; 4],
}

/// Push constants de post-procesado (48 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct PostPush {
    pub(crate) params0: [f32; 4],
    pub(crate) flags: [f32; 4],
    pub(crate) screen_size: [f32; 4],
}

/// Push constants 2D de interfaz (32 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct UiPush {
    pub(crate) rect: [f32; 4],
    pub(crate) tint: [f32; 4],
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
    pub(crate) memory: vk::DeviceMemory,
    pub(crate) view: vk::ImageView,
    pub(crate) desc_set: vk::DescriptorSet,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

#[cfg(target_os = "android")]
pub(crate) struct GpuPrimitive {
    pub(crate) vertex_buffer: vk::Buffer,
    pub(crate) vertex_memory: vk::DeviceMemory,
    pub(crate) index_buffer: vk::Buffer,
    pub(crate) index_memory: vk::DeviceMemory,
    pub(crate) index_count: u32,
    pub(crate) texture_idx: Option<usize>,
    pub(crate) base_color: [f32; 4],
    pub(crate) metallic: f32,
    pub(crate) roughness: f32,
    pub(crate) emissive_strength: f32,
}

#[cfg(target_os = "android")]
pub(crate) struct GpuModel {
    pub(crate) primitives: Vec<GpuPrimitive>,
    pub(crate) textures: Vec<GpuTexture>,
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
    pub city: Option<LoadedModel>,
}

