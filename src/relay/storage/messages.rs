//! Server storage for chat messages and name registration: storing and loading messages,
//! federated messages, the FTS5 rebuild, peers' last seen, names, and device link codes.
use super::Storage;
use rand::RngExt;
use rusqlite::params;
use crate::relay::relay::RelayMessage;

impl Storage {
    /// Store a message and return its row ID. It is filed in #global, the channel every server has
    /// (`MAIN_CHANNEL`), named here rather than left to the column's default: a live database's
    /// column still defaults to the channel's old name (SQLite cannot change a default in place).
    pub fn store_message(&self, msg: &RelayMessage) -> Result<i64, rusqlite::Error> {
        let main = humanity_protocol::chat_access::MAIN_CHANNEL;
        self.with_conn(|conn| {
            let raw = serde_json::to_string(msg).unwrap_or_default();

            match msg {
                RelayMessage::Chat { from, from_name, content, timestamp, signature, .. } => {
                    conn.execute(
                        "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, signature, raw_json, channel_id)
                         VALUES ('chat', ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![from, from_name, content, timestamp, signature, raw, main],
                    )?;
                }
                RelayMessage::System { message } => {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as i64;
                    conn.execute(
                        "INSERT INTO messages (msg_type, content, timestamp, raw_json, channel_id)
                         VALUES ('system', ?1, ?2, ?3, ?4)",
                        params![message, now, raw, main],
                    )?;
                }
                _ => {
                    // Don't persist peer_joined, peer_left, peer_list, identify.
                    return Ok(0);
                }
            }

            Ok(conn.last_insert_rowid())
        })
    }

    /// Load recent messages (most recent `limit`, ordered oldest first).
    pub fn load_recent_messages(&self, limit: usize) -> Result<Vec<RelayMessage>, rusqlite::Error> {
        // Read-only: SELECT + query_map. Read pool.
        // Includes federated_chat rows (2026-08-13, federation repair):
        // store_federated_message has always persisted them "so they survive
        // restarts", but this loader filtered to msg_type='chat' only, so a
        // restart silently erased every federated line from history. The
        // two-relay integration test asserts through this loader.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT raw_json FROM (
                    SELECT raw_json, id FROM messages
                    WHERE msg_type IN ('chat', 'federated_chat')
                    ORDER BY id DESC
                    LIMIT ?1
                ) sub ORDER BY id ASC"
            )?;

            let messages = stmt.query_map(params![limit], |row| {
                let raw: String = row.get(0)?;
                Ok(raw)
            })?
            .filter_map(|r| r.ok())
            .filter_map(|raw| serde_json::from_str::<RelayMessage>(&raw).ok())
            .collect();

            Ok(messages)
        })
    }

    /// Check if a name is registered and whether the given key is authorized for it.
    /// Returns: Ok(None) if name is free, Ok(Some(true)) if key is authorized,
    /// Ok(Some(false)) if name is taken by other keys.
    pub fn check_name(&self, name: &str, public_key: &str) -> Result<Option<bool>, rusqlite::Error> {
        // Read-only: two COUNT lookups (name availability check). Read pool.
        self.with_read_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM registered_names WHERE name = ?1 COLLATE NOCASE",
                params![name],
                |row| row.get(0),
            )?;
            if count == 0 {
                return Ok(None); // Name is free
            }
            let authorized: i64 = conn.query_row(
                "SELECT COUNT(*) FROM registered_names WHERE name = ?1 COLLATE NOCASE AND public_key = ?2",
                params![name, public_key],
                |row| row.get(0),
            )?;
            Ok(Some(authorized > 0))
        })
    }

    /// Register a name for a public key.
    pub fn register_name(&self, name: &str, public_key: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| register_name_on(conn, name, public_key))
    }

    /// Get the EARLIEST `registered_at` timestamp (epoch ms) for a public
    /// key — i.e., when this identity first claimed any name on this relay.
    /// Returns `Ok(None)` when the pubkey has no registered_names row yet
    /// (genuinely new identity).
    ///
    /// Used by the v0.280.0 anti-spam time-gate: newly-registered
    /// identities are blocked from posting in public channels for the
    /// first N seconds. We take MIN across rows because a single pubkey
    /// can legitimately hold multiple names (link-code flow); the
    /// EARLIEST registration is the right "first seen as a participant"
    /// signal.
    pub fn first_registered_at_for_key(&self, public_key: &str) -> Result<Option<i64>, rusqlite::Error> {
        // Read-only MIN aggregate (anti-spam time-gate). Read pool.
        self.with_read_conn(|conn| {
            // MIN(...) returns NULL when there are no rows, which we
            // surface as Ok(None) — query_row would otherwise complain
            // about NoRows for an empty SELECT. Wrapping the value in
            // Option<i64> handles both "no rows" and "rows but NULL".
            let result: Option<i64> = conn.query_row(
                "SELECT MIN(registered_at) FROM registered_names WHERE public_key = ?1",
                params![public_key],
                |row| row.get::<_, Option<i64>>(0),
            )?;
            Ok(result)
        })
    }

    /// True when `public_key` has at least one row in `registered_names`.
    /// Faster than `first_registered_at_for_key` when the caller only
    /// needs the boolean. v0.280.0: anti-spam gate for new-identity-per-IP
    /// uses this to decide whether to count this identify as "novel".
    pub fn pubkey_is_registered(&self, public_key: &str) -> Result<bool, rusqlite::Error> {
        // Read-only COUNT (anti-spam novelty check). Read pool.
        self.with_read_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM registered_names WHERE public_key = ?1",
                params![public_key],
                |row| row.get(0),
            )?;
            Ok(count > 0)
        })
    }

    /// Create a link code for adding a new device to an existing name.
    /// Returns the generated code.
    /// A link code for `name`, made by `created_by`, or None when `created_by` does not hold the name
    /// or the name is a placeholder nobody owns (2026-11-29, the second critic's review: `/link`
    /// made a code for whatever name the socket showed, so a socket signed in as "Player" linked a
    /// device into it, and the device received the profile row everyone using "Player" shared).
    pub fn create_link_code(&self, name: &str, created_by: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn(|conn| {
            if crate::relay::handlers::live_conns::is_placeholder_name(name) || !holds_name_on(conn, name, created_by)? {
                return Ok(None);
            }
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            let expires = now + 5 * 60 * 1000; // 5 minutes

            // Cryptographically random 8-char hex code (4 random bytes via CSPRNG).
            let random_bytes: [u8; 4] = rand::rng().random();
            let code = format!("{:02X}{:02X}{:02X}{:02X}", random_bytes[0], random_bytes[1], random_bytes[2], random_bytes[3]);

            // Clean up expired codes first.
            conn.execute("DELETE FROM link_codes WHERE expires_at < ?1", params![now])?;

            conn.execute(
                "INSERT INTO link_codes (code, name, created_by, created_at, expires_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![code, name, created_by, now, expires],
            )?;

            Ok(Some(code))
        })
    }

    /// Redeem a link code: if valid, register the new key under the name.
    /// Returns Ok(Some(name)) on success, Ok(None) if code is invalid/expired.
    pub fn redeem_link_code(&self, code: &str, public_key: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn(|conn| if owner_key_on(conn, public_key)? { Ok(None) } else { redeem_link_code_on(conn, code, public_key) })
    }

    /// Store a federated chat message with origin server tag.
    /// These persist across restarts so federated history isn't lost.
    pub fn store_federated_message(
        &self,
        channel: &str,
        from_name: &str,
        from_key: &str,
        content: &str,
        timestamp: u64,
        raw_json: &str,
        origin_server: &str,
    ) -> Result<i64, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, signature, raw_json, channel_id, origin_server)
                 VALUES ('federated_chat', ?1, ?2, ?3, ?4, NULL, ?5, ?6, ?7)",
                params![from_key, from_name, content, timestamp as i64, raw_json, channel, origin_server],
            )?;
            Ok(conn.last_insert_rowid())
        })
    }

    /// Rebuild the FTS5 full-text index from the messages table.
    /// Idempotent — safe to call on every startup or after bulk imports.
    pub fn rebuild_fts_index(&self) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute_batch("INSERT INTO messages_fts(messages_fts) VALUES('rebuild')")?;
            Ok(())
        })
    }
}

/// Whether `public_key` holds the owner role (the second review, R5): such a key is never bound under
/// a name a link code carries, since the name it is bound under would then rank as the owner and
/// refuse every admin action on it. Its redeem is refused, the code left unused.
pub(super) fn owner_key_on(conn: &rusqlite::Connection, public_key: &str) -> Result<bool, rusqlite::Error> {
    match conn.query_row("SELECT role FROM user_roles WHERE public_key = ?1", params![public_key], |r| r.get::<_, String>(0)) {
        Ok(role) => Ok(role == super::owner::OWNER_ROLE),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(false),
        Err(e) => Err(e),
    }
}

/// The write behind `register_name`, on a connection the caller already holds, so
/// storage/erased_accounts.rs `register_name_unless_erased` can check and write in one step.
pub(super) fn register_name_on(conn: &rusqlite::Connection, name: &str, public_key: &str) -> Result<(), rusqlite::Error> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    conn.execute(
        "INSERT OR IGNORE INTO registered_names (name, public_key, registered_at) VALUES (?1, ?2, ?3)",
        params![name, public_key, now],
    )?;
    Ok(())
}

/// Whether `key` is registered to `name` (compared without regard to case, as names are), on the
/// given connection: on the writer, so a check and the write after it see the same rows.
pub(super) fn holds_name_on(conn: &rusqlite::Connection, name: &str, key: &str) -> Result<bool, rusqlite::Error> {
    holds_name_query(conn, name, key)
}

impl Storage {
    /// Every name registered to `key` (empty when none, or when they cannot be read).
    pub fn names_of_key(&self, key: &str) -> Vec<String> {
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare("SELECT name FROM registered_names WHERE public_key = ?1")?;
            let names = stmt.query_map(params![key], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>();
            names
        })
        .unwrap_or_default()
    }

    /// Whether `key` is registered to `name` now, read on the writer so it sees every write
    /// before it (a revoke or a release that just finished). False when it cannot be read.
    pub fn holds_name(&self, name: &str, key: &str) -> bool {
        self.with_conn(|conn| holds_name_query(conn, name, key)).unwrap_or(false)
    }
}

/// Until when an admin's release keeps `key` from taking `name` back (Unix milliseconds), or None
/// (storage/channels.rs `release_name`); a hold whose time is past keeps nobody out.
pub(super) fn release_hold_on(conn: &rusqlite::Connection, name: &str, key: &str, now_ms: i64) -> Result<Option<i64>, rusqlite::Error> {
    use rusqlite::OptionalExtension;
    conn.query_row(
        "SELECT until_ms FROM name_release_holds WHERE name = ?1 COLLATE NOCASE AND public_key = ?2 AND until_ms > ?3",
        params![name, key, now_ms],
        |r| r.get(0),
    )
    .optional()
}

fn holds_name_query(conn: &rusqlite::Connection, name: &str, key: &str) -> Result<bool, rusqlite::Error> {
    use rusqlite::OptionalExtension;
    Ok(conn
        .query_row("SELECT 1 FROM registered_names WHERE name = ?1 COLLATE NOCASE AND public_key = ?2", params![name, key], |_| Ok(()))
        .optional()?
        .is_some())
}

/// `redeem_link_code` on the given connection: used up, the key registered under the code's
/// name, and the creator's role copied (see below). Also the second half of
/// `redeem_link_code_unless_erased` (storage/erased_accounts.rs), which checks the erase first
/// on the same writer connection.
pub(super) fn redeem_link_code_on(conn: &rusqlite::Connection, code: &str, public_key: &str) -> Result<Option<String>, rusqlite::Error> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    // Fetch the name AND who created the code, so the new device can
    // inherit the creator's capabilities (see role inheritance below).
    let result = conn.query_row(
        "SELECT name, created_by FROM link_codes WHERE code = ?1 COLLATE NOCASE AND expires_at > ?2",
        params![code, now],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    );

    match result {
        // A code for a name an admin released from this key today registers nothing and is kept
        // (2026-11-29, the fourth critic's review: a throwaway identity claimed the name and linked
        // the released key back within a minute). `redeem_link_code_unless_erased` says why first.
        Ok((name, _)) if release_hold_on(conn, &name, public_key, now)?.is_some() => Ok(None),
        // A code for a placeholder name, or one whose maker no longer holds the name (a revoked
        // device, a released name), registers nobody (2026-11-29, the second critic's review); it
        // is used up all the same.
        Ok((name, created_by)) if crate::relay::handlers::live_conns::is_placeholder_name(&name) || !holds_name_on(conn, &name, &created_by)? => {
            conn.execute("DELETE FROM link_codes WHERE code = ?1 COLLATE NOCASE", params![code])?;
            Ok(None)
        }
        Ok((name, created_by)) => {
            // Delete the used code (one-time).
            conn.execute("DELETE FROM link_codes WHERE code = ?1 COLLATE NOCASE", params![code])?;
            // Register the new key under the name.
            conn.execute(
                "INSERT OR IGNORE INTO registered_names (name, public_key, registered_at) VALUES (?1, ?2, ?3)",
                params![name, public_key, now],
            )?;
            // A device that was here under a name of its own goes by this one from now on.
            conn.execute("UPDATE server_members SET name = ?1 WHERE public_key = ?2", params![name, public_key])?;
            // Role inheritance: a linked device keeps its OWN key, and every
            // capability gate (uploads, mod/admin actions) checks the KEY's
            // role via user_roles, NOT the name. Without this, a device you
            // linked to your own admin/verified account would show under your
            // name yet be silently unverified and unable to upload (the roster
            // even aggregates role by name, so it LOOKED verified while the gate
            // wasn't). Copy the creator's role to the new key. Safe: the link
            // code is one-time, 5-minute, private to the creator, and the
            // creator is identify-authenticated, so this is a deliberate "this
            // is also my device" grant. If the creator has no role, the linked
            // device stays at the default (unverified), which is correct.
            let creator_role = match conn.query_row(
                "SELECT role FROM user_roles WHERE public_key = ?1",
                params![created_by],
                |row| row.get::<_, String>(0),
            ) {
                Ok(r) => r,
                Err(rusqlite::Error::QueryReturnedNoRows) => String::new(),
                Err(e) => return Err(e),
            };
            // The owner's linked device is an admin, never a second owner: held copies are sealed
            // to the owner's own key card alone, and two keys holding the role stop hide and keep
            // (storage/owner.rs; BUG-345).
            let creator_role = if super::owner::canonical_role(&creator_role) == super::owner::OWNER_ROLE { "admin".to_string() } else { creator_role };
            // Through the one guarded role write (storage/owner.rs `write_role_in`, the owner review's
            // finding 3): a code redeemed BY the owner's own key (a browser that keeps its key and
            // links with someone's code) never changes the owner's role. The device is still linked
            // to the name; only the role is left as it was.
            if !creator_role.is_empty() {
                match super::owner::write_role_in(conn, &public_key, &creator_role) {
                    Ok(()) => {}
                    Err(e) if super::owner::is_owner_protected(&e) => {
                        tracing::warn!("Link code: redeemed by the server owner's key; the owner's role is kept as it was");
                    }
                    Err(e) => return Err(e),
                }
            }
            Ok(Some(name))
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod anti_spam_helpers_tests {
    //! Coverage for the v0.280.0 anti-spam time-gate helpers
    //! (`first_registered_at_for_key`, `pubkey_is_registered`). The
    //! relay-side gates that USE these helpers are in `relay.rs`; here
    //! we only confirm the storage primitives behave correctly across
    //! the absent / single-name / multi-name cases.
    use super::*;

    fn fresh_db() -> Storage {
        Storage::open_temp("anti_spam")
    }

    #[test]
    fn first_registered_at_returns_none_for_unknown_key() {
        let db = fresh_db();
        // No identify has ever occurred. The time-gate code reads this
        // as "no registered_names row yet" and skips the gate (a brand-
        // new identity that hasn't claimed a name yet falls through to
        // existing checks). Most importantly: it does NOT return Err.
        let result = db.first_registered_at_for_key("never_seen_pubkey").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn first_registered_at_returns_registration_time() {
        let db = fresh_db();
        // The fresh schema seeds at least one channel; we use a fresh
        // pubkey + name pair so we own the row's timestamp.
        let before_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        db.register_name("alice_test", "pk_alice").expect("register");
        let result = db.first_registered_at_for_key("pk_alice").unwrap();
        let ts = result.expect("expected a timestamp");
        // Should be ~now (within a generous 5-second window for slow CI).
        assert!(ts >= before_ms - 5_000, "ts {} too old (before_ms {})", ts, before_ms);
        assert!(ts <= before_ms + 5_000, "ts {} too far in future", ts);
    }

    #[test]
    fn first_registered_at_picks_earliest_across_names() {
        // A pubkey can hold multiple names via the link-code flow. The
        // gate cares about WHEN this identity first joined, so MIN is
        // the right reduction — the latest name doesn't reset the
        // grace clock.
        let db = fresh_db();
        db.register_name("alice", "pk_multi").expect("first reg");
        // Tiny sleep so the second registration has a measurably later
        // timestamp on systems where ms granularity is precise.
        std::thread::sleep(std::time::Duration::from_millis(5));
        db.register_name("alice2", "pk_multi").expect("second reg");
        let first = db.first_registered_at_for_key("pk_multi").unwrap().expect("ts");

        // Pull both timestamps directly and verify MIN matches the
        // helper's output.
        let both: Vec<i64> = db.with_conn(|c| {
            let mut stmt = c.prepare("SELECT registered_at FROM registered_names WHERE public_key = ?1")?;
            let rows = stmt.query_map(["pk_multi"], |r| r.get::<_, i64>(0))?;
            let mut out = Vec::new();
            for r in rows { out.push(r?); }
            Ok::<Vec<i64>, rusqlite::Error>(out)
        }).unwrap();
        assert_eq!(both.len(), 2, "expected two rows");
        let expected_min = *both.iter().min().unwrap();
        assert_eq!(first, expected_min);
    }

    #[test]
    fn pubkey_is_registered_distinguishes_seen_and_unseen() {
        let db = fresh_db();
        assert!(!db.pubkey_is_registered("pk_new").unwrap());
        db.register_name("bob", "pk_new").unwrap();
        assert!(db.pubkey_is_registered("pk_new").unwrap());
    }
}

#[cfg(test)]
mod link_code_tests {
    //! The /link device-pairing flow: create_link_code (typed `/link`) hands out
    //! a one-time 5-minute code; redeem_link_code (a second device presenting the
    //! code at identify) registers that device's OWN key under the name AND makes
    //! it inherit the creator's role. The role inheritance is the fix for the
    //! "linked phone shows under my name but silently can't upload" gap: capability
    //! gates check the KEY's role, so a fresh linked key needs the role copied.
    use super::*;

    fn fresh_db() -> Storage {
        Storage::open_temp("link_code")
    }

    #[test]
    fn redeeming_a_link_code_registers_the_new_key_and_inherits_role() {
        let db = fresh_db();
        // Device 1 is a verified admin, registered under the name.
        db.register_name("shaostoul", "pk_pc").unwrap();
        db.set_role("pk_pc", "admin").unwrap();

        // Device 1 types /link -> a code bound to the name + creator key.
        let code = db.create_link_code("shaostoul", "pk_pc").expect("create code").expect("test setup: a code for a name its maker holds");

        // Device 2 (its OWN fresh key, no role) presents the code.
        let redeemed = db.redeem_link_code(&code, "pk_phone").expect("redeem").expect("valid");
        assert_eq!(redeemed, "shaostoul");

        // The phone key is now registered under the name...
        assert!(db.pubkey_is_registered("pk_phone").unwrap());
        // ...AND inherited the creator's role, so capability gates (uploads,
        // etc.) that read get_role(key) now pass for the linked device.
        assert_eq!(db.get_role("pk_phone").unwrap(), "admin");
    }

    #[test]
    fn redeeming_from_a_roleless_creator_leaves_the_device_unverified() {
        let db = fresh_db();
        db.register_name("plainuser", "pk_a").unwrap();
        // pk_a has no role set (default unverified).
        let code = db.create_link_code("plainuser", "pk_a").expect("create").expect("test setup: a code for a name its maker holds");
        db.redeem_link_code(&code, "pk_b").expect("redeem").expect("valid");
        // No role to inherit -> the linked device stays at the default.
        assert_eq!(db.get_role("pk_b").unwrap(), "");
    }

    #[test]
    fn a_link_code_is_one_time_and_invalid_codes_do_nothing() {
        let db = fresh_db();
        db.register_name("shaostoul", "pk_pc").unwrap();
        db.set_role("pk_pc", "verified").unwrap();
        let code = db.create_link_code("shaostoul", "pk_pc").expect("create").expect("test setup: a code for a name its maker holds");

        // First redeem works.
        assert!(db.redeem_link_code(&code, "pk_phone1").unwrap().is_some());
        // Second redeem of the SAME code fails (one-time) and grants nothing.
        assert!(db.redeem_link_code(&code, "pk_phone2").unwrap().is_none());
        assert!(!db.pubkey_is_registered("pk_phone2").unwrap());
        assert_eq!(db.get_role("pk_phone2").unwrap(), "");

        // A never-issued code is simply invalid.
        assert!(db.redeem_link_code("DEADBEEF", "pk_phone3").unwrap().is_none());
    }
}
