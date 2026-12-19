//! The spike's one-rocket world: a two-stage rocket flying from the pad over a
//! spherical Earth with gravity, an exponential atmosphere, drag, pressure-
//! dependent engine performance and small random gusts from the seeded
//! generator. Phase 2 replaces this with the real part-based world; the rules
//! it proves stay: a fixed step, inputs only, a seeded generator, a state hash,
//! and non-finite numbers treated as a failed run.

use crate::det_math;
use crate::hash::StateHasher;
use crate::rng::Rng;
use crate::vec3::Vec3;
use crate::{STEP_SECONDS, Tick};

/// Earth's gravitational parameter, m^3/s^2.
pub const EARTH_MU: f64 = 3.986_004_418e14;
/// Earth's mean radius, m.
pub const EARTH_RADIUS_M: f64 = 6_371_000.0;
/// Standard gravity, for converting specific impulse to exhaust speed.
pub const STANDARD_GRAVITY: f64 = 9.806_65;
/// Sea-level air density, kg/m^3.
const RHO0: f64 = 1.225;
/// Atmosphere scale height, m.
const SCALE_HEIGHT_M: f64 = 8_500.0;
/// Largest random gust acceleration, m/s^2, scaled by air density.
const GUST_MAX: f64 = 0.05;

/// One player input, held until the next one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    /// 0 = engines off, 255 = full thrust.
    pub throttle: u8,
    /// Pitch from local vertical towards east, in millidegrees.
    pub pitch_mdeg: i32,
    /// Fire the next stage separation on this tick.
    pub stage: bool,
}

/// A rocket stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    pub dry_kg: f64,
    pub propellant_kg: f64,
    pub thrust_vac_n: f64,
    pub isp_sl_s: f64,
    pub isp_vac_s: f64,
}

/// How the run is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    OnPad,
    Flying,
    Crashed,
    /// A position or velocity stopped being finite.
    Failed,
}

/// The whole simulated world for the spike.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub tick: Tick,
    pub rng: Rng,
    pub position: Vec3,
    pub velocity: Vec3,
    /// Stages from the bottom up. `active` indexes the lowest one still attached.
    pub stages: [Stage; 2],
    pub active: usize,
    pub payload_kg: f64,
    pub drag_area_m2: f64,
    pub drag_coefficient: f64,
    pub input: Input,
    pub status: Status,
}

impl World {
    /// The standard two-stage test rocket on the pad, at the equator.
    #[must_use]
    pub fn test_rocket(seed: u64) -> Self {
        World {
            tick: Tick(0),
            rng: Rng::new(seed),
            position: Vec3::new(0.0, EARTH_RADIUS_M, 0.0),
            velocity: Vec3::ZERO,
            stages: [
                Stage {
                    dry_kg: 4_000.0,
                    propellant_kg: 40_000.0,
                    thrust_vac_n: 1_000_000.0,
                    isp_sl_s: 280.0,
                    isp_vac_s: 310.0,
                },
                Stage {
                    dry_kg: 1_200.0,
                    propellant_kg: 10_000.0,
                    thrust_vac_n: 120_000.0,
                    isp_sl_s: 250.0,
                    isp_vac_s: 340.0,
                },
            ],
            active: 0,
            payload_kg: 500.0,
            drag_area_m2: 4.0,
            drag_coefficient: 0.3,
            input: Input::default(),
            status: Status::OnPad,
        }
    }

    /// Total mass of what is still attached, kg.
    #[must_use]
    pub fn mass_kg(&self) -> f64 {
        let mut m = self.payload_kg;
        for s in &self.stages[self.active.min(2)..] {
            m += s.dry_kg + s.propellant_kg;
        }
        m
    }

    /// Height above the mean radius, m.
    #[must_use]
    pub fn altitude_m(&self) -> f64 {
        self.position.length() - EARTH_RADIUS_M
    }

    /// Advances the world by one fixed step with `input`.
    pub fn step(&mut self, input: Input) {
        self.tick = self.tick.next();
        if matches!(self.status, Status::Crashed | Status::Failed) {
            return;
        }
        self.input = input;
        if input.stage && self.active < self.stages.len() {
            self.active += 1;
        }

        let r = self.position.length();
        let up = self.position * (1.0 / r);
        let east = Vec3::new(up.y, -up.x, 0.0);
        let altitude = r - EARTH_RADIUS_M;
        let pressure_ratio = det_math::exp(-altitude.max(0.0) / SCALE_HEIGHT_M);
        let density = RHO0 * pressure_ratio;
        let mass = self.mass_kg();

        // Gravity.
        let mut accel = up * (-EARTH_MU / (r * r));

        // Thrust from the active stage, along the commanded pitch.
        if let Some(stage) = self.stages.get_mut(self.active)
            && input.throttle > 0
            && stage.propellant_kg > 0.0
        {
            let throttle = f64::from(input.throttle) / 255.0;
            let mdot_full = stage.thrust_vac_n / (stage.isp_vac_s * STANDARD_GRAVITY);
            let burn = (mdot_full * throttle * STEP_SECONDS).min(stage.propellant_kg);
            let isp = stage.isp_vac_s - (stage.isp_vac_s - stage.isp_sl_s) * pressure_ratio;
            let thrust = burn / STEP_SECONDS * isp * STANDARD_GRAVITY;
            let pitch = f64::from(input.pitch_mdeg) * (core::f64::consts::PI / 180_000.0);
            let dir = up * det_math::cos(pitch) + east * det_math::sin(pitch);
            accel += dir * (thrust / mass);
            stage.propellant_kg -= burn;
        }

        // Drag against the air, which is still over this spike's non-rotating Earth.
        let speed = self.velocity.length();
        if speed > 0.0 {
            let drag = 0.5 * density * speed * speed * self.drag_coefficient * self.drag_area_m2;
            accel += self.velocity * (-drag / (mass * speed));
        }

        // Small sideways gusts, strongest in thick air, from the world's generator.
        let gust = self.rng.next_signed_unit() * GUST_MAX * pressure_ratio;
        accel += east * gust;

        // On the pad the ground holds the rocket until thrust beats gravity.
        if self.status == Status::OnPad {
            if accel.dot(up) <= 0.0 {
                return;
            }
            self.status = Status::Flying;
        }

        // Semi-implicit Euler: velocity first, then position with the new velocity.
        self.velocity += accel * STEP_SECONDS;
        self.position += self.velocity * STEP_SECONDS;

        if !self.position.is_finite() || !self.velocity.is_finite() {
            self.status = Status::Failed;
        } else if self.altitude_m() < 0.0 {
            self.status = Status::Crashed;
        }
    }

    /// Hash of the craft and world definition, without the seed or any state
    /// that changes in flight. A replay stores it so it is never re-run against
    /// a different rocket.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        let mut h = StateHasher::default();
        let start = World::test_rocket(0);
        for s in &start.stages {
            for v in [
                s.dry_kg,
                s.propellant_kg,
                s.thrust_vac_n,
                s.isp_sl_s,
                s.isp_vac_s,
            ] {
                h.f64(v);
            }
        }
        for v in [start.payload_kg, start.drag_area_m2, start.drag_coefficient] {
            h.f64(v);
        }
        h.finish()
    }

    /// The state hash: every field that can affect the future, in a fixed order.
    #[must_use]
    pub fn state_hash(&self) -> u64 {
        let mut h = StateHasher::default();
        h.u64(self.tick.0);
        h.u64(self.rng.state());
        for v in [self.position, self.velocity] {
            h.f64(v.x);
            h.f64(v.y);
            h.f64(v.z);
        }
        h.u64(self.active as u64);
        for s in &self.stages {
            h.f64(s.propellant_kg);
        }
        h.u64(u64::from(self.input.throttle));
        h.u64(u64::from(self.input.pitch_mdeg as u32));
        h.u64(match self.status {
            Status::OnPad => 0,
            Status::Flying => 1,
            Status::Crashed => 2,
            Status::Failed => 3,
        });
        h.finish()
    }
}

/// The orbit the scripted flight aims for: 300 km, circular.
pub const TARGET_ALTITUDE_M: f64 = 300_000.0;

impl World {
    /// Lowest and highest altitude of the current orbit, m, or `None` if the
    /// craft is on an escape path. Two-body, around Earth's centre.
    #[must_use]
    pub fn apsides_altitude_m(&self) -> Option<(f64, f64)> {
        let r = self.position.length();
        let v2 = self.velocity.dot(self.velocity);
        let energy = v2 * 0.5 - EARTH_MU / r;
        if energy >= 0.0 {
            return None;
        }
        let a = -EARTH_MU / (2.0 * energy);
        let h = self.position.cross(self.velocity).length();
        let e2 = 1.0 + 2.0 * energy * h * h / (EARTH_MU * EARTH_MU);
        let e = e2.max(0.0).sqrt();
        Some((
            a * (1.0 - e) - EARTH_RADIUS_M,
            a * (1.0 + e) - EARTH_RADIUS_M,
        ))
    }

    /// Vertical speed, m/s: positive going up.
    #[must_use]
    pub fn vertical_speed_m_s(&self) -> f64 {
        self.velocity.dot(self.position.normalized())
    }
}

/// The scripted flight the app and CI fly, from the pad to a 300 km orbit.
/// It reads only the world, so a replay of its inputs is the same flight.
///
/// 1. Ten seconds straight up, then a gravity turn on the first stage.
/// 2. Stage when the first stage runs dry.
/// 3. The upper stage holds a climb rate that eases into 300 km and burns
///    until the low point of the orbit is within 10 km of the target.
/// 4. Engines off: the craft coasts in orbit, and only burns again if its
///    low point falls below 280 km.
#[must_use]
pub fn scripted_input(world: &World) -> Input {
    let alt = world.altitude_m();
    let deg = |d: f64| (d * 1000.0) as i32;
    if world.active == 0 {
        if world.stages[0].propellant_kg <= 0.0 {
            return Input {
                throttle: 0,
                pitch_mdeg: world.input.pitch_mdeg,
                stage: true,
            };
        }
        let pitch = if world.tick.0 < 600 {
            0.0
        } else {
            let u = ((alt - 1_000.0) / 60_000.0).clamp(0.0, 1.0);
            75.0 * u.sqrt()
        };
        return Input {
            throttle: 255,
            pitch_mdeg: deg(pitch),
            stage: false,
        };
    }
    let Some((low, high)) = world.apsides_altitude_m() else {
        return Input {
            throttle: 0,
            pitch_mdeg: deg(90.0),
            stage: false,
        };
    };
    let climb = world.vertical_speed_m_s();
    let coast = Input {
        throttle: 0,
        pitch_mdeg: deg(90.0),
        stage: false,
    };
    // Hysteresis on the last input: a burn stops once the low point reaches
    // 290 km, and a coasting craft only burns again if it falls below 280 km.
    let burning = world.input.throttle > 0;
    let floor = if burning { 10_000.0 } else { 20_000.0 };
    if low >= TARGET_ALTITUDE_M - floor {
        return coast;
    }
    if high < TARGET_ALTITUDE_M && alt < TARGET_ALTITUDE_M - 50_000.0 {
        // Raise the high point, pitched 20 degrees above the horizon.
        return Input {
            throttle: 255,
            pitch_mdeg: deg(70.0),
            stage: false,
        };
    }
    if climb > 30.0 {
        return coast;
    }
    // Circularise near the high point, holding the climb rate at zero.
    let tilt = (-climb * 0.5).clamp(-30.0, 30.0);
    Input {
        throttle: 255,
        pitch_mdeg: deg(90.0 - tilt),
        stage: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fly(seed: u64, ticks: u64) -> World {
        let mut w = World::test_rocket(seed);
        for _ in 0..ticks {
            let input = scripted_input(&w);
            w.step(input);
        }
        w
    }

    #[test]
    fn non_finite_state_fails_the_run() {
        let mut w = World::test_rocket(1);
        w.step(scripted_input(&w));
        w.velocity = Vec3::new(f64::NAN, 0.0, 0.0);
        w.step(scripted_input(&w));
        assert_eq!(w.status, Status::Failed);
        let h = w.state_hash();
        w.step(scripted_input(&w));
        assert_eq!(w.status, Status::Failed, "a failed run stays failed");
        assert_ne!(h, w.state_hash(), "only the tick moves");
    }

    #[test]
    fn lifts_off_and_climbs() {
        let w = fly(1, 3_000);
        assert_eq!(w.status, Status::Flying);
        assert!(w.altitude_m() > 5_000.0, "altitude {}", w.altitude_m());
    }

    #[test]
    fn same_inputs_same_hash() {
        assert_eq!(fly(7, 2_000).state_hash(), fly(7, 2_000).state_hash());
    }

    #[test]
    fn seed_changes_the_run() {
        assert_ne!(fly(7, 2_000).state_hash(), fly(8, 2_000).state_hash());
    }

    /// Ticks the golden flight runs: 11 minutes, ending in orbit.
    pub const ORBIT_TICKS: u64 = 40_000;

    #[test]
    fn scripted_flight_reaches_a_300_km_orbit() {
        let w = fly(0x5A4D_B0C5, ORBIT_TICKS);
        assert_eq!(w.status, Status::Flying);
        let (low, high) = w.apsides_altitude_m().expect("bound orbit");
        assert!((285_000.0..=305_000.0).contains(&low), "low point {low}");
        assert!((285_000.0..=305_000.0).contains(&high), "high point {high}");
        assert_eq!(w.input.throttle, 0, "engines off in orbit");
    }

    #[test]
    fn the_orbit_holds_for_two_full_orbits() {
        // About 5,430 s an orbit at 300 km: run 11,000 s after reaching it.
        let mut w = fly(0x5A4D_B0C5, ORBIT_TICKS);
        let (mut lowest, mut highest) = (f64::MAX, f64::MIN);
        for _ in 0..660_000 {
            let i = scripted_input(&w);
            w.step(i);
            lowest = lowest.min(w.altitude_m());
            highest = highest.max(w.altitude_m());
        }
        assert_eq!(w.status, Status::Flying);
        assert!(
            lowest > 285_000.0 && highest < 305_000.0,
            "{lowest} to {highest}"
        );
    }

    /// The cross-platform check. CI runs this on Windows, macOS ARM, macOS
    /// Intel and Linux: if any of them computes a different bit anywhere in
    /// the flight to orbit, the hash differs and the test fails there.
    #[test]
    fn golden_hash_in_orbit() {
        let w = fly(0x5A4D_B0C5, ORBIT_TICKS);
        assert_eq!(
            w.state_hash(),
            GOLDEN_ORBIT,
            "hash {:#018x}",
            w.state_hash()
        );
    }

    const GOLDEN_ORBIT: u64 = 0x575f_b5e6_aee6_c4c6;
}
