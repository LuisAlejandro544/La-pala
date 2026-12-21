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

    // Balancea las líneas para evitar una última línea con una sola palabra huérfana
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

/// Rasteriza texto UTF-8 con ancho máximo de línea personalizable y devuelve `(imagen, num_lineas)`.
#[cfg(target_os = "android")]
pub fn rasterize_text_wrapped(text: &str, scale: usize, max_chars_per_line: usize) -> (RgbaImage, usize) {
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
        let oy = pad + li * cell_h + sc;
        for (ci, &ch) in line.iter().enumerate() {
            let gx = ox + ci * cell_w;
            let rows = glyph_5x7(ch);
            for (ry, &bits) in rows.iter().enumerate() {
                for rx in 0..5 {
                    if (bits >> (4 - rx)) & 1 == 1 {
                        for sy in 0..sc {
                            for sx in 0..sc {
                                // Sombra sutil desplazada para contraste sobre cualquier fondo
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

/// Compatibilidad: rasteriza usando un ancho por defecto de 38 caracteres por línea.
#[cfg(target_os = "android")]
#[allow(dead_code)]
pub fn rasterize_text(text: &str, scale: usize) -> RgbaImage {
    rasterize_text_wrapped(text, scale, 38).0
}
