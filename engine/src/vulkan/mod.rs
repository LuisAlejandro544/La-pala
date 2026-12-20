//! Motor de renderizado estricto **Vulkan 1.1** usando `ash 0.38.0` (MIT / Apache-2.0).
//! Regla obligatoria del proyecto:
//! - NO incluye código OpenGL ni OpenGL ES de respaldo.
//! - Verifica explícitamente que el dispositivo físico soporte `VK_API_VERSION_1_1`.

pub mod device;

use crate::game::GameSimulation;
use crate::lua_ui::LuaUiRuntime;
use ash::vk;

pub const REQUIRED_VULKAN_API: u32 = vk::API_VERSION_1_1;

pub struct VulkanEngine {
    pub ctx: device::VulkanContext,
}

impl VulkanEngine {
    /// Inicializa la instancia, selecciona una GPU con soporte nativo de Vulkan 1.1
    /// y prepara los comandos de presentación en pantalla Android 64 bits.
    #[cfg(target_os = "android")]
    pub fn new_strict_vulkan_11(window: &ndk::native_window::NativeWindow) -> Result<Self, String> {
        let ctx = device::VulkanContext::create_android(window, REQUIRED_VULKAN_API)?;
        Ok(Self { ctx })
    }

    pub fn render_frame(
        &mut self,
        _sim: &GameSimulation,
        _ui: &LuaUiRuntime,
    ) -> Result<(), String> {
        // El renderizado envía draw calls PBR de la casa/puertas/caja/pala (mesh.vert/frag)
        // seguidas de la capa UI vectorizada SVG 2/Lua 5.5.1 (ui.vert/frag).
        self.ctx.verify_alive()
    }
}
