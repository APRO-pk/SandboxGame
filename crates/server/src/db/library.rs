//! Storage for the school's public library and the teacher's collections.

use super::{Db, err};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS library (
  id INTEGER PRIMARY KEY, author_id INTEGER, author TEXT NOT NULL,
  name TEXT NOT NULL, about TEXT NOT NULL, pack TEXT NOT NULL,
  remix_of INTEGER REFERENCES library(id), status TEXT NOT NULL,
  reason TEXT NOT NULL DEFAULT '', created TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS library_reports (
  item_id INTEGER NOT NULL REFERENCES library(id), reporter TEXT NOT NULL,
  reason TEXT NOT NULL, PRIMARY KEY (item_id, reporter));
CREATE TABLE IF NOT EXISTS library_ratings (
  item_id INTEGER NOT NULL REFERENCES library(id), rater TEXT NOT NULL,
  stars INTEGER NOT NULL, PRIMARY KEY (item_id, rater));
CREATE TABLE IF NOT EXISTS collections (
  id INTEGER PRIMARY KEY, title TEXT NOT NULL, about TEXT NOT NULL, created TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS collection_items (
  collection_id INTEGER NOT NULL REFERENCES collections(id),
  item_id INTEGER NOT NULL REFERENCES library(id), PRIMARY KEY (collection_id, item_id));
";

/// Reports that take an item off the shelf until the teacher looks again.
pub const HIDE_AFTER_REPORTS: i64 = 3;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub id: i64,
    pub author_id: Option<i64>,
    pub author: String,
    pub name: String,
    pub about: String,
    /// pending, approved or rejected.
    pub status: String,
    pub reason: String,
    pub remix_of: Option<i64>,
    pub stars: f64,
    pub ratings: i64,
    pub reports: Vec<String>,
    pub created: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Collection {
    pub id: i64,
    pub title: String,
    pub about: String,
    pub items: Vec<i64>,
}

const ITEM: &str = "SELECT l.id, l.author_id, l.author, l.name, l.about, l.status, l.reason, l.remix_of, l.created,
  COALESCE((SELECT AVG(stars) FROM library_ratings r WHERE r.item_id = l.id), 0.0),
  (SELECT COUNT(*) FROM library_ratings r WHERE r.item_id = l.id)
  FROM library l";

fn item_of(r: &rusqlite::Row<'_>) -> rusqlite::Result<Item> {
    Ok(Item {
        id: r.get(0)?,
        author_id: r.get(1)?,
        author: r.get(2)?,
        name: r.get(3)?,
        about: r.get(4)?,
        status: r.get(5)?,
        reason: r.get(6)?,
        remix_of: r.get(7)?,
        created: r.get(8)?,
        stars: r.get(9)?,
        ratings: r.get(10)?,
        reports: Vec::new(),
    })
}

impl Db {
    /// # Errors
    /// On a database error.
    #[allow(clippy::too_many_arguments)]
    pub fn library_add(
        &self,
        author_id: Option<i64>,
        author: &str,
        name: &str,
        about: &str,
        pack: &str,
        remix_of: Option<i64>,
        status: &str,
        now: &str,
    ) -> Result<i64, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO library (author_id, author, name, about, pack, remix_of, status, created)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![author_id, author, name, about, pack, remix_of, status, now],
        )
        .map_err(err)?;
        Ok(c.last_insert_rowid())
    }

    fn reports_of(&self, id: i64) -> Vec<String> {
        let c = self.c();
        let Ok(mut q) =
            c.prepare("SELECT reason FROM library_reports WHERE item_id = ?1 ORDER BY rowid")
        else {
            return Vec::new();
        };
        q.query_map([id], |r| r.get(0))
            .map(|m| m.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn library_item(&self, id: i64) -> Option<Item> {
        let it = {
            let c = self.c();
            c.query_row(&format!("{ITEM} WHERE l.id = ?1"), [id], item_of)
                .optional()
                .ok()??
        };
        Some(Item {
            reports: self.reports_of(id),
            ..it
        })
    }

    /// Items with `status`, newest first; all when `status` is empty.
    #[must_use]
    pub fn library_items(&self, status: &str) -> Vec<Item> {
        let ids: Vec<i64> = {
            let c = self.c();
            let Ok(mut q) =
                c.prepare("SELECT id FROM library WHERE ?1 = '' OR status = ?1 ORDER BY id DESC")
            else {
                return Vec::new();
            };
            q.query_map([status], |r| r.get(0))
                .map(|m| m.filter_map(Result::ok).collect())
                .unwrap_or_default()
        };
        ids.into_iter()
            .filter_map(|i| self.library_item(i))
            .collect()
    }

    #[must_use]
    pub fn library_pack(&self, id: i64) -> Option<String> {
        self.c()
            .query_row("SELECT pack FROM library WHERE id = ?1", [id], |r| r.get(0))
            .optional()
            .ok()?
    }

    /// # Errors
    /// On a database error.
    pub fn library_moderate(&self, id: i64, status: &str, reason: &str) -> Result<(), String> {
        let c = self.c();
        c.execute(
            "UPDATE library SET status = ?2, reason = ?3 WHERE id = ?1",
            params![id, status, reason],
        )
        .map_err(err)?;
        if status == "approved" {
            c.execute("DELETE FROM library_reports WHERE item_id = ?1", [id])
                .map_err(err)?;
        }
        Ok(())
    }

    /// Records a report; returns whether the item came off the shelf.
    ///
    /// # Errors
    /// On a database error.
    pub fn library_report(&self, id: i64, reporter: &str, reason: &str) -> Result<bool, String> {
        let c = self.c();
        c.execute(
            "INSERT OR REPLACE INTO library_reports (item_id, reporter, reason) VALUES (?1, ?2, ?3)",
            params![id, reporter, reason],
        )
        .map_err(err)?;
        let n: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM library_reports WHERE item_id = ?1",
                [id],
                |r| r.get(0),
            )
            .map_err(err)?;
        if n >= HIDE_AFTER_REPORTS {
            c.execute(
                "UPDATE library SET status = 'pending', reason = 'reported' WHERE id = ?1 AND status = 'approved'",
                [id],
            )
            .map_err(err)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// # Errors
    /// On a database error.
    pub fn library_rate(&self, id: i64, rater: &str, stars: i64) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT OR REPLACE INTO library_ratings (item_id, rater, stars) VALUES (?1, ?2, ?3)",
                params![id, rater, stars],
            )
            .map_err(err)?;
        Ok(())
    }

    /// # Errors
    /// On a database error.
    pub fn collection_create(&self, title: &str, about: &str, now: &str) -> Result<i64, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO collections (title, about, created) VALUES (?1, ?2, ?3)",
            params![title, about, now],
        )
        .map_err(err)?;
        Ok(c.last_insert_rowid())
    }

    /// # Errors
    /// On a database error.
    pub fn collection_add(&self, id: i64, item: i64) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT OR IGNORE INTO collection_items (collection_id, item_id) VALUES (?1, ?2)",
                params![id, item],
            )
            .map_err(err)?;
        Ok(())
    }

    #[must_use]
    pub fn collections(&self) -> Vec<Collection> {
        let c = self.c();
        let Ok(mut q) = c.prepare("SELECT id, title, about FROM collections ORDER BY id") else {
            return Vec::new();
        };
        let list: Vec<(i64, String, String)> = q
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map(|m| m.filter_map(Result::ok).collect())
            .unwrap_or_default();
        list.into_iter()
            .map(|(id, title, about)| {
                let items = c
                    .prepare("SELECT item_id FROM collection_items WHERE collection_id = ?1 ORDER BY rowid")
                    .and_then(|mut q| q.query_map([id], |r| r.get(0)).map(|m| m.filter_map(Result::ok).collect()))
                    .unwrap_or_default();
                Collection { id, title, about, items }
            })
            .collect()
    }
}
