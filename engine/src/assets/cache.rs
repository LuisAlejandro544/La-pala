//! Gestión de caché persistente en el `cacheDir` real de Android ("Memoria caché").
//!
//! Propósito:
//!   - Guardar datos 100% regenerables que aceleran los arranques posteriores:
//!     1. `vk_pipeline_cache.bin`: caché binaria de pipelines Vulkan 1.1.
//!     2. `audio_pcm/<clave>.pcm`: voces Opus ya decodificadas a PCM `i16` mono 48 kHz
//!        (evita re-decodificar Opus en Rust puro en cada apertura).
//!     3. `svg_cache/<clave>_<w>x<h>.rgba`: iconos y paneles 9-slice ya rasterizados por `resvg`
//!        (evita volver a rasterizar los 28 SVGs en CPU en cada apertura).
//!   - Escrituras atómicas (`.tmp` + `rename`) y validación por hash FNV-1a + versión
//!     para que nunca se carguen datos corruptos ni obsoletos tras actualizar el APK.
//!   - Sin dependencias externas (solo `std`).

use std::fs;
use std::path::{Path, PathBuf};

const PCM_MAGIC: &[u8; 4] = b"LPCM";
const PCM_VERSION: u32 = 1;
const PCM_HEADER_LEN: usize = 24;

const SVG_MAGIC: &[u8; 4] = b"LSVG";
const SVG_VERSION: u32 = 1;
const SVG_HEADER_LEN: usize = 24;

/// Resuelve el directorio real de caché de Android (`LA_PALA_CACHE_DIR` expuesto por
/// `MainActivity.kt`), con respaldo a `<internal_data_path>/cache` si no existiera.
pub fn resolve_cache_dir(internal_data_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(raw) = std::env::var_os("LA_PALA_CACHE_DIR") {
        let path = PathBuf::from(raw);
        if !path.as_os_str().is_empty() {
            let _ = fs::create_dir_all(&path);
            return Some(path);
        }
    }
    internal_data_dir.map(|p| {
        let path = p.join("cache");
        let _ = fs::create_dir_all(&path);
        path
    })
}

/// Hash FNV-1a de 64 bits rápido y determinista para validar entradas de caché.
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Convierte una clave lógica (ej. `ui/svg/logo_pala.svg`) en un nombre de archivo seguro.
fn sanitize_key(key: &str) -> String {
    key.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Escribe un archivo de forma atómica (`.tmp` + `rename`) para evitar cachés corruptos.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Error creando carpeta caché: {e}"))?;
    }
    let tmp_path = path.with_extension(format!(
        "{}.tmp",
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("cache")
    ));
    fs::write(&tmp_path, bytes).map_err(|e| format!("Error escribiendo caché temporal: {e}"))?;
    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("Error finalizando caché atómico: {e}")
    })
}

/// Invalida las subcarpetas de audio y SVG si cambió la huella del paquete de assets.
/// Conserva `vk_pipeline_cache.bin` porque el driver Vulkan ya valida su propia cabecera.
pub fn ensure_cache_version(cache_dir: &Path, fingerprint: &str) {
    let meta_path = cache_dir.join("cache_meta.txt");
    let current = fs::read_to_string(&meta_path).unwrap_or_default();
    if current.trim() == fingerprint.trim() {
        return;
    }
    let _ = fs::remove_dir_all(cache_dir.join("audio_pcm"));
    let _ = fs::remove_dir_all(cache_dir.join("svg_cache"));
    let _ = write_atomic(&meta_path, fingerprint.as_bytes());
}

fn pcm_path(cache_dir: &Path, key: &str) -> PathBuf {
    cache_dir
        .join("audio_pcm")
        .join(format!("{}.pcm", sanitize_key(key)))
}

/// Carga una voz Opus previamente decodificada desde `cacheDir/audio_pcm/`.
pub fn load_pcm_cache(
    cache_dir: &Path,
    key: &str,
    expected_ogg_hash: u64,
) -> Option<(Vec<i16>, u32)> {
    let data = fs::read(pcm_path(cache_dir, key)).ok()?;
    if data.len() < PCM_HEADER_LEN || &data[0..4] != PCM_MAGIC {
        return None;
    }
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let sample_rate = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
    let frame_count = u32::from_le_bytes([data[12], data[13], data[14], data[15]]) as usize;
    let stored_hash = u64::from_le_bytes([
        data[16], data[17], data[18], data[19], data[20], data[21], data[22], data[23],
    ]);
    if version != PCM_VERSION || stored_hash != expected_ogg_hash || sample_rate == 0 {
        return None;
    }
    let expected_bytes = PCM_HEADER_LEN.checked_add(frame_count.checked_mul(2)?)?;
    if data.len() != expected_bytes {
        return None;
    }
    let mut samples = Vec::with_capacity(frame_count);
    for chunk in data[PCM_HEADER_LEN..].chunks_exact(2) {
        samples.push(i16::from_le_bytes([chunk[0], chunk[1]]));
    }
    Some((samples, sample_rate))
}

/// Guarda en `cacheDir/audio_pcm/` las muestras PCM `i16` mono de una voz decodificada.
pub fn save_pcm_cache(
    cache_dir: &Path,
    key: &str,
    ogg_hash: u64,
    sample_rate: u32,
    samples: &[i16],
) -> Result<(), String> {
    let frame_count = u32::try_from(samples.len())
        .map_err(|_| "Clip PCM demasiado largo para la caché".to_string())?;
    let mut buf = Vec::with_capacity(PCM_HEADER_LEN + samples.len() * 2);
    buf.extend_from_slice(PCM_MAGIC);
    buf.extend_from_slice(&PCM_VERSION.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&frame_count.to_le_bytes());
    buf.extend_from_slice(&ogg_hash.to_le_bytes());
    for &s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    write_atomic(&pcm_path(cache_dir, key), &buf)
}

fn svg_path(cache_dir: &Path, key: &str, w: u32, h: u32) -> PathBuf {
    cache_dir
        .join("svg_cache")
        .join(format!("{}_{}x{}.rgba", sanitize_key(key), w, h))
}

/// Carga un SVG previamente rasterizado a RGBA8 premultiplicado desde `cacheDir/svg_cache/`.
pub fn load_svg_cache(
    cache_dir: &Path,
    key: &str,
    expected_w: u32,
    expected_h: u32,
    expected_svg_hash: u64,
) -> Option<Vec<u8>> {
    let data = fs::read(svg_path(cache_dir, key, expected_w, expected_h)).ok()?;
    if data.len() < SVG_HEADER_LEN || &data[0..4] != SVG_MAGIC {
        return None;
    }
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let w = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
    let h = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
    let stored_hash = u64::from_le_bytes([
        data[16], data[17], data[18], data[19], data[20], data[21], data[22], data[23],
    ]);
    if version != SVG_VERSION || w != expected_w || h != expected_h || stored_hash != expected_svg_hash {
        return None;
    }
    let expected_px = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    let expected_bytes = SVG_HEADER_LEN.checked_add(expected_px)?;
    if data.len() != expected_bytes {
        return None;
    }
    Some(data[SVG_HEADER_LEN..].to_vec())
}

/// Guarda en `cacheDir/svg_cache/` un SVG rasterizado a RGBA8 premultiplicado.
pub fn save_svg_cache(
    cache_dir: &Path,
    key: &str,
    w: u32,
    h: u32,
    svg_hash: u64,
    pixels: &[u8],
) -> Result<(), String> {
    let expected_px = (w as usize)
        .checked_mul(h as usize)
        .and_then(|v| v.checked_mul(4))
        .ok_or_else(|| "Tamaño SVG fuera de rango".to_string())?;
    if pixels.len() != expected_px {
        return Err("Longitud RGBA SVG inválida para caché".to_string());
    }
    let mut buf = Vec::with_capacity(SVG_HEADER_LEN + pixels.len());
    buf.extend_from_slice(SVG_MAGIC);
    buf.extend_from_slice(&SVG_VERSION.to_le_bytes());
    buf.extend_from_slice(&w.to_le_bytes());
    buf.extend_from_slice(&h.to_le_bytes());
    buf.extend_from_slice(&svg_hash.to_le_bytes());
    buf.extend_from_slice(pixels);
    write_atomic(&svg_path(cache_dir, key, w, h), &buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "lapala_cache_test_{name}_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("creando dir temporal");
        dir
    }

    #[test]
    fn roundtrip_pcm_cache_y_rechaza_hash_distinto() {
        let dir = temp_dir("pcm");
        let samples = vec![0i16, 1200, -1200, 32767, -32768];
        let hash = fnv1a_64(b"OggS_fake");
        save_pcm_cache(&dir, "dlg_wake_up", hash, 48_000, &samples).expect("guardando PCM");

        let loaded = load_pcm_cache(&dir, "dlg_wake_up", hash).expect("leyendo PCM");
        assert_eq!(loaded, (samples, 48_000));
        assert!(load_pcm_cache(&dir, "dlg_wake_up", hash ^ 1).is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roundtrip_svg_cache_y_invalida_al_cambiar_version() {
        let dir = temp_dir("svg");
        let pixels = vec![10u8; 4 * 4 * 4];
        let hash = fnv1a_64(b"<svg/>");
        ensure_cache_version(&dir, "v1");
        save_svg_cache(&dir, "ui/svg/crosshair.svg", 4, 4, hash, &pixels).expect("guardando SVG");

        assert_eq!(
            load_svg_cache(&dir, "ui/svg/crosshair.svg", 4, 4, hash),
            Some(pixels)
        );
        ensure_cache_version(&dir, "v2");
        assert!(load_svg_cache(&dir, "ui/svg/crosshair.svg", 4, 4, hash).is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
