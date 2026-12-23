//! What a mute stops, in one place (BUG-676, 2026-12-22; docs/design/chat-access.md section 8).
//!
//! A muted person may still read all they could before, take down what they wrote, and write to this
//! server's admins and moderators. They may not put words, a reaction or their voice before anyone
//! else here. Until 2026-12-22 only a new chat line and a direct message asked: a muted person could
//! change an old line to say anything, react, comment, review, speak in every voice room, and call
//! people they could not write to.
//!
//! [`refused`] is asked once for every message a socket sends, before anything acts on it (relay.rs,
//! beside the features' own gate), by the message's type, so it holds whichever way the message is
//! read after it. Five places ask for themselves because they decide more: a direct message
//! (msg_handlers.rs `handle_dm_put` lets an appeal through), a voice room and a live stream
//! (voice_access.rs, live.rs: both also end it for whoever is muted meanwhile), a call's signals
//! (reach.rs) and the market (market_access.rs, which leaves out what they already offer).

use crate::relay::handlers::msg_handlers::is_staff_role;
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::Storage;

/// What a muted person is told, whatever they tried.
pub const WORDS: &str = "You are muted on this server: you can read, but not post, react, call or speak here. Write to one of its admins or moderators to ask about it.";

/// The messages that put someone's words, reaction or picture before others. Not here on purpose:
/// taking something down, a person's own settings and profile, and all that only reads.
const POSTS: [&str; 15] = [
    "chat",
    "edit",
    "reaction",
    "stream_chat",
    "stream_start",
    "task_create",
    "task_update",
    "task_comment",
    "project_create",
    "project_update",
    "listing_create",
    "listing_update",
    "review_create",
    "skill_verify_request",
    "skill_verify_response",
];

/// Whether `key` is muted here: by a moderator, or (a mute from before v0.246) by the role of that name.
pub fn muted(db: &Storage, key: &str) -> bool {
    db.is_muted(key).unwrap_or(false) || db.get_role(key).unwrap_or_default() == "muted"
}

/// Why `key` is not to be heard or seen by everyone here, in the words they are told: banned, or muted.
/// What a voice room and a live stream ask, at the start and again while it goes on.
pub fn silenced(db: &Storage, key: &str) -> Option<&'static str> {
    if db.is_banned(key).unwrap_or(true) {
        return Some("You are banned from this server.");
    }
    muted(db, key).then_some(WORDS)
}

/// Whether a mute keeps `key` from calling `to` or sending them a trade: from anyone but this server's
/// admins and moderators, the people an appeal goes to, and their own other devices.
pub fn keeps_from(db: &Storage, key: &str, to: &str) -> bool {
    key != to && muted(db, key) && !is_staff_role(&db.get_role(to).unwrap_or_default())
}

/// Whether the message `raw` from `key` stops here because they are muted; they are told so.
pub fn refused(state: &RelayState, key: &str, raw: &serde_json::Value) -> bool {
    let field = |name: &str| raw.get(name).and_then(|v| v.as_str()).unwrap_or("");
    let stops = match field("type") {
        "voice_call" => field("action") == "ring" && keeps_from(&state.db, key, field("to")),
        "trade_request" => keeps_from(&state.db, key, field("target_key")),
        kind => POSTS.contains(&kind) && muted(&state.db, key),
    };
    if stops {
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: key.to_string(), message: WORDS.to_string() });
    }
    stops
}

#[cfg(test)]
#[path = "mute_tests.rs"]
mod tests;
