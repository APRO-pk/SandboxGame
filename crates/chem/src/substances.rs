//! The substance database the lab and the engine builder share
//! (`assets/chem/substances.json`, written by `tools/tablegen/substances.py`),
//! plus any substances a student defines in the substance editor.

use crate::formula::{Counts, FormulaError, hill, molar_mass, parse};
use serde::{Deserialize, Serialize};

/// The database shipped with the game.
pub const BUILTIN_JSON: &str = include_str!("../../../assets/chem/substances.json");

/// Gas constant, J/(mol K).
pub const R: f64 = 8.314_462_618;
/// Standard temperature for the tables, K.
pub const T_STANDARD: f64 = 298.15;
/// Standard pressure, Pa.
pub const P_STANDARD: f64 = 100_000.0;

/// State at 25 °C.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    #[serde(rename = "s")]
    Solid,
    #[serde(rename = "l")]
    Liquid,
    #[serde(rename = "g")]
    Gas,
    /// Dissolved in water.
    #[serde(rename = "aq")]
    Aqueous,
}

impl State {
    #[must_use]
    pub fn symbol(self) -> &'static str {
        match self {
            State::Solid => "s",
            State::Liquid => "l",
            State::Gas => "g",
            State::Aqueous => "aq",
        }
    }
}

/// What a substance is on the propellant shelf.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shelf {
    Fuel,
    Oxidiser,
    Propellant,
    Reagent,
}

/// One substance as stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub name: String,
    pub formula: String,
    pub state: State,
    /// Standard enthalpy of formation, kJ/mol.
    pub dhf_kj_mol: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density_kg_m3: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub melt_k: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boil_k: Option<f64>,
    /// Turns straight from solid to gas at 1 atm (carbon dioxide, ethyne).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sublime_k: Option<f64>,
    /// Standard molar entropy, J/(mol K).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entropy_j_mol_k: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shelf: Option<Shelf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Where the numbers come from: a reference, "approximate", or
    /// "student" for the substance editor.
    pub source: String,
}

/// A substance with its formula worked out.
#[derive(Clone, Debug, PartialEq)]
pub struct Substance {
    pub record: Record,
    pub counts: Counts,
    /// g/mol.
    pub molar_mass: f64,
}

impl Substance {
    /// Builds a substance from its record, checking the formula.
    pub fn new(record: Record) -> Result<Self, FormulaError> {
        let counts = parse(&record.formula)?;
        let molar_mass = molar_mass(&counts);
        Ok(Substance {
            record,
            counts,
            molar_mass,
        })
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.record.id
    }

    /// Density, kg/m³: stored for condensed phases, ideal gas at 25 °C and
    /// 1 bar for gases.
    #[must_use]
    pub fn density(&self) -> f64 {
        self.record
            .density_kg_m3
            .unwrap_or(P_STANDARD * self.molar_mass / 1000.0 / (R * T_STANDARD))
    }

    /// Whether the numbers are a measured reference or an approximation, in
    /// words for the panel.
    #[must_use]
    pub fn is_measured(&self) -> bool {
        !matches!(self.record.source.as_str(), "approximate" | "student")
    }

    /// The formula in Hill order, for comparing two substances.
    #[must_use]
    pub fn hill(&self) -> String {
        hill(&self.counts)
    }
}

/// Why the database or an editor entry was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum DbError {
    Malformed(String),
    Formula(String, String),
    Duplicate(String),
    OutOfRange(&'static str),
}

impl core::fmt::Display for DbError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DbError::Malformed(e) => write!(f, "the substance file is not valid: {e}"),
            DbError::Formula(id, e) => write!(f, "{id}: {e}"),
            DbError::Duplicate(id) => write!(f, "there is already a substance called {id}"),
            DbError::OutOfRange(what) => write!(f, "the {what} is out of range"),
        }
    }
}

#[derive(Deserialize)]
struct File {
    format: String,
    schema: u32,
    substances: Vec<Record>,
}

/// Every substance the lab knows.
#[derive(Clone, Debug, PartialEq)]
pub struct Database {
    pub substances: Vec<Substance>,
}

impl Database {
    /// The database shipped with the game.
    pub fn builtin() -> Result<Self, DbError> {
        Self::parse(BUILTIN_JSON)
    }

    pub fn parse(json: &str) -> Result<Self, DbError> {
        let file: File =
            serde_json::from_str(json).map_err(|e| DbError::Malformed(e.to_string()))?;
        if file.format != "sandbox-substances" || file.schema != 1 {
            return Err(DbError::Malformed("not a sandbox substance file".into()));
        }
        let mut db = Database {
            substances: Vec::with_capacity(file.substances.len()),
        };
        for r in file.substances {
            db.add(r)?;
        }
        Ok(db)
    }

    /// Adds a substance (from the file or the editor).
    pub fn add(&mut self, record: Record) -> Result<&Substance, DbError> {
        if self.get(&record.id).is_some() {
            return Err(DbError::Duplicate(record.id));
        }
        if !record.dhf_kj_mol.is_finite() || record.dhf_kj_mol.abs() > 20_000.0 {
            return Err(DbError::OutOfRange("enthalpy of formation"));
        }
        if record
            .density_kg_m3
            .is_some_and(|d| !(d > 0.0 && d < 30_000.0))
        {
            return Err(DbError::OutOfRange("density"));
        }
        let id = record.id.clone();
        let s = Substance::new(record).map_err(|e| DbError::Formula(id, e.to_string()))?;
        self.substances.push(s);
        Ok(self.substances.last().unwrap_or_else(|| unreachable!()))
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Substance> {
        self.substances.iter().find(|s| s.record.id == id)
    }

    /// The substances on one shelf, in file order.
    pub fn shelf(&self, shelf: Shelf) -> impl Iterator<Item = &Substance> {
        self.substances
            .iter()
            .filter(move |s| s.record.shelf == Some(shelf))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_builtin_database_loads_and_checks_out() {
        let db = Database::builtin().unwrap();
        assert!(db.substances.len() >= 150, "{}", db.substances.len());
        let water = db.get("water").unwrap();
        assert!((water.molar_mass - 18.015).abs() < 0.01);
        assert!((water.density() - 997.0).abs() < 1.0);
        let co2 = db.get("carbon_dioxide").unwrap();
        // Ideal gas at 25 °C and 1 bar: about 1.78 kg/m³.
        assert!((co2.density() - 1.775).abs() < 0.01, "{}", co2.density());
        assert_eq!(co2.record.sublime_k, Some(194.65));
        for s in &db.substances {
            assert!(s.molar_mass > 0.0, "{}", s.id());
            if let (Some(m), Some(b)) = (s.record.melt_k, s.record.boil_k) {
                assert!(m <= b + 1e-9, "{} melts above its boiling point", s.id());
            }
            if s.record.sublime_k.is_some() {
                assert!(
                    s.record.melt_k.is_none() && s.record.boil_k.is_none(),
                    "{}",
                    s.id()
                );
            }
        }
    }

    #[test]
    fn the_propellant_shelf_has_the_curriculum_fuels() {
        let db = Database::builtin().unwrap();
        let fuels: Vec<&str> = db.shelf(Shelf::Fuel).map(Substance::id).collect();
        for id in [
            "methane",
            "hydrogen",
            "kerosene",
            "ethanol",
            "aluminium",
            "hydrazine",
        ] {
            assert!(fuels.contains(&id), "{id} not on the fuel shelf");
        }
        assert!(db.get("xenon").is_some() && db.get("oxygen").is_some());
    }

    #[test]
    fn the_editor_adds_and_refuses() {
        let mut db = Database::builtin().unwrap();
        let r = Record {
            id: "my_fuel".into(),
            name: "My fuel".into(),
            formula: "C3H8O".into(),
            state: State::Liquid,
            dhf_kj_mol: -302.6,
            density_kg_m3: Some(800.0),
            melt_k: None,
            boil_k: None,
            sublime_k: None,
            entropy_j_mol_k: None,
            shelf: Some(Shelf::Fuel),
            note: None,
            source: "student".into(),
        };
        assert!(db.add(r.clone()).is_ok());
        assert_eq!(db.add(r.clone()), Err(DbError::Duplicate("my_fuel".into())));
        let bad = Record {
            id: "bad".into(),
            formula: "Qq2".into(),
            ..r.clone()
        };
        assert!(matches!(db.add(bad), Err(DbError::Formula(..))));
        assert!(!db.get("my_fuel").unwrap().is_measured());
    }
}
