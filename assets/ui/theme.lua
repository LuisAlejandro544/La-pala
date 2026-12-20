-- Tema visual centralizado para "El Golpe de la Pala"
-- Versión objetivo: Lua 5.5.1 (sintaxis compatible con declaraciones globales claras).
-- Este archivo define paleta, tamaños táctiles y estilos compartidos entre todas las pantallas.

global Theme = {
    name = "Carton y Acero",
    version = "1.0.0",

    -- Paleta cálida de taller/hogar con alto contraste (evita neón genérico)
    colors = {
        bg_overlay     = { 0.08, 0.07, 0.06, 0.78 },
        panel_kraft    = { 0.24, 0.18, 0.13, 0.94 },
        panel_border   = { 0.78, 0.56, 0.34, 1.00 },
        accent_amber   = { 0.92, 0.66, 0.24, 1.00 },
        accent_danger  = { 0.84, 0.24, 0.20, 1.00 },
        accent_steel   = { 0.18, 0.20, 0.23, 0.95 },
        text_primary   = { 0.97, 0.94, 0.88, 1.00 },
        text_muted     = { 0.78, 0.72, 0.64, 1.00 },
        joystick_ring  = { 0.97, 0.94, 0.88, 0.42 },
        joystick_thumb = { 0.92, 0.66, 0.24, 0.88 },
    },

    -- Métricas pensadas para pantallas móviles horizontales (DP normalizados 0..1)
    metrics = {
        corner_radius   = 0.022,
        border_width    = 0.004,
        touch_min_size  = 0.115,
        hud_margin      = 0.032,
        title_logo_w    = 0.34,
        button_h        = 0.105,
        button_spacing  = 0.026,
    },

    -- Animaciones y respuesta táctil
    animation = {
        panel_fade_sec      = 0.22,
        stumble_shake_amp   = 0.045,
        stumble_duration    = 1.15,
        prompt_pulse_hz     = 2.2,
    },
}

return Theme
