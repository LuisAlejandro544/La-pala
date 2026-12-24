//! Integración de **Khronos Vulkan Validation Layers** (`VK_LAYER_KHRONOS_validation`)
//! y `VK_EXT_debug_utils` para el APK **Debug** únicamente (`feature = "debug-validation"`).
//! - Sin `feature = "debug-validation"` (APK Release), este módulo compila como un stub nulo
//!   sin costo de runtime, sin capas ni extensiones extra.
//! - Nunca degrada a OpenGL ES: si la capa o extensión no están presentes en el dispositivo,
//!   registra un aviso claro y continúa en Vulkan 1.1 estricto.

#[cfg(all(target_os = "android", feature = "debug-validation"))]
mod impl_debug {
    use ash::ext::debug_utils;
    use ash::{Entry, Instance, vk};
    use std::ffi::{CStr, CString, c_void};
    use std::path::Path;

    pub const VALIDATION_LAYER_NAME: &str = "VK_LAYER_KHRONOS_validation";

    pub struct DebugMessenger {
        loader: debug_utils::Instance,
        messenger: vk::DebugUtilsMessengerEXT,
    }

    impl DebugMessenger {
        pub fn destroy(self) {
            unsafe {
                self.loader.destroy_debug_utils_messenger(self.messenger, None);
            }
        }
    }

    pub struct ValidationSetup {
        pub layer_name_c: Option<CString>,
        pub enable_debug_utils: bool,
        pub messenger_info: vk::DebugUtilsMessengerCreateInfoEXT<'static>,
    }

    pub fn prepare(entry: &Entry, data_dir: Option<&Path>) -> ValidationSetup {
        let messenger_info = build_messenger_create_info();
        if !crate::debug_log::is_validation_enabled_pref(data_dir) {
            log::info!(
                "Khronos Vulkan Validation Layers desactivadas por preferencia del usuario (vulkan_validation.cfg)."
            );
            return ValidationSetup {
                layer_name_c: None,
                enable_debug_utils: false,
                messenger_info,
            };
        }

        let has_layer = unsafe { entry.enumerate_instance_layer_properties() }
            .map(|layers| {
                layers.iter().any(|l| {
                    let name = unsafe { CStr::from_ptr(l.layer_name.as_ptr()) };
                    name.to_str() == Ok(VALIDATION_LAYER_NAME)
                })
            })
            .unwrap_or(false);

        let layer_name_c = CString::new(VALIDATION_LAYER_NAME).unwrap();
        let has_layer_ext = |layer: Option<&CStr>| {
            unsafe { entry.enumerate_instance_extension_properties(layer) }
                .map(|exts| {
                    exts.iter().any(|e| {
                        let name = unsafe { CStr::from_ptr(e.extension_name.as_ptr()) };
                        name == debug_utils::NAME
                    })
                })
                .unwrap_or(false)
        };
        let has_ext_global = has_layer_ext(None);
        // En muchos móviles Android el driver no expone VK_EXT_debug_utils globalmente:
        // la extensión la aporta directamente VK_LAYER_KHRONOS_validation.
        let has_ext_from_layer = if has_layer && !has_ext_global {
            has_layer_ext(Some(layer_name_c.as_c_str()))
        } else {
            false
        };
        let has_ext = has_ext_global || has_ext_from_layer;

        if has_layer && has_ext {
            let source = if has_ext_global { "loader" } else { "capa Khronos" };
            log::info!(
                "Activando {VALIDATION_LAYER_NAME} + VK_EXT_debug_utils vía {source} (solo build Debug)."
            );
            ValidationSetup {
                layer_name_c: Some(layer_name_c),
                enable_debug_utils: true,
                messenger_info,
            }
        } else {
            log::warn!(
                "Validación Vulkan no disponible en este dispositivo (capa={has_layer}, ext_global={has_ext_global}, ext_capa={has_ext_from_layer})."
            );
            ValidationSetup {
                layer_name_c: None,
                enable_debug_utils: false,
                messenger_info,
            }
        }
    }

    pub fn attach(
        entry: &Entry,
        instance: &Instance,
        setup: &ValidationSetup,
    ) -> Option<DebugMessenger> {
        if !setup.enable_debug_utils {
            return None;
        }
        let loader = debug_utils::Instance::new(entry, instance);
        match unsafe { loader.create_debug_utils_messenger(&setup.messenger_info, None) } {
            Ok(messenger) => {
                log::info!("DebugUtilsMessenger de Khronos conectado correctamente.");
                Some(DebugMessenger { loader, messenger })
            }
            Err(err) => {
                log::warn!("No se pudo crear DebugUtilsMessengerEXT: {err}");
                None
            }
        }
    }

    fn build_messenger_create_info() -> vk::DebugUtilsMessengerCreateInfoEXT<'static> {
        vk::DebugUtilsMessengerCreateInfoEXT::default()
            .message_severity(
                vk::DebugUtilsMessageSeverityFlagsEXT::ERROR
                    | vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                    | vk::DebugUtilsMessageSeverityFlagsEXT::INFO,
            )
            .message_type(
                vk::DebugUtilsMessageTypeFlagsEXT::GENERAL
                    | vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                    | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
            )
            .pfn_user_callback(Some(vulkan_debug_callback))
    }

    unsafe extern "system" fn vulkan_debug_callback(
        message_severity: vk::DebugUtilsMessageSeverityFlagsEXT,
        message_type: vk::DebugUtilsMessageTypeFlagsEXT,
        p_callback_data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
        _user_data: *mut c_void,
    ) -> vk::Bool32 {
        if p_callback_data.is_null() {
            return vk::FALSE;
        }
        let data = unsafe { &*p_callback_data };
        let msg = if !data.p_message.is_null() {
            unsafe { CStr::from_ptr(data.p_message) }.to_string_lossy()
        } else {
            std::borrow::Cow::Borrowed("(sin mensaje)")
        };
        let id_name = if !data.p_message_id_name.is_null() {
            unsafe { CStr::from_ptr(data.p_message_id_name) }.to_string_lossy()
        } else {
            std::borrow::Cow::Borrowed("VUID")
        };
        let type_tag = if message_type.contains(vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION) {
            "VAL"
        } else if message_type.contains(vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE) {
            "PERF"
        } else {
            "GEN"
        };

        if message_severity.contains(vk::DebugUtilsMessageSeverityFlagsEXT::ERROR) {
            log::error!(target: "VulkanValidation", "[{type_tag}:{id_name}] {msg}");
        } else if message_severity.contains(vk::DebugUtilsMessageSeverityFlagsEXT::WARNING) {
            log::warn!(target: "VulkanValidation", "[{type_tag}:{id_name}] {msg}");
        } else {
            log::info!(target: "VulkanValidation", "[{type_tag}:{id_name}] {msg}");
        }
        vk::FALSE
    }
}

#[cfg(all(target_os = "android", feature = "debug-validation"))]
pub use impl_debug::{DebugMessenger, ValidationSetup, attach, prepare};
