//! Storage: one SQLite file. Every query is short, so one connection
//! behind a lock serves a lab of sixty.

use rusqlite::{Connection, OptionalExtension, params};
use sandbox_class::Outcome;
use sandbox_class::results::RunRecord;
use sandbox_formats::craft::CraftFile;
use sandbox_formats::mission::MissionFile;
use sandbox_formats::run::RunFile;
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, MutexGuard};

pub mod crew;
pub mod library;
pub use crew::{CrewInfo, ReviewInfo};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS classes (
  id INTEGER PRIMARY KEY, name TEXT NOT NULL, code TEXT NOT NULL UNIQUE, created TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS students (
  id INTEGER PRIMARY KEY, class_id INTEGER NOT NULL REFERENCES classes(id),
  name TEXT NOT NULL, joined TEXT NOT NULL, UNIQUE (class_id, name));
CREATE TABLE IF NOT EXISTS tokens (
  token TEXT PRIMARY KEY, student_id INTEGER NOT NULL REFERENCES students(id));
CREATE TABLE IF NOT EXISTS missions (
  id INTEGER PRIMARY KEY, title TEXT NOT NULL, mission TEXT NOT NULL,
  start_craft TEXT, created TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS assignments (
  id INTEGER PRIMARY KEY, class_id INTEGER NOT NULL REFERENCES classes(id),
  mission_id INTEGER NOT NULL REFERENCES missions(id), created TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS runs (
  id INTEGER PRIMARY KEY, assignment_id INTEGER NOT NULL REFERENCES assignments(id),
  student_id INTEGER NOT NULL REFERENCES students(id), submitted TEXT NOT NULL,
  run_key TEXT NOT NULL, run TEXT NOT NULL, outcome TEXT NOT NULL,
  UNIQUE (assignment_id, student_id, run_key));
CREATE INDEX IF NOT EXISTS runs_by_assignment ON runs (assignment_id);
CREATE TABLE IF NOT EXISTS controls (
  class_id INTEGER PRIMARY KEY REFERENCES classes(id), controls TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS gallery (
  id INTEGER PRIMARY KEY, class_id INTEGER NOT NULL REFERENCES classes(id),
  student_id INTEGER NOT NULL REFERENCES students(id), name TEXT NOT NULL,
  note TEXT NOT NULL, craft TEXT NOT NULL, shared TEXT NOT NULL,
  hidden INTEGER NOT NULL DEFAULT 0);
CREATE INDEX IF NOT EXISTS gallery_by_class ON gallery (class_id);
";

/// A design shared in a class gallery.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GalleryEntry {
    pub id: i64,
    pub student: String,
    pub name: String,
    pub note: String,
    pub craft: CraftFile,
    pub shared: String,
    pub hidden: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassInfo {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub students: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MissionInfo {
    pub id: i64,
    pub title: String,
    pub mission: MissionFile,
    pub start_craft: Option<CraftFile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AssignmentInfo {
    pub id: i64,
    pub class_id: i64,
    pub mission_id: i64,
    pub mission: MissionFile,
    pub start_craft: Option<CraftFile>,
}

/// A student found by their token.
#[derive(Clone, Debug, PartialEq)]
pub struct Student {
    pub id: i64,
    pub name: String,
    pub class_id: i64,
}

pub struct Db {
    conn: Mutex<Connection>,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn json<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

fn parse<T: for<'de> Deserialize<'de>>(s: &str) -> Result<T, String> {
    serde_json::from_str(s).map_err(err)
}

impl Db {
    /// Opens (or creates) the database file.
    ///
    /// # Errors
    /// If the file cannot be opened or the tables made.
    pub fn open(path: &std::path::Path) -> Result<Db, String> {
        Self::with(Connection::open(path).map_err(err)?)
    }

    /// A database in memory, for tests.
    ///
    /// # Errors
    /// If SQLite cannot start.
    pub fn memory() -> Result<Db, String> {
        Self::with(Connection::open_in_memory().map_err(err)?)
    }

    fn with(conn: Connection) -> Result<Db, String> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;",
        )
        .map_err(err)?;
        conn.execute_batch(SCHEMA).map_err(err)?;
        conn.execute_batch(crew::SCHEMA).map_err(err)?;
        conn.execute_batch(library::SCHEMA).map_err(err)?;
        Ok(Db {
            conn: Mutex::new(conn),
        })
    }

    fn c(&self) -> MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn setting(&self, key: &str) -> Option<String> {
        self.c()
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()
            .ok()
            .flatten()
    }

    /// # Errors
    /// On a database error.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map(|_| ())
            .map_err(err)
    }

    /// # Errors
    /// On a database error, or if the code is taken.
    pub fn create_class(&self, name: &str, code: &str, now: &str) -> Result<ClassInfo, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO classes (name, code, created) VALUES (?1, ?2, ?3)",
            params![name, code, now],
        )
        .map_err(err)?;
        Ok(ClassInfo {
            id: c.last_insert_rowid(),
            name: name.into(),
            code: code.into(),
            students: 0,
        })
    }

    /// # Errors
    /// On a database error.
    pub fn classes(&self) -> Result<Vec<ClassInfo>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT c.id, c.name, c.code, (SELECT COUNT(*) FROM students s WHERE s.class_id = c.id)
                 FROM classes c ORDER BY c.id",
            )
            .map_err(err)?;
        let rows = q
            .query_map([], |r| {
                Ok(ClassInfo {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    code: r.get(2)?,
                    students: r.get(3)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    pub fn class(&self, id: i64) -> Option<ClassInfo> {
        self.classes().ok()?.into_iter().find(|c| c.id == id)
    }

    pub fn class_by_code(&self, code: &str) -> Option<ClassInfo> {
        self.classes().ok()?.into_iter().find(|c| c.code == code)
    }

    /// Adds a student to a class, or finds them if the name is already
    /// there (a student moving to another lab PC), and gives this device a
    /// token.
    ///
    /// # Errors
    /// On a database error.
    pub fn join(
        &self,
        class_id: i64,
        name: &str,
        token: &str,
        now: &str,
    ) -> Result<Student, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO students (class_id, name, joined) VALUES (?1, ?2, ?3)
             ON CONFLICT (class_id, name) DO NOTHING",
            params![class_id, name, now],
        )
        .map_err(err)?;
        let id: i64 = c
            .query_row(
                "SELECT id FROM students WHERE class_id = ?1 AND name = ?2",
                params![class_id, name],
                |r| r.get(0),
            )
            .map_err(err)?;
        c.execute(
            "INSERT INTO tokens (token, student_id) VALUES (?1, ?2)",
            params![token, id],
        )
        .map_err(err)?;
        Ok(Student {
            id,
            name: name.into(),
            class_id,
        })
    }

    pub fn student_by_token(&self, token: &str) -> Option<Student> {
        self.c()
            .query_row(
                "SELECT s.id, s.name, s.class_id FROM tokens t JOIN students s ON s.id = t.student_id
                 WHERE t.token = ?1",
                [token],
                |r| {
                    Ok(Student {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        class_id: r.get(2)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    /// # Errors
    /// On a database error.
    /// The class's controls, or the defaults.
    #[must_use]
    pub fn controls(&self, class_id: i64) -> sandbox_class::controls::Controls {
        self.c()
            .query_row(
                "SELECT controls FROM controls WHERE class_id = ?1",
                [class_id],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// # Errors
    /// On a database error.
    pub fn set_controls(
        &self,
        class_id: i64,
        c: &sandbox_class::controls::Controls,
    ) -> Result<(), String> {
        let t = serde_json::to_string(c).map_err(err)?;
        self.c()
            .execute(
                "INSERT INTO controls (class_id, controls) VALUES (?1, ?2)
                 ON CONFLICT (class_id) DO UPDATE SET controls = excluded.controls",
                rusqlite::params![class_id, t],
            )
            .map_err(err)?;
        Ok(())
    }

    /// # Errors
    /// On a database error.
    pub fn share(
        &self,
        me: &Student,
        name: &str,
        note: &str,
        craft: &CraftFile,
        now: &str,
    ) -> Result<i64, String> {
        let t = serde_json::to_string(craft).map_err(err)?;
        let c = self.c();
        c.execute(
            "INSERT INTO gallery (class_id, student_id, name, note, craft, shared)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![me.class_id, me.id, name, note, t, now],
        )
        .map_err(err)?;
        Ok(c.last_insert_rowid())
    }

    /// The class's gallery, newest first; hidden entries only if asked.
    ///
    /// # Errors
    /// On a database error.
    pub fn gallery(&self, class_id: i64, with_hidden: bool) -> Result<Vec<GalleryEntry>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT g.id, s.name, g.name, g.note, g.craft, g.shared, g.hidden
                 FROM gallery g JOIN students s ON s.id = g.student_id
                 WHERE g.class_id = ?1 AND (?2 OR g.hidden = 0) ORDER BY g.id DESC",
            )
            .map_err(err)?;
        let rows = q
            .query_map(rusqlite::params![class_id, with_hidden], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, bool>(6)?,
                ))
            })
            .map_err(err)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, student, name, note, craft, shared, hidden) = row.map_err(err)?;
            if let Ok(craft) = serde_json::from_str(&craft) {
                out.push(GalleryEntry {
                    id,
                    student,
                    name,
                    note,
                    craft,
                    shared,
                    hidden,
                });
            }
        }
        Ok(out)
    }

    /// Hides or shows an entry; false if there is no such entry.
    ///
    /// # Errors
    /// On a database error.
    pub fn hide(&self, id: i64, hidden: bool) -> Result<bool, String> {
        let n = self
            .c()
            .execute(
                "UPDATE gallery SET hidden = ?2 WHERE id = ?1",
                rusqlite::params![id, hidden],
            )
            .map_err(err)?;
        Ok(n == 1)
    }

    pub fn roster(&self, class_id: i64) -> Result<Vec<String>, String> {
        let c = self.c();
        let mut q = c
            .prepare("SELECT name FROM students WHERE class_id = ?1 ORDER BY name")
            .map_err(err)?;
        let rows = q.query_map([class_id], |r| r.get(0)).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    /// # Errors
    /// On a database error.
    pub fn add_mission(
        &self,
        m: &MissionFile,
        start: Option<&CraftFile>,
        now: &str,
    ) -> Result<i64, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO missions (title, mission, start_craft, created) VALUES (?1, ?2, ?3, ?4)",
            params![m.title, json(m), start.map(json), now],
        )
        .map_err(err)?;
        Ok(c.last_insert_rowid())
    }

    /// # Errors
    /// On a database error.
    pub fn missions(&self) -> Result<Vec<MissionInfo>, String> {
        let c = self.c();
        let mut q = c
            .prepare("SELECT id, title, mission, start_craft FROM missions ORDER BY id")
            .map_err(err)?;
        let rows = q
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(err)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, title, m, s) = row.map_err(err)?;
            out.push(MissionInfo {
                id,
                title,
                mission: parse(&m)?,
                start_craft: s.as_deref().map(parse).transpose()?,
            });
        }
        Ok(out)
    }

    pub fn mission(&self, id: i64) -> Option<MissionInfo> {
        self.missions().ok()?.into_iter().find(|m| m.id == id)
    }

    /// # Errors
    /// On a database error.
    pub fn assign(&self, class_id: i64, mission_id: i64, now: &str) -> Result<i64, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO assignments (class_id, mission_id, created) VALUES (?1, ?2, ?3)",
            params![class_id, mission_id, now],
        )
        .map_err(err)?;
        Ok(c.last_insert_rowid())
    }

    /// # Errors
    /// On a database error.
    pub fn assignments(&self, class_id: i64) -> Result<Vec<AssignmentInfo>, String> {
        let ids: Vec<(i64, i64)> = {
            let c = self.c();
            let mut q = c
                .prepare("SELECT id, mission_id FROM assignments WHERE class_id = ?1 ORDER BY id")
                .map_err(err)?;
            let rows = q
                .query_map([class_id], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(err)?;
            rows.collect::<Result<_, _>>().map_err(err)?
        };
        let missions = self.missions()?;
        Ok(ids
            .into_iter()
            .filter_map(|(id, mid)| {
                let m = missions.iter().find(|m| m.id == mid)?;
                Some(AssignmentInfo {
                    id,
                    class_id,
                    mission_id: mid,
                    mission: m.mission.clone(),
                    start_craft: m.start_craft.clone(),
                })
            })
            .collect())
    }

    pub fn assignment(&self, id: i64) -> Option<AssignmentInfo> {
        let class_id: i64 = self
            .c()
            .query_row(
                "SELECT class_id FROM assignments WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()?;
        self.assignments(class_id)
            .ok()?
            .into_iter()
            .find(|a| a.id == id)
    }

    /// Stores a run, or finds the same run handed in before (a queued run
    /// sent twice), and returns its id and outcome.
    ///
    /// # Errors
    /// On a database error.
    pub fn add_run(
        &self,
        assignment: i64,
        student: i64,
        now: &str,
        run: &RunFile,
        outcome: &Outcome,
    ) -> Result<(i64, Outcome), String> {
        let key = format!("{}:{}:{}", run.seed, run.end_tick, run.end_hash);
        let c = self.c();
        let before: Option<(i64, String)> = c
            .query_row(
                "SELECT id, outcome FROM runs WHERE assignment_id = ?1 AND student_id = ?2 AND run_key = ?3",
                params![assignment, student, key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(err)?;
        if let Some((id, o)) = before {
            return Ok((id, parse(&o)?));
        }
        c.execute(
            "INSERT INTO runs (assignment_id, student_id, submitted, run_key, run, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![assignment, student, now, key, json(run), json(outcome)],
        )
        .map_err(err)?;
        Ok((c.last_insert_rowid(), outcome.clone()))
    }

    /// Every run at an assignment, optionally one student's.
    ///
    /// # Errors
    /// On a database error.
    pub fn runs(&self, assignment: i64, student: Option<i64>) -> Result<Vec<RunRecord>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT r.id, s.name, r.submitted, r.outcome FROM runs r
                 JOIN students s ON s.id = r.student_id
                 WHERE r.assignment_id = ?1 AND (?2 IS NULL OR r.student_id = ?2) ORDER BY r.id",
            )
            .map_err(err)?;
        let rows = q
            .query_map(params![assignment, student], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })
            .map_err(err)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, student, submitted, o) = row.map_err(err)?;
            out.push(RunRecord {
                id: u64::try_from(id).unwrap_or(0),
                student,
                submitted,
                outcome: parse(&o)?,
            });
        }
        Ok(out)
    }

    /// One run with its assignment, for the teacher's replay.
    pub fn run(&self, id: i64) -> Option<(i64, RunRecord, RunFile)> {
        let (assignment, run): (i64, String) = self
            .c()
            .query_row(
                "SELECT assignment_id, run FROM runs WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .ok()
            .flatten()?;
        let record = self
            .runs(assignment, None)
            .ok()?
            .into_iter()
            .find(|r| r.id == u64::try_from(id).unwrap_or(0))?;
        Some((assignment, record, parse(&run).ok()?))
    }
}
