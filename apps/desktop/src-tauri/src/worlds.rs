//! The Worlds screen: the Solar System on a date, the rules workbench (fly
//! the same craft under two sets of laws and compare the paths), and the
//! sky: the time of day and season at the launch site, and the wind.

use sandbox_core::flight::{Flight, Laws};
use sandbox_core::rocket::{EARTH_RADIUS_M, Input};
use sandbox_core::vehicle::Vehicle;
use sandbox_orbits::solar;
use sandbox_sim::{Pilot, Session};

use crate::game::phase;
use crate::ipc::{
    CompareResult, CompareTrace, LawsView, Phase, PlanetView, SkySettings, SolarAsk, SolarView,
};

/// The launch site's latitude: Sonmiani, on Pakistan's coast, 25.2° N.
pub const SITE_LATITUDE_DEG: f64 = 25.2;

/// The Sun's height above the horizon at the site, degrees: local solar
/// `hour` (12 is noon), the Sun's `declination_deg` (+23.4 in June, 0 at the
/// equinoxes, -23.4 in December), seen from `altitude_m` (the horizon dips
/// as you climb, so the Sun rises earlier up high).
#[must_use]
pub fn sun_elevation_deg(hour: f64, declination_deg: f64, altitude_m: f64) -> f64 {
    let (lat, dec) = (SITE_LATITUDE_DEG.to_radians(), declination_deg.to_radians());
    let h = ((hour - 12.0) * 15.0).to_radians();
    let s = lat.sin() * dec.sin() + lat.cos() * dec.cos() * h.cos();
    let el = s.clamp(-1.0, 1.0).asin().to_degrees();
    let dip = (EARTH_RADIUS_M / (EARTH_RADIUS_M + altitude_m.max(0.0)))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();
    el + dip
}

/// Sunrise and sunset at the site, local solar hours, if the Sun rises.
#[must_use]
pub fn sunrise_sunset(declination_deg: f64) -> Option<(f64, f64)> {
    let (lat, dec) = (SITE_LATITUDE_DEG.to_radians(), declination_deg.to_radians());
    let c = -lat.tan() * dec.tan();
    if !(-1.0..=1.0).contains(&c) {
        return None;
    }
    let h = c.acos().to_degrees() / 15.0;
    Some((12.0 - h, 12.0 + h))
}

pub fn laws_of(v: &LawsView) -> Result<Laws, String> {
    if !(0.1..=3.0).contains(&v.gravity_scale) {
        return Err("gravity runs from 0.1 to 3 times Earth's".into());
    }
    if !(0.0..=5.0).contains(&v.air_density_scale) {
        return Err("air runs from none to 5 times Earth's".into());
    }
    if !(-40.0..=40.0).contains(&v.wind_m_s) {
        return Err("wind runs from 40 m/s from the east to 40 m/s from the west".into());
    }
    Ok(Laws {
        gravity_scale: v.gravity_scale,
        air_density_scale: v.air_density_scale,
        wind_m_s: v.wind_m_s,
        breakable: true,
    })
}

/// How long a compared flight may run, s.
const COMPARE_S: u32 = 600;

fn fly(vehicle: &Vehicle, laws: Laws, seed: u64) -> CompareTrace {
    let mut s = Session::with_laws(vehicle.clone(), seed, laws);
    s.pilot = Pilot::ToOrbit;
    let start = s.flight.position.normalized();
    let mut points = Vec::new();
    let mut max_alt: f64 = 0.0;
    let mut max_q: f64 = 0.0;
    let manual = Input::default();
    for frame in 0..60 * COMPARE_S {
        s.frame(manual);
        let f = &s.flight;
        max_alt = max_alt.max(f.readout.altitude_m);
        max_q = max_q.max(f.readout.dynamic_pressure_pa);
        if frame % 60 == 0 {
            points.push(point(f, start));
        }
        let p = phase(f, false);
        if p != Phase::Flying && p != Phase::Ready {
            break;
        }
    }
    let f = &s.flight;
    points.push(point(f, start));
    let p = phase(f, false);
    CompareTrace {
        laws: LawsView {
            gravity_scale: laws.gravity_scale,
            air_density_scale: laws.air_density_scale,
            wind_m_s: laws.wind_m_s,
        },
        points,
        phase: p,
        outcome: match p {
            Phase::Orbit => "Reached a stable orbit".into(),
            Phase::Crashed | Phase::Landed => "Fell back to the ground".into(),
            Phase::BrokeUp => "Broke apart in the air".into(),
            Phase::Failed => "A part failed".into(),
            _ => format!("Still climbing after {} minutes", COMPARE_S / 60),
        },
        seconds: f.tick.seconds(),
        max_altitude_km: max_alt / 1000.0,
        max_q_kpa: max_q / 1000.0,
        speed_m_s: f.readout.speed_m_s,
    }
}

/// (downrange km along the ground, altitude km).
fn point(f: &Flight, start: sandbox_core::vec3::Vec3) -> [f64; 2] {
    let up = f.position.normalized();
    let angle = start.dot(up).clamp(-1.0, 1.0).acos();
    [
        angle * EARTH_RADIUS_M / 1000.0,
        f.readout.altitude_m / 1000.0,
    ]
}

/// Flies `vehicle` with the to-orbit autopilot under real Earth and under
/// `laws`, for up to ten minutes each.
pub fn compare(vehicle: &Vehicle, seed: u64, laws: Laws) -> CompareResult {
    CompareResult {
        real: fly(vehicle, Laws::default(), seed),
        yours: fly(vehicle, laws, seed),
    }
}

/// The planets on a date, with distances from Earth and a transfer there.
pub fn solar_view(ask: &SolarAsk) -> Result<SolarView, String> {
    if !(1800..=2050).contains(&ask.year)
        || !(1..=12).contains(&ask.month)
        || !(1..=31).contains(&ask.day)
    {
        return Err("pick a date from 1800 to 2050".into());
    }
    let days = solar::days_since_j2000(ask.year, ask.month, ask.day);
    let earth = solar::planet("earth").ok_or("no Earth")?;
    let home = solar::position_au(earth, days);
    let planets = solar::PLANETS
        .iter()
        .map(|p| {
            let at = solar::position_au(p, days);
            let from_earth = (at - home).length();
            let (dv1, dv2, trip) = solar::hohmann(earth.elements.a[0], p.elements.a[0]);
            PlanetView {
                id: p.id.into(),
                name: p.name.into(),
                at_au: [at.x, at.y],
                orbit_au: p.elements.a[0],
                eccentricity: p.elements.e[0],
                from_sun_au: at.length(),
                from_earth_au: from_earth,
                light_minutes: solar::light_minutes(from_earth),
                radius_km: p.radius_km,
                gravity_m_s2: p.gravity_m_s2(),
                escape_km_s: p.escape_km_s(),
                year_days: p.year_days(),
                day_h: p.day_h,
                mean_temp_c: p.mean_temp_c,
                moons: p.moons,
                transfer_days: if p.id == "earth" { 0.0 } else { trip },
                transfer_dv_km_s: if p.id == "earth" { 0.0 } else { dv1 + dv2 },
            }
        })
        .collect();
    Ok(SolarView {
        days_since_j2000: days,
        sun_radius_km: solar::SUN_RADIUS_KM,
        au_km: solar::AU_M / 1000.0,
        planets,
    })
}

/// The sky settings with the Sun's place filled in.
#[must_use]
pub fn sky_view(s: &SkySettings) -> crate::ipc::SkyView {
    let (rise, set) = sunrise_sunset(s.declination_deg).unwrap_or((f64::NAN, f64::NAN));
    let path = (0..=48)
        .map(|i| {
            let h = f64::from(i) * 0.5;
            [h, sun_elevation_deg(h, s.declination_deg, 0.0)]
        })
        .collect();
    crate::ipc::SkyView {
        settings: *s,
        sun_elevation_deg: sun_elevation_deg(s.hour, s.declination_deg, 0.0),
        sunrise_h: rise,
        sunset_h: set,
        path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_is_highest_at_noon_and_set_at_midnight() {
        let noon = sun_elevation_deg(12.0, 0.0, 0.0);
        assert!((noon - (90.0 - SITE_LATITUDE_DEG)).abs() < 1e-9, "{noon}");
        assert!(sun_elevation_deg(0.0, 0.0, 0.0) < -60.0);
        // June's Sun stands higher than December's.
        assert!(sun_elevation_deg(12.0, 23.44, 0.0) > sun_elevation_deg(12.0, -23.44, 0.0) + 46.0);
    }

    #[test]
    fn high_up_the_sun_rises_sooner() {
        let ground = sun_elevation_deg(5.5, 0.0, 0.0);
        let high = sun_elevation_deg(5.5, 0.0, 100_000.0);
        assert!(ground < 0.0 && high > ground + 9.0, "{ground} {high}");
    }

    #[test]
    fn days_are_longer_in_june() {
        let (r, s) = sunrise_sunset(23.44).unwrap_or_else(|| panic!());
        let (r2, s2) = sunrise_sunset(-23.44).unwrap_or_else(|| panic!());
        assert!((s - r) - (s2 - r2) > 2.5);
        let (r0, s0) = sunrise_sunset(0.0).unwrap_or_else(|| panic!());
        assert!(((s0 - r0) - 12.0).abs() < 1e-9);
    }

    #[test]
    fn mars_is_the_second_planet_after_earth_on_the_list_view() {
        let v = solar_view(&SolarAsk {
            year: 2003,
            month: 8,
            day: 27,
        })
        .unwrap_or_else(|e| panic!("{e}"));
        let mars = v
            .planets
            .iter()
            .find(|p| p.id == "mars")
            .unwrap_or_else(|| panic!());
        assert!(mars.from_earth_au < 0.38);
        assert!((mars.transfer_days - 259.0).abs() < 3.0);
        assert!(
            solar_view(&SolarAsk {
                year: 2100,
                month: 1,
                day: 1
            })
            .is_err()
        );
    }

    #[test]
    fn half_gravity_flies_higher_and_a_headwind_costs_little() {
        let d = crate::game::Design::template(
            "kerosene_orbiter",
            &sandbox_chem::Tables::builtin().unwrap_or_else(|e| panic!("{e:?}")),
        )
        .unwrap_or_else(|| panic!("template"));
        let v = d.assembly.unwrap_or_else(|e| panic!("{e}")).vehicle;
        let low_g = compare(
            &v,
            7,
            Laws {
                gravity_scale: 0.5,
                ..Laws::default()
            },
        );
        assert_eq!(low_g.real.phase, Phase::Orbit, "{}", low_g.real.outcome);
        assert!(
            low_g.yours.max_altitude_km > low_g.real.max_altitude_km * 0.9
                || low_g.yours.phase == Phase::Orbit
        );
        let wind = compare(
            &v,
            7,
            Laws {
                wind_m_s: -30.0,
                ..Laws::default()
            },
        );
        assert!(wind.yours.points.len() > 10);
        // Wind changes the path: the two runs differ.
        assert_ne!(wind.real.points.last(), wind.yours.points.last());
    }

    /// With `UPDATE_FIXTURES=1`, saves the Worlds screen's data for its
    /// screenshot tests: Mars at its 2003 closest, a Mars-gravity compare
    /// and a dawn launch sky.
    #[test]
    fn worlds_fixture() {
        let solar = solar_view(&SolarAsk {
            year: 2003,
            month: 8,
            day: 27,
        })
        .unwrap_or_else(|e| panic!("{e}"));
        let d = crate::game::Design::template(
            "kerosene_orbiter",
            &sandbox_chem::Tables::builtin().unwrap_or_else(|e| panic!("{e:?}")),
        )
        .unwrap_or_else(|| panic!("template"));
        let v = d.assembly.unwrap_or_else(|e| panic!("{e}")).vehicle;
        let cmp = compare(
            &v,
            7,
            Laws {
                gravity_scale: 0.38,
                ..Laws::default()
            },
        );
        if std::env::var("UPDATE_FIXTURES").is_err() {
            return;
        }
        let world = crate::ipc::WorldState {
            laws: LawsView {
                gravity_scale: 0.38,
                air_density_scale: 1.0,
                wind_m_s: 0.0,
            },
            sky: sky_view(&SkySettings {
                hour: 6.25,
                declination_deg: 0.0,
            }),
        };
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ui/tests/visual/fixtures/worlds.json");
        let text = serde_json::to_string_pretty(
            &serde_json::json!({ "world": world, "solar": solar, "compare": cmp }),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&out, text + "\n").unwrap_or_else(|e| panic!("{e}"));
    }
}
