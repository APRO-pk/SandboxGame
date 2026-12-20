//! A class's runs at one mission, summed up for the teacher: a row per
//! student, the spread of designs, who has not started and who looks
//! stuck. Also the same table as CSV.

use crate::judge::Outcome;
use serde::{Deserialize, Serialize};

/// A student is quietly flagged as stuck after this many runs in a row
/// that did not pass.
pub const STUCK_AFTER: usize = 3;

/// One handed-in run, as the server stores it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: u64,
    pub student: String,
    /// When it was handed in, `YYYY-MM-DD HH:MM`, so it sorts as text.
    pub submitted: String,
    pub outcome: Outcome,
}

/// One student's line in the table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudentRow {
    pub student: String,
    pub attempts: u32,
    pub passed: bool,
    /// The best (lowest) score of a passing run.
    pub best_score: Option<f64>,
    /// The run to open: the best pass, or else the latest run.
    pub best_run: Option<u64>,
    /// Runs that could not be verified, for the teacher to look at.
    pub unverified: u32,
    pub stuck: bool,
    pub last_submitted: String,
    pub last_summary: String,
    /// The design hash of the run to open.
    pub design: String,
}

/// Lowest, middle and highest of a set of numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Range3 {
    pub min: f64,
    pub median: f64,
    pub max: f64,
}

fn range3(mut v: Vec<f64>) -> Option<Range3> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    Some(Range3 {
        min: v[0],
        median: v[v.len() / 2],
        max: v[v.len() - 1],
    })
}

/// The range of designs: each student's latest run counted once.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spread {
    pub designs: u32,
    /// Designs no other student's latest run shares.
    pub distinct: u32,
    pub mass_t: Option<Range3>,
    pub parts: Option<Range3>,
    /// (number of stages, how many designs).
    pub stages: Vec<(u32, u32)>,
    /// (propellant pair, how many designs burn it).
    pub propellants: Vec<(String, u32)>,
}

/// The whole table for one mission.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub rows: Vec<StudentRow>,
    /// Students in the class with no run yet.
    pub not_started: Vec<String>,
    pub passed: u32,
    pub stuck: u32,
    pub spread: Spread,
    pub score_label: Option<String>,
}

/// Sums up `runs` for a class whose students are `roster`.
#[must_use]
pub fn summarise(roster: &[String], runs: &[RunRecord]) -> Summary {
    let mut names: Vec<&str> = runs.iter().map(|r| r.student.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    let mut rows = Vec::new();
    let mut latest = Vec::new();
    let mut score_label = None;
    for name in names {
        let mut mine: Vec<&RunRecord> = runs.iter().filter(|r| r.student == name).collect();
        mine.sort_by(|a, b| a.submitted.cmp(&b.submitted).then(a.id.cmp(&b.id)));
        let passes: Vec<&&RunRecord> = mine.iter().filter(|r| r.outcome.passed).collect();
        let best = passes
            .iter()
            .min_by(|a, b| {
                let s = |r: &RunRecord| r.outcome.score.unwrap_or(0.0);
                s(a).total_cmp(&s(b))
            })
            .copied();
        let last = mine[mine.len() - 1];
        if score_label.is_none() {
            score_label.clone_from(&last.outcome.score_label);
        }
        let failing_tail = mine.iter().rev().take_while(|r| !r.outcome.passed).count();
        rows.push(StudentRow {
            student: name.to_owned(),
            attempts: u32::try_from(mine.len()).unwrap_or(u32::MAX),
            passed: best.is_some(),
            best_score: best.and_then(|r| r.outcome.score),
            best_run: Some(best.map_or(last.id, |r| r.id)),
            unverified: u32::try_from(mine.iter().filter(|r| !r.outcome.verified).count())
                .unwrap_or(u32::MAX),
            stuck: best.is_none() && failing_tail >= STUCK_AFTER,
            last_submitted: last.submitted.clone(),
            last_summary: last.outcome.summary.clone(),
            design: best
                .map_or(&last.outcome.craft_hash, |r| &r.outcome.craft_hash)
                .clone(),
        });
        latest.push(&last.outcome);
    }
    let not_started = roster
        .iter()
        .filter(|s| !rows.iter().any(|r| &r.student == *s))
        .cloned()
        .collect();
    Summary {
        passed: u32::try_from(rows.iter().filter(|r| r.passed).count()).unwrap_or(u32::MAX),
        stuck: u32::try_from(rows.iter().filter(|r| r.stuck).count()).unwrap_or(u32::MAX),
        rows,
        not_started,
        spread: spread(&latest),
        score_label,
    }
}

fn spread(latest: &[&Outcome]) -> Spread {
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let mut stages: Vec<(u32, u32)> = Vec::new();
    let mut propellants: Vec<(String, u32)> = Vec::new();
    for o in latest {
        match stages.iter_mut().find(|(s, _)| *s == o.stats.stages) {
            Some(e) => e.1 += 1,
            None => stages.push((o.stats.stages, 1)),
        }
        for p in &o.stats.propellants {
            match propellants.iter_mut().find(|(q, _)| q == p) {
                Some(e) => e.1 += 1,
                None => propellants.push((p.clone(), 1)),
            }
        }
    }
    stages.sort_unstable();
    propellants.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let distinct = latest
        .iter()
        .filter(|o| {
            latest
                .iter()
                .filter(|p| p.craft_hash == o.craft_hash)
                .count()
                == 1
        })
        .count();
    Spread {
        designs: count(latest.len()),
        distinct: count(distinct),
        mass_t: range3(
            latest
                .iter()
                .map(|o| o.stats.launch_mass_kg / 1000.0)
                .collect(),
        ),
        parts: range3(latest.iter().map(|o| f64::from(o.stats.parts)).collect()),
        stages,
        propellants,
    }
}

fn field(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_owned()
    }
}

/// The table as CSV, one row per student and one per student not started.
#[must_use]
pub fn csv(summary: &Summary) -> String {
    let label = summary.score_label.as_deref().unwrap_or("score");
    let mut out = format!(
        "student,attempts,passed,best {},unverified runs,stuck,last handed in,last result\n",
        field(label)
    );
    for r in &summary.rows {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            field(&r.student),
            r.attempts,
            if r.passed { "yes" } else { "no" },
            r.best_score.map_or(String::new(), |s| format!("{s:.2}")),
            r.unverified,
            if r.stuck { "yes" } else { "no" },
            field(&r.last_submitted),
            field(&r.last_summary),
        ));
    }
    for s in &summary.not_started {
        out.push_str(&format!("{},0,no,,0,no,,not started\n", field(s)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::Stats;

    fn run(id: u64, who: &str, at: &str, passed: bool, mass_kg: f64, hash: &str) -> RunRecord {
        RunRecord {
            id,
            student: who.into(),
            submitted: at.into(),
            outcome: Outcome {
                verified: id != 9,
                passed,
                score: passed.then_some(mass_kg / 1000.0),
                score_label: Some("launch mass, t".into()),
                goal_s: None,
                summary: if passed {
                    "Met the goal, as asked."
                } else {
                    "Did not."
                }
                .into(),
                craft_hash: hash.into(),
                stats: Stats {
                    launch_mass_kg: mass_kg,
                    parts: 9,
                    stages: 2,
                    propellants: vec!["lox_kerosene".into()],
                    ..Stats::default()
                },
            },
        }
    }

    #[test]
    fn rows_best_scores_stuck_and_spread() {
        let roster: Vec<String> = ["Ali", "Bilal", "Sana", "Zara"].map(String::from).to_vec();
        let runs = vec![
            run(1, "Ali", "2027-01-10 09:00", true, 90_000.0, "a"),
            run(2, "Ali", "2027-01-10 09:20", true, 80_000.0, "b"),
            run(3, "Ali", "2027-01-10 09:40", false, 70_000.0, "c"),
            run(4, "Sana", "2027-01-10 09:05", false, 100_000.0, "d"),
            run(5, "Sana", "2027-01-10 09:10", false, 100_000.0, "d"),
            run(9, "Sana", "2027-01-10 09:15", false, 100_000.0, "d"),
            run(6, "Bilal", "2027-01-10 09:30", false, 50_000.0, "c"),
        ];
        let s = summarise(&roster, &runs);
        assert_eq!(s.not_started, vec!["Zara".to_owned()]);
        let ali = &s.rows[0];
        assert!(ali.passed && !ali.stuck);
        assert_eq!(ali.best_score, Some(80.0));
        assert_eq!(ali.best_run, Some(2));
        let sana = s.rows.iter().find(|r| r.student == "Sana").unwrap();
        assert!(sana.stuck);
        assert_eq!(sana.unverified, 1);
        let bilal = s.rows.iter().find(|r| r.student == "Bilal").unwrap();
        assert!(!bilal.stuck);
        assert_eq!((s.passed, s.stuck), (1, 1));
        assert_eq!(s.spread.designs, 3);
        assert_eq!(s.spread.distinct, 1, "Ali and Bilal share design c");
        assert_eq!(s.spread.mass_t.unwrap().max, 100.0);
        let text = csv(&s);
        assert!(
            text.starts_with("student,attempts,passed,best \"launch mass, t\""),
            "{text}"
        );
        assert!(text.contains("Zara,0,no,,0,no,,not started"));
        assert_eq!(text.lines().count(), 5);
    }
}
