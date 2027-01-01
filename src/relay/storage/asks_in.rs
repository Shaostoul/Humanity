//! Who asks to be let into the shared world of a server that lets in verified people only (2026-12-31, relay/world_asks.rs): their key, where
//! they say they found the server, and when. One line for each person, who may write it anew. It goes when they are let in, when an admin takes it
//! off the list, with their account, and after the owner's number of days.

use rusqlite::{params, OptionalExtension};

use super::Storage;

/// One who asks.
#[derive(Debug, Clone, PartialEq)]
pub struct Asks {
    pub key: String,
    pub found: String,
    /// Unix seconds.
    pub at: i64,
}

impl Storage {
    /// `key` asks, or says anew where they found the server, and keeps their place. False: `most` others ask already.
    pub fn ask_in(&self, key: &str, found: &str, now_s: i64, most: u32) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            if conn.execute("UPDATE asks_in SET found = ?2 WHERE public_key = ?1", params![key, found])? > 0 {
                return Ok(true);
            }
            let added = conn.execute("INSERT INTO asks_in (public_key, found, at) SELECT ?1, ?2, ?3 WHERE (SELECT COUNT(*) FROM asks_in) < ?4", params![key, found, now_s, most])?;
            Ok(added > 0)
        })
    }

    /// `key` asks already.
    pub fn asks_in(&self, key: &str) -> Result<bool, rusqlite::Error> {
        self.with_read_conn(|conn| conn.query_row("SELECT 1 FROM asks_in WHERE public_key = ?1", params![key], |_| Ok(())).optional().map(|r| r.is_some()))
    }

    /// How many ask, and the `first` of them who have waited longest.
    pub fn who_asks_in(&self, first: usize) -> Result<(usize, Vec<Asks>), rusqlite::Error> {
        self.with_conn(|conn| {
            let all: i64 = conn.query_row("SELECT COUNT(*) FROM asks_in", [], |r| r.get(0))?;
            let mut rows = conn.prepare("SELECT public_key, found, at FROM asks_in ORDER BY at, public_key LIMIT ?1")?;
            let rows = rows.query_map(params![first as i64], |r| Ok(Asks { key: r.get(0)?, found: r.get(1)?, at: r.get(2)? }))?;
            Ok((all as usize, rows.collect::<Result<_, _>>()?))
        })
    }

    /// `key` is on the list no more. False: they were not.
    pub fn asks_in_no_more(&self, key: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| conn.execute("DELETE FROM asks_in WHERE public_key = ?1", params![key])).map(|n| n > 0)
    }

    /// Whoever asked before `before` (Unix seconds) is on the list no more. How many that were.
    pub fn old_asks_in_go(&self, before: i64) -> Result<usize, rusqlite::Error> {
        self.with_conn(|conn| conn.execute("DELETE FROM asks_in WHERE at < ?1", params![before]))
    }
}
