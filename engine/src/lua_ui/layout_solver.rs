//! Solucionador responsivo de layout con **anclajes + márgenes seguros + Flexbox**.
//! Compartido exactamente entre el renderizador Vulkan 1.1 (`renderer.rs`) y el
//! hit-testing táctil Android (`game/input.rs`) para que botones, sliders y HUD
//! nunca se desfasen en pantallas 16:9, 19.5:9, 20:9 o 21:9.

use super::{UiElement, UiKind, UiScreen};

/// Rectángulo resuelto en coordenadas normalizadas de pantalla `[0..1]`,
/// donde `(x, y)` es el **centro** y `(w, h)` el tamaño total.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl LayoutRect {
    pub fn left(&self) -> f32 {
        self.x - self.w * 0.5
    }
    pub fn right(&self) -> f32 {
        self.x + self.w * 0.5
    }
    pub fn top(&self) -> f32 {
        self.y - self.h * 0.5
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h * 0.5
    }
    pub fn from_top_left(left: f32, top: f32, w: f32, h: f32) -> Self {
        Self {
            x: left + w * 0.5,
            y: top + h * 0.5,
            w,
            h,
        }
    }
}

/// Elemento ya resuelto en orden de dibujado (padre antes que hijos).
pub struct ResolvedElement<'a> {
    pub element: &'a UiElement,
    pub rect: LayoutRect,
}

/// Márgenes seguros normalizados `[left, top, right, bottom]` para notches y barras gestuales.
pub const DEFAULT_SAFE_INSETS: [f32; 4] = [0.022, 0.026, 0.022, 0.028];

fn resolve_anchored_rect(
    el: &UiElement,
    parent: LayoutRect,
    apply_safe: bool,
    safe: [f32; 4],
) -> LayoutRect {
    let area_l = parent.left() + if apply_safe { safe[0] } else { 0.0 };
    let area_t = parent.top() + if apply_safe { safe[1] } else { 0.0 };
    let area_r = parent.right() - if apply_safe { safe[2] } else { 0.0 };
    let area_b = parent.bottom() - if apply_safe { safe[3] } else { 0.0 };
    let area_w = (area_r - area_l).max(0.01);
    let area_h = (area_b - area_t).max(0.01);
    let area_cx = (area_l + area_r) * 0.5;
    let area_cy = (area_t + area_b) * 0.5;

    let Some(anchor) = el.anchor.as_deref() else {
        // Compatibilidad con elementos legados definidos con (x, y, w, h)
        if matches!(el.kind, UiKind::Panel) {
            return LayoutRect::from_top_left(el.x, el.y, el.w, el.h);
        }
        return LayoutRect {
            x: el.x,
            y: el.y,
            w: el.w,
            h: el.h,
        };
    };

    let w = el.w.clamp(0.002, 1.0);
    let h = el.h.clamp(0.002, 1.0);
    match anchor {
        "top_left" => LayoutRect::from_top_left(area_l + el.offset_x, area_t + el.offset_y, w, h),
        "top_center" => LayoutRect::from_top_left(
            area_cx - w * 0.5 + el.offset_x,
            area_t + el.offset_y,
            w,
            h,
        ),
        "top_right" => LayoutRect::from_top_left(
            area_r - w + el.offset_x,
            area_t + el.offset_y,
            w,
            h,
        ),
        "center_left" => LayoutRect::from_top_left(
            area_l + el.offset_x,
            area_cy - h * 0.5 + el.offset_y,
            w,
            h,
        ),
        "center" => LayoutRect {
            x: area_cx + el.offset_x,
            y: area_cy + el.offset_y,
            w,
            h,
        },
        "center_right" => LayoutRect::from_top_left(
            area_r - w + el.offset_x,
            area_cy - h * 0.5 + el.offset_y,
            w,
            h,
        ),
        "bottom_left" => LayoutRect::from_top_left(
            area_l + el.offset_x,
            area_b - h + el.offset_y,
            w,
            h,
        ),
        "bottom_center" => LayoutRect::from_top_left(
            area_cx - w * 0.5 + el.offset_x,
            area_b - h + el.offset_y,
            w,
            h,
        ),
        "bottom_right" => LayoutRect::from_top_left(
            area_r - w + el.offset_x,
            area_b - h + el.offset_y,
            w,
            h,
        ),
        "stretch" => LayoutRect::from_top_left(area_l, area_t, area_w, area_h),
        _ => LayoutRect {
            x: area_cx + el.offset_x,
            y: area_cy + el.offset_y,
            w,
            h,
        },
    }
}

/// Resuelve recursivamente un nodo y sus hijos Flexbox (`row` / `column`).
fn layout_node<'a>(
    el: &'a UiElement,
    rect: LayoutRect,
    aspect: f32,
    is_visible: &impl Fn(Option<&str>) -> bool,
    svg_aspect: &impl Fn(&UiElement) -> Option<f32>,
    out: &mut Vec<ResolvedElement<'a>>,
) {
    if !is_visible(el.visible_if.as_deref()) {
        return;
    }
    out.push(ResolvedElement { element: el, rect });

    if el.children.is_empty() {
        return;
    }

    let visible_children: Vec<&UiElement> = el
        .children
        .iter()
        .filter(|c| is_visible(c.visible_if.as_deref()))
        .collect();
    if visible_children.is_empty() {
        return;
    }

    let pad_l = el.padding[0];
    let pad_t = el.padding[1];
    let pad_r = el.padding[2];
    let pad_b = el.padding[3];
    let inner_l = rect.left() + pad_l;
    let inner_t = rect.top() + pad_t;
    let inner_w = (rect.w - pad_l - pad_r).max(0.01);
    let inner_h = (rect.h - pad_t - pad_b).max(0.01);

    let is_row = el.flex_direction.as_deref() == Some("row");
    let justify = el.justify.as_deref().unwrap_or("center");
    let align = el.align_items.as_deref().unwrap_or("center");
    let n = visible_children.len();
    let gap = el.gap.max(0.0);
    let total_gap = gap * (n.saturating_sub(1) as f32);

    // Tamaños base respetando keep_aspect cuando un SVG declara relación fija
    let mut main_sizes: Vec<f32> = Vec::with_capacity(n);
    let mut cross_sizes: Vec<f32> = Vec::with_capacity(n);
    let mut total_grow = 0.0_f32;

    for child in &visible_children {
        let mut cw = child.w.max(0.01);
        let ch = child.h.max(0.01);
        if child.keep_aspect {
            if let Some(tex_ar) = svg_aspect(child) {
                cw = (ch * tex_ar / aspect.max(0.5)).min(child.w.max(0.05) * 1.4);
            }
        }
        total_grow += child.flex_grow.max(0.0);
        if is_row {
            main_sizes.push(cw);
            cross_sizes.push(ch);
        } else {
            main_sizes.push(ch);
            cross_sizes.push(cw);
        }
    }

    let avail_main = if is_row { inner_w } else { inner_h };
    let avail_cross = if is_row { inner_h } else { inner_w };
    let sum_main: f32 = main_sizes.iter().sum();
    let free = avail_main - sum_main - total_gap;

    if free > 0.0 && total_grow > 0.0 {
        for (i, child) in visible_children.iter().enumerate() {
            if child.flex_grow > 0.0 {
                main_sizes[i] += free * (child.flex_grow / total_grow);
            }
        }
    } else if free < 0.0 && sum_main > 0.001 {
        // Encogimiento proporcional suave para pantallas ultracompactas sin desbordar el contenedor
        let usable = (avail_main - total_gap).max(0.01);
        let shrink = (usable / sum_main).clamp(0.35, 1.0);
        for ms in &mut main_sizes {
            *ms *= shrink;
        }
    }

    let final_sum: f32 = main_sizes.iter().sum();
    let leftover = (avail_main - final_sum - total_gap).max(0.0);
    let (start_off, extra_gap) = match justify {
        "start" | "flex_start" => (0.0, 0.0),
        "end" | "flex_end" => (leftover, 0.0),
        "space_between" if n > 1 => (0.0, leftover / (n as f32 - 1.0)),
        "space_around" => {
            let slot = leftover / (n as f32);
            (slot * 0.5, slot)
        }
        "space_evenly" => {
            let slot = leftover / (n as f32 + 1.0);
            (slot, slot)
        }
        _ => (leftover * 0.5, 0.0),
    };

    let mut cursor = start_off;
    for (i, child) in visible_children.iter().enumerate() {
        let m_size = main_sizes[i];
        let mut c_size = cross_sizes[i];
        if align == "stretch" && !child.keep_aspect {
            c_size = avail_cross;
        } else {
            c_size = c_size.min(avail_cross);
        }
        let cross_off = match align {
            "start" | "flex_start" => 0.0,
            "end" | "flex_end" => (avail_cross - c_size).max(0.0),
            "stretch" => (avail_cross - c_size).max(0.0) * 0.5,
            _ => (avail_cross - c_size).max(0.0) * 0.5,
        };

        let child_rect = if is_row {
            LayoutRect::from_top_left(inner_l + cursor, inner_t + cross_off, m_size, c_size)
        } else {
            LayoutRect::from_top_left(inner_l + cross_off, inner_t + cursor, c_size, m_size)
        };
        layout_node(child, child_rect, aspect, is_visible, svg_aspect, out);
        cursor += m_size + gap + extra_gap;
    }
}

/// Resuelve todos los elementos visibles de una pantalla en orden jerárquico.
pub fn resolve_screen_layout<'a>(
    screen: &'a UiScreen,
    aspect: f32,
    safe_insets: [f32; 4],
    is_visible: impl Fn(Option<&str>) -> bool,
    svg_aspect: impl Fn(&UiElement) -> Option<f32>,
) -> Vec<ResolvedElement<'a>> {
    let root = LayoutRect::from_top_left(0.0, 0.0, 1.0, 1.0);
    let mut out = Vec::with_capacity(screen.elements.len() * 2);
    for el in &screen.elements {
        if !is_visible(el.visible_if.as_deref()) {
            continue;
        }
        let rect = resolve_anchored_rect(el, root, el.anchor.is_some(), safe_insets);
        layout_node(el, rect, aspect, &is_visible, &svg_aspect, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_el(id: &str, kind: UiKind, w: f32, h: f32) -> UiElement {
        UiElement {
            id: id.to_string(),
            kind,
            key: None,
            bind: None,
            asset: None,
            svg: None,
            svg_on: None,
            svg_off: None,
            action: None,
            visible_if: None,
            align: "center".to_string(),
            x: 0.5,
            y: 0.5,
            w,
            h,
            size: 0.03,
            min: 0.0,
            max: 1.0,
            keep_aspect: false,
            anchor: None,
            offset_x: 0.0,
            offset_y: 0.0,
            flex_direction: None,
            justify: None,
            align_items: None,
            gap: 0.0,
            padding: [0.0; 4],
            flex_grow: 0.0,
            children: Vec::new(),
            nine_slice: None,
            shadow: false,
            font_weight: "normal".to_string(),
            anim_preset: None,
        }
    }

    #[test]
    fn anclajes_respetan_margenes_seguros_en_esquinas() {
        let mut tl = mk_el("obj", UiKind::Panel, 0.40, 0.12);
        tl.anchor = Some("top_left".to_string());
        tl.offset_x = 0.01;
        tl.offset_y = 0.01;
        let mut br = mk_el("use", UiKind::Button, 0.14, 0.18);
        br.anchor = Some("bottom_right".to_string());
        let scr = UiScreen {
            backdrop: "none".to_string(),
            elements: vec![tl, br],
        };
        let res = resolve_screen_layout(&scr, 20.0 / 9.0, [0.02, 0.03, 0.02, 0.04], |_| true, |_| None);
        assert_eq!(res.len(), 2);
        assert!((res[0].rect.left() - 0.03).abs() < 1e-4);
        assert!((res[0].rect.top() - 0.04).abs() < 1e-4);
        assert!((res[1].rect.right() - 0.98).abs() < 1e-4);
        assert!((res[1].rect.bottom() - 0.96).abs() < 1e-4);
    }

    #[test]
    fn flexbox_row_distribuye_con_gap_y_flex_grow() {
        let mut a = mk_el("a", UiKind::Button, 0.10, 0.10);
        a.flex_grow = 1.0;
        let mut b = mk_el("b", UiKind::Button, 0.10, 0.10);
        b.flex_grow = 1.0;
        let mut row = mk_el("row", UiKind::Container, 0.60, 0.20);
        row.anchor = Some("center".to_string());
        row.flex_direction = Some("row".to_string());
        row.gap = 0.04;
        row.padding = [0.02, 0.02, 0.02, 0.02];
        row.children = vec![a, b];

        let scr = UiScreen {
            backdrop: "none".to_string(),
            elements: vec![row],
        };
        let res = resolve_screen_layout(&scr, 16.0 / 9.0, [0.0; 4], |_| true, |_| None);
        assert_eq!(res.len(), 3);
        let ra = res[1].rect;
        let rb = res[2].rect;
        // inner_w = 0.60 - 0.04 = 0.56, gap = 0.04 -> cada hijo crece a 0.26
        assert!((ra.w - 0.26).abs() < 1e-4);
        assert!((rb.w - 0.26).abs() < 1e-4);
        assert!((rb.left() - ra.right() - 0.04).abs() < 1e-4);
    }

    #[test]
    fn flexbox_column_space_between_fija_extremos() {
        let top = mk_el("top", UiKind::Text, 0.30, 0.08);
        let bot = mk_el("bot", UiKind::Button, 0.30, 0.10);
        let mut col = mk_el("col", UiKind::Container, 0.50, 0.80);
        col.anchor = Some("center".to_string());
        col.flex_direction = Some("column".to_string());
        col.justify = Some("space_between".to_string());
        col.children = vec![top, bot];

        let scr = UiScreen {
            backdrop: "none".to_string(),
            elements: vec![col],
        };
        let res = resolve_screen_layout(&scr, 16.0 / 9.0, [0.0; 4], |_| true, |_| None);
        assert!((res[1].rect.top() - 0.10).abs() < 1e-4);
        assert!((res[2].rect.bottom() - 0.90).abs() < 1e-4);
    }
}
