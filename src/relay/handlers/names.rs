//! The name a person goes by on this server: telling their apps, and changing it when they ask
//! (2026-12-21, GitHub #87 and #89; docs/design/accounts-on-a-server.md 2.7). Until now a name was
//! only ever what a sign-in offered: the website had no way to change one, a second device with the
//! old name saved undid a change, and the desktop renamed itself for good when a name was taken.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::relay::handlers::live_conns::is_placeholder_name;
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::erased_accounts::NameRegistered;
use crate::relay::storage::names::NameChange;
use humanity_protocol::key_card::reserved_name;

/// How many names one person may hold here: the one they go by and those they had.
pub const NAMES_PER_PERSON: usize = 10;
/// How many times one key may change its name in 24 hours: each change tells everyone.
pub const NAME_CHANGES_PER_DAY: usize = 5;

/// Whether `name` is written as a name may be: 1 to 24 letters (A to Z), digits, `_` or `-`, so no
/// two names can look the same (a Cyrillic letter beside its Latin twin).
pub fn well_formed(name: &str) -> bool {
    (1..=24).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Whether someone may go by `name` here: well formed, and neither a placeholder nor the app's or the
/// server's own name.
fn allowed(name: &str) -> bool {
    well_formed(name) && !is_placeholder_name(name) && !reserved_name(name)
}

/// The name a sign-in goes on with: a key this server already knows by a name keeps it, whatever its
/// app offers. An offered name only ever names a key that has none here, or whose own is one nobody
/// may go by any more (reserved since it was taken), which would otherwise lock the person out.
pub fn at_sign_in(state: &RelayState, key: &str, offered: Option<String>) -> Option<String> {
    if key.starts_with("bot_") {
        return offered;
    }
    state.db.current_name_for_key(key).ok().flatten().filter(|n| allowed(n)).or(offered)
}

/// The name a signing-in socket goes on with once it is in the peer list. A change made while it was
/// signing in could not reach it there, so the server's word now is put on its entry.
pub async fn once_listed(state: &RelayState, key: &str, name: Option<String>) -> Option<String> {
    let now = at_sign_in(state, key, name.clone());
    if now != name {
        if let Some(peer) = state.peers.write().await.get_mut(key) {
            peer.display_name = now.clone();
        }
    }
    now
}

/// `my_name` for `key` with nothing asked: what they go by here, or no name.
pub fn my_name(key: &str, name: Option<&str>) -> RelayMessage {
    RelayMessage::MyName {
        to: key.to_string(),
        name: name.filter(|n| !is_placeholder_name(n)).map(str::to_string),
        was: None,
        asked: None,
        refused: None,
    }
}

/// Someone asked to go by `asked` (the `name_change` frame, or `/nick`): the change with everyone
/// told, or the reason it was refused, which changes nothing. Answered on every socket of theirs.
pub async fn change(state: &Arc<RelayState>, key: &str, asked: &str) {
    let asked = asked.trim();
    let answer = |name: Option<String>, was: Option<String>, refused: Option<&str>| RelayMessage::MyName {
        to: key.to_string(),
        name,
        was,
        asked: Some(asked.chars().take(64).collect()),
        refused: refused.map(str::to_string),
    };
    let now_called = state.db.current_name_for_key(key).ok().flatten().filter(|n| !is_placeholder_name(n));
    let refused = match try_change(state, key, asked, now_called.is_some()).await {
        Ok(Done::Changed { was, keys }) => {
            tell_everyone(state, was.as_deref(), asked, &keys).await;
            for k in &keys {
                let mut told = answer(Some(asked.to_string()), was.clone(), None);
                if let RelayMessage::MyName { to, .. } = &mut told {
                    *to = k.clone();
                }
                let _ = state.broadcast_tx.send(told);
            }
            return;
        }
        Ok(Done::Same) => None,
        Err(refused) => Some(refused),
    };
    let _ = state.broadcast_tx.send(answer(now_called, None, refused));
}

enum Done {
    Changed { was: Option<String>, keys: Vec<String> },
    Same,
}

/// Every rule, in order; `Err` is the reason's word (the apps hold its sentence, `names.refused.*`
/// in data/i18n/en.json).
async fn try_change(state: &Arc<RelayState>, key: &str, name: &str, has_name: bool) -> Result<Done, &'static str> {
    if !well_formed(name) {
        return Err("form");
    }
    if !allowed(name) {
        return Err("reserved");
    }
    if changed_too_often(state, key).await {
        return Err("too_often");
    }
    let done = if has_name {
        match state.db.change_name(key, name, NAMES_PER_PERSON) {
            Ok(NameChange::Changed { was, keys }) => Done::Changed { was: Some(was), keys },
            Ok(NameChange::Same) => return Ok(Done::Same),
            Ok(NameChange::Taken) => return Err("taken"),
            Ok(NameChange::ReleasedFromYou) => return Err("held"),
            Ok(NameChange::TooMany) => return Err("too_many"),
            Ok(NameChange::NoName) => return Err("fault"),
            Err(e) => {
                tracing::error!("A name change failed: {e}");
                return Err("fault");
            }
        }
    } else {
        // A first name is a sign-up, with a sign-up's rules (relay.rs, the identify).
        if *state.lockdown.read().await {
            return Err("locked");
        }
        match state.db.register_name_unless_erased(name, key) {
            Ok(NameRegistered::Registered) => {}
            Ok(NameRegistered::Taken) => return Err("taken"),
            Ok(NameRegistered::ReleasedFromYou { .. }) => return Err("held"),
            Ok(NameRegistered::ErasedHere) => return Err("fault"),
            Err(e) => {
                tracing::error!("A first name could not be registered: {e}");
                return Err("fault");
            }
        }
        if !crate::relay::handlers::sign_ups::join_as_member(state, key, &Some(name.to_string())) {
            return Err("fault");
        }
        Done::Changed { was: None, keys: vec![key.to_string()] }
    };
    state.name_changes.write().await.entry(key.to_string()).or_default().push(Instant::now());
    Ok(done)
}

/// Whether `key` has had its changes for the day. What is older is forgotten here.
async fn changed_too_often(state: &RelayState, key: &str) -> bool {
    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    let mut all = state.name_changes.write().await;
    all.retain(|_, times| {
        times.retain(|t| t.elapsed() < DAY);
        !times.is_empty()
    });
    all.get(key).is_some_and(|times| times.len() >= NAME_CHANGES_PER_DAY)
}

/// The change as everyone sees it: the sockets signed in now, the status shown under the name, a
/// call or a stream of theirs, and the lists sent again; and to each of their own apps their profile
/// under the new name, so the copy linked servers keep is signed again with it.
async fn tell_everyone(state: &Arc<RelayState>, was: Option<&str>, name: &str, keys: &[String]) {
    for (key, peer) in state.peers.write().await.iter_mut() {
        if keys.contains(key) {
            peer.display_name = Some(name.to_string());
        }
    }
    if let Some(was) = was {
        let mut statuses = state.user_statuses.write().await;
        if let Some(status) = statuses.remove(&was.to_lowercase()) {
            statuses.insert(name.to_lowercase(), status);
        }
    }
    let mut in_a_call = false;
    for room in state.voice_rooms.write().await.values_mut() {
        for (_, shown) in room.participants.iter_mut().filter(|(k, _)| keys.contains(k)) {
            *shown = name.to_string();
            in_a_call = true;
        }
    }
    let streaming = match state.active_stream.write().await.as_mut() {
        Some(live) if keys.contains(&live.streamer_key) => {
            live.streamer_name = name.to_string();
            true
        }
        _ => false,
    };
    use crate::relay::handlers::{broadcast, msg_handlers};
    broadcast::broadcast_peer_list(state).await;
    broadcast::broadcast_full_user_list(state).await;
    if in_a_call {
        broadcast::broadcast_voice_channel_list(state).await;
    }
    if streaming {
        msg_handlers::handle_stream_info_request(state).await;
    }
    for key in keys {
        if let Some(mut own) = crate::relay::handlers::profile_gate::own_copy(state, name, key, true) {
            if let RelayMessage::ProfileData { target, .. } = &mut own {
                *target = Some(key.clone());
            }
            let _ = state.broadcast_tx.send(own);
        }
    }
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod names_tests;
