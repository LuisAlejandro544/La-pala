//! Física de colisiones AABB en el plano horizontal (XZ) con deslizamiento suave.

use glam::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Aabb {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Resuelve la intersección de un círculo horizontal (cápsula del jugador) contra
/// todas las cajas sólidas de la casa sin detener el deslizamiento lateral.
pub fn resolve_horizontal(mut pos: Vec3, radius: f32, colliders: &[Aabb]) -> Vec3 {
    for _pass in 0..2 {
        for b in colliders {
            if pos.y > b.max[1] || (pos.y + 1.7) < b.min[1] {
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
                    // Empuja fuera por la cara más cercana si quedó dentro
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
}
