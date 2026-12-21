//! The design coach. It looks at a design and asks questions about it, one
//! problem at a time, most serious first. It never says what to change: each
//! question points at something to look at and, asked again, gives a smaller
//! nudge, but the student still makes the fix.

use sandbox_parts::Assembly;
use serde::Serialize;

/// What the student is aiming for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    Anything,
    /// Reach this height, km.
    Altitude(f64),
    /// Reach orbit.
    Orbit,
}

/// The numbers the coach reads from a design.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Facts {
    pub engines: bool,
    pub twr: f64,
    pub dv_m_s: f64,
    /// Speed change from each stage, first to fire first.
    pub stage_dv: Vec<f64>,
    pub margin: f64,
    pub pointed: bool,
    pub fins: u32,
    pub mass_kg: f64,
}

#[must_use]
pub fn facts(a: &Assembly) -> Facts {
    let v = &a.vehicle;
    let stages = v.stage_delta_v();
    let bal = v.balance(&vec![true; v.bodies.len()]);
    Facts {
        engines: stages.iter().any(|s| s.burn_s > 0.0),
        twr: stages.first().map_or(0.0, |s| s.thrust_to_weight_sl),
        dv_m_s: stages.iter().map(|s| s.vacuum_m_s).sum(),
        stage_dv: stages.iter().map(|s| s.vacuum_m_s).collect(),
        margin: bal.stability_calibers(),
        pointed: bal.pointed,
        fins: bal.fins,
        mass_kg: bal.mass_kg,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Question {
    pub topic: String,
    /// The question.
    pub ask: String,
    /// A smaller step, still a question, for when the student is stuck.
    pub nudge: String,
    /// Which reading in the builder to look at.
    pub look_at: String,
}

fn q(topic: &str, ask: &str, nudge: &str, look_at: &str) -> Question {
    Question {
        topic: topic.into(),
        ask: ask.into(),
        nudge: nudge.into(),
        look_at: look_at.into(),
    }
}

/// Rough speed change to coast up to `km` from the ground, with losses.
fn needed_for(km: f64) -> f64 {
    (2.0 * 9.81 * km * 1_000.0).sqrt() * 1.3
}

/// The coach's questions, most serious first.
#[must_use]
pub fn questions(f: &Facts, aim: Aim) -> Vec<Question> {
    let mut out = Vec::new();
    if !f.engines {
        out.push(q(
            "Push",
            "What part of this design will push it upwards?",
            "Which parts in the kit burn propellant, and where would one go?",
            "Parts list",
        ));
        return out;
    }
    if f.twr < 1.0 {
        out.push(q(
            "Lift-off",
            "At lift-off, which is bigger: the push of the first stage's engines, or the rocket's weight?",
            "What happens to a lift when the rope pulls less than the load weighs?",
            "Thrust ÷ weight",
        ));
    } else if f.twr < 1.2 {
        out.push(q(
            "Lift-off",
            "How fast will it climb off the pad, and how much propellant does it burn just holding itself up?",
            "If you push a heavy trolley only a little harder than friction, how quickly does it get going?",
            "Thrust ÷ weight",
        ));
    }
    if f.margin <= 0.0 {
        out.push(q(
            "Stability",
            "Where is the centre of pressure compared with the centre of mass, and which way will the air turn it?",
            "Why does a dart fly point-first, and where is its weight compared with its feathers?",
            "Stability margin",
        ));
    }
    if !f.pointed {
        out.push(q(
            "Shape",
            "What does the air do when it hits the flat top of this rocket at high speed?",
            "Why are fast things, from birds to bullets, pointed at the front?",
            "Drag",
        ));
    }
    let need = match aim {
        Aim::Orbit => Some(9_400.0),
        Aim::Altitude(km) => Some(needed_for(km)),
        Aim::Anything => None,
    };
    if let Some(n) = need
        && f.dv_m_s < n
    {
        out.push(q(
            "Speed change",
            "How much speed change does your goal need, and how much does each stage give? Where could the gap come from?",
            "What happens to a stage's speed change if the stage above it gets lighter?",
            "Speed change per stage",
        ));
    }
    if f.stage_dv.len() > 1 && f.stage_dv.iter().any(|&d| d < 0.05 * f.dv_m_s) {
        out.push(q(
            "Staging",
            "Which stage adds the least speed change, and is it worth carrying its weight?",
            "What would the rocket's speed change be if that stage were not there at all?",
            "Speed change per stage",
        ));
    }
    if f.fins == 0 && f.margin > 0.0 && f.margin < 0.5 {
        out.push(q("Stability", "Is the rocket only just stable? What happens to that when the propellant at the bottom burns away?", "As the tanks empty, where does the centre of mass move?", "Stability margin"));
    }
    if out.is_empty() {
        out.push(q(
            "Next",
            "Everything I check looks ready. What would you change if the air were twice as thick, or gravity half as strong?",
            "Which reading would change first, and would that help or hurt?",
            "Rules workbench",
        ));
    }
    out
}

/// The questions for an assembled design.
#[must_use]
pub fn coach(a: &Assembly, aim: Aim) -> (Facts, Vec<Question>) {
    let f = facts(a);
    let qs = questions(&f, aim);
    (f, qs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_chem::Tables;
    use sandbox_parts::{assemble, kit};

    fn good() -> Facts {
        Facts {
            engines: true,
            twr: 1.5,
            dv_m_s: 9_800.0,
            stage_dv: vec![4_000.0, 5_800.0],
            margin: 1.2,
            pointed: true,
            fins: 4,
            mass_kg: 20_000.0,
        }
    }

    #[test]
    fn the_coach_asks_and_never_tells() {
        let bad = Facts {
            engines: true,
            twr: 0.8,
            dv_m_s: 3_000.0,
            stage_dv: vec![2_900.0, 100.0],
            margin: -0.4,
            pointed: false,
            fins: 0,
            mass_kg: 5_000.0,
        };
        let qs = questions(&bad, Aim::Orbit);
        let topics: Vec<&str> = qs.iter().map(|q| q.topic.as_str()).collect();
        assert_eq!(
            topics,
            ["Lift-off", "Stability", "Shape", "Speed change", "Staging"]
        );
        for q in &qs {
            assert!(q.ask.ends_with('?') && q.nudge.ends_with('?'), "{q:?}");
            assert!(
                !q.ask.chars().any(|c| c.is_ascii_digit()),
                "no numbers to copy: {}",
                q.ask
            );
            for word in [
                "add ",
                "Add ",
                "use ",
                "Use ",
                "make it",
                "you should",
                "You should",
            ] {
                assert!(
                    !q.ask.contains(word) && !q.nudge.contains(word),
                    "{word} in {q:?}"
                );
            }
        }
    }

    #[test]
    fn no_engine_is_the_only_question_worth_asking() {
        let mut f = good();
        f.engines = false;
        let qs = questions(&f, Aim::Orbit);
        assert_eq!(qs.len(), 1);
        assert_eq!(qs[0].topic, "Push");
    }

    #[test]
    fn a_good_design_gets_a_stretch_question() {
        assert_eq!(questions(&good(), Aim::Orbit)[0].topic, "Next");
        let mut f = good();
        f.dv_m_s = 1_000.0;
        f.stage_dv = vec![1_000.0];
        assert!(
            questions(&f, Aim::Altitude(10.0))
                .iter()
                .all(|q| q.topic != "Speed change")
        );
        assert!(
            questions(&f, Aim::Altitude(100.0))
                .iter()
                .any(|q| q.topic == "Speed change")
        );
    }

    #[test]
    fn the_templates_read_sensibly() {
        let t = Tables::builtin().expect("tables");
        let a = assemble(&kit::kerosene_orbiter(), &t).expect("craft");
        let (f, qs) = coach(&a, Aim::Orbit);
        assert!(f.engines && f.twr > 1.0, "{f:?}");
        assert!(qs.iter().all(|q| q.topic != "Lift-off"), "{qs:?}");
    }
}
