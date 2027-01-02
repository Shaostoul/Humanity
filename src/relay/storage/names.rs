//! The one name a person goes by on this server, and changing it (2026-12-21, GitHub #87;
//! docs/design/accounts-on-a-server.md 2.7). Every name a key ever took stays in
//! `registered_names`, so nobody else can take a former one and pass as them; the CURRENT one is
//! the member row's (`current_name_for_key`, members.rs), and it is the only one a list shows.

use humanity_protocol::names;
use rusqlite::{params, Connection};

use super::Storage;

/// SQL that is true for a row `rn` of `registered_names` that is NOT a former name of its key: the
/// key's member row goes by another of its names. A list of people carries it, so someone who
/// changed their name is one person in it, not two.
pub(super) const CURRENT_ONLY: &str = "NOT EXISTS (
    SELECT 1 FROM server_members sm
    JOIN registered_names cur ON cur.public_key = sm.public_key AND cur.name = sm.name COLLATE NOCASE
    WHERE sm.public_key = rn.public_key AND sm.name <> rn.name COLLATE NOCASE)";

/// Where a person's name is written beside something they did, as (table, their key's column, the
/// name's column): a change rewrites it there, so one person never reads as two. Room messages keep
/// a second copy of it and are rewritten in `change_name` itself.
const NAMED_BY_KEY: &[(&str, &str, &str)] = &[
    ("bug_reports", "reporter_key", "reporter_name"),
    ("link_codes", "created_by", "name"),
    ("listing_reviews", "reviewer_key", "reviewer_name"),
    ("marketplace_listings", "seller_key", "seller_name"),
    ("muted_members", "public_key", "name"),
    ("pinned_messages", "from_key", "from_name"),
    ("reactions", "reactor_key", "reactor_name"),
    ("task_comments", "author_key", "author_name"),
];

/// What came of asking for a name ([`Storage::change_name`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameChange {
    /// Changed: the name they had, and every key that goes by the new one (a person's linked devices).
    Changed { was: String, keys: Vec<String> },
    /// They already go by exactly that.
    Same,
    /// Someone else holds it.
    Taken,
    /// Someone else holds this one, which it could be taken for (docs/design/names.md section 3).
    Alike(String),
    /// An admin released it from them within the last day; free to them again a day after that.
    ReleasedFromYou,
    /// It would be one name more than a person may hold here.
    TooMany,
    /// They have no name here yet, so there is nothing to change (a first name is a sign-up).
    NoName,
}

impl Storage {
    /// Give the person `key` belongs to the name `name`, in one transaction: refused and nothing
    /// written, or every key under their old name moves to the new one with the profile, the status
    /// and the name beside everything they did here. The old name stays registered to them.
    pub fn change_name(&self, key: &str, name: &str, most_names: usize) -> Result<NameChange, rusqlite::Error> {
        let now = super::now_millis() as i64;
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            let Some(was) = super::members::current_name_on(&tx, key)? else { return Ok(NameChange::NoName) };
            if was == name {
                return Ok(NameChange::Same);
            }
            let keys = keys_under(&tx, &was)?;
            // The same letters in other capitals ("ada" to "Ada") is the same name written another way.
            if names::same(&was, name) {
                spell(&tx, &was, name)?;
            } else {
                let holders = keys_under(&tx, name)?;
                if holders.iter().any(|k| !keys.contains(k)) {
                    return Ok(NameChange::Taken);
                }
                if let Some(close_to) = looks_like_anothers(&tx, name, &keys)? {
                    return Ok(NameChange::Alike(close_to));
                }
                for k in &keys {
                    if super::messages::release_hold_on(&tx, name, k, now)?.is_some() {
                        return Ok(NameChange::ReleasedFromYou);
                    }
                }
                let held: i64 = tx.query_row("SELECT COUNT(*) FROM registered_names WHERE public_key = ?1", params![key], |r| r.get(0))?;
                if holders.is_empty() && held as usize >= most_names {
                    return Ok(NameChange::TooMany);
                }
                // A name they had before comes back in the capitals they ask for now.
                if let Some(before) = held_as(&tx, name)? {
                    spell(&tx, &before, name)?;
                }
                for k in &keys {
                    super::messages::register_name_on(&tx, name, k)?;
                    // What they called the device goes with it.
                    tx.execute(
                        "UPDATE registered_names SET label = (SELECT o.label FROM registered_names o WHERE o.name = ?1 COLLATE NOCASE AND o.public_key = ?3)
                         WHERE name = ?2 COLLATE NOCASE AND public_key = ?3",
                        params![was, name, k],
                    )?;
                }
                // What they left under a name they had before gives way to what they bring now, and
                // stays when they bring nothing.
                for table in ["profiles", "user_status"] {
                    tx.execute(
                        &format!("DELETE FROM {table} WHERE name = ?1 COLLATE NOCASE AND EXISTS (SELECT 1 FROM {table} WHERE name = ?2 COLLATE NOCASE)"),
                        params![name, was],
                    )?;
                }
            }
            for table in ["profiles", "user_status"] {
                tx.execute(&format!("UPDATE {table} SET name = ?1 WHERE name = ?2 COLLATE NOCASE"), params![name, was])?;
            }
            // A task is given to a name, not to a key.
            for typed in assignees(&tx)?.iter().filter(|a| names::same(a, &was)) {
                tx.execute("UPDATE project_tasks SET assignee = ?1 WHERE assignee = ?2", params![name, typed])?;
            }
            for k in &keys {
                tx.execute("UPDATE server_members SET name = ?1 WHERE public_key = ?2", params![name, k])?;
                for (table, key_col, name_col) in NAMED_BY_KEY {
                    tx.execute(&format!("UPDATE {table} SET {name_col} = ?1 WHERE {key_col} = ?2"), params![name, k])?;
                }
                // A line's stored copy (`raw_json`) is what history, search and pins are read from; a
                // reply's quotes whom it answers.
                tx.execute(
                    "UPDATE messages SET from_name = ?1, raw_json = CASE WHEN json_valid(raw_json) THEN json_set(raw_json, '$.from_name', ?1) ELSE raw_json END
                     WHERE from_key = ?2",
                    params![name, k],
                )?;
                tx.execute(
                    "UPDATE messages SET raw_json = CASE WHEN json_valid(raw_json) THEN json_replace(raw_json, '$.reply_to.from_name', ?1) ELSE raw_json END
                     WHERE reply_to_from = ?2",
                    params![name, k],
                )?;
            }
            tx.commit()?;
            Ok(NameChange::Changed { was, keys })
        })
    }

    /// Whether `name` is, or could be taken for, one that somebody other than the person `key`
    /// belongs to holds here.
    pub fn is_anothers_name(&self, name: &str, key: &str) -> Result<bool, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let theirs = match super::members::current_name_on(conn, key)? {
                Some(own) => keys_under(conn, &own)?,
                None => vec![key.to_string()],
            };
            Ok(looks_like_anothers(conn, name, &theirs)?.is_some())
        })
    }

    /// The name somebody holds here that `name` is, or could be taken for.
    pub fn somebody_called(&self, name: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_read_conn(|conn| looks_like_anothers(conn, name, &[]))
    }

    /// The name the person who holds `name` goes by now: itself, or the current one when `name` is a
    /// former name of theirs. None when nobody holds it.
    pub fn name_now(&self, name: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_read_conn(|conn| match keys_under(conn, name)?.first() {
            Some(key) => super::members::current_name_on(conn, key),
            None => Ok(None),
        })
    }
}

/// The name somebody here holds that `typed` is, in whatever capitals it was typed, as it is
/// registered; None when nobody holds it. The database's own compare (`COLLATE NOCASE`) knows
/// capitals only from A to Z, so whatever looks a person up by a name someone typed asks this first,
/// and every other statement then compares one spelling with itself.
pub(super) fn held_as(conn: &Connection, typed: &str) -> Result<Option<String>, rusqlite::Error> {
    let mut exact = conn.prepare_cached("SELECT name FROM registered_names WHERE name = ?1 COLLATE NOCASE LIMIT 1")?;
    if let Some(name) = exact.query_map(params![typed], |r| r.get(0))?.next() {
        return name.map(Some);
    }
    // The same name in other capitals has the same look in small letters.
    let mut alike = conn.prepare_cached("SELECT DISTINCT name FROM registered_names WHERE look_small = ?1")?;
    for name in alike.query_map(params![names::looks(typed)[1]], |r| r.get::<_, String>(0))? {
        let name = name?;
        if names::same(&name, typed) {
            return Ok(Some(name));
        }
    }
    Ok(None)
}

/// [`held_as`], or `typed` itself when nobody holds it: for a statement that then finds nothing.
pub(super) fn as_held(conn: &Connection, typed: &str) -> Result<String, rusqlite::Error> {
    Ok(held_as(conn, typed)?.unwrap_or_else(|| typed.to_string()))
}

/// What a registered name looks like, for comparing. A bot's name may hold spaces, which stand for
/// the `-` a person's would, so nobody takes "Deploy-Bot" beside the bot "Deploy Bot".
pub(super) fn looks_of(name: &str) -> [String; 2] {
    names::looks(&name.replace(' ', "-"))
}

/// The name `name` could be taken for, held here by someone other than `theirs`, the keys of the
/// person asking; the one held longest. None too when they hold `name` already: two people whose
/// names were alike before there was a rule both keep them.
pub(super) fn looks_like_anothers(conn: &Connection, name: &str, theirs: &[String]) -> Result<Option<String>, rusqlite::Error> {
    if keys_under(conn, name)?.iter().any(|k| theirs.contains(k)) {
        return Ok(None);
    }
    let [look, small] = looks_of(name);
    let mut stmt = conn.prepare_cached(
        "SELECT name, public_key FROM registered_names WHERE look IN (?1, ?2) OR look_small IN (?1, ?2) ORDER BY registered_at, rowid",
    )?;
    for held in stmt.query_map(params![look, small], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (held, key) = held?;
        if !theirs.contains(&key) {
            return Ok(Some(held));
        }
    }
    Ok(None)
}

/// Write `held`, a name somebody holds, as `name`: the same name in other capitals.
fn spell(conn: &Connection, held: &str, name: &str) -> Result<(), rusqlite::Error> {
    let [look, small] = looks_of(name);
    conn.execute(
        "UPDATE registered_names SET name = ?1, look = ?2, look_small = ?3 WHERE name = ?4 COLLATE NOCASE",
        params![name, look, small, held],
    )?;
    for table in ["profiles", "user_status"] {
        conn.execute(&format!("UPDATE {table} SET name = ?1 WHERE name = ?2 COLLATE NOCASE"), params![name, held])?;
    }
    Ok(())
}

/// Whom the board's tasks are given to, each as it was typed.
fn assignees(conn: &Connection) -> Result<Vec<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT DISTINCT assignee FROM project_tasks WHERE assignee IS NOT NULL")?;
    let all = stmt.query_map([], |r| r.get(0))?.collect();
    all
}

/// Every registered name's looks, worked out again: at each start of the server, because another
/// version of Unicode's table may give other ones. Adds the two columns to a database made before
/// 2026-12-22. After the tables are made, never among them (BUG-046).
pub(super) fn refresh_looks(conn: &Connection) -> Result<(), rusqlite::Error> {
    if conn.prepare("SELECT look, look_small FROM registered_names LIMIT 0").is_err() {
        conn.execute_batch(
            "ALTER TABLE registered_names ADD COLUMN look TEXT;
             ALTER TABLE registered_names ADD COLUMN look_small TEXT;",
        )?;
        tracing::info!("Migration: added the two look columns to registered_names");
    }
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_registered_names_look ON registered_names(look);
         CREATE INDEX IF NOT EXISTS idx_registered_names_look_small ON registered_names(look_small);",
    )?;
    let mut stmt = conn.prepare("SELECT rowid, name, look, look_small FROM registered_names")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, Option<String>>(3)?)))?;
    let mut stale = Vec::new();
    for row in rows {
        let (row, name, look, small) = row?;
        let now = looks_of(&name);
        if look.as_deref() != Some(now[0].as_str()) || small.as_deref() != Some(now[1].as_str()) {
            stale.push((row, now));
        }
    }
    for (row, [look, small]) in stale {
        conn.execute("UPDATE registered_names SET look = ?1, look_small = ?2 WHERE rowid = ?3", params![look, small, row])?;
    }
    Ok(())
}

/// The keys registered under `name`, oldest first.
fn keys_under(conn: &Connection, name: &str) -> Result<Vec<String>, rusqlite::Error> {
    let name = as_held(conn, name)?;
    let mut stmt = conn.prepare("SELECT public_key FROM registered_names WHERE name = ?1 COLLATE NOCASE ORDER BY registered_at, rowid")?;
    let keys = stmt.query_map(params![name], |r| r.get(0))?.collect();
    keys
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod names_tests;
