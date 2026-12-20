//! The burn planner: pick a moment on the orbit and a change of speed
//! (forward along the path, or out from the planet), see the orbit it makes
//! before flying it, and let the autopilot fly it.

use sandbox_core::flight::Flight;
use sandbox_core::rocket::{EARTH_RADIUS_M, Input};
use sandbox_core::vec3::Vec3;
use sandbox_core::{Tick, det_math};
use sandbox_orbits::{EARTH_MU, Orbit};

/// A planned burn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// The middle of the burn.
    pub at_tick: u64,
    /// Change of speed along the direction of flight, m/s (negative slows).
    pub prograde_m_s: f64,
    /// Change of speed straight out from the planet, m/s.
    pub radial_m_s: f64,
}

impl Plan {
    #[must_use]
    pub fn delta_v_m_s(&self) -> f64 {
        det_math::hypot(self.prograde_m_s, self.radial_m_s)
    }
}

/// Where the planned burn leaves the craft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prediction {
    pub orbit: Orbit,
    /// Low and high point above the surface, m; the high point is infinite
    /// when the burn escapes.
    pub low_m: f64,
    pub high_m: f64,
    /// How long the burn takes at full throttle with the engines now lit, s;
    /// `None` if they cannot give that much.
    pub burn_s: Option<f64>,
}

/// The orbit the craft is on now, ignoring the air.
#[must_use]
pub fn current_orbit(f: &Flight) -> Option<Orbit> {
    Orbit::from_state(EARTH_MU, f.position, f.velocity, f.tick.seconds()).ok()
}

/// Seconds until the orbit next reaches its high (`true`) or low point.
#[must_use]
pub fn time_to_apsis(o: &Orbit, now_s: f64, high: bool) -> Option<f64> {
    if o.is_hyperbolic() {
        return if high {
            None
        } else {
            Some(time_to_periapsis_hyp(o, now_s))
        };
    }
    let n = (o.mu / (o.a * o.a * o.a)).sqrt();
    let tau = core::f64::consts::TAU;
    let m_now = (o.mean_anomaly_at_epoch + n * (now_s - o.epoch)).rem_euclid(tau);
    let target = if high { core::f64::consts::PI } else { 0.0 };
    Some((target - m_now).rem_euclid(tau) / n)
}

fn time_to_periapsis_hyp(o: &Orbit, now_s: f64) -> f64 {
    let neg_a = -o.a;
    let n = (o.mu / (neg_a * neg_a * neg_a)).sqrt();
    let m_now = o.mean_anomaly_at_epoch + n * (now_s - o.epoch);
    (-m_now / n).max(0.0)
}

/// The tick of the next high or low point.
#[must_use]
pub fn apsis_tick(f: &Flight, high: bool) -> Option<u64> {
    let o = current_orbit(f)?;
    let dt = time_to_apsis(&o, f.tick.seconds(), high)?;
    Some(f.tick.0 + (dt * 60.0).round() as u64)
}

/// Prograde and radial unit vectors for a state.
fn directions(position: Vec3, velocity: Vec3) -> (Vec3, Vec3) {
    (velocity.normalized(), position.normalized())
}

/// The orbit after the planned burn, as if it took no time.
#[must_use]
pub fn predict(f: &Flight, plan: &Plan) -> Option<Prediction> {
    let now = current_orbit(f)?;
    let t = Tick(plan.at_tick).seconds();
    let (r, v) = if plan.at_tick > f.tick.0 {
        now.state_at(t)
    } else {
        (f.position, f.velocity)
    };
    let (pro, out) = directions(r, v);
    let v2 = v + pro * plan.prograde_m_s + out * plan.radial_m_s;
    let orbit = Orbit::from_state(EARTH_MU, r, v2, t).ok()?;
    let (lo, hi) = if orbit.is_hyperbolic() {
        let rp = orbit.a * (1.0 - orbit.e);
        (rp, f64::INFINITY)
    } else {
        orbit.apsides()
    };
    Some(Prediction {
        orbit,
        low_m: lo - EARTH_RADIUS_M,
        high_m: hi - EARTH_RADIUS_M,
        burn_s: burn_seconds(f, plan.delta_v_m_s()),
    })
}

/// Seconds at full throttle to change speed by `dv` with the engines lit
/// now, from the rocket equation; `None` if the propellant runs out first.
#[must_use]
pub fn burn_seconds(f: &Flight, dv: f64) -> Option<f64> {
    let v = &f.vehicle;
    let (mut thrust, mut mdot) = (0.0, 0.0);
    let mut groups: [u32; 16] = [u32::MAX; 16];
    let mut propellant = 0.0;
    for i in 0..v.bodies.len() {
        if !(f.attached[i] && f.lit[i]) {
            continue;
        }
        let Some(e) = v.bodies[i].engine else {
            continue;
        };
        let g = v.feed_group[i];
        let have = v.group_propellant(g, &f.attached);
        if have <= 0.0 {
            continue;
        }
        thrust += e.thrust_vac_n;
        mdot += e.mass_flow_kg_s;
        if let Some(slot) = groups.iter_mut().find(|s| **s == u32::MAX || **s == g)
            && *slot != g
        {
            *slot = g;
            propellant += have;
        }
    }
    if mdot <= 0.0 {
        return if dv <= 0.0 { Some(0.0) } else { None };
    }
    let m0 = v.balance(&f.attached).mass_kg;
    let ve = thrust / mdot;
    let used = m0 * (1.0 - det_math::exp(-dv / ve));
    (used <= propellant).then_some(used / mdot)
}

/// Flies a planned burn: point the burn's way, wait, burn with the middle
/// at the planned tick, and stop when the change of speed is done. Returns
/// the input and how much change of speed is still to give.
#[must_use]
pub fn fly_plan(f: &Flight, plan: &Plan, delivered_m_s: f64) -> (Input, f64) {
    let left = plan.delta_v_m_s() - delivered_m_s;
    let up = f.position.normalized();
    let east = Vec3::new(up.y, -up.x, 0.0);
    let (pro, out) = directions(f.position, f.velocity);
    let dir = pro * plan.prograde_m_s + out * plan.radial_m_s;
    let pitch = det_math::atan2(dir.dot(east), dir.dot(up)).to_degrees();
    let pitch_mdeg = (pitch * 1000.0) as i32;
    let half = burn_seconds(f, plan.delta_v_m_s()).unwrap_or(0.0) * 0.5;
    let start = plan.at_tick as f64 - half * 60.0;
    let burning = left > 0.0 && (f.tick.0 as f64 >= start || delivered_m_s > 0.0);
    // Ease off for the last few m/s so the burn does not overshoot.
    let throttle = if !burning {
        0
    } else if left < 5.0 {
        ((left / 5.0).max(0.1) * 255.0) as u8
    } else {
        255
    };
    (
        Input {
            throttle,
            pitch_mdeg,
            stage: false,
        },
        left,
    )
}

/// Speed change a step gave, from the step's thrust, m/s.
#[must_use]
pub fn step_delta_v(f: &Flight) -> f64 {
    let r = &f.readout;
    if r.balance.mass_kg > 0.0 {
        r.thrust_n / r.balance.mass_kg * sandbox_core::STEP_SECONDS
    } else {
        0.0
    }
}
