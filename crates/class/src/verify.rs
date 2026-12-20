//! A run file made from a flight, and a run file flown again and marked.

use crate::judge::{Outcome, Stats, Tracker, failure_words, mark, status_word};
use crate::rules::check_build;
use sandbox_chem::Tables;
use sandbox_core::Tick;
use sandbox_core::flight::{Flight, Laws};
use sandbox_core::rocket::Input;
use sandbox_formats::craft::{CraftFile, PartKind};
use sandbox_formats::mission::MissionFile;
use sandbox_formats::run::{FORMAT, RunFile, SCHEMA, hex, unhex};
use sandbox_sim::recorder::RailsSpan;
use sandbox_sim::{Session, replay_observed};

/// The longest run marked, in ticks of game time: 30 days, most of it on
/// rails.
pub const MAX_RUN_TICKS: u64 = 30 * 24 * 3600 * 60;
/// The most physics steps one run may need: two hours of flight off rails.
pub const MAX_PHYSICS_STEPS: u64 = 2 * 3600 * 60;

/// The mission's laws in the flight's terms.
#[must_use]
pub fn laws_of(m: &MissionFile) -> Laws {
    Laws {
        gravity_scale: m.laws.gravity_scale,
        air_density_scale: m.laws.air_density_scale,
        wind_m_s: 0.0,
        breakable: true,
    }
}

/// The run file for `session` so far, flown in `craft` under `mission`.
#[must_use]
pub fn make_run(
    session: &Session,
    craft: &CraftFile,
    mission: &MissionFile,
    tables: &Tables,
    student: &str,
    game_version: &str,
    claimed_pass: bool,
) -> RunFile {
    let r = &session.recorder;
    RunFile {
        format: FORMAT.into(),
        schema: SCHEMA,
        game_version: game_version.into(),
        mission_hash: hex(mission.content_hash()),
        tables_hash: hex(tables.content_hash()),
        student: student.trim().into(),
        craft: craft.clone(),
        seed: hex(session.seed),
        inputs: r
            .inputs
            .iter()
            .map(|(t, i)| (*t, i.throttle, i.pitch_mdeg, u8::from(i.stage)))
            .collect(),
        rails: r.rails.iter().map(|s| (s.from, s.to)).collect(),
        end_tick: session.flight.tick.0,
        end_hash: hex(session.flight.state_hash()),
        claimed_pass,
        autopilot_s: Tick(session.autopilot_ticks).seconds(),
    }
}

/// An outcome for a run that could not be flown again.
fn unverified(run: &RunFile, why: String) -> Outcome {
    Outcome {
        verified: false,
        passed: false,
        score: None,
        score_label: None,
        goal_s: None,
        summary: format!(
            "Not verified: {why}. The app showed the student a {}.",
            if run.claimed_pass { "pass" } else { "fail" }
        ),
        craft_hash: hex(run.craft.content_hash()),
        stats: Stats::default(),
    }
}

/// Flies `run` again from the pad under `mission` and marks it.
///
/// The run is verified if it was made for this mission and this game data,
/// its craft can be built, and the flight ends in exactly the state the
/// run says. A run that breaks a build rule is verified but fails, with
/// the rule. A run that ends elsewhere is marked unverified, and the
/// summary still says what the re-run did, so the teacher can decide.
#[must_use]
pub fn verify(mission: &MissionFile, run: &RunFile, tables: &Tables) -> Outcome {
    if run.check().is_err() {
        return unverified(run, "the run file is damaged".into());
    }
    if unhex(&run.mission_hash).ok() != Some(mission.content_hash()) {
        return unverified(
            run,
            "it was flown under different mission rules (the teacher may have edited the mission)"
                .into(),
        );
    }
    if unhex(&run.tables_hash).ok() != Some(tables.content_hash()) {
        return unverified(
            run,
            format!(
                "it was made with different game data (version {})",
                run.game_version
            ),
        );
    }
    if run.end_tick > MAX_RUN_TICKS {
        return unverified(run, "the flight is longer than 30 days".into());
    }
    let on_rails: u64 = run.rails.iter().map(|r| r.1 - r.0).sum();
    if run.end_tick - on_rails.min(run.end_tick) > MAX_PHYSICS_STEPS {
        return unverified(run, "more than two hours were flown off rails".into());
    }
    if let Err(e) = run.craft.check() {
        return unverified(run, format!("the craft file is not valid: {e}"));
    }
    let assembly = match sandbox_parts::assemble(&run.craft, tables) {
        Ok(a) => a,
        Err(e) => return unverified(run, format!("the craft cannot be built: {e}")),
    };
    // The app records how long the autopilot flew. Its inputs look like a
    // student's, so this is the app's word: an edited file can hide it.
    let rule = check_build(&mission.build, &run.craft, &assembly).and_then(|()| {
        if !mission.build.allow_autopilot && run.autopilot_s > 0.0 {
            Err(format!(
                "the autopilot flew {:.0} s of it, and this mission is flown by hand",
                run.autopilot_s
            ))
        } else {
            Ok(())
        }
    });
    let Ok(seed) = unhex(&run.seed) else {
        return unverified(run, "the run file is damaged".into());
    };

    let start = Flight::with_laws(assembly.vehicle.clone(), seed, laws_of(mission));
    let inputs: Vec<(u64, Input)> = run
        .inputs
        .iter()
        .map(|&(t, throttle, pitch_mdeg, stage)| {
            (
                t,
                Input {
                    throttle,
                    pitch_mdeg,
                    stage: stage != 0,
                },
            )
        })
        .collect();
    let rails: Vec<RailsSpan> = run
        .rails
        .iter()
        .map(|&(from, to)| RailsSpan { from, to })
        .collect();
    let tracker = core::cell::RefCell::new(Tracker::new(mission.goal.clone()));
    let end = replay_observed(
        &start,
        &inputs,
        &rails,
        run.end_tick,
        |f| tracker.borrow_mut().step(f),
        |f, orbit, to| tracker.borrow_mut().rails(f, orbit, to),
    );
    let tracker = tracker.into_inner();
    let stats = stats_of(&run.craft, &start, &end, &tracker, run.autopilot_s);
    let craft_hash = hex(run.craft.content_hash());
    let same_end = unhex(&run.end_hash).ok() == Some(end.state_hash());
    let mut outcome = mark(
        &mission.goal,
        &mission.judge,
        &tracker,
        &end,
        stats,
        same_end,
        craft_hash,
    );
    if !same_end {
        outcome.passed = false;
        outcome.score = None;
        outcome.summary = format!(
            "Not verified: flown again, it did not end where the run says. The re-run: {} The app showed the student a {}.",
            outcome.summary,
            if run.claimed_pass { "pass" } else { "fail" }
        );
    } else if let Err(why) = rule {
        outcome.passed = false;
        outcome.score = None;
        outcome.summary = format!("Broke a mission rule: {why}. {}", outcome.summary);
    }
    outcome
}

/// The figures the teacher's table shows for a run.
#[must_use]
pub fn stats_of(
    craft: &CraftFile,
    start: &Flight,
    end: &Flight,
    t: &Tracker,
    autopilot_s: f64,
) -> Stats {
    let mut propellants: Vec<String> = craft
        .parts
        .iter()
        .filter_map(|p| match &p.kind {
            PartKind::Engine { propellant, .. } => Some(propellant.clone()),
            _ => None,
        })
        .collect();
    propellants.sort();
    propellants.dedup();
    let apsides = end.apsides_altitude_m();
    Stats {
        max_altitude_m: t.max_altitude_m,
        max_speed_m_s: t.max_speed_m_s,
        low_m: apsides.map(|a| a.0),
        high_m: apsides.map(|a| a.1),
        launch_mass_kg: start.readout.balance.mass_kg,
        parts: u32::try_from(craft.parts.len()).unwrap_or(u32::MAX),
        stages: u32::try_from(craft.stages.len()).unwrap_or(u32::MAX),
        cost: start.vehicle.bodies.iter().map(|b| b.cost).sum(),
        propellants,
        flight_s: end.tick.seconds(),
        autopilot_s,
        status: status_word(end.status).into(),
        failure: failure_words(end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_formats::mission::{Goal, Judge};
    use sandbox_sim::Pilot;

    const FIRST_ORBIT: &str = include_str!("../../../assets/missions/first_orbit.json");

    fn fly(mission: &MissionFile, minutes: u64) -> (RunFile, Tables) {
        let tables = Tables::builtin().unwrap();
        let craft = sandbox_parts::kit::kerosene_orbiter();
        let a = sandbox_parts::assemble(&craft, &tables).unwrap();
        let mut s = Session::with_laws(a.vehicle, 21, laws_of(mission));
        s.pilot = Pilot::ToOrbit;
        s.set_warp(4).unwrap();
        for _ in 0..(minutes * 60 * 60 / 4) {
            s.frame(Input::default());
        }
        s.pilot = Pilot::Manual;
        s.set_warp(1_000).expect("rails");
        for _ in 0..30 {
            s.frame(Input::default());
        }
        let run = make_run(&s, &craft, mission, &tables, "Ayesha", "test", true);
        (run, tables)
    }

    fn mission() -> MissionFile {
        let mut m = MissionFile::parse(FIRST_ORBIT).unwrap();
        m.build.allowed_propellants.clear();
        m.build.mass_limit_kg = None;
        m
    }

    #[test]
    fn a_real_orbit_verifies_and_passes() {
        let m = mission();
        let (run, tables) = fly(&m, 15);
        assert!(!run.rails.is_empty());
        let text = run.to_json();
        let back = RunFile::parse(&text).unwrap();
        let o = verify(&m, &back, &tables);
        assert!(o.verified, "{o:?}");
        assert!(o.passed, "{o:?}");
        assert!(o.summary.starts_with("Met the goal"), "{}", o.summary);
        assert!(o.stats.low_m.unwrap() > 280_000.0);
        assert!(o.stats.autopilot_s > 600.0);
    }

    #[test]
    fn scores_and_time_limits() {
        let mut m = mission();
        m.judge = Judge::LeastMass;
        let (run, tables) = fly(&m, 15);
        let o = verify(&m, &run, &tables);
        assert!(o.passed);
        assert!(o.score.unwrap() > 10.0, "{:?}", o.score);
        m.judge = Judge::WithinTime { seconds: 60.0 };
        let (run, tables) = fly(&m, 15);
        let o = verify(&m, &run, &tables);
        assert!(o.verified && !o.passed, "{o:?}");
        assert!(o.summary.contains("time limit"), "{}", o.summary);
    }

    #[test]
    fn an_edited_run_is_unverified_not_called_cheating() {
        let m = mission();
        let (mut run, tables) = fly(&m, 15);
        run.inputs[3].2 += 1_000;
        let o = verify(&m, &run, &tables);
        assert!(!o.verified && !o.passed);
        assert!(o.summary.starts_with("Not verified"), "{}", o.summary);
        assert!(!o.summary.to_lowercase().contains("cheat"));
    }

    #[test]
    fn other_rules_or_data_are_unverified_and_broken_rules_fail() {
        let m = mission();
        let (run, tables) = fly(&m, 2);
        let mut other = m.clone();
        other.goal = Goal::ReachAltitude { altitude_m: 1.0 };
        let o = verify(&other, &run, &tables);
        assert!(!o.verified);
        assert!(
            o.summary.contains("different mission rules"),
            "{}",
            o.summary
        );
        let mut strict = m.clone();
        strict.build.mass_limit_kg = Some(1_000.0);
        let (run, tables) = fly(&strict, 2);
        let o = verify(&strict, &run, &tables);
        assert!(o.verified && !o.passed);
        assert!(
            o.summary.starts_with("Broke a mission rule"),
            "{}",
            o.summary
        );
        let mut by_hand = m.clone();
        by_hand.build.allow_autopilot = false;
        let (run, tables) = fly(&by_hand, 2);
        let o = verify(&by_hand, &run, &tables);
        assert!(o.verified && !o.passed);
        assert!(o.summary.contains("flown by hand"), "{}", o.summary);
    }

    #[test]
    fn half_gravity_is_flown_under_half_gravity() {
        let mut m = mission();
        m.laws.gravity_scale = 0.5;
        m.goal = Goal::ReachAltitude {
            altitude_m: 150_000.0,
        };
        let (run, tables) = fly(&m, 3);
        let o = verify(&m, &run, &tables);
        assert!(o.verified, "{o:?}");
        let mut real = m.clone();
        real.laws.gravity_scale = 1.0;
        assert!(!verify(&real, &run, &tables).verified);
    }
}
