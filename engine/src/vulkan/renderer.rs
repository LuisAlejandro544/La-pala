//! Renderizador orquestador estricto **Vulkan 1.1** para Android 64 bits (`arm64-v8a`).
//! Modularizado junto a:
//! - `types`: structs std140, push constants (<= 128 B) y modelos de escena.
//! - `gpu_resources`: buffers, texturas con mipmaps GPU, samplers y render targets.
//! - `pipelines`: creación de shaders SPIR-V y pipelines Vulkan 1.1.
//! - `scene_pass`: cámara cinemática, matrices Vulkan y empaquetado de 12 luces.
//! - `ui_text`: resolución de textos, prompts y slider de volumen/sensibilidad.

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
use crate::lua_ui::{LuaUiRuntime, UiKind, normalize_asset_key};
#[cfg(target_os = "android")]
use crate::vulkan::device::VulkanContext;
#[cfg(target_os = "android")]
use crate::vulkan::font::rasterize_text_wrapped;
#[cfg(target_os = "android")]
use ash::vk;
#[cfg(target_os = "android")]
use glam::{Mat4, Vec3};
#[cfg(target_os = "android")]
use std::collections::HashMap;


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
    window_sash: Option<GpuModel>,
    attic_ladder: Option<GpuModel>,
    box_closed: Option<GpuModel>,
    box_open: Option<GpuModel>,
    spade: Option<GpuModel>,
    phone: Option<GpuModel>,
    job_app: Option<GpuModel>,
    city: Option<GpuModel>,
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
                descriptor_count: 512,
            },
        ];
        let descriptor_pool = unsafe {
            dev.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .pool_sizes(&pool_sizes)
                    .max_sets(520),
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
        let window_sash = models
            .window_sash
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());
        let attic_ladder = models
            .attic_ladder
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
        let city = models
            .city
            .as_ref()
            .and_then(|m| upload_model(&ctx, descriptor_pool, tex_set_layout, sampler_repeat, m).ok());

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
            window_sash,
            attic_ladder,
            box_closed,
            box_open,
            spade,
            phone,
            job_app,
            city,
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
                    needed_texts.push(("LA PALA".to_string(), DEFAULT_TEXT_WRAP));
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
            );
        let z_far = if in_city_view { 155.0 } else { 38.0 };
        let fog_density = if in_city_view { 0.022 } else { 0.068 };
        let proj = perspective_vk(fov_deg.to_radians(), aspect, 0.14, z_far);
        let view_proj = proj * view;

        let (light_pos, light_col, active_lights) = pack_scene_lights(sim, eye);
        let effective_lights = active_lights.min(sim.quality.max_lights() as usize);

        let ubo = SceneUniform {
            view_proj: view_proj.to_cols_array_2d(),
            cam_pos: [eye.x, eye.y, eye.z, 1.0],
            cam_dir: [cam_forward.x, cam_forward.y, cam_forward.z, 0.0],
            fog_params: [0.015, 0.020, 0.036, fog_density],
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
            if in_city_view || sim.story.stage == StoryStage::EscapeWindow {
                if let Some(city) = &self.city {
                    self.draw_model(cb, city, Mat4::IDENTITY);
                }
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
                    self.draw_model(cb, d_attic, m);
                }
            }
            // Escalera retráctil de madera (solo visible cuando la trampilla está abierta)
            if sim.attic_hatch_open {
                if let Some(ladder) = &self.attic_ladder {
                    if in_front_or_close(eye, cam_forward, Vec3::new(2.50, 4.50, 3.30), 3.6) {
                        self.draw_model(cb, ladder, Mat4::IDENTITY);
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
                    self.draw_model(cb, d_ward, lm);
                    self.draw_model(cb, d_ward, rm);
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
                    self.draw_model(cb, sash, mn);
                    self.draw_model(cb, sash, ms);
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
                | StoryStage::WindowTripCinematic
                | StoryStage::NightmareJumpscare
                | StoryStage::DreamCityRoam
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

            // Hoja de Solicitud de Empleo: persecución o jumpscare directo frente a cámara
            if sim.job_active {
                if let Some(job_model) = &self.job_app {
                    if sim.story.stage == StoryStage::NightmareJumpscare {
                        let jitter_x = (sim.time_sec * 82.0).sin() * 0.04;
                        let jitter_y = (sim.time_sec * 94.0).cos() * 0.03;
                        let js_pos = eye + cam_forward * 0.50 + Vec3::new(jitter_x, jitter_y, 0.0);
                        let dx = eye.x - js_pos.x;
                        let dz = eye.z - js_pos.z;
                        let m = Mat4::from_translation(js_pos)
                            * Mat4::from_rotation_y(dx.atan2(dz))
                            * Mat4::from_rotation_z((sim.time_sec * 50.0).sin() * 0.14)
                            * Mat4::from_scale(Vec3::splat(1.38));
                        self.draw_model(cb, job_model, m);
                    } else {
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
                        0.62,
                        0.38,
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
            if sim.story.stage == StoryStage::NightmareJumpscare {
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
                                "LA PALA",
                                el.x + draw_w * 0.14,
                                el.y + el.h * 0.02,
                                el.h * 0.30,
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
                    let value = match el.action.as_deref() {
                        Some("set_volume") => sim.volume,
                        Some("set_fov") => sim.fov_deg,
                        _ => sim.sensitivity,
                    };
                    let t = ((value - el.min) / (el.max - el.min).max(0.01)).clamp(0.0, 1.0);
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
                            let fade = (sim.dialogue_elapsed * 4.5).clamp(0.0, 1.0);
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
                                    [0.97, 0.94, 0.88, fade],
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
                            "more_version" => (0.042, 0.62, 0.075),
                            "more_body" => (0.044, 0.68, 0.195),
                            "more_roadmap" => (0.038, 0.68, 0.135),
                            "more_license" => (0.034, 0.66, 0.075),
                            _ => ((el.size * 1.65).max(0.038), 0.88, 0.22),
                        };
                        let tint = if el.id == "prompt_text" || el.id == "more_version" {
                            [1.0, 0.90, 0.54, 1.0]
                        } else if el.id == "more_license" {
                            [0.80, 0.74, 0.65, 0.95]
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
                self.window_sash.take(),
                self.attic_ladder.take(),
                self.box_closed.take(),
                self.box_open.take(),
                self.spade.take(),
                self.phone.take(),
                self.job_app.take(),
                self.city.take(),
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

