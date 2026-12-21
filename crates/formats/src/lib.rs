//! Craft, mission, replay and pack files: read and write, versioned.
//!
//! Every file starts with a format name and a schema version, and a reader
//! refuses a version newer than it knows. Each reader also checks the file's
//! size before parsing it, and its rules after, and says what to fix.
//! This crate only converts between bytes and types; it never opens files.

pub mod craft;
pub mod datapack;
pub mod mission;
pub mod pack;
pub mod replay;
pub mod run;

/// The two fields every file starts with, read first to pick the reader.
#[derive(serde::Deserialize)]
pub(crate) struct Header {
    pub format: String,
    pub schema: u32,
}

/// Kinds of file the game reads and writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Craft,
    Mission,
    Replay,
    Pack,
    Run,
}

/// The newest schema version this build can read, per file kind.
#[must_use]
pub fn newest_schema(kind: FileKind) -> u32 {
    match kind {
        FileKind::Replay | FileKind::Craft | FileKind::Mission | FileKind::Pack | FileKind::Run => {
            1
        }
    }
}

/// Whether this build can read a file of `kind` written with `schema`.
#[must_use]
pub fn can_read(kind: FileKind, schema: u32) -> bool {
    schema <= newest_schema(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_newer_schemas() {
        assert!(can_read(FileKind::Replay, 1));
        assert!(!can_read(FileKind::Replay, 2));
    }
}
