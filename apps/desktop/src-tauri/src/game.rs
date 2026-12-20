//! The bridge between the simulation and everything the player sees: the
//! builder's figures, the flight summary for the panels, and the plain
//! views the renderer draws. No Tauri here, so it is all testable.

use crate::ipc::{
    BuilderState, CraftStats, FailureInfo, KitEntry, Phase, PlanInfo, StackRow, StageInfo, Summary,
    TemplateEntry,
};
use sandbox_chem::Tables;
use sandbox_core::atmosphere::air;
use sandbox_core::flight::{Flight, LoadKind, Status};
use sandbox_core::vehicle::BodyKind;
use sandbox_formats::craft::{CraftFile, LabPropellant, PartKind as CraftKind};
use sandbox_orbits::Orbit;
use sandbox_parts::kit::{self, StackItem};
use sandbox_parts::materials::{MATERIALS, STRUCTURAL};
use sandbox_parts::{Assembly, assemble};
use sandbox_render::flight::{
    Arrows, EARTH_RADIUS_M, MapLine, MapMark, PartKind, PartView, PieceView, Pose, map_colors,
};
use sandbox_sim::plan::{self, Plan};
use sandbox_sim::{Pilot, Session, WarpRefused};

/// Sea-level pressure, Pa: plumes are drawn against it.
const SEA_LEVEL_PA: f64 = 101_325.0;

/// A low point above this counts as a stable orbit: the air is thin enough
/// that the orbit lasts.
pub const STABLE_LOW_M: f64 = 140_000.0;

/// The craft being built, and what it becomes.
pub struct Design {
    pub name: String,
    pub stack: Vec<StackItem>,
    pub craft: CraftFile,
    pub assembly: Result<Assembly, String>,
    /// One view per body of the assembly.
    pub parts: Vec<PartView>,
}

impl Design {
    /// Builds a design from a stack. A stack that does not make a craft
    /// keeps `craft` as given and reports why in `assembly`.
    #[must_use]
    pub fn new(
        name: &str,
        stack: Vec<StackItem>,
        chemistry: &[LabPropellant],
        tables: &Tables,
    ) -> Self {
        match kit::stack_craft_with(name, &stack, chemistry) {
            Ok(craft) => Self::from_craft(craft, stack, tables),
            Err(e) => Design {
                name: name.into(),
                stack,
                craft: empty_craft(name),
                assembly: Err(e),
                parts: Vec::new(),
            },
        }
    }

    #[must_use]
    pub fn from_craft(craft: CraftFile, stack: Vec<StackItem>, tables: &Tables) -> Self {
        let assembly = assemble(&craft, tables).map_err(|e| e.to_string());
        let parts = assembly
            .as_ref()
            .map(|a| part_views(a, &craft))
            .unwrap_or_default();
        Design {
            name: craft.name.clone(),
            stack,
            craft,
            assembly,
            parts,
        }
    }

    /// The template with this id.
    #[must_use]
    pub fn template(id: &str, tables: &Tables) -> Option<Self> {
        let (_, craft) = kit::templates().into_iter().find(|(t, _)| *t == id)?;
        let stack = kit::template_stack(id)?;
        Some(Self::from_craft(craft, stack, tables))
    }
}

fn empty_craft(name: &str) -> CraftFile {
    CraftFile {
        format: sandbox_formats::craft::FORMAT.into(),
        schema: sandbox_formats::craft::SCHEMA,
        name: name.into(),
        description: String::new(),
        game_version: env!("CARGO_PKG_VERSION").into(),
        parts: Vec::new(),
        stages: Vec::new(),
        chemistry: Vec::new(),
    }
}

/// The stack a saved craft was built from: its parts in order, if it is a
/// plain stack of kit parts (fins folded into their tanks).
#[must_use]
pub fn stack_of(craft: &CraftFile) -> Option<Vec<StackItem>> {
    let kitparts = kit::starter_kit();
    let mut items: Vec<StackItem> = Vec::new();
    let mut index_of = Vec::new();
    for p in &craft.parts {
        if let CraftKind::Fin { .. } = p.kind {
            let on = p
                .parent
                .and_then(|i| index_of.get(i as usize).copied().flatten())?;
            let item: &mut StackItem = items.get_mut(on)?;
            item.fins = p.symmetry;
            // Root's lower end above the tank's bottom.
            if let CraftKind::Fin { root_chord_m, .. } = p.kind {
                let half = match &craft.parts[p.parent? as usize].kind {
                    CraftKind::Tank { length_m, .. } => length_m * 0.5,
                    _ => 0.0,
                };
                item.fin_height_m = p.attach_m[1] + half - root_chord_m * 0.5;
            }
            index_of.push(None);
            continue;
        }
        let k = kitparts
            .iter()
            .find(|k| same_kind(&k.kind, &p.kind, false))
            .or_else(|| kitparts.iter().find(|k| same_kind(&k.kind, &p.kind, true)))?;
        let mut item = StackItem::of(k.id).ok()?;
        item.material.clone_from(&p.material);
        match &p.kind {
            CraftKind::Tank {
                fill, propellant, ..
            } => {
                item.fill = *fill;
                if let CraftKind::Tank { propellant: kp, .. } = &k.kind
                    && kp != propellant
                {
                    item.propellant = Some(propellant.clone());
                }
            }
            CraftKind::Engine {
                area_ratio,
                propellant,
                ..
            } => {
                if let CraftKind::Engine {
                    area_ratio: ka,
                    propellant: kp,
                    ..
                } = &k.kind
                {
                    if (ka - area_ratio).abs() > 1e-12 {
                        item.area_ratio = Some(*area_ratio);
                    }
                    if kp != propellant {
                        item.propellant = Some(propellant.clone());
                    }
                }
            }
            _ => {}
        }
        index_of.push(Some(items.len()));
        items.push(item);
    }
    Some(items)
}

/// Whether a craft part is this kit part, apart from what the builder can
/// change (material, fill, propellant, nozzle). With `any_propellant`, an
/// engine matches whatever it burns.
fn same_kind(kit: &CraftKind, part: &CraftKind, any_propellant: bool) -> bool {
    match (kit, part) {
        (
            CraftKind::Engine {
                propellant: a,
                throat_area_m2: ta,
                chamber_pressure_pa: pa,
                ..
            },
            CraftKind::Engine {
                propellant: b,
                throat_area_m2: tb,
                chamber_pressure_pa: pb,
                ..
            },
        ) => (any_propellant || a == b) && ta == tb && pa == pb,
        (
            CraftKind::Tank {
                radius_m: ra,
                length_m: la,
                ..
            },
            CraftKind::Tank {
                radius_m: rb,
                length_m: lb,
                ..
            },
        ) => ra == rb && la == lb,
        (CraftKind::Decoupler { .. }, CraftKind::Decoupler { .. }) => true,
        (CraftKind::NoseCone { .. }, CraftKind::NoseCone { .. }) => true,
        (CraftKind::Payload { mass_kg: a, .. }, CraftKind::Payload { mass_kg: b, .. }) => a == b,
        _ => false,
    }
}

/// One renderer view per body.
#[must_use]
pub fn part_views(a: &Assembly, craft: &CraftFile) -> Vec<PartView> {
    a.vehicle
        .bodies
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let part = a.part_of.get(i).and_then(|&p| craft.parts.get(p));
            let propellant = part.and_then(|p| match &p.kind {
                CraftKind::Engine { propellant, .. } => Some(propellant.clone()),
                _ => None,
            });
            PartView {
                kind: match b.kind {
                    BodyKind::Engine => PartKind::Engine,
                    BodyKind::Tank => PartKind::Tank,
                    BodyKind::Decoupler => PartKind::Decoupler,
                    BodyKind::Fin => PartKind::Fin,
                    BodyKind::NoseCone => PartKind::NoseCone,
                    BodyKind::Payload => PartKind::Payload,
                },
                parent: b.parent,
                material: part.map_or_else(|| "aluminium".into(), |p| p.material.clone()),
                propellant,
                position_m: b.position_m,
                radius_m: b.radius_m,
                length_m: b.length_m,
            }
        })
        .collect()
}

fn row(item: &StackItem) -> StackRow {
    let k = kit::kit_part(&item.id);
    StackRow {
        id: item.id.clone(),
        name: k
            .as_ref()
            .map_or_else(|| item.id.clone(), |k| k.name.to_string()),
        material: item.material.clone(),
        propellant: item.propellant.clone(),
        fill: item.fill,
        fins: item.fins,
        is_tank: k
            .as_ref()
            .is_some_and(|k| matches!(k.kind, CraftKind::Tank { .. })),
        is_engine: k
            .as_ref()
            .is_some_and(|k| matches!(k.kind, CraftKind::Engine { .. })),
    }
}

/// The builder's figures for a design.
#[must_use]
pub fn stats(d: &Design) -> Option<CraftStats> {
    let a = d.assembly.as_ref().ok()?;
    let v = &a.vehicle;
    let all = vec![true; v.bodies.len()];
    let b = v.balance(&all);
    let stages = v
        .stage_delta_v()
        .iter()
        .map(|s| StageInfo {
            delta_v_m_s: s.vacuum_m_s,
            sea_level_m_s: s.sea_level_m_s,
            thrust_to_weight: s.thrust_to_weight_sl,
            burn_s: s.burn_s,
        })
        .collect::<Vec<_>>();
    Some(CraftStats {
        mass_kg: b.mass_kg,
        com_m: b.com_y_m - b.bottom_y_m,
        cop_m: b.cop_y_m - b.bottom_y_m,
        height_m: b.top_y_m - b.bottom_y_m,
        stability_calibers: b.stability_calibers(),
        delta_v_m_s: stages.iter().map(|s| s.delta_v_m_s).sum(),
        stages,
        cost: a.cost(),
        parts: u32::try_from(v.bodies.len()).unwrap_or(u32::MAX),
    })
}

/// Everything the builder panel shows.
#[must_use]
pub fn builder_state(d: &Design, chemistry: &[LabPropellant]) -> BuilderState {
    let lab = crate::propellants::available(chemistry, &d.craft);
    BuilderState {
        name: d.name.clone(),
        kit: kit::starter_kit()
            .into_iter()
            .filter(|k| !matches!(k.kind, CraftKind::Fin { .. }))
            .map(|k| KitEntry {
                id: k.id.into(),
                name: k.name.into(),
                about: k.about.into(),
                height_m: k.height_m(),
            })
            .collect(),
        templates: kit::templates()
            .into_iter()
            .map(|(id, c)| TemplateEntry {
                id: id.into(),
                name: c.name,
                about: c.description,
            })
            .collect(),
        materials: STRUCTURAL.iter().map(|m| (*m).to_string()).collect(),
        propellants: sandbox_parts::materials::PROPELLANTS
            .iter()
            .map(|p| p.pair.to_string())
            .chain(lab.iter().map(|p| p.id.clone()))
            .collect(),
        lab_propellants: lab.iter().map(crate::propellants::info).collect(),
        stack: d.stack.iter().map(row).collect(),
        stats: stats(d),
        error: d.assembly.as_ref().err().cloned(),
    }
}

/// A material's display name.
#[must_use]
pub fn material_name(id: &str) -> String {
    MATERIALS
        .iter()
        .find(|m| m.id == id)
        .map_or_else(|| id.to_string(), |m| m.name.to_string())
}

/// The craft's pose for drawing.
#[must_use]
pub fn pose(f: &Flight) -> Pose {
    Pose {
        position_m: [f.position.x, f.position.y],
        angle_rad: f.angle_rad,
        com_y_m: f.vehicle.balance(&f.attached).com_y_m,
    }
}

/// Air pressure outside as a share of sea level.
#[must_use]
pub fn ambient(f: &Flight) -> f64 {
    (air(f.altitude_m().max(0.0)).pressure_pa / SEA_LEVEL_PA).clamp(0.0, 1.0)
}

/// The pieces that came off, as the renderer draws them.
#[must_use]
pub fn pieces(f: &Flight) -> Vec<PieceView> {
    f.debris
        .iter()
        .map(|d| PieceView {
            parts: d.bodies.clone(),
            pose: Pose {
                position_m: [d.position.x, d.position.y],
                angle_rad: d.angle_rad,
                com_y_m: d.com_y_m,
            },
        })
        .collect()
}

/// The forces on the craft, from the readout, as vectors in the flight
/// plane.
#[must_use]
pub fn arrows(f: &Flight) -> Arrows {
    let r = &f.readout;
    let (s, c) = f.angle_rad.sin_cos();
    let axis = [c, s];
    let v = [f.velocity.x, f.velocity.y];
    let speed = v[0].hypot(v[1]);
    let back = if speed > 1e-6 {
        [-v[0] / speed, -v[1] / speed]
    } else {
        [0.0, 0.0]
    };
    let rr = f.position.x.hypot(f.position.y).max(1.0);
    let down = [-f.position.x / rr, -f.position.y / rr];
    // Side force: the part of the oncoming air across the axis.
    let along = back[0] * axis[0] + back[1] * axis[1];
    let across = [back[0] - along * axis[0], back[1] - along * axis[1]];
    let n = across[0].hypot(across[1]);
    let side = if n > 1e-9 {
        [across[0] / n, across[1] / n]
    } else {
        [0.0, 0.0]
    };
    let k = |d: [f64; 2], m: f64| [d[0] * m, d[1] * m];
    Arrows {
        thrust: k(axis, r.thrust_n),
        drag: k(back, r.drag_n),
        weight: k(down, r.weight_n),
        side: k(side, r.normal_n),
    }
}

/// The orbit through the craft's state, if it has one.
#[must_use]
pub fn orbit_of(f: &Flight) -> Option<Orbit> {
    plan::current_orbit(f)
}

/// Points along an orbit for the map, stopping where it meets the ground.
#[must_use]
pub fn orbit_line(o: &Orbit, from_s: f64, points: usize) -> Vec<[f64; 2]> {
    let span = if o.is_hyperbolic() {
        6.0 * 3600.0
    } else {
        o.period()
    };
    let mut out = Vec::with_capacity(points + 1);
    let mut was_up = false;
    for i in 0..=points {
        #[allow(clippy::cast_precision_loss)]
        let t = from_s + span * i as f64 / points as f64;
        let (r, _) = o.state_at(t);
        let up = r.x.hypot(r.y) >= EARTH_RADIUS_M;
        if !up && was_up {
            break;
        }
        if up {
            out.push([r.x, r.y]);
        }
        was_up = up;
    }
    out
}

/// The map: the flown path, the orbit now, a planned one, the craft and its
/// high and low points.
#[must_use]
pub fn map_items(s: &Session, flight: &Flight) -> (Vec<MapLine>, Vec<MapMark>, f64) {
    let (now, planned, craft, high, low) = map_colors();
    let mut lines = Vec::new();
    let mut marks = vec![MapMark {
        at: [flight.position.x, flight.position.y],
        color: craft,
        size: 0.012,
    }];
    let path: Vec<[f64; 2]> = s
        .recorder
        .samples
        .iter()
        .step_by(4)
        .map(|x| x.position_m)
        .collect();
    lines.push(MapLine {
        points: path,
        color: craft,
    });
    let mut reach = flight.position.x.hypot(flight.position.y);
    if let Some(o) = orbit_of(flight) {
        let line = orbit_line(&o, flight.tick.seconds(), 240);
        for p in &line {
            reach = reach.max(p[0].hypot(p[1]));
        }
        lines.push(MapLine {
            points: line,
            color: now,
        });
        if !o.is_hyperbolic() {
            let t = flight.tick.seconds();
            for (is_high, color) in [(true, high), (false, low)] {
                if let Some(dt) = plan::time_to_apsis(&o, t, is_high) {
                    let (r, _) = o.state_at(t + dt);
                    if r.x.hypot(r.y) >= EARTH_RADIUS_M {
                        marks.push(MapMark {
                            at: [r.x, r.y],
                            color,
                            size: 0.008,
                        });
                    }
                }
            }
        }
    }
    if let Some(p) = s.plan.and_then(|p| plan::predict(flight, &p)) {
        let line = orbit_line(&p.orbit, p.orbit.epoch, 240);
        for q in &line {
            reach = reach.max(q[0].hypot(q[1]));
        }
        lines.push(MapLine {
            points: line,
            color: planned,
        });
    }
    (lines, marks, reach.min(EARTH_RADIUS_M * 12.0))
}

fn load_kind(k: LoadKind) -> &'static str {
    match k {
        LoadKind::Compression => "compression",
        LoadKind::Tension => "tension",
        LoadKind::Bending => "bending",
    }
}

/// The phase the panels show.
#[must_use]
pub fn phase(f: &Flight, building: bool) -> Phase {
    match f.status {
        Status::OnPad if building => Phase::Building,
        Status::OnPad => Phase::Ready,
        Status::Flying => match f.apsides_altitude_m() {
            Some((lo, _)) if lo >= STABLE_LOW_M => Phase::Orbit,
            _ => Phase::Flying,
        },
        Status::Landed => Phase::Landed,
        Status::Crashed => Phase::Crashed,
        Status::BrokeUp => Phase::BrokeUp,
        Status::Failed => Phase::Failed,
    }
}

fn pilot_name(p: Pilot) -> &'static str {
    match p {
        Pilot::Manual => "manual",
        Pilot::ToOrbit => "to_orbit",
        Pilot::Plan => "plan",
    }
}

/// Why warp was refused, for the player.
#[must_use]
pub fn refusal(r: WarpRefused) -> &'static str {
    match r {
        WarpRefused::OnThePad => "Launch first.",
        WarpRefused::EnginesFiring => "Fast warp needs the engines off.",
        WarpRefused::TooLow => {
            "Fast warp needs at least 100 km: below that the air changes the path."
        }
        WarpRefused::NotFlying => "The flight is over.",
        WarpRefused::NotALevel => "That is not a warp level.",
    }
}

/// The flight summary for the panels. `shown` is the flight on screen: the
/// live one, or the one the scrubber went back to.
#[must_use]
pub fn summary(s: &Session, shown: &Flight, scrub: Option<u64>) -> Summary {
    let f = shown;
    let r = &f.readout;
    let remaining = remaining_stages(f);
    let failure = f.failure.map(|x| FailureInfo {
        part: f
            .vehicle
            .bodies
            .get(x.body)
            .map_or_else(String::new, |b| b.name.clone()),
        body: u32::try_from(x.body).unwrap_or(u32::MAX),
        kind: load_kind(x.kind).into(),
        load: x.load,
        limit: x.limit,
        share: x.share,
        tick: x.tick.0,
    });
    let plan = s.plan.map(|p| plan_info(&s.flight, &p));
    Summary {
        phase: phase(f, false),
        tick: f.tick.0,
        last_tick: s.recorder.last_tick(),
        scrubbing: scrub.is_some(),
        altitude_m: f.altitude_m(),
        speed_m_s: f.velocity.length(),
        vertical_speed_m_s: f.vertical_speed_m_s(),
        mach: r.mach,
        dynamic_pressure_pa: r.dynamic_pressure_pa,
        g_load: r.g_load,
        throttle: r.throttle,
        angle_of_attack_deg: r.angle_of_attack_rad.to_degrees(),
        worst_load: r.worst_load,
        apsides_km: f
            .apsides_altitude_m()
            .map(|(lo, hi)| [lo / 1000.0, hi / 1000.0]),
        warp: s.warp(),
        on_rails: s.on_rails(),
        pilot: pilot_name(s.pilot).into(),
        stage: u32::try_from(f.next_stage).unwrap_or(u32::MAX),
        stages_left: u32::try_from(f.vehicle.stages.len().saturating_sub(f.next_stage))
            .unwrap_or(u32::MAX),
        delta_v_left_m_s: remaining,
        failure,
        goal: None,
        replay: false,
        plan,
    }
}

/// Vacuum Δv left in the stages still to fire, plus the one burning.
fn remaining_stages(f: &Flight) -> f64 {
    let mut v = f.vehicle.clone();
    // Bodies already gone carry no propellant for what is left.
    for (b, on) in v.bodies.iter_mut().zip(&f.attached) {
        if !on {
            b.propellant_kg = 0.0;
            b.dry_kg = 0.0;
        }
    }
    let first = f.next_stage.saturating_sub(1);
    v.stage_delta_v()
        .iter()
        .skip(first)
        .map(|s| s.vacuum_m_s)
        .sum()
}

/// What the planner shows for a plan.
#[must_use]
pub fn plan_info(f: &Flight, p: &Plan) -> PlanInfo {
    let pred = plan::predict(f, p);
    #[allow(clippy::cast_precision_loss)]
    let in_s = (p.at_tick as f64 - f.tick.0 as f64) * sandbox_core::STEP_SECONDS;
    PlanInfo {
        in_s,
        prograde_m_s: p.prograde_m_s,
        radial_m_s: p.radial_m_s,
        low_km: pred.as_ref().map(|x| x.low_m / 1000.0),
        high_km: pred.as_ref().map(|x| x.high_m / 1000.0),
        burn_s: pred.and_then(|x| x.burn_s),
    }
}

/// A plan at the next high or low point.
#[must_use]
pub fn plan_at(f: &Flight, at_high: bool, prograde_m_s: f64, radial_m_s: f64) -> Option<Plan> {
    let at_tick = plan::apsis_tick(f, at_high)?;
    Some(Plan {
        at_tick,
        prograde_m_s,
        radial_m_s,
    })
}

/// The Δv to circularise at the next high point, m/s.
#[must_use]
pub fn circularise_m_s(f: &Flight) -> Option<f64> {
    let o = orbit_of(f)?;
    if o.is_hyperbolic() {
        return None;
    }
    let (_, hi) = o.apsides();
    let v_at = (o.mu * (2.0 / hi - 1.0 / o.a)).sqrt();
    let v_circ = (o.mu / hi).sqrt();
    Some(v_circ - v_at)
}

/// Share of each part's strength in use, from the last step's compression
/// and bending (the same sum the break check uses): 1 is the limit.
#[must_use]
pub fn stress(f: &Flight) -> Vec<f64> {
    let loads = f.station_loads();
    f.vehicle
        .bodies
        .iter()
        .zip(loads)
        .map(|(b, (comp, bend))| {
            comp.max(0.0) / b.axial_strength_n.max(1.0) + bend.abs() / b.bend_strength_nm.max(1.0)
        })
        .collect()
}

/// The temperature each part's skin would settle at in the air flow now,
/// as a share of `HEAT_LIMIT_K` (bare aluminium starts to weaken there):
/// stagnation heating (Sutton-Graves) at the nose, falling off down the body.
#[must_use]
pub fn heat(f: &Flight) -> Vec<f64> {
    use sandbox_vehicles::heating;
    let altitude = f.position.length() - sandbox_core::rocket::EARTH_RADIUS_M;
    let speed = f.velocity.length();
    let bodies = &f.vehicle.bodies;
    let attached: Vec<&sandbox_core::vehicle::Body> = bodies
        .iter()
        .zip(&f.attached)
        .filter(|(_, a)| **a)
        .map(|(b, _)| b)
        .collect();
    let nose = attached
        .iter()
        .map(|b| b.position_m[1] + b.length_m * 0.5)
        .fold(f64::MIN, f64::max);
    let nose_r = attached
        .iter()
        .max_by(|a, b| a.position_m[1].total_cmp(&b.position_m[1]))
        .map_or(1.0, |b| b.radius_m.max(0.1));
    let flux = if altitude < 120_000.0 {
        heating::stagnation_w_m2(altitude.max(0.0), speed, nose_r)
    } else {
        0.0
    };
    bodies
        .iter()
        .map(|b| {
            let from_nose = (nose - (b.position_m[1] + b.length_m * 0.5)).max(0.0);
            let q = flux * heating::share_back(from_nose, nose_r);
            if q <= 0.0 {
                0.0
            } else {
                heating::equilibrium_k(q, 0.8) / HEAT_LIMIT_K
            }
        })
        .collect()
}

/// Where the heat overlay reads 1.
pub const HEAT_LIMIT_K: f64 = 500.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> Tables {
        Tables::builtin().expect("tables")
    }

    #[test]
    fn templates_make_designs_with_figures() {
        let t = tables();
        for id in ["sounding_rocket", "kerosene_orbiter", "hydrogen_orbiter"] {
            let d = Design::template(id, &t).expect("template");
            let s = stats(&d).expect("stats");
            assert!(s.mass_kg > 1_000.0, "{id}");
            assert!(s.delta_v_m_s > 1_000.0, "{id}");
            assert_eq!(d.parts.len(), s.parts as usize);
            let b = builder_state(&d, &[]);
            assert_eq!(b.kit.len(), 11, "the kit without fins");
            assert!(b.error.is_none());
        }
        let o = stats(&Design::template("kerosene_orbiter", &t).expect("t")).expect("s");
        assert!(o.delta_v_m_s > 9_000.0, "{}", o.delta_v_m_s);
        assert!(o.stability_calibers > 0.0);
    }

    #[test]
    fn saved_templates_come_back_as_stacks() {
        for (id, craft) in kit::templates() {
            let stack = stack_of(&craft).expect("stack");
            assert_eq!(Some(stack), kit::template_stack(id), "{id}");
        }
    }

    /// A craft burning a lab propellant reopens in the builder with the same
    /// rows, and the builder lists the propellant it carries.
    #[test]
    fn a_lab_propellant_craft_reopens_in_the_builder() {
        let t = tables();
        let w = crate::propellants::Workshop::open(None);
        let shelf_fuel = w.db.get("ethanol").expect("ethanol");
        let shelf_ox = w.db.get("liquid_oxygen").expect("lox");
        let lab = |s: &sandbox_chem::substances::Substance| sandbox_formats::craft::LabSubstance {
            id: s.record.id.clone(),
            name: s.record.name.clone(),
            formula: s.record.formula.clone(),
            state: s.record.state.symbol().into(),
            dhf_kj_mol: s.record.dhf_kj_mol,
            density_kg_m3: s.density(),
            source: s.record.source.clone(),
        };
        let p = LabPropellant {
            id: "lab_v2".into(),
            name: "V-2 mix".into(),
            fuel: lab(shelf_fuel),
            oxidiser: lab(shelf_ox),
            mixture_ratio: 1.5,
        };
        let mut stack = kit::template_stack("kerosene_orbiter").expect("template");
        for it in &mut stack {
            let k = kit::kit_part(&it.id).expect("kit part");
            if matches!(k.kind, CraftKind::Tank { .. } | CraftKind::Engine { .. }) {
                it.propellant = Some("lab_v2".into());
            }
        }
        let d = Design::new("v2", stack.clone(), std::slice::from_ref(&p), &t);
        assert!(d.assembly.is_ok(), "{:?}", d.assembly.as_ref().err());
        let back = stack_of(&d.craft).expect("an editable stack");
        let burns = |s: &[StackItem]| s.iter().map(|i| i.propellant.clone()).collect::<Vec<_>>();
        assert_eq!(burns(&back), burns(&stack));
        assert!(burns(&back).iter().filter(|b| b.is_some()).count() >= 4);
        // A friend opening the craft gets the propellant with it.
        let b = builder_state(&d, &[]);
        assert!(b.propellants.iter().any(|x| x == "lab_v2"));
        assert_eq!(b.lab_propellants[0].name, "V-2 mix");
    }

    #[test]
    fn a_bad_stack_explains_itself() {
        let d = Design::new(
            "x",
            vec![StackItem::of("tank_short").expect("tank")],
            &[],
            &tables(),
        );
        assert!(builder_state(&d, &[]).error.is_some());
        assert!(stats(&d).is_none());
    }

    #[test]
    fn the_overlays_show_load_and_heat_on_the_way_up() {
        let d = Design::template("kerosene_orbiter", &tables()).expect("t");
        let a = d.assembly.expect("assembles");
        let mut s = Session::new(a.vehicle, 7);
        s.pilot = Pilot::ToOrbit;
        let manual = sandbox_core::rocket::Input::default();
        let (mut top_stress, mut top_heat, mut q_max) = (0.0_f64, 0.0_f64, 0.0_f64);
        for _ in 0..60 * 150 {
            s.frame(manual);
            let q = s.flight.readout.dynamic_pressure_pa;
            q_max = q_max.max(q);
            top_stress = top_stress.max(stress(&s.flight).into_iter().fold(0.0, f64::max));
            top_heat = top_heat.max(heat(&s.flight).into_iter().fold(0.0, f64::max));
        }
        assert!(q_max > 10_000.0, "max-q {q_max}");
        // It flies to orbit, so no part reaches its limit, but the load shows.
        assert!((0.05..1.0).contains(&top_stress), "stress {top_stress}");
        // Air at 2 km/s and 50 km heats the nose well above room temperature.
        assert!(top_heat > 0.7, "heat {top_heat}");
        let n = s.flight.vehicle.bodies.len();
        assert_eq!(stress(&s.flight).len(), n);
        assert_eq!(heat(&s.flight).len(), n);
    }

    #[test]
    fn the_orbiter_reaches_a_stable_orbit_and_the_map_shows_it() {
        let d = Design::template("kerosene_orbiter", &tables()).expect("t");
        let a = d.assembly.expect("assembles");
        let mut s = Session::new(a.vehicle, 7);
        s.pilot = Pilot::ToOrbit;
        let manual = sandbox_core::rocket::Input::default();
        for _ in 0..60 * 900 {
            s.frame(manual);
            if phase(&s.flight, false) == Phase::Orbit
                && !s.flight.can_thrust()
                && s.flight.input.throttle == 0
            {
                break;
            }
        }
        assert_eq!(phase(&s.flight, false), Phase::Orbit);
        let sum = summary(&s, &s.flight, None);
        let [lo, hi] = sum.apsides_km.expect("apsides");
        assert!(lo > 250.0 && hi < 350.0, "{lo} x {hi}");
        let (lines, marks, reach) = map_items(&s, &s.flight);
        assert!(lines.len() >= 2 && lines[1].points.len() > 100);
        assert!(marks.len() >= 2);
        assert!(reach > EARTH_RADIUS_M);
        // A burn at the high point that raises the low point is predicted.
        let p = plan_at(&s.flight, true, 50.0, 0.0).expect("plan");
        let info = plan_info(&s.flight, &p);
        assert!(info.low_km.expect("low") > lo);
    }

    #[test]
    fn arrows_point_the_right_way_on_the_pad() {
        let d = Design::template("sounding_rocket", &tables()).expect("t");
        let a = d.assembly.expect("assembles");
        let mut f = Flight::new(a.vehicle, 1);
        let mut input = sandbox_core::rocket::Input {
            throttle: 255,
            pitch_mdeg: 0,
            stage: true,
        };
        for _ in 0..60 {
            f.step(input);
            input.stage = false;
        }
        let w = arrows(&f);
        assert!(w.thrust[1] > 0.0, "thrust up");
        assert!(w.weight[1] < 0.0, "weight down");
        assert!(ambient(&f) > 0.9);
    }
}
