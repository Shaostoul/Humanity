// Child of chat/outbox.rs (#[path]): the chat's outbox and sent mark, through the chat's real send
// path (chat.rs `send_composed_content`) and the relay's answers, with a socket that records what
// is sent and none at all for "offline". What one app sends to Ben is opened with Ben's seed.

use super::*;
use crate::engine::block::tests::{app, identity, tidy};
use crate::gui::ChatMessage;
use serde_json::Value;
use std::sync::mpsc::Receiver;

fn kyber(seed: &[u8]) -> String {
    crate::net::dm_pq::DmPqKeypair::from_bip39_seed(seed).unwrap().public_base64()
}

/// Ann, signed in on a server, with Ben's checked key card, in her DM with Ben, OFFLINE (no socket).
/// Returns her app, Ben's key and Ben's seed.
fn ann(n: u8, tag: &str) -> (GuiState, String, Vec<u8>) {
    let ((sa, ka), (sb, kb)) = (identity(n), identity(n + 1));
    let mut gs = app(&ka, &sa, tag);
    // The server the recording socket dials (WsClient::recording), so a line kept offline is for it.
    gs.servers.server_url = "https://recording.invalid".to_string();
    gs.identity.peer_kyber_keys.insert(kb.clone(), kyber(sb.secret()));
    gs.chat.chat_active_channel = format!("dm:{kb}");
    gs.chat.ws_client = None;
    (gs, kb, sb.secret().to_vec())
}

/// Give `gs` a fresh connection, signed in, its mailbox read: what it sends is recorded.
fn reconnect(gs: &mut GuiState) -> Receiver<String> {
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = true;
    gs.chat.dm_fetch = crate::net::mailbox_fetch::MailboxFetch::already_read();
    gs.chat.pass_pacer = Default::default();
    sent
}

/// Give `gs` a fresh connection that is OPEN BUT NOT YET SIGNED IN: the relay has not answered the
/// identify, so it drops every frame but that (relay.rs), and this connection's mailbox is unread.
fn open_not_signed_in(gs: &mut GuiState) -> Receiver<String> {
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    gs.chat.ws_identified = false;
    gs.chat.dm_fetch = Default::default();
    gs.chat.pass_pacer = Default::default();
    sent
}

fn frames(sent: &Receiver<String>) -> Vec<Value> {
    sent.try_iter().map(|f| serde_json::from_str(&f).unwrap()).collect()
}

/// The words of every `dm_put` to `to` among `frames`, opened with `seed`, in the order sent.
fn opened(frames: &[Value], to: &str, seed: &[u8]) -> Vec<String> {
    let kp = crate::net::dm_pq::DmPqKeypair::from_bip39_seed(seed).unwrap();
    frames
        .iter()
        .filter(|v| v["type"] == "dm_put" && v["to"] == to)
        .map(|v| crate::net::dm_pq::parse_verify_inner(&crate::net::dm_pq::open_v2(&kp, v["content"].as_str().unwrap()).unwrap()).unwrap().text)
        .collect()
}

fn row<'a>(gs: &'a GuiState, words: &str) -> &'a ChatMessage {
    gs.chat.chat_messages.iter().find(|m| m.content == words).expect("its row")
}

fn status(gs: &GuiState, words: &str) -> Option<String> {
    super::super::line_limit::status_words(row(gs, words), super::super::line_limit::now_ms())
}

/// A DIRECT MESSAGE WRITTEN OFFLINE WAITS, AND GOES ONCE WHEN THE CONNECTION RETURNS, IN ORDER.
/// Offline, two messages are kept (not refused, nothing sent, "Waiting to send" on each), and the
/// outbox holds only their sealed form (the words are nowhere in it). On the next connection each
/// goes exactly once, in the order written (Ben opens "one", then "two"), my own copy of each too;
/// more frames, and a second reconnect before any answer, send none again on the same connection.
/// The server takes them (`dm_put_ok` for each ref): the sent mark shows, and the outbox is empty,
/// so a later reconnect sends nothing.
///
/// Seen red 2026-11-30 with `pump` not skipping what `went` already holds: "once on this
/// connection" failed (each pump sent both again).
#[test]
fn a_dm_written_offline_waits_and_goes_once_when_the_connection_returns() {
    let (mut gs, ben, ben_seed) = ann(81, "outbox-dm");
    let me = gs.profile.profile_public_key.clone();
    assert!(super::super::send_composed_content(&mut gs, "one: meet at the well at noon"), "kept, not refused");
    assert!(super::super::send_composed_content(&mut gs, "two"));
    assert_eq!(row(&gs, "two").send_state, LineSend::Waiting);
    assert_eq!(status(&gs, "two").as_deref(), Some(humanity_core::i18n::t("chat.line_waiting")));
    let store = gs.chat.dm_store.as_ref().unwrap();
    assert_eq!(store.outbox().len(), 2, "both wait in the outbox");
    for e in store.outbox() {
        assert!(!e.to_them.contains("well at noon") && !e.to_me.contains("well at noon"), "only the sealed form waits");
    }
    let sent = reconnect(&mut gs);
    pump(&mut gs, Instant::now(), false);
    let f = frames(&sent);
    assert_eq!(opened(&f, &ben, &ben_seed), vec!["one: meet at the well at noon".to_string(), "two".to_string()], "each once, in order");
    assert_eq!(f.iter().filter(|v| v["type"] == "dm_put" && v["to"] == me.as_str()).count(), 2, "my own copy of each");
    assert_eq!(row(&gs, "two").send_state, LineSend::Sending);
    for _ in 0..5 {
        pump(&mut gs, Instant::now(), false);
    }
    assert!(frames(&sent).is_empty(), "once on this connection");
    // Both taken by the server.
    for v in f.iter().filter(|v| v["to"] == ben.as_str()) {
        let answer = Answer::read(&serde_json::json!({ "type": "dm_put_ok", "ref": v["ref"] })).expect("each carries a ref");
        assert!(on_answer(&mut gs, &answer));
    }
    assert_eq!(row(&gs, "two").send_state, LineSend::Posted);
    assert!(shows_mark(row(&gs, "two"), &me), "the server has it: the mark");
    assert!(gs.chat.dm_store.as_ref().unwrap().outbox().is_empty());
    gs.chat.ws_client = None;
    pump(&mut gs, Instant::now(), false);
    let sent = reconnect(&mut gs);
    pump(&mut gs, Instant::now(), false);
    assert!(frames(&sent).is_empty(), "a reconnect sends nothing the server already has");
    tidy(&gs);
}

/// One that went on a connection that closed before its answer goes again on the next connection
/// (once there), and reads "Waiting to send" while there is none.
///
/// Seen red 2026-11-30 with `pump` keeping `went` when the connection closed: "the connection
/// closed first" failed (the row still read Sending...).
#[test]
fn a_dm_whose_answer_never_came_goes_again_on_the_next_connection() {
    let (mut gs, ben, ben_seed) = ann(83, "outbox-again");
    let sent = reconnect(&mut gs);
    assert!(super::super::send_composed_content(&mut gs, "are you there"));
    assert_eq!(opened(&frames(&sent), &ben, &ben_seed).len(), 1, "connected: it goes at once");
    assert_eq!(row(&gs, "are you there").send_state, LineSend::Sending);
    gs.chat.ws_client = None;
    pump(&mut gs, Instant::now(), false);
    assert_eq!(row(&gs, "are you there").send_state, LineSend::Waiting, "the connection closed first");
    let sent = reconnect(&mut gs);
    pump(&mut gs, Instant::now(), false);
    pump(&mut gs, Instant::now(), false);
    assert_eq!(opened(&frames(&sent), &ben, &ben_seed), vec!["are you there".to_string()], "again, once");
    tidy(&gs);
}

/// A MESSAGE THE SERVER REFUSES SAYS "NOT SENT" AND WHY, and still does after the conversation is
/// opened again (the reason is kept in the DM store). Nothing of it waits to go again.
///
/// Seen red 2026-11-30 with `on_answer` taking a refusal as taken: the row read Posted.
#[test]
fn a_message_the_server_refuses_says_not_sent_and_why() {
    let (mut gs, ben, _) = ann(85, "outbox-refused");
    let sent = reconnect(&mut gs);
    assert!(super::super::send_composed_content(&mut gs, "hello stranger"));
    let put = frames(&sent).into_iter().find(|v| v["to"] == ben.as_str()).expect("sent");
    let answer = Answer::read(&serde_json::json!({ "type": "dm_put_refused", "ref": put["ref"], "reason": "reach" })).unwrap();
    assert!(on_answer(&mut gs, &answer));
    assert_eq!(row(&gs, "hello stranger").send_state, LineSend::NotSent { reason: "dm_reach".into(), limit: None });
    assert_eq!(status(&gs, "hello stranger").as_deref(), Some(humanity_core::i18n::t("chat.line_not_sent_dm_reach")));
    assert!(!shows_mark(row(&gs, "hello stranger"), &gs.profile.profile_public_key), "no mark on a refused message");
    crate::engine::dm::reload_dm_channel(&mut gs, &ben);
    assert_eq!(row(&gs, "hello stranger").send_state, LineSend::NotSent { reason: "dm_reach".into(), limit: None }, "kept across a reload");
    assert!(gs.chat.dm_store.as_ref().unwrap().outbox().is_empty(), "nothing waits to go again");
    tidy(&gs);
}

/// NOTHING THAT WAITED GOES TO SOMEBODY I BLOCKED (BUG-437's fourth review, 2026-12-24), not even once I
/// unblock them: it reads "Not sent: you blocked them". Writing to them meanwhile sends nothing and says
/// to unblock them first; a message written after the Unblock goes, though a clock that runs ahead made
/// the block. One that was on its way when I blocked them, and whose answer never came, does not go again.
#[test]
fn nothing_that_waited_goes_to_somebody_i_blocked() {
    use crate::engine::block::{block, unblock};
    let (mut gs, ben, ben_seed) = ann(130, "outbox-blocked");
    assert!(super::super::send_composed_content(&mut gs, "written before"));
    let ahead = super::super::line_limit::now_ms() + 3_600_000;
    gs.chat.dm_store.as_mut().unwrap().follow(&ben, ahead);
    block(&mut gs, &ben);
    pump(&mut gs, Instant::now(), false);
    let blocked = LineSend::NotSent { reason: "dm_blocked".into(), limit: None };
    assert_eq!(row(&gs, "written before").send_state, blocked, "said at once, with no connection");
    assert_eq!(status(&gs, "written before").as_deref(), Some(humanity_core::i18n::t("chat.line_not_sent_dm_blocked")));
    assert!(!super::super::send_composed_content(&mut gs, "written while blocked"), "the draft stays");
    assert!(gs.chat.chat_messages.iter().any(|m| m.content == humanity_core::i18n::t("chat.safety.blocked_first")), "and it says why");
    unblock(&mut gs, &ben);
    assert!(super::super::send_composed_content(&mut gs, "written after"));
    assert!(row(&gs, "written after").timestamp_ms < ahead, "with the time it was written, not one past the block's");
    let sent = reconnect(&mut gs);
    pump(&mut gs, Instant::now(), false);
    assert_eq!(opened(&frames(&sent), &ben, &ben_seed), ["written after"]);

    block(&mut gs, &ben);
    pump(&mut gs, Instant::now(), false);
    assert_eq!(row(&gs, "written after").send_state, LineSend::Sending, "it went before the block");
    unblock(&mut gs, &ben);
    gs.chat.ws_client = None;
    pump(&mut gs, Instant::now(), false);
    let sent = reconnect(&mut gs);
    pump(&mut gs, Instant::now(), false);
    assert!(opened(&frames(&sent), &ben, &ben_seed).is_empty(), "and does not go again");
    assert_eq!(row(&gs, "written after").send_state, blocked);
    tidy(&gs);
}

/// A ROOM LINE WRITTEN OFFLINE WAITS WHILE THE APP RUNS, AND GOES ONCE. Offline, the line is kept
/// in memory ("Waiting to send"; before the outbox it was shown as posted and never went), nothing
/// of it in the DM store; on the next signed-in connection it goes exactly once, with the time it
/// was written, and the server's copy coming back gives it the mark.
///
/// Seen red 2026-11-30 with the line not kept and shown as posted, as before the outbox: "waits, not
/// shown as posted" failed.
#[test]
fn a_room_line_written_offline_waits_in_memory_and_goes_once() {
    let (mut gs, _, _) = ann(87, "outbox-room");
    gs.chat.chat_active_channel = "general".to_string();
    assert!(super::super::send_composed_content(&mut gs, "hello room"));
    let ts = row(&gs, "hello room").timestamp_ms;
    assert_eq!(row(&gs, "hello room").send_state, LineSend::Waiting, "waits, not shown as posted");
    assert_eq!(gs.chat.chat_outbox.lines.len(), 1);
    assert!(gs.chat.dm_store.as_ref().unwrap().outbox().is_empty(), "a room line is never written to disk");
    let sent = reconnect(&mut gs);
    pump(&mut gs, Instant::now(), false);
    pump(&mut gs, Instant::now(), false);
    let f: Vec<Value> = frames(&sent).into_iter().filter(|v| v["type"] == "chat").collect();
    assert_eq!(f.len(), 1, "once");
    assert_eq!((f[0]["content"].as_str(), f[0]["timestamp"].as_u64(), f[0]["channel"].as_str()), (Some("hello room"), Some(ts), Some("general")));
    assert!(gs.chat.chat_outbox.lines.is_empty());
    assert_eq!(row(&gs, "hello room").send_state, LineSend::Sending);
    let me = gs.profile.profile_public_key.clone();
    super::super::line_limit::confirm(&mut gs.chat.chat_messages, &me, ts);
    assert!(shows_mark(row(&gs, "hello room"), &me));
    tidy(&gs);
}

/// THE SENT MARK IS DRAWN on a message of mine the server has, and only there: not on one waiting
/// (which reads "Waiting to send"), not on someone else's, not on the scratch pad.
///
/// Seen red 2026-11-30 with rows.rs not calling `draw_mark`: "the mark is drawn" failed.
#[test]
fn the_sent_mark_is_drawn_on_my_messages_the_server_has() {
    let (mut gs, ben, _) = ann(89, "outbox-mark");
    let me = gs.profile.profile_public_key.clone();
    let channel = format!("dm:{ben}");
    let line = |who: &str, words: &str, ts: u64, st: LineSend| ChatMessage { sender_key: who.into(), sender_name: who.into(), content: words.into(), timestamp: "12:00".into(), timestamp_ms: ts, channel: channel.clone(), send_state: st, ..Default::default() };
    gs.chat.chat_messages = vec![line(&me, "taken", 1_000, LineSend::Posted)];
    let drawn = |gs: &mut GuiState| {
        let theme = crate::gui::theme::load_theme();
        let ctx = crate::gui::headless::context();
        let ch = gs.chat.chat_active_channel.clone();
        let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| super::super::rows::draw(ui, &theme, gs, &ch, None)));
        });
        let mut t = Vec::new();
        fn walk(s: &egui::Shape, t: &mut Vec<String>) {
            match s {
                egui::Shape::Text(x) => t.push(x.galley.job.text.clone()),
                egui::Shape::Vec(v) => v.iter().for_each(|y| walk(y, t)),
                _ => {}
            }
        }
        out.shapes.iter().for_each(|c| walk(&c.shape, &mut t));
        t
    };
    assert!(drawn(&mut gs).iter().any(|t| t == MARK), "the mark is drawn");
    gs.chat.chat_messages = vec![line(&me, "waiting", 2_000, LineSend::Waiting)];
    let t = drawn(&mut gs);
    assert!(!t.iter().any(|t| t == MARK) && t.iter().any(|t| t == humanity_core::i18n::t("chat.line_waiting")), "a waiting one says so, no mark: {t:?}");
    gs.chat.chat_messages = vec![line(&ben, "theirs", 3_000, LineSend::Posted)];
    assert!(!drawn(&mut gs).iter().any(|t| t == MARK), "not on someone else's");
    let pad = ChatMessage { channel: "scratchpad".into(), ..line(&me, "a note", 4_000, LineSend::Posted) };
    assert!(!shows_mark(&pad, &me), "nothing leaves the scratch pad");
    tidy(&gs);
}

/// SEND PRESSED BEFORE SIGN-IN SENDS NOTHING (2026-11-30 review, finding 2). The socket is open but
/// the relay has not answered the identify, so it drops every other frame. Two DMs and a room line
/// written offline wait; in that window Send is pressed on another DM and another room line: nothing
/// at all is sent, every row still reads "Waiting to send", and nothing is counted as on its way
/// (which used to strand them as "Sending..." until the connection dropped). Once signed in, each
/// goes once, in order.
///
/// Seen red 2026-11-30 against the outbox as merged (b81e0e848): "nothing goes before sign-in: 5
/// frames, [chat, dm_put, dm_put, dm_put, dm_put]" (the room line written in the window went
/// straight to the socket, and the press sent both DMs' puts).
#[test]
fn send_pressed_before_sign_in_sends_nothing_until_signed_in() {
    let (mut gs, ben, ben_seed) = ann(91, "outbox-signin");
    let dm = gs.chat.chat_active_channel.clone();
    assert!(super::super::send_composed_content(&mut gs, "one, written offline"));
    gs.chat.chat_active_channel = "general".to_string();
    assert!(super::super::send_composed_content(&mut gs, "a room line written offline"));
    let sent = open_not_signed_in(&mut gs);
    assert!(super::super::send_composed_content(&mut gs, "a room line in the sign-in window"));
    gs.chat.chat_active_channel = dm;
    assert!(super::super::send_composed_content(&mut gs, "two, pressed before sign-in"));
    for _ in 0..3 {
        pump(&mut gs, Instant::now(), false);
    }
    let f = frames(&sent);
    assert!(f.is_empty(), "nothing goes before sign-in: {} frames, {:?}", f.len(), f.iter().map(|v| v["type"].clone()).collect::<Vec<_>>());
    for words in ["one, written offline", "two, pressed before sign-in", "a room line written offline", "a room line in the sign-in window"] {
        assert_eq!(row(&gs, words).send_state, LineSend::Waiting, "{words}: still waiting, not on its way");
    }
    assert!(gs.chat.chat_outbox.went.is_empty(), "nothing counted as on its way");
    // Signed in, the mailbox read: each goes once, in order (the room lines at the relay's pace).
    gs.chat.ws_identified = true;
    gs.chat.dm_fetch = crate::net::mailbox_fetch::MailboxFetch::already_read();
    let t0 = Instant::now();
    let me = gs.profile.profile_public_key.clone();
    let mut lines = Vec::new();
    for step in 0..100u64 {
        pump(&mut gs, t0 + std::time::Duration::from_millis(100 * step), false);
        for v in frames(&sent) {
            if v["type"] == "chat" {
                lines.push(v["content"].as_str().unwrap().to_string());
                super::super::line_limit::confirm(&mut gs.chat.chat_messages, &me, v["timestamp"].as_u64().unwrap());
            } else if v["type"] == "dm_put" && v["to"] == ben.as_str() {
                assert_eq!(opened(std::slice::from_ref(&v), &ben, &ben_seed).len(), 1);
                lines.push(opened(std::slice::from_ref(&v), &ben, &ben_seed).remove(0));
            }
        }
    }
    assert_eq!(lines, ["a room line written offline", "one, written offline", "two, pressed before sign-in", "a room line in the sign-in window"], "each once, in order (room lines and DMs keep their own order)");
    tidy(&gs);
}

/// The relay's channel limiter for one sender (relay/handlers/chat_rate.rs), answering each `chat`
/// frame `sent` at `t`: its echo (`confirm`) or a `chat_refused` `too_fast` through the app's real
/// handler. Returns what it posted.
fn relay_room(gs: &mut GuiState, sent: &Receiver<String>, relay: &mut crate::relay::handlers::chat_rate::RateLimitState, t: Instant, times: &mut Vec<Instant>, refused: &mut usize) -> Vec<String> {
    let me = gs.profile.profile_public_key.clone();
    let mut posted = Vec::new();
    for v in frames(sent).into_iter().filter(|v| v["type"] == "chat") {
        let ts = v["timestamp"].as_u64().unwrap();
        times.push(t);
        match relay.take(t, false) {
            Ok(()) => {
                posted.push(v["content"].as_str().unwrap().to_string());
                super::super::line_limit::confirm(&mut gs.chat.chat_messages, &me, ts);
            }
            Err(wait_s) => {
                *refused += 1;
                let refusal = serde_json::json!({ "type": "chat_refused", "timestamp": ts, "reason": "too_fast", "wait_s": wait_s });
                super::super::line_limit::on_refused_at(gs, "https://recording.invalid", &refusal, None, t);
            }
        }
    }
    posted
}

/// A BURST OF ROOM LINES WRITTEN OFFLINE ALL POST, AT THE RELAY'S PACE (2026-11-30 review, finding
/// 1). Five lines wait; the connection returns and the app runs a minute of frames (100 ms apart)
/// against the relay's REAL channel limiter: for an established account and for one under ten
/// minutes old (5 s between lines, which the app learns from the relay's one `too_fast` answer).
/// Every line is posted, once, in order; none reads "Not sent"; no two go within a second.
///
/// Seen red 2026-11-30 against the outbox as merged (b81e0e848): "every line posted" failed for the
/// established account with only ["line 1"] posted (all five went in one frame; lines 2 to 5 came
/// back "too fast" and read "Not sent").
#[test]
fn a_burst_of_room_lines_written_offline_all_post_at_the_relays_pace() {
    for (n, age, refusals_allowed) in [(93u8, 3_600u64, 0usize), (95, 120, 1)] {
        let (mut gs, _, _) = ann(n, &format!("outbox-room-burst-{age}"));
        gs.chat.chat_active_channel = "general".to_string();
        let words: Vec<String> = (1..=5).map(|i| format!("line {i}")).collect();
        for w in &words {
            assert!(super::super::send_composed_content(&mut gs, w));
        }
        let sent = reconnect(&mut gs);
        // A clock of its own, ahead of the real one the send path reads, so the two never cross.
        let t0 = Instant::now() + std::time::Duration::from_secs(60);
        let mut relay = crate::relay::handlers::chat_rate::RateLimitState::first(t0, age);
        let (mut posted, mut times, mut refused) = (Vec::new(), Vec::new(), 0usize);
        for step in 0..600u64 {
            let t = t0 + std::time::Duration::from_millis(100 * step);
            pump(&mut gs, t, false);
            posted.extend(relay_room(&mut gs, &sent, &mut relay, t, &mut times, &mut refused));
        }
        assert_eq!(posted, words, "account {age} s old: every line posted, once, in order");
        for w in &words {
            assert_eq!(row(&gs, w).send_state, LineSend::Posted, "account {age} s old: {w} posted, not 'Not sent'");
        }
        assert!(times.windows(2).all(|p| p[1].duration_since(p[0]) >= std::time::Duration::from_secs(1)), "account {age} s old: never two lines within a second");
        assert!(refused <= refusals_allowed, "account {age} s old: {refused} refused");
        tidy(&gs);
    }
}

/// A NEWCOMER'S FIRST WORDS GO BY THEMSELVES WHEN THE SERVER TAKES THEM (BUG-NEW, 2027-01-01). Somebody who has just
/// come says hello at once; the server takes their words in 42 seconds and says so. The row counts the seconds down
/// instead of "Not sent" in red, a second line waits behind the first, and both go once each, in order, no sooner. A line
/// the server never takes (too long) still says so.
#[test]
fn a_newcomers_first_words_wait_out_the_seconds_named_and_go_by_themselves() {
    let (mut gs, _, _) = ann(133, "outbox-first-words");
    gs.chat.chat_active_channel = "general".to_string();
    let sent = reconnect(&mut gs);
    let said = |sent: &Receiver<String>| frames(sent).into_iter().filter(|v| v["type"] == "chat").map(|v| v["content"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert!(super::super::send_composed_content(&mut gs, "Hello, I am new here"));
    let now = Instant::now();
    pump(&mut gs, now, false);
    assert_eq!(said(&sent), ["Hello, I am new here"], "it went at once");
    let ts = row(&gs, "Hello, I am new here").timestamp_ms;
    let refusal = |ts: u64, more: Value| {
        let mut v = serde_json::json!({ "type": "chat_refused", "timestamp": ts, "reason": "new_account_wait" });
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        v
    };
    super::super::line_limit::on_refused_at(&mut gs, "https://recording.invalid", &refusal(ts, serde_json::json!({ "wait_s": 42 })), None, now);
    let words = status(&gs, "Hello, I am new here").unwrap();
    assert!(words == "Sends by itself in 43 s" || words == "Sends by itself in 42 s", "{words}");
    assert!(super::super::send_composed_content(&mut gs, "Is anybody here?"));
    assert!(matches!(row(&gs, "Is anybody here?").send_state, LineSend::GoesAt(_)), "behind the first");
    let at = |s: u64| now + std::time::Duration::from_secs(s);
    for s in 0..43 {
        pump(&mut gs, at(s), false);
    }
    assert!(said(&sent).is_empty(), "not before the seconds are over");
    pump(&mut gs, at(43), false);
    assert_eq!(said(&sent), ["Hello, I am new here"], "then by itself");
    let me = gs.profile.profile_public_key.clone();
    super::super::line_limit::confirm(&mut gs.chat.chat_messages, &me, ts);
    for s in 43..50 {
        pump(&mut gs, at(s), false);
    }
    assert_eq!(said(&sent), ["Is anybody here?"], "and the next after it, once");
    let ts = row(&gs, "Is anybody here?").timestamp_ms;
    super::super::line_limit::on_refused_at(&mut gs, "https://recording.invalid", &refusal(ts, serde_json::json!({ "reason": "too_long", "limit": 280 })), None, at(50));
    assert!(matches!(row(&gs, "Is anybody here?").send_state, LineSend::NotSent { .. }), "one that is never taken says so");
    tidy(&gs);
}

/// A BURST OF DIRECT MESSAGES WRITTEN OFFLINE ALL ARRIVE, AT THE RELAY'S PACE (2026-11-30 review,
/// finding 4). Twelve DMs wait; the connection returns, and two seconds in Send is pressed on a
/// thirteenth. Two minutes of frames run against the relay's REAL DM limiter (a burst of 8 puts to
/// others, refilled one a second, or one per 5 s for an account under ten minutes old), each answer
/// through the app's real handler (engine/put_answer.rs). Every message reaches Ben once, in order;
/// none reads "Not sent"; a `rate` answer only means wait and go again.
///
/// Seen red 2026-11-30 against the outbox as merged (b81e0e848): the press sent every waiting
/// message at once and "every message arrives" failed for the established account with only m1 to
/// m10 arrived (m11, m12 and the pressed m13 were refused "rate" and kept as "Not sent", never
/// sent again).
#[test]
fn a_burst_of_dms_written_offline_all_arrive_at_the_relays_pace() {
    for (n, age) in [(97u8, 3_600u64), (99, 120)] {
        let (mut gs, ben, ben_seed) = ann(n, &format!("outbox-dm-burst-{age}"));
        let me = gs.profile.profile_public_key.clone();
        let mut words: Vec<String> = (1..=12).map(|i| format!("m{i}")).collect();
        for w in &words {
            assert!(super::super::send_composed_content(&mut gs, w));
        }
        let sent = reconnect(&mut gs);
        let t0 = Instant::now() + std::time::Duration::from_secs(60);
        let relay = crate::relay::handlers::dm_rate::DmRateLimits::default();
        let (mut arrived, mut refused) = (Vec::new(), 0usize);
        for step in 0..1_200u64 {
            let t = t0 + std::time::Duration::from_millis(100 * step);
            pump(&mut gs, t, false);
            if step == 20 {
                words.push("m13, pressed".to_string());
                assert!(super::super::send_composed_content(&mut gs, "m13, pressed"));
            }
            for v in frames(&sent).into_iter().filter(|v| v["type"] == "dm_put" && v["to"] == ben.as_str()) {
                let answer = match relay.take_at(&me, t, false, || age) {
                    Ok(()) => {
                        arrived.extend(opened(std::slice::from_ref(&v), &ben, &ben_seed));
                        serde_json::json!({ "type": "dm_put_ok", "ref": v["ref"] })
                    }
                    Err(_) => {
                        refused += 1;
                        serde_json::json!({ "type": "dm_put_refused", "ref": v["ref"], "reason": "rate" })
                    }
                };
                assert!(crate::engine::put_answer::on_frame(&mut gs, &answer));
            }
        }
        assert_eq!(arrived, words, "account {age} s old: every message arrives, once, in order ({refused} refused on the way)");
        for w in &words {
            assert_eq!(row(&gs, w).send_state, LineSend::Posted, "account {age} s old: {w} sent, not 'Not sent'");
        }
        assert!(gs.chat.dm_store.as_ref().unwrap().outbox().is_empty(), "nothing left waiting");
        tidy(&gs);
    }
}

/// THE SENT MARK STANDS BESIDE THE NAME, NEVER ON IT (BUG-767), and the message's words stay where they
/// are when the server answers.
#[test]
fn the_sent_mark_has_room_of_its_own() {
    let (mut gs, ben, _) = ann(97, "outbox-mark-room");
    let me = gs.profile.profile_public_key.clone();
    let line = |st: LineSend| ChatMessage { sender_key: me.clone(), sender_name: "Robin".into(), content: "taken".into(), timestamp: "12:00".into(), timestamp_ms: 1_000, channel: format!("dm:{ben}"), send_state: st, ..Default::default() };
    // Where each text ends up: the line's own (its name, then its words) and every other.
    let mut drawn = |st: LineSend| {
        gs.chat.chat_messages = vec![line(st)];
        let (theme, ctx, ch) = (crate::gui::theme::load_theme(), crate::gui::headless::context(), gs.chat.chat_active_channel.clone());
        let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| super::super::rows::draw(ui, &theme, &mut gs, &ch, None)));
        });
        fn walk<'a>(s: &'a egui::Shape, t: &mut Vec<&'a egui::epaint::TextShape>) {
            match s {
                egui::Shape::Text(x) => t.push(x),
                egui::Shape::Vec(v) => v.iter().for_each(|y| walk(y, t)),
                _ => {}
            }
        }
        let mut t = Vec::new();
        out.shapes.iter().for_each(|c| walk(&c.shape, &mut t));
        let of = |words: &str| t.iter().find(|x| x.galley.job.text == words).map(|x| x.visual_bounding_rect());
        let row = t.iter().find(|x| x.galley.job.text.starts_with("Robin")).expect("the line is drawn");
        let at = |c: usize| row.pos.x + row.galley.pos_from_cursor(egui::text::CCursor::new(c)).left();
        let words = row.galley.job.text.chars().count() - "taken".len();
        (at("Robin".len()), of(MARK), of("12:00").expect("its time is drawn"), at(words))
    };
    let (name_ends, mark, time, words) = drawn(LineSend::Posted);
    let mark = mark.expect("the mark is drawn");
    assert!(mark.left() >= name_ends && mark.right() <= time.left(), "between the name (it ends at {name_ends}) and the time ({time:?}): {mark:?}");
    assert!(words > time.right(), "the words start after the time");
    assert_eq!(drawn(LineSend::Sending).3, words, "the words stay where they are when the server answers");
    tidy(&gs);
}
