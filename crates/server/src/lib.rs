//! The school server. It re-runs every submitted replay with the same
//! `sandbox-core` the student's machine ran, so the client and the server
//! cannot disagree. The HTTP layer (axum) and storage (SQLite) arrive in phase 4.

/// The simulation step the server re-runs replays at. It must equal the client's.
pub const STEP_SECONDS: f64 = sandbox_core::STEP_SECONDS;
