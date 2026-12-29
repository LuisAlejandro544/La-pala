//! Renderizador orquestador estricto **Vulkan 1.1** para Android 64 bits (`arm64-v8a`).
//! Modularizado junto a:
//! - `types`: structs std140, push constants (<= 128 B) y modelos de escena.
//! - `gpu_resources`: buffers, texturas con mipmaps GPU, samplers y render targets.
//! - `pipelines`: creación de shaders SPIR-V y pipelines Vulkan 1.1.
//! - `scene_pass`: cámara cinemática, matrices Vulkan y empaquetado de 12 luces.
//! - `ui_text`: resolución de textos, prompts y slider de volumen/sensibilidad.

#[cfg(target_os = "android")]
use super::gpu_alloc::{GpuAllocation, GpuMemoryPool};
#[cfg(target_os = "android")]
use super::gpu_resources::*;
#[cfg(target_os = "android")]
use super::pipelines::*;
#[cfg(target_os = "android")]
use super::scene_pass::*;
#[cfg(target_os = "android")]
use super::types::*;
#[cfg(target_os = "android")]
pub use super::types::SceneModels;
#[cfg(target_os = "android")]
use super::ui_text::*;
#[cfg(target_os = "android")]
use crate::assets::DecodedImage;
#[cfg(target_os = "android")]
use crate::game::{GameSimulation, InteractTarget, ScreenId, StoryStage, screen_lua_name};
#[cfg(target_os = "android")]
use crate::lua_ui::anim::evaluate_element_anim;
#[cfg(target_os = "android")]
use crate::lua_ui::layout_solver::resolve_screen_layout;
#[cfg(target_os = "android")]
use crate::lua_ui::{nine_slice_asset_key, normalize_asset_key, LuaUiRuntime, UiElement, UiKind};
#[cfg(target_os = "android")]
use crate::vulkan::device::VulkanContext;
#[cfg(target_os = "android")]
use crate::vulkan::font::{rasterize_text_styled, FontRole};
#[cfg(target_os = "android")]
use ash::vk;
#[cfg(target_os = "android")]
use glam::{Mat4, Vec3};
#[cfg(target_os = "android")]
use std::collections::HashMap;


#[cfg(target_os = "android")]
const MAX_TEXT_CACHE_ENTRIES: usize = 160;

#[cfg(target_os = "android")]
const SHADOW_MAP_SIZE: u32 = 1024;

#[cfg(target_os = "android")]
fn pre_rot_from_deg(deg: f32) -> [f32; 4] {
    let rad = deg.to_radians();
    [rad.cos(), rad.sin(), 0.0, 0.0]
}

#[cfg(target_os = "android")]
pub struct VulkanRenderer {
    pub ctx: VulkanContext,
    mem_pool: GpuMemoryPool,
    pipeline_cache: vk::PipelineCache,
    pipeline_cache_path: Option<std::path::PathBuf>,
    hdr_format: vk::Format,
    pre_rot_vec: [f32; 4],
    descriptor_pool: vk::DescriptorPool,
    scene_set_layout: vk::DescriptorSetLayout,
    material_set_layout: vk::DescriptorSetLayout,
    tex_set_layout: vk::DescriptorSetLayout,
    shadow_render_pass: vk::RenderPass,
    shadow_target: ShadowTarget,
    shadow_sampler: vk::Sampler,
    shadow_pipeline_layout: vk::PipelineLayout,
    shadow_pipeline: vk::Pipeline,
    offscreen_render_pass: vk::RenderPass,
    offscreen: OffscreenTarget,
    offscreen_color_set: vk::DescriptorSet,
    bloom_render_pass: vk::RenderPass,
    bloom_tmp: BloomTarget,
    bloom_tmp_set: vk::DescriptorSet,
    bloom_target: BloomTarget,
    bloom_color_set: vk::DescriptorSet,
    last_render_scale: f32,
    mesh_pipeline_layout: vk::PipelineLayout,
    mesh_pipelines: [vk::Pipeline; 5],
    bloom_pipeline_layout: vk::PipelineLayout,
    bloom_pipeline: vk::Pipeline,
    post_pipeline_layout: vk::PipelineLayout,
    post_pipelines: [vk::Pipeline; 5],
    ui_pipeline_layout: vk::PipelineLayout,
    ui_pipeline: vk::Pipeline,
    sampler_repeat: vk::Sampler,
    sampler_clamp_3d: vk::Sampler,
    sampler_clamp: vk::Sampler,
    scene_buffers: [vk::Buffer; FRAMES_IN_FLIGHT],
    scene_memories: [vk::DeviceMemory; FRAMES_IN_FLIGHT],
    scene_ptrs: [*mut std::ffi::c_void; FRAMES_IN_FLIGHT],
    scene_sets: [vk::DescriptorSet; FRAMES_IN_FLIGHT],
    ui_vb: vk::Buffer,
    ui_vb_alloc: GpuAllocation,
    ui_ib: vk::Buffer,
    ui_ib_alloc: GpuAllocation,
    white_tex: GpuTexture,
    flat_normal_tex: GpuTexture,
    house: Option<GpuModel>,
    door_bedroom: Option<GpuModel>,
    door_front: Option<GpuModel>,
    door_patio: Option<GpuModel>,
    door_wardrobe: Option<GpuModel>,
    window_sash: Option<GpuModel>,
    attic_ladder: Option<GpuModel>,
    box_closed: Option<GpuModel>,
    box_open: Option<GpuModel>,
    spade: Option<GpuModel>,
    phone: Option<GpuModel>,
    job_app: Option<GpuModel>,
    job_app_chapala: Option<GpuModel>,
    vintage_radio: Option<GpuModel>,
    city: Option<GpuModel>,
    svg_textures: HashMap<String, GpuTexture>,
    text_cache: HashMap<String, (GpuTexture, usize, u64)>,
    text_frame_counter: u64,
    free_text_desc_sets: Vec<vk::DescriptorSet>,
    deferred_destroy_textures: [Vec<(GpuTexture, bool)>; FRAMES_IN_FLIGHT],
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
pub(crate) const TOTAL_SCENE_MODELS: usize = 15;

#[cfg(target_os = "android")]
impl VulkanRenderer {
    /// Sube un modelo 3D pendiente por índice (0..15) sin congelar la barra de carga.
    pub fn upload_next_model(&mut self, models: &SceneModels, index: usize) {
        let ktx_map = &models.compressed_ktx;
        let upload_one = |opt: &Option<crate::assets::LoadedModel>,
                          samp: vk::Sampler,
                          pool: &mut GpuMemoryPool| {
            opt.as_ref().and_then(|m| {
                upload_model(
                    &self.ctx,
                    pool,
                    self.descriptor_pool,
                    self.material_set_layout,
                    samp,
                    self.white_tex.view,
                    self.flat_normal_tex.view,
                    m,
                    ktx_map,
                )
                .ok()
            })
        };
        match index {
            0 if self.house.is_none() => {
                self.house = upload_one(&models.house, self.sampler_repeat, &mut self.mem_pool);
            }
            1 if self.city.is_none() => {
                self.city = upload_one(&models.city, self.sampler_repeat, &mut self.mem_pool);
            }
            2 if self.door_bedroom.is_none() => {
                self.door_bedroom = upload_one(&models.door_bedroom, self.sampler_repeat, &mut self.mem_pool);
            }
            3 if self.door_front.is_none() => {
                self.door_front = upload_one(&models.door_front, self.sampler_repeat, &mut self.mem_pool);
            }
            4 if self.door_patio.is_none() => {
                self.door_patio = upload_one(&models.door_patio, self.sampler_repeat, &mut self.mem_pool);
            }
            5 if self.door_wardrobe.is_none() => {
                self.door_wardrobe = upload_one(&models.door_wardrobe, self.sampler_repeat, &mut self.mem_pool);
            }
            6 if self.window_sash.is_none() => {
                self.window_sash = upload_one(&models.window_sash, self.sampler_repeat, &mut self.mem_pool);
            }
            7 if self.attic_ladder.is_none() => {
                self.attic_ladder = upload_one(&models.attic_ladder, self.sampler_repeat, &mut self.mem_pool);
            }
            8 if self.box_closed.is_none() => {
                self.box_closed = upload_one(&models.box_closed, self.sampler_repeat, &mut self.mem_pool);
            }
            9 if self.box_open.is_none() => {
                self.box_open = upload_one(&models.box_open, self.sampler_repeat, &mut self.mem_pool);
            }
            10 if self.spade.is_none() => {
                self.spade = upload_one(&models.spade, self.sampler_repeat, &mut self.mem_pool);
            }
            11 if self.phone.is_none() => {
                self.phone = upload_one(&models.phone, self.sampler_clamp_3d, &mut self.mem_pool);
            }
            12 if self.job_app.is_none() => {
                self.job_app = upload_one(&models.job_app, self.sampler_clamp_3d, &mut self.mem_pool);
            }
            13 if self.job_app_chapala.is_none() => {
                self.job_app_chapala = upload_one(&models.job_app_chapala, self.sampler_clamp_3d, &mut self.mem_pool);
            }
            14 if self.vintage_radio.is_none() => {
                self.vintage_radio = upload_one(&models.vintage_radio, self.sampler_clamp_3d, &mut self.mem_pool);
            }
            _ => {}
        }
    }

    pub fn new(
        ctx: VulkanContext,
        models: &SceneModels,
        ui: &LuaUiRuntime,
        cache_dir: Option<&std::path::Path>,
    ) -> Result<Self, String> {
        if SHADOW_VERT_SPV.is_empty()
            || MESH_VERT_SPV.is_empty()
            || MESH_FRAG_SPV.is_empty()
            || BLOOM_FRAG_SPV.is_empty()
            || POST_VERT_SPV.is_empty()
            || POST_SWAP_VERT_SPV.is_empty()
            || POST_FRAG_SPV.is_empty()
            || UI_VERT_SPV.is_empty()
            || UI_FRAG_SPV.is_empty()
        {
            return Err("Shaders SPIR-V Vulkan 1.1 vacíos; verifica glslc en el build.".to_string());
        }

        let dev = &ctx.device;
        let mut mem_pool = GpuMemoryPool::new();
        let pre_rot_vec = pre_rot_from_deg(ctx.swapchain.pre_rotate_z_deg);

        // Descriptor layouts:
        // set = 0 (escena): binding 0 = SceneUniform UBO, binding 1 = Shadow Map linterna
        let scene_bindings = [
            vk::DescriptorSetLayoutBinding::default()
                .binding(0)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(1)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        ];
        let scene_set_layout = unsafe {
            dev.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&scene_bindings),
                None,
            )
        }
        .map_err(|e| format!("Error creando scene_set_layout: {e}"))?;

        // set = 1 (material PBR): binding 0 = albedo (SRGB), 1 = normal (UNORM), 2 = MR (UNORM)
        let material_bindings = [
            vk::DescriptorSetLayoutBinding::default()
                .binding(0)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(1)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(2)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        ];
        let material_set_layout = unsafe {
            dev.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&material_bindings),
                None,
            )
        }
        .map_err(|e| format!("Error creando material_set_layout: {e}"))?;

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

        // Pool amplio para materiales PBR (3 bindings c/u), shadow map, bloom separable, SVGs y texto LRU
        let pool_sizes = [
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_BUFFER,
                descriptor_count: 8,
            },
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                descriptor_count: 1536,
            },
        ];
        let descriptor_pool = unsafe {
            dev.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .pool_sizes(&pool_sizes)
                    .max_sets(1200),
                None,
            )
        }
        .map_err(|e| format!("Error creando descriptor pool: {e}"))?;

        // Persistencia en disco de VkPipelineCache para acelerar arranques posteriores.
        let pipeline_cache_path = cache_dir.map(|d| d.join("vk_pipeline_cache.bin"));
        let initial_cache_bytes = pipeline_cache_path
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .filter(|b| b.len() >= 16);
        let cache_info = match initial_cache_bytes.as_deref() {
            Some(bytes) => vk::PipelineCacheCreateInfo::default().initial_data(bytes),
            None => vk::PipelineCacheCreateInfo::default(),
        };
        let pipeline_cache = unsafe { dev.create_pipeline_cache(&cache_info, None) }
            .or_else(|_| unsafe {
                dev.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default(), None)
            })
            .unwrap_or(vk::PipelineCache::null());
        drop(initial_cache_bytes);

        let sampler_repeat = create_sampler(dev, vk::SamplerAddressMode::REPEAT, ctx.max_anisotropy)?;
        let sampler_clamp_3d =
            create_sampler(dev, vk::SamplerAddressMode::CLAMP_TO_EDGE, ctx.max_anisotropy)?;
        let sampler_clamp = create_sampler(dev, vk::SamplerAddressMode::CLAMP_TO_EDGE, 0.0)?;

        // Pase de sombras de la linterna (1024x1024, Hardware PCF sampler2DShadow)
        let (shadow_depth_fmt, shadow_linear) = ctx.find_shadow_depth_format();
        let shadow_sampler = create_shadow_sampler(dev, shadow_linear)?;
        let shadow_render_pass = create_shadow_render_pass(dev, shadow_depth_fmt)?;
        let shadow_target =
            create_shadow_target(&ctx, shadow_render_pass, shadow_depth_fmt, SHADOW_MAP_SIZE)?;

        // Render pass y target offscreen HDR lineal real (B10G11R11 -> RGBA16F -> RGBA8)
        let hdr_format = ctx.find_hdr_color_format();
        log::info!(
            "Pipeline HDR activo: formato={hdr_format:?}, shadow_fmt={shadow_depth_fmt:?}, pcf_lineal={shadow_linear}"
        );
        let offscreen_render_pass =
            create_offscreen_render_pass(dev, hdr_format, ctx.swapchain.depth_format)?;
        let initial_scale = 0.72_f32; // Preset MEDIO optimizado por defecto
        let logical_ext = ctx.logical_extent();
        let off_extent = calc_offscreen_extent(logical_ext, initial_scale);
        let offscreen =
            create_offscreen_target(&ctx, offscreen_render_pass, hdr_format, off_extent)?;

        // Render pass y par de targets ping-pong HDR para bloom gaussiano separable en 1/4 res
        let bloom_render_pass = create_bloom_render_pass(dev, hdr_format)?;
        let bloom_extent = calc_bloom_extent(off_extent);
        let bloom_tmp = create_bloom_target(&ctx, bloom_render_pass, hdr_format, bloom_extent)?;
        let bloom_target = create_bloom_target(&ctx, bloom_render_pass, hdr_format, bloom_extent)?;

        let tex_triple_layouts = [tex_set_layout, tex_set_layout, tex_set_layout];
        let off_sets = unsafe {
            dev.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(descriptor_pool)
                    .set_layouts(&tex_triple_layouts),
            )
        }
        .map_err(|e| format!("Error asignando descriptores offscreen/bloom: {e}"))?;
        let offscreen_color_set = off_sets[0];
        let bloom_tmp_set = off_sets[1];
        let bloom_color_set = off_sets[2];
        update_texture_descriptor(dev, offscreen_color_set, sampler_clamp, offscreen.color_view);
        update_texture_descriptor(dev, bloom_tmp_set, sampler_clamp, bloom_tmp.color_view);
        update_texture_descriptor(dev, bloom_color_set, sampler_clamp, bloom_target.color_view);

        // Pipeline layouts (64B Shadow, 112B 3D PBR, 32B Bloom, 48B Post, 32B UI — todos <= 128B Vulkan 1.1)
        let shadow_push_range = vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::VERTEX,
            offset: 0,
            size: std::mem::size_of::<ShadowPush>() as u32,
        };
        let shadow_pipeline_layout = unsafe {
            dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(std::slice::from_ref(&scene_set_layout))
                    .push_constant_ranges(std::slice::from_ref(&shadow_push_range)),
                None,
            )
        }
        .map_err(|e| format!("Error creando shadow_pipeline_layout: {e}"))?;

        let mesh_push_range = vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
            offset: 0,
            size: std::mem::size_of::<ObjectPush>() as u32,
        };
        let mesh_layouts = [scene_set_layout, material_set_layout];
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
            stage_flags: vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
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

        // Pipelines con PipelineCache persistente y Specialization Constants (5 presets: Patata..Max)
        let shadow_pipeline =
            create_shadow_pipeline(dev, shadow_render_pass, shadow_pipeline_layout, pipeline_cache)?;
        let mesh_pipelines =
            create_mesh_pipelines(dev, offscreen_render_pass, mesh_pipeline_layout, pipeline_cache)?;
        let bloom_pipeline =
            create_bloom_pipeline(dev, bloom_render_pass, bloom_pipeline_layout, pipeline_cache)?;
        let post_pipelines =
            create_post_pipelines(dev, ctx.render_pass, post_pipeline_layout, pipeline_cache)?;
        let ui_pipeline =
            create_ui_pipeline(dev, ctx.render_pass, ui_pipeline_layout, pipeline_cache)?;

        // Persistimos la caché de pipelines apenas terminan de compilarse para no perderla
        // si el usuario fuerza el cierre o Android mata el proceso antes de `Drop`.
        if pipeline_cache != vk::PipelineCache::null() {
            if let Some(ref path) = pipeline_cache_path {
                persist_pipeline_cache(dev, pipeline_cache, path);
            }
        }

        // Scene UBOs (592 bytes cada uno)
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
            update_scene_shadow_descriptor(
                dev,
                scene_sets[i],
                shadow_sampler,
                shadow_target.depth_view,
            );
        }

        // Quads 2D para UI Vulkan 1.1:
        // - Quad 0 (indices 0..6): UV completo [0..1]x[0..1] para iconos, texto y fondos.
        // - Quads 1..=9 (indices 6..60): malla 3x3 con UV [0, 0.25, 0.75, 1.0] para paneles 9-slice sin deformación.
        let mut quad_verts: Vec<UiVertex> = Vec::with_capacity(40);
        let mut quad_idx: Vec<u32> = Vec::with_capacity(60);
        let push_uv_quad = |verts: &mut Vec<UiVertex>, idxs: &mut Vec<u32>, u0: f32, v0: f32, u1: f32, v1: f32| {
            let base = verts.len() as u32;
            verts.push(UiVertex { pos: [0.0, 0.0], uv: [u0, v0] });
            verts.push(UiVertex { pos: [1.0, 0.0], uv: [u1, v0] });
            verts.push(UiVertex { pos: [1.0, 1.0], uv: [u1, v1] });
            verts.push(UiVertex { pos: [0.0, 1.0], uv: [u0, v1] });
            idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        push_uv_quad(&mut quad_verts, &mut quad_idx, 0.0, 0.0, 1.0, 1.0);
        let uv_stops = [0.0_f32, 0.25, 0.75, 1.0];
        for r in 0..3 {
            for c in 0..3 {
                push_uv_quad(
                    &mut quad_verts,
                    &mut quad_idx,
                    uv_stops[c],
                    uv_stops[r],
                    uv_stops[c + 1],
                    uv_stops[r + 1],
                );
            }
        }
        let (ui_vb, ui_vb_alloc) = upload_buffer_data(
            &ctx,
            &mut mem_pool,
            as_bytes(&quad_verts),
            vk::BufferUsageFlags::VERTEX_BUFFER,
        )?;
        let (ui_ib, ui_ib_alloc) = upload_buffer_data(
            &ctx,
            &mut mem_pool,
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
            &mut mem_pool,
            descriptor_pool,
            tex_set_layout,
            sampler_clamp,
            &white_img,
            vk::Format::R8G8B8A8_UNORM,
            false,
        )?;

        let flat_normal_img = DecodedImage {
            width: 1,
            height: 1,
            pixels: vec![128, 128, 255, 255],
        };
        let flat_normal_tex = upload_texture_raw(
            &ctx,
            &mut mem_pool,
            &flat_normal_img,
            vk::Format::R8G8B8A8_UNORM,
            false,
        )?;

        // Slots persistentes de descriptor para el diálogo máquina de escribir (cero fugas de pool)
        let tex_pair_layouts = [tex_set_layout, tex_set_layout];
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

        // Sube los 13 modelos .glb prefiriendo texturas KTX1 comprimidas (ASTC/ETC2) con respaldo PNG
        let ktx_map = &models.compressed_ktx;
        let mut load_gpu_model = |opt: &Option<crate::assets::LoadedModel>, samp: vk::Sampler| {
            opt.as_ref().and_then(|m| {
                upload_model(
                    &ctx,
                    &mut mem_pool,
                    descriptor_pool,
                    material_set_layout,
                    samp,
                    white_tex.view,
                    flat_normal_tex.view,
                    m,
                    ktx_map,
                )
                .ok()
            })
        };
        let house = load_gpu_model(&models.house, sampler_repeat);
        let door_bedroom = load_gpu_model(&models.door_bedroom, sampler_repeat);
        let door_front = load_gpu_model(&models.door_front, sampler_repeat);
        let door_patio = load_gpu_model(&models.door_patio, sampler_repeat);
        let door_wardrobe = load_gpu_model(&models.door_wardrobe, sampler_repeat);
        let window_sash = load_gpu_model(&models.window_sash, sampler_repeat);
        let attic_ladder = load_gpu_model(&models.attic_ladder, sampler_repeat);
        let box_closed = load_gpu_model(&models.box_closed, sampler_repeat);
        let box_open = load_gpu_model(&models.box_open, sampler_repeat);
        let spade = load_gpu_model(&models.spade, sampler_repeat);
        let phone = load_gpu_model(&models.phone, sampler_clamp_3d);
        let job_app = load_gpu_model(&models.job_app, sampler_clamp_3d);
        let job_app_chapala = load_gpu_model(&models.job_app_chapala, sampler_clamp_3d);
        let vintage_radio = load_gpu_model(&models.vintage_radio, sampler_clamp_3d);
        let city = load_gpu_model(&models.city, sampler_repeat);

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
                &mut mem_pool,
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

        let pending_extent = (ctx.logical_extent().width, ctx.logical_extent().height);

        Ok(Self {
            ctx,
            mem_pool,
            pipeline_cache,
            pipeline_cache_path,
            hdr_format,
            pre_rot_vec,
            descriptor_pool,
            scene_set_layout,
            material_set_layout,
            tex_set_layout,
            shadow_render_pass,
            shadow_target,
            shadow_sampler,
            shadow_pipeline_layout,
            shadow_pipeline,
            offscreen_render_pass,
            offscreen,
            offscreen_color_set,
            bloom_render_pass,
            bloom_tmp,
            bloom_tmp_set,
            bloom_target,
            bloom_color_set,
            last_render_scale: initial_scale,
            mesh_pipeline_layout,
            mesh_pipelines,
            bloom_pipeline_layout,
            bloom_pipeline,
            post_pipeline_layout,
            post_pipelines,
            ui_pipeline_layout,
            ui_pipeline,
            sampler_repeat,
            sampler_clamp_3d,
            sampler_clamp,
            scene_buffers,
            scene_memories,
            scene_ptrs,
            scene_sets,
            ui_vb,
            ui_vb_alloc,
            ui_ib,
            ui_ib_alloc,
            white_tex,
            flat_normal_tex,
            house,
            door_bedroom,
            door_front,
            door_patio,
            door_wardrobe,
            window_sash,
            attic_ladder,
            box_closed,
            box_open,
            spade,
            phone,
            job_app,
            job_app_chapala,
            vintage_radio,
            city,
            svg_textures,
            text_cache: HashMap::new(),
            text_frame_counter: 0,
            free_text_desc_sets: Vec::new(),
            deferred_destroy_textures: [Vec::new(), Vec::new()],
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
        let e = self.ctx.logical_extent();
        (e.width.max(1) as f32, e.height.max(1) as f32)
    }

    fn flush_deferred_textures(&mut self, frame: usize) {
        let dev = &self.ctx.device;
        let pending = std::mem::take(&mut self.deferred_destroy_textures[frame]);
        for (tex, reuse_desc) in pending {
            unsafe {
                destroy_texture(dev, &mut self.mem_pool, &tex);
            }
            if reuse_desc && tex.desc_set != vk::DescriptorSet::null() {
                self.free_text_desc_sets.push(tex.desc_set);
            }
        }
    }

    fn recreate_offscreen(&mut self, scale: f32) -> Result<(), String> {
        unsafe {
            let _ = self.ctx.device.device_wait_idle();
        }
        let next_extent = calc_offscreen_extent(self.ctx.logical_extent(), scale);
        let new_target = create_offscreen_target(
            &self.ctx,
            self.offscreen_render_pass,
            self.hdr_format,
            next_extent,
        )?;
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
        let new_bloom_tmp = create_bloom_target(
            &self.ctx,
            self.bloom_render_pass,
            self.hdr_format,
            next_bloom_ext,
        )?;
        let old_bloom_tmp = std::mem::replace(&mut self.bloom_tmp, new_bloom_tmp);
        unsafe {
            destroy_bloom_target(&self.ctx.device, &old_bloom_tmp);
        }
        update_texture_descriptor(
            &self.ctx.device,
            self.bloom_tmp_set,
            self.sampler_clamp,
            self.bloom_tmp.color_view,
        );

        let new_bloom = create_bloom_target(
            &self.ctx,
            self.bloom_render_pass,
            self.hdr_format,
            next_bloom_ext,
        )?;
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
        self.pre_rot_vec = pre_rot_from_deg(self.ctx.swapchain.pre_rotate_z_deg);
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

    fn ensure_text_texture(&mut self, text: &str, role: FontRole, wrap_chars: usize, align: &str) {
        if text.is_empty() {
            return;
        }
        let key = text_cache_key(text, role, wrap_chars);
        if let Some(entry) = self.text_cache.get_mut(&key) {
            entry.2 = self.text_frame_counter;
            return;
        }

        // Reutiliza primero un descriptor libre; si el caché llegó al tope, difiere la destrucción
        // del menos usado hasta que el fence de este slot termine (cero stalls por device_wait_idle).
        let reused_set = self.free_text_desc_sets.pop();
        if reused_set.is_none() && self.text_cache.len() >= MAX_TEXT_CACHE_ENTRIES {
            let evict_key = self
                .text_cache
                .iter()
                .filter(|(_, (_, _, last_used))| *last_used < self.text_frame_counter)
                .min_by_key(|(_, (_, _, last_used))| *last_used)
                .map(|(k, _)| k.clone());
            if let Some(old_key) = evict_key {
                if let Some((old_tex, _, _)) = self.text_cache.remove(&old_key) {
                    self.deferred_destroy_textures[self.current_frame].push((old_tex, true));
                }
            } else {
                return;
            }
        }

        // Escala 3x para respaldo bitmap y atlas anti-aliased multi-peso cuando está cargado
        let (img, line_count) = rasterize_text_styled(text, role, 3, wrap_chars, align);
        let decoded = DecodedImage {
            width: img.width,
            height: img.height,
            pixels: img.pixels,
        };
        let upload_res = if let Some(desc_set) = reused_set {
            upload_texture_with_set(
                &self.ctx,
                &mut self.mem_pool,
                desc_set,
                self.sampler_clamp,
                &decoded,
                vk::Format::R8G8B8A8_UNORM,
                false,
            )
            .map_err(|e| (Some(desc_set), e))
        } else {
            upload_texture(
                &self.ctx,
                &mut self.mem_pool,
                self.descriptor_pool,
                self.tex_set_layout,
                self.sampler_clamp,
                &decoded,
                vk::Format::R8G8B8A8_UNORM,
                false,
            )
            .map_err(|e| (None, e))
        };
        match upload_res {
            Ok(tex) => {
                self.text_cache
                    .insert(key, (tex, line_count, self.text_frame_counter));
            }
            Err((maybe_set, err)) => {
                if let Some(ds) = maybe_set {
                    self.free_text_desc_sets.push(ds);
                }
                log::warn!("No se pudo subir textura de texto '{text}': {err}");
            }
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
            // Este método solo se llama tras wait_for_fences sobre el mismo slot `frame`.
            unsafe {
                destroy_texture(&self.ctx.device, &mut self.mem_pool, &old_tex);
            }
        }
        if let Some(text) = want {
            let (img, line_count) = rasterize_text_styled(
                &text,
                FontRole::Normal,
                3,
                element_wrap_chars("subtitle_txt"),
                "center",
            );
            let decoded = DecodedImage {
                width: img.width,
                height: img.height,
                pixels: img.pixels,
            };
            if let Ok(tex) = upload_texture_with_set(
                &self.ctx,
                &mut self.mem_pool,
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

        // Pre-genera texturas de texto estáticas recorriendo el árbol responsivo (Flexbox + anclajes)
        let logical_pre = self.ctx.logical_extent();
        let aspect_pre = (logical_pre.width.max(1) as f32) / (logical_pre.height.max(1) as f32);
        let scr_name = screen_lua_name(sim.screen);
        let mut needed_texts: Vec<(String, FontRole, usize, String)> = Vec::new();
        if let Some(scr) = ui.screens.get(scr_name) {
            let resolved = resolve_screen_layout(
                scr,
                aspect_pre,
                ui.safe_insets,
                |cond| sim.is_visible(cond),
                |el| self.lookup_element_svg_aspect(el),
            );
            for item in resolved {
                let el = item.element;
                if el.id == "subtitle_txt" {
                    continue;
                }
                let role = element_font_role(el);
                if el.id == "logo" {
                    needed_texts.push(("LA PALA".to_string(), FontRole::Title, DEFAULT_TEXT_WRAP, "center".to_string()));
                }
                if let Some(t) = resolve_element_text(el, sim, ui) {
                    needed_texts.push((t, role, element_wrap_chars(&el.id), el.align.clone()));
                }
            }
        }
        self.text_frame_counter = self.text_frame_counter.saturating_add(1);
        // Marca primero como usados los textos ya cacheados del frame actual para que la
        // evicción LRU nunca descarte una etiqueta visible en este mismo frame.
        for (t, role, wrap, _) in &needed_texts {
            let key = text_cache_key(t, *role, *wrap);
            if let Some(entry) = self.text_cache.get_mut(&key) {
                entry.2 = self.text_frame_counter;
            }
        }
        for (t, role, wrap, align) in needed_texts {
            self.ensure_text_texture(&t, role, wrap, &align);
        }

        let frame = self.current_frame;
        let fence = self.in_flight_fences[frame];
        unsafe {
            self.ctx
                .device
                .wait_for_fences(&[fence], true, u64::MAX)
                .map_err(|e| format!("Error esperando fence: {e}"))?;
        }

        // Libera texturas diferidas y actualiza diálogo solo cuando la GPU terminó con este slot
        self.flush_deferred_textures(frame);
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
        let logical_extent = self.ctx.logical_extent();
        let off_extent = self.offscreen.extent;
        let aspect = (logical_extent.width.max(1) as f32) / (logical_extent.height.max(1) as f32);
        let (eye, target, cam_yaw_rad, cam_pitch_rad, cam_roll_rad) = compute_camera(sim);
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
        let sprint_fov = sim.sprint_blend * 5.8
            + if sim.story.stage == StoryStage::WindowTripCinematic
                && sim.trip_timer >= crate::game::tick::WINDOW_OPEN_SECS
                && sim.trip_timer < crate::game::tick::SPRINT_END_SECS
            {
                5.5
            } else {
                0.0
            };
        let fov_deg = (sim.fov_deg + sim.camera_fov_boost + sprint_fov - zoom_in).clamp(36.0, 130.0);
        let view = look_at_rh_roll(eye, target, cam_roll_rad);
        // En la ciudad nocturna ampliamos z_far y suavizamos la niebla para ver calles y letreros
        let in_city_view = sim.city_unlocked
            || matches!(
                sim.story.stage,
                StoryStage::WindowTripCinematic
                    | StoryStage::NightmareJumpscare
                    | StoryStage::DreamCityRoam
                    | StoryStage::ChapalaEnterCutscene
                    | StoryStage::ChapalaEscape
                    | StoryStage::ChapalaScreamer
                    | StoryStage::WorkMeterFull
            );
        let z_far = if in_city_view { 155.0 } else { 38.0 };
        let fog_density = if in_city_view { 0.022 } else { 0.068 };
        let proj = perspective_vk(fov_deg.to_radians(), aspect, 0.14, z_far);
        let view_proj = proj * view;

        let (light_pos, light_col, active_lights) = pack_scene_lights(sim, eye);
        let effective_lights = active_lights.min(sim.quality.max_lights() as usize);
        let q_level = sim.quality.shader_level();
        let q_idx = (q_level.round() as usize).min(4);
        let shadow_enabled = sim.flashlight_on && sim.flashlight_available && q_level >= 2.0;
        let shadow_pos = eye + cam_forward * 0.05 - Vec3::Y * 0.06;
        let light_view = look_at_rh_roll(shadow_pos, shadow_pos + cam_forward, 0.0);
        let light_proj = perspective_vk(92.0_f32.to_radians(), 1.0, 0.30, 26.0);
        let light_view_proj = light_proj * light_view;
        let inv_shadow_res = 1.0 / (self.shadow_target.extent.width.max(1) as f32);

        let ubo = SceneUniform {
            view_proj: view_proj.to_cols_array_2d(),
            light_view_proj: light_view_proj.to_cols_array_2d(),
            cam_pos: [eye.x, eye.y, eye.z, 1.0],
            cam_dir: [cam_forward.x, cam_forward.y, cam_forward.z, 0.0],
            fog_params: [0.015, 0.020, 0.036, fog_density],
            render_flags: [
                effective_lights as f32,
                q_level,
                sim.time_sec,
                if sim.flashlight_on && sim.flashlight_available { 1.0 } else { 0.0 },
            ],
            shadow_params: [
                if shadow_enabled { 1.0 } else { 0.0 },
                inv_shadow_res,
                1.0,
                0.0,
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

        // Posiciones compartidas entre el pase de sombras (Pass 0) y el pase 3D PBR (Pass 1)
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

        let cb = self.command_buffers[frame];
        unsafe {
            dev.reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())
                .map_err(|e| format!("Error reseteando command buffer: {e}"))?;
            dev.begin_command_buffer(cb, &vk::CommandBufferBeginInfo::default())
                .map_err(|e| format!("Error iniciando command buffer: {e}"))?;

            let skip_3d = sim.screen == ScreenId::Loading
                && sim.loading_mode == crate::game::LoadingMode::Startup;
            let use_bloom = !skip_3d && sim.filters.bloom && q_level >= 1.0;

            // === PASE 0: SHADOW MAP DE LA LINTERNA (solo en MEDIO..MAX con linterna encendida) ===
            if !skip_3d && shadow_enabled {
                let clear_shadow = [vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                }];
                let sh_ext = self.shadow_target.extent;
                let rp_shadow = vk::RenderPassBeginInfo::default()
                    .render_pass(self.shadow_render_pass)
                    .framebuffer(self.shadow_target.framebuffer)
                    .render_area(vk::Rect2D {
                        offset: vk::Offset2D { x: 0, y: 0 },
                        extent: sh_ext,
                    })
                    .clear_values(&clear_shadow);
                dev.cmd_begin_render_pass(cb, &rp_shadow, vk::SubpassContents::INLINE);
                let vp_sh = vk::Viewport {
                    x: 0.0,
                    y: 0.0,
                    width: sh_ext.width as f32,
                    height: sh_ext.height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                };
                let sc_sh = vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: sh_ext,
                };
                dev.cmd_set_viewport(cb, 0, &[vp_sh]);
                dev.cmd_set_scissor(cb, 0, &[sc_sh]);
                dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.shadow_pipeline);
                dev.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.shadow_pipeline_layout,
                    0,
                    &[self.scene_sets[frame]],
                    &[],
                );

                if let Some(house) = &self.house {
                    self.draw_model_shadow(cb, house, Mat4::IDENTITY, light_view_proj);
                }
                if in_city_view || sim.story.stage == StoryStage::EscapeWindow {
                    if let Some(city) = &self.city {
                        self.draw_model_shadow(cb, city, Mat4::IDENTITY, light_view_proj);
                    }
                }
                if let Some(d_bed) = &self.door_bedroom {
                    let m = Mat4::from_translation(bed_hinge)
                        * Mat4::from_rotation_y(sim.bedroom_door_yaw_deg.to_radians());
                    self.draw_model_shadow(cb, d_bed, m, light_view_proj);
                }
                if let Some(d_front) = &self.door_front {
                    let m = Mat4::from_translation(front_hinge)
                        * Mat4::from_rotation_y(sim.front_door_yaw_deg.to_radians());
                    self.draw_model_shadow(cb, d_front, m, light_view_proj);
                }
                if let Some(d_patio) = &self.door_patio {
                    let m = Mat4::from_translation(patio_hinge)
                        * Mat4::from_rotation_y(sim.patio_door_yaw_deg.to_radians());
                    self.draw_model_shadow(cb, d_patio, m, light_view_proj);
                }
                if let Some(d_attic) = &self.door_bedroom {
                    let attic_hinge = sim
                        .manifest
                        .as_ref()
                        .and_then(|m| m.props.attic_hatch.as_ref())
                        .map(|a| Vec3::from_array(a.hinge))
                        .unwrap_or(Vec3::new(2.04, 5.88, 4.00));
                    let m = Mat4::from_translation(attic_hinge)
                        * Mat4::from_rotation_x(sim.attic_door_yaw_deg.to_radians())
                        * Mat4::from_scale(Vec3::new(1.0, 1.40 / 2.12, 1.0));
                    self.draw_model_shadow(cb, d_attic, m, light_view_proj);
                }
                if sim.attic_hatch_open {
                    if let Some(ladder) = &self.attic_ladder {
                        self.draw_model_shadow(cb, ladder, Mat4::IDENTITY, light_view_proj);
                    }
                }
                if let (Some(d_ward), Some(man)) = (&self.door_wardrobe, &sim.manifest) {
                    for (idx, w) in man.props.wardrobes.iter().enumerate() {
                        let t = sim.wardrobe_anim.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                        let l_yaw = w.left_closed_yaw_deg + (w.left_open_yaw_deg - w.left_closed_yaw_deg) * t;
                        let r_yaw = w.right_closed_yaw_deg + (w.right_open_yaw_deg - w.right_closed_yaw_deg) * t;
                        let lm = Mat4::from_translation(Vec3::from_array(w.left_hinge))
                            * Mat4::from_rotation_y(l_yaw.to_radians());
                        let rm = Mat4::from_translation(Vec3::from_array(w.right_hinge))
                            * Mat4::from_rotation_y(r_yaw.to_radians());
                        self.draw_model_shadow(cb, d_ward, lm, light_view_proj);
                        self.draw_model_shadow(cb, d_ward, rm, light_view_proj);
                    }
                }
                if let Some(sash) = &self.window_sash {
                    let win_specs: [(usize, f32, f32, f32, f32); 2] = [
                        (0, -4.82, 0.92, 0.20, 1.80),
                        (1, -4.82, 3.92, 1.00, 2.60),
                    ];
                    for (idx, hx, by, z_min, z_max) in win_specs {
                        let open_p = if sim.window_open == Some(idx) {
                            sim.window_open_progress.clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let yaw_n = (-90.0_f32 - 108.0 * open_p).to_radians();
                        let yaw_s = (90.0_f32 + 108.0 * open_p).to_radians();
                        let mn = Mat4::from_translation(Vec3::new(hx, by, z_min))
                            * Mat4::from_rotation_y(yaw_n);
                        let ms = Mat4::from_translation(Vec3::new(hx, by, z_max))
                            * Mat4::from_rotation_y(yaw_s);
                        self.draw_model_shadow(cb, sash, mn, light_view_proj);
                        self.draw_model_shadow(cb, sash, ms, light_view_proj);
                    }
                }
                // Excluye la caja sostenida en mano (GoToKitchen) para que no bloquee el haz de la linterna
                match sim.story.stage {
                    StoryStage::WakeUpKnock | StoryStage::OpenFrontDoor | StoryStage::PickupBox => {
                        if let Some(bc) = &self.box_closed {
                            let m = Mat4::from_translation(porch_pos)
                                * Mat4::from_rotation_y(porch_yaw.to_radians());
                            self.draw_model_shadow(cb, bc, m, light_view_proj);
                        }
                    }
                    StoryStage::GoToKitchen => {}
                    StoryStage::OpenBoxReveal => {
                        if let Some(bc) = &self.box_closed {
                            let m = Mat4::from_translation(drop_pos)
                                * Mat4::from_rotation_y(-18.0_f32.to_radians());
                            self.draw_model_shadow(cb, bc, m, light_view_proj);
                        }
                    }
                    _ => {
                        if let Some(bo) = &self.box_open {
                            let m = Mat4::from_translation(drop_pos)
                                * Mat4::from_rotation_y(-18.0_f32.to_radians());
                            self.draw_model_shadow(cb, bo, m, light_view_proj);
                        }
                        if let Some(sp) = &self.spade {
                            let ease = 1.0 - (1.0 - sim.spade_reveal_progress).powi(3);
                            let pos = spade_spec.0 + Vec3::Y * (ease * 0.16);
                            let m = Mat4::from_translation(pos)
                                * Mat4::from_rotation_y(spade_spec.2.to_radians())
                                * Mat4::from_rotation_x(spade_spec.1.to_radians())
                                * Mat4::from_rotation_z(spade_spec.3.to_radians());
                            self.draw_model_shadow(cb, sp, m, light_view_proj);
                        }
                    }
                }
                if sim.story.stage == StoryStage::PhoneRinging {
                    if let Some(phone_model) = &self.phone {
                        let base_pos = sim
                            .manifest
                            .as_ref()
                            .and_then(|m| m.props.phone_spot.as_ref())
                            .map(|p| Vec3::from_array(p.position))
                            .unwrap_or(crate::game::state::PHONE_SPOT_POS);
                        let m = Mat4::from_translation(base_pos + Vec3::new(0.0, 0.01, 0.0))
                            * Mat4::from_rotation_y(90.0_f32.to_radians())
                            * Mat4::from_rotation_x(-84.0_f32.to_radians())
                            * Mat4::from_scale(Vec3::splat(1.25));
                        self.draw_model_shadow(cb, phone_model, m, light_view_proj);
                    }
                }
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
                        let inside_pos = |i: usize, p1: Vec3| -> Vec3 {
                            Vec3::new(0.45 + (i as f32 % 3.0) * 0.36, 0.0, 3.25 + (i as f32 * 0.28).min(0.95))
                                .lerp(p1, 0.12)
                        };
                        if let Some(m) = &sim.manifest {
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
                                self.draw_model_shadow(cb, sp, mat, light_view_proj);
                            }
                        }
                    }
                }
                if !matches!(
                    sim.story.stage,
                    StoryStage::NightmareJumpscare | StoryStage::ChapalaScreamer
                ) {
                    if let Some(job_model) = &self.job_app {
                        if sim.job_active {
                            let dx = eye.x - sim.job_pos.x;
                            let dz = eye.z - sim.job_pos.z;
                            let face_yaw = dx.atan2(dz);
                            let bob = (sim.time_sec * 6.4).sin() * 0.08;
                            let tilt = (sim.time_sec * 4.5).cos() * 0.06;
                            let m = Mat4::from_translation(sim.job_pos + Vec3::Y * (1.10 + bob))
                                * Mat4::from_rotation_y(face_yaw)
                                * Mat4::from_rotation_z(tilt)
                                * Mat4::from_scale(Vec3::splat(1.12));
                            self.draw_model_shadow(cb, job_model, m, light_view_proj);
                        }
                        for (i, rj) in sim.roaming_jobs.iter().enumerate() {
                            if rj.pos.distance_squared(eye) > 22.0 * 22.0 {
                                continue;
                            }
                            let dx = eye.x - rj.pos.x;
                            let dz = eye.z - rj.pos.z;
                            let face_yaw = dx.atan2(dz);
                            let phase = sim.time_sec * 5.8 + i as f32 * 1.7;
                            let bob = phase.sin() * 0.07;
                            let tilt = (phase * 0.72).cos() * 0.05;
                            let m = Mat4::from_translation(rj.pos + Vec3::Y * (0.98 + bob))
                                * Mat4::from_rotation_y(face_yaw)
                                * Mat4::from_rotation_z(tilt)
                                * Mat4::from_scale(Vec3::splat(1.04));
                            self.draw_model_shadow(cb, job_model, m, light_view_proj);
                        }
                    }
                }
                dev.cmd_end_render_pass(cb);
            }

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

            // === PASE 1: ESCENA 3D PBR OFFSCREEN (omitida durante la carga inicial para ir a 60 FPS) ===
            if !skip_3d {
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

            dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.mesh_pipelines[q_idx]);
            dev.cmd_bind_descriptor_sets(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.mesh_pipeline_layout,
                0,
                &[self.scene_sets[frame]],
                &[],
            );

            if let Some(house) = &self.house {
                self.draw_model(cb, house, Mat4::IDENTITY, view_proj);
            }
            if in_city_view || sim.story.stage == StoryStage::EscapeWindow {
                if let Some(city) = &self.city {
                    self.draw_model(cb, city, Mat4::IDENTITY, view_proj);
                }
                // Radio vintage AM/FM en el mostrador/mesa de Carnicería Chapala
                if let Some(radio) = &self.vintage_radio {
                    let rpos = sim.chapala_radio_pos();
                    if in_front_or_close(eye, cam_forward, rpos, 24.0) {
                        let vib = if sim.audio_enabled && rpos.distance_squared(eye) < 12.0 * 12.0 {
                            (sim.time_sec * 24.0).sin() * 0.0025
                        } else {
                            0.0
                        };
                        let m = Mat4::from_translation(rpos + Vec3::Y * vib)
                            * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
                        self.draw_model(cb, radio, m, view_proj);
                    }
                }
                // Solicitud de empleo de Carnicería Chapala sobre el estante del fondo
                if let Some(ch_job) = &self.job_app_chapala {
                    let spos = sim.chapala_shelf_pos();
                    if in_front_or_close(eye, cam_forward, spos, 24.0) {
                        let m = Mat4::from_translation(spos)
                            * Mat4::from_rotation_y(std::f32::consts::PI);
                        self.draw_model(cb, ch_job, m, view_proj);
                    }
                }
            }

            if let Some(d_bed) = &self.door_bedroom {
                if in_front_or_close(eye, cam_forward, bed_hinge + Vec3::new(0.0, 1.0, 0.45), 2.5) {
                    let m = Mat4::from_translation(bed_hinge)
                        * Mat4::from_rotation_y(sim.bedroom_door_yaw_deg.to_radians());
                    self.draw_model(cb, d_bed, m, view_proj);
                }
            }
            if let Some(d_front) = &self.door_front {
                if in_front_or_close(eye, cam_forward, front_hinge + Vec3::new(0.45, 1.0, 0.0), 2.5) {
                    let m = Mat4::from_translation(front_hinge)
                        * Mat4::from_rotation_y(sim.front_door_yaw_deg.to_radians());
                    self.draw_model(cb, d_front, m, view_proj);
                }
            }
            if let Some(d_patio) = &self.door_patio {
                if in_front_or_close(eye, cam_forward, patio_hinge + Vec3::new(0.45, 1.0, 0.0), 2.5) {
                    let m = Mat4::from_translation(patio_hinge)
                        * Mat4::from_rotation_y(sim.patio_door_yaw_deg.to_radians());
                    self.draw_model(cb, d_patio, m, view_proj);
                }
            }
            // Trampilla de techo del ático (reutiliza door_bedroom escalada en el nicho sur X:2.04..2.96, Z:2.60..4.00)
            if let Some(d_attic) = &self.door_bedroom {
                let attic_hinge = sim
                    .manifest
                    .as_ref()
                    .and_then(|m| m.props.attic_hatch.as_ref())
                    .map(|a| Vec3::from_array(a.hinge))
                    .unwrap_or(Vec3::new(2.04, 5.88, 4.00));
                if in_front_or_close(eye, cam_forward, attic_hinge + Vec3::new(0.46, 0.0, -0.70), 3.2) {
                    let m = Mat4::from_translation(attic_hinge)
                        * Mat4::from_rotation_x(sim.attic_door_yaw_deg.to_radians())
                        * Mat4::from_scale(Vec3::new(1.0, 1.40 / 2.12, 1.0));
                    self.draw_model(cb, d_attic, m, view_proj);
                }
            }
            // Escalera retráctil de madera (solo visible cuando la trampilla está abierta)
            if sim.attic_hatch_open {
                if let Some(ladder) = &self.attic_ladder {
                    if in_front_or_close(eye, cam_forward, Vec3::new(2.50, 4.50, 3.30), 3.6) {
                        self.draw_model(cb, ladder, Mat4::IDENTITY, view_proj);
                    }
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
                    self.draw_model(cb, d_ward, lm, view_proj);
                    self.draw_model(cb, d_ward, rm, view_proj);
                }
            }
            // Ventanas oeste de escape con doble hoja animada hacia afuera (-X)
            if let Some(sash) = &self.window_sash {
                let win_specs: [(usize, f32, f32, f32, f32); 2] = [
                    // (idx, hinge_x, bottom_y, z_min, z_max)
                    (0, -4.82, 0.92, 0.20, 1.80),
                    (1, -4.82, 3.92, 1.00, 2.60),
                ];
                for (idx, hx, by, z_min, z_max) in win_specs {
                    let center = Vec3::new(hx, by + 0.62, (z_min + z_max) * 0.5);
                    if !in_front_or_close(eye, cam_forward, center, 3.6) {
                        continue;
                    }
                    let open_p = if sim.window_open == Some(idx) {
                        sim.window_open_progress.clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let yaw_n = (-90.0_f32 - 108.0 * open_p).to_radians();
                    let yaw_s = (90.0_f32 + 108.0 * open_p).to_radians();
                    let mn = Mat4::from_translation(Vec3::new(hx, by, z_min))
                        * Mat4::from_rotation_y(yaw_n);
                    let ms = Mat4::from_translation(Vec3::new(hx, by, z_max))
                        * Mat4::from_rotation_y(yaw_s);
                    self.draw_model(cb, sash, mn, view_proj);
                    self.draw_model(cb, sash, ms, view_proj);
                }
            }

            // Caja cerrada / abierta + pala en la isla de la cocina
            match sim.story.stage {
                StoryStage::WakeUpKnock | StoryStage::OpenFrontDoor | StoryStage::PickupBox => {
                    if let Some(bc) = &self.box_closed {
                        if in_front_or_close(eye, cam_forward, porch_pos, 2.0) {
                            let m = Mat4::from_translation(porch_pos)
                                * Mat4::from_rotation_y(porch_yaw.to_radians());
                            self.draw_model(cb, bc, m, view_proj);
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
                        self.draw_model(cb, bc, m, view_proj);
                    }
                }
                StoryStage::OpenBoxReveal => {
                    if let Some(bc) = &self.box_closed {
                        let m = Mat4::from_translation(drop_pos)
                            * Mat4::from_rotation_y(-18.0_f32.to_radians());
                        self.draw_model(cb, bc, m, view_proj);
                    }
                }
                StoryStage::SpadeShock
                | StoryStage::PhoneRinging
                | StoryStage::HangUpCall
                | StoryStage::CloseFrontDoor
                | StoryStage::DoorCloseCutscene
                | StoryStage::EscapeWindow
                | StoryStage::WindowTripCinematic
                | StoryStage::NightmareJumpscare
                | StoryStage::DreamCityRoam
                | StoryStage::ChapalaEnterCutscene
                | StoryStage::ChapalaEscape
                | StoryStage::ChapalaScreamer
                | StoryStage::WorkMeterFull
                | StoryStage::CaughtByShovels
                | StoryStage::CaughtByJob
                | StoryStage::Escaped
                | StoryStage::FreeRoam => {
                    if let Some(bo) = &self.box_open {
                        let m = Mat4::from_translation(drop_pos)
                            * Mat4::from_rotation_y(-18.0_f32.to_radians());
                        self.draw_model(cb, bo, m, view_proj);
                    }
                    if let Some(sp) = &self.spade {
                        let ease = 1.0 - (1.0 - sim.spade_reveal_progress).powi(3);
                        let pos = spade_spec.0 + Vec3::Y * (ease * 0.16);
                        let m = Mat4::from_translation(pos)
                            * Mat4::from_rotation_y(spade_spec.2.to_radians())
                            * Mat4::from_rotation_x(spade_spec.1.to_radians())
                            * Mat4::from_rotation_z(spade_spec.3.to_radians());
                        self.draw_model(cb, sp, m, view_proj);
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
                    self.draw_model(cb, phone_model, m, view_proj);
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
                    self.draw_model(cb, phone_model, m, view_proj);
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
                                self.draw_model(cb, sp, mat, view_proj);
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
                                self.draw_model(cb, sp, mat, view_proj);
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
                            self.draw_model(cb, sp, mat, view_proj);
                        }
                    }
                }
            }

            // Hoja de Solicitud de Empleo: screamer de pie / jumpscare, principal y patrullas de ciudad
            if let Some(job_model) = &self.job_app {
                if matches!(
                    sim.story.stage,
                    StoryStage::NightmareJumpscare | StoryStage::ChapalaScreamer
                ) {
                    let jitter_x = (sim.time_sec * 82.0).sin() * 0.04;
                    let jitter_y = (sim.time_sec * 94.0).cos() * 0.03;
                    let right_vec = Vec3::new(-cam_yaw_rad.cos(), 0.0, cam_yaw_rad.sin());
                    let js_pos = eye + cam_forward * 0.50 + right_vec * jitter_x + Vec3::Y * jitter_y;
                    let dx = eye.x - js_pos.x;
                    let dz = eye.z - js_pos.z;
                    let m = Mat4::from_translation(js_pos)
                        * Mat4::from_rotation_y(dx.atan2(dz))
                        * Mat4::from_rotation_z((sim.time_sec * 50.0).sin() * 0.14)
                        * Mat4::from_scale(Vec3::splat(1.38));
                    self.draw_model(cb, job_model, m, view_proj);
                } else {
                    if sim.job_active {
                        let dx = eye.x - sim.job_pos.x;
                        let dz = eye.z - sim.job_pos.z;
                        let face_yaw = dx.atan2(dz);
                        let bob = (sim.time_sec * 6.4).sin() * 0.08;
                        let tilt = (sim.time_sec * 4.5).cos() * 0.06;
                        let m = Mat4::from_translation(sim.job_pos + Vec3::Y * (1.10 + bob))
                            * Mat4::from_rotation_y(face_yaw)
                            * Mat4::from_rotation_z(tilt)
                            * Mat4::from_scale(Vec3::splat(1.12));
                        self.draw_model(cb, job_model, m, view_proj);
                    }
                    for (i, rj) in sim.roaming_jobs.iter().enumerate() {
                        if !in_front_or_close(eye, cam_forward, rj.pos, 3.0) {
                            continue;
                        }
                        let dx = eye.x - rj.pos.x;
                        let dz = eye.z - rj.pos.z;
                        let face_yaw = dx.atan2(dz);
                        let phase = sim.time_sec * (if rj.chasing { 7.4 } else { 4.2 }) + i as f32 * 1.7;
                        let bob = phase.sin() * (if rj.chasing { 0.10 } else { 0.06 });
                        let tilt = (phase * 0.72).cos() * (if rj.chasing { 0.08 } else { 0.04 });
                        let m = Mat4::from_translation(rj.pos + Vec3::Y * (0.98 + bob))
                            * Mat4::from_rotation_y(face_yaw)
                            * Mat4::from_rotation_z(tilt)
                            * Mat4::from_scale(Vec3::splat(1.04));
                        self.draw_model(cb, job_model, m, view_proj);
                    }
                }
            }

            dev.cmd_end_render_pass(cb);
            }

            // === PASE 1.5 (OPCIONAL): BLOOM GAUSSIANO SEPARABLE EN 2 PASADAS (1/4 res) ===
            if use_bloom {
                let bloom_ext = self.bloom_target.extent;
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

                // 1.5A: extracción de luces altas + blur gaussiano horizontal -> bloom_tmp
                let rp_bloom_h = vk::RenderPassBeginInfo::default()
                    .render_pass(self.bloom_render_pass)
                    .framebuffer(self.bloom_tmp.framebuffer)
                    .render_area(sc_bloom);
                dev.cmd_begin_render_pass(cb, &rp_bloom_h, vk::SubpassContents::INLINE);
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
                let bloom_push_h = BloomPush {
                    texel_and_thresh: [
                        1.0 / (off_extent.width.max(1) as f32),
                        1.0 / (off_extent.height.max(1) as f32),
                        1.0,
                        0.5,
                    ],
                    dir_and_mode: [1.0, 0.0, 0.0, 0.0],
                };
                dev.cmd_push_constants(
                    cb,
                    self.bloom_pipeline_layout,
                    vk::ShaderStageFlags::FRAGMENT,
                    0,
                    as_bytes(&[bloom_push_h]),
                );
                dev.cmd_draw(cb, 3, 1, 0, 0);
                dev.cmd_end_render_pass(cb);

                // 1.5B: blur gaussiano vertical -> bloom_target
                let rp_bloom_v = vk::RenderPassBeginInfo::default()
                    .render_pass(self.bloom_render_pass)
                    .framebuffer(self.bloom_target.framebuffer)
                    .render_area(sc_bloom);
                dev.cmd_begin_render_pass(cb, &rp_bloom_v, vk::SubpassContents::INLINE);
                dev.cmd_set_viewport(cb, 0, &[vp_bloom]);
                dev.cmd_set_scissor(cb, 0, &[sc_bloom]);
                dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.bloom_pipeline);
                dev.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.bloom_pipeline_layout,
                    0,
                    &[self.bloom_tmp_set],
                    &[],
                );
                let bloom_push_v = BloomPush {
                    texel_and_thresh: [
                        1.0 / (bloom_ext.width.max(1) as f32),
                        1.0 / (bloom_ext.height.max(1) as f32),
                        0.0,
                        0.0,
                    ],
                    dir_and_mode: [0.0, 1.0, 1.0, 0.0],
                };
                dev.cmd_push_constants(
                    cb,
                    self.bloom_pipeline_layout,
                    vk::ShaderStageFlags::FRAGMENT,
                    0,
                    as_bytes(&[bloom_push_v]),
                );
                dev.cmd_draw(cb, 3, 1, 0, 0);
                dev.cmd_end_render_pass(cb);
            }

            // === PASE 2: POST-PROCESADO VULKAN 1.1 + UI 2D NÍTIDA EN RESOLUCIÓN NATIVA ===
            let clear_swap = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: if skip_3d {
                            [0.018, 0.022, 0.044, 1.0]
                        } else {
                            [0.0, 0.0, 0.0, 1.0]
                        },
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

            // Post-procesado HDR -> ACES Filmic (omitido en la pantalla de carga inicial)
            if !skip_3d {
                dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.post_pipelines[q_idx]);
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
                    params0: [sim.time_sec, sim.scare_flash, q_level, aspect],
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
                    pre_rot: self.pre_rot_vec,
                };
                dev.cmd_push_constants(
                    cb,
                    self.post_pipeline_layout,
                    vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                    0,
                    as_bytes(&[post_push]),
                );
                dev.cmd_draw(cb, 3, 1, 0, 0);
            }

            // Interfaz 2D nítida (sin deformar en pantallas anchas)
            dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.ui_pipeline);
            dev.cmd_bind_vertex_buffers(cb, 0, &[self.ui_vb], &[0]);
            dev.cmd_bind_index_buffer(cb, self.ui_ib, 0, vk::IndexType::UINT32);
            if matches!(
                sim.story.stage,
                StoryStage::NightmareJumpscare | StoryStage::ChapalaScreamer
            ) {
                let strobe = (sim.time_sec * 48.0).sin() > 0.0;
                let tint = if strobe {
                    [0.95, 0.08, 0.08, 0.56]
                } else {
                    [0.98, 0.94, 0.90, 0.42]
                };
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, tint);
            }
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

    unsafe fn draw_model_shadow(
        &self,
        cb: vk::CommandBuffer,
        model: &GpuModel,
        transform: Mat4,
        light_view_proj: Mat4,
    ) {
        let dev = &self.ctx.device;
        let push = ShadowPush {
            model: transform.to_cols_array_2d(),
        };
        let mut pushed = false;
        unsafe {
            for prim in &model.primitives {
                if !is_aabb_visible(light_view_proj, &prim.bounds, transform, 0.25) {
                    continue;
                }
                if !pushed {
                    dev.cmd_push_constants(
                        cb,
                        self.shadow_pipeline_layout,
                        vk::ShaderStageFlags::VERTEX,
                        0,
                        as_bytes(&[push]),
                    );
                    pushed = true;
                }
                dev.cmd_bind_vertex_buffers(cb, 0, &[prim.vertex_buffer], &[0]);
                dev.cmd_bind_index_buffer(cb, prim.index_buffer, 0, vk::IndexType::UINT32);
                dev.cmd_draw_indexed(cb, prim.index_count, 1, 0, 0, 0);
            }
        }
    }

    unsafe fn draw_model(
        &self,
        cb: vk::CommandBuffer,
        model: &GpuModel,
        transform: Mat4,
        view_proj: Mat4,
    ) {
        let dev = &self.ctx.device;
        let model_arr = transform.to_cols_array_2d();
        let mut last_mat_set = vk::DescriptorSet::null();
        for prim in &model.primitives {
            if !is_aabb_visible(view_proj, &prim.bounds, transform, 0.35) {
                continue;
            }
            let mat_set = prim.material_set;
            unsafe {
                if mat_set != last_mat_set {
                    dev.cmd_bind_descriptor_sets(
                        cb,
                        vk::PipelineBindPoint::GRAPHICS,
                        self.mesh_pipeline_layout,
                        1,
                        &[mat_set],
                        &[],
                    );
                    last_mat_set = mat_set;
                }
                let push = ObjectPush {
                    model: model_arr,
                    base_color: prim.base_color,
                    params: [prim.metallic, prim.roughness, prim.emissive_strength, 0.0],
                    pbr_flags: [
                        if prim.has_normal { 1.0 } else { 0.0 },
                        1.0,
                        if prim.has_mr { 1.0 } else { 0.0 },
                        0.0,
                    ],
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

    fn lookup_element_svg_aspect(&self, el: &UiElement) -> Option<f32> {
        el.svg
            .as_deref()
            .or(el.svg_on.as_deref())
            .or(el.svg_off.as_deref())
            .or(el.asset.as_deref())
            .and_then(|s| self.svg_textures.get(&normalize_asset_key(s)))
            .map(|t| (t.width.max(1) as f32) / (t.height.max(1) as f32))
    }

    unsafe fn draw_quad_sliced(
        &self,
        cb: vk::CommandBuffer,
        desc_set: vk::DescriptorSet,
        cx: f32,
        cy: f32,
        w: f32,
        h: f32,
        tint: [f32; 4],
        first_index: u32,
    ) {
        if w <= 0.0005 || h <= 0.0005 || tint[3] <= 0.002 {
            return;
        }
        let dev = &self.ctx.device;
        let pm_tint = [tint[0] * tint[3], tint[1] * tint[3], tint[2] * tint[3], tint[3]];
        let push = UiPush {
            rect: [cx, cy, w, h],
            tint: pm_tint,
            pre_rot: self.pre_rot_vec,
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
            dev.cmd_draw_indexed(cb, 6, 1, first_index, 0, 0);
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
        unsafe {
            self.draw_quad_sliced(cb, desc_set, cx, cy, w, h, tint, 0);
        }
    }

    /// Renderiza un panel 9-slice usando la malla 3x3 precalculada en `ui_vb`/`ui_ib`
    /// (cero deformación en esquinas redondeadas, biseles o degradados).
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_nine_slice(
        &self,
        cb: vk::CommandBuffer,
        desc_set: vk::DescriptorSet,
        cx: f32,
        cy: f32,
        w: f32,
        h: f32,
        corner_norm_h: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        if w <= 0.002 || h <= 0.002 || tint[3] <= 0.002 {
            return;
        }
        let cs_y = corner_norm_h.min(h * 0.45).max(0.006);
        let cs_x = (cs_y / aspect.max(0.5)).min(w * 0.45).max(0.004);
        let left = cx - w * 0.5;
        let right = cx + w * 0.5;
        let top = cy - h * 0.5;
        let bottom = cy + h * 0.5;
        let xs = [left, left + cs_x, right - cs_x, right];
        let ys = [top, top + cs_y, bottom - cs_y, bottom];
        for r in 0..3 {
            let th = ys[r + 1] - ys[r];
            let tcy = (ys[r] + ys[r + 1]) * 0.5;
            for c in 0..3 {
                let tw = xs[c + 1] - xs[c];
                let tcx = (xs[c] + xs[c + 1]) * 0.5;
                let first_index = ((1 + r * 3 + c) * 6) as u32;
                unsafe {
                    self.draw_quad_sliced(cb, desc_set, tcx, tcy, tw, th, tint, first_index);
                }
            }
        }
    }

    /// Dibuja una sombra suave SVG 2 (`ui_shadow_9s.svg`) bajo tarjetas, paneles y botones.
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_shadow_under(
        &self,
        cb: vk::CommandBuffer,
        cx: f32,
        cy: f32,
        w: f32,
        h: f32,
        aspect: f32,
        alpha: f32,
    ) {
        if alpha <= 0.01 {
            return;
        }
        if let Some(sh_tex) = self.svg_textures.get("ui/svg/ui_shadow_9s.svg") {
            let pad_y = 0.022_f32.min(h * 0.40);
            let pad_x = pad_y / aspect.max(0.5);
            unsafe {
                self.draw_nine_slice(
                    cb,
                    sh_tex.desc_set,
                    cx,
                    cy + 0.010,
                    w + pad_x * 2.0,
                    h + pad_y * 2.0,
                    0.028,
                    aspect,
                    [1.0, 1.0, 1.0, (0.66 * alpha).clamp(0.0, 1.0)],
                );
            }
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
            (el_h * tex_aspect / aspect.max(0.5)).min(el_w.max(0.01))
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
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.020, 0.024, 0.048, 0.58]);
            },
            "dim_warm" => unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.09, 0.07, 0.05, 0.62]);
            },
            "dim_dark" => unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.018, 0.020, 0.036, 0.72]);
            },
            _ => {}
        }

        let resolved = resolve_screen_layout(
            scr,
            aspect,
            ui.safe_insets,
            |cond| sim.is_visible(cond),
            |el| self.lookup_element_svg_aspect(el),
        );
        // Centro exacto del anillo `joy_base` para bloquear `joy_knob` en cualquier pantalla.
        let joy_base_center = resolved
            .iter()
            .find(|r| r.element.id == "joy_base")
            .map(|r| (r.rect.x, r.rect.y));

        for item in resolved {
            let el = item.element;
            let is_pressed = sim.pressed_element_id.as_deref() == Some(el.id.as_str());
            let anim = evaluate_element_anim(
                ui.anim_spec(el),
                sim.screen_elapsed,
                sim.time_sec,
                is_pressed,
            );
            let cx = item.rect.x + anim.dx;
            let cy = item.rect.y + anim.dy;
            let rw = item.rect.w * anim.scale_x;
            let rh = item.rect.h * anim.scale_y;
            let a = anim.alpha;
            let role = element_font_role(el);

            match el.kind {
                UiKind::Container => {
                    // Contenedor Flexbox opcionalmente vestido con panel 9-slice + sombra suave
                    let style_opt = if el.id == "ending_box" {
                        if matches!(
                            sim.story.stage,
                            StoryStage::CaughtByJob
                                | StoryStage::CaughtByShovels
                                | StoryStage::WorkMeterFull
                        ) {
                            Some("danger")
                        } else {
                            Some("success")
                        }
                    } else {
                        el.nine_slice.as_deref()
                    };
                    if let Some(style) = style_opt {
                        if el.shadow {
                            unsafe {
                                self.draw_shadow_under(cb, cx, cy, rw, rh, aspect, a);
                            }
                        }
                        if let Some(tex_key) = nine_slice_asset_key(style) {
                            if let Some(tex) = self.svg_textures.get(tex_key) {
                                unsafe {
                                    self.draw_nine_slice(cb, tex.desc_set, cx, cy, rw, rh, 0.032, aspect, [1.0, 1.0, 1.0, a]);
                                }
                            } else {
                                unsafe {
                                    self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw, rh, [0.11, 0.09, 0.08, 0.92 * a]);
                                }
                            }
                        }
                    }
                }
                UiKind::Panel => {
                    if el.id == "stamina_bg" {
                        let style = if sim.exhausted { "danger" } else { "steel" };
                        if el.shadow {
                            unsafe {
                                self.draw_shadow_under(cb, cx, cy, rw, rh, aspect, a);
                            }
                        }
                        if let Some(tex) = nine_slice_asset_key(style).and_then(|k| self.svg_textures.get(k)) {
                            unsafe {
                                self.draw_nine_slice(cb, tex.desc_set, cx, cy, rw, rh, 0.012, aspect, [1.0, 1.0, 1.0, a]);
                            }
                        } else {
                            unsafe {
                                self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw, rh, [0.06, 0.08, 0.12, 0.88 * a]);
                            }
                        }
                    } else if el.id == "stamina_fill" {
                        let ratio = sim.stamina.clamp(0.0, 1.0);
                        let fill_w = (rw * ratio).max(0.002);
                        let fcx = item.rect.left() + anim.dx + fill_w * 0.5;
                        let fill_col = if sim.exhausted {
                            let blink = 0.65 + 0.35 * (sim.time_sec * 12.0).sin().abs();
                            [0.95 * blink, 0.22, 0.18, 0.96 * a]
                        } else if ratio < 0.38 {
                            [0.96, 0.66, 0.18, 0.95 * a]
                        } else if sim.running {
                            [0.38, 0.90, 1.0, 0.98 * a]
                        } else {
                            [0.26, 0.72, 0.96, 0.92 * a]
                        };
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, fcx, cy, fill_w, rh, fill_col);
                        }
                    } else if el.id == "work_bg" {
                        let style = if sim.work_meter >= 75.0 { "danger" } else { "steel" };
                        if el.shadow {
                            unsafe {
                                self.draw_shadow_under(cb, cx, cy, rw, rh, aspect, a);
                            }
                        }
                        if let Some(tex) = nine_slice_asset_key(style).and_then(|k| self.svg_textures.get(k)) {
                            unsafe {
                                self.draw_nine_slice(cb, tex.desc_set, cx, cy, rw, rh, 0.012, aspect, [1.0, 1.0, 1.0, a]);
                            }
                        } else {
                            unsafe {
                                self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw, rh, [0.10, 0.06, 0.05, 0.90 * a]);
                            }
                        }
                    } else if el.id == "work_fill" {
                        let ratio = (sim.work_meter / 100.0).clamp(0.0, 1.0);
                        if ratio > 0.002 {
                            let fill_w = (rw * ratio).max(0.002);
                            let fcx = item.rect.left() + anim.dx + fill_w * 0.5;
                            let fill_col = if sim.work_meter >= 75.0 {
                                let blink = 0.68 + 0.32 * (sim.time_sec * 11.0).sin().abs();
                                [0.96 * blink, 0.16, 0.14, 0.98 * a]
                            } else if sim.work_meter >= 40.0 {
                                [0.96, 0.48, 0.16, 0.96 * a]
                            } else {
                                [0.95, 0.78, 0.24, 0.95 * a]
                            };
                            unsafe {
                                self.draw_quad(cb, self.white_tex.desc_set, fcx, cy, fill_w, rh, fill_col);
                            }
                        }
                    } else if el.id == "loading_bg" {
                        if el.shadow {
                            unsafe {
                                self.draw_shadow_under(cb, cx, cy, rw, rh, aspect, a);
                            }
                        }
                        if let Some(tex) = nine_slice_asset_key("steel").and_then(|k| self.svg_textures.get(k)) {
                            unsafe {
                                self.draw_nine_slice(cb, tex.desc_set, cx, cy, rw, rh, 0.014, aspect, [1.0, 1.0, 1.0, a]);
                            }
                        } else {
                            unsafe {
                                self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw, rh, [0.07, 0.08, 0.12, 0.92 * a]);
                            }
                        }
                    } else if el.id == "loading_fill" {
                        let ratio = sim.loading_progress.clamp(0.0, 1.0);
                        let fill_w = (rw * ratio).max(0.004);
                        let fcx = item.rect.left() + anim.dx + fill_w * 0.5;
                        let pulse = 0.88 + 0.12 * (sim.time_sec * 5.2).sin();
                        let fill_col = [0.95 * pulse, 0.62 * pulse, 0.18, 0.96 * a];
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, fcx, cy, fill_w, rh, fill_col);
                        }
                    } else if matches!(el.id.as_str(), "obj_panel" | "prompt_bg" | "subtitle_box") {
                        // Textos flotantes sin cuadro de fondo (estilo juego de terror)
                        continue;
                    } else {
                        let style = el.nine_slice.as_deref().unwrap_or("kraft");
                        if el.shadow {
                            unsafe {
                                self.draw_shadow_under(cb, cx, cy, rw, rh, aspect, a);
                            }
                        }
                        if let Some(tex) = nine_slice_asset_key(style).and_then(|k| self.svg_textures.get(k)) {
                            unsafe {
                                self.draw_nine_slice(cb, tex.desc_set, cx, cy, rw, rh, 0.024, aspect, [1.0, 1.0, 1.0, a]);
                            }
                        } else {
                            unsafe {
                                self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw + 0.004, rh + 0.008, [0.76, 0.52, 0.30, 0.90 * a]);
                                self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw, rh, [0.11, 0.09, 0.08, 0.90 * a]);
                            }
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
                    let mut scx = cx;
                    let mut scy = cy;
                    if el.id == "joy_knob" {
                        let (bx, by) = joy_base_center.unwrap_or((cx, cy));
                        scx = bx + anim.dx + sim.joystick_offset.x;
                        scy = by + anim.dy + sim.joystick_offset.y;
                    }
                    let mut draw_w = rw;
                    let mut draw_h = rh;
                    let mut tint = [1.0, 1.0, 1.0, a];
                    if el.id == "crosshair" {
                        if let Some(prompt) = sim.active_prompt {
                            let urgent = matches!(prompt, InteractTarget::HangUpPhone)
                                || (sim.story.stage == StoryStage::CloseFrontDoor
                                    && prompt == InteractTarget::FrontDoor);
                            tint = if urgent {
                                [1.0, 0.28, 0.25, a]
                            } else {
                                [1.0, 0.74, 0.20, a]
                            };
                            draw_h *= 1.24;
                        } else {
                            tint = [1.0, 1.0, 1.0, 0.88 * a];
                        }
                    }
                    if let Some(k) = asset_key {
                        if let Some(tex) = self.svg_textures.get(&k) {
                            draw_w = self.compute_draw_w(el.keep_aspect, rw, draw_h, tex, aspect);
                            if el.shadow {
                                unsafe {
                                    self.draw_shadow_under(cb, scx, scy, draw_w * 0.94, draw_h * 0.86, aspect, a * 0.72);
                                }
                            }
                            unsafe {
                                self.draw_quad(cb, tex.desc_set, scx, scy, draw_w, draw_h, tint);
                            }
                        }
                    }
                    if el.id == "logo" {
                        unsafe {
                            self.draw_text_centered_fit(
                                cb,
                                "LA PALA",
                                FontRole::Title,
                                scx + draw_w * 0.14,
                                scy + draw_h * 0.02,
                                draw_h * 0.30,
                                draw_w * 0.58,
                                aspect,
                                [1.0, 0.96, 0.87, a],
                            );
                        }
                    }
                }
                UiKind::Button => {
                    let mut base_w = rw;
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
                            base_w = self.compute_draw_w(el.keep_aspect, rw, rh, tex, aspect);
                            if el.shadow {
                                unsafe {
                                    self.draw_shadow_under(cb, cx, cy, base_w * 0.96, rh * 0.90, aspect, a * 0.85);
                                }
                            }
                            let tint = if is_pressed {
                                [0.88, 0.84, 0.78, a]
                            } else {
                                [1.0, 1.0, 1.0, a]
                            };
                            unsafe {
                                self.draw_quad(cb, tex.desc_set, cx, cy, base_w, rh, tint);
                            }
                            drew_svg = true;
                        }
                    }
                    if !drew_svg {
                        let fallback_col = if el.id == "btn_flash" && !sim.flashlight_on {
                            [0.32, 0.34, 0.38, 0.90 * a]
                        } else if el.id == "btn_run" {
                            if sim.running {
                                [0.22, 0.72, 0.96, 0.95 * a]
                            } else {
                                [0.16, 0.28, 0.44, 0.90 * a]
                            }
                        } else {
                            [0.85, 0.58, 0.22, 0.94 * a]
                        };
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, base_w, rh, fallback_col);
                        }
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        if el.id == "btn_use" || el.id == "btn_flash" || el.id == "btn_run" {
                            let badge_y = cy + rh * 0.61;
                            let badge_h = if el.id == "btn_use" { 0.052 } else { 0.046 };
                            let badge_w = (base_w * 1.24).max(0.098);
                            let badge_style = if el.id == "btn_flash" && !sim.flashlight_on {
                                "steel"
                            } else if el.id == "btn_run" {
                                if sim.exhausted {
                                    "danger"
                                } else if sim.running || sim.run_held {
                                    "amber"
                                } else {
                                    "steel"
                                }
                            } else if el.id == "btn_use" && sim.active_prompt == Some(InteractTarget::HangUpPhone) {
                                "danger"
                            } else {
                                "amber"
                            };
                            unsafe {
                                self.draw_shadow_under(cb, cx, badge_y, badge_w, badge_h, aspect, a * 0.75);
                            }
                            if let Some(tex) = nine_slice_asset_key(badge_style).and_then(|k| self.svg_textures.get(k)) {
                                unsafe {
                                    self.draw_nine_slice(cb, tex.desc_set, cx, badge_y, badge_w, badge_h, 0.014, aspect, [1.0, 1.0, 1.0, a]);
                                }
                            } else {
                                unsafe {
                                    self.draw_quad(cb, self.white_tex.desc_set, cx, badge_y, badge_w, badge_h, [0.11, 0.08, 0.06, 0.94 * a]);
                                }
                            }
                            unsafe {
                                self.draw_text_centered_fit(
                                    cb,
                                    &txt,
                                    role,
                                    cx,
                                    badge_y,
                                    if el.id == "btn_use" { 0.036 } else { 0.030 },
                                    badge_w * 0.88,
                                    aspect,
                                    [1.0, 0.95, 0.84, a],
                                );
                            }
                        } else if el.id != "btn_pause" {
                            let tx = cx + base_w * 0.13;
                            let max_w = (base_w * 0.62).max(0.06);
                            let text_col = if el.id == "btn_play" || el.id == "btn_resume" || el.id == "ending_restart" {
                                [0.15, 0.09, 0.04, a]
                            } else {
                                [0.98, 0.95, 0.89, a]
                            };
                            unsafe {
                                self.draw_text_centered_fit(
                                    cb,
                                    &txt,
                                    role,
                                    tx,
                                    cy,
                                    rh * 0.35,
                                    max_w,
                                    aspect,
                                    text_col,
                                );
                            }
                        }
                    }
                }
                UiKind::Toggle => {
                    let style = toggle_nine_slice_style(el.id.as_str(), sim);
                    if el.shadow {
                        unsafe {
                            self.draw_shadow_under(cb, cx, cy, rw, rh, aspect, a * 0.85);
                        }
                    }
                    if let Some(tex) = nine_slice_asset_key(style).and_then(|k| self.svg_textures.get(k)) {
                        let tint = if is_pressed {
                            [0.88, 0.85, 0.80, a]
                        } else {
                            [1.0, 1.0, 1.0, a]
                        };
                        unsafe {
                            self.draw_nine_slice(cb, tex.desc_set, cx, cy, rw, rh, 0.022, aspect, tint);
                        }
                    } else {
                        let (border_col, fill_col) = toggle_colors(el.id.as_str(), sim);
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw + 0.004, rh + 0.008, [border_col[0], border_col[1], border_col[2], border_col[3] * a]);
                            self.draw_quad(cb, self.white_tex.desc_set, cx, cy, rw, rh, [fill_col[0], fill_col[1], fill_col[2], fill_col[3] * a]);
                        }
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
                            let icon_h = rh * 0.62;
                            let icon_w = self.compute_draw_w(true, rw * 0.25, icon_h, tex, aspect);
                            unsafe {
                                self.draw_quad(
                                    cb,
                                    tex.desc_set,
                                    cx - rw * 0.37,
                                    cy,
                                    icon_w,
                                    icon_h,
                                    [1.0, 1.0, 1.0, a],
                                );
                            }
                        }
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        let tx = if has_icon { cx + rw * 0.08 } else { cx };
                        let max_w = if has_icon { rw * 0.72 } else { rw * 0.90 };
                        unsafe {
                            self.draw_text_centered_fit(
                                cb,
                                &txt,
                                role,
                                tx,
                                cy,
                                0.036,
                                max_w,
                                aspect,
                                [0.97, 0.94, 0.88, a],
                            );
                        }
                    }
                }
                UiKind::Slider => {
                    if let Some(style) = el.nine_slice.as_deref() {
                        if el.shadow {
                            unsafe {
                                self.draw_shadow_under(cb, cx, cy, rw, rh, aspect, a * 0.72);
                            }
                        }
                        if let Some(tex) = nine_slice_asset_key(style).and_then(|k| self.svg_textures.get(k)) {
                            unsafe {
                                self.draw_nine_slice(cb, tex.desc_set, cx, cy, rw, rh, 0.020, aspect, [1.0, 1.0, 1.0, a * 0.85]);
                            }
                        }
                    }
                    let value = match el.action.as_deref() {
                        Some("set_volume") => sim.volume,
                        Some("set_fov") => sim.fov_deg,
                        _ => sim.sensitivity,
                    };
                    let t = ((value - el.min) / (el.max - el.min).max(0.01)).clamp(0.0, 1.0);
                    let track_w = rw * 0.86;
                    let track_y = cy + rh * 0.22;
                    let fill_w = track_w * t;
                    let knob_x = cx - track_w * 0.5 + fill_w;
                    let knob_w = (0.048 / aspect.max(0.5)).max(0.018);
                    unsafe {
                        self.draw_quad(cb, self.white_tex.desc_set, cx, track_y, track_w, 0.018, [0.10, 0.09, 0.08, 0.95 * a]);
                        self.draw_quad(cb, self.white_tex.desc_set, cx - track_w * 0.5 + fill_w * 0.5, track_y, fill_w.max(0.005), 0.018, [0.92, 0.66, 0.24, a]);
                        self.draw_shadow_under(cb, knob_x, track_y, knob_w, 0.048, aspect, a * 0.75);
                        self.draw_quad(cb, self.white_tex.desc_set, knob_x, track_y, knob_w, 0.048, [0.98, 0.94, 0.86, a]);
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        unsafe {
                            self.draw_text_centered_fit(
                                cb,
                                &txt,
                                role,
                                cx,
                                cy - rh * 0.22,
                                0.032,
                                rw * 0.88,
                                aspect,
                                [0.97, 0.94, 0.88, a],
                            );
                        }
                    }
                }
                UiKind::Text => {
                    if el.id == "subtitle_txt" {
                        if let Some((_, tex, line_count)) = &self.dialogue_tex[frame] {
                            let fade = (sim.dialogue_elapsed * 4.5).clamp(0.0, 1.0) * a;
                            unsafe {
                                self.draw_tex_shadowed_centered_box(
                                    cb,
                                    tex,
                                    *line_count,
                                    cx,
                                    cy,
                                    0.048,
                                    rw,
                                    rh,
                                    aspect,
                                    [0.98, 0.96, 0.91, fade],
                                );
                            }
                        }
                        continue;
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        let wrap = element_wrap_chars(&el.id);
                        let (per_line_h, max_w, max_h) = match el.id.as_str() {
                            "obj_text" => (0.042, rw, rh),
                            "prompt_text" => (0.036, rw, rh),
                            "ending_title" => (0.062, rw, rh),
                            "ending_desc" => (0.044, rw, rh),
                            "heading" => (0.056, rw, rh),
                            "more_version" => (0.042, rw, rh),
                            "more_body" => (0.042, rw, rh),
                            "more_roadmap" => (0.036, rw, rh),
                            "more_license" => (0.032, rw, rh),
                            _ => ((el.size * 1.55).max(0.034), rw.max(0.20), rh.max(0.055)),
                        };
                        let urgent_prompt = el.id == "prompt_text"
                            && (matches!(sim.active_prompt, Some(InteractTarget::HangUpPhone))
                                || (sim.story.stage == StoryStage::CloseFrontDoor
                                    && sim.active_prompt == Some(InteractTarget::FrontDoor)));
                        let tint = if urgent_prompt {
                            [1.0, 0.36, 0.32, a]
                        } else if el.id == "prompt_text" || el.id == "more_version" {
                            [1.0, 0.90, 0.54, a]
                        } else if el.id == "more_license" || el.id == "lbl_qhint" || el.id == "lbl_vulkan" {
                            [0.82, 0.76, 0.68, 0.95 * a]
                        } else if el.id == "work_label" {
                            if sim.work_meter >= 75.0 {
                                [1.0, 0.38, 0.32, a]
                            } else {
                                [1.0, 0.86, 0.48, a]
                            }
                        } else if el.id == "ending_title" {
                            if matches!(
                                sim.story.stage,
                                StoryStage::CaughtByJob
                                    | StoryStage::CaughtByShovels
                                    | StoryStage::WorkMeterFull
                            ) {
                                [1.0, 0.42, 0.38, a]
                            } else {
                                [0.56, 0.98, 0.70, a]
                            }
                        } else {
                            [0.98, 0.96, 0.90, a]
                        };
                        let floating_hud = matches!(el.id.as_str(), "obj_text" | "prompt_text");
                        if el.align == "left" {
                            unsafe {
                                self.draw_text_left_box_ex(
                                    cb,
                                    &txt,
                                    role,
                                    wrap,
                                    item.rect.left() + anim.dx,
                                    cy,
                                    per_line_h,
                                    max_w,
                                    max_h,
                                    aspect,
                                    tint,
                                    floating_hud,
                                );
                            }
                        } else {
                            unsafe {
                                self.draw_text_centered_box_ex(
                                    cb,
                                    &txt,
                                    role,
                                    wrap,
                                    cx,
                                    cy,
                                    per_line_h,
                                    max_w,
                                    max_h,
                                    aspect,
                                    tint,
                                    floating_hud,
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
        role: FontRole,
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
                role,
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
        role: FontRole,
        wrap_chars: usize,
        cx: f32,
        cy: f32,
        per_line_h: f32,
        max_w: f32,
        max_h: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        unsafe {
            self.draw_text_centered_box_ex(
                cb, text, role, wrap_chars, cx, cy, per_line_h, max_w, max_h, aspect, tint, false,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_text_centered_box_ex(
        &self,
        cb: vk::CommandBuffer,
        text: &str,
        role: FontRole,
        wrap_chars: usize,
        cx: f32,
        cy: f32,
        per_line_h: f32,
        max_w: f32,
        max_h: f32,
        aspect: f32,
        tint: [f32; 4],
        shadowed: bool,
    ) {
        let key = text_cache_key(text, role, wrap_chars);
        if let Some((tex, line_count, _)) = self.text_cache.get(&key) {
            unsafe {
                if shadowed {
                    self.draw_tex_shadowed_centered_box(
                        cb, tex, *line_count, cx, cy, per_line_h, max_w, max_h, aspect, tint,
                    );
                } else {
                    self.draw_tex_centered_box(
                        cb, tex, *line_count, cx, cy, per_line_h, max_w, max_h, aspect, tint,
                    );
                }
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

    /// Dibuja texto flotante sin recuadro con contorno/sombra oscura para legibilidad
    /// sobre paredes claras y habitaciones oscuras (estilo juego de terror).
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_tex_shadowed_centered_box(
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
        let ox = 0.0022 / aspect.max(0.5);
        let oy = 0.0032;
        let outline = [0.0, 0.0, 0.0, 0.85 * tint[3]];
        let drop = [0.0, 0.0, 0.0, 0.72 * tint[3]];
        unsafe {
            self.draw_quad(cb, tex.desc_set, cx - ox, cy - oy, w, h, outline);
            self.draw_quad(cb, tex.desc_set, cx + ox, cy - oy, w, h, outline);
            self.draw_quad(cb, tex.desc_set, cx - ox, cy + oy, w, h, outline);
            self.draw_quad(cb, tex.desc_set, cx + ox, cy + oy, w, h, outline);
            self.draw_quad(cb, tex.desc_set, cx + ox * 1.15, cy + oy * 1.45, w, h, drop);
            self.draw_quad(cb, tex.desc_set, cx, cy, w, h, tint);
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_text_left_box_ex(
        &self,
        cb: vk::CommandBuffer,
        text: &str,
        role: FontRole,
        wrap_chars: usize,
        left_x: f32,
        cy: f32,
        per_line_h: f32,
        max_w: f32,
        max_h: f32,
        aspect: f32,
        tint: [f32; 4],
        shadowed: bool,
    ) {
        let key = text_cache_key(text, role, wrap_chars);
        if let Some((tex, line_count, _)) = self.text_cache.get(&key) {
            let tex_aspect = (tex.width.max(1) as f32) / (tex.height.max(1) as f32);
            let mut h = (per_line_h * (*line_count).max(1) as f32).min(max_h);
            let mut w = h * tex_aspect / aspect.max(0.5);
            if w > max_w {
                let s = max_w / w.max(0.001);
                w = max_w;
                h *= s;
            }
            let cx = left_x + w * 0.5;
            unsafe {
                if shadowed {
                    let ox = 0.0022 / aspect.max(0.5);
                    let oy = 0.0032;
                    let outline = [0.0, 0.0, 0.0, 0.85 * tint[3]];
                    let drop = [0.0, 0.0, 0.0, 0.72 * tint[3]];
                    self.draw_quad(cb, tex.desc_set, cx - ox, cy - oy, w, h, outline);
                    self.draw_quad(cb, tex.desc_set, cx + ox, cy - oy, w, h, outline);
                    self.draw_quad(cb, tex.desc_set, cx - ox, cy + oy, w, h, outline);
                    self.draw_quad(cb, tex.desc_set, cx + ox, cy + oy, w, h, outline);
                    self.draw_quad(cb, tex.desc_set, cx + ox * 1.15, cy + oy * 1.45, w, h, drop);
                }
                self.draw_quad(cb, tex.desc_set, cx, cy, w, h, tint);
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
            for slot in &mut self.deferred_destroy_textures {
                for (tex, _) in slot.drain(..) {
                    destroy_texture(dev, &mut self.mem_pool, &tex);
                }
            }
            for slot in &mut self.dialogue_tex {
                if let Some((_, tex, _)) = slot.take() {
                    destroy_texture(dev, &mut self.mem_pool, &tex);
                }
            }
            for (tex, _, _) in self.text_cache.values() {
                destroy_texture(dev, &mut self.mem_pool, tex);
            }
            for tex in self.svg_textures.values() {
                destroy_texture(dev, &mut self.mem_pool, tex);
            }
            destroy_texture(dev, &mut self.mem_pool, &self.white_tex);
            destroy_texture(dev, &mut self.mem_pool, &self.flat_normal_tex);

            for model in [
                self.house.take(),
                self.door_bedroom.take(),
                self.door_front.take(),
                self.door_patio.take(),
                self.door_wardrobe.take(),
                self.window_sash.take(),
                self.attic_ladder.take(),
                self.box_closed.take(),
                self.box_open.take(),
                self.spade.take(),
                self.phone.take(),
                self.job_app.take(),
                self.job_app_chapala.take(),
                self.vintage_radio.take(),
                self.city.take(),
            ]
            .into_iter()
            .flatten()
            {
                for prim in model.primitives {
                    dev.destroy_buffer(prim.vertex_buffer, None);
                    self.mem_pool.free(dev, prim.vertex_alloc);
                    dev.destroy_buffer(prim.index_buffer, None);
                    self.mem_pool.free(dev, prim.index_alloc);
                }
                for tex in model.textures {
                    destroy_texture(dev, &mut self.mem_pool, &tex);
                }
            }

            destroy_bloom_target(dev, &self.bloom_tmp);
            destroy_bloom_target(dev, &self.bloom_target);
            dev.destroy_render_pass(self.bloom_render_pass, None);
            destroy_offscreen_target(dev, &self.offscreen);
            dev.destroy_render_pass(self.offscreen_render_pass, None);
            destroy_shadow_target(dev, &self.shadow_target);
            dev.destroy_render_pass(self.shadow_render_pass, None);

            dev.destroy_buffer(self.ui_vb, None);
            self.mem_pool.free(dev, self.ui_vb_alloc);
            dev.destroy_buffer(self.ui_ib, None);
            self.mem_pool.free(dev, self.ui_ib_alloc);

            // Libera los slabs de memoria GPU solo después de destruir todos los buffers/imágenes.
            self.mem_pool.destroy_all(dev);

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
            dev.destroy_sampler(self.shadow_sampler, None);
            dev.destroy_sampler(self.sampler_repeat, None);
            dev.destroy_sampler(self.sampler_clamp_3d, None);
            dev.destroy_sampler(self.sampler_clamp, None);
            dev.destroy_pipeline(self.shadow_pipeline, None);
            dev.destroy_pipeline_layout(self.shadow_pipeline_layout, None);
            for p in self.mesh_pipelines {
                dev.destroy_pipeline(p, None);
            }
            dev.destroy_pipeline_layout(self.mesh_pipeline_layout, None);
            dev.destroy_pipeline(self.bloom_pipeline, None);
            dev.destroy_pipeline_layout(self.bloom_pipeline_layout, None);
            for p in self.post_pipelines {
                dev.destroy_pipeline(p, None);
            }
            dev.destroy_pipeline_layout(self.post_pipeline_layout, None);
            dev.destroy_pipeline(self.ui_pipeline, None);
            dev.destroy_pipeline_layout(self.ui_pipeline_layout, None);
            if self.pipeline_cache != vk::PipelineCache::null() {
                if let Some(ref path) = self.pipeline_cache_path {
                    persist_pipeline_cache(dev, self.pipeline_cache, path);
                }
                dev.destroy_pipeline_cache(self.pipeline_cache, None);
            }
            dev.destroy_descriptor_pool(self.descriptor_pool, None);
            dev.destroy_descriptor_set_layout(self.scene_set_layout, None);
            dev.destroy_descriptor_set_layout(self.material_set_layout, None);
            dev.destroy_descriptor_set_layout(self.tex_set_layout, None);
        }
    }
}

#[cfg(target_os = "android")]
fn persist_pipeline_cache(
    dev: &ash::Device,
    cache: vk::PipelineCache,
    path: &std::path::Path,
) {
    if cache == vk::PipelineCache::null() {
        return;
    }
    if let Ok(data) = unsafe { dev.get_pipeline_cache_data(cache) } {
        if !data.is_empty() {
            let _ = crate::assets::cache::write_atomic(path, &data);
        }
    }
}

#[cfg(target_os = "android")]
impl VulkanRenderer {
    /// Persiste de forma atómica la caché de pipelines Vulkan 1.1 en `cacheDir`.
    pub fn save_pipeline_cache(&self) {
        if let Some(ref path) = self.pipeline_cache_path {
            persist_pipeline_cache(&self.ctx.device, self.pipeline_cache, path);
        }
    }
}
