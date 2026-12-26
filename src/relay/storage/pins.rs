//! Server storage for pinned messages (pin, unpin by position, list a channel's pins) and
//! neighbours: message search, delete by row id, user status text, a channel's last message.
use super::Storage;
use super::PinnedMessageRecord;
use rusqlite::params;

impl Storage {
    // ── Pin methods ──

    /// Pin a message. Returns true if pinned, false if already pinned.
    pub fn pin_message(
        &self,
        channel: &str,
        from_key: &str,
        from_name: &str,
        content: &str,
        original_timestamp: u64,
        pinned_by: &str,
    ) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            let rows = conn.execute(
                "INSERT OR IGNORE INTO pinned_messages (channel, from_key, from_name, content, original_timestamp, pinned_by, pinned_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![channel, from_key, from_name, content, original_timestamp as i64, pinned_by, now as i64],
            )?;
            Ok(rows > 0)
        })
    }

    /// Unpin a message by its 1-based index in the channel's pin list (ordered by pinned_at).
    /// Returns true if removed.
    pub fn unpin_message(&self, channel: &str, index: usize) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            // Get all pins for the channel ordered by pinned_at ASC.
            let mut stmt = conn.prepare(
                "SELECT id FROM pinned_messages WHERE channel = ?1 ORDER BY pinned_at ASC"
            )?;
            let ids: Vec<i64> = stmt.query_map(params![channel], |row| row.get(0))?
                .filter_map(|r| r.ok())
                .collect();

            if index == 0 || index > ids.len() {
                return Ok(false);
            }

            let target_id = ids[index - 1];
            let rows = conn.execute("DELETE FROM pinned_messages WHERE id = ?1", params![target_id])?;
            Ok(rows > 0)
        })
    }

    /// Get all pinned messages for a channel, ordered by pinned_at ASC.
    pub fn get_pinned_messages(&self, channel: &str) -> Result<Vec<PinnedMessageRecord>, rusqlite::Error> {
        // Read-only: SELECT + query_map. Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT channel, from_key, from_name, content, original_timestamp, pinned_by, pinned_at
                 FROM pinned_messages
                 WHERE channel = ?1
                 ORDER BY pinned_at ASC"
            )?;
            let records = stmt.query_map(params![channel], |row| {
                Ok(PinnedMessageRecord {
                    channel: row.get(0)?,
                    from_key: row.get(1)?,
                    from_name: row.get(2)?,
                    content: row.get(3)?,
                    original_timestamp: row.get::<_, i64>(4)? as u64,
                    pinned_by: row.get(5)?,
                    pinned_at: row.get::<_, i64>(6)? as u64,
                })
            })?.filter_map(|r| r.ok()).collect();
            Ok(records)
        })
    }

    /// Search messages by content, optionally filtered by channel.
    pub fn search_messages(&self, query: &str, channel: Option<&str>, limit: usize) -> Result<Vec<(i64, String, crate::relay::relay::RelayMessage)>, rusqlite::Error> {
        // Read-only: SELECT + query_map (both branches). Read pool.
        self.with_read_conn(|conn| {
            let limit = limit.min(50);
            if let Some(ch) = channel {
                let mut stmt = conn.prepare(
                    "SELECT id, channel_id, raw_json FROM messages
                     WHERE msg_type = 'chat' AND content LIKE '%' || ?1 || '%' AND channel_id = ?2
                     ORDER BY timestamp DESC LIMIT ?3"
                )?;
                let results = stmt.query_map(params![query, ch, limit], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
                })?.filter_map(|r| r.ok())
                .filter_map(|(id, ch, raw)| {
                    serde_json::from_str::<crate::relay::relay::RelayMessage>(&raw).ok().map(|msg| (id, ch, msg))
                })
                .collect();
                Ok(results)
            } else {
                let mut stmt = conn.prepare(
                    "SELECT id, channel_id, raw_json FROM messages
                     WHERE msg_type = 'chat' AND content LIKE '%' || ?1 || '%'
                     ORDER BY timestamp DESC LIMIT ?2"
                )?;
                let results = stmt.query_map(params![query, limit], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
                })?.filter_map(|r| r.ok())
                .filter_map(|(id, ch, raw)| {
                    serde_json::from_str::<crate::relay::relay::RelayMessage>(&raw).ok().map(|msg| (id, ch, msg))
                })
                .collect();
                Ok(results)
            }
        })
    }

    /// Search messages with full filtering: query, channel, from (sender name), limit.
    /// Supports native FTS5 syntax (boolean AND/OR/NOT, "phrases", prefix*).
    /// Public channels only — DMs live in the sealed dm_mailbox (opaque
    /// ciphertext, no sender) and are searched client-side.
    pub fn search_messages_full(&self, query: &str, channel: Option<&str>, from_name: Option<&str>, limit: usize, _requester_key: &str) -> Result<Vec<(i64, String, crate::relay::relay::RelayMessage)>, rusqlite::Error> {
        // Read-only: FTS5 MATCH (with LIKE fallback). No writes anywhere in
        // the closure. Read pool.
        self.with_read_conn(|conn| {
            let limit = limit.min(100);

            // Build FTS5 query: support native syntax (boolean AND/OR/NOT, "phrases",
            // prefix*, column:filters) while folding channel/from_name into the MATCH
            // expression when possible for maximum index efficiency.
            let fts_query = {
                let mut parts: Vec<String> = Vec::new();
                // User's text query — pass through to FTS5 as-is for full syntax support.
                // Wrap in braces to keep operator precedence correct with ANDed filters.
                parts.push(format!("content : ({})", query));
                if let Some(ch) = channel {
                    // Channel filter via FTS5 column filter — uses the index, not a table scan.
                    let escaped_ch = ch.replace('"', "\"\"");
                    parts.push(format!("channel_id : \"{}\"", escaped_ch));
                }
                if let Some(fname) = from_name {
                    let escaped_fn = fname.replace('"', "\"\"");
                    parts.push(format!("from_name : \"{}\"", escaped_fn));
                }
                parts.join(" AND ")
            };

            // Try FTS5 first (fast full-text index). Falls back to LIKE if unavailable.
            let results: Vec<(i64, String, crate::relay::relay::RelayMessage)> = {
                let fts_sql =
                    "SELECT m.id, m.channel_id, m.raw_json \
                     FROM messages_fts \
                     JOIN messages m ON messages_fts.rowid = m.id \
                     WHERE messages_fts MATCH ?1 AND m.msg_type = 'chat' \
                     ORDER BY messages_fts.rank \
                     LIMIT ?2";

                match conn.prepare(fts_sql).and_then(|mut s| {
                    s.query_map(rusqlite::params![fts_query, limit as i64], |row| {
                        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
                    }).map(|rows| {
                        rows.filter_map(|r| r.ok())
                            .filter_map(|(id, ch, raw)| {
                                serde_json::from_str::<crate::relay::relay::RelayMessage>(&raw)
                                    .ok().map(|msg| (id, ch, msg))
                            })
                            .collect::<Vec<_>>()
                    })
                }) {
                    Ok(v) => v,
                    // FTS5 unavailable or query syntax error — fall back to LIKE
                    Err(_) => {
                        let escaped = query.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
                        let mut sql = String::from(
                            "SELECT id, channel_id, raw_json FROM messages \
                             WHERE msg_type = 'chat' AND content LIKE '%' || ?1 || '%' ESCAPE '\\'"
                        );
                        let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(escaped.clone())];
                        let mut pidx = 2u32;
                        if let Some(ch) = channel {
                            sql.push_str(&format!(" AND channel_id = ?{pidx}"));
                            params.push(Box::new(ch.to_string()));
                            pidx += 1;
                        }
                        if let Some(fname) = from_name {
                            let ef = fname.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
                            sql.push_str(&format!(" AND from_name LIKE '%' || ?{pidx} || '%' ESCAPE '\\'"));
                            params.push(Box::new(ef));
                            pidx += 1;
                        }
                        sql.push_str(&format!(" ORDER BY timestamp DESC LIMIT ?{pidx}"));
                        params.push(Box::new(limit as i64));
                        let refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
                        conn.prepare(&sql)?.query_map(refs.as_slice(), |row| {
                            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
                        })?.filter_map(|r| r.ok())
                        .filter_map(|(id, ch, raw)| {
                            serde_json::from_str::<crate::relay::relay::RelayMessage>(&raw)
                                .ok().map(|msg| (id, ch, msg))
                        })
                        .collect()
                    }
                }
            };

            // DMs are NOT searchable server-side (sealed-sender cutover,
            // 2026-08-23): the dm_mailbox holds only opaque ciphertext with
            // no sender, so a content LIKE would match nothing meaningful.
            // DM search is a client-side concern over the local history store.

            Ok(results)
        })
    }

    /// Delete a message by its database row ID. Returns the from_key if found.
    /// If admin_key is Some, allows deleting anyone's message; otherwise only from_key must match.
    pub fn delete_message_by_id(&self, msg_id: i64, requester_key: &str, is_admin: bool) -> Result<Option<(String, String)>, rusqlite::Error> {
        self.with_conn(|conn| {
            // Look up the message.
            let result = conn.query_row(
                "SELECT from_key, channel_id FROM messages WHERE id = ?1",
                params![msg_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            );
            match result {
                Ok((from_key, channel_id)) => {
                    if from_key == requester_key || is_admin {
                        conn.execute("DELETE FROM messages WHERE id = ?1", params![msg_id])?;
                        Ok(Some((from_key, channel_id)))
                    } else {
                        Ok(None) // Not authorized
                    }
                }
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(e),
            }
        })
    }

    /// Save user status (online/away/busy/dnd) and status text.
    pub fn save_user_status(&self, name: &str, status: &str, status_text: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS user_status (
                    name TEXT PRIMARY KEY COLLATE NOCASE,
                    status TEXT NOT NULL DEFAULT 'online',
                    status_text TEXT NOT NULL DEFAULT ''
                );"
            )?;
            conn.execute(
                "INSERT INTO user_status (name, status, status_text) VALUES (?1, ?2, ?3)
                 ON CONFLICT(name) DO UPDATE SET status = ?2, status_text = ?3",
                params![name, status, status_text],
            )?;
            Ok(())
        })
    }

    /// Load user status. Returns (status, status_text) or None.
    pub fn load_user_status(&self, name: &str) -> Result<Option<(String, String)>, rusqlite::Error> {
        // Read-only single-row lookup. The user_status table is created in
        // Storage::open migrations, so the read-only pooled connection sees it;
        // the closure also folds any error to Ok(None) by existing design. Read pool.
        self.with_read_conn(|conn| {
            // Table might not exist yet.
            match conn.query_row(
                "SELECT status, status_text FROM user_status WHERE name = ?1 COLLATE NOCASE",
                params![name],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            ) {
                Ok(result) => Ok(Some(result)),
                Err(_) => Ok(None),
            }
        })
    }

    /// Clear status text on disconnect (but keep status preference).
    pub fn clear_user_status_text(&self, name: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            let _ = conn.execute(
                "UPDATE user_status SET status_text = '' WHERE name = ?1 COLLATE NOCASE",
                params![name],
            );
            Ok(())
        })
    }

    /// Get the last chat message in a channel (for /pin command).
    pub fn get_last_message_in_channel(&self, channel: &str) -> Result<Option<(String, String, String, u64)>, rusqlite::Error> {
        // Read-only single-row lookup (/pin command). Read pool.
        self.with_read_conn(|conn| {
            match conn.query_row(
                "SELECT from_key, from_name, content, timestamp FROM messages
                 WHERE channel_id = ?1 AND msg_type = 'chat'
                 ORDER BY id DESC LIMIT 1",
                params![channel],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1).unwrap_or_default(),
                    row.get::<_, String>(2).unwrap_or_default(),
                    row.get::<_, i64>(3)? as u64,
                )),
            ) {
                Ok(record) => Ok(Some(record)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(e),
            }
        })
    }

    /// Get the timestamp of a user's last message in a specific channel.
    pub fn get_last_user_message_timestamp(&self, from_key: &str, channel_id: &str) -> Result<Option<u64>, rusqlite::Error> {
        // Read-only single-row lookup (per-user rate/slow-mode check). Read pool.
        self.with_read_conn(|conn| {
            match conn.query_row(
                "SELECT timestamp FROM messages WHERE from_key = ?1 AND channel_id = ?2 AND msg_type = 'chat' ORDER BY id DESC LIMIT 1",
                params![from_key, channel_id],
                |row| row.get::<_, i64>(0),
            ) {
                Ok(ts) => Ok(Some(ts as u64)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(e),
            }
        })
    }

    /// Everyone registered here, by name: each name's keys, the first registered first, and the highest
    /// role among them (handlers/member_list.rs, `/users`).
    pub fn members_with_keys(&self) -> Result<Vec<(String, Vec<String>, String)>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let sql = format!("{NAMED_KEYS} WHERE {} ORDER BY rn.name COLLATE NOCASE, rn.registered_at ASC", super::names::CURRENT_ONLY);
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.filter_map(|r| r.ok());
            Ok(by_name(rows))
        })
    }

    /// [`Self::members_with_keys`] for whoever goes by `name` (in any capitals), read for them alone.
    pub fn member_with_keys(&self, name: &str) -> Result<Option<(String, Vec<String>, String)>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let held = super::names::as_held(conn, name)?;
            let sql = format!("{NAMED_KEYS} WHERE rn.name = ?1 COLLATE NOCASE AND {} ORDER BY rn.registered_at ASC", super::names::CURRENT_ONLY);
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![held], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.filter_map(|r| r.ok());
            Ok(by_name(rows).pop())
        })
    }

    /// Everybody who has powers here, the owner first, then admins, then moderators, each by name: a person's
    /// devices as one entry, as in [`Self::members_with_keys`]. A key with powers that nobody goes by the name of
    /// any more is in it too, with an empty name: it can still do everything its role may.
    pub fn with_powers(&self) -> Result<Vec<(String, Vec<String>, String)>, rusqlite::Error> {
        let rows: Vec<(String, String, String)> = self.with_read_conn(|conn| {
            let sql = format!(
                "SELECT COALESCE((SELECT rn.name FROM registered_names rn WHERE rn.public_key = ur.public_key AND {} ORDER BY rn.registered_at ASC LIMIT 1), '') AS name,
                        ur.public_key, ur.role
                 FROM user_roles ur WHERE ur.role IN ('owner', 'admin', 'mod', 'moderator') ORDER BY name COLLATE NOCASE, ur.public_key",
                super::names::CURRENT_ONLY
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect()
        })?;
        let (nameless, named): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(name, ..)| name.trim().is_empty());
        let mut out = by_name(named.into_iter());
        out.extend(nameless.into_iter().map(|(_, key, role)| (String::new(), vec![key], role)));
        out.sort_by_key(|(name, _, role)| (["owner", "admin", "mod", "moderator"].iter().position(|r| r == role).map(|at| at.min(2)), name.is_empty()));
        Ok(out)
    }
}

/// Each registered key with its name and its role.
const NAMED_KEYS: &str = "SELECT rn.name, rn.public_key, COALESCE(ur.role, '') FROM registered_names rn LEFT JOIN user_roles ur ON rn.public_key = ur.public_key";

/// Rows of (name, key, role), a name's rows after one another, as one entry a name: spelled as in its
/// first row, with every key and the highest role.
fn by_name(rows: impl Iterator<Item = (String, String, String)>) -> Vec<(String, Vec<String>, String)> {
    // The owner ranks first (the owner's linked devices are admins), and both spellings of moderator count. A
    // role the owner made up themselves is one to show; having none, or being muted, is not.
    let rank = |r: &str| match r {
        "owner" => 6,
        "admin" => 5,
        "mod" | "moderator" => 4,
        "" | "member" | "user" | "unverified" | "muted" => 0,
        "verified" => 1,
        "donor" => 3,
        _ => 2,
    };
    let mut out: Vec<(String, Vec<String>, String)> = Vec::new();
    for (name, key, role) in rows {
        match out.last_mut().filter(|(last, ..)| last.to_lowercase() == name.to_lowercase()) {
            Some((_, keys, highest)) => {
                keys.push(key);
                if rank(&role) > rank(highest) {
                    *highest = role;
                }
            }
            None => out.push((name, vec![key], if rank(&role) > 0 { role } else { String::new() })),
        }
    }
    out
}
