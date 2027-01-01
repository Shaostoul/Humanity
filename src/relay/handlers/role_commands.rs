//! An admin's commands that set or take a person's role or name (`/verify`, `/unverify`, `/donor`,
//! `/name-release`) and Server Settings' role picker (`set_user_role`), moved out of relay.rs on
//! 2026-11-20 so each refusal is said in words and each path has a test (the owner review's finding
//! 8: the three commands looped over `set_role` without asking whether the person was the server's
//! owner, so an admin was told "X is now verified" while the guard had quietly kept the owner's
//! row, and the owner's linked devices were demoted; `/name-release` freed the owner's name; and
//! the role picker's refusal reached only the log).
//!
//! THE RULE. None of these touches the server's owner, by their name or by any key bound to it:
//! the whole command is refused with words (handlers/owner.rs `refuse_if_owner`), and nothing is
//! changed for any of that name's keys. The storage keeps the same floor underneath
//! (storage/owner.rs `write_role_in`).

use std::sync::Arc;

use crate::relay::handlers::member_list;
use crate::relay::handlers::msg_handlers::is_admin_role;
use crate::relay::handlers::owner::refuse_if_owner;
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::owner::{canonical_role, is_owner_protected, OWNER_ROLE};

/// What `/verify`, `/unverify` and `/donor` set, and the words each says when done.
fn role_of(cmd: &str) -> Option<(&'static str, fn(&str) -> String)> {
    match cmd {
        "/verify" => Some(("verified", |n| format!("✦ {n} is now verified."))),
        "/unverify" => Some(("user", |n| format!("{n} is no longer verified."))),
        "/donor" => Some(("donor", |n| format!("💎 {n} is now a donor. Thank you!"))),
        _ => None,
    }
}

/// `cmd` (`/verify`, `/unverify`, `/donor` or `/name-release`) naming `target`, from `me`: the
/// words for `me`, and whether anything changed (the peer and user lists are then sent again).
pub fn name_command_in(state: &RelayState, me: &str, cmd: &str, target: &str) -> (String, bool) {
    if !is_admin_role(&state.db.get_role(me).unwrap_or_default()) {
        let what = match cmd {
            "/name-release" => "release names",
            "/name-unhold" => "lift a released name's hold",
            "/donor" => "set donor status",
            "/unverify" => "unverify users",
            _ => "verify users",
        };
        return (format!("Only admins can {what}."), false);
    }
    if target.is_empty() {
        return (format!("Usage: {cmd} <name>"), false);
    }
    // A released name is held from the identities it was taken from for a day (storage/channels.rs
    // `release_name`); an admin who released it by mistake lifts that here (2026-11-29, the fourth
    // critic's review). It touches no key's role or name, so the owner refusal below has nothing to do.
    if cmd == "/name-unhold" {
        let taken = state.db.keys_for_name(target).map(|k| !k.is_empty()).unwrap_or(false);
        return match state.db.lift_release_holds(target) {
            Ok(n) if n > 0 && taken => (format!("The hold on '{target}' is lifted, but another identity has claimed '{target}' since, so the one it was released from cannot take it."), true),
            Ok(n) if n > 0 => (format!("The hold on '{target}' is lifted: the identity it was released from may claim it again."), true),
            Ok(_) => (format!("No hold on '{target}': nobody is kept from claiming it."), false),
            Err(e) => {
                tracing::error!("Lifting a name hold failed: {e}");
                ("The hold could not be lifted; the server's log says why.".into(), false)
            }
        };
    }
    let keys = match state.db.keys_for_name(target) {
        Ok(k) if !k.is_empty() => k,
        _ if cmd == "/name-release" => return (format!("Name '{target}' not found."), false),
        _ => return (format!("User '{target}' not found."), false),
    };
    // The owner, by their name or any key bound to it: refused whole, nothing changed.
    if let Some(why) = refuse_if_owner(state, &keys, cmd) {
        return (why, false);
    }
    if cmd == "/name-release" {
        return match state.db.release_name(target) {
            Ok(n) if n > 0 => (
                format!(
                    "Released name '{target}' ({n} key bindings removed). Anyone else can claim it now; the identity it was taken from is signed out and cannot take it back for {} hours.",
                    crate::relay::storage::RELEASE_HOLD_MS / 3_600_000
                ),
                true,
            ),
            Ok(_) => (format!("Name '{target}' not found."), false),
            Err(e) => {
                tracing::error!("Name release error: {e}");
                ("The name could not be released; the server's log says why.".into(), false)
            }
        };
    }
    let Some((role, done)) = role_of(cmd) else { return (String::new(), false) };
    let mut failed = 0;
    for key in &keys {
        if let Err(e) = state.db.set_role(key, role) {
            failed += 1;
            tracing::error!("{cmd} failed for a key of {target}: {e}");
        }
    }
    if failed > 0 {
        return (format!("{cmd} could not be saved for {failed} of {target}'s {} device(s); the server's log says why.", keys.len()), failed < keys.len());
    }
    (done(target), true)
}

/// [`name_command_in`], and whoever has to hear of it told: a released name's sockets closed, the member list. The
/// words for `me`, and whether anything changed.
pub async fn run_name_command(state: &Arc<RelayState>, me: &str, cmd: &str, target: &str) -> (String, bool) {
    // A released name's holders, by key and by the name their sockets show, are closed once it is
    // released (2026-11-29, the second critic's review): a socket still showing the name could link
    // a device into it after the next person took it.
    let releasing = cmd == "/name-release";
    let mut holders = if releasing { state.db.keys_for_name(target).unwrap_or_default() } else { Vec::new() };
    if releasing {
        holders.extend(crate::relay::handlers::profile_gate::keys_signed_in_as(state, target).await);
    }
    let (words, changed) = name_command_in(state, me, cmd, target);
    if releasing && changed {
        crate::relay::handlers::profile_gate::close_sockets_of(state, &holders).await;
        crate::relay::handlers::profile_gate::forget_statuses_of_released(state, &[target.to_string()]).await;
    }
    if changed {
        role_given(state, target).await;
        // Whoever held a released name may be back under a name they had before it.
        for key in &holders {
            member_list::tell_of_key(state, key).await;
        }
    }
    (words, changed)
}

/// [`run_name_command`] typed in chat: said to `me`, and in the admin log.
pub async fn name_command(state: &Arc<RelayState>, me: &str, cmd: &str, target: &str) {
    let (words, changed) = run_name_command(state, me, cmd, target).await;
    // In the admin log, as the registry's own actions are (2026-11-29, the fifth critic's review: a
    // chat command never reached it). Only an admin's: anyone else was refused before anything ran.
    // What was done, never to whom (storage/admin_log.rs: a name in the log would outlive the
    // person's account erase); until 2026-12-17 the row held the answer, which names the person, and
    // `/verify`, `/unverify` and `/donor` were not logged at all (BUG-535).
    let logged = match cmd {
        "/name-release" => Some(("members.name_release", "Released a name.")),
        "/name-unhold" => Some(("members.name_unhold", "Lifted a released name's hold.")),
        "/verify" => Some(("members.verify", "Marked a member verified.")),
        "/unverify" => Some(("members.unverify", "Took a member's verified badge away.")),
        "/donor" => Some(("members.donor", "Marked a member a donor.")),
        _ => None,
    };
    if let Some((action, done)) = logged.filter(|_| is_admin_role(&state.db.get_role(me).unwrap_or_default())) {
        let summary = if changed { done } else { "A change that did not apply." };
        if let Err(e) = state.db.admin_log_append(me, action, summary, changed) {
            tracing::error!("admin log: could not record {action}: {e}");
        }
    }
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: me.to_string(), message: words });
}

/// `/gc` from `me`: names unused for 90 days released (storage `garbage_collect_names`, which tidies
/// each one's profile and link codes), anyone still signed in under one closed (2026-11-29, the
/// second critic's review: a socket still showing a released name could link a device back into
/// it), and the words for `me`. Moved here from relay.rs's slash commands so it is tested.
pub async fn gc_command(state: &Arc<RelayState>, me: &str) -> String {
    if !is_admin_role(&state.db.get_role(me).unwrap_or_default()) {
        return "Only admins can run garbage collection.".into();
    }
    match free_unused_names(state).await {
        Ok(freed) if freed.is_empty() => "🧹 No inactive names to clean up.".into(),
        Ok(freed) => format!("🧹 Garbage collected {} inactive name(s): {}", freed.len(), freed.join(", ")),
        Err(why) => why,
    }
}

/// Free the names nobody has used for 90 days, sign out whoever is still in under one, and give the names back.
pub async fn free_unused_names(state: &Arc<RelayState>) -> Result<Vec<String>, String> {
    let freed = state.db.garbage_collect_names(90).map_err(|e| {
        tracing::error!("GC failed: {e}");
        "The names could not be freed; the server's log says why.".to_string()
    })?;
    for name in &freed {
        let holders = crate::relay::handlers::profile_gate::keys_signed_in_as(state, name).await;
        crate::relay::handlers::profile_gate::close_sockets_of(state, &holders).await;
    }
    if !freed.is_empty() {
        crate::relay::handlers::profile_gate::forget_statuses_of_released(state, &freed).await;
        member_list::tell_of(state, &freed).await;
    }
    Ok(freed)
}

/// Give the person called `name` the role `role_id`, on every device of theirs (the registry's `members.role`,
/// 2026-12-25; whoever runs it is an admin). The words for `me`; `Err` when nothing changed. `name` may be the
/// letters the server knows somebody by, for a key that has powers and that nobody goes by a name with any more:
/// nobody's powers are out of an admin's reach.
pub async fn give_role(state: &Arc<RelayState>, me: &str, name: &str, role_id: &str) -> Result<String, String> {
    let mut keys = state.db.keys_for_name(name).unwrap_or_default();
    if keys.is_empty() {
        let id = |k: &String| humanity_protocol::did::code_of(&crate::relay::flood::key_id(k));
        let nameless = |(called, keys, _): &(String, Vec<String>, String)| called.is_empty() && keys.iter().any(|k| id(k) == name);
        keys = state.db.with_powers().unwrap_or_default().into_iter().find(nameless).map(|(_, keys, _)| keys).unwrap_or_default();
    }
    if keys.is_empty() {
        return Err(format!("User '{name}' not found."));
    }
    if keys.iter().any(|k| k == me) {
        return Err("You can't change your own role.".into());
    }
    let role = canonical_role(role_id);
    if role == OWNER_ROLE {
        return Err("Only the owner can hand this server to somebody else.".into());
    }
    if let Some(why) = refuse_if_owner(state, &keys, "grant_role") {
        return Err(why);
    }
    let Some(def) = state.db.list_roles().unwrap_or_default().into_iter().find(|r| r.id == role) else {
        return Err(format!("Only a role this server has can be given: there is no \"{role}\"."));
    };
    // Whoever has no role is stored as `user`, as `/unmod` and `/unverify` do: a name of theirs nobody uses is
    // freed one day (storage `garbage_collect_names`).
    let stored = if role == "unverified" { "user" } else { role.as_str() };
    for key in &keys {
        state.db.set_role(key, stored).map_err(|e| {
            tracing::error!("members.role failed: {e}");
            "The role could not be saved; the server's log says why.".to_string()
        })?;
        crate::relay::handlers::broadcast::send_line_limit(state, key);
    }
    member_list::tell_of(state, &[name]).await;
    for key in &keys {
        crate::relay::world_asks::perhaps_let_in(state, key);
    }
    Ok(format!("{name} is now \"{}\".", def.label))
}

/// Server Settings' role picker: `me` gives `target` the role `role_id`. The words for `me` (None
/// for an empty target), and whether it changed.
pub fn set_user_role_in(state: &RelayState, me: &str, target: &str, role_id: &str) -> (Option<String>, bool) {
    if !is_admin_role(&state.db.get_role(me).unwrap_or_default()) {
        return (Some("Only admins can assign roles.".into()), false);
    }
    if target.is_empty() {
        return (None, false);
    }
    if canonical_role(role_id) == OWNER_ROLE {
        return (Some("The owner role is never assigned: it moves only by the server's claim code or the owner's own handover.".into()), false);
    }
    if let Some(why) = refuse_if_owner(state, &[target.to_string()], "grant_role") {
        return (Some(why), false);
    }
    let rd = state.db.role_def(&canonical_role(role_id));
    match state.db.set_role(target, role_id) {
        Ok(()) => {
            let tname = state.db.current_name_for_key(target).ok().flatten().unwrap_or_else(|| humanity_core::text::prefix(target, 8).to_string());
            (Some(format!("✓ {tname} is now \"{}\".", rd.label)), true)
        }
        Err(e) if is_owner_protected(&e) => (Some("Nobody can change this server's owner's role. Only the owner can hand the role to someone else.".into()), false),
        Err(e) => {
            tracing::error!("set_user_role failed: {e}");
            (Some("The role could not be saved; the server's log says why.".into()), false)
        }
    }
}

/// `name`'s role was changed: every list shows it, and who asked to be let into the shared world is told when they may come.
pub async fn role_given(state: &RelayState, name: &str) {
    member_list::tell_of(state, &[name]).await;
    for key in state.db.keys_for_name(name).unwrap_or_default() {
        crate::relay::world_asks::perhaps_let_in(state, &key);
    }
}

/// [`set_user_role_in`], said to `me`, and the member list told when it changed.
pub async fn set_user_role(state: &Arc<RelayState>, me: &str, target: &str, role_id: &str) {
    let (words, changed) = set_user_role_in(state, me, target, role_id);
    if let Some(message) = words {
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: me.to_string(), message });
    }
    if changed {
        member_list::tell_of_key(state, target).await;
        crate::relay::world_asks::perhaps_let_in(state, target);
    }
}

#[cfg(test)]
#[path = "role_commands_tests.rs"]
mod tests;
