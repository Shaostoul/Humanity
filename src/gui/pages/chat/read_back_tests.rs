//! BUG-552, 2026-12-18: reading the open room back to its first post (room_history.rs, READING
//! BACK), the operator's "In the announcements channel it appears to be pruned. Can we keep the
//! whole update list there? From the earliest we have to now?". Nothing was pruned: a read could
//! only go forward, so the app could never ask for anything older than the room's newest page, and
//! the app's bound on the lines it keeps would have dropped an older page the moment it came.
//!
//! The first test goes through the real Chat page and a server on this machine's loopback address:
//! the mouse wheel scrolls the list to its top, the page before is read and put above, the line the
//! reader was looking at stays where it was, and the top says when the first post is reached.

use super::*;
use crate::gui::pages::files::item_view::item_tests::{every_exact, serve_routes};
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const ROOM: &str = "announcements";

/// Post `i` of the room as the relay sends it: long enough to take a few lines in the list.
fn post(i: u64) -> Value {
    json!({
        "type": "chat", "from": "bot_announcer", "from_name": "Announcer", "channel": ROOM,
        "content": format!("Release notes {i}: what changed in this version, said plainly, with enough words to take a few lines in the list."),
        "timestamp": 1_760_000_000_000u64 + i * 60_000,
    })
}

/// A page of the room's posts `from..=to`, oldest first, with the `older` the server says (none for
/// a server older than BUG-552).
fn page(from: u64, to: u64, older: Option<u64>) -> String {
    let mut a = json!({ "messages": (from..=to).map(post).collect::<Vec<_>>(), "cursor": to });
    if let Some(o) = older {
        a["older"] = o.into();
    }
    a.to_string()
}

/// The Chat page on #announcements of the server at `base`, as a visitor (no key: the reads are
/// plain GETs), with no socket, so the only reads are the ones reading back makes.
fn room_state(base: &str) -> GuiState {
    crate::config::keep_saves_off_disk();
    let mut gs = GuiState::default();
    gs.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
    gs.servers.server_url = base.to_string();
    gs.chat.history_fetched = true;
    gs.chat.chat_channels = vec![crate::gui::ChatChannel { id: ROOM.into(), name: ROOM.into(), ..Default::default() }];
    gs.chat.chat_active_channel = ROOM.into();
    gs
}

pub(crate) fn ctx_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    (ctx, crate::gui::theme::load_theme())
}

/// One frame of the Chat page, with egui's extra pass when a pass asks for one (`ctx.run_pass`, as the
/// app's frame does), then the room's pump, as the app runs it each frame.
pub(crate) fn frame(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))), events, ..Default::default() };
    let out = ctx.run_pass(input, |ctx| crate::gui::pages::chat::draw(ctx, theme, gs));
    pump(gs);
    out
}

pub(crate) fn settled(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState) -> egui::FullOutput {
    for _ in 0..5 {
        frame(ctx, theme, gs, Vec::new());
    }
    frame(ctx, theme, gs, Vec::new())
}

/// Turn the mouse wheel up over the message list, a notch a frame, until the list is at its top or
/// a read back is asked for (a person stops turning there), then draw on with the mouse still until
/// the list stops moving (egui eases a wheel's scroll over several frames).
pub(crate) fn scroll_to_top(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState) -> egui::FullOutput {
    let over = egui::pos2(700.0, 400.0);
    frame(ctx, theme, gs, vec![egui::Event::PointerMoved(over)]);
    for _ in 0..120 {
        let wheel = egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, 400.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: egui::Modifiers::default() };
        frame(ctx, theme, gs, vec![wheel]);
        let r = gs.chat.read_back.as_ref();
        if r.is_some_and(|r| r.rx.is_some() || r.view.is_some_and(|(_, at)| at <= 0.5)) {
            break;
        }
    }
    still(ctx, theme, gs)
}

/// Draw with nothing happening until the list stops moving (two frames at the same offset), at
/// most two hundred frames.
pub(crate) fn still(ctx: &egui::Context, theme: &Theme, gs: &mut GuiState) -> egui::FullOutput {
    let mut last = None;
    for _ in 0..200 {
        let out = frame(ctx, theme, gs, Vec::new());
        let at = gs.chat.read_back.as_ref().and_then(|r| r.view).map(|(_, at)| at);
        if at.is_some() && at == last {
            return out;
        }
        last = at;
    }
    panic!("the list never stopped moving");
}

/// A server on this machine's loopback address, like `serve_routes` (each request kept as
/// "METHOD /path BODY", answered by the first route its path starts with), but holding each
/// `/api/messages` answer until the test lets one go (`release`), so a read back can be watched
/// while it is on its way.
pub(crate) fn serve_held(routes: Vec<(&'static str, &'static str)>) -> (String, Arc<Mutex<Vec<String>>>, mpsc::Sender<()>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let keep = seen.clone();
    let (release, gate) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        for _ in 0..20 {
            let Ok((mut stream, _)) = listener.accept() else { return };
            let mut got = Vec::new();
            let mut buf = [0u8; 8192];
            while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                }
            }
            let head = String::from_utf8_lossy(&got).to_string();
            let first: Vec<&str> = head.lines().next().unwrap_or("").split(' ').take(2).collect();
            let path = first.get(1).copied().unwrap_or("").to_string();
            keep.lock().unwrap().push(format!("{} {path} ", first.first().copied().unwrap_or("")));
            if path.starts_with("/api/messages") && gate.recv_timeout(Duration::from_secs(20)).is_err() {
                return;
            }
            let body = routes.iter().find(|(p, _)| path.starts_with(p)).map(|(_, b)| *b).unwrap_or(r#"{"ok":true}"#);
            let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
        }
    });
    (base, seen, release)
}

/// Wait (ten seconds at most) until no read back is on its way: the pump has taken its answer.
pub(crate) fn read_back_done(gs: &mut GuiState) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while gs.chat.read_back.as_ref().is_some_and(|r| r.rx.is_some()) {
        assert!(Instant::now() < deadline, "the read back never came");
        std::thread::sleep(Duration::from_millis(5));
        pump(gs);
    }
}

/// Where post `i`'s words are drawn, when they are.
fn post_at(out: &egui::FullOutput, i: u64) -> Option<egui::Rect> {
    let words = post(i)["content"].as_str().unwrap().to_string();
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, &words).map(|f| f.rect)
}

/// SCROLLED TO THE TOP, THE ROOM IS READ BACK TO ITS FIRST POST, AND THE READER'S PLACE IS KEPT. The
/// room opens with its newest fifty posts (51 to 100) and the server's word that older ones exist
/// (`older` 51). Opened, the list sticks to its newest post and nothing more is read. The wheel takes
/// it to its top: the page before row 51 is asked for (`before=51`, a hundred at most), with the
/// room's reactions; while it is on its way the top says so. The page (posts 1 to 50, `older` 0) goes
/// in above, and post 51 stays exactly where it was drawn. At the top again, the top says this is the
/// start of #announcements, and nothing more is read. Every post shows once, in order; none is
/// dropped by the bound on the lines kept (a hundred here, and the room's lines are spared).
///
/// Seen red 2026-12-19 with the place not kept (`take_older` setting no anchor): "post 51 is still
/// drawn" (the page went in above and pushed it below the list's bottom). Without `seen_bottom` it
/// passed: a fresh list sticks to its end on its very first pass, so the next test holds that guard.
#[test]
fn scrolled_to_the_top_the_room_is_read_back_to_its_first_post_keeping_the_place() {
    let older_page: &'static str = Box::leak(page(1, 50, Some(0)).into_boxed_str());
    let (base, seen, release) = serve_held(vec![("/api/messages", older_page), ("/api/reactions", r#"{"reactions":[]}"#)]);
    let (ctx, theme) = ctx_theme();
    let mut gs = room_state(&base);
    take_room(&mut gs, ROOM, &page(51, 100, Some(51)));
    assert_eq!(gs.chat.read_back.as_ref().and_then(|r| r.older), Some(51), "the newest read says what lies before it");

    let out = settled(&ctx, &theme, &mut gs);
    assert!(post_at(&out, 100).is_some(), "opened, the list shows its newest post");
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.seen_bottom && r.rx.is_none()), "a room just opened reads nothing more");
    assert!(seen.lock().unwrap().is_empty(), "and asks the server nothing");

    let loading = scroll_to_top(&ctx, &theme, &mut gs);
    let view = gs.chat.read_back.as_ref().and_then(|r| r.view);
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.rx.is_some()), "at the top, the page before is asked for (the list drawn at {view:?}, asked {:?})", seen.lock().unwrap());
    assert!(!every_exact(&loading, humanity_core::i18n::t("chat.older_loading")).is_empty(), "and the top says it is on its way");
    let was = post_at(&loading, 51).expect("post 51 is drawn at the top");

    release.send(()).unwrap();
    read_back_done(&mut gs);
    let out = frame(&ctx, &theme, &mut gs, Vec::new());
    let now = post_at(&out, 51).expect("post 51 is still drawn");
    assert!((now.top() - was.top()).abs() <= 1.0, "post 51 stays where the reader saw it: {was:?} then {now:?}");
    {
        let asked = seen.lock().unwrap();
        let reads: Vec<&String> = asked.iter().filter(|r| r.starts_with("GET /api/messages")).collect();
        assert_eq!(reads.len(), 1, "one page read back: {asked:?}");
        assert!(reads[0].contains("before=51") && reads[0].contains("limit=100") && reads[0].contains("channel=announcements"), "the page before row 51, a hundred at most: {}", reads[0]);
        assert!(asked.iter().any(|r| r.starts_with("GET /api/reactions")), "with the room's reactions: {asked:?}");
    }

    let out = scroll_to_top(&ctx, &theme, &mut gs);
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.rx.is_none() && r.view.is_some_and(|(_, at)| at <= 0.5)), "at the top again, nothing is asked for");
    let start = humanity_core::i18n::tf("chat.older_start", &[("channel", &ROOM)]);
    assert!(!every_exact(&out, &start).is_empty(), "the top says this is the start of #announcements");
    assert!(post_at(&out, 1).is_some(), "with the first post under it");
    assert_eq!(seen.lock().unwrap().iter().filter(|r| r.starts_with("GET /api/messages")).count(), 1, "and nothing more is read");
    let shown: Vec<u64> = gs.chat.chat_messages.iter().filter(|m| m.channel == ROOM).map(|m| (m.timestamp_ms - 1_760_000_000_000) / 60_000).collect();
    assert_eq!(shown, (1..=100).collect::<Vec<_>>(), "every post once, in order");
}

/// A ROOM OPENED WITH THE LIST AT ITS TOP IS NOT READ BACK UNTIL THE READER SCROLLS UP THERE. Every
/// room shares the message list's scroll state (one scroll area), so a room opened just after the
/// reader was at the top of another is drawn at its top. Reading back answers the reader's own
/// scroll to the top, so nothing is asked for the new room until its list has been seen at its
/// bottom (`ReadBack::seen_bottom`).
///
/// Seen red 2026-12-19 without `seen_bottom`: "nothing is read back for a room just opened" (it asked
/// for #global's page before row 201 the moment the room opened).
#[test]
fn a_room_opened_with_the_list_at_its_top_is_not_read_back_until_the_reader_scrolls_there() {
    let (base, seen, _release) = serve_held(vec![]);
    let (ctx, theme) = ctx_theme();
    let mut gs = room_state(&base);
    take_room(&mut gs, ROOM, &page(51, 100, Some(0))); // #announcements: nothing older to read
    settled(&ctx, &theme, &mut gs);
    scroll_to_top(&ctx, &theme, &mut gs);
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.view.is_some_and(|(_, at)| at <= 0.5)), "#announcements is at its top");

    // #global opened, with older posts on the server.
    gs.chat.chat_channels.push(crate::gui::ChatChannel { id: "global".into(), name: "global".into(), ..Default::default() });
    gs.chat.chat_active_channel = "global".into();
    let mut global: Value = serde_json::from_str(&page(201, 250, Some(201))).unwrap();
    for m in global["messages"].as_array_mut().unwrap() {
        m["channel"] = "global".into();
    }
    take_room(&mut gs, "global", &global.to_string());
    settled(&ctx, &theme, &mut gs);
    let r = gs.chat.read_back.as_ref().expect("#global's reading back");
    assert_eq!(r.channel, "global");
    assert!(r.view.is_some_and(|(_, at)| at <= 0.5), "#global is drawn at the top the list was at: {:?}", r.view);
    assert!(r.rx.is_none() && seen.lock().unwrap().is_empty(), "nothing is read back for a room just opened: {:?}", seen.lock().unwrap());
}

/// THE LINES READ BACK ARE KEPT WHILE THE ROOM IS OPEN, AND GO WITH THE BOUND WHEN IT IS LEFT. The
/// app keeps at most 200 lines in memory, the oldest going first. A room read back has asked for
/// more than that: its lines are spared while it is open (here 250 of them, beside 300 lines of
/// another room, which the bound takes down to 200); opening another room drops the reading back,
/// and the bound then holds for every line.
///
/// Seen red 2026-12-18 with `trim` sparing nothing: "the room read back keeps every line" (left: 0).
#[test]
fn the_lines_read_back_are_kept_while_the_room_is_open_and_go_when_it_is_left() {
    let mut gs = room_state("http://127.0.0.1:9");
    let server = crate::gui::pages::chat::norm_server_url(&gs.servers.server_url);
    let line = |channel: &str, ts: u64| crate::gui::ChatMessage { channel: channel.into(), timestamp_ms: ts, content: format!("{channel} {ts}"), server: server.clone(), ..Default::default() };
    for ts in 0..250 {
        gs.chat.chat_messages.push(line(ROOM, ts));
    }
    for ts in 0..300 {
        gs.chat.chat_messages.push(line("global", 1_000 + ts));
    }
    gs.chat.read_back = Some(ReadBack { channel: ROOM.into(), server: server.clone(), older: Some(0), paged: true, ..Default::default() });
    trim(&mut gs.chat, KEPT);
    let count = |gs: &GuiState, ch: &str| gs.chat.chat_messages.iter().filter(|m| m.channel == ch).count();
    assert_eq!(count(&gs, ROOM), 250, "the room read back keeps every line");
    assert_eq!(count(&gs, "global"), 200, "the other lines keep to the bound");
    assert_eq!(gs.chat.chat_messages.iter().filter(|m| m.channel == "global").map(|m| m.timestamp_ms).min(), Some(1_100), "the oldest going first");

    gs.chat.chat_active_channel = "global".into();
    pump(&mut gs);
    assert!(gs.chat.read_back.is_none(), "another room open: the reading back is dropped");
    assert_eq!(gs.chat.chat_messages.len(), KEPT, "and the bound holds for every line");
}

/// A SERVER THAT DOES NOT SAY WHAT IS OLDER IS NEVER READ BACK, AND NOTHING IS SAID AT THE TOP. A
/// server older than BUG-552 answers without `older`: the list scrolled to its top asks for nothing,
/// and the top says neither "loading" nor "the start".
///
/// Seen red 2026-12-18 with a missing `older` read as 0: "the server says nothing of older pages"
/// (it read as `Some(0)`, the first post reached).
#[test]
fn a_server_that_does_not_say_what_is_older_is_never_read_back() {
    let (base, seen) = serve_routes(vec![]);
    let (ctx, theme) = ctx_theme();
    let mut gs = room_state(&base);
    take_room(&mut gs, ROOM, &page(51, 100, None));
    assert_eq!(gs.chat.read_back.as_ref().map(|r| r.older), Some(None), "the server says nothing of older pages");
    settled(&ctx, &theme, &mut gs);
    let out = scroll_to_top(&ctx, &theme, &mut gs);
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.rx.is_none()), "nothing is asked for");
    let start = humanity_core::i18n::tf("chat.older_start", &[("channel", &ROOM)]);
    assert!(every_exact(&out, &start).is_empty() && every_exact(&out, humanity_core::i18n::t("chat.older_loading")).is_empty(), "nothing is said at the top");
    assert!(seen.lock().unwrap().is_empty(), "and the server is asked nothing");
}

/// A READ BACK THAT FAILS IS SAID, AND TRY AGAIN ASKS AGAIN. The server answers with something that
/// is not a page of lines: the top says the older messages could not be read, with Try again, and
/// no further read is made by itself, however long the list stays at its top; Try again asks once
/// more.
///
/// Seen red 2026-12-19 with `failed` never set: "the read failed" (it stayed false, so nothing said
/// it and nothing kept the list at its top from asking again).
#[test]
fn a_read_back_that_fails_is_said_and_try_again_asks_again() {
    let (base, seen) = serve_routes(vec![("/api/messages", "not a page")]);
    let reads = || seen.lock().unwrap().iter().filter(|r| r.starts_with("GET /api/messages")).count();
    let (ctx, theme) = ctx_theme();
    let mut gs = room_state(&base);
    take_room(&mut gs, ROOM, &page(51, 100, Some(51)));
    settled(&ctx, &theme, &mut gs);
    scroll_to_top(&ctx, &theme, &mut gs);
    read_back_done(&mut gs);
    let out = frame(&ctx, &theme, &mut gs, Vec::new());
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.failed && r.rx.is_none()), "the read failed");
    assert!(!every_exact(&out, humanity_core::i18n::t("chat.older_failed")).is_empty(), "the top says so");
    let again = *every_exact(&out, humanity_core::i18n::t("chat.older_retry")).last().expect("with Try again");
    for _ in 0..10 {
        frame(&ctx, &theme, &mut gs, Vec::new());
    }
    assert_eq!(reads(), 1, "no read is made by itself after a failure");
    let m = egui::Modifiers::default();
    frame(&ctx, &theme, &mut gs, vec![egui::Event::PointerMoved(again.center())]);
    frame(&ctx, &theme, &mut gs, vec![egui::Event::PointerButton { pos: again.center(), button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(&ctx, &theme, &mut gs, vec![egui::Event::PointerButton { pos: again.center(), button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    frame(&ctx, &theme, &mut gs, Vec::new());
    read_back_done(&mut gs);
    assert_eq!(reads(), 2, "Try again asks once more");
}
