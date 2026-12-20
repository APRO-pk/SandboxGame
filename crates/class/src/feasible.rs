//! Whether a mission can be done: before a teacher hands it out, try the
//! one- and two-stage stacks the build rules allow, rank them by Δv, and fly
//! the most promising with the autopilot under the mission's laws. The
//! judge marks each flight exactly as it would mark a student's.
//!
//! This is a search, not a proof: a pass shows one way to do it, and no pass
//! means none of the builds tried could, which is worth a warning.

use crate::judge::Tracker;
use crate::rules::check_build;
use crate::verify::laws_of;
use sandbox_chem::Tables;
use sandbox_core::flight::{Flight, autopilot};
use sandbox_core::rocket::Input;
use sandbox_formats::craft::PartKind;
use sandbox_formats::mission::{Goal, MissionFile};
use sandbox_parts::kit::{StackItem, kit_part, stack_craft, starter_kit};
use serde::{Deserialize, Serialize};

/// Builds flown after ranking.
const FLOWN: usize = 4;
/// The longest flight tried: 40 minutes.
const MAX_TICKS: u64 = 40 * 60 * 60;
/// An orbit goal counts once it has held this long: 1 minute.
const HOLD_TICKS: u64 = 60 * 60;

/// The check's answer for the mission builder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feasibility {
    /// Whether a build passed.
    pub reachable: bool,
    /// The build that passed, or came closest, as its parts bottom to top.
    pub example: Vec<String>,
    /// One sentence for the teacher.
    pub note: String,
    /// How many builds keep the rules, and how many were flown.
    pub builds_tried: u32,
    pub builds_flown: u32,
}

struct Candidate {
    items: Vec<StackItem>,
    delta_v: f64,
}

fn allowed(m: &MissionFile, id: &str) -> bool {
    m.build.allowed_parts.is_empty() || m.build.allowed_parts.iter().any(|a| a == id)
}

fn pair_allowed(m: &MissionFile, pair: &str) -> bool {
    m.build.allowed_propellants.is_empty() || m.build.allowed_propellants.iter().any(|a| a == pair)
}

/// The stacks one stage can be: an engine with one or two tanks of its
/// propellant.
fn stage_options(m: &MissionFile) -> Vec<Vec<StackItem>> {
    let kit = starter_kit();
    let engines: Vec<(&str, String)> = kit
        .iter()
        .filter_map(|k| match &k.kind {
            PartKind::Engine { propellant, .. }
                if allowed(m, k.id) && pair_allowed(m, propellant) =>
            {
                Some((k.id, propellant.clone()))
            }
            _ => None,
        })
        .collect();
    let tanks: Vec<&str> = kit
        .iter()
        .filter(|k| matches!(k.kind, PartKind::Tank { .. }) && allowed(m, k.id))
        .map(|k| k.id)
        .collect();
    let mut tank_sets: Vec<Vec<&str>> = tanks.iter().map(|t| vec![*t]).collect();
    for (i, a) in tanks.iter().enumerate() {
        for b in &tanks[i..] {
            tank_sets.push(vec![*a, *b]);
        }
    }
    let mut out = Vec::new();
    for (engine, pair) in &engines {
        for set in &tank_sets {
            let Ok(mut stage) = StackItem::of(engine).map(|e| vec![e]) else {
                continue;
            };
            for t in set {
                let Ok(mut item) = StackItem::of(t) else {
                    continue;
                };
                item.propellant = Some(pair.clone());
                stage.push(item);
            }
            out.push(stage);
        }
    }
    out
}

/// Every one- and two-stage build the rules allow, with its Δv.
fn candidates(m: &MissionFile, tables: &Tables) -> Vec<Candidate> {
    let stages = stage_options(m);
    let top: Vec<StackItem> = ["probe_core", "nose_cone"]
        .into_iter()
        .filter(|id| allowed(m, id))
        .filter_map(|id| StackItem::of(id).ok())
        .collect();
    let mut stacks: Vec<Vec<StackItem>> = stages.clone();
    if allowed(m, "decoupler") {
        for lower in &stages {
            for upper in &stages {
                let mut s = lower.clone();
                if let Ok(d) = StackItem::of("decoupler") {
                    s.push(d);
                }
                s.extend(upper.iter().cloned());
                stacks.push(s);
            }
        }
    }
    let fins = allowed(m, "fin");
    let g = m.laws.gravity_scale;
    stacks
        .into_iter()
        .filter_map(|mut s| {
            if fins && let Some(t) = s.get_mut(1) {
                t.fins = 4;
            }
            s.extend(top.iter().cloned());
            let craft = stack_craft("check", &s).ok()?;
            let a = sandbox_parts::assemble(&craft, tables).ok()?;
            check_build(&m.build, &craft, &a).ok()?;
            let dv = a.vehicle.stage_delta_v();
            let lifts = dv
                .first()
                .is_some_and(|d| d.thrust_to_weight_sl / g >= 1.15);
            lifts.then(|| Candidate {
                items: s,
                delta_v: dv.iter().map(|d| d.vacuum_m_s).sum(),
            })
        })
        .collect()
}

/// Climbs straight up, staging as each stage runs dry.
fn climb(f: &Flight) -> Input {
    let stage = f.next_stage == 0 || (!f.can_thrust() && f.next_stage < f.vehicle.stages.len());
    Input {
        throttle: 255,
        pitch_mdeg: 0,
        stage,
    }
}

/// Flies one build; returns whether it met the goal and how close it got
/// (the highest point reached, as a share of the goal's).
fn fly(m: &MissionFile, items: &[StackItem], tables: &Tables, upward: bool) -> Option<(bool, f64)> {
    let craft = stack_craft("check", items).ok()?;
    let a = sandbox_parts::assemble(&craft, tables).ok()?;
    let mut f = Flight::with_laws(a.vehicle, 1, laws_of(m));
    let mut t = Tracker::new(m.goal.clone());
    let target = match m.goal {
        Goal::ReachOrbit { altitude_m, .. } | Goal::CarryPayload { altitude_m, .. } => altitude_m,
        _ => 300_000.0,
    };
    let orbit_goal = matches!(m.goal, Goal::ReachOrbit { .. } | Goal::CarryPayload { .. });
    for _ in 0..MAX_TICKS {
        let i = if upward {
            climb(&f)
        } else {
            autopilot(&f, target)
        };
        f.step(i);
        t.step(&f);
        let done = match t.met_at {
            Some(at) if orbit_goal => f.tick.0 - at >= HOLD_TICKS,
            Some(_) => true,
            None => false,
        };
        if done
            || !matches!(
                f.status,
                sandbox_core::flight::Status::Flying | sandbox_core::flight::Status::OnPad
            )
        {
            break;
        }
    }
    let wanted = match m.goal {
        Goal::ReachAltitude { altitude_m } => altitude_m,
        Goal::ReachSpeed { speed_m_s } => return Some((t.met(), t.max_speed_m_s / speed_m_s)),
        Goal::ReachOrbit { altitude_m, .. } | Goal::CarryPayload { altitude_m, .. } => altitude_m,
    };
    Some((t.met(), t.max_altitude_m / wanted))
}

fn names(items: &[StackItem]) -> Vec<String> {
    items
        .iter()
        .map(|i| kit_part(&i.id).map_or_else(|| i.id.clone(), |k| k.name.to_owned()))
        .collect()
}

/// Tries the builds the mission allows.
#[must_use]
pub fn check(m: &MissionFile, tables: &Tables) -> Feasibility {
    if !allowed(m, "probe_core") {
        return Feasibility {
            reachable: false,
            example: Vec::new(),
            note: "Every rocket needs a probe core, and this mission does not allow one.".into(),
            builds_tried: 0,
            builds_flown: 0,
        };
    }
    let mut all = candidates(m, tables);
    let tried = u32::try_from(all.len()).unwrap_or(u32::MAX);
    if all.is_empty() {
        return Feasibility {
            reachable: false,
            example: Vec::new(),
            note: "No allowed build can lift off: check the parts, propellants, mass limit and budget.".into(),
            builds_tried: 0,
            builds_flown: 0,
        };
    }
    all.sort_by(|a, b| b.delta_v.total_cmp(&a.delta_v));
    let pilots: &[bool] = match m.goal {
        Goal::ReachAltitude { .. } => &[true],
        Goal::ReachSpeed { .. } => &[true, false],
        _ => &[false],
    };
    let mut best: Option<(f64, &Candidate)> = None;
    let mut flown = 0;
    for c in all.iter().take(FLOWN) {
        for &up in pilots {
            flown += 1;
            let Some((met, share)) = fly(m, &c.items, tables, up) else {
                continue;
            };
            if met {
                return Feasibility {
                    reachable: true,
                    example: names(&c.items),
                    note: format!(
                        "Reachable: this allowed build meets the goal with the autopilot ({:.1} km/s of Δv).",
                        c.delta_v / 1000.0
                    ),
                    builds_tried: tried,
                    builds_flown: flown,
                };
            }
            if best.is_none_or(|(s, _)| share > s) {
                best = Some((share, c));
            }
        }
    }
    let (share, c) = best.unwrap_or((0.0, &all[0]));
    Feasibility {
        reachable: false,
        example: names(&c.items),
        note: format!(
            "No allowed build tried reaches the goal: the closest got {:.0} % of the way. Loosen a rule or lower the goal.",
            (share * 100.0).min(99.0)
        ),
        builds_tried: tried,
        builds_flown: flown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST_ORBIT: &str = include_str!("../../../assets/missions/first_orbit.json");

    #[test]
    fn the_first_mission_is_reachable() {
        let tables = Tables::builtin().unwrap();
        let m = MissionFile::parse(FIRST_ORBIT).unwrap();
        let f = check(&m, &tables);
        assert!(f.reachable, "{f:?}");
        assert!(f.builds_tried > 5, "{f:?}");
    }

    #[test]
    fn an_impossible_mission_warns() {
        let tables = Tables::builtin().unwrap();
        let mut m = MissionFile::parse(FIRST_ORBIT).unwrap();
        m.build.allowed_parts = ["small_hypergolic", "tank_short", "probe_core"]
            .map(String::from)
            .to_vec();
        m.build.allowed_propellants.clear();
        let f = check(&m, &tables);
        assert!(!f.reachable, "{f:?}");
        assert!(f.note.starts_with("No allowed build"), "{}", f.note);
        m.build.allowed_parts = vec!["booster_kerolox".into()];
        assert!(check(&m, &tables).note.contains("probe core"));
    }

    #[test]
    fn a_low_hop_is_reachable_straight_up() {
        let tables = Tables::builtin().unwrap();
        let mut m = MissionFile::parse(FIRST_ORBIT).unwrap();
        m.goal = Goal::ReachAltitude {
            altitude_m: 50_000.0,
        };
        let f = check(&m, &tables);
        assert!(f.reachable, "{f:?}");
    }
}
