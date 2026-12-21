//! The data pack: challenges, planets, scripts and plug-ins to share, as
//! one JSON file, schema 1.
//!
//! Anyone can make a pack. A school server signs the packs its teacher has
//! approved for the library, so the app can show which ones came from the
//! school. The signature covers the pack with its `signature` field empty.
//! A pack's contents are checked again by the app on install: challenges as
//! missions, planets by the planet editor, scripts by the script parser and
//! plug-ins by the WebAssembly loader, which refuses any import.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const FORMAT: &str = "sandbox-datapack";
pub const SCHEMA: u32 = 1;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_ITEMS: usize = 64;
pub const MAX_PLUGIN_BYTES: usize = 256 * 1024;
pub const MAX_SCRIPT: usize = 20_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DataPack {
    pub format: String,
    pub schema: u32,
    /// A file-safe id: letters, digits, spaces, - and _.
    pub id: String,
    pub name: String,
    pub author: String,
    #[serde(default)]
    pub about: String,
    /// Who it was remixed from, oldest first, as "name by author".
    #[serde(default)]
    pub credits: Vec<String>,
    #[serde(default)]
    pub challenges: Vec<PackChallenge>,
    #[serde(default)]
    pub planets: Vec<Value>,
    #[serde(default)]
    pub scripts: Vec<PackScript>,
    #[serde(default)]
    pub plugins: Vec<PackPlugin>,
    /// The signing server's public key, 64 hex digits, or empty.
    #[serde(default)]
    pub public_key: String,
    /// The signature, 128 hex digits, or empty.
    #[serde(default)]
    pub signature: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PackChallenge {
    pub name: String,
    /// The challenge as the goal editor writes it.
    pub form: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PackScript {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PackPlugin {
    pub name: String,
    #[serde(default)]
    pub about: String,
    /// The WebAssembly module as hex.
    pub wasm_hex: String,
}

/// Whether `s` is a usable file-safe id.
#[must_use]
pub fn valid_id(s: &str) -> bool {
    let n = s.chars().count();
    (1..=40).contains(&n)
        && s.trim() == s
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_')
}

fn short(what: &str, s: &str, max: usize, empty_ok: bool) -> Result<(), String> {
    let n = s.trim().chars().count();
    if (!empty_ok && n == 0) || n > max {
        return Err(format!(
            "{what} must be {} to {max} letters",
            u8::from(!empty_ok)
        ));
    }
    Ok(())
}

/// Hex to bytes.
#[must_use]
pub fn from_hex(h: &str) -> Option<Vec<u8>> {
    if !h.len().is_multiple_of(2) {
        return None;
    }
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(h.get(i..i + 2)?, 16).ok())
        .collect()
}

/// Bytes to lowercase hex.
#[must_use]
pub fn to_hex(b: &[u8]) -> String {
    use core::fmt::Write;
    b.iter()
        .fold(String::with_capacity(b.len() * 2), |mut s, x| {
            let _ = write!(s, "{x:02x}");
            s
        })
}

impl DataPack {
    /// An empty pack, ready to fill.
    #[must_use]
    pub fn new(id: &str, name: &str, author: &str) -> Self {
        DataPack {
            format: FORMAT.into(),
            schema: SCHEMA,
            id: id.into(),
            name: name.into(),
            author: author.into(),
            about: String::new(),
            credits: Vec::new(),
            challenges: Vec::new(),
            planets: Vec::new(),
            scripts: Vec::new(),
            plugins: Vec::new(),
            public_key: String::new(),
            signature: String::new(),
        }
    }

    /// Reads a pack and checks its shape. The contents are checked by the
    /// app; the signature by whoever trusts the key.
    ///
    /// # Errors
    /// What is wrong with the file.
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > MAX_BYTES {
            return Err(format!(
                "the file is {} bytes; a data pack can be at most {MAX_BYTES}",
                text.len()
            ));
        }
        let p: DataPack =
            serde_json::from_str(text).map_err(|e| format!("not a data pack: {e}"))?;
        p.check()?;
        Ok(p)
    }

    /// Checks names, sizes and counts.
    ///
    /// # Errors
    /// The first problem found.
    pub fn check(&self) -> Result<(), String> {
        if self.format != FORMAT {
            return Err("not a sandbox data pack".into());
        }
        if self.schema > SCHEMA {
            return Err(format!(
                "schema {} is newer than this build reads",
                self.schema
            ));
        }
        if !valid_id(&self.id) {
            return Err("a pack id uses 1 to 40 letters, digits, spaces, - and _".into());
        }
        short("the name", &self.name, 60, false)?;
        short("the author", &self.author, 60, false)?;
        short("the description", &self.about, 400, true)?;
        let n =
            self.challenges.len() + self.planets.len() + self.scripts.len() + self.plugins.len();
        if n == 0 {
            return Err("the pack is empty".into());
        }
        if n > MAX_ITEMS {
            return Err(format!(
                "a pack holds at most {MAX_ITEMS} things; this one has {n}"
            ));
        }
        for c in &self.challenges {
            short("a challenge name", &c.name, 60, false)?;
        }
        for s in &self.scripts {
            short("a script name", &s.name, 60, false)?;
            if s.text.len() > MAX_SCRIPT {
                return Err(format!(
                    "the script \"{}\" is longer than {MAX_SCRIPT} letters",
                    s.name
                ));
            }
        }
        for p in &self.plugins {
            short("a plug-in name", &p.name, 60, false)?;
            let b = from_hex(&p.wasm_hex)
                .ok_or_else(|| format!("the plug-in \"{}\" is not hex", p.name))?;
            if b.len() > MAX_PLUGIN_BYTES {
                return Err(format!(
                    "the plug-in \"{}\" is over {MAX_PLUGIN_BYTES} bytes",
                    p.name
                ));
            }
        }
        Ok(())
    }

    /// The bytes a signature covers.
    #[must_use]
    pub fn signed_bytes(&self) -> Vec<u8> {
        let mut p = self.clone();
        p.signature = String::new();
        serde_json::to_vec(&p).unwrap_or_default()
    }

    /// The plug-in's WebAssembly bytes.
    #[must_use]
    pub fn wasm(&self, i: usize) -> Option<Vec<u8>> {
        from_hex(&self.plugins.get(i)?.wasm_hex)
    }

    /// Counts of challenges, planets, scripts and plug-ins.
    #[must_use]
    pub fn counts(&self) -> [usize; 4] {
        [
            self.challenges.len(),
            self.planets.len(),
            self.scripts.len(),
            self.plugins.len(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one() -> DataPack {
        let mut p = DataPack::new("orbit-kit", "Orbit kit", "Ms Khan");
        p.scripts.push(PackScript {
            name: "Climb".into(),
            text: "throttle(100)".into(),
        });
        p
    }

    #[test]
    fn a_pack_round_trips_and_checks() {
        let p = one();
        let t = serde_json::to_string(&p).expect("json");
        assert_eq!(DataPack::parse(&t).expect("parse"), p);
    }

    #[test]
    fn bad_packs_are_named() {
        let mut p = one();
        p.scripts.clear();
        assert_eq!(p.check().unwrap_err(), "the pack is empty");
        let mut p = one();
        p.id = "../etc".into();
        assert!(p.check().unwrap_err().contains("pack id"));
        let mut p = one();
        p.plugins.push(PackPlugin {
            name: "x".into(),
            about: String::new(),
            wasm_hex: "zz".into(),
        });
        assert!(p.check().unwrap_err().contains("not hex"));
        assert!(DataPack::parse("{\"format\":\"sandbox-pack\"}").is_err());
    }

    #[test]
    fn the_signature_is_left_out_of_what_it_signs() {
        let mut p = one();
        let a = p.signed_bytes();
        p.signature = "ab".repeat(64);
        assert_eq!(a, p.signed_bytes());
        p.name = "Changed".into();
        assert_ne!(a, p.signed_bytes());
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(
            from_hex(&to_hex(&[0, 1, 254, 255])).expect("hex"),
            vec![0, 1, 254, 255]
        );
        assert!(from_hex("abc").is_none());
    }
}
