-- Definición declarativa de pantallas y controles táctiles para Lua 5.5.1.
-- El usuario navega entre pantallas independientes (Inicio, Juego/HUD, Pausa,
-- Ajustes y Controles) en lugar de mezclar todo en una sola vista.

global Layout = {
    screens = {
        -- Pantalla 1: Inicio principal
        title = {
            id = "title",
            backdrop = "dim_warm",
            elements = {
                { id = "logo",        kind = "svg",    asset = "svg/logo_pala.svg",    x = 0.50, y = 0.28, w = 0.40, h = 0.34 },
                { id = "subtitle",    kind = "text",   key = "title_tagline",          x = 0.50, y = 0.49, size = 0.034 },
                { id = "btn_play",    kind = "button", key = "btn_play",               svg = "svg/btn_play.svg",     x = 0.50, y = 0.64, w = 0.32, h = 0.11, action = "start_game" },
                { id = "btn_opts",    kind = "button", key = "btn_settings",           svg = "svg/btn_settings.svg", x = 0.36, y = 0.80, w = 0.24, h = 0.10, action = "open_settings" },
                { id = "btn_ctrl",    kind = "button", key = "btn_controls",           svg = "svg/btn_controls.svg", x = 0.64, y = 0.80, w = 0.24, h = 0.10, action = "open_controls" },
            },
        },

        -- Pantalla 2: HUD durante la partida 3D
        hud = {
            id = "hud",
            backdrop = "none",
            elements = {
                { id = "obj_panel",   kind = "panel",  x = 0.03, y = 0.04, w = 0.36, h = 0.11 },
                { id = "obj_icon",    kind = "svg",    asset = "svg/icon_box.svg",     x = 0.065, y = 0.095, w = 0.052, h = 0.072 },
                { id = "obj_text",    kind = "text",   bind = "objective",             x = 0.105, y = 0.095, size = 0.028, align = "left" },
                { id = "btn_pause",   kind = "button", svg = "svg/btn_pause.svg",      x = 0.935, y = 0.095, w = 0.075, h = 0.105, action = "open_pause" },
                { id = "crosshair",   kind = "svg",    asset = "svg/crosshair.svg",    x = 0.50, y = 0.50, w = 0.035, h = 0.048 },
                { id = "joy_base",    kind = "svg",    asset = "svg/joystick_base.svg",x = 0.14, y = 0.74, w = 0.18, h = 0.25 },
                { id = "joy_knob",    kind = "svg",    asset = "svg/joystick_knob.svg",x = 0.14, y = 0.74, w = 0.075, h = 0.105 },
                { id = "btn_use",     kind = "button", key = "btn_interact",           svg = "svg/btn_interact.svg", x = 0.86, y = 0.74, w = 0.13, h = 0.18, action = "interact", visible_if = "can_interact" },
                { id = "carry_badge", kind = "svg",    asset = "svg/icon_box.svg",     x = 0.86, y = 0.24, w = 0.068, h = 0.095, visible_if = "carrying_box" },
                { id = "alert_badge", kind = "svg",    asset = "svg/icon_spade_alert.svg", x = 0.50, y = 0.22, w = 0.22, h = 0.16, visible_if = "spade_shock" },
                { id = "subtitle_box",kind = "panel",  x = 0.26, y = 0.83, w = 0.48, h = 0.12, visible_if = "has_dialogue" },
                { id = "subtitle_txt",kind = "text",   bind = "dialogue",              x = 0.50, y = 0.89, size = 0.030, visible_if = "has_dialogue" },
            },
        },

        -- Pantalla 3: Pausa (ventana dedicada)
        pause = {
            id = "pause",
            backdrop = "dim_dark",
            elements = {
                { id = "heading",     kind = "text",   key = "pause_title",            x = 0.50, y = 0.22, size = 0.048 },
                { id = "btn_resume",  kind = "button", key = "btn_resume",             svg = "svg/btn_play.svg",     x = 0.50, y = 0.40, w = 0.30, h = 0.10, action = "resume_game" },
                { id = "btn_opts",    kind = "button", key = "btn_settings",           svg = "svg/btn_settings.svg", x = 0.50, y = 0.54, w = 0.30, h = 0.10, action = "open_settings" },
                { id = "btn_restart", kind = "button", key = "btn_restart",            svg = "svg/btn_back.svg",     x = 0.50, y = 0.68, w = 0.30, h = 0.10, action = "restart_game" },
                { id = "btn_home",    kind = "button", key = "btn_title",              svg = "svg/icon_door.svg",    x = 0.50, y = 0.82, w = 0.30, h = 0.10, action = "go_title" },
            },
        },

        -- Pantalla 4: Ajustes (sensibilidad, audio y gráficos Vulkan)
        settings = {
            id = "settings",
            backdrop = "dim_warm",
            elements = {
                { id = "heading",     kind = "text",   key = "settings_title",         x = 0.50, y = 0.15, size = 0.044 },
                { id = "btn_audio",   kind = "toggle", key = "opt_audio",              svg_on = "svg/icon_audio_on.svg", svg_off = "svg/icon_audio_off.svg", x = 0.50, y = 0.32, w = 0.46, h = 0.11, action = "toggle_audio" },
                { id = "sld_sens",    kind = "slider", key = "opt_sensitivity",        x = 0.50, y = 0.48, w = 0.46, h = 0.10, min = 0.4, max = 2.2, action = "set_sensitivity" },
                { id = "lbl_vulkan",  kind = "text",   key = "opt_vulkan_info",        x = 0.50, y = 0.64, size = 0.026 },
                { id = "btn_back",    kind = "button", key = "btn_back",               svg = "svg/btn_back.svg",     x = 0.50, y = 0.81, w = 0.28, h = 0.10, action = "back_screen" },
            },
        },

        -- Pantalla 5: Controles móviles
        controls = {
            id = "controls",
            backdrop = "dim_warm",
            elements = {
                { id = "heading",     kind = "text",   key = "controls_title",         x = 0.50, y = 0.15, size = 0.044 },
                { id = "row_move",    kind = "text",   key = "ctrl_move",              x = 0.50, y = 0.34, size = 0.030 },
                { id = "row_look",    kind = "text",   key = "ctrl_look",              x = 0.50, y = 0.46, size = 0.030 },
                { id = "row_use",     kind = "text",   key = "ctrl_interact",          x = 0.50, y = 0.58, size = 0.030 },
                { id = "btn_back",    kind = "button", key = "btn_back",               svg = "svg/btn_back.svg",     x = 0.50, y = 0.80, w = 0.28, h = 0.10, action = "back_screen" },
            },
        },
    },
}

return Layout
