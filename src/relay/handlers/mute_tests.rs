// Child of mute.rs: what a muted person may and may not do, against a real relay state. The socket
// half (the gate is asked before anything acts on a message, and their app leaves voice) is in
// features.rs, `a_mute_holds_over_a_real_socket`; the voice rooms' own rule is in voice_access_tests.rs.

use super::*;
use serde_json::json;
use std::sync::Arc;

/// Four people: Loud (muted), Quiet, Ada (an admin) and Mo (a moderator).
fn server(tag: &str) -> Arc<RelayState> {
    let state = Arc::new(RelayState::new(Storage::open_temp(&format!("mute_{tag}"))));
    for (key, role) in [("loud", ""), ("quiet", ""), ("ada", "admin"), ("mo", "mod")] {
        state.db.register_name(key, key).unwrap();
        if !role.is_empty() {
            state.db.set_role(key, role).unwrap();
        }
    }
    state.db.mute_user("loud", "loud").unwrap();
    state
}

/// What `key` was told since `rx` was opened.
fn told(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>, key: &str) -> Vec<String> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|m| match m {
            RelayMessage::Private { to, message } if to == key => Some(message),
            _ => None,
        })
        .collect()
}

/// Every message that puts words before others stops, with the reason; unmuted, none does. Reading,
/// taking down one's own line, and the way to the admins stay open.
///
/// Seen red 2026-12-22 with only a new line asked about, as before: "a muted person's edit went through".
#[test]
fn a_muted_person_puts_no_words_before_others() {
    let state = server("posts");
    let mut rx = state.broadcast_tx.subscribe();
    for kind in POSTS {
        assert!(refused(&state, "loud", &json!({ "type": kind })), "a muted person's {kind} went through");
        assert_eq!(told(&mut rx, "loud"), [WORDS], "{kind}: told why, once");
        assert!(!refused(&state, "quiet", &json!({ "type": kind })), "{kind}: nobody else is stopped");
    }
    for kind in ["delete", "delete_by_id", "search", "dm_put", "dm_fetch", "voice_room", "report_v2", "profile_update", "listing_delete"] {
        assert!(!refused(&state, "loud", &json!({ "type": kind })), "{kind} is not for this gate to stop");
    }
    assert!(told(&mut rx, "loud").is_empty() && told(&mut rx, "quiet").is_empty());
    state.db.unmute_user("loud").unwrap();
    assert!(!refused(&state, "loud", &json!({ "type": "chat" })), "unmuted, they may post again");
    state.db.set_role("loud", "muted").unwrap();
    assert!(refused(&state, "loud", &json!({ "type": "chat" })), "a mute from before v0.246 is a role");
}

/// A muted person may call and trade with the people who can lift the mute, and with nobody else. They
/// may still answer a call someone else makes to them.
///
/// Seen red 2026-12-22 with calls not asked about ("Loud rang quiet"), and with staff not told apart
/// ("the way to ask about the mute").
#[test]
fn a_muted_person_reaches_only_the_admins_and_moderators() {
    let state = server("calls");
    for to in ["quiet", "ada", "mo", "loud"] {
        let open = to != "quiet";
        let ring = json!({ "type": "voice_call", "action": "ring", "to": to });
        let trade = json!({ "type": "trade_request", "target_key": to });
        for (what, raw) in [("rang", ring), ("sent a trade to", trade)] {
            assert_eq!(!refused(&state, "loud", &raw), open, "Loud {what} {to} (true: went through; staff are the way to ask about the mute)");
            assert!(!refused(&state, "quiet", &raw), "nobody else is stopped");
        }
        for action in ["accept", "reject", "hangup"] {
            assert!(!refused(&state, "loud", &json!({ "type": "voice_call", "action": action, "to": to })), "{action} answers a call");
        }
    }
    // An app that skips the ring and signals at once gets no further.
    use crate::relay::handlers::reach::call_may_pass;
    for to in ["quiet", "ada", "loud"] {
        state.db.set_reach_settings(to, &[("call", "anyone")]).unwrap();
    }
    assert!(!call_may_pass(&state, "loud", "quiet", "accept", None), "a call nobody let through");
    assert!(call_may_pass(&state, "loud", "ada", "ring", None), "an admin who takes calls gets this one");
    assert!(call_may_pass(&state, "quiet", "loud", "ring", None), "and someone who calls the muted person reaches them");
    assert!(call_may_pass(&state, "loud", "quiet", "accept", None), "who may answer: the other chose to hear them");
}

/// Each type in the list is one the server reads: a misspelt one would stop nothing.
#[test]
fn every_type_in_the_list_is_one_the_server_reads() {
    let relay = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src/relay/relay.rs")).unwrap();
    for kind in POSTS.iter().chain(&["voice_call", "trade_request"]) {
        assert!(relay.contains(&format!("rename = \"{kind}\"")) || relay.contains(&format!("Some(\"{kind}\")")), "no message is of type {kind}");
    }
}
