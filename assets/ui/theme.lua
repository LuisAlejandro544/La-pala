-- Tema visual centralizado para "La pala"
-- Versión objetivo: Lua 5.5.1 (paleta cálida «Cartón y Acero», 9-slice, jerarquía tipográfica y sombras).

global Theme = {
    name = "Carton y Acero",
    version = "1.1.0",

    -- Paleta cálida de taller/hogar con alto contraste (sin neón genérico)
    colors = {
        bg_overlay     = { 0.08, 0.07, 0.06, 0.78 },
        panel_kraft    = { 0.24, 0.18, 0.13, 0.94 },
        panel_border   = { 0.78, 0.56, 0.34, 1.00 },
        accent_amber   = { 0.92, 0.66, 0.24, 1.00 },
        accent_danger  = { 0.84, 0.24, 0.20, 1.00 },
        accent_success = { 0.24, 0.82, 0.48, 1.00 },
        accent_steel   = { 0.18, 0.20, 0.23, 0.95 },
        text_primary   = { 0.97, 0.94, 0.88, 1.00 },
        text_muted     = { 0.78, 0.72, 0.64, 1.00 },
        text_gold      = { 1.00, 0.90, 0.54, 1.00 },
        text_on_amber  = { 0.15, 0.09, 0.04, 1.00 },
        joystick_ring  = { 0.97, 0.94, 0.88, 0.42 },
        joystick_thumb = { 0.92, 0.66, 0.24, 0.88 },
    },

    -- Recursos SVG 2 de 9-slice con degradados y sombras suaves
    nine_slice = {
        kraft   = "svg/panel_kraft_9s.svg",
        dark    = "svg/panel_dark_9s.svg",
        steel   = "svg/panel_steel_9s.svg",
        danger  = "svg/panel_danger_9s.svg",
        success = "svg/panel_success_9s.svg",
        amber   = "svg/badge_amber_9s.svg",
        shadow  = "svg/ui_shadow_9s.svg",
    },

    -- Jerarquía tipográfica del atlas anti-aliased multi-peso (DejaVu Sans Bold / Book)
    typography = {
        title  = { font = "DejaVu Sans Bold", pt = 52, line_height = 66 },
        button = { font = "DejaVu Sans Bold", pt = 40, line_height = 52 },
        normal = { font = "DejaVu Sans Book", pt = 36, line_height = 46 },
        small  = { font = "DejaVu Sans Book", pt = 26, line_height = 34 },
    },

    -- Márgenes seguros y métricas responsivas normalizadas
    safe_area = {
        left   = 0.022,
        top    = 0.026,
        right  = 0.022,
        bottom = 0.028,
    },

    metrics = {
        corner_radius   = 0.022,
        border_width    = 0.004,
        touch_min_size  = 0.105,
        hud_margin      = 0.028,
        title_logo_w    = 0.42,
        button_h        = 0.105,
        button_spacing  = 0.024,
        shadow_offset_y = 0.010,
        shadow_pad      = 0.020,
    },

    -- Tiempos base de animación declarativa
    animation = {
        panel_fade_sec      = 0.24,
        stumble_shake_amp   = 0.045,
        stumble_duration    = 1.15,
        prompt_pulse_hz     = 2.2,
    },
}

return Theme
