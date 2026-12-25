//! Server storage for the member directory (`server_members`): joining and leaving, the paged
//! and searchable member list, presence hiding and last seen, and the name a key goes by now.
//! New members join with presence hidden, and only a profile marked `"directory": "listed"` is in
//! the public directory (BUG-241: nobody is in it until they choose to be).
use super::Storage;
use rusqlite::{params, OptionalExtension};

/// A server member record from the database.
#[derive(Debug, Clone)]
pub struct MemberRecord {
    pub public_key: String,
    pub name: Option<String>,
    pub role: String,
    pub joined_at: String,
    pub last_seen: Option<String>,
}

/// Shared SQL for the public member directory (`/api/members`, its count and search, the
/// lookup by key, the chat's member list request). A member is in it ONLY when their
/// profile's privacy map says `"directory": "listed"`, the word both apps write when the
/// box is ticked (`humanity_protocol::profile_copy::DIRECTORY_LISTED`, the same rule as the
/// copy for other servers, `profile_copy::listed`). Safe by default (BUG-241, 2026-11-03):
/// a member with no profile row (NULL privacy: they joined and never chose), a map without
/// the key (a profile saved before the fix, when choosing listed took the key out), the word
/// "unlisted", any other word, and malformed JSON (`json_extract` gives NULL, and NULL =
/// 'listed' is not true) are all left out. Until 2026-11-03 no word counted as listed, so a
/// new member was in this public list, readable without signing in, from the moment they
/// joined. The list, count, and single-member queries all use these SAME fragments so
/// pagination totals stay consistent with the listing. LEFT JOIN to `profiles` (keyed by
/// name, COLLATE NOCASE), only while the member's key is registered to that name (2026-11-29, the
/// second critic's review): a member row outlives a released name and a revoked device, so the
/// former holder's key was listed under the new holder's profile, and the lookup by the former key
/// showed the new holder's bio and location as theirs. Counting every member, listed or not:
/// `member_total`.
const MEMBER_DIR_JOIN: &str = " FROM server_members m LEFT JOIN profiles p ON m.name = p.name COLLATE NOCASE \
     AND EXISTS (SELECT 1 FROM registered_names r WHERE r.public_key = m.public_key AND r.name = m.name COLLATE NOCASE) ";
const MEMBER_DIR_VISIBLE: &str = "(json_extract(p.privacy, '$.directory') = 'listed')";
/// A member a search finds, by a part of their name or key; ?1 and ?2 are [`search_patterns`].
const MEMBER_DIR_MATCHES: &str = "(m.name LIKE ?1 OR m.public_key LIKE ?1 OR EXISTS (SELECT 1 FROM registered_names r \
     WHERE r.public_key = m.public_key AND r.name = m.name COLLATE NOCASE AND r.look_small LIKE ?2))";

/// What a search for `q` compares with: `q` itself, in any capitals from A to Z, which are all the
/// database knows; and, when it holds other letters, its look in small letters, which finds "Ада"
/// by "ада" (storage/names.rs).
fn search_patterns(q: &str) -> [String; 2] {
    let typed = format!("%{q}%");
    let look = if q.is_ascii() { typed.clone() } else { format!("%{}%", humanity_protocol::names::looks(q)[1]) };
    [typed, look]
}
/// A directory member's role, as the relay enforces it (2026-12-19): the role table
/// (`user_roles`, what `set_role` writes and `get_role` reads) first, and the member row's own
/// `role` only for a key the role table has nothing for. The member row's `role` is written once,
/// as 'member', when someone joins, and nothing updates it, so until this the directory called every
/// admin and moderator a member. A subquery, not a join: `user_roles` has one row per key at most.
/// The population's role counts (`civilization.rs`, `/api/civilization`) group by it too, so the
/// directory and the counts name the same roles (BUG-564).
pub(super) const MEMBER_DIR_ROLE: &str = "COALESCE(NULLIF((SELECT ur.role FROM user_roles ur WHERE ur.public_key = m.public_key), ''), m.role)";

/// `current_name_for_key` on the given connection, so a change reads and writes the same rows.
pub(super) fn current_name_on(conn: &rusqlite::Connection, public_key: &str) -> Result<Option<String>, rusqlite::Error> {
    let member: Option<Option<String>> = conn
        .query_row("SELECT name FROM server_members WHERE public_key = ?1", params![public_key], |row| row.get(0))
        .optional()?;
    if let Some(name) = member.flatten().filter(|n| !n.trim().is_empty()) {
        if super::messages::holds_name_on(conn, &name, public_key)? {
            return Ok(Some(name));
        }
    }
    // rowid breaks a tie between two names registered in the same ms.
    conn.query_row(
        "SELECT name FROM registered_names WHERE public_key = ?1 ORDER BY registered_at DESC, rowid DESC LIMIT 1",
        params![public_key],
        |row| row.get(0),
    )
    .optional()
}

impl Storage {
    // ── Server Membership methods ──

    /// Join the server as a member. If already a member, this is a no-op.
    ///
    /// Privacy default (2026-08-23): NEW members join with
    /// `hide_presence = 1` — presence-invisible until they choose a
    /// privacy tier in the onboarding picker (default tier keeps it on;
    /// more public tiers turn it off). Fail-private: a client that never
    /// implements the picker leaves its user hidden, not exposed.
    /// Members from before the column existed keep their visible
    /// behavior (the ALTER default is 0 for existing rows).
    pub fn join_server(&self, public_key: &str, name: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| join_server_on(conn, public_key, name))
    }

    /// Set presence visibility for a member. Turning hiding ON also
    /// scrubs the stored last_seen — data that shouldn't be exposed
    /// shouldn't be retained either.
    pub fn set_hide_presence(&self, public_key: &str, hide: bool) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            if hide {
                conn.execute(
                    "UPDATE server_members SET hide_presence = 1, last_seen = NULL WHERE public_key = ?1",
                    params![public_key],
                )?;
            } else {
                conn.execute(
                    "UPDATE server_members SET hide_presence = 0, last_seen = datetime('now') WHERE public_key = ?1",
                    params![public_key],
                )?;
            }
            Ok(())
        })
    }

    /// Whether this key's presence is hidden.
    pub fn presence_hidden(&self, public_key: &str) -> bool {
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT COALESCE(hide_presence, 0) FROM server_members WHERE public_key = ?1",
                params![public_key],
                |r| r.get::<_, i64>(0),
            )
            .optional()
            .map(|v| v.unwrap_or(0) != 0)
        })
        .unwrap_or(false)
    }

    /// The set of presence-hidden keys (one query for roster masking).
    pub fn hidden_presence_keys(&self) -> std::collections::HashSet<String> {
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT public_key FROM server_members WHERE COALESCE(hide_presence, 0) = 1",
            )?;
            let set = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .filter_map(|r| r.ok())
                .collect();
            Ok(set)
        })
        .unwrap_or_default()
    }

    /// Leave the server (delete member record).
    pub fn leave_server(&self, public_key: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let changed = conn.execute(
                "DELETE FROM server_members WHERE public_key = ?1",
                params![public_key],
            )?;
            Ok(changed > 0)
        })
    }

    /// Purge known test-bot rows from `server_members` AND
    /// `registered_names`. Runs at relay startup so accumulated
    /// AISampleBot / TestBot / SampleBot rows from
    /// `scripts/ai-sample-client.js` runs don't pollute the user list.
    /// Returns (server_members_deleted, registered_names_deleted).
    ///
    /// We must clean BOTH tables because:
    ///   - `server_members` is the kick/membership source-of-truth
    ///   - `registered_names` drives the visible "full user list" sidebar
    ///     (see `members_with_keys()` in pins.rs which the
    ///     `member_list.rs` handler uses). Without purging
    ///     `registered_names`, kicked bots stay in the sidebar forever.
    pub fn purge_test_bot_members(&self) -> Result<(usize, usize), rusqlite::Error> {
        self.with_conn(|conn| {
            let members_deleted = conn.execute(
                "DELETE FROM server_members WHERE \
                    name LIKE 'AISampleBot%' OR \
                    name LIKE 'TestBot%' OR \
                    name LIKE 'SampleBot%'",
                [],
            )?;
            let names_deleted = conn.execute(
                "DELETE FROM registered_names WHERE \
                    name LIKE 'AISampleBot%' COLLATE NOCASE OR \
                    name LIKE 'TestBot%' COLLATE NOCASE OR \
                    name LIKE 'SampleBot%' COLLATE NOCASE",
                [],
            )?;
            // Their profiles too, once nobody holds the name (2026-11-29).
            conn.execute(
                "DELETE FROM profiles WHERE (name LIKE 'AISampleBot%' OR name LIKE 'TestBot%' OR name LIKE 'SampleBot%')
                 AND NOT EXISTS (SELECT 1 FROM registered_names r WHERE r.name = profiles.name COLLATE NOCASE)",
                [],
            )?;
            Ok((members_deleted, names_deleted))
        })
    }

    /// Delete a user's registered-name row(s) by public_key. Used by the
    /// kick handler to make sure the visible user list (sourced from
    /// `registered_names`) is consistent with the membership table.
    pub fn delete_registered_name(&self, public_key: &str) -> Result<usize, rusqlite::Error> {
        self.with_conn(|conn| {
            let names: Vec<String> = {
                let mut stmt = conn.prepare("SELECT name FROM registered_names WHERE public_key = ?1")?;
                let rows = stmt.query_map(params![public_key], |row| row.get(0))?;
                rows.collect::<Result<_, _>>()?
            };
            let changed = conn.execute(
                "DELETE FROM registered_names WHERE public_key = ?1",
                params![public_key],
            )?;
            // A name nobody holds now loses its profile (2026-11-29, the critic's review).
            for name in &names {
                super::profile::tidy_released_name(conn, name)?;
            }
            Ok(changed)
        })
    }

    /// Delete ALL registered-name rows matching a display name (case-
    /// insensitive). Used by the kick handler as a fallback when the
    /// target has no public_key (e.g. legacy rows with empty keys, or
    /// users whose key wasn't propagated to the client's user-modal).
    /// Operator-reported case 2026-05-12 — `DesktopUser_4000` had an
    /// empty key in `registered_names` so key-based kick no-op'd.
    pub fn delete_registered_names_by_name(&self, name: &str) -> Result<usize, rusqlite::Error> {
        self.with_conn(|conn| {
            let name = &super::names::as_held(conn, name)?;
            let changed = conn.execute(
                "DELETE FROM registered_names WHERE name = ?1 COLLATE NOCASE",
                params![name],
            )?;
            // And its profile (2026-11-29): the next claimant gets none of the last owner's.
            super::profile::tidy_released_name(conn, name)?;
            Ok(changed)
        })
    }

    /// Get a paginated list of server members, optionally filtered by search term.
    pub fn get_members(
        &self,
        limit: usize,
        offset: usize,
        search: Option<&str>,
    ) -> Result<Vec<MemberRecord>, rusqlite::Error> {
        // Read-only: paginated SELECT (both search/no-search branches end in
        // query_map + collect). Member listing is a hot read; use the pool.
        self.with_read_conn(|conn| {
            if let Some(q) = search {
                let sql = format!(
                    "SELECT m.public_key, m.name, {MEMBER_DIR_ROLE}, m.joined_at, m.last_seen{MEMBER_DIR_JOIN}\
                     WHERE {MEMBER_DIR_MATCHES} AND {MEMBER_DIR_VISIBLE} \
                     ORDER BY m.joined_at DESC LIMIT ?3 OFFSET ?4"
                );
                let [typed, look] = search_patterns(q);
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map(params![typed, look, limit as i64, offset as i64], |row| {
                    Ok(MemberRecord {
                        public_key: row.get(0)?,
                        name: row.get(1)?,
                        role: row.get(2)?,
                        joined_at: row.get(3)?,
                        last_seen: row.get(4)?,
                    })
                })?;
                rows.collect()
            } else {
                let sql = format!(
                    "SELECT m.public_key, m.name, {MEMBER_DIR_ROLE}, m.joined_at, m.last_seen{MEMBER_DIR_JOIN}\
                     WHERE {MEMBER_DIR_VISIBLE} \
                     ORDER BY m.joined_at DESC LIMIT ?1 OFFSET ?2"
                );
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map(params![limit as i64, offset as i64], |row| {
                    Ok(MemberRecord {
                        public_key: row.get(0)?,
                        name: row.get(1)?,
                        role: row.get(2)?,
                        joined_at: row.get(3)?,
                        last_seen: row.get(4)?,
                    })
                })?;
                rows.collect()
            }
        })
    }

    /// The listed admins and moderators (`/api/members?staff=1`, 2026-12-19): the People page's
    /// "Who looks after this server" (docs/design/navigation.md section 8). The same directory
    /// rule as [`Storage::get_members`], so a moderator who chose to stay out of the directory is
    /// not named here either; the roles are the relay's staff roles (`is_staff_role`: owner and
    /// admin, mod and moderator). Admins first, then moderators, each by name; at most `limit`.
    pub fn get_listed_staff(&self, limit: usize) -> Result<Vec<MemberRecord>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let sql = format!(
                "SELECT m.public_key, m.name, {MEMBER_DIR_ROLE}, m.joined_at, m.last_seen{MEMBER_DIR_JOIN}\
                 WHERE {MEMBER_DIR_ROLE} IN ('owner', 'admin', 'mod', 'moderator') AND {MEMBER_DIR_VISIBLE} \
                 ORDER BY CASE WHEN {MEMBER_DIR_ROLE} IN ('owner', 'admin') THEN 0 ELSE 1 END, m.name COLLATE NOCASE \
                 LIMIT ?1"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![limit as i64], |row| {
                Ok(MemberRecord {
                    public_key: row.get(0)?,
                    name: row.get(1)?,
                    role: row.get(2)?,
                    joined_at: row.get(3)?,
                    last_seen: row.get(4)?,
                })
            })?;
            rows.collect()
        })
    }

    /// Get a single member by public key.
    pub fn get_member(&self, public_key: &str) -> Result<Option<MemberRecord>, rusqlite::Error> {
        // Read-only single-row lookup. Read pool. Honors the directory: a member not listed
        // (never chose, or chose unlisted) returns None, and get_member_by_key (api.rs) maps
        // None -> 404. For a name whatever the directory says, `current_name_for_key`.
        self.with_read_conn(|conn| {
            let sql = format!(
                "SELECT m.public_key, m.name, {MEMBER_DIR_ROLE}, m.joined_at, m.last_seen{MEMBER_DIR_JOIN}\
                 WHERE m.public_key = ?1 AND {MEMBER_DIR_VISIBLE}"
            );
            conn.query_row(
                &sql,
                params![public_key],
                |row| Ok(MemberRecord {
                    public_key: row.get(0)?,
                    name: row.get(1)?,
                    role: row.get(2)?,
                    joined_at: row.get(3)?,
                    last_seen: row.get(4)?,
                }),
            ).optional()
        })
    }

    /// Update last_seen timestamp for a member. Presence-hidden members
    /// never get one written at all (what isn't stored can't leak — the
    /// gate is in the SQL so every call site inherits it).
    pub fn update_last_seen(&self, public_key: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE server_members SET last_seen = datetime('now')
                 WHERE public_key = ?1 AND COALESCE(hide_presence, 0) = 0",
                params![public_key],
            )?;
            Ok(())
        })
    }

    /// Get total member count, optionally filtered by search.
    pub fn get_member_count(&self, search: Option<&str>) -> Result<i64, rusqlite::Error> {
        // Read-only COUNT. Read pool. Uses the SAME join + visibility filter as
        // get_members so the total matches the listed rows (no phantom pages).
        self.with_read_conn(|conn| {
            if let Some(q) = search {
                let sql = format!("SELECT COUNT(*){MEMBER_DIR_JOIN}WHERE {MEMBER_DIR_MATCHES} AND {MEMBER_DIR_VISIBLE}");
                let [typed, look] = search_patterns(q);
                conn.query_row(&sql, params![typed, look], |row| row.get(0))
            } else {
                let sql = format!("SELECT COUNT(*){MEMBER_DIR_JOIN}WHERE {MEMBER_DIR_VISIBLE}");
                conn.query_row(&sql, [], |row| row.get(0))
            }
        })
    }

    /// The keys of every member.
    pub fn member_keys(&self) -> Result<Vec<String>, rusqlite::Error> {
        self.with_read_conn(|conn| conn.prepare("SELECT public_key FROM server_members")?.query_map([], |r| r.get(0))?.collect())
    }

    /// How many members this server has, in its directory or not (BUG-241, 2026-11-03). For the
    /// server's own admins (the dashboard's user count; `recent_joins` sees every join too) and
    /// for a proposal's electorate, which a privacy choice must not shrink (since the fix nobody
    /// is in the directory until they choose it, so the directory's count would have left the
    /// electorate at zero, and no proposal could ever reach quorum). The PUBLIC counts
    /// (`/api/members` and its total, `/api/members/count`, `/api/server-info`) stay the
    /// directory's, [`Storage::get_member_count`].
    pub fn member_total(&self) -> Result<i64, rusqlite::Error> {
        self.with_read_conn(|conn| conn.query_row("SELECT COUNT(*) FROM server_members", [], |row| row.get(0)))
    }

    /// Check if a public key is a server member.
    pub fn is_member(&self, public_key: &str) -> bool {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT 1 FROM server_members WHERE public_key = ?1",
                params![public_key],
                |_| Ok(true),
            ).unwrap_or(false)
        })
    }

    /// The row number of `public_key`'s member row, if they are a member (R4-1, 2026-10-11): a
    /// ticket for a members-only Media file keeps this and a short fingerprint of the key, not the
    /// key itself (relay/files_ticket.rs). The row is made once, by `INSERT OR IGNORE`, so its
    /// number lasts as long as the membership.
    pub fn member_row(&self, public_key: &str) -> Option<i64> {
        self.with_conn(|conn| {
            conn.query_row("SELECT rowid FROM server_members WHERE public_key = ?1", params![public_key], |r| r.get(0)).ok()
        })
    }

    /// The key of the member whose row is number `row` ([`Storage::member_row`]), if there is one.
    pub fn member_key_at_row(&self, row: i64) -> Option<String> {
        self.with_conn(|conn| conn.query_row("SELECT public_key FROM server_members WHERE rowid = ?1", params![row], |r| r.get(0)).ok())
    }

    /// The name this key goes by NOW (2026-10-02). `registered_names` keeps every
    /// name the key ever held, so any one of them is, after a rename, usually an
    /// OLD one; the sign-in path once wrote that over the member row and undid the
    /// rename. The member row's name is written by the first sign-in and by a
    /// change (storage/names.rs), so it is the current one. A key with no member row (a bot,
    /// a test client, someone kicked) falls back to the name it registered
    /// most recently.
    ///
    /// The member row's name counts ONLY while that name is still registered
    /// to this key (review, 2026-10-02): the row outlives a revoked device
    /// (`revoke_device` deletes the key's `registered_names` row only), a
    /// released name and the inactive-name cleanup, so trusting it alone let a
    /// revoked laptop sign in nameless and come back as its old owner's name.
    pub fn current_name_for_key(&self, public_key: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_read_conn(|conn| current_name_on(conn, public_key))
    }

    /// Give a member the name they signed in with, when the one on their row is no name of theirs
    /// (none yet, or one released from them). A name they hold stays: only asking changes it
    /// (names.rs `change_name`), so a sign-in that began before a change never undoes it.
    pub fn name_member_without_one(&self, public_key: &str, name: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE server_members SET name = ?1 WHERE public_key = ?2 AND NOT EXISTS (
                     SELECT 1 FROM registered_names r WHERE r.public_key = ?2 AND r.name = server_members.name COLLATE NOCASE)",
                params![name, public_key],
            )?;
            Ok(())
        })
    }

    /// Get listing count for a specific seller (for seller profiles).
    pub fn get_seller_listing_count(&self, seller_key: &str) -> Result<i64, rusqlite::Error> {
        // Read-only COUNT (seller profile view). Read pool.
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM marketplace_listings WHERE seller_key = ?1 AND status = 'active'",
                params![seller_key],
                |row| row.get(0),
            )
        })
    }

    /// Get the N most recently joined members (for admin dashboard).
    ///
    /// Intentionally NOT filtered by the directory opt-out: this feeds the operator's
    /// admin dashboard, which should see every join (the opt-out only hides a member
    /// from the PUBLIC `/api/members` directory, not from the server's own admins).
    pub fn recent_joins(&self, limit: usize) -> Result<Vec<serde_json::Value>, rusqlite::Error> {
        // Read-only: SELECT + query_map + collect (admin dashboard). Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT public_key, name, role, joined_at
                 FROM server_members
                 ORDER BY joined_at DESC
                 LIMIT ?1"
            )?;
            let rows = stmt.query_map(params![limit as i64], |row| {
                let public_key: String = row.get(0)?;
                let name: Option<String> = row.get(1)?;
                let role: String = row.get(2)?;
                let joined_at: String = row.get(3)?;
                Ok(serde_json::json!({
                    "public_key": public_key,
                    "name": name,
                    "role": role,
                    "joined_at": joined_at,
                }))
            })?;
            rows.collect()
        })
    }
}

/// The write behind `join_server`, on a connection the caller already holds, so
/// storage/erased_accounts.rs `join_server_unless_erased` can check and write in one step.
/// True when a member row was made (false: already a member).
pub(super) fn join_server_on(conn: &rusqlite::Connection, public_key: &str, name: &str) -> Result<bool, rusqlite::Error> {
    // did_fp is written here so a DID resolves the moment someone
    // joins, without waiting for them to publish a signed object. It is
    // hex of BLAKE3(pubkey)[..16], exactly what did:hum: encodes.
    let fp_hex = hex::decode(public_key)
        .ok()
        .map(|pk| humanity_protocol::did::fingerprint_to_hex(&humanity_protocol::did::fingerprint_of(&pk)));
    let changed = conn.execute(
        "INSERT OR IGNORE INTO server_members (public_key, name, role, joined_at, last_seen, hide_presence, did_fp)
         VALUES (?1, ?2, 'member', datetime('now'), NULL, 1, ?3)",
        params![public_key, name, fp_hex],
    )?;
    Ok(changed > 0)
}

#[cfg(test)]
mod directory_optout_tests {
    //! The public member directory (audit 2026-06-12, made opt-in by BUG-241 on 2026-11-03):
    //! only a member whose profile privacy says `directory:"listed"` is in /api/members, its
    //! count, and the single-member lookup; everyone else is left out.
    //! Also proves json_extract is available in this build (first storage use).
    use super::*;

    fn test_storage() -> Storage {
        Storage::open_temp("members")
    }

    /// ONLY THE WORD "listed" LISTS A MEMBER (BUG-241, 2026-11-03): a member is in the public
    /// directory (`/api/members`, its count and search, and the lookup by key) only when their
    /// profile's privacy map says `"directory": "listed"`. No profile at all (they joined and
    /// never chose), a map without the key (a profile saved before the fix, when choosing listed
    /// took the key out), "unlisted", and any other word are all left out. Every member is still
    /// a member: `member_total` counts them all, for the admins and the electorate.
    ///
    /// Seen red 2026-11-03 against the old fragment (no key listed): "alice (joined, no profile)
    /// is not listed" failed.
    #[test]
    fn only_the_word_listed_lists_a_member() {
        let db = test_storage();
        for (key, name) in [("KEY_ALICE", "alice"), ("KEY_BOB", "bob"), ("KEY_CAROL", "carol"), ("KEY_DAVE", "dave"), ("KEY_ERIN", "erin")] {
            db.register_name(name, key).unwrap();
            db.join_server(key, name).unwrap(); // alice: joined, no profile row at all
        }
        db.save_profile_extended("bob", "", "{}", "", "", "", "", "", "{\"directory\":\"unlisted\"}", None, None).unwrap();
        db.save_profile_extended("carol", "", "{}", "", "", "", "", "", "{\"location\":\"private\"}", None, None).unwrap();
        db.save_profile_extended("dave", "", "{}", "", "", "", "", "", "{\"directory\":\"listed\",\"location\":\"private\"}", None, None).unwrap();
        db.save_profile_extended("erin", "", "{}", "", "", "", "", "", "{\"directory\":\"Listed\"}", None, None).unwrap();

        let names: Vec<String> = db.get_members(100, 0, None).unwrap().iter().filter_map(|m| m.name.clone()).collect();
        assert!(!names.contains(&"alice".to_string()), "alice (joined, no profile) is not listed");
        assert!(!names.contains(&"bob".to_string()), "bob chose unlisted");
        assert!(!names.contains(&"carol".to_string()), "carol (a privacy map without the word) is not listed");
        assert!(!names.contains(&"erin".to_string()), "erin (another spelling) is not listed");
        assert_eq!(names, vec!["dave".to_string()], "only dave, who chose listed");
        assert_eq!(db.get_member_count(None).unwrap(), 1, "the count matches the listed rows");
        assert!(db.get_member("KEY_ALICE").unwrap().is_none(), "never chose -> None (api maps to 404)");
        assert!(db.get_member("KEY_BOB").unwrap().is_none(), "unlisted -> None");
        assert!(db.get_member("KEY_DAVE").unwrap().is_some(), "listed -> Some");

        // The search path holds the same rule (no surfacing someone who did not choose it).
        assert!(db.get_members(100, 0, Some("alice")).unwrap().is_empty(), "search leaves out who never chose");
        assert_eq!(db.get_member_count(Some("alice")).unwrap(), 0, "and its count");
        assert_eq!(db.get_members(100, 0, Some("dav")).unwrap().len(), 1, "search finds who chose");

        // Every member is still one: the admins' count and the electorate's.
        assert_eq!(db.member_total().unwrap(), 5, "member_total counts every member, listed or not");
        // The SQL's word is the protocol's, the one both apps write.
        assert!(
            MEMBER_DIR_VISIBLE.contains(&format!("= '{}'", humanity_protocol::profile_copy::DIRECTORY_LISTED)),
            "the directory query lists by profile_copy::DIRECTORY_LISTED: {MEMBER_DIR_VISIBLE}"
        );
    }

    /// THE DIRECTORY SHOWS A PROFILE ONLY UNDER THE KEY THE NAME IS REGISTERED TO (2026-11-29, the
    /// second critic's review): a member row outlives a released name and a revoked device. Dave
    /// listed himself, then his name was released and Eve took it and listed herself: the directory
    /// lists Eve once, under her key, and the lookup by Dave's key finds nothing (the API's 404),
    /// rather than Eve's bio and location as his. A revoked device's row the same.
    ///
    /// Seen red 2026-11-29 with the join by name alone: "the former holder's key is not listed
    /// under the new holder's profile" failed (left ["KEY_DAVE", "KEY_EVE"]).
    #[test]
    fn a_former_holders_member_row_shows_nobodys_profile() {
        let db = test_storage();
        let listed = "{\"directory\":\"listed\"}";
        db.register_name("dave", "KEY_DAVE").unwrap();
        db.join_server("KEY_DAVE", "dave").unwrap();
        db.save_profile_extended("dave", "dave's", "{}", "", "", "", "", "", listed, None, None).unwrap();
        db.release_name("dave").unwrap();
        db.register_name("dave", "KEY_EVE").unwrap();
        db.join_server("KEY_EVE", "dave").unwrap();
        db.save_profile_extended("dave", "eve's", "{}", "", "", "", "Lisbon", "", listed, None, None).unwrap();
        let keys: Vec<String> = db.get_members(100, 0, None).unwrap().into_iter().map(|m| m.public_key).collect();
        assert_eq!(keys, vec!["KEY_EVE".to_string()], "the former holder's key is not listed under the new holder's profile");
        assert_eq!(db.get_member_count(None).unwrap(), 1, "and the count agrees");
        assert!(db.get_member("KEY_DAVE").unwrap().is_none(), "the lookup by the former key finds nothing");
        assert!(db.get_member("KEY_EVE").unwrap().is_some());

        db.register_name("dave", "KEY_EVE_PHONE").unwrap();
        db.join_server("KEY_EVE_PHONE", "dave").unwrap();
        db.revoke_device("KEY_EVE", "dave", "KEY_EVE_P").unwrap();
        assert!(db.get_member("KEY_EVE_PHONE").unwrap().is_none(), "nor by a revoked device's key");
    }

    /// THE DIRECTORY'S ROLES ARE THE ROLES THE RELAY ENFORCES, AND ITS STAFF ARE THE LISTED ADMINS
    /// AND MODERATORS (2026-12-19, the People page's "Who looks after this server"). Ann is made an
    /// admin and Ben a moderator through `set_role`, as /admin and /mod do; Cat is a member; Dan is a
    /// moderator who stayed out of the directory. The directory names Ann's and Ben's real roles,
    /// and the staff list is Ann then Ben, with Dan left out as the directory leaves him out.
    ///
    /// Seen red 2026-12-19 with the directory reading the member row's own role (`m.role`, written
    /// once as 'member' at joining): "Ann's role is the one set_role gave her: left: Some("member"),
    /// right: Some("admin")".
    #[test]
    fn the_directory_names_real_roles_and_lists_the_listed_staff() {
        let db = test_storage();
        let listed = "{\"directory\":\"listed\"}";
        for (key, name, privacy) in [("KEY_ANN", "ann", listed), ("KEY_BEN", "ben", listed), ("KEY_CAT", "cat", listed), ("KEY_DAN", "dan", "{}")] {
            db.register_name(name, key).unwrap();
            db.join_server(key, name).unwrap();
            db.save_profile_extended(name, "", "{}", "", "", "", "", "", privacy, None, None).unwrap();
        }
        db.set_role("KEY_ANN", "admin").unwrap();
        db.set_role("KEY_BEN", "mod").unwrap();
        db.set_role("KEY_DAN", "mod").unwrap();

        let role_of = |key: &str| db.get_members(100, 0, None).unwrap().into_iter().find(|m| m.public_key == key).map(|m| m.role);
        assert_eq!(role_of("KEY_ANN").as_deref(), Some("admin"), "Ann's role is the one set_role gave her");
        assert_eq!(role_of("KEY_BEN").as_deref(), Some("mod"), "Ben's role is the one set_role gave him");
        assert_eq!(role_of("KEY_CAT").as_deref(), Some("member"), "Cat, with no role set, is a member");
        assert_eq!(db.get_member("KEY_ANN").unwrap().map(|m| m.role).as_deref(), Some("admin"), "the lookup by key says the same");
        assert_eq!(
            db.get_members(100, 0, Some("an")).unwrap().into_iter().find(|m| m.public_key == "KEY_ANN").map(|m| m.role).as_deref(),
            Some("admin"),
            "and the search"
        );

        let staff: Vec<String> = db.get_listed_staff(50).unwrap().into_iter().filter_map(|m| m.name).collect();
        assert_eq!(staff, vec!["ann".to_string(), "ben".to_string()], "the listed admins first, then the listed moderators; Dan stayed out");
        assert_eq!(db.get_listed_staff(1).unwrap().len(), 1, "at most the limit");
    }

    /// Presence privacy (2026-08-23): new members join hidden with no
    /// last_seen; the gate keeps last_seen NULL until presence is made
    /// visible; hiding again scrubs it.
    #[test]
    fn presence_privacy_defaults_and_last_seen_gate() {
        let db = test_storage();
        db.register_name("Newbie", "newbie_key").unwrap();
        assert!(db.join_server("newbie_key", "Newbie").unwrap());
        // Fail-private default for NEW members.
        assert!(db.presence_hidden("newbie_key"), "new members start hidden");
        assert!(db.hidden_presence_keys().contains("newbie_key"));
        // While hidden, last_seen never gets written.
        db.update_last_seen("newbie_key").unwrap();
        let ls = db.with_read_conn(|c| {
            c.query_row("SELECT last_seen FROM server_members WHERE public_key = 'newbie_key'", [], |r| r.get::<_, Option<String>>(0))
        }).unwrap();
        assert!(ls.is_none(), "hidden member must have NULL last_seen");
        // Choosing a visible tier turns presence on and stamps last_seen.
        db.set_hide_presence("newbie_key", false).unwrap();
        assert!(!db.presence_hidden("newbie_key"));
        db.update_last_seen("newbie_key").unwrap();
        let ls2 = db.with_read_conn(|c| {
            c.query_row("SELECT last_seen FROM server_members WHERE public_key = 'newbie_key'", [], |r| r.get::<_, Option<String>>(0))
        }).unwrap();
        assert!(ls2.is_some(), "visible member gets a last_seen");
        // Hiding again SCRUBS the stored last_seen (retain nothing exposed).
        db.set_hide_presence("newbie_key", true).unwrap();
        let ls3 = db.with_read_conn(|c| {
            c.query_row("SELECT last_seen FROM server_members WHERE public_key = 'newbie_key'", [], |r| r.get::<_, Option<String>>(0))
        }).unwrap();
        assert!(ls3.is_none(), "hiding scrubs last_seen");
    }
}
