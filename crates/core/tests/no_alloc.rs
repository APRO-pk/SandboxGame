//! The simulation step must not allocate: it runs 60 times a second for a
//! whole lesson, and allocation is where pauses and platform differences hide.
//! This test binary counts every allocation the process makes.
//!
//! The counter is process-wide, so the test harness's own threads can add a
//! stray allocation now and then (seen on a macOS runner). The steps are
//! therefore counted in chunks: a step that allocates shows up in every
//! chunk, a stray allocation in one or two.

use sandbox_core::rocket::{World, scripted_input};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::alloc::System;

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[test]
fn the_step_and_the_script_never_allocate() {
    let mut w = World::test_rocket(0x5A4D_B0C5);
    // Warm up, so any one-time setup happens before counting.
    for _ in 0..100 {
        let i = scripted_input(&w);
        w.step(i);
    }
    let mut dirty = Vec::with_capacity(40);
    for chunk in 0..40 {
        let region = Region::new(GLOBAL);
        for _ in 0..1_000 {
            let i = scripted_input(&w);
            w.step(i);
        }
        let _ = w.state_hash();
        let s = region.change();
        if s.allocations + s.reallocations > 0 {
            dirty.push((chunk, s.allocations, s.reallocations));
        }
    }
    assert!(dirty.len() <= 2, "chunks that allocated: {dirty:?}");
}
