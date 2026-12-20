//! The mission file: JSON, schema 1. One choice per slot, as the spec's
//! six-slot design says: build, place, laws, goal, judge and share. Every
//! slot is data, and no slot refers to another, so swapping one keeps the
//! rest valid.

use crate::{FileKind, can_read};
use sandbox_core::hash::StateHasher;
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "sandbox-mission";
pub const SCHEMA: u32 = 1;
/// Largest mission file the game reads, bytes. A mission is small; an
/// embedded starting craft is the biggest thing in it.
pub const MAX_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MissionFile {
    pub format: String,
    pub schema: u32,
    pub title: String,
    pub brief: String,
    pub build: Build,
    pub place: Place,
    pub laws: Laws,
    pub goal: Goal,
    pub judge: Judge,
    pub share: Share,
    /// Up to three hints, from a nudge to nearly the answer.
    #[serde(default)]
    pub hints: Vec<String>,
    /// The last day to hand in, `YYYY-MM-DD`; `None` for no deadline.
    #[serde(default)]
    pub deadline: Option<String>,
}

/// Whether `d` looks like `YYYY-MM-DD` with a real month and day number.
#[must_use]
pub fn is_date(d: &str) -> bool {
    let b = d.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: core::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if !(digits(0..4) && digits(5..7) && digits(8..10)) {
        return false;
    }
    let month: u32 = d[5..7].parse().unwrap_or(0);
    let day: u32 = d[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// Slot 1: what the player makes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Build {
    pub vehicle: Vehicle,
    /// Part kinds allowed; empty means all.
    #[serde(default)]
    pub allowed_parts: Vec<String>,
    /// Propellant pair ids allowed; empty means all.
    #[serde(default)]
    pub allowed_propellants: Vec<String>,
    #[serde(default)]
    pub mass_limit_kg: Option<f64>,
    #[serde(default)]
    pub budget: Option<f64>,
    /// A craft to start from, by file name in the mission pack.
    #[serde(default)]
    pub start_craft: Option<String>,
    /// Whether the autopilot button is offered. Off when flying by hand is
    /// the point of the mission.
    #[serde(default = "yes")]
    pub allow_autopilot: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vehicle {
    Rocket,
}

/// Slot 2: where it happens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// A world from the world catalog, such as `compact`.
    pub world: String,
    /// The body the mission starts on, such as `Earth`.
    pub body: String,
    pub site: String,
}

/// Slot 3: which rules apply. Phase 4 limits the dials to gravity and air.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Laws {
    /// 1 = the world's real gravity.
    pub gravity_scale: f64,
    /// 1 = the world's real air.
    pub air_density_scale: f64,
}

/// Slot 4: what counts as success. Written in the world's own terms
/// (altitude above its surface), so the goal works on any world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "template", rename_all = "snake_case")]
pub enum Goal {
    ReachAltitude {
        altitude_m: f64,
    },
    ReachSpeed {
        speed_m_s: f64,
    },
    ReachOrbit {
        altitude_m: f64,
        tolerance_m: f64,
    },
    CarryPayload {
        payload_kg: f64,
        altitude_m: f64,
        tolerance_m: f64,
    },
}

/// Slot 5: how success is checked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Judge {
    PassFail,
    /// Lower is better: the score is the craft's launch mass.
    LeastMass,
    /// Lower is better: the score is the number of parts.
    FewestParts,
    WithinTime {
        seconds: f64,
    },
}

/// Slot 6: what leaves the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Share {
    Replay,
    MissionCard,
    LabNotebook,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MissionError {
    TooLarge(usize),
    Json(String),
    NotAMission,
    TooNew(u32),
    EmptyTitle,
    BadLaw(&'static str),
    BadGoal,
    BadJudge,
    BadLimit,
    TooManyHints(usize),
    BadDeadline,
}

impl core::fmt::Display for MissionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            MissionError::TooLarge(n) => write!(
                f,
                "the file is {n} bytes; a mission can be at most {MAX_BYTES}"
            ),
            MissionError::Json(e) => write!(f, "not valid JSON: {e}"),
            MissionError::NotAMission => write!(f, "not a sandbox mission file"),
            MissionError::TooNew(v) => write!(f, "schema {v} is newer than this build reads"),
            MissionError::EmptyTitle => write!(f, "the mission needs a title"),
            MissionError::BadLaw(which) => write!(
                f,
                "{which} must be more than 0 and at most 10 times the real value"
            ),
            MissionError::BadGoal => write!(f, "the goal's numbers must be positive"),
            MissionError::BadJudge => write!(f, "a time limit must be positive"),
            MissionError::BadLimit => write!(f, "a mass limit or budget must be positive"),
            MissionError::TooManyHints(n) => write!(f, "{n} hints; a mission has at most three"),
            MissionError::BadDeadline => write!(f, "the deadline must be a date like 2027-03-31"),
        }
    }
}

fn positive(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

impl MissionFile {
    pub fn parse(text: &str) -> Result<Self, MissionError> {
        if text.len() > MAX_BYTES {
            return Err(MissionError::TooLarge(text.len()));
        }
        let head: crate::Header =
            serde_json::from_str(text).map_err(|e| MissionError::Json(e.to_string()))?;
        if head.format != FORMAT {
            return Err(MissionError::NotAMission);
        }
        if !can_read(FileKind::Mission, head.schema) {
            return Err(MissionError::TooNew(head.schema));
        }
        let m: MissionFile =
            serde_json::from_str(text).map_err(|e| MissionError::Json(e.to_string()))?;
        m.check()?;
        Ok(m)
    }

    pub fn check(&self) -> Result<(), MissionError> {
        if self.title.trim().is_empty() {
            return Err(MissionError::EmptyTitle);
        }
        let law = |v: f64| positive(v) && v <= 10.0;
        if !law(self.laws.gravity_scale) {
            return Err(MissionError::BadLaw("gravity"));
        }
        if !law(self.laws.air_density_scale) {
            return Err(MissionError::BadLaw("air density"));
        }
        let goal_ok = match self.goal {
            Goal::ReachAltitude { altitude_m } => positive(altitude_m),
            Goal::ReachSpeed { speed_m_s } => positive(speed_m_s),
            Goal::ReachOrbit {
                altitude_m,
                tolerance_m,
            } => positive(altitude_m) && positive(tolerance_m),
            Goal::CarryPayload {
                payload_kg,
                altitude_m,
                tolerance_m,
            } => positive(payload_kg) && positive(altitude_m) && positive(tolerance_m),
        };
        if !goal_ok {
            return Err(MissionError::BadGoal);
        }
        if let Judge::WithinTime { seconds } = self.judge
            && !positive(seconds)
        {
            return Err(MissionError::BadJudge);
        }
        if self.build.mass_limit_kg.is_some_and(|v| !positive(v))
            || self.build.budget.is_some_and(|v| !positive(v))
        {
            return Err(MissionError::BadLimit);
        }
        if self.hints.len() > 3 {
            return Err(MissionError::TooManyHints(self.hints.len()));
        }
        if self.deadline.as_deref().is_some_and(|d| !is_date(d)) {
            return Err(MissionError::BadDeadline);
        }
        Ok(())
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Hash of everything that decides a result: the build rules, place,
    /// laws, goal and judge. The title, brief, hints and deadline can be
    /// reworded without making earlier runs belong to another mission.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        let rules = (
            &self.build,
            &self.place,
            &self.laws,
            &self.goal,
            &self.judge,
        );
        let mut h = StateHasher::default();
        h.bytes(serde_json::to_string(&rules).unwrap_or_default().as_bytes());
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST_ORBIT: &str = include_str!("../../../assets/missions/first_orbit.json");

    #[test]
    fn the_first_mission_parses_and_round_trips() {
        let m = MissionFile::parse(FIRST_ORBIT).expect("parses");
        assert_eq!(
            m.goal,
            Goal::ReachOrbit {
                altitude_m: 300_000.0,
                tolerance_m: 20_000.0
            }
        );
        assert_eq!(MissionFile::parse(&m.to_json()).unwrap(), m);
    }

    /// Swapping one slot keeps every other slot, and the file stays valid.
    #[test]
    fn swapping_one_slot_is_still_a_mission() {
        let m = MissionFile::parse(FIRST_ORBIT).unwrap();
        let mut half_gravity = m.clone();
        half_gravity.laws.gravity_scale = 0.5;
        let mut fewest = m.clone();
        fewest.judge = Judge::FewestParts;
        for swapped in [half_gravity, fewest] {
            let again = MissionFile::parse(&swapped.to_json()).unwrap();
            assert_eq!(again.build, m.build);
            assert_eq!(again.place, m.place);
            assert_eq!(again.goal, m.goal);
        }
    }

    #[test]
    fn rewording_keeps_the_hash_and_rules_change_it() {
        let m = MissionFile::parse(FIRST_ORBIT).unwrap();
        let mut reworded = m.clone();
        reworded.title = "Orbit, take two".into();
        reworded.hints.clear();
        reworded.deadline = Some("2027-03-31".into());
        assert_eq!(reworded.content_hash(), m.content_hash());
        let mut harder = m.clone();
        harder.laws.gravity_scale = 1.5;
        assert_ne!(harder.content_hash(), m.content_hash());
        assert!(is_date("2027-03-31"));
        assert!(!is_date("2027-13-01"));
    }

    #[test]
    fn refuses_what_it_should() {
        let m = MissionFile::parse(FIRST_ORBIT).unwrap();
        let check = |f: &dyn Fn(&mut MissionFile)| {
            let mut x = m.clone();
            f(&mut x);
            MissionFile::parse(&x.to_json()).unwrap_err()
        };
        assert_eq!(check(&|x| x.title = " ".into()), MissionError::EmptyTitle);
        assert_eq!(
            check(&|x| x.laws.gravity_scale = 0.0),
            MissionError::BadLaw("gravity")
        );
        assert_eq!(
            check(&|x| x.laws.air_density_scale = 11.0),
            MissionError::BadLaw("air density")
        );
        assert_eq!(
            check(&|x| x.goal = Goal::ReachAltitude { altitude_m: -5.0 }),
            MissionError::BadGoal
        );
        assert_eq!(
            check(&|x| x.judge = Judge::WithinTime { seconds: 0.0 }),
            MissionError::BadJudge
        );
        assert_eq!(
            check(&|x| x.build.mass_limit_kg = Some(0.0)),
            MissionError::BadLimit
        );
        assert_eq!(
            check(&|x| x.hints = vec!["a".into(); 4]),
            MissionError::TooManyHints(4)
        );
        assert_eq!(
            check(&|x| x.deadline = Some("31/03/2027".into())),
            MissionError::BadDeadline
        );
        assert_eq!(
            MissionFile::parse(&FIRST_ORBIT.replace("\"schema\": 1", "\"schema\": 3")),
            Err(MissionError::TooNew(3))
        );
        assert_eq!(
            MissionFile::parse(&FIRST_ORBIT.replace("sandbox-mission", "sandbox-craft")),
            Err(MissionError::NotAMission)
        );
    }
}
