//! The goal idea bank: ready-made challenges by topic and level, each one a
//! mission the goal editor can open, change and play.

use sandbox_formats::mission::{Build, Goal, Judge, Laws, MissionFile, Place, Share, Vehicle};
use serde::{Deserialize, Serialize};

/// A challenge idea.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Idea {
    pub id: String,
    pub title: String,
    /// What it teaches: forces, energy, orbits, design or worlds.
    pub topic: String,
    /// 1 starter, 2 stretch, 3 expert.
    pub level: u8,
    pub brief: String,
    pub goal: Goal,
    pub judge: Judge,
    pub gravity_scale: f64,
    pub air_density_scale: f64,
    pub mass_limit_kg: Option<f64>,
    pub budget: Option<f64>,
    pub allow_autopilot: bool,
    pub hints: Vec<String>,
}

impl Idea {
    /// The idea as a mission file the app can fly and judge.
    #[must_use]
    pub fn mission(&self) -> MissionFile {
        MissionFile {
            format: "sandbox-mission".into(),
            schema: 1,
            title: self.title.clone(),
            brief: self.brief.clone(),
            build: Build {
                vehicle: Vehicle::Rocket,
                allowed_parts: Vec::new(),
                allowed_propellants: Vec::new(),
                mass_limit_kg: self.mass_limit_kg,
                budget: self.budget,
                start_craft: None,
                allow_autopilot: self.allow_autopilot,
            },
            place: Place {
                world: "compact".into(),
                body: "Earth".into(),
                site: "equator_pad".into(),
            },
            laws: Laws {
                gravity_scale: self.gravity_scale,
                air_density_scale: self.air_density_scale,
            },
            goal: self.goal.clone(),
            judge: self.judge.clone(),
            share: Share::Replay,
            hints: self.hints.clone(),
            deadline: None,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn idea(
    id: &str,
    title: &str,
    topic: &str,
    level: u8,
    brief: &str,
    goal: Goal,
    judge: Judge,
    laws: (f64, f64),
    limits: (Option<f64>, Option<f64>),
    autopilot: bool,
    hints: &[&str],
) -> Idea {
    Idea {
        id: id.into(),
        title: title.into(),
        topic: topic.into(),
        level,
        brief: brief.into(),
        goal,
        judge,
        gravity_scale: laws.0,
        air_density_scale: laws.1,
        mass_limit_kg: limits.0,
        budget: limits.1,
        allow_autopilot: autopilot,
        hints: hints.iter().map(|h| (*h).to_string()).collect(),
    }
}

fn alt(km: f64) -> Goal {
    Goal::ReachAltitude {
        altitude_m: km * 1000.0,
    }
}
fn orbit(km: f64, tol_km: f64) -> Goal {
    Goal::ReachOrbit {
        altitude_m: km * 1000.0,
        tolerance_m: tol_km * 1000.0,
    }
}
fn speed(m_s: f64) -> Goal {
    Goal::ReachSpeed { speed_m_s: m_s }
}
fn payload(kg: f64, km: f64, tol_km: f64) -> Goal {
    Goal::CarryPayload {
        payload_kg: kg,
        altitude_m: km * 1000.0,
        tolerance_m: tol_km * 1000.0,
    }
}

const EARTH: (f64, f64) = (1.0, 1.0);
const FREE: (Option<f64>, Option<f64>) = (None, None);

/// Every idea, starters first within each topic.
#[must_use]
pub fn all() -> Vec<Idea> {
    use Judge::{FewestParts, LeastMass, PassFail, WithinTime};
    vec![
        idea(
            "hop_10",
            "Ten-kilometre hop",
            "forces",
            1,
            "Get any rocket 10 km up.",
            alt(10.0),
            PassFail,
            EARTH,
            FREE,
            true,
            &[
                "Thrust must beat weight to leave the pad.",
                "Check the thrust-to-weight number in the builder: it must be over 1.",
                "One tank and one booster engine is enough.",
            ],
        ),
        idea(
            "edge_of_space",
            "Edge of space",
            "forces",
            1,
            "Cross the Kármán line, 100 km up, where space begins.",
            alt(100.0),
            PassFail,
            EARTH,
            FREE,
            true,
            &[
                "Air slows you most low down: climb straight up first.",
                "More propellant means more mass to lift too.",
                "A second stage drops the empty tank's weight.",
            ],
        ),
        idea(
            "sound_barrier",
            "Break the sound barrier",
            "forces",
            1,
            "Fly faster than sound: 343 m/s at sea level.",
            speed(343.0),
            PassFail,
            EARTH,
            FREE,
            false,
            &[
                "Speed comes from thrust minus drag and weight.",
                "A nose cone cuts the drag.",
                "Keep the engine burning: you'll pass Mach 1 low down.",
            ],
        ),
        idea(
            "light_hop",
            "Lightest to 50 km",
            "design",
            2,
            "Reach 50 km with the lightest rocket you can.",
            alt(50.0),
            LeastMass,
            EARTH,
            FREE,
            true,
            &[
                "Every kilogram on the pad must be lifted.",
                "Fill tanks only as much as you need.",
                "A small engine on a short tank can do it.",
            ],
        ),
        idea(
            "few_parts",
            "Fewest parts to space",
            "design",
            2,
            "Reach 100 km with as few parts as possible.",
            alt(100.0),
            FewestParts,
            EARTH,
            FREE,
            true,
            &[
                "Fins and nose cones help but count as parts.",
                "Bigger tanks mean fewer tanks.",
                "Try one long tank on one booster.",
            ],
        ),
        idea(
            "quick_climb",
            "Fast climb",
            "forces",
            2,
            "Reach 30 km within 60 seconds.",
            alt(30.0),
            WithinTime { seconds: 60.0 },
            EARTH,
            FREE,
            false,
            &[
                "Acceleration is net force over mass.",
                "A high thrust-to-weight ratio climbs faster.",
                "Too fast low down means huge drag: find the balance.",
            ],
        ),
        idea(
            "first_orbit",
            "First orbit",
            "orbits",
            2,
            "Reach a stable orbit 300 km up.",
            orbit(300.0, 20.0),
            PassFail,
            EARTH,
            (Some(80_000.0), None),
            true,
            &[
                "An orbit is falling around Earth fast enough to keep missing it.",
                "Turn east as you climb: orbit needs about 7.7 km/s sideways.",
                "Raise the high point to 300 km, coast, then burn sideways at the top.",
            ],
        ),
        idea(
            "low_orbit_light",
            "Light orbiter",
            "orbits",
            3,
            "Reach a 250 km orbit with the lightest rocket.",
            orbit(250.0, 30.0),
            LeastMass,
            EARTH,
            FREE,
            true,
            &[
                "Staging is the key to orbit.",
                "The upper stage should be small and efficient.",
                "Hydrogen engines give more push per kilogram of fuel.",
            ],
        ),
        idea(
            "hand_orbit",
            "Orbit by hand",
            "orbits",
            3,
            "Reach orbit with no autopilot.",
            orbit(300.0, 50.0),
            PassFail,
            EARTH,
            FREE,
            false,
            &[
                "Start turning east at about 1 km up.",
                "Lie almost flat by 40 km.",
                "Watch the high point: cut the engine at 300 km and coast.",
            ],
        ),
        idea(
            "satellite_drop",
            "Deliver a satellite",
            "orbits",
            3,
            "Carry a 500 kg payload to a 400 km orbit.",
            payload(500.0, 400.0, 40.0),
            PassFail,
            EARTH,
            FREE,
            true,
            &[
                "The payload is dead weight until orbit.",
                "You need more fuel than for an empty orbit.",
                "Put the probe core on top of the upper stage.",
            ],
        ),
        idea(
            "budget_space",
            "Space on a budget",
            "design",
            2,
            "Reach 100 km for under 200 000 credits.",
            alt(100.0),
            PassFail,
            EARTH,
            (None, Some(200_000.0)),
            true,
            &[
                "The builder shows the cost of each part.",
                "Aluminium is cheaper than titanium or carbon fibre.",
                "Do you need all that fuel?",
            ],
        ),
        idea(
            "moon_gravity",
            "Low-gravity hop",
            "worlds",
            1,
            "On a world with a sixth of Earth's gravity, reach 100 km.",
            alt(100.0),
            LeastMass,
            (0.165, 1.0),
            FREE,
            true,
            &[
                "Weight falls with gravity; mass does not.",
                "A tiny engine is enough here.",
                "Air still drags: the air is kept as Earth's.",
            ],
        ),
        idea(
            "no_air",
            "No air at all",
            "worlds",
            2,
            "Reach orbit on an Earth with no atmosphere.",
            orbit(200.0, 30.0),
            LeastMass,
            (1.0, 0.0001),
            FREE,
            true,
            &[
                "No air means no drag and no heating.",
                "You can turn east almost at once.",
                "Compare it with real Earth in the rules workbench.",
            ],
        ),
        idea(
            "thick_air",
            "Thick air",
            "worlds",
            2,
            "Reach 50 km through air three times as dense.",
            alt(50.0),
            PassFail,
            (1.0, 3.0),
            FREE,
            true,
            &[
                "Drag grows with air density.",
                "Streamline the rocket: a nose cone matters more now.",
                "Climb straight up through the thick air first.",
            ],
        ),
        idea(
            "heavy_world",
            "Heavy world",
            "worlds",
            3,
            "Reach 100 km with gravity 1.5 times Earth's.",
            alt(100.0),
            PassFail,
            (1.5, 1.0),
            FREE,
            true,
            &[
                "Weight is 1.5 times greater, so thrust must be too.",
                "Check thrust-to-weight above 1.5 at launch.",
                "More stages help on heavy worlds.",
            ],
        ),
        idea(
            "mach_3",
            "Mach 3",
            "energy",
            2,
            "Reach 1 000 m/s.",
            speed(1000.0),
            PassFail,
            EARTH,
            FREE,
            true,
            &[
                "Kinetic energy grows with the square of speed.",
                "Climb out of the thick air before going fast.",
                "Stage when the first tank runs dry.",
            ],
        ),
        idea(
            "escape_speed",
            "Towards escape",
            "energy",
            3,
            "Reach 9 000 m/s.",
            speed(9000.0),
            PassFail,
            EARTH,
            FREE,
            true,
            &[
                "Escape speed from Earth is 11.2 km/s.",
                "The rocket equation: speed depends on the mass ratio.",
                "Three stages, with an efficient top stage.",
            ],
        ),
        idea(
            "big_payload",
            "Heavy lifter",
            "design",
            3,
            "Carry 2 000 kg to a 300 km orbit.",
            payload(2000.0, 300.0, 40.0),
            LeastMass,
            EARTH,
            FREE,
            true,
            &[
                "Payload mass multiplies the fuel you need.",
                "Use the strongest booster for the first stage.",
                "Keep the upper stage light.",
            ],
        ),
    ]
}

/// The idea with `id`.
#[must_use]
pub fn find(id: &str) -> Option<Idea> {
    all().into_iter().find(|i| i.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_idea_is_a_valid_mission_with_three_hints() {
        let all = all();
        assert!(all.len() >= 18);
        for i in &all {
            let m = i.mission();
            assert!(m.check().is_ok(), "{}: {:?}", i.id, m.check());
            assert_eq!(i.hints.len(), 3, "{}", i.id);
            assert!((1..=3).contains(&i.level));
            assert!(["forces", "energy", "orbits", "design", "worlds"].contains(&i.topic.as_str()));
            assert_eq!(MissionFile::parse(&m.to_json()).ok().as_ref(), Some(&m));
        }
        let mut ids: Vec<&str> = all.iter().map(|i| i.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all.len(), "ids are unique");
    }
}
