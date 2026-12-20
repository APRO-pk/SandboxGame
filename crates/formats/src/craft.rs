//! The craft file: JSON, schema 1, at most 200 KB.
//!
//! A craft is a tree of parts. Each part names its parent (which must come
//! earlier in the list), where it attaches in the parent's frame, its
//! material and its kind with the kind's own numbers. Stages list which parts
//! fire or separate together, from the first to fire.

use crate::{FileKind, can_read};
use sandbox_core::hash::StateHasher;
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "sandbox-craft";
pub const SCHEMA: u32 = 1;
/// Largest craft file the game reads, bytes (technical specs: 200 KB).
pub const MAX_BYTES: usize = 200 * 1024;
/// Most parts in one craft.
pub const MAX_PARTS: usize = 1_000;

/// Structural materials a part can be made of. Paint is a look, not a material.
pub const MATERIALS: [&str; 6] = [
    "aluminium",
    "steel",
    "titanium",
    "composite",
    "ceramic_tile",
    "ablative",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CraftFile {
    pub format: String,
    pub schema: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// The game version that saved it, for the record.
    pub game_version: String,
    pub parts: Vec<Part>,
    /// Part indices per stage, in firing order.
    pub stages: Vec<Vec<u32>>,
    /// Propellants made in the lab that this craft's engines and tanks use,
    /// with everything needed to rebuild their tables, so the craft (and any
    /// replay of it) flies the same on every machine.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chemistry: Vec<LabPropellant>,
}

/// Prefix every lab propellant id starts with, so it can never take the
/// place of a built-in pair.
pub const LAB_PREFIX: &str = "lab_";
/// Most lab propellants one craft carries.
pub const MAX_LAB_PROPELLANTS: usize = 4;

/// A fuel and an oxidiser from the lab, as a craft carries them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LabPropellant {
    /// Starts with `lab_`; engines and tanks name it as their propellant.
    pub id: String,
    pub name: String,
    pub fuel: LabSubstance,
    pub oxidiser: LabSubstance,
    /// Oxidiser mass over fuel mass the tanks are filled at.
    pub mixture_ratio: f64,
}

/// One substance as the substance editor stores it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LabSubstance {
    pub id: String,
    pub name: String,
    pub formula: String,
    /// `s`, `l` or `g`.
    pub state: String,
    /// Standard enthalpy of formation, kJ/mol.
    pub dhf_kj_mol: f64,
    /// As stored in the tank, kg/m^3.
    pub density_kg_m3: f64,
    /// Where the numbers come from: a reference, "approximate" or "student".
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// Index of the parent part; `None` only for the root.
    pub parent: Option<u32>,
    /// Attachment point in the parent's frame, m.
    pub attach_m: [f64; 3],
    /// Rotation about x, y and z in the parent's frame, millidegrees.
    #[serde(default)]
    pub rotation_mdeg: [i32; 3],
    pub material: String,
    /// Mirror copies placed around the parent's axis (1 = no symmetry).
    #[serde(default = "one")]
    pub symmetry: u8,
    #[serde(flatten)]
    pub kind: PartKind,
}

fn one() -> u8 {
    1
}

/// What a part is, with the numbers that matter for that kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PartKind {
    Engine {
        /// A pair id from the propellant tables, such as `lox_kerosene`.
        propellant: String,
        mixture_ratio: f64,
        chamber_pressure_pa: f64,
        area_ratio: f64,
        throat_area_m2: f64,
        dry_mass_kg: f64,
    },
    Tank {
        radius_m: f64,
        length_m: f64,
        /// Fraction full at launch, 0 to 1.
        fill: f64,
        propellant: String,
    },
    Decoupler {
        radius_m: f64,
    },
    Fin {
        span_m: f64,
        root_chord_m: f64,
    },
    NoseCone {
        radius_m: f64,
        length_m: f64,
    },
    Payload {
        mass_kg: f64,
        radius_m: f64,
        length_m: f64,
    },
}

impl PartKind {
    fn numbers(&self) -> Vec<f64> {
        match self {
            PartKind::Engine {
                mixture_ratio,
                chamber_pressure_pa,
                area_ratio,
                throat_area_m2,
                dry_mass_kg,
                ..
            } => {
                vec![
                    *mixture_ratio,
                    *chamber_pressure_pa,
                    *area_ratio,
                    *throat_area_m2,
                    *dry_mass_kg,
                ]
            }
            PartKind::Tank {
                radius_m, length_m, ..
            } => vec![*radius_m, *length_m],
            PartKind::Decoupler { radius_m } => vec![*radius_m],
            PartKind::Fin {
                span_m,
                root_chord_m,
            } => vec![*span_m, *root_chord_m],
            PartKind::NoseCone { radius_m, length_m } => vec![*radius_m, *length_m],
            PartKind::Payload {
                mass_kg,
                radius_m,
                length_m,
            } => vec![*mass_kg, *radius_m, *length_m],
        }
    }
}

/// Why a craft file was refused. Each says what to fix.
#[derive(Debug, PartialEq, Eq)]
pub enum CraftError {
    TooLarge(usize),
    Json(String),
    NotACraft,
    TooNew(u32),
    NoParts,
    TooManyParts(usize),
    RootHasParent,
    ParentAfterChild { part: usize },
    UnknownMaterial { part: usize, material: String },
    BadNumber { part: usize },
    BadFill { part: usize },
    BadSymmetry { part: usize },
    StageNamesMissingPart { stage: usize, part: u32 },
    PartInTwoStages { part: u32 },
    BadLabPropellant { id: String },
}

impl core::fmt::Display for CraftError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CraftError::TooLarge(n) => write!(
                f,
                "the file is {n} bytes; a craft can be at most {MAX_BYTES}"
            ),
            CraftError::Json(e) => write!(f, "not valid JSON: {e}"),
            CraftError::NotACraft => write!(f, "not a sandbox craft file"),
            CraftError::TooNew(v) => write!(f, "schema {v} is newer than this build reads"),
            CraftError::NoParts => write!(f, "the craft has no parts"),
            CraftError::TooManyParts(n) => {
                write!(f, "{n} parts; a craft can have at most {MAX_PARTS}")
            }
            CraftError::RootHasParent => {
                write!(f, "the first part must be the root, with no parent")
            }
            CraftError::ParentAfterChild { part } => {
                write!(f, "part {part} names a parent that is not before it")
            }
            CraftError::UnknownMaterial { part, material } => {
                write!(f, "part {part} is made of unknown material {material:?}")
            }
            CraftError::BadNumber { part } => write!(
                f,
                "part {part} has a size or setting that is not a positive number"
            ),
            CraftError::BadFill { part } => {
                write!(f, "part {part}: a tank's fill must be between 0 and 1")
            }
            CraftError::BadSymmetry { part } => write!(f, "part {part}: symmetry must be 1 to 8"),
            CraftError::StageNamesMissingPart { stage, part } => {
                write!(f, "stage {stage} names part {part}, which does not exist")
            }
            CraftError::PartInTwoStages { part } => write!(f, "part {part} is in two stages"),
            CraftError::BadLabPropellant { id } => write!(
                f,
                "lab propellant {id:?} needs an id starting with {LAB_PREFIX:?}, \
                 a positive mixture ratio and density, and no twin"
            ),
        }
    }
}

impl CraftFile {
    /// Reads and checks a craft file.
    pub fn parse(text: &str) -> Result<Self, CraftError> {
        if text.len() > MAX_BYTES {
            return Err(CraftError::TooLarge(text.len()));
        }
        let head: crate::Header =
            serde_json::from_str(text).map_err(|e| CraftError::Json(e.to_string()))?;
        if head.format != FORMAT {
            return Err(CraftError::NotACraft);
        }
        if !can_read(FileKind::Craft, head.schema) {
            return Err(CraftError::TooNew(head.schema));
        }
        let craft: CraftFile =
            serde_json::from_str(text).map_err(|e| CraftError::Json(e.to_string()))?;
        craft.check()?;
        Ok(craft)
    }

    /// The rules every craft follows.
    pub fn check(&self) -> Result<(), CraftError> {
        if self.parts.is_empty() {
            return Err(CraftError::NoParts);
        }
        if self.parts.len() > MAX_PARTS {
            return Err(CraftError::TooManyParts(self.parts.len()));
        }
        for (i, p) in self.parts.iter().enumerate() {
            match (i, p.parent) {
                (0, Some(_)) => return Err(CraftError::RootHasParent),
                (0, None) => {}
                (_, None) => return Err(CraftError::ParentAfterChild { part: i }),
                (_, Some(parent)) if parent as usize >= i => {
                    return Err(CraftError::ParentAfterChild { part: i });
                }
                _ => {}
            }
            if !MATERIALS.contains(&p.material.as_str()) {
                return Err(CraftError::UnknownMaterial {
                    part: i,
                    material: p.material.clone(),
                });
            }
            if !(1..=8).contains(&p.symmetry) {
                return Err(CraftError::BadSymmetry { part: i });
            }
            if !p.attach_m.iter().all(|v| v.is_finite())
                || !p.kind.numbers().iter().all(|v| v.is_finite() && *v > 0.0)
            {
                return Err(CraftError::BadNumber { part: i });
            }
            if let PartKind::Tank { fill, .. } = p.kind
                && !(0.0..=1.0).contains(&fill)
            {
                return Err(CraftError::BadFill { part: i });
            }
        }
        if self.chemistry.len() > MAX_LAB_PROPELLANTS {
            return Err(CraftError::BadLabPropellant {
                id: self.chemistry[MAX_LAB_PROPELLANTS].id.clone(),
            });
        }
        for (i, c) in self.chemistry.iter().enumerate() {
            let good = |x: f64| x.is_finite() && x > 0.0;
            let substance = |s: &LabSubstance| {
                good(s.density_kg_m3)
                    && s.dhf_kj_mol.is_finite()
                    && ["s", "l", "g"].contains(&s.state.as_str())
            };
            if !c.id.starts_with(LAB_PREFIX)
                || c.id.len() > 64
                || !good(c.mixture_ratio)
                || !substance(&c.fuel)
                || !substance(&c.oxidiser)
                || self.chemistry[..i].iter().any(|o| o.id == c.id)
            {
                return Err(CraftError::BadLabPropellant { id: c.id.clone() });
            }
        }
        let mut seen = vec![false; self.parts.len()];
        for (s, stage) in self.stages.iter().enumerate() {
            for &part in stage {
                let Some(flag) = seen.get_mut(part as usize) else {
                    return Err(CraftError::StageNamesMissingPart { stage: s, part });
                };
                if *flag {
                    return Err(CraftError::PartInTwoStages { part });
                }
                *flag = true;
            }
        }
        Ok(())
    }

    /// Compact JSON, as saved.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Hash of the craft's design (not its name or description), for replays
    /// and for spotting identical designs in a class.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        let design = (&self.parts, &self.stages);
        let mut h = StateHasher::default();
        h.bytes(
            serde_json::to_string(&design)
                .unwrap_or_default()
                .as_bytes(),
        );
        // Crafts without lab chemistry keep the hash they always had.
        if !self.chemistry.is_empty() {
            h.bytes(
                serde_json::to_string(&self.chemistry)
                    .unwrap_or_default()
                    .as_bytes(),
            );
        }
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_ROCKET: &str = include_str!("../../../assets/crafts/test_rocket.json");

    fn rocket() -> CraftFile {
        CraftFile::parse(TEST_ROCKET).expect("the test rocket parses")
    }

    #[test]
    fn the_test_rocket_parses_and_round_trips() {
        let c = rocket();
        assert_eq!(c.parts.len(), 13);
        let again = CraftFile::parse(&c.to_json()).unwrap();
        assert_eq!(again, c);
        assert_eq!(again.content_hash(), c.content_hash());
    }

    #[test]
    fn renaming_does_not_change_the_design_hash() {
        let mut c = rocket();
        let h = c.content_hash();
        c.name = "Another name".into();
        assert_eq!(c.content_hash(), h);
        c.parts[1].attach_m[1] += 0.5;
        assert_ne!(c.content_hash(), h);
    }

    #[test]
    fn a_1000_part_craft_fits_in_200_kb() {
        let mut c = rocket();
        let fin = c.parts[2].clone();
        while c.parts.len() < MAX_PARTS {
            c.parts.push(fin.clone());
        }
        let text = c.to_json();
        assert!(text.len() < MAX_BYTES, "{} bytes", text.len());
        assert!(CraftFile::parse(&text).is_ok());
    }

    #[test]
    fn refuses_what_it_should() {
        let edit = |f: &dyn Fn(&mut CraftFile)| {
            let mut c = rocket();
            f(&mut c);
            CraftFile::parse(&c.to_json()).unwrap_err()
        };
        assert_eq!(
            edit(&|c| c.parts[0].parent = Some(0)),
            CraftError::RootHasParent
        );
        assert_eq!(
            edit(&|c| c.parts[3].parent = Some(5)),
            CraftError::ParentAfterChild { part: 3 }
        );
        assert_eq!(
            edit(&|c| c.parts[1].material = "cheese".into()),
            CraftError::UnknownMaterial {
                part: 1,
                material: "cheese".into()
            }
        );
        assert_eq!(
            edit(&|c| c.parts[1].symmetry = 0),
            CraftError::BadSymmetry { part: 1 }
        );
        assert_eq!(
            edit(&|c| c.stages[0].push(99)),
            CraftError::StageNamesMissingPart { stage: 0, part: 99 }
        );
        assert_eq!(
            edit(&|c| {
                let p = c.stages[0][0];
                c.stages[1].push(p);
            }),
            CraftError::PartInTwoStages { part: 0 }
        );
        assert_eq!(edit(&|c| c.parts.clear()), CraftError::NoParts);
        let bad_fill = edit(&|c| {
            if let PartKind::Tank { fill, .. } = &mut c.parts[1].kind {
                *fill = 1.5;
            }
        });
        assert_eq!(bad_fill, CraftError::BadFill { part: 1 });
        // A negative size: serde writes it, the check refuses it.
        let neg = edit(&|c| {
            if let PartKind::Tank { radius_m, .. } = &mut c.parts[1].kind {
                *radius_m = -1.0;
            }
        });
        assert_eq!(neg, CraftError::BadNumber { part: 1 });
    }

    #[test]
    fn refuses_other_files_newer_schemas_and_big_files() {
        assert_eq!(
            CraftFile::parse(&TEST_ROCKET.replace("sandbox-craft", "sandbox-replay")),
            Err(CraftError::NotACraft)
        );
        assert_eq!(
            CraftFile::parse(&TEST_ROCKET.replace("\"schema\": 1", "\"schema\": 2")),
            Err(CraftError::TooNew(2))
        );
        let huge = format!("{}{}", TEST_ROCKET, " ".repeat(MAX_BYTES));
        assert!(matches!(
            CraftFile::parse(&huge),
            Err(CraftError::TooLarge(_))
        ));
    }
}
