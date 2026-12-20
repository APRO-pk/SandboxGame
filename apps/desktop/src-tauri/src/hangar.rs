//! The Vehicles screen: satellites (power and heat over an orbit), docking,
//! aircraft and rovers. Satellites are worked out in one go; the other three
//! fly live, stepped by the sim loop at 60 steps a second like a rocket.

use sandbox_orbits::EARTH_MEAN_RADIUS_M;
use sandbox_vehicles::{aircraft, docking, rover, satellite};

use crate::ipc::{
    AirView, DockView, RoverView, SatAsk, SatReport, SatSample, VehicleControl, VehicleKind,
    VehicleStart, VehicleSummary,
};

/// How many trail points each live vehicle keeps.
const TRAIL: usize = 400;
/// A trail point every this many steps (half a second).
const TRAIL_EVERY: u64 = 30;
/// The fastest the screen can run a live vehicle.
pub const MAX_WARP: u32 = 16;

/// Works out a satellite over `orbits` turns.
pub fn satellite(ask: &SatAsk) -> Result<SatReport, String> {
    let positive = [
        ("panel area", ask.panel_m2),
        ("battery", ask.battery_wh),
        ("radiator area", ask.radiator_m2),
        ("mass", ask.mass_kg),
    ];
    for (name, v) in positive {
        if !(v.is_finite() && v > 0.0) {
            return Err(format!("the {name} must be more than zero"));
        }
    }
    if !(ask.load_w.is_finite() && ask.load_w >= 0.0) {
        return Err("the load cannot be negative".into());
    }
    let unit = |name: &str, v: f64| {
        if v.is_finite() && (0.01..=1.0).contains(&v) {
            Ok(v)
        } else {
            Err(format!("the {name} must be between 0.01 and 1"))
        }
    };
    let alt_m = ask.altitude_km * 1000.0;
    if !(200_000.0..=40_000_000.0).contains(&alt_m) {
        return Err("pick a height between 200 km and 40 000 km".into());
    }
    if !(0.0..=90.0).contains(&ask.beta_deg) {
        return Err("the beta angle runs from 0 to 90 degrees".into());
    }
    let design = satellite::Design {
        panel_m2: ask.panel_m2,
        cell_efficiency: unit("cell efficiency", ask.cell_efficiency)?,
        battery_wh: ask.battery_wh,
        load_w: ask.load_w,
        body_sun_m2: 0.5,
        radiator_m2: ask.radiator_m2,
        absorptivity: unit("absorptivity", ask.absorptivity)?,
        emissivity: unit("emissivity", ask.emissivity)?,
        heat_capacity_j_k: ask.mass_kg * 900.0,
    };
    let orbit = satellite::circular(alt_m, ask.beta_deg.to_radians());
    let orbits = ask.orbits.clamp(1, 20);
    let r = satellite::run(&design, &orbit, orbits, 293.0, 10.0);
    let ratio = EARTH_MEAN_RADIUS_M / (EARTH_MEAN_RADIUS_M + alt_m);
    let suggest = satellite::radiator_for(&design, r.eclipse_fraction, ratio * ratio, 293.0);
    let every = r.samples.len().div_ceil(600).max(1);
    let samples = r
        .samples
        .iter()
        .step_by(every)
        .map(|s| SatSample {
            t_min: s.t_s / 60.0,
            sunlit: s.sunlit,
            charge_pct: 100.0 * s.battery_wh / design.battery_wh,
            temperature_c: s.temperature_k - 273.15,
            solar_w: s.solar_w,
        })
        .collect();
    let troubles = r
        .troubles
        .iter()
        .map(|t| match *t {
            satellite::Trouble::BatteryFlat { t_s } => format!(
                "The battery ran flat {:.0} minutes in: the loads need more than the panels give.",
                t_s / 60.0
            ),
            satellite::Trouble::TooCold { t_s, temperature_k } => format!(
                "Too cold at {:.0} minutes: {:.0} °C, below the {:.0} °C limit.",
                t_s / 60.0,
                temperature_k - 273.15,
                satellite::COLD_LIMIT_K - 273.15
            ),
            satellite::Trouble::TooHot { t_s, temperature_k } => format!(
                "Too hot at {:.0} minutes: {:.0} °C, above the {:.0} °C limit.",
                t_s / 60.0,
                temperature_k - 273.15,
                satellite::HOT_LIMIT_K - 273.15
            ),
        })
        .collect();
    Ok(SatReport {
        period_min: r.period_s / 60.0,
        eclipse_pct: 100.0 * r.eclipse_fraction,
        min_charge_pct: 100.0 * r.min_charge,
        min_temperature_c: r.min_temperature_k - 273.15,
        max_temperature_c: r.max_temperature_k - 273.15,
        mean_solar_w: r.mean_solar_w,
        load_w: design.load_w,
        radiator_suggest_m2: suggest,
        troubles,
        samples,
    })
}

enum Live {
    Dock(docking::Approach),
    Air(aircraft::Aircraft),
    Rover(rover::Rover),
}

/// The vehicle flying now, its controls and its trail.
#[derive(Default)]
pub struct Hangar {
    live: Option<Live>,
    pub control: VehicleControl,
    steps: u64,
    trail: Vec<[f64; 2]>,
    /// The rover's course drawn as (distance, height) points.
    profile: Vec<[f64; 2]>,
}

fn air_design(name: &str) -> Result<aircraft::Design, String> {
    match name {
        "trainer" => Ok(aircraft::Design::trainer()),
        "airliner" => Ok(aircraft::Design::airliner()),
        _ => Err(format!("no aircraft called {name}")),
    }
}

impl Hangar {
    pub fn start(&mut self, s: &VehicleStart) -> Result<(), String> {
        let live = match s.kind {
            VehicleKind::Docking => {
                let (pos, vel) = match s.scenario.as_str() {
                    "behind" => ([0.0, -150.0, 0.0], [0.0; 3]),
                    "below" => ([-60.0, -400.0, 0.0], [0.0, 0.0, 0.0]),
                    "drifting" => ([10.0, -80.0, 5.0], [0.0, 0.4, -0.05]),
                    other => return Err(format!("no docking start called {other}")),
                };
                Live::Dock(docking::Approach::new(400_000.0, pos, vel))
            }
            VehicleKind::Aircraft => {
                let d = air_design(&s.design)?;
                match s.scenario.as_str() {
                    "runway" => Live::Air(aircraft::Aircraft::on_runway(d)),
                    "cruise" => {
                        let (alt, v) = if s.design == "airliner" {
                            (10_000.0, 230.0)
                        } else {
                            (1500.0, 55.0)
                        };
                        Live::Air(aircraft::Aircraft::in_flight(d, alt, v))
                    }
                    other => return Err(format!("no aircraft start called {other}")),
                }
            }
            VehicleKind::Rover => {
                let world = match s.world.as_str() {
                    "earth" => rover::EARTH,
                    "moon" => rover::MOON,
                    "mars" => rover::MARS,
                    other => return Err(format!("no world called {other}")),
                };
                let surface = match s.surface.as_str() {
                    "rock" => rover::ROCK,
                    "regolith" => rover::REGOLITH,
                    "sand" => rover::SAND,
                    other => return Err(format!("no surface called {other}")),
                };
                if !(0.0..=45.0).contains(&s.slope_deg) {
                    return Err("pick a hill between 0 and 45 degrees".into());
                }
                let mut d = rover::Design::explorer();
                if let Some(t) = s.rover_torque_nm {
                    d.motor_torque_nm = t.clamp(50.0, 2000.0);
                }
                if let Some(h) = s.rover_com_height_m {
                    d.com_height_m = h.clamp(0.3, 2.5);
                }
                let course = rover::Course::one_hill(s.slope_deg, 60.0);
                self.profile = profile(&course);
                Live::Rover(rover::Rover::new(d, world, surface, course))
            }
        };
        self.live = Some(live);
        self.steps = 0;
        self.trail.clear();
        self.control = VehicleControl {
            warp: 1,
            hold_altitude_m: 1500.0,
            hold_speed_m_s: 60.0,
            ..VehicleControl::default()
        };
        if let Some(Live::Air(a)) = &self.live
            && !a.on_ground
        {
            self.control.hold_altitude_m = a.altitude_m;
            self.control.hold_speed_m_s = a.speed_m_s;
            self.control.throttle = 0.6;
        }
        self.mark();
        Ok(())
    }

    pub fn is_live(&self) -> bool {
        self.live.is_some()
    }

    fn mark(&mut self) {
        let p = match &self.live {
            Some(Live::Dock(a)) => [a.pos[1], a.pos[0]],
            Some(Live::Air(a)) => [a.x_m, a.altitude_m],
            Some(Live::Rover(r)) => [r.x_m, r.height_m],
            None => return,
        };
        if self.trail.len() == TRAIL {
            self.trail.remove(0);
        }
        self.trail.push(p);
    }

    /// Steps the live vehicle `frames` sim frames, times the warp.
    pub fn frames(&mut self, frames: u32) {
        let c = self.control;
        let n = frames * c.warp.clamp(1, MAX_WARP);
        for _ in 0..n {
            let going = match self.live.as_mut() {
                Some(Live::Dock(a)) => {
                    if a.outcome != docking::Outcome::Flying {
                        false
                    } else {
                        let t = if c.autopilot {
                            docking::vbar_pilot(a, 0.05)
                        } else {
                            let k = 0.05;
                            docking::Thrust {
                                x: k * c.thrust[0].clamp(-1.0, 1.0),
                                y: k * c.thrust[1].clamp(-1.0, 1.0),
                                z: k * c.thrust[2].clamp(-1.0, 1.0),
                            }
                        };
                        a.step(t);
                        true
                    }
                }
                Some(Live::Air(a)) => {
                    if a.outcome != aircraft::Outcome::Flying {
                        false
                    } else {
                        let ctl = if c.autopilot && !a.on_ground {
                            aircraft::hold(a, c.hold_altitude_m, c.hold_speed_m_s)
                        } else {
                            aircraft::Controls {
                                throttle: c.throttle.clamp(0.0, 1.0),
                                stick: c.stick.clamp(-1.0, 1.0),
                                brakes: c.brake,
                            }
                        };
                        a.step(ctl);
                        true
                    }
                }
                Some(Live::Rover(r)) => {
                    if r.outcome != rover::Outcome::Driving {
                        false
                    } else {
                        let drive = if c.autopilot { 1.0 } else { c.drive };
                        r.step(rover::Controls {
                            drive: drive.clamp(-1.0, 1.0),
                            brake: c.brake && !c.autopilot,
                        });
                        true
                    }
                }
                None => false,
            };
            if !going {
                break;
            }
            self.steps += 1;
            if self.steps.is_multiple_of(TRAIL_EVERY) {
                self.mark();
            }
        }
    }

    pub fn summary(&self) -> Option<VehicleSummary> {
        let live = self.live.as_ref()?;
        let trail = self.trail.clone();
        Some(match live {
            Live::Dock(a) => {
                let (outcome, ended, failed) = match a.outcome {
                    docking::Outcome::Flying => ("Closing in".to_string(), false, false),
                    docking::Outcome::Docked { t_s } => {
                        (format!("Docked after {}", clock(t_s)), true, false)
                    }
                    docking::Outcome::Bumped { t_s, closing_m_s } => (
                        format!(
                            "Bumped the port at {closing_m_s:.2} m/s after {}: dock below {:.1} m/s",
                            clock(t_s),
                            docking::SOFT_CLOSING_M_S
                        ),
                        true,
                        true,
                    ),
                };
                VehicleSummary {
                    kind: VehicleKind::Docking,
                    t_s: a.t_s,
                    outcome,
                    ended,
                    failed,
                    hash: format!("{:016x}", a.state_hash()),
                    trail,
                    dock: Some(DockView {
                        pos: a.pos,
                        vel: a.vel,
                        distance_m: a.distance_m(),
                        closing_m_s: a.closing_m_s(),
                        lateral_m_s: a.lateral_m_s(),
                        spent_m_s: a.spent_m_s,
                        soft_closing_m_s: docking::SOFT_CLOSING_M_S,
                        soft_lateral_m_s: docking::SOFT_LATERAL_M_S,
                    }),
                    air: None,
                    rover: None,
                    profile: Vec::new(),
                }
            }
            Live::Air(a) => {
                let (outcome, ended, failed) = match a.outcome {
                    aircraft::Outcome::Flying if a.on_ground => {
                        ("On the runway".to_string(), false, false)
                    }
                    aircraft::Outcome::Flying if a.stalled() => {
                        ("Stalled: lower the nose".to_string(), false, true)
                    }
                    aircraft::Outcome::Flying => ("Flying".to_string(), false, false),
                    aircraft::Outcome::Crashed { t_s, sink_m_s } => (
                        format!(
                            "Crashed after {}: hit the ground sinking at {sink_m_s:.1} m/s (limit {:.0} m/s)",
                            clock(t_s),
                            aircraft::CRASH_SINK_M_S
                        ),
                        true,
                        true,
                    ),
                };
                let weight = a.mass_kg() * sandbox_vehicles::G0;
                VehicleSummary {
                    kind: VehicleKind::Aircraft,
                    t_s: a.t_s,
                    outcome,
                    ended,
                    failed,
                    hash: format!("{:016x}", a.state_hash()),
                    trail,
                    dock: None,
                    air: Some(AirView {
                        x_m: a.x_m,
                        altitude_m: a.altitude_m,
                        speed_m_s: a.speed_m_s,
                        pitch_deg: a.pitch_deg(),
                        alpha_deg: a.alpha.to_degrees(),
                        stall_alpha_deg: a.design.stall_alpha().to_degrees(),
                        vertical_speed_m_s: a.vertical_speed_m_s(),
                        fuel_kg: a.fuel_kg,
                        fuel_full_kg: a.design.fuel_kg,
                        thrust_n: a.thrust_n,
                        lift_n: a.lift_n,
                        drag_n: a.drag_n,
                        weight_n: weight,
                        stall_speed_m_s: a.design.stall_speed_m_s(a.mass_kg()),
                        stall_warning: a.stall_warning(),
                        stalled: a.stalled(),
                        on_ground: a.on_ground,
                    }),
                    rover: None,
                    profile: Vec::new(),
                }
            }
            Live::Rover(r) => {
                let (outcome, ended, failed) = match r.outcome {
                    rover::Outcome::Driving if r.slipping => {
                        ("Wheels slipping".to_string(), false, false)
                    }
                    rover::Outcome::Driving => ("Driving".to_string(), false, false),
                    rover::Outcome::Arrived { t_s } => {
                        (format!("Arrived after {}", clock(t_s)), true, false)
                    }
                    rover::Outcome::TippedOver { t_s, x_m } => (
                        format!(
                            "Tipped over at {x_m:.0} m after {}: the hill is steeper than it can stand on",
                            clock(t_s)
                        ),
                        true,
                        true,
                    ),
                    rover::Outcome::BatteryFlat { t_s, x_m } => (
                        format!("Battery flat at {x_m:.0} m after {}", clock(t_s)),
                        true,
                        true,
                    ),
                };
                VehicleSummary {
                    kind: VehicleKind::Rover,
                    t_s: r.t_s,
                    outcome,
                    ended,
                    failed,
                    hash: format!("{:016x}", r.state_hash()),
                    trail,
                    dock: None,
                    air: None,
                    rover: Some(RoverView {
                        x_m: r.x_m,
                        height_m: r.height_m,
                        speed_m_s: r.speed_m_s,
                        slope_deg: r.slope().to_degrees(),
                        tip_slope_deg: r.design.tip_slope().to_degrees(),
                        battery_pct: 100.0 * r.battery_wh / r.design.battery_wh,
                        slipping: r.slipping,
                        length_m: r.course.length_m(),
                        world: r.world.name.to_string(),
                        surface: r.surface.name.to_string(),
                        gravity_m_s2: r.world.gravity_m_s2,
                        friction: r.surface.friction,
                    }),
                    profile: self.profile.clone(),
                }
            }
        })
    }
}

/// The course as (distance, height) points, every metre.
fn profile(c: &rover::Course) -> Vec<[f64; 2]> {
    let len = c.length_m();
    let mut h = 0.0;
    let mut out = vec![[0.0, 0.0]];
    let mut x = 0.0;
    while x < len {
        let s = c.slope_at(x + 0.5);
        h += s.tan();
        x += 1.0;
        out.push([x, h]);
    }
    out
}

fn clock(t_s: f64) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let s = t_s.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask() -> SatAsk {
        SatAsk {
            panel_m2: 1.2,
            cell_efficiency: 0.29,
            battery_wh: 100.0,
            load_w: 80.0,
            radiator_m2: 1.0,
            absorptivity: 0.3,
            emissivity: 0.8,
            mass_kg: 100.0,
            altitude_km: 400.0,
            beta_deg: 0.0,
            orbits: 3,
        }
    }

    #[test]
    fn a_satellite_report_has_an_eclipse_and_samples() {
        let r = satellite(&ask()).unwrap_or_else(|e| panic!("{e}"));
        assert!((r.period_min - 92.6).abs() < 1.0, "{}", r.period_min);
        assert!((30.0..45.0).contains(&r.eclipse_pct), "{}", r.eclipse_pct);
        assert!(!r.samples.is_empty() && r.samples.len() <= 700);
        assert!(r.radiator_suggest_m2 > 0.0);
    }

    #[test]
    fn bad_satellite_numbers_are_refused() {
        let mut a = ask();
        a.panel_m2 = 0.0;
        assert!(satellite(&a).is_err());
        let mut a = ask();
        a.emissivity = 2.0;
        assert!(satellite(&a).is_err());
        let mut a = ask();
        a.altitude_km = 50.0;
        assert!(satellite(&a).is_err());
    }

    fn start(kind: VehicleKind, scenario: &str) -> Hangar {
        let mut h = Hangar::default();
        h.start(&VehicleStart {
            kind,
            scenario: scenario.into(),
            design: "trainer".into(),
            world: "moon".into(),
            surface: "regolith".into(),
            slope_deg: 10.0,
            rover_torque_nm: None,
            rover_com_height_m: None,
        })
        .unwrap_or_else(|e| panic!("{e}"));
        h
    }

    #[test]
    fn the_docking_autopilot_docks_softly() {
        let mut h = start(VehicleKind::Docking, "behind");
        h.control.autopilot = true;
        h.control.warp = MAX_WARP;
        for _ in 0..60 * 60 {
            h.frames(1);
        }
        let s = h.summary().unwrap_or_else(|| panic!("no summary"));
        assert!(s.ended && !s.failed, "{}", s.outcome);
        assert!(s.outcome.starts_with("Docked"));
        assert!(s.trail.len() > 10);
    }

    #[test]
    fn the_aircraft_holds_its_cruise() {
        let mut h = start(VehicleKind::Aircraft, "cruise");
        h.control.autopilot = true;
        for _ in 0..60 * 60 {
            h.frames(1);
        }
        let s = h.summary().unwrap_or_else(|| panic!("no summary"));
        let a = s.air.unwrap_or_else(|| panic!("no aircraft"));
        assert!(!s.ended, "{}", s.outcome);
        assert!((a.altitude_m - 1500.0).abs() < 60.0, "{}", a.altitude_m);
    }

    #[test]
    fn the_rover_climbs_a_gentle_moon_hill() {
        let mut h = start(VehicleKind::Rover, "");
        h.control.autopilot = true;
        h.control.warp = MAX_WARP;
        for _ in 0..60 * 120 {
            h.frames(1);
        }
        let s = h.summary().unwrap_or_else(|| panic!("no summary"));
        assert!(s.outcome.starts_with("Arrived"), "{}", s.outcome);
        assert!(s.profile.len() > 90);
    }

    #[test]
    fn a_steep_hill_tips_a_tall_rover() {
        let mut h = Hangar::default();
        h.start(&VehicleStart {
            kind: VehicleKind::Rover,
            scenario: String::new(),
            design: String::new(),
            world: "moon".into(),
            surface: "rock".into(),
            slope_deg: 40.0,
            rover_torque_nm: Some(2000.0),
            rover_com_height_m: Some(2.5),
        })
        .unwrap_or_else(|e| panic!("{e}"));
        h.control.autopilot = true;
        h.control.warp = MAX_WARP;
        for _ in 0..60 * 60 {
            h.frames(1);
        }
        let s = h.summary().unwrap_or_else(|| panic!("no summary"));
        assert!(s.failed, "{}", s.outcome);
    }

    /// With `UPDATE_FIXTURES=1`, saves a satellite report and each live
    /// vehicle part way through, for the Vehicles screen's screenshot tests.
    #[test]
    fn vehicles_fixture() {
        let sat = satellite(&ask()).unwrap_or_else(|e| panic!("{e}"));
        let mut dock = start(VehicleKind::Docking, "below");
        dock.control.autopilot = true;
        dock.control.warp = MAX_WARP;
        for _ in 0..60 * 12 {
            dock.frames(1);
        }
        let mut air = start(VehicleKind::Aircraft, "cruise");
        air.control.autopilot = true;
        air.control.hold_altitude_m = 1800.0;
        for _ in 0..60 * 20 {
            air.frames(1);
        }
        let mut rv = start(VehicleKind::Rover, "");
        rv.control.autopilot = true;
        for _ in 0..60 * 8 {
            rv.frames(1);
        }
        let live = |h: &Hangar| h.summary().unwrap_or_else(|| panic!("no summary"));
        let (d, a, r) = (live(&dock), live(&air), live(&rv));
        assert!(
            !d.ended && !a.ended && !r.ended,
            "{} / {} / {}",
            d.outcome,
            a.outcome,
            r.outcome
        );
        if std::env::var("UPDATE_FIXTURES").is_err() {
            return;
        }
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ui/tests/visual/fixtures/vehicles.json");
        let text = serde_json::to_string_pretty(&serde_json::json!({
            "sat": { "ask": {
                "panel_m2": 1.2, "cell_efficiency": 0.29, "battery_wh": 100.0, "load_w": 80.0,
                "radiator_m2": 1.0, "absorptivity": 0.3, "emissivity": 0.8, "mass_kg": 100.0,
                "altitude_km": 400.0, "beta_deg": 0.0, "orbits": 3 }, "report": sat },
            "live": { "docking": d, "aircraft": a, "rover": r },
        }))
        .unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&out, text + "\n").unwrap_or_else(|e| panic!("{e}"));
    }
}
