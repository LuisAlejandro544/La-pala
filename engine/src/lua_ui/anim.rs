//! Evaluador de animaciones declarativas definidas en `assets/ui/animations.lua`.
//! Permite transiciones de entrada (`fade_in`, `slide_up`, `slide_down`, `slide_left`,
//! `slide_right`, `pop_in`, `zoom_soft`), curvas de easing (`out_quad`, `out_cubic`,
//! `out_back`, `in_out_sine`, `spring_soft`), ciclos `idle` continuos y feedback de pulsación.

use std::f32::consts::PI;

/// Especificación declarativa parseada desde Lua (`animations.lua` o inline en `layout.lua`).
#[derive(Debug, Clone)]
pub struct AnimSpec {
    pub enter: String,
    pub duration: f32,
    pub delay: f32,
    pub easing: String,
    pub idle: String,
    pub idle_speed: f32,
    pub idle_amp: f32,
    pub press_scale: f32,
}

impl Default for AnimSpec {
    fn default() -> Self {
        Self {
            enter: "none".to_string(),
            duration: 0.24,
            delay: 0.0,
            easing: "out_cubic".to_string(),
            idle: "none".to_string(),
            idle_speed: 0.0,
            idle_amp: 0.0,
            press_scale: 1.0,
        }
    }
}

/// Transformación 2D final aplicada a un elemento UI en el pase Vulkan 1.1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimTransform {
    pub dx: f32,
    pub dy: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub alpha: f32,
}

impl AnimTransform {
    pub const fn identity() -> Self {
        Self {
            dx: 0.0,
            dy: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            alpha: 1.0,
        }
    }
}

/// Evalúa una curva de easing sobre `t` en `[0..1]`.
pub fn eval_easing(easing: &str, t_raw: f32) -> f32 {
    let t = t_raw.clamp(0.0, 1.0);
    match easing {
        "linear" => t,
        "out_quad" => 1.0 - (1.0 - t) * (1.0 - t),
        "out_cubic" => 1.0 - (1.0 - t).powi(3),
        "in_out_sine" => -(f32::cos(PI * t) - 1.0) * 0.5,
        "out_back" => {
            let c1 = 1.70158_f32;
            let c3 = c1 + 1.0;
            1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
        }
        "spring_soft" => {
            if t <= 0.0 {
                0.0
            } else if t >= 1.0 {
                1.0
            } else {
                1.0 - (-6.5 * t).exp() * (t * 9.5).cos()
            }
        }
        _ => 1.0 - (1.0 - t).powi(3),
    }
}

/// Calcula desplazamiento, escala y opacidad resultantes para un frame dado.
pub fn evaluate_element_anim(
    spec: Option<&AnimSpec>,
    screen_elapsed: f32,
    global_time: f32,
    is_pressed: bool,
) -> AnimTransform {
    let Some(s) = spec else {
        return if is_pressed {
            AnimTransform {
                scale_x: 0.94,
                scale_y: 0.94,
                ..AnimTransform::identity()
            }
        } else {
            AnimTransform::identity()
        };
    };

    let mut dx = 0.0_f32;
    let mut dy = 0.0_f32;
    let mut scale = 1.0_f32;
    let mut alpha = 1.0_f32;

    // 1. Transición de entrada basada en el tiempo transcurrido en la pantalla actual
    if s.enter != "none" && !s.enter.is_empty() {
        let dur = s.duration.max(0.01);
        let raw_t = ((screen_elapsed - s.delay) / dur).clamp(0.0, 1.0);
        let e = eval_easing(&s.easing, raw_t);
        let inv = 1.0 - e;
        match s.enter.as_str() {
            "fade_in" => {
                alpha *= raw_t;
            }
            "slide_up" => {
                dy += inv * 0.055;
                alpha *= raw_t.clamp(0.0, 1.0);
            }
            "slide_down" => {
                dy -= inv * 0.050;
                alpha *= raw_t.clamp(0.0, 1.0);
            }
            "slide_left" => {
                dx -= inv * 0.045;
                alpha *= raw_t.clamp(0.0, 1.0);
            }
            "slide_right" => {
                dx += inv * 0.045;
                alpha *= raw_t.clamp(0.0, 1.0);
            }
            "pop_in" => {
                scale *= 0.84 + 0.16 * e;
                alpha *= (raw_t * 1.4).clamp(0.0, 1.0);
            }
            "zoom_soft" => {
                scale *= 0.90 + 0.10 * e;
                alpha *= (raw_t * 1.25).clamp(0.0, 1.0);
            }
            _ => {}
        }
    }

    // 2. Ciclo idle continuo para elementos vivos (logo, botón jugar, alerta pala)
    if s.idle != "none" && s.idle_amp.abs() > 0.0 && s.idle_speed > 0.0 {
        let wave = (global_time * s.idle_speed).sin();
        match s.idle.as_str() {
            "pulse" | "breathe" => {
                scale *= 1.0 + wave * s.idle_amp;
            }
            "float" => {
                dy += wave * s.idle_amp;
            }
            "glow" => {
                alpha *= (0.86 + 0.14 * (0.5 + 0.5 * wave)).clamp(0.0, 1.0);
            }
            "flicker_horror" => {
                let jitter = (global_time * 31.0).sin() * (global_time * 17.3).cos();
                alpha *= (0.90 + jitter * s.idle_amp).clamp(0.35, 1.0);
            }
            _ => {}
        }
    }

    // 3. Feedback táctil inmediato al presionar con el dedo
    if is_pressed {
        let ps = s.press_scale.clamp(0.75, 1.0);
        scale *= ps;
    }

    AnimTransform {
        dx,
        dy,
        scale_x: scale.max(0.1),
        scale_y: scale.max(0.1),
        alpha: alpha.clamp(0.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_respeta_extremos_y_overshoot_en_out_back() {
        assert!((eval_easing("linear", 0.5) - 0.5).abs() < 1e-4);
        assert!((eval_easing("out_cubic", 0.0)).abs() < 1e-4);
        assert!((eval_easing("out_cubic", 1.0) - 1.0).abs() < 1e-4);
        assert!(eval_easing("out_back", 0.72) > 1.0);
        assert!((eval_easing("out_back", 1.0) - 1.0).abs() < 1e-4);
        assert!((eval_easing("spring_soft", 1.0) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn slide_up_y_delay_inician_desplazados_y_terminan_en_reposo() {
        let spec = AnimSpec {
            enter: "slide_up".to_string(),
            duration: 0.30,
            delay: 0.10,
            easing: "out_cubic".to_string(),
            idle: "none".to_string(),
            idle_speed: 0.0,
            idle_amp: 0.0,
            press_scale: 0.92,
        };
        let t0 = evaluate_element_anim(Some(&spec), 0.05, 1.0, false);
        assert!(t0.dy > 0.04);
        assert!(t0.alpha < 0.05);

        let t_end = evaluate_element_anim(Some(&spec), 0.50, 1.0, false);
        assert!(t_end.dy.abs() < 1e-4);
        assert!((t_end.alpha - 1.0).abs() < 1e-4);

        let pressed = evaluate_element_anim(Some(&spec), 0.50, 1.0, true);
        assert!((pressed.scale_x - 0.92).abs() < 1e-4);
    }

    #[test]
    fn ciclo_idle_pulse_y_float_modulan_escala_y_posicion() {
        let pulse = AnimSpec {
            idle: "pulse".to_string(),
            idle_speed: PI * 0.5,
            idle_amp: 0.05,
            ..AnimSpec::default()
        };
        let p = evaluate_element_anim(Some(&pulse), 1.0, 1.0, false);
        assert!((p.scale_x - 1.05).abs() < 1e-3);

        let flt = AnimSpec {
            idle: "float".to_string(),
            idle_speed: PI * 0.5,
            idle_amp: 0.02,
            ..AnimSpec::default()
        };
        let f = evaluate_element_anim(Some(&flt), 1.0, 1.0, false);
        assert!((f.dy - 0.02).abs() < 1e-3);
    }
}
