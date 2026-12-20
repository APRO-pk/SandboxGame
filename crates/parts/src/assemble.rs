//! Turning a craft file into simulation bodies.
//!
//! Each part becomes one body per copy. A part with symmetry `n` is placed
//! `n` times around its parent's axis; a part on a mirrored parent is copied
//! onto every copy of that parent. Positions come from following the attach
//! points down the tree from the root.
//!
//! What the file does not say, the materials and simple shapes fill in:
//! - Walls are `max(2 mm, 0.3 % of the radius)` thick. A tank weighs twice
//!   its shell (domes, insulation, baffles) and is kept at 3 bar, which
//!   adds `p * pi * r^2` to what it carries in compression and
//!   `p * pi * r^3 / 2` in bending: the pressure holds the thin wall out,
//!   as on real rockets.
//! - A wall carries `stress * wall area` in compression and
//!   `stress * pi * r^2 * t` in bending, where the stress is the lower of
//!   the metal's yield and the thin-wall buckling stress
//!   `gamma * 0.605 * E * t / r`, with NASA SP-8007's knockdown
//!   `gamma = 1 - 0.901 * (1 - exp(-sqrt(r / t) / 16))` for real,
//!   imperfect shells.
//! - Engines take their mass flow and thrust from the propellant tables:
//!   `mdot = Pc * At / c*`, `F_vac = mdot * Isp_vac * g0`, exit area
//!   `At * area_ratio`. Their thrust structure is built for six times full
//!   thrust; an engine mounted under a wider part also gets a skirt of that
//!   part's width (the interstage), which carries the stack above.

use crate::materials::{Material, material};
use sandbox_chem::{ChemError, STANDARD_GRAVITY, Tables};
use sandbox_core::det_math;
use sandbox_core::vehicle::{Body, BodyKind, EngineSpec, Vehicle, VehicleError};
use sandbox_formats::craft::{CraftFile, PartKind};

/// Largest nozzle swing for steering: 5 degrees.
pub const GIMBAL_RAD: f64 = 5.0 * core::f64::consts::PI / 180.0;
/// Tanks are filled to 95 % of their volume; the rest is gas space.
pub const ULLAGE: f64 = 0.95;
const MIN_WALL_M: f64 = 0.002;
const WALL_PER_RADIUS: f64 = 0.003;
/// Domes, insulation, baffles and fittings double a tank shell's mass.
const TANK_MASS_FACTOR: f64 = 2.0;
/// Tanks are kept pressurised, which stiffens their walls, Pa (3 bar).
pub const TANK_PRESSURE_PA: f64 = 300_000.0;
const DECOUPLER_LENGTH_M: f64 = 0.4;
const DECOUPLER_WALL_M: f64 = 0.008;
const DECOUPLER_MECHANISM_KG: f64 = 50.0;
const FIN_THICKNESS_M: f64 = 0.012;
/// Normal-force weights (the `side_area_m2` each body reports), after
/// Barrowman's method for small angles of attack: a nose cone gives
/// `2 * pi * r^2`; a body tube gives little, so it counts a fifth of its side
/// area as crossflow; a kit fin set of four gives about 1.4 times each fin's
/// planform.
const FIN_LIFT_FACTOR: f64 = 1.4;
const TUBE_LIFT_FACTOR: f64 = 0.2;
const PAYLOAD_WALL_M: f64 = 0.005;
/// Engines cost more than their metal: one unit per 100 N of thrust.
const ENGINE_COST_PER_N: f64 = 0.01;

/// The craft as bodies, and which file part each body came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Assembly {
    pub vehicle: Vehicle,
    /// For each body, the index of the part in the craft file.
    pub part_of: Vec<usize>,
}

impl Assembly {
    /// Total build cost in game units.
    #[must_use]
    pub fn cost(&self) -> f64 {
        self.vehicle.bodies.iter().map(|b| b.cost).sum()
    }
}

/// Why a craft could not be turned into bodies.
#[derive(Clone, Debug, PartialEq)]
pub enum AssembleError {
    Engine { part: usize, error: ChemError },
    UnknownMaterial { part: usize },
    UnknownPropellant { part: usize },
    LabPropellant(String),
    Vehicle(VehicleError),
}

impl core::fmt::Display for AssembleError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AssembleError::Engine { part, error } => {
                let why = match error {
                    ChemError::UnknownPair(p) => format!("no propellant tables for {p:?}"),
                    ChemError::OutOfRange(what) => format!("its {what} is outside the tables"),
                    ChemError::Malformed(e) => e.clone(),
                };
                write!(f, "engine (part {part}): {why}")
            }
            AssembleError::UnknownMaterial { part } => write!(f, "part {part}: unknown material"),
            AssembleError::UnknownPropellant { part } => {
                write!(
                    f,
                    "part {part}: the tank's propellant is not one the game knows"
                )
            }
            AssembleError::LabPropellant(why) => write!(f, "lab propellant {why}"),
            AssembleError::Vehicle(e) => e.fmt(f),
        }
    }
}

/// The wall thickness for a radius, m.
#[must_use]
pub fn wall_m(radius_m: f64) -> f64 {
    (radius_m * WALL_PER_RADIUS).max(MIN_WALL_M)
}

/// Rotates `v` about the y axis by `angle` radians.
fn rotate_y(v: [f64; 3], angle: f64) -> [f64; 3] {
    if angle == 0.0 {
        return v;
    }
    let (s, c) = (det_math::sin(angle), det_math::cos(angle));
    [c * v[0] + s * v[2], v[1], -s * v[0] + c * v[2]]
}

/// One copy of a part, before its physics numbers are filled in.
struct Placed {
    part: usize,
    parent_body: Option<usize>,
    position_m: [f64; 3],
    angle: f64,
}

/// Places every copy of every part, parents first.
fn place(craft: &CraftFile) -> (Vec<Placed>, Vec<Vec<usize>>) {
    let mut placed: Vec<Placed> = Vec::new();
    let mut bodies_of: Vec<Vec<usize>> = Vec::with_capacity(craft.parts.len());
    for (i, p) in craft.parts.iter().enumerate() {
        let n = usize::from(p.symmetry.max(1));
        let parents: Vec<Option<usize>> = match p.parent {
            None => vec![None],
            Some(q) => bodies_of[q as usize].iter().map(|&b| Some(b)).collect(),
        };
        let mut mine = Vec::with_capacity(parents.len() * n);
        for parent in parents {
            let (base, base_angle) = parent
                .map(|b| (placed[b].position_m, placed[b].angle))
                .unwrap_or(([0.0; 3], 0.0));
            for k in 0..n {
                let angle = base_angle + 2.0 * core::f64::consts::PI * k as f64 / n as f64;
                let off = rotate_y(p.attach_m, angle);
                mine.push(placed.len());
                placed.push(Placed {
                    part: i,
                    parent_body: parent,
                    position_m: [base[0] + off[0], base[1] + off[1], base[2] + off[2]],
                    angle,
                });
            }
        }
        bodies_of.push(mine);
    }
    (placed, bodies_of)
}

/// The stress a thin round wall fails at: yield, or buckling if lower, Pa.
#[must_use]
pub fn wall_stress_pa(m: &Material, radius: f64, t: f64) -> f64 {
    let gamma = 1.0 - 0.901 * (1.0 - det_math::exp(-(radius / t).sqrt() / 16.0));
    let buckling = gamma * 0.605 * m.youngs_pa * t / radius;
    m.yield_pa.min(buckling)
}

/// Compression and bending a thin round wall carries, N and N m.
fn shell(m: &Material, radius: f64, t: f64) -> (f64, f64) {
    let pi = core::f64::consts::PI;
    let s = wall_stress_pa(m, radius, t);
    (s * 2.0 * pi * radius * t, s * pi * radius * radius * t)
}

/// Builds the bodies for a craft.
///
/// # Errors
/// An engine outside the propellant tables, an unknown material or tank
/// propellant, or a craft the vehicle model refuses (nothing to steer).
pub fn assemble(craft: &CraftFile, tables: &Tables) -> Result<Assembly, AssembleError> {
    let tables = &*crate::lab::tables_for(craft, tables).map_err(AssembleError::LabPropellant)?;
    let pi = core::f64::consts::PI;
    let (placed, bodies_of) = place(craft);
    let mut bodies = Vec::with_capacity(placed.len());
    for pl in &placed {
        let i = pl.part;
        let p = &craft.parts[i];
        let m = material(&p.material).ok_or(AssembleError::UnknownMaterial { part: i })?;
        let body = |kind, name: String| Body {
            kind,
            name,
            parent: pl.parent_body,
            position_m: pl.position_m,
            radius_m: 0.0,
            length_m: 0.0,
            dry_kg: 0.0,
            propellant_kg: 0.0,
            capacity_kg: 0.0,
            engine: None,
            side_area_m2: 0.0,
            axial_strength_n: 0.0,
            bend_strength_nm: 0.0,
            melting_k: m.melting_k,
            cost: 0.0,
        };
        let b = match &p.kind {
            PartKind::Engine {
                propellant: pair,
                mixture_ratio,
                chamber_pressure_pa,
                area_ratio,
                throat_area_m2,
                dry_mass_kg,
            } => {
                let perf = tables
                    .engine(pair, *mixture_ratio, *chamber_pressure_pa, *area_ratio)
                    .map_err(|error| AssembleError::Engine { part: i, error })?;
                let mdot = chamber_pressure_pa * throat_area_m2 / perf.c_star_m_s;
                let thrust = mdot * perf.isp_vacuum_s * STANDARD_GRAVITY;
                let exit_area = throat_area_m2 * area_ratio;
                let exit_r = (exit_area / pi).sqrt();
                let length = 1.0 + 3.0 * exit_r;
                // Mounted under a wider part, the engine sits in a skirt of
                // that part's width (an interstage), which carries the stack.
                let (mut axial, mut bend) = (6.0 * thrust, 6.0 * thrust * exit_r);
                if let Some(parent) = pl.parent_body {
                    let r: f64 = bodies.get(parent).map_or(0.0, |b: &Body| b.radius_m);
                    if r > exit_r {
                        let (a, b) = shell(m, r, wall_m(r));
                        axial = axial.max(a);
                        bend = bend.max(b);
                    }
                }
                Body {
                    radius_m: exit_r,
                    length_m: length,
                    dry_kg: *dry_mass_kg,
                    engine: Some(EngineSpec {
                        thrust_vac_n: thrust,
                        mass_flow_kg_s: mdot,
                        exit_area_m2: exit_area,
                        gimbal_rad: GIMBAL_RAD,
                    }),
                    // A bell: a bit over half its bounding box.
                    side_area_m2: TUBE_LIFT_FACTOR * 2.0 * exit_r * length * 0.6,
                    axial_strength_n: axial,
                    bend_strength_nm: bend,
                    cost: dry_mass_kg * m.cost_per_kg + thrust * ENGINE_COST_PER_N,
                    ..body(BodyKind::Engine, format!("Engine ({pair})"))
                }
            }
            PartKind::Tank {
                radius_m,
                length_m,
                fill,
                propellant: pair,
            } => {
                let bulk = crate::lab::bulk_density(craft, pair)
                    .ok_or(AssembleError::UnknownPropellant { part: i })?;
                let t = wall_m(*radius_m);
                let wall_area = 2.0 * pi * radius_m * length_m + 2.0 * pi * radius_m * radius_m;
                let dry = wall_area * t * m.density_kg_m3 * TANK_MASS_FACTOR;
                let cap = pi * radius_m * radius_m * length_m * bulk * ULLAGE;
                let (axial, bend) = shell(m, *radius_m, t);
                let axial = axial + TANK_PRESSURE_PA * pi * radius_m * radius_m;
                let bend = bend + TANK_PRESSURE_PA * pi * radius_m * radius_m * radius_m * 0.5;
                Body {
                    radius_m: *radius_m,
                    length_m: *length_m,
                    dry_kg: dry,
                    propellant_kg: cap * fill,
                    capacity_kg: cap,
                    side_area_m2: TUBE_LIFT_FACTOR * 2.0 * radius_m * length_m,
                    axial_strength_n: axial,
                    bend_strength_nm: bend,
                    cost: dry * m.cost_per_kg,
                    ..body(BodyKind::Tank, format!("Tank ({pair})"))
                }
            }
            PartKind::Decoupler { radius_m } => {
                let dry =
                    2.0 * pi * radius_m * DECOUPLER_LENGTH_M * DECOUPLER_WALL_M * m.density_kg_m3
                        + DECOUPLER_MECHANISM_KG;
                let (axial, bend) = shell(m, *radius_m, DECOUPLER_WALL_M);
                Body {
                    radius_m: *radius_m,
                    length_m: DECOUPLER_LENGTH_M,
                    dry_kg: dry,
                    side_area_m2: TUBE_LIFT_FACTOR * 2.0 * radius_m * DECOUPLER_LENGTH_M,
                    axial_strength_n: axial,
                    bend_strength_nm: bend,
                    cost: dry * m.cost_per_kg,
                    ..body(BodyKind::Decoupler, "Decoupler".into())
                }
            }
            PartKind::Fin {
                span_m,
                root_chord_m,
            } => {
                // A trapezoid with its tip half the root.
                let area = 0.75 * span_m * root_chord_m;
                let dry = area * FIN_THICKNESS_M * m.density_kg_m3;
                Body {
                    radius_m: *span_m,
                    length_m: *root_chord_m,
                    dry_kg: dry,
                    side_area_m2: area * FIN_LIFT_FACTOR,
                    axial_strength_n: m.yield_pa * root_chord_m * FIN_THICKNESS_M,
                    // The root joint, as a plate bent across its thickness.
                    bend_strength_nm: m.yield_pa * root_chord_m * FIN_THICKNESS_M * FIN_THICKNESS_M
                        / 6.0,
                    cost: dry * m.cost_per_kg,
                    ..body(BodyKind::Fin, "Fin".into())
                }
            }
            PartKind::NoseCone { radius_m, length_m } => {
                let t = wall_m(*radius_m);
                let slant = (radius_m * radius_m + length_m * length_m).sqrt();
                let dry = pi * radius_m * slant * t * m.density_kg_m3;
                let (axial, bend) = shell(m, *radius_m, t);
                Body {
                    radius_m: *radius_m,
                    length_m: *length_m,
                    dry_kg: dry,
                    side_area_m2: 2.0 * pi * radius_m * radius_m,
                    axial_strength_n: axial,
                    bend_strength_nm: bend,
                    cost: dry * m.cost_per_kg,
                    ..body(BodyKind::NoseCone, "Nose cone".into())
                }
            }
            PartKind::Payload {
                mass_kg,
                radius_m,
                length_m,
            } => {
                let (axial, bend) = shell(m, *radius_m, PAYLOAD_WALL_M);
                Body {
                    radius_m: *radius_m,
                    length_m: *length_m,
                    dry_kg: *mass_kg,
                    side_area_m2: TUBE_LIFT_FACTOR * 2.0 * radius_m * length_m,
                    axial_strength_n: axial,
                    bend_strength_nm: bend,
                    cost: mass_kg * m.cost_per_kg,
                    ..body(BodyKind::Payload, "Probe core".into())
                }
            }
        };
        bodies.push(b);
    }
    let stages = craft
        .stages
        .iter()
        .map(|s| {
            s.iter()
                .flat_map(|&p| bodies_of.get(p as usize).cloned().unwrap_or_default())
                .collect()
        })
        .collect();
    let part_of = placed.iter().map(|p| p.part).collect();
    let vehicle = Vehicle::new(bodies, stages).map_err(AssembleError::Vehicle)?;
    Ok(Assembly { vehicle, part_of })
}
