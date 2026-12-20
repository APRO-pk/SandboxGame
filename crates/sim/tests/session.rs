//! Sessions: the warp rules, rails holding an orbit, a planned burn that
//! lands where the planner said, and a replay that matches to the bit.

use sandbox_core::flight::Status;
use sandbox_core::rocket::Input;
use sandbox_sim::plan::{Plan, apsis_tick, predict};
use sandbox_sim::recorder::Series;
use sandbox_sim::{Pilot, RAILS_FLOOR_M, Session, WarpRefused};

fn session(id: &str) -> Session {
    let tables = sandbox_chem::Tables::builtin().expect("tables");
    let (_, craft) = sandbox_parts::kit::templates()
        .into_iter()
        .find(|(t, _)| *t == id)
        .expect("template");
    let a = sandbox_parts::assemble(&craft, &tables).expect("assembles");
    Session::new(a.vehicle, 11)
}

/// Autopilot to orbit at 4 times, then hand back to the player.
fn to_orbit() -> Session {
    let mut s = session("kerosene_orbiter");
    s.pilot = Pilot::ToOrbit;
    s.set_warp(4).expect("physics warp");
    for _ in 0..(15 * 60 * 60 / 4) {
        s.frame(Input::default());
    }
    s.pilot = Pilot::Manual;
    let (low, _) = s.flight.apsides_altitude_m().expect("orbit");
    assert!(low > 280_000.0, "low point {low}");
    s
}

#[test]
fn warp_past_4_needs_engines_off_and_thin_air() {
    let mut s = session("kerosene_orbiter");
    assert_eq!(s.set_warp(100), Err(WarpRefused::OnThePad));
    assert_eq!(s.set_warp(7), Err(WarpRefused::NotALevel));
    s.pilot = Pilot::ToOrbit;
    for _ in 0..(30 * 60) {
        s.frame(Input::default());
    }
    assert_eq!(s.set_warp(100), Err(WarpRefused::EnginesFiring));
    assert_eq!(s.set_warp(4), Ok(()));
}

#[test]
fn rails_hold_the_orbit_and_replay_exactly() {
    let mut s = to_orbit();
    let before = s.flight.apsides_altitude_m().expect("orbit");
    let tick = s.flight.tick.0;
    s.set_warp(1_000).expect("rails");
    for _ in 0..600 {
        s.frame(Input::default());
    }
    assert!(s.on_rails());
    assert_eq!(s.flight.tick.0, tick + 600_000);
    let after = s.flight.apsides_altitude_m().expect("orbit");
    assert!((after.0 - before.0).abs() < 1.0 && (after.1 - before.1).abs() < 1.0);
    // Back to physics for a while, then rails again.
    s.set_warp(1).expect("physics");
    for _ in 0..120 {
        s.frame(Input::default());
    }
    s.set_warp(10_000).expect("rails");
    for _ in 0..60 {
        s.frame(Input::default());
    }
    let replayed = s.replay_to(s.flight.tick.0);
    assert_eq!(replayed.state_hash(), s.flight.state_hash());
}

#[test]
fn a_planned_burn_lands_where_the_planner_said() {
    let mut s = to_orbit();
    let at = apsis_tick(&s.flight, true).expect("apsis") + 600;
    let plan = Plan {
        at_tick: at,
        prograde_m_s: 100.0,
        radial_m_s: 0.0,
    };
    let want = predict(&s.flight, &plan).expect("prediction");
    assert!(want.burn_s.is_some_and(|b| b > 1.0), "{:?}", want.burn_s);
    s.set_plan(Some(plan));
    s.pilot = Pilot::Plan;
    s.set_warp(1_000).expect("rails");
    for _ in 0..(3 * 60 * 60) {
        s.frame(Input::default());
        if s.plan.is_none() {
            break;
        }
        if !s.on_rails() && s.warp() == 1 && s.flight.tick.0 + 10_000 < at {
            // Rails stopped early for some other reason: that is a bug.
            panic!("rails stopped at {}", s.flight.tick.0);
        }
    }
    assert!(s.plan.is_none(), "the burn should be done");
    let (low, high) = s.flight.apsides_altitude_m().expect("orbit");
    eprintln!(
        "planned {:.1} x {:.1} km, flew {:.1} x {:.1} km",
        want.low_m / 1e3,
        want.high_m / 1e3,
        low / 1e3,
        high / 1e3
    );
    assert!(
        (high - want.high_m).abs() < 0.03 * want.high_m,
        "high point"
    );
    assert!((low - want.low_m).abs() < 0.03 * want.low_m, "low point");
    let replayed = s.replay_to(s.flight.tick.0);
    assert_eq!(replayed.state_hash(), s.flight.state_hash());
}

#[test]
fn rails_stop_at_the_top_of_the_air() {
    let mut s = session("sounding_rocket");
    s.pilot = Pilot::Manual;
    let up = Input {
        throttle: 255,
        pitch_mdeg: 0,
        stage: false,
    };
    s.frame(Input { stage: true, ..up });
    for _ in 0..(3 * 60 * 60) {
        s.frame(up);
        if !s.flight.can_thrust() && s.flight.altitude_m() > RAILS_FLOOR_M + 10_000.0 {
            break;
        }
    }
    s.set_warp(100).expect("rails above 100 km");
    for _ in 0..10_000 {
        s.frame(Input::default());
        if !s.on_rails() {
            break;
        }
    }
    assert!(!s.on_rails());
    assert_eq!(s.warp(), 1);
    let alt = s.flight.altitude_m();
    assert!(
        alt < RAILS_FLOOR_M && alt > RAILS_FLOOR_M - 1_000.0,
        "{alt}"
    );
    for _ in 0..(20 * 60 * 60) {
        s.frame(Input::default());
        if s.flight.status != Status::Flying {
            break;
        }
    }
    assert_ne!(s.flight.status, Status::Flying);
    let replayed = s.replay_to(s.flight.tick.0);
    assert_eq!(replayed.state_hash(), s.flight.state_hash());
}

#[test]
fn the_recorder_keeps_peaks_in_short_graphs() {
    let s = to_orbit();
    let full = s
        .recorder
        .samples
        .iter()
        .map(|x| x.dynamic_pressure_pa)
        .fold(0.0, f64::max);
    let graph = s.recorder.series(Series::DynamicPressure, 200);
    assert!(graph.len() <= 200);
    let peak = graph.iter().map(|p| p.1).fold(0.0, f64::max);
    assert_eq!(peak, full);
    let mid = s.recorder.at(3_000.5).expect("sample");
    assert!(mid.altitude_m > 0.0);
}

/// A flight rebuilt from its inputs and rails ends in the same state and
/// records the same flight.
#[test]
fn a_restored_session_is_the_same_flight() {
    let mut s = to_orbit();
    s.set_warp(1_000).expect("rails");
    for _ in 0..20 {
        s.frame(Input::default());
    }
    s.set_warp(1).unwrap();
    for _ in 0..30 {
        s.frame(Input::default());
    }
    let start = s.start().clone();
    let r = Session::restore(
        start.vehicle.clone(),
        s.seed,
        start.laws,
        &s.recorder.inputs,
        &s.recorder.rails,
        s.flight.tick.0,
    );
    assert_eq!(r.flight.state_hash(), s.flight.state_hash());
    assert_eq!(r.recorder.inputs, s.recorder.inputs);
    assert_eq!(r.recorder.rails, s.recorder.rails);
    assert_eq!(r.recorder.last_tick(), s.recorder.last_tick());
}
