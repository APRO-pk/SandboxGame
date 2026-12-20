//! A satellite's power and heat over its orbit.
//!
//! Power: solar panels charge a battery in sunlight; the loads drain it all
//! the time. Heat: the satellite is one lump of metal that takes in sunlight,
//! sunlight reflected off the Earth (albedo), the Earth's own infrared glow
//! and its electronics' waste heat, and loses heat by radiating to space.
//! Earth's shadow is a cylinder behind the Earth, with the Sun along +x.
//!
//! Figures: solar constant 1361 W/m^2 (SORCE/TIM total solar irradiance),
//! Earth albedo 0.30 and outgoing infrared 237 W/m^2 (the Earth's energy
//! budget), Stefan-Boltzmann constant 5.670 374 419e-8 W/(m^2 K^4).

use sandbox_core::det_math;
use sandbox_core::vec3::Vec3;
use sandbox_orbits::{EARTH_MEAN_RADIUS_M, EARTH_MU, Orbit, circular_speed};

pub const SOLAR_CONSTANT_W_M2: f64 = 1361.0;
pub const EARTH_ALBEDO: f64 = 0.30;
pub const EARTH_IR_W_M2: f64 = 237.0;
pub const STEFAN_BOLTZMANN: f64 = 5.670_374_419e-8;
/// Electronics are happy between these, K (-20 and +50 degrees C).
pub const COLD_LIMIT_K: f64 = 253.15;
pub const HOT_LIMIT_K: f64 = 323.15;

/// A satellite's power and thermal design.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Design {
    /// Solar panel area, m^2; the panels track the Sun.
    pub panel_m2: f64,
    /// Share of sunlight the cells turn into electricity (0.29 for
    /// triple-junction cells).
    pub cell_efficiency: f64,
    pub battery_wh: f64,
    /// Electrical load, W; all of it ends up as heat inside.
    pub load_w: f64,
    /// Body area facing the Sun (and the Earth), m^2.
    pub body_sun_m2: f64,
    /// Radiator area, m^2: the surface that sheds heat.
    pub radiator_m2: f64,
    /// Surface absorptivity (sunlight) and emissivity (infrared).
    pub absorptivity: f64,
    pub emissivity: f64,
    /// Heat capacity of the whole satellite, J/K (mass times about 900 for
    /// aluminium).
    pub heat_capacity_j_k: f64,
}

impl Design {
    /// A small Earth-observation satellite: 2 m^2 of panels, a 100 Wh
    /// battery, 80 W of loads, 100 kg of aluminium.
    #[must_use]
    pub fn small() -> Self {
        Design {
            panel_m2: 1.2,
            cell_efficiency: 0.29,
            battery_wh: 100.0,
            load_w: 80.0,
            body_sun_m2: 0.5,
            radiator_m2: 1.0,
            absorptivity: 0.3,
            emissivity: 0.8,
            heat_capacity_j_k: 100.0 * 900.0,
        }
    }
}

/// One sample along the run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub t_s: f64,
    pub sunlit: bool,
    pub battery_wh: f64,
    pub temperature_k: f64,
    /// Power from the panels, W.
    pub solar_w: f64,
}

/// What went wrong, first time only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    /// The battery ran flat at this time: the satellite browned out.
    BatteryFlat {
        t_s: f64,
    },
    TooCold {
        t_s: f64,
        temperature_k: f64,
    },
    TooHot {
        t_s: f64,
        temperature_k: f64,
    },
}

/// The run's result.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub period_s: f64,
    /// Share of each orbit spent in the Earth's shadow.
    pub eclipse_fraction: f64,
    pub min_charge: f64,
    pub min_temperature_k: f64,
    pub max_temperature_k: f64,
    /// Average power from the panels over an orbit, W.
    pub mean_solar_w: f64,
    pub troubles: Vec<Trouble>,
    pub samples: Vec<Sample>,
}

/// Whether a point is in the Earth's cylindrical shadow (Sun along +x).
#[must_use]
pub fn in_shadow(r: Vec3) -> bool {
    r.x < 0.0 && det_math::hypot(r.y, r.z) < EARTH_MEAN_RADIUS_M
}

/// A circular orbit at `altitude_m`, tipped `beta_rad` out of the Sun's
/// direction (the beta angle: 0 has the longest eclipse).
#[must_use]
pub fn circular(altitude_m: f64, beta_rad: f64) -> Orbit {
    let r = EARTH_MEAN_RADIUS_M + altitude_m;
    let v = circular_speed(EARTH_MU, r);
    // The orbit plane holds the Sun's direction tipped by beta, so the
    // satellite passes straight behind the Earth when beta is 0.
    let (sb, cb) = (det_math::sin(beta_rad), det_math::cos(beta_rad));
    let pos = Vec3::new(r * cb, 0.0, r * sb);
    let vel = Vec3::new(0.0, v, 0.0);
    Orbit::from_state(EARTH_MU, pos, vel, 0.0).unwrap_or_else(|e| panic!("circular orbit: {e:?}"))
}

/// Flies `design` on `orbit` for `orbits` turns, starting with a full
/// battery at `start_k`, in steps of `dt_s`.
#[must_use]
pub fn run(design: &Design, orbit: &Orbit, orbits: u32, start_k: f64, dt_s: f64) -> Report {
    let period = orbit.period();
    let steps = (period * f64::from(orbits) / dt_s).ceil() as u64;
    let mut battery = design.battery_wh;
    let mut temp = start_k;
    let mut samples = Vec::with_capacity(steps as usize + 1);
    let mut troubles = Vec::new();
    let (mut shadow_steps, mut solar_sum) = (0u64, 0.0);
    let (mut min_charge, mut tmin, mut tmax) = (1.0f64, temp, temp);
    let mut flat = false;
    let (mut cold, mut hot) = (false, false);
    for i in 0..=steps {
        let t = i as f64 * dt_s;
        let (r, _) = orbit.state_at(t);
        let sunlit = !in_shadow(r);
        let rr = r.length();
        // The Earth fills this share of the sky seen from the satellite.
        let view = (EARTH_MEAN_RADIUS_M / rr) * (EARTH_MEAN_RADIUS_M / rr);
        let solar_w = if sunlit {
            SOLAR_CONSTANT_W_M2 * design.panel_m2 * design.cell_efficiency
        } else {
            0.0
        };
        // Albedo: the lit half of the Earth below; strongest over the subsolar
        // point.
        let sun_below = (r.x / rr).max(0.0);
        let q_in = if sunlit {
            design.absorptivity * design.body_sun_m2 * SOLAR_CONSTANT_W_M2
        } else {
            0.0
        } + design.absorptivity
            * design.body_sun_m2
            * SOLAR_CONSTANT_W_M2
            * EARTH_ALBEDO
            * view
            * sun_below
            + design.emissivity * design.body_sun_m2 * EARTH_IR_W_M2 * view
            + design.load_w;
        let t2 = temp * temp;
        let q_out = design.emissivity * design.radiator_m2 * STEFAN_BOLTZMANN * t2 * t2;
        samples.push(Sample {
            t_s: t,
            sunlit,
            battery_wh: battery,
            temperature_k: temp,
            solar_w,
        });
        if i == steps {
            break;
        }
        if !sunlit {
            shadow_steps += 1;
        }
        solar_sum += solar_w;
        battery = (battery + (solar_w - design.load_w) * dt_s / 3600.0).min(design.battery_wh);
        if battery <= 0.0 {
            battery = 0.0;
            if !flat {
                flat = true;
                troubles.push(Trouble::BatteryFlat { t_s: t });
            }
        }
        temp += (q_in - q_out) * dt_s / design.heat_capacity_j_k;
        min_charge = min_charge.min(battery / design.battery_wh);
        tmin = tmin.min(temp);
        tmax = tmax.max(temp);
        if temp < COLD_LIMIT_K && !cold {
            cold = true;
            troubles.push(Trouble::TooCold {
                t_s: t,
                temperature_k: temp,
            });
        }
        if temp > HOT_LIMIT_K && !hot {
            hot = true;
            troubles.push(Trouble::TooHot {
                t_s: t,
                temperature_k: temp,
            });
        }
    }
    Report {
        period_s: period,
        eclipse_fraction: shadow_steps as f64 / steps as f64,
        min_charge,
        min_temperature_k: tmin,
        max_temperature_k: tmax,
        mean_solar_w: solar_sum / steps as f64,
        troubles,
        samples,
    }
}

/// The radiator area that holds a satellite at `target_k` on average, m^2:
/// the area whose radiated heat matches the mean heat coming in.
#[must_use]
pub fn radiator_for(design: &Design, eclipse_fraction: f64, view: f64, target_k: f64) -> f64 {
    let sun = (1.0 - eclipse_fraction)
        * design.absorptivity
        * design.body_sun_m2
        * SOLAR_CONSTANT_W_M2
        * (1.0 + EARTH_ALBEDO * view * 0.5);
    let ir = design.emissivity * design.body_sun_m2 * EARTH_IR_W_M2 * view;
    let t2 = target_k * target_k;
    (sun + ir + design.load_w) / (design.emissivity * STEFAN_BOLTZMANN * t2 * t2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_low_orbit_spends_over_a_third_of_each_turn_in_shadow() {
        // At 400 km with beta 0 the shadow covers asin(R/r)/pi of the orbit:
        // asin(6371/6771)/pi = 0.390.
        let o = circular(400_000.0, 0.0);
        let r = run(&Design::small(), &o, 1, 293.0, 5.0);
        assert!(
            (r.eclipse_fraction - 0.390).abs() < 0.01,
            "{}",
            r.eclipse_fraction
        );
        assert!(
            (r.period_s / 60.0 - 92.4).abs() < 0.5,
            "{}",
            r.period_s / 60.0
        );
    }

    #[test]
    fn geostationary_eclipses_are_short_and_tilted_orbits_have_none() {
        let geo = circular(35_786_000.0, 0.0);
        let r = run(&Design::small(), &geo, 1, 293.0, 60.0);
        // About 70 minutes of a 24-hour day at the equinox.
        assert!(
            r.eclipse_fraction > 0.04 && r.eclipse_fraction < 0.06,
            "{}",
            r.eclipse_fraction
        );
        // A dawn-dusk orbit (beta 90 degrees) never enters the shadow.
        let dd = circular(700_000.0, core::f64::consts::FRAC_PI_2);
        assert_eq!(
            run(&Design::small(), &dd, 2, 293.0, 10.0).eclipse_fraction,
            0.0
        );
    }

    #[test]
    fn a_small_battery_runs_flat_in_the_shadow() {
        let mut d = Design::small();
        d.battery_wh = 30.0;
        let r = run(&d, &circular(400_000.0, 0.0), 3, 293.0, 5.0);
        assert!(
            r.troubles
                .iter()
                .any(|t| matches!(t, Trouble::BatteryFlat { .. }))
        );
        // The design as built gets through with charge to spare: 80 W for
        // 36 minutes is 48 Wh of a 100 Wh battery.
        let ok = run(&Design::small(), &circular(400_000.0, 0.0), 3, 293.0, 5.0);
        assert!(
            ok.min_charge > 0.4 && ok.min_charge < 0.6,
            "{}",
            ok.min_charge
        );
        assert!(
            !ok.troubles
                .iter()
                .any(|t| matches!(t, Trouble::BatteryFlat { .. }))
        );
    }

    #[test]
    fn too_little_radiator_cooks_the_electronics_and_the_sizing_rule_fixes_it() {
        let o = circular(400_000.0, 0.0);
        let mut d = Design::small();
        d.load_w = 400.0;
        d.panel_m2 = 4.0;
        d.battery_wh = 400.0;
        d.radiator_m2 = 0.4;
        let hot = run(&d, &o, 12, 293.0, 10.0);
        assert!(
            hot.troubles
                .iter()
                .any(|t| matches!(t, Trouble::TooHot { .. })),
            "{:?}",
            hot.max_temperature_k
        );
        let ratio = EARTH_MEAN_RADIUS_M / (EARTH_MEAN_RADIUS_M + 400_000.0);
        let view = ratio * ratio;
        d.radiator_m2 = radiator_for(&d, hot.eclipse_fraction, view, 293.0);
        let fixed = run(&d, &o, 12, 293.0, 10.0);
        assert!(
            fixed.troubles.is_empty(),
            "{:?} {} {}",
            fixed.troubles,
            fixed.min_temperature_k,
            fixed.max_temperature_k
        );
        assert!((fixed.min_temperature_k + fixed.max_temperature_k) / 2.0 - 293.0 < 15.0);
    }

    #[test]
    fn the_temperature_swings_between_sun_and_shadow() {
        let r = run(&Design::small(), &circular(400_000.0, 0.0), 6, 293.0, 5.0);
        let last: Vec<&Sample> = r.samples.iter().rev().take(1110).collect();
        let lit = last
            .iter()
            .filter(|s| s.sunlit)
            .map(|s| s.temperature_k)
            .fold(0.0, f64::max);
        let dark = last
            .iter()
            .filter(|s| !s.sunlit)
            .map(|s| s.temperature_k)
            .fold(1e9, f64::min);
        assert!(lit > dark + 3.0, "lit {lit} dark {dark}");
    }
}
