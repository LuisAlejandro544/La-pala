//! Gestión de recursos Vulkan 1.1: buffers, texturas SRGB/UNORM con mipmaps GPU,
//! samplers, render passes offscreen/bloom, descriptores y liberación segura.

#[cfg(target_os = "android")]
use super::gpu_alloc::{GpuAllocation, GpuMemoryPool};
#[cfg(target_os = "android")]
use super::types::{BloomTarget, GpuModel, GpuPrimitive, GpuTexture, OffscreenTarget, ShadowTarget};
#[cfg(target_os = "android")]
use crate::assets::ktx::{KtxTexture, parse_ktx1};
#[cfg(target_os = "android")]
use crate::assets::{DecodedImage, LoadedModel};
#[cfg(target_os = "android")]
use crate::vulkan::device::VulkanContext;
#[cfg(target_os = "android")]
use ash::vk;
#[cfg(target_os = "android")]
use std::collections::HashMap;

#[cfg(target_os = "android")]
pub(crate) fn calc_offscreen_extent(swap_extent: vk::Extent2D, scale: f32) -> vk::Extent2D {
    let s = scale.clamp(0.4, 1.0);
    vk::Extent2D {
        width: ((swap_extent.width.max(1) as f32) * s).round().max(160.0) as u32,
        height: ((swap_extent.height.max(1) as f32) * s).round().max(90.0) as u32,
    }
}

#[cfg(target_os = "android")]
pub(crate) fn calc_bloom_extent(off_extent: vk::Extent2D) -> vk::Extent2D {
    vk::Extent2D {
        width: (off_extent.width / 4).max(64),
        height: (off_extent.height / 4).max(36),
    }
}


#[cfg(target_os = "android")]
pub(crate) fn as_bytes<T>(slice: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, std::mem::size_of_val(slice)) }
}

/// Crea un sampler lineal con filtrado anisotrópico opcional (usar `0.0` para 2D/UI/post/bloom).
#[cfg(target_os = "android")]
pub(crate) fn create_sampler(
    dev: &ash::Device,
    address_mode: vk::SamplerAddressMode,
    max_anisotropy: f32,
) -> Result<vk::Sampler, String> {
    let enable_aniso = max_anisotropy >= 1.0;
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
        .address_mode_u(address_mode)
        .address_mode_v(address_mode)
        .address_mode_w(address_mode)
        .anisotropy_enable(enable_aniso)
        .max_anisotropy(if enable_aniso { max_anisotropy } else { 1.0 })
        .min_lod(0.0)
        .max_lod(vk::LOD_CLAMP_NONE);
    unsafe { dev.create_sampler(&info, None) }
        .map_err(|e| format!("Error creando VkSampler: {e}"))
}

/// Sampler Hardware PCF para `sampler2DShadow` (comparación `LESS_OR_EQUAL` y filtro bilineal si el driver lo soporta).
#[cfg(target_os = "android")]
pub(crate) fn create_shadow_sampler(
    dev: &ash::Device,
    linear_filter: bool,
) -> Result<vk::Sampler, String> {
    let filter = if linear_filter {
        vk::Filter::LINEAR
    } else {
        vk::Filter::NEAREST
    };
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(filter)
        .min_filter(filter)
        .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
        .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .compare_enable(true)
        .compare_op(vk::CompareOp::LESS_OR_EQUAL)
        .min_lod(0.0)
        .max_lod(0.0);
    unsafe { dev.create_sampler(&info, None) }
        .map_err(|e| format!("Error creando shadow VkSampler: {e}"))
}

/// Render pass solo-profundidad para el Shadow Map. Termina en `DEPTH_STENCIL_READ_ONLY_OPTIMAL`.
#[cfg(target_os = "android")]
pub(crate) fn create_shadow_render_pass(
    dev: &ash::Device,
    depth_format: vk::Format,
) -> Result<vk::RenderPass, String> {
    let depth_att = vk::AttachmentDescription::default()
        .format(depth_format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::CLEAR)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .final_layout(vk::ImageLayout::DEPTH_STENCIL_READ_ONLY_OPTIMAL);
    let depth_ref = vk::AttachmentReference {
        attachment: 0,
        layout: vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
    };
    let subpass = vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .depth_stencil_attachment(&depth_ref);
    let deps = [
        vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .dst_stage_mask(vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS)
            .src_access_mask(vk::AccessFlags::SHADER_READ)
            .dst_access_mask(vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE),
        vk::SubpassDependency::default()
            .src_subpass(0)
            .dst_subpass(vk::SUBPASS_EXTERNAL)
            .src_stage_mask(vk::PipelineStageFlags::LATE_FRAGMENT_TESTS)
            .dst_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .src_access_mask(vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ),
    ];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(std::slice::from_ref(&depth_att))
        .subpasses(std::slice::from_ref(&subpass))
        .dependencies(&deps);
    unsafe { dev.create_render_pass(&info, None) }
        .map_err(|e| format!("Error creando shadow render pass: {e}"))
}

#[cfg(target_os = "android")]
pub(crate) fn create_shadow_target(
    ctx: &VulkanContext,
    render_pass: vk::RenderPass,
    depth_format: vk::Format,
    size: u32,
) -> Result<ShadowTarget, String> {
    let dev = &ctx.device;
    let dim = size.max(256);
    let img_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(depth_format)
        .extent(vk::Extent3D {
            width: dim,
            height: dim,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED);
    let depth_image = unsafe { dev.create_image(&img_info, None) }
        .map_err(|e| format!("Error creando imagen de shadow map: {e}"))?;
    let reqs = unsafe { dev.get_image_memory_requirements(depth_image) };
    let mem_idx = ctx.find_memory_type(reqs.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let depth_memory = unsafe {
        dev.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(reqs.size)
                .memory_type_index(mem_idx),
            None,
        )
    }
    .map_err(|e| format!("Error reservando memoria de shadow map: {e}"))?;
    unsafe { dev.bind_image_memory(depth_image, depth_memory, 0) }
        .map_err(|e| format!("Error enlazando memoria de shadow map: {e}"))?;
    let depth_view = ctx.create_image_view(depth_image, depth_format, vk::ImageAspectFlags::DEPTH)?;

    // Transición inicial única a DEPTH_STENCIL_READ_ONLY_OPTIMAL para que nunca quede en UNDEFINED
    // incluso en frames donde la linterna está apagada y se omite el pase de sombras.
    let cb = ctx.begin_single_time_commands()?;
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::DEPTH_STENCIL_READ_ONLY_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(depth_image)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::DEPTH,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        })
        .src_access_mask(vk::AccessFlags::empty())
        .dst_access_mask(vk::AccessFlags::SHADER_READ);
    unsafe {
        dev.cmd_pipeline_barrier(
            cb,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier],
        );
    }
    ctx.end_single_time_commands(cb)?;

    let fb_info = vk::FramebufferCreateInfo::default()
        .render_pass(render_pass)
        .attachments(std::slice::from_ref(&depth_view))
        .width(dim)
        .height(dim)
        .layers(1);
    let framebuffer = unsafe { dev.create_framebuffer(&fb_info, None) }
        .map_err(|e| format!("Error creando framebuffer shadow map: {e}"))?;
    Ok(ShadowTarget {
        depth_image,
        depth_memory,
        depth_view,
        framebuffer,
        extent: vk::Extent2D {
            width: dim,
            height: dim,
        },
    })
}

#[cfg(target_os = "android")]
pub(crate) unsafe fn destroy_shadow_target(dev: &ash::Device, t: &ShadowTarget) {
    unsafe {
        dev.destroy_framebuffer(t.framebuffer, None);
        dev.destroy_image_view(t.depth_view, None);
        dev.destroy_image(t.depth_image, None);
        dev.free_memory(t.depth_memory, None);
    }
}

#[cfg(target_os = "android")]
pub(crate) fn create_offscreen_render_pass(
    dev: &ash::Device,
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
pub(crate) fn create_offscreen_target(
    ctx: &VulkanContext,
    render_pass: vk::RenderPass,
    color_format: vk::Format,
    extent: vk::Extent2D,
) -> Result<OffscreenTarget, String> {
    let dev = &ctx.device;
    let color_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(color_format)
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
        color_format,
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
pub(crate) unsafe fn destroy_offscreen_target(dev: &ash::Device, t: &OffscreenTarget) {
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
pub(crate) fn create_bloom_render_pass(
    dev: &ash::Device,
    color_format: vk::Format,
) -> Result<vk::RenderPass, String> {
    let color_att = vk::AttachmentDescription::default()
        .format(color_format)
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
pub(crate) fn create_bloom_target(
    ctx: &VulkanContext,
    render_pass: vk::RenderPass,
    color_format: vk::Format,
    extent: vk::Extent2D,
) -> Result<BloomTarget, String> {
    let dev = &ctx.device;
    let color_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(color_format)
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
        color_format,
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
pub(crate) unsafe fn destroy_bloom_target(dev: &ash::Device, t: &BloomTarget) {
    unsafe {
        dev.destroy_framebuffer(t.framebuffer, None);
        dev.destroy_image_view(t.color_view, None);
        dev.destroy_image(t.color_image, None);
        dev.free_memory(t.color_memory, None);
    }
}

#[cfg(target_os = "android")]
pub(crate) fn update_texture_descriptor(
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

/// Enlaza el Shadow Map en `set = 0, binding = 1` con layout `DEPTH_STENCIL_READ_ONLY_OPTIMAL`.
#[cfg(target_os = "android")]
pub(crate) fn update_scene_shadow_descriptor(
    dev: &ash::Device,
    scene_set: vk::DescriptorSet,
    shadow_sampler: vk::Sampler,
    shadow_view: vk::ImageView,
) {
    let img_desc = vk::DescriptorImageInfo {
        sampler: shadow_sampler,
        image_view: shadow_view,
        image_layout: vk::ImageLayout::DEPTH_STENCIL_READ_ONLY_OPTIMAL,
    };
    let write = vk::WriteDescriptorSet::default()
        .dst_set(scene_set)
        .dst_binding(1)
        .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .image_info(std::slice::from_ref(&img_desc));
    unsafe {
        dev.update_descriptor_sets(&[write], &[]);
    }
}

/// Enlaza las tres texturas PBR de un material en `set = 1` (0=albedo, 1=normal, 2=metallic-roughness).
#[cfg(target_os = "android")]
pub(crate) fn update_material_descriptor(
    dev: &ash::Device,
    mat_set: vk::DescriptorSet,
    sampler: vk::Sampler,
    albedo_view: vk::ImageView,
    normal_view: vk::ImageView,
    mr_view: vk::ImageView,
) {
    let albedo_info = vk::DescriptorImageInfo {
        sampler,
        image_view: albedo_view,
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    };
    let normal_info = vk::DescriptorImageInfo {
        sampler,
        image_view: normal_view,
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    };
    let mr_info = vk::DescriptorImageInfo {
        sampler,
        image_view: mr_view,
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    };
    let writes = [
        vk::WriteDescriptorSet::default()
            .dst_set(mat_set)
            .dst_binding(0)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(std::slice::from_ref(&albedo_info)),
        vk::WriteDescriptorSet::default()
            .dst_set(mat_set)
            .dst_binding(1)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(std::slice::from_ref(&normal_info)),
        vk::WriteDescriptorSet::default()
            .dst_set(mat_set)
            .dst_binding(2)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(std::slice::from_ref(&mr_info)),
    ];
    unsafe {
        dev.update_descriptor_sets(&writes, &[]);
    }
}

#[cfg(target_os = "android")]
fn align_up_usize(value: usize, align: usize) -> usize {
    let a = align.max(1);
    ((value + a - 1) / a) * a
}

#[cfg(target_os = "android")]
pub(crate) fn upload_buffer_data(
    ctx: &VulkanContext,
    mem_pool: &mut GpuMemoryPool,
    data: &[u8],
    usage: vk::BufferUsageFlags,
) -> Result<(vk::Buffer, GpuAllocation), String> {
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
    let buf_info = vk::BufferCreateInfo::default()
        .size(size)
        .usage(usage | vk::BufferUsageFlags::TRANSFER_DST)
        .sharing_mode(vk::SharingMode::EXCLUSIVE);
    let buffer = unsafe { ctx.device.create_buffer(&buf_info, None) }
        .map_err(|e| format!("Error creando VkBuffer destino: {e}"))?;
    let reqs = unsafe { ctx.device.get_buffer_memory_requirements(buffer) };
    let mem_idx = ctx.find_memory_type(reqs.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let alloc = mem_pool.allocate(&ctx.device, mem_idx, reqs)?;
    unsafe { ctx.device.bind_buffer_memory(buffer, alloc.memory, alloc.offset) }
        .map_err(|e| format!("Error enlazando memoria de buffer en pool: {e}"))?;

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
    Ok((buffer, alloc))
}

#[cfg(target_os = "android")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn upload_texture_with_set(
    ctx: &VulkanContext,
    mem_pool: &mut GpuMemoryPool,
    desc_set: vk::DescriptorSet,
    sampler: vk::Sampler,
    img: &DecodedImage,
    format: vk::Format,
    generate_mips: bool,
) -> Result<GpuTexture, String> {
    let mut tex = upload_texture_raw(ctx, mem_pool, img, format, generate_mips)?;
    update_texture_descriptor(&ctx.device, desc_set, sampler, tex.view);
    tex.desc_set = desc_set;
    Ok(tex)
}

#[cfg(target_os = "android")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn upload_texture(
    ctx: &VulkanContext,
    mem_pool: &mut GpuMemoryPool,
    desc_pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    img: &DecodedImage,
    format: vk::Format,
    generate_mips: bool,
) -> Result<GpuTexture, String> {
    let desc_set = unsafe {
        ctx.device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(desc_pool)
                .set_layouts(std::slice::from_ref(&layout)),
        )
    }
    .map_err(|e| format!("Error asignando descriptor de textura: {e}"))?[0];
    upload_texture_with_set(ctx, mem_pool, desc_set, sampler, img, format, generate_mips)
}

/// Sube una textura RGBA8 sin asignar descriptor set individual (sub-asignada desde `GpuMemoryPool`).
#[cfg(target_os = "android")]
pub(crate) fn upload_texture_raw(
    ctx: &VulkanContext,
    mem_pool: &mut GpuMemoryPool,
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
    let alloc = mem_pool.allocate(&ctx.device, mem_idx, reqs)?;
    unsafe { ctx.device.bind_image_memory(image, alloc.memory, alloc.offset) }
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

    Ok(GpuTexture {
        image,
        alloc,
        view,
        desc_set: vk::DescriptorSet::null(),
        width,
        height,
    })
}

/// Sube una textura comprimida GPU (KTX1 ASTC/ETC2) con todos sus mipmaps pre-horneados
/// en un único buffer de staging sin pasar por `vkCmdBlitImage`.
#[cfg(target_os = "android")]
pub(crate) fn upload_compressed_ktx_raw(
    ctx: &VulkanContext,
    mem_pool: &mut GpuMemoryPool,
    ktx: &KtxTexture,
) -> Result<GpuTexture, String> {
    if ktx.mips.is_empty() {
        return Err("Textura KTX1 sin niveles mip".to_string());
    }
    let mip_levels = ktx.mips.len() as u32;
    let mut regions = Vec::with_capacity(ktx.mips.len());
    let mut total_size = 0usize;
    for (level, mip) in ktx.mips.iter().enumerate() {
        // Vulkan 1.1 exige bufferOffset alineado al tamaño de bloque comprimido (16 B para ASTC/ETC2 RGBA8).
        total_size = align_up_usize(total_size, 16);
        regions.push(vk::BufferImageCopy {
            buffer_offset: total_size as vk::DeviceSize,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: level as u32,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_offset: vk::Offset3D { x: 0, y: 0, z: 0 },
            image_extent: vk::Extent3D {
                width: mip.width.max(1),
                height: mip.height.max(1),
                depth: 1,
            },
        });
        total_size += mip.data.len();
    }

    let staging_size = total_size.max(16) as vk::DeviceSize;
    let (staging, staging_mem) = ctx.create_buffer(
        staging_size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    unsafe {
        let ptr = ctx
            .device
            .map_memory(staging_mem, 0, staging_size, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Error mapeando staging KTX1: {e}"))? as *mut u8;
        for (mip, reg) in ktx.mips.iter().zip(regions.iter()) {
            std::ptr::copy_nonoverlapping(
                mip.data.as_ptr(),
                ptr.add(reg.buffer_offset as usize),
                mip.data.len(),
            );
        }
        ctx.device.unmap_memory(staging_mem);
    }

    let img_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .extent(vk::Extent3D {
            width: ktx.width.max(1),
            height: ktx.height.max(1),
            depth: 1,
        })
        .mip_levels(mip_levels)
        .array_layers(1)
        .format(ktx.vk_format)
        .tiling(vk::ImageTiling::OPTIMAL)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .samples(vk::SampleCountFlags::TYPE_1);
    let image = unsafe { ctx.device.create_image(&img_info, None) }
        .map_err(|e| format!("Error creando VkImage comprimida ({:?}): {e}", ktx.vk_format))?;
    let reqs = unsafe { ctx.device.get_image_memory_requirements(image) };
    let mem_idx = ctx.find_memory_type(reqs.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let alloc = mem_pool.allocate(&ctx.device, mem_idx, reqs)?;
    unsafe { ctx.device.bind_image_memory(image, alloc.memory, alloc.offset) }
        .map_err(|e| format!("Error enlazando memoria KTX1: {e}"))?;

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
    unsafe {
        ctx.device.cmd_copy_buffer_to_image(
            cb,
            staging,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &regions,
        );
    }
    transition_image_layout_mips(
        &ctx.device,
        cb,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        0,
        mip_levels,
    );
    ctx.end_single_time_commands(cb)?;
    unsafe {
        ctx.device.destroy_buffer(staging, None);
        ctx.device.free_memory(staging_mem, None);
    }

    let view_info = vk::ImageViewCreateInfo::default()
        .image(image)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(ktx.vk_format)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: mip_levels,
            base_array_layer: 0,
            layer_count: 1,
        });
    let view = unsafe { ctx.device.create_image_view(&view_info, None) }
        .map_err(|e| format!("Error creando VkImageView KTX1: {e}"))?;

    Ok(GpuTexture {
        image,
        alloc,
        view,
        desc_set: vk::DescriptorSet::null(),
        width: ktx.width,
        height: ktx.height,
    })
}

#[cfg(target_os = "android")]
fn try_upload_compressed(
    ctx: &VulkanContext,
    mem_pool: &mut GpuMemoryPool,
    stem: &str,
    compressed_ktx: &HashMap<String, Vec<u8>>,
) -> Option<GpuTexture> {
    if stem.is_empty() {
        return None;
    }
    let bytes = compressed_ktx.get(stem)?;
    let ktx = match parse_ktx1(bytes) {
        Ok(k) => k,
        Err(e) => {
            log::warn!("KTX1 inválido para '{stem}', usando PNG embebido: {e}");
            return None;
        }
    };
    let supported = (ktx.is_astc && ctx.supports_astc) || (ktx.is_etc2 && ctx.supports_etc2);
    if !supported {
        return None;
    }
    let props = unsafe {
        ctx.instance
            .get_physical_device_format_properties(ctx.physical_device, ktx.vk_format)
    };
    if !props
        .optimal_tiling_features
        .contains(vk::FormatFeatureFlags::SAMPLED_IMAGE)
    {
        return None;
    }
    match upload_compressed_ktx_raw(ctx, mem_pool, &ktx) {
        Ok(tex) => Some(tex),
        Err(e) => {
            log::warn!("Fallo subiendo KTX1 '{stem}', usando PNG embebido: {e}");
            None
        }
    }
}

#[cfg(target_os = "android")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn upload_model(
    ctx: &VulkanContext,
    mem_pool: &mut GpuMemoryPool,
    desc_pool: vk::DescriptorPool,
    material_layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    white_view: vk::ImageView,
    flat_normal_view: vk::ImageView,
    model: &LoadedModel,
    compressed_ktx: &HashMap<String, Vec<u8>>,
) -> Result<GpuModel, String> {
    let mut textures = Vec::with_capacity(model.images.len());
    for (idx, img) in model.images.iter().enumerate() {
        let stem = model.image_names.get(idx).map(|s| s.as_str()).unwrap_or("");
        if let Some(ktx_tex) = try_upload_compressed(ctx, mem_pool, stem, compressed_ktx) {
            textures.push(ktx_tex);
            continue;
        }
        // Respaldo transparente a PNG embebido: albedo SRGB; normal y MR estrictamente UNORM lineal.
        let is_linear = model.is_linear_image.get(idx).copied().unwrap_or(false);
        let fmt = if is_linear {
            vk::Format::R8G8B8A8_UNORM
        } else {
            vk::Format::R8G8B8A8_SRGB
        };
        textures.push(upload_texture_raw(ctx, mem_pool, img, fmt, true)?);
    }
    let mut primitives = Vec::with_capacity(model.primitives.len());
    for p in &model.primitives {
        if p.vertices.is_empty() || p.indices.is_empty() {
            continue;
        }
        let (vb, vba) = upload_buffer_data(
            ctx,
            mem_pool,
            as_bytes(&p.vertices),
            vk::BufferUsageFlags::VERTEX_BUFFER,
        )?;
        let (ib, iba) = upload_buffer_data(
            ctx,
            mem_pool,
            as_bytes(&p.indices),
            vk::BufferUsageFlags::INDEX_BUFFER,
        )?;
        let material_set = unsafe {
            ctx.device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(desc_pool)
                    .set_layouts(std::slice::from_ref(&material_layout)),
            )
        }
        .map_err(|e| format!("Error asignando descriptor PBR de material: {e}"))?[0];

        let albedo_view = p
            .base_color_image
            .and_then(|i| textures.get(i))
            .map(|t| t.view)
            .unwrap_or(white_view);
        let normal_view = p
            .normal_image
            .and_then(|i| textures.get(i))
            .map(|t| t.view)
            .unwrap_or(flat_normal_view);
        let mr_view = p
            .mr_image
            .and_then(|i| textures.get(i))
            .map(|t| t.view)
            .unwrap_or(white_view);

        update_material_descriptor(
            &ctx.device,
            material_set,
            sampler,
            albedo_view,
            normal_view,
            mr_view,
        );

        primitives.push(GpuPrimitive {
            vertex_buffer: vb,
            vertex_alloc: vba,
            index_buffer: ib,
            index_alloc: iba,
            index_count: p.indices.len() as u32,
            material_set,
            has_normal: p.normal_image.and_then(|i| textures.get(i)).is_some(),
            has_mr: p.mr_image.and_then(|i| textures.get(i)).is_some(),
            base_color: p.base_color,
            metallic: p.metallic,
            roughness: p.roughness,
            emissive_strength: p.emissive_strength,
            bounds: p.bounds,
        });
    }
    Ok(GpuModel {
        primitives,
        textures,
    })
}

#[cfg(target_os = "android")]
pub(crate) fn transition_image_layout_mips(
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
pub(crate) fn generate_mipmaps(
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
pub(crate) unsafe fn destroy_texture(
    dev: &ash::Device,
    mem_pool: &mut GpuMemoryPool,
    tex: &GpuTexture,
) {
    unsafe {
        dev.destroy_image_view(tex.view, None);
        dev.destroy_image(tex.image, None);
        mem_pool.free(dev, tex.alloc);
    }
}
