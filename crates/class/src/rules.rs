//! A mission's build rules: which parts and propellants, the mass limit
//! and the budget.

use sandbox_formats::craft::{CraftFile, PartKind};
use sandbox_formats::mission::Build;
use sandbox_parts::Assembly;
use sandbox_parts::kit::{kit_id_of, kit_part};

/// The first build rule `craft` breaks, in words for the student.
///
/// # Errors
/// The rule broken.
pub fn check_build(build: &Build, craft: &CraftFile, assembly: &Assembly) -> Result<(), String> {
    if !build.allowed_parts.is_empty() {
        for p in &craft.parts {
            match kit_id_of(p) {
                Some(id) if build.allowed_parts.iter().any(|a| a == id) => {}
                Some(id) => {
                    let name = kit_part(id).map_or(id, |k| k.name);
                    return Err(format!("the mission does not allow the {name}"));
                }
                None => {
                    return Err("the mission allows starter-kit parts only".into());
                }
            }
        }
    }
    if !build.allowed_propellants.is_empty() {
        for p in &craft.parts {
            let pair = match &p.kind {
                PartKind::Engine { propellant, .. } | PartKind::Tank { propellant, .. } => {
                    propellant
                }
                _ => continue,
            };
            if !build.allowed_propellants.iter().any(|a| a == pair) {
                return Err(format!("the mission does not allow {}", pretty(pair)));
            }
        }
    }
    let mass = assembly
        .vehicle
        .balance(&vec![true; assembly.vehicle.bodies.len()])
        .mass_kg;
    if let Some(limit) = build.mass_limit_kg
        && mass > limit
    {
        return Err(format!(
            "the rocket weighs {:.0} t at launch; the limit is {:.0} t",
            mass / 1000.0,
            limit / 1000.0
        ));
    }
    if let Some(budget) = build.budget
        && assembly.cost() > budget
    {
        return Err(format!(
            "the rocket costs {:.0}; the budget is {:.0}",
            assembly.cost(),
            budget
        ));
    }
    Ok(())
}

/// A propellant pair id in words: `lox_kerosene` is "oxygen and kerosene".
#[must_use]
pub fn pretty(pair: &str) -> String {
    let word = |w: &str| {
        match w {
            "lox" => "oxygen",
            "lh2" => "hydrogen",
            "n2o4" => "nitrogen tetroxide",
            other => other,
        }
        .to_owned()
    };
    let parts: Vec<String> = pair.split('_').map(word).collect();
    parts.join(" and ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_chem::Tables;
    use sandbox_parts::kit::kerosene_orbiter;

    fn build() -> Build {
        Build {
            vehicle: sandbox_formats::mission::Vehicle::Rocket,
            allowed_parts: Vec::new(),
            allowed_propellants: Vec::new(),
            mass_limit_kg: None,
            budget: None,
            start_craft: None,
            allow_autopilot: true,
        }
    }

    #[test]
    fn each_rule_bites() {
        let craft = kerosene_orbiter();
        let a = sandbox_parts::assemble(&craft, &Tables::builtin().unwrap()).unwrap();
        assert_eq!(check_build(&build(), &craft, &a), Ok(()));
        let mut b = build();
        b.allowed_propellants = vec!["lox_lh2".into()];
        assert_eq!(
            check_build(&b, &craft, &a),
            Err("the mission does not allow oxygen and kerosene".into())
        );
        let mut b = build();
        b.allowed_parts = vec!["booster_kerolox".into()];
        assert!(
            check_build(&b, &craft, &a)
                .unwrap_err()
                .contains("does not allow the")
        );
        let mut b = build();
        b.mass_limit_kg = Some(10_000.0);
        assert!(
            check_build(&b, &craft, &a)
                .unwrap_err()
                .contains("limit is 10 t")
        );
        let mut b = build();
        b.budget = Some(1.0);
        assert!(
            check_build(&b, &craft, &a)
                .unwrap_err()
                .contains("budget is 1")
        );
    }
}
