//! The phase 3 check, headless: every orbital template reaches a stable
//! 300 km orbit with the autopilot, the sounding rocket climbs past 100 km,
//! and a rocket turned too hard in thick air breaks up. The hashes pin the flights so every
//! OS in CI must produce the same numbers.

use sandbox_core::flight::{AUTOPILOT_TARGET_M, Flight, Status, autopilot, straight_up};
use sandbox_core::rocket::Input;
use sandbox_formats::craft::CraftFile;

fn fly(craft: &CraftFile, ticks: u64, pilot: fn(&Flight) -> Input) -> (Flight, f64, f64) {
    let tables = sandbox_chem::Tables::builtin().expect("tables");
    let a = sandbox_parts::assemble(craft, &tables).expect("assembles");
    let mut f = Flight::new(a.vehicle, 0x5A4D_B0C5);
    let (mut apex, mut worst) = (0.0_f64, 0.0_f64);
    for _ in 0..ticks {
        f.step(pilot(&f));
        apex = apex.max(f.altitude_m());
        if f.status == Status::Flying {
            worst = worst.max(f.readout.worst_load);
        }
        if !matches!(f.status, Status::Flying | Status::OnPad) {
            break;
        }
    }
    (f, apex, worst)
}

fn to_orbit(f: &Flight) -> Input {
    autopilot(f, AUTOPILOT_TARGET_M)
}

/// Twenty minutes of flight.
const TWENTY_MINUTES: u64 = 20 * 60 * 60;

/// State hashes after twenty minutes, the same on every OS.
const GOLDEN: [(&str, u64); 2] = [
    ("kerosene_orbiter", 0x6e54_bd97_48da_6c07),
    ("hydrogen_orbiter", 0x8d7a_ab81_f9ff_d1be),
];

#[test]
fn the_orbital_templates_reach_a_stable_300_km_orbit() {
    for (id, craft) in sandbox_parts::kit::templates() {
        if id == "sounding_rocket" {
            continue;
        }
        let (f, _, worst) = fly(&craft, TWENTY_MINUTES, to_orbit);
        assert_eq!(f.status, Status::Flying, "{id}: {:?}", f.failure);
        let (low, high) = f.apsides_altitude_m().expect("bound orbit");
        eprintln!(
            "{id}: {:.1} x {:.1} km, worst load {worst:.2}, hash {:#018x}",
            low / 1e3,
            high / 1e3,
            f.state_hash()
        );
        assert!(low > 280_000.0 && high < 320_000.0, "{id}: {low} x {high}");
        assert!(worst < 1.0, "{id}");
        let golden = GOLDEN.iter().find(|(g, _)| *g == id).map(|(_, h)| *h);
        if let Some(h) = golden {
            assert_eq!(
                f.state_hash(),
                h,
                "{id}: the flight differs from the recorded one"
            );
        }
    }
}

#[test]
fn the_sounding_rocket_passes_100_km_and_comes_back_down() {
    let (f, apex, _) = fly(
        &sandbox_parts::kit::sounding_rocket(),
        TWENTY_MINUTES,
        straight_up,
    );
    assert!(apex > 100_000.0, "apex {apex}");
    assert!(
        matches!(f.status, Status::Crashed | Status::BrokeUp),
        "{:?}",
        f.status
    );
}

/// Straight up, then a hard turn to 60 degrees at 5 km, in thick air.
fn hard_turn(f: &Flight) -> Input {
    let pitch = if f.altitude_m() > 5_000.0 { 60_000 } else { 0 };
    Input {
        throttle: 255,
        pitch_mdeg: pitch,
        stage: f.next_stage == 0,
    }
}

#[test]
fn turning_hard_in_thick_air_breaks_a_rocket() {
    let (f, _, _) = fly(
        &sandbox_parts::kit::kerosene_orbiter(),
        TWENTY_MINUTES,
        hard_turn,
    );
    let fail = f.failure.expect("it should break up");
    eprintln!(
        "broke at {:.1} s: body {} {:?}, {:.0} of {:.0}, share {:.2}",
        fail.tick.seconds(),
        fail.body,
        fail.kind,
        fail.load,
        fail.limit,
        fail.share
    );
    // Squeezed and bent at once: the two shares add up past 1.
    assert!(fail.share > 1.0);
    // Within seconds of the turn at 5 km, not later.
    assert!((30.0..40.0).contains(&fail.tick.seconds()));
}

#[test]
fn flights_repeat_exactly() {
    let c = sandbox_parts::kit::kerosene_orbiter();
    let (a, _, _) = fly(&c, 9_000, to_orbit);
    let (b, _, _) = fly(&c, 9_000, to_orbit);
    assert_eq!(a.state_hash(), b.state_hash());
}
