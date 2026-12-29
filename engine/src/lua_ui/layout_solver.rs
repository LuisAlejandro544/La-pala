//! Solucionador responsivo de layout con **anclajes + márgenes seguros + taffy (MIT)**.
//! Usa `taffy` (CSS Flexbox / Grid real en Rust puro) para distribuir los hijos
//! de cada contenedor, manteniendo intacto el diseño actual de las 7 pantallas
//! de `assets/ui/layout.lua`. Compartido exactamente entre el renderizador
//! Vulkan 1.1 (`renderer.rs`) y el hit-testing táctil (`game/input.rs`).

use super::{UiElement, UiKind, UiScreen};
use taffy::prelude::*;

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

fn map_justify_content(raw: Option<&str>) -> JustifyContent {
    match raw.unwrap_or("center") {
        "start" | "flex_start" => JustifyContent::FlexStart,
        "end" | "flex_end" => JustifyContent::FlexEnd,
        "space_between" => JustifyContent::SpaceBetween,
        "space_around" => JustifyContent::SpaceAround,
        "space_evenly" => JustifyContent::SpaceEvenly,
        _ => JustifyContent::Center,
    }
}

fn map_align_items(raw: Option<&str>) -> AlignItems {
    match raw.unwrap_or("center") {
        "start" | "flex_start" => AlignItems::FlexStart,
        "end" | "flex_end" => AlignItems::FlexEnd,
        "stretch" => AlignItems::Stretch,
        _ => AlignItems::Center,
    }
}

/// Resuelve recursivamente un nodo y sus hijos Flexbox (`row` / `column`) usando `taffy`.
///
/// Nota: `taffy` soporta también `Display::Grid` para futuras pantallas cuando se
/// decida rediseñar `assets/ui/layout.lua`; por ahora replica exactamente la
/// distribución visual actual sin alterar el diseño.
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

    let is_row = el.flex_direction.as_deref() == Some("row");
    let justify = map_justify_content(el.justify.as_deref());
    let align = map_align_items(el.align_items.as_deref());
    let stretch_cross = align == AlignItems::Stretch;
    let gap = el.gap.max(0.0);

    let pad_l = el.padding[0].max(0.0);
    let pad_t = el.padding[1].max(0.0);
    let pad_r = el.padding[2].max(0.0);
    let pad_b = el.padding[3].max(0.0);
    let inner_w = (rect.w - pad_l - pad_r).max(0.01);
    let inner_h = (rect.h - pad_t - pad_b).max(0.01);

    let mut tree: TaffyTree<()> = TaffyTree::new();
    // Desactiva el redondeo a enteros para preservar precisión exacta en coords [0..1].
    tree.disable_rounding();

    let mut child_nodes = Vec::with_capacity(visible_children.len());
    for child in &visible_children {
        let mut cw = child.w.max(0.01);
        let ch = child.h.max(0.01);
        if child.keep_aspect {
            if let Some(tex_ar) = svg_aspect(child) {
                cw = (ch * tex_ar / aspect.max(0.5)).min(child.w.max(0.01));
            }
        }

        let (width_dim, height_dim, min_size, max_size, align_self) = if is_row {
            let h_dim = if stretch_cross && !child.keep_aspect {
                auto()
            } else {
                length(ch)
            };
            let min_s = Size {
                width: length(cw * 0.35),
                height: zero(),
            };
            let max_s = Size {
                width: auto(),
                height: length(inner_h),
            };
            let a_self = if stretch_cross && child.keep_aspect {
                Some(AlignSelf::Center)
            } else {
                None
            };
            (length(cw), h_dim, min_s, max_s, a_self)
        } else {
            let w_dim = if stretch_cross && !child.keep_aspect {
                auto()
            } else {
                length(cw)
            };
            let min_s = Size {
                width: zero(),
                height: length(ch * 0.35),
            };
            let max_s = Size {
                width: length(inner_w),
                height: auto(),
            };
            let a_self = if stretch_cross && child.keep_aspect {
                Some(AlignSelf::Center)
            } else {
                None
            };
            (w_dim, length(ch), min_s, max_s, a_self)
        };

        let style = Style {
            display: Display::Flex,
            size: Size {
                width: width_dim,
                height: height_dim,
            },
            min_size,
            max_size,
            flex_grow: child.flex_grow.max(0.0),
            flex_shrink: 1.0,
            align_self,
            ..Default::default()
        };
        if let Ok(node_id) = tree.new_leaf(style) {
            child_nodes.push((node_id, *child));
        }
    }

    let node_ids: Vec<NodeId> = child_nodes.iter().map(|(id, _)| *id).collect();
    let container_style = Style {
        display: Display::Flex,
        flex_direction: if is_row {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        },
        justify_content: Some(justify),
        align_items: Some(align),
        gap: Size {
            width: if is_row { length(gap) } else { zero() },
            height: if is_row { zero() } else { length(gap) },
        },
        padding: Rect {
            left: length(pad_l),
            top: length(pad_t),
            right: length(pad_r),
            bottom: length(pad_b),
        },
        size: Size {
            width: length(rect.w.max(0.01)),
            height: length(rect.h.max(0.01)),
        },
        ..Default::default()
    };

    let Ok(container_id) = tree.new_with_children(container_style, &node_ids) else {
        return;
    };
    if tree
        .compute_layout(
            container_id,
            Size {
                width: AvailableSpace::Definite(rect.w.max(0.01)),
                height: AvailableSpace::Definite(rect.h.max(0.01)),
            },
        )
        .is_err()
    {
        return;
    }

    let base_l = rect.left();
    let base_t = rect.top();
    for (node_id, child) in child_nodes {
        if let Ok(computed) = tree.layout(node_id) {
            let child_rect = LayoutRect::from_top_left(
                base_l + computed.location.x,
                base_t + computed.location.y,
                computed.size.width.max(0.002),
                computed.size.height.max(0.002),
            );
            layout_node(child, child_rect, aspect, is_visible, svg_aspect, out);
        }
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
