//! The student's files. Everything the app saves lives in one folder (by
//! default `Documents/Sandbox`); a name from the panels is never a path, so
//! nothing outside that folder can be read or written. Every craft is checked
//! by the formats crate before it is written and after it is read.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use sandbox_formats::craft::{CraftFile, MAX_BYTES};

/// The extension of a saved craft.
const CRAFT_EXT: &str = ".craft.json";
/// The slot autosave writes to.
pub const AUTOSAVE: &str = "autosave";
/// How often autosave runs.
pub const AUTOSAVE_EVERY: Duration = Duration::from_secs(5);
/// The longest name a craft can have.
pub const MAX_NAME: usize = 64;

/// Why a file could not be saved or loaded, in words for the panels.
#[derive(Debug, PartialEq, Eq)]
pub enum FileError {
    BadName,
    NotFound,
    Craft(String),
    Io(String),
}

impl core::fmt::Display for FileError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            FileError::BadName => write!(
                f,
                "a name can use letters, digits, spaces, - and _, up to {MAX_NAME} characters"
            ),
            FileError::NotFound => write!(f, "there is no craft with that name"),
            FileError::Craft(e) => write!(f, "the craft is not valid: {e}"),
            FileError::Io(e) => write!(f, "the file could not be saved or read: {e}"),
        }
    }
}

impl From<std::io::Error> for FileError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::NotFound {
            FileError::NotFound
        } else {
            FileError::Io(e.to_string())
        }
    }
}

/// True if `name` is safe to turn into a file name inside the folder.
#[must_use]
pub fn valid_name(name: &str) -> bool {
    let n = name.chars().count();
    (1..=MAX_NAME).contains(&n)
        && !name.starts_with(' ')
        && !name.ends_with(' ')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_')
}

/// The one folder the app may use.
#[derive(Clone, Debug)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// Opens (and if needed creates) the folder.
    ///
    /// # Errors
    /// If the folder cannot be created.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, FileError> {
        let root = root.into();
        std::fs::create_dir_all(&root)?;
        Ok(Library { root })
    }

    #[must_use]
    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    /// A sub-folder of the library, created if needed.
    ///
    /// # Errors
    /// If it cannot be created.
    pub fn dir(&self, sub: &str) -> Result<PathBuf, FileError> {
        let d = self.root.join(sub);
        std::fs::create_dir_all(&d)?;
        Ok(d)
    }

    /// Writes a file through a temporary file and a rename, so a crash or
    /// power cut never leaves half a file.
    ///
    /// # Errors
    /// If the write fails.
    pub fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), FileError> {
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    fn craft_path(&self, name: &str) -> Result<PathBuf, FileError> {
        if !valid_name(name) {
            return Err(FileError::BadName);
        }
        Ok(self.root.join(format!("{name}{CRAFT_EXT}")))
    }

    /// Checks and saves a craft. The write goes to a temporary file first and
    /// is then renamed, so a crash never leaves half a file.
    ///
    /// # Errors
    /// A bad name, an invalid craft, or a failed write.
    /// Saves a group of stack rows under `name` to insert into other crafts.
    ///
    /// # Errors
    /// A bad name, more than 64 rows, or a disk error.
    pub fn save_group(&self, name: &str, rows: &[crate::ipc::StackRow]) -> Result<(), FileError> {
        if !valid_name(name) {
            return Err(FileError::BadName);
        }
        if rows.is_empty() || rows.len() > 64 {
            return Err(FileError::Io("a group holds 1 to 64 parts".into()));
        }
        let bytes = serde_json::to_vec_pretty(rows).map_err(|e| FileError::Io(e.to_string()))?;
        Self::write_atomic(
            &self.dir("subassemblies")?.join(format!("{name}.json")),
            &bytes,
        )
    }

    /// Every saved group, by name.
    ///
    /// # Errors
    /// A disk error.
    pub fn list_groups(&self) -> Result<Vec<crate::ipc::Subassembly>, FileError> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(self.dir("subassemblies")?)? {
            let p = e?.path();
            let Some(name) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else {
                continue;
            };
            if p.extension().and_then(|x| x.to_str()) != Some("json") || !valid_name(&name) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&p) else {
                continue;
            };
            if let Ok(rows) = serde_json::from_slice::<Vec<crate::ipc::StackRow>>(&bytes) {
                out.push(crate::ipc::Subassembly { name, rows });
            }
        }
        out.sort_by_key(|g| g.name.to_lowercase());
        Ok(out)
    }

    /// Deletes a saved group.
    ///
    /// # Errors
    /// A bad name or a disk error.
    pub fn delete_group(&self, name: &str) -> Result<(), FileError> {
        if !valid_name(name) {
            return Err(FileError::BadName);
        }
        std::fs::remove_file(self.dir("subassemblies")?.join(format!("{name}.json")))
            .map_err(|_| FileError::NotFound)?;
        Ok(())
    }

    pub fn save_craft(&self, name: &str, craft: &CraftFile) -> Result<(), FileError> {
        let path = self.craft_path(name)?;
        craft.check().map_err(|e| FileError::Craft(e.to_string()))?;
        let json = craft.to_json();
        if json.len() > MAX_BYTES {
            return Err(FileError::Craft(format!(
                "the file would be {} bytes; a craft can be at most {MAX_BYTES}",
                json.len()
            )));
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Loads and checks a craft.
    ///
    /// # Errors
    /// A bad name, a missing file, a file too large, or an invalid craft.
    pub fn load_craft(&self, name: &str) -> Result<CraftFile, FileError> {
        let path = self.craft_path(name)?;
        let len = std::fs::metadata(&path)?.len();
        if len > MAX_BYTES as u64 {
            return Err(FileError::Craft(format!(
                "the file is {len} bytes; a craft can be at most {MAX_BYTES}"
            )));
        }
        let text = std::fs::read_to_string(&path)?;
        CraftFile::parse(&text).map_err(|e| FileError::Craft(e.to_string()))
    }

    /// The saved crafts' names, sorted. Files that are not crafts are ignored.
    ///
    /// # Errors
    /// If the folder cannot be read.
    pub fn list_crafts(&self) -> Result<Vec<String>, FileError> {
        let mut names: Vec<String> = std::fs::read_dir(&self.root)?
            .filter_map(Result::ok)
            .filter_map(|e| {
                let f = e.file_name().into_string().ok()?;
                let name = f.strip_suffix(CRAFT_EXT)?;
                valid_name(name).then(|| name.to_string())
            })
            .collect();
        names.sort();
        Ok(names)
    }
}

/// Decides when autosave writes: every 5 seconds, and only if the craft has
/// changed since the last save.
#[derive(Debug, Default)]
pub struct Autosaver {
    last_hash: Option<u64>,
    last_at: Option<Instant>,
}

impl Autosaver {
    /// True if `craft` should be saved now. Call [`Autosaver::saved`] after a
    /// successful write.
    #[must_use]
    pub fn due(&self, now: Instant, craft: &CraftFile) -> bool {
        let waited = self
            .last_at
            .is_none_or(|t| now.duration_since(t) >= AUTOSAVE_EVERY);
        waited && self.last_hash != Some(Self::hash(craft))
    }

    pub fn saved(&mut self, now: Instant, craft: &CraftFile) {
        self.last_hash = Some(Self::hash(craft));
        self.last_at = Some(now);
    }

    /// The whole file, name included, so a rename is saved too.
    fn hash(craft: &CraftFile) -> u64 {
        let mut h = sandbox_core::hash::StateHasher::default();
        h.bytes(craft.to_json().as_bytes());
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rocket() -> CraftFile {
        CraftFile::parse(include_str!("../../../../assets/crafts/test_rocket.json"))
            .expect("test rocket")
    }

    #[test]
    fn names_never_leave_the_folder() {
        for bad in [
            "",
            "../x",
            "..",
            "a/b",
            "a\\b",
            "C:",
            "x.craft",
            " lead",
            "trail ",
            "nul\0",
            &"a".repeat(MAX_NAME + 1),
        ] {
            assert!(!valid_name(bad), "{bad:?} should be refused");
        }
        for good in ["Rocket", "my rocket 2", "orbit-try_3", "راکٹ"] {
            assert!(valid_name(good), "{good:?} should be allowed");
        }
    }

    #[test]
    fn groups_save_list_and_delete() {
        let dir = tempfile::tempdir().expect("tmp");
        let lib = Library::open(dir.path()).expect("lib");
        let row = crate::ipc::StackRow {
            id: "tank_short".into(),
            name: String::new(),
            material: "aluminium".into(),
            propellant: None,
            fill: 1.0,
            fins: 3,
            is_tank: true,
            is_engine: false,
        };
        lib.save_group("Lower stage", &[row.clone(), row])
            .expect("save");
        assert!(lib.save_group("../x", &[]).is_err());
        let g = lib.list_groups().expect("list");
        assert_eq!(g.len(), 1);
        assert_eq!(
            (g[0].name.as_str(), g[0].rows.len(), g[0].rows[0].fins),
            ("Lower stage", 2, 3)
        );
        lib.delete_group("Lower stage").expect("delete");
        assert!(lib.list_groups().expect("list").is_empty());
    }

    #[test]
    fn save_list_and_load_round_trip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let lib = Library::open(dir.path().join("Sandbox")).expect("open");
        let craft = rocket();
        lib.save_craft("First try", &craft).expect("save");
        lib.save_craft("Another", &craft).expect("save");
        std::fs::write(lib.root().join("notes.txt"), "not a craft").expect("write");
        assert_eq!(lib.list_crafts().expect("list"), ["Another", "First try"]);
        let back = lib.load_craft("First try").expect("load");
        assert_eq!(back.content_hash(), craft.content_hash());
        assert_eq!(lib.load_craft("Missing").unwrap_err(), FileError::NotFound);
        assert_eq!(
            lib.load_craft("../First try").unwrap_err(),
            FileError::BadName
        );
        // No temporary file is left behind.
        assert!(!lib.root().join("First try.craft.tmp").exists());
    }

    #[test]
    fn a_broken_file_is_refused_on_load() {
        let dir = tempfile::tempdir().expect("tempdir");
        let lib = Library::open(dir.path()).expect("open");
        std::fs::write(lib.root().join("Bad.craft.json"), "{\"format\": 3").expect("write");
        assert!(matches!(lib.load_craft("Bad"), Err(FileError::Craft(_))));
        let big = "x".repeat(MAX_BYTES + 1);
        std::fs::write(lib.root().join("Big.craft.json"), big).expect("write");
        assert!(matches!(lib.load_craft("Big"), Err(FileError::Craft(_))));
    }

    #[test]
    fn an_invalid_craft_is_never_written() {
        let dir = tempfile::tempdir().expect("tempdir");
        let lib = Library::open(dir.path()).expect("open");
        let mut craft = rocket();
        craft.parts.clear();
        assert!(matches!(
            lib.save_craft("Empty", &craft),
            Err(FileError::Craft(_))
        ));
        assert!(lib.list_crafts().expect("list").is_empty());
    }

    #[test]
    fn autosave_waits_five_seconds_and_skips_unchanged_crafts() {
        let t0 = Instant::now();
        let mut a = Autosaver::default();
        let mut craft = rocket();
        assert!(a.due(t0, &craft));
        a.saved(t0, &craft);
        // Unchanged: never due.
        assert!(!a.due(t0 + Duration::from_secs(60), &craft));
        craft.parts[0].attach_m[1] += 1.0;
        // Changed, but too soon.
        assert!(!a.due(t0 + Duration::from_millis(4_900), &craft));
        assert!(a.due(t0 + AUTOSAVE_EVERY, &craft));
    }
}
