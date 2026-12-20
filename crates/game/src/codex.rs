//! The codex and badges. Codex pages explain an idea the moment the player
//! meets it in play (a stall unlocks the page on lift and stalls); badges
//! mark what they have done. Both come from one list of events the app
//! records, with counts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Things that happen in play. The app records these by name.
pub const EVENTS: &[&str] = &[
    "launch",
    "max_q",
    "space",
    "orbit",
    "broke_up",
    "staged",
    "lab_reaction",
    "lab_propellant",
    "satellite_run",
    "docked",
    "bumped",
    "stalled",
    "flew_aircraft",
    "rover_arrived",
    "rover_tipped",
    "compared_rules",
    "solar_system",
    "night_launch",
    "contract_done",
    "program_flew",
    "own_mission",
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Page {
    pub id: &'static str,
    pub title: &'static str,
    pub topic: &'static str,
    pub body: &'static str,
    /// The key relation, in words and symbols; empty for none.
    pub formula: &'static str,
    /// The event that unlocks it.
    pub unlocked_by: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Badge {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub event: &'static str,
    /// How many times the event must happen.
    pub times: u32,
}

pub const PAGES: &[Page] = &[
    Page {
        id: "thrust",
        title: "Thrust and weight",
        topic: "Forces",
        unlocked_by: "launch",
        body: "A rocket leaves the pad only when its engines push harder than gravity pulls. The builder's thrust-to-weight number must be above 1; above 1.3 it climbs briskly.",
        formula: "a = (thrust − weight − drag) ÷ mass",
    },
    Page {
        id: "max_q",
        title: "Max-q",
        topic: "Forces",
        unlocked_by: "max_q",
        body: "The air pushes hardest on a rocket a minute or so after launch: it is going fast while the air is still thick. Engineers throttle down through max-q so the rocket is not crushed.",
        formula: "q = ½ ρ v²",
    },
    Page {
        id: "karman",
        title: "Where space begins",
        topic: "Worlds",
        unlocked_by: "space",
        body: "By convention space starts at 100 km, the Kármán line. The air there is a millionth as dense as at sea level, too thin for wings to hold anything up.",
        formula: "",
    },
    Page {
        id: "orbit",
        title: "What an orbit is",
        topic: "Orbits",
        unlocked_by: "orbit",
        body: "An orbit is a fall that keeps missing the ground. Going sideways fast enough, about 7.7 km/s at 300 km, the Earth curves away as fast as you fall towards it.",
        formula: "v = √(GM ÷ r)",
    },
    Page {
        id: "structure",
        title: "Why rockets break",
        topic: "Design",
        unlocked_by: "broke_up",
        body: "A part fails when the squeeze along it plus the bending across it uses up its strength. Turning hard in thick air bends the rocket most; stronger materials or a gentler turn fix it.",
        formula: "compression share + bending share < 1",
    },
    Page {
        id: "staging",
        title: "Staging",
        topic: "Design",
        unlocked_by: "staged",
        body: "Dropping an empty tank means the engines no longer push its weight. Each stage starts lighter, so the same fuel buys more speed.",
        formula: "Δv = vₑ ln(m₀ ÷ m₁)",
    },
    Page {
        id: "reactions",
        title: "Reactions and energy",
        topic: "Chemistry",
        unlocked_by: "lab_reaction",
        body: "Burning breaks bonds in the fuel and oxygen and makes stronger ones in water and carbon dioxide; the difference comes out as heat. That heat is what pushes a rocket.",
        formula: "ΔH = Σ bonds broken − Σ bonds made",
    },
    Page {
        id: "propellants",
        title: "Choosing propellants",
        topic: "Chemistry",
        unlocked_by: "lab_propellant",
        body: "A good propellant burns hot and makes light exhaust molecules. Hydrogen and oxygen make water, the lightest exhaust, so they give the most push per kilogram.",
        formula: "Isp ∝ √(T ÷ M)",
    },
    Page {
        id: "eclipse",
        title: "Power in the shadow",
        topic: "Orbits",
        unlocked_by: "satellite_run",
        body: "A low satellite spends over a third of each orbit in the Earth's shadow. Its battery must carry it through, and its radiator must shed heat in the sun without freezing in the dark.",
        formula: "P_in − P_out = battery charge rate",
    },
    Page {
        id: "docking",
        title: "Steering in orbit",
        topic: "Orbits",
        unlocked_by: "docked",
        body: "Push towards a target ahead and you climb into a higher, slower orbit and fall behind it. Docking pilots close slowly along the line of the orbit and let the orbit do the work.",
        formula: "",
    },
    Page {
        id: "soft_capture",
        title: "Too fast to dock",
        topic: "Orbits",
        unlocked_by: "bumped",
        body: "Docking ports latch only at a gentle touch, under about 0.3 m/s. Faster, the two craft bounce apart or are damaged.",
        formula: "",
    },
    Page {
        id: "stall",
        title: "Lift and the stall",
        topic: "Forces",
        unlocked_by: "stalled",
        body: "A wing makes more lift as its nose rises, until the air can no longer follow the top of the wing. Past that angle, the stall, lift falls away suddenly.",
        formula: "L = ½ ρ v² S C_L",
    },
    Page {
        id: "flight",
        title: "The four forces",
        topic: "Forces",
        unlocked_by: "flew_aircraft",
        body: "In steady level flight lift balances weight and thrust balances drag. Change one and the aircraft climbs, sinks, speeds up or slows down.",
        formula: "",
    },
    Page {
        id: "grip",
        title: "Grip on a hill",
        topic: "Forces",
        unlocked_by: "rover_arrived",
        body: "Wheels grip by friction. On a slope the pull down the hill grows with the slope; when it beats the grip, the wheels slip. Both scale with gravity, so the steepest climbable hill is the same on the Moon.",
        formula: "tan θ ≤ μ",
    },
    Page {
        id: "tipping",
        title: "Tipping over",
        topic: "Forces",
        unlocked_by: "rover_tipped",
        body: "A vehicle tips when its centre of mass passes outside its wheels. A low, wide vehicle can stand on steeper ground.",
        formula: "tan θ = half wheelbase ÷ height of centre of mass",
    },
    Page {
        id: "laws",
        title: "Changing the rules",
        topic: "Worlds",
        unlocked_by: "compared_rules",
        body: "Gravity sets how hard climbing is; air sets how much drag and heating you meet. Comparing flights under different rules shows which one a design depends on.",
        formula: "",
    },
    Page {
        id: "solar_system",
        title: "The Solar System",
        topic: "Worlds",
        unlocked_by: "solar_system",
        body: "The planets move on ellipses with the Sun at one focus, faster when close. Mars and Earth line up every 26 months, which is when missions to Mars launch.",
        formula: "T² ∝ a³",
    },
    Page {
        id: "day_night",
        title: "Day and night",
        topic: "Worlds",
        unlocked_by: "night_launch",
        body: "The Earth turns once a day, so the Sun rises and sets. Climbing, the horizon drops, so a rocket launched before dawn flies into sunlight while the pad is still dark.",
        formula: "",
    },
    Page {
        id: "programs",
        title: "Programs fly rockets",
        topic: "Design",
        unlocked_by: "program_flew",
        body: "Real rockets are flown by programs that check sensors many times a second and change the throttle and steering. A good program waits for the right moment, not the right time.",
        formula: "",
    },
];

pub const BADGES: &[Badge] = &[
    Badge {
        id: "liftoff",
        title: "Lift-off",
        description: "Launch a rocket.",
        event: "launch",
        times: 1,
    },
    Badge {
        id: "regular",
        title: "Regular launcher",
        description: "Launch 10 rockets.",
        event: "launch",
        times: 10,
    },
    Badge {
        id: "astronaut",
        title: "Space",
        description: "Cross 100 km.",
        event: "space",
        times: 1,
    },
    Badge {
        id: "orbiter",
        title: "Orbiter",
        description: "Reach a stable orbit.",
        event: "orbit",
        times: 1,
    },
    Badge {
        id: "orbit_pro",
        title: "Orbit pro",
        description: "Reach orbit 5 times.",
        event: "orbit",
        times: 5,
    },
    Badge {
        id: "learner",
        title: "Learning from failure",
        description: "Have a rocket break apart, and look at why.",
        event: "broke_up",
        times: 1,
    },
    Badge {
        id: "chemist",
        title: "Chemist",
        description: "Watch a reaction on the bench.",
        event: "lab_reaction",
        times: 1,
    },
    Badge {
        id: "fuel_maker",
        title: "Fuel maker",
        description: "Keep a propellant of your own.",
        event: "lab_propellant",
        times: 1,
    },
    Badge {
        id: "docker",
        title: "Soft capture",
        description: "Dock with the target.",
        event: "docked",
        times: 1,
    },
    Badge {
        id: "pilot",
        title: "Pilot",
        description: "Fly an aircraft.",
        event: "flew_aircraft",
        times: 1,
    },
    Badge {
        id: "explorer",
        title: "Rover driver",
        description: "Drive a rover to the end of a course.",
        event: "rover_arrived",
        times: 1,
    },
    Badge {
        id: "rule_bender",
        title: "Rule bender",
        description: "Compare a flight under your own rules.",
        event: "compared_rules",
        times: 1,
    },
    Badge {
        id: "night_owl",
        title: "Night launch",
        description: "Launch after sunset.",
        event: "night_launch",
        times: 1,
    },
    Badge {
        id: "contractor",
        title: "Contractor",
        description: "Complete a career contract.",
        event: "contract_done",
        times: 1,
    },
    Badge {
        id: "agency",
        title: "Space agency",
        description: "Complete 5 contracts.",
        event: "contract_done",
        times: 5,
    },
    Badge {
        id: "coder",
        title: "Coder",
        description: "Fly a rocket with a block program.",
        event: "program_flew",
        times: 1,
    },
    Badge {
        id: "setter",
        title: "Challenge setter",
        description: "Make and fly your own challenge.",
        event: "own_mission",
        times: 1,
    },
];

/// What the player has done, by event, with counts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub events: BTreeMap<String, u32>,
}

/// What a recorded event unlocked.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Unlocked {
    pub pages: Vec<&'static str>,
    pub badges: Vec<&'static str>,
}

impl Profile {
    /// Counts `event` and returns what it newly unlocked.
    ///
    /// # Errors
    /// An unknown event name.
    pub fn record(&mut self, event: &str) -> Result<Unlocked, String> {
        if !EVENTS.contains(&event) {
            return Err(format!("no event called {event}"));
        }
        let n = self.events.entry(event.to_string()).or_insert(0);
        *n = n.saturating_add(1);
        let n = *n;
        Ok(Unlocked {
            pages: PAGES
                .iter()
                .filter(|p| p.unlocked_by == event && n == 1)
                .map(|p| p.id)
                .collect(),
            badges: BADGES
                .iter()
                .filter(|b| b.event == event && b.times == n)
                .map(|b| b.id)
                .collect(),
        })
    }

    #[must_use]
    pub fn count(&self, event: &str) -> u32 {
        self.events.get(event).copied().unwrap_or(0)
    }

    #[must_use]
    pub fn has_page(&self, p: &Page) -> bool {
        self.count(p.unlocked_by) > 0
    }

    #[must_use]
    pub fn has_badge(&self, b: &Badge) -> bool {
        self.count(b.event) >= b.times
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_and_badge_has_a_real_event() {
        for p in PAGES {
            assert!(EVENTS.contains(&p.unlocked_by), "{}", p.id);
        }
        for b in BADGES {
            assert!(EVENTS.contains(&b.event) && b.times >= 1, "{}", b.id);
        }
    }

    #[test]
    fn events_unlock_once_and_badges_at_their_count() {
        let mut p = Profile::default();
        let u = p.record("orbit").unwrap_or_default();
        assert_eq!(u.pages, vec!["orbit"]);
        assert_eq!(u.badges, vec!["orbiter"]);
        for _ in 0..3 {
            assert_eq!(p.record("orbit").unwrap_or_default(), Unlocked::default());
        }
        assert_eq!(
            p.record("orbit").unwrap_or_default().badges,
            vec!["orbit_pro"]
        );
        assert!(p.record("teleport").is_err());
        assert!(p.has_page(&PAGES[3]));
    }
}
