//! The lab's "Work it out" bench: the calculations behind the experiments,
//! each with its working. Level 2 (Calculate): balancing an equation and
//! the amounts it uses and makes, from masses, with the limiting reactant,
//! heat, gas volume and yield. Level 3 (Model): gas equilibria and cells.

use crate::ipc::{
    AmountLine, AmountsAsk, AmountsResult, BalanceAsk, BalanceResult, CellAsk, CellResult,
    EquilibriumAsk, EquilibriumResult, HalfCellInfo,
};
use sandbox_chem::cells::{HALF_CELLS, cell, half_cell};
use sandbox_chem::equilibrium::{shift, solve};
use sandbox_chem::stoich::{Conditions, Equation, Line, work};
use sandbox_chem::substances::Database;

/// The longest equation the bench reads, in characters.
const MAX_EQUATION: usize = 200;

fn parse(text: &str) -> Result<Equation, String> {
    if text.chars().count() > MAX_EQUATION {
        return Err(format!(
            "an equation can be at most {MAX_EQUATION} characters"
        ));
    }
    Equation::parse(text).map_err(|e| e.to_string())
}

fn formulas(eq: &Equation) -> (Vec<String>, Vec<String>) {
    let f = |ts: &[sandbox_chem::stoich::Term]| ts.iter().map(|t| t.formula.clone()).collect();
    (f(&eq.reactants), f(&eq.products))
}

/// Reads an equation and says whether it balances; with `fix`, balances it.
///
/// # Errors
/// An equation that cannot be read, or that no coefficients balance.
pub fn balance(ask: &BalanceAsk) -> Result<BalanceResult, String> {
    let eq = parse(&ask.equation)?;
    let eq = if ask.fix == Some(true) && !eq.is_balanced() {
        eq.balanced().map_err(|e| e.to_string())?
    } else {
        eq
    };
    let (reactants, products) = formulas(&eq);
    Ok(BalanceResult {
        text: eq.text(),
        balanced: eq.is_balanced(),
        imbalance: eq.imbalance(),
        reactants,
        products,
    })
}

fn line(l: &Line) -> AmountLine {
    AmountLine {
        formula: l.formula.clone(),
        mol: l.mol,
        grams: l.grams,
        litres: l.litres,
    }
}

/// The amounts a balanced equation uses and makes.
///
/// # Errors
/// An equation that cannot be read or does not balance, or bad amounts.
pub fn amounts(db: &Database, ask: &AmountsAsk) -> Result<AmountsResult, String> {
    let eq = parse(&ask.equation)?;
    let cond = Conditions {
        temperature_k: ask.temperature_k.unwrap_or(298.15),
        ..Conditions::default()
    };
    if !(cond.temperature_k > 0.0 && cond.temperature_k < 10_000.0) {
        return Err("the temperature must be between 0 and 10 000 K".into());
    }
    let w = work(db, &eq, &ask.grams, cond, ask.actual_g).map_err(|e| e.to_string())?;
    Ok(AmountsResult {
        equation: w.equation,
        limiting: eq.reactants[w.limiting].formula.clone(),
        extent_mol: w.extent_mol,
        used: w.used.iter().map(line).collect(),
        left_over: w.left_over.iter().map(line).collect(),
        made: w.made.iter().map(line).collect(),
        heat_kj: w.heat_kj,
        yield_fraction: w.yield_fraction,
        working: w.working,
    })
}

/// Equilibrium for a gas reaction, and which way it moves from the same
/// start at a temperature 100 K higher.
///
/// # Errors
/// An equation that cannot be read, substances the database has no
/// entropy for, or bad amounts.
pub fn equilibrium(db: &Database, ask: &EquilibriumAsk) -> Result<EquilibriumResult, String> {
    let eq = parse(&ask.equation)?;
    let at = |t: f64| solve(db, &eq, &ask.initial, t, ask.pressure_pa).map_err(|e| e.to_string());
    let e = at(ask.temperature_k)?;
    let hotter = at(ask.temperature_k + 100.0)?;
    let (reactants, products) = formulas(&eq);
    let names: Vec<String> = reactants.iter().chain(&products).cloned().collect();
    Ok(EquilibriumResult {
        equation: eq.text(),
        names,
        dh_kj: e.dh_kj,
        ds_j_k: e.ds_j_k,
        dg_kj: e.dg_kj,
        ln_k: e.ln_k,
        extent_mol: e.extent_mol,
        moles: e.moles.clone(),
        mole_fractions: e.mole_fractions.clone(),
        hotter: shift(&e, &hotter, eq.reactants.len()).into(),
        working: e.working,
    })
}

/// The half-cells the voltmeter knows.
#[must_use]
pub fn half_cells() -> Vec<HalfCellInfo> {
    HALF_CELLS
        .iter()
        .map(|h| HalfCellInfo {
            id: h.id.into(),
            reaction: h.reaction.into(),
            e0_v: h.e0_v,
        })
        .collect()
}

/// A cell from two half-cells.
///
/// # Errors
/// An unknown half-cell, the same one twice, or a bad quotient.
pub fn cell_of(ask: &CellAsk) -> Result<CellResult, String> {
    let a = half_cell(&ask.a).ok_or_else(|| format!("there is no half-cell {}", ask.a))?;
    let b = half_cell(&ask.b).ok_or_else(|| format!("there is no half-cell {}", ask.b))?;
    if a.id == b.id {
        return Err("a cell needs two different half-cells".into());
    }
    if !(ask.q > 0.0 && ask.q.is_finite() && ask.temperature_k > 0.0) {
        return Err("the quotient and temperature must be positive".into());
    }
    let c = cell(a, b, ask.q, ask.temperature_k);
    Ok(CellResult {
        cathode: c.cathode.into(),
        anode: c.anode.into(),
        electrons: c.electrons,
        e0_v: c.e0_v,
        e_v: c.e_v,
        dg_kj: c.dg_kj,
        working: c.working,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Database {
        Database::builtin().expect("db")
    }

    #[test]
    fn balancing_fixes_methane_and_says_what_was_out() {
        let r = balance(&BalanceAsk {
            equation: "CH4 + O2 -> CO2 + H2O".into(),
            fix: None,
        })
        .expect("reads");
        assert!(!r.balanced && !r.imbalance.is_empty());
        let r = balance(&BalanceAsk {
            equation: "CH4 + O2 -> CO2 + H2O".into(),
            fix: Some(true),
        })
        .expect("balances");
        assert!(r.balanced);
        assert_eq!(r.text, "CH4 + 2 O2 → CO2 + 2 H2O");
        assert_eq!(r.reactants, vec!["CH4", "O2"]);
        assert!(
            balance(&BalanceAsk {
                equation: "CH4 + O2".into(),
                fix: Some(true)
            })
            .is_err()
        );
    }

    #[test]
    fn methane_in_too_little_oxygen_runs_out_of_oxygen() {
        let r = amounts(
            &db(),
            &AmountsAsk {
                equation: "CH4 + 2 O2 -> CO2 + 2 H2O".into(),
                grams: vec![16.04, 32.0],
                actual_g: None,
                temperature_k: None,
            },
        )
        .expect("works");
        assert_eq!(r.limiting, "O2");
        // Half a mole of reaction: 22 g of CO2, and half of 890 kJ given out
        // (water as a liquid, as at 25 °C).
        let co2 = &r.made[0];
        assert!((co2.grams - 22.0).abs() < 0.1, "{}", co2.grams);
        let heat = r.heat_kj.expect("heat");
        assert!((-450.0..-440.0).contains(&heat), "{heat}");
        assert!(
            r.left_over
                .iter()
                .any(|l| l.formula == "CH4" && l.mol > 0.49)
        );
    }

    #[test]
    fn hotter_pushes_an_endothermic_equilibrium_forwards() {
        let r = equilibrium(
            &db(),
            &EquilibriumAsk {
                equation: "N2O4(g) -> 2 NO2(g)".into(),
                initial: vec![1.0, 0.0],
                temperature_k: 298.15,
                pressure_pa: 101_325.0,
            },
        )
        .expect("solves");
        assert!(r.dh_kj > 0.0);
        assert_eq!(r.hotter, "shifts towards the products");
        assert_eq!(r.names, vec!["N2O4", "NO2"]);
    }

    #[test]
    fn a_daniell_cell_gives_1_1_volts() {
        let r = cell_of(&CellAsk {
            a: "zn".into(),
            b: "cu".into(),
            q: 1.0,
            temperature_k: 298.15,
        })
        .expect("cell");
        assert_eq!((r.cathode.as_str(), r.anode.as_str()), ("cu", "zn"));
        assert!((r.e_v - 1.10).abs() < 0.01, "{}", r.e_v);
        assert!(r.dg_kj < 0.0);
        assert!(
            cell_of(&CellAsk {
                a: "zn".into(),
                b: "zn".into(),
                q: 1.0,
                temperature_k: 298.15
            })
            .is_err()
        );
        assert_eq!(half_cells().len(), HALF_CELLS.len());
    }

    /// With `UPDATE_FIXTURES=1`, saves a worked result of each kind for the
    /// Work it out bench's screenshot test.
    #[test]
    fn work_fixture() {
        let db = db();
        let read = balance(&BalanceAsk {
            equation: "CH4 + O2 -> CO2 + H2O".into(),
            fix: Some(true),
        })
        .expect("balances");
        let grams = vec![16.04, 32.0];
        let amounts = amounts(
            &db,
            &AmountsAsk {
                equation: read.text.clone(),
                grams: grams.clone(),
                actual_g: Some(18.5),
                temperature_k: None,
            },
        )
        .expect("works");
        let eqm = equilibrium(
            &db,
            &EquilibriumAsk {
                equation: "N2O4(g) -> 2 NO2(g)".into(),
                initial: vec![1.0, 0.0],
                temperature_k: 298.0,
                pressure_pa: 101_300.0,
            },
        )
        .expect("solves");
        let cell = cell_of(&CellAsk {
            a: "zn".into(),
            b: "cu".into(),
            q: 1.0,
            temperature_k: 298.15,
        })
        .expect("cell");
        if std::env::var("UPDATE_FIXTURES").is_err() {
            return;
        }
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ui/tests/visual/fixtures/work.json");
        let text = serde_json::to_string_pretty(&serde_json::json!({
            "read": read,
            "grams": grams,
            "actual_g": 18.5,
            "amounts": amounts,
            "equilibrium": eqm,
            "cell": cell,
            "halves": half_cells(),
        }))
        .expect("json");
        std::fs::write(&out, text + "\n").expect("write");
    }
}
