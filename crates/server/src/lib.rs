//! The school server: one binary with SQLite, on one lab PC. It keeps the
//! classes, missions, assignments and runs, and marks each run by flying it
//! again with the same core the student's machine ran, so the two cannot
//! disagree.
//!
//! A run that does not verify is reported with its reason for a teacher to
//! look at; it is never called cheating automatically.

pub mod api;
pub mod db;

use db::Db;
use ed25519_dalek::SigningKey;
use sandbox_core::replay::{Mismatch, verify};
use sandbox_formats::replay::ReplayFile;
use std::sync::Arc;

/// The simulation step the server re-runs replays at. It must equal the client's.
pub const STEP_SECONDS: f64 = sandbox_core::STEP_SECONDS;
/// The port the server listens on unless told otherwise.
pub const DEFAULT_PORT: u16 = 7878;
/// Pakistan Standard Time, UTC+5, for the times shown to teachers.
pub const DEFAULT_UTC_OFFSET_MIN: i32 = 300;

/// Reads a replay file and re-runs it. Returns the final state hash, or the
/// reason it did not verify.
///
/// # Errors
/// Why it did not verify.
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

/// Bytes as lower-case hex.
#[must_use]
pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hex back to bytes.
#[must_use]
pub fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// `n` random bytes from the operating system, as hex.
///
/// # Panics
/// If the operating system has no random source.
#[must_use]
pub fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("the operating system's random source");
    to_hex(&b)
}

/// A class join code: eight letters and digits with none that look alike
/// (no 0, O, 1, I or L), easy to read off a board.
#[must_use]
pub fn random_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("the operating system's random source");
    b.iter()
        .map(|x| ALPHABET[usize::from(*x) % ALPHABET.len()] as char)
        .collect()
}

/// Compares two secrets in time that does not depend on where they differ.
#[must_use]
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

#[must_use]
pub fn public_key_hex(key: &SigningKey) -> String {
    to_hex(key.verifying_key().as_bytes())
}

/// Now as `YYYY-MM-DD HH:MM` at `offset_min` from UTC.
#[must_use]
pub fn stamp(offset_min: i32) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    stamp_at(i64::try_from(secs).unwrap_or(0) + i64::from(offset_min) * 60)
}

/// Seconds since 1970 as `YYYY-MM-DD HH:MM`.
#[must_use]
pub fn stamp_at(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}",
        rem / 3_600,
        rem % 3_600 / 60
    )
}

/// The server's signing key and teacher key, made on first start and kept
/// in the database.
///
/// # Errors
/// On a database error.
pub fn keys(db: &Db) -> Result<(SigningKey, String), String> {
    let secret = match db.setting("signing_key").and_then(|h| from_hex(&h)) {
        Some(b) if b.len() == 32 => b,
        _ => {
            let h = random_hex(32);
            db.set_setting("signing_key", &h)?;
            from_hex(&h).unwrap_or_default()
        }
    };
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(&secret);
    let teacher = match db.setting("teacher_key") {
        Some(k) => k,
        None => {
            let k = random_hex(16);
            db.set_setting("teacher_key", &k)?;
            k
        }
    };
    Ok((SigningKey::from_bytes(&bytes), teacher))
}

/// The server's state from an open database.
///
/// # Errors
/// If the keys cannot be made or the game data does not load.
pub fn state(db: Db, utc_offset_min: i32) -> Result<Arc<api::AppState>, String> {
    let (key, teacher_key) = keys(&db)?;
    let tables = sandbox_chem::Tables::builtin().map_err(|e| format!("{e:?}"))?;
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    Ok(Arc::new(api::AppState {
        db,
        tables,
        key,
        teacher_key,
        // Leave a core for the network and the database.
        flights: tokio::sync::Semaphore::new(cores.saturating_sub(1).clamp(1, 8)),
        utc_offset_min,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_codes() {
        assert_eq!(stamp_at(0), "1970-01-01 00:00");
        assert_eq!(stamp_at(1_798_761_600 + 5 * 3600), "2027-01-01 05:00");
        assert_eq!(stamp_at(951_782_400), "2000-02-29 00:00");
        let c = random_code();
        assert_eq!(c.len(), 8);
        assert!(!c.contains(['0', 'O', '1', 'I', 'L']));
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab"));
        assert_eq!(from_hex(&to_hex(&[0, 255, 16])), Some(vec![0, 255, 16]));
    }
}
