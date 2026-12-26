//! Who may join (2026-12-25): whether new people can sign up (`registration.status`, `registration.open`) and a code
//! that lets one person in while they can't (`registration.invite`). Server Settings > Security and the chat's
//! `/lockdown` and `/invite` both come here.
//!
//! Until then both were chat commands only: the page's button turned a switch over without knowing how it stood,
//! and the code turned up among the chat's messages.

use std::sync::Arc;

use serde_json::{json, Value};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::{registration_default_open, RelayMessage, RelayState};

/// How long an invite code lasts, in hours (storage `create_invite_code`).
const CODE_HOURS: u64 = 24;

/// Whether new people can sign up; whether the server closed that by itself, because nobody who runs it was there
/// (it opens again when one of them comes); and whether a restart of the server opens it.
async fn view(state: &RelayState) -> Value {
    json!({
        "open": !*state.lockdown.read().await,
        "by_itself": *state.auto_lockdown.read().await,
        "restart_opens": registration_default_open(),
    })
}

/// Let new people sign up, or not. Said in the chat when it changed.
async fn set_open(state: &Arc<RelayState>, open: bool) -> bool {
    let changed = {
        let mut locked = state.lockdown.write().await;
        std::mem::replace(&mut *locked, !open) == open
    };
    // Somebody decided it, so the server no longer opens it by itself.
    *state.auto_lockdown.write().await = false;
    let _ = state.db.set_state("lockdown", if open { "false" } else { "true" });
    if changed {
        let message = if open { "🔓 New people can join again." } else { "🔒 New people can't join for now." };
        state.broadcast_and_store(RelayMessage::System { message: message.to_string() }).await;
    }
    changed
}

/// `registration.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let data = view(&state).await;
    Ok(Ran::said(if data["open"] == true { "New people can join." } else { "New people can't join." }).with_data(data))
}

/// `registration.open`
pub async fn open(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let open = inputs.flag("open").ok_or_else(|| Refusal::bad("Say whether new people can join: true or false."))?;
    set_open(&state, open).await;
    let words = if open { "New people can join." } else { "New people can't join until you open it again, except with an invite code." };
    Ok(Ran::said(words).logged_as(if open { "Opened sign-ups." } else { "Closed sign-ups." }).with_data(view(&state).await))
}

/// `registration.invite`
pub async fn invite(state: Arc<RelayState>, caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let code = state.db.create_invite_code(&caller.key).map_err(|e| {
        tracing::error!("Failed to create invite code: {e}");
        Refusal::failed("The code could not be made; the server's log says why.")
    })?;
    // The log never holds the code: whoever reads the log could use it.
    Ok(Ran::said(format!("Invite code: {code}. It lets one person in, within {CODE_HOURS} hours.")).logged_as("Made an invite code.").with_data(json!({ "code": code, "hours": CODE_HOURS })))
}

/// `/lockdown` and `/invite` typed in chat by `me`: the words for them alone. `/lockdown` turns the switch over.
pub async fn command(state: &Arc<RelayState>, me: &str, cmd: &str) -> String {
    use crate::relay::handlers::msg_handlers::{is_admin_role, is_staff_role};
    let caller = Caller { key: me.to_string(), role: state.db.get_role(me).unwrap_or_default() };
    let (action, ran) = match cmd {
        "/invite" if !is_staff_role(&caller.role) => return "Only admins and mods can generate invite codes.".into(),
        "/invite" => ("registration.invite", invite(state.clone(), caller, Inputs::default()).await),
        _ if !is_admin_role(&caller.role) => return "Only admins can say whether new people can join.".into(),
        _ => {
            let locked = *state.lockdown.read().await;
            let to = json!({ "open": locked });
            ("registration.open", open(state.clone(), caller, Inputs(to.as_object().cloned().unwrap_or_default())).await)
        }
    };
    super::log_run(state, me, action, &ran);
    ran.map_or_else(|r| r.message, |r| r.message)
}

#[cfg(test)]
#[path = "registration_tests.rs"]
mod tests;
