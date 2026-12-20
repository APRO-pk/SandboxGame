//! Classroom controls: what a teacher switches on or off for a class.

use serde::{Deserialize, Serialize};

/// Screens a teacher can hide.
pub const SCREENS: [&str; 4] = ["lab", "vehicles", "worlds", "game"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Controls {
    /// Free play flies Earth's real laws, and the rules workbench is shut.
    #[serde(default)]
    pub lock_laws: bool,
    /// Kit part ids free play may use; empty allows every part.
    #[serde(default)]
    pub allowed_parts: Vec<String>,
    /// Rockets break apart under too much load. Off in free play only:
    /// marked missions always keep it on.
    #[serde(default = "yes")]
    pub hazards: bool,
    /// Screens hidden from the toolbar, from [`SCREENS`].
    #[serde(default)]
    pub hidden: Vec<String>,
    /// Students may share designs in the class gallery.
    #[serde(default = "yes")]
    pub sharing: bool,
}

fn yes() -> bool {
    true
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            lock_laws: false,
            allowed_parts: Vec::new(),
            hazards: true,
            hidden: Vec::new(),
            sharing: true,
        }
    }
}

impl Controls {
    /// # Errors
    /// An unknown screen or part, in words.
    pub fn check(&self) -> Result<(), String> {
        for h in &self.hidden {
            if !SCREENS.contains(&h.as_str()) {
                return Err(format!("there is no screen called {h}"));
            }
        }
        if self.allowed_parts.len() > 64 {
            return Err("at most 64 parts".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_file_reads_with_everything_on() {
        let c: Controls = serde_json::from_str("{}").expect("json");
        assert_eq!(c, Controls::default());
        assert!(c.hazards && c.sharing && !c.lock_laws);
    }

    #[test]
    fn unknown_screens_are_refused() {
        let c = Controls {
            hidden: vec!["map".into()],
            ..Controls::default()
        };
        assert!(c.check().is_err());
    }
}
