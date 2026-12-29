//! Desempaquetador en memoria del archivo sólido `assets/game_pack.tar.zst`.
//!
//! Propósito:
//!     Descomprime en tiempo de arranque el paquete `.tar.zst` generado por
//!     `tools/pack_assets.py` (modelos 3D `.glb` y efectos de audio `.wav`)
//!     sin escribir archivos temporales en el almacenamiento del teléfono.
//!     Usa únicamente dependencias Rust puras con licencias permisivas:
//!     `ruzstd` (MIT) para Zstandard y `tar` (MIT OR Apache-2.0) para TAR.

use ruzstd::decoding::StreamingDecoder;
use std::collections::HashMap;
use std::io::{Cursor, Read};
use tar::Archive;

/// Mapa en memoria de assets extraídos de `game_pack.tar.zst`.
///
/// Se descarta una vez cargados los modelos en VRAM (Vulkan) y los audios en
/// `AudioBank` para liberar la memoria RAM antes del bucle principal.
#[derive(Debug, Default)]
pub struct AssetPack {
    entries: HashMap<String, Vec<u8>>,
    total_bytes: usize,
}

impl AssetPack {
    /// Normaliza una ruta lógica tipo `models/house.glb` o `./audio/scream.wav`.
    fn normalize_path(raw: &str) -> String {
        let unified = raw.replace('\\', "/");
        let trimmed = unified.trim();
        trimmed
            .strip_prefix("./")
            .or_else(|| trimmed.strip_prefix('/'))
            .unwrap_or(trimmed)
            .to_string()
    }

    /// Descomprime un archivo `.tar.zst` de un solo frame y lee sus archivos regulares.
    pub fn from_tar_zst_bytes(compressed: &[u8]) -> Result<Self, String> {
        if compressed.is_empty() {
            return Err("El paquete game_pack.tar.zst está vacío.".to_string());
        }
        let decoder = StreamingDecoder::new(Cursor::new(compressed))
            .map_err(|e| format!("Error abriendo stream Zstandard: {e}"))?;
        Self::from_tar_reader(decoder)
    }

    /// Lee todas las entradas de archivo regular desde un flujo TAR sin comprimir.
    pub fn from_tar_reader<R: Read>(reader: R) -> Result<Self, String> {
        let mut archive = Archive::new(reader);
        let mut entries = HashMap::new();
        let mut total_bytes = 0usize;

        let iter = archive
            .entries()
            .map_err(|e| format!("Error leyendo cabecera TAR: {e}"))?;

        for entry_res in iter {
            let mut entry =
                entry_res.map_err(|e| format!("Error leyendo entrada TAR: {e}"))?;
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let rel_path = entry
                .path()
                .map_err(|e| format!("Ruta inválida en TAR: {e}"))?
                .to_string_lossy()
                .into_owned();
            let key = Self::normalize_path(&rel_path);
            if key.is_empty() {
                continue;
            }

            let expected_size = entry.size() as usize;
            let mut data = Vec::with_capacity(expected_size);
            entry
                .read_to_end(&mut data)
                .map_err(|e| format!("Error extrayendo '{key}' desde TAR: {e}"))?;
            total_bytes += data.len();
            entries.insert(key, data);
        }

        Ok(Self {
            entries,
            total_bytes,
        })
    }

    /// Devuelve los bytes descomprimidos para una ruta lógica (`models/*.glb`, `audio/*.wav`).
    pub fn get(&self, logical_path: &str) -> Option<&[u8]> {
        let key = Self::normalize_path(logical_path);
        self.entries.get(&key).map(|v| v.as_slice())
    }

    /// Número de archivos contenidos en el paquete.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Indica si el paquete no contiene ningún archivo.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Devuelve las claves ordenadas que comienzan por un prefijo lógico (ej. `audio/voices/`).
    pub fn keys_with_prefix(&self, prefix: &str) -> Vec<&str> {
        let norm_prefix = Self::normalize_path(prefix);
        let mut keys: Vec<&str> = self
            .entries
            .keys()
            .filter(|k| k.starts_with(&norm_prefix))
            .map(|k| k.as_str())
            .collect();
        keys.sort_unstable();
        keys
    }

    /// Tamaño total descomprimido en bytes de los archivos cargados.
    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tar::{Builder, Header};

    fn make_tar(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut builder = Builder::new(&mut out);
            for (path, data) in files {
                let mut header = Header::new_gnu();
                header.set_size(data.len() as u64);
                header.set_mode(0o644);
                header.set_cksum();
                builder
                    .append_data(&mut header, *path, *data)
                    .expect("no debería fallar al construir TAR de prueba");
            }
            builder.finish().expect("no debería fallar al cerrar TAR de prueba");
        }
        out
    }

    #[test]
    fn extrae_modelos_y_audios_y_normaliza_rutas() {
        let raw_tar = make_tar(&[
            ("./models/house.glb", b"GLB_DATA"),
            ("audio/door_knock.wav", b"RIFF_DATA"),
        ]);
        let pack = AssetPack::from_tar_reader(Cursor::new(raw_tar))
            .expect("el TAR de prueba debería leerse sin errores");

        assert_eq!(pack.len(), 2);
        assert!(!pack.is_empty());
        assert_eq!(pack.total_bytes(), 17);
        assert_eq!(pack.get("models/house.glb"), Some(b"GLB_DATA".as_slice()));
        assert_eq!(
            pack.get("audio\\door_knock.wav"),
            Some(b"RIFF_DATA".as_slice())
        );
        assert_eq!(pack.get("models/inexistente.glb"), None);
    }

    #[test]
    fn rechaza_paquete_vacio_o_corrupto() {
        assert!(AssetPack::from_tar_zst_bytes(&[]).is_err());
        assert!(AssetPack::from_tar_zst_bytes(b"esto no es zstd").is_err());
    }
}
