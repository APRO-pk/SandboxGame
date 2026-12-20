//! The propellant workshop: pick a fuel and an oxidiser from the lab's
//! shelves (or add a substance of your own), see what the estimator says they
//! give in an engine, compare that with the full tables where the game has
//! them, and keep the mix to burn in the builder.
//!
//! The player's substances and propellants are kept in `lab/` in the craft
//! folder. A craft carries the propellants it uses, so it flies (and replays)
//! without them.

use crate::ipc::{
    ExhaustShare, LabPropellantInfo, PropellantAsk, PropellantReport, PropellantSave, Shelf,
    ShelfSubstance, StandCompare, SubstanceNew,
};
use sandbox_chem::Tables;
use sandbox_chem::perf::{estimate, stoichiometric_ratio};
use sandbox_chem::substances::{Database, Record, Shelf as Role, State, Substance};
use sandbox_formats::craft::{
    CraftFile, LAB_PREFIX, LabPropellant, LabSubstance, MAX_LAB_PROPELLANTS,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The test stand's engine: the chamber pressure (1000 psi) and nozzle the
/// estimate and the comparison are made at.
pub const STAND_PC_PA: f64 = 6.895e6;
pub const STAND_AREA_RATIO: f64 = 25.0;
/// The mixtures a lab propellant can be kept at, as fractions of the
/// stoichiometric ratio (the range its tables are built over).
pub const MIX_RANGE: (f64, f64) = (0.4, 1.1);
/// Where a new mix starts: a little fuel-rich, as engines are run.
pub const MIX_START: f64 = 0.8;
/// Most substances and propellants a player keeps.
pub const MAX_KEPT: usize = 32;

/// The built-in pairs, by the shelf substances they are made of.
const BUILTIN: [(&str, &str, &str); 4] = [
    ("liquid_hydrogen", "liquid_oxygen", "lox_lh2"),
    ("liquid_methane", "liquid_oxygen", "lox_methane"),
    ("kerosene", "liquid_oxygen", "lox_kerosene"),
    ("hydrazine", "nto_liquid", "n2o4_hydrazine"),
];

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    substances: Vec<Record>,
    propellants: Vec<LabPropellant>,
}

/// The shelves (built in and the player's own) and the kept propellants.
pub struct Workshop {
    pub db: Database,
    own: Vec<Record>,
    pub propellants: Vec<LabPropellant>,
    file: Option<PathBuf>,
}

impl Workshop {
    /// Opens the workshop, reading what the player kept from `dir` (if
    /// given). A damaged file is set aside rather than lost.
    #[must_use]
    pub fn open(dir: Option<&Path>) -> Self {
        let db = Database::builtin().expect("the built-in substance database is valid");
        let file = dir.map(|d| d.join("workshop.json"));
        let kept: Kept = file
            .as_ref()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .and_then(|t| {
                serde_json::from_str(&t).ok().or_else(|| {
                    if let Some(f) = &file {
                        let _ = std::fs::rename(f, f.with_extension("damaged.json"));
                    }
                    None
                })
            })
            .unwrap_or_default();
        let mut w = Workshop {
            db,
            own: Vec::new(),
            propellants: Vec::new(),
            file,
        };
        for r in kept.substances {
            if w.db.add(r.clone()).is_ok() {
                w.own.push(r);
            }
        }
        w.propellants = kept
            .propellants
            .into_iter()
            .filter(|p| p.id.starts_with(LAB_PREFIX))
            .take(MAX_KEPT)
            .collect();
        w
    }

    fn save(&self) -> Result<(), String> {
        let Some(f) = &self.file else { return Ok(()) };
        let text = serde_json::to_string_pretty(&Kept {
            substances: self.own.clone(),
            propellants: self.propellants.clone(),
        })
        .map_err(|e| e.to_string())?;
        crate::files::Library::write_atomic(f, text.as_bytes()).map_err(|e| e.to_string())
    }

    /// The fuel and oxidiser shelves.
    #[must_use]
    pub fn shelf(&self) -> Shelf {
        let list = |role| {
            self.db
                .shelf(role)
                .filter(|s| s.record.state != State::Aqueous)
                .map(shelf_substance)
                .collect()
        };
        Shelf {
            fuels: list(Role::Fuel),
            oxidisers: list(Role::Oxidiser),
        }
    }

    fn get(&self, id: &str, role: Role) -> Result<&Substance, String> {
        self.db
            .get(id)
            .filter(|s| s.record.shelf == Some(role))
            .ok_or_else(|| format!("there is no {} {id}", role_word(role)))
    }

    /// What a fuel and oxidiser give on the test stand.
    ///
    /// # Errors
    /// An unknown substance, or why the estimator cannot burn them.
    pub fn estimate(
        &self,
        ask: &PropellantAsk,
        tables: &Tables,
    ) -> Result<PropellantReport, String> {
        let fuel = self.get(&ask.fuel, Role::Fuel)?;
        let ox = self.get(&ask.oxidiser, Role::Oxidiser)?;
        let st = stoichiometric_ratio(fuel, ox).map_err(|e| e.to_string())?;
        let (lo, hi) = (MIX_RANGE.0 * st, MIX_RANGE.1 * st);
        let builtin = BUILTIN
            .iter()
            .find(|(f, o, _)| *f == ask.fuel && *o == ask.oxidiser)
            .map(|(_, _, p)| *p);
        let start = builtin
            .and_then(sandbox_parts::materials::propellant)
            .map_or(MIX_START * st, |p| p.mixture_ratio);
        let of = ask.mixture_ratio.unwrap_or(start);
        if !(lo..=hi).contains(&of) {
            return Err(format!(
                "the mixture ratio must be between {} and {}",
                round2(lo),
                round2(hi)
            ));
        }
        let e = estimate(fuel, Some(ox), of, STAND_PC_PA, STAND_AREA_RATIO)
            .map_err(|e| e.to_string())?;
        let total: f64 = e.products.iter().map(|(_, n)| n).sum();
        let stand = builtin.and_then(|id| {
            let pair = tables.pair(id)?;
            let p = tables.engine(id, of, STAND_PC_PA, STAND_AREA_RATIO).ok()?;
            Some(StandCompare {
                pair: id.into(),
                name: pair.name.clone(),
                flame_k: p.chamber_temperature_k,
                isp_vacuum_s: p.isp_vacuum_s,
                isp_sea_level_s: p.isp_sea_level_optimum_s,
            })
        });
        Ok(PropellantReport {
            fuel: fuel.record.name.clone(),
            oxidiser: ox.record.name.clone(),
            stoichiometric_ratio: st,
            mixture_ratio: of,
            min_ratio: lo,
            max_ratio: hi,
            flame_k: e.flame_temperature_k,
            molar_mass: e.molar_mass,
            isp_vacuum_s: e.isp_vacuum_s,
            isp_sea_level_s: e.isp_sea_level_optimum_s,
            exhaust: e
                .products
                .iter()
                .filter(|(_, n)| *n > 1e-9)
                .map(|(f, n)| ExhaustShare {
                    formula: (*f).into(),
                    share: n / total,
                })
                .collect(),
            working: e.working,
            stand,
            measured: fuel.is_measured() && ox.is_measured(),
        })
    }

    /// Keeps a mix under a name, for the builder.
    ///
    /// # Errors
    /// What `estimate` refuses, an empty or repeated name, or too many kept.
    pub fn keep(&mut self, save: &PropellantSave, tables: &Tables) -> Result<(), String> {
        let name = save.name.trim();
        if name.is_empty() || name.chars().count() > 40 {
            return Err("give the propellant a name of up to 40 letters".into());
        }
        let ask = PropellantAsk {
            fuel: save.fuel.clone(),
            oxidiser: save.oxidiser.clone(),
            mixture_ratio: Some(save.mixture_ratio),
        };
        self.estimate(&ask, tables)?;
        let id = format!("{LAB_PREFIX}{}", slug(name));
        if self
            .propellants
            .iter()
            .any(|p| p.id == id || p.name == name)
        {
            return Err(format!("there is already a propellant called {name}"));
        }
        if self.propellants.len() >= MAX_KEPT {
            return Err(format!("the lab keeps at most {MAX_KEPT} propellants"));
        }
        let lab = |s: &Substance| LabSubstance {
            id: s.record.id.clone(),
            name: s.record.name.clone(),
            formula: s.record.formula.clone(),
            state: s.record.state.symbol().into(),
            dhf_kj_mol: s.record.dhf_kj_mol,
            density_kg_m3: s.density(),
            source: s.record.source.clone(),
        };
        let p = LabPropellant {
            id,
            name: name.into(),
            fuel: lab(self.get(&save.fuel, Role::Fuel)?),
            oxidiser: lab(self.get(&save.oxidiser, Role::Oxidiser)?),
            mixture_ratio: save.mixture_ratio,
        };
        // It must build into engine tables, as a craft will build it.
        sandbox_parts::lab::pair(tables, &p)?;
        self.propellants.push(p);
        self.save()
    }

    /// Adds a substance of the player's own to a shelf.
    ///
    /// # Errors
    /// A bad formula, state or number, a repeated name, or too many kept.
    pub fn add_substance(&mut self, new: &SubstanceNew) -> Result<(), String> {
        let name = new.name.trim();
        if name.is_empty() || name.chars().count() > 40 {
            return Err("give the substance a name of up to 40 letters".into());
        }
        let role = match new.role.as_str() {
            "fuel" => Role::Fuel,
            "oxidiser" => Role::Oxidiser,
            _ => return Err("a substance goes on the fuel or the oxidiser shelf".into()),
        };
        let state = match new.state.as_str() {
            "s" => State::Solid,
            "l" => State::Liquid,
            "g" => State::Gas,
            _ => return Err("the state must be solid, liquid or gas".into()),
        };
        if self.own.len() >= MAX_KEPT {
            return Err(format!("the lab keeps at most {MAX_KEPT} substances"));
        }
        let id = format!("student_{}", slug(name));
        if self.db.substances.iter().any(|s| s.record.name == name) {
            return Err(format!("there is already a substance called {name}"));
        }
        let r = Record {
            id,
            name: name.into(),
            formula: new.formula.trim().into(),
            state,
            dhf_kj_mol: new.dhf_kj_mol,
            density_kg_m3: Some(new.density_kg_m3),
            melt_k: None,
            boil_k: None,
            sublime_k: None,
            entropy_j_mol_k: None,
            shelf: Some(role),
            note: None,
            source: "student".into(),
        };
        self.db.add(r.clone()).map_err(|e| format!("{e:?}"))?;
        self.own.push(r);
        self.save()
    }
}

/// The lab propellants a design can use: the player's, then any the craft
/// carries that the player does not have (a craft from a friend or a run).
#[must_use]
pub fn available(kept: &[LabPropellant], craft: &CraftFile) -> Vec<LabPropellant> {
    let mut out: Vec<LabPropellant> = kept.to_vec();
    for c in &craft.chemistry {
        if !out.iter().any(|p| p.id == c.id) {
            out.push(c.clone());
        }
    }
    out.truncate(MAX_KEPT + MAX_LAB_PROPELLANTS);
    out
}

#[must_use]
pub fn info(p: &LabPropellant) -> LabPropellantInfo {
    LabPropellantInfo {
        id: p.id.clone(),
        name: p.name.clone(),
        fuel: p.fuel.name.clone(),
        oxidiser: p.oxidiser.name.clone(),
        mixture_ratio: p.mixture_ratio,
    }
}

fn shelf_substance(s: &Substance) -> ShelfSubstance {
    ShelfSubstance {
        id: s.record.id.clone(),
        name: s.record.name.clone(),
        formula: s.record.formula.clone(),
        state: s.record.state.symbol().into(),
        dhf_kj_mol: s.record.dhf_kj_mol,
        density_kg_m3: s.density(),
        molar_mass: s.molar_mass,
        measured: s.is_measured(),
        own: s.record.source == "student",
    }
}

fn role_word(r: Role) -> &'static str {
    match r {
        Role::Fuel => "fuel",
        Role::Oxidiser => "oxidiser",
        Role::Propellant => "propellant",
        Role::Reagent => "reagent",
    }
}

/// Lower-case letters and digits with `_` between words.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    let out = out.trim_end_matches('_').to_string();
    if out.is_empty() { "mix".into() } else { out }
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> Tables {
        Tables::builtin().expect("tables")
    }

    fn ask(fuel: &str, ox: &str, of: Option<f64>) -> PropellantAsk {
        PropellantAsk {
            fuel: fuel.into(),
            oxidiser: ox.into(),
            mixture_ratio: of,
        }
    }

    #[test]
    fn the_shelves_hold_fuels_and_oxidisers() {
        let w = Workshop::open(None);
        let s = w.shelf();
        assert!(s.fuels.iter().any(|f| f.id == "ethanol"));
        assert!(s.oxidisers.iter().any(|o| o.id == "liquid_oxygen"));
        assert!(s.fuels.iter().all(|f| f.density_kg_m3 > 0.0));
    }

    #[test]
    fn kerosene_and_oxygen_compare_with_the_full_tables() {
        let w = Workshop::open(None);
        let r = w
            .estimate(&ask("kerosene", "liquid_oxygen", None), &tables())
            .expect("estimate");
        assert!(
            (r.mixture_ratio - 2.6).abs() < 1e-9,
            "starts at the fill mix"
        );
        let stand = r.stand.expect("a built-in pair to compare with");
        assert_eq!(stand.pair, "lox_kerosene");
        // The estimate holds to within a tenth of the full equilibrium code.
        assert!(
            (r.isp_vacuum_s - stand.isp_vacuum_s).abs() < 0.1 * stand.isp_vacuum_s,
            "{} vs {}",
            r.isp_vacuum_s,
            stand.isp_vacuum_s
        );
        // Leaving out dissociation, the estimate burns hotter than the tables,
        // as the panel says.
        assert!(
            r.flame_k > stand.flame_k,
            "{} vs {}",
            r.flame_k,
            stand.flame_k
        );
        let shares: f64 = r.exhaust.iter().map(|e| e.share).sum();
        assert!((shares - 1.0).abs() < 1e-9);
        assert!(!r.working.is_empty());
    }

    /// The panel says the estimate burns hotter than the full tables: true
    /// for every built-in pair.
    #[test]
    fn the_estimate_runs_hotter_than_every_built_in_table() {
        let w = Workshop::open(None);
        for (f, o, pair) in BUILTIN {
            let r = w.estimate(&ask(f, o, None), &tables()).expect(pair);
            let stand = r.stand.expect(pair);
            assert!(
                r.flame_k > stand.flame_k,
                "{pair}: {} vs {}",
                r.flame_k,
                stand.flame_k
            );
        }
    }

    #[test]
    fn a_mixture_out_of_range_is_refused_in_words() {
        let w = Workshop::open(None);
        let e = w
            .estimate(&ask("ethanol", "liquid_oxygen", Some(50.0)), &tables())
            .expect_err("refused");
        assert!(e.contains("between"), "{e}");
        assert!(
            w.estimate(&ask("liquid_oxygen", "ethanol", None), &tables())
                .is_err()
        );
    }

    #[test]
    fn a_kept_mix_and_an_own_substance_survive_a_restart() {
        let dir = tempfile::tempdir().expect("dir");
        let t = tables();
        let mut w = Workshop::open(Some(dir.path()));
        w.add_substance(&SubstanceNew {
            name: "Isopropanol".into(),
            formula: "C3H7OH".into(),
            state: "l".into(),
            dhf_kj_mol: -318.1,
            density_kg_m3: 786.0,
            role: "fuel".into(),
        })
        .expect("adds");
        assert!(
            w.add_substance(&SubstanceNew {
                name: "Nonsense".into(),
                formula: "Qz2".into(),
                state: "l".into(),
                dhf_kj_mol: 0.0,
                density_kg_m3: 1000.0,
                role: "fuel".into(),
            })
            .is_err()
        );
        let r = w
            .estimate(&ask("student_isopropanol", "liquid_oxygen", None), &t)
            .expect("burns");
        assert!(r.stand.is_none() && !r.measured);
        w.keep(
            &PropellantSave {
                fuel: "student_isopropanol".into(),
                oxidiser: "liquid_oxygen".into(),
                mixture_ratio: r.mixture_ratio,
                name: "Rubbing alcohol + LOX".into(),
            },
            &t,
        )
        .expect("keeps");
        let w2 = Workshop::open(Some(dir.path()));
        assert!(
            w2.shelf()
                .fuels
                .iter()
                .any(|f| f.own && f.name == "Isopropanol")
        );
        assert_eq!(w2.propellants.len(), 1);
        assert_eq!(w2.propellants[0].id, "lab_rubbing_alcohol_lox");
    }

    /// With `UPDATE_FIXTURES=1`, saves the shelves and the test stand's
    /// report for kerosene and oxygen, for the workshop's screenshot test.
    #[test]
    fn workshop_fixture() {
        let w = Workshop::open(None);
        let r = w
            .estimate(&ask("kerosene", "liquid_oxygen", None), &tables())
            .expect("estimate");
        if std::env::var("UPDATE_FIXTURES").is_err() {
            return;
        }
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ui/tests/visual/fixtures/workshop.json");
        let text = serde_json::to_string_pretty(&serde_json::json!({
            "shelf": w.shelf(),
            "report": r,
        }))
        .expect("json");
        std::fs::write(&out, text + "\n").expect("write");
    }
}
