//! The checks a channel chat line meets before it is posted, after the mute and shared-room ban
//! checks: a new account's wait, the length limit (the channel's own when it has one, else the
//! role's), the send limiter (chat_rate.rs) and, where the channel has no limit of its own, the
//! server-wide length limit, in that order. Moved out of relay.rs's chat arm unchanged on
//! 2026-10-24, under the file-size ratchet (tests/file_size_ratchet.rs).
//!
//! Each refusal tells the sender as `chat_refused` with the line's timestamp and a reason:
//! - `too_long` with the limit, and in words (a `Private` message): their own copy is marked "Not sent"
//!   (gui/pages/chat/line_limit.rs, web/chat/app.js `markLineNotSent`).
//! - `new_account_wait` and `too_fast` with the seconds until the same line is taken (`wait_s`), and
//!   nothing else: their app counts them down and sends it by itself (gui/pages/chat/outbox.rs,
//!   web/chat/chat-outbox.js). Until 2027-01-01 a newcomer read "Not sent" in red under their first words,
//!   and had to guess when to try again (BUG-949). A command has no line in the chat, so its wait is said in words.

use std::sync::Arc;

use crate::relay::relay::{RelayMessage, RelayState};

/// v0.280.0 anti-spam: time-gate new identities from posting in public channels for the first
/// NEW_IDENTITY_GRACE_SECS seconds after their first name registration. DMs are not gated
/// (already 1-to-1 + E2EE; no broadcast amplification). Bots (`bot_*`) bypass: they auth via
/// bot_secret and the operator controls onboarding. The grace period is long enough to deter
/// scripted flooding but short enough that a real user clicking through onboarding rarely hits
/// it (a few seconds of "read the welcome message" already exceeds it).
const NEW_IDENTITY_GRACE_SECS: i64 = 60;

/// Whether `key`'s chat line `content` in `channel`, sent at `timestamp` by someone whose role is
/// `role`, is refused. When it is, the sender has been told why.
pub async fn refused(state: &Arc<RelayState>, key: &str, role: &str, channel: &str, content: &str, timestamp: u64) -> bool {
    // A command skips the wait alone: relay.rs answers it to the sender and posts nothing, so there is
    // no room to flood. Held to it, someone's first `/nick` was refused for a minute (2026-12-22).
    let words_to_post = humanity_core::chat_commands::typed(content).is_none();
    if let Some(wait) = new_account_wait(state, key).filter(|_| words_to_post) {
        tell_wait(state, key, timestamp, "new_account_wait", wait as u64);
        return true;
    }

    // A channel's own longest line (GitHub #85, 2026-12-21: a first-time visitor's 2,170-character
    // review could not be posted in #feedback, where newcomers are asked for feedback, because
    // their role allows 280 and no line past 2,000 went anywhere). Where a channel has one it
    // replaces the role's limit and the server-wide one; an admin sets it in Server Settings >
    // Channels, and #feedback's is the Bugs page's 10,000 (data/server/default_channels.json).
    let own = state.db.channel_max_chars(channel) as usize;
    if own > 0 {
        let len = content.chars().count();
        if len > own {
            let words = format!("Message rejected: {len} chars exceeds this channel's limit of {own}. (An admin can change it in Server Settings → Channels.)");
            tell_limit(state, key, words, timestamp, own, true);
            return true;
        }
        return too_fast(state, key, role, timestamp, words_to_post).await;
    }

    // v0.200.0: enforce per-role message length limits. Reject (don't truncate) so the user knows
    // their message wasn't fully delivered. v0.262 (R4): the limit is OWNED by the role itself (no
    // server_settings tier hop); role_def() falls back to the safe default-deny role for unknown
    // ids. Counted in characters, as the apps count (line_limit.rs `over_from`).
    let limit = state.db.role_def(role).max_chars as usize;
    let len = content.chars().count();
    if len > limit {
        let words = format!(
            "Message rejected: {} chars exceeds your role's limit of {}. \
             (Your role: {}; an admin can change it in Server Settings → Roles.)",
            len,
            limit,
            if role.is_empty() { "unverified" } else { role },
        );
        tell_limit(state, key, words, timestamp, limit, false);
        return true;
    }

    // Channel chat's send limiter (handlers/chat_rate.rs); bots and admins skip it.
    if too_fast(state, key, role, timestamp, words_to_post).await {
        return true;
    }

    // Enforce max message length (admins: 10000, others: 2000). Quotes (lines starting with "> ")
    // are exempt.
    let char_limit: usize = if super::msg_handlers::is_admin_role(role) { 10_000 } else { 2_000 };
    let user_text_len: usize = content.lines().filter(|l| !l.starts_with("> ")).map(|l| l.len() + 1).sum();
    if user_text_len > char_limit + 1 {
        let words = format!("Message too long ({} chars, max {}). Please shorten it.", user_text_len.saturating_sub(1), char_limit);
        tell_limit(state, key, words, timestamp, char_limit, false);
        return true;
    }
    false
}

/// The longest line someone whose role is `role` may have in `channel` (GitHub #85, 2026-12-21): the
/// channel's own limit where it has one, else the lower of the role's own and the server-wide one
/// (10,000 for an admin, else 2,000), the limits [`refused`] holds a new line to. Asked for an edit
/// ([`edit_refused`]).
pub fn line_limit(state: &RelayState, role: &str, channel: &str) -> usize {
    let own = state.db.channel_max_chars(channel) as usize;
    if own > 0 {
        return own;
    }
    let server = if super::msg_handlers::is_admin_role(role) { 10_000 } else { 2_000 };
    (state.db.role_def(role).max_chars.max(0) as usize).min(server)
}

/// Whether `key`'s edit of one of their lines in `channel` to `content` is refused for its length:
/// empty, or past [`line_limit`], counted in characters as a new line is. When it is, they have been
/// told why. (GitHub #85, 2026-12-21.) Before, an edit took 1 to 2,000 bytes from anyone but an
/// admin, whatever their role or the room allowed: past a newcomer's own 280 (a short line could be
/// edited to 2,000 characters), and short of #feedback's 10,000 (a long review there could not be
/// edited at all). Both the edit frame and `/edit` ask this (relay.rs).
pub fn edit_refused(state: &RelayState, key: &str, role: &str, channel: &str, content: &str) -> bool {
    let limit = line_limit(state, role, channel);
    let len = content.chars().count();
    if len > 0 && len <= limit {
        return false;
    }
    let message = format!("Edit failed: message must be 1-{limit} characters.");
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: key.to_string(), message });
    true
}

/// The seconds a new identity still waits before posting in public channels, or None.
fn new_account_wait(state: &RelayState, key: &str) -> Option<i64> {
    if key.starts_with("bot_") {
        return None;
    }
    let reg_at_ms = state.db.first_registered_at_for_key(key).ok().flatten()?;
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
    let age_secs = (now_ms - reg_at_ms) / 1000;
    (age_secs >= 0 && age_secs < NEW_IDENTITY_GRACE_SECS).then(|| (NEW_IDENTITY_GRACE_SECS - age_secs).max(1))
}

/// Whether `key` writes faster than they may (chat_rate.rs). When they do, they have been told how long to wait: with
/// their line (`words_to_post`), or in words for a command.
async fn too_fast(state: &Arc<RelayState>, key: &str, role: &str, timestamp: u64, words_to_post: bool) -> bool {
    let Err(wait) = crate::relay::handlers::chat_rate::take(state, key, role).await else { return false };
    if words_to_post {
        tell_wait(state, key, timestamp, "too_fast", wait);
    } else {
        let message = format!("⏳ Slow down! Please wait {wait} more second{}.", if wait == 1 { "" } else { "s" });
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: key.to_string(), message });
    }
    true
}

/// Tells the sender their line is taken in `wait_s` seconds.
fn tell_wait(state: &RelayState, key: &str, timestamp: u64, reason: &str, wait_s: u64) {
    let _ = state.broadcast_tx.send(RelayMessage::ChatRefused { to: key.to_string(), timestamp, reason: reason.to_string(), limit: None, channel_limit: false, wait_s: Some(wait_s) });
}

/// Tells the sender their line was too long. `channel_limit`: for the channel's own limit, which the apps
/// keep as the room's, not as the sender's everywhere.
fn tell_limit(state: &RelayState, key: &str, words: String, timestamp: u64, limit: usize, channel_limit: bool) {
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: key.to_string(), message: words });
    let _ = state.broadcast_tx.send(RelayMessage::ChatRefused { to: key.to_string(), timestamp, reason: "too_long".to_string(), limit: Some(limit), channel_limit, wait_s: None });
}

#[cfg(test)]
#[path = "chat_gate_tests.rs"]
mod tests;
