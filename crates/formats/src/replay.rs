//! The replay file: JSON, schema 1. Hashes are written as hex strings, because
//! JSON numbers cannot hold every 64-bit value exactly in every reader.
//!
//! This crate only converts between bytes and types; it never opens files.

use crate::{FileKind, can_read};
use sandbox_core::replay::Recording;
use sandbox_core::rocket::Input;
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "sandbox-replay";
pub const SCHEMA: u32 = 1;
/// The largest replay file read: a ten-minute flight fits well inside it.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayFile {
    pub format: String,
    pub schema: u32,
    /// The game version that recorded it, for the record. Verification uses
    /// the content hash and checkpoints, not this string.
    pub game_version: String,
    pub content_hash: String,
    pub seed: String,
    pub ticks: u64,
    /// [tick, throttle, pitch in millidegrees, stage 0 or 1]
    pub events: Vec<(u64, u8, i32, u8)>,
    /// [tick, state hash]
    pub checkpoints: Vec<(u64, String)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    TooLarge(usize),
    Json(String),
    NotAReplay,
    TooNew(u32),
    BadHex(String),
}

impl core::fmt::Display for ReadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ReadError::TooLarge(n) => write!(
                f,
                "the file is {n} bytes; a replay can be at most {MAX_BYTES}"
            ),
            ReadError::Json(e) => write!(f, "not valid JSON: {e}"),
            ReadError::NotAReplay => write!(f, "not a sandbox replay file"),
            ReadError::TooNew(v) => write!(f, "schema {v} is newer than this build reads"),
            ReadError::BadHex(s) => write!(f, "bad hash {s:?}"),
        }
    }
}

fn hex(v: u64) -> String {
    format!("{v:016x}")
}

fn unhex(s: &str) -> Result<u64, ReadError> {
    u64::from_str_radix(s, 16).map_err(|_| ReadError::BadHex(s.to_owned()))
}

impl ReplayFile {
    #[must_use]
    pub fn from_recording(rec: &Recording, game_version: &str) -> Self {
        ReplayFile {
            format: FORMAT.to_owned(),
            schema: SCHEMA,
            game_version: game_version.to_owned(),
            content_hash: hex(rec.content_hash),
            seed: hex(rec.seed),
            ticks: rec.ticks,
            events: rec
                .events
                .iter()
                .map(|(t, i)| (*t, i.throttle, i.pitch_mdeg, u8::from(i.stage)))
                .collect(),
            checkpoints: rec.checkpoints.iter().map(|(t, h)| (*t, hex(*h))).collect(),
        }
    }

    pub fn to_recording(&self) -> Result<Recording, ReadError> {
        let mut checkpoints = Vec::with_capacity(self.checkpoints.len());
        for (t, h) in &self.checkpoints {
            checkpoints.push((*t, unhex(h)?));
        }
        Ok(Recording {
            seed: unhex(&self.seed)?,
            content_hash: unhex(&self.content_hash)?,
            ticks: self.ticks,
            events: self
                .events
                .iter()
                .map(|(t, throttle, pitch, stage)| {
                    (
                        *t,
                        Input {
                            throttle: *throttle,
                            pitch_mdeg: *pitch,
                            stage: *stage != 0,
                        },
                    )
                })
                .collect(),
            checkpoints,
        })
    }

    pub fn parse(text: &str) -> Result<Self, ReadError> {
        if text.len() > MAX_BYTES {
            return Err(ReadError::TooLarge(text.len()));
        }
        let file: ReplayFile =
            serde_json::from_str(text).map_err(|e| ReadError::Json(e.to_string()))?;
        if file.format != FORMAT {
            return Err(ReadError::NotAReplay);
        }
        if !can_read(FileKind::Replay, file.schema) {
            return Err(ReadError::TooNew(file.schema));
        }
        Ok(file)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        // Compact JSON: a ten-minute replay must stay under 2 MB.
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_core::replay::{record, verify};
    use sandbox_core::rocket::scripted_input;

    #[test]
    fn refuses_a_file_over_2_mb_before_reading_it() {
        let text = " ".repeat(MAX_BYTES + 1);
        assert_eq!(
            ReplayFile::parse(&text),
            Err(ReadError::TooLarge(MAX_BYTES + 1))
        );
    }

    #[test]
    fn round_trips_and_verifies() {
        let rec = record(9, 3_000, scripted_input);
        let text = ReplayFile::from_recording(&rec, "test").to_json();
        let back = ReplayFile::parse(&text).unwrap().to_recording().unwrap();
        assert_eq!(back, rec);
        assert!(verify(&back).is_ok());
    }

    #[test]
    fn ten_minutes_fits_in_2_mb_even_if_the_input_changes_every_tick() {
        let rec = record(9, 36_000, scripted_input);
        let text = ReplayFile::from_recording(&rec, "test").to_json();
        assert!(text.len() < MAX_BYTES, "{} bytes", text.len());
    }

    #[test]
    fn refuses_other_files_and_newer_schemas() {
        assert!(matches!(
            ReplayFile::parse(r#"{"format":"x"}"#),
            Err(ReadError::Json(_))
        ));
        let rec = record(9, 100, scripted_input);
        let mut f = ReplayFile::from_recording(&rec, "test");
        f.schema = SCHEMA + 1;
        assert_eq!(
            ReplayFile::parse(&f.to_json()),
            Err(ReadError::TooNew(SCHEMA + 1))
        );
        f.schema = SCHEMA;
        f.format = "other".into();
        assert_eq!(ReplayFile::parse(&f.to_json()), Err(ReadError::NotAReplay));
    }
}
