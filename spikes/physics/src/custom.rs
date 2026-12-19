//! The custom alternative: a craft is one rigid body while it is in one
//! piece, as in most rocket games. Each joint's load is worked out from the
//! craft's acceleration and the mass above it, which is what break-up and the
//! stress overlay need. Plain arithmetic in a fixed order, so it is
//! deterministic by construction. Parts only become separate bodies when a
//! joint breaks or a stage separates.

use crate::{PARTS, TICKS, Timing, time_steps};
use sandbox_core::hash::StateHasher;

struct Part {
    mass: f64,
    /// Height of the part's centre above the craft's base, m.
    offset: f64,
    joint_strength_n: f64,
}

pub fn run() -> (Timing, u64, String) {
    let parts: Vec<Part> = (0..PARTS)
        .map(|i| Part {
            mass: 100.0,
            offset: 0.5 + i as f64,
            joint_strength_n: 1.0e7,
        })
        .collect();
    let total_mass: f64 = parts.iter().map(|p| p.mass).sum();
    let g = 9.81;
    let dt = 1.0 / 60.0;
    let (mut y, mut vy) = (0.0f64, 0.0f64);
    let mut loads = vec![0.0f64; PARTS];
    let mut broken = None;
    let mut tick = 0;
    let timing = time_steps(|| {
        let thrust = if tick >= TICKS / 3 {
            1.5 * total_mass * g
        } else {
            0.0
        };
        // Rigid-body motion of the whole craft, with the pad holding it up.
        let mut a = thrust / total_mass - g;
        if y <= 0.0 && a < 0.0 {
            a = 0.0;
        }
        vy += a * dt;
        y = (y + vy * dt).max(0.0);
        // Load on each joint: the parts above it must be accelerated at a + g.
        let mut above = 0.0;
        for i in (1..PARTS).rev() {
            above += parts[i].mass;
            loads[i] = above * (a + g);
            if broken.is_none() && loads[i] > parts[i].joint_strength_n {
                broken = Some(i);
            }
        }
        tick += 1;
    });
    let mut h = StateHasher::default();
    h.f64(y);
    h.f64(vy);
    for l in &loads {
        h.f64(*l);
    }
    let _ = parts[PARTS - 1].offset;
    (
        timing,
        h.finish(),
        "0 m: one rigid body until a joint breaks".to_owned(),
    )
}
