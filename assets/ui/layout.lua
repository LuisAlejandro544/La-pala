-- Definición declarativa y responsiva de pantallas para Lua 5.5.1.
-- Arquitectura comercial:
--   * Sistema de anclajes (`anchor`, `offset_x`, `offset_y`) + márgenes seguros (notch/gestos).
--   * Contenedores Flexbox (`kind = "container"`, `flex_direction`, `justify`, `align_items`, `gap`, `padding`).
--   * Paneles SVG 2 de 9-slice (`nine_slice`) con degradados y sombras suaves (`shadow = true`).
--   * Jerarquía tipográfica multi-peso (`font_weight = "title" | "button" | "normal" | "small"`).
--   * Animaciones declarativas (`anim = "<preset>"` definido en `animations.lua`).
-- El motor Rust (`layout_solver.rs`) calcula la misma geometría para render Vulkan 1.1 y toque táctil.

global Layout = {
    screens = {
        -- Pantalla 0: Carga inicial y transición previa a cada partida (evita congelar el splash screen)
        loading = {
            id = "loading",
            backdrop = "dim_dark",
            elements = {
                { id = "logo",           kind = "svg",   anchor = "center", offset_x = 0.0, offset_y = -0.21, w = 0.34, h = 0.24, asset = "svg/logo_pala.svg", keep_aspect = true, shadow = true, anim = "hero_logo", font_weight = "title" },
                { id = "loading_title",  kind = "text",  anchor = "center", offset_x = 0.0, offset_y = -0.02, w = 0.72, h = 0.068, bind = "loading_title", size = 0.042, font_weight = "title" },
                { id = "loading_status", kind = "text",  anchor = "center", offset_x = 0.0, offset_y =  0.06, w = 0.74, h = 0.048, bind = "loading_status", size = 0.028, font_weight = "normal" },
                { id = "loading_bg",     kind = "panel", anchor = "center", offset_x = 0.0, offset_y =  0.14, w = 0.58, h = 0.040, nine_slice = "steel", shadow = true },
                { id = "loading_fill",   kind = "panel", anchor = "center", offset_x = 0.0, offset_y =  0.14, w = 0.564, h = 0.022 },
                { id = "loading_pct",    kind = "text",  anchor = "center", offset_x = 0.0, offset_y =  0.21, w = 0.28, h = 0.046, bind = "loading_pct", size = 0.032, font_weight = "button" },
                { id = "loading_tip",    kind = "text",  anchor = "center", offset_x = 0.0, offset_y =  0.30, w = 0.78, h = 0.064, bind = "loading_tip", size = 0.025, font_weight = "small" },
            },
        },

        -- Pantalla 1: Inicio principal sobre el cuarto gamer a las 3:33 AM
        title = {
            id = "title",
            backdrop = "dim_horror",
            elements = {
                {
                    id = "title_root",
                    kind = "container",
                    anchor = "center",
                    w = 0.86,
                    h = 0.88,
                    flex_direction = "column",
                    justify = "center",
                    align_items = "center",
                    gap = 0.032,
                    children = {
                        { id = "logo",     kind = "svg",    asset = "svg/logo_pala.svg", w = 0.44, h = 0.34, keep_aspect = true, shadow = true, anim = "hero_logo", font_weight = "title" },
                        { id = "subtitle", kind = "text",   key = "title_tagline",       w = 0.80, h = 0.068, size = 0.032, font_weight = "normal", anim = "text_soft" },
                        { id = "btn_play", kind = "button", key = "btn_play",            svg = "svg/btn_play.svg", w = 0.32, h = 0.125, action = "start_game", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_primary" },
                        {
                            id = "title_actions_row",
                            kind = "container",
                            w = 0.82,
                            h = 0.115,
                            flex_direction = "row",
                            justify = "center",
                            align_items = "center",
                            gap = 0.030,
                            children = {
                                { id = "btn_opts", kind = "button", key = "btn_settings", svg = "svg/btn_settings.svg", w = 0.25, h = 0.108, action = "open_settings", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                                { id = "btn_ctrl", kind = "button", key = "btn_controls", svg = "svg/btn_controls.svg", w = 0.25, h = 0.108, action = "open_controls", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                                { id = "btn_more", kind = "button", key = "btn_more",     svg = "svg/btn_settings.svg", w = 0.25, h = 0.108, action = "open_more",     keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                            },
                        },
                    },
                },
            },
        },

        -- Pantalla 2: HUD durante la partida 3D (anclado a esquinas seguras para cualquier relación de aspecto)
        hud = {
            id = "hud",
            backdrop = "none",
            elements = {
                -- Objetivo flotante sin cuadro de fondo (arriba-izquierda con sombra legible)
                { id = "obj_icon",       kind = "svg",    anchor = "top_left",     offset_x = 0.014, offset_y = 0.024, w = 0.056, h = 0.074, asset = "svg/icon_box.svg", keep_aspect = true, shadow = true, anim = "hud_badge" },
                { id = "obj_text",       kind = "text",   anchor = "top_left",     offset_x = 0.078, offset_y = 0.014, w = 0.400, h = 0.094, bind = "objective", size = 0.029, align = "left", font_weight = "normal", anim = "hud_badge" },

                -- Barra de energía (debajo de la tarjeta de objetivo)
                { id = "stamina_bg",     kind = "panel",  anchor = "top_left",     offset_x = 0.004, offset_y = 0.136, w = 0.30, h = 0.028, nine_slice = "steel", shadow = true, visible_if = "show_stamina" },
                { id = "stamina_fill",   kind = "panel",  anchor = "top_left",     offset_x = 0.008, offset_y = 0.142, w = 0.292, h = 0.016, visible_if = "show_stamina" },

                -- Barra de Ganas de chambear (0% -> 100%, solo tras entrar a Carnicería Chapala)
                { id = "work_label",     kind = "text",   anchor = "top_left",     offset_x = 0.006, offset_y = 0.172, w = 0.32, h = 0.036, bind = "work_label", size = 0.023, align = "left", font_weight = "small", visible_if = "show_work_meter" },
                { id = "work_bg",        kind = "panel",  anchor = "top_left",     offset_x = 0.004, offset_y = 0.210, w = 0.30, h = 0.028, nine_slice = "steel", shadow = true, visible_if = "show_work_meter" },
                { id = "work_fill",      kind = "panel",  anchor = "top_left",     offset_x = 0.008, offset_y = 0.216, w = 0.292, h = 0.016, visible_if = "show_work_meter" },

                -- Botón de pausa (anclado arriba-derecha) e insignia de caja cargada
                { id = "btn_pause",      kind = "button", anchor = "top_right",    offset_x = -0.006, offset_y = 0.008, w = 0.075, h = 0.102, svg = "svg/btn_pause.svg", action = "open_pause", keep_aspect = true, shadow = true, anim = "hud_action" },
                { id = "carry_badge",    kind = "svg",    anchor = "top_right",    offset_x = -0.020, offset_y = 0.132, w = 0.068, h = 0.088, asset = "svg/icon_box.svg", visible_if = "carrying_box", keep_aspect = true, shadow = true, anim = "hud_action_pulse" },

                -- Retícula y prompt de interacción flotante sin cuadro (anclados al centro)
                { id = "crosshair",      kind = "svg",    anchor = "center",       offset_x = 0.0,   offset_y = 0.0,   w = 0.038, h = 0.044, asset = "svg/crosshair.svg", visible_if = "not_ending", keep_aspect = true },
                { id = "prompt_text",    kind = "text",   anchor = "center",       offset_x = 0.0,   offset_y = 0.068, w = 0.280, h = 0.048, bind = "prompt_name", size = 0.028, font_weight = "button", visible_if = "can_interact" },

                -- Alerta dramática de la pala
                { id = "alert_badge",    kind = "svg",    anchor = "top_center",   offset_x = 0.0,   offset_y = 0.115, w = 0.28,  h = 0.18, asset = "svg/icon_spade_alert.svg", visible_if = "spade_shock", keep_aspect = true, shadow = true, anim = "alert_spade" },

                -- Joystick táctil (anclado abajo-izquierda; el motor centra joy_knob sobre joy_base)
                { id = "joy_base",       kind = "svg",    anchor = "bottom_left",  offset_x = 0.012, offset_y = -0.020, w = 0.155, h = 0.26, asset = "svg/joystick_base.svg", visible_if = "not_ending", keep_aspect = true },
                { id = "joy_knob",       kind = "svg",    anchor = "bottom_left",  offset_x = 0.012, offset_y = -0.020, w = 0.095, h = 0.115, asset = "svg/joystick_knob.svg", visible_if = "not_ending", keep_aspect = true },

                -- Controles de acción derechos (anclados abajo-derecha)
                { id = "btn_run",        kind = "button", anchor = "bottom_right", offset_x = -0.020, offset_y = -0.340, w = 0.110, h = 0.140, key = "btn_run",        svg = "svg/btn_run.svg", svg_on = "svg/btn_run_active.svg", svg_off = "svg/btn_run.svg", action = "hold_run", visible_if = "can_run", keep_aspect = true, shadow = true, font_weight = "small", anim = "hud_action" },
                { id = "btn_flash",      kind = "button", anchor = "bottom_right", offset_x = -0.155, offset_y = -0.095, w = 0.110, h = 0.140, key = "btn_flashlight", svg = "svg/btn_flashlight.svg", svg_on = "svg/btn_flashlight.svg", svg_off = "svg/btn_flashlight_off.svg", action = "toggle_flashlight", visible_if = "flashlight_available", keep_aspect = true, shadow = true, font_weight = "small", anim = "hud_action" },
                { id = "btn_use",        kind = "button", anchor = "bottom_right", offset_x = -0.015, offset_y = -0.075, w = 0.145, h = 0.180, key = "btn_interact",   svg = "svg/btn_interact.svg", action = "interact", visible_if = "can_interact", keep_aspect = true, shadow = true, font_weight = "button", anim = "hud_action_pulse" },

                -- Subtítulos / diálogos flotantes sin cuadro de fondo (abajo-centro con sombra legible)
                { id = "subtitle_txt",   kind = "text",   anchor = "bottom_center", offset_x = 0.0, offset_y = -0.030, w = 0.56, h = 0.132, bind = "dialogue", size = 0.033, font_weight = "normal", visible_if = "has_dialogue" },

                -- Tarjeta modal de Final / Game Over (centrada con Flexbox interno)
                {
                    id = "ending_box",
                    kind = "container",
                    anchor = "center",
                    w = 0.62,
                    h = 0.56,
                    nine_slice = "danger",
                    shadow = true,
                    visible_if = "is_ending",
                    flex_direction = "column",
                    justify = "space_evenly",
                    align_items = "center",
                    padding = { 0.04, 0.045, 0.04, 0.045 },
                    gap = 0.022,
                    anim = "panel_card",
                    children = {
                        { id = "ending_title",   kind = "text",   bind = "ending_title", w = 0.54, h = 0.11, size = 0.050, font_weight = "title", visible_if = "is_ending" },
                        { id = "ending_desc",    kind = "text",   bind = "ending_desc",  w = 0.54, h = 0.15, size = 0.032, font_weight = "normal", visible_if = "is_ending" },
                        { id = "ending_restart", kind = "button", key = "btn_restart",   svg = "svg/btn_play.svg", w = 0.31, h = 0.118, action = "restart_game", keep_aspect = true, shadow = true, font_weight = "button", visible_if = "is_ending", anim = "button_primary" },
                    },
                },
            },
        },

        -- Pantalla 3: Pausa (columna Flexbox centrada dentro de tarjeta 9-slice)
        pause = {
            id = "pause",
            backdrop = "dim_dark",
            elements = {
                {
                    id = "pause_card",
                    kind = "container",
                    anchor = "center",
                    w = 0.44,
                    h = 0.80,
                    nine_slice = "kraft",
                    shadow = true,
                    flex_direction = "column",
                    justify = "center",
                    align_items = "center",
                    padding = { 0.035, 0.04, 0.035, 0.04 },
                    gap = 0.026,
                    anim = "panel_card",
                    children = {
                        { id = "heading",     kind = "text",   key = "pause_title", w = 0.36, h = 0.088, size = 0.046, font_weight = "title", anim = "screen_title" },
                        { id = "btn_resume",  kind = "button", key = "btn_resume",  svg = "svg/btn_play.svg",     w = 0.31, h = 0.112, action = "resume_game",  keep_aspect = true, shadow = true, font_weight = "button", anim = "button_primary" },
                        { id = "btn_opts",    kind = "button", key = "btn_settings",svg = "svg/btn_settings.svg", w = 0.31, h = 0.112, action = "open_settings",keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                        { id = "btn_restart", kind = "button", key = "btn_restart", svg = "svg/btn_back.svg",     w = 0.31, h = 0.112, action = "restart_game", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                        { id = "btn_home",    kind = "button", key = "btn_title",   svg = "svg/btn_back.svg",     w = 0.31, h = 0.112, action = "go_title",     keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                    },
                },
            },
        },

        -- Pantalla 4: Ajustes (cuadrícula Flexbox 2 columnas con tarjetas 9-slice)
        settings = {
            id = "settings",
            backdrop = "dim_horror",
            elements = {
                {
                    id = "settings_root",
                    kind = "container",
                    anchor = "center",
                    w = 0.90,
                    h = 0.92,
                    nine_slice = "dark",
                    shadow = true,
                    flex_direction = "column",
                    justify = "space_between",
                    align_items = "center",
                    padding = { 0.035, 0.030, 0.035, 0.028 },
                    gap = 0.016,
                    anim = "panel_card",
                    children = {
                        { id = "heading", kind = "text", key = "settings_title", w = 0.72, h = 0.074, size = 0.042, font_weight = "title", anim = "screen_title" },
                        {
                            id = "settings_row_1",
                            kind = "container",
                            w = 0.82,
                            h = 0.106,
                            flex_direction = "row",
                            justify = "center",
                            align_items = "center",
                            gap = 0.028,
                            children = {
                                { id = "btn_audio", kind = "toggle", key = "opt_audio",  svg_on = "svg/icon_audio_on.svg", svg_off = "svg/icon_audio_off.svg", w = 0.39, h = 0.102, action = "toggle_audio", shadow = true, font_weight = "button", anim = "control_row" },
                                { id = "sld_vol",   kind = "slider", key = "opt_volume", w = 0.39, h = 0.102, min = 0.0, max = 1.0, action = "set_volume", nine_slice = "steel", shadow = true, font_weight = "normal", anim = "control_row" },
                            },
                        },
                        {
                            id = "settings_row_2",
                            kind = "container",
                            w = 0.82,
                            h = 0.106,
                            flex_direction = "row",
                            justify = "center",
                            align_items = "center",
                            gap = 0.028,
                            children = {
                                { id = "sld_sens", kind = "slider", key = "opt_sensitivity", w = 0.39, h = 0.102, min = 0.4, max = 2.2, action = "set_sensitivity", nine_slice = "steel", shadow = true, font_weight = "normal", anim = "control_row" },
                                { id = "sld_fov",  kind = "slider", key = "opt_fov",         w = 0.39, h = 0.102, min = 60.0, max = 120.0, action = "set_fov", nine_slice = "steel", shadow = true, font_weight = "normal", anim = "control_row" },
                            },
                        },
                        {
                            id = "settings_row_3",
                            kind = "container",
                            w = 0.82,
                            h = 0.106,
                            flex_direction = "row",
                            justify = "center",
                            align_items = "center",
                            gap = 0.028,
                            children = {
                                { id = "btn_quality", kind = "toggle", key = "opt_quality", w = 0.39, h = 0.102, action = "cycle_quality", shadow = true, font_weight = "button", anim = "control_row" },
                                { id = "btn_fps",     kind = "toggle", key = "opt_fps",     w = 0.39, h = 0.102, action = "cycle_fps",     shadow = true, font_weight = "button", anim = "control_row" },
                            },
                        },
                        { id = "lbl_qhint",   kind = "text",   key = "opt_quality_hint", w = 0.80, h = 0.044, size = 0.024, font_weight = "small", anim = "text_soft" },
                        { id = "btn_filters", kind = "button", key = "btn_filters", svg = "svg/btn_settings.svg", w = 0.35, h = 0.098, action = "open_filters", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                        { id = "lbl_vulkan",  kind = "text",   key = "opt_vulkan_info",  w = 0.78, h = 0.040, size = 0.023, font_weight = "small", anim = "text_soft" },
                        { id = "btn_back",    kind = "button", key = "btn_back",    svg = "svg/btn_back.svg",     w = 0.27, h = 0.092, action = "back_screen",  keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                    },
                },
            },
        },

        -- Pantalla 5: Filtros Vulkan 1.1 (tarjeta Flexbox con toggles 9-slice)
        filters = {
            id = "filters",
            backdrop = "dim_dark",
            elements = {
                {
                    id = "filters_root",
                    kind = "container",
                    anchor = "center",
                    w = 0.88,
                    h = 0.88,
                    nine_slice = "dark",
                    shadow = true,
                    flex_direction = "column",
                    justify = "space_between",
                    align_items = "center",
                    padding = { 0.04, 0.036, 0.04, 0.032 },
                    gap = 0.022,
                    anim = "panel_card",
                    children = {
                        { id = "heading",   kind = "text",   key = "filters_title",      w = 0.74, h = 0.080, size = 0.042, font_weight = "title", anim = "screen_title" },
                        { id = "lbl_fixed", kind = "toggle", key = "opt_filter_default", w = 0.68, h = 0.105, action = "noop_locked", shadow = true, font_weight = "button", anim = "control_row" },
                        {
                            id = "filters_row_1",
                            kind = "container",
                            w = 0.80,
                            h = 0.118,
                            flex_direction = "row",
                            justify = "center",
                            align_items = "center",
                            gap = 0.028,
                            children = {
                                { id = "flt_vhs",   kind = "toggle", key = "opt_filter_vhs",   w = 0.38, h = 0.112, action = "toggle_filter_vhs",   shadow = true, font_weight = "button", anim = "control_row" },
                                { id = "flt_bloom", kind = "toggle", key = "opt_filter_bloom", w = 0.38, h = 0.112, action = "toggle_filter_bloom", shadow = true, font_weight = "button", anim = "control_row" },
                            },
                        },
                        {
                            id = "filters_row_2",
                            kind = "container",
                            w = 0.80,
                            h = 0.118,
                            flex_direction = "row",
                            justify = "center",
                            align_items = "center",
                            gap = 0.028,
                            children = {
                                { id = "flt_nv",   kind = "toggle", key = "opt_filter_nv",   w = 0.38, h = 0.112, action = "toggle_filter_nv",   shadow = true, font_weight = "button", anim = "control_row" },
                                { id = "flt_cine", kind = "toggle", key = "opt_filter_cine", w = 0.38, h = 0.112, action = "toggle_filter_cine", shadow = true, font_weight = "button", anim = "control_row" },
                            },
                        },
                        { id = "lbl_vulkan", kind = "text",   key = "opt_vulkan_info", w = 0.74, h = 0.044, size = 0.025, font_weight = "small", anim = "text_soft" },
                        { id = "btn_back",   kind = "button", key = "btn_back", svg = "svg/btn_back.svg", w = 0.27, h = 0.098, action = "open_settings", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                    },
                },
            },
        },

        -- Pantalla 6: Controles móviles (columna Flexbox limpia con tarjeta kraft 9-slice)
        controls = {
            id = "controls",
            backdrop = "dim_horror",
            elements = {
                {
                    id = "controls_card",
                    kind = "container",
                    anchor = "center",
                    w = 0.78,
                    h = 0.86,
                    nine_slice = "kraft",
                    shadow = true,
                    flex_direction = "column",
                    justify = "space_between",
                    align_items = "center",
                    padding = { 0.045, 0.036, 0.045, 0.032 },
                    gap = 0.018,
                    anim = "panel_card",
                    children = {
                        { id = "heading",   kind = "text",   key = "controls_title", w = 0.68, h = 0.082, size = 0.044, font_weight = "title", anim = "screen_title" },
                        { id = "row_move",  kind = "text",   key = "ctrl_move",      w = 0.68, h = 0.068, size = 0.029, font_weight = "normal", anim = "text_soft" },
                        { id = "row_look",  kind = "text",   key = "ctrl_look",      w = 0.68, h = 0.068, size = 0.029, font_weight = "normal", anim = "text_soft" },
                        { id = "row_use",   kind = "text",   key = "ctrl_interact",  w = 0.68, h = 0.068, size = 0.029, font_weight = "normal", anim = "text_soft" },
                        { id = "row_flash", kind = "text",   key = "ctrl_flash",     w = 0.68, h = 0.068, size = 0.029, font_weight = "normal", anim = "text_soft" },
                        { id = "row_run",   kind = "text",   key = "ctrl_run",       w = 0.68, h = 0.068, size = 0.029, font_weight = "normal", anim = "text_soft" },
                        { id = "btn_back",  kind = "button", key = "btn_back",       svg = "svg/btn_back.svg", w = 0.27, h = 0.100, action = "back_screen", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                    },
                },
            },
        },

        -- Pantalla 7: Más del juego (estado v1.0, próximas novedades y derechos reservados)
        more = {
            id = "more",
            backdrop = "dim_dark",
            elements = {
                {
                    id = "more_panel",
                    kind = "container",
                    anchor = "center",
                    w = 0.78,
                    h = 0.84,
                    nine_slice = "kraft",
                    shadow = true,
                    flex_direction = "column",
                    justify = "space_between",
                    align_items = "center",
                    padding = { 0.045, 0.036, 0.045, 0.032 },
                    gap = 0.018,
                    anim = "panel_card",
                    children = {
                        { id = "heading",      kind = "text",   key = "more_title",   w = 0.68, h = 0.082, size = 0.044, font_weight = "title", anim = "screen_title" },
                        { id = "more_version", kind = "text",   key = "more_version", w = 0.64, h = 0.060, size = 0.032, font_weight = "button", anim = "text_soft" },
                        { id = "more_body",    kind = "text",   key = "more_body",    w = 0.68, h = 0.165, size = 0.029, font_weight = "normal", anim = "text_soft" },
                        { id = "more_roadmap", kind = "text",   key = "more_roadmap", w = 0.68, h = 0.115, size = 0.026, font_weight = "small", anim = "text_soft" },
                        { id = "more_license", kind = "text",   key = "more_license", w = 0.66, h = 0.060, size = 0.024, font_weight = "small", anim = "text_soft" },
                        { id = "btn_back",     kind = "button", key = "btn_back",     svg = "svg/btn_back.svg", w = 0.27, h = 0.098, action = "back_screen", keep_aspect = true, shadow = true, font_weight = "button", anim = "button_secondary" },
                    },
                },
            },
        },
    },
}

return Layout
