//! Creación de módulos SPIR-V y pipelines gráficos estrictos Vulkan 1.1
//! (malla 3D PBR con COUNTER_CLOCKWISE, bloom 1/4 res, post-procesado y UI 2D).

#[cfg(target_os = "android")]
use super::types::UiVertex;
#[cfg(target_os = "android")]
use crate::assets::Vertex;
#[cfg(target_os = "android")]
use ash::vk;
#[cfg(target_os = "android")]
use std::ffi::CString;

#[cfg(target_os = "android")]
pub(crate) const SHADOW_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shadow.vert.spv"));
#[cfg(target_os = "android")]
pub(crate) const MESH_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mesh.vert.spv"));
#[cfg(target_os = "android")]
pub(crate) const MESH_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mesh.frag.spv"));
#[cfg(target_os = "android")]
pub(crate) const BLOOM_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bloom.frag.spv"));
#[cfg(target_os = "android")]
pub(crate) const POST_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/post.vert.spv"));
#[cfg(target_os = "android")]
pub(crate) const POST_SWAP_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/post_swap.vert.spv"));
#[cfg(target_os = "android")]
pub(crate) const POST_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/post.frag.spv"));
#[cfg(target_os = "android")]
pub(crate) const UI_VERT_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui.vert.spv"));
#[cfg(target_os = "android")]
pub(crate) const UI_FRAG_SPV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui.frag.spv"));

#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct MeshSpecData {
    use_normal_map: u32,
    use_ggx: u32,
    use_shadow: u32,
    use_rim: u32,
    use_fog: u32,
    max_lights: i32,
    normal_mix: f32,
}

#[cfg(target_os = "android")]
#[repr(C)]
#[derive(Clone, Copy)]
struct PostSpecData {
    use_sharpen: u32,
    use_bloom: u32,
    use_grain: u32,
    sharp_amount: f32,
}

#[cfg(target_os = "android")]
fn mesh_spec_for_preset(idx: usize) -> MeshSpecData {
    // 0=Patata, 1=Bajos, 2=Medio, 3=Altos, 4=Max
    match idx {
        0 => MeshSpecData {
            use_normal_map: 0,
            use_ggx: 0,
            use_shadow: 0,
            use_rim: 0,
            use_fog: 0,
            max_lights: 3,
            normal_mix: 0.0,
        },
        1 => MeshSpecData {
            use_normal_map: 1,
            use_ggx: 0,
            use_shadow: 0,
            use_rim: 0,
            use_fog: 1,
            max_lights: 4,
            normal_mix: 0.65,
        },
        2 => MeshSpecData {
            use_normal_map: 1,
            use_ggx: 1,
            use_shadow: 1,
            use_rim: 0,
            use_fog: 1,
            max_lights: 6,
            normal_mix: 0.85,
        },
        3 => MeshSpecData {
            use_normal_map: 1,
            use_ggx: 1,
            use_shadow: 1,
            use_rim: 1,
            use_fog: 1,
            max_lights: 9,
            normal_mix: 1.0,
        },
        _ => MeshSpecData {
            use_normal_map: 1,
            use_ggx: 1,
            use_shadow: 1,
            use_rim: 1,
            use_fog: 1,
            max_lights: 12,
            normal_mix: 1.0,
        },
    }
}

#[cfg(target_os = "android")]
fn post_spec_for_preset(idx: usize) -> PostSpecData {
    match idx {
        0 => PostSpecData {
            use_sharpen: 0,
            use_bloom: 0,
            use_grain: 0,
            sharp_amount: 0.0,
        },
        1 => PostSpecData {
            use_sharpen: 0,
            use_bloom: 1,
            use_grain: 0,
            sharp_amount: 0.0,
        },
        2 => PostSpecData {
            use_sharpen: 0,
            use_bloom: 1,
            use_grain: 1,
            sharp_amount: 0.0,
        },
        3 => PostSpecData {
            use_sharpen: 1,
            use_bloom: 1,
            use_grain: 1,
            sharp_amount: 0.16,
        },
        _ => PostSpecData {
            use_sharpen: 1,
            use_bloom: 1,
            use_grain: 1,
            sharp_amount: 0.26,
        },
    }
}

#[cfg(target_os = "android")]
pub(crate) fn spv_words(bytes: &[u8]) -> Result<Vec<u32>, String> {
    if bytes.len() % 4 != 0 {
        return Err("Archivo SPIR-V con longitud inválida".to_string());
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

#[cfg(target_os = "android")]
pub(crate) fn create_shader_module(dev: &ash::Device, spv: &[u8]) -> Result<vk::ShaderModule, String> {
    let words = spv_words(spv)?;
    let info = vk::ShaderModuleCreateInfo::default().code(&words);
    unsafe { dev.create_shader_module(&info, None) }
        .map_err(|e| format!("Error creando VkShaderModule: {e}"))
}

/// Pipeline solo-profundidad para el Shadow Map de la linterna (Vulkan 1.1).
/// Aplica `depth_bias` constante y por pendiente para eliminar shadow acne.
#[cfg(target_os = "android")]
pub(crate) fn create_shadow_pipeline(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline_cache: vk::PipelineCache,
) -> Result<vk::Pipeline, String> {
    let vert = create_shader_module(dev, SHADOW_VERT_SPV)?;
    let entry = CString::new("main").unwrap();
    let stages = [vk::PipelineShaderStageCreateInfo::default()
        .stage(vk::ShaderStageFlags::VERTEX)
        .module(vert)
        .name(&entry)];

    let binding_desc = vk::VertexInputBindingDescription {
        binding: 0,
        stride: std::mem::size_of::<Vertex>() as u32,
        input_rate: vk::VertexInputRate::VERTEX,
    };
    let attr_desc = vk::VertexInputAttributeDescription {
        location: 0,
        binding: 0,
        format: vk::Format::R32G32B32_SFLOAT,
        offset: 0,
    };
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(std::slice::from_ref(&binding_desc))
        .vertex_attribute_descriptions(std::slice::from_ref(&attr_desc));
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        .cull_mode(vk::CullModeFlags::BACK)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .depth_bias_enable(true)
        .depth_bias_constant_factor(1.5)
        .depth_bias_slope_factor(2.0);
    let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(true)
        .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);
    let color_blend = vk::PipelineColorBlendStateCreateInfo::default();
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
    }
    res.map(|v| v[0])
        .map_err(|(_, e)| format!("Error creando shadow pipeline Vulkan 1.1: {e}"))
}

/// Compila las 5 variantes especializadas de `mesh.frag` (PATATA..MAX) con Specialization Constants.
/// El driver elimina por completo ramas muertas (normal map, GGX, shadow PCF, rim, niebla) en presets bajos.
#[cfg(target_os = "android")]
pub(crate) fn create_mesh_pipelines(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline_cache: vk::PipelineCache,
) -> Result<[vk::Pipeline; 5], String> {
    let vert = create_shader_module(dev, MESH_VERT_SPV)?;
    let frag = create_shader_module(dev, MESH_FRAG_SPV)?;
    let entry = CString::new("main").unwrap();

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
        vk::VertexInputAttributeDescription {
            location: 3,
            binding: 0,
            format: vk::Format::R32_SFLOAT,
            offset: 32,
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

    let map_entries = [
        vk::SpecializationMapEntry { constant_id: 0, offset: 0,  size: 4 },
        vk::SpecializationMapEntry { constant_id: 1, offset: 4,  size: 4 },
        vk::SpecializationMapEntry { constant_id: 2, offset: 8,  size: 4 },
        vk::SpecializationMapEntry { constant_id: 3, offset: 12, size: 4 },
        vk::SpecializationMapEntry { constant_id: 4, offset: 16, size: 4 },
        vk::SpecializationMapEntry { constant_id: 5, offset: 20, size: 4 },
        vk::SpecializationMapEntry { constant_id: 6, offset: 24, size: 4 },
    ];
    let spec_data: [MeshSpecData; 5] = [
        mesh_spec_for_preset(0),
        mesh_spec_for_preset(1),
        mesh_spec_for_preset(2),
        mesh_spec_for_preset(3),
        mesh_spec_for_preset(4),
    ];
    let spec_bytes: [[u8; std::mem::size_of::<MeshSpecData>()]; 5] = std::array::from_fn(|i| unsafe {
        let mut buf = [0u8; std::mem::size_of::<MeshSpecData>()];
        std::ptr::copy_nonoverlapping(
            (&spec_data[i] as *const MeshSpecData) as *const u8,
            buf.as_mut_ptr(),
            buf.len(),
        );
        buf
    });
    let spec_infos: [vk::SpecializationInfo; 5] = std::array::from_fn(|i| {
        vk::SpecializationInfo::default()
            .map_entries(&map_entries)
            .data(&spec_bytes[i])
    });
    let stages_arr: [[vk::PipelineShaderStageCreateInfo; 2]; 5] = std::array::from_fn(|i| {
        [
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(vert)
                .name(&entry),
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(frag)
                .name(&entry)
                .specialization_info(&spec_infos[i]),
        ]
    });
    let create_infos: Vec<vk::GraphicsPipelineCreateInfo> = (0..5)
        .map(|i| {
            vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages_arr[i])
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
                .subpass(0)
        })
        .collect();

    let res = unsafe { dev.create_graphics_pipelines(pipeline_cache, &create_infos, None) };
    unsafe {
        dev.destroy_shader_module(vert, None);
        dev.destroy_shader_module(frag, None);
    }
    res.map(|v| [v[0], v[1], v[2], v[3], v[4]])
        .map_err(|(_, e)| format!("Error creando mesh pipelines especializados Vulkan 1.1: {e}"))
}

#[cfg(target_os = "android")]
pub(crate) fn create_bloom_pipeline(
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

/// Compila las 5 variantes especializadas de `post.frag` (PATATA..MAX) usando `post_swap.vert`
/// con pre-rotación nativa para alinear con `current_transform` en Android.
#[cfg(target_os = "android")]
pub(crate) fn create_post_pipelines(
    dev: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline_cache: vk::PipelineCache,
) -> Result<[vk::Pipeline; 5], String> {
    let vert = create_shader_module(dev, POST_SWAP_VERT_SPV)?;
    let frag = create_shader_module(dev, POST_FRAG_SPV)?;
    let entry = CString::new("main").unwrap();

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

    let map_entries = [
        vk::SpecializationMapEntry { constant_id: 0, offset: 0,  size: 4 },
        vk::SpecializationMapEntry { constant_id: 1, offset: 4,  size: 4 },
        vk::SpecializationMapEntry { constant_id: 2, offset: 8,  size: 4 },
        vk::SpecializationMapEntry { constant_id: 3, offset: 12, size: 4 },
    ];
    let spec_data: [PostSpecData; 5] = [
        post_spec_for_preset(0),
        post_spec_for_preset(1),
        post_spec_for_preset(2),
        post_spec_for_preset(3),
        post_spec_for_preset(4),
    ];
    let spec_bytes: [[u8; std::mem::size_of::<PostSpecData>()]; 5] = std::array::from_fn(|i| unsafe {
        let mut buf = [0u8; std::mem::size_of::<PostSpecData>()];
        std::ptr::copy_nonoverlapping(
            (&spec_data[i] as *const PostSpecData) as *const u8,
            buf.as_mut_ptr(),
            buf.len(),
        );
        buf
    });
    let spec_infos: [vk::SpecializationInfo; 5] = std::array::from_fn(|i| {
        vk::SpecializationInfo::default()
            .map_entries(&map_entries)
            .data(&spec_bytes[i])
    });
    let stages_arr: [[vk::PipelineShaderStageCreateInfo; 2]; 5] = std::array::from_fn(|i| {
        [
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(vert)
                .name(&entry),
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(frag)
                .name(&entry)
                .specialization_info(&spec_infos[i]),
        ]
    });
    let create_infos: Vec<vk::GraphicsPipelineCreateInfo> = (0..5)
        .map(|i| {
            vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages_arr[i])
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
                .subpass(0)
        })
        .collect();

    let res = unsafe { dev.create_graphics_pipelines(pipeline_cache, &create_infos, None) };
    unsafe {
        dev.destroy_shader_module(vert, None);
        dev.destroy_shader_module(frag, None);
    }
    res.map(|v| [v[0], v[1], v[2], v[3], v[4]])
        .map_err(|(_, e)| format!("Error creando post pipelines especializados Vulkan 1.1: {e}"))
}

#[cfg(target_os = "android")]
pub(crate) fn create_ui_pipeline(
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

