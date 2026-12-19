//! The member moderation actions (kick, mute, unmute, ban, unban, mod, unmod) through the action
//! registry (2026-10-22). They run the very function the chat commands run
//! (handlers/broadcast.rs `handle_mod_command`), with its own checks (no acting on yourself, no
//! moderator acting on an admin, the admin-only ones), so the three ways to moderate (a typed
//! command, the profile buttons, and this) cannot drift apart.
//!
//! The admin log says what was done, never to whom: a name or a key in the log would outlive the
//! person's account erase. The banned and muted lists keep who, and go with the account.
//!
//! THE OTHER TWO DOORS ARE LOGGED HERE TOO (2026-12-17, BUG-535, GitHub issue 5). The registry logs
//! what it runs (admin/mod.rs), but a typed `/kick`, `/ban`, `/unban`, `/mod`, `/unmod`, `/mute`
//! or `/unmute` (handlers/broadcast.rs `mod_command`) and the profile's buttons and a report's
//! decision (handlers/msg_handlers.rs `handle_mod_action`) wrote nothing, so a moderator could ban
//! someone and the log showed nothing. Both now call [`log_moderation`], which writes the row the
//! registry would: the same action id, the same words, whether it applied.

use std::sync::Arc;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::RelayState;

/// Whether `handle_mod_command`'s answer is a refusal rather than the thing done.
pub fn is_refusal(answer: &str) -> bool {
    // "Nobody can ... this server's owner" (handlers/owner.rs `refuse_if_owner`).
    answer.starts_with("User '") || answer.starts_with("You ") || answer.starts_with("Only ") || answer.starts_with("Nobody ")
}

/// The log line for `cmd` (`/kick` typed, or `kick` from a button) done: what, never whom.
fn log_words(cmd: &str) -> &'static str {
    match cmd.trim_start_matches('/') {
        "kick" => "Kicked a member.",
        "mute" => "Muted a member.",
        "unmute" => "Unmuted a member.",
        "ban" => "Banned a member.",
        "unban" => "Unbanned a member.",
        "mod" => "Made a member a moderator.",
        "unmod" => "Took a moderator's role away.",
        "verify" => "Marked a member verified.",
        "unverify" => "Took a member's verified badge away.",
        _ => "Moderated a member.",
    }
}

/// The words a moderation that did not apply is logged with (it would name the person).
const NOT_APPLIED: &str = "A moderation that did not apply.";

/// The registry id `cmd` (`/kick` typed, or `kick` from a button) is logged under, the one the
/// registry's own action has (data/admin/actions.json), so the log reads the same whichever door a
/// moderation came through. None for `warn`: it keeps nothing, it only tells the person.
fn action_id(cmd: &str) -> Option<&'static str> {
    Some(match cmd.trim_start_matches('/') {
        "kick" => "members.kick",
        "mute" => "members.mute",
        "unmute" => "members.unmute",
        "ban" => "members.ban",
        "unban" => "members.unban",
        "mod" => "members.mod",
        "unmod" => "members.unmod",
        "verify" => "members.verify",
        "unverify" => "members.unverify",
        _ => return None,
    })
}

/// Put a moderation that came through a typed command or the profile's buttons in the admin log, the
/// row the registry writes for its own: the action's id, what was done (never to whom), and whether
/// it applied. Only a moderator's or an admin's: anyone else was refused before anything ran, and
/// logging every member's attempt would let anyone fill the log.
pub fn log_moderation(state: &RelayState, caller_key: &str, cmd: &str, applied: bool) {
    let Some(action) = action_id(cmd) else { return };
    if !crate::relay::handlers::msg_handlers::is_staff_role(&state.db.get_role(caller_key).unwrap_or_default()) {
        return;
    }
    let words = if applied { log_words(cmd) } else { NOT_APPLIED };
    if let Err(e) = state.db.admin_log_append(caller_key, action, words, applied) {
        tracing::error!("admin log: could not record {action}: {e}");
    }
}

/// Run one moderation command for `caller` on the member named in `inputs`.
pub async fn moderate(state: Arc<RelayState>, caller: Caller, inputs: Inputs, cmd: &'static str) -> Result<Ran, Refusal> {
    let name = inputs.text("name").ok_or_else(|| Refusal::bad("Whose? Give their name."))?;
    // The chat path knows the roles admin and mod by those words; an owner acts as an admin.
    let role = match caller.role.as_str() {
        "owner" => "admin",
        "moderator" => "mod",
        other => other,
    };
    let answer = crate::relay::handlers::broadcast::handle_mod_command(&state, cmd, role, &name, &caller.key).await;
    if is_refusal(&answer) {
        let status = if answer.starts_with("User '") { axum::http::StatusCode::NOT_FOUND } else { axum::http::StatusCode::FORBIDDEN };
        // The answer names the person; the log keeps only that it did not apply.
        return Err(Refusal::with(status, answer).logged_as(NOT_APPLIED));
    }
    Ok(Ran::said(answer).logged_as(log_words(cmd)))
}
