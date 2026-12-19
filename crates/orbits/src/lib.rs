//! Rails orbits: closed-form Kepler orbits for bodies and vessels far from the player.
//!
//! A rails orbit is evaluated at an absolute time, never stepped, so time warp
//! of 100,000 times costs the same as real time and never drifts. Handover to
//! full physics takes the rails state at one tick; handover back builds an
//! orbit from the physics state. Elliptic orbits only in the spike; escape
//! trajectories come with sphere-of-influence handover in phase 2.

use sandbox_core::det_math;
use sandbox_core::vec3::Vec3;

/// Earth's standard gravitational parameter, m³/s² (IERS value).
pub const EARTH_MU: f64 = 3.986_004_418e14;

/// Earth's mean radius in metres (NASA Earth fact sheet: 6,371 km).
pub const EARTH_MEAN_RADIUS_M: f64 = 6_371_000.0;

const TAU: f64 = core::f64::consts::TAU;

/// Speed of a circular orbit of radius `r` metres around a body with parameter `mu`.
#[must_use]
pub fn circular_speed(mu: f64, r: f64) -> f64 {
    (mu / r).sqrt()
}

/// Why a state cannot be put on rails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailsError {
    /// Eccentricity of 1 or more: the craft escapes. Handled in phase 2.
    NotElliptic,
    /// Position or velocity is zero or not finite.
    Degenerate,
}

/// An elliptic Kepler orbit, stored as its perifocal frame and timing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    pub mu: f64,
    /// Semi-major axis, m.
    pub a: f64,
    /// Eccentricity, 0 <= e < 1.
    pub e: f64,
    /// Unit vector to periapsis.
    pub p: Vec3,
    /// Unit vector 90 degrees ahead of periapsis in the orbit plane.
    pub q: Vec3,
    /// Mean anomaly at `epoch`, radians.
    pub mean_anomaly_at_epoch: f64,
    /// Time of the state the orbit was built from, s.
    pub epoch: f64,
}

impl Orbit {
    /// Builds the orbit through position `r` and velocity `v` at time `epoch`.
    pub fn from_state(mu: f64, r: Vec3, v: Vec3, epoch: f64) -> Result<Self, RailsError> {
        let rl = r.length();
        if rl.is_nan() || rl <= 0.0 || !r.is_finite() || !v.is_finite() {
            return Err(RailsError::Degenerate);
        }
        let h = r.cross(v);
        let hl = h.length();
        if hl.is_nan() || hl <= 0.0 {
            return Err(RailsError::Degenerate);
        }
        let energy = v.dot(v) * 0.5 - mu / rl;
        if energy >= 0.0 {
            return Err(RailsError::NotElliptic);
        }
        let a = -mu / (2.0 * energy);
        let e_vec = v.cross(h) * (1.0 / mu) - r * (1.0 / rl);
        let e = e_vec.length();
        if e >= 1.0 {
            return Err(RailsError::NotElliptic);
        }
        let w = h * (1.0 / hl);
        // A circular orbit has no periapsis: measure from the current position.
        let p = if e > 1e-11 {
            e_vec * (1.0 / e)
        } else {
            r * (1.0 / rl)
        };
        let q = w.cross(p);
        // True anomaly from the in-plane coordinates, then eccentric and mean anomaly.
        let nu = det_math::atan2(r.dot(q), r.dot(p));
        let ecc = 2.0
            * det_math::atan2(
                ((1.0 - e) / (1.0 + e)).sqrt() * det_math::sin(nu * 0.5),
                det_math::cos(nu * 0.5),
            );
        let m = wrap(ecc - e * det_math::sin(ecc));
        Ok(Orbit {
            mu,
            a,
            e,
            p,
            q,
            mean_anomaly_at_epoch: m,
            epoch,
        })
    }

    /// Orbital period, s.
    #[must_use]
    pub fn period(&self) -> f64 {
        TAU * (self.a * self.a * self.a / self.mu).sqrt()
    }

    /// Periapsis and apoapsis radii, m.
    #[must_use]
    pub fn apsides(&self) -> (f64, f64) {
        (self.a * (1.0 - self.e), self.a * (1.0 + self.e))
    }

    /// Position and velocity at absolute time `t`.
    #[must_use]
    pub fn state_at(&self, t: f64) -> (Vec3, Vec3) {
        let n = (self.mu / (self.a * self.a * self.a)).sqrt();
        // Whole orbits since the epoch are removed before multiplying, so a
        // long warp does not lose precision in the angle.
        let dt = t - self.epoch;
        let period = TAU / n;
        let orbits = (dt / period).floor();
        let m = wrap(self.mean_anomaly_at_epoch + n * (dt - orbits * period));
        let ecc = solve_kepler(m, self.e);
        let (s, c) = (det_math::sin(ecc), det_math::cos(ecc));
        let b = (1.0 - self.e * self.e).sqrt();
        let r_len = self.a * (1.0 - self.e * c);
        let pos = self.p * (self.a * (c - self.e)) + self.q * (self.a * b * s);
        let k = (self.mu * self.a).sqrt() / r_len;
        let vel = self.p * (-k * s) + self.q * (k * b * c);
        (pos, vel)
    }
}

/// Wraps an angle into [0, 2π).
fn wrap(x: f64) -> f64 {
    let r = x % TAU;
    if r < 0.0 { r + TAU } else { r }
}

/// Solves Kepler's equation E - e sin E = M with a fixed number of Newton
/// steps, so the work and the result are the same on every machine.
#[must_use]
pub fn solve_kepler(m: f64, e: f64) -> f64 {
    let mut ecc = if e < 0.8 { m } else { core::f64::consts::PI };
    for _ in 0..30 {
        let f = ecc - e * det_math::sin(ecc) - m;
        let fp = 1.0 - e * det_math::cos(ecc);
        let step = f / fp;
        ecc -= step;
        if step.abs() < 1e-15 {
            break;
        }
    }
    ecc
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_core::STEP_SECONDS;

    fn leo() -> Orbit {
        let r = EARTH_MEAN_RADIUS_M + 300_000.0;
        let v = circular_speed(EARTH_MU, r);
        Orbit::from_state(
            EARTH_MU,
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, v, 0.0),
            0.0,
        )
        .unwrap()
    }

    /// Reference from the stack doc: a 300 km orbit is about 7.7 km/s.
    #[test]
    fn low_earth_orbit_speed() {
        let v = circular_speed(EARTH_MU, EARTH_MEAN_RADIUS_M + 300_000.0);
        assert!((7_700.0..7_800.0).contains(&v), "v = {v} m/s");
    }

    /// The spike test: a 300 km orbit at 100,000 times warp. Each 1/60 s
    /// frame advances 1,666.7 s of orbit, and every frame's state must lie on
    /// the reference orbit: about 7.7 km/s, about 90 minutes.
    #[test]
    fn warp_100000_matches_the_300_km_reference() {
        let orbit = leo();
        let minutes = orbit.period() / 60.0;
        assert!((90.0..91.0).contains(&minutes), "period {minutes} min");
        let r0 = EARTH_MEAN_RADIUS_M + 300_000.0;
        let v0 = circular_speed(EARTH_MU, r0);
        let dt = 100_000.0 * STEP_SECONDS;
        let mut t = 0.0;
        for _ in 0..(60 * 60 * 24 * 30) / 1_000 {
            // about a month of orbits in big jumps
            t += dt;
            let (p, v) = orbit.state_at(t);
            assert!(
                (p.length() - r0).abs() < 1e-3,
                "radius drift {} m at t={t}",
                p.length() - r0
            );
            assert!((v.length() - v0).abs() < 1e-6, "speed drift at t={t}");
        }
    }

    #[test]
    fn one_period_returns_to_the_start() {
        let orbit = leo();
        let (p0, _) = orbit.state_at(0.0);
        for k in [1.0, 10.0, 1000.0] {
            let (p, _) = orbit.state_at(k * orbit.period());
            assert!(
                (p - p0).length() < 1e-2 * k.max(1.0),
                "after {k} orbits: {} m",
                (p - p0).length()
            );
        }
    }

    #[test]
    fn eccentric_orbit_obeys_vis_viva_and_round_trips() {
        let r = EARTH_MEAN_RADIUS_M + 300_000.0;
        let v = circular_speed(EARTH_MU, r) * 1.2; // apoapsis well above periapsis
        let orbit = Orbit::from_state(
            EARTH_MU,
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, v, 1_000.0),
            0.0,
        )
        .unwrap();
        assert!(orbit.e > 0.3 && orbit.e < 1.0, "e = {}", orbit.e);
        for t in [0.0, 600.0, 3_000.0, 12_345.6] {
            let (p, vel) = orbit.state_at(t);
            let viva = (EARTH_MU * (2.0 / p.length() - 1.0 / orbit.a)).sqrt();
            assert!((vel.length() - viva).abs() < 1e-6, "vis-viva at t={t}");
            // Rebuilding from that state gives the same orbit.
            let again = Orbit::from_state(EARTH_MU, p, vel, t).unwrap();
            assert!((again.a - orbit.a).abs() < 1e-3 && (again.e - orbit.e).abs() < 1e-10);
        }
        let (rp, _) = orbit.apsides();
        assert!((rp - r).abs() < 1e-3);
    }

    #[test]
    fn kepler_solver_converges_at_high_eccentricity() {
        for e in [0.0, 0.5, 0.9, 0.99] {
            for i in 0..100 {
                let m = f64::from(i) * TAU / 100.0;
                let ecc = solve_kepler(m, e);
                assert!(
                    (ecc - e * det_math::sin(ecc) - m).abs() < 1e-12,
                    "e={e} m={m}"
                );
            }
        }
    }

    /// Handover: take the rails state, fly 60 s with the same semi-implicit
    /// physics step the core uses, and land back on the rails orbit.
    #[test]
    fn rails_to_physics_handover_stays_on_the_orbit() {
        let orbit = leo();
        let t0 = 1_234.5;
        let (mut p, mut v) = orbit.state_at(t0);
        for _ in 0..3_600 {
            let r = p.length();
            let a = p * (-EARTH_MU / (r * r * r));
            v += a * STEP_SECONDS;
            p += v * STEP_SECONDS;
        }
        let (pr, _) = orbit.state_at(t0 + 60.0);
        assert!(
            (p - pr).length() < 50.0,
            "physics drifted {} m from rails in 60 s",
            (p - pr).length()
        );
    }

    /// Cross-platform check: CI runs this on all four OSes, and the exact bits
    /// of a state a month into a warped eccentric orbit must agree.
    #[test]
    fn rails_state_is_identical_on_every_platform() {
        let r = EARTH_MEAN_RADIUS_M + 300_000.0;
        let v = circular_speed(EARTH_MU, r) * 1.2;
        let orbit = Orbit::from_state(
            EARTH_MU,
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, v, 1_000.0),
            0.0,
        )
        .unwrap();
        let (p, vel) = orbit.state_at(2_592_000.0);
        let bits = [p.x, p.y, p.z, vel.x, vel.y, vel.z].map(f64::to_bits);
        assert_eq!(bits, PINNED, "{bits:#018x?}");
    }

    const PINNED: [u64; 6] = [
        0xc170_1423_e97f_4dcd,
        0x4150_98af_3cd9_8dfd,
        0x411c_a094_5a65_6884,
        0xc099_23c4_1348_352d,
        0xc0a9_6e1f_2a40_722b,
        0xc075_eeac_2c67_da41,
    ];

    #[test]
    fn escape_and_degenerate_states_are_refused() {
        let r = EARTH_MEAN_RADIUS_M + 300_000.0;
        let v_escape = (2.0 * EARTH_MU / r).sqrt();
        assert_eq!(
            Orbit::from_state(
                EARTH_MU,
                Vec3::new(r, 0.0, 0.0),
                Vec3::new(0.0, v_escape * 1.01, 0.0),
                0.0
            ),
            Err(RailsError::NotElliptic)
        );
        assert_eq!(
            Orbit::from_state(
                EARTH_MU,
                Vec3::new(r, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                0.0
            ),
            Err(RailsError::Degenerate)
        );
    }
}
