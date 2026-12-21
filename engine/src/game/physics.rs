//! Física de colisiones AABB en 3 niveles (planta baja, planta alta y ático)
//! + ciudad de pesadilla, con deslizamiento suave y rampas/escaleras (+Y).

use crate::assets::WalkSurface;
use glam::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Aabb {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Calcula la altura del piso caminable más cercana y alcanzable bajo el jugador
/// (soporta planta baja Y=0, planta alta Y=3 y rampa de escalera en eje Z).
pub fn sample_floor_height(pos: Vec3, surfaces: &[WalkSurface]) -> f32 {
    if surfaces.is_empty() {
        return pos.y;
    }
    let mut best_y: Option<f32> = None;
    let step_up_tol = 0.72;

    for s in surfaces {
        if pos.x < s.min_x || pos.x > s.max_x || pos.z < s.min_z || pos.z > s.max_z {
            continue;
        }
        let y = if s.kind == "ramp_z" {
            let t = ((pos.z - s.min_z) / (s.max_z - s.min_z).max(0.001)).clamp(0.0, 1.0);
            s.y0 + (s.y1 - s.y0) * t
        } else {
            s.y0
        };
        if y <= pos.y + step_up_tol && best_y.map(|cur| y > cur).unwrap_or(true) {
            best_y = Some(y);
        }
    }
    best_y.unwrap_or(pos.y)
}

/// Resuelve la intersección de un cilindro horizontal (jugador) contra las
/// paredes y muebles sólidos correspondientes a su altura actual (`pos.y`).
pub fn resolve_horizontal(mut pos: Vec3, radius: f32, colliders: &[Aabb]) -> Vec3 {
    for _pass in 0..2 {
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
            if dist2 < radius * radius {
                let dist = dist2.sqrt();
                if dist > 1e-5 {
                    let push = radius - dist;
                    pos.x += (dx / dist) * push;
                    pos.z += (dz / dist) * push;
                } else {
                    let to_min_x = (pos.x - b.min[0]).abs();
                    let to_max_x = (b.max[0] - pos.x).abs();
                    let to_min_z = (pos.z - b.min[2]).abs();
                    let to_max_z = (b.max[2] - pos.z).abs();
                    let m = to_min_x.min(to_max_x).min(to_min_z).min(to_max_z);
                    if m == to_min_x {
                        pos.x = b.min[0] - radius;
                    } else if m == to_max_x {
                        pos.x = b.max[0] + radius;
                    } else if m == to_min_z {
                        pos.z = b.min[2] - radius;
                    } else {
                        pos.z = b.max[2] + radius;
                    }
                }
            }
        }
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
    let direct = resolve_horizontal(pos + dir * step, radius, colliders);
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
        let max_climb = 2.4 * dt;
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
                min_x: 4.06, max_x: 5.92, min_z: -1.52, max_z: 3.15, y0: 3.0, y1: 0.0,
            },
        ];
        assert!((sample_floor_height(Vec3::new(4.9, 3.0, -2.0), &surfaces) - 3.0).abs() < 0.01);
        let mid_y = sample_floor_height(Vec3::new(4.9, 1.6, 0.75), &surfaces);
        assert!(mid_y > 1.3 && mid_y < 1.8);
        assert!((sample_floor_height(Vec3::new(4.9, 0.1, 3.5), &surfaces) - 0.0).abs() < 0.01);
    }

    #[test]
    fn escalera_sube_desde_planta_baja_sin_pegarse_al_suelo() {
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
                min_x: 4.06, max_x: 5.92, min_z: -1.52, max_z: 3.15, y0: 3.0, y1: 0.0,
            },
        ];
        let mut y = 0.0;
        let mut z = 3.2;
        while z > -1.8 {
            y = sample_floor_height(Vec3::new(4.98, y, z), &surfaces);
            z -= 0.2;
        }
        assert!((y - 3.0).abs() < 0.01, "Debió llegar al segundo piso, quedó en y={y}");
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
