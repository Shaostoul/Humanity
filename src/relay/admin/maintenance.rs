//! Cleaning up (2026-12-25): empty one channel or all of them, free the names nobody uses, and clear the decided
//! reports (`maintenance.wipe`, `maintenance.wipe_all`, `maintenance.names_cleanup`, `members.reports_clear`). Server
//! Settings > Clean up and the chat's `/wipe`, `/wipe-all`, `/gc` and `/reports-clear` do the same thing here.
//!
//! Until then they were chat commands only: `/wipe` emptied whichever channel was open in the chat, and what became
//! of any of them was said among the chat's messages.

use std::sync::Arc;

use serde_json::json;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::files::Folders;

/// "1 message", "2 messages".
fn messages(n: usize) -> String {
    format!("{n} message{}", if n == 1 { "" } else { "s" })
}

/// Delete every message of `channel`, or of all channels, and say so to everybody here.
fn empty(state: &RelayState, channel: Option<&str>) -> Result<usize, Refusal> {
    let gone = match channel {
        Some(id) => state.db.wipe_channel_messages_in(id, Folders::live()),
        None => state.db.wipe_messages_in(Folders::live()),
    };
    let gone = gone.map_err(|e| {
        tracing::error!("Emptying {} failed: {e}", channel.unwrap_or("every channel"));
        Refusal::failed("The messages could not be deleted; the server's log says why.")
    })?;
    let what = channel.map_or_else(|| "Every channel was".to_string(), |id| format!("#{id} was"));
    let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("🧹 {what} emptied by an admin ({}).", messages(gone)) });
    tracing::info!("An admin deleted {} of {}", messages(gone), channel.unwrap_or("every channel"));
    Ok(gone)
}

/// `maintenance.wipe`: one channel, by its id.
pub async fn wipe(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let id = inputs.text("channel").map(|c| c.trim_start_matches('#').to_lowercase()).unwrap_or_default();
    if !state.db.list_channels_whole().unwrap_or_default().iter().any(|c| c.0 == id) {
        return Err(Refusal::not_found(format!("There is no channel called \"{id}\" here.")));
    }
    emptied(&state, Some(&id))
}

/// Empty `channel`, or all of them, and say how many messages went.
fn emptied(state: &RelayState, channel: Option<&str>) -> Result<Ran, Refusal> {
    let gone = empty(state, channel)?;
    let what = channel.map_or_else(|| "Every channel".to_string(), |id| format!("#{id}"));
    Ok(Ran::said(format!("{what} is empty now: {} deleted.", messages(gone))).with_data(json!({ "gone": gone })))
}

/// `maintenance.wipe_all`
pub async fn wipe_all(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    emptied(&state, None)
}

/// `maintenance.names_cleanup`
pub async fn names_cleanup(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let freed = crate::relay::handlers::role_commands::free_unused_names(&state).await.map_err(Refusal::failed)?;
    let words = match freed.len() {
        0 => "Nothing to do: every name here was used in the last 90 days.".to_string(),
        n => format!("{n} name{} freed: {}", if n == 1 { "" } else { "s" }, freed.join(", ")),
    };
    // The log says how many, never whose (storage/admin_log.rs).
    Ok(Ran::said(words).logged_as(format!("Freed {} unused name(s).", freed.len())).with_data(json!({ "freed": freed.len() })))
}

/// `members.reports_clear`
pub async fn reports_clear(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let gone = crate::relay::handlers::reports::clear_decided(&state).map_err(Refusal::failed)?;
    Ok(Ran::said(format!("{gone} decided report{} deleted. Open reports stay until somebody decides them.", if gone == 1 { "" } else { "s" })).with_data(json!({ "gone": gone })))
}

/// `/wipe` (of `channel`, the one it is typed in) and `/wipe-all` from `me`: the words for them alone.
pub async fn command(state: &Arc<RelayState>, me: &str, cmd: &str, channel: &str) -> String {
    let role = state.db.get_role(me).unwrap_or_default();
    if !crate::relay::handlers::msg_handlers::is_admin_role(&role) {
        return "Only admins can wipe messages.".into();
    }
    let of = if channel.is_empty() { humanity_protocol::chat_access::MAIN_CHANNEL } else { channel };
    let (action, ran) = match cmd {
        "/wipe" => ("maintenance.wipe", emptied(state, Some(of))),
        _ => ("maintenance.wipe_all", emptied(state, None)),
    };
    super::log_run(state, me, action, &ran);
    ran.map_or_else(|r| r.message, |r| r.message)
}

#[cfg(test)]
#[path = "maintenance_tests.rs"]
mod tests;
