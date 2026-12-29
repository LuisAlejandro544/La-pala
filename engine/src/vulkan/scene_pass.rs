//! Matemáticas de cámara (incl. cinemática de tropiezo y jumpscare), frustum culling,
//! matrices Vulkan y empaquetado dinámico de hasta 12 luces (casa + ciudad nocturna).

#[cfg(target_os = "android")]
use crate::game::{tick, GameSimulation, ScreenId, StoryStage};
#[cfg(target_os = "android")]
use glam::{Mat4, Vec3, Vec4};

/// Descarta objetos claramente detrás de la cámara y lejanos para ahorrar draw calls/vértices.
#[cfg(target_os = "android")]
pub(crate) fn in_front_or_close(eye: Vec3, forward: Vec3, pos: Vec3, radius: f32) -> bool {
    let to_obj = pos - eye;
    let dist_sq = to_obj.length_squared();
    if dist_sq <= radius * radius {
        return true;
    }
    to_obj.dot(forward) > -radius
}

/// Evalúa con exactitud en clip-space homogéneo Vulkan (`z in [0..1]`) si una AABB local
/// transformada por `model` interseca el frustum `view_proj`. Inmune a inversión Y o cruce near.
pub fn is_aabb_visible(
    view_proj: glam::Mat4,
    bounds: &crate::game::physics::Aabb,
    model: glam::Mat4,
    pad: f32,
) -> bool {
    let mvp = view_proj * model;
    let bmin = glam::Vec3::new(bounds.min[0] - pad, bounds.min[1] - pad, bounds.min[2] - pad);
    let bmax = glam::Vec3::new(bounds.max[0] + pad, bounds.max[1] + pad, bounds.max[2] + pad);

    let mut out_left = true;
    let mut out_right = true;
    let mut out_bottom = true;
    let mut out_top = true;
    let mut out_near = true;
    let mut out_far = true;

    for i in 0..8 {
        let x = if (i & 1) == 0 { bmin.x } else { bmax.x };
        let y = if (i & 2) == 0 { bmin.y } else { bmax.y };
        let z = if (i & 4) == 0 { bmin.z } else { bmax.z };
        let c = mvp * glam::Vec4::new(x, y, z, 1.0);
        if c.x >= -c.w { out_left = false; }
        if c.x <=  c.w { out_right = false; }
        if c.y >= -c.w { out_bottom = false; }
        if c.y <=  c.w { out_top = false; }
        if c.z >=  0.0 { out_near = false; }
        if c.z <=  c.w { out_far = false; }
    }

    !(out_left || out_right || out_bottom || out_top || out_near || out_far)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::physics::Aabb;
    use glam::{Mat4, Vec4};

    fn test_persp_vk(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> Mat4 {
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let nf = 1.0 / (z_near - z_far);
        Mat4::from_cols(
            Vec4::new(f / aspect, 0.0, 0.0, 0.0),
            Vec4::new(0.0, -f, 0.0, 0.0),
            Vec4::new(0.0, 0.0, z_far * nf, -1.0),
            Vec4::new(0.0, 0.0, (z_near * z_far) * nf, 0.0),
        )
    }

    #[test]
    fn frustum_culling_vulkan_clip_space() {
        let vp = test_persp_vk(60.0_f32.to_radians(), 16.0 / 9.0, 0.15, 20.0);
        let front = Aabb { min: [-1.0, -1.0, -6.0], max: [1.0, 1.0, -4.0] };
        let behind = Aabb { min: [-1.0, -1.0, 4.0], max: [1.0, 1.0, 6.0] };
        let far_out = Aabb { min: [-1.0, -1.0, -30.0], max: [1.0, 1.0, -25.0] };
        let side_out = Aabb { min: [25.0, -1.0, -5.0], max: [27.0, 1.0, -3.0] };
        assert!(is_aabb_visible(vp, &front, Mat4::IDENTITY, 0.0));
        assert!(!is_aabb_visible(vp, &behind, Mat4::IDENTITY, 0.0));
        assert!(!is_aabb_visible(vp, &far_out, Mat4::IDENTITY, 0.0));
        assert!(!is_aabb_visible(vp, &side_out, Mat4::IDENTITY, 0.0));
    }
}

/// Prioriza hasta 12 luces dinámicas y devuelve el conteo exacto de luces activas
/// para que `mesh.frag` no pierda ciclos recorriendo slots vacíos.
#[cfg(target_os = "android")]
pub(crate) fn pack_scene_lights(sim: &GameSimulation, eye: Vec3) -> ([[f32; 4]; 12], [[f32; 4]; 12], usize) {
    let mut out_pos = [[0.0_f32; 4]; 12];
    let mut out_col = [[0.0_f32; 4]; 12];
    let mut slot = 0usize;
    let t = sim.time_sec;

    // 1. Linterna del jugador en primer lugar (solo si está disponible y encendida)
    if sim.flashlight_on && sim.flashlight_available {
        out_pos[0] = [eye.x, eye.y - 0.08, eye.z, 2.0];
        out_col[0] = [0.98, 0.94, 0.84, 3.80];
        slot = 1;
    }

    // 2. Resplandor pulsante del celular llamando bajo la almohada o en mano
    if sim.story.stage == StoryStage::PhoneRinging && slot < 12 {
        let ppos = sim
            .manifest
            .as_ref()
            .and_then(|m| m.props.phone_spot.as_ref())
            .map(|p| p.position)
            .unwrap_or([-3.98, 3.50, 3.72]);
        let pulse = 0.7 + 0.6 * (t * 6.0).sin().abs();
        out_pos[slot] = [ppos[0], ppos[1] + 0.14, ppos[2], 1.0];
        out_col[slot] = [0.28, 0.92, 0.42, 1.8 * pulse];
        slot += 1;
    } else if sim.story.stage == StoryStage::HangUpCall && slot < 12 {
        out_pos[slot] = [eye.x, eye.y, eye.z, 1.0];
        out_col[slot] = [0.35, 0.88, 0.52, 1.2];
        slot += 1;
    }

    // 3. Aura espeluznante alrededor del PNG de la solicitud de empleo durante el apagón o Chapala
    if sim.job_active && slot < 12 {
        out_pos[slot] = [sim.job_pos.x, sim.job_pos.y + 1.18, sim.job_pos.z, 1.0];
        out_col[slot] = [1.0, 0.24, 0.20, 3.2];
        slot += 1;
    } else if sim.city_unlocked && slot < 12 {
        // Resalta sutilmente la solicitud más cercana que patrulla la calle o la del estante
        let nearest = sim
            .roaming_jobs
            .iter()
            .map(|r| (r.pos.distance_squared(eye), r.pos))
            .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if let Some((d2, pos)) = nearest {
            if d2 < 24.0 * 24.0 {
                out_pos[slot] = [pos.x, pos.y + 1.08, pos.z, 1.0];
                out_col[slot] = [1.0, 0.26, 0.18, 2.1];
                slot += 1;
            }
        } else if sim.chapala_shelf_pos().distance_squared(eye) < 14.0 * 14.0 {
            let sp = sim.chapala_shelf_pos();
            out_pos[slot] = [sp.x, sp.y + 0.18, sp.z - 0.35, 1.0];
            out_col[slot] = [1.0, 0.56, 0.24, 1.4];
            slot += 1;
        }
    }

    if let Some(m) = &sim.manifest {
        let mut candidates: Vec<(f32, [f32; 4], [f32; 4])> = Vec::with_capacity(m.lights.len());
        for l in &m.lights {
            let sw = l.switch.as_deref().unwrap_or("always");
            if sw == "flashlight" {
                continue;
            }
            if sim.power_out && !matches!(l.name.as_str(), "moon_porch" | "moon_patio") {
                continue;
            }
            let active = sw == "always" || sim.is_switch_on(sw);
            if !active {
                continue;
            }
            let mut color = l.color;
            let mut intensity = l.base_intensity.max(l.intensity);
            if sim.power_out {
                intensity *= 0.85;
            }
            if l.name == "clock_333_glow" {
                intensity *= 0.88 + 0.14 * (t * 2.2).sin();
            } else if l.name == "pc_rgb_glow" {
                let h = t * 0.7;
                color = [
                    0.50 + 0.42 * (h).sin(),
                    0.48 + 0.36 * (h + 2.1).sin(),
                    0.62 + 0.36 * (h + 4.2).sin(),
                ];
            } else if l.name == "tv_static_glow" {
                let flicker = 0.72 + 0.28 * (t * 17.0).sin() * (t * 5.3).cos();
                intensity *= flicker.max(0.42);
            } else if matches!(
                l.name.as_str(),
                "hall_down_lamp" | "hall_up_lamp" | "kitchen_pendant"
            ) {
                let flick = (t * 3.1).sin() * (t * 13.7).sin();
                if flick > 0.92 {
                    intensity *= 0.55;
                }
            }
            let lp = Vec3::from_array(l.pos);
            let dist_sq = lp.distance_squared(eye);
            // Descarta luces cuyo alcance físico no llega al jugador (evita evaluarlas en mesh.frag)
            let range2 = intensity * 15.0 + 10.0;
            if dist_sq >= range2 {
                continue;
            }
            let floor_penalty = if (lp.y - eye.y).abs() > 3.0 { 0.35 } else { 1.0 };
            let score = (intensity * floor_penalty) / (1.0 + dist_sq * 0.08);
            candidates.push((
                score,
                [l.pos[0], l.pos[1], l.pos[2], 1.0],
                [color[0], color[1], color[2], intensity],
            ));
        }
        if sim.city_unlocked {
            if let Some(city) = &m.city {
                for l in &city.lights {
                    let intensity = l.base_intensity.max(l.intensity);
                    let lp = Vec3::from_array(l.pos);
                    let dist_sq = lp.distance_squared(eye);
                    if dist_sq > 52.0 * 52.0 {
                        continue;
                    }
                    let score = intensity / (1.0 + dist_sq * 0.06);
                    candidates.push((
                        score,
                        [l.pos[0], l.pos[1], l.pos[2], 1.0],
                        [l.color[0], l.color[1], l.color[2], intensity],
                    ));
                }
            }
        }
        candidates.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, p, c) in candidates {
            if slot >= 12 {
                break;
            }
            out_pos[slot] = p;
            out_col[slot] = c;
            slot += 1;
        }
    } else if slot < 12 && !sim.power_out {
        // Respaldo mínimo si faltara scene_manifest.json: reloj rojo 3:33 + brillo PC gamer
        out_pos[slot] = [-4.02, 3.72, 2.52, 1.0];
        out_col[slot] = [1.0, 0.14, 0.12, 2.2];
        slot += 1;
        if slot < 12 {
            out_pos[slot] = [-1.68, 4.12, 0.10, 1.0];
            out_col[slot] = [0.42, 0.78, 1.0, 2.8];
            slot += 1;
        }
    }

    (out_pos, out_col, slot)
}

#[cfg(target_os = "android")]
pub(crate) fn compute_camera(sim: &GameSimulation) -> (Vec3, Vec3, f32, f32, f32) {
    if matches!(
        sim.screen,
        ScreenId::Loading
            | ScreenId::Title
            | ScreenId::Settings
            | ScreenId::Filters
            | ScreenId::Controls
            | ScreenId::More
    ) {
        // Encuadre cinematográfico dentro del cuarto gamer a las 3:33 AM
        let sway = (sim.time_sec * 0.28).sin() * 0.22;
        let eye = Vec3::new(-3.80 + sway * 0.35, 4.35, 3.30 + sway * 0.20);
        let target = Vec3::new(-1.35, 3.92, 0.25);
        let dir = (target - eye).normalize_or_zero();
        return (eye, target, dir.x.atan2(dir.z), dir.y.asin(), 0.0);
    }
    let mut eye = if sim.sitting_on_chair {
        sim.chair_eye_pos()
    } else {
        sim.player_pos + Vec3::Y * sim.eye_height
    };
    let yaw = sim.player_yaw_deg.to_radians();
    let pitch = sim.player_pitch_deg.to_radians();
    let forward = Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    );
    let right = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
    let mut target = eye + forward;

    if sim.story.stage == StoryStage::SpadeShock {
        let amp = (sim.spade_zoom_timer / 2.4).clamp(0.0, 1.0) * 0.045;
        eye.x += (sim.time_sec * 44.0).sin() * amp;
        eye.y += (sim.time_sec * 56.0).cos() * amp * 0.65;
        let spade_pos = sim
            .manifest
            .as_ref()
            .map(|m| Vec3::from_array(m.props.spade_reveal.position) + Vec3::Y * 0.12)
            .unwrap_or(Vec3::new(1.55, 1.12, -1.15));
        let to_spade = (spade_pos - eye).normalize_or_zero();
        let blend = (sim.spade_zoom_timer / 2.4).clamp(0.0, 1.0);
        let aim = forward.lerp(to_spade, blend * 0.85).normalize_or_zero();
        let roll = (sim.time_sec * 24.0).sin() * amp * 1.4;
        target = eye + aim;
        return (eye, target, aim.x.atan2(aim.z), aim.y.clamp(-0.98, 0.98).asin(), roll);
    }

    if sim.story.stage == StoryStage::DoorCloseCutscene {
        let amp = (sim.door_close_timer / 1.9).clamp(0.0, 1.0) * 0.04;
        eye.x += (sim.time_sec * 38.0).sin() * amp;
        eye.y += (sim.time_sec * 48.0).cos() * amp * 0.55;
        let door_pos = sim
            .manifest
            .as_ref()
            .map(|m| Vec3::from_array(m.doors.front.hinge) + Vec3::new(0.46, 1.12, 0.55))
            .unwrap_or(Vec3::new(0.80, 1.12, 5.15));
        let aim = (door_pos - eye).normalize_or_zero();
        let roll = (sim.time_sec * 29.0).sin() * amp * 1.2;
        target = eye + aim;
        return (eye, target, aim.x.atan2(aim.z), aim.y.clamp(-0.98, 0.98).asin(), roll);
    }

    if sim.story.stage == StoryStage::WindowTripCinematic {
        let t = sim.trip_timer;
        if t < tick::WINDOW_OPEN_SECS {
            // Fase A: abrir físicamente las hojas de la ventana (tirones) y saltar afuera
            let p = (t / tick::WINDOW_OPEN_SECS).clamp(0.0, 1.0);
            let win_glass = sim
                .window_open
                .and_then(|idx| {
                    sim.manifest
                        .as_ref()
                        .and_then(|m| m.props.escape_windows.get(idx))
                        .map(|w| Vec3::from_array(w.glass_pos))
                })
                .unwrap_or(Vec3::new(-4.82, 1.54, 1.0));
            if p < 0.62 {
                // Doble tirón realista al destrabar el marco y empujar hacia afuera
                let tug = (p * std::f32::consts::PI * 3.0).sin() * (1.0 - p) * 0.032;
                let heave_pitch = (p * std::f32::consts::PI * 2.0).sin() * 0.04;
                eye.y += heave_pitch - (p * std::f32::consts::PI).sin() * 0.05;
                eye.z += tug * 0.7;
                let start_yaw = sim.window_start_yaw_deg.to_radians();
                let start_pitch = sim.window_start_pitch_deg.to_radians();
                let start_dir = Vec3::new(
                    start_yaw.sin() * start_pitch.cos(),
                    start_pitch.sin(),
                    start_yaw.cos() * start_pitch.cos(),
                );
                let to_win = (win_glass + Vec3::Y * 0.06 - eye).normalize_or_zero();
                let aim_t = (p / 0.35).clamp(0.0, 1.0);
                let aim = start_dir.lerp(to_win, aim_t * aim_t * (3.0 - 2.0 * aim_t)).normalize_or_zero();
                let roll = (p * std::f32::consts::PI * 2.0).sin() * 0.065;
                return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
            } else {
                // Impulso sobre el alféizar, caída con inclinación hacia el suelo y golpe al aterrizar
                let k = ((p - 0.62) / 0.38).clamp(0.0, 1.0);
                let land_jolt = if k > 0.80 {
                    -((k - 0.80) / 0.20 * std::f32::consts::PI).sin() * 0.16
                } else {
                    0.0
                };
                eye.y += land_jolt - k * 0.18;
                let aim_out = Vec3::new(-0.94, -0.22 - k * 0.14, 0.26).normalize();
                let aim_street = Vec3::new(0.0, -0.10, 1.0).normalize();
                let aim = aim_out.lerp(aim_street, k * k).normalize_or_zero();
                let roll = -(k * std::f32::consts::PI).sin() * 0.13;
                return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
            }
        } else if t < tick::SPRINT_END_SECS {
            // Fase B: sprint realista con curva de zancada, balanceo lateral, roll y vistazo atrás
            let st = t - tick::WINDOW_OPEN_SECS;
            let s_dur = (tick::SPRINT_END_SECS - tick::WINDOW_OPEN_SECS).max(0.01);
            let sp = (st / s_dur).clamp(0.0, 1.0);
            let accel = 1.0 - (-st * 2.8).exp();
            let ph = sim.run_bob_phase;
            // Onda asimétrica de talón: impacto seco abajo y arco suave arriba
            let step_v = (ph * 2.0).sin() - 0.28 * (ph * 4.0).sin();
            let step_h = ph.cos();
            eye.y += step_v * (0.048 + accel * 0.036);
            eye.x += step_h * (0.028 + accel * 0.018);

            // Vistazo rápido de pánico hacia atrás (1.05..1.55 s del sprint)
            let glance_env = if st > 0.95 && st < 1.62 {
                let g = ((st - 0.95) / 0.67).clamp(0.0, 1.0);
                (g * std::f32::consts::PI).sin().max(0.0).powf(1.2)
            } else {
                0.0
            };
            let look_yaw = glance_env * 2.35 + (ph * 0.5).sin() * 0.03;
            let look_pitch = -0.08 - accel * 0.03 + (ph * 2.0).cos() * 0.024 + glance_env * 0.08;
            let aim = Vec3::new(
                look_yaw.sin() * look_pitch.cos(),
                look_pitch.sin(),
                look_yaw.cos() * look_pitch.cos(),
            )
            .normalize_or_zero();
            let roll = step_h * (0.035 + accel * 0.028) + glance_env * 0.14 + sp * 0.015;
            return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
        } else if t < tick::FALL_END_SECS {
            // Fase C: tropiezo en el borde -> caída acelerada por gravedad -> rebote en el asfalto -> giro
            let p = ((t - tick::SPRINT_END_SECS) / (tick::FALL_END_SECS - tick::SPRINT_END_SECS)).clamp(0.0, 1.0);
            if p < 0.17 {
                // Enganche del pie y latigazo hacia adelante
                let k = (p / 0.17).clamp(0.0, 1.0);
                eye.y = sim.player_pos.y + sim.eye_height + (k * std::f32::consts::PI).sin() * 0.08 - k * 0.14;
                eye.x += (k * 18.0).sin() * 0.035;
                let aim = Vec3::new(0.08 * k, -0.18 - k * 0.42, 0.96).normalize();
                let roll = k * 0.18 + (k * 12.0).sin() * 0.04;
                return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
            } else if p < 0.44 {
                // Caída libre cuadrática mirando el asfalto que se acerca rápido y ladeando el cuerpo
                let k = ((p - 0.17) / 0.27).clamp(0.0, 1.0);
                let g = k * k;
                eye.y = sim.player_pos.y + (sim.eye_height - 0.14) * (1.0 - g) + 0.34 * g;
                eye.x += g * 0.16;
                let aim = Vec3::new(0.28 * g, -0.60 - 0.26 * (1.0 - k * 0.45), 0.72).normalize();
                let roll = 0.18 + g * 0.48;
                return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
            } else if p < 0.58 {
                // Impacto fuerte contra el asfalto: pequeño rebote elástico y sacudida de aturdimiento
                let k = ((p - 0.44) / 0.14).clamp(0.0, 1.0);
                let damp = 1.0 - k;
                let bounce = (k * std::f32::consts::PI).sin() * 0.085;
                eye.y = sim.player_pos.y + 0.34 + bounce;
                eye.x += (sim.time_sec * 52.0).sin() * 0.055 * damp;
                let aim = Vec3::new(0.26, -0.40 + k * 0.22, 0.88).normalize();
                let roll = 0.66 - k * 0.14 + (sim.time_sec * 38.0).cos() * 0.08 * damp;
                return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
            } else {
                // Rueda boca arriba en el suelo viendo cómo se acerca la Solicitud de Empleo
                let k = ((p - 0.58) / 0.42).clamp(0.0, 1.0);
                let smooth = k * k * (3.0 - 2.0 * k);
                eye.y = sim.player_pos.y + 0.36 + smooth * 0.16;
                eye.x += (sim.time_sec * 16.0).sin() * 0.018 * (1.0 - smooth);
                let aim_fwd = Vec3::new(0.24, -0.18, 0.95).normalize();
                let aim_job = (sim.job_pos + Vec3::Y * 0.92 - eye).normalize_or_zero();
                let aim = aim_fwd.lerp(aim_job, smooth).normalize_or_zero();
                let roll = 0.52 * (1.0 - smooth) - 0.10 * smooth + (sim.time_sec * 7.5).sin() * 0.025;
                return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
            }
        } else {
            // Fase D: tirado en el suelo mientras la solicitud se lanza encima
            let p = ((t - tick::FALL_END_SECS) / (tick::TRIP_CINEMATIC_SECS - tick::FALL_END_SECS)).clamp(0.0, 1.0);
            eye.y = sim.player_pos.y + 0.52 + (sim.time_sec * 24.0).sin() * 0.015;
            eye.x += (sim.time_sec * 34.0).sin() * (0.022 + p * 0.024);
            let aim = (sim.job_pos + Vec3::Y * 0.92 - eye).normalize_or_zero();
            let roll = -0.10 + (sim.time_sec * 22.0).sin() * (0.03 + p * 0.05);
            return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
        }
    }

    if sim.story.stage == StoryStage::NightmareJumpscare {
        // Temblor violento de jumpscare mirando fijo a la hoja de empleo
        eye.y = sim.player_pos.y + 0.72 + (sim.time_sec * 62.0).sin() * 0.08;
        eye.x += (sim.time_sec * 78.0).cos() * 0.09;
        let forward_js = Vec3::new(0.0, 0.12, -1.0).normalize();
        let roll = (sim.time_sec * 44.0).sin() * 0.095;
        return (eye, eye + forward_js, forward_js.x.atan2(forward_js.z), forward_js.y.asin(), roll);
    }

    if sim.story.stage == StoryStage::ChapalaEnterCutscene {
        // Cinemática de entrada: camina hacia el estante mirando la solicitud de Carnicería Chapala
        let t = sim.chapala_cutscene_timer;
        let walk_bob = if t < 2.2 {
            (sim.run_bob_phase * 2.0).sin() * 0.026
        } else {
            0.0
        };
        let shake = if t >= crate::game::chapala::CHAPALA_INSULT_AT_SECS {
            ((t - crate::game::chapala::CHAPALA_INSULT_AT_SECS) / 2.2).clamp(0.0, 1.0) * 0.028
        } else {
            0.0
        };
        eye.y = sim.player_pos.y + sim.eye_height + walk_bob + (sim.time_sec * 36.0).sin() * shake * 0.5;
        eye.x += (sim.time_sec * 46.0).cos() * shake;
        let shelf = sim.chapala_shelf_pos() + Vec3::new(0.0, 0.06, -0.10);
        let aim = (shelf - eye).normalize_or_zero();
        let roll = (sim.time_sec * 22.0).sin() * shake * 1.1;
        return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin(), roll);
    }

    if sim.story.stage == StoryStage::ChapalaScreamer {
        // Screamer de pie: NO tira al piso, mantiene la altura de ojos con sacudida intensa
        eye.y = sim.player_pos.y + sim.eye_height + (sim.time_sec * 64.0).sin() * 0.065;
        eye.x += (sim.time_sec * 82.0).cos() * 0.075;
        let roll = (sim.time_sec * 46.0).sin() * 0.085;
        return (eye, eye + forward, yaw, pitch, roll);
    }

    // Balanceo biomecánico en primera persona: caminar suave, correr con figura-8 y roll real
    let mut cam_roll = 0.0_f32;
    let moving = !sim.sitting_on_chair && sim.move_input.length_squared() > 0.01;
    if moving {
        let ph = sim.run_bob_phase;
        let sb = sim.sprint_blend;
        // Onda vertical asimétrica (impacto más marcado al pisar)
        let bob_v = ((ph * 2.0).sin() - 0.22 * (ph * 4.0).sin()) * (0.014 + sb * 0.044);
        let bob_h = ph.cos() * (0.008 + sb * 0.024);
        let lean_pitch = -sb * 0.022 + (ph * 2.0).cos() * sb * 0.012;
        eye += Vec3::Y * bob_v + right * bob_h;
        target += Vec3::Y * (bob_v * 0.85 + lean_pitch) + right * (bob_h * 0.65);
        cam_roll = ph.cos() * (0.005 + sb * 0.028);
    }
    // Respiración agitada cuando la energía baja o estás agotado
    if !sim.sitting_on_chair && (sim.exhausted || sim.stamina < 0.35) {
        let fatigue = if sim.exhausted { 1.0 } else { (0.35 - sim.stamina) / 0.35 };
        let breath = (sim.time_sec * (3.2 + fatigue * 2.6)).sin();
        eye.y += breath * 0.010 * fatigue;
        target.y += breath * 0.016 * fatigue;
        cam_roll += (sim.time_sec * 1.9).cos() * 0.010 * fatigue;
    }

    (eye, target, yaw, pitch, cam_roll)
}


#[cfg(target_os = "android")]
pub(crate) fn perspective_vk(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad * 0.5).tan();
    let nf = 1.0 / (z_near - z_far);
    Mat4::from_cols(
        Vec4::new(f / aspect.max(0.1), 0.0, 0.0, 0.0),
        Vec4::new(0.0, -f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, z_far * nf, -1.0),
        Vec4::new(0.0, 0.0, (z_near * z_far) * nf, 0.0),
    )
}

#[cfg(target_os = "android")]
pub(crate) fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    let f = (center - eye).normalize_or_zero();
    let s = f.cross(up).normalize_or_zero();
    let u = s.cross(f);
    Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
}

/// Variante con rotación lateral (`roll_rad`) alrededor de la mirada para
/// inclinación realista al correr, saltar ventanas, tropezar y caer al piso.
#[cfg(target_os = "android")]
pub(crate) fn look_at_rh_roll(eye: Vec3, center: Vec3, roll_rad: f32) -> Mat4 {
    if roll_rad.abs() < 1e-4 {
        return look_at_rh(eye, center, Vec3::Y);
    }
    let f = (center - eye).normalize_or_zero();
    let base_right = f.cross(Vec3::Y).normalize_or_zero();
    let base_up = base_right.cross(f).normalize_or_zero();
    let (s, c) = roll_rad.sin_cos();
    let rolled_up = (base_up * c + base_right * s).normalize_or_zero();
    look_at_rh(eye, center, rolled_up)
}

