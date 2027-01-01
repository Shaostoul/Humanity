//! The registry's channel access actions (2026-11-02, docs/design/chat-access.md): `channels.list`
//! (every channel with who can read it, who can post, its longest line and its pinned text),
//! `channels.access` (set who can read and post), `channels.length` (set its longest line, GitHub
//! #85, 2026-12-21), `channels.pinned_text` (the text at its top, 2026-12-24), `channels.keep` (how
//! long it keeps its messages, or the whole server's time, 2026-12-24) and `channels.heading` (what it stands under, 2026-12-24)
//! and `channels.order` (the whole list's order, 2026-12-25). The website's Server settings page draws its Channels panel from these, and an AI can list and run them; the
//! desktop app's Server Settings > Channels sets the same levels through `channel_update`, and moves a channel
//! with `channels.order`.

use std::sync::Arc;

use serde_json::{json, Value};

use humanity_protocol::chat_access::{normalized_post, PostLevel, ReadLevel};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::{RelayMessage, RelayState};

/// What the Channels panel draws: each channel's id, name, read and post levels, in the sidebar's
/// order, and the words each level is sent as.
pub fn view(state: &RelayState) -> Value {
    let channels: Vec<Value> = state
        .db
        .list_channels_whole()
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name, _desc, (read, post), heading, _voice)| {
            let max_chars = state.db.channel_max_chars(&id);
            let pinned_text = state.db.channel_pinned_text(&id);
            let keep_minutes = state.db.channel_keep_minutes(&id);
            json!({ "id": id, "name": name, "read_level": read.as_str(), "post_level": normalized_post(read, post).as_str(), "max_chars": max_chars, "pinned_text": pinned_text, "keep_minutes": keep_minutes, "heading": heading })
        })
        .collect();
    json!({
        "channels": channels,
        "read_levels": ReadLevel::ALL.iter().map(|l| l.as_str()).collect::<Vec<_>>(),
        "post_levels": PostLevel::ALL.iter().map(|l| l.as_str()).collect::<Vec<_>>(),
        "max_chars_ceiling": humanity_protocol::chat_access::CHANNEL_LINE_CEILING,
        "pinned_text_ceiling": humanity_protocol::chat_access::PINNED_TEXT_CEILING,
        "heading_ceiling": humanity_protocol::chat_access::HEADING_CEILING,
        "server_keep_minutes": state.db.get_server_settings().unwrap_or_default().message_keep_minutes,
    })
}

/// `channels.list`
pub async fn list(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let data = view(&state);
    let n = data["channels"].as_array().map_or(0, |c| c.len());
    Ok(Ran::said(format!("{n} channel{}.", if n == 1 { "" } else { "s" })).with_data(data))
}

/// `channels.access`: set who can read a channel and who can post in it.
pub async fn access(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let id = inputs.text("channel").map(|c| c.trim_start_matches('#').to_lowercase()).unwrap_or_default();
    let read = inputs.text("read").as_deref().and_then(ReadLevel::parse);
    let post = inputs.text("post").as_deref().and_then(PostLevel::parse);
    let (Some(read), Some(post)) = (read, post) else {
        return Err(Refusal::bad("Who can read is anyone, members or verified; who can post is members, verified or mods."));
    };
    match state.db.set_channel_access(&id, read, post) {
        Ok(true) => {
            crate::relay::handlers::broadcast::broadcast_channel_list(&state);
            let post = normalized_post(read, post);
            let said = format!("#{id}: read by {}, posted in by {}.", read.as_str(), post.as_str());
            let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("Channel {said}") });
            Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&state)))
        }
        Ok(false) => Err(Refusal::not_found(format!("There is no channel #{id}."))),
        Err(e) => Err(Refusal::with(axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {e}"))),
    }
}

/// `channels.length`: set the longest line anyone may post in a channel, replacing each poster's
/// role limit there (GitHub #85, 2026-12-21); 0 gives each poster's role limit back. Kept at most
/// `CHANNEL_LINE_CEILING`.
pub async fn length(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let id = inputs.text("channel").map(|c| c.trim_start_matches('#').to_lowercase()).unwrap_or_default();
    let Some(n) = inputs.number("max_chars").filter(|n| *n >= 0) else {
        return Err(Refusal::bad("The longest line is a whole number of characters: 0 for each person's role limit."));
    };
    let n = (n as usize).min(humanity_protocol::chat_access::CHANNEL_LINE_CEILING) as u32;
    match state.db.set_channel_max_chars(&id, n) {
        Ok(true) => {
            crate::relay::handlers::broadcast::broadcast_channel_list(&state);
            let said = if n == 0 { format!("#{id}: each person's role limit.") } else { format!("#{id}: lines up to {n} characters.") };
            Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&state)))
        }
        Ok(false) => Err(Refusal::not_found(format!("There is no channel #{id}."))),
        Err(e) => Err(Refusal::with(axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {e}"))),
    }
}

/// `channels.pinned_text`: set the text pinned at the top of a channel (2026-12-24,
/// docs/design/chat-channels.md section 8); empty takes it away. Kept at most `PINNED_TEXT_CEILING`.
pub async fn pinned_text(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let id = inputs.text("channel").map(|c| c.trim_start_matches('#').to_lowercase()).unwrap_or_default();
    let text = inputs.text("text").unwrap_or_default();
    match state.db.set_channel_pinned_text(&id, &text) {
        Ok(true) => {
            crate::relay::handlers::broadcast::broadcast_channel_list(&state);
            let said = if text.trim().is_empty() { format!("#{id}: nothing pinned at its top.") } else { format!("#{id}: the text pinned at its top is changed.") };
            Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&state)))
        }
        Ok(false) => Err(Refusal::not_found(format!("There is no channel #{id}."))),
        Err(e) => Err(Refusal::with(axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {e}"))),
    }
}

/// `channels.heading`: put a channel under a heading in the list of rooms (2026-12-24,
/// docs/design/chat-channels.md section 10); empty takes it out. Kept at most `HEADING_CEILING`.
pub async fn heading(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let id = inputs.text("channel").map(|c| c.trim_start_matches('#').to_lowercase()).unwrap_or_default();
    match state.db.set_channel_heading(&id, &inputs.text("heading").unwrap_or_default()) {
        Ok(true) => {
            crate::relay::handlers::broadcast::broadcast_channel_list(&state);
            let under = state.db.channel_heading(&id);
            let said = if under.is_empty() { format!("#{id}: under no heading.") } else { format!("#{id}: under \"{under}\".") };
            Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&state)))
        }
        Ok(false) => Err(Refusal::not_found(format!("There is no channel #{id}."))),
        Err(e) => Err(Refusal::with(axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {e}"))),
    }
}

/// `channels.order`: put the channels in this order, by their ids with spaces between them (2026-12-25). The whole
/// list at once, so what an admin saw when they moved one is what everybody gets; a channel it does not name (made
/// meanwhile) stands after them.
pub async fn order(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let ids: Vec<String> = inputs.text("order").unwrap_or_default().split_whitespace().map(|c| c.trim_start_matches('#').to_lowercase()).collect();
    if ids.is_empty() {
        return Err(Refusal::bad("Name the channels in the order they should stand, with spaces between them."));
    }
    if let Some(id) = ids.iter().find(|id| !state.db.channel_exists(id).unwrap_or(false)) {
        return Err(Refusal::not_found(format!("There is no channel #{id}.")));
    }
    if let Err(e) = state.db.set_channel_order(&ids) {
        return Err(Refusal::with(axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {e}")));
    }
    crate::relay::handlers::broadcast::broadcast_channel_list(&state);
    let said = "The channels stand in a new order.";
    Ok(Ran::said(said).logged_as(said).with_data(view(&state)))
}

/// `channels.keep`: how long a channel keeps its messages (2026-12-24, docs/design/chat-channels.md
/// section 9), in minutes: 0 forever, below 0 as the server. With no channel named it is the
/// server's own time, for every channel without one. A shorter time holds at once.
pub async fn keep(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    use humanity_protocol::keep_time::{room_time, server_time, Unit};
    let id = inputs.text("channel").map(|c| c.trim_start_matches('#').to_lowercase());
    let Some(minutes) = inputs.number("minutes") else {
        return Err(Refusal::bad("How long is a whole number of minutes: 0 keeps the messages forever."));
    };
    let for_how_long = |minutes: i64| match Unit::of(minutes) {
        (_, 0) => "forever".to_string(),
        (Unit::Minutes, n) => format!("for {n} minute{}", if n == 1 { "" } else { "s" }),
        (Unit::Hours, n) => format!("for {n} hour{}", if n == 1 { "" } else { "s" }),
        (Unit::Days, n) => format!("for {n} day{}", if n == 1 { "" } else { "s" }),
    };
    let failed = |e: rusqlite::Error| Refusal::with(axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {e}"));
    let said = match &id {
        Some(id) => {
            if !state.db.set_channel_keep_minutes(id, minutes).map_err(failed)? {
                return Err(Refusal::not_found(format!("There is no channel #{id}.")));
            }
            crate::relay::handlers::broadcast::broadcast_channel_list(&state);
            match room_time(minutes) {
                Some(m) => format!("#{id}: messages are kept {}.", for_how_long(m)),
                None => format!("#{id}: messages are kept as long as the server keeps them."),
            }
        }
        None if minutes < 0 => return Err(Refusal::bad("The server's own time is 0 (forever) or a number of minutes.")),
        None => {
            let mut settings = state.db.get_server_settings().map_err(failed)?;
            settings.message_keep_minutes = server_time(minutes);
            state.db.set_server_settings(&settings, &caller.key).map_err(failed)?;
            let said = format!("Rooms without a time of their own keep their messages {}.", for_how_long(settings.message_keep_minutes));
            let _ = state.broadcast_tx.send(RelayMessage::ServerSettingsState { settings, target: None });
            said
        }
    };
    crate::relay::handlers::keep_time::sweep_rooms(&state).await;
    Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&state)))
}
