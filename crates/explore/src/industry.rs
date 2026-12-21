//! Chemical plants and electrolysis: the chemistry that feeds the world.
//!
//! A plant's reactor gets close to equilibrium but not all the way: how
//! close depends on the reaction rate, which climbs with temperature
//! (Arrhenius) and with a catalyst. Equilibrium itself comes from the
//! chemistry tables (ΔG = ΔH − TΔS). Unreacted gas can be recycled, which is
//! why real plants convert nearly everything in the end.
//!
//! Electrolysis follows Faraday: the mass made is current × time × molar
//! mass ÷ (electrons × 96 485), and the energy is voltage × current × time.

use sandbox_chem::equilibrium;
use sandbox_chem::stoich::Equation;
use sandbox_chem::substances::Database;
use sandbox_core::det_math;
use serde::Serialize;

const R: f64 = 8.314_462_618;
pub const FARADAY: f64 = 96_485.332;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Plant {
    pub id: &'static str,
    pub name: &'static str,
    pub equation: &'static str,
    /// Starting moles of each reactant per mole of the first.
    pub feed: [f64; 2],
    /// Rate climb with temperature, J/mol, and the reference point where
    /// the reactor gets 40% of the way to equilibrium with the catalyst.
    pub ea_j_mol: f64,
    pub ref_k: f64,
    pub product: &'static str,
    pub product_g_mol: f64,
    /// Moles of product per mole of the first reactant fully used.
    pub product_per_first: f64,
    pub catalyst: &'static str,
    pub real: &'static str,
}

pub const PLANTS: [Plant; 2] = [
    Plant {
        id: "haber",
        name: "Ammonia (Haber–Bosch)",
        equation: "N2 + 3H2 -> 2NH3",
        feed: [1.0, 3.0],
        ea_j_mol: 100_000.0,
        ref_k: 723.0,
        product: "ammonia",
        product_g_mol: 17.031,
        product_per_first: 2.0,
        catalyst: "iron",
        real: "Real plants run near 450 °C and 150–300 bar with an iron catalyst, and recycle the gas.",
    },
    Plant {
        id: "contact",
        name: "Sulfuric acid (contact process)",
        equation: "2SO2 + O2 -> 2SO3",
        feed: [2.0, 1.5],
        ea_j_mol: 90_000.0,
        ref_k: 700.0,
        product: "sulfur trioxide",
        product_g_mol: 80.06,
        product_per_first: 1.0,
        catalyst: "vanadium oxide",
        real: "Real plants run near 450 °C and 1–2 bar with a vanadium oxide catalyst over several beds.",
    },
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlantRun {
    pub equilibrium_conversion: f64,
    pub single_pass_conversion: f64,
    pub overall_conversion: f64,
    pub tonnes_per_day: f64,
    /// Heat given out by the reaction, MW.
    pub heat_mw: f64,
    /// Work to squeeze the feed up to pressure (ideal, isothermal), MW.
    pub compressor_mw: f64,
    /// How fast the reactor approaches equilibrium compared with 450 °C.
    pub rate_factor: f64,
    pub working: Vec<String>,
    pub real: String,
    /// Single-pass conversion against temperature at this pressure, for the chart.
    pub curve: Vec<(f64, f64, f64)>,
}

/// One pass through the reactor at `temp_c` and `pressure_bar`.
fn pass(
    db: &Database,
    p: &Plant,
    temp_c: f64,
    pressure_bar: f64,
    catalyst: bool,
) -> Result<(f64, f64, f64, f64), String> {
    let eq = Equation::parse(p.equation).map_err(|e| e.to_string())?;
    let t = temp_c + 273.15;
    let first = f64::from(eq.reactants[0].coefficient);
    let start = [p.feed[0], p.feed[1], 0.0];
    let e = equilibrium::solve(db, &eq, &start, t, pressure_bar * 100_000.0)
        .map_err(|e| e.to_string())?;
    let x_eq = (e.extent_mol * first / p.feed[0]).clamp(0.0, 1.0);
    let k = det_math::exp(-p.ea_j_mol / R * (1.0 / t - 1.0 / p.ref_k))
        * if catalyst { 1.0 } else { 1.0e-4 };
    let approach = 1.0 - det_math::exp(-0.51 * k);
    Ok((x_eq, x_eq * approach, k, e.dh_kj))
}

/// Runs a plant fed with `feed_kmol_h` of the first reactant.
///
/// # Errors
/// Conditions out of range or a chemistry error.
pub fn run(
    db: &Database,
    id: &str,
    temp_c: f64,
    pressure_bar: f64,
    catalyst: bool,
    recycle: bool,
    feed_kmol_h: f64,
) -> Result<PlantRun, String> {
    let p = PLANTS.iter().find(|p| p.id == id).ok_or("pick a plant")?;
    if !(150.0..=900.0).contains(&temp_c)
        || !(1.0..=400.0).contains(&pressure_bar)
        || !(1.0..=10_000.0).contains(&feed_kmol_h)
    {
        return Err("150 to 900 °C, 1 to 400 bar, 1 to 10 000 kmol an hour".into());
    }
    let (x_eq, x1, k, dh_kj) = pass(db, p, temp_c, pressure_bar, catalyst)?;
    // With recycling, unreacted gas goes round again; 2% is bled off.
    let overall = if recycle {
        x1 / (x1 + 0.02 * (1.0 - x1)).max(1e-12)
    } else {
        x1
    };
    let reacted_kmol_h = feed_kmol_h * overall;
    let product_kg_h = reacted_kmol_h * p.product_per_first * p.product_g_mol;
    let eq = Equation::parse(p.equation).map_err(|e| e.to_string())?;
    let first = f64::from(eq.reactants[0].coefficient);
    let heat_mw = -dh_kj * (reacted_kmol_h / first) * 1_000.0 / 3_600.0 / 1_000.0;
    let total_feed = feed_kmol_h * (p.feed[0] + p.feed[1]) / p.feed[0];
    let compressor =
        total_feed * 1_000.0 / 3_600.0 * R * 298.15 * det_math::ln(pressure_bar.max(1.0)) / 1.0e6;
    let curve = (0..=30)
        .map(|i| {
            let tc = 200.0 + 20.0 * f64::from(i);
            let (xe, x, _, _) =
                pass(db, p, tc, pressure_bar, catalyst).unwrap_or((0.0, 0.0, 0.0, 0.0));
            (tc, xe, x)
        })
        .collect();
    Ok(PlantRun {
        equilibrium_conversion: x_eq,
        single_pass_conversion: x1,
        overall_conversion: overall,
        tonnes_per_day: product_kg_h * 24.0 / 1_000.0,
        heat_mw,
        compressor_mw: compressor,
        rate_factor: k,
        working: vec![
            format!(
                "At equilibrium {:.1}% of the {} would react (ΔH = {dh_kj:.1} kJ per equation)",
                x_eq * 100.0,
                eq.reactants[0].formula
            ),
            format!(
                "The reaction runs {k:.3}× as fast as at the reference{}; in the time the gas spends in the reactor it gets {:.0}% of the way there",
                if catalyst {
                    ""
                } else {
                    " (no catalyst: ten thousand times slower)"
                },
                if x_eq > 0.0 { x1 / x_eq * 100.0 } else { 0.0 }
            ),
            if recycle {
                format!(
                    "Recycling the unreacted gas brings the total to {:.1}%",
                    overall * 100.0
                )
            } else {
                "Nothing is recycled: unreacted gas leaves with the product".into()
            },
            format!(
                "{:.0} tonnes of {} a day",
                product_kg_h * 24.0 / 1_000.0,
                p.product
            ),
        ],
        real: p.real.into(),
        curve,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Cell {
    pub id: &'static str,
    pub name: &'static str,
    pub product: &'static str,
    pub g_mol: f64,
    pub electrons: f64,
    /// Typical voltage across a working cell, V.
    pub volts: f64,
}

pub const CELLS: [Cell; 4] = [
    Cell {
        id: "copper",
        name: "Copper plating",
        product: "copper",
        g_mol: 63.546,
        electrons: 2.0,
        volts: 0.5,
    },
    Cell {
        id: "water",
        name: "Splitting water",
        product: "hydrogen",
        g_mol: 2.016,
        electrons: 2.0,
        volts: 1.9,
    },
    Cell {
        id: "chlor_alkali",
        name: "Salt water (chlor-alkali)",
        product: "chlorine",
        g_mol: 70.906,
        electrons: 2.0,
        volts: 3.4,
    },
    Cell {
        id: "aluminium",
        name: "Aluminium (Hall–Héroult)",
        product: "aluminium",
        g_mol: 26.982,
        electrons: 3.0,
        volts: 4.2,
    },
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Electrolysis {
    pub grams: f64,
    pub kwh: f64,
    pub kwh_per_kg: f64,
    pub working: Vec<String>,
}

/// # Errors
/// An unknown cell or numbers out of range.
pub fn electrolysis(
    id: &str,
    amps: f64,
    hours: f64,
    efficiency: f64,
) -> Result<Electrolysis, String> {
    let c = CELLS.iter().find(|c| c.id == id).ok_or("pick a cell")?;
    if !(0.001..=500_000.0).contains(&amps)
        || !(0.001..=10_000.0).contains(&hours)
        || !(0.05..=1.0).contains(&efficiency)
    {
        return Err("0.001 A to 500 kA, up to 10 000 hours, 5% to 100% efficient".into());
    }
    let q = amps * hours * 3_600.0;
    let mol = q * efficiency / (c.electrons * FARADAY);
    let grams = mol * c.g_mol;
    let kwh = c.volts * q / 3.6e6;
    Ok(Electrolysis {
        grams,
        kwh,
        kwh_per_kg: kwh / (grams / 1_000.0).max(1e-12),
        working: vec![
            format!(
                "Charge = current × time = {amps} A × {:.0} s = {q:.0} C",
                hours * 3_600.0
            ),
            format!("Moles of electrons = {q:.0} ÷ 96 485 = {:.4}", q / FARADAY),
            format!(
                "Each {} needs {} electrons: {:.4} mol at {:.0}% efficiency",
                c.product,
                c.electrons,
                mol,
                efficiency * 100.0
            ),
            format!("Mass = {mol:.4} mol × {} g/mol = {grams:.3} g", c.g_mol),
            format!("Energy = {:.1} V × {q:.0} C = {kwh:.3} kWh", c.volts),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Database {
        Database::builtin().expect("db")
    }

    #[test]
    fn pressure_helps_ammonia_and_heat_hurts_equilibrium_but_helps_speed() {
        let d = db();
        let low = run(&d, "haber", 450.0, 50.0, true, false, 1_000.0).expect("low");
        let high = run(&d, "haber", 450.0, 250.0, true, false, 1_000.0).expect("high");
        assert!(high.equilibrium_conversion > low.equilibrium_conversion);
        let cool = run(&d, "haber", 300.0, 200.0, true, false, 1_000.0).expect("cool");
        let hot = run(&d, "haber", 600.0, 200.0, true, false, 1_000.0).expect("hot");
        assert!(cool.equilibrium_conversion > hot.equilibrium_conversion);
        assert!(hot.rate_factor > cool.rate_factor * 10.0);
        // The best single pass is in between, as in real plants.
        let best = high
            .curve
            .iter()
            .max_by(|a, b| a.2.total_cmp(&b.2))
            .expect("curve");
        assert!((350.0..=550.0).contains(&best.0), "{best:?}");
    }

    #[test]
    fn recycling_and_catalysts_matter() {
        let d = db();
        let once = run(&d, "haber", 450.0, 200.0, true, false, 1_000.0).expect("once");
        let round = run(&d, "haber", 450.0, 200.0, true, true, 1_000.0).expect("round");
        assert!(
            once.single_pass_conversion < 0.4,
            "{}",
            once.single_pass_conversion
        );
        assert!(
            round.overall_conversion > 0.9,
            "{}",
            round.overall_conversion
        );
        let none = run(&d, "haber", 450.0, 200.0, false, false, 1_000.0).expect("none");
        assert!(none.single_pass_conversion < once.single_pass_conversion / 100.0);
        assert!(once.heat_mw > 0.0);
    }

    #[test]
    fn the_contact_process_converts_almost_everything() {
        let r = run(&db(), "contact", 450.0, 1.5, true, false, 100.0).expect("contact");
        assert!(
            r.equilibrium_conversion > 0.9,
            "{}",
            r.equilibrium_conversion
        );
    }

    #[test]
    fn faraday_plates_the_right_mass_of_copper() {
        let e = electrolysis("copper", 1.0, 1.0, 1.0).expect("cu");
        assert!((e.grams - 1.1855).abs() < 0.001, "{}", e.grams);
        let al = electrolysis("aluminium", 1.0, 1.0, 0.95).expect("al");
        assert!((12.0..16.0).contains(&al.kwh_per_kg), "{}", al.kwh_per_kg);
        assert!(electrolysis("gold", 1.0, 1.0, 1.0).is_err());
    }
}
