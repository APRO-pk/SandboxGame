//! The imaginary chemistry lab: change how much energy a substance stores
//! and see what would happen. Everything here is labelled IMAGINARY, uses a
//! copy of the tables, and never reaches the real lab, the builder or a
//! marked mission, so nobody learns a false reaction by accident.

use sandbox_chem::perf;
use sandbox_chem::stoich::{self, Conditions, Equation};
use sandbox_chem::substances::Database;
use serde::{Deserialize, Serialize};

pub const LABEL: &str = "IMAGINARY";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    pub id: String,
    /// The made-up enthalpy of formation, kJ/mol.
    pub dhf_kj_mol: f64,
}

/// A copy of the tables with the edits made; each edited substance is
/// marked as imaginary.
///
/// # Errors
/// An unknown substance or a value out of range.
pub fn tables(real: &Database, edits: &[Edit]) -> Result<Database, String> {
    let mut db = real.clone();
    for e in edits {
        if !(-3_000.0..=1_000.0).contains(&e.dhf_kj_mol) {
            return Err("keep made-up energies between −3000 and +1000 kJ/mol".into());
        }
        let s = db
            .substances
            .iter_mut()
            .find(|s| s.record.id == e.id)
            .ok_or_else(|| format!("there is no substance {}", e.id))?;
        s.record.dhf_kj_mol = e.dhf_kj_mol;
        s.record.source = LABEL.into();
    }
    Ok(db)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Side {
    pub dh_kj_per_mol: Option<f64>,
    pub heat_kj: Option<f64>,
    pub flame_k: Option<f64>,
    pub isp_vacuum_s: Option<f64>,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Comparison {
    pub label: String,
    pub real: Side,
    pub imaginary: Side,
    pub edits: Vec<(String, f64, f64)>,
}

fn reaction(db: &Database, equation: &str, grams: &[f64]) -> Side {
    match Equation::parse(equation)
        .map_err(|e| e.to_string())
        .and_then(|eq| {
            stoich::work(db, &eq, grams, Conditions::default(), None).map_err(|e| e.to_string())
        }) {
        Ok(w) => Side {
            dh_kj_per_mol: w.dh_kj_per_mol,
            heat_kj: w.heat_kj,
            flame_k: None,
            isp_vacuum_s: None,
            note: String::new(),
        },
        Err(e) => Side {
            dh_kj_per_mol: None,
            heat_kj: None,
            flame_k: None,
            isp_vacuum_s: None,
            note: e,
        },
    }
}

fn engine(db: &Database, fuel: &str, oxidiser: Option<&str>, of: f64) -> Side {
    let none = |n: String| Side {
        dh_kj_per_mol: None,
        heat_kj: None,
        flame_k: None,
        isp_vacuum_s: None,
        note: n,
    };
    let Some(f) = db.get(fuel) else {
        return none(format!("there is no fuel {fuel}"));
    };
    let o = match oxidiser {
        Some(id) => match db.get(id) {
            Some(o) => Some(o),
            None => return none(format!("there is no oxidiser {id}")),
        },
        None => None,
    };
    match perf::estimate(f, o, of, 7.0e6, 40.0) {
        Ok(e) => Side {
            dh_kj_per_mol: None,
            heat_kj: None,
            flame_k: Some(e.flame_temperature_k),
            isp_vacuum_s: Some(e.isp_vacuum_s),
            note: String::new(),
        },
        Err(e) => none(e.to_string()),
    }
}

/// A reaction worked with the real and the imaginary tables side by side.
///
/// # Errors
/// Bad edits.
pub fn compare_reaction(
    real: &Database,
    edits: &[Edit],
    equation: &str,
    grams: &[f64],
) -> Result<Comparison, String> {
    let im = tables(real, edits)?;
    Ok(Comparison {
        label: LABEL.into(),
        real: reaction(real, equation, grams),
        imaginary: reaction(&im, equation, grams),
        edits: listed(real, edits),
    })
}

/// An engine's flame and efficiency with the real and the imaginary tables.
///
/// # Errors
/// Bad edits.
pub fn compare_engine(
    real: &Database,
    edits: &[Edit],
    fuel: &str,
    oxidiser: Option<&str>,
    of: f64,
) -> Result<Comparison, String> {
    let im = tables(real, edits)?;
    Ok(Comparison {
        label: LABEL.into(),
        real: engine(real, fuel, oxidiser, of),
        imaginary: engine(&im, fuel, oxidiser, of),
        edits: listed(real, edits),
    })
}

fn listed(real: &Database, edits: &[Edit]) -> Vec<(String, f64, f64)> {
    edits
        .iter()
        .filter_map(|e| {
            real.get(&e.id)
                .map(|s| (s.record.name.clone(), s.record.dhf_kj_mol, e.dhf_kj_mol))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storing_more_energy_in_the_fuel_makes_a_hotter_engine_and_the_real_tables_stay_put() {
        let real = Database::builtin().expect("db");
        let before = real.get("methane").expect("ch4").record.dhf_kj_mol;
        let c = compare_engine(
            &real,
            &[Edit {
                id: "methane".into(),
                dhf_kj_mol: 150.0,
            }],
            "methane",
            Some("oxygen"),
            3.4,
        )
        .expect("cmp");
        assert!(c.imaginary.flame_k.expect("im") > c.real.flame_k.expect("real"));
        assert!(c.imaginary.isp_vacuum_s.expect("im") > c.real.isp_vacuum_s.expect("real"));
        assert_eq!(real.get("methane").expect("ch4").record.dhf_kj_mol, before);
        assert_eq!(c.label, "IMAGINARY");
    }

    #[test]
    fn making_water_store_less_energy_makes_burning_hydrogen_give_less_heat() {
        let real = Database::builtin().expect("db");
        let c = compare_reaction(
            &real,
            &[Edit {
                id: "steam".into(),
                dhf_kj_mol: -100.0,
            }],
            "2H2 + O2 -> 2H2O(g)",
            &[4.0, 32.0],
        )
        .expect("cmp");
        let (r, i) = (
            c.real.dh_kj_per_mol.expect("r"),
            c.imaginary.dh_kj_per_mol.expect("i"),
        );
        assert!((r + 483.6).abs() < 1.0, "{r}");
        assert!(i > r && (i + 200.0).abs() < 1.0, "{i}");
    }

    #[test]
    fn wild_values_are_refused() {
        let real = Database::builtin().expect("db");
        assert!(
            tables(
                &real,
                &[Edit {
                    id: "methane".into(),
                    dhf_kj_mol: 9_999.0
                }]
            )
            .is_err()
        );
        assert!(
            tables(
                &real,
                &[Edit {
                    id: "unobtainium".into(),
                    dhf_kj_mol: 1.0
                }]
            )
            .is_err()
        );
    }
}
