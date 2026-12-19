//! The compact system: Earth with one moon, both on rails, and a craft that
//! moves between their spheres of influence.
//!
//! A craft on rails always belongs to one body and follows a Kepler orbit
//! around it. It changes body when it leaves the body's sphere of influence
//! (to the parent) or enters a child's. Crossings are searched on a fixed grid
//! of absolute times and refined by bisection, so the answer does not depend
//! on how a long warp is cut into frames.

use crate::{EARTH_MEAN_RADIUS_M, EARTH_MU, Orbit, RailsError};
use sandbox_core::det_math;
use sandbox_core::vec3::Vec3;

/// The Moon's gravitational parameter, m³/s² (JPL DE440).
pub const MOON_MU: f64 = 4.902_800_1e12;
/// The Moon's mean radius, m (NASA Moon fact sheet: 1,737.4 km).
pub const MOON_RADIUS_M: f64 = 1_737_400.0;
/// The Moon's mean distance from Earth, m (384,400 km).
pub const MOON_SEMI_MAJOR_AXIS_M: f64 = 384_400_000.0;
/// The Moon's orbital eccentricity.
pub const MOON_ECCENTRICITY: f64 = 0.0549;

/// Spacing of the absolute-time grid on which crossings are searched, s.
/// A craft near the Moon moves about 2 km/s, so 60 s is 120 km against a
/// 66,000 km sphere of influence.
pub const SEARCH_STEP_S: f64 = 60.0;

/// A body in the system.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub name: &'static str,
    pub mu: f64,
    pub radius_m: f64,
    /// Radius of the sphere of influence, m. Infinite for the root body.
    pub soi_m: f64,
    /// The body this one orbits, and its orbit around it.
    pub parent: Option<(usize, Orbit)>,
}

/// A set of bodies on rails. Index 0 is the root.
#[derive(Clone, Debug, PartialEq)]
pub struct System {
    pub bodies: Vec<Body>,
}

/// Laplace's sphere of influence: a (m / M)^(2/5).
#[must_use]
pub fn sphere_of_influence(a: f64, mu_body: f64, mu_parent: f64) -> f64 {
    a * det_math::pow(mu_body / mu_parent, 0.4)
}

impl System {
    /// Earth and the Moon. The Moon starts at periapsis on the +x axis at
    /// time 0, orbiting in Earth's equatorial plane.
    #[must_use]
    pub fn compact() -> Self {
        let rp = MOON_SEMI_MAJOR_AXIS_M * (1.0 - MOON_ECCENTRICITY);
        let vp = (EARTH_MU * (1.0 + MOON_ECCENTRICITY) / rp).sqrt();
        let moon_orbit = Orbit::from_state(
            EARTH_MU,
            Vec3::new(rp, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -vp),
            0.0,
        )
        .unwrap_or_else(|_| unreachable_orbit());
        System {
            bodies: vec![
                Body {
                    name: "Earth",
                    mu: EARTH_MU,
                    radius_m: EARTH_MEAN_RADIUS_M,
                    soi_m: f64::INFINITY,
                    parent: None,
                },
                Body {
                    name: "Moon",
                    mu: MOON_MU,
                    radius_m: MOON_RADIUS_M,
                    soi_m: sphere_of_influence(MOON_SEMI_MAJOR_AXIS_M, MOON_MU, EARTH_MU),
                    parent: Some((0, moon_orbit)),
                },
            ],
        }
    }

    /// A body's position and velocity relative to the root, at time `t`.
    #[must_use]
    pub fn body_state(&self, i: usize, t: f64) -> (Vec3, Vec3) {
        let mut pos = Vec3::ZERO;
        let mut vel = Vec3::ZERO;
        let mut at = i;
        while let Some((parent, orbit)) = self.bodies.get(at).and_then(|b| b.parent.as_ref()) {
            let (p, v) = orbit.state_at(t);
            pos += p;
            vel += v;
            at = *parent;
        }
        (pos, vel)
    }

    fn children(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.bodies
            .iter()
            .enumerate()
            .filter(move |(_, b)| b.parent.as_ref().is_some_and(|(p, _)| *p == i))
            .map(|(k, _)| k)
    }
}

/// The Moon's orbit is built from fixed numbers that always give an ellipse;
/// this only exists so the constructor needs no panic.
fn unreachable_orbit() -> Orbit {
    Orbit {
        mu: EARTH_MU,
        a: MOON_SEMI_MAJOR_AXIS_M,
        e: 0.0,
        p: Vec3::new(1.0, 0.0, 0.0),
        q: Vec3::new(0.0, 0.0, -1.0),
        mean_anomaly_at_epoch: 0.0,
        epoch: 0.0,
    }
}

/// A craft on rails: which body it belongs to and its orbit around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailsCraft {
    pub body: usize,
    pub orbit: Orbit,
}

/// A change of body on the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub time: f64,
    pub from: usize,
    pub to: usize,
}

impl RailsCraft {
    /// Puts a craft on rails from its state relative to `body`.
    pub fn from_state(
        sys: &System,
        body: usize,
        pos: Vec3,
        vel: Vec3,
        t: f64,
    ) -> Result<Self, RailsError> {
        let mu = sys.bodies.get(body).map_or(EARTH_MU, |b| b.mu);
        Ok(RailsCraft {
            body,
            orbit: Orbit::from_state(mu, pos, vel, t)?,
        })
    }

    /// Position and velocity relative to the root body.
    #[must_use]
    pub fn absolute_state(&self, sys: &System, t: f64) -> (Vec3, Vec3) {
        let (bp, bv) = sys.body_state(self.body, t);
        let (p, v) = self.orbit.state_at(t);
        (bp + p, bv + v)
    }

    /// Where the craft is in its own body's frame, and whether that is outside
    /// the body's sphere (the craft should belong to the parent) or inside a
    /// child's (it should belong to that child).
    fn owner_at(&self, sys: &System, t: f64) -> usize {
        let (p, _) = self.orbit.state_at(t);
        let body = &sys.bodies[self.body];
        if p.length() > body.soi_m
            && let Some((parent, _)) = body.parent
        {
            return parent;
        }
        for c in sys.children(self.body) {
            let (cp, _) = sys.bodies[c]
                .parent
                .as_ref()
                .map_or((Vec3::ZERO, Vec3::ZERO), |(_, o)| o.state_at(t));
            if (p - cp).length() < sys.bodies[c].soi_m {
                return c;
            }
        }
        self.body
    }

    /// Moves the craft's body to `to` at time `t`, keeping its absolute state.
    fn hand_over(&self, sys: &System, to: usize, t: f64) -> Result<Self, RailsError> {
        let (p, v) = self.absolute_state(sys, t);
        let (bp, bv) = sys.body_state(to, t);
        RailsCraft::from_state(sys, to, p - bp, v - bv, t)
    }

    /// Advances the craft from `t0` to `t1`, changing body at every sphere
    /// crossing on the way. Returns the craft at `t1` and the crossings.
    pub fn advance(
        &self,
        sys: &System,
        t0: f64,
        t1: f64,
    ) -> Result<(Self, Vec<Transition>), RailsError> {
        let mut craft = *self;
        let mut transitions = Vec::new();
        // Grid points strictly after t0, on absolute multiples of the step.
        let mut k = (t0 / SEARCH_STEP_S).floor() + 1.0;
        let mut lo = t0;
        loop {
            let hi = (k * SEARCH_STEP_S).min(t1);
            if hi <= lo {
                break;
            }
            let owner = craft.owner_at(sys, hi);
            if owner != craft.body {
                // Bisect for the crossing inside (lo, hi].
                let (mut a, mut b) = (lo, hi);
                for _ in 0..60 {
                    let mid = 0.5 * (a + b);
                    if craft.owner_at(sys, mid) == craft.body {
                        a = mid;
                    } else {
                        b = mid;
                    }
                }
                transitions.push(Transition {
                    time: b,
                    from: craft.body,
                    to: owner,
                });
                craft = craft.hand_over(sys, owner, b)?;
                lo = b;
                continue;
            }
            if hi >= t1 {
                break;
            }
            lo = hi;
            k += 1.0;
        }
        Ok((craft, transitions))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moon_matches_the_fact_sheet() {
        let sys = System::compact();
        let moon = &sys.bodies[1];
        let (_, orbit) = moon.parent.unwrap();
        let days = orbit.period() / 86_400.0;
        assert!((27.2..27.5).contains(&days), "sidereal month {days} days");
        let soi_km = moon.soi_m / 1000.0;
        assert!(
            (65_000.0..67_000.0).contains(&soi_km),
            "sphere of influence {soi_km} km"
        );
        let (p, _) = sys.body_state(1, 0.0);
        assert!((p.length() - MOON_SEMI_MAJOR_AXIS_M * (1.0 - MOON_ECCENTRICITY)).abs() < 1.0);
    }

    /// A craft aimed just ahead of the Moon: it enters the Moon's sphere,
    /// swings past on a hyperbola, and leaves again, back on an Earth orbit.
    fn flyby() -> (System, RailsCraft) {
        let sys = System::compact();
        let t0 = 0.0;
        let (mp, mv) = sys.body_state(1, t0);
        // Start 150,000 km behind the Moon along its track and 8,000 km out,
        // closing on it at 800 m/s.
        let track = mv.normalized();
        let out = mp.normalized();
        let pos = mp - track * 150_000_000.0 + out * 8_000_000.0;
        let vel = mv + track * 800.0;
        (
            sys.clone(),
            RailsCraft::from_state(&sys, 0, pos, vel, t0).unwrap(),
        )
    }

    #[test]
    fn a_flyby_enters_and_leaves_the_moons_sphere() {
        let (sys, craft) = flyby();
        let (end, transitions) = craft.advance(&sys, 0.0, 10.0 * 86_400.0).unwrap();
        assert_eq!(transitions.len(), 2, "{transitions:?}");
        assert_eq!((transitions[0].from, transitions[0].to), (0, 1));
        assert_eq!((transitions[1].from, transitions[1].to), (1, 0));
        assert_eq!(end.body, 0);
        // Around the Moon the path is a hyperbola: a flyby, not a capture.
        let (mid, _) = craft
            .advance(&sys, 0.0, 0.5 * (transitions[0].time + transitions[1].time))
            .unwrap();
        assert_eq!(mid.body, 1);
        assert!(mid.orbit.is_hyperbolic(), "e = {}", mid.orbit.e);
        // The Moon gave it a kick: its Earth orbit changed.
        assert!((end.orbit.a - craft.orbit.a).abs() > 1_000_000.0);
    }

    #[test]
    fn the_handover_keeps_the_absolute_state() {
        let (sys, craft) = flyby();
        let (_, transitions) = craft.advance(&sys, 0.0, 10.0 * 86_400.0).unwrap();
        let t = transitions[0].time;
        let (before, _) = craft.advance(&sys, 0.0, t).unwrap();
        let after = before.hand_over(&sys, 1, t).unwrap();
        let (p0, v0) = before.absolute_state(&sys, t);
        let (p1, v1) = after.absolute_state(&sys, t);
        assert!((p0 - p1).length() < 1e-3, "{} m", (p0 - p1).length());
        assert!((v0 - v1).length() < 1e-9, "{} m/s", (v0 - v1).length());
        // At the crossing the craft is on the sphere's surface.
        let (rel, _) = after.orbit.state_at(t);
        assert!((rel.length() - sys.bodies[1].soi_m).abs() < 1.0);
    }

    /// Time warp cuts a long advance into frames. The result must not depend
    /// on where the cuts fall.
    #[test]
    fn cutting_the_warp_into_frames_gives_the_same_bits() {
        let (sys, craft) = flyby();
        let end_t = 10.0 * 86_400.0;
        let (whole, _) = craft.advance(&sys, 0.0, end_t).unwrap();
        let mut c = craft;
        let mut t = 0.0;
        let frame = 100_000.0 / 60.0;
        while t < end_t {
            let next = (t + frame).min(end_t);
            c = c.advance(&sys, t, next).unwrap().0;
            t = next;
        }
        let (a, _) = whole.absolute_state(&sys, end_t);
        let (b, _) = c.absolute_state(&sys, end_t);
        assert_eq!(whole.body, c.body);
        assert_eq!(
            [a.x, a.y, a.z].map(f64::to_bits),
            [b.x, b.y, b.z].map(f64::to_bits)
        );
    }

    #[test]
    fn a_low_earth_orbit_never_changes_body() {
        let sys = System::compact();
        let r = EARTH_MEAN_RADIUS_M + 300_000.0;
        let v = crate::circular_speed(EARTH_MU, r);
        let craft = RailsCraft::from_state(
            &sys,
            0,
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -v),
            0.0,
        )
        .unwrap();
        let (end, transitions) = craft.advance(&sys, 0.0, 30.0 * 86_400.0).unwrap();
        assert!(transitions.is_empty());
        assert_eq!(end.body, 0);
    }

    /// Cross-platform check on the flyby, pinned to the bit.
    #[test]
    fn the_flyby_is_identical_on_every_platform() {
        let (sys, craft) = flyby();
        let (end, transitions) = craft.advance(&sys, 0.0, 10.0 * 86_400.0).unwrap();
        let (p, v) = end.absolute_state(&sys, 10.0 * 86_400.0);
        let bits = [
            transitions[0].time,
            transitions[1].time,
            p.x,
            p.y,
            p.z,
            v.x,
            v.y,
            v.z,
        ]
        .map(f64::to_bits);
        assert_eq!(bits, FLYBY_PINNED, "{bits:#018x?}");
    }

    const FLYBY_PINNED: [u64; 8] = [
        0x40f8_6e96_e8e5_f0a8,
        0x410c_fcce_2d89_660e,
        0xc1c5_2893_ac99_73b8,
        0x0000_0000_0000_0000,
        0xc1c5_7697_000b_3571,
        0xc095_ef98_cae0_ec8b,
        0x0000_0000_0000_0000,
        0xc07c_eda8_f90e_243d,
    ];
}
