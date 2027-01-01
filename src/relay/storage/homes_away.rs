//! The homes of people who stay away (2026-12-24, question 19 of docs/design/ship-homes-and-logistics.md). When
//! somebody asks for a home and the ship is full, the home whose key has been away longest goes to them
//! (handlers/homes_away.rs decides when). This file keeps what that takes:
//!
//! ```text
//! game_plots.last_here_day   the day its holder was last here (days since 1970, by UTC). 0: not known, as for a home
//!                            from before this, which counts from the day the server next starts
//! world_pieces.packed_for    whose home a piece stood on when that home went: packed, and in no view until it is
//!                            put back. NULL: it stands
//! homes_let_go (world_id, owner_did, kind, days)   whose home went, what kind it was, and the days the rule said
//! ```
//!
//! **The day is a day and no more**, it never leaves this file (a person's own export of their own account has it),
//! and it goes with the plot: an erased account's row is deleted. It is not `server_members.last_seen`, which is
//! cleared for whoever hides their presence, so they would seem to be away for ever.

use super::world_pieces::{read_pieces, stand_at, StoredPiece};
use super::Storage;
use rusqlite::{params, OptionalExtension};

/// The last day this server ran (`Storage::set_state`).
const DAY_KEY: &str = "homes_day";

/// Today, in days since 1970 (UTC).
pub use super::dms::unix_day_now as today;

/// A home that went to somebody else while its holder was away, or whose plot left the ship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LetGo {
    /// The kind of plot it was ("homestead"). "": the plot left the ship, and nothing says any more what it was.
    pub kind: String,
    /// How long a home was kept then, days. 0: the plot left the ship.
    pub days: u32,
}

impl Storage {
    /// The holder of a home (`owner`, `plot_owner_id`) is here today. Every signed sign-in says so, and every
    /// connection that closes, whatever it was: the game, the app's chat, the website or a phone.
    pub fn home_holder_here(&self, owner: &str, today: i64) -> Result<(), rusqlite::Error> {
        self.with_conn(|c| c.execute("UPDATE game_plots SET last_here_day = ?2 WHERE owner_did = ?1 AND last_here_day <> ?2", params![owner, today])).map(|_| ())
    }

    /// The days go by, whether or not anybody signs in: `here` are the holders connected now, and a day on which this
    /// server did not run counts for nobody, as nobody could sign in. Called when the server starts and every hour.
    /// A day not known is today, and a clock set back leaves nobody's day in the future. Only a row that changes is
    /// written: every write goes to the backup too.
    pub fn home_days_pass(&self, today: i64, here: &[String]) -> Result<(), rusqlite::Error> {
        let known = self.get_state(DAY_KEY)?.and_then(|d| d.parse::<i64>().ok());
        let off = (today - known.unwrap_or(today) - 1).max(0);
        self.with_conn_mut(|c| {
            let tx = c.transaction()?;
            tx.execute(
                "UPDATE game_plots SET last_here_day = CASE last_here_day WHEN 0 THEN ?2 ELSE MIN(last_here_day + ?1, ?2) END
                 WHERE last_here_day = 0 OR last_here_day > ?2 OR (?1 > 0 AND last_here_day < ?2)",
                params![off, today],
            )?;
            for owner in here {
                tx.execute("UPDATE game_plots SET last_here_day = ?2 WHERE owner_did = ?1 AND last_here_day <> ?2", params![owner, today])?;
            }
            tx.commit()
        })?;
        if known == Some(today) {
            return Ok(());
        }
        self.set_state(DAY_KEY, &today.to_string())
    }

    /// Of `plots` on `world`, the ones whose holder was last here before `before`, the longest away first, each with
    /// its holder (`plot_owner_id`: for the server's own check, never sent anywhere).
    pub fn homes_away(&self, world: &str, plots: &[&str], before: i64) -> Result<Vec<(String, String)>, rusqlite::Error> {
        let mut away = self.with_conn(|c| {
            let mut stmt = c.prepare("SELECT plot_id, owner_did FROM game_plots WHERE world_id = ?1 AND last_here_day > 0 AND last_here_day < ?2 ORDER BY last_here_day, assigned_at, plot_id")?;
            let rows = stmt.query_map(params![world, before], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<Vec<(String, String)>, _>>()
        })?;
        away.retain(|(plot, _)| plots.contains(&plot.as_str()));
        Ok(away)
    }

    /// `owner`'s home `plot` (in `frame`, of `kind`) goes, if they are away since before `before` still: the plot is
    /// free, every piece standing on it is packed for them, whoever built it, and that it went is kept until they have
    /// a home again. How many pieces were packed; None when they signed in meanwhile, and nothing happened.
    pub fn let_home_go(&self, world: &str, plot: &str, frame: &str, owner: &str, kind: &str, days: u32, before: i64) -> Result<Option<usize>, rusqlite::Error> {
        self.with_conn_mut(|c| {
            let tx = c.transaction()?;
            let went = tx.execute(
                "DELETE FROM game_plots WHERE world_id = ?1 AND plot_id = ?2 AND owner_did = ?3 AND last_here_day < ?4",
                params![world, plot, owner, before],
            )?;
            if went == 0 {
                return Ok(None);
            }
            let packed = tx.execute("UPDATE world_pieces SET packed_for = ?3 WHERE world_id = ?1 AND frame = ?2 AND packed_for IS NULL", params![world, frame, owner])?;
            tx.execute("INSERT OR REPLACE INTO homes_let_go (world_id, owner_did, kind, days) VALUES (?1, ?2, ?3, ?4)", params![world, owner, kind, days])?;
            tx.commit()?;
            Ok(Some(packed))
        })
    }

    /// `owner` gives their home `plot` (in `frame`) back: it is free, and every piece standing on it is packed for them, whoever built it. How
    /// many pieces.
    pub fn give_home_back(&self, world: &str, plot: &str, frame: &str, owner: &str) -> Result<usize, rusqlite::Error> {
        self.with_conn_mut(|c| {
            let tx = c.transaction()?;
            tx.execute("DELETE FROM game_plots WHERE world_id = ?1 AND plot_id = ?2 AND owner_did = ?3", params![world, plot, owner])?;
            let packed = tx.execute("UPDATE world_pieces SET packed_for = ?3 WHERE world_id = ?1 AND frame = ?2 AND packed_for IS NULL", params![world, frame, owner])?;
            tx.commit()?;
            Ok(packed)
        })
    }

    /// Every home somebody holds here, as (ship, plot, holder), the longest held first.
    pub fn all_homes(&self) -> Result<Vec<(String, String, String)>, rusqlite::Error> {
        self.with_conn(|c| {
            let mut stmt = c.prepare("SELECT world_id, plot_id, owner_did FROM game_plots ORDER BY assigned_at, plot_id")?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect()
        })
    }

    /// Every home `owner` holds here, as (ship, plot): one on a ship at most, but this server may have had another ship before.
    pub fn homes_of(&self, owner: &str) -> Result<Vec<(String, String)>, rusqlite::Error> {
        self.with_conn(|c| {
            let mut stmt = c.prepare("SELECT world_id, plot_id FROM game_plots WHERE owner_did = ?1 ORDER BY assigned_at")?;
            let rows = stmt.query_map(params![owner], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect()
        })
    }

    /// `owner`'s home `plot` (in `frame`) of the ship `from` is none of the ship `to` this server has now, which may be the same one
    /// made anew: what stood on it and what was packed for them already is packed for them on `to`, and that it went is kept until they have a
    /// home there. How many pieces.
    pub fn home_left_behind(&self, from: &str, to: &str, plot: &str, frame: &str, owner: &str) -> Result<usize, rusqlite::Error> {
        self.with_conn_mut(|c| {
            let tx = c.transaction()?;
            tx.execute("DELETE FROM game_plots WHERE world_id = ?1 AND plot_id = ?2 AND owner_did = ?3", params![from, plot, owner])?;
            tx.execute("UPDATE world_pieces SET packed_for = ?3 WHERE world_id = ?1 AND frame = ?2 AND packed_for IS NULL", params![from, frame, owner])?;
            let packed = tx.execute("UPDATE world_pieces SET world_id = ?2 WHERE world_id = ?1 AND packed_for = ?3", params![from, to, owner])?;
            tx.execute("DELETE FROM homes_let_go WHERE world_id = ?1 AND owner_did = ?2", params![from, owner])?;
            tx.execute("INSERT OR REPLACE INTO homes_let_go (world_id, owner_did, kind, days) VALUES (?1, ?2, '', 0)", params![to, owner])?;
            tx.commit()?;
            Ok(packed)
        })
    }

    /// Whether `owner`'s home on `world` went to somebody else, until they have one again.
    pub fn home_let_go(&self, world: &str, owner: &str) -> Result<Option<LetGo>, rusqlite::Error> {
        self.look_up(|c| {
            c.query_row("SELECT kind, days FROM homes_let_go WHERE world_id = ?1 AND owner_did = ?2", params![world, owner], |r| Ok(LetGo { kind: r.get(0)?, days: r.get(1)? })).optional()
        })
    }

    /// `owner` has a home on `world` again.
    pub fn home_found(&self, world: &str, owner: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|c| c.execute("DELETE FROM homes_let_go WHERE world_id = ?1 AND owner_did = ?2", params![world, owner])).map(|_| ())
    }

    /// The pieces packed for `owner` on `world`, oldest first, each still naming the frame it stood in.
    pub fn packed_pieces(&self, world: &str, owner: &str) -> Result<Vec<StoredPiece>, rusqlite::Error> {
        self.with_conn(|c| read_pieces(c, "world_id = ?1 AND packed_for = ?2", params![world, owner]))
    }

    /// Packed pieces stand again, in the frame and the place each names now.
    pub fn unpack_pieces(&self, pieces: &[StoredPiece]) -> Result<(), rusqlite::Error> {
        self.with_conn_mut(|c| {
            let tx = c.transaction()?;
            stand_at(&tx, pieces)?;
            tx.commit()
        })
    }
}

#[cfg(test)]
#[path = "homes_away_tests.rs"]
mod tests;
