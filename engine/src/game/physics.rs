//! Física de colisiones AABB en 3 niveles (planta baja, planta alta y ático)
//! + ciudad de pesadilla, con deslizamiento suave, puertas sólidas dinámicas,
//! rampas/escaleras (+Y), detección de superficie de pasos y oclusión por rayo.

use super::audio::FootstepSurface;
use crate::assets::WalkSurface;
use glam::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Aabb {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Construye el colisionador AABB de una puerta cerrada a partir de su bisagra y
/// su ángulo de cierre (`closed_yaw_deg`), coincidiendo con `Mat4::from_rotation_y`.
pub fn closed_door_aabb(hinge: [f32; 3], closed_yaw_deg: f32) -> Aabb {
    const LEAF_W: f32 = 0.92;
    const LEAF_H: f32 = 2.12;
    const HALF_T: f32 = 0.07;

    let yaw = closed_yaw_deg.to_radians();
    // `Mat4::from_rotation_y(yaw)` rota (+1, 0, 0) a (cos(yaw), 0, -sin(yaw)).
    let dx = yaw.cos() * LEAF_W;
    let dz = -yaw.sin() * LEAF_W;
    let ex = hinge[0] + dx;
    let ez = hinge[2] + dz;

    let min_x = hinge[0].min(ex);
    let max_x = hinge[0].max(ex);
    let min_z = hinge[2].min(ez);
    let max_z = hinge[2].max(ez);

    // Expande ligeramente en el eje perpendicular al plano de la hoja
    let is_x_aligned = dx.abs() >= dz.abs();
    if is_x_aligned {
        Aabb {
            min: [min_x, hinge[1], min_z - HALF_T],
            max: [max_x, hinge[1] + LEAF_H, max_z + HALF_T],
        }
    } else {
        Aabb {
            min: [min_x - HALF_T, hinge[1], min_z],
            max: [max_x + HALF_T, hinge[1] + LEAF_H, max_z],
        }
    }
}

/// Determina la superficie física bajo los pies del jugador para elegir el sonido
/// realista de pasos al caminar o correr (coordenadas exactas de `build_house.py`).
pub fn detect_surface(pos: Vec3, city_unlocked: bool) -> FootstepSurface {
    // Escalera principal (planta baja <-> planta alta)
    if pos.x >= 4.05 && pos.x <= 5.95 && pos.z >= -1.55 && pos.z <= 3.05 && pos.y > 0.05 && pos.y < 2.95 {
        return FootstepSurface::Stairs;
    }
    // Escalera retráctil del ático (planta alta <-> ático)
    if pos.x >= 2.02 && pos.x <= 2.98 && pos.z >= 2.55 && pos.z <= 4.05 && pos.y > 3.05 && pos.y < 5.95 {
        return FootstepSurface::Stairs;
    }
    // Planta alta
    if pos.y >= 2.8 && pos.y < 5.2 {
        if pos.x >= -3.00 && pos.x <= -0.70 && pos.z >= 1.10 && pos.z <= 3.00 {
            return FootstepSurface::Rug;
        }
        return FootstepSurface::Wood;
    }
    // Ático
    if pos.y >= 5.2 {
        return FootstepSurface::Wood;
    }
    // Exteriores y planta baja
    if pos.x >= -1.40 && pos.x <= 3.00 && pos.z >= 4.60 && pos.z <= 6.50 {
        return FootstepSurface::Concrete; // Porche de piedra
    }
    if pos.x >= -4.90 && pos.x <= 1.90 && pos.z >= -8.20 && pos.z <= -3.40 {
        return FootstepSurface::Concrete; // Patio trasero de concreto
    }
    if pos.z > 4.60 && pos.z <= 11.40 && pos.x >= -7.40 && pos.x <= 8.60 {
        return FootstepSurface::Grass; // Jardín frontal
    }
    if pos.x > 1.90 && pos.x <= 6.20 && pos.z < -3.40 && pos.z >= -9.60 {
        return FootstepSurface::Grass; // Césped lateral trasero
    }
    if pos.x >= -5.10 && pos.x <= 6.20 && pos.z < -8.20 && pos.z >= -9.60 {
        return FootstepSurface::Grass; // Césped fondo trasero
    }
    let inside_house = pos.x >= -4.85 && pos.x <= 6.05 && pos.z >= -3.45 && pos.z <= 4.65;
    if city_unlocked && !inside_house {
        return FootstepSurface::Concrete; // Calles y aceras de la ciudad
    }
    if pos.x >= -3.40 && pos.x <= -1.50 && pos.z >= 0.75 && pos.z <= 2.95 {
        return FootstepSurface::Rug; // Alfombra de la sala
    }
    if pos.x >= -0.60 && pos.x <= 3.90 && pos.z >= -3.40 && pos.z <= 1.20 {
        return FootstepSurface::Tile; // Baldosa de cocina
    }
    FootstepSurface::Wood
}

/// Comprueba mediante intersección segmento-AABB si la línea de visión entre `from`
/// y `to` está despejada. Permite ignorar impactos que ocurran a menos de
/// `target_tolerance` metros del punto destino (p. ej. la pared donde está montado
/// un interruptor o la propia hoja de la puerta a la que se apunta).
pub fn is_line_of_sight_clear(
    from: Vec3,
    to: Vec3,
    colliders: &[Aabb],
    target_tolerance: f32,
) -> bool {
    let dir = to - from;
    let total_len = dir.length();
    if total_len <= 0.05 {
        return true;
    }
    let max_t = ((total_len - target_tolerance) / total_len).clamp(0.0, 1.0);
    if max_t <= 0.02 {
        return true;
    }

    for b in colliders {
        let mut t_min = 0.0_f32;
        let mut t_max = max_t;
        let orig = [from.x, from.y, from.z];
        let d = [dir.x, dir.y, dir.z];
        let mut hit = true;

        for axis in 0..3 {
            if d[axis].abs() < 1e-6 {
                if orig[axis] < b.min[axis] || orig[axis] > b.max[axis] {
                    hit = false;
                    break;
                }
            } else {
                let inv = 1.0 / d[axis];
                let mut t1 = (b.min[axis] - orig[axis]) * inv;
                let mut t2 = (b.max[axis] - orig[axis]) * inv;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                t_min = t_min.max(t1);
                t_max = t_max.min(t2);
                if t_min > t_max {
                    hit = false;
                    break;
                }
            }
        }

        if hit && t_min >= 0.02 && t_min <= max_t {
            return false;
        }
    }
    true
}

/// Calcula la altura del piso caminable más cercana y alcanzable bajo el jugador
/// (soporta planta baja Y=0, planta alta Y=3, ático Y=6 y rampas de escalera en eje Z).
pub fn sample_floor_height(pos: Vec3, surfaces: &[WalkSurface]) -> f32 {
    if surfaces.is_empty() {
        return pos.y;
    }
    let mut best_y: Option<f32> = None;
    let flat_step_tol = 0.72;
    // Tolerancia mayor en rampas empinadas (escalera del ático: dy=3.0 en dz=1.4)
    let ramp_step_tol = 1.15;
    let ramp_z_margin = 0.10;

    for s in surfaces {
        let is_ramp = s.kind == "ramp_z";
        let z_pad = if is_ramp { ramp_z_margin } else { 0.0 };
        if pos.x < s.min_x || pos.x > s.max_x || pos.z < (s.min_z - z_pad) || pos.z > (s.max_z + z_pad) {
            continue;
        }
        let (y, tol) = if is_ramp {
            let t = ((pos.z - s.min_z) / (s.max_z - s.min_z).max(0.001)).clamp(0.0, 1.0);
            (s.y0 + (s.y1 - s.y0) * t, ramp_step_tol)
        } else {
            (s.y0, flat_step_tol)
        };
        if y <= pos.y + tol && best_y.map(|cur| y > cur).unwrap_or(true) {
            best_y = Some(y);
        }
    }
    best_y.unwrap_or(pos.y)
}

/// Resuelve la intersección de un cilindro horizontal (jugador) contra las
/// paredes, puertas cerradas y muebles sólidos correspondientes a su altura (`pos.y`).
pub fn resolve_horizontal(mut pos: Vec3, radius: f32, colliders: &[Aabb]) -> Vec3 {
    const SKIN: f32 = 0.002;
    let eff_r = radius + SKIN;
    for _pass in 0..4 {
        for b in colliders {
            // Margen de 0.18m para evitar golpear el borde de la losa del piso actual
            if pos.y + 0.18 >= b.max[1] || (pos.y + 1.68) <= b.min[1] {
                continue;
            }
            let cx = pos.x.clamp(b.min[0], b.max[0]);
            let cz = pos.z.clamp(b.min[2], b.max[2]);
            let dx = pos.x - cx;
            let dz = pos.z - cz;
            let dist2 = dx * dx + dz * dz;
            if dist2 < eff_r * eff_r {
                let dist = dist2.sqrt();
                if dist > 1e-5 {
                    let push = eff_r - dist;
                    pos.x += (dx / dist) * push;
                    pos.z += (dz / dist) * push;
                } else {
                    let to_min_x = (pos.x - b.min[0]).abs();
                    let to_max_x = (b.max[0] - pos.x).abs();
                    let to_min_z = (pos.z - b.min[2]).abs();
                    let to_max_z = (b.max[2] - pos.z).abs();
                    let m = to_min_x.min(to_max_x).min(to_min_z).min(to_max_z);
                    if m == to_min_x {
                        pos.x = b.min[0] - eff_r;
                    } else if m == to_max_x {
                        pos.x = b.max[0] + eff_r;
                    } else if m == to_min_z {
                        pos.z = b.min[2] - eff_r;
                    } else {
                        pos.z = b.max[2] + eff_r;
                    }
                }
            }
        }
    }
    pos
}

/// Ejecuta un único paso de movimiento con deslizamiento por ejes (completo -> X -> Z)
/// para evitar atascos en esquinas y marcos de puertas.
fn move_single_step(pos: Vec3, delta: Vec3, radius: f32, colliders: &[Aabb]) -> Vec3 {
    let desired_sq = delta.x * delta.x + delta.z * delta.z;
    if desired_sq <= 1e-8 {
        return resolve_horizontal(pos, radius, colliders);
    }
    let full = resolve_horizontal(pos + delta, radius, colliders);
    let moved_sq = (full.x - pos.x) * (full.x - pos.x) + (full.z - pos.z) * (full.z - pos.z);
    if moved_sq >= desired_sq * 0.025 {
        return full;
    }

    let try_x = resolve_horizontal(Vec3::new(pos.x + delta.x, pos.y, pos.z), radius, colliders);
    let try_z = resolve_horizontal(Vec3::new(pos.x, pos.y, pos.z + delta.z), radius, colliders);
    let mx = (try_x.x - pos.x).powi(2) + (try_x.z - pos.z).powi(2);
    let mz = (try_z.x - pos.x).powi(2) + (try_z.z - pos.z).powi(2);

    if mx >= mz && mx > moved_sq {
        try_x
    } else if mz > moved_sq {
        try_z
    } else {
        full
    }
}

/// Mueve al jugador con deslizamiento por ejes y subpasos anti-tunneling para que
/// ningún frame lento o paso largo atraviese puertas ni tabiques delgados.
pub fn move_with_sliding(mut pos: Vec3, delta: Vec3, radius: f32, colliders: &[Aabb]) -> Vec3 {
    let horiz_len = (delta.x * delta.x + delta.z * delta.z).sqrt();
    if horiz_len <= 1e-4 {
        return resolve_horizontal(pos, radius, colliders);
    }
    // Cada subpaso avanza como máximo ~45 % del radio para no saltar una hoja de 0.14 m.
    let max_substep = (radius * 0.45).max(0.05);
    let steps = ((horiz_len / max_substep).ceil() as usize).clamp(1, 16);
    let sub_delta = delta / (steps as f32);
    for _ in 0..steps {
        pos = move_single_step(pos, sub_delta, radius, colliders);
    }
    pos
}

/// Avanza un perseguidor (la solicitud de empleo) respetando las colisiones AABB
/// y rodeando paredes cuando el camino recto está bloqueado.
pub fn advance_chaser(
    pos: Vec3,
    target: Vec3,
    speed: f32,
    dt: f32,
    radius: f32,
    colliders: &[Aabb],
    surfaces: &[WalkSurface],
) -> Vec3 {
    let to_target = Vec3::new(target.x - pos.x, 0.0, target.z - pos.z);
    let dist = to_target.length();
    if dist <= 0.05 {
        return pos;
    }
    let dir = to_target / dist;
    let step = speed * dt;
    let direct = move_with_sliding(pos, dir * step, radius, colliders);
    let moved_sq = (direct.x - pos.x) * (direct.x - pos.x) + (direct.z - pos.z) * (direct.z - pos.z);

    let mut next = direct;
    // Si una pared bloqueó el avance directo, intenta bordearla lateralmente.
    if moved_sq < (step * 0.40) * (step * 0.40) {
        let perp_a = Vec3::new(-dir.z, 0.0, dir.x);
        let perp_b = Vec3::new(dir.z, 0.0, -dir.x);
        let cand_a = resolve_horizontal(pos + (dir * 0.35 + perp_a * 0.94) * step, radius, colliders);
        let cand_b = resolve_horizontal(pos + (dir * 0.35 + perp_b * 0.94) * step, radius, colliders);
        let da = (cand_a.x - target.x).powi(2) + (cand_a.z - target.z).powi(2);
        let db = (cand_b.x - target.x).powi(2) + (cand_b.z - target.z).powi(2);
        let chosen = if da <= db { cand_a } else { cand_b };
        let c_moved_sq = (chosen.x - pos.x).powi(2) + (chosen.z - pos.z).powi(2);
        if c_moved_sq > moved_sq {
            next = chosen;
        }
    }

    if !surfaces.is_empty() {
        let target_y = sample_floor_height(next, surfaces);
        let max_climb = 2.8 * dt;
        let dy = (target_y - pos.y).clamp(-max_climb, max_climb);
        next.y = pos.y + dy;
    } else {
        next.y += (target.y - pos.y) * (dt * 1.15).min(1.0);
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jugador_no_atraviesa_pared_sino_que_se_desliza() {
        let wall = Aabb { min: [-0.67, 0.0, -0.6], max: [-0.53, 2.7, 1.05] };
        let res = resolve_horizontal(Vec3::new(-0.70, 0.0, 0.2), 0.28, &[wall]);
        assert!(res.x <= -0.67 - 0.279);
    }

    #[test]
    fn puertas_cerradas_bloquean_el_paso_en_sus_vanos() {
        let bed_door = closed_door_aabb([1.0, 3.0, 1.55], -90.0);
        let front_door = closed_door_aabb([0.34, 0.0, 4.6], 0.0);
        let patio_door = closed_door_aabb([-2.9, 0.0, -3.4], 0.0);

        // Intento de cruzar puerta de dormitorio cerrada (+X)
        let r1 = move_with_sliding(Vec3::new(0.65, 3.0, 2.0), Vec3::new(0.8, 0.0, 0.0), 0.28, &[bed_door]);
        assert!(r1.x <= bed_door.min[0] - 0.27, "Atravesó puerta dormitorio: {:?}", r1);

        // Intento de cruzar puerta principal cerrada (+Z)
        let r2 = move_with_sliding(Vec3::new(0.80, 0.0, 4.25), Vec3::new(0.0, 0.0, 0.8), 0.28, &[front_door]);
        assert!(r2.z <= front_door.min[2] - 0.27, "Atravesó puerta principal: {:?}", r2);

        // Intento de cruzar puerta del patio cerrada (-Z)
        let r3 = move_with_sliding(Vec3::new(-2.45, 0.0, -3.0), Vec3::new(0.0, 0.0, -0.8), 0.28, &[patio_door]);
        assert!(r3.z >= patio_door.max[2] + 0.27, "Atravesó puerta patio: {:?}", r3);
    }

    #[test]
    fn movimiento_diagonal_se_desliza_sin_atorarse_en_pared() {
        let wall = Aabb { min: [0.0, 0.0, -2.0], max: [0.15, 2.8, 2.0] };
        let start = Vec3::new(-0.30, 0.0, 0.0);
        let next = move_with_sliding(start, Vec3::new(0.25, 0.0, 0.25), 0.28, &[wall]);
        assert!(next.x <= -0.28);
        assert!(next.z > 0.15, "Se atoró en lugar de deslizar: {:?}", next);
    }

    #[test]
    fn escalera_baja_suavemente_de_segundo_a_primer_piso() {
        let surfaces = vec![
            WalkSurface {
                name: "ground".into(),
                kind: "flat".into(),
                min_x: -5.4, max_x: 6.4, min_z: -9.8, max_z: 10.6, y0: 0.0, y1: 0.0,
            },
            WalkSurface {
                name: "upper".into(),
                kind: "flat".into(),
                min_x: 4.05, max_x: 6.0, min_z: -3.4, max_z: -1.5, y0: 3.0, y1: 3.0,
            },
            WalkSurface {
                name: "stairs".into(),
                kind: "ramp_z".into(),
                min_x: 4.06, max_x: 5.92, min_z: -1.50, max_z: 3.00, y0: 3.0, y1: 0.0,
            },
        ];
        assert!((sample_floor_height(Vec3::new(4.9, 3.0, -2.0), &surfaces) - 3.0).abs() < 0.01);
        let mid_y = sample_floor_height(Vec3::new(4.9, 1.6, 0.75), &surfaces);
        assert!(mid_y > 1.3 && mid_y < 1.8);
        assert!((sample_floor_height(Vec3::new(4.9, 0.1, 3.5), &surfaces) - 0.0).abs() < 0.01);
    }

    #[test]
    fn escalera_sube_desde_planta_baja_y_atico_sin_atorarse() {
        let surfaces = vec![
            WalkSurface {
                name: "ground".into(),
                kind: "flat".into(),
                min_x: -5.4, max_x: 6.4, min_z: -9.8, max_z: 10.6, y0: 0.0, y1: 0.0,
            },
            WalkSurface {
                name: "upper".into(),
                kind: "flat".into(),
                min_x: -4.8, max_x: 4.05, min_z: -3.4, max_z: 4.6, y0: 3.0, y1: 3.0,
            },
            WalkSurface {
                name: "upper_landing".into(),
                kind: "flat".into(),
                min_x: 4.05, max_x: 6.0, min_z: -3.4, max_z: -1.5, y0: 3.0, y1: 3.0,
            },
            WalkSurface {
                name: "main_stairs".into(),
                kind: "ramp_z".into(),
                min_x: 4.10, max_x: 5.92, min_z: -1.50, max_z: 3.00, y0: 3.0, y1: 0.0,
            },
            WalkSurface {
                name: "attic_north".into(),
                kind: "flat".into(),
                min_x: 2.04, max_x: 2.96, min_z: -3.4, max_z: 2.60, y0: 6.0, y1: 6.0,
            },
            WalkSurface {
                name: "attic_stairs".into(),
                kind: "ramp_z".into(),
                min_x: 2.04, max_x: 2.96, min_z: 2.60, max_z: 4.00, y0: 6.0, y1: 3.0,
            },
        ];

        // Escalera principal: 0 -> 3
        let mut y = 0.0;
        let mut z = 3.2;
        while z > -1.8 {
            y = sample_floor_height(Vec3::new(4.98, y, z), &surfaces);
            z -= 0.2;
        }
        assert!((y - 3.0).abs() < 0.01, "Debió llegar al segundo piso, quedó en y={y}");

        // Escalera empinada del ático: 3 -> 6 incluso con pasos rápidos (0.35 m)
        let mut ay = 3.0;
        let mut az = 4.10;
        while az > 2.2 {
            ay = sample_floor_height(Vec3::new(2.50, ay, az), &surfaces);
            az -= 0.35;
        }
        assert!((ay - 6.0).abs() < 0.01, "Debió llegar al ático, quedó en y={ay}");
    }

    #[test]
    fn detecta_superficie_correcta_para_pasos_reales() {
        assert_eq!(detect_surface(Vec3::new(-2.0, 3.0, 2.0), false), FootstepSurface::Rug);
        assert_eq!(detect_surface(Vec3::new(1.5, 3.0, 1.5), false), FootstepSurface::Wood);
        assert_eq!(detect_surface(Vec3::new(1.5, 0.0, -1.0), false), FootstepSurface::Tile);
        assert_eq!(detect_surface(Vec3::new(-2.4, 0.0, 1.8), false), FootstepSurface::Rug);
        assert_eq!(detect_surface(Vec3::new(5.0, 1.5, 0.75), false), FootstepSurface::Stairs);
        assert_eq!(detect_surface(Vec3::new(2.5, 4.5, 3.3), false), FootstepSurface::Stairs);
        assert_eq!(detect_surface(Vec3::new(0.8, 0.0, 5.5), false), FootstepSurface::Concrete);
        assert_eq!(detect_surface(Vec3::new(-1.5, 0.0, -5.5), false), FootstepSurface::Concrete);
        assert_eq!(detect_surface(Vec3::new(4.0, 0.0, 8.0), false), FootstepSurface::Grass);
        assert_eq!(detect_surface(Vec3::new(4.0, 0.0, -6.0), false), FootstepSurface::Grass);
        assert_eq!(detect_surface(Vec3::new(-12.0, 0.0, 2.0), true), FootstepSurface::Concrete);
    }

    #[test]
    fn linea_de_vision_bloquea_interruptor_detras_de_pared() {
        let wall = Aabb { min: [-4.8, 0.0, 4.52], max: [0.34, 2.88, 4.68] };
        let switch_inside = Vec3::new(-0.12, 1.25, 4.49);
        let eye_inside = Vec3::new(-0.12, 1.60, 3.60);
        let eye_outside = Vec3::new(-0.12, 1.60, 5.50);

        assert!(is_line_of_sight_clear(eye_inside, switch_inside, &[wall], 0.10));
        assert!(!is_line_of_sight_clear(eye_outside, switch_inside, &[wall], 0.10));
    }

    #[test]
    fn linea_de_vision_permite_agarrar_celular_sobre_colchon() {
        let mattress = Aabb { min: [-4.64, 3.00, 3.06], max: [-2.42, 3.52, 4.38] };
        let headboard = Aabb { min: [-4.64, 3.00, 3.04], max: [-4.50, 4.06, 4.40] };
        let south_wall = Aabb { min: [-4.80, 3.00, 4.52], max: [1.00, 5.80, 4.68] };
        let phone_target = Vec3::new(-3.98, 3.58, 3.72);
        let eye_beside_bed = Vec3::new(-3.20, 4.62, 2.70);
        let eye_foot_of_bed = Vec3::new(-1.90, 4.62, 3.72);
        let eye_outside_wall = Vec3::new(-3.98, 4.62, 5.10);
        let cols = [mattress, headboard, south_wall];

        assert!(is_line_of_sight_clear(eye_beside_bed, phone_target, &cols, 0.28));
        assert!(is_line_of_sight_clear(eye_foot_of_bed, phone_target, &cols, 0.28));
        assert!(!is_line_of_sight_clear(eye_outside_wall, phone_target, &cols, 0.28));
    }

    #[test]
    fn solicitud_de_empleo_respeta_paredes_y_no_las_atraviesa() {
        let wall = Aabb { min: [-1.0, 0.0, -1.0], max: [-0.8, 2.8, 1.0] };
        let start = Vec3::new(-1.8, 0.0, 0.0);
        let target = Vec3::new(0.5, 0.0, 0.0);
        let mut cur = start;
        for _ in 0..40 {
            cur = advance_chaser(cur, target, 2.6, 0.05, 0.28, &[wall.clone()], &[]);
            assert!(
                !(cur.x > -1.0 - 0.25 && cur.x < -0.8 + 0.25 && cur.z > -0.95 && cur.z < 0.95),
                "La solicitud atravesó la pared en {:?}",
                cur
            );
        }
    }
}
