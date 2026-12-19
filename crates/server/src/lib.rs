//! The school server. It re-runs every submitted replay with the same
//! `sandbox-core` the student's machine ran, so the client and the server
//! cannot disagree. The HTTP layer (axum) and storage (SQLite) arrive in phase 4.

use sandbox_core::replay::{Mismatch, verify};
use sandbox_formats::replay::ReplayFile;

/// The simulation step the server re-runs replays at. It must equal the client's.
pub const STEP_SECONDS: f64 = sandbox_core::STEP_SECONDS;

/// Reads a replay file and re-runs it. Returns the final state hash, or the
/// reason it did not verify. A run that does not verify is reported with its
/// reason for a teacher to look at; it is never called cheating automatically.
pub fn verify_file(path: &str) -> Result<u64, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read: {e}"))?;
    let file = ReplayFile::parse(&text).map_err(|e| e.to_string())?;
    let rec = file.to_recording().map_err(|e| e.to_string())?;
    verify(&rec).map_err(|m| match m {
        Mismatch::Content { expected, found } => {
            format!("made with a different craft or world (content {expected:016x}, this build {found:016x})")
        }
        Mismatch::Checkpoint { tick, expected, found } => format!(
            "state differs at tick {tick} ({:.1} s): expected {expected:016x}, got {found:016x}",
            tick as f64 * STEP_SECONDS
        ),
        Mismatch::Malformed => "events or checkpoints are out of order".to_owned(),
    })
}
