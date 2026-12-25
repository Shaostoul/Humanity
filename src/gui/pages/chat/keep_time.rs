//! A room's keep time in the chat (2026-12-24, docs/design/chat-channels.md section 9): the words
//! above the box you type in, and the lines that leave the screen when their time is up. The server
//! deletes them (relay/storage/keep_time.rs) and says which; nothing is counted down here, since this
//! device's clock may be wrong.

use crate::gui::widgets::keep_time as times;
use crate::gui::{ChatChannel, ChatMessage, ChatPin, GuiState};

/// How long `ch` keeps its messages, for the line above the box; None while the server has not told
/// this app its settings (it does at every sign-in) and the room has no time of its own.
pub(crate) fn kept_here(state: &GuiState, ch: &ChatChannel) -> Option<String> {
    let server = state.servers.server_settings.as_ref().map(|s| s.message_keep_minutes);
    ch.keep_minutes.or(server).map(times::room_line)
}

/// The server deleted what was past its room's time (`messages_expired`): take the lines sent before
/// `before` in `channel` off the screen. An empty `channel` is every room without a time of its own.
/// A pinned line stays, as it does on the server, and so does a line that is this device's own (the
/// app's words, a direct message, a group).
pub(crate) fn take_off(messages: &mut Vec<ChatMessage>, channels: &[ChatChannel], pins: &std::collections::HashMap<String, Vec<ChatPin>>, frame: &serde_json::Value) {
    let (Some(channel), Some(before)) = (frame.get("channel").and_then(|v| v.as_str()), frame.get("before").and_then(|v| v.as_u64())) else { return };
    messages.retain(|m| {
        let Some(room) = channels.iter().find(|c| c.id == m.channel) else { return true };
        let named = if channel.is_empty() { room.keep_minutes.is_none() } else { room.id == channel };
        let pinned = || pins.get(&room.id).is_some_and(|p| p.iter().any(|p| p.original_timestamp == m.timestamp_ms));
        !(named && m.origin.is_network() && m.timestamp_ms < before && !pinned())
    });
}

#[cfg(test)]
#[path = "keep_time_tests.rs"]
mod tests;
