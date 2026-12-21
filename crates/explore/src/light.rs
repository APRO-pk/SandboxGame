//! The light and radiation lab: spectra, optics and half-life.
//!
//! Hot gas glows only at its own wavelengths. Hydrogen's visible lines come
//! from the Rydberg formula; the others are measured lines (NIST, rounded to
//! 0.1 nm). A mystery star mixes one or two gases, maybe shifted by the
//! star's motion, and the student names them from the pattern.

use sandbox_core::det_math;
use sandbox_core::rng::Rng;
use serde::Serialize;

/// Rydberg constant for hydrogen, per nm.
pub const RYDBERG_H: f64 = 1.096_775_8e-2;

/// Hydrogen's visible (Balmer) lines, nm: electrons falling to level 2.
#[must_use]
pub fn balmer() -> Vec<f64> {
    (3..=7)
        .map(|n: u32| {
            let n = f64::from(n);
            1.0 / (RYDBERG_H * (0.25 - 1.0 / (n * n)))
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Element {
    pub id: &'static str,
    pub name: &'static str,
    /// Bright visible lines, nm.
    pub lines: Vec<f64>,
}

#[must_use]
pub fn elements() -> Vec<Element> {
    vec![
        Element {
            id: "H",
            name: "Hydrogen",
            lines: balmer(),
        },
        Element {
            id: "He",
            name: "Helium",
            lines: vec![447.1, 471.3, 492.2, 501.6, 587.6, 667.8, 706.5],
        },
        Element {
            id: "Na",
            name: "Sodium",
            lines: vec![589.0, 589.6],
        },
        Element {
            id: "Ne",
            name: "Neon",
            lines: vec![
                585.2, 588.2, 603.0, 607.4, 614.3, 616.4, 621.7, 626.6, 633.4, 638.3, 640.2, 650.7,
                659.9, 692.9, 703.2,
            ],
        },
        Element {
            id: "Hg",
            name: "Mercury",
            lines: vec![404.7, 435.8, 546.1, 577.0, 579.1],
        },
        Element {
            id: "Li",
            name: "Lithium",
            lines: vec![460.3, 610.4, 670.8],
        },
        Element {
            id: "Ca",
            name: "Calcium",
            lines: vec![393.4, 396.8, 422.7, 616.2],
        },
        Element {
            id: "Cu",
            name: "Copper",
            lines: vec![510.6, 515.3, 521.8],
        },
    ]
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Mystery {
    pub seed: u64,
    pub lines: Vec<f64>,
    /// Shift as a share of the wavelength: positive moving away (redder).
    pub shift: f64,
    pub answer: Vec<String>,
}

fn unit(r: &mut Rng) -> f64 {
    0.5 * (r.next_signed_unit() + 1.0)
}

/// A star made from one or two gases, picked by `seed`.
#[must_use]
pub fn mystery(seed: u64, with_shift: bool) -> Mystery {
    let mut r = Rng::new(seed ^ 0x5EC7_A11E);
    let els = elements();
    let pick = |r: &mut Rng| (unit(r) * els.len() as f64) as usize % els.len();
    let a = pick(&mut r);
    let mut b = pick(&mut r);
    let two = unit(&mut r) < 0.5;
    if b == a {
        b = (a + 1) % els.len();
    }
    let shift = if with_shift {
        (unit(&mut r) - 0.5) * 0.004
    } else {
        0.0
    };
    let mut chosen = vec![a];
    if two {
        chosen.push(b);
    }
    let mut lines: Vec<f64> = chosen
        .iter()
        .flat_map(|&i| els[i].lines.iter().map(|l| l * (1.0 + shift)))
        .collect();
    lines.sort_by(f64::total_cmp);
    let mut answer: Vec<String> = chosen.iter().map(|&i| els[i].id.to_string()).collect();
    answer.sort();
    Mystery {
        seed,
        lines,
        shift,
        answer,
    }
}

/// How well a guess explains the lines: every line explained, nothing extra.
#[must_use]
pub fn check(m: &Mystery, guess: &[String]) -> (bool, String) {
    let mut g: Vec<String> = guess.to_vec();
    g.sort();
    g.dedup();
    if g == m.answer {
        let note = if m.shift.abs() > 1e-6 {
            format!(
                " The lines are {:.2}% {} than in the lab: the star is moving {} at about {:.0} km/s.",
                m.shift.abs() * 100.0,
                if m.shift > 0.0 { "redder" } else { "bluer" },
                if m.shift > 0.0 { "away" } else { "towards us" },
                m.shift.abs() * 299_792.458
            )
        } else {
            String::new()
        };
        return (true, format!("Every line is explained.{note}"));
    }
    let els = elements();
    let explained = |l: f64| {
        g.iter()
            .filter_map(|id| els.iter().find(|e| e.id == id))
            .any(|e| {
                e.lines
                    .iter()
                    .any(|x| (x * (1.0 + m.shift) - l).abs() < 0.6)
            })
    };
    let unexplained = m.lines.iter().filter(|&&l| !explained(l)).count();
    let extra = g.iter().filter(|id| !m.answer.contains(id)).count();
    let msg = match (unexplained, extra) {
        (0, _) => {
            "Your gases explain every line, but one of them shows lines the star does not have."
                .to_string()
        }
        (n, 0) => format!(
            "{n} line{} still {} no gas to explain {}.",
            if n == 1 { "" } else { "s" },
            if n == 1 { "has" } else { "have" },
            if n == 1 { "it" } else { "them" }
        ),
        (n, _) => format!(
            "{n} line{} unexplained, and a gas you picked has lines the star does not show.",
            if n == 1 { "" } else { "s" }
        ),
    };
    (false, msg)
}

// ---- Optics ----

pub const MEDIA: [(&str, &str, f64); 5] = [
    ("air", "Air", 1.000_3),
    ("water", "Water", 1.333),
    ("glass", "Glass", 1.52),
    ("acrylic", "Acrylic", 1.49),
    ("diamond", "Diamond", 2.42),
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Refraction {
    /// Angle in the second medium, degrees, or none for total internal reflection.
    pub out_deg: Option<f64>,
    pub critical_deg: Option<f64>,
    pub working: Vec<String>,
}

#[must_use]
pub fn refract(n1: f64, n2: f64, in_deg: f64) -> Refraction {
    let s = n1 * det_math::sin(in_deg.clamp(0.0, 89.9).to_radians()) / n2;
    let critical = (n1 > n2).then(|| det_math::asin(n2 / n1).to_degrees());
    let out = (s <= 1.0).then(|| det_math::asin(s).to_degrees());
    let mut working = vec![format!(
        "n₁ sin θ₁ = n₂ sin θ₂: {n1:.3} × sin {in_deg:.1}° = {n2:.3} × sin θ₂"
    )];
    match out {
        Some(o) => working.push(format!("sin θ₂ = {s:.4}, so θ₂ = {o:.1}°")),
        None => working.push(format!("sin θ₂ would be {s:.3}, more than 1: all the light reflects back (total internal reflection)")),
    }
    Refraction {
        out_deg: out,
        critical_deg: critical,
        working,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Image {
    /// Image distance, cm: positive on the far side (real), negative virtual.
    pub image_cm: Option<f64>,
    pub magnification: Option<f64>,
    /// real, virtual or none (object at the focus).
    pub kind: &'static str,
    pub upright: bool,
    pub working: Vec<String>,
}

/// A thin lens of focal length `f_cm` (negative for a spreading lens) with an
/// object `u_cm` in front.
#[must_use]
pub fn lens(f_cm: f64, u_cm: f64) -> Image {
    let inv = 1.0 / f_cm - 1.0 / u_cm;
    if inv.abs() < 1e-9 {
        return Image {
            image_cm: None,
            magnification: None,
            kind: "none",
            upright: false,
            working: vec![
                "The object is at the focus: the rays leave parallel and no image forms.".into(),
            ],
        };
    }
    let v = 1.0 / inv;
    let m = -v / u_cm;
    Image {
        image_cm: Some(v),
        magnification: Some(m),
        kind: if v > 0.0 { "real" } else { "virtual" },
        upright: m > 0.0,
        working: vec![
            format!("1/f = 1/u + 1/v: 1/v = 1/{f_cm} − 1/{u_cm}"),
            format!(
                "v = {v:.2} cm ({})",
                if v > 0.0 {
                    "on the far side: a real image you can catch on a screen"
                } else {
                    "on the same side: a virtual image you see through the lens"
                }
            ),
            format!(
                "Magnification = −v/u = {m:.2} ({}, {})",
                if m > 0.0 { "upright" } else { "upside down" },
                if m.abs() > 1.0 { "bigger" } else { "smaller" }
            ),
        ],
    }
}

// ---- Half-life ----

pub const ISOTOPES: [(&str, &str, f64, &str); 6] = [
    ("tc99m", "Technetium-99m", 6.01 / 24.0, "medical scans"),
    ("i131", "Iodine-131", 8.02, "thyroid treatment"),
    ("rn222", "Radon-222", 3.82, "a gas from rocks"),
    ("co60", "Cobalt-60", 5.27 * 365.25, "cancer treatment"),
    (
        "c14",
        "Carbon-14",
        5_730.0 * 365.25,
        "dating old wood and bone",
    ),
    ("u238", "Uranium-238", 4.468e9 * 365.25, "dating rocks"),
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Decay {
    /// (days, atoms left by the formula, atoms left counting one by one).
    pub points: Vec<(f64, f64, u32)>,
    pub half_life_days: f64,
}

/// `atoms` atoms decaying over `half_lives` half-lives; each atom has the
/// same chance each step, from a seeded dice roll.
#[must_use]
pub fn decay(half_life_days: f64, atoms: u32, half_lives: f64, seed: u64) -> Decay {
    let atoms = atoms.min(100_000);
    let steps = 100;
    let dt = half_lives.clamp(0.1, 20.0) * half_life_days / f64::from(steps);
    let p = 1.0 - det_math::pow(0.5, dt / half_life_days);
    let mut r = Rng::new(seed);
    let mut left = atoms;
    let mut points = vec![(0.0, f64::from(atoms), atoms)];
    for k in 1..=steps {
        let mut keep = 0;
        for _ in 0..left {
            if unit(&mut r) >= p {
                keep += 1;
            }
        }
        left = keep;
        let t = dt * f64::from(k);
        points.push((
            t,
            f64::from(atoms) * det_math::pow(0.5, t / half_life_days),
            left,
        ));
    }
    Decay {
        points,
        half_life_days,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hydrogen_lines_come_from_the_rydberg_formula() {
        let b = balmer();
        for (got, want) in b.iter().zip([656.5, 486.3, 434.2, 410.3]) {
            assert!((got - want).abs() < 0.3, "{got} {want}");
        }
    }

    #[test]
    fn a_mystery_star_can_be_named_and_wrong_guesses_say_why() {
        let m = mystery(7, true);
        assert!(check(&m, &m.answer).0);
        let wrong = vec!["Hg".to_string(), "Cu".to_string(), "Li".to_string()];
        let w = if m.answer == wrong {
            vec!["Na".to_string()]
        } else {
            wrong
        };
        let (ok, why) = check(&m, &w);
        assert!(!ok);
        assert!(!why.is_empty());
        assert_eq!(mystery(7, true), m);
    }

    #[test]
    fn light_bends_towards_the_normal_and_reflects_past_the_critical_angle() {
        let r = refract(1.0003, 1.333, 30.0);
        assert!((r.out_deg.expect("out") - 22.0).abs() < 0.2);
        let tir = refract(1.52, 1.0003, 50.0);
        assert!(tir.out_deg.is_none());
        assert!((tir.critical_deg.expect("crit") - 41.1).abs() < 0.3);
    }

    #[test]
    fn a_magnifying_glass_makes_a_virtual_upright_image() {
        let i = lens(10.0, 5.0);
        assert_eq!((i.kind, i.upright), ("virtual", true));
        assert!((i.image_cm.expect("v") + 10.0).abs() < 1e-9);
        let real = lens(10.0, 30.0);
        assert!((real.image_cm.expect("v") - 15.0).abs() < 1e-9);
        assert!(!real.upright);
    }

    #[test]
    fn half_the_atoms_are_left_after_one_half_life() {
        let d = decay(8.02, 20_000, 4.0, 3);
        let one = d.points[25];
        assert!((one.0 / 8.02 - 1.0).abs() < 1e-9);
        assert!(
            (f64::from(one.2) / 10_000.0 - 1.0).abs() < 0.03,
            "{}",
            one.2
        );
        assert!((d.points[100].1 - 1_250.0).abs() < 1e-6);
    }
}
