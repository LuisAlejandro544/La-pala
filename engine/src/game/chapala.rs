//! Lógica modular de la secuencia **Carnicería Chapala**:
//! - Solicitudes de empleo patrullando por la ciudad y persiguiendo al jugador al acercarse.
//! - Cálculo del medidor "Ganas de chambear" (0% -> 100%):
//!   * +1% cada 3 segundos al mirar cualquier solicitud visible.
//!   * +5% cuando una solicitud atrapa al jugador y lanza el screamer de pie.
//! - Atenuación espacial del audio AM en bucle de la radio vintage.

use super::physics::{self, Aabb};
use crate::assets::{ChapalaManifest, PatrolSpawn, WalkSurface};
use glam::{Vec2, Vec3};

pub const WORK_METER_MAX: f32 = 100.0;
/// Ritmo exacto pedido: +1% cada 3 segundos mirando una solicitud de empleo.
pub const WORK_GAIN_PER_SEC: f32 = 1.0 / 3.0;
/// Penalización al ser atrapado por una solicitud (screamer sin caer al suelo).
pub const SCREAMER_WORK_PENALTY: f32 = 5.0;
pub const CHAPALA_CUTSCENE_SECS: f32 = 5.2;
pub const CHAPALA_INSULT_AT_SECS: f32 = 2.35;
pub const CHAPALA_SCREAMER_SECS: f32 = 1.20;
pub const CHAPALA_SCREAMER_COOLDOWN: f32 = 2.6;
pub const PATROL_DETECT_RADIUS: f32 = 14.5;
pub const PATROL_SPEED: f32 = 1.85;
pub const CHASE_SPEED: f32 = 2.72;
pub const CATCH_RADIUS: f32 = 0.90;
pub const GAZE_MAX_DIST: f32 = 18.0;
pub const GAZE_MIN_DOT: f32 = 0.86;
pub const RADIO_MAX_DIST: f32 = 26.0;

#[derive(Debug, Clone)]
pub struct RoamingJob {
    pub pos: Vec3,
    pub waypoints: Vec<Vec3>,
    pub next_wp: usize,
    pub chasing: bool,
}

impl RoamingJob {
    pub fn from_spawns(spawns: &[PatrolSpawn]) -> Vec<Self> {
        let mut out = Vec::with_capacity(spawns.len());
        for sp in spawns {
            if sp.points.is_empty() {
                continue;
            }
            let waypoints: Vec<Vec3> = sp.points.iter().map(|p| Vec3::from_array(*p)).collect();
            let pos = waypoints[0];
            let next_wp = if waypoints.len() > 1 { 1 } else { 0 };
            out.push(Self {
                pos,
                waypoints,
                next_wp,
                chasing: false,
            });
        }
        out
    }
}

/// Rutas de patrullaje de respaldo sincronizadas con `tools/build_city.py`.
pub fn default_patrol_spawns() -> Vec<PatrolSpawn> {
    vec![
        PatrolSpawn {
            points: vec![
                [-14.0, 1.38, 16.0],
                [-14.0, 1.38, 46.0],
                [-14.0, 1.38, -20.0],
            ],
        },
        PatrolSpawn {
            points: vec![
                [18.0, 1.38, 16.0],
                [42.0, 1.38, 16.0],
                [18.0, 1.38, 48.0],
            ],
        },
        PatrolSpawn {
            points: vec![
                [-28.0, 1.38, 16.0],
                [-48.0, 1.38, 16.0],
                [-28.0, 1.38, -16.0],
            ],
        },
        PatrolSpawn {
            points: vec![
                [-38.0, 1.38, -2.0],
                [-20.0, 1.38, -21.0],
                [12.0, 1.38, -21.0],
            ],
        },
        PatrolSpawn {
            points: vec![
                [10.0, 1.38, 49.0],
                [-14.0, 1.38, 49.0],
                [34.0, 1.38, 49.0],
            ],
        },
    ]
}

/// Comprueba si la posición horizontal/vertical del jugador entró en el umbral de la carnicería.
pub fn is_inside_trigger(pos: Vec3, chapala: Option<&ChapalaManifest>) -> bool {
    let (bmin, bmax) = if let Some(c) = chapala {
        (Vec3::from_array(c.entry_trigger_min), Vec3::from_array(c.entry_trigger_max))
    } else {
        (Vec3::new(-0.3, 0.0, 24.8), Vec3::new(2.8, 3.0, 29.0))
    };
    pos.x >= bmin.x
        && pos.x <= bmax.x
        && pos.y >= bmin.y - 0.5
        && pos.y <= bmax.y + 0.5
        && pos.z >= bmin.z
        && pos.z <= bmax.z
}

/// Incrementa el medidor de "ganas de chambear" respetando `[0..=100]` y devuelve si se llenó.
pub fn add_work_meter(current: f32, delta: f32) -> (f32, bool) {
    let next = (current + delta).clamp(0.0, WORK_METER_MAX);
    (next, next >= WORK_METER_MAX)
}

/// Calcula el volumen espacial del bucle de radio AM vintage según distancia al mostrador.
pub fn radio_gain_for_distance(dist: f32) -> f32 {
    if dist >= RADIO_MAX_DIST {
        return 0.0;
    }
    let norm = 1.0 - (dist / RADIO_MAX_DIST).clamp(0.0, 1.0);
    // Fuerte dentro del local (~0.70), suave al acercarse desde la calle.
    (0.72 * norm * norm).clamp(0.0, 0.72)
}

/// Evalúa si la mirada del jugador apunta a una solicitud con línea de visión despejada.
pub fn is_looking_at_job(
    eye: Vec3,
    cam_forward: Vec3,
    job_center: Vec3,
    colliders: &[Aabb],
) -> bool {
    let to_job = job_center - eye;
    let dist = to_job.length();
    if dist <= 0.1 || dist > GAZE_MAX_DIST {
        return false;
    }
    let dir = to_job / dist;
    if dir.dot(cam_forward) < GAZE_MIN_DOT {
        return false;
    }
    physics::is_line_of_sight_clear(eye, job_center, colliders, 0.45)
}

/// Avanza una solicitud que patrulla la ciudad o persigue al jugador cuando lo detecta cerca.
pub fn advance_roaming_job(
    job: &mut RoamingJob,
    player_pos: Vec3,
    dt: f32,
    colliders: &[Aabb],
    surfaces: &[WalkSurface],
) {
    let dist_to_player = Vec2::new(player_pos.x - job.pos.x, player_pos.z - job.pos.z).length();
    // Histéresis simple: engancha a 14.5 m y suelta si te alejas más de 19.5 m
    if dist_to_player <= PATROL_DETECT_RADIUS {
        job.chasing = true;
    } else if dist_to_player >= PATROL_DETECT_RADIUS + 5.0 {
        job.chasing = false;
    }

    let (target, speed) = if job.chasing {
        (player_pos, CHASE_SPEED)
    } else if let Some(&wp) = job.waypoints.get(job.next_wp) {
        let wp_dist = Vec2::new(wp.x - job.pos.x, wp.z - job.pos.z).length();
        if wp_dist < 1.25 && job.waypoints.len() > 1 {
            job.next_wp = (job.next_wp + 1) % job.waypoints.len();
        }
        (job.waypoints[job.next_wp], PATROL_SPEED)
    } else {
        return;
    };

    job.pos = physics::advance_chaser(job.pos, target, speed, dt, 0.28, colliders, surfaces);
}

/// Aleja ligeramente al perseguidor tras un screamer para evitar bucles instantáneos al 100%.
pub fn push_away_after_screamer(pos: Vec3, player_pos: Vec3, colliders: &[Aabb]) -> Vec3 {
    let away = Vec3::new(pos.x - player_pos.x, 0.0, pos.z - player_pos.z);
    let dir = if away.length_squared() > 0.01 {
        away.normalize()
    } else {
        Vec3::new(0.0, 0.0, 1.0)
    };
    let mut pushed = physics::move_with_sliding(pos, dir * 3.8, 0.28, colliders);
    pushed.y = pos.y;
    pushed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barra_ganas_de_chambear_sube_1_por_ciento_cada_3_segundos() {
        let (v, full) = add_work_meter(0.0, WORK_GAIN_PER_SEC * 3.0);
        assert!((v - 1.0).abs() < 0.001);
        assert!(!full);
    }

    #[test]
    fn screamer_suma_5_por_ciento_y_derrota_exactamente_al_100() {
        let (v1, f1) = add_work_meter(10.0, SCREAMER_WORK_PENALTY);
        assert!((v1 - 15.0).abs() < 0.001);
        assert!(!f1);

        let (v2, f2) = add_work_meter(97.0, SCREAMER_WORK_PENALTY);
        assert!((v2 - 100.0).abs() < 0.001);
        assert!(f2);
    }

    #[test]
    fn radio_se_escucha_fuerte_adentro_y_calla_lejos() {
        assert!(radio_gain_for_distance(1.5) > 0.55);
        assert!(radio_gain_for_distance(10.0) > 0.15);
        assert_eq!(radio_gain_for_distance(30.0), 0.0);
    }

    #[test]
    fn mirar_solicitud_requiere_angulo_y_sin_pared() {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let fwd = Vec3::new(0.0, 0.0, 1.0);
        let front = Vec3::new(0.0, 1.5, 6.0);
        let side = Vec3::new(6.0, 1.5, 0.0);
        let wall = Aabb {
            min: [-2.0, 0.0, 2.8],
            max: [2.0, 3.0, 3.2],
        };

        assert!(is_looking_at_job(eye, fwd, front, &[]));
        assert!(!is_looking_at_job(eye, fwd, side, &[]));
        assert!(!is_looking_at_job(eye, fwd, front, &[wall]));
    }

    #[test]
    fn solicitud_patrulla_persigue_cuando_el_jugador_se_acerca() {
        let mut jobs = RoamingJob::from_spawns(&[PatrolSpawn {
            points: vec![[0.0, 1.38, 0.0], [20.0, 1.38, 0.0]],
        }]);
        let job = &mut jobs[0];

        advance_roaming_job(job, Vec3::new(30.0, 0.0, 0.0), 0.1, &[], &[]);
        assert!(!job.chasing);

        advance_roaming_job(job, Vec3::new(8.0, 0.0, 0.0), 0.1, &[], &[]);
        assert!(job.chasing);
    }
}
