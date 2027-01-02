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

/// `members.powers`: everybody who can do more here than write, by name and role, the owner first. Unlike the
/// People page's list (`/api/members?staff=1`) nobody can stay out of this one: only admins read it, and it is
/// where somebody who got powers without anybody knowing is found. Each is a row as the member list has it.
pub async fn powers(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let read = crate::relay::handlers::member_list::with_powers(&state).await;
    let people = read.ok_or_else(|| Refusal::failed("The roles could not be read; the server's log says why."))?;
    Ok(Ran::said(format!("{} with powers here.", people.len())).with_data(serde_json::json!({ "people": people })))
}

/// `members.role`: the person called `name` gets the role `role`, whichever this server has.
pub async fn role(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let name = inputs.text("name").ok_or_else(|| Refusal::bad("Whose? Give their name."))?;
    let role = inputs.text("role").ok_or_else(|| Refusal::bad("Which role?"))?;
    match crate::relay::handlers::role_commands::give_role(&state, &caller.key, &name, &role).await {
        Ok(words) => Ok(Ran::said(words).logged_as("Gave a member a role.")),
        Err(why) => Err(refused(why)),
    }
}

/// `members.game_ban` (`out`) and `members.game_unban`: the person called `name` is put out of the game now and
/// can't come aboard, on any device of theirs, or can again. Never the chat: that is a ban of its own
/// (storage/game_bans.rs says why).
pub async fn game(state: Arc<RelayState>, caller: Caller, inputs: Inputs, out: bool) -> Result<Ran, Refusal> {
    use crate::relay::handlers::msg_handlers::{game_ban_refusal, keep_out_of_game};
    let name = inputs.text("name").ok_or_else(|| Refusal::bad("Whose? Give their name."))?;
    let keys = state.db.keys_for_name(&name).unwrap_or_default();
    if keys.is_empty() {
        return Err(refused(format!("User '{name}' not found.")));
    }
    if !out {
        for key in &keys {
            if let Err(e) = state.db.game_unban(key, None) {
                tracing::error!("members.game_unban: {e}");
                return Err(Refusal::failed("The game ban could not be lifted; the server's log says why."));
            }
        }
        return Ok(Ran::said(format!("{name} can play here again.")).logged_as("Let a member play again."));
    }
    // All of them before any: one device of somebody who can't be banned is enough.
    if let Some(why) = keys.iter().find_map(|k| game_ban_refusal(&state, &caller.key, k)) {
        return Err(refused(why.to_string()));
    }
    let reason = inputs.text("reason").unwrap_or_default();
    for key in &keys {
        keep_out_of_game(&state, &caller.key, key, &reason).await.map_err(|why| refused(why.to_string()))?;
    }
    Ok(Ran::said(format!("{name} can't play here now.")).logged_as("Kept a member out of the game."))
}

/// `members.name_release`: free a name, so somebody else can take it.
pub async fn release(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let name = inputs.text("name").ok_or_else(|| Refusal::bad("Which name?"))?;
    match crate::relay::handlers::role_commands::run_name_command(&state, &caller.key, "/name-release", &name).await {
        (words, true) => Ok(Ran::said(words).logged_as("Released a name.")),
        (why, false) => Err(refused(why)),
    }
}

/// A refusal in the server's own words, which name the person; the log keeps only that it did not apply.
fn refused(why: String) -> Refusal {
    let nobody = why.starts_with("User '") || why.starts_with("Name '");
    let status = if nobody { axum::http::StatusCode::NOT_FOUND } else { axum::http::StatusCode::FORBIDDEN };
    Refusal::with(status, why).logged_as(NOT_APPLIED)
}

/// Run one moderation command for `caller` on the member named in `inputs`.
pub async fn moderate(state: Arc<RelayState>, caller: Caller, inputs: Inputs, cmd: &'static str) -> Result<Ran, Refusal> {
    let name = inputs.text("name").ok_or_else(|| Refusal::bad("Whose? Give their name."))?;
    moderate_by_name(state, caller, name, cmd).await
}

/// The same where the name is known already (admin/visitors.rs).
pub async fn moderate_by_name(state: Arc<RelayState>, caller: Caller, name: String, cmd: &'static str) -> Result<Ran, Refusal> {
    // The chat path knows the roles admin and mod by those words; an owner acts as an admin.
    let role = match caller.role.as_str() {
        "owner" => "admin",
        "moderator" => "mod",
        other => other,
    };
    let answer = crate::relay::handlers::broadcast::handle_mod_command(&state, cmd, role, &name, &caller.key).await;
    if is_refusal(&answer) {
        return Err(refused(answer));
    }
    Ok(Ran::said(answer).logged_as(log_words(cmd)))
}
