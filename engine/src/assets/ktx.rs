//! Lector minimalista de contenedores Khronos **KTX1** (`.ktx`) sin dependencias externas.
//! Soporta texturas comprimidas nativas de GPU móvil para Vulkan 1.1:
//! - `ASTC_4x4` / `ASTC_6x6` (UNORM y SRGB)
//! - `ETC2_R8G8B8A8` / `ETC2_R8G8B8` (UNORM y SRGB)
//! Incluye validación estricta de cabecera, endianness y cadena completa de mipmaps.

use ash::vk;

const KTX1_MAGIC: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x31, 0x31, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

const GL_COMPRESSED_RGB8_ETC2: u32 = 0x9274;
const GL_COMPRESSED_SRGB8_ETC2: u32 = 0x9275;
const GL_COMPRESSED_RGBA8_ETC2_EAC: u32 = 0x9278;
const GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC: u32 = 0x9279;

const GL_COMPRESSED_RGBA_ASTC_4X4_KHR: u32 = 0x93B0;
const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4X4_KHR: u32 = 0x93D0;
const GL_COMPRESSED_RGBA_ASTC_6X6_KHR: u32 = 0x93B4;
const GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6X6_KHR: u32 = 0x93D4;

#[derive(Debug, Clone)]
pub struct KtxMipLevel {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct KtxTexture {
    pub vk_format: vk::Format,
    pub width: u32,
    pub height: u32,
    pub mips: Vec<KtxMipLevel>,
    pub is_astc: bool,
    pub is_etc2: bool,
}

fn gl_to_vk_format(gl_internal_format: u32) -> Option<(vk::Format, bool, bool)> {
    match gl_internal_format {
        GL_COMPRESSED_RGBA_ASTC_4X4_KHR => Some((vk::Format::ASTC_4X4_UNORM_BLOCK, true, false)),
        GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4X4_KHR => {
            Some((vk::Format::ASTC_4X4_SRGB_BLOCK, true, false))
        }
        GL_COMPRESSED_RGBA_ASTC_6X6_KHR => Some((vk::Format::ASTC_6X6_UNORM_BLOCK, true, false)),
        GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6X6_KHR => {
            Some((vk::Format::ASTC_6X6_SRGB_BLOCK, true, false))
        }
        GL_COMPRESSED_RGBA8_ETC2_EAC => {
            Some((vk::Format::ETC2_R8G8B8A8_UNORM_BLOCK, false, true))
        }
        GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC => {
            Some((vk::Format::ETC2_R8G8B8A8_SRGB_BLOCK, false, true))
        }
        GL_COMPRESSED_RGB8_ETC2 => Some((vk::Format::ETC2_R8G8B8_UNORM_BLOCK, false, true)),
        GL_COMPRESSED_SRGB8_ETC2 => Some((vk::Format::ETC2_R8G8B8_SRGB_BLOCK, false, true)),
        _ => None,
    }
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Parsea un archivo KTX1 en memoria validando formato comprimido y mipmaps.
pub fn parse_ktx1(bytes: &[u8]) -> Result<KtxTexture, String> {
    if bytes.len() < 64 {
        return Err("Archivo KTX1 demasiado pequeño".to_string());
    }
    if bytes[..12] != KTX1_MAGIC {
        return Err("Firma KTX1 inválida".to_string());
    }
    let endianness = read_u32_le(bytes, 12).ok_or("KTX1 truncado (endianness)")?;
    if endianness != 0x04030201 {
        return Err("Solo se soporta KTX1 little-endian".to_string());
    }
    let gl_type = read_u32_le(bytes, 16).ok_or("KTX1 truncado (glType)")?;
    let gl_internal_format = read_u32_le(bytes, 28).ok_or("KTX1 truncado (glInternalFormat)")?;
    let width = read_u32_le(bytes, 36).ok_or("KTX1 truncado (width)")?.max(1);
    let height = read_u32_le(bytes, 40).ok_or("KTX1 truncado (height)")?.max(1);
    let mip_count = read_u32_le(bytes, 56).ok_or("KTX1 truncado (mipCount)")?.max(1);
    let kv_bytes = read_u32_le(bytes, 60).ok_or("KTX1 truncado (bytesOfKeyValueData)")? as usize;

    if gl_type != 0 {
        return Err("KTX1 no comprimido no soportado en esta ruta rápida".to_string());
    }
    let (vk_format, is_astc, is_etc2) = gl_to_vk_format(gl_internal_format)
        .ok_or_else(|| format!("Formato KTX1 no soportado: 0x{gl_internal_format:04X}"))?;

    let mut pos = 64usize
        .checked_add(kv_bytes)
        .ok_or("Desbordamiento en bytesOfKeyValueData KTX1")?;
    let mut mips = Vec::with_capacity(mip_count as usize);
    let mut mw = width;
    let mut mh = height;

    for level in 0..mip_count {
        let img_size = read_u32_le(bytes, pos)
            .ok_or_else(|| format!("KTX1 truncado en mip {level} (size)"))?
            as usize;
        pos += 4;
        let end = pos
            .checked_add(img_size)
            .ok_or("Desbordamiento en tamaño de mip KTX1")?;
        let slice = bytes
            .get(pos..end)
            .ok_or_else(|| format!("KTX1 truncado en datos del mip {level}"))?;
        mips.push(KtxMipLevel {
            width: mw,
            height: mh,
            data: slice.to_vec(),
        });
        let pad = (4 - (img_size % 4)) % 4;
        pos = end.checked_add(pad).ok_or("Desbordamiento en padding KTX1")?;
        mw = (mw / 2).max(1);
        mh = (mh / 2).max(1);
    }

    Ok(KtxTexture {
        vk_format,
        width,
        height,
        mips,
        is_astc,
        is_etc2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_sample_ktx1(gl_fmt: u32, w: u32, h: u32, mips: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&KTX1_MAGIC);
        for v in [
            0x04030201u32,
            0,
            1,
            0,
            gl_fmt,
            0x1908,
            w,
            h,
            0,
            0,
            1,
            mips.len() as u32,
            0,
        ] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for blob in mips {
            out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
            out.extend_from_slice(blob);
            let pad = (4 - (blob.len() % 4)) % 4;
            out.resize(out.len() + pad, 0);
        }
        out
    }

    #[test]
    fn parsea_astc_y_mips_correctamente() {
        let mip0 = vec![0xAAu8; 16];
        let mip1 = vec![0xBBu8; 16];
        let raw = build_sample_ktx1(GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6X6_KHR, 6, 6, &[&mip0, &mip1]);
        let tex = parse_ktx1(&raw).expect("Debe parsear KTX1 ASTC 6x6");
        assert_eq!(tex.vk_format, vk::Format::ASTC_6X6_SRGB_BLOCK);
        assert!(tex.is_astc);
        assert!(!tex.is_etc2);
        assert_eq!(tex.mips.len(), 2);
        assert_eq!(tex.mips[1].width, 3);
    }

    #[test]
    fn rechaza_firma_invalida() {
        assert!(parse_ktx1(&[0u8; 80]).is_err());
    }
}
