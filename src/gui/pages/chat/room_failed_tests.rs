//! BUG-613, 2026-12-21: opening a room whose read failed left it empty without a word (the pump
//! wrote the failure to the log). Through the real Chat page and pump, against a server on this
//! machine's loopback address whose answers the test chooses.

use super::read_back_tests::{ctx_theme, frame, settled};
use super::*;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ROOM: &str = "lounge";

/// How `/api/messages` answers now: a status, a `Retry-After`, a body; and how often it was asked.
type Answer = Arc<Mutex<(u16, Option<u64>, String, usize)>>;

fn serve(answer: Answer) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for stream in listener.incoming().take(40) {
            let Ok(mut s) = stream else { continue };
            let (mut got, mut buf) = (Vec::new(), [0u8; 8192]);
            while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                }
            }
            let (status, wait, body) = if String::from_utf8_lossy(&got).starts_with("GET /api/messages") {
                let mut a = answer.lock().unwrap();
                a.3 += 1;
                (a.0, a.1, a.2.clone())
            } else {
                (200, None, r#"{"reactions":[],"pins":[]}"#.to_string())
            };
            let wait = wait.map(|s| format!("Retry-After: {s}\r\n")).unwrap_or_default();
            let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{wait}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    base
}

fn page() -> String {
    serde_json::json!({ "messages": [{ "type": "chat", "from": "ann", "from_name": "Ann", "channel": ROOM, "content": "Soup is on at six", "timestamp": 1_790_000_000_000u64 }], "cursor": 1, "older": 0 }).to_string()
}

/// The Chat page on #lounge of the server at `base`, connected, as a visitor (its reads are GETs).
fn open(base: &str) -> GuiState {
    crate::config::keep_saves_off_disk();
    let mut gs = GuiState::default();
    gs.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
    gs.servers.server_url = base.to_string();
    gs.chat.connected_server_url = base.to_string();
    gs.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
    gs.chat.chat_channels = ["lounge", "garden"].iter().map(|id| crate::gui::ChatChannel { id: id.to_string(), name: id.to_string(), ..Default::default() }).collect();
    gs.chat.chat_active_channel = ROOM.into();
    gs
}

/// Draw the page until the room's read has been answered and taken. A read with no answer at all
/// (this computer stalled past its eight seconds: seen 2026-12-21, two big compiles running) is made
/// again, as Try again does.
fn read(ctx: &egui::Context, theme: &crate::gui::theme::Theme, gs: &mut GuiState) {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        frame(ctx, theme, gs, Vec::new());
        if gs.chat.history_fetched && gs.chat.history_rx.is_none() {
            if !gs.chat.room_failed.as_ref().is_some_and(|f| !f.busy && f.why.is_empty()) {
                return;
            }
            gs.chat.history_fetched = false;
        }
        assert!(Instant::now() < end, "the room's read never came back");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn says(ctx: &egui::Context, theme: &crate::gui::theme::Theme, gs: &mut GuiState, words: &str) -> bool {
    crate::gui::screen_surface::find_text_in_shapes(&settled(ctx, theme, gs).shapes, words).is_some()
}

/// A refusal is said with the server's own words and Try again, not as a room without messages; Try
/// again reads the room.
#[test]
fn bug_613_a_room_that_could_not_be_read_says_so() {
    let answer: Answer = Arc::new(Mutex::new((403, None, r#"{"error":"This channel is for members."}"#.into(), 0)));
    let base = serve(answer.clone());
    let (ctx, theme) = ctx_theme();
    let mut gs = open(&base);
    read(&ctx, &theme, &mut gs);
    assert!(says(&ctx, &theme, &mut gs, "This channel's messages could not be read just now. This channel is for members."), "the top says why");
    assert!(says(&ctx, &theme, &mut gs, humanity_core::i18n::t("chat.room_read_retry")), "with Try again");
    assert!(!says(&ctx, &theme, &mut gs, humanity_core::i18n::t("chat.rows.room_empty")), "never that it has no messages");
    assert_eq!(answer.lock().unwrap().3, 1, "asked once: Try again is the person's to press");

    *answer.lock().unwrap() = (200, None, page(), 1);
    let button = crate::gui::screen_surface::find_text_in_shapes(&settled(&ctx, &theme, &mut gs).shapes, humanity_core::i18n::t("chat.room_read_retry")).unwrap().rect.center();
    let press = |pressed| egui::Event::PointerButton { pos: button, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(&ctx, &theme, &mut gs, vec![egui::Event::PointerMoved(button)]);
    frame(&ctx, &theme, &mut gs, vec![press(true)]);
    frame(&ctx, &theme, &mut gs, vec![press(false)]);
    read(&ctx, &theme, &mut gs);
    assert!(says(&ctx, &theme, &mut gs, "Soup is on at six"));
    assert!(!says(&ctx, &theme, &mut gs, "could not be read just now"), "and the failure is gone");
}

/// Refused for too many requests, the room says how long the server asked to wait, sends nothing
/// meanwhile (another room opened included), and is read by itself when the wait is over.
#[test]
fn bug_613_a_room_refused_for_too_many_requests_loads_by_itself_after_the_wait() {
    let answer: Answer = Arc::new(Mutex::new((429, Some(50), "Too many requests from your address. Try again in 50 seconds.".into(), 0)));
    let base = serve(answer.clone());
    let (ctx, theme) = ctx_theme();
    let mut gs = open(&base);
    read(&ctx, &theme, &mut gs);
    *answer.lock().unwrap() = (200, None, page(), 1);
    assert!(says(&ctx, &theme, &mut gs, "so the server asked this one to wait"), "it says the server asked to wait");
    assert!(!says(&ctx, &theme, &mut gs, humanity_core::i18n::t("chat.room_read_retry")), "with no button: asking makes it longer");
    // Another room opened during the wait, and back.
    for room in ["garden", ROOM] {
        gs.chat.chat_active_channel = room.into();
        gs.chat.history_fetched = false;
        read(&ctx, &theme, &mut gs);
    }
    assert_eq!(answer.lock().unwrap().3, 1, "nothing is sent during the wait");
    crate::net::read_wait::end_for_tests(&base);
    frame(&ctx, &theme, &mut gs, Vec::new()); // the wait is over: asked again with no press
    read(&ctx, &theme, &mut gs);
    assert!(says(&ctx, &theme, &mut gs, "Soup is on at six"));
    assert_eq!(answer.lock().unwrap().3, 2);
}
