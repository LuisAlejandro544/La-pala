//! Registro diagnóstico del motor y mensajes de Khronos Vulkan Validation Layers.
//! - Con la feature `debug-validation` (solo APK Debug): además de enviar todo a `logcat`,
//!   mantiene un buffer circular en memoria con deduplicación y persiste los registros en
//!   `<internal_data_path>/debug_logs.txt` para verlos, filtrarlos y compartirlos desde la app
//!   sin necesitar PC ni `adb`.
//! - Sin `debug-validation` (APK Release): cero sobrecarga y cero escritura en disco.

use std::path::Path;

pub const DEBUG_LOG_FILENAME: &str = "debug_logs.txt";
pub const VALIDATION_PREF_FILENAME: &str = "vulkan_validation.cfg";

#[cfg(feature = "debug-validation")]
mod inner {
    use super::{DEBUG_LOG_FILENAME, VALIDATION_PREF_FILENAME};
    use std::collections::VecDeque;
    use std::fs::{File, OpenOptions};
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};
    use std::time::Instant;

    const MAX_RING_LINES: usize = 1000;
    const MAX_FILE_BYTES: u64 = 768 * 1024;

    struct LogState {
        start: Instant,
        file_path: Option<PathBuf>,
        file_bytes: u64,
        ring: VecDeque<String>,
        last_sig: Option<(log::Level, String, String)>,
        last_base_line: String,
        repeat_count: u32,
    }

    impl LogState {
        fn new() -> Self {
            Self {
                start: Instant::now(),
                file_path: None,
                file_bytes: 0,
                ring: VecDeque::with_capacity(MAX_RING_LINES),
                last_sig: None,
                last_base_line: String::new(),
                repeat_count: 0,
            }
        }

        fn push_record(&mut self, level: log::Level, target: &str, msg: &str) {
            let clean_msg = msg.replace(['\r', '\n'], " | ");
            let clean_target = if target.is_empty() { "LaPala" } else { target };
            let sig = (level, clean_target.to_string(), clean_msg.clone());

            if self.last_sig.as_ref() == Some(&sig) {
                self.repeat_count = self.repeat_count.saturating_add(1);
                if let Some(last) = self.ring.back_mut() {
                    *last = format!("{} (x{})", self.last_base_line, self.repeat_count);
                }
                // Evita saturar el disco con spam repetitivo; vuelca periódicamente.
                if self.repeat_count % 20 == 0 {
                    self.rewrite_file();
                }
                return;
            }

            let elapsed_ms = self.start.elapsed().as_millis();
            let secs = elapsed_ms / 1000;
            let ms = elapsed_ms % 1000;
            let lvl = match level {
                log::Level::Error => "ERROR",
                log::Level::Warn => "WARN",
                log::Level::Info => "INFO",
                log::Level::Debug => "DEBUG",
                log::Level::Trace => "TRACE",
            };
            let line = format!("[{secs:>4}.{ms:03}s] [{lvl}] [{clean_target}] {clean_msg}");
            self.last_sig = Some(sig);
            self.last_base_line = line.clone();
            self.repeat_count = 1;

            if self.ring.len() >= MAX_RING_LINES {
                self.ring.pop_front();
            }
            self.ring.push_back(line.clone());

            let approx_add = (line.len() + 1) as u64;
            if self.file_bytes + approx_add > MAX_FILE_BYTES {
                self.rewrite_file();
            } else if let Some(ref path) = self.file_path {
                if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
                    if writeln!(f, "{line}").is_ok() {
                        self.file_bytes += approx_add;
                    }
                }
            }
        }

        fn set_dir(&mut self, dir: &Path) {
            let _ = std::fs::create_dir_all(dir);
            let path = dir.join(DEBUG_LOG_FILENAME);
            self.file_path = Some(path.clone());
            // Inicia una sesión nueva limpia para facilitar lectura desde el teléfono.
            if let Ok(mut f) = File::create(&path) {
                let mut written = 0u64;
                for line in &self.ring {
                    if writeln!(f, "{line}").is_ok() {
                        written += (line.len() + 1) as u64;
                    }
                }
                self.file_bytes = written;
            }
        }

        fn rewrite_file(&mut self) {
            let Some(ref path) = self.file_path else {
                return;
            };
            if let Ok(mut f) = File::create(path) {
                let mut written = 0u64;
                for line in &self.ring {
                    if writeln!(f, "{line}").is_ok() {
                        written += (line.len() + 1) as u64;
                    }
                }
                self.file_bytes = written;
            }
        }
    }

    static LOG_STATE: OnceLock<Mutex<LogState>> = OnceLock::new();

    fn state() -> &'static Mutex<LogState> {
        LOG_STATE.get_or_init(|| Mutex::new(LogState::new()))
    }

    pub fn record(level: log::Level, target: &str, msg: &str) {
        if let Ok(mut st) = state().lock() {
            st.push_record(level, target, msg);
        }
    }

    pub fn set_dir(data_dir: Option<&Path>) {
        if let Some(dir) = data_dir {
            if let Ok(mut st) = state().lock() {
                st.set_dir(dir);
            }
        }
    }

    pub fn is_validation_enabled_pref(data_dir: Option<&Path>) -> bool {
        let Some(dir) = data_dir else {
            return true;
        };
        let path = dir.join(VALIDATION_PREF_FILENAME);
        let Ok(raw) = std::fs::read_to_string(path) else {
            return true;
        };
        let val = raw.trim().to_ascii_lowercase();
        !matches!(val.as_str(), "0" | "false" | "off" | "no")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn deduplica_mensajes_consecutivos_identicos() {
            let mut st = LogState::new();
            st.push_record(log::Level::Warn, "VulkanValidation", "Prueba repetida");
            st.push_record(log::Level::Warn, "VulkanValidation", "Prueba repetida");
            st.push_record(log::Level::Warn, "VulkanValidation", "Prueba repetida");
            assert_eq!(st.ring.len(), 1);
            assert!(st.ring.back().unwrap().ends_with("(x3)"));
        }

        #[test]
        fn respeta_limite_del_buffer_circular() {
            let mut st = LogState::new();
            for i in 0..(MAX_RING_LINES + 50) {
                st.push_record(log::Level::Info, "Test", &format!("linea {i}"));
            }
            assert_eq!(st.ring.len(), MAX_RING_LINES);
            assert!(st.ring.back().unwrap().contains(&format!("linea {}", MAX_RING_LINES + 49)));
        }

        #[test]
        fn limpia_saltos_de_linea_en_mensajes() {
            let mut st = LogState::new();
            st.push_record(log::Level::Error, "Vulkan", "linea1\nlinea2\r\nlinea3");
            let entry = st.ring.back().unwrap();
            assert!(!entry.contains('\n'));
            assert!(!entry.contains('\r'));
            assert!(entry.contains("linea1 | linea2 |  | linea3"));
        }
    }
}

/// Inicializa `android_logger` y, en builds `debug-validation`, el registro persistente en archivo.
#[cfg(target_os = "android")]
pub fn init(data_dir: Option<&Path>) {
    #[cfg(feature = "debug-validation")]
    {
        use std::fmt::Write as _;
        inner::set_dir(data_dir);
        android_logger::init_once(
            android_logger::Config::default()
                .with_tag("LaPala")
                .with_max_level(log::LevelFilter::Info)
                .format(|f, record| {
                    let mut text = String::new();
                    let _ = text.write_fmt(*record.args());
                    inner::record(record.level(), record.target(), &text);
                    f.write_str(&text)
                }),
        );
        log::info!(
            "Registro diagnóstico Debug activo (archivo: {}).",
            DEBUG_LOG_FILENAME
        );
    }

    #[cfg(not(feature = "debug-validation"))]
    {
        let _ = data_dir;
        android_logger::init_once(
            android_logger::Config::default()
                .with_tag("LaPala")
                .with_max_level(log::LevelFilter::Info),
        );
    }
}

/// Indica si el usuario dejó activa la capa de validación Khronos (por defecto `true` en Debug).
pub fn is_validation_enabled_pref(data_dir: Option<&Path>) -> bool {
    #[cfg(feature = "debug-validation")]
    {
        inner::is_validation_enabled_pref(data_dir)
    }
    #[cfg(not(feature = "debug-validation"))]
    {
        let _ = data_dir;
        false
    }
}
