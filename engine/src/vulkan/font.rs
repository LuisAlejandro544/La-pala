//! Rasterizador tipográfico UTF-8 (ASCII + español) multi-peso para Vulkan 1.1:
//! - Ruta principal: atlas anti-aliased `ui/font_atlas.png` + métricas `ui/font_atlas.txt`
//!   con 4 pesos reales (licencia permisiva Bitstream Vera / DejaVu):
//!     * `title`  (DejaVu Sans Bold 52 pt)
//!     * `button` (DejaVu Sans Bold 40 pt)
//!     * `normal` (DejaVu Sans Book 36 pt)
//!     * `small`  (DejaVu Sans Book 26 pt)
//! - Respaldo automático: mapa de bits 5×7 integrado si el atlas no está disponible.
//! Genera imágenes RGBA8 con alfa premultiplicado listas para el pipeline 2D Vulkan 1.1.

#[cfg(target_os = "android")]
use crate::lua_ui::svg_atlas::RgbaImage;
#[cfg(target_os = "android")]
use std::collections::HashMap;
#[cfg(target_os = "android")]
use std::sync::OnceLock;

/// Rol / peso tipográfico solicitado desde `layout.lua` (`font_weight`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontRole {
    Title,
    Button,
    Normal,
    Small,
}

impl FontRole {
    pub fn from_name(name: &str) -> Self {
        match name {
            "title" | "heading" => Self::Title,
            "button" | "bold" | "label" => Self::Button,
            "small" | "caption" | "hint" => Self::Small,
            _ => Self::Normal,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Button => "button",
            Self::Normal => "normal",
            Self::Small => "small",
        }
    }
}

#[cfg(target_os = "android")]
#[derive(Clone, Copy)]
struct FontGlyph {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    xoff: i32,
    yoff: i32,
    adv: i32,
}

#[cfg(target_os = "android")]
struct FontStyleData {
    line_height: i32,
    glyphs: HashMap<char, FontGlyph>,
}

#[cfg(target_os = "android")]
struct FontAtlas {
    width: u32,
    height: u32,
    /// Cobertura alfa (0..=255) por píxel del atlas.
    alpha: Vec<u8>,
    styles: HashMap<FontRole, FontStyleData>,
}

#[cfg(target_os = "android")]
static FONT_ATLAS: OnceLock<FontAtlas> = OnceLock::new();

/// Carga el atlas anti-aliased multi-peso PNG y sus métricas desde assets Android.
/// Devuelve error legible sin hacer panic; si falla, el motor conserva el respaldo 5×7.
#[cfg(target_os = "android")]
pub fn init_font_atlas(png_bytes: &[u8], metrics_txt: &str) -> Result<(), String> {
    if FONT_ATLAS.get().is_some() {
        return Ok(());
    }
    let decoded = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png)
        .map_err(|e| format!("Error decodificando font_atlas.png: {e}"))?
        .to_rgba8();
    let width = decoded.width();
    let height = decoded.height();
    let raw = decoded.into_raw();
    let mut alpha = Vec::with_capacity((width as usize) * (height as usize));
    for px in raw.chunks_exact(4) {
        alpha.push(px[3]);
    }

    let mut styles: HashMap<FontRole, FontStyleData> = HashMap::new();
    let mut default_lh: i32 = 46;

    for raw_line in metrics_txt.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.first() == Some(&"META") && parts.len() >= 5 {
            let meta_w: u32 = parts[1].parse().unwrap_or(width);
            let meta_h: u32 = parts[2].parse().unwrap_or(height);
            if meta_w != width || meta_h != height {
                return Err(format!(
                    "Dimensiones de font_atlas.txt ({meta_w}x{meta_h}) no coinciden con PNG ({width}x{height})"
                ));
            }
            default_lh = parts[3].parse().unwrap_or(46).max(16);
            continue;
        }
        if parts.first() == Some(&"STYLE") && parts.len() >= 4 {
            let role = FontRole::from_name(parts[1]);
            let lh: i32 = parts[2].parse().unwrap_or(default_lh).max(16);
            styles.entry(role).or_insert_with(|| FontStyleData {
                line_height: lh,
                glyphs: HashMap::new(),
            });
            continue;
        }
        // Formato multi-peso: G|style|cp|x|y|w|h|xoff|yoff|adv
        if parts.first() == Some(&"G") && parts.len() == 10 {
            let role = FontRole::from_name(parts[1]);
            let Ok(cp) = parts[2].parse::<u32>() else { continue };
            let Some(ch) = char::from_u32(cp) else { continue };
            let Ok(x) = parts[3].parse::<u32>() else { continue };
            let Ok(y) = parts[4].parse::<u32>() else { continue };
            let Ok(w) = parts[5].parse::<u32>() else { continue };
            let Ok(h) = parts[6].parse::<u32>() else { continue };
            let Ok(xoff) = parts[7].parse::<i32>() else { continue };
            let Ok(yoff) = parts[8].parse::<i32>() else { continue };
            let Ok(adv) = parts[9].parse::<i32>() else { continue };
            if x.saturating_add(w) <= width && y.saturating_add(h) <= height {
                let entry = styles.entry(role).or_insert_with(|| FontStyleData {
                    line_height: default_lh,
                    glyphs: HashMap::new(),
                });
                entry.glyphs.insert(ch, FontGlyph { x, y, w, h, xoff, yoff, adv: adv.max(1) });
            }
            continue;
        }
        // Retrocompatibilidad con formato de un solo peso: cp|x|y|w|h|xoff|yoff|adv
        if parts.len() == 8 {
            let Ok(cp) = parts[0].parse::<u32>() else { continue };
            let Some(ch) = char::from_u32(cp) else { continue };
            let Ok(x) = parts[1].parse::<u32>() else { continue };
            let Ok(y) = parts[2].parse::<u32>() else { continue };
            let Ok(w) = parts[3].parse::<u32>() else { continue };
            let Ok(h) = parts[4].parse::<u32>() else { continue };
            let Ok(xoff) = parts[5].parse::<i32>() else { continue };
            let Ok(yoff) = parts[6].parse::<i32>() else { continue };
            let Ok(adv) = parts[7].parse::<i32>() else { continue };
            if x.saturating_add(w) <= width && y.saturating_add(h) <= height {
                let entry = styles.entry(FontRole::Normal).or_insert_with(|| FontStyleData {
                    line_height: default_lh,
                    glyphs: HashMap::new(),
                });
                entry.glyphs.insert(ch, FontGlyph { x, y, w, h, xoff, yoff, adv: adv.max(1) });
            }
        }
    }

    let total_glyphs: usize = styles.values().map(|s| s.glyphs.len()).sum();
    if total_glyphs == 0 {
        return Err("font_atlas.txt no contiene glifos válidos.".to_string());
    }
    let _ = FONT_ATLAS.set(FontAtlas {
        width,
        height,
        alpha,
        styles,
    });
    Ok(())
}

#[cfg(target_os = "android")]
fn resolve_style<'a>(atlas: &'a FontAtlas, role: FontRole) -> Option<&'a FontStyleData> {
    atlas
        .styles
        .get(&role)
        .filter(|s| !s.glyphs.is_empty())
        .or_else(|| atlas.styles.get(&FontRole::Normal).filter(|s| !s.glyphs.is_empty()))
        .or_else(|| atlas.styles.get(&FontRole::Button).filter(|s| !s.glyphs.is_empty()))
        .or_else(|| atlas.styles.values().find(|s| !s.glyphs.is_empty()))
}

#[cfg(target_os = "android")]
fn lookup_style_glyph<'a>(style: &'a FontStyleData, ch: char) -> Option<&'a FontGlyph> {
    style
        .glyphs
        .get(&ch)
        .or_else(|| {
            let up = ch.to_uppercase().next().unwrap_or(ch);
            style.glyphs.get(&up)
        })
        .or_else(|| style.glyphs.get(&' '))
}

#[cfg(target_os = "android")]
fn rasterize_with_atlas(
    atlas: &FontAtlas,
    text: &str,
    role: FontRole,
    max_chars_per_line: usize,
    align: &str,
) -> (RgbaImage, usize) {
    let Some(style) = resolve_style(atlas, role) else {
        return rasterize_bitmap_fallback(text, 3, max_chars_per_line);
    };
    let lines = wrap_words(text, max_chars_per_line);
    let line_count = lines.len().max(1);

    let fallback_adv = (style.line_height / 3).max(8);
    let line_widths: Vec<i32> = lines
        .iter()
        .map(|line| {
            line.iter()
                .map(|&ch| lookup_style_glyph(style, ch).map(|g| g.adv).unwrap_or(fallback_adv))
                .sum::<i32>()
        })
        .collect();

    let pad_x: i32 = match role {
        FontRole::Title => 12,
        FontRole::Small => 6,
        _ => 8,
    };
    let pad_y: i32 = match role {
        FontRole::Title => 10,
        FontRole::Small => 6,
        _ => 8,
    };
    let (shadow_dx, shadow_dy, shadow_strength) = match role {
        FontRole::Title => (3_i32, 3_i32, 215_u32),
        FontRole::Button => (2_i32, 2_i32, 175_u32),
        FontRole::Normal => (2_i32, 2_i32, 170_u32),
        FontRole::Small => (1_i32, 1_i32, 145_u32),
    };
    let max_line_w = line_widths.iter().copied().max().unwrap_or(16).max(16);
    let width = (max_line_w + pad_x * 2 + shadow_dx).clamp(8, 3840) as u32;
    let height = ((line_count as i32) * style.line_height + pad_y * 2 + shadow_dy)
        .clamp(8, 2048) as u32;
    let mut pixels = vec![0u8; (width as usize) * (height as usize) * 4];

    // Compone un píxel RGBA con alfa premultiplicado (src over dst).
    let mut blend_pm = |px: i32, py: i32, r: u8, g: u8, b: u8, a: u8| {
        if px < 0 || py < 0 || a == 0 {
            return;
        }
        let ux = px as u32;
        let uy = py as u32;
        if ux >= width || uy >= height {
            return;
        }
        let idx = ((uy * width + ux) as usize) * 4;
        let sa = a as f32 / 255.0;
        let sr = r as f32 * sa;
        let sg = g as f32 * sa;
        let sb = b as f32 * sa;
        let inv = 1.0 - sa;
        pixels[idx] = (sr + pixels[idx] as f32 * inv).round().clamp(0.0, 255.0) as u8;
        pixels[idx + 1] = (sg + pixels[idx + 1] as f32 * inv).round().clamp(0.0, 255.0) as u8;
        pixels[idx + 2] = (sb + pixels[idx + 2] as f32 * inv).round().clamp(0.0, 255.0) as u8;
        pixels[idx + 3] = ((sa * 255.0) + pixels[idx + 3] as f32 * inv)
            .round()
            .clamp(0.0, 255.0) as u8;
    };

    let left_aligned = align == "left";

    // Paso 1: sombra proyectada ajustada al peso tipográfico (más dramática en títulos).
    // Paso 2: glifos blancos anti-aliased por encima.
    for pass in 0..2 {
        let is_shadow = pass == 0;
        for (li, line) in lines.iter().enumerate() {
            let lw = line_widths[li];
            let mut pen_x = if left_aligned {
                pad_x
            } else {
                pad_x + (max_line_w - lw) / 2
            };
            let line_y = pad_y + (li as i32) * style.line_height;
            for &ch in line {
                let Some(g) = lookup_style_glyph(style, ch) else {
                    pen_x += fallback_adv;
                    continue;
                };
                let gx = pen_x + g.xoff + if is_shadow { shadow_dx } else { 0 };
                let gy = line_y + g.yoff + if is_shadow { shadow_dy } else { 0 };
                for row in 0..g.h {
                    let sy = (g.y + row) as usize;
                    if sy >= atlas.height as usize {
                        continue;
                    }
                    let row_off = sy * atlas.width as usize;
                    for col in 0..g.w {
                        let sx = (g.x + col) as usize;
                        if sx >= atlas.width as usize {
                            continue;
                        }
                        let cov = atlas.alpha[row_off + sx];
                        if cov == 0 {
                            continue;
                        }
                        if is_shadow {
                            let sa = ((cov as u32) * shadow_strength / 255) as u8;
                            blend_pm(gx + col as i32, gy + row as i32, 12, 8, 6, sa);
                        } else {
                            blend_pm(gx + col as i32, gy + row as i32, 255, 255, 255, cov);
                        }
                    }
                }
                pen_x += g.adv;
            }
        }
    }

    (
        RgbaImage {
            width,
            height,
            pixels,
        },
        line_count,
    )
}

#[cfg(target_os = "android")]
fn normalize_glyph_char(ch: char) -> char {
    match ch {
        'á' | 'Á' => 'A',
        'é' | 'É' => 'E',
        'í' | 'Í' => 'I',
        'ó' | 'Ó' => 'O',
        'ú' | 'Ú' | 'ü' | 'Ü' => 'U',
        'ñ' | 'Ñ' => 'N',
        other => other.to_ascii_uppercase(),
    }
}

#[cfg(target_os = "android")]
fn glyph_5x7(ch: char) -> [u8; 7] {
    match normalize_glyph_char(ch) {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        ':' => [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000],
        '-' | '—' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '¡' => [0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100],
        '¿' => [0b00100, 0b00000, 0b00100, 0b01100, 0b10000, 0b10001, 0b01110],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '·' => [0b00000, 0b00000, 0b00000, 0b00100, 0b00000, 0b00000, 0b00000],
        '"' => [0b01010, 0b01010, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        '\'' => [0b00100, 0b00100, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        ' ' => [0; 7],
        _ => [0b00000, 0b00000, 0b00100, 0b01010, 0b00100, 0b00000, 0b00000],
    }
}

#[cfg(target_os = "android")]
fn has_accent(ch: char) -> bool {
    matches!(ch, 'á' | 'é' | 'í' | 'ó' | 'ú' | 'Á' | 'É' | 'Í' | 'Ó' | 'Ú')
}

#[cfg(target_os = "android")]
fn is_ene(ch: char) -> bool {
    matches!(ch, 'ñ' | 'Ñ')
}

#[cfg(target_os = "android")]
fn wrap_words(text: &str, max_chars: usize) -> Vec<Vec<char>> {
    let limit = max_chars.max(8);
    let words: Vec<Vec<char>> = text.split_whitespace().map(|w| w.chars().collect()).collect();
    if words.is_empty() {
        return vec![vec![' ']];
    }

    let greedy = |cap: usize| -> Vec<Vec<char>> {
        let mut lines: Vec<Vec<char>> = Vec::new();
        let mut cur: Vec<char> = Vec::new();
        for wc in &words {
            if !cur.is_empty() && cur.len() + 1 + wc.len() > cap {
                lines.push(cur);
                cur = wc.clone();
            } else {
                if !cur.is_empty() {
                    cur.push(' ');
                }
                cur.extend_from_slice(wc);
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    };

    let initial = greedy(limit);
    if initial.len() <= 1 {
        return initial;
    }

    let target_lines = initial.len();
    let total_chars: usize = words.iter().map(|w| w.len()).sum::<usize>() + words.len().saturating_sub(1);
    let ideal = (total_chars + target_lines - 1) / target_lines;
    for extra in 0..=8 {
        let cap = (ideal + extra).min(limit);
        let cand = greedy(cap);
        if cand.len() == target_lines {
            return cand;
        }
    }
    initial
}

#[cfg(target_os = "android")]
fn rasterize_bitmap_fallback(text: &str, scale: usize, max_chars_per_line: usize) -> (RgbaImage, usize) {
    let sc = scale.max(1);
    let lines = wrap_words(text, max_chars_per_line);
    let line_count = lines.len().max(1);

    let cols = lines.iter().map(|l| l.len()).max().unwrap_or(1).max(1);
    let cell_w = 6 * sc;
    let cell_h = 10 * sc;
    let pad = sc;
    let shadow_off = sc.min(2);
    let width = (cols * cell_w + pad * 2 + shadow_off) as u32;
    let height = (line_count * cell_h + pad * 2 + shadow_off) as u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];

    let mut set_px = |px: usize, py: usize, r: u8, g: u8, b: u8, a: u8| {
        if px < width as usize && py < height as usize {
            let idx = (py * width as usize + px) * 4;
            let af = a as f32 / 255.0;
            if a >= pixels[idx + 3] {
                pixels[idx] = (r as f32 * af) as u8;
                pixels[idx + 1] = (g as f32 * af) as u8;
                pixels[idx + 2] = (b as f32 * af) as u8;
                pixels[idx + 3] = a;
            }
        }
    };

    for (li, line) in lines.iter().enumerate() {
        let ox = pad + (cols.saturating_sub(line.len()) * cell_w) / 2;
        let oy = pad + li * cell_h + sc;
        for (ci, &ch) in line.iter().enumerate() {
            let gx = ox + ci * cell_w;
            let rows = glyph_5x7(ch);
            for (ry, &bits) in rows.iter().enumerate() {
                for rx in 0..5 {
                    if (bits >> (4 - rx)) & 1 == 1 {
                        for sy in 0..sc {
                            for sx in 0..sc {
                                set_px(gx + rx * sc + sx + shadow_off, oy + ry * sc + sy + shadow_off, 18, 12, 8, 185);
                                set_px(gx + rx * sc + sx, oy + ry * sc + sy, 255, 255, 255, 255);
                            }
                        }
                    }
                }
            }
            if has_accent(ch) {
                for sy in 0..sc {
                    for sx in 0..(sc * 2) {
                        set_px(gx + 2 * sc + sx, oy.saturating_sub(sc) + sy, 255, 255, 255, 255);
                    }
                }
            } else if is_ene(ch) {
                for sy in 0..sc {
                    for sx in 0..(sc * 4) {
                        set_px(gx + sc / 2 + sx, oy.saturating_sub(sc) + sy, 255, 255, 255, 255);
                    }
                }
            }
        }
    }

    (
        RgbaImage {
            width,
            height,
            pixels,
        },
        line_count,
    )
}

/// Rasteriza texto UTF-8 usando el peso tipográfico solicitado (`title`, `button`, `normal`, `small`)
/// y alineación real (`left` o `center`). Si el atlas no está disponible cae al respaldo 5×7.
#[cfg(target_os = "android")]
pub fn rasterize_text_styled(
    text: &str,
    role: FontRole,
    scale: usize,
    max_chars_per_line: usize,
    align: &str,
) -> (RgbaImage, usize) {
    if let Some(atlas) = FONT_ATLAS.get() {
        return rasterize_with_atlas(atlas, text, role, max_chars_per_line, align);
    }
    rasterize_bitmap_fallback(text, scale, max_chars_per_line)
}

/// Compatibilidad: rasteriza usando peso `Normal` y alineación centrada.
#[cfg(target_os = "android")]
#[allow(dead_code)]
pub fn rasterize_text_wrapped(text: &str, scale: usize, max_chars_per_line: usize) -> (RgbaImage, usize) {
    rasterize_text_styled(text, FontRole::Normal, scale, max_chars_per_line, "center")
}

/// Compatibilidad: rasteriza usando un ancho por defecto de 38 caracteres por línea.
#[cfg(target_os = "android")]
#[allow(dead_code)]
pub fn rasterize_text(text: &str, scale: usize) -> RgbaImage {
    rasterize_text_wrapped(text, scale, 38).0
}
