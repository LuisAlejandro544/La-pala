//! Inicialización modular del contexto estricto **Vulkan 1.1** para Android 64 bits
//! (`arm64-v8a`): instancia, superficie `VK_KHR_android_surface`, dispositivo físico/lógico,
//! colas, swapchain, profundidad, render pass y framebuffers.

#[cfg(target_os = "android")]
use ash::khr::{android_surface, surface, swapchain};
use ash::{Entry, Instance, vk};
#[cfg(target_os = "android")]
use std::ffi::CString;

#[cfg(target_os = "android")]
pub struct SwapchainBundle {
    pub handle: vk::SwapchainKHR,
    pub format: vk::Format,
    pub extent: vk::Extent2D,
    pub images: Vec<vk::Image>,
    pub image_views: Vec<vk::ImageView>,
    pub depth_image: vk::Image,
    pub depth_memory: vk::DeviceMemory,
    pub depth_view: vk::ImageView,
    pub depth_format: vk::Format,
    pub framebuffers: Vec<vk::Framebuffer>,
}

#[cfg(target_os = "android")]
pub struct VulkanContext {
    _entry: Entry,
    pub instance: Instance,
    pub surface_loader: surface::Instance,
    pub android_surface_loader: android_surface::Instance,
    pub surface: vk::SurfaceKHR,
    pub physical_device: vk::PhysicalDevice,
    pub device_api_version: u32,
    pub mem_props: vk::PhysicalDeviceMemoryProperties,
    pub device: ash::Device,
    pub graphics_family: u32,
    pub graphics_queue: vk::Queue,
    pub present_queue: vk::Queue,
    pub swapchain_loader: swapchain::Device,
    pub render_pass: vk::RenderPass,
    pub command_pool: vk::CommandPool,
    pub swapchain: SwapchainBundle,
}

#[cfg(not(target_os = "android"))]
pub struct VulkanContext {
    _entry: Entry,
    instance: Instance,
    physical_device: vk::PhysicalDevice,
    device_api_version: u32,
}

#[cfg(target_os = "android")]
impl VulkanContext {
    pub fn create_android(
        window: &ndk::native_window::NativeWindow,
        required_api: u32,
    ) -> Result<Self, String> {
        let entry =
            unsafe { Entry::load() }.map_err(|e| format!("libvulkan.so no disponible: {e}"))?;

        let app_name = CString::new("La pala").unwrap();
        let eng_name = CString::new("PalaEngineVulkan11").unwrap();
        let app_info = vk::ApplicationInfo::default()
            .application_name(&app_name)
            .application_version(vk::make_api_version(0, 1, 0, 0))
            .engine_name(&eng_name)
            .engine_version(vk::make_api_version(0, 1, 0, 0))
            .api_version(required_api);

        let inst_exts = [
            surface::NAME.as_ptr(),
            android_surface::NAME.as_ptr(),
        ];

        let create_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&inst_exts);

        let instance = unsafe { entry.create_instance(&create_info, None) }
            .map_err(|e| format!("Error creando instancia Vulkan 1.1: {e}"))?;

        let surface_loader = surface::Instance::new(&entry, &instance);
        let android_surface_loader = android_surface::Instance::new(&entry, &instance);

        let surface_info = vk::AndroidSurfaceCreateInfoKHR::default()
            .window(window.ptr().as_ptr().cast());
        let surface_khr = unsafe {
            android_surface_loader.create_android_surface(&surface_info, None)
        }
        .map_err(|e| format!("Error creando VK_KHR_android_surface: {e}"))?;

        let physical_devices = unsafe { instance.enumerate_physical_devices() }
            .map_err(|e| format!("Error enumerando GPUs Vulkan: {e}"))?;

        // Filtra ESTRICTAMENTE GPUs que soporten Vulkan 1.1 + swapchain + cola gráfica/presentación
        let mut chosen = None;
        for pd in physical_devices {
            let props = unsafe { instance.get_physical_device_properties(pd) };
            if props.api_version < required_api {
                continue;
            }
            if !device_supports_swapchain(&instance, pd) {
                continue;
            }
            if let Some((gfx_q, pres_q)) =
                find_queue_families(&instance, &surface_loader, pd, surface_khr)
            {
                chosen = Some((pd, props.api_version, gfx_q, pres_q));
                break;
            }
        }

        let (physical_device, device_api_version, graphics_family, present_family) = chosen
            .ok_or_else(|| {
                "Ningún procesador gráfico cumple el requisito obligatorio de Vulkan 1.1 con presentación.".to_string()
            })?;

        let mem_props =
            unsafe { instance.get_physical_device_memory_properties(physical_device) };

        let queue_priority = [1.0_f32];
        let mut queue_infos = vec![vk::DeviceQueueCreateInfo::default()
            .queue_family_index(graphics_family)
            .queue_priorities(&queue_priority)];
        if present_family != graphics_family {
            queue_infos.push(
                vk::DeviceQueueCreateInfo::default()
                    .queue_family_index(present_family)
                    .queue_priorities(&queue_priority),
            );
        }

        let dev_exts = [swapchain::NAME.as_ptr()];
        let features = vk::PhysicalDeviceFeatures::default();
        let dev_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_infos)
            .enabled_extension_names(&dev_exts)
            .enabled_features(&features);

        let device = unsafe { instance.create_device(physical_device, &dev_info, None) }
            .map_err(|e| format!("Error creando dispositivo lógico Vulkan 1.1: {e}"))?;

        let graphics_queue = unsafe { device.get_device_queue(graphics_family, 0) };
        let present_queue = unsafe { device.get_device_queue(present_family, 0) };
        let swapchain_loader = swapchain::Device::new(&instance, &device);

        let pool_info = vk::CommandPoolCreateInfo::default()
            .queue_family_index(graphics_family)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
        let command_pool = unsafe { device.create_command_pool(&pool_info, None) }
            .map_err(|e| format!("Error creando CommandPool: {e}"))?;

        let depth_format = find_depth_format(&instance, physical_device);
        let caps = unsafe {
            surface_loader.get_physical_device_surface_capabilities(physical_device, surface_khr)
        }
        .map_err(|e| format!("Error leyendo capacidades de superficie: {e}"))?;
        let formats = unsafe {
            surface_loader.get_physical_device_surface_formats(physical_device, surface_khr)
        }
        .map_err(|e| format!("Error leyendo formatos de superficie: {e}"))?;
        let surface_format = pick_surface_format(&formats);

        let render_pass = create_render_pass(&device, surface_format.format, depth_format)?;
        let win_w = window.width().max(1) as u32;
        let win_h = window.height().max(1) as u32;
        let swapchain_bundle = create_swapchain_bundle(
            &instance,
            &surface_loader,
            &device,
            &swapchain_loader,
            physical_device,
            surface_khr,
            &mem_props,
            render_pass,
            depth_format,
            surface_format,
            &caps,
            win_w,
            win_h,
            vk::SwapchainKHR::null(),
        )?;

        Ok(Self {
            _entry: entry,
            instance,
            surface_loader,
            android_surface_loader,
            surface: surface_khr,
            physical_device,
            device_api_version,
            mem_props,
            device,
            graphics_family,
            graphics_queue,
            present_queue,
            swapchain_loader,
            render_pass,
            command_pool,
            swapchain: swapchain_bundle,
        })
    }

    pub fn recreate_swapchain(&mut self, width: u32, height: u32) -> Result<(), String> {
        unsafe {
            let _ = self.device.device_wait_idle();
        }
        let caps = unsafe {
            self.surface_loader
                .get_physical_device_surface_capabilities(self.physical_device, self.surface)
        }
        .map_err(|e| format!("Error leyendo capacidades al recrear swapchain: {e}"))?;
        let formats = unsafe {
            self.surface_loader
                .get_physical_device_surface_formats(self.physical_device, self.surface)
        }
        .map_err(|e| format!("Error leyendo formatos al recrear swapchain: {e}"))?;
        let surface_format = pick_surface_format(&formats);

        let w = if width > 0 { width } else { self.swapchain.extent.width.max(1) };
        let h = if height > 0 { height } else { self.swapchain.extent.height.max(1) };
        let old_handle = self.swapchain.handle;

        let new_bundle = create_swapchain_bundle(
            &self.instance,
            &self.surface_loader,
            &self.device,
            &self.swapchain_loader,
            self.physical_device,
            self.surface,
            &self.mem_props,
            self.render_pass,
            self.swapchain.depth_format,
            surface_format,
            &caps,
            w,
            h,
            old_handle,
        )?;

        let old = std::mem::replace(&mut self.swapchain, new_bundle);
        self.destroy_swapchain_bundle(old);
        Ok(())
    }

    fn destroy_swapchain_bundle(&self, sc: SwapchainBundle) {
        unsafe {
            for fb in sc.framebuffers {
                self.device.destroy_framebuffer(fb, None);
            }
            self.device.destroy_image_view(sc.depth_view, None);
            self.device.destroy_image(sc.depth_image, None);
            self.device.free_memory(sc.depth_memory, None);
            for view in sc.image_views {
                self.device.destroy_image_view(view, None);
            }
            self.swapchain_loader.destroy_swapchain(sc.handle, None);
        }
    }

    pub fn find_memory_type(
        &self,
        type_filter: u32,
        properties: vk::MemoryPropertyFlags,
    ) -> Result<u32, String> {
        find_memory_type_from_props(&self.mem_props, type_filter, properties)
    }

    pub fn create_buffer(
        &self,
        size: vk::DeviceSize,
        usage: vk::BufferUsageFlags,
        properties: vk::MemoryPropertyFlags,
    ) -> Result<(vk::Buffer, vk::DeviceMemory), String> {
        let info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let buffer = unsafe { self.device.create_buffer(&info, None) }
            .map_err(|e| format!("Error creando VkBuffer: {e}"))?;
        let reqs = unsafe { self.device.get_buffer_memory_requirements(buffer) };
        let mem_idx = self.find_memory_type(reqs.memory_type_bits, properties)?;
        let alloc = vk::MemoryAllocateInfo::default()
            .allocation_size(reqs.size)
            .memory_type_index(mem_idx);
        let memory = unsafe { self.device.allocate_memory(&alloc, None) }
            .map_err(|e| format!("Error reservando memoria de buffer: {e}"))?;
        unsafe { self.device.bind_buffer_memory(buffer, memory, 0) }
            .map_err(|e| format!("Error enlazando memoria de buffer: {e}"))?;
        Ok((buffer, memory))
    }

    /// Indica si un formato soporta `vkCmdBlitImage` con filtrado lineal para mipmaps en GPU.
    pub fn supports_linear_blit(&self, format: vk::Format) -> bool {
        let props = unsafe {
            self.instance
                .get_physical_device_format_properties(self.physical_device, format)
        };
        let req = vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR
            | vk::FormatFeatureFlags::BLIT_SRC
            | vk::FormatFeatureFlags::BLIT_DST;
        props.optimal_tiling_features.contains(req)
    }

    /// Reserva memoria GPU priorizando `LAZILY_ALLOCATED` (TBDR SRAM) con respaldo `DEVICE_LOCAL`.
    pub fn allocate_depth_memory(&self, type_bits: u32, size: vk::DeviceSize) -> Result<vk::DeviceMemory, String> {
        let mem_idx = self
            .find_memory_type(type_bits, vk::MemoryPropertyFlags::LAZILY_ALLOCATED)
            .or_else(|_| self.find_memory_type(type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL))?;
        let alloc = vk::MemoryAllocateInfo::default()
            .allocation_size(size)
            .memory_type_index(mem_idx);
        unsafe { self.device.allocate_memory(&alloc, None) }
            .map_err(|e| format!("Error reservando memoria de profundidad: {e}"))
    }

    /// Selecciona un formato de profundidad muestreable en shaders para el Shadow Map de la linterna.
    /// `D16_UNORM` es obligatorio en Vulkan 1.1 para `DEPTH_STENCIL_ATTACHMENT | SAMPLED_IMAGE`.
    pub fn find_shadow_depth_format(&self) -> vk::Format {
        let req = vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT
            | vk::FormatFeatureFlags::SAMPLED_IMAGE;
        for fmt in [vk::Format::D32_SFLOAT, vk::Format::D16_UNORM] {
            let props = unsafe {
                self.instance
                    .get_physical_device_format_properties(self.physical_device, fmt)
            };
            if props.optimal_tiling_features.contains(req) {
                return fmt;
            }
        }
        vk::Format::D16_UNORM
    }

    pub fn create_image_view(
        &self,
        image: vk::Image,
        format: vk::Format,
        aspect: vk::ImageAspectFlags,
    ) -> Result<vk::ImageView, String> {
        create_image_view_raw(&self.device, image, format, aspect)
    }

    pub fn begin_single_time_commands(&self) -> Result<vk::CommandBuffer, String> {
        let alloc = vk::CommandBufferAllocateInfo::default()
            .command_pool(self.command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);
        let cb = unsafe { self.device.allocate_command_buffers(&alloc) }
            .map_err(|e| format!("Error asignando command buffer temporal: {e}"))?[0];
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        unsafe { self.device.begin_command_buffer(cb, &begin) }
            .map_err(|e| format!("Error iniciando command buffer temporal: {e}"))?;
        Ok(cb)
    }

    pub fn end_single_time_commands(&self, cb: vk::CommandBuffer) -> Result<(), String> {
        unsafe {
            self.device
                .end_command_buffer(cb)
                .map_err(|e| format!("Error cerrando command buffer temporal: {e}"))?;
            let submit = vk::SubmitInfo::default().command_buffers(std::slice::from_ref(&cb));
            self.device
                .queue_submit(self.graphics_queue, &[submit], vk::Fence::null())
                .map_err(|e| format!("Error enviando copia a GPU: {e}"))?;
            self.device
                .queue_wait_idle(self.graphics_queue)
                .map_err(|e| format!("Error esperando cola gráfica: {e}"))?;
            self.device.free_command_buffers(self.command_pool, &[cb]);
        }
        Ok(())
    }

    pub fn verify_alive(&self) -> Result<(), String> {
        if self.device_api_version < vk::API_VERSION_1_1 {
            return Err("Versión de Vulkan inferior a 1.1".to_string());
        }
        Ok(())
    }
}

#[cfg(target_os = "android")]
impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            // Extrae el swapchain para destruirlo limpiamente antes del dispositivo
            for fb in self.swapchain.framebuffers.drain(..) {
                self.device.destroy_framebuffer(fb, None);
            }
            self.device.destroy_image_view(self.swapchain.depth_view, None);
            self.device.destroy_image(self.swapchain.depth_image, None);
            self.device.free_memory(self.swapchain.depth_memory, None);
            for view in self.swapchain.image_views.drain(..) {
                self.device.destroy_image_view(view, None);
            }
            self.swapchain_loader
                .destroy_swapchain(self.swapchain.handle, None);
            self.device.destroy_command_pool(self.command_pool, None);
            self.device.destroy_render_pass(self.render_pass, None);
            self.device.destroy_device(None);
            self.surface_loader.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
        }
    }
}

#[cfg(not(target_os = "android"))]
impl VulkanContext {
    pub fn verify_alive(&self) -> Result<(), String> {
        if self.device_api_version < vk::API_VERSION_1_1 {
            return Err("Versión de Vulkan inferior a 1.1".to_string());
        }
        let _ = self.physical_device;
        Ok(())
    }
}

#[cfg(not(target_os = "android"))]
impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            self.instance.destroy_instance(None);
        }
    }
}

#[cfg(target_os = "android")]
fn device_supports_swapchain(instance: &Instance, pd: vk::PhysicalDevice) -> bool {
    let Ok(exts) = (unsafe { instance.enumerate_device_extension_properties(pd) }) else {
        return false;
    };
    let target = swapchain::NAME;
    exts.iter().any(|ext| {
        let name = unsafe { std::ffi::CStr::from_ptr(ext.extension_name.as_ptr()) };
        name == target
    })
}

#[cfg(target_os = "android")]
fn find_queue_families(
    instance: &Instance,
    surface_loader: &surface::Instance,
    pd: vk::PhysicalDevice,
    surface_khr: vk::SurfaceKHR,
) -> Option<(u32, u32)> {
    let families = unsafe { instance.get_physical_device_queue_family_properties(pd) };
    let mut gfx = None;
    let mut pres = None;
    for (idx, fam) in families.iter().enumerate() {
        let i = idx as u32;
        if fam.queue_flags.contains(vk::QueueFlags::GRAPHICS) && gfx.is_none() {
            gfx = Some(i);
        }
        let supports_present = unsafe {
            surface_loader.get_physical_device_surface_support(pd, i, surface_khr)
        }
        .unwrap_or(false);
        if supports_present && pres.is_none() {
            pres = Some(i);
        }
        if gfx == pres && gfx.is_some() {
            return Some((i, i));
        }
    }
    Some((gfx?, pres?))
}

#[cfg(target_os = "android")]
fn pick_surface_format(formats: &[vk::SurfaceFormatKHR]) -> vk::SurfaceFormatKHR {
    // mesh.frag ya codifica gamma sRGB al final: preferimos UNORM para no duplicar gamma.
    for preferred in [vk::Format::B8G8R8A8_UNORM, vk::Format::R8G8B8A8_UNORM] {
        if let Some(f) = formats.iter().find(|f| f.format == preferred) {
            return *f;
        }
    }
    formats
        .first()
        .copied()
        .unwrap_or(vk::SurfaceFormatKHR {
            format: vk::Format::R8G8B8A8_UNORM,
            color_space: vk::ColorSpaceKHR::SRGB_NONLINEAR,
        })
}

#[cfg(target_os = "android")]
fn find_depth_format(instance: &Instance, pd: vk::PhysicalDevice) -> vk::Format {
    // D24_UNORM_S8_UINT ofrece excelente compresión ZS en GPUs móviles TBDR (Mali/Adreno)
    // sin z-fighting en escenas interiores de 2 pisos.
    for fmt in [
        vk::Format::D24_UNORM_S8_UINT,
        vk::Format::D32_SFLOAT,
        vk::Format::D16_UNORM,
    ] {
        let props = unsafe { instance.get_physical_device_format_properties(pd, fmt) };
        if props
            .optimal_tiling_features
            .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
        {
            return fmt;
        }
    }
    vk::Format::D16_UNORM
}

#[cfg(target_os = "android")]
fn find_memory_type_from_props(
    mem_props: &vk::PhysicalDeviceMemoryProperties,
    type_filter: u32,
    properties: vk::MemoryPropertyFlags,
) -> Result<u32, String> {
    for i in 0..mem_props.memory_type_count {
        if (type_filter & (1 << i)) != 0
            && mem_props.memory_types[i as usize]
                .property_flags
                .contains(properties)
        {
            return Ok(i);
        }
    }
    Err("No se encontró tipo de memoria Vulkan compatible.".to_string())
}

#[cfg(target_os = "android")]
fn create_image_view_raw(
    device: &ash::Device,
    image: vk::Image,
    format: vk::Format,
    aspect: vk::ImageAspectFlags,
) -> Result<vk::ImageView, String> {
    let info = vk::ImageViewCreateInfo::default()
        .image(image)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(format)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: aspect,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        });
    unsafe { device.create_image_view(&info, None) }
        .map_err(|e| format!("Error creando VkImageView: {e}"))
}

#[cfg(target_os = "android")]
fn create_render_pass(
    device: &ash::Device,
    color_format: vk::Format,
    depth_format: vk::Format,
) -> Result<vk::RenderPass, String> {
    let color_att = vk::AttachmentDescription::default()
        .format(color_format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::CLEAR)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .final_layout(vk::ImageLayout::PRESENT_SRC_KHR);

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

    let dep = vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .dst_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .dst_access_mask(
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
        );

    let attachments = [color_att, depth_att];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(std::slice::from_ref(&subpass))
        .dependencies(std::slice::from_ref(&dep));

    unsafe { device.create_render_pass(&info, None) }
        .map_err(|e| format!("Error creando VkRenderPass: {e}"))
}

#[cfg(target_os = "android")]
#[allow(clippy::too_many_arguments)]
fn create_swapchain_bundle(
    _instance: &Instance,
    surface_loader: &surface::Instance,
    device: &ash::Device,
    swapchain_loader: &swapchain::Device,
    physical_device: vk::PhysicalDevice,
    surface_khr: vk::SurfaceKHR,
    mem_props: &vk::PhysicalDeviceMemoryProperties,
    render_pass: vk::RenderPass,
    depth_format: vk::Format,
    surface_format: vk::SurfaceFormatKHR,
    caps: &vk::SurfaceCapabilitiesKHR,
    win_w: u32,
    win_h: u32,
    old_swapchain: vk::SwapchainKHR,
) -> Result<SwapchainBundle, String> {
    // Preferimos IDENTITY en Android para que el compositor rote la imagen a horizontal
    // automáticamente y evitar que el juego 3D y la UI salgan girados 90°.
    let pre_transform = if caps
        .supported_transforms
        .contains(vk::SurfaceTransformFlagsKHR::IDENTITY)
    {
        vk::SurfaceTransformFlagsKHR::IDENTITY
    } else {
        caps.current_transform
    };

    let rotated_90_or_270 = caps.current_transform
        .intersects(
            vk::SurfaceTransformFlagsKHR::ROTATE_90 | vk::SurfaceTransformFlagsKHR::ROTATE_270,
        );

    let mut extent = if caps.current_extent.width != u32::MAX {
        caps.current_extent
    } else {
        vk::Extent2D {
            width: win_w.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
            height: win_h.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
        }
    };

    // Si elegimos IDENTITY sobre una pantalla físicamente vertical en modo horizontal,
    // invertimos extent a horizontal (respetando min/max del driver Vulkan).
    if pre_transform == vk::SurfaceTransformFlagsKHR::IDENTITY
        && rotated_90_or_270
        && extent.height > extent.width
    {
        let swapped_w = extent
            .height
            .clamp(caps.min_image_extent.width, caps.max_image_extent.width);
        let swapped_h = extent
            .width
            .clamp(caps.min_image_extent.height, caps.max_image_extent.height);
        extent = vk::Extent2D {
            width: swapped_w,
            height: swapped_h,
        };
    }

    let mut image_count = caps.min_image_count.saturating_add(1);
    if caps.max_image_count > 0 && image_count > caps.max_image_count {
        image_count = caps.max_image_count;
    }

    let present_modes = unsafe {
        surface_loader.get_physical_device_surface_present_modes(physical_device, surface_khr)
    }
    .unwrap_or_else(|_| vec![vk::PresentModeKHR::FIFO]);
    // FIFO garantiza sincronización suave con el refresco de pantalla móvil sin
    // sobrecalentar la GPU ni provocar throttling térmico como MAILBOX sin tope.
    let present_mode = if present_modes.contains(&vk::PresentModeKHR::FIFO) {
        vk::PresentModeKHR::FIFO
    } else if present_modes.contains(&vk::PresentModeKHR::MAILBOX) {
        vk::PresentModeKHR::MAILBOX
    } else {
        present_modes.first().copied().unwrap_or(vk::PresentModeKHR::FIFO)
    };

    let composite_alpha = [
        vk::CompositeAlphaFlagsKHR::OPAQUE,
        vk::CompositeAlphaFlagsKHR::INHERIT,
        vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
        vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
    ]
    .into_iter()
    .find(|flag| caps.supported_composite_alpha.contains(*flag))
    .unwrap_or(vk::CompositeAlphaFlagsKHR::OPAQUE);

    let sc_info = vk::SwapchainCreateInfoKHR::default()
        .surface(surface_khr)
        .min_image_count(image_count)
        .image_format(surface_format.format)
        .image_color_space(surface_format.color_space)
        .image_extent(extent)
        .image_array_layers(1)
        .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
        .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
        .pre_transform(pre_transform)
        .composite_alpha(composite_alpha)
        .present_mode(present_mode)
        .clipped(true)
        .old_swapchain(old_swapchain);

    let handle = unsafe { swapchain_loader.create_swapchain(&sc_info, None) }
        .map_err(|e| format!("Error creando VkSwapchainKHR: {e}"))?;
    let images = unsafe { swapchain_loader.get_swapchain_images(handle) }
        .map_err(|e| format!("Error obteniendo imágenes del swapchain: {e}"))?;

    let mut image_views = Vec::with_capacity(images.len());
    for &img in &images {
        image_views.push(create_image_view_raw(
            device,
            img,
            surface_format.format,
            vk::ImageAspectFlags::COLOR,
        )?);
    }

    // Imagen de profundidad transitoria (permanece en SRAM de tile en GPUs móviles TBDR)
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
    let depth_image = unsafe { device.create_image(&depth_info, None) }
        .map_err(|e| format!("Error creando imagen de profundidad: {e}"))?;
    let d_reqs = unsafe { device.get_image_memory_requirements(depth_image) };
    let d_mem_idx = find_memory_type_from_props(
        mem_props,
        d_reqs.memory_type_bits,
        vk::MemoryPropertyFlags::LAZILY_ALLOCATED,
    )
    .or_else(|_| {
        find_memory_type_from_props(
            mem_props,
            d_reqs.memory_type_bits,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )
    })?;
    let d_alloc = vk::MemoryAllocateInfo::default()
        .allocation_size(d_reqs.size)
        .memory_type_index(d_mem_idx);
    let depth_memory = unsafe { device.allocate_memory(&d_alloc, None) }
        .map_err(|e| format!("Error reservando memoria de profundidad: {e}"))?;
    unsafe { device.bind_image_memory(depth_image, depth_memory, 0) }
        .map_err(|e| format!("Error enlazando memoria de profundidad: {e}"))?;
    let depth_view = create_image_view_raw(
        device,
        depth_image,
        depth_format,
        vk::ImageAspectFlags::DEPTH,
    )?;

    let mut framebuffers = Vec::with_capacity(image_views.len());
    for &view in &image_views {
        let attachments = [view, depth_view];
        let fb_info = vk::FramebufferCreateInfo::default()
            .render_pass(render_pass)
            .attachments(&attachments)
            .width(extent.width)
            .height(extent.height)
            .layers(1);
        let fb = unsafe { device.create_framebuffer(&fb_info, None) }
            .map_err(|e| format!("Error creando VkFramebuffer: {e}"))?;
        framebuffers.push(fb);
    }

    Ok(SwapchainBundle {
        handle,
        format: surface_format.format,
        extent,
        images,
        image_views,
        depth_image,
        depth_memory,
        depth_view,
        depth_format,
        framebuffers,
    })
}
