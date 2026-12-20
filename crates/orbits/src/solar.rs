//! The Solar System at true scale: where each planet is on a date, from the
//! mean orbital elements of JPL's "Approximate Positions of the Planets"
//! (E. M. Standish, table 1, good from 1800 to 2050), and each body's size
//! and gravity from NASA's planetary fact sheets.
//!
//! Positions are heliocentric, in the ecliptic of J2000, in AU.

use sandbox_core::det_math;
use sandbox_core::vec3::Vec3;

/// Metres in an astronomical unit (IAU 2012, exact).
pub const AU_M: f64 = 149_597_870_700.0;
/// The Sun's gravitational parameter, m^3/s^2.
pub const SUN_MU: f64 = 1.327_124_400_18e20;
/// Speed of light, m/s.
pub const LIGHT_M_S: f64 = 299_792_458.0;

/// A body's elements at J2000 and their change per Julian century:
/// semi-major axis (AU), eccentricity, inclination, mean longitude,
/// longitude of perihelion and of the ascending node (degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elements {
    pub a: [f64; 2],
    pub e: [f64; 2],
    pub i: [f64; 2],
    pub l: [f64; 2],
    pub peri: [f64; 2],
    pub node: [f64; 2],
}

/// A planet: its orbit and its body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planet {
    pub id: &'static str,
    pub name: &'static str,
    pub elements: Elements,
    pub radius_km: f64,
    /// Gravitational parameter, km^3/s^2.
    pub gm_km3_s2: f64,
    /// Length of a day (sunrise to sunrise), hours.
    pub day_h: f64,
    /// Mean surface (or 1 bar) temperature, °C.
    pub mean_temp_c: f64,
    /// Known moons (NASA, 2024).
    pub moons: u32,
}

impl Planet {
    /// Surface gravity, m/s^2.
    #[must_use]
    pub fn gravity_m_s2(&self) -> f64 {
        self.gm_km3_s2 * 1e9 / (self.radius_km * 1e3 * self.radius_km * 1e3)
    }

    /// Escape speed from the surface, km/s.
    #[must_use]
    pub fn escape_km_s(&self) -> f64 {
        (2.0 * self.gm_km3_s2 / self.radius_km).sqrt()
    }

    /// The orbit's period, days (Kepler's third law with the Sun's mass).
    #[must_use]
    pub fn year_days(&self) -> f64 {
        let a = self.elements.a[0] * AU_M;
        2.0 * core::f64::consts::PI * (a * a * a / SUN_MU).sqrt() / 86_400.0
    }
}

const fn el(
    a: [f64; 2],
    e: [f64; 2],
    i: [f64; 2],
    l: [f64; 2],
    peri: [f64; 2],
    node: [f64; 2],
) -> Elements {
    Elements {
        a,
        e,
        i,
        l,
        peri,
        node,
    }
}

/// The eight planets, Sun outward. Earth's elements are the Earth-Moon
/// barycentre's, as in the table.
pub const PLANETS: [Planet; 8] = [
    Planet {
        id: "mercury",
        name: "Mercury",
        elements: el(
            [0.387_099_27, 0.000_000_37],
            [0.205_635_93, 0.000_019_06],
            [7.004_979_02, -0.005_947_49],
            [252.250_323_50, 149_472.674_111_75],
            [77.457_796_28, 0.160_476_89],
            [48.330_765_93, -0.125_340_81],
        ),
        radius_km: 2439.7,
        gm_km3_s2: 22_032.0,
        day_h: 4222.6,
        mean_temp_c: 167.0,
        moons: 0,
    },
    Planet {
        id: "venus",
        name: "Venus",
        elements: el(
            [0.723_335_66, 0.000_003_90],
            [0.006_776_72, -0.000_041_07],
            [3.394_676_05, -0.000_788_90],
            [181.979_099_50, 58_517.815_387_29],
            [131.602_467_18, 0.002_683_29],
            [76.679_842_55, -0.277_694_18],
        ),
        radius_km: 6051.8,
        gm_km3_s2: 324_859.0,
        day_h: 2802.0,
        mean_temp_c: 464.0,
        moons: 0,
    },
    Planet {
        id: "earth",
        name: "Earth",
        elements: el(
            [1.000_002_61, 0.000_005_62],
            [0.016_711_23, -0.000_043_92],
            [-0.000_015_31, -0.012_946_68],
            [100.464_571_66, 35_999.372_449_81],
            [102.937_681_93, 0.323_273_64],
            [0.0, 0.0],
        ),
        radius_km: 6371.0,
        gm_km3_s2: 398_600.4,
        day_h: 24.0,
        mean_temp_c: 15.0,
        moons: 1,
    },
    Planet {
        id: "mars",
        name: "Mars",
        elements: el(
            [1.523_710_34, 0.000_018_47],
            [0.093_394_10, 0.000_078_82],
            [1.849_691_42, -0.008_131_31],
            [-4.553_432_05, 19_140.302_684_99],
            [-23.943_629_59, 0.444_410_88],
            [49.559_538_91, -0.292_573_43],
        ),
        radius_km: 3389.5,
        gm_km3_s2: 42_828.0,
        day_h: 24.66,
        mean_temp_c: -65.0,
        moons: 2,
    },
    Planet {
        id: "jupiter",
        name: "Jupiter",
        elements: el(
            [5.202_887_00, -0.000_116_07],
            [0.048_386_24, -0.000_132_53],
            [1.304_396_95, -0.001_837_14],
            [34.396_440_51, 3_034.746_127_75],
            [14.728_479_83, 0.212_526_68],
            [100.473_909_09, 0.204_691_06],
        ),
        radius_km: 69_911.0,
        gm_km3_s2: 126_686_534.0,
        day_h: 9.93,
        mean_temp_c: -110.0,
        moons: 95,
    },
    Planet {
        id: "saturn",
        name: "Saturn",
        elements: el(
            [9.536_675_94, -0.001_250_60],
            [0.053_861_79, -0.000_509_91],
            [2.485_991_87, 0.001_936_09],
            [49.954_244_23, 1_222.493_622_01],
            [92.598_878_31, -0.418_972_16],
            [113.662_424_48, -0.288_677_94],
        ),
        radius_km: 58_232.0,
        gm_km3_s2: 37_931_187.0,
        day_h: 10.66,
        mean_temp_c: -140.0,
        moons: 146,
    },
    Planet {
        id: "uranus",
        name: "Uranus",
        elements: el(
            [19.189_164_64, -0.001_961_76],
            [0.047_257_44, -0.000_043_97],
            [0.772_637_83, -0.002_429_39],
            [313.238_104_51, 428.482_027_85],
            [170.954_276_30, 0.408_052_81],
            [74.016_925_03, 0.042_405_89],
        ),
        radius_km: 25_362.0,
        gm_km3_s2: 5_793_939.0,
        day_h: 17.24,
        mean_temp_c: -195.0,
        moons: 28,
    },
    Planet {
        id: "neptune",
        name: "Neptune",
        elements: el(
            [30.069_922_76, 0.000_262_91],
            [0.008_590_48, 0.000_051_05],
            [1.770_043_47, 0.000_353_72],
            [-55.120_029_69, 218.459_453_25],
            [44.964_762_27, -0.322_414_64],
            [131.784_225_74, -0.005_086_64],
        ),
        radius_km: 24_622.0,
        gm_km3_s2: 6_836_529.0,
        day_h: 16.11,
        mean_temp_c: -200.0,
        moons: 16,
    },
];

/// The Sun's radius, km.
pub const SUN_RADIUS_KM: f64 = 695_700.0;

/// The planet with `id`.
#[must_use]
pub fn planet(id: &str) -> Option<&'static Planet> {
    PLANETS.iter().find(|p| p.id == id)
}

fn wrap_deg(x: f64) -> f64 {
    let r = x % 360.0;
    if r > 180.0 {
        r - 360.0
    } else if r < -180.0 {
        r + 360.0
    } else {
        r
    }
}

/// Where `p` is, `days` after J2000 (2000-01-01 12:00 TT), in AU.
#[must_use]
pub fn position_au(p: &Planet, days: f64) -> Vec3 {
    let t = days / 36_525.0;
    let k = &p.elements;
    let at = |v: [f64; 2]| v[0] + v[1] * t;
    let (a, e) = (at(k.a), at(k.e));
    let (i, l, peri, node) = (
        at(k.i).to_radians(),
        at(k.l),
        at(k.peri),
        at(k.node).to_radians(),
    );
    let w = (peri - at(k.node)).to_radians();
    let m = wrap_deg(l - peri).to_radians();
    // Kepler's equation, M = E - e sin E, by Newton's method.
    let mut ea = m + e * det_math::sin(m);
    for _ in 0..12 {
        let f = ea - e * det_math::sin(ea) - m;
        ea -= f / (1.0 - e * det_math::cos(ea));
    }
    let xp = a * (det_math::cos(ea) - e);
    let yp = a * (1.0 - e * e).sqrt() * det_math::sin(ea);
    let (cw, sw) = (det_math::cos(w), det_math::sin(w));
    let (cn, sn) = (det_math::cos(node), det_math::sin(node));
    let (ci, si) = (det_math::cos(i), det_math::sin(i));
    Vec3::new(
        (cw * cn - sw * sn * ci) * xp + (-sw * cn - cw * sn * ci) * yp,
        (cw * sn + sw * cn * ci) * xp + (-sw * sn + cw * cn * ci) * yp,
        (sw * si) * xp + (cw * si) * yp,
    )
}

/// Days from J2000 to a calendar date at noon (Gregorian).
#[must_use]
pub fn days_since_j2000(year: i32, month: u32, day: u32) -> f64 {
    // Days from civil, after Howard Hinnant's algorithm.
    let y = i64::from(year) - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(month) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    // 2000-01-01 is day 10957 since 1970-01-01.
    #[allow(clippy::cast_precision_loss)]
    let d = (days - 10_957) as f64;
    d
}

/// A Hohmann transfer between two circular orbits round the Sun of radius
/// `from_au` and `to_au`: the two burns (km/s) and the trip (days).
#[must_use]
pub fn hohmann(from_au: f64, to_au: f64) -> (f64, f64, f64) {
    let (r1, r2) = (from_au * AU_M, to_au * AU_M);
    let at = (r1 + r2) / 2.0;
    let v2 = (SUN_MU / r2).sqrt();
    let dv1 = ((SUN_MU / r1).sqrt() * ((2.0 * r2 / (r1 + r2)).sqrt() - 1.0)).abs();
    let dv2 = (v2 * (1.0 - (2.0 * r1 / (r1 + r2)).sqrt())).abs();
    let days = core::f64::consts::PI * (at * at * at / SUN_MU).sqrt() / 86_400.0;
    (dv1 / 1000.0, dv2 / 1000.0, days)
}

/// Light time over `distance_au`, minutes.
#[must_use]
pub fn light_minutes(distance_au: f64) -> f64 {
    distance_au * AU_M / LIGHT_M_S / 60.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn earth() -> &'static Planet {
        planet("earth").unwrap_or_else(|| panic!("earth"))
    }

    #[test]
    fn the_earth_is_closest_in_january_and_farthest_in_july() {
        let jan = position_au(earth(), days_since_j2000(2024, 1, 3)).length();
        let jul = position_au(earth(), days_since_j2000(2024, 7, 5)).length();
        assert!((jan - 0.9833).abs() < 0.0005, "{jan}");
        assert!((jul - 1.0167).abs() < 0.0005, "{jul}");
    }

    #[test]
    fn mars_came_closest_in_august_2003() {
        let d = days_since_j2000(2003, 8, 27);
        let gap = (position_au(planet("mars").unwrap_or_else(|| panic!()), d)
            - position_au(earth(), d))
        .length();
        // 55.76 million km, 0.3727 AU.
        assert!((gap - 0.3727).abs() < 0.003, "{gap}");
    }

    #[test]
    fn years_and_gravity_match_the_fact_sheets() {
        let p = |id| planet(id).unwrap_or_else(|| panic!("{id}"));
        assert!((p("earth").year_days() - 365.26).abs() < 0.1);
        assert!((p("mars").year_days() - 687.0).abs() < 1.0);
        assert!((p("jupiter").year_days() / 365.25 - 11.86).abs() < 0.05);
        assert!((p("earth").gravity_m_s2() - 9.82).abs() < 0.02);
        assert!((p("mars").gravity_m_s2() - 3.73).abs() < 0.03);
        assert!((p("earth").escape_km_s() - 11.19).abs() < 0.02);
    }

    #[test]
    fn earth_to_mars_takes_about_259_days() {
        let (dv1, dv2, days) = hohmann(1.0, 1.524);
        assert!((days - 259.0).abs() < 2.0, "{days}");
        assert!((dv1 - 2.94).abs() < 0.03, "{dv1}");
        assert!((dv2 - 2.65).abs() < 0.03, "{dv2}");
        assert!((light_minutes(1.0) - 8.317).abs() < 0.01);
    }

    #[test]
    fn days_count_from_j2000() {
        assert_eq!(days_since_j2000(2000, 1, 1), 0.0);
        assert_eq!(days_since_j2000(2000, 3, 1), 60.0);
        assert_eq!(days_since_j2000(1999, 12, 31), -1.0);
    }
}
