//! The one name a person goes by on this server, and changing it (2026-12-21, GitHub #87;
//! docs/design/accounts-on-a-server.md 2.7). Every name a key ever took stays in
//! `registered_names`, so nobody else can take a former one and pass as them; the CURRENT one is
//! the member row's (`current_name_for_key`, members.rs), and it is the only one a list shows.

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
            // The same letters in another case ("ada" to "Ada") is the same name written another way.
            if was.eq_ignore_ascii_case(name) {
                tx.execute("UPDATE registered_names SET name = ?1 WHERE name = ?1 COLLATE NOCASE", params![name])?;
            } else {
                let holders = keys_under(&tx, name)?;
                if holders.iter().any(|k| !keys.contains(k)) {
                    return Ok(NameChange::Taken);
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
            // A task is given to a name, not to a key, and a stream's chat keeps only the name.
            tx.execute("UPDATE project_tasks SET assignee = ?1 WHERE assignee = ?2 COLLATE NOCASE", params![name, was])?;
            tx.execute("UPDATE stream_chat SET from_name = ?1 WHERE from_name = ?2 COLLATE NOCASE AND source = 'humanity'", params![name, was])?;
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

    /// The name the person who holds `name` goes by now: itself, or the current one when `name` is a
    /// former name of theirs. None when nobody holds it.
    pub fn name_now(&self, name: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_read_conn(|conn| match keys_under(conn, name)?.first() {
            Some(key) => super::members::current_name_on(conn, key),
            None => Ok(None),
        })
    }
}

/// The keys registered under `name`, oldest first.
fn keys_under(conn: &Connection, name: &str) -> Result<Vec<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT public_key FROM registered_names WHERE name = ?1 COLLATE NOCASE ORDER BY registered_at, rowid")?;
    let keys = stmt.query_map(params![name], |r| r.get(0))?.collect();
    keys
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod names_tests;
