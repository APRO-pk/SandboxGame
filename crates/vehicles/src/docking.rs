//! Docking: a chaser closing on a target in a circular orbit.
//!
//! Motion is in the target's frame (Clohessy-Wiltshire / Hill's equations):
//! x points up (away from the Earth), y along the orbit (the direction the
//! target flies), z out of the orbit plane, and n is the target's mean
//! motion. In that frame orbital mechanics shows its odd side: push forward
//! and you rise and fall behind; push back and you drop and pull ahead.
//!
//!   x'' = 3 n^2 x + 2 n y' + ax
//!   y'' = -2 n x'          + ay
//!   z'' = -n^2 z           + az
//!
//! Steps are 1/60 s with fourth-order Runge-Kutta, so a run replays exactly.

use sandbox_core::hash::StateHasher;
use sandbox_orbits::{EARTH_MEAN_RADIUS_M, EARTH_MU};

pub const DT_S: f64 = 1.0 / 60.0;
/// A docking port catches the chaser within this distance, m.
pub const CAPTURE_M: f64 = 0.3;
/// Slower than this along the port axis is a soft dock, m/s.
pub const SOFT_CLOSING_M_S: f64 = 0.3;
/// Sideways drift the port can take, m/s.
pub const SOFT_LATERAL_M_S: f64 = 0.1;

/// The chaser's thrusters, as an acceleration in the target frame, m/s^2.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Thrust {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Flying,
    Docked {
        t_s: f64,
    },
    /// Hit the target too fast.
    Bumped {
        t_s: f64,
        closing_m_s: f64,
    },
}

/// Relative motion of the chaser.
#[derive(Clone, Debug, PartialEq)]
pub struct Approach {
    /// Mean motion of the target, rad/s.
    pub n: f64,
    pub t_s: f64,
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    /// Delta-v spent on the thrusters, m/s.
    pub spent_m_s: f64,
    pub outcome: Outcome,
}

/// Mean motion of a circular orbit at `altitude_m` around the Earth, rad/s.
#[must_use]
pub fn mean_motion(altitude_m: f64) -> f64 {
    let r = EARTH_MEAN_RADIUS_M + altitude_m;
    (EARTH_MU / (r * r * r)).sqrt()
}

fn deriv(n: f64, p: [f64; 3], v: [f64; 3], a: Thrust) -> ([f64; 3], [f64; 3]) {
    (
        v,
        [
            3.0 * n * n * p[0] + 2.0 * n * v[1] + a.x,
            -2.0 * n * v[0] + a.y,
            -n * n * p[2] + a.z,
        ],
    )
}

fn add(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

impl Approach {
    /// A chaser at `pos` (m) moving at `vel` (m/s) relative to a target at
    /// `altitude_m`.
    #[must_use]
    pub fn new(altitude_m: f64, pos: [f64; 3], vel: [f64; 3]) -> Self {
        Approach {
            n: mean_motion(altitude_m),
            t_s: 0.0,
            pos,
            vel,
            spent_m_s: 0.0,
            outcome: Outcome::Flying,
        }
    }

    #[must_use]
    pub fn distance_m(&self) -> f64 {
        let p = self.pos;
        (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
    }

    /// Closing speed toward the target (positive when closing), m/s.
    #[must_use]
    pub fn closing_m_s(&self) -> f64 {
        let d = self.distance_m();
        if d == 0.0 {
            return 0.0;
        }
        -(self.pos[0] * self.vel[0] + self.pos[1] * self.vel[1] + self.pos[2] * self.vel[2]) / d
    }

    /// Speed across the line to the target, m/s.
    #[must_use]
    pub fn lateral_m_s(&self) -> f64 {
        let v = self.vel;
        let speed2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        let c = self.closing_m_s();
        (speed2 - c * c).max(0.0).sqrt()
    }

    /// One 1/60 s step.
    pub fn step(&mut self, a: Thrust) {
        if self.outcome != Outcome::Flying {
            return;
        }
        let (n, h) = (self.n, DT_S);
        let (p, v) = (self.pos, self.vel);
        let (k1p, k1v) = deriv(n, p, v, a);
        let (k2p, k2v) = deriv(n, add(p, k1p, h / 2.0), add(v, k1v, h / 2.0), a);
        let (k3p, k3v) = deriv(n, add(p, k2p, h / 2.0), add(v, k2v, h / 2.0), a);
        let (k4p, k4v) = deriv(n, add(p, k3p, h), add(v, k3v, h), a);
        for i in 0..3 {
            self.pos[i] += h / 6.0 * (k1p[i] + 2.0 * k2p[i] + 2.0 * k3p[i] + k4p[i]);
            self.vel[i] += h / 6.0 * (k1v[i] + 2.0 * k2v[i] + 2.0 * k3v[i] + k4v[i]);
        }
        self.spent_m_s += (a.x * a.x + a.y * a.y + a.z * a.z).sqrt() * h;
        self.t_s += h;
        if self.distance_m() < CAPTURE_M {
            let c = self.closing_m_s();
            self.outcome = if c < SOFT_CLOSING_M_S && self.lateral_m_s() < SOFT_LATERAL_M_S {
                Outcome::Docked { t_s: self.t_s }
            } else {
                Outcome::Bumped {
                    t_s: self.t_s,
                    closing_m_s: c,
                }
            };
        }
    }

    #[must_use]
    pub fn state_hash(&self) -> u64 {
        let mut h = StateHasher::default();
        h.f64(self.t_s);
        for i in 0..3 {
            h.f64(self.pos[i]);
            h.f64(self.vel[i]);
        }
        h.f64(self.spent_m_s);
        h.finish()
    }
}

/// A careful pilot: holds the line along the orbit (the "V-bar") behind the
/// target and closes at a speed that falls as the gap shrinks, ending at
/// 0.1 m/s. Thrust is capped at `max_accel` m/s^2.
#[must_use]
pub fn vbar_pilot(a: &Approach, max_accel: f64) -> Thrust {
    let (p, v, n) = (a.pos, a.vel, a.n);
    let d = a.distance_m();
    // Wanted speed toward the target along y.
    let want = (0.002 * d + 0.08).min(2.0);
    let want_vy = if p[1] < 0.0 { want } else { -want };
    let k = 0.5;
    // Cancel the orbital terms, then steer x and z to zero and vy to the wanted speed.
    let ax = -(3.0 * n * n * p[0] + 2.0 * n * v[1]) - k * (0.2 * p[0] + v[0]);
    let ay = 2.0 * n * v[0] + k * (want_vy - v[1]);
    let az = n * n * p[2] - k * (0.2 * p[2] + v[2]);
    let mag = (ax * ax + ay * ay + az * az).sqrt();
    let s = if mag > max_accel {
        max_accel / mag
    } else {
        1.0
    };
    Thrust {
        x: ax * s,
        y: ay * s,
        z: az * s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f64::consts::PI;

    #[test]
    fn pushing_forward_makes_you_rise_and_fall_behind() {
        // A 0.5 m/s push along the orbit, from on top of the target.
        let mut a = Approach::new(400_000.0, [0.0, 0.0, 0.0], [0.0, 0.5, 0.0]);
        a.pos = [0.0, -1000.0, 0.0];
        let start_y = a.pos[1];
        let half = (PI / a.n / DT_S) as u32;
        let mut top = 0.0f64;
        for _ in 0..half {
            a.step(Thrust::default());
            top = top.max(a.pos[0]);
        }
        // Half an orbit later it is about 4 v / n higher and has drifted back.
        let expect = 4.0 * 0.5 / a.n;
        assert!(
            (a.pos[0] - expect).abs() < 0.02 * expect,
            "x {} want {expect}",
            a.pos[0]
        );
        assert!(a.pos[1] < start_y, "y {} did not fall behind", a.pos[1]);
        assert!(top > 1000.0);
    }

    #[test]
    fn a_still_chaser_on_the_vbar_stays_put() {
        let mut a = Approach::new(400_000.0, [0.0, -200.0, 0.0], [0.0, 0.0, 0.0]);
        for _ in 0..60 * 600 {
            a.step(Thrust::default());
        }
        assert!((a.pos[1] + 200.0).abs() < 1e-6 && a.pos[0].abs() < 1e-6);
    }

    #[test]
    fn the_careful_pilot_docks_softly_from_200_m() {
        let mut a = Approach::new(400_000.0, [5.0, -200.0, 2.0], [0.0, 0.0, 0.0]);
        for _ in 0..60 * 3600 {
            let t = vbar_pilot(&a, 0.05);
            a.step(t);
            if a.outcome != Outcome::Flying {
                break;
            }
        }
        assert!(
            matches!(a.outcome, Outcome::Docked { .. }),
            "{:?} at {:?}",
            a.outcome,
            a.pos
        );
        assert!(a.spent_m_s < 10.0, "spent {} m/s", a.spent_m_s);
    }

    #[test]
    fn rushing_in_bumps_the_target() {
        let mut a = Approach::new(400_000.0, [0.0, -5.0, 0.0], [0.0, 1.0, 0.0]);
        for _ in 0..60 * 60 {
            a.step(Thrust::default());
        }
        assert!(matches!(a.outcome, Outcome::Bumped { closing_m_s, .. } if closing_m_s > 0.9));
    }

    #[test]
    fn the_same_inputs_give_the_same_hash() {
        let run = || {
            let mut a = Approach::new(400_000.0, [3.0, -100.0, 1.0], [0.0, 0.0, 0.0]);
            for _ in 0..6000 {
                let t = vbar_pilot(&a, 0.05);
                a.step(t);
            }
            a.state_hash()
        };
        assert_eq!(run(), run());
    }
}
