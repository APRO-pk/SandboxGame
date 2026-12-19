//! The starter kit: twelve parts, all 2.5 m across, and the three template
//! rockets built from them. Names are generic on purpose: no real engine or
//! company is named.

use sandbox_formats::craft::{CraftFile, FORMAT, Part, PartKind, SCHEMA};

/// Diameter of every starter-kit part: 2.5 m.
pub const KIT_RADIUS_M: f64 = 1.25;

/// One entry in the builder's parts list.
#[derive(Clone, Debug, PartialEq)]
pub struct KitPart {
    pub id: &'static str,
    pub name: &'static str,
    /// One line for the inspector.
    pub about: &'static str,
    pub material: &'static str,
    pub kind: PartKind,
}

impl KitPart {
    /// Height along the craft's axis, m (engines use their nozzle estimate).
    #[must_use]
    pub fn height_m(&self) -> f64 {
        match &self.kind {
            PartKind::Engine {
                throat_area_m2,
                area_ratio,
                ..
            } => 1.0 + 3.0 * (throat_area_m2 * area_ratio / core::f64::consts::PI).sqrt(),
            PartKind::Tank { length_m, .. }
            | PartKind::NoseCone { length_m, .. }
            | PartKind::Payload { length_m, .. } => *length_m,
            PartKind::Decoupler { .. } => 0.4,
            PartKind::Fin { root_chord_m, .. } => *root_chord_m,
        }
    }
}

fn engine(pair: &str, of: f64, pc_mpa: f64, eps: f64, throat: f64, dry: f64) -> PartKind {
    PartKind::Engine {
        propellant: pair.into(),
        mixture_ratio: of,
        chamber_pressure_pa: pc_mpa * 1e6,
        area_ratio: eps,
        throat_area_m2: throat,
        dry_mass_kg: dry,
    }
}

fn tank(length: f64, pair: &str) -> PartKind {
    PartKind::Tank {
        radius_m: KIT_RADIUS_M,
        length_m: length,
        fill: 1.0,
        propellant: pair.into(),
    }
}

/// The twelve starter parts, in the order the builder lists them.
#[must_use]
pub fn starter_kit() -> Vec<KitPart> {
    vec![
        KitPart {
            id: "booster_kerolox",
            name: "Kerosene booster engine",
            about: "Strong at sea level. Burns kerosene with liquid oxygen.",
            material: "steel",
            kind: engine("lox_kerosene", 2.6, 10.0, 16.0, 0.12, 1_800.0),
        },
        KitPart {
            id: "booster_methalox",
            name: "Methane booster engine",
            about: "High pressure, a little more efficient than kerosene.",
            material: "steel",
            kind: engine("lox_methane", 3.5, 15.0, 20.0, 0.08, 1_500.0),
        },
        KitPart {
            id: "upper_kerolox",
            name: "Kerosene vacuum engine",
            about: "A wide nozzle for thin air: weak at sea level, strong in space.",
            material: "titanium",
            kind: engine("lox_kerosene", 2.6, 7.0, 100.0, 0.03, 600.0),
        },
        KitPart {
            id: "upper_hydrolox",
            name: "Hydrogen vacuum engine",
            about: "The most efficient in the kit, but hydrogen needs big tanks.",
            material: "titanium",
            kind: engine("lox_lh2", 5.5, 6.0, 80.0, 0.02, 450.0),
        },
        KitPart {
            id: "small_hypergolic",
            name: "Small hypergolic engine",
            about: "Lights on contact with no igniter. For small final pushes.",
            material: "steel",
            kind: engine("n2o4_hydrazine", 1.3, 2.0, 50.0, 0.003, 60.0),
        },
        KitPart {
            id: "tank_short",
            name: "Short tank",
            about: "4 m long.",
            material: "aluminium",
            kind: tank(4.0, "lox_kerosene"),
        },
        KitPart {
            id: "tank_medium",
            name: "Medium tank",
            about: "8 m long.",
            material: "aluminium",
            kind: tank(8.0, "lox_kerosene"),
        },
        KitPart {
            id: "tank_long",
            name: "Long tank",
            about: "16 m long.",
            material: "aluminium",
            kind: tank(16.0, "lox_kerosene"),
        },
        KitPart {
            id: "decoupler",
            name: "Decoupler",
            about: "Splits the rocket in two when its stage fires.",
            material: "aluminium",
            kind: PartKind::Decoupler {
                radius_m: KIT_RADIUS_M,
            },
        },
        KitPart {
            id: "fin",
            name: "Fin",
            about: "Moves the centre of pressure back so the nose points into the wind.",
            material: "aluminium",
            kind: PartKind::Fin {
                span_m: 2.0,
                root_chord_m: 2.5,
            },
        },
        KitPart {
            id: "nose_cone",
            name: "Nose cone",
            about: "Cuts drag by about half.",
            material: "aluminium",
            kind: PartKind::NoseCone {
                radius_m: KIT_RADIUS_M,
                length_m: 3.0,
            },
        },
        KitPart {
            id: "probe_core",
            name: "Probe core",
            about: "The rocket's brain and payload: 500 kg. Every craft needs one.",
            material: "aluminium",
            kind: PartKind::Payload {
                mass_kg: 500.0,
                radius_m: KIT_RADIUS_M,
                length_m: 1.5,
            },
        },
    ]
}

/// A kit part by id.
#[must_use]
pub fn kit_part(id: &str) -> Option<KitPart> {
    starter_kit().into_iter().find(|p| p.id == id)
}

/// Stacks kit parts from the bottom up and records their stages.
struct Stack {
    parts: Vec<Part>,
    /// Top of the last stacked part, measured from the root's bottom, m.
    top: f64,
    /// Centre height of each part, same measure.
    centre: Vec<f64>,
}

impl Stack {
    fn new() -> Self {
        Stack {
            parts: Vec::new(),
            top: 0.0,
            centre: Vec::new(),
        }
    }

    /// Puts a part on top of the stack and returns its index.
    fn up(&mut self, id: &str, edit: impl FnOnce(&mut PartKind)) -> u32 {
        let k = kit_part(id).unwrap_or_else(|| panic!("no kit part {id}"));
        let mut kind = k.kind.clone();
        edit(&mut kind);
        let h = KitPart {
            kind: kind.clone(),
            ..k.clone()
        }
        .height_m();
        let c = self.top + h * 0.5;
        let index = self.parts.len();
        let (parent, attach_y) = match index {
            0 => (None, c),
            _ => (Some(index as u32 - 1), c - self.centre[index - 1]),
        };
        self.parts.push(Part {
            parent,
            attach_m: [0.0, attach_y, 0.0],
            rotation_mdeg: [0; 3],
            material: k.material.into(),
            symmetry: 1,
            kind,
        });
        self.centre.push(c);
        self.top += h;
        index as u32
    }

    /// Fins on part `on`, `count` round it, their root's lower end
    /// `height_m` above that part's bottom (negative hangs below it).
    fn fins(&mut self, on: u32, count: u8, height_m: f64) -> u32 {
        let k = kit_part("fin").unwrap_or_else(|| panic!("no fin"));
        let PartKind::Fin {
            span_m,
            root_chord_m,
        } = k.kind
        else {
            panic!("fin is a fin");
        };
        let on_part = &self.parts[on as usize];
        let r = match on_part.kind {
            PartKind::Tank { radius_m, .. } => radius_m,
            _ => KIT_RADIUS_M,
        };
        let half = match on_part.kind {
            PartKind::Tank { length_m, .. } => length_m * 0.5,
            _ => 0.0,
        };
        let index = self.parts.len() as u32;
        self.parts.push(Part {
            parent: Some(on),
            attach_m: [r + span_m * 0.5, -half + height_m + root_chord_m * 0.5, 0.0],
            rotation_mdeg: [0; 3],
            material: k.material.into(),
            symmetry: count,
            kind: k.kind,
        });
        self.centre.push(0.0);
        index
    }

    fn craft(self, name: &str, about: &str, stages: Vec<Vec<u32>>) -> CraftFile {
        CraftFile {
            format: FORMAT.into(),
            schema: SCHEMA,
            name: name.into(),
            description: about.into(),
            game_version: env!("CARGO_PKG_VERSION").into(),
            parts: self.parts,
            stages,
        }
    }
}

fn set_tank(pair: &'static str) -> impl FnOnce(&mut PartKind) {
    move |k| {
        if let PartKind::Tank { propellant, .. } = k {
            *propellant = pair.into();
        }
    }
}

fn keep(_: &mut PartKind) {}

/// One stage, a kerosene engine, fins and a nose: it flies straight up out
/// of the air and falls back.
#[must_use]
pub fn sounding_rocket() -> CraftFile {
    let mut s = Stack::new();
    let e = s.up("upper_kerolox", |k| {
        // A sea-level nozzle on the vacuum engine's chamber.
        if let PartKind::Engine { area_ratio, .. } = k {
            *area_ratio = 10.0;
        }
    });
    // 15 % full: straight up, that peaks near 200 km. A full tank would
    // climb past 1,000 km and break up on the way back into the air.
    let t = s.up("tank_medium", |k| {
        if let PartKind::Tank { fill, .. } = k {
            *fill = 0.15;
        }
    });
    s.up("probe_core", keep);
    s.up("nose_cone", keep);
    // Fins hang down beside the engine, as far back as they can go.
    s.fins(t, 6, -2.0);
    s.craft(
        "Sounding rocket",
        "One stage and six fins, straight up: past 100 km and back down.",
        vec![vec![e]],
    )
}

/// Two kerosene stages: the classic way to orbit.
#[must_use]
pub fn kerosene_orbiter() -> CraftFile {
    let mut s = Stack::new();
    let e1 = s.up("booster_kerolox", keep);
    let t1 = s.up("tank_long", keep);
    let d = s.up("decoupler", keep);
    let e2 = s.up("upper_kerolox", keep);
    s.up("tank_short", keep);
    s.up("probe_core", keep);
    s.up("nose_cone", keep);
    s.fins(t1, 4, 0.0);
    s.craft(
        "Kerosene orbiter",
        "Two kerosene stages and a 500 kg probe: reaches a 300 km orbit.",
        vec![vec![e1], vec![d, e2]],
    )
}

/// A methane first stage and a hydrogen upper stage.
#[must_use]
pub fn hydrogen_orbiter() -> CraftFile {
    let mut s = Stack::new();
    let e1 = s.up("booster_methalox", keep);
    let t1 = s.up("tank_long", set_tank("lox_methane"));
    let d = s.up("decoupler", keep);
    let e2 = s.up("upper_hydrolox", keep);
    s.up("tank_medium", set_tank("lox_lh2"));
    s.up("probe_core", keep);
    s.up("nose_cone", keep);
    s.fins(t1, 4, 0.0);
    s.craft(
        "Hydrogen orbiter",
        "Methane below, hydrogen above: less propellant mass for the same orbit.",
        vec![vec![e1], vec![d, e2]],
    )
}

/// The three templates, in the order the builder offers them.
#[must_use]
pub fn templates() -> Vec<(&'static str, CraftFile)> {
    vec![
        ("sounding_rocket", sounding_rocket()),
        ("kerosene_orbiter", kerosene_orbiter()),
        ("hydrogen_orbiter", hydrogen_orbiter()),
    ]
}
