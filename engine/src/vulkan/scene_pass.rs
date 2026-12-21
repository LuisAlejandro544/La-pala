//! Matemáticas de cámara (incl. cinemática de tropiezo y jumpscare), frustum culling,
//! matrices Vulkan y empaquetado dinámico de hasta 12 luces (casa + ciudad nocturna).

#[cfg(target_os = "android")]
use crate::game::{GameSimulation, ScreenId, StoryStage};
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
        out_col[0] = [0.98, 0.94, 0.86, 2.85];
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

    // 3. Aura espeluznante alrededor del PNG de la solicitud de empleo durante el apagón
    if sim.job_active && slot < 12 {
        out_pos[slot] = [sim.job_pos.x, sim.job_pos.y + 1.18, sim.job_pos.z, 1.0];
        out_col[slot] = [1.0, 0.24, 0.20, 3.2];
        slot += 1;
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
pub(crate) fn compute_camera(sim: &GameSimulation) -> (Vec3, Vec3, f32, f32) {
    if matches!(
        sim.screen,
        ScreenId::Title | ScreenId::Settings | ScreenId::Filters | ScreenId::Controls
    ) {
        // Encuadre cinematográfico dentro del cuarto gamer a las 3:33 AM
        let sway = (sim.time_sec * 0.28).sin() * 0.22;
        let eye = Vec3::new(-3.80 + sway * 0.35, 4.35, 3.30 + sway * 0.20);
        let target = Vec3::new(-1.35, 3.92, 0.25);
        let dir = (target - eye).normalize_or_zero();
        return (eye, target, dir.x.atan2(dir.z), dir.y.asin());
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
        target = eye + aim;
        return (eye, target, aim.x.atan2(aim.z), aim.y.clamp(-0.98, 0.98).asin());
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
        target = eye + aim;
        return (eye, target, aim.x.atan2(aim.z), aim.y.clamp(-0.98, 0.98).asin());
    }

    if sim.story.stage == StoryStage::WindowTripCinematic {
        let t = sim.trip_timer;
        if t < 2.15 {
            // Carrera desesperada por la calle con sacudida
            eye.y += (t * 14.5).sin().abs() * 0.085;
            eye.x += (t * 9.0).sin() * 0.03;
            let aim = Vec3::new(0.0, -0.05, 1.0).normalize();
            return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.asin());
        } else if t < 3.4 {
            // Tropiezo y caída al asfalto girando hacia atrás
            let p = ((t - 2.15) / 1.25).clamp(0.0, 1.0);
            eye.y = sim.player_pos.y + sim.eye_height * (1.0 - p * 0.64);
            eye.x += (t * 26.0).sin() * 0.045 * (1.0 - p);
            let aim = (sim.job_pos + Vec3::Y * 0.95 - eye).normalize_or_zero();
            let dir = Vec3::new(0.0, -0.1, 1.0).lerp(aim, p).normalize_or_zero();
            return (eye, eye + dir, dir.x.atan2(dir.z), dir.y.clamp(-0.95, 0.95).asin());
        } else {
            // En el suelo mirando cómo la solicitud se lanza encima
            eye.y = sim.player_pos.y + 0.56;
            eye.x += (sim.time_sec * 34.0).sin() * 0.035;
            let aim = (sim.job_pos + Vec3::Y * 0.95 - eye).normalize_or_zero();
            return (eye, eye + aim, aim.x.atan2(aim.z), aim.y.clamp(-0.95, 0.95).asin());
        }
    }

    if sim.story.stage == StoryStage::NightmareJumpscare {
        // Temblor violento de jumpscare mirando fijo a la hoja de empleo
        eye.y = sim.player_pos.y + 0.72 + (sim.time_sec * 62.0).sin() * 0.08;
        eye.x += (sim.time_sec * 78.0).cos() * 0.09;
        let forward_js = Vec3::new(0.0, 0.12, -1.0).normalize();
        return (eye, eye + forward_js, forward_js.x.atan2(forward_js.z), forward_js.y.asin());
    }

    if sim.running {
        eye.y += (sim.time_sec * 12.5).sin().abs() * 0.042;
        target.y += (sim.time_sec * 12.5).sin().abs() * 0.042;
    }

    (eye, target, yaw, pitch)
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

