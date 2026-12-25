//! Server storage for chat channels and what grew beside them: channels, their messages and
//! reply threads, registered names and device keys, roles, bans, mutes, wipes, expiry, counts.
//! A mute is its own table (`muted_members`), independent of the person's role.
use super::Storage;
use humanity_protocol::chat_access::{PostLevel, ReadLevel};
use rusqlite::params;

/// The (author, words) of each message `select` reads, taken just before those messages are
/// deleted, so the chat files only they linked can go with them (BUG-256). Each `select` reads only
/// the messages that link an upload at all (`instr(content, '/uploads/') > 0`), so a clear of a
/// whole server does not load every message's words under the writer lock. Both columns are
/// nullable and a System message (an admin's /lockdown) has no author: read as Option, a missing
/// one as empty, which owns no file. Reading NULL as text failed the whole sweep, for ever.
fn departing<P: rusqlite::Params>(conn: &rusqlite::Connection, select: &str, p: P) -> Result<Vec<(String, String)>, rusqlite::Error> {
    let mut stmt = conn.prepare(select)?;
    let rows = stmt.query_map(p, |r| {
        Ok((r.get::<_, Option<String>>(0)?.unwrap_or_default(), r.get::<_, Option<String>>(1)?.unwrap_or_default()))
    })?;
    rows.collect()
}

/// One banned user. Serialized over the WS protocol as part of
/// `banned_list` so the server-settings admin panel can list bans
/// and offer a per-row Unban.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BannedUser {
    pub public_key: String,
    /// Display name captured at ban time (the user's registered_names
    /// rows are deleted by the kick path, so this is the only record).
    pub name: String,
    /// Unix ms when the ban was applied.
    pub banned_at: i64,
}

/// One muted user. Serialized over the WS protocol as part of
/// `muted_list` so the moderator "Muted users" panel can list mutes
/// and offer a per-row Unmute. Structurally identical to BannedUser but
/// kept distinct so the `muted_at` field name reads correctly and the
/// two features can diverge later (e.g. timed mutes).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MutedUser {
    pub public_key: String,
    /// Display name captured at mute time.
    pub name: String,
    /// Unix ms when the mute was applied.
    pub muted_at: i64,
}

/// Which page of a channel's posts [`Storage::load_channel_page`] reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// The newest posts: a channel opened.
    Newest,
    /// The posts after this row id, from the oldest on: polling for new posts.
    After(i64),
    /// The newest posts by time before this time (Unix ms), a page's `older`: scrolling back
    /// (BUG-552; by time since BUG-580).
    Before(i64),
}

/// The most posts of one millisecond a page takes beyond its `limit` so as not to end inside that
/// millisecond ([`Storage::load_channel_page`]). Posts share a millisecond by chance, a few at a
/// time; past this many (only a linked server sending thousands of lines stamped alike could do
/// it), the rest of that millisecond are not read back.
pub const SAME_TIME_MAX: i64 = 1_000;

/// One page of a channel's posts ([`Storage::load_channel_page`]).
#[derive(Debug, Clone)]
pub struct ChannelPage {
    /// The posts, oldest first.
    pub messages: Vec<crate::relay::relay::RelayMessage>,
    /// The `after` of the next poll: for a newest page the channel's newest row id, for a poll or
    /// an older page the newest row id in it, or the `after` asked when a poll brings nothing (0
    /// for an empty older page).
    pub cursor: i64,
    /// For a newest or an older page: the time (Unix ms) to read before for the page before this
    /// one, 0 when nothing older may be read. None for a poll.
    pub older: Option<i64>,
}

/// Move channel `old` and everything filed under it to `new`, on a connection whose transaction
/// the caller holds: the channel's row (its read and post levels, its `anyone_since` stamp, its
/// Federated tick and its place in the list go with it), its lines, replies and lines from linked
/// servers, the reactions and the pins. Each line's stored copy (`raw_json`, which the history is
/// served from) names its channel too and is rewritten with it: left as it was, the apps would
/// file the whole history under a channel that no longer exists and show none of it (found
/// 2026-11-02 renaming #general to #global; `/channel-edit`'s rename had the same gap). The search
/// index follows through its triggers. False when there is no channel `old`.
pub(super) fn move_channel_on(conn: &rusqlite::Connection, old: &str, new: &str) -> Result<bool, rusqlite::Error> {
    if conn.execute("UPDATE channels SET id = ?1, name = ?1 WHERE id = ?2", params![new, old])? == 0 {
        return Ok(false);
    }
    conn.execute(
        "UPDATE messages SET channel_id = ?1,
             raw_json = CASE WHEN json_valid(raw_json) AND json_extract(raw_json, '$.channel') = ?2
                             THEN json_set(raw_json, '$.channel', ?1) ELSE raw_json END
         WHERE channel_id = ?2",
        params![new, old],
    )?;
    conn.execute("UPDATE reactions SET channel = ?1 WHERE channel = ?2", params![new, old])?;
    conn.execute("UPDATE pinned_messages SET channel = ?1 WHERE channel = ?2", params![new, old])?;
    Ok(true)
}

/// Set the `message_id` field on a Chat message so clients can correlate `message_deleted` events.
fn inject_message_id(msg: crate::relay::relay::RelayMessage, id: i64) -> crate::relay::relay::RelayMessage {
    if let crate::relay::relay::RelayMessage::Chat { from, from_name, content, timestamp, signature, channel, reply_to, thread_count, .. } = msg {
        crate::relay::relay::RelayMessage::Chat { from, from_name, content, timestamp, signature, channel, reply_to, thread_count, message_id: Some(id) }
    } else {
        msg
    }
}


/// The fewest characters of a device's key `revoke_device` takes (the words say "the first 6 or
/// more characters").
pub const REVOKE_PREFIX_MIN: usize = 6;

/// How long the keys a released name was taken from cannot register it again (`release_name`):
/// a day, in milliseconds.
pub const RELEASE_HOLD_MS: i64 = 24 * 60 * 60 * 1000;

/// What `revoke_device` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Revoked {
    /// These keys were taken off the name (none matched: empty).
    Keys(Vec<String>),
    /// The name is not registered to the caller: nothing changed.
    NotHolder,
    /// Fewer than [`REVOKE_PREFIX_MIN`] characters: nothing changed.
    PrefixTooShort,
}

impl Storage {
    // ── Channel methods ──

    /// Create a channel that reads at Members (the safe default, docs/design/chat-access.md) and
    /// posts at `post`. Returns true if created, false if it already exists.
    pub fn create_channel(&self, id: &str, name: &str, description: Option<&str>, created_by: &str, post: PostLevel) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            let rows = conn.execute(
                "INSERT OR IGNORE INTO channels (id, name, description, created_by, created_at, read_level, post_level) VALUES (?1, ?2, ?3, ?4, ?5, 'members', ?6)",
                params![id, name, description, created_by, now, post.as_str()],
            )?;
            Ok(rows > 0)
        })
    }

    /// A channel's read and post levels and when it last opened to Anyone (ms; 0 when never),
    /// or None when there is no such channel. Asked for every line sent to every socket
    /// (relay/chat_access.rs), so it is one primary-key read on the read pool.
    pub fn channel_access(&self, id: &str) -> Option<(ReadLevel, PostLevel, i64)> {
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT read_level, post_level, anyone_since FROM channels WHERE id = ?1",
                params![id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?)),
            )
        })
        .ok()
        .map(|(r, p, since)| (ReadLevel::from_stored(&r), PostLevel::from_stored(&p), since))
    }

    /// Set a channel's read and post levels (the post level normalized: nobody posts where they
    /// cannot read). Opening it to Anyone from another level stamps `anyone_since` now, so a
    /// visitor sees only what is posted from here on (design section 4.1); staying at Anyone
    /// keeps the stamp it has. Returns false when there is no such channel.
    pub fn set_channel_access(&self, id: &str, read: ReadLevel, post: PostLevel) -> Result<bool, rusqlite::Error> {
        let post = humanity_protocol::chat_access::normalized_post(read, post);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        self.with_conn(|conn| {
            let rows = conn.execute(
                "UPDATE channels SET
                     anyone_since = CASE WHEN ?2 = 'anyone' AND read_level <> 'anyone' THEN ?4 ELSE anyone_since END,
                     read_level = ?2, post_level = ?3
                 WHERE id = ?1",
                params![id, read.as_str(), post.as_str(), now],
            )?;
            Ok(rows > 0)
        })
    }

    /// A channel's own longest line, in characters, or 0 when it has none (each poster's role limit
    /// applies) or there is no such channel (GitHub #85, 2026-12-21). Asked for every line posted
    /// (handlers/chat_gate.rs), so it is one primary-key read on the read pool.
    pub fn channel_max_chars(&self, id: &str) -> u32 {
        self.with_read_conn(|conn| conn.query_row("SELECT max_chars FROM channels WHERE id = ?1", params![id], |row| row.get::<_, i64>(0)))
            .ok()
            .map_or(0, |n| n.clamp(0, humanity_protocol::chat_access::CHANNEL_LINE_CEILING as i64) as u32)
    }

    /// Set a channel's own longest line (0: none, each poster's role limit), kept at most
    /// `CHANNEL_LINE_CEILING`. Returns false when there is no such channel.
    pub fn set_channel_max_chars(&self, id: &str, max_chars: u32) -> Result<bool, rusqlite::Error> {
        let n = (max_chars as usize).min(humanity_protocol::chat_access::CHANNEL_LINE_CEILING) as i64;
        self.with_conn(|conn| Ok(conn.execute("UPDATE channels SET max_chars = ?1 WHERE id = ?2", params![n, id])? > 0))
    }

    /// The text pinned at the top of a channel (2026-12-24, docs/design/chat-channels.md section 8);
    /// empty when it has none or there is no such channel. Not a pinned message: those are lines
    /// people wrote, kept in `pinned_messages`.
    pub fn channel_pinned_text(&self, id: &str) -> String {
        self.with_read_conn(|conn| conn.query_row("SELECT pinned_text FROM channels WHERE id = ?1", params![id], |row| row.get::<_, String>(0))).unwrap_or_default()
    }

    /// Set the text pinned at the top of a channel (empty: none), trimmed and kept at most
    /// `PINNED_TEXT_CEILING` characters. Returns false when there is no such channel.
    pub fn set_channel_pinned_text(&self, id: &str, text: &str) -> Result<bool, rusqlite::Error> {
        let text: String = text.trim().chars().take(humanity_protocol::chat_access::PINNED_TEXT_CEILING).collect();
        self.with_conn(|conn| Ok(conn.execute("UPDATE channels SET pinned_text = ?1 WHERE id = ?2", params![text.trim_end(), id])? > 0))
    }

    /// Delete a channel.
    pub fn delete_channel(&self, id: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let rows = conn.execute("DELETE FROM channels WHERE id = ?1", params![id])?;
            Ok(rows > 0)
        })
    }

    /// Rename a channel ID/name and move everything filed under it (`move_channel_on`).
    /// Returns true when a channel was renamed.
    pub fn rename_channel(&self, old_id: &str, new_id: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            // Refuse if destination already exists.
            let dest_exists: i64 = conn.query_row(
                "SELECT COUNT(*) FROM channels WHERE id = ?1",
                params![new_id],
                |row| row.get(0),
            )?;
            if dest_exists > 0 {
                return Ok(false);
            }

            let tx = conn.transaction()?;
            if !move_channel_on(&tx, old_id, new_id)? {
                tx.rollback()?;
                return Ok(false);
            }
            tx.commit()?;
            Ok(true)
        })
    }

    /// List all channels (id, name, description, read_only, category_id).
    pub fn list_channels(&self) -> Result<Vec<(String, String, Option<String>, ReadLevel)>, rusqlite::Error> {
        // Read-only: SELECT + query_map. Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare("SELECT id, name, description, read_level FROM channels ORDER BY COALESCE(position, 100) ASC, created_at ASC")?;
            let channels = stmt.query_map([], |row| {
                let read: String = row.get(3)?;
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, ReadLevel::from_stored(&read)))
            })?.filter_map(|r| r.ok()).collect();
            Ok(channels)
        })
    }

    /// List all channels with category info, their read and post levels AND the voice_enabled flag.
    /// Used by `build_channel_list` so the broadcasted channel_list includes
    /// the persisted voice toggle. Tuple shape is
    /// `(id, name, description, (read_level, post_level), category_id, voice_enabled)`.
    pub fn list_channels_with_categories_and_voice(&self) -> Result<Vec<(String, String, Option<String>, (ReadLevel, PostLevel), Option<i64>, bool)>, rusqlite::Error> {
        // Read-only: SELECT + query_map (drives build_channel_list). Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, description, read_level, post_level, category_id, COALESCE(voice_enabled, 1)
                 FROM channels
                 ORDER BY COALESCE(position, 100) ASC, created_at ASC"
            )?;
            let channels = stmt.query_map([], |row| {
                let read: String = row.get(3)?;
                let post: String = row.get(4)?;
                let ve: i32 = row.get(6)?;
                let (read, post) = (ReadLevel::from_stored(&read), PostLevel::from_stored(&post));
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, (read, post), row.get(5)?, ve != 0))
            })?.filter_map(|r| r.ok()).collect();
            Ok(channels)
        })
    }

    /// Whether a text channel exists AND has voice enabled. Voice is per-channel
    /// (the `voice_enabled` flag), so the voice-room join validates against this
    /// rather than the legacy separate `voice_channels` table. (Phase C, v0.493.)
    pub fn channel_voice_enabled(&self, id: &str) -> bool {
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT COALESCE(voice_enabled, 1) FROM channels WHERE id = ?1",
                params![id],
                |row| row.get::<_, i64>(0),
            )
        })
        .map(|v| v != 0)
        .unwrap_or(false)
    }

    /// A text channel's display name, if it exists.
    pub fn channel_display_name(&self, id: &str) -> Option<String> {
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT name FROM channels WHERE id = ?1",
                params![id],
                |row| row.get::<_, String>(0),
            )
        })
        .ok()
    }

    /// Update a channel's display name (does NOT change the id).
    /// Server-side handler for `channel_update` uses this alongside
    /// `set_channel_description`. Renaming the id is a separate operation
    /// (`rename_channel`) because it requires migrating message-scoped data.
    pub fn set_channel_name(&self, id: &str, name: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let rows = conn.execute(
                "UPDATE channels SET name = ?1 WHERE id = ?2",
                params![name, id],
            )?;
            Ok(rows > 0)
        })
    }

    /// Update a channel's description.
    pub fn set_channel_description(&self, id: &str, description: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let rows = conn.execute(
                "UPDATE channels SET description = ?1 WHERE id = ?2",
                params![description, id],
            )?;
            Ok(rows > 0)
        })
    }

    /// Check if a channel exists.
    pub fn channel_exists(&self, id: &str) -> Result<bool, rusqlite::Error> {
        // Read-only existence check. Read pool.
        self.with_read_conn(|conn| {
            match conn.query_row(
                "SELECT 1 FROM channels WHERE id = ?1",
                params![id],
                |_row| Ok(()),
            ) {
                Ok(_) => Ok(true),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(false),
                Err(e) => Err(e),
            }
        })
    }

    /// Set a channel's sort position (lower = higher in list).
    pub fn set_channel_position(&self, id: &str, position: i32) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let rows = conn.execute(
                "UPDATE channels SET position = ?1 WHERE id = ?2",
                params![position, id],
            )?;
            Ok(rows > 0)
        })
    }

    /// Store a message with channel scope.
    pub fn store_message_in_channel(&self, msg: &crate::relay::relay::RelayMessage, channel_id: &str) -> Result<i64, rusqlite::Error> {
        self.with_conn(|conn| {
            let raw = serde_json::to_string(msg).unwrap_or_default();

            match msg {
                crate::relay::relay::RelayMessage::Chat { from, from_name, content, timestamp, signature, .. } => {
                    conn.execute(
                        "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, signature, raw_json, channel_id)
                         VALUES ('chat', ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![from, from_name, content, timestamp, signature, raw, channel_id],
                    )?;
                }
                _ => return Ok(0),
            }
            Ok(conn.last_insert_rowid())
        })
    }

    /// Store a message with channel scope and reply reference.
    pub fn store_message_in_channel_with_reply(&self, msg: &crate::relay::relay::RelayMessage, channel_id: &str, reply_to_from: &str, reply_to_timestamp: u64) -> Result<i64, rusqlite::Error> {
        self.with_conn(|conn| {
            let raw = serde_json::to_string(msg).unwrap_or_default();

            match msg {
                crate::relay::relay::RelayMessage::Chat { from, from_name, content, timestamp, signature, .. } => {
                    conn.execute(
                        "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, signature, raw_json, channel_id, reply_to_from, reply_to_timestamp)
                         VALUES ('chat', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                        params![from, from_name, content, timestamp, signature, raw, channel_id, reply_to_from, reply_to_timestamp as i64],
                    )?;
                }
                _ => return Ok(0),
            }
            Ok(conn.last_insert_rowid())
        })
    }

    /// Get all replies to a specific message (identified by from_key + timestamp).
    /// Returns Vec<(from_key, from_name, content, timestamp, channel_id)>.
    pub fn get_thread(&self, from_key: &str, timestamp: u64, limit: usize) -> Result<Vec<(String, String, String, u64, String)>, rusqlite::Error> {
        // Read-only: SELECT + query_map. Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT from_key, COALESCE(from_name, ''), content, timestamp, COALESCE(channel_id, 'global')
                 FROM messages
                 WHERE reply_to_from = ?1 AND reply_to_timestamp = ?2 AND msg_type = 'chat'
                 ORDER BY timestamp ASC
                 LIMIT ?3"
            )?;
            let results = stmt.query_map(params![from_key, timestamp as i64, limit], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)? as u64,
                    row.get::<_, String>(4)?,
                ))
            })?.filter_map(|r| r.ok()).collect();
            Ok(results)
        })
    }

    /// Count replies to a specific message.
    pub fn get_thread_count(&self, from_key: &str, timestamp: u64) -> Result<u32, rusqlite::Error> {
        // Read-only COUNT. Read pool.
        self.with_read_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM messages WHERE reply_to_from = ?1 AND reply_to_timestamp = ?2 AND msg_type = 'chat'",
                params![from_key, timestamp as i64],
                |row| row.get(0),
            )?;
            Ok(count as u32)
        })
    }

    /// Load messages for a specific channel.
    pub fn load_channel_messages(&self, channel_id: &str, limit: usize) -> Result<Vec<crate::relay::relay::RelayMessage>, rusqlite::Error> {
        // Read-only: SELECT + query_map (channel history, painted on channel
        // switch). Hot read; use the pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, raw_json FROM (
                    SELECT raw_json, id FROM messages
                    WHERE msg_type = 'chat' AND channel_id = ?1
                    ORDER BY id DESC
                    LIMIT ?2
                ) sub ORDER BY id ASC"
            )?;
            let messages = stmt.query_map(params![channel_id, limit], |row| {
                let id: i64 = row.get(0)?;
                let raw: String = row.get(1)?;
                Ok((id, raw))
            })?.filter_map(|r| r.ok())
            .filter_map(|(id, raw)| {
                serde_json::from_str::<crate::relay::relay::RelayMessage>(&raw).ok()
                    .map(|msg| inject_message_id(msg, id))
            })
            .collect();
            Ok(messages)
        })
    }

    /// One page of a channel's posts, oldest first, at most `limit` ([`Page`] says which), leaving
    /// out every post made before `since_ms` (0 keeps all): a visitor reading a channel opened to
    /// Anyone sees only what was posted after it opened (chat-access.md 4.1).
    ///
    /// A newest or an older page is the newest `limit` posts BY THEIR TIME (before the time asked,
    /// for an older page), and its `older` is the time to read before for the page before it: the
    /// oldest time on the page, or 0 when nothing older may be read (the page holds the channel's
    /// first post, or its first since `since_ms`, or the channel has none). A page never ends
    /// inside one millisecond: the rest of the posts at its oldest time come with it (at most
    /// [`SAME_TIME_MAX`] more), so paging back by time never skips a post or reads one twice, and a
    /// post deleted meanwhile leaves the place to read from as it was. Its `cursor` is the
    /// channel's newest row id for a newest page (the `after` of the next poll: what arrives later,
    /// whatever its time), the page's newest row id for an older page (0 for an empty one).
    ///
    /// A poll (`Page::After`) is everything that arrived after a row id, in the order it arrived,
    /// with that order's cursor: the newest row id it holds, or the `after` asked when nothing came.
    ///
    /// WHY THE OLDER PAGE (BUG-552, 2026-12-18). Until then a read could only go forward from a
    /// row id, so neither app could ask for anything older than the newest page it was first given:
    /// #announcements on the live server holds every post since v0.4.2 (2026-03-16), and the
    /// oldest a person could reach was v0.1435.2 (2026-09-30). Nothing was ever pruned; the
    /// reading side stopped at its first page.
    ///
    /// WHY THE COPIES, AND WHY BY TIME (BUG-580, 2026-12-20). A page holds the copies of linked
    /// servers' posts in a shared room (`federated_chat` rows) with this server's own: until then a
    /// room's history held only what was posted here, so a person reading public.guide's
    /// #announcements was never shown the release posts united-humanity.us sent it. A visitor's copy
    /// carries no key (chat_access.rs `for_visitors`). Pages went by row id until then, which was
    /// the order of time while every post was stored as it was said; a linked server's earlier
    /// posts, copied when the link comes up (handlers/federation_history.rs), are stored long after
    /// they were said, newest first, so by row id the room read back scrambled ("B's history of
    /// #announcements is A's posts, in order": left v0.63.0, v0.62.0, ...).
    pub fn load_channel_page(&self, channel_id: &str, page: Page, limit: usize, since_ms: i64) -> Result<ChannelPage, rusqlite::Error> {
        // Read-only: SELECT + query_map (a channel opened, polled or read back). Read pool.
        self.with_read_conn(|conn| {
            let parse = |id: i64, raw: &str| serde_json::from_str::<crate::relay::relay::RelayMessage>(raw).ok().map(|msg| inject_message_id(msg, id));
            if let Page::After(after) = page {
                let mut stmt = conn.prepare(
                    "SELECT id, raw_json FROM messages
                     WHERE id > ?1 AND msg_type IN ('chat', 'federated_chat') AND channel_id = ?2 AND timestamp >= ?4
                     ORDER BY id ASC LIMIT ?3",
                )?;
                let rows: Vec<(i64, String)> = stmt
                    .query_map(params![after, channel_id, limit, since_ms], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<Result<_, _>>()?;
                let cursor = rows.iter().map(|r| r.0).max().unwrap_or(after).max(after);
                let messages = rows.iter().filter_map(|(id, raw)| parse(*id, raw)).collect();
                return Ok(ChannelPage { messages, cursor, older: None });
            }
            // Newest and older pages: the newest `limit` by time, read newest first, then turned
            // oldest-first. The index on (channel_id, timestamp, id) answers each of these reads.
            let before = match page {
                Page::Before(at) => at,
                _ => i64::MAX,
            };
            let mut stmt = conn.prepare(
                "SELECT id, timestamp, raw_json FROM messages
                 WHERE msg_type IN ('chat', 'federated_chat') AND channel_id = ?1 AND timestamp >= ?2 AND timestamp < ?3
                 ORDER BY timestamp DESC, id DESC LIMIT ?4",
            )?;
            let mut rows: Vec<(i64, i64, String)> = stmt
                .query_map(params![channel_id, since_ms, before, limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<Result<_, _>>()?;
            // The rest of the oldest millisecond, so the next page can start before it.
            let last = rows.last().map(|r| (r.0, r.1)).filter(|_| rows.len() == limit);
            if let Some((last_id, last_at)) = last {
                let mut rest = conn.prepare(
                    "SELECT id, timestamp, raw_json FROM messages
                     WHERE msg_type IN ('chat', 'federated_chat') AND channel_id = ?1 AND timestamp = ?2 AND id < ?3
                     ORDER BY id DESC LIMIT ?4",
                )?;
                let more: Vec<(i64, i64, String)> = rest
                    .query_map(params![channel_id, last_at, last_id, SAME_TIME_MAX], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                    .collect::<Result<_, _>>()?;
                rows.extend(more);
            }
            let oldest = rows.last().map(|r| r.1);
            rows.reverse();
            let older = match oldest {
                None => 0,
                Some(at) => {
                    let more: bool = conn.query_row(
                        "SELECT EXISTS(SELECT 1 FROM messages
                         WHERE msg_type IN ('chat', 'federated_chat') AND channel_id = ?1 AND timestamp >= ?2 AND timestamp < ?3)",
                        params![channel_id, since_ms, at],
                        |r| r.get(0),
                    )?;
                    if more { at } else { 0 }
                }
            };
            let cursor = match page {
                Page::Newest => conn.query_row(
                    "SELECT COALESCE(MAX(id), 0) FROM messages
                     WHERE msg_type IN ('chat', 'federated_chat') AND channel_id = ?1 AND timestamp >= ?2",
                    params![channel_id, since_ms],
                    |r| r.get(0),
                )?,
                _ => rows.iter().map(|r| r.0).max().unwrap_or(0),
            };
            let messages = rows.iter().filter_map(|(id, _, raw)| parse(*id, raw)).collect();
            Ok(ChannelPage { messages, cursor, older: Some(older) })
        })
    }

    /// `caller` takes the devices whose keys start with `key_prefix` off `name` (device revocation;
    /// both the chat's `/revoke` and the devices list's `device_revoke`, handlers/profile_gate.rs
    /// `revoke_command`). In one write (2026-11-29, the third critic's review):
    /// - only while `name` is registered to `caller`: the command trusted the name the socket
    ///   showed, and a socket can show a name it no longer holds (a device revoked or erased while
    ///   it was signing in);
    /// - the prefix matched as plain characters, never as a LIKE pattern (`%` matched every key, so
    ///   `/revoke %%%%%%` took every other device off the name), at least [`REVOKE_PREFIX_MIN`]
    ///   characters long, without regard to case (keys are lower-case hex);
    /// - never the caller's own key;
    /// - off EVERY name the caller holds, the former ones included (2026-12-21, names.rs): a device
    ///   left holding a former one could sign in under it, and take the person's name for its own.
    pub fn revoke_device(&self, caller: &str, name: &str, key_prefix: &str) -> Result<Revoked, rusqlite::Error> {
        let prefix = key_prefix.trim().to_ascii_lowercase();
        if prefix.chars().count() < REVOKE_PREFIX_MIN {
            return Ok(Revoked::PrefixTooShort);
        }
        self.with_conn(|conn| {
            let name = &super::names::as_held(conn, name)?;
            if !super::messages::holds_name_on(conn, name, caller)? {
                return Ok(Revoked::NotHolder);
            }
            let mut stmt = conn.prepare(
                "SELECT public_key FROM registered_names WHERE name = ?1 COLLATE NOCASE AND public_key <> ?2
                 AND substr(lower(public_key), 1, length(?3)) = ?3",
            )?;
            let keys: Vec<String> = stmt.query_map(params![name, caller, prefix], |row| row.get(0))?.collect::<Result<_, _>>()?;
            let mut held = conn.prepare("SELECT name FROM registered_names WHERE public_key = ?1")?;
            let names: Vec<String> = held.query_map(params![caller], |row| row.get(0))?.collect::<Result<_, _>>()?;

            for name in &names {
                for key in &keys {
                    conn.execute(
                        "DELETE FROM registered_names WHERE name = ?1 COLLATE NOCASE AND public_key = ?2",
                        params![name, key],
                    )?;
                }
                // The revoked devices' link codes go (the caller still holds the name, so its profile stays).
                super::profile::tidy_released_name(conn, name)?;
            }
            Ok(Revoked::Keys(keys))
        })
    }

    /// Release a name entirely (admin action — removes all key associations). The keys it held
    /// cannot take it back for [`RELEASE_HOLD_MS`] (2026-11-29, the third critic's review: an
    /// online holder's app reconnected a second later offering the same name, which was free, so it
    /// was registered to them again while the admin was told anyone could claim it); anyone else
    /// can claim it at once.
    pub fn release_name(&self, name: &str) -> Result<usize, rusqlite::Error> {
        let until = super::now_millis() as i64 + RELEASE_HOLD_MS;
        self.with_conn(|conn| {
            let name = &super::names::as_held(conn, name)?;
            conn.execute(
                "INSERT OR REPLACE INTO name_release_holds (name, public_key, until_ms)
                 SELECT ?1, public_key, ?2 FROM registered_names WHERE name = ?1 COLLATE NOCASE",
                params![name, until],
            )?;
            let rows = conn.execute(
                "DELETE FROM registered_names WHERE name = ?1 COLLATE NOCASE",
                params![name],
            )?;
            // The name's profile goes with it, so whoever takes the name next gets none of it
            // (2026-11-29, the critic's review).
            super::profile::tidy_released_name(conn, name)?;
            Ok(rows)
        })
    }

    /// Lift every hold a release put on `name` (an admin's `/name-unhold`): the identities it was
    /// taken from may claim it again at once. How many holds were still running (one whose day had
    /// passed kept nobody out, so it is cleared without counting).
    pub fn lift_release_holds(&self, name: &str) -> Result<usize, rusqlite::Error> {
        let now = super::now_millis() as i64;
        self.with_conn(|conn| {
            conn.execute("DELETE FROM name_release_holds WHERE until_ms <= ?1", params![now])?;
            let mut stmt = conn.prepare("SELECT DISTINCT name FROM name_release_holds")?;
            let held: Vec<String> = stmt.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
            let mut lifted = 0;
            for held in held.iter().filter(|h| humanity_protocol::names::same(h, name)) {
                lifted += conn.execute("DELETE FROM name_release_holds WHERE name = ?1", params![held])?;
            }
            Ok(lifted)
        })
    }

    /// Get all public keys registered to a name.
    pub fn keys_for_name(&self, name: &str) -> Result<Vec<String>, rusqlite::Error> {
        // Read-only: SELECT + query_map. Read pool.
        self.with_read_conn(|conn| {
            let name = super::names::as_held(conn, name)?;
            let mut stmt = conn.prepare(
                "SELECT public_key FROM registered_names WHERE name = ?1 COLLATE NOCASE"
            )?;
            let keys = stmt.query_map(params![name], |row| row.get(0))?
                .filter_map(|r| r.ok())
                .collect();
            Ok(keys)
        })
    }

    /// Get all keys for a name with their labels and the dates each first registered here (under any
    /// of its names: changing a name makes no device newer).
    pub fn keys_for_name_detailed(&self, name: &str) -> Result<Vec<(String, Option<String>, i64)>, rusqlite::Error> {
        // Read-only: SELECT + query_map. Read pool.
        self.with_read_conn(|conn| {
            let name = super::names::as_held(conn, name)?;
            let mut stmt = conn.prepare(
                "SELECT public_key, label, (SELECT MIN(f.registered_at) FROM registered_names f WHERE f.public_key = rn.public_key) AS since
                 FROM registered_names rn WHERE name = ?1 COLLATE NOCASE ORDER BY since, rowid"
            )?;
            let keys = stmt.query_map(params![name], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?.filter_map(|r| r.ok()).collect();
            Ok(keys)
        })
    }

    /// Set a label for a specific key belonging to a name.
    pub fn label_key(&self, name: &str, public_key: &str, label: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let label_val = if label.is_empty() { None } else { Some(label) };
            let name = super::names::as_held(conn, name)?;
            let count = conn.execute(
                "UPDATE registered_names SET label = ?1 WHERE name = ?2 COLLATE NOCASE AND public_key = ?3",
                params![label_val, name, public_key],
            )?;
            Ok(count > 0)
        })
    }

    /// Get the role for a public key (returns "" if no role set).
    pub fn get_role(&self, public_key: &str) -> Result<String, rusqlite::Error> {
        // Read-only single-row lookup (checked frequently for capability
        // gating). Read pool.
        self.with_read_conn(|conn| {
            match conn.query_row(
                "SELECT role FROM user_roles WHERE public_key = ?1",
                params![public_key],
                |row| row.get(0),
            ) {
                Ok(role) => Ok(role),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(String::new()),
                Err(e) => Err(e),
            }
        })
    }

    /// Set the role for a public key. Refused ([`super::owner::owner_protected`]) for the role
    /// `owner` in any spelling and for the key that holds it: the owner role moves only by a claim
    /// or a handover (storage/owner.rs), so no path, checked or not, can demote the owner or make a
    /// second one. The role is stored canonical (trimmed, lower case: [`super::owner::canonical_role`]).
    pub fn set_role(&self, public_key: &str, role: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| super::owner::write_role_in(conn, public_key, role))
    }

    /// Check if a public key is banned.
    pub fn is_banned(&self, public_key: &str) -> Result<bool, rusqlite::Error> {
        // Read-only COUNT (checked on identify/chat). Read pool.
        self.with_read_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM banned_keys WHERE public_key = ?1",
                params![public_key],
                |row| row.get(0),
            )?;
            Ok(count > 0)
        })
    }

    /// Ban a public key, recording the display name so the admin
    /// "Banned users" panel can show who it is and offer an Unban
    /// (the user's registered_names rows are deleted by the kick path,
    /// so the name has to be captured here or it's lost forever).
    /// INSERT OR REPLACE so re-banning refreshes the name + timestamp.
    pub fn ban_user(&self, public_key: &str, name: &str) -> Result<(), rusqlite::Error> {
        if public_key.is_empty() {
            return Ok(()); // can't key-ban a keyless registration
        }
        if self.is_owner(public_key) {
            return Err(super::owner::owner_protected()); // the owner is never banned (storage/owner.rs)
        }
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR REPLACE INTO banned_keys (public_key, banned_at, name)
                 VALUES (?1, ?2, ?3)",
                params![
                    public_key,
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as i64,
                    name
                ],
            )?;
            Ok(())
        })
    }

    /// Lift a ban for a public key.
    pub fn unban_user(&self, public_key: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM banned_keys WHERE public_key = ?1",
                params![public_key],
            )?;
            Ok(())
        })
    }

    /// Every currently-banned user, newest ban first. Drives the
    /// server-settings "Banned users" admin panel.
    pub fn list_banned(&self) -> Result<Vec<BannedUser>, rusqlite::Error> {
        // Read-only: SELECT + query_map (admin panel). Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT public_key, name, banned_at FROM banned_keys
                 ORDER BY banned_at DESC",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(BannedUser {
                    public_key: row.get(0)?,
                    name: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    banned_at: row.get(2)?,
                })
            })?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            Ok(out)
        })
    }

    /// Ban or unban a public key (name-less). Retained for the slash
    /// `/ban` and `/unban` command paths + back-compat; prefer
    /// `ban_user` (records the name) for the modal Ban button.
    pub fn set_banned(&self, public_key: &str, banned: bool) -> Result<(), rusqlite::Error> {
        if banned {
            self.ban_user(public_key, "")
        } else {
            self.unban_user(public_key)
        }
    }

    // ── Mute (v0.246, orthogonal to roles — see muted_members table) ──

    /// True if this key is muted (present in muted_members). Does NOT
    /// cover the legacy role='muted' case: relay/handlers/mute.rs `muted`
    /// asks both, so old-style mutes keep working until unmuted.
    pub fn is_muted(&self, public_key: &str) -> Result<bool, rusqlite::Error> {
        // Read-only COUNT (checked on chat send). Read pool.
        self.with_read_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM muted_members WHERE public_key = ?1",
                params![public_key],
                |row| row.get(0),
            )?;
            Ok(count > 0)
        })
    }

    /// Mute a key, recording the display name for the mod "Muted users"
    /// panel. Crucially does NOT touch user_roles — the user keeps their
    /// real role (donor/verified/mod) so unmute restores them exactly.
    /// INSERT OR REPLACE so re-muting refreshes name + timestamp.
    pub fn mute_user(&self, public_key: &str, name: &str) -> Result<(), rusqlite::Error> {
        if public_key.is_empty() {
            return Ok(());
        }
        if self.is_owner(public_key) {
            return Err(super::owner::owner_protected()); // the owner is never muted (storage/owner.rs)
        }
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR REPLACE INTO muted_members (public_key, muted_at, name)
                 VALUES (?1, ?2, ?3)",
                params![
                    public_key,
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as i64,
                    name
                ],
            )?;
            Ok(())
        })
    }

    /// Lift a mute. Also clears a LEGACY role='muted' row (from the old
    /// destructive /mute that clobbered the role) so users muted before
    /// v0.246 can actually be freed — best-effort reset to the
    /// safe default-deny 'unverified' built-in since their original
    /// role was already lost by the old bandaid.
    pub fn unmute_user(&self, public_key: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM muted_members WHERE public_key = ?1",
                params![public_key],
            )?;
            // Legacy cleanup: pre-v0.246 mutes set the role itself.
            conn.execute(
                "UPDATE user_roles SET role = 'unverified'
                 WHERE public_key = ?1 AND role = 'muted'",
                params![public_key],
            )?;
            Ok(())
        })
    }

    /// Every currently-muted user (table-based), newest first. Drives
    /// the server-settings "Muted users" panel.
    pub fn list_muted(&self) -> Result<Vec<MutedUser>, rusqlite::Error> {
        // Read-only: SELECT + query_map (mod panel). Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT public_key, name, muted_at FROM muted_members
                 ORDER BY muted_at DESC",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(MutedUser {
                    public_key: row.get(0)?,
                    name: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    muted_at: row.get(2)?,
                })
            })?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            Ok(out)
        })
    }

    /// Delete ALL messages (admin wipe), and the chat files only they linked, with their poster
    /// pictures (BUG-256, 2026-11-06: before, every file stayed at its public address after its
    /// message was cleared, until its author's keep-N limit pushed it out).
    pub fn wipe_messages_in(&self, folders: super::files::Folders) -> Result<usize, rusqlite::Error> {
        let departed = self.with_conn(|conn| {
            let departed = departing(conn, "SELECT from_key, content FROM messages WHERE instr(content, '/uploads/') > 0", [])?;
            let n = conn.execute("DELETE FROM messages", [])?;
            // Fold the just-deleted (secure_delete-zeroed) pages out of the WAL and
            // truncate it, so a bulk wipe does not leave content in the -wal file
            // (audit 2026-06-12). Best-effort: a busy reader makes this a no-op; never
            // fail the wipe over a checkpoint hiccup.
            self.wal_truncate(conn);
            Ok::<_, rusqlite::Error>((n, departed))
        })?;
        self.delete_files_of_deleted_messages_in(&departed.1, folders); // every channel's files
        Ok(departed.0)
    }

    /// Delete all messages in a specific channel, and the chat files only they linked
    /// ([`Self::wipe_messages_in`], BUG-256).
    pub fn wipe_channel_messages_in(&self, channel_id: &str, folders: super::files::Folders) -> Result<usize, rusqlite::Error> {
        let departed = self.with_conn(|conn| {
            let departed = departing(conn, "SELECT from_key, content FROM messages WHERE channel_id = ?1 AND instr(content, '/uploads/') > 0", params![channel_id])?;
            let n = conn.execute("DELETE FROM messages WHERE channel_id = ?1", params![channel_id])?;
            // See wipe_messages_in: truncate the WAL after a bulk delete (best-effort).
            self.wal_truncate(conn);
            Ok::<_, rusqlite::Error>((n, departed))
        })?;
        self.delete_files_of_deleted_messages_in(&departed.1, folders); // this channel's files
        Ok(departed.0)
    }

    /// Garbage collect inactive names.
    /// Finds names where no messages exist from any of the name's keys in the
    /// last `days` days AND all keys have role "" or "user" (not privileged).
    /// Deletes those names and returns them.
    pub fn garbage_collect_names(&self, days: u64) -> Result<Vec<String>, rusqlite::Error> {
        self.with_conn(|conn| {
            let cutoff_ms = {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64;
                now - (days as i64 * 24 * 60 * 60 * 1000)
            };

            // Find all distinct names.
            let mut name_stmt = conn.prepare(
                "SELECT DISTINCT name FROM registered_names"
            )?;
            let all_names: Vec<String> = name_stmt.query_map([], |row| row.get(0))?
                .filter_map(|r| r.ok())
                .collect();

            let mut to_delete = Vec::new();

            for name in &all_names {
                // Get all keys for this name.
                let mut key_stmt = conn.prepare(
                    "SELECT public_key FROM registered_names WHERE name = ?1 COLLATE NOCASE"
                )?;
                let keys: Vec<String> = key_stmt.query_map(params![name], |row| row.get(0))?
                    .filter_map(|r| r.ok())
                    .collect();

                if keys.is_empty() { continue; }

                // Check if any key has a privileged role.
                let mut has_privileged = false;
                for key in &keys {
                    let role: String = conn.query_row(
                        "SELECT COALESCE((SELECT role FROM user_roles WHERE public_key = ?1), '')",
                        params![key],
                        |row| row.get(0),
                    ).unwrap_or_default();
                    if !role.is_empty() && role != "user" {
                        has_privileged = true;
                        break;
                    }
                }
                if has_privileged { continue; }

                // Check if any key has messages in the last `days` days.
                let mut has_recent = false;
                for key in &keys {
                    let count: i64 = conn.query_row(
                        "SELECT COUNT(*) FROM messages WHERE from_key = ?1 AND timestamp > ?2",
                        params![key, cutoff_ms],
                        |row| row.get(0),
                    )?;
                    if count > 0 {
                        has_recent = true;
                        break;
                    }
                }
                if has_recent { continue; }

                to_delete.push(name.clone());
            }

            // Delete the inactive names.
            for name in &to_delete {
                conn.execute(
                    "DELETE FROM registered_names WHERE name = ?1 COLLATE NOCASE",
                    params![name],
                )?;
                // And its profile (2026-11-29): the next claimant gets none of the last owner's.
                super::profile::tidy_released_name(conn, name)?;
            }

            Ok(to_delete)
        })
    }

    /// Delete a message by sender key and timestamp (only your own messages).
    pub fn delete_message(&self, from_key: &str, timestamp: u64) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let rows = conn.execute(
                "DELETE FROM messages WHERE from_key = ?1 AND timestamp = ?2",
                params![from_key, timestamp as i64],
            )?;
            Ok(rows > 0)
        })
    }

    /// Expire public channel messages older than `days` (privacy
    /// maximization, 2026-08-24). 0 = keep forever. Preserves pinned
    /// messages (a pin is an explicit "keep this") and all of
    /// #announcements (BUG-469): the front page and the Devlog read every
    /// release from it (front_door.rs). secure_delete zeroes
    /// the freed pages; the caller/loop truncates the WAL. Returns rows
    /// deleted. The chat files only they linked go too, with their poster
    /// pictures, from `folders` (BUG-256, 2026-11-06), in one batch.
    pub fn expire_messages_in(&self, days: i64, folders: super::files::Folders) -> Result<usize, rusqlite::Error> {
        if days <= 0 {
            return Ok(0);
        }
        use crate::relay::front_door::ANNOUNCEMENTS;
        let cutoff_ms = super::now_millis().saturating_sub((days as u64) * 86_400 * 1000) as i64;
        // Preserve pinned messages: a pin is an explicit "keep this".
        // Pins are keyed (from_key, original_timestamp), not id.
        const EXPIRED: &str = "timestamp < ?1
                   AND COALESCE(channel_id, '') <> ?2
                   AND NOT EXISTS (
                     SELECT 1 FROM pinned_messages p
                     WHERE p.from_key = messages.from_key
                       AND p.original_timestamp = messages.timestamp
                   )";
        let departed = self.with_conn(|conn| {
            let departed = departing(conn, &format!("SELECT from_key, content FROM messages WHERE {EXPIRED} AND instr(content, '/uploads/') > 0"), rusqlite::params![cutoff_ms, ANNOUNCEMENTS])?;
            let n = conn.execute(&format!("DELETE FROM messages WHERE {EXPIRED}"), rusqlite::params![cutoff_ms, ANNOUNCEMENTS])?;
            // The traces of copies removed here (storage/federation_log.rs `fed_stamps_known`) go
            // once they are older than this server keeps: filling in never copies what is older.
            conn.execute("DELETE FROM fed_removed WHERE stamp < ?1", rusqlite::params![cutoff_ms])?;
            if n > 0 {
                self.wal_truncate(conn);
            }
            Ok::<_, rusqlite::Error>((n, departed))
        })?;
        self.delete_files_of_deleted_messages_in(&departed.1, folders); // the expired messages' files
        Ok(departed.0)
    }

    /// Get total message count.
    pub fn message_count(&self) -> Result<i64, rusqlite::Error> {
        // Read-only COUNT (stats). Read pool.
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM messages WHERE msg_type = 'chat'",
                [],
                |row| row.get(0),
            )
        })
    }

    /// Get message count within the last N hours.
    pub fn message_count_since_hours(&self, hours: u64) -> Result<i64, rusqlite::Error> {
        // Read-only COUNT (stats). Read pool.
        self.with_read_conn(|conn| {
            let cutoff_ms = super::now_millis().saturating_sub(hours * 3600 * 1000) as i64;
            conn.query_row(
                "SELECT COUNT(*) FROM messages WHERE msg_type = 'chat' AND timestamp > ?1",
                rusqlite::params![cutoff_ms],
                |row| row.get(0),
            )
        })
    }

    /// Get top N channels by message count.
    pub fn top_channels_by_messages(&self, limit: usize) -> Result<Vec<serde_json::Value>, rusqlite::Error> {
        // Read-only: GROUP BY aggregate (stats). Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT channel, COUNT(*) as cnt FROM messages
                 WHERE msg_type = 'chat' AND channel IS NOT NULL
                 GROUP BY channel ORDER BY cnt DESC LIMIT ?1"
            )?;
            let rows = stmt.query_map(rusqlite::params![limit as i64], |row| {
                let channel: String = row.get(0)?;
                let count: i64 = row.get(1)?;
                Ok(serde_json::json!({ "channel": channel, "count": count }))
            })?;
            rows.collect()
        })
    }

    /// Get message counts per hour for the last 24 hours.
    pub fn messages_per_hour_24h(&self) -> Result<Vec<serde_json::Value>, rusqlite::Error> {
        // Read-only: GROUP BY aggregate (stats). Read pool.
        self.with_read_conn(|conn| {
            let now_ms = super::now_millis() as i64;
            let cutoff_ms = now_ms - 24 * 3600 * 1000;
            let mut stmt = conn.prepare(
                "SELECT (timestamp - ?1) / 3600000 as hour_bucket, COUNT(*) as cnt
                 FROM messages
                 WHERE msg_type = 'chat' AND timestamp > ?1
                 GROUP BY hour_bucket ORDER BY hour_bucket ASC"
            )?;
            let rows = stmt.query_map(rusqlite::params![cutoff_ms], |row| {
                let hour: i64 = row.get(0)?;
                let count: i64 = row.get(1)?;
                Ok(serde_json::json!({ "hour": hour, "count": count }))
            })?;
            rows.collect()
        })
    }
}

// ── Ban / mute storage tests (v0.249 — regression guards for the
//    v0.245 ban-management + v0.246 mute-rework + v0.247 changes) ──
#[cfg(test)]
mod ban_mute_tests {
    use super::*;

    fn fresh_db() -> Storage {
        Storage::open_temp("banmute")
    }

    /// Core v0.245 loop: ban records the key+name, is_banned/list_banned
    /// see it, unban clears it. Also the irreversible-ban-trap guard —
    /// the name MUST be captured at ban time (we never touch
    /// registered_names here, exactly like the real kick path which
    /// deletes it) so an admin can still see + lift the ban.
    #[test]
    fn ban_roundtrip_captures_name() {
        let db = fresh_db();
        assert!(!db.is_banned("attacker_key").unwrap());

        db.ban_user("attacker_key", "Mallory").expect("ban ok");
        assert!(db.is_banned("attacker_key").unwrap());

        let list = db.list_banned().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].public_key, "attacker_key");
        assert_eq!(
            list[0].name, "Mallory",
            "name must survive even though registered_names was never written \
             — this is the whole point of v0.245 (no irreversible bans)"
        );
        assert!(list[0].banned_at > 0);

        db.unban_user("attacker_key").expect("unban ok");
        assert!(!db.is_banned("attacker_key").unwrap());
        assert!(db.list_banned().unwrap().is_empty());
    }

    /// Back-compat: set_banned (the name-less delegator kept for the
    /// slash /ban + /unban paths) still bans/unbans, name blank.
    #[test]
    fn set_banned_delegates() {
        let db = fresh_db();
        db.set_banned("k", true).unwrap();
        assert!(db.is_banned("k").unwrap());
        assert_eq!(db.list_banned().unwrap()[0].name, "");
        db.set_banned("k", false).unwrap();
        assert!(!db.is_banned("k").unwrap());
    }

    /// A keyless registration (empty public_key) can't be key-banned —
    /// ban_user must be a silent no-op, not an error or a junk row.
    #[test]
    fn ban_empty_key_is_noop() {
        let db = fresh_db();
        db.ban_user("", "Ghost").expect("no-op ok");
        assert!(db.list_banned().unwrap().is_empty());
        assert!(!db.is_banned("").unwrap());
    }

    /// Re-banning the same key refreshes the captured name + timestamp
    /// (INSERT OR REPLACE), never duplicates the row.
    #[test]
    fn reban_replaces_not_duplicates() {
        let db = fresh_db();
        db.ban_user("k", "OldName").unwrap();
        db.ban_user("k", "NewName").unwrap();
        let list = db.list_banned().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "NewName");
    }

    /// v0.246 CORE INVARIANT: mute is orthogonal to role. Muting must
    /// NOT touch user_roles, and unmuting must leave a non-'muted' role
    /// exactly as it was (a Donor stays a Donor — the bug v0.246 fixed).
    #[test]
    fn mute_does_not_clobber_role() {
        let db = fresh_db();
        db.set_role("donor_key", "donor").unwrap();

        db.mute_user("donor_key", "Generous").unwrap();
        assert!(db.is_muted("donor_key").unwrap());
        assert_eq!(
            db.get_role("donor_key").unwrap(),
            "donor",
            "mute must not overwrite the user's real role"
        );

        db.unmute_user("donor_key").unwrap();
        assert!(!db.is_muted("donor_key").unwrap());
        assert_eq!(
            db.get_role("donor_key").unwrap(),
            "donor",
            "unmute must restore the user EXACTLY — role untouched"
        );
    }

    /// v0.246 legacy cleanup: a pre-v0.246 destructive /mute set
    /// user_roles.role='muted'. unmute_user must clear that legacy state
    /// (best-effort reset to the safe default-deny 'unverified') so
    /// users muted the old way can actually be freed.
    #[test]
    fn unmute_clears_legacy_muted_role() {
        let db = fresh_db();
        db.set_role("legacy_key", "muted").unwrap(); // simulate old /mute
        assert_eq!(db.get_role("legacy_key").unwrap(), "muted");

        db.unmute_user("legacy_key").unwrap();
        assert_eq!(
            db.get_role("legacy_key").unwrap(),
            "unverified",
            "legacy role='muted' must be reset on unmute or the user is \
             stuck muted forever"
        );
    }

    /// unmute_user must NOT touch a non-'muted' role even when there's
    /// no muted_members row (idempotent, role-safe).
    #[test]
    fn unmute_is_role_safe_for_nonmuted() {
        let db = fresh_db();
        db.set_role("mod_key", "mod").unwrap();
        db.unmute_user("mod_key").unwrap(); // never muted
        assert_eq!(db.get_role("mod_key").unwrap(), "mod");
    }

    /// Mute round-trip + list + empty-key guard.
    #[test]
    fn mute_roundtrip_and_empty_guard() {
        let db = fresh_db();
        db.mute_user("", "Ghost").expect("no-op ok");
        assert!(db.list_muted().unwrap().is_empty());

        db.mute_user("noisy_key", "Spammer").unwrap();
        let list = db.list_muted().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].public_key, "noisy_key");
        assert_eq!(list[0].name, "Spammer");
        assert!(list[0].muted_at > 0);

        db.unmute_user("noisy_key").unwrap();
        assert!(db.list_muted().unwrap().is_empty());
    }

    /// Ban and mute are independent stores — banning doesn't mute and
    /// vice-versa (they gate different things in the relay).
    #[test]
    fn ban_and_mute_are_independent() {
        let db = fresh_db();
        db.ban_user("k", "X").unwrap();
        assert!(db.is_banned("k").unwrap());
        assert!(!db.is_muted("k").unwrap());

        db.unban_user("k").unwrap();
        db.mute_user("k", "X").unwrap();
        assert!(!db.is_banned("k").unwrap());
        assert!(db.is_muted("k").unwrap());
    }

    /// DOCUMENTED CONTRACT (channels.rs `is_muted`): the table-based mute
    /// predicate does NOT cover the legacy `user_roles.role = 'muted'` case.
    /// relay/handlers/mute.rs deliberately asks BOTH (table mute AND the
    /// legacy role) so pre-v0.246 mutes keep working — this test pins down
    /// that `is_muted` alone is table-only, so nobody "simplifies" the relay
    /// to a single `is_muted` check and silently un-mutes every legacy mute.
    #[test]
    fn is_muted_is_table_only_not_legacy_role() {
        let db = fresh_db();
        db.set_role("legacy", "muted").unwrap();
        assert!(
            !db.is_muted("legacy").unwrap(),
            "is_muted must report ONLY the muted_members table; the legacy \
             role='muted' is intentionally NOT covered here \
             (relay/handlers/mute.rs asks the role too)"
        );
        // A real table mute IS seen.
        db.mute_user("tabled", "Noisy").unwrap();
        assert!(db.is_muted("tabled").unwrap());
    }
}

// ── Channel message store / fetch tests (the chat persistence path that
//    backs handle_dm_open's sibling `handle_chat` history + the per-channel
//    `load_channel_messages` the client paints on channel switch). No prior
//    coverage existed for storing a RelayMessage::Chat and reading it back. ──
#[cfg(test)]
mod channel_message_tests {
    use super::*;
    use crate::relay::relay::RelayMessage;

    fn fresh_db() -> Storage {
        Storage::open_temp("chanmsg")
    }

    /// A folder of the test's own, deleted when it drops.
    fn temp(tag: &str) -> humanity_core::test_temp::TempPath {
        humanity_core::test_temp::dir(tag)
    }

    /// Build a minimal valid Chat message for a channel.
    fn chat(from: &str, content: &str, timestamp: u64, channel: &str) -> RelayMessage {
        RelayMessage::Chat {
            from: from.to_string(),
            from_name: Some(from.to_string()),
            content: content.to_string(),
            timestamp,
            signature: None,
            channel: channel.to_string(),
            reply_to: None,
            thread_count: None,
            message_id: None,
        }
    }

    /// Helper: pull (content, message_id) out of a Chat message for assertions.
    fn content_and_id(m: &RelayMessage) -> (String, Option<i64>) {
        match m {
            RelayMessage::Chat { content, message_id, .. } => (content.clone(), *message_id),
            _ => panic!("expected a Chat message, got {m:?}"),
        }
    }

    /// Store a chat message in a channel and read it back, ordered oldest→newest.
    /// `load_channel_messages` must also inject the DB row id as `message_id`
    /// (clients rely on it to correlate `message_deleted` events).
    /// A System message (an admin's /lockdown, `broadcast_and_store`) is stored with no author
    /// (`from_key` NULL). The sweep and both clears read each departing message's author and words
    /// for its files (BUG-256); reading NULL as text made every one of them fail on that row, for
    /// ever, since the row that stopped the sweep could never be swept. Both survive it now: the
    /// sweep removes a backdated System row, and a clear of the main channel goes through one.
    ///
    /// Seen red 2026-11-06 against `departing` as it was (both columns read as String, and every
    /// departing message read): "the sweep removes it" failed (it returned Err on the System row).
    #[test]
    fn expiry_and_wipes_survive_a_message_with_no_author() {
        let db = fresh_db();
        // The test's own folders, never the relay's real data/uploads (deleted when they drop).
        let (up, mem, res, wait) = (temp("sysrow_up"), temp("sysrow_mem"), temp("sysrow_res"), temp("sysrow_wait"));
        let folders = super::super::files::Folders { uploads: &up, members: &mem, resume: &res, waiting: &wait };
        db.store_message(&RelayMessage::System { message: "Lockdown is on.".into() }).unwrap();
        let old = super::super::now_millis() as i64 - 40 * 86_400_000;
        db.with_conn(|c| c.execute("UPDATE messages SET timestamp = ?1 WHERE msg_type = 'system'", rusqlite::params![old])).unwrap();
        assert_eq!(db.expire_messages_in(30, folders).expect("the sweep removes it"), 1, "the old System row is swept");
        db.store_message(&RelayMessage::System { message: "Lockdown is off.".into() }).unwrap();
        let cleared = db.wipe_channel_messages_in(humanity_protocol::chat_access::MAIN_CHANNEL, folders).expect("the clear goes through");
        assert_eq!(cleared, 1);
        db.store_message(&RelayMessage::System { message: "Again.".into() }).unwrap();
        assert_eq!(db.wipe_messages_in(folders).expect("so does clearing everything"), 1);
    }

    /// Message retention (2026-08-24): expire_messages drops public
    /// messages older than the window but PRESERVES pinned ones, and
    /// 0 = keep forever.
    #[test]
    fn expire_messages_respects_window_and_pins() {
        let db = fresh_db();
        let now = super::super::now_millis();
        let old_ts = now - 40 * 86_400 * 1000; // 40 days ago
        let fresh_ts = now - 1 * 86_400 * 1000; // yesterday
        db.store_message_in_channel(&chat("alice", "ancient", old_ts, "global"), "global").unwrap();
        db.store_message_in_channel(&chat("bob", "ancient-but-pinned", old_ts + 1, "global"), "global").unwrap();
        db.store_message_in_channel(&chat("carol", "recent", fresh_ts, "global"), "global").unwrap();
        db.pin_message("global", "bob", "bob", "ancient-but-pinned", old_ts + 1, "admin").unwrap();
        // 0 = keep forever: nothing expires.
        let (up, mem, res, wait) = (temp("window_up"), temp("window_mem"), temp("window_res"), temp("window_wait"));
        let folders = super::super::files::Folders { uploads: &up, members: &mem, resume: &res, waiting: &wait };
        assert_eq!(db.expire_messages_in(0, folders).unwrap(), 0);
        assert_eq!(db.message_count().unwrap(), 3);
        // 30-day window: the un-pinned ancient message goes; pinned + recent stay.
        let removed = db.expire_messages_in(30, folders).unwrap();
        assert_eq!(removed, 1, "only the un-pinned 40-day-old message expires");
        assert_eq!(db.message_count().unwrap(), 2);
    }

    /// ONE YEAR, AND WHAT STAYS (BUG-469): on a new server's own settings, the pass deletes an
    /// ordinary message older than a year; a pinned one and a post in #announcements of the same
    /// age stay (the front page and the Devlog read every release from there), and so does an
    /// ordinary one 300 days old.
    ///
    /// Seen red 2026-12-24 with #announcements not left out of the sweep: "only the ordinary message
    /// older than a year goes / left: \"pinned | this year\"".
    #[test]
    fn a_year_old_message_goes_and_a_pin_and_an_announcement_stay() {
        let db = fresh_db();
        let days_ago = |d: u64| super::super::now_millis() - d * 86_400_000;
        let say = |who: &str, words: &str, at: u64, room: &str| {
            db.store_message_in_channel(&chat(who, words, at, room), room).unwrap();
        };
        say("alice", "ordinary", days_ago(400), "global");
        let pinned_at = days_ago(401);
        say("bob", "pinned", pinned_at, "global");
        say("bot_deploy_bot", "v0.4.2: release notes", days_ago(402), "announcements");
        say("carol", "this year", days_ago(300), "global");
        db.pin_message("global", "bob", "bob", "pinned", pinned_at, "admin").unwrap();
        let (up, mem, res, wait) = (temp("year_up"), temp("year_mem"), temp("year_res"), temp("year_wait"));
        db.run_expiry_sweeps_in(super::super::files::Folders { uploads: &up, members: &mem, resume: &res, waiting: &wait });
        let left: String = db.with_conn(|c| c.query_row("SELECT group_concat(content, ' | ') FROM (SELECT content FROM messages ORDER BY timestamp)", [], |r| r.get(0))).unwrap();
        assert_eq!(left, "v0.4.2: release notes | pinned | this year", "only the ordinary message older than a year goes");
    }

    #[test]
    fn store_and_load_channel_messages_roundtrip() {
        let db = fresh_db();
        let id1 = db.store_message_in_channel(&chat("alice", "first", 100, "global"), "global").unwrap();
        let id2 = db.store_message_in_channel(&chat("bob", "second", 200, "global"), "global").unwrap();
        assert!(id1 > 0 && id2 > id1, "row ids increase");

        let msgs = db.load_channel_messages("global", 50).unwrap();
        assert_eq!(msgs.len(), 2);
        let (c0, mid0) = content_and_id(&msgs[0]);
        let (c1, mid1) = content_and_id(&msgs[1]);
        // Oldest first.
        assert_eq!(c0, "first");
        assert_eq!(c1, "second");
        // message_id injected from the DB row id.
        assert_eq!(mid0, Some(id1), "row id injected as message_id");
        assert_eq!(mid1, Some(id2));
    }

    /// Messages are scoped to their channel — loading one channel never returns
    /// another channel's messages (per-channel isolation).
    #[test]
    fn channel_messages_are_isolated_per_channel() {
        let db = fresh_db();
        db.store_message_in_channel(&chat("alice", "in global", 100, "global"), "global").unwrap();
        db.store_message_in_channel(&chat("alice", "in random",  200, "random"),  "random").unwrap();

        let global = db.load_channel_messages("global", 50).unwrap();
        assert_eq!(global.len(), 1);
        assert_eq!(content_and_id(&global[0]).0, "in global");

        let random = db.load_channel_messages("random", 50).unwrap();
        assert_eq!(random.len(), 1);
        assert_eq!(content_and_id(&random[0]).0, "in random");

        // A channel with no messages returns empty (not an error, not cross-talk).
        assert!(db.load_channel_messages("empty", 50).unwrap().is_empty());
    }

    /// `load_channel_page`'s newest page is the most-recent N oldest-first (a channel opened); a
    /// poll after a cursor returns only newer rows.
    #[test]
    fn load_after_initial_vs_cursor() {
        let db = fresh_db();
        let mut ids = Vec::new();
        for i in 0..5 {
            ids.push(db.store_message_in_channel(&chat("u", &format!("m{i}"), 100 + i as u64, "global"), "global").unwrap());
        }
        // Newest page: most-recent 3, oldest-first.
        let initial = db.load_channel_page("global", Page::Newest, 3, 0).unwrap();
        assert_eq!(initial.messages.len(), 3);
        assert_eq!(content_and_id(&initial.messages[0]).0, "m2");
        assert_eq!(content_and_id(&initial.messages[2]).0, "m4");
        assert_eq!(initial.cursor, *ids.last().unwrap(), "max id advances to newest");

        // Cursor poll: only rows strictly after ids[2] → m3, m4.
        let after = db.load_channel_page("global", Page::After(ids[2]), 50, 0).unwrap();
        assert_eq!(after.messages.len(), 2);
        assert_eq!(content_and_id(&after.messages[0]).0, "m3");
        assert_eq!(content_and_id(&after.messages[1]).0, "m4");
        assert_eq!(after.cursor, ids[4]);
        assert_eq!(after.older, None, "a poll says nothing of what is older");
        // A poll with nothing new keeps the cursor it was given.
        assert_eq!(db.load_channel_page("global", Page::After(ids[4]), 50, 0).unwrap().cursor, ids[4]);
    }

    /// BUG-552: the whole of a channel is reachable by paging back from its newest page, each post
    /// once, in order, and the last page says it holds the first post (`older` 0). Another
    /// channel's posts in between never come along, and a visitor's `since` ends the paging at the
    /// first post they may read.
    ///
    /// Seen red 2026-12-19 with the older page taking the oldest rows before the cursor (`ORDER BY
    /// id ASC` inside): "the three before, oldest first" (left: m0, m1, m2; right: m1, m2, m3).
    /// By time since BUG-580 (`older` is a time); red 2026-12-20 against the pages by row id: "the
    /// page before starts before m4's time / left: Some(9)".
    #[test]
    fn paging_back_reaches_the_first_post() {
        let db = fresh_db();
        let mut ids = Vec::new();
        for i in 0..7u64 {
            ids.push(db.store_message_in_channel(&chat("u", &format!("m{i}"), 100 + i, "announcements"), "announcements").unwrap());
            db.store_message_in_channel(&chat("u", &format!("other{i}"), 100 + i, "global"), "global").unwrap();
        }
        let words = |p: &ChannelPage| p.messages.iter().map(|m| content_and_id(m).0).collect::<Vec<_>>();
        let newest = db.load_channel_page("announcements", Page::Newest, 3, 0).unwrap();
        assert_eq!(words(&newest), ["m4", "m5", "m6"]);
        assert_eq!(newest.older, Some(104), "the page before starts before m4's time");
        assert_eq!(newest.cursor, ids[6], "a poll goes on from the channel's newest row");
        let back = db.load_channel_page("announcements", Page::Before(104), 3, 0).unwrap();
        assert_eq!(words(&back), ["m1", "m2", "m3"], "the three before, oldest first");
        assert_eq!(back.older, Some(101));
        let first = db.load_channel_page("announcements", Page::Before(101), 3, 0).unwrap();
        assert_eq!(words(&first), ["m0"], "the channel's first post");
        assert_eq!(first.older, Some(0), "nothing older: the start of the channel");
        assert_eq!(first.cursor, ids[0]);
        // Before the first post: an empty page, and still the start.
        let none = db.load_channel_page("announcements", Page::Before(100), 3, 0).unwrap();
        assert!(none.messages.is_empty());
        assert_eq!((none.cursor, none.older), (0, Some(0)));
        // A page that exactly reaches the first post says so too (no extra empty read needed).
        assert_eq!(db.load_channel_page("announcements", Page::Before(103), 3, 0).unwrap().older, Some(0));
        // A channel with every post on its newest page is at its start at once.
        assert_eq!(db.load_channel_page("announcements", Page::Newest, 50, 0).unwrap().older, Some(0));
        assert_eq!(db.load_channel_page("empty", Page::Newest, 50, 0).unwrap().older, Some(0));
        // A visitor reads from the time the channel opened to Anyone (m3's time): the paging ends
        // at m3, and nothing older is offered.
        let visitor = db.load_channel_page("announcements", Page::Before(105), 50, 103).unwrap();
        assert_eq!(words(&visitor), ["m3", "m4"]);
        assert_eq!(visitor.older, Some(0));
    }

    /// BUG-580: a channel's pages go by the posts' time, not by the order they were stored. Posts
    /// stored long after they were said (a linked server's earlier posts, copied newest first when
    /// the link comes up) take their place by time on every page, a poll after the newest page
    /// brings none of them again, and a page never ends inside one millisecond, so paging back
    /// reads each post once even where several share a time, and a post deleted meanwhile changes
    /// nothing about where the next page starts.
    ///
    /// Seen red 2026-12-20 against the pages by row id: "by time, whatever order they were stored
    /// in" (left: now0, now1, now2, now3, m6, m5, m4, m3, m2, m1, m0, twin: the posts stored
    /// afterwards came after, newest first).
    #[test]
    fn pages_go_by_time_and_never_split_a_millisecond() {
        let db = fresh_db();
        let mut ids = Vec::new();
        // Said now (times 200..=203), stored first.
        for i in 0..4u64 {
            ids.push(db.store_message_in_channel(&chat("u", &format!("now{i}"), 200 + i, "announcements"), "announcements").unwrap());
        }
        // Said earlier (times 100..=106), stored afterwards, newest first, as filling in stores them;
        // m2 and m3 share their time with a third post, "twin".
        for i in (0..7u64).rev() {
            let at = if i == 3 { 102 } else { 100 + i };
            db.store_message_in_channel(&chat("u", &format!("m{i}"), at, "announcements"), "announcements").unwrap();
        }
        db.store_message_in_channel(&chat("u", "twin", 102, "announcements"), "announcements").unwrap();
        let words = |p: &ChannelPage| p.messages.iter().map(|m| content_and_id(m).0).collect::<Vec<_>>();
        let all = db.load_channel_page("announcements", Page::Newest, 50, 0).unwrap();
        assert_eq!(
            words(&all),
            ["m0", "m1", "m3", "m2", "twin", "m4", "m5", "m6", "now0", "now1", "now2", "now3"],
            "by time, whatever order they were stored in (posts of one time by the order they were stored: m3, m2, twin)"
        );
        let newest = db.load_channel_page("announcements", Page::Newest, 4, 0).unwrap();
        assert_eq!(words(&newest), ["now0", "now1", "now2", "now3"]);
        assert_eq!(newest.older, Some(200));
        let after = db.load_channel_page("announcements", Page::After(newest.cursor), 50, 0).unwrap();
        assert!(after.messages.is_empty(), "the copies stored after the newest page are not brought by a poll again: {:?}", words(&after));
        // Pages of 4 back from there: m6 m5 m4 twin(102), then the rest of 102 comes along.
        let back = db.load_channel_page("announcements", Page::Before(200), 4, 0).unwrap();
        assert_eq!(words(&back), ["m3", "m2", "twin", "m4", "m5", "m6"], "the page takes the whole of its oldest millisecond");
        assert_eq!(back.older, Some(102));
        // The page's oldest posts (u's at 102) are deleted before the next read: the next page starts in the same place.
        assert!(db.delete_message("u", 102).unwrap());
        let first = db.load_channel_page("announcements", Page::Before(102), 4, 0).unwrap();
        assert_eq!(words(&first), ["m0", "m1"], "each post once, to the first");
        assert_eq!(first.older, Some(0));
    }

    /// Threaded replies: a reply stores its parent reference, and the parent's
    /// reply count + the thread fetch reflect it. Drives the thread UI.
    #[test]
    fn thread_replies_are_counted_and_fetchable() {
        let db = fresh_db();
        // Parent message.
        db.store_message_in_channel(&chat("alice", "parent", 100, "global"), "global").unwrap();
        // Two replies referencing (alice, 100).
        db.store_message_in_channel_with_reply(&chat("bob",   "reply 1", 200, "global"), "global", "alice", 100).unwrap();
        db.store_message_in_channel_with_reply(&chat("carol", "reply 2", 300, "global"), "global", "alice", 100).unwrap();
        // An unrelated message that is NOT a reply.
        db.store_message_in_channel(&chat("dave", "noise", 400, "global"), "global").unwrap();

        assert_eq!(db.get_thread_count("alice", 100).unwrap(), 2, "two replies counted");
        assert_eq!(db.get_thread_count("alice", 999).unwrap(), 0, "no replies to a non-parent");

        let thread = db.get_thread("alice", 100, 50).unwrap();
        assert_eq!(thread.len(), 2);
        // (from_key, from_name, content, timestamp, channel_id), oldest first.
        assert_eq!(thread[0].2, "reply 1");
        assert_eq!(thread[1].2, "reply 2");
        assert_eq!(thread[0].4, "global", "thread rows carry their channel");
    }

    /// Non-Chat variants are not persisted by the channel store (it returns 0
    /// and inserts nothing) — only Chat rows belong in the message log.
    #[test]
    fn non_chat_message_is_not_persisted() {
        let db = fresh_db();
        let sys = RelayMessage::System { message: "server notice".to_string() };
        let id = db.store_message_in_channel(&sys, "global").unwrap();
        assert_eq!(id, 0, "System message is not stored via the channel path");
        assert!(db.load_channel_messages("global", 50).unwrap().is_empty());
    }

}
