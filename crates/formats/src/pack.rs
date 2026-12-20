//! The mission pack: a class's missions on a USB stick, JSON, schema 1.
//!
//! A school server signs each pack with its own key, and the app accepts a
//! pack only from a server it has joined, so a pack cannot be edited on the
//! way. The signature covers the pack with its `signature` field empty.
//! Signing and checking happen in the server and the app; this crate only
//! says which bytes are signed.

use crate::craft::CraftFile;
use crate::mission::MissionFile;
use crate::{FileKind, can_read};
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "sandbox-pack";
pub const SCHEMA: u32 = 1;
/// The largest pack read: about twenty missions with their start crafts.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PackFile {
    pub format: String,
    pub schema: u32,
    /// The class the pack is for, as the teacher named it.
    pub class_name: String,
    /// The class's join code, so runs made from the pack go to that class.
    pub class_code: String,
    pub missions: Vec<PackMission>,
    /// The signing server's public key, 64 hex digits.
    pub public_key: String,
    /// The signature, 128 hex digits.
    pub signature: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PackMission {
    /// The server's id for the assignment.
    pub id: u64,
    pub mission: MissionFile,
    /// The craft to start from, if the mission names one.
    #[serde(default)]
    pub start_craft: Option<CraftFile>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PackError {
    TooLarge(usize),
    Json(String),
    NotAPack,
    TooNew(u32),
    Mission(String),
    Empty,
}

impl core::fmt::Display for PackError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PackError::TooLarge(n) => {
                write!(
                    f,
                    "the file is {n} bytes; a pack can be at most {MAX_BYTES}"
                )
            }
            PackError::Json(e) => write!(f, "not valid JSON: {e}"),
            PackError::NotAPack => write!(f, "not a sandbox mission pack"),
            PackError::TooNew(v) => write!(f, "schema {v} is newer than this build reads"),
            PackError::Mission(e) => write!(f, "a mission in the pack is not valid: {e}"),
            PackError::Empty => write!(f, "the pack has no missions"),
        }
    }
}

impl PackFile {
    /// Reads a pack and checks each mission. The signature is checked by
    /// the caller, against [`PackFile::signed_bytes`].
    ///
    /// # Errors
    /// What is wrong with the file.
    pub fn parse(text: &str) -> Result<Self, PackError> {
        if text.len() > MAX_BYTES {
            return Err(PackError::TooLarge(text.len()));
        }
        let head: crate::Header =
            serde_json::from_str(text).map_err(|e| PackError::Json(e.to_string()))?;
        if head.format != FORMAT {
            return Err(PackError::NotAPack);
        }
        if !can_read(FileKind::Pack, head.schema) {
            return Err(PackError::TooNew(head.schema));
        }
        let p: PackFile = serde_json::from_str(text).map_err(|e| PackError::Json(e.to_string()))?;
        if p.missions.is_empty() {
            return Err(PackError::Empty);
        }
        for m in &p.missions {
            m.mission
                .check()
                .map_err(|e| PackError::Mission(e.to_string()))?;
        }
        Ok(p)
    }

    /// The bytes the signature covers: the pack as compact JSON with the
    /// signature field empty.
    #[must_use]
    pub fn signed_bytes(&self) -> Vec<u8> {
        let mut unsigned = self.clone();
        unsigned.signature.clear();
        serde_json::to_vec(&unsigned).unwrap_or_default()
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST_ORBIT: &str = include_str!("../../../assets/missions/first_orbit.json");

    fn pack() -> PackFile {
        PackFile {
            format: FORMAT.into(),
            schema: SCHEMA,
            class_name: "9-B".into(),
            class_code: "ABCD2345".into(),
            missions: vec![PackMission {
                id: 1,
                mission: MissionFile::parse(FIRST_ORBIT).unwrap(),
                start_craft: None,
            }],
            public_key: "00".repeat(32),
            signature: "11".repeat(64),
        }
    }

    #[test]
    fn round_trips_and_signs_without_the_signature() {
        let p = pack();
        assert_eq!(PackFile::parse(&p.to_json()).unwrap(), p);
        let mut other = p.clone();
        other.signature = "22".repeat(64);
        assert_eq!(other.signed_bytes(), p.signed_bytes());
        other.class_name = "9-C".into();
        assert_ne!(other.signed_bytes(), p.signed_bytes());
    }

    #[test]
    fn refuses_empty_packs_and_bad_missions() {
        let mut p = pack();
        p.missions.clear();
        assert_eq!(PackFile::parse(&p.to_json()), Err(PackError::Empty));
        let mut p = pack();
        p.missions[0].mission.title.clear();
        assert!(matches!(
            PackFile::parse(&p.to_json()),
            Err(PackError::Mission(_))
        ));
    }
}
