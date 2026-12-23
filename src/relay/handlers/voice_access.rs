//! Who may be in a channel's voice room: whoever may read the channel, asked in the one place its
//! messages ask (chat_access.rs `may_see`, docs/design/chat-access.md section 8), while voice is on
//! there and they are neither banned nor muted.
//!
//! The rule is asked at each way in, never remembered from the join: joining, a signal between two
//! people in a room, the call port's credentials, and each socket's own copy of the voice list. A
//! right can also be lost while someone is seated (a role taken away, the channel's level raised,
//! voice turned off, a name released, a mute, a ban), by many paths, linked moderators' signed
//! actions among them; so instead of a call at each of those, [`watch`] asks again about everyone
//! seated every [`ASK_AGAIN_SECS`] seconds and takes out whoever may not be there. The others' apps
//! then hang up on whoever is off the list (web/chat/chat-voice-rooms.js, engine/voice_roster.rs).

use std::sync::Arc;

use crate::relay::chat_access;
use crate::relay::handlers::mute;
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::Storage;

/// How often everyone seated in a voice room is asked about again, in seconds. An empty server
/// pays one lock and one short read for it.
pub const ASK_AGAIN_SECS: u64 = 2;

/// The signals two people in a room send each other to connect. The server writes any other kind
/// itself (`new_participant`), so none is passed on from a client.
const SIGNALS: [&str; 3] = ["offer", "answer", "ice"];

/// Why `key` may not be in the voice room of `channel`, in the words they are told: those of a
/// channel they may not read first, so someone who may not read it learns nothing else about it.
pub fn refusal(db: &Storage, key: &str, channel: &str) -> Option<&'static str> {
    if let Some((words, _)) = chat_access::read_refusal(db, key, channel) {
        return Some(words);
    }
    if db.is_banned(key).unwrap_or(true) {
        return Some("You are banned from this server.");
    }
    if mute::muted(db, key) {
        return Some(mute::WORDS);
    }
    (!db.channel_voice_enabled(channel)).then_some("Voice is not enabled for this channel.")
}

/// Whether `key` may be in the voice room of `channel`.
pub fn may_be_in(db: &Storage, key: &str, channel: &str) -> bool {
    refusal(db, key, channel).is_none()
}

/// The voice list as the socket of `key` gets it: only the channels they may read, so nobody is
/// told who is in a room they may not join, and none at all while they are muted, so their app leaves
/// the room it was in instead of asking to join it again (engine/voice_roster.rs `on_list`). Any other
/// message is returned as it came. Applied where a message leaves for a socket (relay.rs, the send
/// loop and the sign-in), so no path that sends the list can miss it.
pub fn for_socket(db: &Storage, msg: RelayMessage, key: &str) -> RelayMessage {
    match msg {
        RelayMessage::VoiceChannelList { channels } => {
            let muted = mute::muted(db, key);
            RelayMessage::VoiceChannelList {
                channels: channels.into_iter().filter(|c| !muted && chat_access::may_see(db, key, &c.id)).collect(),
            }
        }
        other => other,
    }
}

/// The voice list as it stands, as the socket of `key` gets it: at sign-in, and after that socket fell
/// behind and skipped messages (relay.rs `recv_skipping_lag`), one of which may have been a list that
/// took someone out of a room.
pub async fn list_for(state: &Arc<RelayState>, key: &str) -> RelayMessage {
    let list = crate::relay::handlers::broadcast::build_voice_channel_list_msg(state).await;
    for_socket(&state.db, list, key)
}

/// Whether `from` may send `to` a signal of this kind in `room`: a kind clients send, both of them
/// seated there, and both still allowed to be.
pub async fn may_signal(state: &RelayState, from: &str, to: &str, room: &str, kind: &str) -> bool {
    SIGNALS.contains(&kind) && is_in(state, from, room).await && is_in(state, to, room).await
}

/// Whether `key` is seated in voice room `room` and may be.
pub async fn is_in(state: &RelayState, key: &str, room: &str) -> bool {
    let seated = state.voice_rooms.read().await.get(room).is_some_and(|r| r.participants.iter().any(|(k, _)| k == key));
    seated && may_be_in(&state.db, key, room)
}

/// Take everyone out of voice who may not be where they are seated, tell each why, and send the
/// list again. Returns how many were taken out.
pub async fn take_out_the_refused(state: &Arc<RelayState>) -> usize {
    let seated: Vec<(String, String, String)> = {
        let rooms = state.voice_rooms.read().await;
        rooms.iter().flat_map(|(id, r)| r.participants.iter().map(|(k, _)| (id.clone(), r.name.clone(), k.clone()))).collect()
    };
    // Asked without the lock held: each answer reads the database. A refusal is asked for twice,
    // because a read that fails refuses too, and one failed read should not end someone's call.
    let refused: Vec<(String, String, String, &'static str)> = seated
        .into_iter()
        .filter_map(|(id, name, key)| {
            let why = refusal(&state.db, &key, &id).and_then(|_| refusal(&state.db, &key, &id))?;
            Some((id, name, key, why))
        })
        .collect();
    if refused.is_empty() {
        return 0;
    }
    {
        let mut rooms = state.voice_rooms.write().await;
        for (id, _, key, _) in &refused {
            if let Some(room) = rooms.get_mut(id) {
                room.participants.retain(|(k, _)| k != key);
            }
        }
        rooms.retain(|_, room| !room.participants.is_empty());
        // The seat goes too, unless they sit in another room they may be in.
        let mut live = state.live_conns.write().await;
        for (_, _, key, _) in &refused {
            if !rooms.values().any(|r| r.participants.iter().any(|(k, _)| k == key)) {
                live.voice_seat.remove(key);
            }
        }
    }
    for (_, name, key, why) in &refused {
        let message = format!("You were taken out of voice in {name}. {why}");
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: key.clone(), message });
    }
    crate::relay::handlers::broadcast::broadcast_voice_channel_list(state).await;
    refused.len()
}

/// Ask again about everyone seated, for as long as the server runs (started in relay/mod.rs).
pub async fn watch(state: Arc<RelayState>) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(ASK_AGAIN_SECS));
    let mut muted = muted_keys(&state.db).unwrap_or_default();
    loop {
        tick.tick().await;
        ask_again(&state, &mut muted).await;
    }
}

/// One round of [`watch`]. `muted` is who was muted at the round before: when that has changed the list
/// goes out again, since whoever was unmuted has been sent none of the rooms ([`for_socket`]).
async fn ask_again(state: &Arc<RelayState>, muted: &mut Vec<String>) {
    let taken_out = take_out_the_refused(state).await;
    let Some(now) = muted_keys(&state.db).filter(|now| *now != *muted) else { return };
    *muted = now;
    if taken_out == 0 {
        crate::relay::handlers::broadcast::broadcast_voice_channel_list(state).await;
    }
}

fn muted_keys(db: &Storage) -> Option<Vec<String>> {
    Some(db.list_muted().ok()?.into_iter().map(|m| m.public_key).collect())
}

#[cfg(test)]
#[path = "voice_access_tests.rs"]
mod tests;
