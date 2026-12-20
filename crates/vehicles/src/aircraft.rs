//! An aircraft in the vertical plane: take-off, climb, cruise, stall and
//! landing.
//!
//! The wing's lift grows with the angle of attack (alpha) until the stall,
//! where the flow breaks away and lift falls. Drag is a fixed part plus the
//! drag that comes with making lift (CD = CD0 + CL^2 / (pi e AR)). A jet's
//! thrust falls with the air's density and its speed; a propeller's is its power over its
//! speed. The stick sets the angle of attack the aircraft settles to.
//!
//!   m dV/dt     = T cos(alpha) - D - m g sin(gamma)
//!   m V dgamma/dt = L + T sin(alpha) - m g cos(gamma)
//!
//! gamma is the climb angle and pitch = gamma + alpha. Steps are 1/60 s.

use crate::G0;
use sandbox_core::atmosphere;
use sandbox_core::det_math;
use sandbox_core::hash::StateHasher;

pub const DT_S: f64 = 1.0 / 60.0;
/// Sea-level air density, kg/m^3.
pub const RHO0: f64 = 1.225;
/// Rolling friction of tyres on a runway.
pub const ROLLING: f64 = 0.03;
/// Touching down faster than this, m/s downward, is a crash.
pub const CRASH_SINK_M_S: f64 = 3.0;
/// How quickly alpha follows the stick, s.
const ALPHA_LAG_S: f64 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Engine {
    /// A jet: sea-level thrust (N) and fuel per newton per second, kg/(N s).
    Jet { thrust_n: f64, tsfc: f64 },
    /// A piston engine and propeller: shaft power (W), propeller efficiency
    /// and fuel per joule, kg/J.
    Propeller {
        power_w: f64,
        efficiency: f64,
        bsfc: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Design {
    pub empty_kg: f64,
    pub fuel_kg: f64,
    pub wing_m2: f64,
    pub span_m: f64,
    /// Lift slope, per radian.
    pub cl_alpha: f64,
    pub cl_max: f64,
    pub cd0: f64,
    /// Span efficiency (Oswald factor).
    pub oswald: f64,
    pub engine: Engine,
}

impl Design {
    /// A light four-seat trainer: 1000 kg, 16 m^2 wing, 120 kW engine.
    #[must_use]
    pub fn trainer() -> Self {
        let (s, b) = (16.2, 11.0);
        Design {
            empty_kg: 850.0,
            fuel_kg: 120.0,
            wing_m2: s,
            span_m: b,
            cl_alpha: lift_slope(b * b / s),
            cl_max: 1.6,
            cd0: 0.031,
            oswald: 0.75,
            engine: Engine::Propeller {
                power_w: 120_000.0,
                efficiency: 0.8,
                bsfc: 0.27 / 3.6e6,
            },
        }
    }

    /// A twin-jet airliner: 70 t, 125 m^2 wing, two 120 kN engines.
    #[must_use]
    pub fn airliner() -> Self {
        let (s, b) = (125.0, 34.0);
        Design {
            empty_kg: 45_000.0,
            fuel_kg: 15_000.0,
            wing_m2: s,
            span_m: b,
            cl_alpha: lift_slope(b * b / s),
            cl_max: 2.4,
            cd0: 0.022,
            oswald: 0.8,
            engine: Engine::Jet {
                thrust_n: 240_000.0,
                tsfc: 1.6e-5,
            },
        }
    }

    #[must_use]
    pub fn aspect_ratio(&self) -> f64 {
        self.span_m * self.span_m / self.wing_m2
    }

    /// The angle of attack where the wing stalls, rad.
    #[must_use]
    pub fn stall_alpha(&self) -> f64 {
        self.cl_max / self.cl_alpha
    }

    #[must_use]
    pub fn lift_coefficient(&self, alpha: f64) -> f64 {
        let a_s = self.stall_alpha();
        if alpha <= a_s {
            self.cl_alpha * alpha
        } else {
            // Past the stall the lift falls away, to about half.
            (self.cl_max - 2.0 * self.cl_alpha * (alpha - a_s)).max(0.5 * self.cl_max)
        }
    }

    #[must_use]
    pub fn drag_coefficient(&self, alpha: f64) -> f64 {
        let cl = self.lift_coefficient(alpha);
        let stalled = (alpha - self.stall_alpha()).max(0.0);
        self.cd0
            + cl * cl / (core::f64::consts::PI * self.oswald * self.aspect_ratio())
            + 1.5 * stalled
    }

    /// The slowest speed the wing holds the aircraft up at sea level, m/s.
    #[must_use]
    pub fn stall_speed_m_s(&self, mass_kg: f64) -> f64 {
        (2.0 * mass_kg * G0 / (RHO0 * self.wing_m2 * self.cl_max)).sqrt()
    }
}

/// Lift slope of a finite wing of aspect ratio `ar`, per radian (thin
/// aerofoil 2 pi, cut by the tip losses).
#[must_use]
pub fn lift_slope(ar: f64) -> f64 {
    core::f64::consts::TAU * ar / (ar + 2.0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// 0 to 1.
    pub throttle: f64,
    /// -1 (push) to +1 (pull): sets the angle of attack.
    pub stick: f64,
    pub brakes: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Flying,
    Crashed { t_s: f64, sink_m_s: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Aircraft {
    pub design: Design,
    pub t_s: f64,
    /// Distance along the ground, m.
    pub x_m: f64,
    pub altitude_m: f64,
    pub speed_m_s: f64,
    /// Climb angle, rad.
    pub gamma: f64,
    /// Angle of attack, rad.
    pub alpha: f64,
    pub fuel_kg: f64,
    pub on_ground: bool,
    pub outcome: Outcome,
    /// Last step's figures, for the instruments.
    pub thrust_n: f64,
    pub lift_n: f64,
    pub drag_n: f64,
}

/// Most the stick asks for: from -4 to 22 degrees of alpha (past the
/// stall of most wings).
const ALPHA_PUSH: f64 = -4.0 * core::f64::consts::PI / 180.0;
const ALPHA_PULL: f64 = 22.0 * core::f64::consts::PI / 180.0;
/// On the runway the nose wheel holds the aircraft near level.
const ALPHA_GROUND: f64 = 2.0 * core::f64::consts::PI / 180.0;
/// Most nose-up rotation on the runway before the tail strikes.
const ALPHA_ROTATE: f64 = 10.0 * core::f64::consts::PI / 180.0;

impl Aircraft {
    /// On the runway, standing still, full of fuel.
    #[must_use]
    pub fn on_runway(design: Design) -> Self {
        Aircraft {
            design,
            t_s: 0.0,
            x_m: 0.0,
            altitude_m: 0.0,
            speed_m_s: 0.0,
            gamma: 0.0,
            alpha: ALPHA_GROUND,
            fuel_kg: design.fuel_kg,
            on_ground: true,
            outcome: Outcome::Flying,
            thrust_n: 0.0,
            lift_n: 0.0,
            drag_n: 0.0,
        }
    }

    /// In level flight at `altitude_m` and `speed_m_s`.
    #[must_use]
    pub fn in_flight(design: Design, altitude_m: f64, speed_m_s: f64) -> Self {
        let mut a = Self::on_runway(design);
        a.altitude_m = altitude_m;
        a.speed_m_s = speed_m_s;
        a.on_ground = false;
        let rho = atmosphere::air(altitude_m).density_kg_m3;
        let cl = a.mass_kg() * G0 / (0.5 * rho * speed_m_s * speed_m_s * design.wing_m2);
        a.alpha = (cl / design.cl_alpha).min(design.stall_alpha());
        a
    }

    #[must_use]
    pub fn mass_kg(&self) -> f64 {
        self.design.empty_kg + self.fuel_kg
    }

    /// Nose angle above the horizon, degrees.
    #[must_use]
    pub fn pitch_deg(&self) -> f64 {
        (self.gamma + self.alpha).to_degrees()
    }

    #[must_use]
    pub fn vertical_speed_m_s(&self) -> f64 {
        self.speed_m_s * det_math::sin(self.gamma)
    }

    /// Close to the stall: alpha within a tenth of it, or past it.
    #[must_use]
    pub fn stall_warning(&self) -> bool {
        self.alpha > 0.9 * self.design.stall_alpha()
    }

    #[must_use]
    pub fn stalled(&self) -> bool {
        self.alpha > self.design.stall_alpha()
    }

    fn thrust(&self, throttle: f64, rho: f64) -> (f64, f64) {
        if self.fuel_kg <= 0.0 {
            return (0.0, 0.0);
        }
        let th = throttle.clamp(0.0, 1.0);
        match self.design.engine {
            Engine::Jet { thrust_n, tsfc } => {
                // A fan jet loses thrust with thinner air and with speed:
                // about 1 - 0.4 M (a simple fit for high-bypass engines).
                let sigma = rho / RHO0;
                let mach = self.speed_m_s / atmosphere::air(self.altitude_m).speed_of_sound_m_s;
                let t = th * thrust_n * sigma * (1.0 - 0.4 * mach).max(0.3);
                (t, tsfc * t)
            }
            Engine::Propeller {
                power_w,
                efficiency,
                bsfc,
            } => {
                let sigma = rho / RHO0;
                // Piston power falls with the air; the propeller cannot push
                // more than it does at a crawl.
                let p = th * power_w * (1.132 * sigma - 0.132).max(0.0);
                (efficiency * p / self.speed_m_s.max(20.0), bsfc * p)
            }
        }
    }

    pub fn step(&mut self, c: Controls) {
        if self.outcome != Outcome::Flying {
            return;
        }
        let d = self.design;
        let air = atmosphere::air(self.altitude_m);
        let rho = air.density_kg_m3;
        let m = self.mass_kg();
        let v = self.speed_m_s;
        let q = 0.5 * rho * v * v;
        // Alpha follows the stick; on the ground the wheels hold it.
        let stick = c.stick.clamp(-1.0, 1.0);
        let mut target = if stick >= 0.0 {
            ALPHA_GROUND + stick * (ALPHA_PULL - ALPHA_GROUND)
        } else {
            ALPHA_GROUND + stick * (ALPHA_GROUND - ALPHA_PUSH)
        };
        if self.on_ground {
            // The elevator lifts the nose only once the air flows fast enough.
            let authority = (v / (0.8 * d.stall_speed_m_s(m))).min(1.0);
            target = ALPHA_GROUND + (target - ALPHA_GROUND).max(0.0) * authority;
            target = target.min(ALPHA_ROTATE);
        }
        self.alpha += (target - self.alpha) * (DT_S / ALPHA_LAG_S);
        let lift = q * d.wing_m2 * d.lift_coefficient(self.alpha);
        let drag = q * d.wing_m2 * d.drag_coefficient(self.alpha);
        let (thrust, fuel_rate) = self.thrust(c.throttle, rho);
        self.fuel_kg = (self.fuel_kg - fuel_rate * DT_S).max(0.0);
        let (sa, ca) = (det_math::sin(self.alpha), det_math::cos(self.alpha));
        let (sg, cg) = (det_math::sin(self.gamma), det_math::cos(self.gamma));
        let weight = m * G0;
        if self.on_ground {
            let up = lift + thrust * sa;
            if up > weight {
                self.on_ground = false;
            } else {
                let friction = if c.brakes { 0.4 } else { ROLLING } * (weight - up);
                let dv = (thrust * ca - drag - friction) / m;
                self.speed_m_s = (v + dv * DT_S).max(0.0);
                self.gamma = 0.0;
            }
        }
        if !self.on_ground {
            let dv = (thrust * ca - drag - weight * sg) / m;
            let dgamma = (lift + thrust * sa - weight * cg) / (m * v.max(1.0));
            self.speed_m_s = (v + dv * DT_S).max(0.0);
            self.gamma = (self.gamma + dgamma * DT_S).clamp(-1.4, 1.4);
        }
        let v = self.speed_m_s;
        self.x_m += v * det_math::cos(self.gamma) * DT_S;
        self.altitude_m += v * det_math::sin(self.gamma) * DT_S;
        if self.altitude_m <= 0.0 && !self.on_ground {
            let sink = -v * det_math::sin(self.gamma);
            self.altitude_m = 0.0;
            if sink > CRASH_SINK_M_S {
                self.outcome = Outcome::Crashed {
                    t_s: self.t_s,
                    sink_m_s: sink,
                };
            } else {
                self.on_ground = true;
                self.gamma = 0.0;
            }
        }
        self.thrust_n = thrust;
        self.lift_n = lift;
        self.drag_n = drag;
        self.t_s += DT_S;
    }

    #[must_use]
    pub fn state_hash(&self) -> u64 {
        let mut h = StateHasher::default();
        for v in [
            self.t_s,
            self.x_m,
            self.altitude_m,
            self.speed_m_s,
            self.gamma,
            self.alpha,
            self.fuel_kg,
        ] {
            h.f64(v);
        }
        h.u64(u64::from(self.on_ground));
        h.finish()
    }
}

/// A simple autopilot: holds `altitude_m` with the stick and `speed_m_s`
/// with the throttle.
#[must_use]
pub fn hold(a: &Aircraft, altitude_m: f64, speed_m_s: f64) -> Controls {
    // Climb rate wanted, from the height error, then the stick from the
    // climb-rate error and the alpha now.
    let want_vs = ((altitude_m - a.altitude_m) * 0.1).clamp(-8.0, 8.0);
    let vs_err = want_vs - a.vertical_speed_m_s();
    let base = (a.alpha - ALPHA_GROUND) / (ALPHA_PULL - ALPHA_GROUND);
    let stick = (base + 0.02 * vs_err).clamp(-1.0, 0.85);
    let throttle = (0.5 + 0.15 * (speed_m_s - a.speed_m_s)).clamp(0.0, 1.0);
    Controls {
        throttle,
        stick,
        brakes: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take_off(d: Design) -> (Aircraft, f64) {
        let mut a = Aircraft::on_runway(d);
        let vr = 1.15 * d.stall_speed_m_s(a.mass_kg());
        let mut lift_off_x = None;
        for _ in 0..60 * 120 {
            let stick = if a.speed_m_s > vr { 0.45 } else { 0.0 };
            a.step(Controls {
                throttle: 1.0,
                stick,
                brakes: false,
            });
            if !a.on_ground && lift_off_x.is_none() {
                lift_off_x = Some(a.x_m);
            }
            if a.altitude_m > 300.0 {
                break;
            }
        }
        (a, lift_off_x.unwrap_or(f64::INFINITY))
    }

    #[test]
    fn the_trainer_takes_off_in_a_few_hundred_metres() {
        let d = Design::trainer();
        let vs = d.stall_speed_m_s(d.empty_kg + d.fuel_kg);
        // A light single's stall speed is about 25 m/s (50 knots).
        assert!(vs > 22.0 && vs < 30.0, "{vs}");
        let (a, roll) = take_off(d);
        assert!(roll > 150.0 && roll < 700.0, "ground roll {roll} m");
        assert!(a.altitude_m > 300.0, "only reached {} m", a.altitude_m);
        assert_eq!(a.outcome, Outcome::Flying);
    }

    #[test]
    fn the_airliner_needs_a_long_runway() {
        let (a, roll) = take_off(Design::airliner());
        assert!(roll > 800.0 && roll < 3000.0, "ground roll {roll} m");
        assert!(a.altitude_m > 300.0);
    }

    #[test]
    fn the_autopilot_holds_level_flight() {
        let mut a = Aircraft::in_flight(Design::trainer(), 1000.0, 55.0);
        for _ in 0..60 * 120 {
            let c = hold(&a, 1000.0, 55.0);
            a.step(c);
        }
        assert!((a.altitude_m - 1000.0).abs() < 20.0, "{}", a.altitude_m);
        assert!((a.speed_m_s - 55.0).abs() < 3.0, "{}", a.speed_m_s);
        assert!(!a.stall_warning());
    }

    #[test]
    fn pulling_back_with_no_power_stalls_and_drops_the_nose() {
        let mut a = Aircraft::in_flight(Design::trainer(), 1500.0, 45.0);
        let mut warned = false;
        let mut stalled = false;
        for _ in 0..60 * 30 {
            a.step(Controls {
                throttle: 0.0,
                stick: 1.0,
                brakes: false,
            });
            warned |= a.stall_warning();
            stalled |= a.stalled();
        }
        assert!(warned && stalled);
        assert!(a.altitude_m < 1450.0, "{}", a.altitude_m);
    }

    #[test]
    fn a_dive_into_the_ground_is_a_crash() {
        let mut a = Aircraft::in_flight(Design::trainer(), 200.0, 60.0);
        for _ in 0..60 * 60 {
            a.step(Controls {
                throttle: 1.0,
                stick: -1.0,
                brakes: false,
            });
        }
        assert!(matches!(a.outcome, Outcome::Crashed { .. }));
    }

    #[test]
    fn the_jet_climbs_until_the_air_is_too_thin() {
        let mut a = Aircraft::in_flight(Design::airliner(), 3000.0, 140.0);
        let mut best = 0.0f64;
        for _ in 0..60 * 60 * 60 {
            let c = hold(&a, 20_000.0, 230.0);
            a.step(c);
            best = best.max(a.altitude_m);
        }
        // Its ceiling sits where thrust only just covers drag: 9 to 15 km.
        assert!(best > 9000.0 && best < 15_000.0, "ceiling {best} m");
    }

    #[test]
    fn the_same_flight_gives_the_same_hash() {
        let run = || take_off(Design::trainer()).0.state_hash();
        assert_eq!(run(), run());
    }
}
