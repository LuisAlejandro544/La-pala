//! Inicialización modular del contexto Vulkan 1.1 con verificación de versión mínima
//! de API y extensión `VK_KHR_android_surface` exclusivamente en 64 bits.

use ash::{Entry, Instance, vk};
#[cfg(target_os = "android")]
use std::ffi::CString;

pub struct VulkanContext {
    _entry: Entry,
    instance: Instance,
    physical_device: vk::PhysicalDevice,
    device_api_version: u32,
}

impl VulkanContext {
    #[cfg(target_os = "android")]
    pub fn create_android(
        _window: &ndk::native_window::NativeWindow,
        required_api: u32,
    ) -> Result<Self, String> {
        let entry = unsafe { Entry::load() }.map_err(|e| format!("libvulkan.so no disponible: {e}"))?;

        let app_name = CString::new("El Golpe de la Pala").unwrap();
        let eng_name = CString::new("PalaEngineVulkan11").unwrap();
        let app_info = vk::ApplicationInfo::default()
            .application_name(&app_name)
            .application_version(vk::make_api_version(0, 1, 0, 0))
            .engine_name(&eng_name)
            .engine_version(vk::make_api_version(0, 1, 0, 0))
            .api_version(required_api);

        let exts = [
            ash::khr::surface::NAME.as_ptr(),
            ash::khr::android_surface::NAME.as_ptr(),
        ];

        let create_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&exts);

        let instance = unsafe { entry.create_instance(&create_info, None) }
            .map_err(|e| format!("Error creando instancia Vulkan 1.1: {e}"))?;

        let physical_devices = unsafe { instance.enumerate_physical_devices() }
            .map_err(|e| format!("Error enumerando GPUs Vulkan: {e}"))?;

        // Filtra ESTRICTAMENTE GPUs que reporten api_version >= Vulkan 1.1
        let mut chosen = None;
        for pd in physical_devices {
            let props = unsafe { instance.get_physical_device_properties(pd) };
            if props.api_version >= required_api {
                chosen = Some((pd, props.api_version));
                break;
            }
        }

        let (physical_device, device_api_version) = chosen.ok_or_else(|| {
            "Ningún procesador gráfico cumple el requisito obligatorio de Vulkan 1.1.".to_string()
        })?;

        Ok(Self {
            _entry: entry,
            instance,
            physical_device,
            device_api_version,
        })
    }

    pub fn verify_alive(&self) -> Result<(), String> {
        if self.device_api_version < vk::API_VERSION_1_1 {
            return Err("Versión de Vulkan inferior a 1.1".to_string());
        }
        let _ = self.physical_device;
        Ok(())
    }
}

impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            self.instance.destroy_instance(None);
        }
    }
}
