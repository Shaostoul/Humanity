//! How long each room keeps its messages (docs/design/chat-channels.md section 9), and the clean-up
//! that deletes the ones past their time. The rules both sides share are
//! `humanity_protocol::keep_time`: minutes, 0 for ever, a room without a time of its own as the
//! server.
//!
//! WHAT GOES WITH A MESSAGE past its time: its files with their poster pictures (BUG-256), its
//! reactions, and its words in the log linked servers catch up from (`federation_outbox`, which is
//! kept for days: without this a room that keeps minutes would keep them there). WHAT STAYS: a pinned
//! message (a pin is an explicit "keep this").
//!
//! WHERE A COPY CAN STAY LONGER, said in Server Settings' words: a backup of the database made while
//! the message was still here, until that backup ages out, and a linked server's copy of a shared
//! room, which goes by that server's own time.

use humanity_protocol::keep_time;

use super::Storage;

/// Rooms that keep their messages at most this long are cleaned about once a minute
/// ([`Storage::expire_short_rooms_in`], relay/mod.rs); longer ones with everything else, every six
/// hours (expiry.rs). Six hours late on a room that keeps two days is little; on one that keeps ten
/// minutes it would make the setting mean nothing.
pub const SHORT: i64 = keep_time::DAY;

/// What the clean-up took: every unpinned message sent before `before` (milliseconds) in `room`, or,
/// when that is empty, in every room without a time of its own. The apps are told, so the lines leave
/// their screens too (`RelayMessage::MessagesExpired`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expired {
    pub room: String,
    pub before: u64,
    pub removed: usize,
}

impl Storage {
    /// The room's own time in minutes (0: for ever), or None when it follows the server's, or there
    /// is no such room.
    pub fn channel_keep_minutes(&self, id: &str) -> Option<i64> {
        self.with_read_conn(|conn| conn.query_row("SELECT keep_minutes FROM channels WHERE id = ?1", [id], |row| row.get::<_, Option<i64>>(0)))
            .ok()
            .flatten()
            .and_then(keep_time::room_time)
    }

    /// Give the room a time of its own, or take it away (below 0: as the server). False when there is
    /// no such room. Nothing is deleted here: the caller runs the clean-up.
    pub fn set_channel_keep_minutes(&self, id: &str, minutes: i64) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| Ok(conn.execute("UPDATE channels SET keep_minutes = ?1 WHERE id = ?2", rusqlite::params![keep_time::room_time(minutes), id])? > 0))
    }

    /// How long this server keeps the messages of `room`, in minutes (0: for ever).
    pub fn room_kept(&self, room: &str) -> i64 {
        keep_time::kept(self.channel_keep_minutes(room), self.get_server_settings().unwrap_or_default().message_keep_minutes)
    }

    /// Delete every message past its room's time, for a server that keeps `server` minutes.
    pub fn expire_rooms_in(&self, server: i64, folders: super::files::Folders) -> Result<Vec<Expired>, rusqlite::Error> {
        self.expire_rooms_up_to(server, i64::MAX, folders)
    }

    /// The same for the rooms that keep their messages at most [`SHORT`], with this server's own
    /// settings: the pass that runs every minute. A read each while nothing is due.
    pub fn expire_short_rooms_in(&self, folders: super::files::Folders) -> Result<Vec<Expired>, rusqlite::Error> {
        self.expire_rooms_up_to(self.get_server_settings()?.message_keep_minutes, SHORT, folders)
    }

    fn expire_rooms_up_to(&self, server: i64, longest: i64, folders: super::files::Folders) -> Result<Vec<Expired>, rusqlite::Error> {
        let rooms: Vec<(String, Option<i64>)> = self.with_read_conn(|conn| {
            let mut stmt = conn.prepare("SELECT id, keep_minutes FROM channels")?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect()
        })?;
        // A default room that is gone keeps the time it comes with (default_channels.json): somebody
        // deleted #announcements' row, and the front page still shows its posts by their room's name.
        let gone = crate::relay::default_channels::all().iter().filter(|c| !rooms.iter().any(|(id, _)| *id == c.id));
        let gone: Vec<(String, Option<i64>)> = gone.map(|c| (c.id.clone(), c.keep_minutes.and_then(keep_time::room_time))).collect();
        // A room at a time, so each is one look in its own index; "" is every room without a time.
        let mut times: Vec<(String, i64)> = rooms.into_iter().chain(gone).filter_map(|(id, own)| Some((id, own?))).collect();
        let own = serde_json::json!(times.iter().map(|(id, _)| id).collect::<Vec<_>>()).to_string();
        times.push((String::new(), keep_time::server_time(server)));
        let now = super::now_millis();
        let mut taken = Vec::new();
        for (room, minutes) in times {
            if minutes <= 0 || minutes > longest {
                continue;
            }
            let before = now.saturating_sub(minutes as u64 * 60_000);
            let removed = self.expire_room(&room, &own, before, folders)?;
            if removed > 0 {
                taken.push(Expired { room, before, removed });
            }
        }
        Ok(taken)
    }

    /// Delete the unpinned messages of `room` sent before `before`, and what goes with them (the
    /// top of this file), in one transaction; their files after it. How many went. An empty `room` is
    /// every room but `own`, the ones with a time of their own (a JSON list).
    fn expire_room(&self, room: &str, own: &str, before: u64, folders: super::files::Folders) -> Result<usize, rusqlite::Error> {
        let before = before as i64;
        let which = if room.is_empty() { own } else { room };
        let at: &[&dyn rusqlite::ToSql] = &[&before, &which];
        // `?2` is in both, so one list of values serves every statement.
        let in_room = |column: &str| {
            if room.is_empty() {
                format!("COALESCE({column}, '') NOT IN (SELECT value FROM json_each(?2))")
            } else {
                format!("{column} = ?2")
            }
        };
        // Pins are keyed (from_key, original_timestamp), not id.
        let due = format!(
            "messages.timestamp < ?1 AND {} AND NOT EXISTS (
                 SELECT 1 FROM pinned_messages p WHERE p.from_key = messages.from_key AND p.original_timestamp = messages.timestamp)",
            in_room("messages.channel_id")
        );
        // The traces of copies removed here (federation_log.rs `fed_stamps_known`) go once they are
        // older than the room keeps: filling in never copies what is older. One from before traces
        // named their room stays: it may be of a room that keeps everything.
        let traces = format!("stamp < ?1 AND channel <> '' AND {}", in_room("channel"));
        let any: bool = self.with_read_conn(|conn| {
            conn.query_row(&format!("SELECT EXISTS (SELECT 1 FROM messages WHERE {due}) OR EXISTS (SELECT 1 FROM fed_removed WHERE {traces})"), at, |r| r.get(0))
        })?;
        if !any {
            return Ok(0);
        }
        let (removed, departed) = self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let departed = super::channels::departing(&tx, &format!("SELECT from_key, content FROM messages WHERE {due} AND instr(content, '/uploads/') > 0"), at)?;
            // First, while the messages can still be asked for: their words in the linked servers' log.
            tx.execute(
                &format!(
                    "UPDATE federation_outbox SET frame = '', kind = 'scrubbed' WHERE kind IN ('chat', 'edit') AND EXISTS (
                         SELECT 1 FROM messages WHERE messages.from_key = federation_outbox.author AND messages.timestamp = federation_outbox.stamp AND {due})"
                ),
                at,
            )?;
            let removed = tx.execute(&format!("DELETE FROM messages WHERE {due}"), at)?;
            // After it: deleting a copy leaves a trace (the trigger `fed_copy_removed`), and time
            // running out is no removal.
            tx.execute(&format!("DELETE FROM fed_removed WHERE {traces}"), at)?;
            // A message is found by its time alone: a reaction to a linked server's copy names its
            // poster in the app's own way.
            tx.execute(
                &format!(
                    "DELETE FROM reactions WHERE target_timestamp < ?1 AND {}
                         AND NOT EXISTS (SELECT 1 FROM messages m WHERE m.timestamp = reactions.target_timestamp)",
                    in_room("channel")
                ),
                at,
            )?;
            tx.commit()?;
            if removed > 0 {
                self.wal_truncate(conn);
            }
            Ok::<_, rusqlite::Error>((removed, departed))
        })?;
        self.delete_files_of_deleted_messages_in(&departed, folders);
        Ok(removed)
    }
}

#[cfg(test)]
#[path = "keep_time_tests.rs"]
mod tests;
