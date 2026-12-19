//! The simulation step must not allocate: it runs 60 times a second for a
//! whole lesson, and allocation is where pauses and platform differences hide.
//! This test binary counts every allocation the process makes.

use sandbox_core::rocket::{World, scripted_input};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::alloc::System;

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[test]
fn the_step_and_the_script_never_allocate() {
    let mut w = World::test_rocket(0x5A4D_B0C5);
    let region = Region::new(GLOBAL);
    for _ in 0..40_000 {
        let i = scripted_input(&w);
        w.step(i);
    }
    let _ = w.state_hash();
    let stats = region.change();
    assert_eq!(stats.allocations, 0, "{stats:?}");
    assert_eq!(stats.reallocations, 0, "{stats:?}");
}
