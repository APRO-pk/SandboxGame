//! A flight step must not allocate in steady flight: allocation is slow and
//! its timing varies. Staging may allocate (debris is created then).

use sandbox_core::flight::{AUTOPILOT_TARGET_M, Flight, autopilot};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::alloc::System;

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[test]
fn a_step_in_flight_does_not_allocate() {
    let tables = sandbox_chem::Tables::builtin().expect("tables");
    let a = sandbox_parts::assemble(&sandbox_parts::kit::kerosene_orbiter(), &tables)
        .expect("assembles");
    let mut f = Flight::new(a.vehicle, 3);
    // Lift off and climb through max-q; the first stage is lit by then.
    for _ in 0..600 {
        let i = autopilot(&f, AUTOPILOT_TARGET_M);
        f.step(i);
    }
    let region = Region::new(GLOBAL);
    for _ in 0..3_000 {
        let i = autopilot(&f, AUTOPILOT_TARGET_M);
        if !i.stage {
            f.step(i);
        }
    }
    assert_eq!(region.change().allocations, 0);
}
