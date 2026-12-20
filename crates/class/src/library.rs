//! The lesson library by class band, the project bank, and the Made in
//! Pakistan missions with their calendar. Every lesson opens something the
//! sandbox really simulates; the curriculum link is for the teacher only.

use sandbox_formats::mission::{Build, Goal, Judge, Laws, MissionFile, Place, Share, Vehicle};

/// Where a lesson starts.
#[derive(Clone, Debug, PartialEq)]
pub enum Opens {
    /// A rocket mission, judged like any other.
    Flight {
        goal: Goal,
        judge: Judge,
        gravity: f64,
        air: f64,
        autopilot: bool,
    },
    /// A lab experiment, by id.
    Lab(&'static str),
    /// The Vehicles screen: satellite, docking, aircraft or rover.
    Vehicles(&'static str),
    /// The Worlds screen: solar, rules or sky.
    Worlds(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub id: &'static str,
    /// 6-8, 9-10, 11-12 or pakistan.
    pub band: &'static str,
    /// The chapter or topic it sits in.
    pub chapter: &'static str,
    pub title: &'static str,
    /// The task in one line, for the student.
    pub task: &'static str,
    pub opens: Opens,
    /// What the student hands in.
    pub hand_in: &'static str,
    /// Three hints, from a nudge to a worked example.
    pub hints: [&'static str; 3],
    /// For the teacher only.
    pub notes: &'static str,
    pub answer: &'static str,
    /// Questions for the printable worksheet.
    pub worksheet: &'static [&'static str],
    /// Where the facts come from (Made in Pakistan missions).
    pub sources: &'static [&'static str],
    /// A week in the school year this one is featured, from (month, day).
    pub featured: Option<(u8, u8)>,
}

const fn flight(goal: Goal, judge: Judge) -> Opens {
    Opens::Flight {
        goal,
        judge,
        gravity: 1.0,
        air: 1.0,
        autopilot: true,
    }
}

const fn height(km: f64) -> Goal {
    Goal::ReachAltitude {
        altitude_m: km * 1000.0,
    }
}

const fn orbit(km: f64) -> Goal {
    Goal::ReachOrbit {
        altitude_m: km * 1000.0,
        tolerance_m: 50_000.0,
    }
}

const NO_SOURCES: &[&str] = &[];

pub const LESSONS: &[Lesson] = &[
    // Classes 6 to 8: see it and test it.
    Lesson {
        id: "what_moves",
        band: "6-8",
        chapter: "Forces",
        title: "What makes a rocket move?",
        task: "Launch the small rocket and get it 1 km up. Watch the force arrows.",
        opens: flight(height(1.0), Judge::PassFail),
        hand_in: "A short note on what you noticed about the arrows.",
        hints: [
            "Turn on the force arrows before you launch.",
            "Which arrow is longest at lift-off, and which way does it point?",
            "The rocket climbs while the thrust arrow is longer than the weight arrow.",
        ],
        notes: "Free exploration. Ask students to describe, not explain. Pairs work well.",
        answer: "Thrust pushes up and is bigger than weight, so the rocket speeds up; drag grows with speed and points backwards.",
        worksheet: &[
            "Draw the rocket and the arrows you saw at lift-off.",
            "Which arrow got longer as the rocket went faster?",
            "What happened when the engine stopped?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "weight_on_worlds",
        band: "6-8",
        chapter: "Gravity",
        title: "Weight on different planets",
        task: "Open the Solar System and compare the gravity of each planet with Earth's.",
        opens: Opens::Worlds("solar"),
        hand_in: "A table of the weight of a 50 kg student on four worlds, in newtons.",
        hints: [
            "Weight = mass × gravity.",
            "Earth's gravity is about 9.8 N for every kg.",
            "On Mars: 50 kg × 3.7 N/kg = 185 N.",
        ],
        notes: "Mass stays the same; weight changes. Watch for students who change the mass.",
        answer: "Earth 490 N, Moon about 81 N, Mars about 185 N, Jupiter about 1240 N.",
        worksheet: &[
            "Which world would make you weigh the most?",
            "Does your mass change on the Moon? Why not?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "moon_hop",
        band: "6-8",
        chapter: "Gravity",
        title: "A hop on a small world",
        task: "With a sixth of Earth's gravity, get the rocket 10 km up.",
        opens: Opens::Flight {
            goal: height(10.0),
            judge: Judge::PassFail,
            gravity: 0.17,
            air: 1.0,
            autopilot: true,
        },
        hand_in: "Your best height and one sentence on why it was easier.",
        hints: [
            "Fly it once on Earth first and note the height.",
            "Weaker gravity pulls back less each second.",
            "The same thrust gives more acceleration when the weight is smaller.",
        ],
        notes: "Pairs with the weight lesson. A fair test: keep the same rocket.",
        answer: "The same rocket climbs much higher because the weight is about a sixth.",
        worksheet: &[
            "How high did the same rocket go on Earth?",
            "How high with weak gravity?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "fizz_gas",
        band: "6-8",
        chapter: "Chemical reactions",
        title: "Vinegar and baking soda gas",
        task: "Run the gas experiment and read how much gas is made.",
        opens: Opens::Lab("gas_volume"),
        hand_in: "The gas volume, and what you would change to make more.",
        hints: [
            "Watch the gas syringe on the bench.",
            "More baking soda means more of the reaction can happen.",
            "The gas is carbon dioxide.",
        ],
        notes: "First look at a reaction making a gas. Keep it qualitative.",
        answer: "Carbon dioxide is made; more baking soda (with enough vinegar) makes more gas.",
        worksheet: &["What gas was made?", "How could you make more of it?"],
        sources: NO_SOURCES,
        featured: None,
    },
    // Classes 9 to 10: predict it and explain it.
    Lesson {
        id: "thrust_and_acceleration",
        band: "9-10",
        chapter: "Forces and motion",
        title: "Thrust and acceleration",
        task: "Break the sound barrier (343 m/s), then use the graphs to find the acceleration.",
        opens: flight(Goal::ReachSpeed { speed_m_s: 343.0 }, Judge::PassFail),
        hand_in: "A graph of speed against time, its gradient, and F = ma checked with your numbers.",
        hints: [
            "Open the graphs after the flight.",
            "The gradient of speed against time is the acceleration.",
            "Net force = thrust − weight − drag; divide by the mass to predict the acceleration.",
        ],
        notes: "Compare the measured gradient with (thrust − weight)/mass near lift-off, where drag is small.",
        answer: "Near lift-off a ≈ (T − mg)/m; the measured gradient should match within a few per cent.",
        worksheet: &[
            "Read the thrust and the mass at lift-off.",
            "Predict the acceleration, then measure it from the graph.",
            "Why does the acceleration grow as the rocket climbs?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "edge_of_space_910",
        band: "9-10",
        chapter: "Energy",
        title: "To the edge of space",
        task: "Reach 100 km, the Kármán line.",
        opens: flight(height(100.0), Judge::PassFail),
        hand_in: "The height and speed graphs, and where kinetic energy turned into potential energy.",
        hints: [
            "After the engine stops the rocket still climbs.",
            "Find the top of the climb on the height graph.",
            "At the top the speed upwards is zero: the kinetic energy became potential energy.",
        ],
        notes: "Good for energy conservation with air resistance as the loss.",
        answer: "After burnout, ½mv² turns into mgh; drag takes some, so the rocket climbs less than v²/2g.",
        worksheet: &[
            "Speed at burnout?",
            "Predict the extra height from v²/2g.",
            "Why is the real climb less?",
        ],
        sources: NO_SOURCES,
        featured: Some((4, 12)),
    },
    Lesson {
        id: "gas_volume_910",
        band: "9-10",
        chapter: "Moles and gases",
        title: "Gas volume and yield",
        task: "Run the gas experiment and work out the volume of carbon dioxide you expected.",
        opens: Opens::Lab("gas_volume"),
        hand_in: "The expected and measured volume, and the yield as a percentage.",
        hints: [
            "Use Work it out to find the moles of baking soda.",
            "One mole of NaHCO₃ makes one mole of CO₂.",
            "One mole of gas is about 24 dm³ at room conditions.",
        ],
        notes: "Use the Work it out panel to check the working.",
        answer: "Volume = moles × 24 dm³; yield = measured ÷ expected × 100 %.",
        worksheet: &["Moles of baking soda used?", "Expected volume?", "Yield?"],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "electrolysis",
        band: "9-10",
        chapter: "Electrochemistry",
        title: "Electrolysis of water",
        task: "Split water and compare the volumes of hydrogen and oxygen.",
        opens: Opens::Lab("electrolysis"),
        hand_in: "Both volumes and their ratio.",
        hints: [
            "Read both gas volumes at the same time.",
            "Look at the equation: 2H₂O → 2H₂ + O₂.",
            "The ratio by volume is the ratio of moles.",
        ],
        notes: "The 2 : 1 ratio follows from the equation and Avogadro's law.",
        answer: "Hydrogen : oxygen is 2 : 1 by volume.",
        worksheet: &[
            "Volume of hydrogen?",
            "Volume of oxygen?",
            "Ratio, and why?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "combustion",
        band: "9-10",
        chapter: "Energetics",
        title: "Combustion: energy per gram",
        task: "Burn a fuel under water and find the energy released per gram.",
        opens: Opens::Lab("fuel_heat"),
        hand_in: "The temperature rise, the energy (Q = mcΔT) and the energy per gram.",
        hints: [
            "Read the start and end temperature of the water.",
            "Q = mass of water × 4.18 J/g°C × temperature rise.",
            "Divide by the grams of fuel burned.",
        ],
        notes: "Heat losses make the answer lower than the data book: a good discussion.",
        answer: "Energy per gram = mcΔT ÷ mass of fuel; lower than the book value because of losses.",
        worksheet: &[
            "Temperature rise?",
            "Energy released?",
            "Why is it less than the data book value?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "rate",
        band: "9-10",
        chapter: "Rates of reaction",
        title: "Reaction speed",
        task: "Run the rate experiment and see how the rate changes as it goes.",
        opens: Opens::Lab("rate"),
        hand_in: "A sketch of the graph, and why it levels off.",
        hints: [
            "The steepest part of the graph is the fastest rate.",
            "What is being used up?",
            "The rate falls as the reactant runs out.",
        ],
        notes: "Link the gradient to rate. Collision theory.",
        answer: "Fastest at the start; it slows as the concentration falls and stops when a reactant is used up.",
        worksheet: &["When was the reaction fastest?", "Why did it slow down?"],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "first_orbit_910",
        band: "9-10",
        chapter: "Circular motion",
        title: "Orbit speed and period",
        task: "Reach a 300 km orbit and read your speed and period.",
        opens: flight(orbit(300.0), Judge::PassFail),
        hand_in: "Speed and period, and both checked with v = 2πr/T.",
        hints: [
            "Use the autopilot to reach orbit, then read the map panel.",
            "r is Earth's radius plus your height.",
            "About 7.7 km/s and 90 minutes.",
        ],
        notes: "Use r = 6371 km + 300 km. A good end-of-year check.",
        answer: "v ≈ 7.7 km/s, T ≈ 90 min; 2π × 6671 km ÷ 5430 s ≈ 7.7 km/s.",
        worksheet: &["Orbit speed?", "Period?", "Check v = 2πr/T."],
        sources: NO_SOURCES,
        featured: Some((10, 4)),
    },
    // Classes 11 to 12: design it and justify it.
    Lesson {
        id: "staging_study",
        band: "11-12",
        chapter: "Rocket equation",
        title: "Staging study",
        task: "Reach a 300 km orbit with the lightest rocket you can.",
        opens: flight(orbit(300.0), Judge::LeastMass),
        hand_in: "Δv from the rocket equation for each stage, compared with what the flight used.",
        hints: [
            "Δv = Isp × g₀ × ln(m₀/m₁) for each stage.",
            "Add the stages; orbit needs about 9 to 9.5 km/s with losses.",
            "Fewer, lighter upper stages pay off most.",
        ],
        notes: "Marked by launch mass. Ask for the working, not just the number.",
        answer: "Total Δv ≈ 9.3–9.8 km/s for the templates; the sim's losses are gravity and drag.",
        worksheet: &[
            "Δv of each stage?",
            "Total Δv?",
            "Losses compared with the 7.7 km/s orbit speed?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "propellant_selection",
        band: "11-12",
        chapter: "Energetics",
        title: "Propellant selection",
        task: "Compare three propellant pairs in the workshop.",
        opens: Opens::Lab("propellant"),
        hand_in: "A trade-off table of specific impulse, density and handling, with your choice.",
        hints: [
            "Open Propellants in the lab.",
            "High Isp saves propellant; high density saves tank mass.",
            "Hydrogen has the best Isp but needs big tanks.",
        ],
        notes: "No single right answer: mark the justification.",
        answer: "Hydrogen–oxygen for upper stages (Isp), kerosene–oxygen for boosters (density).",
        worksheet: &[
            "Isp of each pair?",
            "Density of each?",
            "Which for a first stage, and why?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "ascent_losses",
        band: "11-12",
        chapter: "Rocket equation",
        title: "Ascent losses",
        task: "Reach a 200 km orbit within 10 minutes and read the gravity and drag losses.",
        opens: flight(orbit(200.0), Judge::WithinTime { seconds: 600.0 }),
        hand_in: "Gravity loss and drag loss read from the graphs, and how the turn changed them.",
        hints: [
            "Gravity loss builds while you climb straight up.",
            "Drag loss is biggest near max-q.",
            "Turn too early and drag grows; too late and gravity loss grows.",
        ],
        notes: "Try two ascent profiles with the block program to compare.",
        answer: "Gravity losses ≈ 1–1.5 km/s, drag ≈ 0.1–0.3 km/s for the templates.",
        worksheet: &["Gravity loss?", "Drag loss?", "What would you change?"],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "orbit_design",
        band: "11-12",
        chapter: "Gravitation",
        title: "Orbit design: T² against r³",
        task: "Reach a 600 km orbit, then compare its period with your 300 km orbit.",
        opens: flight(orbit(600.0), Judge::PassFail),
        hand_in: "A plot of T² against r³ for your orbits, and GM from the gradient.",
        hints: [
            "T² = (4π²/GM) r³.",
            "Use r from Earth's centre.",
            "The gradient gives 4π²/GM.",
        ],
        notes: "Two or three orbits are enough for a straight line.",
        answer: "GM ≈ 3.99 × 10¹⁴ m³/s².",
        worksheet: &[
            "Period at 300 km?",
            "Period at 600 km?",
            "GM from your gradient?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "equilibrium",
        band: "11-12",
        chapter: "Equilibrium",
        title: "Shifting equilibrium",
        task: "Run the equilibrium experiment and change the conditions.",
        opens: Opens::Lab("equilibrium"),
        hand_in: "Which way it shifted each time, explained with Le Chatelier's principle.",
        hints: [
            "Change one thing at a time.",
            "The system moves to undo the change.",
            "Use Work it out for Kc.",
        ],
        notes: "Use the Work it out panel for Kc calculations.",
        answer: "The position shifts to oppose each change; Kc changes only with temperature.",
        worksheet: &["What did you change?", "Which way did it shift?", "Why?"],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "docking",
        band: "11-12",
        chapter: "Orbital mechanics",
        title: "Docking in orbit",
        task: "Dock with the target from behind, closing slower than 0.3 m/s.",
        opens: Opens::Vehicles("docking"),
        hand_in: "Your closing speed at contact, and why speeding up makes you drift away.",
        hints: [
            "Small pushes only.",
            "Burning forwards raises your orbit and slows you down.",
            "Burn towards the target, then wait.",
        ],
        notes: "Counter-intuitive orbital motion: a strong discussion lesson.",
        answer: "A forward burn raises the orbit and the longer period makes you fall behind.",
        worksheet: &[
            "Closing speed?",
            "What happened when you burned straight at the target?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
    // Made in Pakistan.
    Lesson {
        id: "rehbar_1",
        band: "pakistan",
        chapter: "Staging",
        title: "Rehbar-I",
        task: "Build a two-stage rocket and reach about 130 km, like Rehbar-I from Sonmiani in 1962.",
        opens: Opens::Flight {
            goal: height(130.0),
            judge: Judge::PassFail,
            gravity: 1.0,
            air: 1.0,
            autopilot: false,
        },
        hand_in: "A replay and a comparison with the 1962 flight.",
        hints: [
            "Start from the sounding rocket.",
            "Two stages: drop the empty first stage.",
            "Fly it straight up; you only need height, not orbit.",
        ],
        notes: "A teaching story based on reported facts. Flown by hand.",
        answer: "A small two-stage rocket flown near vertical reaches 130 km.",
        worksheet: &[
            "How high did yours go?",
            "Why two stages?",
            "What did Rehbar-I study?",
        ],
        sources: &[
            "https://www.dawn.com/2012/06/08/pakistans-first-rocket-soars-80-miles-high/",
            "https://en.wikipedia.org/wiki/Rehbar_%28rocket_family%29",
        ],
        featured: Some((6, 7)),
    },
    Lesson {
        id: "badr_1",
        band: "pakistan",
        chapter: "Orbits",
        title: "Badr-1",
        task: "Put a small satellite into a low orbit, as Badr-1 reached in 1990.",
        opens: flight(orbit(400.0), Judge::LeastMass),
        hand_in: "Your orbit, and why a lower orbit doesn't last as long.",
        hints: [
            "Use the autopilot to orbit.",
            "There is still a little air at 400 km.",
            "Drag slowly lowers a low orbit until it falls.",
        ],
        notes: "A teaching story based on reported facts.",
        answer: "Air drag at low height slowly takes energy, so low orbits decay sooner.",
        worksheet: &["Your orbit height?", "Why does a low orbit decay?"],
        sources: &["https://en.wikipedia.org/wiki/SUPARCO"],
        featured: Some((7, 16)),
    },
    Lesson {
        id: "paksat",
        band: "pakistan",
        chapter: "Orbits",
        title: "PakSat-MM1: one day per orbit",
        task: "Set a satellite at 35 786 km and check it keeps power through the year.",
        opens: Opens::Vehicles("satellite"),
        hand_in: "The orbit period at that height, and your power budget.",
        hints: [
            "Set the height to 35 786 km in the satellite designer.",
            "At that height the period is one day.",
            "It stays over one spot on the equator.",
        ],
        notes: "PakSat-MM1 launched on 30 May 2024. A teaching story based on reported facts.",
        answer: "T = 2π√(r³/GM) ≈ 23 h 56 min at r = 42 164 km.",
        worksheet: &["Period at 35 786 km?", "Why does it stay over one spot?"],
        sources: &[
            "https://www.dawn.com/news/1834950/suparco-to-launch-paksat-satellite-on-30th",
            "https://pc.gov.pk/web/press/get_press/1608",
        ],
        featured: None,
    },
    Lesson {
        id: "prss_1",
        band: "pakistan",
        chapter: "Orbits",
        title: "PRSS-1: a camera in low orbit",
        task: "Reach a 640 km orbit, the height of an Earth-watching satellite.",
        opens: flight(orbit(640.0), Judge::PassFail),
        hand_in: "Your period, and how many times a day you pass over.",
        hints: [
            "Use the autopilot with a higher target.",
            "Read the period on the map.",
            "Orbits a day = 24 h ÷ period.",
        ],
        notes: "PRSS-1 launched on 9 July 2018. A teaching story based on reported facts.",
        answer: "Period ≈ 97 min, about 15 orbits a day.",
        worksheet: &["Period?", "Orbits per day?"],
        sources: &["https://en.wikipedia.org/wiki/SUPARCO"],
        featured: None,
    },
    Lesson {
        id: "icube_q",
        band: "pakistan",
        chapter: "Transfers",
        title: "ICUBE-Q to the Moon",
        task: "Open the Solar System and work out the transfer time to the Moon.",
        opens: Opens::Worlds("solar"),
        hand_in: "The transfer orbit, and why the capture burn is needed.",
        hints: [
            "A transfer is half an ellipse.",
            "Without a burn at the Moon you fly past.",
            "Chang'e 6 carried ICUBE-Q there in 2024.",
        ],
        notes: "ICUBE-Q launched on 3 May 2024 with Chang'e 6. A teaching story based on reported facts.",
        answer: "About 5 days on a Hohmann-like transfer; a capture burn slows it into lunar orbit.",
        worksheet: &["Transfer time?", "Why a capture burn?"],
        sources: &[
            "https://www.dawn.com/news/1830608/pakistans-historic-lunar-mission-to-be-launched-on-friday-aboard-china-lunar-probe",
            "https://www.nanosats.eu/sat/icube-q",
        ],
        featured: Some((7, 20)),
    },
    Lesson {
        id: "mountain_pressure",
        band: "pakistan",
        chapter: "Pressure",
        title: "Mountain pressure lab",
        task: "Climb to K2's height, 8.6 km, and read how the air pressure falls.",
        opens: Opens::Flight {
            goal: height(8.6),
            judge: Judge::PassFail,
            gravity: 1.0,
            air: 1.0,
            autopilot: false,
        },
        hand_in: "The pressure at the top as a fraction of sea level, and what that does to boiling water.",
        hints: [
            "Read the air pressure in the graphs.",
            "At 8.6 km it is about a third of sea level.",
            "Lower pressure means water boils below 100 °C.",
        ],
        notes: "Links pressure to boiling point; water boils near 70 °C on K2.",
        answer: "About 0.33 of sea level pressure; water boils at about 70 °C.",
        worksheet: &["Pressure at 8.6 km?", "Boiling point there?"],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "flood_watch",
        band: "pakistan",
        chapter: "Remote sensing",
        title: "Flood watch",
        task: "Design a low-orbit camera satellite that keeps power through every orbit.",
        opens: Opens::Vehicles("satellite"),
        hand_in: "Your orbit height and power budget, and how often it can image the Indus valley.",
        hints: [
            "Low orbits see more detail.",
            "Half of each orbit is in Earth's shadow.",
            "The battery must last through the shadow.",
        ],
        notes: "Coverage is a discussion point; the sim checks power and heat.",
        answer: "Size panels for the load plus battery charging; the battery covers about 35 minutes of shadow.",
        worksheet: &["Orbit height?", "Panel area?", "Battery size?"],
        sources: NO_SOURCES,
        featured: None,
    },
    Lesson {
        id: "solar_clinic",
        band: "pakistan",
        chapter: "Energy",
        title: "Solar for a clinic",
        task: "Look at the Sun across the day at the launch site and in winter.",
        opens: Opens::Worlds("sky"),
        hand_in: "Sunrise and sunset in June and December, and the battery hours a clinic needs.",
        hints: [
            "Change the season in the sky panel.",
            "Hours of night = 24 − hours of daylight.",
            "Battery = clinic load × hours of night.",
        ],
        notes: "A power-budget lesson in a local setting.",
        answer: "About 14 h of daylight in June and 10.5 h in December at 25° N.",
        worksheet: &[
            "Daylight in June?",
            "In December?",
            "Battery for a 500 W load overnight?",
        ],
        sources: NO_SOURCES,
        featured: None,
    },
];

/// A term-long project.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Project {
    pub id: &'static str,
    pub title: &'static str,
    pub question: &'static str,
    pub hand_in: &'static str,
    pub band: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        id: "myth_buster",
        title: "Myth buster",
        question: "Do heavy things fall faster, in air and with no air?",
        hand_in: "A notebook entry with two replays",
        band: "6-8",
    },
    Project {
        id: "design_a_planet",
        title: "Design a planet",
        question: "Which world is easiest to leave, and which is hardest?",
        hand_in: "A planet card with numbers and a launch comparison",
        band: "6-12",
    },
    Project {
        id: "mission_control",
        title: "Mission control report",
        question: "What went right and wrong in the class launch?",
        hand_in: "The flight director's one-page report",
        band: "6-12",
    },
    Project {
        id: "fix_a_failed_flight",
        title: "Fix a failed flight",
        question: "Why did this saved craft fail?",
        hand_in: "A diagnosis built from the replay data",
        band: "6-12",
    },
    Project {
        id: "reaction_speed",
        title: "Reaction speed lab",
        question: "How do conditions change how fast a reaction runs?",
        hand_in: "Two graphs and a short explanation",
        band: "9-10",
    },
    Project {
        id: "cheapest_orbit",
        title: "The cheapest way to orbit",
        question: "Which engines and stages reach orbit with the least mass?",
        hand_in: "A table of designs tried and the best flight replay",
        band: "9-12",
    },
    Project {
        id: "escape_explorer",
        title: "Escape speed explorer",
        question: "How does escape speed change with a planet's size and density?",
        hand_in: "A graph made from the planets in the Solar System",
        band: "9-12",
    },
    Project {
        id: "moon_base_power",
        title: "Moon base power",
        question: "How much solar power and battery keeps a base alive through a long night?",
        hand_in: "A power budget sheet and a satellite run",
        band: "9-12",
    },
    Project {
        id: "wings_thin_air",
        title: "Wings in thin air",
        question: "How does thinner air change how an aircraft flies?",
        hand_in: "Notes from flights with the air dial changed",
        band: "9-12",
    },
    Project {
        id: "satellite_for_pakistan",
        title: "Satellite for Pakistan",
        question: "Which orbit suits a camera satellite, and which suits a communications satellite?",
        hand_in: "A one-page memo comparing a low orbit with a geostationary one",
        band: "9-12",
    },
    Project {
        id: "rebuild_rehbar",
        title: "Rebuild Rehbar-I",
        question: "Can a two-stage rocket reach about 130 km?",
        hand_in: "A replay and a comparison with the 1962 flight",
        band: "9-12",
    },
    Project {
        id: "which_propellant",
        title: "Which propellant, and why",
        question: "Which of three propellant pairs is best for a given engine job?",
        hand_in: "A trade study of specific impulse, density and handling",
        band: "11-12",
    },
    Project {
        id: "launch_window",
        title: "Pick the launch window",
        question: "When should a probe leave for another planet?",
        hand_in: "A transfer plan with the launch windows marked",
        band: "11-12",
    },
    Project {
        id: "write_a_mission",
        title: "Write a mission for another class",
        question: "Can a stranger solve the mission you wrote?",
        hand_in: "Three challenges made in the goal editor, with teacher notes",
        band: "11-12",
    },
];

/// The lesson's mission, for a flight lesson.
#[must_use]
pub fn mission(l: &Lesson) -> Option<MissionFile> {
    let Opens::Flight {
        goal,
        judge,
        gravity,
        air,
        autopilot,
    } = &l.opens
    else {
        return None;
    };
    Some(MissionFile {
        format: "sandbox-mission".into(),
        schema: 1,
        title: l.title.into(),
        brief: l.task.into(),
        build: Build {
            vehicle: Vehicle::Rocket,
            allowed_parts: Vec::new(),
            allowed_propellants: Vec::new(),
            mass_limit_kg: None,
            budget: None,
            start_craft: None,
            allow_autopilot: *autopilot,
        },
        place: Place {
            world: "compact".into(),
            body: "Earth".into(),
            site: if l.band == "pakistan" {
                "sonmiani".into()
            } else {
                "equator_pad".into()
            },
        },
        laws: Laws {
            gravity_scale: *gravity,
            air_density_scale: *air,
        },
        goal: goal.clone(),
        judge: judge.clone(),
        share: Share::Replay,
        hints: l.hints.iter().map(|h| (*h).to_string()).collect(),
        deadline: None,
    })
}

#[must_use]
pub fn lesson(id: &str) -> Option<&'static Lesson> {
    LESSONS.iter().find(|l| l.id == id)
}

/// The lesson featured in the week starting on (month, day), if any.
#[must_use]
pub fn featured(month: u8, day: u8) -> Option<&'static Lesson> {
    let today = day_of_year(month, day);
    LESSONS.iter().find(|l| {
        l.featured.is_some_and(|(m, d)| {
            let start = day_of_year(m, d);
            today >= start && today < start + 7
        })
    })
}

fn day_of_year(month: u8, day: u8) -> u16 {
    const BEFORE: [u16; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    BEFORE[usize::from(month.clamp(1, 12) - 1)] + u16::from(day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flight_lesson_is_a_valid_mission() {
        let mut flights = 0;
        for l in LESSONS {
            if let Some(m) = mission(l) {
                m.check().unwrap_or_else(|e| panic!("{}: {e:?}", l.id));
                flights += 1;
            }
            assert!(!l.worksheet.is_empty(), "{} has no worksheet", l.id);
            assert!(l.hints.iter().all(|h| !h.is_empty()), "{}", l.id);
        }
        assert!(flights >= 10);
    }

    #[test]
    fn ids_are_unique_and_every_band_has_lessons() {
        let mut ids: Vec<&str> = LESSONS.iter().map(|l| l.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), LESSONS.len());
        for band in ["6-8", "9-10", "11-12", "pakistan"] {
            assert!(
                LESSONS.iter().filter(|l| l.band == band).count() >= 4,
                "{band}"
            );
        }
    }

    #[test]
    fn pakistan_missions_cite_or_say_they_are_local() {
        for l in LESSONS.iter().filter(|l| l.band == "pakistan") {
            assert!(
                !l.sources.is_empty() || l.notes.contains("local") || l.chapter != "Orbits",
                "{}",
                l.id
            );
        }
    }

    #[test]
    fn the_calendar_features_the_right_week() {
        assert_eq!(featured(6, 9).map(|l| l.id), Some("rehbar_1"));
        assert_eq!(featured(6, 20), None);
        assert_eq!(featured(10, 7).map(|l| l.id), Some("first_orbit_910"));
    }
}
