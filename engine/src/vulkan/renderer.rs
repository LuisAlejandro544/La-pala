//! Renderizador modular estricto **Vulkan 1.1** para Android 64 bits (`arm64-v8a`):
//! - Pase 1 (offscreen, escalado por calidad gráfica PATATA..MAX): dibuja la casa de 2 pisos
//!   (`house.glb`), 3 puertas animadas (`bedroom`, `front`, `patio`), caja cerrada/abierta y pala
//!   con hasta 12 luces dinámicas (interruptores reales + linterna focal + ambiente 3:33 AM).
//! - Pase 2 (swapchain nativo): aplica post-procesado real Vulkan 1.1 (filtro base fijo
//!   "Terror 3:33" + extras opcionales VHS, Bloom, Visión Nocturna, Contraste cine/nitidez)
//!   y superpone la interfaz 2D nítida (Lua 5.5.1 + SVG 2 con proporción corregida sin estiramiento).

#[cfg(target_os = "android")]
use crate::assets::{DecodedImage, LoadedModel, Vertex};
#[cfg(target_os = "android")]
use crate::game::{GameSimulation, InteractTarget, ScreenId, StoryStage, screen_lua_name};
#[cfg(target_os = "android")]
use crate::lua_ui::{LuaUiRuntime, UiKind, normalize_asset_key};
#[cfg(target_os = "android")]
use crate::vulkan::device::VulkanContext;
#[cfg(target_os = "android")]
use crate::vulkan::font::rasterize_text_wrapped;
#[cfg(target_os = "android")]
use ash::vk;
#[cfg(target_os = "android")]
use glam::{Mat4, Vec3, Vec4};
#[cfg(target_os = "android")]
use std::collections::HashMap;
#[cfg(target_os = "android")]
use std::ffi::CString;

#[cfg(target_os = "android")]
const MESH_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mesh.vert.spv"));
#[cfg(target_os = "android")]
const MESH_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mesh.frag.spv"));
#[cfg(target_os = "android")]
const BLOOM_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bloom.frag.spv"));
#[cfg(target_os = "android")]
const POST_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/post.vert.spv"));
#[cfg(target_os = "android")]
const POST_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/post.frag.spv"));
#[cfg(target_os = "android")]
const UI_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui.vert.spv"));
#[cfg(target_os = "android")]
const UI_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui.frag.spv"));

#[cfg(target_os = "android")]
const FRAMES_IN_FLIGHT: usize = 2;

/// Uniforme std140 compartido con `mesh.vert` y `mesh.frag` (512 bytes exactos).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct SceneUniform {
    view_proj: [[f32; 4]; 4],
    cam_pos: [f32; 4],
    cam_dir: [f32; 4],
    fog_params: [f32; 4],
    render_flags: [f32; 4],
    light_pos: [[f32; 4]; 12],
    light_col: [[f32; 4]; 12],
}

/// Push constants 3D (96 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct ObjectPush {
    model: [[f32; 4]; 4],
    base_color: [f32; 4],
    params: [f32; 4],
}

/// Push constants de bloom en 1/4 de resolución (16 bytes <= 128 B).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct BloomPush {
    texel_and_thresh: [f32; 4],
}

/// Push constants de post-procesado (48 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct PostPush {
    params0: [f32; 4],
    flags: [f32; 4],
    screen_size: [f32; 4],
}

/// Push constants 2D de interfaz (32 bytes <= 128 B garantizados por Vulkan 1.1).
#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct UiPush {
    rect: [f32; 4],
    tint: [f32; 4],
}

#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct UiVertex {
    pos: [f32; 2],
    uv: [f32; 2],
}

#[cfg(target_os = "android")]
struct GpuTexture {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    desc_set: vk::DescriptorSet,
    width: u32,
    height: u32,
}

#[cfg(target_os = "android")]
struct GpuPrimitive {
    vertex_buffer: vk::Buffer,
    vertex_memory: vk::DeviceMemory,
    index_buffer: vk::Buffer,
    index_memory: vk::DeviceMemory,
    index_count: u32,
    texture_idx: Option<usize>,
    base_color: [f32; 4],
    metallic: f32,
    roughness: f32,
    emissive_strength: f32,
}

#[cfg(target_os = "android")]
struct GpuModel {
    primitives: Vec<GpuPrimitive>,
    textures: Vec<GpuTexture>,
}

#[cfg(target_os = "android")]
struct OffscreenTarget {
    color_image: vk::Image,
    color_memory: vk::DeviceMemory,
    color_view: vk::ImageView,
    depth_image: vk::Image,
    depth_memory: vk::DeviceMemory,
    depth_view: vk::ImageView,
    framebuffer: vk::Framebuffer,
    extent: vk::Extent2D,
}

#[cfg(target_os = "android")]
struct BloomTarget {
    color_image: vk::Image,
    color_memory: vk::DeviceMemory,
    color_view: vk::ImageView,
    framebuffer: vk::Framebuffer,
    extent: vk::Extent2D,
}

#[cfg(target_os = "android")]
#[derive(Default)]
pub struct SceneModels {
    pub house: Option<LoadedModel>,
    pub door_bedroom: Option<LoadedModel>,
    pub door_front: Option<LoadedModel>,
    pub door_patio: Option<LoadedModel>,
    pub door_wardrobe: Option<LoadedModel>,
    pub box_closed: Option<LoadedModel>,
    pub box_open: Option<LoadedModel>,
    pub spade: Option<LoadedModel>,
    pub phone: Option<LoadedModel>,
    pub job_app: Option<LoadedModel>,
}

#[cfg(target_os = "android")]
pub struct VulkanRenderer {
    pub ctx: VulkanContext,
    pipeline_cache: vk::PipelineCache,
    descriptor_pool: vk::DescriptorPool,
    scene_set_layout: vk::DescriptorSetLayout,
    tex_set_layout: vk::DescriptorSetLayout,
    offscreen_render_pass: vk::RenderPass,
    offscreen: OffscreenTarget,
    offscreen_color_set: vk::DescriptorSet,
    bloom_render_pass: vk::RenderPass,
    bloom_target: BloomTarget,
    bloom_color_set: vk::DescriptorSet,
    last_render_scale: f32,
    mesh_pipeline_layout: vk::PipelineLayout,
    mesh_pipeline: vk::Pipeline,
    bloom_pipeline_layout: vk::PipelineLayout,
    bloom_pipeline: vk::Pipeline,
    post_pipeline_layout: vk::PipelineLayout,
    post_pipeline: vk::Pipeline,
    ui_pipeline_layout: vk::PipelineLayout,
    ui_pipeline: vk::Pipeline,
    sampler_repeat: vk::Sampler,
    sampler_clamp: vk::Sampler,
    scene_buffers: [vk::Buffer; FRAMES_IN_FLIGHT],
    scene_memories: [vk::DeviceMemory; FRAMES_IN_FLIGHT],
    scene_ptrs: [*mut std::ffi::c_void; FRAMES_IN_FLIGHT],
    scene_sets: [vk::DescriptorSet; FRAMES_IN_FLIGHT],
    ui_vb: vk::Buffer,
    ui_vb_mem: vk::DeviceMemory,
    ui_ib: vk::Buffer,
    ui_ib_mem: vk::DeviceMemory,
    white_tex: GpuTexture,
    house: Option<GpuModel>,
    door_bedroom: Option<GpuModel>,
    door_front: Option<GpuModel>,
    door_patio: Option<GpuModel>,
    door_wardrobe: Option<GpuModel>,
    box_closed: Option<GpuModel>,
    box_open: Option<GpuModel>,
    spade: Option<GpuModel>,
    phone: Option<GpuModel>,
    job_app: Option<GpuModel>,
    svg_textures: HashMap<String, GpuTexture>,
    text_cache: HashMap<String, (GpuTexture, usize)>,
    dialogue_desc_sets: [vk::DescriptorSet; FRAMES_IN_FLIGHT],
    dialogue_tex: [Option<(String, GpuTexture, usize)>; FRAMES_IN_FLIGHT],
    command_buffers: [vk::CommandBuffer; FRAMES_IN_FLIGHT],
    image_available: [vk::Semaphore; FRAMES_IN_FLIGHT],
    in_flight_fences: [vk::Fence; FRAMES_IN_FLIGHT],
    render_finished: Vec<vk::Semaphore>,
    current_frame: usize,
    needs_recreate: bool,
    pending_extent: (u32, u32),
}

#[cfg(target_os = "android")]
impl VulkanRenderer {
    pub fn new(
        ctx: VulkanContext,
        models: &SceneModels,
        ui: &LuaUiRuntime,
    ) -> Result<Self, String> {
        if MESH_VERT_SPV.is_empty()
            || MESH_FRAG_SPV.is_empty()
            || BLOOM_FRAG_SPV.is_empty()
            || POST_VERT_SPV.is_empty()
            || POST_FRAG_SPV.is_empty()
            || UI_VERT_SPV.is_empty()
            || UI_FRAG_SPV.is_empty()
        {
            return Err("Shaders SPIR-V Vulkan 1.1 vacíos; verifica glslc en el build.".to_string());
        }

        let dev = &ctx.device;

        // Descriptor layouts
        let scene_binding = vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT);
        let scene_set_layout = unsafe {
            dev.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default()
                    .bindings(std::slice::from_ref(&scene_binding)),
                None,
            )
        }
        .map_err(|e| format!("Error creando scene_set_layout: {e}"))?;

        let tex_binding = vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT);
        let tex_set_layout = unsafe {
            dev.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default()
                    .bindings(std::slice::from_ref(&tex_binding)),
                None,
            )
        }
        .map_err(|e| format!("Error creando tex_set_layout: {e}"))?;

        // Pool de descriptores para escena 3D, texturas, bloom en 1/4 res, SVGs y texto
        let pool_sizes = [
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_BUFFER,
                descriptor_count: 8,
            },
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                descriptor_count: 416,
            },
        ];
        let descriptor_pool = unsafe {
            dev.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .pool_sizes(&pool_sizes)
                    .max_sets(424),
                None,
            )
        }
        .map_err(|e| format!("Error creando descriptor pool: {e}"))?;

        let pipeline_cache = unsafe {
            dev.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default(), None)
        }
        .unwrap_or(vk::PipelineCache::null());

        let sampler_repeat = create_sampler(dev, vk::SamplerAddressMode::REPEAT)?;
        let sampler_clamp = create_sampler(dev, vk::SamplerAddressMode::CLAMP_TO_EDGE)?;

        // Render pass y target offscreen para el pase 3D con resolución escalable
        let offscreen_render_pass = create_offscreen_render_pass(dev, ctx.swapchain.depth_format)?;
        let initial_scale = 0.72_f32; // Preset MEDIO optimizado por defecto
        let off_extent = calc_offscreen_extent(ctx.swapchain.extent, initial_scale);
        let offscreen = create_offscreen_target(&ctx, offscreen_render_pass, off_extent)?;

        // Render pass y target de bloom en 1/4 de resolución (ultra-ligero para GPUs TBDR)
        let bloom_render_pass = create_bloom_render_pass(dev)?;
        let bloom_extent = calc_bloom_extent(off_extent);
        let bloom_target = create_bloom_target(&ctx, bloom_render_pass, bloom_extent)?;

        let tex_pair_layouts = [tex_set_layout, tex_set_layout];
        let off_sets = unsafe {
            dev.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(descriptor_pool)
                    .set_layouts(&tex_pair_layouts),
            )
        }
        .map_err(|e| format!("Error asignando descriptores offscreen/bloom: {e}"))?;
        let offscreen_color_set = off_sets[0];
        let bloom_color_set = off_sets[1];
        update_texture_descriptor(dev, offscreen_color_set, sampler_clamp, offscreen.color_view);
        update_texture_descriptor(dev, bloom_color_set, sampler_clamp, bloom_target.color_view);

        // Pipeline layouts (96B 3D, 16B Bloom, 48B Post, 32B UI — todos <= 128B Vulkan 1.1)
        let mesh_push_range = vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
            offset: 0,
            size: std::mem::size_of::<ObjectPush>() as u32,
        };
        let mesh_layouts = [scene_set_layout, tex_set_layout];
        let mesh_pipeline_layout = unsafe {
            dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&mesh_layouts)
                    .push_constant_ranges(std::slice::from_ref(&mesh_push_range)),
                None,
            )
        }
        .map_err(|e| format!("Error creando mesh_pipeline_layout: {e}"))?;

        let bloom_push_range = vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::FRAGMENT,
            offset: 0,
            size: std::mem::size_of::<BloomPush>() as u32,
        };
        let bloom_pipeline_layout = unsafe {
            dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(std::slice::from_ref(&tex_set_layout))
                    .push_constant_ranges(std::slice::from_ref(&bloom_push_range)),
                None,
            )
        }
        .map_err(|e| format!("Error creando bloom_pipeline_layout: {e}"))?;

        let post_push_range = vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::FRAGMENT,
            offset: 0,
            size: std::mem::size_of::<PostPush>() as u32,
        };
        let post_layouts = [tex_set_layout, tex_set_layout];
        let post_pipeline_layout = unsafe {
            dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&post_layouts)
                    .push_constant_ranges(std::slice::from_ref(&post_push_range)),
                None,
            )
        }
        .map_err(|e| format!("Error creando post_pipeline_layout: {e}"))?;

        let ui_push_range = vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::VERTEX,
            offset: 0,
            size: std::mem::size_of::<UiPush>() as u32,
        };
        let ui_pipeline_layout = unsafe {
            dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(std::slice::from_ref(&tex_set_layout))
                    .push_constant_ranges(std::slice::from_ref(&ui_push_range)),
                None,
            )
        }
        .map_err(|e| format!("Error creando ui_pipeline_layout: {e}"))?;

        // Pipelines con PipelineCache compartido (3D -> offscreen, Bloom -> 1/4 res, Post+UI -> swapchain)
        let mesh_pipeline =
            create_mesh_pipeline(dev, offscreen_render_pass, mesh_pipeline_layout, pipeline_cache)?;
        let bloom_pipeline =
            create_bloom_pipeline(dev, bloom_render_pass, bloom_pipeline_layout, pipeline_cache)?;
        let post_pipeline =
            create_post_pipeline(dev, ctx.render_pass, post_pipeline_layout, pipeline_cache)?;
        let ui_pipeline =
            create_ui_pipeline(dev, ctx.render_pass, ui_pipeline_layout, pipeline_cache)?;

        // Scene UBOs (512 bytes cada uno)
        let ubo_size = std::mem::size_of::<SceneUniform>() as vk::DeviceSize;
        let (sb0, sm0) = ctx.create_buffer(
            ubo_size,
            vk::BufferUsageFlags::UNIFORM_BUFFER,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        let (sb1, sm1) = ctx.create_buffer(
            ubo_size,
            vk::BufferUsageFlags::UNIFORM_BUFFER,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        let scene_buffers = [sb0, sb1];
        let scene_memories = [sm0, sm1];
        let scene_ptrs = [
            unsafe {
                dev.map_memory(sm0, 0, ubo_size, vk::MemoryMapFlags::empty())
                    .map_err(|e| format!("Error mapeando UBO 0: {e}"))?
            },
            unsafe {
                dev.map_memory(sm1, 0, ubo_size, vk::MemoryMapFlags::empty())
                    .map_err(|e| format!("Error mapeando UBO 1: {e}"))?
            },
        ];

        let scene_layout_arr = [scene_set_layout, scene_set_layout];
        let scene_set_vec = unsafe {
            dev.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(descriptor_pool)
                    .set_layouts(&scene_layout_arr),
            )
        }
        .map_err(|e| format!("Error asignando descriptor sets de escena: {e}"))?;
        let scene_sets = [scene_set_vec[0], scene_set_vec[1]];

        for i in 0..FRAMES_IN_FLIGHT {
            let buf_info = vk::DescriptorBufferInfo {
                buffer: scene_buffers[i],
                offset: 0,
                range: ubo_size,
            };
            let write = vk::WriteDescriptorSet::default()
                .dst_set(scene_sets[i])
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                .buffer_info(std::slice::from_ref(&buf_info));
            unsafe {
                dev.update_descriptor_sets(&[write], &[]);
            }
        }

        // Quad 2D unitario [0..1] x [0..1] para UI SVG/paneles/texto
        let quad_verts: [UiVertex; 4] = [
            UiVertex { pos: [0.0, 0.0], uv: [0.0, 0.0] },
            UiVertex { pos: [1.0, 0.0], uv: [1.0, 0.0] },
            UiVertex { pos: [1.0, 1.0], uv: [1.0, 1.0] },
            UiVertex { pos: [0.0, 1.0], uv: [0.0, 1.0] },
        ];
        let quad_idx: [u32; 6] = [0, 1, 2, 0, 2, 3];
        let (ui_vb, ui_vb_mem) = upload_buffer_data(
            &ctx,
            as_bytes(&quad_verts),
            vk::BufferUsageFlags::VERTEX_BUFFER,
        )?;
        let (ui_ib, ui_ib_mem) = upload_buffer_data(
            &ctx,
            as_bytes(&quad_idx),
            vk::BufferUsageFlags::INDEX_BUFFER,
        )?;

        let white_img = DecodedImage {
            width: 1,
            height: 1,
            pixels: vec![255, 255, 255, 255],
        };
        let white_tex = upload_texture(
            &ctx,
            descriptor_pool,
            tex_set_layout,
            sampler_clamp,
            &white_img,
            vk::Format::R8G8B8A8_UNORM,
            false,
        )?;

        // Slots persistentes de descriptor para el diálogo máquina de escribir (cero fugas de pool)
        let dlg_set_vec = unsafe {
            dev.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(descriptor_pool)
                    .set_layouts(&tex_pair_layouts),
            )
        }
        .map_err(|e| format!("Error asignando descriptores de diálogo: {e}"))?;
        let dialogue_desc_sets = [dlg_set_vec[0], dlg_set_vec[1]];
        update_texture_descriptor(dev, dialogue_desc_sets[0], sampler_clamp, white_tex.view);
        update_texture_descriptor(dev, dialogue_desc_sets[1], sampler_clamp, white_tex.view);

        // Sube los 10 modelos .glb con texturas SRGB hardware y mipmaps GPU (mayor cache hit rate)
        let house = models
            .house
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let door_bedroom = models
            .door_bedroom
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let door_front = models
            .door_front
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let door_patio = models
            .door_patio
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let door_wardrobe = models
            .door_wardrobe
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let box_closed = models
            .box_closed
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let box_open = models
            .box_open
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let spade = models
            .spade
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let phone = models
            .phone
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_clamp, m).ok());
        let job_app = models
            .job_app
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_clamp, m).ok());

        // Sube texturas SVG 2 rasterizadas por resvg (UNORM sin mipmaps para máxima nitidez 2D)
        let mut svg_textures = HashMap::new();
        for (k, img) in &ui.svg_textures {
            let decoded = DecodedImage {
                width: img.width,
                height: img.height,
                pixels: img.pixels.clone(),
            };
            match upload_texture(
                &ctx,
                descriptor_pool,
                tex_set_layout,
                sampler_clamp,
                &decoded,
                vk::Format::R8G8B8A8_UNORM,
                false,
            ) {
                Ok(tex) => {
                    svg_textures.insert(k.clone(), tex);
                }
                Err(err) => {
                    log::warn!("No se pudo subir SVG {k} a GPU: {err}");
                }
            }
        }

        let cb_vec = unsafe {
            dev.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(ctx.command_pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(FRAMES_IN_FLIGHT as u32),
            )
        }
        .map_err(|e| format!("Error asignando command buffers: {e}"))?;
        let command_buffers = [cb_vec[0], cb_vec[1]];

        let sem_info = vk::SemaphoreCreateInfo::default();
        let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let image_available = [
            unsafe { dev.create_semaphore(&sem_info, None) }
                .map_err(|e| format!("Error creando semáforo: {e}"))?,
            unsafe { dev.create_semaphore(&sem_info, None) }
                .map_err(|e| format!("Error creando semáforo: {e}"))?,
        ];
        let in_flight_fences = [
            unsafe { dev.create_fence(&fence_info, None) }
                .map_err(|e| format!("Error creando fence: {e}"))?,
            unsafe { dev.create_fence(&fence_info, None) }
                .map_err(|e| format!("Error creando fence: {e}"))?,
        ];
        let mut render_finished = Vec::with_capacity(ctx.swapchain.images.len());
        for _ in 0..ctx.swapchain.images.len() {
            render_finished.push(
                unsafe { dev.create_semaphore(&sem_info, None) }
                    .map_err(|e| format!("Error creando semáforo present: {e}"))?,
            );
        }

        let pending_extent = (ctx.swapchain.extent.width, ctx.swapchain.extent.height);

        Ok(Self {
            ctx,
            pipeline_cache,
            descriptor_pool,
            scene_set_layout,
            tex_set_layout,
            offscreen_render_pass,
            offscreen,
            offscreen_color_set,
            bloom_render_pass,
            bloom_target,
            bloom_color_set,
            last_render_scale: initial_scale,
            mesh_pipeline_layout,
            mesh_pipeline,
            bloom_pipeline_layout,
            bloom_pipeline,
            post_pipeline_layout,
            post_pipeline,
            ui_pipeline_layout,
            ui_pipeline,
            sampler_repeat,
            sampler_clamp,
            scene_buffers,
            scene_memories,
            scene_ptrs,
            scene_sets,
            ui_vb,
            ui_vb_mem,
            ui_ib,
            ui_ib_mem,
            white_tex,
            house,
            door_bedroom,
            door_front,
            door_patio,
            door_wardrobe,
            box_closed,
            box_open,
            spade,
            phone,
            job_app,
            svg_textures,
            text_cache: HashMap::new(),
            dialogue_desc_sets,
            dialogue_tex: [None, None],
            command_buffers,
            image_available,
            in_flight_fences,
            render_finished,
            current_frame: 0,
            needs_recreate: false,
            pending_extent,
        })
    }

    pub fn notify_resized(&mut self, width: u32, height: u32) {
        self.pending_extent = (width, height);
        self.needs_recreate = true;
    }

    pub fn viewport_size(&self) -> (f32, f32) {
        (
            self.ctx.swapchain.extent.width.max(1) as f32,
            self.ctx.swapchain.extent.height.max(1) as f32,
        )
    }

    fn recreate_offscreen(&mut self, scale: f32) -> Result<(), String> {
        unsafe {
            let _ = self.ctx.device.device_wait_idle();
        }
        let next_extent = calc_offscreen_extent(self.ctx.swapchain.extent, scale);
        let new_target = create_offscreen_target(&self.ctx, self.offscreen_render_pass, next_extent)?;
        let old = std::mem::replace(&mut self.offscreen, new_target);
        unsafe {
            destroy_offscreen_target(&self.ctx.device, &old);
        }
        update_texture_descriptor(
            &self.ctx.device,
            self.offscreen_color_set,
            self.sampler_clamp,
            self.offscreen.color_view,
        );

        let next_bloom_ext = calc_bloom_extent(next_extent);
        let new_bloom = create_bloom_target(&self.ctx, self.bloom_render_pass, next_bloom_ext)?;
        let old_bloom = std::mem::replace(&mut self.bloom_target, new_bloom);
        unsafe {
            destroy_bloom_target(&self.ctx.device, &old_bloom);
        }
        update_texture_descriptor(
            &self.ctx.device,
            self.bloom_color_set,
            self.sampler_clamp,
            self.bloom_target.color_view,
        );

        self.last_render_scale = scale;
        Ok(())
    }

    fn recreate_swapchain_and_sync(&mut self, scale: f32) -> Result<(), String> {
        let (w, h) = self.pending_extent;
        self.ctx.recreate_swapchain(w, h)?;
        unsafe {
            for sem in self.render_finished.drain(..) {
                self.ctx.device.destroy_semaphore(sem, None);
            }
        }
        let sem_info = vk::SemaphoreCreateInfo::default();
        for _ in 0..self.ctx.swapchain.images.len() {
            let sem = unsafe { self.ctx.device.create_semaphore(&sem_info, None) }
                .map_err(|e| format!("Error recreando semáforo present: {e}"))?;
            self.render_finished.push(sem);
        }
        self.recreate_offscreen(scale)?;
        self.needs_recreate = false;
        Ok(())
    }

    fn ensure_text_texture(&mut self, text: &str, wrap_chars: usize) {
        if text.is_empty() {
            return;
        }
        let key = text_cache_key(text, wrap_chars);
        if self.text_cache.contains_key(&key) {
            return;
        }
        if self.text_cache.len() >= 96 {
            return;
        }
        // Escala 3x para letras nítidas y grandes en pantallas móviles de alta densidad
        let (img, line_count) = rasterize_text_wrapped(text, 3, wrap_chars);
        let decoded = DecodedImage {
            width: img.width,
            height: img.height,
            pixels: img.pixels,
        };
        if let Ok(tex) = upload_texture(
            &self.ctx,
            self.descriptor_pool,
            self.tex_set_layout,
            self.sampler_clamp,
            &decoded,
            vk::Format::R8G8B8A8_UNORM,
            false,
        ) {
            self.text_cache.insert(key, (tex, line_count));
        }
    }

    fn sync_dialogue_texture(&mut self, frame: usize, sim: &GameSimulation, ui: &LuaUiRuntime) {
        let want = if sim.screen == ScreenId::Hud && sim.is_visible(Some("has_dialogue")) {
            resolve_dialogue_text(sim, ui)
        } else {
            None
        };
        let same = match (&self.dialogue_tex[frame], &want) {
            (Some((cur, _, _)), Some(next)) => cur == next,
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        if let Some((_, old_tex, _)) = self.dialogue_tex[frame].take() {
            unsafe {
                destroy_texture(&self.ctx.device, &old_tex);
            }
        }
        if let Some(text) = want {
            let (img, line_count) = rasterize_text_wrapped(&text, 3, element_wrap_chars("subtitle_txt"));
            let decoded = DecodedImage {
                width: img.width,
                height: img.height,
                pixels: img.pixels,
            };
            if let Ok(tex) = upload_texture_with_set(
                &self.ctx,
                self.dialogue_desc_sets[frame],
                self.sampler_clamp,
                &decoded,
                vk::Format::R8G8B8A8_UNORM,
                false,
            ) {
                self.dialogue_tex[frame] = Some((text, tex, line_count));
            }
        }
    }

    pub fn render_frame(&mut self, sim: &GameSimulation, ui: &LuaUiRuntime) -> Result<(), String> {
        self.ctx.verify_alive()?;
        let target_scale = sim.quality.render_scale();
        if self.needs_recreate {
            self.recreate_swapchain_and_sync(target_scale)?;
        } else if (target_scale - self.last_render_scale).abs() > 0.01 {
            self.recreate_offscreen(target_scale)?;
        }

        // Pre-genera texturas de texto estáticas (los subtítulos máquina de escribir usan su propio slot)
        let scr_name = screen_lua_name(sim.screen);
        let mut needed_texts: Vec<(String, usize)> = Vec::new();
        if let Some(scr) = ui.screens.get(scr_name) {
            for el in &scr.elements {
                if !sim.is_visible(el.visible_if.as_deref()) {
                    continue;
                }
                if el.id == "subtitle_txt" {
                    continue;
                }
                if el.id == "logo" {
                    needed_texts.push(("EL GOLPE".to_string(), DEFAULT_TEXT_WRAP));
                    needed_texts.push(("DE LA PALA".to_string(), DEFAULT_TEXT_WRAP));
                }
                if let Some(t) = resolve_element_text(el, sim, ui) {
                    needed_texts.push((t, element_wrap_chars(&el.id)));
                }
            }
        }
        for (t, wrap) in needed_texts {
            self.ensure_text_texture(&t, wrap);
        }

        let frame = self.current_frame;
        let fence = self.in_flight_fences[frame];
        unsafe {
            self.ctx
                .device
                .wait_for_fences(&[fence], true, u64::MAX)
                .map_err(|e| format!("Error esperando fence: {e}"))?;
        }

        // Actualiza el prefijo visible del diálogo solo cuando la GPU terminó con este slot
        self.sync_dialogue_texture(frame, sim, ui);

        let acquire = unsafe {
            self.ctx.swapchain_loader.acquire_next_image(
                self.ctx.swapchain.handle,
                u64::MAX,
                self.image_available[frame],
                vk::Fence::null(),
            )
        };

        let image_index = match acquire {
            Ok((idx, suboptimal)) => {
                if suboptimal {
                    self.needs_recreate = true;
                }
                idx
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.needs_recreate = true;
                return Ok(());
            }
            Err(e) => return Err(format!("Error en acquire_next_image: {e}")),
        };

        let dev = &self.ctx.device;
        unsafe {
            dev.reset_fences(&[fence])
                .map_err(|e| format!("Error reseteando fence: {e}"))?;
        }

        let extent = self.ctx.swapchain.extent;
        let off_extent = self.offscreen.extent;
        let aspect = (extent.width.max(1) as f32) / (extent.height.max(1) as f32);
        let (eye, target, cam_yaw_rad, cam_pitch_rad) = compute_camera(sim);
        let cam_forward = (target - eye).normalize_or_zero();
        let zoom_in = if sim.story.stage == StoryStage::SpadeShock && sim.spade_zoom_timer > 0.0 {
            let progress = (1.0 - sim.spade_zoom_timer / 2.4).clamp(0.0, 1.0);
            let curve = if progress < 0.6 {
                progress / 0.6
            } else {
                1.0 - ((progress - 0.6) / 0.4) * 0.45
            };
            curve * 24.0
        } else {
            0.0
        };
        let sprint_fov = if sim.running { 4.5 } else { 0.0 };
        let fov_deg = (64.0 + sim.camera_fov_boost + sprint_fov - zoom_in).clamp(36.0, 80.0);
        let view = look_at_rh(eye, target, Vec3::Y);
        // z_near=0.14 / z_far=38.0 mejora precisión de profundidad y early-Z en interiores
        let proj = perspective_vk(fov_deg.to_radians(), aspect, 0.14, 38.0);
        let view_proj = proj * view;

        let (light_pos, light_col, active_lights) = pack_scene_lights(sim, eye);
        let effective_lights = active_lights.min(sim.quality.max_lights() as usize);

        let ubo = SceneUniform {
            view_proj: view_proj.to_cols_array_2d(),
            cam_pos: [eye.x, eye.y, eye.z, 1.0],
            cam_dir: [cam_forward.x, cam_forward.y, cam_forward.z, 0.0],
            fog_params: [0.015, 0.020, 0.036, 0.068],
            render_flags: [
                effective_lights as f32,
                sim.quality.shader_level(),
                sim.time_sec,
                if sim.flashlight_on && sim.flashlight_available { 1.0 } else { 0.0 },
            ],
            light_pos,
            light_col,
        };
        unsafe {
            std::ptr::copy_nonoverlapping(
                &ubo,
                self.scene_ptrs[frame] as *mut SceneUniform,
                1,
            );
        }

        let cb = self.command_buffers[frame];
        unsafe {
            dev.reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())
                .map_err(|e| format!("Error reseteando command buffer: {e}"))?;
            dev.begin_command_buffer(cb, &vk::CommandBufferBeginInfo::default())
                .map_err(|e| format!("Error iniciando command buffer: {e}"))?;

            let clear_3d = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: [0.012, 0.016, 0.030, 1.0],
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                },
            ];

            // === PASE 1: ESCENA 3D OFFSCREEN (escalada por PATATA..MAX) ===
            let rp_off = vk::RenderPassBeginInfo::default()
                .render_pass(self.offscreen_render_pass)
                .framebuffer(self.offscreen.framebuffer)
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: off_extent,
                })
                .clear_values(&clear_3d);
            dev.cmd_begin_render_pass(cb, &rp_off, vk::SubpassContents::INLINE);

            let vp_off = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: off_extent.width as f32,
                height: off_extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let sc_off = vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: off_extent,
            };
            dev.cmd_set_viewport(cb, 0, &[vp_off]);
            dev.cmd_set_scissor(cb, 0, &[sc_off]);

            dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.mesh_pipeline);
            dev.cmd_bind_descriptor_sets(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.mesh_pipeline_layout,
                0,
                &[self.scene_sets[frame]],
                &[],
            );

            if let Some(house) = &self.house {
                self.draw_model(cb, house, Mat4::IDENTITY);
            }

            let (bed_hinge, front_hinge, patio_hinge, porch_pos, porch_yaw, drop_pos, spade_spec) =
                if let Some(m) = &sim.manifest {
                    let p_hinge = m
                        .doors
                        .patio
                        .as_ref()
                        .map(|d| Vec3::from_array(d.hinge))
                        .unwrap_or(Vec3::new(-2.90, 0.0, -3.40));
                    (
                        Vec3::from_array(m.doors.bedroom.hinge),
                        Vec3::from_array(m.doors.front.hinge),
                        p_hinge,
                        Vec3::from_array(m.props.box_porch.position),
                        m.props.box_porch.yaw_deg,
                        Vec3::from_array(m.props.kitchen_drop_spot.position),
                        (
                            Vec3::from_array(m.props.spade_reveal.position),
                            m.props.spade_reveal.pitch_deg,
                            m.props.spade_reveal.yaw_deg,
                            m.props.spade_reveal.roll_deg,
                        ),
                    )
                } else {
                    (
                        Vec3::new(1.0, 3.0, 1.55),
                        Vec3::new(0.34, 0.0, 4.60),
                        Vec3::new(-2.90, 0.0, -3.40),
                        Vec3::new(0.80, 0.016, 5.22),
                        12.0,
                        Vec3::new(1.55, 0.885, -1.15),
                        (Vec3::new(1.55, 1.00, -1.15), -38.0, -135.0, -14.0),
                    )
                };

            if let Some(d_bed) = &self.door_bedroom {
                if in_front_or_close(eye, cam_forward, bed_hinge + Vec3::new(0.0, 1.0, 0.45), 2.5) {
                    let m = Mat4::from_translation(bed_hinge)
                        * Mat4::from_rotation_y(sim.bedroom_door_yaw_deg.to_radians());
                    self.draw_model(cb, d_bed, m);
                }
            }
            if let Some(d_front) = &self.door_front {
                if in_front_or_close(eye, cam_forward, front_hinge + Vec3::new(0.45, 1.0, 0.0), 2.5) {
                    let m = Mat4::from_translation(front_hinge)
                        * Mat4::from_rotation_y(sim.front_door_yaw_deg.to_radians());
                    self.draw_model(cb, d_front, m);
                }
            }
            if let Some(d_patio) = &self.door_patio {
                if in_front_or_close(eye, cam_forward, patio_hinge + Vec3::new(0.45, 1.0, 0.0), 2.5) {
                    let m = Mat4::from_translation(patio_hinge)
                        * Mat4::from_rotation_y(sim.patio_door_yaw_deg.to_radians());
                    self.draw_model(cb, d_patio, m);
                }
            }
            if let (Some(d_ward), Some(man)) = (&self.door_wardrobe, &sim.manifest) {
                for (idx, w) in man.props.wardrobes.iter().enumerate() {
                    let center = Vec3::from_array(w.position);
                    if !in_front_or_close(eye, cam_forward, center, 2.5) {
                        continue;
                    }
                    let t = sim.wardrobe_anim.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    let l_yaw = w.left_closed_yaw_deg + (w.left_open_yaw_deg - w.left_closed_yaw_deg) * t;
                    let r_yaw = w.right_closed_yaw_deg + (w.right_open_yaw_deg - w.right_closed_yaw_deg) * t;
                    let lm = Mat4::from_translation(Vec3::from_array(w.left_hinge))
                        * Mat4::from_rotation_y(l_yaw.to_radians());
                    let rm = Mat4::from_translation(Vec3::from_array(w.right_hinge))
                        * Mat4::from_rotation_y(r_yaw.to_radians());
                    self.draw_model(cb, d_ward, lm);
                    self.draw_model(cb, d_ward, rm);
                }
            }

            // Caja cerrada / abierta + pala en la isla de la cocina
            match sim.story.stage {
                StoryStage::WakeUpKnock | StoryStage::OpenFrontDoor | StoryStage::PickupBox => {
                    if let Some(bc) = &self.box_closed {
                        if in_front_or_close(eye, cam_forward, porch_pos, 2.0) {
                            let m = Mat4::from_translation(porch_pos)
                                * Mat4::from_rotation_y(porch_yaw.to_radians());
                            self.draw_model(cb, bc, m);
                        }
                    }
                }
                StoryStage::GoToKitchen => {
                    if let Some(bc) = &self.box_closed {
                        let bob = (sim.time_sec * 6.0).sin() * 0.015 * sim.move_input.length();
                        let forward = Vec3::new(
                            cam_yaw_rad.sin() * cam_pitch_rad.cos(),
                            cam_pitch_rad.sin(),
                            cam_yaw_rad.cos() * cam_pitch_rad.cos(),
                        );
                        let held_pos = eye + forward * 0.62 - Vec3::Y * (0.28 - bob);
                        let m = Mat4::from_translation(held_pos)
                            * Mat4::from_rotation_y(cam_yaw_rad + std::f32::consts::PI)
                            * Mat4::from_scale(Vec3::splat(0.72));
                        self.draw_model(cb, bc, m);
                    }
                }
                StoryStage::OpenBoxReveal => {
                    if let Some(bc) = &self.box_closed {
                        let m = Mat4::from_translation(drop_pos)
                            * Mat4::from_rotation_y(-18.0_f32.to_radians());
                        self.draw_model(cb, bc, m);
                    }
                }
                StoryStage::SpadeShock
                | StoryStage::PhoneRinging
                | StoryStage::HangUpCall
                | StoryStage::CloseFrontDoor
                | StoryStage::DoorCloseCutscene
                | StoryStage::EscapeWindow
                | StoryStage::CaughtByShovels
                | StoryStage::CaughtByJob
                | StoryStage::Escaped
                | StoryStage::FreeRoam => {
                    if let Some(bo) = &self.box_open {
                        let m = Mat4::from_translation(drop_pos)
                            * Mat4::from_rotation_y(-18.0_f32.to_radians());
                        self.draw_model(cb, bo, m);
                    }
                    if let Some(sp) = &self.spade {
                        let ease = 1.0 - (1.0 - sim.spade_reveal_progress).powi(3);
                        let pos = spade_spec.0 + Vec3::Y * (ease * 0.16);
                        let m = Mat4::from_translation(pos)
                            * Mat4::from_rotation_y(spade_spec.2.to_radians())
                            * Mat4::from_rotation_x(spade_spec.1.to_radians())
                            * Mat4::from_rotation_z(spade_spec.3.to_radians());
                        self.draw_model(cb, sp, m);
                    }
                }
            }

            // Celular 3D azul cobalto: vibrando bajo la almohada o en mano con llamada entrante de La Pala
            if let Some(phone_model) = &self.phone {
                if sim.story.stage == StoryStage::PhoneRinging {
                    let base_pos = sim
                        .manifest
                        .as_ref()
                        .and_then(|m| m.props.phone_spot.as_ref())
                        .map(|p| Vec3::from_array(p.position))
                        .unwrap_or(crate::game::state::PHONE_SPOT_POS);
                    let vib = ((sim.time_sec * 42.0).sin() * 0.008)
                        * if (sim.time_sec * 1.4).sin() > 0.0 { 1.0 } else { 0.0 };
                    let m = Mat4::from_translation(base_pos + Vec3::new(vib, 0.01, -vib))
                        * Mat4::from_rotation_y(90.0_f32.to_radians())
                        * Mat4::from_rotation_x(-84.0_f32.to_radians())
                        * Mat4::from_scale(Vec3::splat(1.25));
                    self.draw_model(cb, phone_model, m);
                } else if sim.story.stage == StoryStage::HangUpCall {
                    let forward = Vec3::new(
                        cam_yaw_rad.sin() * cam_pitch_rad.cos(),
                        cam_pitch_rad.sin(),
                        cam_yaw_rad.cos() * cam_pitch_rad.cos(),
                    );
                    let held_pos = eye + forward * 0.36 - Vec3::Y * 0.03;
                    let vib = (sim.time_sec * 36.0).sin() * 0.003;
                    let m = Mat4::from_translation(held_pos + Vec3::new(vib, 0.0, 0.0))
                        * Mat4::from_rotation_y(cam_yaw_rad + std::f32::consts::PI)
                        * Mat4::from_rotation_x(-cam_pitch_rad * 0.85)
                        * Mat4::from_scale(Vec3::splat(1.45));
                    self.draw_model(cb, phone_model, m);
                }
            }

            // Horda de palas acercándose afuera e irrumpiendo si no cerraste la puerta principal
            if matches!(
                sim.story.stage,
                StoryStage::CloseFrontDoor
                    | StoryStage::DoorCloseCutscene
                    | StoryStage::EscapeWindow
                    | StoryStage::CaughtByShovels
            ) {
                if let Some(sp) = &self.spade {
                    let prog = sim.shovel_approach_progress.clamp(0.0, 1.0);
                    let breach = sim.story.stage == StoryStage::CaughtByShovels;
                    let default_horde: [([f32; 3], [f32; 3], f32); 4] = [
                        ([-0.25, 0.0, 9.2], [0.15, 0.0, 5.65], 180.0),
                        ([0.50, 0.0, 9.6], [0.75, 0.0, 5.45], 175.0),
                        ([1.20, 0.0, 9.1], [1.25, 0.0, 5.68], 185.0),
                        ([1.90, 0.0, 9.8], [1.75, 0.0, 5.90], 192.0),
                    ];
                    let inside_pos = |i: usize, p1: Vec3| -> Vec3 {
                        Vec3::new(0.45 + (i as f32 % 3.0) * 0.36, 0.0, 3.25 + (i as f32 * 0.28).min(0.95))
                            .lerp(p1, 0.12)
                    };
                    if let Some(m) = &sim.manifest {
                        if !m.props.shovel_horde.is_empty() {
                            for (i, entry) in m.props.shovel_horde.iter().enumerate() {
                                let p0 = Vec3::from_array(entry.start);
                                let p1 = Vec3::from_array(entry.end);
                                let base_pos = if breach { inside_pos(i, p1) } else { p0.lerp(p1, prog) };
                                let pos = base_pos
                                    + Vec3::Y * (0.04 + ((sim.time_sec * 5.2 + i as f32).sin().abs() * 0.14));
                                let sway = (sim.time_sec * 3.8 + i as f32 * 1.4).sin() * 0.08;
                                let mat = Mat4::from_translation(pos)
                                    * Mat4::from_rotation_y(entry.yaw_deg.to_radians())
                                    * Mat4::from_rotation_z(sway)
                                    * Mat4::from_scale(Vec3::splat(1.15));
                                self.draw_model(cb, sp, mat);
                            }
                        } else {
                            for (i, (s, e, yaw)) in default_horde.iter().enumerate() {
                                let p1 = Vec3::from_array(*e);
                                let base_pos = if breach { inside_pos(i, p1) } else { Vec3::from_array(*s).lerp(p1, prog) };
                                let pos = base_pos
                                    + Vec3::Y * (0.04 + ((sim.time_sec * 5.2 + i as f32).sin().abs() * 0.14));
                                let mat = Mat4::from_translation(pos)
                                    * Mat4::from_rotation_y(yaw.to_radians())
                                    * Mat4::from_scale(Vec3::splat(1.15));
                                self.draw_model(cb, sp, mat);
                            }
                        }
                    } else {
                        for (i, (s, e, yaw)) in default_horde.iter().enumerate() {
                            let p1 = Vec3::from_array(*e);
                            let base_pos = if breach { inside_pos(i, p1) } else { Vec3::from_array(*s).lerp(p1, prog) };
                            let pos = base_pos
                                + Vec3::Y * (0.04 + ((sim.time_sec * 5.2 + i as f32).sin().abs() * 0.14));
                            let mat = Mat4::from_translation(pos)
                                * Mat4::from_rotation_y(yaw.to_radians())
                                * Mat4::from_scale(Vec3::splat(1.15));
                            self.draw_model(cb, sp, mat);
                        }
                    }
                }
            }

            // PNG de la solicitud de empleo persiguiéndote en la oscuridad
            if sim.job_active {
                if let Some(job_model) = &self.job_app {
                    let dx = eye.x - sim.job_pos.x;
                    let dz = eye.z - sim.job_pos.z;
                    let face_yaw = dx.atan2(dz);
                    let bob = (sim.time_sec * 6.4).sin() * 0.08;
                    let tilt = (sim.time_sec * 4.5).cos() * 0.06;
                    let m = Mat4::from_translation(sim.job_pos + Vec3::Y * (1.10 + bob))
                        * Mat4::from_rotation_y(face_yaw)
                        * Mat4::from_rotation_z(tilt)
                        * Mat4::from_scale(Vec3::splat(1.12));
                    self.draw_model(cb, job_model, m);
                }
            }

            dev.cmd_end_render_pass(cb);

            // === PASE 1.5 (OPCIONAL): BLOOM EN 1/4 DE RESOLUCIÓN (ultra-barato en Mali/Adreno) ===
            let use_bloom = sim.filters.bloom && sim.quality.shader_level() >= 1.0;
            if use_bloom {
                let bloom_ext = self.bloom_target.extent;
                let rp_bloom = vk::RenderPassBeginInfo::default()
                    .render_pass(self.bloom_render_pass)
                    .framebuffer(self.bloom_target.framebuffer)
                    .render_area(vk::Rect2D {
                        offset: vk::Offset2D { x: 0, y: 0 },
                        extent: bloom_ext,
                    });
                dev.cmd_begin_render_pass(cb, &rp_bloom, vk::SubpassContents::INLINE);

                let vp_bloom = vk::Viewport {
                    x: 0.0,
                    y: 0.0,
                    width: bloom_ext.width as f32,
                    height: bloom_ext.height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                };
                let sc_bloom = vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: bloom_ext,
                };
                dev.cmd_set_viewport(cb, 0, &[vp_bloom]);
                dev.cmd_set_scissor(cb, 0, &[sc_bloom]);
                dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.bloom_pipeline);
                dev.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.bloom_pipeline_layout,
                    0,
                    &[self.offscreen_color_set],
                    &[],
                );
                let bloom_push = BloomPush {
                    texel_and_thresh: [
                        1.0 / (off_extent.width.max(1) as f32),
                        1.0 / (off_extent.height.max(1) as f32),
                        0.45,
                        0.43,
                    ],
                };
                dev.cmd_push_constants(
                    cb,
                    self.bloom_pipeline_layout,
                    vk::ShaderStageFlags::FRAGMENT,
                    0,
                    as_bytes(&[bloom_push]),
                );
                dev.cmd_draw(cb, 3, 1, 0, 0);
                dev.cmd_end_render_pass(cb);
            }

            // === PASE 2: POST-PROCESADO VULKAN 1.1 + UI 2D NÍTIDA EN RESOLUCIÓN NATIVA ===
            let clear_swap = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: [0.0, 0.0, 0.0, 1.0],
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                },
            ];
            let rp_swap = vk::RenderPassBeginInfo::default()
                .render_pass(self.ctx.render_pass)
                .framebuffer(self.ctx.swapchain.framebuffers[image_index as usize])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent,
                })
                .clear_values(&clear_swap);
            dev.cmd_begin_render_pass(cb, &rp_swap, vk::SubpassContents::INLINE);

            let vp_swap = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: extent.width as f32,
                height: extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let sc_swap = vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent,
            };
            dev.cmd_set_viewport(cb, 0, &[vp_swap]);
            dev.cmd_set_scissor(cb, 0, &[sc_swap]);

            // Post-procesado (Terror 3:33 fijo + bloom 1/4 res + extras opcionales)
            dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.post_pipeline);
            let bloom_desc = if use_bloom {
                self.bloom_color_set
            } else {
                self.white_tex.desc_set
            };
            dev.cmd_bind_descriptor_sets(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.post_pipeline_layout,
                0,
                &[self.offscreen_color_set, bloom_desc],
                &[],
            );
            let post_push = PostPush {
                params0: [sim.time_sec, sim.scare_flash, sim.quality.shader_level(), aspect],
                flags: [
                    if sim.filters.vhs { 1.0 } else { 0.0 },
                    if sim.filters.bloom { 1.0 } else { 0.0 },
                    if sim.filters.night_vision { 1.0 } else { 0.0 },
                    if sim.filters.cinematic { 1.0 } else { 0.0 },
                ],
                screen_size: [
                    1.0 / (off_extent.width.max(1) as f32),
                    1.0 / (off_extent.height.max(1) as f32),
                    off_extent.width.max(1) as f32,
                    off_extent.height.max(1) as f32,
                ],
            };
            dev.cmd_push_constants(
                cb,
                self.post_pipeline_layout,
                vk::ShaderStageFlags::FRAGMENT,
                0,
                as_bytes(&[post_push]),
            );
            dev.cmd_draw(cb, 3, 1, 0, 0);

            // Interfaz 2D nítida (sin deformar en pantallas anchas)
            dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.ui_pipeline);
            dev.cmd_bind_vertex_buffers(cb, 0, &[self.ui_vb], &[0]);
            dev.cmd_bind_index_buffer(cb, self.ui_ib, 0, vk::IndexType::UINT32);
            self.draw_ui_screen(cb, sim, ui, aspect, frame);

            dev.cmd_end_render_pass(cb);
            dev.end_command_buffer(cb)
                .map_err(|e| format!("Error cerrando command buffer: {e}"))?;
        }

        let wait_sems = [self.image_available[frame]];
        let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let signal_sems = [self.render_finished[image_index as usize]];
        let submit_info = vk::SubmitInfo::default()
            .wait_semaphores(&wait_sems)
            .wait_dst_stage_mask(&wait_stages)
            .command_buffers(std::slice::from_ref(&cb))
            .signal_semaphores(&signal_sems);

        unsafe {
            dev.queue_submit(self.ctx.graphics_queue, &[submit_info], fence)
                .map_err(|e| format!("Error en queue_submit: {e}"))?;
        }

        let swapchains = [self.ctx.swapchain.handle];
        let indices = [image_index];
        let present_info = vk::PresentInfoKHR::default()
            .wait_semaphores(&signal_sems)
            .swapchains(&swapchains)
            .image_indices(&indices);

        match unsafe {
            self.ctx
                .swapchain_loader
                .queue_present(self.ctx.present_queue, &present_info)
        } {
            Ok(suboptimal) => {
                if suboptimal {
                    self.needs_recreate = true;
                }
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.needs_recreate = true;
            }
            Err(e) => return Err(format!("Error en queue_present: {e}")),
        }

        self.current_frame = (frame + 1) % FRAMES_IN_FLIGHT;
        Ok(())
    }

    unsafe fn draw_model(&self, cb: vk::CommandBuffer, model: &GpuModel, transform: Mat4) {
        let dev = &self.ctx.device;
        let model_arr = transform.to_cols_array_2d();
        let mut last_tex_set = vk::DescriptorSet::null();
        for prim in &model.primitives {
            let tex_set = prim
                .texture_idx
                .and_then(|idx| model.textures.get(idx))
                .map(|t| t.desc_set)
                .unwrap_or(self.white_tex.desc_set);
            unsafe {
                if tex_set != last_tex_set {
                    dev.cmd_bind_descriptor_sets(
                        cb,
                        vk::PipelineBindPoint::GRAPHICS,
                        self.mesh_pipeline_layout,
                        1,
                        &[tex_set],
                        &[],
                    );
                    last_tex_set = tex_set;
                }
                let push = ObjectPush {
                    model: model_arr,
                    base_color: prim.base_color,
                    params: [prim.metallic, prim.roughness, prim.emissive_strength, 0.0],
                };
                dev.cmd_push_constants(
                    cb,
                    self.mesh_pipeline_layout,
                    vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                    0,
                    as_bytes(&[push]),
                );
                dev.cmd_bind_vertex_buffers(cb, 0, &[prim.vertex_buffer], &[0]);
                dev.cmd_bind_index_buffer(cb, prim.index_buffer, 0, vk::IndexType::UINT32);
                dev.cmd_draw_indexed(cb, prim.index_count, 1, 0, 0, 0);
            }
        }
    }

    unsafe fn draw_quad(
        &self,
        cb: vk::CommandBuffer,
        desc_set: vk::DescriptorSet,
        cx: f32,
        cy: f32,
        w: f32,
        h: f32,
        tint: [f32; 4],
    ) {
        let dev = &self.ctx.device;
        let pm_tint = [tint[0] * tint[3], tint[1] * tint[3], tint[2] * tint[3], tint[3]];
        let push = UiPush {
            rect: [cx, cy, w, h],
            tint: pm_tint,
        };
        unsafe {
            dev.cmd_bind_descriptor_sets(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.ui_pipeline_layout,
                0,
                &[desc_set],
                &[],
            );
            dev.cmd_push_constants(
                cb,
                self.ui_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                as_bytes(&[push]),
            );
            dev.cmd_draw_indexed(cb, 6, 1, 0, 0, 0);
        }
    }

    fn compute_draw_w(
        &self,
        keep_aspect: bool,
        el_w: f32,
        el_h: f32,
        tex: &GpuTexture,
        aspect: f32,
    ) -> f32 {
        if keep_aspect {
            let tex_aspect = (tex.width.max(1) as f32) / (tex.height.max(1) as f32);
            (el_h * tex_aspect / aspect.max(0.5)).min(el_w.max(0.05) * 1.4)
        } else {
            el_w
        }
    }

    unsafe fn draw_ui_screen(
        &self,
        cb: vk::CommandBuffer,
        sim: &GameSimulation,
        ui: &LuaUiRuntime,
        aspect: f32,
        frame: usize,
    ) {
        let scr_name = screen_lua_name(sim.screen);
        let Some(scr) = ui.screens.get(scr_name) else {
            unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 0.4, 0.16, [0.24, 0.18, 0.13, 0.92]);
            }
            return;
        };

        match scr.backdrop.as_str() {
            "dim_horror" => unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.025, 0.028, 0.055, 0.56]);
            },
            "dim_warm" => unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.09, 0.07, 0.05, 0.62]);
            },
            "dim_dark" => unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.02, 0.02, 0.035, 0.72]);
            },
            _ => {}
        }

        let pulse = 1.0 + (sim.time_sec * 4.5).sin() * 0.045;

        for el in &scr.elements {
            if !sim.is_visible(el.visible_if.as_deref()) {
                continue;
            }
            match el.kind {
                UiKind::Panel => {
                    if el.id == "stamina_bg" {
                        let cx = el.x + el.w * 0.5;
                        let cy = el.y + el.h * 0.5;
                        let border = if sim.exhausted {
                            [0.92, 0.25, 0.22, 0.95]
                        } else {
                            [0.42, 0.68, 0.96, 0.85]
                        };
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w + 0.004, el.h + 0.006, border);
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w, el.h, [0.06, 0.08, 0.12, 0.88]);
                        }
                    } else if el.id == "stamina_fill" {
                        let ratio = sim.stamina.clamp(0.0, 1.0);
                        let fill_w = (el.w * ratio).max(0.002);
                        let cx = el.x + fill_w * 0.5;
                        let cy = el.y + el.h * 0.5;
                        let fill_col = if sim.exhausted {
                            let blink = 0.65 + 0.35 * (sim.time_sec * 12.0).sin().abs();
                            [0.95 * blink, 0.22, 0.18, 0.96]
                        } else if ratio < 0.38 {
                            [0.96, 0.66, 0.18, 0.95]
                        } else if sim.running {
                            [0.38, 0.90, 1.0, 0.98]
                        } else {
                            [0.26, 0.72, 0.96, 0.92]
                        };
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, fill_w, el.h, fill_col);
                        }
                    } else if el.id == "prompt_bg" {
                        let cx = el.x + el.w * 0.5;
                        let cy = el.y + el.h * 0.5;
                        let urgent = matches!(sim.active_prompt, Some(InteractTarget::HangUpPhone))
                            || (sim.story.stage == StoryStage::CloseFrontDoor
                                && sim.active_prompt == Some(InteractTarget::FrontDoor));
                        let border = if urgent {
                            [0.98, 0.28, 0.25, 0.96]
                        } else {
                            [0.98, 0.72, 0.22, 0.94]
                        };
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w + 0.004, el.h + 0.006, border);
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w, el.h, [0.08, 0.07, 0.07, 0.88]);
                        }
                    } else if el.id == "ending_box" {
                        let cx = el.x + el.w * 0.5;
                        let cy = el.y + el.h * 0.5;
                        let border = if matches!(
                            sim.story.stage,
                            StoryStage::CaughtByJob | StoryStage::CaughtByShovels
                        ) {
                            [0.94, 0.22, 0.22, 0.98]
                        } else {
                            [0.30, 0.88, 0.52, 0.98]
                        };
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w + 0.008, el.h + 0.012, border);
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w, el.h, [0.06, 0.05, 0.06, 0.94]);
                        }
                    } else {
                        let cx = el.x + el.w * 0.5;
                        let cy = el.y + el.h * 0.5;
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w + 0.004, el.h + 0.008, [0.76, 0.52, 0.30, 0.90]);
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w, el.h, [0.11, 0.09, 0.08, 0.90]);
                        }
                    }
                }
                UiKind::Svg => {
                    let asset_key = if el.id == "obj_icon" {
                        ui.stage_meta(sim.story.stage)
                            .map(|m| normalize_asset_key(&m.objective_icon))
                    } else {
                        el.asset.as_deref().map(normalize_asset_key)
                    };
                    let mut cx = el.x;
                    let mut cy = el.y;
                    if el.id == "joy_knob" {
                        cx += sim.joystick_offset.x;
                        cy += sim.joystick_offset.y;
                    }
                    let mut draw_w = el.w;
                    let mut draw_h = el.h;
                    let mut tint = [1.0, 1.0, 1.0, 1.0];
                    if el.id == "crosshair" {
                        if let Some(prompt) = sim.active_prompt {
                            let urgent = matches!(prompt, InteractTarget::HangUpPhone)
                                || (sim.story.stage == StoryStage::CloseFrontDoor
                                    && prompt == InteractTarget::FrontDoor);
                            tint = if urgent {
                                [1.0, 0.28, 0.25, 1.0]
                            } else {
                                [1.0, 0.74, 0.20, 1.0]
                            };
                            draw_h *= 1.24;
                        } else {
                            tint = [1.0, 1.0, 1.0, 0.88];
                        }
                    }
                    if let Some(k) = asset_key {
                        if let Some(tex) = self.svg_textures.get(&k) {
                            draw_w = self.compute_draw_w(el.keep_aspect, el.w, draw_h, tex, aspect);
                            unsafe {
                                self.draw_quad(cb, tex.desc_set, cx, cy, draw_w, draw_h, tint);
                            }
                        }
                    }
                    if el.id == "logo" {
                        unsafe {
                            self.draw_text_centered_fit(
                                cb,
                                "EL GOLPE",
                                el.x + draw_w * 0.14,
                                el.y - el.h * 0.10,
                                el.h * 0.21,
                                draw_w * 0.56,
                                aspect,
                                [0.16, 0.10, 0.06, 1.0],
                            );
                            self.draw_text_centered_fit(
                                cb,
                                "DE LA PALA",
                                el.x + draw_w * 0.14,
                                el.y + el.h * 0.13,
                                el.h * 0.24,
                                draw_w * 0.58,
                                aspect,
                                [1.0, 0.96, 0.87, 1.0],
                            );
                        }
                    }
                }
                UiKind::Button => {
                    let mut base_w = el.w;
                    let mut drew_svg = false;
                    let chosen_svg = if el.id == "btn_flash" {
                        if sim.flashlight_on {
                            el.svg_on.as_deref().or(el.svg.as_deref())
                        } else {
                            el.svg_off.as_deref().or(el.svg.as_deref())
                        }
                    } else if el.id == "btn_run" {
                        if sim.running || sim.run_held {
                            el.svg_on.as_deref().or(el.svg.as_deref())
                        } else {
                            el.svg_off.as_deref().or(el.svg.as_deref())
                        }
                    } else {
                        el.svg.as_deref()
                    };
                    if let Some(svg_raw) = chosen_svg {
                        let k = normalize_asset_key(svg_raw);
                        if let Some(tex) = self.svg_textures.get(&k) {
                            base_w = self.compute_draw_w(el.keep_aspect, el.w, el.h, tex, aspect);
                            let w = if el.id == "btn_use" { base_w * pulse } else { base_w };
                            let h = if el.id == "btn_use" { el.h * pulse } else { el.h };
                            unsafe {
                                self.draw_quad(cb, tex.desc_set, el.x, el.y, w, h, [1.0, 1.0, 1.0, 1.0]);
                            }
                            drew_svg = true;
                        }
                    }
                    if !drew_svg {
                        let w = if el.id == "btn_use" { base_w * pulse } else { base_w };
                        let h = if el.id == "btn_use" { el.h * pulse } else { el.h };
                        let fallback_col = if el.id == "btn_flash" && !sim.flashlight_on {
                            [0.32, 0.34, 0.38, 0.90]
                        } else if el.id == "btn_run" {
                            if sim.running {
                                [0.22, 0.72, 0.96, 0.95]
                            } else {
                                [0.16, 0.28, 0.44, 0.90]
                            }
                        } else {
                            [0.85, 0.58, 0.22, 0.94]
                        };
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, el.x, el.y, w, h, fallback_col);
                        }
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        if el.id == "btn_use" || el.id == "btn_flash" || el.id == "btn_run" {
                            // Coloca la etiqueta debajo del botón circular para no tapar el icono
                            let badge_y = el.y + el.h * 0.61;
                            let badge_h = if el.id == "btn_use" { 0.052 } else { 0.046 };
                            let badge_w = (base_w * 1.24).max(0.098);
                            let border = if el.id == "btn_flash" && !sim.flashlight_on {
                                [0.46, 0.44, 0.42, 0.92]
                            } else if el.id == "btn_run" {
                                if sim.exhausted {
                                    [0.92, 0.25, 0.22, 0.95]
                                } else if sim.running || sim.run_held {
                                    [0.38, 0.88, 1.0, 0.96]
                                } else {
                                    [0.42, 0.68, 0.96, 0.90]
                                }
                            } else if el.id == "btn_use" && sim.active_prompt == Some(InteractTarget::HangUpPhone) {
                                [0.95, 0.26, 0.24, 0.98]
                            } else {
                                [0.88, 0.62, 0.24, 0.95]
                            };
                            unsafe {
                                self.draw_quad(cb, self.white_tex.desc_set, el.x, badge_y, badge_w + 0.004, badge_h + 0.006, border);
                                self.draw_quad(cb, self.white_tex.desc_set, el.x, badge_y, badge_w, badge_h, [0.11, 0.08, 0.06, 0.94]);
                                self.draw_text_centered_fit(
                                    cb,
                                    &txt,
                                    el.x,
                                    badge_y,
                                    if el.id == "btn_use" { 0.038 } else { 0.032 },
                                    badge_w * 0.90,
                                    aspect,
                                    [1.0, 0.95, 0.84, 1.0],
                                );
                            }
                        } else if el.id != "btn_pause" {
                            let tx = el.x + base_w * 0.13;
                            let max_w = (base_w * 0.62).max(0.06);
                            let text_col = if el.id == "btn_play" || el.id == "btn_resume" || el.id == "ending_restart" {
                                [0.15, 0.09, 0.04, 1.0]
                            } else {
                                [0.98, 0.95, 0.89, 1.0]
                            };
                            unsafe {
                                self.draw_text_centered_fit(
                                    cb,
                                    &txt,
                                    tx,
                                    el.y,
                                    el.h * 0.36,
                                    max_w,
                                    aspect,
                                    text_col,
                                );
                            }
                        }
                    }
                }
                UiKind::Toggle => {
                    let (border_col, fill_col) = toggle_colors(el.id.as_str(), sim);
                    unsafe {
                        self.draw_quad(cb, self.white_tex.desc_set, el.x, el.y, el.w + 0.004, el.h + 0.008, border_col);
                        self.draw_quad(cb, self.white_tex.desc_set, el.x, el.y, el.w, el.h, fill_col);
                    }
                    let has_icon = el.svg_on.is_some() || el.svg_off.is_some();
                    let svg_raw = if sim.audio_enabled {
                        el.svg_on.as_deref()
                    } else {
                        el.svg_off.as_deref()
                    };
                    if let Some(raw) = svg_raw {
                        let k = normalize_asset_key(raw);
                        if let Some(tex) = self.svg_textures.get(&k) {
                            let icon_h = el.h * 0.64;
                            let icon_w = self.compute_draw_w(true, el.w * 0.25, icon_h, tex, aspect);
                            unsafe {
                                self.draw_quad(
                                    cb,
                                    tex.desc_set,
                                    el.x - el.w * 0.38,
                                    el.y,
                                    icon_w,
                                    icon_h,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                            }
                        }
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        let tx = if has_icon { el.x + el.w * 0.08 } else { el.x };
                        let max_w = if has_icon { el.w * 0.72 } else { el.w * 0.90 };
                        unsafe {
                            self.draw_text_centered_fit(
                                cb,
                                &txt,
                                tx,
                                el.y,
                                0.036,
                                max_w,
                                aspect,
                                [0.97, 0.94, 0.88, 1.0],
                            );
                        }
                    }
                }
                UiKind::Slider => {
                    let t = ((sim.sensitivity - el.min) / (el.max - el.min).max(0.01)).clamp(0.0, 1.0);
                    let track_y = el.y + el.h * 0.24;
                    let fill_w = el.w * t;
                    let knob_x = el.x - el.w * 0.5 + fill_w;
                    let knob_w = (0.052 / aspect.max(0.5)).max(0.018);
                    unsafe {
                        self.draw_quad(cb, self.white_tex.desc_set, el.x, track_y, el.w, 0.022, [0.16, 0.13, 0.10, 0.95]);
                        self.draw_quad(cb, self.white_tex.desc_set, el.x - el.w * 0.5 + fill_w * 0.5, track_y, fill_w.max(0.005), 0.022, [0.92, 0.66, 0.24, 1.0]);
                        self.draw_quad(cb, self.white_tex.desc_set, knob_x, track_y, knob_w, 0.054, [0.98, 0.94, 0.86, 1.0]);
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        unsafe {
                            self.draw_text_centered_fit(
                                cb,
                                &txt,
                                el.x,
                                el.y - el.h * 0.24,
                                0.034,
                                el.w * 0.94,
                                aspect,
                                [0.97, 0.94, 0.88, 1.0],
                            );
                        }
                    }
                }
                UiKind::Text => {
                    if el.id == "subtitle_txt" {
                        if let Some((_, tex, line_count)) = &self.dialogue_tex[frame] {
                            unsafe {
                                self.draw_tex_centered_box(
                                    cb,
                                    tex,
                                    *line_count,
                                    el.x,
                                    el.y,
                                    0.048,
                                    0.545,
                                    0.132,
                                    aspect,
                                    [0.97, 0.94, 0.88, 1.0],
                                );
                            }
                        }
                        continue;
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        let wrap = element_wrap_chars(&el.id);
                        let (per_line_h, max_w, max_h) = match el.id.as_str() {
                            "obj_text" => (0.044, 0.395, 0.098),
                            "prompt_text" => (0.032, 0.22, 0.044),
                            "ending_desc" => (0.046, 0.52, 0.145),
                            _ => ((el.size * 1.65).max(0.038), 0.88, 0.22),
                        };
                        let tint = if el.id == "prompt_text" {
                            [1.0, 0.93, 0.72, 1.0]
                        } else {
                            [0.97, 0.94, 0.88, 1.0]
                        };
                        if el.align == "left" {
                            unsafe {
                                self.draw_text_left_box(
                                    cb,
                                    &txt,
                                    wrap,
                                    el.x,
                                    el.y,
                                    per_line_h,
                                    max_w,
                                    max_h,
                                    aspect,
                                    tint,
                                );
                            }
                        } else {
                            unsafe {
                                self.draw_text_centered_box(
                                    cb,
                                    &txt,
                                    wrap,
                                    el.x,
                                    el.y,
                                    per_line_h,
                                    max_w,
                                    max_h,
                                    aspect,
                                    tint,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_text_centered_fit(
        &self,
        cb: vk::CommandBuffer,
        text: &str,
        cx: f32,
        cy: f32,
        height_norm: f32,
        max_w: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        unsafe {
            self.draw_text_centered_box(
                cb,
                text,
                DEFAULT_TEXT_WRAP,
                cx,
                cy,
                height_norm,
                max_w,
                height_norm * 2.5,
                aspect,
                tint,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_text_centered_box(
        &self,
        cb: vk::CommandBuffer,
        text: &str,
        wrap_chars: usize,
        cx: f32,
        cy: f32,
        per_line_h: f32,
        max_w: f32,
        max_h: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        let key = text_cache_key(text, wrap_chars);
        if let Some((tex, line_count)) = self.text_cache.get(&key) {
            unsafe {
                self.draw_tex_centered_box(cb, tex, *line_count, cx, cy, per_line_h, max_w, max_h, aspect, tint);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_tex_centered_box(
        &self,
        cb: vk::CommandBuffer,
        tex: &GpuTexture,
        line_count: usize,
        cx: f32,
        cy: f32,
        per_line_h: f32,
        max_w: f32,
        max_h: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        let tex_aspect = (tex.width.max(1) as f32) / (tex.height.max(1) as f32);
        let mut h = (per_line_h * line_count.max(1) as f32).min(max_h);
        let mut w = h * tex_aspect / aspect.max(0.5);
        if w > max_w {
            let s = max_w / w.max(0.001);
            w = max_w;
            h *= s;
        }
        unsafe {
            self.draw_quad(cb, tex.desc_set, cx, cy, w, h, tint);
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_text_left_box(
        &self,
        cb: vk::CommandBuffer,
        text: &str,
        wrap_chars: usize,
        left_x: f32,
        cy: f32,
        per_line_h: f32,
        max_w: f32,
        max_h: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        let key = text_cache_key(text, wrap_chars);
        if let Some((tex, line_count)) = self.text_cache.get(&key) {
            let tex_aspect = (tex.width.max(1) as f32) / (tex.height.max(1) as f32);
            let mut h = (per_line_h * (*line_count).max(1) as f32).min(max_h);
            let mut w = h * tex_aspect / aspect.max(0.5);
            if w > max_w {
                let s = max_w / w.max(0.001);
                w = max_w;
                h *= s;
            }
            unsafe {
                self.draw_quad(cb, tex.desc_set, left_x + w * 0.5, cy, w, h, tint);
            }
        }
    }
}

#[cfg(target_os = "android")]
impl Drop for VulkanRenderer {
    fn drop(&mut self) {
        let dev = &self.ctx.device;
        unsafe {
            let _ = dev.device_wait_idle();
            for slot in &mut self.dialogue_tex {
                if let Some((_, tex, _)) = slot.take() {
                    destroy_texture(dev, &tex);
                }
            }
            for (tex, _) in self.text_cache.values() {
                destroy_texture(dev, tex);
            }
            for tex in self.svg_textures.values() {
                destroy_texture(dev, tex);
            }
            destroy_texture(dev, &self.white_tex);

            for model in [
                self.house.take(),
                self.door_bedroom.take(),
                self.door_front.take(),
                self.door_patio.take(),
                self.door_wardrobe.take(),
                self.box_closed.take(),
                self.box_open.take(),
                self.spade.take(),
                self.phone.take(),
                self.job_app.take(),
            ]
            .into_iter()
            .flatten()
            {
                for prim in model.primitives {
                    dev.destroy_buffer(prim.vertex_buffer, None);
                    dev.free_memory(prim.vertex_memory, None);
                    dev.destroy_buffer(prim.index_buffer, None);
                    dev.free_memory(prim.index_memory, None);
                }
                for tex in model.textures {
                    destroy_texture(dev, &tex);
                }
            }

            destroy_bloom_target(dev, &self.bloom_target);
            dev.destroy_render_pass(self.bloom_render_pass, None);
            destroy_offscreen_target(dev, &self.offscreen);
            dev.destroy_render_pass(self.offscreen_render_pass, None);

            dev.destroy_buffer(self.ui_vb, None);
            dev.free_memory(self.ui_vb_mem, None);
            dev.destroy_buffer(self.ui_ib, None);
            dev.free_memory(self.ui_ib_mem, None);

            for i in 0..FRAMES_IN_FLIGHT {
                dev.unmap_memory(self.scene_memories[i]);
                dev.destroy_buffer(self.scene_buffers[i], None);
                dev.free_memory(self.scene_memories[i], None);
                dev.destroy_semaphore(self.image_available[i], None);
                dev.destroy_fence(self.in_flight_fences[i], None);
            }
            for sem in self.render_finished.drain(..) {
                dev.destroy_semaphore(sem, None);
            }
            dev.destroy_sampler(self.sampler_repeat, None);
            dev.destroy_sampler(self.sampler_clamp, None);
            dev.destroy_pipeline(self.mesh_pipeline, None);
            dev.destroy_pipeline_layout(self.mesh_pipeline_layout, None);
            dev.destroy_pipeline(self.bloom_pipeline, None);
            dev.destroy_pipeline_layout(self.bloom_pipeline_layout, None);
            dev.destroy_pipeline(self.post_pipeline, None);
            dev.destroy_pipeline_layout(self.post_pipeline_layout, None);
            dev.destroy_pipeline(self.ui_pipeline, None);
            dev.destroy_pipeline_layout(self.ui_pipeline_layout, None);
            if self.pipeline_cache != vk::PipelineCache::null() {
                dev.destroy_pipeline_cache(self.pipeline_cache, None);
            }
            dev.destroy_descriptor_pool(self.descriptor_pool, None);
            dev.destroy_descriptor_set_layout(self.scene_set_layout, None);
            dev.destroy_descriptor_set_layout(self.tex_set_layout, None);
        }
    }
}

#[cfg(target_os = "android")]
const DEFAULT_TEXT_WRAP: usize = 38;

#[cfg(target_os = "android")]
fn element_wrap_chars(id: &str) -> usize {
    match id {
        "obj_text" => 28,
        "subtitle_txt" => 48,
        "prompt_text" => 26,
        "ending_desc" => 34,
        _ => DEFAULT_TEXT_WRAP,
    }
}

#[cfg(target_os = "android")]
fn text_cache_key(text: &str, wrap_chars: usize) -> String {
    format!("{wrap_chars}|{text}")
}

#[cfg(target_os = "android")]
fn toggle_colors(id: &str, sim: &GameSimulation) -> ([f32; 4], [f32; 4]) {
    let active = match id {
        "btn_audio" => sim.audio_enabled,
        "btn_quality" => true,
        "lbl_fixed" => return ([0.78, 0.24, 0.22, 0.95], [0.22, 0.08, 0.08, 0.94]),
        "flt_vhs" => sim.filters.vhs,
        "flt_bloom" => sim.filters.bloom,
        "flt_nv" => sim.filters.night_vision,
        "flt_cine" => sim.filters.cinematic,
        _ => false,
    };
    if active {
        ([0.90, 0.64, 0.24, 0.96], [0.24, 0.16, 0.09, 0.94])
    } else {
        ([0.44, 0.36, 0.30, 0.90], [0.12, 0.10, 0.09, 0.90])
    }
}

#[cfg(target_os = "android")]
fn resolve_dialogue_text(sim: &GameSimulation, ui: &LuaUiRuntime) -> Option<String> {
    let full = if let Some(custom_key) = sim.custom_dialogue_key.as_deref() {
        ui.text(custom_key)
    } else {
        let meta = ui.stage_meta(sim.story.stage)?;
        ui.text(&meta.dialogue_key)
    };
    if full.is_empty() {
        return None;
    }
    let total_chars = full.chars().count();
    let shown = ((sim.dialogue_elapsed * 32.0).floor() as usize)
        .max(1)
        .min(total_chars);
    if shown >= total_chars {
        Some(full.to_string())
    } else {
        Some(full.chars().take(shown).collect())
    }
}

#[cfg(target_os = "android")]
fn resolve_prompt_name(sim: &GameSimulation, ui: &LuaUiRuntime) -> Option<String> {
    let prompt = sim.active_prompt?;
    let name = match prompt {
        InteractTarget::BedroomDoor => ui.text("prompt_bedroom_door").to_string(),
        InteractTarget::FrontDoor => ui.text("prompt_front_door").to_string(),
        InteractTarget::PatioDoor => ui.text("prompt_patio_door").to_string(),
        InteractTarget::PorchBox => ui.text("prompt_porch_box").to_string(),
        InteractTarget::KitchenIslandDrop => ui.text("prompt_kitchen_drop").to_string(),
        InteractTarget::KitchenBoxOpen => ui.text("prompt_kitchen_open").to_string(),
        InteractTarget::BedroomPhone => ui.text("prompt_phone").to_string(),
        InteractTarget::HangUpPhone => ui.text("prompt_hangup").to_string(),
        InteractTarget::EscapeWindow(idx) => sim
            .manifest
            .as_ref()
            .and_then(|m| m.props.escape_windows.get(idx))
            .filter(|w| !w.label.is_empty())
            .map(|w| w.label.clone())
            .unwrap_or_else(|| ui.text("prompt_window").to_string()),
        InteractTarget::LightSwitch(idx) => sim
            .manifest
            .as_ref()
            .and_then(|m| m.switches.get(idx))
            .filter(|s| !s.label.is_empty())
            .map(|s| s.label.clone())
            .unwrap_or_else(|| "Interruptor".to_string()),
        InteractTarget::InspectSpade => ui.text("prompt_spade").to_string(),
        InteractTarget::InspectPc => ui.text("prompt_pc").to_string(),
        InteractTarget::GamingChair => {
            if sim.sitting_on_chair {
                ui.text("prompt_chair_stand").to_string()
            } else {
                ui.text("prompt_chair_sit").to_string()
            }
        }
        InteractTarget::Wardrobe(idx) => {
            let is_open = sim.wardrobe_open.get(idx).copied().unwrap_or(false);
            let key = if is_open { "prompt_wardrobe_close" } else { "prompt_wardrobe_open" };
            ui.text(key).to_string()
        }
    };
    if name.is_empty() { None } else { Some(name) }
}

#[cfg(target_os = "android")]
fn resolve_element_text(
    el: &crate::lua_ui::UiElement,
    sim: &GameSimulation,
    ui: &LuaUiRuntime,
) -> Option<String> {
    if let Some(bind) = el.bind.as_deref() {
        let raw = match bind {
            "objective" => {
                let meta = ui.stage_meta(sim.story.stage)?;
                ui.text(&meta.objective_key).to_string()
            }
            "dialogue" => return resolve_dialogue_text(sim, ui),
            "prompt_name" => return resolve_prompt_name(sim, ui),
            "ending_title" => match sim.story.stage {
                StoryStage::CaughtByJob => ui.text("ending_caught_title").to_string(),
                StoryStage::CaughtByShovels => ui.text("ending_shovels_title").to_string(),
                _ => ui.text("ending_escaped_title").to_string(),
            },
            "ending_desc" => match sim.story.stage {
                StoryStage::CaughtByJob => ui.text("ending_caught_desc").to_string(),
                StoryStage::CaughtByShovels => ui.text("ending_shovels_desc").to_string(),
                _ => ui.text("ending_escaped_desc").to_string(),
            },
            _ => return None,
        };
        if raw.is_empty() {
            return None;
        }
        return Some(raw);
    }
    if let Some(k) = el.key.as_deref() {
        let base = ui.text(k);
        match k {
            "opt_audio" if el.kind == UiKind::Toggle => {
                let st = if sim.audio_enabled { "SI" } else { "NO" };
                return Some(format!("{base}: {st}"));
            }
            "opt_sensitivity" if el.kind == UiKind::Slider => {
                return Some(format!("{base}: {:.1}x", sim.sensitivity));
            }
            "opt_quality" => {
                return Some(format!("{base}: {}", sim.quality.label()));
            }
            "opt_filter_default" => {
                return Some(format!("{base}: FIJO"));
            }
            "opt_filter_vhs" => {
                return Some(format!("{base}: {}", if sim.filters.vhs { "SI" } else { "NO" }));
            }
            "opt_filter_bloom" => {
                return Some(format!("{base}: {}", if sim.filters.bloom { "SI" } else { "NO" }));
            }
            "opt_filter_nv" => {
                return Some(format!(
                    "{base}: {}",
                    if sim.filters.night_vision { "SI" } else { "NO" }
                ));
            }
            "opt_filter_cine" => {
                return Some(format!(
                    "{base}: {}",
                    if sim.filters.cinematic { "SI" } else { "NO" }
                ));
            }
            "btn_flashlight" => {
                return Some(if sim.flashlight_on {
                    "LUZ: ON".to_string()
                } else {
                    "LUZ: OFF".to_string()
                });
            }
            "btn_interact" => {
                if sim.active_prompt == Some(InteractTarget::HangUpPhone) {
                    let hang = ui.text("btn_hangup");
                    return Some(if hang.is_empty() { "COLGAR".to_string() } else { hang.to_string() });
                }
            }
            "btn_run" => {
                return Some(if sim.exhausted {
                    "AGOTADO".to_string()
                } else {
                    "CORRER".to_string()
                });
            }
            _ => {}
        }
        if !base.is_empty() {
            return Some(base.to_string());
        }
    }
    None
}

/// Descarta objetos claramente detrás de la cámara y lejanos para ahorrar draw calls/vértices.
#[cfg(target_os = "android")]
fn in_front_or_close(eye: Vec3, forward: Vec3, pos: Vec3, radius: f32) -> bool {
    let to_obj = pos - eye;
    let dist_sq = to_obj.length_squared();
    if dist_sq <= radius * radius {
        return true;
    }
    to_obj.dot(forward) > -radius
}

/// Prioriza hasta 12 luces dinámicas y devuelve el conteo exacto de luces activas
/// para que `mesh.frag` no pierda ciclos recorriendo slots vacíos.
#[cfg(target_os = "android")]
fn pack_scene_lights(sim: &GameSimulation, eye: Vec3) -> ([[f32; 4]; 12], [[f32; 4]; 12], usize) {
    let mut out_pos = [[0.0_f32; 4]; 12];
    let mut out_col = [[0.0_f32; 4]; 12];
    let mut slot = 0usize;
    let t = sim.time_sec;

    // 1. Linterna del jugador en primer lugar (solo si está disponible y encendida)
    if sim.flashlight_on && sim.flashlight_available {
        out_pos[0] = [eye.x, eye.y - 0.08, eye.z, 2.0];
        out_col[0] = [0.98, 0.94, 0.86, 4.6];
        slot = 1;
    }

    // 2. Resplandor pulsante del celular llamando bajo la almohada o en mano
    if sim.story.stage == StoryStage::PhoneRinging && slot < 12 {
        let ppos = sim
            .manifest
            .as_ref()
            .and_then(|m| m.props.phone_spot.as_ref())
            .map(|p| p.position)
            .unwrap_or([-3.98, 3.50, 3.72]);
        let pulse = 0.7 + 0.6 * (t * 6.0).sin().abs();
        out_pos[slot] = [ppos[0], ppos[1] + 0.14, ppos[2], 1.0];
        out_col[slot] = [0.28, 0.92, 0.42, 1.8 * pulse];
        slot += 1;
    } else if sim.story.stage == StoryStage::HangUpCall && slot < 12 {
        out_pos[slot] = [eye.x, eye.y, eye.z, 1.0];
        out_col[slot] = [0.35, 0.88, 0.52, 1.2];
        slot += 1;
    }

    // 3. Aura espeluznante alrededor del PNG de la solicitud de empleo durante el apagón
    if sim.job_active && slot < 12 {
        out_pos[slot] = [sim.job_pos.x, sim.job_pos.y + 1.18, sim.job_pos.z, 1.0];
        out_col[slot] = [1.0, 0.24, 0.20, 3.2];
        slot += 1;
    }

    if let Some(m) = &sim.manifest {
        let mut candidates: Vec<(f32, [f32; 4], [f32; 4])> = Vec::with_capacity(m.lights.len());
        for l in &m.lights {
            let sw = l.switch.as_deref().unwrap_or("always");
            if sw == "flashlight" {
                continue;
            }
            if sim.power_out && !matches!(l.name.as_str(), "moon_porch" | "moon_patio") {
                continue;
            }
            let active = sw == "always" || sim.is_switch_on(sw);
            if !active {
                continue;
            }
            let mut color = l.color;
            let mut intensity = l.base_intensity.max(l.intensity);
            if sim.power_out {
                intensity *= 0.85;
            }
            if l.name == "clock_333_glow" {
                intensity *= 0.88 + 0.14 * (t * 2.2).sin();
            } else if l.name == "pc_rgb_glow" {
                let h = t * 0.7;
                color = [
                    0.50 + 0.42 * (h).sin(),
                    0.48 + 0.36 * (h + 2.1).sin(),
                    0.62 + 0.36 * (h + 4.2).sin(),
                ];
            } else if l.name == "tv_static_glow" {
                let flicker = 0.72 + 0.28 * (t * 17.0).sin() * (t * 5.3).cos();
                intensity *= flicker.max(0.42);
            } else if matches!(
                l.name.as_str(),
                "hall_down_lamp" | "hall_up_lamp" | "kitchen_pendant"
            ) {
                let flick = (t * 3.1).sin() * (t * 13.7).sin();
                if flick > 0.92 {
                    intensity *= 0.55;
                }
            }
            let lp = Vec3::from_array(l.pos);
            let dist_sq = lp.distance_squared(eye);
            let score = intensity / (1.0 + dist_sq * 0.08);
            candidates.push((
                score,
                [l.pos[0], l.pos[1], l.pos[2], 1.0],
                [color[0], color[1], color[2], intensity],
            ));
        }
        candidates.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, p, c) in candidates {
            if slot >= 12 {
                break;
            }
            out_pos[slot] = p;
            out_col[slot] = c;
            slot += 1;
        }
    } else if slot < 12 && !sim.power_out {
        // Respaldo mínimo si faltara scene_manifest.json: reloj rojo 3:33 + brillo PC gamer
        out_pos[slot] = [-4.02, 3.72, 2.52, 1.0];
        out_col[slot] = [1.0, 0.14, 0.12, 2.2];
        slot += 1;
        if slot < 12 {
            out_pos[slot] = [-1.68, 4.12, 0.10, 1.0];
            out_col[slot] = [0.42, 0.78, 1.0, 2.8];
            slot += 1;
        }
    }

    (out_pos, out_col, slot)
}

#[cfg(target_os = "android")]
fn compute_camera(sim: &GameSimulation) -> (Vec3, Vec3, f32, f32) {
    if matches!(
        sim.screen,
        ScreenId::Title | ScreenId::Settings | ScreenId::Filters | ScreenId::Controls
    ) {
        // Encuadre cinematográfico dentro del cuarto gamer a las 3:33 AM
        let sway = (sim.time_sec * 0.28).sin() * 0.22;
        let eye = Vec3::new(-3.80 + sway * 0.35, 4.35, 3.30 + sway * 0.20);
        let target = Vec3::new(-1.35, 3.92, 0.25);
        let dir = (target - eye).normalize_or_zero();
        return (eye, target, dir.x.atan2(dir.z), dir.y.asin());
    }
    let mut eye = if sim.sitting_on_chair {
        sim.chair_eye_pos()
    } else {
        sim.player_pos + Vec3::Y * sim.eye_height
    };
    let yaw = sim.player_yaw_deg.to_radians();
    let pitch = sim.player_pitch_deg.to_radians();
    let forward = Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    );
    let mut target = eye + forward;

    if sim.story.stage == StoryStage::SpadeShock {
        let amp = (sim.spade_zoom_timer / 2.4).clamp(0.0, 1.0) * 0.045;
        eye.x += (sim.time_sec * 44.0).sin() * amp;
        eye.y += (sim.time_sec * 56.0).cos() * amp * 0.65;
        let spade_pos = sim
            .manifest
            .as_ref()
            .map(|m| Vec3::from_array(m.props.spade_reveal.position) + Vec3::Y * 0.12)
            .unwrap_or(Vec3::new(1.55, 1.12, -1.15));
        let to_spade = (spade_pos - eye).normalize_or_zero();
        let blend = (sim.spade_zoom_timer / 2.4).clamp(0.0, 1.0);
        let aim = forward.lerp(to_spade, blend * 0.85).normalize_or_zero();
        target = eye + aim;
        return (eye, target, aim.x.atan2(aim.z), aim.y.clamp(-0.98, 0.98).asin());
    }

    if sim.story.stage == StoryStage::DoorCloseCutscene {
        let amp = (sim.door_close_timer / 1.9).clamp(0.0, 1.0) * 0.04;
        eye.x += (sim.time_sec * 38.0).sin() * amp;
        eye.y += (sim.time_sec * 48.0).cos() * amp * 0.55;
        let door_pos = sim
            .manifest
            .as_ref()
            .map(|m| Vec3::from_array(m.doors.front.hinge) + Vec3::new(0.46, 1.12, 0.55))
            .unwrap_or(Vec3::new(0.80, 1.12, 5.15));
        let aim = (door_pos - eye).normalize_or_zero();
        target = eye + aim;
        return (eye, target, aim.x.atan2(aim.z), aim.y.clamp(-0.98, 0.98).asin());
    }

    if sim.running {
        eye.y += (sim.time_sec * 12.5).sin().abs() * 0.042;
        target.y += (sim.time_sec * 12.5).sin().abs() * 0.042;
    }

    (eye, target, yaw, pitch)
}

#[cfg(target_os = "android")]
fn calc_offscreen_extent(swap_extent: vk::Extent2D, scale: f32) -> vk::Extent2D {
    let s = scale.clamp(0.4, 1.0);
    vk::Extent2D {
        width: ((swap_extent.width.max(1) as f32) * s).round().max(160.0) as u32,
        height: ((swap_extent.height.max(1) as f32) * s).round().max(90.0) as u32,
    }
}

#[cfg(target_os = "android")]
fn calc_bloom_extent(off_extent: vk::Extent2D) -> vk::Extent2D {
    vk::Extent2D {
        width: (off_extent.width / 4).max(64),
        height: (off_extent.height / 4).max(36),
    }
}

#[cfg(target_os = "android")]
fn perspective_vk(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad * 0.5).tan();
    let nf = 1.0 / (z_near - z_far);
    Mat4::from_cols(
        Vec4::new(f / aspect.max(0.1), 0.0, 0.0, 0.0),
        Vec4::new(0.0, -f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, z_far * nf, -1.0),
        Vec4::new(0.0, 0.0, (z_near * z_far) * nf, 0.0),
    )
}

#[cfg(target_os = "android")]
fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    let f = (center - eye).normalize_or_zero();
    let s = f.cross(up).normalize_or_zero();
    let u = s.cross(f);
    Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
}

#[cfg(target_os = "android")]
fn as_bytes<T>(slice: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, std::mem::size_of_val(slice)) }
}

#[cfg(target_os = "android")]
fn spv_words(bytes: &[u8]) -> Result<Vec<u32>, String> {
    if bytes.len() % 4 != 0 {
        return Err("Archivo SPIR-V con longitud inválida".to_string());
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

#[cfg(target_os = "android")]
fn create_shader_module(dev: &ash::Device, spv: &[u8]) -> Result<vk::ShaderModule, String> {
    let words = spv_words(spv)?;
    let info = vk::ShaderModuleCreateInfo::default().code(&words);
    unsafe { dev.create_shader_module(&info, None) }
        .map_err(|e| format!("Error creando VkShaderModule: {e}"))
}

#[cfg(target_os = "android")]
fn create_sampler(
    dev: &ash::Device,
    address_mode: vk::SamplerAddressMode,
) -> Result<vk::Sampler, String> {
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
        .address_mode_u(address_mode)
        .address_mode_v(address_mode)
        .address_mode_w(address_mode)
        .min_lod(0.0)
        .max_lod(vk::LOD_CLAMP_NONE);
    unsafe { dev.create_sampler(&info, None) }
        .map_err(|e| format!("Error creando VkSampler: {e}"))
}

#[cfg(target_os = "android")]
fn create_offscreen_render_pass(
    dev: &ash::Device,
    depth_format: vk::Format,
) -> Result<vk::RenderPass, String> {
    let color_att = vk::AttachmentDescription::default()
        .format(vk::Format::R8G8B8A8_UNORM)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::CLEAR)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .final_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);

    let depth_att = vk::AttachmentDescription::default()
        .format(depth_format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::CLEAR)
        .store_op(vk::AttachmentStoreOp::DONT_CARE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

    let color_ref = vk::AttachmentReference {
        attachment: 0,
        layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
    };
    let depth_ref = vk::AttachmentReference {
        attachment: 1,
        layout: vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
    };
    let subpass = vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(std::slice::from_ref(&color_ref))
        .depth_stencil_attachment(&depth_ref);

    let deps = [
        vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .dst_stage_mask(
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                    | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
            )
            .src_access_mask(vk::AccessFlags::SHADER_READ)
            .dst_access_mask(
                vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                    | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
            ),
        vk::SubpassDependency::default()
            .src_subpass(0)
            .dst_subpass(vk::SUBPASS_EXTERNAL)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ),
    ];

    let attachments = [color_att, depth_att];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(std::slice::from_ref(&subpass))
        .dependencies(&deps);
    unsafe { dev.create_render_pass(&info, None) }
        .map_err(|e| format!("Error creando offscreen render pass: {e}"))
}

#[cfg(target_os = "android")]
fn create_offscreen_target(
    ctx: &VulkanContext,
    render_pass: vk::RenderPass,
    extent: vk::Extent2D,
) -> Result<OffscreenTarget, String> {
    let dev = &ctx.device;
    let color_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(vk::Format::R8G8B8A8_UNORM)
        .extent(vk::Extent3D {
            width: extent.width.max(1),
            height: extent.height.max(1),
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED);
    let color_image = unsafe { dev.create_image(&color_info, None) }
        .map_err(|e| format!("Error creando color offscreen: {e}"))?;
    let c_reqs = unsafe { dev.get_image_memory_requirements(color_image) };
    let c_mem_idx = ctx.find_memory_type(c_reqs.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let color_memory = unsafe {
        dev.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(c_reqs.size)
                .memory_type_index(c_mem_idx),
            None,
        )
    }
    .map_err(|e| format!("Error reservando memoria offscreen color: {e}"))?;
    unsafe { dev.bind_image_memory(color_image, color_memory, 0) }
        .map_err(|e| format!("Error enlazando offscreen color: {e}"))?;
    let color_view = ctx.create_image_view(
        color_image,
        vk::Format::R8G8B8A8_UNORM,
        vk::ImageAspectFlags::COLOR,
    )?;

    let depth_format = ctx.swapchain.depth_format;
    let depth_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(depth_format)
        .extent(vk::Extent3D {
            width: extent.width.max(1),
            height: extent.height.max(1),
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(
            vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT
                | vk::ImageUsageFlags::TRANSIENT_ATTACHMENT,
        )
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED);
    let depth_image = unsafe { dev.create_image(&depth_info, None) }
        .map_err(|e| format!("Error creando depth offscreen: {e}"))?;
    let d_reqs = unsafe { dev.get_image_memory_requirements(depth_image) };
    let depth_memory = ctx.allocate_depth_memory(d_reqs.memory_type_bits, d_reqs.size)?;
    unsafe { dev.bind_image_memory(depth_image, depth_memory, 0) }
        .map_err(|e| format!("Error enlazando offscreen depth: {e}"))?;
    let depth_view = ctx.create_image_view(depth_image, depth_format, vk::ImageAspectFlags::DEPTH)?;

    let attachments = [color_view, depth_view];
    let fb_info = vk::FramebufferCreateInfo::default()
        .render_pass(render_pass)
        .attachments(&attachments)
        .width(extent.width.max(1))
        .height(extent.height.max(1))
        .layers(1);
    let framebuffer = unsafe { dev.create_framebuffer(&fb_info, None) }
        .map_err(|e| format!("Error creando framebuffer offscreen: {e}"))?;

    Ok(OffscreenTarget {
        color_image,
        color_memory,
        color_view,
        depth_image,
        depth_memory,
        depth_view,
        framebuffer,
        extent,
    })
}

#[cfg(target_os = "android")]
unsafe fn destroy_offscreen_target(dev: &ash::Device, t: &OffscreenTarget) {
    unsafe {
        dev.destroy_framebuffer(t.framebuffer, None);
        dev.destroy_image_view(t.depth_view, None);
        dev.destroy_image(t.depth_image, None);
        dev.free_memory(t.depth_memory, None);
        dev.destroy_image_view(t.color_view, None);
        dev.destroy_image(t.color_image, None);
        dev.free_memory(t.color_memory, None);
    }
}

#[cfg(target_os = "android")]
fn create_bloom_render_pass(dev: &ash::Device) -> Result<vk::RenderPass, String> {
    let color_att = vk::AttachmentDescription::default()
        .format(vk::Format::R8G8B8A8_UNORM)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::DONT_CARE)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .final_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    let color_ref = vk::AttachmentReference {
        attachment: 0,
        layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
    };
    let subpass = vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(std::slice::from_ref(&color_ref));
    let deps = [
        vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ),
        vk::SubpassDependency::default()
            .src_subpass(0)
            .dst_subpass(vk::SUBPASS_EXTERNAL)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ),
    ];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(std::slice::from_ref(&color_att))
        .subpasses(std::slice::from_ref(&subpass))
        .dependencies(&deps);
    unsafe { dev.create_render_pass(&info, None) }
        .map_err(|e| format!("Error creando bloom render pass: {e}"))
}

#[cfg(target_os = "android")]
fn create_bloom_target(
    ctx: &VulkanContext,
    render_pass: vk::RenderPass,
    extent: vk::Extent2D,
) -> Result<BloomTarget, String> {
    let dev = &ctx.device;
    let color_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(vk::Format::R8G8B8A8_UNORM)
        .extent(vk::Extent3D {
            width: extent.width.max(1),
            height: extent.height.max(1),
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED);
    let color_image = unsafe { dev.create_image(&color_info, None) }
        .map_err(|e| format!("Error creando color bloom: {e}"))?;
    let c_reqs = unsafe { dev.get_image_memory_requirements(color_image) };
    let c_mem_idx = ctx.find_memory_type(c_reqs.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let color_memory = unsafe {
        dev.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(c_reqs.size)
                .memory_type_index(c_mem_idx),
            None,
        )
    }
    .map_err(|e| format!("Error reservando memoria bloom: {e}"))?;
    unsafe { dev.bind_image_memory(color_image, color_memory, 0) }
        .map_err(|e| format!("Error enlazando bloom color: {e}"))?;
    let color_view = ctx.create_image_view(
        color_image,
        vk::Format::R8G8B8A8_UNORM,
        vk::ImageAspectFlags::COLOR,
    )?;
    let fb_info = vk::FramebufferCreateInfo::default()
        .render_pass(render_pass)
        .attachments(std::slice::from_ref(&color_view))
        .width(extent.width.max(1))
        .height(extent.height.max(1))
        .layers(1);
    let framebuffer = unsafe { dev.create_framebuffer(&fb_info, None) }
        .map_err(|e| format!("Error creando framebuffer bloom: {e}"))?;
    Ok(BloomTarget {
        color_image,
        color_memory,
        color_view,
        framebuffer,
        extent,
    })
}

#[cfg(target_os = "android")]
unsafe fn destroy_bloom_target(dev: &ash::Device, t: &BloomTarget) {
    unsafe {
        dev.destroy_framebuffer(t.framebuffer, None);
        dev.destroy_image_view(t.color_view, None);
        dev.destroy_image(t.color_image, None);
        dev.free_memory(t.color_memory, None);
    }
}

#[cfg(target_os = "android")]
fn update_texture_descriptor(
    dev: &ash::Device,
    desc_set: vk::DescriptorSet,
    sampler: vk::Sampler,
    view: vk::ImageView,
) {
    let img_desc = vk::DescriptorImageInfo {
        sampler,
        image_view: view,
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    };
    let write = vk::WriteDescriptorSet::default()
        .dst_set(desc_set)
        .dst_binding(0)
        .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .image_info(std::slice::from_ref(&img_desc));
    unsafe {
        dev.update_descriptor_sets(&[write], &[]);
    }
}

#[cfg(target_os = "android")]
fn create_mesh_pipeline(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline_cache: vk::PipelineCache,
) -> Result<vk::Pipeline, String> {
    let vert = create_shader_module(dev, MESH_VERT_SPV)?;
    let frag = create_shader_module(dev, MESH_FRAG_SPV)?;
    let entry = CString::new("main").unwrap();
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert)
            .name(&entry),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag)
            .name(&entry),
    ];

    let binding_desc = vk::VertexInputBindingDescription {
        binding: 0,
        stride: std::mem::size_of::<Vertex>() as u32,
        input_rate: vk::VertexInputRate::VERTEX,
    };
    let attr_descs = [
        vk::VertexInputAttributeDescription {
            location: 0,
            binding: 0,
            format: vk::Format::R32G32B32_SFLOAT,
            offset: 0,
        },
        vk::VertexInputAttributeDescription {
            location: 1,
            binding: 0,
            format: vk::Format::R32G32B32_SFLOAT,
            offset: 12,
        },
        vk::VertexInputAttributeDescription {
            location: 2,
            binding: 0,
            format: vk::Format::R32G32_SFLOAT,
            offset: 24,
        },
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(std::slice::from_ref(&binding_desc))
        .vertex_attribute_descriptions(&attr_descs);
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    // Back-face culling activo: perspective_vk invierte Y (-f) cancelando el eje Y hacia abajo
    // del framebuffer Vulkan, por lo que las caras CCW en mundo siguen siendo COUNTER_CLOCKWISE.
    let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        .cull_mode(vk::CullModeFlags::BACK)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE);
    let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(true)
        .depth_compare_op(vk::CompareOp::LESS);
    let blend_att = vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)
        .blend_enable(false);
    let color_blend = vk::PipelineColorBlendStateCreateInfo::default()
        .attachments(std::slice::from_ref(&blend_att));
    let dyn_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic_state =
        vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dyn_states);

    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterizer)
        .multisample_state(&multisampling)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&color_blend)
        .dynamic_state(&dynamic_state)
        .layout(layout)
        .render_pass(render_pass)
        .subpass(0);

    let res = unsafe { dev.create_graphics_pipelines(pipeline_cache, &[info], None) };
    unsafe {
        dev.destroy_shader_module(vert, None);
        dev.destroy_shader_module(frag, None);
    }
    res.map(|v| v[0])
        .map_err(|(_, e)| format!("Error creando mesh pipeline Vulkan 1.1: {e}"))
}

#[cfg(target_os = "android")]
fn create_bloom_pipeline(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline_cache: vk::PipelineCache,
) -> Result<vk::Pipeline, String> {
    let vert = create_shader_module(dev, POST_VERT_SPV)?;
    let frag = create_shader_module(dev, BLOOM_FRAG_SPV)?;
    let entry = CString::new("main").unwrap();
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert)
            .name(&entry),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag)
            .name(&entry),
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        .cull_mode(vk::CullModeFlags::NONE);
    let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(false)
        .depth_write_enable(false);
    let blend_att = vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)
        .blend_enable(false);
    let color_blend = vk::PipelineColorBlendStateCreateInfo::default()
        .attachments(std::slice::from_ref(&blend_att));
    let dyn_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic_state =
        vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dyn_states);

    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterizer)
        .multisample_state(&multisampling)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&color_blend)
        .dynamic_state(&dynamic_state)
        .layout(layout)
        .render_pass(render_pass)
        .subpass(0);

    let res = unsafe { dev.create_graphics_pipelines(pipeline_cache, &[info], None) };
    unsafe {
        dev.destroy_shader_module(vert, None);
        dev.destroy_shader_module(frag, None);
    }
    res.map(|v| v[0])
        .map_err(|(_, e)| format!("Error creando bloom pipeline Vulkan 1.1: {e}"))
}

#[cfg(target_os = "android")]
fn create_post_pipeline(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline_cache: vk::PipelineCache,
) -> Result<vk::Pipeline, String> {
    let vert = create_shader_module(dev, POST_VERT_SPV)?;
    let frag = create_shader_module(dev, POST_FRAG_SPV)?;
    let entry = CString::new("main").unwrap();
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert)
            .name(&entry),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag)
            .name(&entry),
    ];

    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        .cull_mode(vk::CullModeFlags::NONE);
    let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(false)
        .depth_write_enable(false);
    let blend_att = vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)
        .blend_enable(false);
    let color_blend = vk::PipelineColorBlendStateCreateInfo::default()
        .attachments(std::slice::from_ref(&blend_att));
    let dyn_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic_state =
        vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dyn_states);

    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterizer)
        .multisample_state(&multisampling)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&color_blend)
        .dynamic_state(&dynamic_state)
        .layout(layout)
        .render_pass(render_pass)
        .subpass(0);

    let res = unsafe { dev.create_graphics_pipelines(pipeline_cache, &[info], None) };
    unsafe {
        dev.destroy_shader_module(vert, None);
        dev.destroy_shader_module(frag, None);
    }
    res.map(|v| v[0])
        .map_err(|(_, e)| format!("Error creando post pipeline Vulkan 1.1: {e}"))
}

#[cfg(target_os = "android")]
fn create_ui_pipeline(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline_cache: vk::PipelineCache,
) -> Result<vk::Pipeline, String> {
    let vert = create_shader_module(dev, UI_VERT_SPV)?;
    let frag = create_shader_module(dev, UI_FRAG_SPV)?;
    let entry = CString::new("main").unwrap();
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert)
            .name(&entry),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag)
            .name(&entry),
    ];

    let binding_desc = vk::VertexInputBindingDescription {
        binding: 0,
        stride: std::mem::size_of::<UiVertex>() as u32,
        input_rate: vk::VertexInputRate::VERTEX,
    };
    let attr_descs = [
        vk::VertexInputAttributeDescription {
            location: 0,
            binding: 0,
            format: vk::Format::R32G32_SFLOAT,
            offset: 0,
        },
        vk::VertexInputAttributeDescription {
            location: 1,
            binding: 0,
            format: vk::Format::R32G32_SFLOAT,
            offset: 8,
        },
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(std::slice::from_ref(&binding_desc))
        .vertex_attribute_descriptions(&attr_descs);
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        .cull_mode(vk::CullModeFlags::NONE);
    let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(false)
        .depth_write_enable(false);
    let blend_att = vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::ONE)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD);
    let color_blend = vk::PipelineColorBlendStateCreateInfo::default()
        .attachments(std::slice::from_ref(&blend_att));
    let dyn_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic_state =
        vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dyn_states);

    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterizer)
        .multisample_state(&multisampling)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&color_blend)
        .dynamic_state(&dynamic_state)
        .layout(layout)
        .render_pass(render_pass)
        .subpass(0);

    let res = unsafe { dev.create_graphics_pipelines(pipeline_cache, &[info], None) };
    unsafe {
        dev.destroy_shader_module(vert, None);
        dev.destroy_shader_module(frag, None);
    }
    res.map(|v| v[0])
        .map_err(|(_, e)| format!("Error creando UI pipeline Vulkan 1.1: {e}"))
}

#[cfg(target_os = "android")]
fn upload_buffer_data(
    ctx: &VulkanContext,
    data: &[u8],
    usage: vk::BufferUsageFlags,
) -> Result<(vk::Buffer, vk::DeviceMemory), String> {
    let size = data.len().max(4) as vk::DeviceSize;
    let (staging, staging_mem) = ctx.create_buffer(
        size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    unsafe {
        let ptr = ctx
            .device
            .map_memory(staging_mem, 0, size, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Error mapeando staging buffer: {e}"))?;
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr as *mut u8, data.len());
        ctx.device.unmap_memory(staging_mem);
    }
    let (buffer, memory) = ctx.create_buffer(
        size,
        usage | vk::BufferUsageFlags::TRANSFER_DST,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    )?;
    let cb = ctx.begin_single_time_commands()?;
    let copy = vk::BufferCopy {
        src_offset: 0,
        dst_offset: 0,
        size,
    };
    unsafe {
        ctx.device.cmd_copy_buffer(cb, staging, buffer, &[copy]);
    }
    ctx.end_single_time_commands(cb)?;
    unsafe {
        ctx.device.destroy_buffer(staging, None);
        ctx.device.free_memory(staging_mem, None);
    }
    Ok((buffer, memory))
}

#[cfg(target_os = "android")]
fn upload_texture_with_set(
    ctx: &VulkanContext,
    desc_set: vk::DescriptorSet,
    sampler: vk::Sampler,
    img: &DecodedImage,
    format: vk::Format,
    generate_mips: bool,
) -> Result<GpuTexture, String> {
    let width = img.width.max(1);
    let height = img.height.max(1);
    let size = img.pixels.len().max(4) as vk::DeviceSize;
    let can_mip = generate_mips && (width > 1 || height > 1) && ctx.supports_linear_blit(format);
    let mip_levels = if can_mip {
        (width.max(height) as f32).log2().floor() as u32 + 1
    } else {
        1
    };

    let (staging, staging_mem) = ctx.create_buffer(
        size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    unsafe {
        let ptr = ctx
            .device
            .map_memory(staging_mem, 0, size, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Error mapeando textura staging: {e}"))?;
        std::ptr::copy_nonoverlapping(img.pixels.as_ptr(), ptr as *mut u8, img.pixels.len());
        ctx.device.unmap_memory(staging_mem);
    }

    let mut usage = vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED;
    if can_mip {
        usage |= vk::ImageUsageFlags::TRANSFER_SRC;
    }
    let img_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .extent(vk::Extent3D {
            width,
            height,
            depth: 1,
        })
        .mip_levels(mip_levels)
        .array_layers(1)
        .format(format)
        .tiling(vk::ImageTiling::OPTIMAL)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .usage(usage)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .samples(vk::SampleCountFlags::TYPE_1);
    let image = unsafe { ctx.device.create_image(&img_info, None) }
        .map_err(|e| format!("Error creando VkImage de textura: {e}"))?;
    let reqs = unsafe { ctx.device.get_image_memory_requirements(image) };
    let mem_idx = ctx.find_memory_type(reqs.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let alloc = vk::MemoryAllocateInfo::default()
        .allocation_size(reqs.size)
        .memory_type_index(mem_idx);
    let memory = unsafe { ctx.device.allocate_memory(&alloc, None) }
        .map_err(|e| format!("Error reservando memoria de textura: {e}"))?;
    unsafe { ctx.device.bind_image_memory(image, memory, 0) }
        .map_err(|e| format!("Error enlazando memoria de textura: {e}"))?;

    let cb = ctx.begin_single_time_commands()?;
    transition_image_layout_mips(
        &ctx.device,
        cb,
        image,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        0,
        mip_levels,
    );
    let region = vk::BufferImageCopy {
        buffer_offset: 0,
        buffer_row_length: 0,
        buffer_image_height: 0,
        image_subresource: vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        },
        image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
        image_extent: vk::Extent3D {
            width,
            height,
            depth: 1,
        },
    };
    unsafe {
        ctx.device.cmd_copy_buffer_to_image(
            cb,
            staging,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[region],
        );
    }
    if mip_levels > 1 {
        generate_mipmaps(&ctx.device, cb, image, width as i32, height as i32, mip_levels);
    } else {
        transition_image_layout_mips(
            &ctx.device,
            cb,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            0,
            1,
        );
    }
    ctx.end_single_time_commands(cb)?;
    unsafe {
        ctx.device.destroy_buffer(staging, None);
        ctx.device.free_memory(staging_mem, None);
    }

    let view_info = vk::ImageViewCreateInfo::default()
        .image(image)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(format)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: mip_levels,
            base_array_layer: 0,
            layer_count: 1,
        });
    let view = unsafe { ctx.device.create_image_view(&view_info, None) }
        .map_err(|e| format!("Error creando VkImageView de textura: {e}"))?;
    update_texture_descriptor(&ctx.device, desc_set, sampler, view);

    Ok(GpuTexture {
        image,
        memory,
        view,
        desc_set,
        width,
        height,
    })
}

#[cfg(target_os = "android")]
fn upload_texture(
    ctx: &VulkanContext,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    img: &DecodedImage,
    format: vk::Format,
    generate_mips: bool,
) -> Result<GpuTexture, String> {
    let desc_set = unsafe {
        ctx.device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(pool)
                .set_layouts(std::slice::from_ref(&layout)),
        )
    }
    .map_err(|e| format!("Error asignando descriptor de textura: {e}"))?[0];
    upload_texture_with_set(ctx, desc_set, sampler, img, format, generate_mips)
}

#[cfg(target_os = "android")]
fn upload_model(
    ctx: &VulkanContext,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    model: &LoadedModel,
) -> Result<GpuModel, String> {
    let mut textures = Vec::with_capacity(model.images.len());
    for img in &model.images {
        textures.push(upload_texture(
            ctx,
            pool,
            layout,
            sampler,
            img,
            vk::Format::R8G8B8A8_SRGB,
            true,
        )?);
    }
    let mut primitives = Vec::with_capacity(model.primitives.len());
    for p in &model.primitives {
        if p.vertices.is_empty() || p.indices.is_empty() {
            continue;
        }
        let (vb, vbm) = upload_buffer_data(
            ctx,
            as_bytes(&p.vertices),
            vk::BufferUsageFlags::VERTEX_BUFFER,
        )?;
        let (ib, ibm) = upload_buffer_data(
            ctx,
            as_bytes(&p.indices),
            vk::BufferUsageFlags::INDEX_BUFFER,
        )?;
        primitives.push(GpuPrimitive {
            vertex_buffer: vb,
            vertex_memory: vbm,
            index_buffer: ib,
            index_memory: ibm,
            index_count: p.indices.len() as u32,
            texture_idx: p.base_color_image,
            base_color: p.base_color,
            metallic: p.metallic,
            roughness: p.roughness,
            emissive_strength: p.emissive_strength,
        });
    }
    Ok(GpuModel {
        primitives,
        textures,
    })
}

#[cfg(target_os = "android")]
fn transition_image_layout_mips(
    dev: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
    base_mip: u32,
    level_count: u32,
) {
    let (src_access, dst_access, src_stage, dst_stage) =
        if old_layout == vk::ImageLayout::UNDEFINED
            && new_layout == vk::ImageLayout::TRANSFER_DST_OPTIMAL
        {
            (
                vk::AccessFlags::empty(),
                vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
            )
        } else {
            (
                vk::AccessFlags::TRANSFER_WRITE,
                vk::AccessFlags::SHADER_READ,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
            )
        };
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(old_layout)
        .new_layout(new_layout)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: base_mip,
            level_count,
            base_array_layer: 0,
            layer_count: 1,
        })
        .src_access_mask(src_access)
        .dst_access_mask(dst_access);
    unsafe {
        dev.cmd_pipeline_barrier(
            cb,
            src_stage,
            dst_stage,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier],
        );
    }
}

#[cfg(target_os = "android")]
fn generate_mipmaps(
    dev: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    width: i32,
    height: i32,
    mip_levels: u32,
) {
    let mut mip_w = width;
    let mut mip_h = height;
    for level in 1..mip_levels {
        let mut barrier = vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .new_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: level - 1,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .dst_access_mask(vk::AccessFlags::TRANSFER_READ);
        unsafe {
            dev.cmd_pipeline_barrier(
                cb,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier],
            );
        }
        let next_w = (mip_w / 2).max(1);
        let next_h = (mip_h / 2).max(1);
        let blit = vk::ImageBlit {
            src_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: level - 1,
                base_array_layer: 0,
                layer_count: 1,
            },
            src_offsets: [
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D { x: mip_w, y: mip_h, z: 1 },
            ],
            dst_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: level,
                base_array_layer: 0,
                layer_count: 1,
            },
            dst_offsets: [
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D { x: next_w, y: next_h, z: 1 },
            ],
        };
        unsafe {
            dev.cmd_blit_image(
                cb,
                image,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[blit],
                vk::Filter::LINEAR,
            );
        }
        barrier.old_layout = vk::ImageLayout::TRANSFER_SRC_OPTIMAL;
        barrier.new_layout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
        barrier.src_access_mask = vk::AccessFlags::TRANSFER_READ;
        barrier.dst_access_mask = vk::AccessFlags::SHADER_READ;
        unsafe {
            dev.cmd_pipeline_barrier(
                cb,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier],
            );
        }
        mip_w = next_w;
        mip_h = next_h;
    }
    let last_barrier = vk::ImageMemoryBarrier::default()
        .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: mip_levels - 1,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        })
        .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
        .dst_access_mask(vk::AccessFlags::SHADER_READ);
    unsafe {
        dev.cmd_pipeline_barrier(
            cb,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[last_barrier],
        );
    }
}

#[cfg(target_os = "android")]
unsafe fn destroy_texture(dev: &ash::Device, tex: &GpuTexture) {
    unsafe {
        dev.destroy_image_view(tex.view, None);
        dev.destroy_image(tex.image, None);
        dev.free_memory(tex.memory, None);
    }
}
