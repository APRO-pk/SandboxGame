//! The sky over time. Each star moves in a straight line through space at
//! its measured speed: across the sky (proper motion) and towards or away
//! from us (radial velocity). Run the clock and constellations change
//! shape; the Big Dipper is a different pattern in 100 000 years.
//!
//! Positions are for the year 2000 (Hipparcos and Gaia, rounded). Straight
//! lines are fine for a few hundred thousand years near the Sun; the
//! galaxy's own pull bends them over longer times.

use sandbox_core::det_math;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Star {
    pub name: &'static str,
    /// The pattern it belongs to, if any.
    pub group: &'static str,
    pub ra_deg: f64,
    pub dec_deg: f64,
    pub distance_ly: f64,
    /// Proper motion, milliarcseconds a year: east (already × cos dec), north.
    pub pm_mas: (f64, f64),
    /// km/s, positive away.
    pub rv_km_s: f64,
    /// Apparent magnitude now.
    pub mag: f64,
    /// Colour index B−V (blue stars below 0, red above 1.4).
    pub bv: f64,
}

#[allow(clippy::too_many_arguments)]
const fn s(
    name: &'static str,
    group: &'static str,
    ra: f64,
    dec: f64,
    ly: f64,
    pm: (f64, f64),
    rv: f64,
    mag: f64,
    bv: f64,
) -> Star {
    Star {
        name,
        group,
        ra_deg: ra,
        dec_deg: dec,
        distance_ly: ly,
        pm_mas: pm,
        rv_km_s: rv,
        mag,
        bv,
    }
}

pub const STARS: [Star; 32] = [
    s(
        "Dubhe",
        "Big Dipper",
        165.932,
        61.751,
        123.0,
        (-134.1, -34.7),
        -9.0,
        1.79,
        1.07,
    ),
    s(
        "Merak",
        "Big Dipper",
        165.460,
        56.382,
        79.7,
        (81.4, 33.5),
        -12.0,
        2.37,
        0.03,
    ),
    s(
        "Phecda",
        "Big Dipper",
        178.458,
        53.695,
        83.2,
        (107.8, 11.2),
        -13.0,
        2.44,
        0.04,
    ),
    s(
        "Megrez",
        "Big Dipper",
        183.857,
        57.033,
        80.5,
        (103.6, 7.8),
        -13.0,
        3.31,
        0.08,
    ),
    s(
        "Alioth",
        "Big Dipper",
        193.507,
        55.960,
        82.6,
        (111.7, -8.9),
        -9.0,
        1.77,
        -0.02,
    ),
    s(
        "Mizar",
        "Big Dipper",
        200.981,
        54.925,
        82.9,
        (121.2, -22.0),
        -6.0,
        2.27,
        0.02,
    ),
    s(
        "Alkaid",
        "Big Dipper",
        206.885,
        49.313,
        104.0,
        (-121.2, -15.6),
        -11.0,
        1.86,
        -0.19,
    ),
    s(
        "Betelgeuse",
        "Orion",
        88.793,
        7.407,
        548.0,
        (27.5, 11.3),
        21.9,
        0.50,
        1.85,
    ),
    s(
        "Rigel",
        "Orion",
        78.634,
        -8.202,
        860.0,
        (1.3, 0.5),
        17.8,
        0.13,
        -0.03,
    ),
    s(
        "Bellatrix",
        "Orion",
        81.283,
        6.350,
        250.0,
        (-8.1, -12.9),
        18.0,
        1.64,
        -0.22,
    ),
    s(
        "Saiph",
        "Orion",
        86.939,
        -9.670,
        650.0,
        (1.5, -1.2),
        20.5,
        2.06,
        -0.18,
    ),
    s(
        "Alnitak",
        "Orion",
        85.190,
        -1.943,
        1_260.0,
        (3.2, 2.0),
        18.5,
        1.77,
        -0.21,
    ),
    s(
        "Alnilam",
        "Orion",
        84.053,
        -1.202,
        2_000.0,
        (1.5, -1.1),
        27.3,
        1.69,
        -0.18,
    ),
    s(
        "Mintaka",
        "Orion",
        83.002,
        -0.299,
        1_200.0,
        (0.6, -0.7),
        16.0,
        2.23,
        -0.22,
    ),
    s(
        "Sirius",
        "",
        101.287,
        -16.716,
        8.6,
        (-546.0, -1_223.1),
        -5.5,
        -1.46,
        0.00,
    ),
    s(
        "Canopus",
        "",
        95.988,
        -52.696,
        310.0,
        (19.9, 23.2),
        20.3,
        -0.74,
        0.15,
    ),
    s(
        "Alpha Centauri",
        "",
        219.902,
        -60.834,
        4.37,
        (-3_679.0, 474.0),
        -21.4,
        -0.27,
        0.71,
    ),
    s(
        "Proxima Centauri",
        "",
        217.429,
        -62.680,
        4.24,
        (-3_781.3, 769.8),
        -22.4,
        11.13,
        1.82,
    ),
    s(
        "Barnard's Star",
        "",
        269.452,
        4.693,
        5.96,
        (-798.6, 10_328.1),
        -110.5,
        9.51,
        1.57,
    ),
    s(
        "Arcturus",
        "",
        213.915,
        19.182,
        36.7,
        (-1_093.4, -2_000.1),
        -5.2,
        -0.05,
        1.23,
    ),
    s(
        "Vega",
        "",
        279.235,
        38.784,
        25.0,
        (200.9, 286.2),
        -13.9,
        0.03,
        0.00,
    ),
    s(
        "Capella",
        "",
        79.172,
        45.998,
        42.9,
        (75.5, -427.1),
        30.0,
        0.08,
        0.80,
    ),
    s(
        "Procyon",
        "",
        114.825,
        5.225,
        11.5,
        (-714.6, -1_036.8),
        -3.2,
        0.34,
        0.42,
    ),
    s(
        "Altair",
        "",
        297.696,
        8.868,
        16.7,
        (536.2, 385.3),
        -26.1,
        0.77,
        0.22,
    ),
    s(
        "Aldebaran",
        "",
        68.980,
        16.509,
        65.0,
        (62.8, -189.4),
        54.3,
        0.86,
        1.54,
    ),
    s(
        "Antares",
        "",
        247.352,
        -26.432,
        550.0,
        (-12.1, -23.3),
        -3.4,
        1.06,
        1.83,
    ),
    s(
        "Spica",
        "",
        201.298,
        -11.161,
        250.0,
        (-42.4, -31.7),
        1.0,
        0.97,
        -0.23,
    ),
    s(
        "Regulus",
        "",
        152.093,
        11.967,
        79.0,
        (-248.7, 5.6),
        5.9,
        1.35,
        -0.11,
    ),
    s(
        "Deneb",
        "",
        310.358,
        45.280,
        2_600.0,
        (2.0, 1.9),
        -4.5,
        1.25,
        0.09,
    ),
    s(
        "Fomalhaut",
        "",
        344.413,
        -29.622,
        25.1,
        (328.9, -164.7),
        6.5,
        1.16,
        0.09,
    ),
    s(
        "Polaris",
        "",
        37.955,
        89.264,
        433.0,
        (44.5, -11.9),
        -17.0,
        1.98,
        0.60,
    ),
    s(
        "Pollux",
        "",
        116.329,
        28.026,
        33.8,
        (-626.6, -45.8),
        3.2,
        1.14,
        1.00,
    ),
];

/// The lines drawn between stars of a pattern.
pub const LINES: [(&str, &str); 14] = [
    ("Dubhe", "Merak"),
    ("Merak", "Phecda"),
    ("Phecda", "Megrez"),
    ("Megrez", "Dubhe"),
    ("Megrez", "Alioth"),
    ("Alioth", "Mizar"),
    ("Mizar", "Alkaid"),
    ("Betelgeuse", "Alnitak"),
    ("Bellatrix", "Mintaka"),
    ("Alnitak", "Alnilam"),
    ("Alnilam", "Mintaka"),
    ("Alnitak", "Saiph"),
    ("Mintaka", "Rigel"),
    ("Betelgeuse", "Bellatrix"),
];

const LY_KM: f64 = 9.460_730_472_580_8e12;
const YEAR_S: f64 = 365.25 * 86_400.0;
const MAS: f64 = std::f64::consts::PI / (180.0 * 3_600_000.0);

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Seen {
    pub name: String,
    pub group: String,
    pub ra_deg: f64,
    pub dec_deg: f64,
    pub distance_ly: f64,
    pub mag: f64,
    pub bv: f64,
    /// Position in the galaxy map, light years: towards RA 0, RA 90°, north.
    pub xyz_ly: [f64; 3],
}

fn unit(ra: f64, dec: f64) -> [f64; 3] {
    let (r, d) = (ra.to_radians(), dec.to_radians());
    [
        det_math::cos(d) * det_math::cos(r),
        det_math::cos(d) * det_math::sin(r),
        det_math::sin(d),
    ]
}

/// Where a star appears `years` from 2000 (negative for the past).
#[must_use]
pub fn at(st: &Star, years: f64) -> Seen {
    let (r, d) = (st.ra_deg.to_radians(), st.dec_deg.to_radians());
    let u = unit(st.ra_deg, st.dec_deg);
    let east = [-det_math::sin(r), det_math::cos(r), 0.0];
    let north = [
        -det_math::sin(d) * det_math::cos(r),
        -det_math::sin(d) * det_math::sin(r),
        det_math::cos(d),
    ];
    let dist_km = st.distance_ly * LY_KM;
    // Proper motion (rad/yr) times distance gives sideways speed.
    let ve = st.pm_mas.0 * MAS * dist_km / YEAR_S;
    let vn = st.pm_mas.1 * MAS * dist_km / YEAR_S;
    let t = years * YEAR_S;
    let p: Vec<f64> = (0..3)
        .map(|i| u[i] * dist_km + (east[i] * ve + north[i] * vn + u[i] * st.rv_km_s) * t)
        .collect();
    let dist = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    let dec = det_math::asin(p[2] / dist).to_degrees();
    let mut ra = det_math::atan2(p[1], p[0]).to_degrees();
    if ra < 0.0 {
        ra += 360.0;
    }
    let ly = dist / LY_KM;
    Seen {
        name: st.name.into(),
        group: st.group.into(),
        ra_deg: ra,
        dec_deg: dec,
        distance_ly: ly,
        mag: st.mag + 5.0 * det_math::log10(ly / st.distance_ly),
        bv: st.bv,
        xyz_ly: [p[0] / LY_KM, p[1] / LY_KM, p[2] / LY_KM],
    }
}

/// The whole catalogue at one moment.
#[must_use]
pub fn sky(years: f64) -> Vec<Seen> {
    STARS
        .iter()
        .map(|s| at(s, years.clamp(-1.0e6, 1.0e6)))
        .collect()
}

/// Angle between two seen stars, degrees.
#[must_use]
pub fn separation(a: &Seen, b: &Seen) -> f64 {
    let (u, v) = (unit(a.ra_deg, a.dec_deg), unit(b.ra_deg, b.dec_deg));
    let c = (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]).clamp(-1.0, 1.0);
    det_math::acos(c).to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find<'a>(v: &'a [Seen], n: &str) -> &'a Seen {
        v.iter().find(|s| s.name == n).expect("star")
    }

    #[test]
    fn barnards_star_moves_ten_arcseconds_a_year() {
        let now = sky(0.0);
        let later = sky(100.0);
        let moved = separation(find(&now, "Barnard's Star"), find(&later, "Barnard's Star"))
            * 3_600.0
            / 100.0;
        assert!((moved - 10.36).abs() < 0.2, "{moved}");
    }

    #[test]
    fn the_big_dipper_changes_shape() {
        let now = sky(0.0);
        let later = sky(100_000.0);
        let a = separation(find(&now, "Dubhe"), find(&now, "Merak"));
        let b = separation(find(&later, "Dubhe"), find(&later, "Merak"));
        assert!((a - 5.4).abs() < 0.2, "{a}");
        assert!((b - a).abs() > 1.0, "{a} {b}");
        let e = separation(find(&now, "Dubhe"), find(&now, "Alkaid"));
        let f = separation(find(&later, "Dubhe"), find(&later, "Alkaid"));
        assert!((e - f).abs() > 0.5, "{e} {f}");
        // Mizar and Alioth travel together.
        let c = separation(find(&now, "Mizar"), find(&now, "Alioth"));
        let d = separation(find(&later, "Mizar"), find(&later, "Alioth"));
        assert!((c - d).abs() < 1.0, "{c} {d}");
    }

    #[test]
    fn alpha_centauri_comes_closer_and_brighter() {
        let later = sky(28_000.0);
        let a = find(&later, "Alpha Centauri");
        assert!(a.distance_ly < 3.4, "{}", a.distance_ly);
        assert!(a.mag < -0.7, "{}", a.mag);
        let now = sky(0.0);
        assert!((find(&now, "Sirius").distance_ly - 8.6).abs() < 1e-6);
    }
}
