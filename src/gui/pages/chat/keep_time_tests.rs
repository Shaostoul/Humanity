//! Lines whose time is up leave the screen (keep_time.rs), and the line above the box says the
//! room's own time.

use super::*;
use std::collections::HashMap;

fn line(room: &str, at: u64) -> ChatMessage {
    ChatMessage { sender_key: "ann".into(), content: format!("{room} {at}"), channel: room.into(), timestamp_ms: at, ..Default::default() }
}

fn room(id: &str, keep_minutes: Option<i64>) -> ChatChannel {
    ChatChannel { id: id.into(), name: id.into(), keep_minutes, ..Default::default() }
}

fn left(messages: &[ChatMessage]) -> Vec<&str> {
    messages.iter().map(|m| m.content.as_str()).collect()
}

/// ONLY THE LINES THE SERVER NAMED GO: those of the room it says (or, with no room, of every room
/// without a time of its own) sent before the time it says; never a pinned one, and never a line that
/// is no room of the server's or that the app or the server wrote on this screen.
///
/// Seen red 2026-12-24 with a pinned line taken for any other: "the pinned one and the newer one stay".
#[test]
fn only_the_lines_the_server_named_go() {
    let rooms = [room("global", None), room("local", None), room("quick", Some(5))];
    let pin = ChatPin { from_key: "ann".into(), from_name: "Ann".into(), content: "quick 20".into(), original_timestamp: 20, pinned_by: "Mod".into(), pinned_at: 21 };
    let pins = HashMap::from([("quick".to_string(), vec![pin])]);
    let mut all = Vec::new();
    for at in [10, 20, 30] {
        all.extend(["global", "local", "quick", "dm:ben", "p2pgroup:g"].map(|r| line(r, at)));
    }
    all.push(ChatMessage { origin: crate::gui::LineOrigin::Server, content: "quick, from the server".into(), ..line("quick", 5) });
    let after = |frame: serde_json::Value| {
        let mut m = all.clone();
        take_off(&mut m, &rooms, &pins, &frame);
        let kept: Vec<String> = left(&m).into_iter().map(String::from).collect();
        all.iter().map(|m| m.content.clone()).filter(|c| !kept.contains(c)).collect::<Vec<_>>()
    };
    assert_eq!(after(serde_json::json!({ "channel": "quick", "before": 30 })), ["quick 10"], "the pinned one and the newer one stay");
    assert_eq!(after(serde_json::json!({ "channel": "", "before": 25 })), ["global 10", "local 10", "global 20", "local 20"], "every room without a time of its own");
    assert_eq!(after(serde_json::json!({ "channel": "dm:ben", "before": 99 })), Vec::<String>::new(), "a private conversation is this device's own");
    assert_eq!(after(serde_json::json!({ "channel": "quick" })), Vec::<String>::new(), "a frame that names no time takes nothing");
}

/// A ROOM SAYS ITS OWN TIME, else the server's once the server has told it.
///
/// Seen red 2026-12-24 with the server's time put first: left: "Messages here are kept for one year.
/// Pinned ones stay.", right: "Messages here stay until someone deletes them."
#[test]
fn a_room_says_its_own_time_else_the_servers() {
    let mut state = GuiState::default();
    assert_eq!(kept_here(&state, &room("global", None)), None, "nothing before the server's settings come");
    let quick = kept_here(&state, &room("quick", Some(5)));
    assert_eq!(quick.as_deref(), Some("Messages here are kept for 5 minutes. Pinned ones stay."));
    state.servers.server_settings = Some(crate::relay::storage::ServerSettings::default());
    assert_eq!(kept_here(&state, &room("global", None)).as_deref(), Some("Messages here are kept for one year. Pinned ones stay."));
    assert_eq!(kept_here(&state, &room("announcements", Some(0))).as_deref(), Some("Messages here stay until someone deletes them."));
}
