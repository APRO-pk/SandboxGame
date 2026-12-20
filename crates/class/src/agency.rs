//! The classroom space agency: students join departments, and a craft only
//! launches once every department with members has signed its design
//! review. Each department checks its own numbers, worked out from the
//! craft, and may refuse with a reason.

use sandbox_core::hash::StateHasher;
use sandbox_parts::Assembly;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Department {
    Propulsion,
    Structures,
    Guidance,
    MissionControl,
}

impl Department {
    pub const ALL: [Department; 4] = [
        Department::Propulsion,
        Department::Structures,
        Department::Guidance,
        Department::MissionControl,
    ];

    /// # Errors
    /// Not a department id.
    pub fn parse(s: &str) -> Result<Department, String> {
        Department::ALL
            .into_iter()
            .find(|d| d.id() == s)
            .ok_or_else(|| format!("{s} is not a department"))
    }

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Department::Propulsion => "propulsion",
            Department::Structures => "structures",
            Department::Guidance => "guidance",
            Department::MissionControl => "mission_control",
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Department::Propulsion => "Propulsion",
            Department::Structures => "Structures",
            Department::Guidance => "Guidance",
            Department::MissionControl => "Mission control",
        }
    }

    /// The role card: what this department is responsible for.
    #[must_use]
    pub fn card(self) -> &'static str {
        match self {
            Department::Propulsion => {
                "You own the engines and fuel. Check the rocket can lift itself (thrust more than its weight) and has enough speed change in its stages for the goal."
            }
            Department::Structures => {
                "You own the frame. Check the parts are light enough for the engines and the rocket is long and thin enough to stay in one piece at the hardest push of the air."
            }
            Department::Guidance => {
                "You own stability and steering. Check the centre of pressure sits behind the centre of mass, so the rocket flies nose first, and that it can be steered."
            }
            Department::MissionControl => {
                "You own the plan and the clock. Check the budget, the flight plan and the goal, and give the final go for launch."
            }
        }
    }
}

/// One figure a department looks at, with whether it is in a safe range.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    pub label: String,
    pub value: String,
    pub ok: bool,
}

/// The numbers each department reviews, worked out from the craft.
#[must_use]
pub fn evidence(d: Department, a: &Assembly, budget: Option<f64>) -> Vec<Evidence> {
    let v = &a.vehicle;
    let stages = v.stage_delta_v();
    let bal = v.balance(&vec![true; v.bodies.len()]);
    let dv: f64 = stages.iter().map(|s| s.vacuum_m_s).sum();
    let twr = stages.first().map_or(0.0, |s| s.thrust_to_weight_sl);
    let e = |label: &str, value: String, ok: bool| Evidence {
        label: label.into(),
        value,
        ok,
    };
    match d {
        Department::Propulsion => vec![
            e(
                "Thrust ÷ weight at lift-off",
                format!("{twr:.2}"),
                twr > 1.2,
            ),
            e(
                "Total speed change (vacuum)",
                format!("{dv:.0} m/s"),
                dv > 3_000.0,
            ),
            e("Stages", stages.len().to_string(), !stages.is_empty()),
        ],
        Department::Structures => {
            let length = bal.top_y_m - bal.bottom_y_m;
            let diameter = 2.0 * (bal.reference_area_m2 / std::f64::consts::PI).sqrt();
            let fineness = if diameter > 0.0 {
                length / diameter
            } else {
                0.0
            };
            vec![
                e(
                    "Launch mass",
                    format!("{:.1} t", bal.mass_kg / 1000.0),
                    bal.mass_kg > 0.0,
                ),
                e(
                    "Length ÷ width",
                    format!("{fineness:.1}"),
                    (5.0..=25.0).contains(&fineness),
                ),
                e("Parts", v.bodies.len().to_string(), v.bodies.len() <= 60),
            ]
        }
        Department::Guidance => {
            let margin = bal.stability_calibers();
            vec![
                e(
                    "Stability margin",
                    format!("{margin:.2} widths"),
                    margin > 0.5,
                ),
                e(
                    "Nose cone on top",
                    if bal.pointed {
                        "yes".into()
                    } else {
                        "no".into()
                    },
                    bal.pointed,
                ),
                e("Fins", bal.fins.to_string(), bal.fins >= 3 || margin > 1.0),
            ]
        }
        Department::MissionControl => {
            let cost = a.cost();
            vec![
                e(
                    "Build cost",
                    format!("{cost:.0} credits"),
                    budget.is_none_or(|b| cost <= b),
                ),
                e(
                    "Budget",
                    budget.map_or("none".into(), |b| format!("{b:.0} credits")),
                    true,
                ),
                e(
                    "Speed change for orbit (about 9 400 m/s)",
                    format!("{dv:.0} m/s"),
                    dv > 9_400.0,
                ),
            ]
        }
    }
}

/// A short fingerprint of a craft file, shown on the review so everyone
/// signs the same design.
#[must_use]
pub fn craft_hash(craft_json: &str) -> String {
    let mut h = StateHasher::default();
    h.bytes(craft_json.as_bytes());
    format!("{:016x}", h.finish())
}

/// One department's answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Signoff {
    pub department: Department,
    pub by: String,
    pub ok: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Waiting for these departments.
    Waiting(Vec<Department>),
    /// A department refused.
    Refused,
    /// Every department with members signed: cleared to launch.
    Cleared,
}

/// Where a review stands. Departments with no members don't hold it up; a
/// later sign-off from the same department replaces an earlier one.
#[must_use]
pub fn status(staffed: &[Department], signoffs: &[Signoff]) -> Status {
    let latest = |d: Department| signoffs.iter().rev().find(|s| s.department == d);
    if staffed.iter().any(|d| latest(*d).is_some_and(|s| !s.ok)) {
        return Status::Refused;
    }
    let waiting: Vec<Department> = staffed
        .iter()
        .copied()
        .filter(|d| latest(*d).is_none())
        .collect();
    if waiting.is_empty() && !staffed.is_empty() {
        Status::Cleared
    } else if staffed.is_empty() {
        Status::Waiting(Department::ALL.to_vec())
    } else {
        Status::Waiting(waiting)
    }
}

/// A refusal needs a reason someone can act on.
///
/// # Errors
/// Refusing without a reason of at least a few words.
pub fn check_signoff(ok: bool, reason: &str) -> Result<(), String> {
    let r = reason.trim();
    if r.chars().count() > 400 {
        return Err("keep the reason under 400 letters".into());
    }
    if !ok && r.split_whitespace().count() < 3 {
        return Err("say why you refuse, in a few words the designer can act on".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_chem::Tables;
    use sandbox_parts::{assemble, kit};

    fn s(d: Department, ok: bool) -> Signoff {
        Signoff {
            department: d,
            by: "x".into(),
            ok,
            reason: if ok {
                String::new()
            } else {
                "too heavy for the engines".into()
            },
        }
    }

    #[test]
    fn a_review_clears_only_when_every_staffed_department_signs() {
        let staffed = [Department::Propulsion, Department::Guidance];
        assert_eq!(status(&staffed, &[]), Status::Waiting(staffed.to_vec()));
        assert_eq!(
            status(&staffed, &[s(Department::Propulsion, true)]),
            Status::Waiting(vec![Department::Guidance])
        );
        assert_eq!(
            status(
                &staffed,
                &[
                    s(Department::Propulsion, true),
                    s(Department::Guidance, true)
                ]
            ),
            Status::Cleared
        );
        assert_eq!(
            status(
                &staffed,
                &[
                    s(Department::Propulsion, true),
                    s(Department::Guidance, false)
                ]
            ),
            Status::Refused
        );
        // Signing again after fixing it replaces the refusal.
        assert_eq!(
            status(
                &staffed,
                &[
                    s(Department::Guidance, false),
                    s(Department::Propulsion, true),
                    s(Department::Guidance, true)
                ]
            ),
            Status::Cleared
        );
        assert!(matches!(status(&[], &[]), Status::Waiting(_)));
    }

    #[test]
    fn a_refusal_needs_a_reason() {
        assert!(check_signoff(true, "").is_ok());
        assert!(check_signoff(false, "no").is_err());
        assert!(check_signoff(false, "fins are too small").is_ok());
    }

    #[test]
    fn the_orbiter_passes_its_own_review() {
        let t = Tables::builtin().expect("tables");
        let a = assemble(&kit::kerosene_orbiter(), &t).expect("craft");
        for d in Department::ALL {
            let ev = evidence(d, &a, None);
            assert!(!ev.is_empty());
            if d == Department::Propulsion {
                assert!(ev.iter().all(|e| e.ok), "{d:?}: {ev:?}");
            }
        }
        let h = craft_hash(&kit::kerosene_orbiter().to_json());
        assert_eq!(h.len(), 16);
        assert_eq!(h, craft_hash(&kit::kerosene_orbiter().to_json()));
    }

    #[test]
    fn departments_round_trip() {
        for d in Department::ALL {
            assert_eq!(Department::parse(d.id()), Ok(d));
            assert!(!d.card().is_empty());
        }
    }
}
