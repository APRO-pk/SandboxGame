//! Vehicles other than the launch stack: satellites with power and heat
//! limits, docking in orbit, aircraft and ground vehicles, and the heat a
//! craft takes from the air. Every model here is deterministic (det_math
//! only, fixed steps), so its results replay the same on every machine.

pub mod aircraft;
pub mod base;
pub mod docking;
pub mod heating;
pub mod rover;
pub mod satellite;

/// Standard gravity, m/s^2.
pub const G0: f64 = 9.806_65;
