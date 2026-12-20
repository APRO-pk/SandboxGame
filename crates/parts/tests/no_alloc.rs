//! A flight step must not allocate in steady flight: allocation is slow and
//! its timing varies. Staging may allocate (debris is created then).
//!
//! The counter is process-wide, so the harness's own threads can add a stray
//! allocation now and then: the steps are counted in chunks, and a step that
//! allocates would show up in every chunk.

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
    let mut dirty = Vec::with_capacity(30);
    for chunk in 0..30 {
        let region = Region::new(GLOBAL);
        for _ in 0..100 {
            let i = autopilot(&f, AUTOPILOT_TARGET_M);
            if !i.stage {
                f.step(i);
            }
        }
        let n = region.change().allocations;
        if n > 0 {
            dirty.push((chunk, n));
        }
    }
    assert!(dirty.len() <= 2, "chunks that allocated: {dirty:?}");
}
