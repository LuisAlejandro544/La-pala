//! Motor de renderizado estricto **Vulkan 1.1** usando `ash 0.38.0` (MIT / Apache-2.0).
//! Regla obligatoria del proyecto:
//! - NO incluye código OpenGL ni OpenGL ES de respaldo.
//! - Verifica explícitamente que el dispositivo físico soporte `VK_API_VERSION_1_1`.

pub mod debug_validation;
pub mod device;
pub mod font;
pub mod gpu_alloc;
pub mod gpu_resources;
pub mod pipelines;
pub mod renderer;
pub mod scene_pass;
pub mod types;
pub mod ui_text;

use crate::game::GameSimulation;
use crate::lua_ui::LuaUiRuntime;
use ash::vk;

pub const REQUIRED_VULKAN_API: u32 = vk::API_VERSION_1_1;

#[cfg(target_os = "android")]
pub struct VulkanEngine {
    pub inner: renderer::VulkanRenderer,
}

#[cfg(not(target_os = "android"))]
pub struct VulkanEngine {
    pub ctx: device::VulkanContext,
}

#[cfg(target_os = "android")]
impl VulkanEngine {
    pub const TOTAL_SCENE_MODELS: usize = renderer::TOTAL_SCENE_MODELS;

    /// Inicializa Vulkan 1.1 completo (instancia, superficie, swapchain, pipelines,
    /// modelos 3D `.glb` con texturas ASTC/ETC2 o PNG y capa UI Lua 5.5.1 / SVG 2 / `.txt`).
    pub fn new_strict_vulkan_11(
        window: &ndk::native_window::NativeWindow,
        models: &renderer::SceneModels,
        ui: &LuaUiRuntime,
        cache_dir: Option<&std::path::Path>,
    ) -> Result<Self, String> {
        let ctx = device::VulkanContext::create_android(window, REQUIRED_VULKAN_API, cache_dir)?;
        let inner = renderer::VulkanRenderer::new(ctx, models, ui, cache_dir)?;
        Ok(Self { inner })
    }

    /// Sube un único modelo 3D pendiente a VRAM por frame durante la pantalla de carga inicial.
    pub fn upload_next_model(&mut self, models: &renderer::SceneModels, index: usize) {
        self.inner.upload_next_model(models, index);
    }

    pub fn notify_resized(&mut self, width: u32, height: u32) {
        self.inner.notify_resized(width, height);
    }

    pub fn viewport_size(&self) -> (f32, f32) {
        self.inner.viewport_size()
    }

    pub fn save_pipeline_cache(&self) {
        self.inner.save_pipeline_cache();
    }

    pub fn render_frame(
        &mut self,
        sim: &GameSimulation,
        ui: &LuaUiRuntime,
    ) -> Result<(), String> {
        self.inner.render_frame(sim, ui)
    }
}

#[cfg(not(target_os = "android"))]
impl VulkanEngine {
    pub fn render_frame(
        &mut self,
        _sim: &GameSimulation,
        _ui: &LuaUiRuntime,
    ) -> Result<(), String> {
        self.ctx.verify_alive()
    }
}
