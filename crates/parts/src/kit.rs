//! The starter kit: twelve parts, all 2.5 m across, and the three template
//! rockets built from them. Names are generic on purpose: no real engine or
//! company is named.

use sandbox_formats::craft::{CraftFile, FORMAT, LabPropellant, Part, PartKind, SCHEMA};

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

/// Which starter-kit part a craft part is, if it is one. What the builder
/// lets a player change is ignored: the material, a tank's propellant and
/// fill, and an engine's nozzle area ratio. Anything else changed makes it
/// a part the kit does not have.
#[must_use]
pub fn kit_id_of(part: &sandbox_formats::craft::Part) -> Option<&'static str> {
    let same = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(1.0);
    starter_kit().into_iter().find_map(|k| {
        let hit = match (&k.kind, &part.kind) {
            (
                PartKind::Engine {
                    propellant: p1,
                    mixture_ratio: m1,
                    chamber_pressure_pa: c1,
                    throat_area_m2: t1,
                    dry_mass_kg: d1,
                    ..
                },
                PartKind::Engine {
                    propellant: p2,
                    mixture_ratio: m2,
                    chamber_pressure_pa: c2,
                    throat_area_m2: t2,
                    dry_mass_kg: d2,
                    ..
                },
            ) => p1 == p2 && same(*m1, *m2) && same(*c1, *c2) && same(*t1, *t2) && same(*d1, *d2),
            (
                PartKind::Tank {
                    radius_m: r1,
                    length_m: l1,
                    ..
                },
                PartKind::Tank {
                    radius_m: r2,
                    length_m: l2,
                    ..
                },
            ) => same(*r1, *r2) && same(*l1, *l2),
            (PartKind::Decoupler { radius_m: r1 }, PartKind::Decoupler { radius_m: r2 }) => {
                same(*r1, *r2)
            }
            (
                PartKind::Fin {
                    span_m: s1,
                    root_chord_m: c1,
                },
                PartKind::Fin {
                    span_m: s2,
                    root_chord_m: c2,
                },
            ) => same(*s1, *s2) && same(*c1, *c2),
            (
                PartKind::NoseCone {
                    radius_m: r1,
                    length_m: l1,
                },
                PartKind::NoseCone {
                    radius_m: r2,
                    length_m: l2,
                },
            ) => same(*r1, *r2) && same(*l1, *l2),
            (
                PartKind::Payload {
                    mass_kg: m1,
                    radius_m: r1,
                    length_m: l1,
                },
                PartKind::Payload {
                    mass_kg: m2,
                    radius_m: r2,
                    length_m: l2,
                },
            ) => same(*m1, *m2) && same(*r1, *r2) && same(*l1, *l2),
            _ => false,
        };
        hit.then_some(k.id)
    })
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
            chemistry: Vec::new(),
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

/// One row of the builder's stack, listed from the bottom up. Everything
/// the builder can change about a kit part is here.
#[derive(Clone, Debug, PartialEq)]
pub struct StackItem {
    /// A starter-kit part id. Fins are not rows: they belong to a tank.
    pub id: String,
    pub material: String,
    /// The propellant a tank holds or an engine burns: a built-in pair or a
    /// lab propellant (`lab_...`); `None` keeps the kit's.
    pub propellant: Option<String>,
    /// A tank's fill at launch, 0 to 1.
    pub fill: f64,
    /// An engine's nozzle area ratio; `None` keeps the kit's.
    pub area_ratio: Option<f64>,
    /// Fins round this tank (0 for none), and how far above the tank's
    /// bottom their root starts, m (negative hangs below it).
    pub fins: u8,
    pub fin_height_m: f64,
}

impl StackItem {
    /// A kit part as the kit has it.
    ///
    /// # Errors
    /// If there is no such part, or it is a fin.
    pub fn of(id: &str) -> Result<Self, String> {
        let k = kit_part(id).ok_or_else(|| format!("there is no part {id}"))?;
        if matches!(k.kind, PartKind::Fin { .. }) {
            return Err("fins go on a tank, not in the stack".into());
        }
        Ok(StackItem {
            id: id.into(),
            material: k.material.into(),
            propellant: None,
            fill: 1.0,
            area_ratio: None,
            fins: 0,
            fin_height_m: 0.0,
        })
    }
}

/// Most fins one tank can carry.
pub const MAX_FINS: u8 = 8;

/// Builds a craft from a stack. Stages follow the stack: the bottom
/// engines fire first, and each decoupler fires with the engines above it.
///
/// # Errors
/// An unknown part or material, fins on something other than a tank, or a
/// stack that is empty or has no engine at the bottom stage.
pub fn stack_craft(name: &str, items: &[StackItem]) -> Result<CraftFile, String> {
    stack_craft_with(name, items, &[])
}

/// [`stack_craft`] with the lab propellants the player has made. The craft
/// carries the ones its rows use, so it flies without the lab.
///
/// # Errors
/// As [`stack_craft`], and a row naming a propellant that is neither built
/// in nor one of `chemistry`.
pub fn stack_craft_with(
    name: &str,
    items: &[StackItem],
    chemistry: &[LabPropellant],
) -> Result<CraftFile, String> {
    // The mixture an engine burns a propellant at: the ratio its tanks are
    // filled at.
    let mixture = |pair: &str| {
        crate::materials::propellant(pair)
            .map(|p| p.mixture_ratio)
            .or_else(|| {
                chemistry
                    .iter()
                    .find(|c| c.id == pair)
                    .map(|c| c.mixture_ratio)
            })
            .ok_or_else(|| format!("there is no propellant {pair}"))
    };
    let mut used: Vec<LabPropellant> = Vec::new();
    for item in items {
        if let Some(p) = &item.propellant {
            mixture(p)?;
            if let Some(c) = chemistry.iter().find(|c| &c.id == p)
                && !used.iter().any(|u| u.id == c.id)
            {
                used.push(c.clone());
            }
        }
    }
    if items.is_empty() {
        return Err("the stack is empty".into());
    }
    let mut s = Stack::new();
    let mut stages: Vec<Vec<u32>> = vec![Vec::new()];
    let mut fins = Vec::new();
    for item in items {
        let k = kit_part(&item.id).ok_or_else(|| format!("there is no part {}", item.id))?;
        if matches!(k.kind, PartKind::Fin { .. }) {
            return Err("fins go on a tank, not in the stack".into());
        }
        if crate::materials::material(&item.material).is_none() {
            return Err(format!("there is no material {}", item.material));
        }
        if !(0.0..=1.0).contains(&item.fill) {
            return Err("a tank's fill is between 0 and 1".into());
        }
        let i = s.up(&item.id, |kind| match kind {
            PartKind::Tank {
                propellant, fill, ..
            } => {
                if let Some(p) = &item.propellant {
                    p.clone_into(propellant);
                }
                *fill = item.fill;
            }
            PartKind::Engine {
                area_ratio,
                propellant,
                mixture_ratio,
                ..
            } => {
                if let Some(e) = item.area_ratio {
                    *area_ratio = e;
                }
                if let Some(p) = &item.propellant
                    && let Ok(of) = mixture(p)
                {
                    p.clone_into(propellant);
                    *mixture_ratio = of;
                }
            }
            _ => {}
        });
        item.material.clone_into(&mut s.parts[i as usize].material);
        match k.kind {
            PartKind::Engine { .. } => stages.last_mut().map_or((), |st| st.push(i)),
            PartKind::Decoupler { .. } => stages.push(vec![i]),
            _ => {}
        }
        if item.fins > 0 {
            if !matches!(k.kind, PartKind::Tank { .. }) {
                return Err("fins go on a tank".into());
            }
            if item.fins > MAX_FINS {
                return Err(format!("a tank takes at most {MAX_FINS} fins"));
            }
            fins.push((i, item.fins, item.fin_height_m));
        }
    }
    if stages[0].is_empty() {
        return Err("the bottom stage needs an engine".into());
    }
    for (on, count, height) in fins {
        s.fins(on, count, height);
    }
    let mut craft = s.craft(name, "", stages);
    craft.chemistry = used;
    Ok(craft)
}

/// The stack each template is built from, for the builder to edit.
#[must_use]
pub fn template_stack(id: &str) -> Option<Vec<StackItem>> {
    let item = |id: &str| StackItem::of(id).unwrap_or_else(|e| panic!("{e}"));
    let with = |id: &str, edit: &dyn Fn(&mut StackItem)| {
        let mut i = item(id);
        edit(&mut i);
        i
    };
    match id {
        "sounding_rocket" => Some(vec![
            with("upper_kerolox", &|i| i.area_ratio = Some(10.0)),
            with("tank_medium", &|i| {
                i.fill = 0.15;
                i.fins = 6;
                i.fin_height_m = -2.0;
            }),
            item("probe_core"),
            item("nose_cone"),
        ]),
        "kerosene_orbiter" | "hydrogen_orbiter" => {
            let h = id == "hydrogen_orbiter";
            Some(vec![
                item(if h {
                    "booster_methalox"
                } else {
                    "booster_kerolox"
                }),
                with("tank_long", &|i| {
                    i.fins = 4;
                    if h {
                        i.propellant = Some("lox_methane".into());
                    }
                }),
                item("decoupler"),
                item(if h { "upper_hydrolox" } else { "upper_kerolox" }),
                with(if h { "tank_medium" } else { "tank_short" }, &|i| {
                    if h {
                        i.propellant = Some("lox_lh2".into());
                    }
                }),
                item("probe_core"),
                item("nose_cone"),
            ])
        }
        _ => None,
    }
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

#[cfg(test)]
mod stack_tests {
    use super::*;

    #[test]
    fn template_stacks_rebuild_the_templates_exactly() {
        for (id, craft) in templates() {
            let items = template_stack(id).expect("stack");
            let mut built = stack_craft(&craft.name, &items).expect("builds");
            built.description.clone_from(&craft.description);
            assert_eq!(built, craft, "{id}");
        }
    }

    #[test]
    fn bad_stacks_are_refused() {
        assert!(stack_craft("x", &[]).is_err());
        let tank = StackItem::of("tank_short").expect("tank");
        assert!(stack_craft("x", std::slice::from_ref(&tank)).is_err());
        assert!(StackItem::of("fin").is_err());
        let mut engine = StackItem::of("booster_kerolox").expect("engine");
        engine.fins = 4;
        assert!(stack_craft("x", &[engine, tank]).is_err());
    }

    #[test]
    fn every_template_part_is_a_kit_part() {
        for (_, craft) in templates() {
            for p in &craft.parts {
                assert!(kit_id_of(p).is_some(), "{p:?}");
            }
        }
        let mut odd = templates()[0].1.parts[0].clone();
        if let PartKind::Engine { dry_mass_kg, .. } = &mut odd.kind {
            *dry_mass_kg = 1.0;
        }
        assert_eq!(kit_id_of(&odd), None);
    }

    #[test]
    fn a_stack_can_burn_a_lab_propellant() {
        let lab = crate::lab::tests::ethanol_lox();
        let mut items = template_stack("kerosene_orbiter").expect("template");
        for it in &mut items {
            let k = kit_part(&it.id).expect("kit part");
            if matches!(k.kind, PartKind::Tank { .. } | PartKind::Engine { .. }) {
                it.propellant = Some(lab.id.clone());
            }
        }
        assert!(stack_craft("x", &items).is_err(), "unknown without the lab");
        let craft = stack_craft_with("x", &items, std::slice::from_ref(&lab)).expect("builds");
        assert_eq!(craft.chemistry, vec![lab.clone()]);
        craft.check().expect("a valid craft");
        let engine = craft
            .parts
            .iter()
            .find_map(|p| match &p.kind {
                PartKind::Engine {
                    propellant,
                    mixture_ratio,
                    ..
                } => Some((propellant.clone(), *mixture_ratio)),
                _ => None,
            })
            .expect("an engine");
        assert_eq!(engine, (lab.id.clone(), lab.mixture_ratio));
        let tables = sandbox_chem::Tables::builtin().expect("tables");
        let a = crate::assemble(&craft, &tables).expect("assembles");
        assert!(a.vehicle.bodies.iter().any(|b| b.engine.is_some()));
        // Unused lab propellants stay out of the craft.
        let plain = template_stack("kerosene_orbiter").expect("template");
        let craft = stack_craft_with("x", &plain, std::slice::from_ref(&lab)).expect("builds");
        assert!(craft.chemistry.is_empty());
    }
}
