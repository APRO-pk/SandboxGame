//! Phase 1 spike. Run in release:
//!
//!     cargo run --release -p spike-physics
//!
//! Prints step times for a 500-part craft in rapier and in a small custom
//! solver, the state hash of each run (twice, to show it repeats), and the
//! time for the same per-tick systems in hecs and bevy_ecs.

mod custom;
mod ecs;
mod rapier;

use std::time::Instant;

pub const PARTS: usize = 500;
pub const TICKS: usize = 600;

pub struct Timing {
    pub mean_us: f64,
    pub max_us: f64,
    /// Slowest step after the first, which includes one-off setup.
    pub max_after_first_us: f64,
    pub slowest_tick: usize,
}

pub fn time_steps(mut step: impl FnMut()) -> Timing {
    let mut total = 0.0;
    let mut max: f64 = 0.0;
    let mut max_after_first: f64 = 0.0;
    let mut slowest_tick = 0;
    for tick in 0..TICKS {
        let t = Instant::now();
        step();
        let us = t.elapsed().as_secs_f64() * 1e6;
        total += us;
        if us > max {
            max = us;
            slowest_tick = tick;
        }
        if tick > 0 {
            max_after_first = max_after_first.max(us);
        }
    }
    Timing {
        mean_us: total / TICKS as f64,
        max_us: max,
        max_after_first_us: max_after_first,
        slowest_tick,
    }
}

fn main() {
    let budget_us = 1e6 / 60.0;
    println!(
        "{PARTS} parts, {TICKS} ticks at 60 steps a second (budget {budget_us:.0} us a step)\n"
    );

    for (name, run) in [
        (
            "rapier, impulse joints",
            rapier::run as fn() -> (Timing, u64, String),
        ),
        ("rapier, multibody joints", rapier::run_multibody),
        ("custom rigid assembly", custom::run),
    ] {
        let (t, h1, tip) = run();
        let (_, h2, _) = run();
        println!(
            "{name:<26} mean {:>8.1} us  max {:>10.1} us (tick {}), max after tick 0 {:>8.1} us  {:>5.1}% of budget  repeat hash {}  stack stretch {tip}",
            t.mean_us,
            t.max_us,
            t.slowest_tick,
            t.max_after_first_us,
            t.mean_us / budget_us * 100.0,
            if h1 == h2 { "same" } else { "DIFFERENT" },
        );
    }

    println!(
        "\nrapier small-scene hash (pinned in tests for all CI platforms): {:016x}\n",
        rapier::small_scene_hash()
    );
    for (name, run) in [
        ("hecs", ecs::run_hecs as fn() -> (Timing, u64)),
        ("bevy_ecs", ecs::run_bevy),
    ] {
        let (t, h) = run();
        println!(
            "{name:<10} load pass over {PARTS} parts: mean {:>7.2} us  max {:>7.2} us  result {h:016x}",
            t.mean_us, t.max_us
        );
    }
}
