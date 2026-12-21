//! Radiation belts as a design limit. Charged particles trapped by a
//! planet's magnetic field form belts: an inner one of hard protons and an
//! outer one of electrons, which a few millimetres of aluminium stop far
//! better than protons. The dose a spacecraft collects depends on how long
//! its orbit spends in each belt and how thick its shielding is.
//!
//! The belt shapes are a teaching model fitted to rough published doses
//! (about 0.2 krad a year in low orbit, tens in geostationary orbit behind
//! 1 mm of aluminium, far more crossing the inner belt), not a space-weather
//! forecast.

use sandbox_core::det_math;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Belts {
    pub planet: &'static str,
    pub radius_km: f64,
    pub mu_km3_s2: f64,
    /// Inner (proton) belt: peak dose, krad a year behind 1 mm Al; centre and
    /// width in planet radii.
    pub inner: (f64, f64, f64),
    /// Outer (electron) belt, the same.
    pub outer: (f64, f64, f64),
    /// Cosmic rays everywhere, krad a year.
    pub background: f64,
}

pub const EARTH: Belts = Belts {
    planet: "Earth",
    radius_km: 6_371.0,
    mu_km3_s2: 398_600.4,
    inner: (300.0, 1.6, 0.2),
    outer: (100.0, 4.5, 1.5),
    background: 0.005,
};

/// Jupiter's belts are about a thousand times fiercer than Earth's.
pub const JUPITER: Belts = Belts {
    planet: "Jupiter",
    radius_km: 69_911.0,
    mu_km3_s2: 126_686_534.0,
    inner: (300_000.0, 2.0, 0.6),
    outer: (50_000.0, 8.0, 3.0),
    background: 0.005,
};

#[must_use]
pub fn belts(planet: &str) -> Option<Belts> {
    match planet {
        "earth" => Some(EARTH),
        "jupiter" => Some(JUPITER),
        _ => None,
    }
}

/// How much of each belt gets through `shield_mm` of aluminium (1 mm is the
/// reference): protons lose about half every 8 mm, electrons every 1.5 mm.
fn through(shield_mm: f64) -> (f64, f64) {
    let extra = (shield_mm - 1.0).max(-0.9);
    (
        det_math::exp(-extra * std::f64::consts::LN_2 / 8.0),
        det_math::exp(-extra * std::f64::consts::LN_2 / 1.5),
    )
}

/// Dose rate at `altitude_km`, krad a year, as (inner, outer, background).
#[must_use]
pub fn rate_parts(b: &Belts, altitude_km: f64, shield_mm: f64) -> (f64, f64, f64) {
    let r = (b.radius_km + altitude_km.max(0.0)) / b.radius_km;
    let g = |(peak, c, w): (f64, f64, f64)| {
        let z = (r - c) / w;
        peak * det_math::exp(-z * z)
    };
    let (p, e) = through(shield_mm);
    (g(b.inner) * p, g(b.outer) * e, b.background)
}

#[must_use]
pub fn rate(b: &Belts, altitude_km: f64, shield_mm: f64) -> f64 {
    let (i, o, c) = rate_parts(b, altitude_km, shield_mm);
    i + o + c
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OrbitDose {
    /// Average krad a year over one orbit.
    pub krad_per_year: f64,
    pub mission_krad: f64,
    /// Share of the dose from the inner belt, outer belt and cosmic rays.
    pub shares: [f64; 3],
    /// Share of each orbit spent where the rate is above 10 krad a year.
    pub time_in_belts: f64,
    pub period_h: f64,
    /// Rate against altitude, for the chart: (km, krad a year).
    pub profile: Vec<(f64, f64)>,
    /// Which electronics last the mission, by tolerance.
    pub parts: Vec<(String, f64, bool)>,
}

/// Electronics by how much dose they survive, krad.
pub const TOLERANCE: [(&str, f64); 3] = [
    ("Shop-bought chips", 10.0),
    ("Radiation-tolerant", 50.0),
    ("Radiation-hardened", 300.0),
];

/// The dose for an orbit from `perigee_km` to `apogee_km` over `years`.
#[must_use]
pub fn orbit_dose(
    b: &Belts,
    perigee_km: f64,
    apogee_km: f64,
    shield_mm: f64,
    years: f64,
) -> OrbitDose {
    let (lo, hi) = if perigee_km <= apogee_km {
        (perigee_km, apogee_km)
    } else {
        (apogee_km, perigee_km)
    };
    let rp = b.radius_km + lo.max(0.0);
    let ra = b.radius_km + hi.max(0.0);
    let a = 0.5 * (rp + ra);
    let e = (ra - rp) / (ra + rp);
    let n_samples = 720;
    let (mut sum, mut parts, mut inside) = (0.0, [0.0; 3], 0usize);
    // Equal steps in time: mean anomaly to eccentric anomaly by Newton.
    for k in 0..n_samples {
        let m = std::f64::consts::TAU * (k as f64 + 0.5) / n_samples as f64;
        let mut ea = m;
        for _ in 0..30 {
            ea -= (ea - e * det_math::sin(ea) - m) / (1.0 - e * det_math::cos(ea));
        }
        let r = a * (1.0 - e * det_math::cos(ea));
        let (i, o, c) = rate_parts(b, r - b.radius_km, shield_mm);
        let t = i + o + c;
        sum += t;
        parts[0] += i;
        parts[1] += o;
        parts[2] += c;
        if t > 10.0 {
            inside += 1;
        }
    }
    let avg = sum / n_samples as f64;
    let mission = avg * years.max(0.0);
    let top = (hi * 1.2).max(2.0 * b.radius_km);
    OrbitDose {
        krad_per_year: avg,
        mission_krad: mission,
        shares: parts.map(|p| if sum > 0.0 { p / sum } else { 0.0 }),
        time_in_belts: inside as f64 / n_samples as f64,
        period_h: std::f64::consts::TAU * (a * a * a / b.mu_km3_s2).sqrt() / 3_600.0,
        profile: (0..=120)
            .map(|i| {
                let h = 100.0 + (top - 100.0) * f64::from(i) / 120.0;
                (h, rate(b, h, shield_mm))
            })
            .collect(),
        parts: TOLERANCE
            .iter()
            .map(|(n, t)| ((*n).to_string(), *t, mission <= *t))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_orbit_is_gentle_and_geostationary_is_not() {
        let leo = orbit_dose(&EARTH, 400.0, 400.0, 1.0, 1.0).krad_per_year;
        let geo = orbit_dose(&EARTH, 35_786.0, 35_786.0, 1.0, 1.0).krad_per_year;
        assert!((0.05..1.0).contains(&leo), "{leo}");
        assert!((5.0..60.0).contains(&geo), "{geo}");
    }

    #[test]
    fn a_transfer_orbit_crosses_the_inner_belt() {
        let gto = orbit_dose(&EARTH, 250.0, 35_786.0, 1.0, 1.0);
        let geo = orbit_dose(&EARTH, 35_786.0, 35_786.0, 1.0, 1.0);
        assert!(
            gto.krad_per_year > geo.krad_per_year,
            "{} {}",
            gto.krad_per_year,
            geo.krad_per_year
        );
        // Behind thin walls the outer belt's electrons give most of it.
        assert!(
            gto.shares[0] > 0.05 && gto.shares[1] > gto.shares[0],
            "{:?}",
            gto.shares
        );
        assert!(gto.time_in_belts > 0.05);
    }

    #[test]
    fn shielding_stops_electrons_better_than_protons() {
        let thin = orbit_dose(&EARTH, 35_786.0, 35_786.0, 1.0, 1.0).krad_per_year;
        let thick = orbit_dose(&EARTH, 35_786.0, 35_786.0, 6.0, 1.0).krad_per_year;
        assert!(thick < thin / 5.0, "{thin} {thick}");
        let pin = rate_parts(&EARTH, 3_800.0, 1.0).0;
        let pthick = rate_parts(&EARTH, 3_800.0, 6.0).0;
        assert!(pthick > pin * 0.5);
    }

    #[test]
    fn jupiter_is_a_design_limit_and_the_parts_list_says_so() {
        let j = orbit_dose(&JUPITER, 300_000.0, 300_000.0, 10.0, 2.0);
        assert!(j.parts.iter().all(|p| !p.2), "{:?}", j.parts);
        let l = orbit_dose(&EARTH, 500.0, 500.0, 2.0, 5.0);
        assert!(l.parts[0].2);
        assert!((l.period_h - 1.58).abs() < 0.05, "{}", l.period_h);
    }
}
