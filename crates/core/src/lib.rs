//! Deterministic simulation core for the sandbox.
//!
//! This crate must never depend on Tauri, wgpu or any network crate
//! (checked by `tools/depcheck.sh`). Maths that can differ between
//! platforms goes through [`det_math`]; clippy bans the standard versions
//! in this crate (see `clippy.toml`).

pub mod atmosphere;
pub mod det_math;
pub mod flight;
pub mod hash;
pub mod replay;
pub mod rng;
pub mod rocket;
pub mod vec3;
pub mod vehicle;

/// The fixed simulation step, in seconds. The sim never reads the wall clock.
pub const STEP_SECONDS: f64 = 1.0 / 60.0;

/// Simulation ticks since the start of a run. A tick counter, not time, drives the sim.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(pub u64);

impl Tick {
    /// The next tick.
    #[must_use]
    pub fn next(self) -> Self {
        Tick(self.0 + 1)
    }

    /// Simulated time at this tick, in seconds.
    #[must_use]
    pub fn seconds(self) -> f64 {
        // Exact for any tick count a session can reach (below 2^53).
        self.0 as f64 * STEP_SECONDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_ticks_is_one_second() {
        let mut t = Tick::default();
        for _ in 0..60 {
            t = t.next();
        }
        assert_eq!(t, Tick(60));
        assert!((t.seconds() - 1.0).abs() < 1e-12);
    }
}
