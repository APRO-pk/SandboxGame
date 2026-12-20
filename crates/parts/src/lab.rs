//! Propellants made in the lab, as a craft carries them: their engine tables
//! are rebuilt from the fuel's and oxidiser's records each time the craft is
//! assembled, by the same estimator on every machine, so a replay flies the
//! same chemistry it was recorded with.

use sandbox_chem::Tables;
use sandbox_chem::substances::{Record, State, Substance};
use sandbox_formats::craft::{CraftFile, LabPropellant, LabSubstance};
use std::borrow::Cow;

/// A lab substance as the chemistry crate stores it.
///
/// # Errors
/// An unknown state or a formula the chemistry crate cannot read.
pub fn substance(s: &LabSubstance) -> Result<Substance, String> {
    let state = match s.state.as_str() {
        "s" => State::Solid,
        "l" => State::Liquid,
        "g" => State::Gas,
        other => return Err(format!("{}: unknown state {other:?}", s.name)),
    };
    Substance::new(Record {
        id: s.id.clone(),
        name: s.name.clone(),
        formula: s.formula.clone(),
        state,
        dhf_kj_mol: s.dhf_kj_mol,
        density_kg_m3: Some(s.density_kg_m3),
        melt_k: None,
        boil_k: None,
        sublime_k: None,
        entropy_j_mol_k: None,
        shelf: None,
        note: None,
        source: s.source.clone(),
    })
    .map_err(|e| format!("{}: {e}", s.name))
}

/// The engine tables for one lab propellant.
///
/// # Errors
/// Why the estimator cannot build them, in words for the panel.
pub fn pair(tables: &Tables, p: &LabPropellant) -> Result<sandbox_chem::Pair, String> {
    let fuel = substance(&p.fuel)?;
    let oxidiser = substance(&p.oxidiser)?;
    tables
        .custom_pair(&p.id, &p.name, &fuel, &oxidiser)
        .map_err(|e| e.to_string())
}

/// `tables` with every lab propellant the craft carries; the tables
/// themselves when it carries none.
///
/// # Errors
/// The first lab propellant that cannot be built, and why.
pub fn tables_for<'a>(craft: &CraftFile, tables: &'a Tables) -> Result<Cow<'a, Tables>, String> {
    let mut out = Cow::Borrowed(tables);
    for p in &craft.chemistry {
        let pair = pair(tables, p).map_err(|e| format!("{}: {e}", p.name))?;
        out = Cow::Owned(out.with_pair(pair).map_err(|e| format!("{e:?}"))?);
    }
    Ok(out)
}

/// Mass of propellant one cubic metre of tank holds, kg/m^3, for a built-in
/// pair or one of the craft's lab propellants.
#[must_use]
pub fn bulk_density(craft: &CraftFile, pair: &str) -> Option<f64> {
    if let Some(p) = crate::materials::propellant(pair) {
        return Some(p.bulk_density_kg_m3());
    }
    let p = craft.chemistry.iter().find(|c| c.id == pair)?;
    let of = p.mixture_ratio;
    Some((1.0 + of) / (of / p.oxidiser.density_kg_m3 + 1.0 / p.fuel.density_kg_m3))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Ethanol and liquid oxygen, the V-2's propellant, as the lab makes it.
    pub(crate) fn ethanol_lox() -> LabPropellant {
        LabPropellant {
            id: "lab_ethanol_lox".into(),
            name: "Ethanol and oxygen".into(),
            fuel: LabSubstance {
                id: "ethanol".into(),
                name: "Ethanol".into(),
                formula: "C2H5OH".into(),
                state: "l".into(),
                dhf_kj_mol: -277.6,
                density_kg_m3: 789.0,
                source: "NIST".into(),
            },
            oxidiser: LabSubstance {
                id: "liquid_oxygen".into(),
                name: "Liquid oxygen".into(),
                formula: "O2".into(),
                state: "l".into(),
                dhf_kj_mol: -12.98,
                density_kg_m3: 1141.0,
                source: "NIST".into(),
            },
            mixture_ratio: 1.5,
        }
    }

    #[test]
    fn a_lab_propellant_adds_its_tables_and_fills_tanks() {
        let t = Tables::builtin().expect("tables");
        let mut craft = crate::kit::kerosene_orbiter();
        assert!(matches!(tables_for(&craft, &t), Ok(Cow::Borrowed(_))));
        craft.chemistry.push(ethanol_lox());
        let t2 = tables_for(&craft, &t).expect("builds");
        assert!(t2.pair("lab_ethanol_lox").is_some());
        assert_ne!(t2.content_hash(), t.content_hash());
        let d = bulk_density(&craft, "lab_ethanol_lox").expect("density");
        // 2.5 / (1.5 / 1141 + 1 / 789) kg/m^3.
        assert!((d - 968.2).abs() < 0.1, "{d}");
        assert!(bulk_density(&craft, "lab_nothing").is_none());
    }

    /// Building a lab propellant's tables is quick enough to do on every
    /// edit in the builder.
    #[test]
    #[allow(clippy::disallowed_methods)]
    fn building_the_tables_is_quick() {
        let t = Tables::builtin().expect("tables");
        let start = std::time::Instant::now();
        let p = pair(&t, &ethanol_lox()).expect("builds");
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(p.mixture_ratios.len(), 8);
        assert!(ms < 500.0, "{ms:.1} ms");
    }

    #[test]
    fn a_bad_formula_says_which_substance() {
        let t = Tables::builtin().expect("tables");
        let mut craft = crate::kit::kerosene_orbiter();
        let mut p = ethanol_lox();
        p.fuel.formula = "C2Q".into();
        craft.chemistry.push(p);
        let e = tables_for(&craft, &t).expect_err("refused");
        assert!(e.contains("Ethanol"), "{e}");
    }
}
