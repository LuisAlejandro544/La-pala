//! Física de colisiones AABB en 2 pisos con deslizamiento suave y soporte
//! de rampas/escaleras en el eje vertical (+Y).

use crate::assets::WalkSurface;
use glam::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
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
}
