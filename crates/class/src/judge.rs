//! The judge: watches a flight moment by moment and says whether it met
//! the mission's goal, when, and its score.
//!
//! Goals that are reached once (an altitude, a speed) count from the first
//! moment they are reached. Orbit goals are a state: they count only if
//! the craft is in the right orbit when the run is handed in, and the time
//! they count from is when it last got there.

use sandbox_core::Tick;
use sandbox_core::flight::{Flight, LoadKind, Status};
use sandbox_core::rocket::EARTH_RADIUS_M;
use sandbox_core::vehicle::BodyKind;
use sandbox_formats::mission::{Goal, Judge};
use sandbox_orbits::Orbit;
use sandbox_sim::RAILS_FLOOR_M;
use sandbox_sim::plan::time_to_apsis;
use serde::{Deserialize, Serialize};

/// Points looked at along each stretch flown on rails, besides its ends
/// and its high and low points.
const RAILS_SAMPLES: u64 = 64;

/// Watches a flight for one goal.
#[derive(Clone, Debug)]
pub struct Tracker {
    goal: Goal,
    pub max_altitude_m: f64,
    pub max_speed_m_s: f64,
    /// When a reach goal was first met, or since when an orbit goal has
    /// held.
    pub met_at: Option<u64>,
}

impl Tracker {
    #[must_use]
    pub fn new(goal: Goal) -> Self {
        Tracker {
            goal,
            max_altitude_m: 0.0,
            max_speed_m_s: 0.0,
            met_at: None,
        }
    }

    /// Looks at the craft after a physics step.
    pub fn step(&mut self, f: &Flight) {
        self.point(f.tick.0, f.altitude_m(), f.velocity.length());
        self.orbit_state(f.tick.0, f);
    }

    /// Looks along a stretch on rails, from `f` (just before the jump) to
    /// tick `to`: the orbit is fixed, so whether it is the right orbit does
    /// not change, but the height and speed do.
    pub fn rails(&mut self, f: &Flight, orbit: &Orbit, to: u64) {
        let from = f.tick.0;
        let mut ticks: Vec<u64> = (0..=RAILS_SAMPLES)
            .map(|k| from + (to - from) * k / RAILS_SAMPLES)
            .collect();
        let now = f.tick.seconds();
        for high in [true, false] {
            if let Some(dt) = time_to_apsis(orbit, now, high) {
                let t = from + (dt / sandbox_core::STEP_SECONDS) as u64;
                if t <= to {
                    ticks.push(t);
                }
            }
        }
        for t in ticks {
            let (p, v) = orbit.state_at(Tick(t).seconds());
            self.point(t, p.length() - EARTH_RADIUS_M, v.length());
        }
        self.orbit_state(from, f);
    }

    fn point(&mut self, tick: u64, altitude_m: f64, speed_m_s: f64) {
        self.max_altitude_m = self.max_altitude_m.max(altitude_m);
        self.max_speed_m_s = self.max_speed_m_s.max(speed_m_s);
        let reached = match self.goal {
            Goal::ReachAltitude { altitude_m: want } => altitude_m >= want,
            Goal::ReachSpeed { speed_m_s: want } => speed_m_s >= want,
            Goal::ReachOrbit { .. } | Goal::CarryPayload { .. } => return,
        };
        if reached && self.met_at.is_none() {
            self.met_at = Some(tick);
        }
    }

    fn orbit_state(&mut self, tick: u64, f: &Flight) {
        let (want, tol, payload) = match self.goal {
            Goal::ReachOrbit {
                altitude_m,
                tolerance_m,
            } => (altitude_m, tolerance_m, 0.0),
            Goal::CarryPayload {
                payload_kg,
                altitude_m,
                tolerance_m,
            } => (altitude_m, tolerance_m, payload_kg),
            _ => return,
        };
        if in_orbit(f, want, tol) && payload_kg(f) >= payload {
            self.met_at.get_or_insert(tick);
        } else {
            self.met_at = None;
        }
    }

    /// Whether the goal is met at the end of the flight `f`.
    #[must_use]
    pub fn met(&self) -> bool {
        self.met_at.is_some()
    }
}

/// Whether the craft is flying on an orbit whose low and high points are
/// both within `tol` of `want`, and whose low point is above the air.
#[must_use]
pub fn in_orbit(f: &Flight, want: f64, tol: f64) -> bool {
    if f.status != Status::Flying {
        return false;
    }
    f.apsides_altitude_m()
        .is_some_and(|(low, high)| low >= (want - tol).max(RAILS_FLOOR_M) && high <= want + tol)
}

/// Mass of the payload parts still on the craft, kg.
#[must_use]
pub fn payload_kg(f: &Flight) -> f64 {
    f.vehicle
        .bodies
        .iter()
        .zip(&f.attached)
        .filter(|(b, a)| **a && b.kind == BodyKind::Payload)
        .map(|(b, _)| b.mass_kg())
        .sum()
}

/// What a run did, for the teacher's table.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub max_altitude_m: f64,
    pub max_speed_m_s: f64,
    /// Low and high point at the end, m above the surface, if on an orbit.
    pub low_m: Option<f64>,
    pub high_m: Option<f64>,
    pub launch_mass_kg: f64,
    pub parts: u32,
    pub stages: u32,
    pub cost: f64,
    /// Propellant pairs the engines burn, sorted.
    pub propellants: Vec<String>,
    /// Seconds from launch to hand-in.
    pub flight_s: f64,
    pub autopilot_s: f64,
    /// `flying`, `landed`, `crashed`, `broke_up` or `on_pad`.
    pub status: String,
    /// What broke, if anything, in words.
    pub failure: Option<String>,
}

/// The mark for one run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// Whether the server flew the run again and it ended exactly as handed in.
    pub verified: bool,
    pub passed: bool,
    /// Lower is better; `None` for pass-or-fail missions.
    pub score: Option<f64>,
    /// What the score measures: `launch mass, t`, `parts` or `seconds`.
    pub score_label: Option<String>,
    /// Seconds from launch to when the goal was met.
    pub goal_s: Option<f64>,
    /// One sentence for the teacher: what happened, or why it is not
    /// verified, or which rule it broke.
    pub summary: String,
    /// The craft's design hash, to spot identical designs.
    pub craft_hash: String,
    pub stats: Stats,
}

/// Status in the words the results use.
#[must_use]
pub fn status_word(s: Status) -> &'static str {
    match s {
        Status::OnPad => "on_pad",
        Status::Flying => "flying",
        Status::Landed => "landed",
        Status::Crashed => "crashed",
        Status::BrokeUp => "broke_up",
        Status::Failed => "failed",
    }
}

/// What broke, in words.
#[must_use]
pub fn failure_words(f: &Flight) -> Option<String> {
    let x = f.failure?;
    let part = f
        .vehicle
        .bodies
        .get(x.body)
        .map_or("a part", |b| b.name.as_str());
    let how = match x.kind {
        LoadKind::Compression => "crushed",
        LoadKind::Tension => "pulled apart",
        LoadKind::Bending => "bent",
    };
    Some(format!(
        "the {part} {how} at {:.0} s",
        Tick(x.tick.0).seconds()
    ))
}

/// The mark: whether the goal was met under the judge's rule, the score,
/// and a sentence saying what happened. `verified` and `craft_hash` are
/// passed through.
#[must_use]
pub fn mark(
    goal: &Goal,
    judge: &Judge,
    tracker: &Tracker,
    end: &Flight,
    stats: Stats,
    verified: bool,
    craft_hash: String,
) -> Outcome {
    let goal_s = tracker.met_at.map(|t| Tick(t).seconds());
    let mut passed = tracker.met();
    let (score, label) = match *judge {
        Judge::PassFail => (None, None),
        Judge::LeastMass => (Some(stats.launch_mass_kg / 1000.0), Some("launch mass, t")),
        Judge::FewestParts => (Some(f64::from(stats.parts)), Some("parts")),
        Judge::WithinTime { seconds } => {
            if goal_s.is_none_or(|s| s > seconds) {
                passed = false;
            }
            (goal_s, Some("seconds"))
        }
    };
    let score = if passed { score } else { None };
    let what = match *goal {
        Goal::ReachAltitude { altitude_m } => format!("reach {:.0} km", altitude_m / 1000.0),
        Goal::ReachSpeed { speed_m_s } => format!("reach {speed_m_s:.0} m/s"),
        Goal::ReachOrbit {
            altitude_m,
            tolerance_m,
        } => format!(
            "orbit at {:.0} ± {:.0} km",
            altitude_m / 1000.0,
            tolerance_m / 1000.0
        ),
        Goal::CarryPayload {
            payload_kg,
            altitude_m,
            ..
        } => format!(
            "carry {payload_kg:.0} kg to a {:.0} km orbit",
            altitude_m / 1000.0
        ),
    };
    let reached = match (stats.low_m, stats.high_m) {
        (Some(lo), Some(hi)) if end.status == Status::Flying && lo > 0.0 => format!(
            "ended on a {:.0} × {:.0} km orbit",
            lo / 1000.0,
            hi / 1000.0
        ),
        _ => format!(
            "climbed to {:.0} km and {:.0} m/s",
            stats.max_altitude_m / 1000.0,
            stats.max_speed_m_s
        ),
    };
    let summary = if passed {
        format!("Met the goal ({what}): {reached}.")
    } else if tracker.met() {
        format!("Met the goal ({what}) but not within the time limit: {reached}.")
    } else if let Some(broke) = &stats.failure {
        format!("Did not {what}: {broke}; it had {reached}.")
    } else {
        format!("Did not {what}: {reached}.")
    };
    Outcome {
        verified,
        passed,
        score,
        score_label: label.map(str::to_owned),
        goal_s,
        summary,
        craft_hash,
        stats,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_chem::Tables;
    use sandbox_core::flight::autopilot;

    #[test]
    fn an_orbit_goal_needs_the_orbit_at_the_end() {
        let craft = sandbox_parts::kit::kerosene_orbiter();
        let a = sandbox_parts::assemble(&craft, &Tables::builtin().unwrap()).unwrap();
        let mut f = Flight::new(a.vehicle, 3);
        let mut t = Tracker::new(Goal::ReachOrbit {
            altitude_m: 300_000.0,
            tolerance_m: 20_000.0,
        });
        let mut alt = Tracker::new(Goal::ReachAltitude {
            altitude_m: 100_000.0,
        });
        for _ in 0..(15 * 60 * 60) {
            let i = autopilot(&f, 300_000.0);
            f.step(i);
            t.step(&f);
            alt.step(&f);
        }
        assert!(t.met(), "{:?}", f.apsides_altitude_m());
        assert!(alt.met());
        assert!(alt.met_at < t.met_at);
        assert!(t.max_altitude_m > 280_000.0);
    }
}
