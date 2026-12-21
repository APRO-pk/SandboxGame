//! The classroom's rules, shared by the app and the school server so both
//! mark a run the same way:
//!
//! - [`rules`]: whether a craft keeps a mission's build rules.
//! - [`judge`]: whether a flight met the goal, and its score.
//! - [`verify`]: a run file flown again from the pad and checked.
//! - [`feasible`]: whether any allowed build can reach a mission's goal.
//! - [`results`]: a class's runs summed up for the teacher, and as CSV.
//!
//! Nothing here calls a run cheating. A run that cannot be checked is
//! marked unverified with the reason, and the teacher decides.
//!
//! Simulation crate: no UI, file or network I/O.

pub mod agency;
pub mod coach;
pub mod controls;
pub mod crew;
pub mod feasible;
pub mod judge;
pub mod library;
pub mod results;
pub mod rules;
pub mod verify;

pub use judge::{Outcome, Stats, Tracker};
pub use verify::{make_run, verify};
