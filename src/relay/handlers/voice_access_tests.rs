// Child of voice_access.rs (#[path], so `use super::*` reaches everything it has): a voice room
// follows its channel's reading rule at every way in, against a real relay state. The socket half
// (each person's own copy of the list, and a refused join over /ws) is in features.rs,
// `each_person_is_sent_only_the_voice_rooms_they_may_join`.
//
// Seen red 2026-12-22, one run for each part taken out:
// the join not asking ("someone who may not read the channel took a seat in its voice room"); the
// signals and the credentials not asking ("a signal from someone who may not be there was passed on",
// "someone who may no longer be there was given the room's credentials"); a ban not asked about ("a
// banned person took a seat in a room anyone may read"); nobody taken out ("their role is taken away:
// taken out", "mel was out before vic was in"); any kind of signal passed on ("a person wrote the
// server's own signal"); and the start line gone from relay/mod.rs. And, for the mute (BUG-676), with it
// not asked about ("a muted person took a seat", "they are muted: taken out") with their list left as
// everyone's ("their app is told of no room"), and with a lifted mute not looked for ("the rooms are back").

use super::*;
use crate::relay::handlers::msg_handlers::{handle_voice_room, handle_voice_room_signal};
use humanity_protocol::chat_access::{PostLevel, ReadLevel};

fn block<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Runtime::new().expect("tokio rt").block_on(f)
}

/// A server with "lounge" (anyone reads it) and "crew" (verified people only), both with voice, and
/// four people with names here: vic and val verified, mel and mo not.
fn server(tag: &str) -> Arc<RelayState> {
    let state = Arc::new(RelayState::new(Storage::open_temp(&format!("voice_access_{tag}"))));
    for (id, read) in [("lounge", ReadLevel::Anyone), ("crew", ReadLevel::Verified)] {
        state.db.create_channel(id, id, None, "test", PostLevel::Members).unwrap();
        state.db.set_channel_access(id, read, PostLevel::Members).unwrap();
        assert!(state.db.channel_voice_enabled(id), "a new channel has voice on");
    }
    for key in ["vic", "val", "mel", "mo"] {
        state.db.register_name(key, key).unwrap();
    }
    for key in ["vic", "val"] {
        state.db.set_role(key, "verified").unwrap();
    }
    state
}

fn join(state: &Arc<RelayState>, key: &str, room: &str) {
    block(handle_voice_room(state, key, 1, "join".into(), Some(room.into()), None));
}

/// Who is in `room`, in the order they came.
fn who(state: &RelayState, room: &str) -> Vec<String> {
    block(async { state.voice_rooms.read().await.get(room).map_or(Vec::new(), |r| r.participants.iter().map(|(k, _)| k.clone()).collect()) })
}

/// Everything sent since `rx` was opened.
fn sent(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>) -> Vec<RelayMessage> {
    std::iter::from_fn(|| rx.try_recv().ok()).collect()
}

/// The notices `key` was sent among `msgs`.
fn told(msgs: &[RelayMessage], key: &str) -> Vec<String> {
    msgs.iter()
        .filter_map(|m| match m {
            RelayMessage::Private { to, message } if to == key => Some(message.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn joining_asks_who_may_read_the_channel() {
    let state = server("join");
    join(&state, "vic", "crew");
    assert_eq!(who(&state, "crew"), ["vic"], "a verified person joins a room for verified people");

    let mut rx = state.broadcast_tx.subscribe();
    join(&state, "mel", "crew");
    let msgs = sent(&mut rx);
    assert_eq!(who(&state, "crew"), ["vic"], "someone who may not read the channel took a seat in its voice room");
    let words = chat_access::read_refusal(&state.db, "mel", "crew").expect("mel may not read it").0;
    assert_eq!(told(&msgs, "mel"), [words], "in the words of a channel they can't read");
    assert_eq!(msgs.len(), 1, "and nobody in the room is told of them: {msgs:?}");

    // The room anyone may read takes them; voice switched off there takes nobody.
    join(&state, "mel", "lounge");
    assert_eq!(who(&state, "lounge"), ["mel"]);
    state.db.set_channel_voice_enabled("lounge", false).unwrap();
    join(&state, "mo", "lounge");
    assert!(!who(&state, "lounge").contains(&"mo".to_string()), "voice is off there");
}

#[test]
fn a_banned_person_joins_no_voice_room() {
    let state = server("banned");
    state.db.ban_user("mo", "mo").unwrap();
    join(&state, "mo", "lounge");
    assert!(who(&state, "lounge").is_empty(), "a banned person took a seat in a room anyone may read");
}

/// A muted person speaks in no voice room, and their app is sent no room at all, so it leaves the one
/// it was in rather than asking to join it again at every new list.
#[test]
fn a_muted_person_joins_no_voice_room() {
    let state = server("muted");
    join(&state, "vic", "lounge");
    state.db.mute_user("mo", "mo").unwrap();
    let mut rx = state.broadcast_tx.subscribe();
    join(&state, "mo", "lounge");
    assert_eq!(who(&state, "lounge"), ["vic"], "a muted person took a seat");
    assert_eq!(told(&sent(&mut rx), "mo"), [mute::WORDS], "and is told why");
    let rooms = |key: &str| match block(list_for(&state, key)) {
        RelayMessage::VoiceChannelList { channels } => channels.len(),
        other => panic!("a voice list: {other:?}"),
    };
    assert!(rooms("mo") == 0 && rooms("mel") > 0, "their app is told of no room; mel's still is");
    state.db.unmute_user("mo").unwrap();
    join(&state, "mo", "lounge");
    assert_eq!(who(&state, "lounge"), ["vic", "mo"], "unmuted, they are back");
}

/// Whoever is unmuted is sent the rooms again within a round of the watch, and a round in which no mute
/// changed sends nothing.
#[test]
fn whoever_is_unmuted_is_sent_the_rooms_again() {
    let state = server("unmuted");
    let mut muted = Vec::new();
    let mut rx = state.broadcast_tx.subscribe();
    let mut lists = |muted: &mut Vec<String>| {
        block(ask_again(&state, muted));
        sent(&mut rx).iter().filter(|m| matches!(m, RelayMessage::VoiceChannelList { .. })).count()
    };
    assert_eq!(lists(&mut muted), 0, "nothing has changed");
    state.db.mute_user("mo", "mo").unwrap();
    assert_eq!((lists(&mut muted), lists(&mut muted)), (1, 0), "muted: the rooms are taken away, once");
    state.db.unmute_user("mo").unwrap();
    assert_eq!((lists(&mut muted), lists(&mut muted)), (1, 0), "unmuted: the rooms are back, once");
    join(&state, "mo", "lounge");
    state.db.mute_user("mo", "mo").unwrap();
    assert_eq!(lists(&mut muted), 2, "the join's list, and one for the mute that took mo out");
}

/// Put `keys` in `room` without asking anything, as someone whose right was lost after joining.
fn seat(state: &RelayState, room: &str, keys: &[&str]) {
    block(async {
        let mut rooms = state.voice_rooms.write().await;
        let participants = keys.iter().map(|k| (k.to_string(), k.to_string())).collect();
        rooms.insert(room.to_string(), crate::relay::relay::VoiceRoom { name: room.to_string(), participants });
        for key in keys {
            crate::relay::handlers::live_conns::take_voice_seat(state, key, 1).await;
        }
    });
}

/// The kinds of signal passed on when `from` sends `to` one of `kind` in `room`.
fn passed_on(state: &Arc<RelayState>, from: &str, to: &str, room: &str, kind: &str) -> usize {
    let mut rx = state.broadcast_tx.subscribe();
    block(handle_voice_room_signal(state, from, to.into(), room.into(), kind.into(), serde_json::json!({ "key": "x" })));
    sent(&mut rx).iter().filter(|m| matches!(m, RelayMessage::VoiceRoomSignal { .. })).count()
}

#[test]
fn signals_pass_only_between_two_people_who_may_be_in_the_room() {
    let state = server("signals");
    seat(&state, "crew", &["vic", "val", "mel"]); // mel lost the right after joining
    for kind in ["offer", "answer", "ice"] {
        assert_eq!(passed_on(&state, "vic", "val", "crew", kind), 1, "{kind} between two people who may be there");
    }
    assert_eq!(passed_on(&state, "mel", "vic", "crew", "offer"), 0, "a signal from someone who may not be there was passed on");
    assert_eq!(passed_on(&state, "vic", "mel", "crew", "offer"), 0, "a signal to someone who may not be there was passed on");
    assert_eq!(passed_on(&state, "mo", "vic", "crew", "offer"), 0, "nor from someone who is not seated");
    assert_eq!(passed_on(&state, "vic", "val", "crew", "new_participant"), 0, "a person wrote the server's own signal");
}

#[test]
fn the_call_port_gives_a_room_s_credentials_to_whoever_may_be_in_it() {
    let state = server("creds");
    state.calls.set_listening("relay.example", 3478);
    seat(&state, "crew", &["vic", "mel"]);
    let refused = |key: &str| {
        let mut rx = state.broadcast_tx.subscribe();
        block(crate::relay::call_credentials::handle(&state, key, &serde_json::json!({ "type": "call_credentials", "room": "crew" })));
        let answer = sent(&mut rx).into_iter().find_map(|m| match m {
            RelayMessage::CallCredentials { creds, .. } => Some(creds.refused),
            _ => None,
        });
        answer.expect("every request is answered")
    };
    assert!(!refused("vic"), "someone who may be there gets them");
    assert!(refused("mel"), "someone who may no longer be there was given the room's credentials");
}

/// Each way of losing the right while seated: the person is out at the next look, told why, and their
/// seat is free; whoever still may be there stays.
#[test]
fn whoever_loses_the_right_is_taken_out_of_voice() {
    type Lose = fn(&RelayState);
    let ways: [(&str, &str, &str, Lose); 7] = [
        ("they are muted", "lounge", "mel", |s| s.db.mute_user("mel", "mel").unwrap()),
        ("their role is taken away", "crew", "val", |s| { s.db.set_role("val", "member").unwrap(); }),
        ("their name is released", "crew", "val", |s| { s.db.release_name("val").unwrap(); }),
        ("they are banned", "crew", "val", |s| s.db.ban_user("val", "val").unwrap()),
        ("they are banned, in a room anyone may read", "lounge", "val", |s| s.db.ban_user("val", "val").unwrap()),
        ("the channel's level is raised", "lounge", "mel", |s| { s.db.set_channel_access("lounge", ReadLevel::Verified, PostLevel::Members).unwrap(); }),
        ("the channel is deleted", "crew", "val", |s| { s.db.delete_channel("crew").unwrap(); }),
    ];
    for (n, (way, room, loser, lose)) in ways.into_iter().enumerate() {
        let state = server(&format!("lose_{n}"));
        join(&state, "vic", room);
        join(&state, loser, room);
        assert_eq!(who(&state, room), ["vic", loser], "{way}: both joined");
        assert_eq!(block(take_out_the_refused(&state)), 0, "{way}: nobody is taken out while they may be there");

        lose(&state);
        let mut rx = state.broadcast_tx.subscribe();
        let gone = block(take_out_the_refused(&state));
        let msgs = sent(&mut rx);
        let everyone = way == "the channel is deleted";
        assert_eq!(gone, if everyone { 2 } else { 1 }, "{way}: taken out");
        assert_eq!(who(&state, room), if everyone { vec![] } else { vec!["vic"] }, "{way}");
        assert!(told(&msgs, loser).iter().any(|m| m.starts_with("You were taken out of voice in ")), "{way}: told so: {msgs:?}");
        assert!(msgs.iter().any(|m| matches!(m, RelayMessage::VoiceChannelList { .. })), "{way}: the list is sent again");
        let seats = block(async { state.live_conns.read().await.voice_seat.clone() });
        assert!(!seats.contains_key(loser), "{way}: their seat is free");
        assert_eq!(seats.contains_key("vic"), !everyone, "{way}: vic keeps theirs");
    }
}

/// A newcomer is told who is there and connected to them, so whoever may no longer be there is taken
/// out first, not two seconds later.
#[test]
fn a_newcomer_is_never_connected_to_someone_who_may_not_be_there() {
    let state = server("newcomer");
    seat(&state, "crew", &["mel"]);
    let mut rx = state.broadcast_tx.subscribe();
    join(&state, "vic", "crew");
    assert_eq!(who(&state, "crew"), ["vic"], "mel was out before vic was in");
    let to_mel = sent(&mut rx).iter().any(|m| matches!(m, RelayMessage::VoiceRoomSignal { to, .. } if to == "mel"));
    assert!(!to_mel, "someone who may not be in the room was told who came into it");
}

/// The look every two seconds is started with the server.
#[test]
fn the_server_starts_the_look() {
    let main = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src/relay/mod.rs")).unwrap();
    assert!(main.contains("tokio::spawn(crate::relay::handlers::voice_access::watch(state.clone()));"), "relay/mod.rs starts voice_access::watch");
}
