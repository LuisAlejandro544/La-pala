-- Definición declarativa de pantallas y controles táctiles para Lua 5.5.1.
-- El usuario navega entre 7 pantallas independientes: Inicio, Juego/HUD, Pausa,
-- Ajustes, Filtros Vulkan, Controles y Más del juego.
-- Nota: el motor Rust corrige automáticamente la proporción de cada SVG para
-- que los círculos, iconos y botones NUNCA se vean estirados en pantallas anchas.

global Layout = {
    screens = {
        -- Pantalla 1: Inicio principal sobre el cuarto gamer a las 3:33 AM
        title = {
            id = "title",
            backdrop = "dim_horror",
            elements = {
                { id = "logo",        kind = "svg",    asset = "svg/logo_pala.svg",    x = 0.50, y = 0.27, w = 0.42, h = 0.34, keep_aspect = true },
                { id = "subtitle",    kind = "text",   key = "title_tagline",          x = 0.50, y = 0.49, size = 0.030 },
                { id = "btn_play",    kind = "button", key = "btn_play",               svg = "svg/btn_play.svg",     x = 0.50, y = 0.64, w = 0.30, h = 0.115, action = "start_game", keep_aspect = true },
                { id = "btn_opts",    kind = "button", key = "btn_settings",           svg = "svg/btn_settings.svg", x = 0.24, y = 0.81, w = 0.23, h = 0.102, action = "open_settings", keep_aspect = true },
                { id = "btn_ctrl",    kind = "button", key = "btn_controls",           svg = "svg/btn_controls.svg", x = 0.50, y = 0.81, w = 0.23, h = 0.102, action = "open_controls", keep_aspect = true },
                { id = "btn_more",    kind = "button", key = "btn_more",               svg = "svg/btn_settings.svg", x = 0.76, y = 0.81, w = 0.23, h = 0.102, action = "open_more", keep_aspect = true },
            },
        },

        -- Pantalla 2: HUD durante la partida 3D (linterna, correr, barra de energía y finales)
        hud = {
            id = "hud",
            backdrop = "none",
            elements = {
                { id = "obj_panel",      kind = "panel",  x = 0.025, y = 0.032, w = 0.48, h = 0.118 },
                { id = "obj_icon",       kind = "svg",    asset = "svg/icon_box.svg",     x = 0.056, y = 0.091, w = 0.058, h = 0.076, keep_aspect = true },
                { id = "obj_text",       kind = "text",   bind = "objective",             x = 0.092, y = 0.091, size = 0.028, align = "left" },
                { id = "stamina_bg",     kind = "panel",  x = 0.025, y = 0.165, w = 0.30, h = 0.026, visible_if = "show_stamina" },
                { id = "stamina_fill",   kind = "panel",  x = 0.029, y = 0.170, w = 0.292, h = 0.016, visible_if = "show_stamina" },
                { id = "btn_flash",      kind = "button", key = "btn_flashlight",         svg = "svg/btn_flashlight.svg", svg_on = "svg/btn_flashlight.svg", svg_off = "svg/btn_flashlight_off.svg", x = 0.74, y = 0.69, w = 0.11, h = 0.14, action = "toggle_flashlight", visible_if = "flashlight_available", keep_aspect = true },
                { id = "btn_run",        kind = "button", key = "btn_run",                svg = "svg/btn_run.svg", svg_on = "svg/btn_run_active.svg", svg_off = "svg/btn_run.svg", x = 0.88, y = 0.45, w = 0.11, h = 0.14, action = "hold_run", visible_if = "can_run", keep_aspect = true },
                { id = "btn_pause",      kind = "button", svg = "svg/btn_pause.svg",      x = 0.945, y = 0.088, w = 0.075, h = 0.10, action = "open_pause", keep_aspect = true },
                { id = "crosshair",      kind = "svg",    asset = "svg/crosshair.svg",    x = 0.50, y = 0.50, w = 0.038, h = 0.044, visible_if = "not_ending", keep_aspect = true },
                { id = "prompt_bg",      kind = "panel",  x = 0.38, y = 0.535, w = 0.24, h = 0.052, visible_if = "can_interact" },
                { id = "prompt_text",    kind = "text",   bind = "prompt_name",           x = 0.50, y = 0.561, size = 0.025, visible_if = "can_interact" },
                { id = "joy_base",       kind = "svg",    asset = "svg/joystick_base.svg",x = 0.13, y = 0.74, w = 0.22, h = 0.27, visible_if = "not_ending", keep_aspect = true },
                { id = "joy_knob",       kind = "svg",    asset = "svg/joystick_knob.svg",x = 0.13, y = 0.74, w = 0.095, h = 0.115, visible_if = "not_ending", keep_aspect = true },
                { id = "btn_use",        kind = "button", key = "btn_interact",           svg = "svg/btn_interact.svg", x = 0.88, y = 0.71, w = 0.15, h = 0.185, action = "interact", visible_if = "can_interact", keep_aspect = true },
                { id = "carry_badge",    kind = "svg",    asset = "svg/icon_box.svg",     x = 0.87, y = 0.25, w = 0.07, h = 0.09, visible_if = "carrying_box", keep_aspect = true },
                { id = "alert_badge",    kind = "svg",    asset = "svg/icon_spade_alert.svg", x = 0.50, y = 0.23, w = 0.28, h = 0.18, visible_if = "spade_shock", keep_aspect = true },
                { id = "subtitle_box",   kind = "panel",  x = 0.21, y = 0.805, w = 0.58, h = 0.155, visible_if = "has_dialogue" },
                { id = "subtitle_txt",   kind = "text",   bind = "dialogue",              x = 0.50, y = 0.882, size = 0.032, visible_if = "has_dialogue" },
                { id = "ending_box",     kind = "panel",  x = 0.20, y = 0.22, w = 0.60, h = 0.52, visible_if = "is_ending" },
                { id = "ending_title",   kind = "text",   bind = "ending_title",          x = 0.50, y = 0.34, size = 0.048, visible_if = "is_ending" },
                { id = "ending_desc",    kind = "text",   bind = "ending_desc",           x = 0.50, y = 0.47, size = 0.030, visible_if = "is_ending" },
                { id = "ending_restart", kind = "button", key = "btn_restart",            svg = "svg/btn_play.svg", x = 0.50, y = 0.63, w = 0.30, h = 0.105, action = "restart_game", visible_if = "is_ending", keep_aspect = true },
            },
        },

        -- Pantalla 3: Pausa
        pause = {
            id = "pause",
            backdrop = "dim_dark",
            elements = {
                { id = "heading",     kind = "text",   key = "pause_title",            x = 0.50, y = 0.18, size = 0.044 },
                { id = "btn_resume",  kind = "button", key = "btn_resume",             svg = "svg/btn_play.svg",     x = 0.50, y = 0.35, w = 0.30, h = 0.105, action = "resume_game", keep_aspect = true },
                { id = "btn_opts",    kind = "button", key = "btn_settings",           svg = "svg/btn_settings.svg", x = 0.50, y = 0.50, w = 0.30, h = 0.105, action = "open_settings", keep_aspect = true },
                { id = "btn_restart", kind = "button", key = "btn_restart",            svg = "svg/btn_back.svg",     x = 0.50, y = 0.65, w = 0.30, h = 0.105, action = "restart_game", keep_aspect = true },
                { id = "btn_home",    kind = "button", key = "btn_title",              svg = "svg/btn_back.svg",     x = 0.50, y = 0.80, w = 0.30, h = 0.105, action = "go_title", keep_aspect = true },
            },
        },

        -- Pantalla 4: Ajustes (audio, volumen, sensibilidad, calidad gráfica PATATA..MAX y acceso a filtros)
        settings = {
            id = "settings",
            backdrop = "dim_horror",
            elements = {
                { id = "heading",     kind = "text",   key = "settings_title",         x = 0.50, y = 0.09, size = 0.040 },
                { id = "btn_audio",   kind = "toggle", key = "opt_audio",              svg_on = "svg/icon_audio_on.svg", svg_off = "svg/icon_audio_off.svg", x = 0.29, y = 0.22, w = 0.40, h = 0.105, action = "toggle_audio" },
                { id = "sld_vol",     kind = "slider", key = "opt_volume",             x = 0.71, y = 0.22, w = 0.40, h = 0.105, min = 0.0, max = 1.0, action = "set_volume" },
                { id = "sld_sens",    kind = "slider", key = "opt_sensitivity",        x = 0.29, y = 0.35, w = 0.40, h = 0.105, min = 0.4, max = 2.2, action = "set_sensitivity" },
                { id = "sld_fov",     kind = "slider", key = "opt_fov",                x = 0.71, y = 0.35, w = 0.40, h = 0.105, min = 60.0, max = 120.0, action = "set_fov" },
                { id = "btn_quality", kind = "toggle", key = "opt_quality",            x = 0.29, y = 0.49, w = 0.40, h = 0.105, action = "cycle_quality" },
                { id = "btn_fps",     kind = "toggle", key = "opt_fps",                x = 0.71, y = 0.49, w = 0.40, h = 0.105, action = "cycle_fps" },
                { id = "lbl_qhint",   kind = "text",   key = "opt_quality_hint",       x = 0.50, y = 0.59, size = 0.026 },
                { id = "btn_filters", kind = "button", key = "btn_filters",            svg = "svg/btn_settings.svg", x = 0.50, y = 0.69, w = 0.34, h = 0.10, action = "open_filters", keep_aspect = true },
                { id = "lbl_vulkan",  kind = "text",   key = "opt_vulkan_info",        x = 0.50, y = 0.79, size = 0.025 },
                { id = "btn_back",    kind = "button", key = "btn_back",               svg = "svg/btn_back.svg",     x = 0.50, y = 0.90, w = 0.26, h = 0.095, action = "back_screen", keep_aspect = true },
            },
        },

        -- Pantalla 5: Filtros Vulkan 1.1 (filtro predeterminado fijo + 4 filtros extra activables)
        filters = {
            id = "filters",
            backdrop = "dim_dark",
            elements = {
                { id = "heading",     kind = "text",   key = "filters_title",          x = 0.50, y = 0.11, size = 0.040 },
                { id = "lbl_fixed",   kind = "toggle", key = "opt_filter_default",     x = 0.50, y = 0.25, w = 0.66, h = 0.105, action = "noop_locked" },
                { id = "flt_vhs",     kind = "toggle", key = "opt_filter_vhs",         x = 0.29, y = 0.44, w = 0.40, h = 0.115, action = "toggle_filter_vhs" },
                { id = "flt_bloom",   kind = "toggle", key = "opt_filter_bloom",       x = 0.71, y = 0.44, w = 0.40, h = 0.115, action = "toggle_filter_bloom" },
                { id = "flt_nv",      kind = "toggle", key = "opt_filter_nv",          x = 0.29, y = 0.62, w = 0.40, h = 0.115, action = "toggle_filter_nv" },
                { id = "flt_cine",    kind = "toggle", key = "opt_filter_cine",        x = 0.71, y = 0.62, w = 0.40, h = 0.115, action = "toggle_filter_cine" },
                { id = "lbl_vulkan",  kind = "text",   key = "opt_vulkan_info",        x = 0.50, y = 0.76, size = 0.028 },
                { id = "btn_back",    kind = "button", key = "btn_back",               svg = "svg/btn_back.svg",     x = 0.50, y = 0.89, w = 0.26, h = 0.10, action = "open_settings", keep_aspect = true },
            },
        },

        -- Pantalla 6: Controles móviles
        controls = {
            id = "controls",
            backdrop = "dim_horror",
            elements = {
                { id = "heading",     kind = "text",   key = "controls_title",         x = 0.50, y = 0.14, size = 0.042 },
                { id = "row_move",    kind = "text",   key = "ctrl_move",              x = 0.50, y = 0.28, size = 0.029 },
                { id = "row_look",    kind = "text",   key = "ctrl_look",              x = 0.50, y = 0.39, size = 0.029 },
                { id = "row_use",     kind = "text",   key = "ctrl_interact",          x = 0.50, y = 0.50, size = 0.029 },
                { id = "row_flash",   kind = "text",   key = "ctrl_flash",             x = 0.50, y = 0.61, size = 0.029 },
                { id = "row_run",     kind = "text",   key = "ctrl_run",               x = 0.50, y = 0.72, size = 0.029 },
                { id = "btn_back",    kind = "button", key = "btn_back",               svg = "svg/btn_back.svg",     x = 0.50, y = 0.87, w = 0.26, h = 0.10, action = "back_screen", keep_aspect = true },
            },
        },

        -- Pantalla 7: Más del juego (estado v1.0, próximas novedades y derechos reservados)
        more = {
            id = "more",
            backdrop = "dim_dark",
            elements = {
                { id = "more_panel",   kind = "panel",  x = 0.12, y = 0.11, w = 0.76, h = 0.67 },
                { id = "heading",      kind = "text",   key = "more_title",             x = 0.50, y = 0.19, size = 0.042 },
                { id = "more_version", kind = "text",   key = "more_version",           x = 0.50, y = 0.29, size = 0.032 },
                { id = "more_body",    kind = "text",   key = "more_body",              x = 0.50, y = 0.45, size = 0.029 },
                { id = "more_roadmap", kind = "text",   key = "more_roadmap",           x = 0.50, y = 0.60, size = 0.026 },
                { id = "more_license", kind = "text",   key = "more_license",           x = 0.50, y = 0.71, size = 0.024 },
                { id = "btn_back",     kind = "button", key = "btn_back",               svg = "svg/btn_back.svg",     x = 0.50, y = 0.88, w = 0.26, h = 0.10, action = "back_screen", keep_aspect = true },
            },
        },
    },
}

return Layout
