//! The run file: one student's attempt at one mission, JSON, schema 1.
//!
//! A run holds everything needed to fly it again from the pad: the craft,
//! the seed, every input that changed and every stretch flown on rails. The
//! school server flies it again with the same core and checks that it ends
//! in the same state, so a result is never taken on trust. Hashes are hex
//! strings, as in the replay file.
//!
//! This crate only converts between bytes and types; it never opens files.

use crate::craft::CraftFile;
use crate::{FileKind, can_read};
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "sandbox-run";
pub const SCHEMA: u32 = 1;
/// The largest run file read: a craft (at most 200 KB) and a long flight.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
/// A student's name: at most this many characters.
pub const MAX_NAME_CHARS: usize = 60;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunFile {
    pub format: String,
    pub schema: u32,
    /// The game version that recorded it, for the record.
    pub game_version: String,
    /// The mission's content hash: the rules it was flown under.
    pub mission_hash: String,
    /// The chemistry tables' content hash: the game data it was flown with.
    pub tables_hash: String,
    pub student: String,
    pub craft: CraftFile,
    pub seed: String,
    /// [tick, throttle, pitch in millidegrees, stage 0 or 1], each the
    /// input from that tick on.
    pub inputs: Vec<(u64, u8, i32, u8)>,
    /// [from tick, to tick] flown on rails.
    pub rails: Vec<(u64, u64)>,
    /// The tick the run was handed in at.
    pub end_tick: u64,
    /// The state hash at `end_tick`.
    pub end_hash: String,
    /// What the game told the student, so a teacher can see if the server
    /// disagrees. The server's own re-run decides the mark.
    pub claimed_pass: bool,
    /// Seconds the autopilot flew, as the app recorded it.
    #[serde(default)]
    pub autopilot_s: f64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RunError {
    TooLarge(usize),
    Json(String),
    NotARun,
    TooNew(u32),
    BadHex(String),
    BadName,
    Unordered,
}

impl core::fmt::Display for RunError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RunError::TooLarge(n) => {
                write!(f, "the file is {n} bytes; a run can be at most {MAX_BYTES}")
            }
            RunError::Json(e) => write!(f, "not valid JSON: {e}"),
            RunError::NotARun => write!(f, "not a sandbox run file"),
            RunError::TooNew(v) => write!(f, "schema {v} is newer than this build reads"),
            RunError::BadHex(s) => write!(f, "bad hash {s:?}"),
            RunError::BadName => write!(
                f,
                "the student's name must be 1 to {MAX_NAME_CHARS} characters"
            ),
            RunError::Unordered => write!(
                f,
                "inputs and rails must be in tick order and end by the last tick"
            ),
        }
    }
}

/// A 64-bit value as 16 hex digits.
#[must_use]
pub fn hex(v: u64) -> String {
    format!("{v:016x}")
}

/// 16 hex digits back to a value.
///
/// # Errors
/// If `s` is not hex or too long.
pub fn unhex(s: &str) -> Result<u64, RunError> {
    if s.is_empty() || s.len() > 16 {
        return Err(RunError::BadHex(s.to_owned()));
    }
    u64::from_str_radix(s, 16).map_err(|_| RunError::BadHex(s.to_owned()))
}

impl RunFile {
    /// Reads and checks a run.
    ///
    /// # Errors
    /// What is wrong with the file, in words a teacher can act on.
    pub fn parse(text: &str) -> Result<Self, RunError> {
        if text.len() > MAX_BYTES {
            return Err(RunError::TooLarge(text.len()));
        }
        let head: crate::Header =
            serde_json::from_str(text).map_err(|e| RunError::Json(e.to_string()))?;
        if head.format != FORMAT {
            return Err(RunError::NotARun);
        }
        if !can_read(FileKind::Run, head.schema) {
            return Err(RunError::TooNew(head.schema));
        }
        let r: RunFile = serde_json::from_str(text).map_err(|e| RunError::Json(e.to_string()))?;
        r.check()?;
        Ok(r)
    }

    /// The rules every run keeps, whatever its mission.
    ///
    /// # Errors
    /// The first rule broken.
    pub fn check(&self) -> Result<(), RunError> {
        let n = self.student.trim().chars().count();
        if n == 0 || n > MAX_NAME_CHARS {
            return Err(RunError::BadName);
        }
        for h in [
            &self.mission_hash,
            &self.tables_hash,
            &self.seed,
            &self.end_hash,
        ] {
            unhex(h)?;
        }
        let inputs_ok = self.inputs.windows(2).all(|w| w[0].0 < w[1].0)
            && self.inputs.last().is_none_or(|i| i.0 <= self.end_tick);
        let rails_ok = self.rails.iter().all(|r| r.0 < r.1 && r.1 <= self.end_tick)
            && self.rails.windows(2).all(|w| w[0].1 <= w[1].0);
        if !(inputs_ok && rails_ok) {
            return Err(RunError::Unordered);
        }
        Ok(())
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_ROCKET: &str = include_str!("../../../assets/crafts/test_rocket.json");

    fn run() -> RunFile {
        RunFile {
            format: FORMAT.into(),
            schema: SCHEMA,
            game_version: "test".into(),
            mission_hash: hex(1),
            tables_hash: hex(2),
            student: "Ayesha".into(),
            craft: CraftFile::parse(TEST_ROCKET).unwrap(),
            seed: hex(3),
            inputs: vec![(0, 255, 0, 0), (120, 255, 5_000, 0)],
            rails: vec![(600, 9_000)],
            end_tick: 10_000,
            end_hash: hex(4),
            claimed_pass: false,
            autopilot_s: 0.0,
        }
    }

    #[test]
    fn round_trips() {
        let r = run();
        assert_eq!(RunFile::parse(&r.to_json()).unwrap(), r);
    }

    #[test]
    fn refuses_what_it_should() {
        let bad = |f: &dyn Fn(&mut RunFile)| {
            let mut r = run();
            f(&mut r);
            RunFile::parse(&r.to_json()).unwrap_err()
        };
        assert_eq!(bad(&|r| r.student = "  ".into()), RunError::BadName);
        assert_eq!(bad(&|r| r.student = "x".repeat(61)), RunError::BadName);
        assert_eq!(
            bad(&|r| r.seed = "zz".into()),
            RunError::BadHex("zz".into())
        );
        assert_eq!(bad(&|r| r.inputs.reverse()), RunError::Unordered);
        assert_eq!(
            bad(&|r| r.rails = vec![(9_000, 20_000)]),
            RunError::Unordered
        );
        assert_eq!(bad(&|r| r.schema = 9), RunError::TooNew(9));
        assert_eq!(bad(&|r| r.format = "x".into()), RunError::NotARun);
        assert_eq!(
            RunFile::parse(&" ".repeat(MAX_BYTES + 1)),
            Err(RunError::TooLarge(MAX_BYTES + 1))
        );
    }
}
