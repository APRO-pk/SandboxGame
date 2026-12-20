//! Storage for crew flights and the classroom space agency.

use super::{Db, Student, err};
use rusqlite::{OptionalExtension, params};
use sandbox_class::agency::{Department, Signoff};
use sandbox_class::crew::{Command, Controls, Role, Turn, seal};
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS crews (
  id INTEGER PRIMARY KEY, class_id INTEGER NOT NULL REFERENCES classes(id),
  title TEXT NOT NULL, craft TEXT NOT NULL, seed INTEGER NOT NULL,
  gravity REAL NOT NULL, air REAL NOT NULL, delay_turns INTEGER NOT NULL,
  created TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS crew_members (
  crew_id INTEGER NOT NULL REFERENCES crews(id), student_id INTEGER NOT NULL REFERENCES students(id),
  role TEXT NOT NULL, PRIMARY KEY (crew_id, student_id));
CREATE TABLE IF NOT EXISTS crew_turns (
  crew_id INTEGER NOT NULL REFERENCES crews(id), turn INTEGER NOT NULL, input TEXT NOT NULL,
  PRIMARY KEY (crew_id, turn));
CREATE TABLE IF NOT EXISTS crew_commands (
  id INTEGER PRIMARY KEY, crew_id INTEGER NOT NULL REFERENCES crews(id),
  due_turn INTEGER NOT NULL, command TEXT NOT NULL, by_role TEXT NOT NULL,
  used INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS crew_hashes (
  crew_id INTEGER NOT NULL REFERENCES crews(id), student_id INTEGER NOT NULL REFERENCES students(id),
  turn INTEGER NOT NULL, hash TEXT NOT NULL, PRIMARY KEY (crew_id, student_id));
CREATE TABLE IF NOT EXISTS agency (
  student_id INTEGER PRIMARY KEY REFERENCES students(id), department TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS reviews (
  id INTEGER PRIMARY KEY, class_id INTEGER NOT NULL REFERENCES classes(id),
  student_id INTEGER NOT NULL REFERENCES students(id), title TEXT NOT NULL,
  craft TEXT NOT NULL, craft_hash TEXT NOT NULL, created TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS signoffs (
  id INTEGER PRIMARY KEY, review_id INTEGER NOT NULL REFERENCES reviews(id),
  student_id INTEGER NOT NULL REFERENCES students(id), department TEXT NOT NULL,
  ok INTEGER NOT NULL, reason TEXT NOT NULL, signed TEXT NOT NULL);
";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrewInfo {
    pub id: i64,
    pub class_id: i64,
    pub title: String,
    pub craft: String,
    pub seed: u64,
    pub gravity: f64,
    pub air: f64,
    pub delay_turns: u64,
    pub sealed: u64,
    /// (name, role), the pilot first.
    pub members: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReviewInfo {
    pub id: i64,
    pub title: String,
    pub by: String,
    pub craft: String,
    pub craft_hash: String,
    pub created: String,
    pub signoffs: Vec<Signoff>,
}

fn u(x: i64) -> u64 {
    u64::try_from(x).unwrap_or(0)
}
fn i(x: u64) -> i64 {
    i64::try_from(x).unwrap_or(i64::MAX)
}

impl Db {
    /// # Errors
    /// On a database error.
    #[allow(clippy::too_many_arguments)]
    pub fn crew_create(
        &self,
        me: &Student,
        title: &str,
        craft: &str,
        seed: u64,
        gravity: f64,
        air: f64,
        delay_turns: u64,
        now: &str,
    ) -> Result<i64, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO crews (class_id, title, craft, seed, gravity, air, delay_turns, created)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                me.class_id,
                title,
                craft,
                i(seed),
                gravity,
                air,
                i(delay_turns),
                now
            ],
        )
        .map_err(err)?;
        let id = c.last_insert_rowid();
        c.execute(
            "INSERT INTO crew_members (crew_id, student_id, role) VALUES (?1, ?2, 'pilot')",
            params![id, me.id],
        )
        .map_err(err)?;
        Ok(id)
    }

    #[must_use]
    pub fn crew(&self, id: i64) -> Option<CrewInfo> {
        let c = self.c();
        let mut info = c
            .query_row(
                "SELECT id, class_id, title, craft, seed, gravity, air, delay_turns,
                 (SELECT COUNT(*) FROM crew_turns WHERE crew_id = crews.id) FROM crews WHERE id = ?1",
                params![id],
                |r| {
                    Ok(CrewInfo {
                        id: r.get(0)?,
                        class_id: r.get(1)?,
                        title: r.get(2)?,
                        craft: r.get(3)?,
                        seed: u(r.get(4)?),
                        gravity: r.get(5)?,
                        air: r.get(6)?,
                        delay_turns: u(r.get(7)?),
                        sealed: u(r.get(8)?),
                        members: Vec::new(),
                    })
                },
            )
            .optional()
            .ok()??;
        let mut q = c
            .prepare(
                "SELECT s.name, m.role FROM crew_members m JOIN students s ON s.id = m.student_id
                 WHERE m.crew_id = ?1 ORDER BY m.role != 'pilot', m.rowid",
            )
            .ok()?;
        info.members = q
            .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
            .ok()?
            .filter_map(Result::ok)
            .collect();
        Some(info)
    }

    /// The class's crew flights, newest first.
    ///
    /// # Errors
    /// On a database error.
    pub fn crews(&self, class_id: i64) -> Result<Vec<CrewInfo>, String> {
        let ids: Vec<i64> = {
            let c = self.c();
            let mut q = c
                .prepare("SELECT id FROM crews WHERE class_id = ?1 ORDER BY id DESC LIMIT 20")
                .map_err(err)?;
            q.query_map(params![class_id], |r| r.get(0))
                .map_err(err)?
                .filter_map(Result::ok)
                .collect()
        };
        Ok(ids.into_iter().filter_map(|id| self.crew(id)).collect())
    }

    #[must_use]
    pub fn crew_role(&self, crew: i64, student: i64) -> Option<Role> {
        let r: String = self
            .c()
            .query_row(
                "SELECT role FROM crew_members WHERE crew_id = ?1 AND student_id = ?2",
                params![crew, student],
                |r| r.get(0),
            )
            .optional()
            .ok()??;
        Role::parse(&r).ok()
    }

    /// Joins (or changes role). Pilot and engineer are one each.
    ///
    /// # Errors
    /// The role is taken, or a database error.
    pub fn crew_join(&self, crew: i64, me: &Student, role: Role) -> Result<(), String> {
        let c = self.c();
        if role.single() {
            let taken: Option<i64> = c
                .query_row(
                    "SELECT student_id FROM crew_members WHERE crew_id = ?1 AND role = ?2",
                    params![crew, role.id()],
                    |r| r.get(0),
                )
                .optional()
                .map_err(err)?;
            if taken.is_some_and(|s| s != me.id) {
                return Err(format!("this crew already has a {}", role.id()));
            }
        }
        c.execute(
            "INSERT INTO crew_members (crew_id, student_id, role) VALUES (?1, ?2, ?3)
             ON CONFLICT (crew_id, student_id) DO UPDATE SET role = excluded.role",
            params![crew, me.id, role.id()],
        )
        .map_err(err)?;
        Ok(())
    }

    /// Queues a command for a later turn.
    ///
    /// # Errors
    /// On a database error.
    pub fn crew_command(&self, crew: i64, due: u64, cmd: Command, by: Role) -> Result<(), String> {
        let t = serde_json::to_string(&cmd).map_err(err)?;
        self.c()
            .execute(
                "INSERT INTO crew_commands (crew_id, due_turn, command, by_role) VALUES (?1, ?2, ?3, ?4)",
                params![crew, i(due), t, by.id()],
            )
            .map_err(err)?;
        Ok(())
    }

    /// Seals the next turn from the pilot's controls and the commands due by
    /// then, and returns its number (from 1).
    ///
    /// # Errors
    /// On a database error.
    pub fn crew_seal(&self, crew: i64, pilot: Controls) -> Result<(u64, Turn), String> {
        let mut c = self.c();
        let tx = c.transaction().map_err(err)?;
        let sealed: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM crew_turns WHERE crew_id = ?1",
                params![crew],
                |r| r.get(0),
            )
            .map_err(err)?;
        let next = sealed + 1;
        let due: Vec<Command> = {
            let mut q = tx
                .prepare("SELECT command FROM crew_commands WHERE crew_id = ?1 AND used = 0 AND due_turn <= ?2 ORDER BY id")
                .map_err(err)?;
            q.query_map(params![crew, next], |r| r.get::<_, String>(0))
                .map_err(err)?
                .filter_map(Result::ok)
                .filter_map(|t| serde_json::from_str(&t).ok())
                .collect()
        };
        tx.execute(
            "UPDATE crew_commands SET used = 1 WHERE crew_id = ?1 AND used = 0 AND due_turn <= ?2",
            params![crew, next],
        )
        .map_err(err)?;
        let turn = seal(pilot, &due);
        tx.execute(
            "INSERT INTO crew_turns (crew_id, turn, input) VALUES (?1, ?2, ?3)",
            params![crew, next, serde_json::to_string(&turn).map_err(err)?],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok((u(next), turn))
    }

    /// Sealed turns after `since`, at most `limit`.
    ///
    /// # Errors
    /// On a database error.
    pub fn crew_turns(&self, crew: i64, since: u64, limit: u64) -> Result<Vec<Turn>, String> {
        let c = self.c();
        let mut q = c
            .prepare("SELECT input FROM crew_turns WHERE crew_id = ?1 AND turn > ?2 ORDER BY turn LIMIT ?3")
            .map_err(err)?;
        let out = q
            .query_map(params![crew, i(since), i(limit)], |r| r.get::<_, String>(0))
            .map_err(err)?
            .filter_map(Result::ok)
            .filter_map(|t| serde_json::from_str(&t).ok())
            .collect();
        Ok(out)
    }

    /// # Errors
    /// On a database error.
    pub fn crew_report(&self, crew: i64, me: &Student, turn: u64, hash: u64) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO crew_hashes (crew_id, student_id, turn, hash) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (crew_id, student_id) DO UPDATE SET turn = excluded.turn, hash = excluded.hash",
                params![crew, me.id, i(turn), format!("{hash:016x}")],
            )
            .map_err(err)?;
        Ok(())
    }

    /// Each member's latest (name, turn, hash), the pilot first.
    ///
    /// # Errors
    /// On a database error.
    pub fn crew_reports(&self, crew: i64) -> Result<Vec<(String, u64, u64)>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT s.name, h.turn, h.hash FROM crew_hashes h JOIN students s ON s.id = h.student_id
                 LEFT JOIN crew_members m ON m.crew_id = h.crew_id AND m.student_id = h.student_id
                 WHERE h.crew_id = ?1 ORDER BY m.role != 'pilot', h.rowid",
            )
            .map_err(err)?;
        let out = q
            .query_map(params![crew], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(err)?
            .filter_map(Result::ok)
            .filter_map(|(n, t, h)| Some((n, u(t), u64::from_str_radix(&h, 16).ok()?)))
            .collect();
        Ok(out)
    }

    /// # Errors
    /// On a database error.
    pub fn agency_join(&self, me: &Student, d: Department) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO agency (student_id, department) VALUES (?1, ?2)
                 ON CONFLICT (student_id) DO UPDATE SET department = excluded.department",
                params![me.id, d.id()],
            )
            .map_err(err)?;
        Ok(())
    }

    #[must_use]
    pub fn agency_department(&self, student: i64) -> Option<Department> {
        let d: String = self
            .c()
            .query_row(
                "SELECT department FROM agency WHERE student_id = ?1",
                params![student],
                |r| r.get(0),
            )
            .optional()
            .ok()??;
        Department::parse(&d).ok()
    }

    /// The class's departments and who is in each.
    ///
    /// # Errors
    /// On a database error.
    pub fn agency_staff(&self, class_id: i64) -> Result<Vec<(Department, Vec<String>)>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT a.department, s.name FROM agency a JOIN students s ON s.id = a.student_id
                 WHERE s.class_id = ?1 ORDER BY s.name",
            )
            .map_err(err)?;
        let rows: Vec<(String, String)> = q
            .query_map(params![class_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(err)?
            .filter_map(Result::ok)
            .collect();
        Ok(Department::ALL
            .into_iter()
            .map(|d| {
                let names = rows
                    .iter()
                    .filter(|(x, _)| x == d.id())
                    .map(|(_, n)| n.clone())
                    .collect();
                (d, names)
            })
            .collect())
    }

    /// # Errors
    /// On a database error.
    pub fn review_add(
        &self,
        me: &Student,
        title: &str,
        craft: &str,
        hash: &str,
        now: &str,
    ) -> Result<i64, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO reviews (class_id, student_id, title, craft, craft_hash, created)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![me.class_id, me.id, title, craft, hash, now],
        )
        .map_err(err)?;
        Ok(c.last_insert_rowid())
    }

    #[must_use]
    pub fn review_class(&self, id: i64) -> Option<i64> {
        self.c()
            .query_row(
                "SELECT class_id FROM reviews WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()
            .ok()?
    }

    /// # Errors
    /// On a database error.
    pub fn review_sign(
        &self,
        review: i64,
        me: &Student,
        d: Department,
        ok: bool,
        reason: &str,
        now: &str,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO signoffs (review_id, student_id, department, ok, reason, signed)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![review, me.id, d.id(), ok, reason, now],
            )
            .map_err(err)?;
        Ok(())
    }

    /// The class's reviews, newest first, each with its sign-offs in order.
    ///
    /// # Errors
    /// On a database error.
    pub fn reviews(&self, class_id: i64) -> Result<Vec<ReviewInfo>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT r.id, r.title, s.name, r.craft, r.craft_hash, r.created
                 FROM reviews r JOIN students s ON s.id = r.student_id
                 WHERE r.class_id = ?1 ORDER BY r.id DESC LIMIT 30",
            )
            .map_err(err)?;
        let mut out: Vec<ReviewInfo> = q
            .query_map(params![class_id], |r| {
                Ok(ReviewInfo {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    by: r.get(2)?,
                    craft: r.get(3)?,
                    craft_hash: r.get(4)?,
                    created: r.get(5)?,
                    signoffs: Vec::new(),
                })
            })
            .map_err(err)?
            .filter_map(Result::ok)
            .collect();
        let mut sq = c
            .prepare(
                "SELECT o.department, s.name, o.ok, o.reason FROM signoffs o JOIN students s ON s.id = o.student_id
                 WHERE o.review_id = ?1 ORDER BY o.id",
            )
            .map_err(err)?;
        for r in &mut out {
            r.signoffs = sq
                .query_map(params![r.id], |x| {
                    Ok((
                        x.get::<_, String>(0)?,
                        x.get::<_, String>(1)?,
                        x.get::<_, bool>(2)?,
                        x.get::<_, String>(3)?,
                    ))
                })
                .map_err(err)?
                .filter_map(Result::ok)
                .filter_map(|(d, by, ok, reason)| {
                    Some(Signoff {
                        department: Department::parse(&d).ok()?,
                        by,
                        ok,
                        reason,
                    })
                })
                .collect();
        }
        Ok(out)
    }
}
