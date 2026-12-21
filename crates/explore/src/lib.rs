//! The dream list. Each module is self-contained and deterministic: the
//! same inputs give the same numbers on every computer.

pub mod fluids;
pub mod galaxy;
pub mod imaginary;
pub mod industry;
pub mod light;
pub mod nbody;
pub mod radiation;
pub mod teststand;

/// Newton's gravitational constant, m³/(kg s²).
pub const G: f64 = 6.674_30e-11;
/// Standard gravity, m/s².
pub const G0: f64 = 9.806_65;
