// Child of msg_handlers.rs (#[path], so `use super::*` reaches everything it has),
// moved out under the file-size ratchet on 2026-10-09 (tests/file_size_ratchet.rs).

use super::*;
use crate::relay::relay::{Peer, RelayState};

fn fresh_state() -> Arc<RelayState> {
    let db = Storage::open_temp("reach");
    Arc::new(RelayState::new(db))
}

fn block<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Runtime::new().expect("tokio rt").block_on(f)
}

/// A real Dilithium identity, for the friendship certificate tests.
fn identity(seed_byte: u8) -> (Vec<u8>, String) {
    let seed = vec![seed_byte; 32];
    let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
    let hex_pk = hex::encode(
        humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed).public_key(),
    );
    (seed, hex_pk)
}

/// Mark `key` as connected, the way a socket that finished identify is.
fn connect(st: &Arc<RelayState>, key: &str) {
    block(async {
        st.peers.write().await.insert(
            key.to_string(),
            Peer {
                public_key_hex: key.to_string(),
                display_name: None,
                upload_token: None,
                conn_id: 1,
            },
        );
    });
}

/// A member who keeps the default and hides their presence.
fn hidden_member(st: &Arc<RelayState>, key: &str) {
    st.db.join_server(key, key).unwrap();
    assert!(st.db.presence_hidden(key), "precondition: new members join hidden");
}

/// A member who chose to show their presence.
fn visible_member(st: &Arc<RelayState>, key: &str) {
    st.db.join_server(key, key).unwrap();
    st.db.set_hide_presence(key, false).unwrap();
}

/// Everything addressed to `who` that a handler put on the broadcast bus, in
/// a form two runs can be compared by.
fn replies_to(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>, who: &str) -> Vec<String> {
    let mut out = Vec::new();
    while let Ok(msg) = rx.try_recv() {
        match msg {
            RelayMessage::Private { to, message } if to == who => {
                out.push(message);
            }
            RelayMessage::VoiceCall { to, action, .. } if to == who => {
                out.push(format!("voice_call {action}"));
            }
            RelayMessage::WebrtcSignal { to, signal_type, .. } if to == who => {
                out.push(format!("webrtc_signal {signal_type}"));
            }
            _ => {}
        }
    }
    out
}

/// The defect (3.7.3): these three answered "not online" for an offline
/// target and stayed silent for an online one, whoever the target was, so
/// ringing a person who hides their presence told you whether they were
/// connected. Now a hidden target's sender gets the same reply in both
/// states, an online hidden target still receives what was sent, and a
/// visible offline target is still reported offline.
///
/// Seen red 2026-10-09: with `may_report_offline` returning true for
/// everyone (the presence check disabled), the first comparison failed for
/// voice_call: the hidden offline target's caller got "User is not
/// online." and the hidden online target's caller got nothing. Restored, it
/// passes.
#[test]
fn hidden_presence_gets_the_same_answer_online_or_not() {
    let st = fresh_state();
    let caller = "caller_key";
    let (hid_on, hid_off, vis_off) = ("hidden_online_key", "hidden_offline_key", "visible_offline_key");
    hidden_member(&st, hid_on);
    hidden_member(&st, hid_off);
    visible_member(&st, vis_off);
    connect(&st, caller);
    connect(&st, hid_on);
    // This test is about presence, so "who can reach me" (handlers/reach.rs, tested in
    // reach_tests.rs) is set out of its way: each target takes calls from
    // anyone and shares a voice room with the caller, which lets a direct-connection offer in.
    for t in [hid_on, hid_off, vis_off] {
        st.db.set_reach_settings(t, &[("call", "anyone")]).unwrap();
    }
    let lounge = crate::relay::relay::VoiceRoom {
        name: "Lounge".into(),
        participants: [caller, hid_on, hid_off, vis_off].iter().map(|k| (k.to_string(), k.to_string())).collect(),
    };
    block(async { st.voice_rooms.write().await.insert("lounge".into(), lounge) });

    // A ring and a direct-connection offer.
    type SendFn = fn(&Arc<RelayState>, &str, &str);
    let sends: [(&str, SendFn); 2] = [
        ("voice_call", |st, from, to| {
            block(handle_voice_call(st, from, to.to_string(), "ring".to_string(), None))
        }),
        ("webrtc_signal", |st, from, to| {
            block(handle_webrtc_signal(
                st,
                from,
                to.to_string(),
                "dc_offer".to_string(),
                serde_json::json!({ "sdp": "x" }),
                None,
                None,
            ))
        }),
    ];
    // Send once to `target`; what the caller saw, and what the target got.
    let probe = |send: SendFn, target: &str| -> (Vec<String>, Vec<String>) {
        let mut to_caller = st.broadcast_tx.subscribe();
        let mut to_target = st.broadcast_tx.subscribe();
        send(&st, caller, target);
        (replies_to(&mut to_caller, caller), replies_to(&mut to_target, target))
    };
    for (name, send) in sends {
        let (caller_saw_online, target_got) = probe(send, hid_on);
        let (caller_saw_offline, _) = probe(send, hid_off);
        assert_eq!(
            caller_saw_online, caller_saw_offline,
            "{name}: a hidden person's caller must get the same reply online or not"
        );
        assert_eq!(target_got.len(), 1, "{name}: a hidden online target still gets it: {target_got:?}");
        let (caller_saw_visible, _) = probe(send, vis_off);
        // A ring is answered in the call's own words (BUG-456, 2026-12-01): `voice_call offline`
        // from the callee, so the caller's app ends its ring and says so; before, a bare line
        // the apps did not tie to the ring, which kept "calling". Seen red before the fix:
        // left ["User is not online."].
        let offline_reply = if name == "voice_call" { "voice_call offline" } else { "User is not online." };
        assert_eq!(
            caller_saw_visible,
            vec![offline_reply.to_string()],
            "{name}: a visible offline target is still reported offline"
        );
    }
}

/// A gift (2026-12-12, docs/design/contributions.md): a stranger's `dm_put` flagged `gift`
/// reaches someone this server takes gifts for (data/contributions.json `send_to`) whose messages
/// are from friends only, at a stranger's knock; "nobody" still refuses it, and to anyone else the
/// flag is worth nothing (the ordinary refusal).
/// Seen red 2026-12-12 with the gift rule taken out of dm_gate: "a gift reaches a receiver".
#[test]
fn a_gift_reaches_a_receiver_and_no_one_else() {
    use crate::relay::handlers::reach::{dm_gate, gift_receivers, Cost, DmAsk};
    let st = fresh_state();
    let receiver = gift_receivers().first().expect("data/contributions.json names a receiver").clone();
    let (_, stranger) = identity(41);
    let (_, someone) = identity(42);
    let gate = |to: &str, ask: DmAsk| dm_gate(&st, &stranger, to, None, ask, "", None);
    assert_eq!(gate(&receiver, DmAsk::Ordinary), None, "the control: an ordinary DM to a friends-only receiver is refused");
    assert_eq!(gate(&receiver, DmAsk::Gift), Some(Cost::Knock), "a gift reaches a receiver");
    assert_eq!(gate(&someone, DmAsk::Gift), None, "a gift to someone who takes none is refused like any DM");
    st.db.set_reach_settings(&receiver, &[("message", "nobody")]).unwrap();
    assert_eq!(gate(&receiver, DmAsk::Gift), None, "nobody means nobody");
}
