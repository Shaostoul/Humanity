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
use humanity_protocol::names::{self, Refusal};

/// How many names one person may hold here: the one they go by and those they had.
pub const NAMES_PER_PERSON: usize = 10;
/// How many times one key may change its name in 24 hours: each change tells everyone.
pub const NAME_CHANGES_PER_DAY: usize = 5;

/// Whether someone may go by `name` here, for what the name itself can say (names.rs `check`, any
/// alphabet since 2026-12-22, docs/design/names.md). A placeholder is nobody's either.
fn allowed(name: &str) -> Result<(), Refusal> {
    names::check(name)?;
    if is_placeholder_name(name) { Err(Refusal::Reserved) } else { Ok(()) }
}

/// Why a sign-in offering `name` is refused before anyone looks at who holds it, in words.
pub fn sign_in_refusal(name: &str) -> Option<&'static str> {
    Some(match names::check(name).err()? {
        Refusal::Form => "A name is 1 to 24 letters of any alphabet, digits, dashes (-) and underscores (_), with no spaces.",
        Refusal::Mixed => "That name mixes two alphabets, so it could pass for somebody else's. Write it in one.",
        Refusal::Reserved => crate::relay::handlers::live_conns::RESERVED_NAME_REFUSED,
    })
}

/// The keys of the people a line calls on by `@name`, each once. A call on `@everyone` or `@here`
/// is on no one person (chat_access.rs).
pub fn mentioned(state: &RelayState, line: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    names::mentions(line, |name| {
        let keys = if matches!(name, "everyone" | "here") { Vec::new() } else { state.db.keys_for_name(name).unwrap_or_default() };
        let somebody = !keys.is_empty();
        all.extend(keys);
        somebody
    });
    all.sort();
    all.dedup();
    all
}

/// The name over a player's head: their character's, unless it is one nobody may go by, or somebody
/// else here could be taken for its wearer; then the name this server knows them by.
pub async fn in_the_game(state: &RelayState, key: &str, character: &str) -> String {
    // Each word tidied, so what the check read is what is shown: nothing unseen, nothing turning the text.
    let character = character.split_whitespace().map(names::tidy).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let plain = names::tidy(&character);
    if allowed(&plain).is_ok() && !state.db.is_anothers_name(&plain, key).unwrap_or(true) {
        return character;
    }
    let known = state.peers.read().await.get(key).and_then(|p| p.display_name.clone());
    known.filter(|n| !is_placeholder_name(n)).unwrap_or_else(|| "Anonymous".to_string())
}

/// The name a sign-in goes on with: a key this server already knows by a name keeps it, whatever its
/// app offers. An offered name only ever names a key that has none here, or whose own is one nobody
/// may go by any more (reserved since it was taken), which would otherwise lock the person out.
pub fn at_sign_in(state: &RelayState, key: &str, offered: Option<String>) -> Option<String> {
    if key.starts_with("bot_") {
        return offered;
    }
    state.db.current_name_for_key(key).ok().flatten().filter(|n| allowed(n).is_ok()).or(offered.map(|n| names::tidy(&n)))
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
        close_to: None,
    }
}

/// `GET /api/names/{name}`: whether somebody new may go by `name` here, asked before anything is kept:
/// by the website's welcome step and the app's first run, for the line beside the box (2027-01-01;
/// until then a taken name was learnt once the account was made). `refused` is the word a `my_name`
/// carries, or null; `close_to` the name somebody has that it is too close to. It tells no more than a
/// sign-in offering the name does, and the edge's limit per address holds for it as for every route.
pub async fn api_may_take(
    axum::extract::State(state): axum::extract::State<Arc<RelayState>>,
    axum::extract::Path(asked): axum::extract::Path<String>,
) -> Result<axum::Json<serde_json::Value>, axum::http::StatusCode> {
    let name = names::tidy(&asked);
    let (refused, close_to) = match allowed(&name) {
        Err(why) => (Some(why.word()), None),
        Ok(()) => match state.db.somebody_called(&name).map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)? {
            Some(theirs) if names::same(&theirs, &name) => (Some("taken"), None),
            Some(theirs) => (Some("alike"), Some(theirs)),
            None if *state.lockdown.read().await => (Some("locked"), None),
            None => (None, None),
        },
    };
    Ok(axum::Json(serde_json::json!({ "name": name, "refused": refused, "close_to": close_to })))
}

/// Someone asked to go by `asked` (the `name_change` frame, or `/nick`): the change with everyone
/// told, or the reason it was refused, which changes nothing. Answered on every socket of theirs.
pub async fn change(state: &Arc<RelayState>, key: &str, asked: &str) {
    let answer = |name: Option<String>, was: Option<String>, no: Option<No>| RelayMessage::MyName {
        to: key.to_string(),
        name,
        was,
        asked: Some(asked.trim().chars().take(64).collect()),
        refused: no.as_ref().map(|n| n.why.to_string()),
        close_to: no.and_then(|n| n.close_to),
    };
    let now_called = state.db.current_name_for_key(key).ok().flatten().filter(|n| !is_placeholder_name(n));
    let name = names::tidy(asked);
    let refused = match try_change(state, key, &name, now_called.is_some()).await {
        Ok(Done::Changed { was, keys }) => {
            tell_everyone(state, was.as_deref(), &name, &keys).await;
            for k in &keys {
                let mut told = answer(Some(name.clone()), was.clone(), None);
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

/// Why a name was refused: the reason's word (the apps hold its sentence, `names.refused.*` in
/// data/i18n/en.json), and for `alike` the name here it is too close to.
struct No {
    why: &'static str,
    close_to: Option<String>,
}

impl From<&'static str> for No {
    fn from(why: &'static str) -> Self {
        No { why, close_to: None }
    }
}

fn too_close_to(name: String) -> No {
    No { why: "alike", close_to: Some(name) }
}

enum Done {
    Changed { was: Option<String>, keys: Vec<String> },
    Same,
}

/// Every rule, in order.
async fn try_change(state: &Arc<RelayState>, key: &str, name: &str, has_name: bool) -> Result<Done, No> {
    allowed(name).map_err(Refusal::word)?;
    if changed_too_often(state, key).await {
        return Err("too_often".into());
    }
    let done = if has_name {
        match state.db.change_name(key, name, NAMES_PER_PERSON) {
            Ok(NameChange::Changed { was, keys }) => Done::Changed { was: Some(was), keys },
            Ok(NameChange::Same) => return Ok(Done::Same),
            Ok(NameChange::Taken) => return Err("taken".into()),
            Ok(NameChange::Alike(name)) => return Err(too_close_to(name)),
            Ok(NameChange::ReleasedFromYou) => return Err("held".into()),
            Ok(NameChange::TooMany) => return Err("too_many".into()),
            Ok(NameChange::NoName) => return Err("fault".into()),
            Err(e) => {
                tracing::error!("A name change failed: {e}");
                return Err("fault".into());
            }
        }
    } else {
        // A first name is a sign-up, with a sign-up's rules (relay.rs, the identify).
        if *state.lockdown.read().await {
            return Err("locked".into());
        }
        match state.db.register_name_unless_erased(name, key) {
            Ok(NameRegistered::Registered) => {}
            Ok(NameRegistered::Taken) => return Err("taken".into()),
            Ok(NameRegistered::Alike(name)) => return Err(too_close_to(name)),
            Ok(NameRegistered::ReleasedFromYou { .. }) => return Err("held".into()),
            Ok(NameRegistered::ErasedHere) => return Err("fault".into()),
            Err(e) => {
                tracing::error!("A first name could not be registered: {e}");
                return Err("fault".into());
            }
        }
        if !crate::relay::handlers::sign_ups::join_as_member(state, key, &Some(name.to_string())) {
            return Err("fault".into());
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
/// call or a stream of theirs, and the member list; and to each of their own apps their profile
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
    use crate::relay::handlers::broadcast;
    super::member_list::tell_of(state, &[was.unwrap_or(name), name]).await;
    if in_a_call {
        broadcast::broadcast_voice_channel_list(state).await;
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
