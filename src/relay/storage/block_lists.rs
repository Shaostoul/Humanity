//! Each person's block list as their own app sealed it (2026-12-24, BUG-437,
//! docs/design/blocking-and-safe-mode.md 10d): `block_lists (public_key, data, version)`, one row
//! per person. The key comes from their recovery phrase, so the server cannot read whom they
//! blocked, and any device that holds the phrase can, a new one included. handlers/block_lists.rs
//! hands it out; the account export lists it and the erase deletes it (storage/account.rs).

use rusqlite::{params, Connection, OptionalExtension};

use super::Storage;

fn held(conn: &Connection, key: &str) -> Result<Option<(String, u64)>, rusqlite::Error> {
    conn.query_row("SELECT data, version FROM block_lists WHERE public_key = ?1", params![key], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64))).optional()
}

impl Storage {
    /// The sealed list `key` keeps here and its version, which rises by one with every change.
    pub fn block_list_of(&self, key: &str) -> Result<Option<(String, u64)>, rusqlite::Error> {
        self.with_read_conn(|conn| held(conn, key))
    }

    /// Keep `data` as `key`'s sealed list, but only over the version its sender had read (`after`,
    /// 0 for none held): two devices that change the list at once must not lose either change, so
    /// the second reads the first's and sends the two together. True when it was kept.
    pub fn keep_block_list(&self, key: &str, data: &str, after: u64) -> Result<bool, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            if held(&tx, key)?.map_or(0, |(_, version)| version) != after {
                return Ok(false);
            }
            tx.execute("INSERT OR REPLACE INTO block_lists (public_key, data, version) VALUES (?1, ?2, ?3)", params![key, data, after as i64 + 1])?;
            tx.commit()?;
            Ok(true)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list is kept only over the version its sender read, so no device writes over a change it
    /// has not seen; one person's list is nobody else's.
    #[test]
    fn a_list_is_kept_only_over_the_version_read() {
        let db = Storage::open_temp("block_lists");
        assert_eq!(db.block_list_of("ann").unwrap(), None);
        assert!(!db.keep_block_list("ann", "over nothing", 3).unwrap(), "a version nobody was given");
        assert!(db.keep_block_list("ann", "first", 0).unwrap());
        assert!(!db.keep_block_list("ann", "had not read the first", 0).unwrap(), "a device that has not read what is held");
        assert_eq!(db.block_list_of("ann").unwrap(), Some(("first".to_string(), 1)));
        assert!(db.keep_block_list("ann", "second", 1).unwrap());
        assert_eq!(db.block_list_of("ann").unwrap(), Some(("second".to_string(), 2)));
        assert_eq!(db.block_list_of("bo").unwrap(), None, "another person's");
    }

    /// The live server's database is never a fresh one (the BUG-046 shape): it gains the table as it opens.
    #[test]
    fn a_database_from_before_the_table_gains_it_on_open() {
        let dir = humanity_core::test_temp::dir("block_lists_before");
        let path = dir.join("relay.db");
        let db = Storage::open(&path).expect("open");
        db.with_conn(|c| c.execute_batch("DROP TABLE block_lists;")).unwrap();
        drop(db);
        assert!(Storage::open(&path).expect("it opens").keep_block_list("ann", "list", 0).unwrap());
    }
}
