//! Rasterizador minimalista de texto UTF-8 (ASCII + español) en mapa de bits 5×7
//! sin dependencias externas ni fuentes con derechos de autor.
//! Genera imágenes RGBA8 con alfa premultiplicado listas para el pipeline 2D Vulkan 1.1.

#[cfg(target_os = "android")]
use crate::lua_ui::svg_atlas::RgbaImage;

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

/// Rasteriza una línea o varias líneas cortas de texto UTF-8 a una imagen RGBA8 blanca con sombra oscura.
#[cfg(target_os = "android")]
pub fn rasterize_text(text: &str, scale: usize) -> RgbaImage {
    let sc = scale.max(1);
    let max_chars_per_line = 38;
    let mut lines: Vec<Vec<char>> = Vec::new();
    let mut cur: Vec<char> = Vec::new();

    for word in text.split_whitespace() {
        let wc: Vec<char> = word.chars().collect();
        if !cur.is_empty() && cur.len() + 1 + wc.len() > max_chars_per_line {
            lines.push(cur);
            cur = wc;
        } else {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.extend(wc);
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.is_empty() {
        lines.push(vec![' ']);
    }

    let cols = lines.iter().map(|l| l.len()).max().unwrap_or(1).max(1);
    let cell_w = 6 * sc;
    let cell_h = 11 * sc;
    let pad = 2 * sc;
    let width = (cols * cell_w + pad * 2) as u32;
    let height = (lines.len() * cell_h + pad * 2) as u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];

    let mut set_px = |px: usize, py: usize, r: u8, g: u8, b: u8, a: u8| {
        if px < width as usize && py < height as usize {
            let idx = (py * width as usize + px) * 4;
            let af = a as f32 / 255.0;
            // Alfa premultiplicado con prioridad sobre la sombra previa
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
        let oy = pad + li * cell_h + 2 * sc;
        for (ci, &ch) in line.iter().enumerate() {
            let gx = ox + ci * cell_w;
            let rows = glyph_5x7(ch);
            for (ry, &bits) in rows.iter().enumerate() {
                for rx in 0..5 {
                    if (bits >> (4 - rx)) & 1 == 1 {
                        for sy in 0..sc {
                            for sx in 0..sc {
                                // Sombra sutil desplazada (+1, +1)
                                set_px(gx + rx * sc + sx + sc.min(2), oy + ry * sc + sy + sc.min(2), 18, 12, 8, 175);
                                set_px(gx + rx * sc + sx, oy + ry * sc + sy, 255, 255, 255, 255);
                            }
                        }
                    }
                }
            }
            if has_accent(ch) {
                for sy in 0..sc {
                    for sx in 0..(sc * 2) {
                        set_px(gx + 2 * sc + sx, oy.saturating_sub(2 * sc) + sy, 255, 255, 255, 255);
                    }
                }
            } else if is_ene(ch) {
                for sy in 0..sc {
                    for sx in 0..(sc * 4) {
                        set_px(gx + sc / 2 + sx, oy.saturating_sub(2 * sc) + sy, 255, 255, 255, 255);
                    }
                }
            }
        }
    }

    RgbaImage {
        width,
        height,
        pixels,
    }
}
