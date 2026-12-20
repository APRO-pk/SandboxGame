//! Crew flights in lockstep. One craft, several computers: the pilot seals
//! a turn (a tenth of a second) at a time, the engineer and mission control
//! send commands that land on a later turn, and every computer replays the
//! same turns from the same seed. Each one hashes its world after a turn, so
//! a computer that has drifted is caught at once.
//!
//! Mission control's commands arrive after a signal delay, as they would to
//! a craft far from Earth.

use sandbox_core::flight::Laws;
use sandbox_core::rocket::Input;
use sandbox_core::vehicle::Vehicle;
use sandbox_sim::Session;
use serde::{Deserialize, Serialize};

/// Simulation ticks in one turn (60 ticks a second).
pub const TICKS_PER_TURN: u64 = 6;
/// The longest a crew flight runs: 30 minutes of turns.
pub const MAX_TURNS: u64 = 18_000;
/// The longest signal delay mission control can be given, in turns.
pub const MAX_DELAY_TURNS: u64 = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Flies: throttle and pointing. Seals each turn.
    Pilot,
    /// Fires stages and can cut the engines.
    Engineer,
    /// Watches everything; its commands arrive after the signal delay.
    Control,
    /// Watches only.
    Observer,
}

impl Role {
    /// # Errors
    /// Not a role name.
    pub fn parse(s: &str) -> Result<Role, String> {
        Ok(match s {
            "pilot" => Role::Pilot,
            "engineer" => Role::Engineer,
            "control" => Role::Control,
            "observer" => Role::Observer,
            _ => return Err(format!("{s} is not a crew role")),
        })
    }

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Role::Pilot => "pilot",
            Role::Engineer => "engineer",
            Role::Control => "control",
            Role::Observer => "observer",
        }
    }

    /// Only one pilot and one engineer.
    #[must_use]
    pub fn single(self) -> bool {
        matches!(self, Role::Pilot | Role::Engineer)
    }
}

/// A command from the engineer or mission control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    Stage,
    CutEngines,
}

/// The pilot's controls for one turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Controls {
    pub throttle: u8,
    pub pitch_mdeg: i32,
}

/// One sealed turn: what every computer applies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub throttle: u8,
    pub pitch_mdeg: i32,
    pub stage: bool,
}

/// The turn a command sent now lands on: the next turn, or later for
/// mission control.
#[must_use]
pub fn due_turn(role: Role, sealed: u64, delay_turns: u64) -> u64 {
    match role {
        Role::Control => sealed + 1 + delay_turns.min(MAX_DELAY_TURNS),
        _ => sealed + 1,
    }
}

/// Merges the pilot's controls with the commands due on this turn. The
/// order of commands does not matter.
#[must_use]
pub fn seal(pilot: Controls, due: &[Command]) -> Turn {
    let cut = due.contains(&Command::CutEngines);
    Turn {
        throttle: if cut { 0 } else { pilot.throttle },
        pitch_mdeg: pilot.pitch_mdeg.clamp(-180_000, 180_000),
        stage: due.contains(&Command::Stage),
    }
}

/// One computer's copy of the crew flight.
pub struct Replica {
    pub session: Session,
    /// Turns applied so far.
    pub turns: u64,
}

impl Replica {
    #[must_use]
    pub fn new(vehicle: Vehicle, seed: u64, laws: Laws) -> Self {
        Replica {
            session: Session::with_laws(vehicle, seed, laws),
            turns: 0,
        }
    }

    /// Applies the next turn and returns the world's hash after it.
    pub fn apply(&mut self, t: Turn) -> u64 {
        for i in 0..TICKS_PER_TURN {
            self.session.frame(Input {
                throttle: t.throttle,
                pitch_mdeg: t.pitch_mdeg,
                stage: t.stage && i == 0,
            });
        }
        self.turns += 1;
        self.session.flight.state_hash()
    }
}

/// How the crew's computers agree, from each one's latest (turn, hash).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreement {
    /// The newest turn every computer has reported on.
    pub checked_turn: u64,
    /// Everyone's hash matched at every turn that two of them reported.
    pub in_step: bool,
    /// Names of computers whose hash differs from the pilot's (or the
    /// majority's) on a shared turn.
    pub drifted: Vec<String>,
}

/// Compares reports `(who, turn, hash)`; the first report is the pilot's
/// when there is one.
#[must_use]
pub fn agreement(reports: &[(String, u64, u64)]) -> Agreement {
    use std::collections::BTreeMap;
    let mut by_turn: BTreeMap<u64, Vec<(&str, u64)>> = BTreeMap::new();
    for (who, turn, hash) in reports {
        by_turn
            .entry(*turn)
            .or_default()
            .push((who.as_str(), *hash));
    }
    let mut drifted: Vec<String> = Vec::new();
    for hashes in by_turn.values() {
        if hashes.len() < 2 {
            continue;
        }
        // The most common hash wins; ties go to the first reporter.
        let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
        for (_, h) in hashes {
            *counts.entry(*h).or_default() += 1;
        }
        let best = counts.values().copied().max().unwrap_or(0);
        let truth = hashes
            .iter()
            .find(|(_, h)| counts[h] == best)
            .map_or(0, |(_, h)| *h);
        for (who, h) in hashes {
            if *h != truth && !drifted.iter().any(|d| d == who) {
                drifted.push((*who).to_string());
            }
        }
    }
    let checked_turn = reports.iter().map(|r| r.1).min().unwrap_or(0);
    Agreement {
        checked_turn,
        in_step: drifted.is_empty(),
        drifted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_chem::Tables;
    use sandbox_parts::{assemble, kit};

    fn vehicle() -> Vehicle {
        assemble(
            &kit::kerosene_orbiter(),
            &Tables::builtin().expect("tables"),
        )
        .expect("craft")
        .vehicle
    }

    #[test]
    fn commands_land_on_the_next_turn_or_after_the_delay() {
        assert_eq!(due_turn(Role::Engineer, 10, 50), 11);
        assert_eq!(due_turn(Role::Control, 10, 50), 61);
        assert_eq!(
            due_turn(Role::Control, 10, 10_000),
            10 + 1 + MAX_DELAY_TURNS
        );
    }

    #[test]
    fn sealing_merges_commands_in_any_order() {
        let p = Controls {
            throttle: 200,
            pitch_mdeg: 5_000,
        };
        let a = seal(p, &[Command::Stage, Command::CutEngines]);
        let b = seal(p, &[Command::CutEngines, Command::Stage]);
        assert_eq!(a, b);
        assert_eq!(
            a,
            Turn {
                throttle: 0,
                pitch_mdeg: 5_000,
                stage: true
            }
        );
        assert_eq!(seal(p, &[]).throttle, 200);
    }

    /// Three computers replay one crew flight from its turns and stay in step.
    #[test]
    fn three_replicas_stay_in_step() {
        let v = vehicle();
        let mut copies: Vec<Replica> = (0..3)
            .map(|_| Replica::new(v.clone(), 42, Laws::default()))
            .collect();
        let mut turns = Vec::new();
        for n in 0..1_200u64 {
            let pitch = i32::try_from((n * 30).min(45_000)).unwrap_or(0);
            let due: Vec<Command> = if n == 900 {
                vec![Command::Stage]
            } else {
                Vec::new()
            };
            turns.push(seal(
                Controls {
                    throttle: 255,
                    pitch_mdeg: pitch,
                },
                &due,
            ));
        }
        let mut reports = Vec::new();
        for (i, c) in copies.iter_mut().enumerate() {
            let mut last = 0;
            for t in &turns {
                last = c.apply(*t);
            }
            reports.push((format!("computer {i}"), c.turns, last));
        }
        let a = agreement(&reports);
        assert!(a.in_step, "{a:?}");
        assert_eq!(a.checked_turn, 1_200);
        let alt = copies[0].session.flight.readout.altitude_m;
        assert!(alt > 1_000.0, "{alt}");
    }

    #[test]
    fn a_drifted_computer_is_named() {
        let a = agreement(&[
            ("pilot".into(), 5, 111),
            ("engineer".into(), 5, 111),
            ("control".into(), 5, 222),
            ("late".into(), 3, 999),
        ]);
        assert!(!a.in_step);
        assert_eq!(a.drifted, vec!["control".to_string()]);
        assert_eq!(a.checked_turn, 3);
    }

    #[test]
    fn a_different_turn_changes_the_hash() {
        let v = vehicle();
        let mut a = Replica::new(v.clone(), 1, Laws::default());
        let mut b = Replica::new(v, 1, Laws::default());
        let t = Turn {
            throttle: 255,
            pitch_mdeg: 0,
            stage: false,
        };
        assert_eq!(a.apply(t), b.apply(t));
        assert_ne!(a.apply(t), b.apply(Turn { throttle: 100, ..t }));
    }
}
