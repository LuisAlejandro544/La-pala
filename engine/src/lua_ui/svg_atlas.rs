//! Rasterizador de archivos SVG 2 a imágenes RGBA8 listas para subir como
//! texturas Vulkan 1.1 usando `resvg 0.51.0` + `tiny-skia` (MIT / Apache-2.0).

use resvg::tiny_skia::Pixmap;
use resvg::usvg::{Options, Resolvers, Transform, Tree};

#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub fn rasterize_svg(svg_bytes: &[u8], target_w: u32, target_h: u32) -> Result<RgbaImage, String> {
    let opt = Options::default();
    let resolvers = Resolvers::default();
    let tree = Tree::from_data(svg_bytes, &opt, &resolvers)
        .map_err(|e| format!("SVG inválido: {e}"))?;
    let mut pixmap = Pixmap::new(target_w, target_h)
        .ok_or_else(|| "Dimensiones SVG fuera de rango".to_string())?;

    let size = tree.size();
    let sx = target_w as f32 / size.width().max(1.0);
    let sy = target_h as f32 / size.height().max(1.0);
    let transform = Transform::from_scale(sx, sy);

    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(RgbaImage {
        width: target_w,
        height: target_h,
        pixels: pixmap.take(),
    })
}
