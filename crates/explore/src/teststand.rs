//! Real test-stand data. A student fires a model rocket motor on a load
//! cell, saves the readings as a table (time, thrust), and compares them
//! with what the simulation expects from the same propellant: total push
//! (impulse), the motor's letter class, how efficient the propellant was,
//! and how high a rocket would fly on each curve.

use crate::G0;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Curve {
    /// (seconds, newtons).
    pub points: Vec<(f64, f64)>,
    pub notes: Vec<String>,
}

fn number(s: &str) -> Option<f64> {
    s.trim()
        .trim_matches('"')
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
}

/// Reads a table of time and thrust. Takes commas, semicolons, tabs or
/// spaces between columns; a header row may name units: ms for time, kgf,
/// lbf or g (grams-force) for thrust. Lines starting with # are skipped.
///
/// # Errors
/// What is wrong with the table, by line.
pub fn parse(text: &str) -> Result<Curve, String> {
    if text.len() > 1_000_000 {
        return Err("the file is over 1 MB; a motor firing is a few thousand rows at most".into());
    }
    let mut t_scale = 1.0;
    let mut f_scale = 1.0;
    let mut notes = Vec::new();
    let mut points: Vec<(f64, f64)> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let sep: &[char] = if line.contains(';') {
            &[';']
        } else if line.contains('\t') {
            &['\t']
        } else if line.matches(',').count() >= 1 && !line.contains(' ')
            || line.contains(", ")
            || line.contains(',')
                && line.split(',').count() >= 2
                && line.split(',').all(|c| !c.trim().is_empty())
        {
            &[',']
        } else {
            &[' ']
        };
        let cols: Vec<&str> = line
            .split(sep)
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();
        if cols.len() < 2 {
            return Err(format!("line {}: needs a time and a thrust", n + 1));
        }
        match (number(cols[0]), number(cols[1])) {
            (Some(t), Some(f)) => points.push((t * t_scale, f * f_scale)),
            _ if points.is_empty() => {
                let (a, b) = (cols[0].to_lowercase(), cols[1].to_lowercase());
                if a.contains("ms") {
                    t_scale = 0.001;
                    notes.push("Time read in milliseconds.".into());
                }
                if b.contains("lbf") || b.contains("lb") {
                    f_scale = 4.448_222;
                    notes.push("Thrust read in pounds-force.".into());
                } else if b.contains("kgf") || b.contains("kg") {
                    f_scale = G0;
                    notes.push("Thrust read in kilograms-force.".into());
                } else if b.contains("(g)") || b.contains("gram") || b.ends_with(" g") {
                    f_scale = G0 / 1_000.0;
                    notes.push("Thrust read in grams-force.".into());
                }
            }
            _ => return Err(format!("line {}: \"{}\" is not two numbers", n + 1, line)),
        }
    }
    if points.len() < 3 {
        return Err("the table needs at least three readings".into());
    }
    if points.windows(2).any(|p| p[1].0 <= p[0].0) {
        return Err("times must go up from one row to the next".into());
    }
    if points.iter().any(|p| p.1 < -5.0) {
        notes.push(
            "Some readings are below zero: the load cell may need zeroing. They count as zero."
                .into(),
        );
    }
    for p in &mut points {
        p.1 = p.1.max(0.0);
    }
    Ok(Curve { points, notes })
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Propellant {
    pub id: &'static str,
    pub name: &'static str,
    /// Typical specific impulse of a small motor, s.
    pub isp_s: f64,
}

pub const PROPELLANTS: [Propellant; 3] = [
    Propellant {
        id: "black_powder",
        name: "Black powder",
        isp_s: 80.0,
    },
    Propellant {
        id: "knsu",
        name: "Sugar and saltpetre (KNSU)",
        isp_s: 130.0,
    },
    Propellant {
        id: "apcp",
        name: "Composite (APCP)",
        isp_s: 200.0,
    },
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    pub peak_n: f64,
    pub burn_s: f64,
    pub impulse_ns: f64,
    pub average_n: f64,
    /// The letter class with its average thrust, like "C6".
    pub class: String,
    pub measured_isp_s: Option<f64>,
    /// The simulation's curve for the same propellant mass and burn time.
    pub simulated: Vec<(f64, f64)>,
    pub simulated_impulse_ns: f64,
    /// Measured impulse as a share of the simulation's.
    pub efficiency: f64,
    /// Highest point of a straight-up flight on each curve, m.
    pub apogee_measured_m: f64,
    pub apogee_simulated_m: f64,
    pub working: Vec<String>,
}

fn impulse(points: &[(f64, f64)]) -> f64 {
    points
        .windows(2)
        .map(|p| 0.5 * (p[0].1 + p[1].1) * (p[1].0 - p[0].0))
        .sum()
}

fn thrust_at(points: &[(f64, f64)], t: f64) -> f64 {
    match points.windows(2).find(|p| t >= p[0].0 && t <= p[1].0) {
        Some(p) => p[0].1 + (p[1].1 - p[0].1) * (t - p[0].0) / (p[1].0 - p[0].0),
        None => 0.0,
    }
}

/// Motor class letter for a total impulse: A is up to 2.5 N·s and each
/// letter doubles.
#[must_use]
pub fn class_letter(impulse_ns: f64) -> char {
    let mut top = 2.5;
    for c in 'A'..='O' {
        if impulse_ns <= top {
            return c;
        }
        top *= 2.0;
    }
    'O'
}

/// Flies a rocket of `dry_g` plus propellant straight up on a thrust curve
/// with air drag, 1 ms steps; the propellant burns in step with the impulse.
fn apogee(points: &[(f64, f64)], dry_g: f64, prop_g: f64, diameter_mm: f64) -> f64 {
    let total = impulse(points).max(1e-9);
    let area = std::f64::consts::PI * (diameter_mm / 2_000.0) * (diameter_mm / 2_000.0);
    let (cd, rho) = (0.75, 1.225);
    let (mut h, mut v, mut t, mut used, mut best) = (0.0_f64, 0.0_f64, 0.0, 0.0, 0.0_f64);
    let dt = 0.001;
    let end = points.last().map_or(0.0, |p| p.0);
    for _ in 0..600_000 {
        let f = if t <= end { thrust_at(points, t) } else { 0.0 };
        used += f * dt;
        let m = (dry_g + prop_g * (1.0 - (used / total).min(1.0))) / 1_000.0;
        let drag = 0.5 * rho * cd * area * v * v.abs();
        let a = (f - drag) / m - G0;
        if t < end && h <= 0.0 && a < 0.0 {
            t += dt;
            continue;
        }
        v += a * dt;
        h += v * dt;
        t += dt;
        best = best.max(h);
        if t > end && v < 0.0 {
            break;
        }
    }
    best
}

/// Compares a firing with the simulation.
///
/// # Errors
/// An unknown propellant or sizes out of range.
pub fn analyse(
    c: &Curve,
    propellant: &str,
    prop_g: f64,
    dry_g: f64,
    diameter_mm: f64,
) -> Result<Report, String> {
    let p = PROPELLANTS
        .iter()
        .find(|p| p.id == propellant)
        .ok_or("pick a propellant from the list")?;
    if !(0.1..=5_000.0).contains(&prop_g)
        || !(1.0..=50_000.0).contains(&dry_g)
        || !(5.0..=300.0).contains(&diameter_mm)
    {
        return Err("propellant 0.1 g to 5 kg, rocket 1 g to 50 kg, 5 to 300 mm wide".into());
    }
    let peak = c.points.iter().map(|x| x.1).fold(0.0, f64::max);
    let on: Vec<f64> = c
        .points
        .iter()
        .filter(|x| x.1 >= 0.05 * peak)
        .map(|x| x.0)
        .collect();
    let (start, stop) = (
        on.first().copied().unwrap_or(0.0),
        on.last().copied().unwrap_or(0.0),
    );
    let burn = (stop - start).max(1e-3);
    let imp = impulse(&c.points);
    let avg = imp / burn;
    let isp = imp / (prop_g / 1_000.0 * G0);
    let sim_imp = prop_g / 1_000.0 * G0 * p.isp_s;
    let sim_avg = sim_imp / burn;
    let ramp = (burn * 0.08).min(0.1);
    let simulated = vec![
        (start, 0.0),
        (start + ramp, sim_avg * burn / (burn - ramp)),
        (stop - ramp, sim_avg * burn / (burn - ramp)),
        (stop, 0.0),
    ];
    let class = format!("{}{:.0}", class_letter(imp), avg);
    Ok(Report {
        peak_n: peak,
        burn_s: burn,
        impulse_ns: imp,
        average_n: avg,
        class: class.clone(),
        measured_isp_s: Some(isp),
        simulated_impulse_ns: impulse(&simulated),
        efficiency: imp / impulse(&simulated),
        apogee_measured_m: apogee(&c.points, dry_g, prop_g, diameter_mm),
        apogee_simulated_m: apogee(&simulated, dry_g, prop_g, diameter_mm),
        simulated,
        working: vec![
            format!("Total push (impulse) = area under the curve = {imp:.2} N·s"),
            format!("Burn time (thrust above 5% of the {peak:.1} N peak) = {burn:.2} s"),
            format!("Average thrust = impulse ÷ burn time = {avg:.2} N, so class {class}"),
            format!(
                "Specific impulse = impulse ÷ (propellant mass × g) = {imp:.2} ÷ ({:.4} kg × 9.81) = {isp:.0} s",
                prop_g / 1_000.0
            ),
            format!(
                "{} usually gives about {:.0} s, so the simulation expects {sim_imp:.2} N·s",
                p.name, p.isp_s
            ),
        ],
    })
}

/// An example firing: a C-class black-powder motor (12.5 g of propellant),
/// read off a published thrust curve.
pub const EXAMPLE_CSV: &str = "# Example: C-class model rocket motor, 12.5 g black powder\ntime (s),thrust (N)\n0,0\n0.031,0.946\n0.092,4.826\n0.139,9.936\n0.192,14.09\n0.209,11.446\n0.231,7.381\n0.248,6.151\n0.292,5.489\n0.37,4.921\n0.475,4.448\n0.671,4.258\n0.702,4.542\n0.723,4.164\n0.85,4.448\n1.063,4.353\n1.211,4.353\n1.242,4.069\n1.303,4.258\n1.468,4.353\n1.656,4.448\n1.821,4.448\n1.834,2.933\n1.847,1.325\n1.86,0\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_is_a_c_motor() {
        let c = parse(EXAMPLE_CSV).expect("parse");
        let r = analyse(&c, "black_powder", 12.5, 60.0, 24.0).expect("report");
        assert!((8.5..10.0).contains(&r.impulse_ns), "{}", r.impulse_ns);
        assert!(r.class.starts_with('C'), "{}", r.class);
        assert!(
            (70.0..85.0).contains(&r.measured_isp_s.expect("isp")),
            "{:?}",
            r.measured_isp_s
        );
        assert!((0.8..1.1).contains(&r.efficiency), "{}", r.efficiency);
        assert!(
            r.apogee_measured_m > 50.0 && r.apogee_measured_m < 400.0,
            "{}",
            r.apogee_measured_m
        );
    }

    #[test]
    fn units_and_separators_are_read() {
        let ms = parse("t_ms;thrust kgf\n0;0\n500;1\n1000;0\n").expect("ms");
        assert!((ms.points[1].0 - 0.5).abs() < 1e-12);
        assert!((ms.points[1].1 - G0).abs() < 1e-9);
        let tabs = parse("0\t0\n0.5\t10\n1\t0").expect("tabs");
        assert_eq!(tabs.points.len(), 3);
        let spaces = parse("0 0\n0.5 10\n1 0").expect("spaces");
        assert!((impulse(&spaces.points) - 5.0).abs() < 1e-12);
    }

    #[test]
    fn bad_tables_say_which_line() {
        assert!(parse("0,0\n1,x\n2,0").unwrap_err().contains("line 2"));
        assert!(parse("0,0\n1,1\n0.5,0").unwrap_err().contains("go up"));
        assert_eq!(class_letter(2.0), 'A');
        assert_eq!(class_letter(9.9), 'C');
        assert_eq!(class_letter(30.0), 'E');
    }
}
