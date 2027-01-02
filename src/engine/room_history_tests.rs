//! BUG-466 (1), 2026-12-08: the open room read again when the relay says this socket fell behind
//! (`resync`), and what the read brings merged into what is shown (gui/pages/chat/room_history.rs).
//! Each test was seen red first; the list is at the end of this file. It lives in engine/ because it
//! drives the engine's frame arms (frame_ws_poll.rs, bg_connections.rs), and gui code never reaches
//! up into the engine (the crate layers lint, 2026-12-08).

use crate::gui::pages::chat::room_history::*;
use crate::gui::GuiState;
use serde_json::{json, Value};

const ME: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
const ANN: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";
const BEN: &str = "c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3";
const CY: &str = "d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4";

/// The app with #global open and read once (as opening it does), signed in on a recording socket;
/// the socket's sent frames come back too. The server is a closed local port, so nothing reaches out.
fn room_app() -> (GuiState, std::sync::mpsc::Receiver<String>) {
    crate::config::keep_saves_off_disk();
    let mut gs = GuiState::default();
    gs.servers.server_url = "http://127.0.0.1:9".into();
    gs.profile.profile_public_key = ME.into();
    gs.chat.chat_active_channel = "global".into();
    gs.chat.chat_channels.push(crate::gui::ChatChannel { id: "global".into(), name: "global".into(), ..Default::default() });
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.history_fetched = true;
    (gs, sent)
}

/// One frame from the relay, through the pump's own arms (engine/frame_ws_poll.rs `on_frame`). What it leaves for after
/// the frame.
fn frame(gs: &mut GuiState, val: Value) -> Vec<crate::engine::frame_ws_poll::Deferred> {
    let mut out = Vec::new();
    crate::engine::frame_ws_poll::on_frame(gs, &val, "", 0.0, &mut out);
    out
}

/// A room line as the relay sends it, live or in a read.
fn line(from: &str, name: &str, ts: u64, words: &str) -> Value {
    json!({ "type": "chat", "from": from, "from_name": name, "content": words, "timestamp": ts, "channel": "global" })
}

/// A live line arriving on the socket.
fn live(gs: &mut GuiState, from: &str, name: &str, ts: u64, words: &str) {
    frame(gs, line(from, name, ts, words));
}

/// A room read's answer (room_history.rs `read_room`): the lines, and the reactions and pins when given.
fn answer(lines: &[Value], reactions: Option<Value>, pins: Option<Value>) -> String {
    let mut a = json!({ "messages": lines, "cursor": 0 });
    if let Some(r) = reactions {
        a["reactions"] = r;
    }
    if let Some(p) = pins {
        a["pins"] = p;
    }
    a.to_string()
}

/// What #global shows, in order: each line's words, or the key of a line in the app's own voice.
fn shown(gs: &GuiState) -> Vec<String> {
    gs.chat.chat_messages
        .iter()
        .filter(|m| m.channel == "global")
        .map(|m| m.origin.voice().map_or_else(|| m.content.clone(), |v| format!("[{}]", v.key())))
        .collect()
}

/// THE OPEN ROOM IS READ AGAIN ON A RESYNC, AND A SKIPPED LINE SHOWS ONCE, IN ITS PLACE. Ann's line
/// at 3,000 never reached this socket (it fell behind the relay's broadcast channel); the relay
/// says so. The pump's `resync` arm sends the open room back to the read it got when it was opened;
/// a live line comes before that read's answer; the answer holds the lines shown, the skipped one
/// and the live one. The skipped line shows once, between the lines before and after it, and no
/// line already shown is shown twice. Nothing is read for a direct message.
#[test]
fn a_resync_reads_the_open_room_again_and_a_skipped_line_shows_once_in_its_place() {
    let (mut gs, _sent) = room_app();
    live(&mut gs, ANN, "Ann", 1_000, "Seeds are in.");
    live(&mut gs, BEN, "Ben", 2_000, "Tomatoes too.");
    frame(&mut gs, json!({ "type": "resync" }));
    assert!(!gs.chat.history_fetched, "a resync reads the open room again, through the read it got when it was opened");
    live(&mut gs, CY, "Cy", 4_000, "Water at noon.");
    let read = [
        line(ANN, "Ann", 1_000, "Seeds are in."),
        line(BEN, "Ben", 2_000, "Tomatoes too."),
        line(ANN, "Ann", 3_000, "And the beans."),
        line(CY, "Cy", 4_000, "Water at noon."),
    ];
    take_room(&mut gs, "global", &answer(&read, None, None));
    assert_eq!(
        shown(&gs),
        ["Seeds are in.", "Tomatoes too.", "And the beans.", "Water at noon."],
        "the skipped line shows once, in its place, and no line shown is shown twice"
    );
    // The same read again changes nothing.
    take_room(&mut gs, "global", &answer(&read, None, None));
    assert_eq!(shown(&gs).len(), 4, "a line already shown is never added again");

    // A direct message open: its history lives on this device, and nothing is asked of the server.
    gs.chat.chat_active_channel = format!("dm:{ANN}");
    gs.chat.history_fetched = true;
    frame(&mut gs, json!({ "type": "resync" }));
    assert!(gs.chat.history_fetched, "nothing is read for a direct message");
}

/// THE SERVER'S BOARD IS ASKED FOR AGAIN ON A RESYNC: its answer (`task_list_response`, sent through
/// the same broadcast channel) may have been skipped. Asked as on every connect, `task_list`.
#[test]
fn a_resync_asks_for_the_servers_board_again() {
    let (mut gs, sent) = room_app();
    while sent.try_recv().is_ok() {}
    frame(&mut gs, json!({ "type": "resync" }));
    let frames: Vec<Value> = sent.try_iter().filter_map(|s| serde_json::from_str(&s).ok()).collect();
    assert!(frames.iter().any(|f| f["type"] == "task_list"), "the board is asked for again: {frames:?}");
}

/// THE SHARED WORLD HEARS OF A SKIP TOO, by its own router (engine/net_route.rs `missed`): somebody who came into view may
/// have been among what was skipped (2026-12-24).
#[test]
fn a_resync_reaches_the_shared_world() {
    let (mut gs, _sent) = room_app();
    let out = frame(&mut gs, json!({ "type": "resync" }));
    assert!(out.iter().any(|d| matches!(d, crate::engine::frame_ws_poll::Deferred::Game(said) if said.contains("resync"))));
}

/// WHAT A ROOM READ BRINGS IS THE SERVER'S: an edit skipped on the way is taken (never on the line
/// of mine being edited here), the room's reactions are exactly the server's when its answer holds
/// them all (so one taken back while this socket was behind is gone, and one still there stays),
/// and its pins are the server's list. A reply's context comes with a line new here, as it does live.
#[test]
fn a_room_read_takes_edits_reactions_and_pins_from_the_server() {
    let (mut gs, _sent) = room_app();
    live(&mut gs, ANN, "Ann", 1_000, "Seeds are in.");
    live(&mut gs, BEN, "Ben", 2_000, "Tomatoes too.");
    live(&mut gs, ME, "Me", 2_500, "Mine, as sent.");
    // Cy reacted to Ann's line and took it back while this socket was behind; Ben's reaction stays.
    frame(&mut gs, json!({ "type": "reaction", "target_from": ANN, "target_timestamp": 1_000, "emoji": "x", "from": CY }));
    frame(&mut gs, json!({ "type": "reaction", "target_from": ANN, "target_timestamp": 1_000, "emoji": "+", "from": BEN }));
    // I am editing my own line here.
    gs.chat.chat_edit_target = Some((2_500, "Mine, being edited".into()));
    let mut reply = line(CY, "Cy", 3_000, "Noon, then.");
    reply["reply_to"] = json!({ "from": BEN, "from_name": "Ben", "content": "Tomatoes too.", "timestamp": 2_000 });
    let read = [
        line(ANN, "Ann", 1_000, "Seeds are in."),
        line(BEN, "Ben", 2_000, "Tomatoes, and peppers."),
        line(ME, "Me", 2_500, "Mine, edited on my phone."),
        reply,
    ];
    let reactions = json!([{ "target_from": ANN, "target_timestamp": 1_000, "emoji": "+", "reactor_key": BEN, "reactor_name": "Ben" }]);
    let pins = json!([{ "from_key": BEN, "from_name": "Ben", "content": "Tomatoes, and peppers.", "original_timestamp": 2_000, "pinned_by": "Ann", "pinned_at": 9 }]);
    take_room(&mut gs, "global", &answer(&read, Some(reactions), Some(pins)));

    assert_eq!(
        shown(&gs),
        ["Seeds are in.", "Tomatoes, and peppers.", "Mine, as sent.", "Noon, then."],
        "an edit skipped on the way is taken, and the line I am editing keeps its words"
    );
    let ann = gs.chat.chat_messages.iter().find(|m| m.sender_key == ANN).unwrap();
    assert_eq!(ann.reactions.len(), 1, "a reaction taken back while behind is gone: {:?}", ann.reactions);
    assert_eq!(ann.reactions.get("+").map(Vec::as_slice), Some(&[BEN.to_string()][..]), "and one still there stays");
    let pinned = gs.chat.chat_pins.get("global").expect("the room's pins are the server's");
    assert_eq!(pinned.len(), 1);
    assert_eq!(pinned[0].content, "Tomatoes, and peppers.");
    let noon = gs.chat.chat_messages.iter().find(|m| m.sender_key == CY).unwrap();
    assert_eq!(noon.reply_to.as_ref().map(|r| r.sender_key.as_str()), Some(BEN), "a reply's context comes with it");

    // An answer that may have been cut short (REACTIONS of them) only adds: a line it does not
    // name may still have reactions.
    let many: Vec<Value> = (0..REACTIONS as u64)
        .map(|i| json!({ "target_from": CY, "target_timestamp": 3_000, "emoji": format!("e{i}"), "reactor_key": ANN, "reactor_name": "Ann" }))
        .collect();
    take_reactions(&mut gs, "global", &many);
    let ann = gs.chat.chat_messages.iter().find(|m| m.sender_key == ANN).unwrap();
    assert!(ann.reactions.contains_key("+"), "a cut-short answer takes nothing away");
}

/// A GAP LONGER THAN ONE READ IS SAID, NEVER SILENT. Sixty lines came while this socket was behind;
/// one read brings the newest fifty, and the server has no way to ask for those before them. The
/// line before the gap stays, the line in the app's own voice stands where lines are missing, and
/// the read's lines follow; the same read again marks nothing more.
#[test]
fn a_gap_longer_than_one_read_is_marked_never_silent() {
    let (mut gs, _sent) = room_app();
    live(&mut gs, ANN, "Ann", 1_000, "Before the gap.");
    let read: Vec<Value> = (0..PAGE as u64).map(|i| line(BEN, "Ben", 10_000 + i, &format!("line {i}"))).collect();
    take_room(&mut gs, "global", &answer(&read, None, None));
    let now = shown(&gs);
    assert_eq!(&now[..3], ["Before the gap.", "[chat.room_gap]", "line 0"], "the gap is marked where lines are missing");
    assert_eq!(now.len(), PAGE + 2);
    take_room(&mut gs, "global", &answer(&read, None, None));
    assert_eq!(shown(&gs).iter().filter(|s| *s == "[chat.room_gap]").count(), 1, "the same gap is marked once");
}

/// A ROOM BUSIER THAN ANYBODY CAN READ SAYS HOW MANY LINES THERE WERE beside those that came (the relay's room_pace.rs, 2027-01-01): in the
/// open room, in the app's own voice, and not for another room. Opened again, the room has them all and the note is gone.
#[test]
fn a_busy_room_says_how_many_lines_there_were_besides() {
    let (mut gs, _sent) = room_app();
    live(&mut gs, ANN, "Ann", 1_000, "Seeds are in.");
    frame(&mut gs, json!({ "type": "room_more", "channel": "help", "count": 7 }));
    frame(&mut gs, json!({ "type": "room_more", "channel": "global", "count": 0 }));
    assert_eq!(shown(&gs), ["Seeds are in."]);
    frame(&mut gs, json!({ "type": "room_more", "channel": "global", "count": 1_234 }));
    assert_eq!(shown(&gs), ["Seeds are in.", "[chat.room_more]"]);
    let note = gs.chat.chat_messages.last().and_then(|m| m.origin.voice()).expect("the app's own voice").text().to_string();
    assert!(note.contains("234"), "{note}");
}

/// A READ THAT REACHES BACK TO WHAT WAS SHOWN MARKS NOTHING: its oldest line was shown; it is not
/// full (so it is the whole room); or nothing was shown yet (a room just opened).
#[test]
fn a_read_that_reaches_back_to_what_was_shown_marks_nothing() {
    let marks = |gs: &GuiState| shown(gs).iter().filter(|s| *s == "[chat.room_gap]").count();
    // Its oldest line was shown.
    let (mut gs, _sent) = room_app();
    live(&mut gs, ANN, "Ann", 1_000, "Old.");
    live(&mut gs, ANN, "Ann", 10_000, "line 0");
    let read: Vec<Value> = (0..PAGE as u64).map(|i| line(ANN, "Ann", 10_000 + i, &format!("line {i}"))).collect();
    take_room(&mut gs, "global", &answer(&read, None, None));
    assert_eq!(marks(&gs), 0, "a read whose oldest line was shown leaves no gap");
    // Not full.
    let (mut gs, _sent) = room_app();
    live(&mut gs, ANN, "Ann", 1_000, "Old.");
    let read: Vec<Value> = (0..(PAGE as u64 - 1)).map(|i| line(BEN, "Ben", 10_000 + i, &format!("line {i}"))).collect();
    take_room(&mut gs, "global", &answer(&read, None, None));
    assert_eq!(marks(&gs), 0, "a read that is not full is the whole room");
    // Nothing shown yet.
    let (mut gs, _sent) = room_app();
    let read: Vec<Value> = (0..PAGE as u64).map(|i| line(BEN, "Ben", 10_000 + i, &format!("line {i}"))).collect();
    take_room(&mut gs, "global", &answer(&read, None, None));
    assert_eq!(marks(&gs), 0, "a room just opened shows its newest lines, no gap");
}

/// A PARKED SERVER'S BRIDGED ROOMS ARE READ AGAIN ON A RESYNC: it keeps their lines in memory for
/// the Commons view, so each of its federated channels goes back in its read queue (once), and its
/// merge keeps each line once (engine/bg_connections.rs `bg_resync`). A room that is not bridged is
/// not kept, and before its first read nothing is queued.
#[test]
fn a_parked_server_reads_its_bridged_rooms_again_on_a_resync() {
    crate::config::keep_saves_off_disk();
    let mut gs = GuiState::default();
    let room = |id: &str, federated: bool| crate::gui::ChatChannel { id: id.into(), name: id.into(), federated, ..Default::default() };
    gs.chat.connections.push(crate::gui::ServerConnection {
        url: "bug466-parked.example".into(),
        channels: vec![room("garden", true), room("lounge", false)],
        history_fetched: true,
        ..Default::default()
    });
    crate::engine::bg_connections::bg_resync(&mut gs, 0);
    assert_eq!(gs.chat.connections[0].history_queue, ["garden"], "its bridged room is read again");
    crate::engine::bg_connections::bg_resync(&mut gs, 0);
    assert_eq!(gs.chat.connections[0].history_queue, ["garden"], "once");
    gs.chat.connections[0].history_queue.clear();
    gs.chat.connections[0].history_fetched = false;
    crate::engine::bg_connections::bg_resync(&mut gs, 0);
    assert!(gs.chat.connections[0].history_queue.is_empty(), "nothing before its first read");
}

// Seen red first, 2026-12-08, each against the code before this change (put back by hand, run with
// `just test-lib room_history`, then restored):
//  - the pump's `resync` arm as it was (mailbox::on_resync alone): the first test failed at "a
//    resync reads the open room again", and the board test at "the board is asked for again".
//  - take_room as the pump's merge was (each line pushed at the bottom unless its sender and time
//    were shown; no reactions, pins or gap): "the skipped line shows once, in its place" (it came
//    after Cy's later line), "an edit skipped on the way is taken", and "the gap is marked where
//    lines are missing".
//  - bg_resync as it was (its mailbox alone): "its bridged room is read again".
