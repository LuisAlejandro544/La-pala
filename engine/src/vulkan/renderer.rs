//! Renderizador completo **Vulkan 1.1** para Android 64 bits (`arm64-v8a`):
//! - Dibuja la escena 3D real (`house.glb`, puertas animadas, caja cerrada/abierta y pala).
//! - Superpone las 5 pantallas declaradas en `assets/ui/layout.lua` con gráficos SVG 2
//!   rasterizados por `resvg` y textos UTF-8 en español desde `assets/ui/texts/*.txt`.

#[cfg(target_os = "android")]
use crate::assets::{DecodedImage, LoadedModel, Vertex};
#[cfg(target_os = "android")]
use crate::game::{GameSimulation, ScreenId, StoryStage, screen_lua_name};
#[cfg(target_os = "android")]
use crate::lua_ui::{LuaUiRuntime, UiKind, normalize_asset_key};
#[cfg(target_os = "android")]
use crate::vulkan::device::VulkanContext;
#[cfg(target_os = "android")]
use crate::vulkan::font::rasterize_text;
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
const UI_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui.vert.spv"));
#[cfg(target_os = "android")]
const UI_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui.frag.spv"));

#[cfg(target_os = "android")]
const FRAMES_IN_FLIGHT: usize = 2;

#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct SceneUniform {
    view_proj: [[f32; 4]; 4],
    cam_pos: [f32; 4],
    light_pos: [[f32; 4]; 4],
    light_col: [[f32; 4]; 4],
}

#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct ObjectPush {
    model: [[f32; 4]; 4],
    base_color: [f32; 4],
    params: [f32; 4],
}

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
#[derive(Default)]
pub struct SceneModels {
    pub house: Option<LoadedModel>,
    pub door_bedroom: Option<LoadedModel>,
    pub door_front: Option<LoadedModel>,
    pub box_closed: Option<LoadedModel>,
    pub box_open: Option<LoadedModel>,
    pub spade: Option<LoadedModel>,
}

#[cfg(target_os = "android")]
pub struct VulkanRenderer {
    pub ctx: VulkanContext,
    descriptor_pool: vk::DescriptorPool,
    scene_set_layout: vk::DescriptorSetLayout,
    tex_set_layout: vk::DescriptorSetLayout,
    mesh_pipeline_layout: vk::PipelineLayout,
    mesh_pipeline: vk::Pipeline,
    ui_pipeline_layout: vk::PipelineLayout,
    ui_pipeline: vk::Pipeline,
    sampler_repeat: vk::Sampler,
    sampler_clamp: vk::Sampler,
    scene_buffers: [vk::Buffer; FRAMES_IN_FLIGHT],
    scene_memories: [vk::DeviceMemory; FRAMES_IN_FLIGHT],
    scene_sets: [vk::DescriptorSet; FRAMES_IN_FLIGHT],
    ui_vb: vk::Buffer,
    ui_vb_mem: vk::DeviceMemory,
    ui_ib: vk::Buffer,
    ui_ib_mem: vk::DeviceMemory,
    white_tex: GpuTexture,
    house: Option<GpuModel>,
    door_bedroom: Option<GpuModel>,
    door_front: Option<GpuModel>,
    box_closed: Option<GpuModel>,
    box_open: Option<GpuModel>,
    spade: Option<GpuModel>,
    svg_textures: HashMap<String, GpuTexture>,
    text_cache: HashMap<String, GpuTexture>,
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

        // Descriptor pool
        let pool_sizes = [
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_BUFFER,
                descriptor_count: 8,
            },
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                descriptor_count: 320,
            },
        ];
        let descriptor_pool = unsafe {
            dev.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .pool_sizes(&pool_sizes)
                    .max_sets(328),
                None,
            )
        }
        .map_err(|e| format!("Error creando descriptor pool: {e}"))?;

        // Samplers
        let sampler_repeat = create_sampler(dev, vk::SamplerAddressMode::REPEAT)?;
        let sampler_clamp = create_sampler(dev, vk::SamplerAddressMode::CLAMP_TO_EDGE)?;

        // Pipeline layouts (96B para 3D, 32B para 2D — ambos <= 128B mínimos de Vulkan 1.1)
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

        // Pipelines
        let mesh_pipeline = create_mesh_pipeline(dev, ctx.render_pass, mesh_pipeline_layout)?;
        let ui_pipeline = create_ui_pipeline(dev, ctx.render_pass, ui_pipeline_layout)?;

        // Scene UBOs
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

        // Textura blanca 1x1 de respaldo para paneles y materiales sin textura
        let white_img = DecodedImage {
            width: 1,
            height: 1,
            pixels: vec![255, 255, 255, 255],
        };
        let white_tex = upload_texture(&ctx, descriptor_pool, tex_set_layout, sampler_clamp, &white_img)?;

        // Sube los 6 modelos .glb reales con sus texturas PNG embebidas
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

        // Sube todas las texturas SVG 2 rasterizadas por resvg
        let mut svg_textures = HashMap::new();
        for (k, img) in &ui.svg_textures {
            let decoded = DecodedImage {
                width: img.width,
                height: img.height,
                pixels: img.pixels.clone(),
            };
            match upload_texture(&ctx, descriptor_pool, tex_set_layout, sampler_clamp, &decoded) {
                Ok(tex) => {
                    svg_textures.insert(k.clone(), tex);
                }
                Err(err) => {
                    log::warn!("No se pudo subir SVG {k} a GPU: {err}");
                }
            }
        }

        // Command buffers & sincronización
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
            descriptor_pool,
            scene_set_layout,
            tex_set_layout,
            mesh_pipeline_layout,
            mesh_pipeline,
            ui_pipeline_layout,
            ui_pipeline,
            sampler_repeat,
            sampler_clamp,
            scene_buffers,
            scene_memories,
            scene_sets,
            ui_vb,
            ui_vb_mem,
            ui_ib,
            ui_ib_mem,
            white_tex,
            house,
            door_bedroom,
            door_front,
            box_closed,
            box_open,
            spade,
            svg_textures,
            text_cache: HashMap::new(),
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

    fn recreate_swapchain_and_sync(&mut self) -> Result<(), String> {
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
        self.needs_recreate = false;
        Ok(())
    }

    fn ensure_text_texture(&mut self, text: &str) {
        if text.is_empty() || self.text_cache.contains_key(text) {
            return;
        }
        if self.text_cache.len() >= 64 {
            return;
        }
        let img = rasterize_text(text, 2);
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
        ) {
            self.text_cache.insert(text.to_string(), tex);
        }
    }

    pub fn render_frame(&mut self, sim: &GameSimulation, ui: &LuaUiRuntime) -> Result<(), String> {
        self.ctx.verify_alive()?;
        if self.needs_recreate {
            self.recreate_swapchain_and_sync()?;
        }

        // Pre-genera texturas de texto necesarias antes de abrir el render pass
        let scr_name = screen_lua_name(sim.screen);
        let mut needed_texts = Vec::new();
        if let Some(scr) = ui.screens.get(scr_name) {
            for el in &scr.elements {
                if !sim.is_visible(el.visible_if.as_deref()) {
                    continue;
                }
                if el.id == "logo" {
                    needed_texts.push("EL GOLPE".to_string());
                    needed_texts.push("DE LA PALA".to_string());
                }
                if let Some(t) = resolve_element_text(el, sim, ui) {
                    needed_texts.push(t);
                }
            }
        }
        for t in needed_texts {
            self.ensure_text_texture(&t);
        }

        let frame = self.current_frame;
        let dev = &self.ctx.device;
        let fence = self.in_flight_fences[frame];
        unsafe {
            dev.wait_for_fences(&[fence], true, u64::MAX)
                .map_err(|e| format!("Error esperando fence: {e}"))?;
        }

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

        unsafe {
            dev.reset_fences(&[fence])
                .map_err(|e| format!("Error reseteando fence: {e}"))?;
        }

        // Actualiza uniform buffer de cámara y 4 luces del manifiesto
        let extent = self.ctx.swapchain.extent;
        let aspect = (extent.width.max(1) as f32) / (extent.height.max(1) as f32);
        let (eye, target, cam_yaw_rad, cam_pitch_rad) = compute_camera(sim);
        let view = look_at_rh(eye, target, Vec3::Y);
        let proj = perspective_vk(62.0_f32.to_radians(), aspect, 0.08, 45.0);
        let view_proj = proj * view;

        let mut light_pos = [
            [-3.62, 0.88, 1.92, 1.0],
            [0.60, 2.15, 1.65, 1.0],
            [3.35, 1.94, 1.72, 1.0],
            [0.60, 4.20, 7.50, 1.0],
        ];
        let mut light_col = [
            [1.00, 0.82, 0.56, 3.2],
            [1.00, 0.90, 0.74, 4.2],
            [1.00, 0.95, 0.84, 6.5],
            [0.92, 0.95, 1.00, 5.5],
        ];
        if let Some(m) = &sim.manifest {
            for (i, l) in m.lights.iter().take(4).enumerate() {
                light_pos[i] = [l.pos[0], l.pos[1], l.pos[2], 1.0];
                light_col[i] = [l.color[0], l.color[1], l.color[2], l.intensity];
            }
        }
        let ubo = SceneUniform {
            view_proj: view_proj.to_cols_array_2d(),
            cam_pos: [eye.x, eye.y, eye.z, 1.0],
            light_pos,
            light_col,
        };
        unsafe {
            let ptr = dev
                .map_memory(
                    self.scene_memories[frame],
                    0,
                    std::mem::size_of::<SceneUniform>() as vk::DeviceSize,
                    vk::MemoryMapFlags::empty(),
                )
                .map_err(|e| format!("Error mapeando UBO: {e}"))?;
            std::ptr::copy_nonoverlapping(&ubo, ptr as *mut SceneUniform, 1);
            dev.unmap_memory(self.scene_memories[frame]);
        }

        // Graba comandos 3D + 2D
        let cb = self.command_buffers[frame];
        unsafe {
            dev.reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())
                .map_err(|e| format!("Error reseteando command buffer: {e}"))?;
            dev.begin_command_buffer(cb, &vk::CommandBufferBeginInfo::default())
                .map_err(|e| format!("Error iniciando command buffer: {e}"))?;

            let clear_values = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: [0.10, 0.12, 0.15, 1.0],
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                },
            ];
            let rp_begin = vk::RenderPassBeginInfo::default()
                .render_pass(self.ctx.render_pass)
                .framebuffer(self.ctx.swapchain.framebuffers[image_index as usize])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent,
                })
                .clear_values(&clear_values);
            dev.cmd_begin_render_pass(cb, &rp_begin, vk::SubpassContents::INLINE);

            let viewport = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: extent.width as f32,
                height: extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let scissor = vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent,
            };
            dev.cmd_set_viewport(cb, 0, &[viewport]);
            dev.cmd_set_scissor(cb, 0, &[scissor]);

            // === PASE 1: ESCENA 3D PBR ===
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

            let (bed_hinge, front_hinge, porch_pos, porch_yaw, drop_pos, spade_spec) =
                if let Some(m) = &sim.manifest {
                    (
                        Vec3::from_array(m.doors.bedroom.hinge),
                        Vec3::from_array(m.doors.front.hinge),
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
                        Vec3::new(-0.60, 0.0, 1.05),
                        Vec3::new(0.14, 0.0, 3.80),
                        Vec3::new(0.60, 0.016, 4.38),
                        12.0,
                        Vec3::new(3.35, 0.885, 1.72),
                        (Vec3::new(3.35, 1.00, 1.72), -38.0, -135.0, -14.0),
                    )
                };

            if let Some(d_bed) = &self.door_bedroom {
                let m = Mat4::from_translation(bed_hinge)
                    * Mat4::from_rotation_y(sim.bedroom_door_yaw_deg.to_radians());
                self.draw_model(cb, d_bed, m);
            }
            if let Some(d_front) = &self.door_front {
                let m = Mat4::from_translation(front_hinge)
                    * Mat4::from_rotation_y(sim.front_door_yaw_deg.to_radians());
                self.draw_model(cb, d_front, m);
            }

            // Caja cerrada / abierta + pala
            match sim.story.stage {
                StoryStage::WakeUpKnock | StoryStage::OpenFrontDoor | StoryStage::PickupBox => {
                    if let Some(bc) = &self.box_closed {
                        let m = Mat4::from_translation(porch_pos)
                            * Mat4::from_rotation_y(porch_yaw.to_radians());
                        self.draw_model(cb, bc, m);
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
                StoryStage::SpadeShock | StoryStage::FreeRoam => {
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

            // === PASE 2: UI 2D (LUA 5.5.1 + SVG 2 + TEXTOS .TXT) ===
            dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.ui_pipeline);
            dev.cmd_bind_vertex_buffers(cb, 0, &[self.ui_vb], &[0]);
            dev.cmd_bind_index_buffer(cb, self.ui_ib, 0, vk::IndexType::UINT32);

            self.draw_ui_screen(cb, sim, ui, aspect);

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
        for prim in &model.primitives {
            let tex_set = prim
                .texture_idx
                .and_then(|idx| model.textures.get(idx))
                .map(|t| t.desc_set)
                .unwrap_or(self.white_tex.desc_set);
            unsafe {
                dev.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.mesh_pipeline_layout,
                    1,
                    &[tex_set],
                    &[],
                );
                let push = ObjectPush {
                    model: transform.to_cols_array_2d(),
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
        // Premultiplied tint para coincidir con tiny_skia y font.rs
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

    unsafe fn draw_ui_screen(
        &self,
        cb: vk::CommandBuffer,
        sim: &GameSimulation,
        ui: &LuaUiRuntime,
        aspect: f32,
    ) {
        let scr_name = screen_lua_name(sim.screen);
        let Some(scr) = ui.screens.get(scr_name) else {
            // Respaldo mínimo por si no se cargó layout.lua
            unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 0.4, 0.16, [0.24, 0.18, 0.13, 0.92]);
            }
            return;
        };

        // Backdrop cálido u oscuro
        match scr.backdrop.as_str() {
            "dim_warm" => unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.09, 0.07, 0.05, 0.62]);
            },
            "dim_dark" => unsafe {
                self.draw_quad(cb, self.white_tex.desc_set, 0.5, 0.5, 1.0, 1.0, [0.04, 0.04, 0.05, 0.72]);
            },
            _ => {}
        }

        let pulse = 1.0 + (sim.time_sec * 4.5).sin() * 0.05;

        for el in &scr.elements {
            if !sim.is_visible(el.visible_if.as_deref()) {
                continue;
            }
            match el.kind {
                UiKind::Panel => {
                    // layout.lua declara (x, y) como esquina superior-izquierda en paneles
                    let cx = el.x + el.w * 0.5;
                    let cy = el.y + el.h * 0.5;
                    unsafe {
                        // Borde cálido sutil + relleno cartón kraft
                        self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w + 0.006, el.h + 0.008, [0.78, 0.56, 0.34, 0.92]);
                        self.draw_quad(cb, self.white_tex.desc_set, cx, cy, el.w, el.h, [0.19, 0.14, 0.10, 0.92]);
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
                    if let Some(k) = asset_key {
                        if let Some(tex) = self.svg_textures.get(&k) {
                            unsafe {
                                self.draw_quad(cb, tex.desc_set, cx, cy, el.w, el.h, [1.0, 1.0, 1.0, 1.0]);
                            }
                        }
                    }
                    // resvg no incluye fuentes del sistema; dibujamos el título sobre la tarjeta SVG
                    if el.id == "logo" {
                        unsafe {
                            self.draw_text_centered(
                                cb,
                                "EL GOLPE",
                                el.x + el.w * 0.11,
                                el.y - el.h * 0.08,
                                el.h * 0.22,
                                aspect,
                                [0.16, 0.10, 0.06, 1.0],
                            );
                            self.draw_text_centered(
                                cb,
                                "DE LA PALA",
                                el.x + el.w * 0.11,
                                el.y + el.h * 0.13,
                                el.h * 0.25,
                                aspect,
                                [1.0, 0.96, 0.87, 1.0],
                            );
                        }
                    }
                }
                UiKind::Button => {
                    let w = if el.id == "btn_use" { el.w * pulse } else { el.w };
                    let h = if el.id == "btn_use" { el.h * pulse } else { el.h };
                    let mut drew_svg = false;
                    if let Some(svg_raw) = el.svg.as_deref() {
                        let k = normalize_asset_key(svg_raw);
                        if let Some(tex) = self.svg_textures.get(&k) {
                            unsafe {
                                self.draw_quad(cb, tex.desc_set, el.x, el.y, w, h, [1.0, 1.0, 1.0, 1.0]);
                            }
                            drew_svg = true;
                        }
                    }
                    if !drew_svg {
                        unsafe {
                            self.draw_quad(cb, self.white_tex.desc_set, el.x, el.y, w, h, [0.85, 0.58, 0.22, 0.94]);
                        }
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        if el.id != "btn_pause" {
                            // Los botones con icono a la izquierda desplazan el texto hacia la derecha
                            let has_left_icon = el.id != "btn_use";
                            let tx = if has_left_icon {
                                el.x + el.w * 0.11
                            } else {
                                el.x
                            };
                            let text_col = if el.id == "btn_play" || el.id == "btn_resume" {
                                [0.15, 0.09, 0.04, 1.0]
                            } else {
                                [0.98, 0.95, 0.89, 1.0]
                            };
                            unsafe {
                                self.draw_text_centered(cb, &txt, tx, el.y, el.h * 0.42, aspect, text_col);
                            }
                        }
                    }
                }
                UiKind::Toggle => {
                    unsafe {
                        self.draw_quad(cb, self.white_tex.desc_set, el.x, el.y, el.w + 0.006, el.h + 0.008, [0.78, 0.56, 0.34, 0.95]);
                        self.draw_quad(cb, self.white_tex.desc_set, el.x, el.y, el.w, el.h, [0.22, 0.17, 0.12, 0.95]);
                    }
                    let svg_raw = if sim.audio_enabled {
                        el.svg_on.as_deref()
                    } else {
                        el.svg_off.as_deref()
                    };
                    if let Some(raw) = svg_raw {
                        let k = normalize_asset_key(raw);
                        if let Some(tex) = self.svg_textures.get(&k) {
                            unsafe {
                                self.draw_quad(cb, tex.desc_set, el.x - el.w * 0.36, el.y, el.h * 0.55, el.h * 0.72, [1.0, 1.0, 1.0, 1.0]);
                            }
                        }
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        unsafe {
                            self.draw_text_centered(cb, &txt, el.x + 0.04, el.y, 0.042, aspect, [0.97, 0.94, 0.88, 1.0]);
                        }
                    }
                }
                UiKind::Slider => {
                    let t = ((sim.sensitivity - el.min) / (el.max - el.min).max(0.01)).clamp(0.0, 1.0);
                    let track_y = el.y + el.h * 0.24;
                    let fill_w = el.w * t;
                    let knob_x = el.x - el.w * 0.5 + fill_w;
                    unsafe {
                        self.draw_quad(cb, self.white_tex.desc_set, el.x, track_y, el.w, 0.022, [0.16, 0.13, 0.10, 0.95]);
                        self.draw_quad(cb, self.white_tex.desc_set, el.x - el.w * 0.5 + fill_w * 0.5, track_y, fill_w.max(0.005), 0.022, [0.92, 0.66, 0.24, 1.0]);
                        self.draw_quad(cb, self.white_tex.desc_set, knob_x, track_y, 0.032, 0.056, [0.98, 0.94, 0.86, 1.0]);
                    }
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        unsafe {
                            self.draw_text_centered(cb, &txt, el.x, el.y - el.h * 0.24, 0.038, aspect, [0.97, 0.94, 0.88, 1.0]);
                        }
                    }
                }
                UiKind::Text => {
                    if let Some(txt) = resolve_element_text(el, sim, ui) {
                        let line_h = (el.size * 1.6).max(0.032);
                        if el.align == "left" {
                            unsafe {
                                self.draw_text_left(cb, &txt, el.x, el.y, line_h, aspect, [0.97, 0.94, 0.88, 1.0]);
                            }
                        } else {
                            unsafe {
                                self.draw_text_centered(cb, &txt, el.x, el.y, line_h, aspect, [0.97, 0.94, 0.88, 1.0]);
                            }
                        }
                    }
                }
            }
        }
    }

    unsafe fn draw_text_centered(
        &self,
        cb: vk::CommandBuffer,
        text: &str,
        cx: f32,
        cy: f32,
        height_norm: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        if let Some(tex) = self.text_cache.get(text) {
            let tex_aspect = (tex.width.max(1) as f32) / (tex.height.max(1) as f32);
            let h = height_norm;
            let w = (h * tex_aspect / aspect.max(0.5)).min(0.86);
            unsafe {
                self.draw_quad(cb, tex.desc_set, cx, cy, w, h, tint);
            }
        }
    }

    unsafe fn draw_text_left(
        &self,
        cb: vk::CommandBuffer,
        text: &str,
        left_x: f32,
        cy: f32,
        height_norm: f32,
        aspect: f32,
        tint: [f32; 4],
    ) {
        if let Some(tex) = self.text_cache.get(text) {
            let tex_aspect = (tex.width.max(1) as f32) / (tex.height.max(1) as f32);
            let h = height_norm;
            let w = (h * tex_aspect / aspect.max(0.5)).min(0.28);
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
            for tex in self.text_cache.values() {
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
                self.box_closed.take(),
                self.box_open.take(),
                self.spade.take(),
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

            dev.destroy_buffer(self.ui_vb, None);
            dev.free_memory(self.ui_vb_mem, None);
            dev.destroy_buffer(self.ui_ib, None);
            dev.free_memory(self.ui_ib_mem, None);

            for i in 0..FRAMES_IN_FLIGHT {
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
            dev.destroy_pipeline(self.ui_pipeline, None);
            dev.destroy_pipeline_layout(self.ui_pipeline_layout, None);
            dev.destroy_descriptor_pool(self.descriptor_pool, None);
            dev.destroy_descriptor_set_layout(self.scene_set_layout, None);
            dev.destroy_descriptor_set_layout(self.tex_set_layout, None);
        }
    }
}

#[cfg(target_os = "android")]
fn resolve_element_text(
    el: &crate::lua_ui::UiElement,
    sim: &GameSimulation,
    ui: &LuaUiRuntime,
) -> Option<String> {
    if let Some(bind) = el.bind.as_deref() {
        let meta = ui.stage_meta(sim.story.stage)?;
        let raw = match bind {
            "objective" => ui.text(&meta.objective_key),
            "dialogue" => ui.text(&meta.dialogue_key),
            _ => return None,
        };
        if raw.is_empty() {
            return None;
        }
        return Some(raw.to_string());
    }
    if let Some(k) = el.key.as_deref() {
        let base = ui.text(k);
        if el.kind == UiKind::Toggle && k == "opt_audio" {
            let state_lbl = if sim.audio_enabled { "SI" } else { "NO" };
            return Some(format!("{base}: {state_lbl}"));
        }
        if el.kind == UiKind::Slider && k == "opt_sensitivity" {
            return Some(format!("{base}: {:.1}x", sim.sensitivity));
        }
        if !base.is_empty() {
            return Some(base.to_string());
        }
    }
    None
}

#[cfg(target_os = "android")]
fn compute_camera(sim: &GameSimulation) -> (Vec3, Vec3, f32, f32) {
    if sim.screen == ScreenId::Title
        || sim.screen == ScreenId::Settings
        || sim.screen == ScreenId::Controls
    {
        let sway = (sim.time_sec * 0.35).sin() * 0.25;
        let eye = Vec3::new(-2.35, 1.52, 1.35 + sway);
        let target = Vec3::new(0.85, 1.25, 1.75);
        return (eye, target, 90.0_f32.to_radians(), -5.0_f32.to_radians());
    }
    let mut eye = sim.player_pos + Vec3::Y * sim.eye_height;
    if sim.story.stage == StoryStage::SpadeShock && sim.backstep_timer > 0.0 {
        let amp = (sim.backstep_timer / 0.85).min(1.0) * 0.045;
        eye.x += (sim.time_sec * 42.0).sin() * amp;
        eye.y += (sim.time_sec * 53.0).cos() * amp * 0.6;
    }
    let yaw = sim.player_yaw_deg.to_radians();
    let pitch = sim.player_pitch_deg.to_radians();
    let forward = Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    );
    (eye, eye + forward, yaw, pitch)
}

#[cfg(target_os = "android")]
fn perspective_vk(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad * 0.5).tan();
    let nf = 1.0 / (z_near - z_far);
    // Vulkan clip-space: Y invertida (hacia abajo) y profundidad en [0, 1]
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
        .address_mode_w(address_mode);
    unsafe { dev.create_sampler(&info, None) }
        .map_err(|e| format!("Error creando VkSampler: {e}"))
}

#[cfg(target_os = "android")]
fn create_mesh_pipeline(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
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
    let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        // CULL_MODE_NONE protege solapas delgadas de caja e interiores de la casa
        .cull_mode(vk::CullModeFlags::NONE)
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

    let res = unsafe { dev.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) };
    unsafe {
        dev.destroy_shader_module(vert, None);
        dev.destroy_shader_module(frag, None);
    }
    res.map(|v| v[0])
        .map_err(|(_, e)| format!("Error creando mesh pipeline Vulkan 1.1: {e}"))
}

#[cfg(target_os = "android")]
fn create_ui_pipeline(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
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
    // Alfa premultiplicado (coincide con resvg/tiny_skia y font.rs)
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

    let res = unsafe { dev.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) };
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
fn upload_texture(
    ctx: &VulkanContext,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    img: &DecodedImage,
) -> Result<GpuTexture, String> {
    let width = img.width.max(1);
    let height = img.height.max(1);
    let size = img.pixels.len().max(4) as vk::DeviceSize;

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

    let img_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .extent(vk::Extent3D {
            width,
            height,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .format(vk::Format::R8G8B8A8_UNORM)
        .tiling(vk::ImageTiling::OPTIMAL)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .samples(vk::SampleCountFlags::TYPE_1);
    let image = unsafe { ctx.device.create_image(&img_info, None) }
        .map_err(|e| format!("Error creando VkImage de textura: {e}"))?;
    let reqs = unsafe { ctx.device.get_image_memory_requirements(image) };
    let mem_idx = ctx.find_memory_type(
        reqs.memory_type_bits,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    )?;
    let alloc = vk::MemoryAllocateInfo::default()
        .allocation_size(reqs.size)
        .memory_type_index(mem_idx);
    let memory = unsafe { ctx.device.allocate_memory(&alloc, None) }
        .map_err(|e| format!("Error reservando memoria de textura: {e}"))?;
    unsafe { ctx.device.bind_image_memory(image, memory, 0) }
        .map_err(|e| format!("Error enlazando memoria de textura: {e}"))?;

    let cb = ctx.begin_single_time_commands()?;
    transition_image_layout(
        &ctx.device,
        cb,
        image,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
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
    transition_image_layout(
        &ctx.device,
        cb,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    );
    ctx.end_single_time_commands(cb)?;
    unsafe {
        ctx.device.destroy_buffer(staging, None);
        ctx.device.free_memory(staging_mem, None);
    }

    let view = ctx.create_image_view(image, vk::Format::R8G8B8A8_UNORM, vk::ImageAspectFlags::COLOR)?;
    let desc_set = unsafe {
        ctx.device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(pool)
                .set_layouts(std::slice::from_ref(&layout)),
        )
    }
    .map_err(|e| format!("Error asignando descriptor de textura: {e}"))?[0];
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
        ctx.device.update_descriptor_sets(&[write], &[]);
    }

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
fn upload_model(
    ctx: &VulkanContext,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    model: &LoadedModel,
) -> Result<GpuModel, String> {
    let mut textures = Vec::with_capacity(model.images.len());
    for img in &model.images {
        textures.push(upload_texture(ctx, pool, layout, sampler, img)?);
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
fn transition_image_layout(
    dev: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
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
            base_mip_level: 0,
            level_count: 1,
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
unsafe fn destroy_texture(dev: &ash::Device, tex: &GpuTexture) {
    unsafe {
        dev.destroy_image_view(tex.view, None);
        dev.destroy_image(tex.image, None);
        dev.free_memory(tex.memory, None);
    }
}
