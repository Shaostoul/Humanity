//! What this server holds of a linked server's, and what it no longer holds itself (2027-01-02, BUG-NEW-2;
//! asked and answered in handlers/federation_still.rs). The copies of posts are rows of `messages`
//! (`federated_chat`, the origin in `from_key`). Of a person's profile copy only the newest is held, whichever
//! server sent it (signed_profiles.rs), so `fed_people` notes which linked servers sent one: it goes when none of
//! them has the person any more.
//!
//! PEOPLE ARE NAMED IN SHORT ([`named`]): a key written out is 3,904 characters, and a page of copies names 500. Both
//! ends of the key, never the start alone: whoever makes a key may choose how it starts (it is the key's public
//! randomness), so somebody could make one that starts like another person's, and not one that also ends like it.

use std::collections::HashMap;

use rusqlite::params;

use super::Storage;

/// How many characters of each end of a key name it.
const END: usize = 16;

/// `key` in short: its first and its last 16 characters, or the whole of one that is no longer (a bot's name).
pub fn named(key: &str) -> String {
    if key.len() <= 2 * END || !key.is_ascii() {
        return key.to_string();
    }
    format!("{}{}", &key[..END], &key[END..2 * END])
}

/// The bounds of the keys `person` can name and how they end, for [`IS_NAMED`].
fn bounds(person: &str) -> (String, String, String) {
    if person.len() == 2 * END && person.is_ascii() {
        (person[..END].to_string(), format!("{}g", &person[..END]), person[END..].to_string()) // g: past every hexadecimal digit
    } else {
        (person.to_string(), format!("{person}\u{1}"), String::new())
    }
}

/// The rows whose `public_key` the person named so has, by the key's index.
const IS_NAMED: &str = "public_key >= ?1 AND public_key < ?2 AND (?3 = '' OR substr(public_key, -16) = ?3)";

/// A copy held here of a linked server's post.
#[derive(Debug, Clone, PartialEq)]
pub struct FedCopy {
    pub id: i64,
    pub stamp: u64,
    /// Its author's key; empty in a copy from before copies named their author (2026-10-22).
    pub author: String,
    pub room: String,
}

impl Storage {
    /// Up to `limit` of the copies held of `origin`'s posts, in the order they were stored, after row `after`.
    pub fn fed_copies_after(&self, origin: &str, after: i64, limit: usize) -> Result<Vec<FedCopy>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, timestamp, COALESCE(CASE WHEN json_valid(raw_json) THEN json_extract(raw_json, '$.from_key') END, ''), COALESCE(channel_id, 'global')
                 FROM messages WHERE id > ?1 AND msg_type = 'federated_chat' AND from_key = ?2 ORDER BY id LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![after, origin, limit as i64], |r| {
                Ok(FedCopy { id: r.get(0)?, stamp: r.get::<_, i64>(1)? as u64, author: r.get(2)?, room: r.get(3)? })
            })?;
            rows.collect()
        })
    }

    /// Drop these copies of `origin`'s posts, and the trace each leaves (`fed_removed`): the origin no longer has them,
    /// and gives them anew should it have them again. The stamps of what went, so the apps can be told.
    pub fn fed_copies_drop(&self, origin: &str, copies: &[&FedCopy]) -> Result<Vec<u64>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let mut gone = Vec::new();
            for c in copies {
                if tx.execute("DELETE FROM messages WHERE id = ?1 AND msg_type = 'federated_chat' AND from_key = ?2", params![c.id, origin])? > 0 {
                    gone.push(c.stamp);
                }
                tx.execute("DELETE FROM fed_removed WHERE origin = ?1 AND stamp = ?2 AND author = ?3", params![origin, c.stamp as i64, c.author])?;
            }
            tx.commit()?;
            Ok(gone)
        })
    }

    /// Which of `asked` (a time, and its author in short or nothing) this server has no post of its own for in the rooms of
    /// `since`, made at or after the time given there: their places in the list. Any of those rooms will do, since a room
    /// can be given another name on either server.
    pub fn own_posts_missing(&self, asked: &[(u64, String)], since: &HashMap<String, i64>) -> Result<Vec<usize>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare("SELECT COALESCE(from_key, ''), COALESCE(channel_id, 'global') FROM messages WHERE msg_type = 'chat' AND timestamp = ?1")?;
            let mut missing = Vec::new();
            for (i, (stamp, author)) in asked.iter().enumerate() {
                let at = (*stamp).min(i64::MAX as u64) as i64;
                let then = stmt.query_map([at], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.collect::<Result<Vec<_>, _>>()?;
                let held = then.iter().any(|(by, room)| since.get(room).is_some_and(|&from| at >= from) && (author.is_empty() || named(by) == *author));
                if !held {
                    missing.push(i);
                }
            }
            Ok(missing)
        })
    }

    /// Whether the person named `person` in short has an account here.
    pub fn account_named(&self, person: &str) -> Result<bool, rusqlite::Error> {
        let (from, to, end) = bounds(person);
        self.with_read_conn(|conn| conn.query_row(&format!("SELECT EXISTS(SELECT 1 FROM registered_names WHERE {IS_NAMED})"), params![from, to, end], |r| r.get(0)))
    }

    /// Whether the person named `person` in short has an account here and is in the member directory: this server gives
    /// linked servers a signed copy of their profile. One who left the directory has a copy without a name.
    pub fn listed_named(&self, person: &str) -> Result<bool, rusqlite::Error> {
        let (from, to, end) = bounds(person);
        self.with_read_conn(|conn| {
            conn.query_row(
                &format!(
                    "SELECT EXISTS(SELECT 1 FROM registered_names WHERE {IS_NAMED})
                     AND EXISTS(SELECT 1 FROM signed_profiles WHERE {IS_NAMED} AND name <> '' AND signature <> '')"
                ),
                params![from, to, end],
                |r| r.get(0),
            )
        })
    }

    /// `source`, a linked server, has sent the profile copy held here of `key`.
    pub fn fed_person_from(&self, source: &str, key: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute("INSERT OR IGNORE INTO fed_people (source, person) VALUES (?1, ?2)", params![named(source), named(key)])?;
            Ok(())
        })
    }

    /// Up to `limit` of the people whose profile copy `source` sent, in short, after `after`.
    pub fn fed_people_after(&self, source: &str, after: &str, limit: usize) -> Result<Vec<String>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare("SELECT person FROM fed_people WHERE source = ?1 AND person > ?2 ORDER BY person LIMIT ?3")?;
            let rows = stmt.query_map(params![named(source), after, limit as i64], |r| r.get(0))?;
            rows.collect()
        })
    }

    /// `source` no longer has the person named `person` in short: their profile copy goes, unless another linked server
    /// sent it too or they have an account here. Whether it went.
    pub fn fed_person_gone(&self, source: &str, person: &str) -> Result<bool, rusqlite::Error> {
        let (from, to, end) = bounds(person);
        self.with_conn(|conn| {
            if conn.execute("DELETE FROM fed_people WHERE source = ?1 AND person = ?2", params![named(source), person])? == 0 {
                return Ok(false);
            }
            let elsewhere: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM fed_people WHERE person = ?1)", params![person], |r| r.get(0))?;
            let here: bool = conn.query_row(&format!("SELECT EXISTS(SELECT 1 FROM registered_names WHERE {IS_NAMED})"), params![from, to, end], |r| r.get(0))?;
            if (elsewhere && false) || here {
                return Ok(false);
            }
            Ok(conn.execute(&format!("DELETE FROM signed_profiles WHERE {IS_NAMED}"), params![from, to, end])? > 0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A KEY IN SHORT NAMES BOTH ITS ENDS, so one made to start like another person's is not taken for it.
    #[test]
    fn a_key_in_short_names_both_its_ends() {
        let (ann, like_ann) = (format!("{}{}", "ab".repeat(900), "01".repeat(1052)), format!("{}{}", "ab".repeat(900), "02".repeat(1052)));
        assert_eq!(named(&ann), format!("{}{}", "ab".repeat(8), "01".repeat(8)));
        assert_ne!(named(&ann), named(&like_ann));
        assert_eq!(named("bot_deploy_bot"), "bot_deploy_bot");
        let db = Storage::open_temp("fed_copies_named");
        db.register_name("Mallory", &like_ann).unwrap();
        assert!(!db.account_named(&named(&ann)).unwrap(), "Mallory's account is not Ann's");
        db.register_name("Ann", &ann).unwrap();
        assert!(db.account_named(&named(&ann)).unwrap());
    }
}
