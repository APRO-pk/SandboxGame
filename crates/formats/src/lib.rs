//! Craft, mission, replay and pack files: read and write, versioned.
//!
//! Phase 2 defines the formats. Phase 0 fixes the version rule: every file
//! starts with a format name and a schema version, and a reader refuses a
//! version newer than it knows.

pub mod replay;

/// Kinds of file the game reads and writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Craft,
    Mission,
    Replay,
    Pack,
}

/// The newest schema version this build can read, per file kind.
#[must_use]
pub fn newest_schema(kind: FileKind) -> u32 {
    match kind {
        FileKind::Replay => 1,
        FileKind::Craft | FileKind::Mission | FileKind::Pack => 0,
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
