//! Prints the panels' data for a few moments as JSON, from the same bridge
//! the app uses, so the HUD can be checked in a browser with real numbers:
//! `cargo run -p sandbox-desktop --example hud_fixtures > fixtures.json`.

use sandbox_chem::Tables;
use sandbox_core::flight::{Flight, Status};
use sandbox_core::rocket::Input;
use sandbox_desktop_lib::game::{self, Design};
use sandbox_desktop_lib::ipc::Phase;
use sandbox_sim::{Pilot, Session};

fn main() {
    let tables = Tables::builtin().expect("tables");
    let d = Design::template("kerosene_orbiter", &tables).expect("template");
    let builder = game::builder_state(&d, &[]);
    let vehicle = d.assembly.as_ref().expect("assembles").vehicle.clone();

    let mut s = Session::new(vehicle.clone(), 1);
    s.pilot = Pilot::ToOrbit;
    let mut climb = None;
    for _ in 0..60 * 1200 {
        s.frame(Input::default());
        if s.flight.tick.0 == 60 * 45 {
            climb = Some(game::summary(&s, &s.flight, None));
        }
        if game::phase(&s.flight, false) == Phase::Orbit && s.flight.input.throttle == 0 {
            break;
        }
    }
    let p = game::plan_at(&s.flight, true, 120.0, 0.0).expect("plan");
    s.set_plan(Some(p));
    let orbit = game::summary(&s, &s.flight, None);
    let series: Vec<[f64; 2]> = s
        .recorder
        .series(sandbox_sim::recorder::Series::Altitude, 300)
        .into_iter()
        .map(|(t, v)| [t, v])
        .collect();

    let mut b = Session::new(vehicle, 3);
    let mut i = Input {
        throttle: 255,
        pitch_mdeg: 0,
        stage: true,
    };
    for _ in 0..60 * 120 {
        if b.flight.tick.0 > 60 * 30 {
            i.pitch_mdeg = 60_000;
        }
        b.frame(i);
        i.stage = false;
        if b.flight.status == Status::BrokeUp {
            break;
        }
    }
    let _: &Flight = &b.flight;
    let broke = game::summary(&b, &b.flight, None);
    let load: Vec<[f64; 2]> = b
        .recorder
        .series(sandbox_sim::recorder::Series::Load, 300)
        .into_iter()
        .map(|(t, v)| [t, v])
        .collect();

    let j = |v: &dyn erased::Ser| v.json();
    println!(
        "{{\"builder\": {}, \"climb\": {}, \"orbit\": {}, \"broke\": {}, \"altitude\": {}, \"load\": {}}}",
        j(&builder),
        j(&climb.expect("climb")),
        j(&orbit),
        j(&broke),
        j(&series),
        j(&load)
    );
}

mod erased {
    pub trait Ser {
        fn json(&self) -> String;
    }
    impl<T: serde::Serialize> Ser for T {
        fn json(&self) -> String {
            serde_json::to_string(self).expect("json")
        }
    }
}
