//! BUG-570, 2026-12-20: a Commons room drawn as the operator's desktop had it. His #announcements is
//! carried by united-humanity.us (the server he is on, 2,503 Deploy Bot posts) and public.guide
//! (parked: 50 Watchdog posts from 2026-11-04/05). He saw "nothing but" the Watchdog posts and said
//! "The announcement channel was also supposed to have the full changelong but, it keeps clearing."
//!
//! The merge itself held both carriers' lines (a probe of the plain case drew the newest Deploy Bot
//! post). What went wrong was the list's shape: the parked carrier's older lines sat at its top,
//! above a gap of everything the active carrier had not read yet. Every room shares one scroll
//! position, so a room opened after he had read #announcements back to its top (BUG-552) was drawn
//! at its top: the Watchdog block, the changelog below it out of sight. Reading back then put the
//! active carrier's older pages below that block, not above, so the list jumped instead of growing
//! upward. These tests go through the real Chat page with the read back on this machine's
//! loopback address (the BUG-552 tests' harness, chat/read_back_tests.rs).

use super::*;
use crate::gui::pages::chat::room_history::read_back_tests::{ctx_theme, frame, read_back_done, scroll_to_top, serve_held, settled};
use crate::gui::pages::chat::room_history::take_room;
use crate::gui::{ChatChannel, ChatMessage, GuiState};
use serde_json::{json, Value};

const ROOM: &str = "announcements";
/// Deploy Bot post 0's time; post `i` is `i` hours later.
const T0: u64 = 1_790_000_000_000;
const HOUR: u64 = 3_600_000;

/// Deploy Bot post `i` as united-humanity.us serves it.
fn deploy(i: u64) -> Value {
    json!({
        "type": "chat", "from": "bot_deploy_bot", "from_name": "Deploy Bot", "channel": ROOM,
        "content": format!("v0.{}.0: release notes {i}, what changed in this version, said plainly.", 1500 + i),
        "timestamp": T0 + i * HOUR,
    })
}

/// A page of united-humanity.us's posts `from..=to`, oldest first, with the `older` it says.
fn page(from: u64, to: u64, older: u64) -> String {
    json!({ "messages": (from..=to).map(deploy).collect::<Vec<_>>(), "cursor": to, "older": older }).to_string()
}

/// Watchdog post `j` of public.guide's ten, as the background fetch keeps it (engine/bg_connections.rs
/// `merge_history_into`): all between Deploy Bot posts 20 and 21.
fn watchdog(j: u64) -> ChatMessage {
    let ts = T0 + 20 * HOUR + (j + 1) * 60_000;
    ChatMessage {
        sender_name: "Watchdog".into(),
        sender_key: "bot_watchdog".into(),
        content: format!("[Watchdog] Relay recovered and is responding again ({j})."),
        timestamp: crate::gui::pages::chat::format_timestamp(ts),
        timestamp_ms: ts,
        channel: ROOM.into(),
        server: "https://public.guide".into(),
        ..Default::default()
    }
}

fn drawn(out: &egui::FullOutput, words: &str) -> Option<egui::Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|f| f.rect)
}

fn deploy_at(out: &egui::FullOutput, i: u64) -> Option<egui::Rect> {
    drawn(out, deploy(i)["content"].as_str().unwrap())
}

/// The operator's desktop: on the server at `base` (united-humanity.us), signed in, with
/// public.guide parked and signed in, linked both ways, both carrying #announcements and #global as
/// bridged rooms; public.guide's ten Watchdog posts already fetched. The Chat page, on #global.
fn operators_desktop(base: &str) -> GuiState {
    crate::config::keep_saves_off_disk();
    let rooms = || ["announcements", "global"].iter().map(|id| ChatChannel { id: id.to_string(), name: id.to_string(), federated: true, ..Default::default() }).collect::<Vec<_>>();
    let mut gs = GuiState::default();
    gs.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
    gs.servers.server_url = base.to_string();
    gs.chat.connected_server_url = base.to_string();
    gs.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
    gs.chat.chat_channels = rooms();
    gs.chat.chat_active_channel = "global".into();
    gs.chat.history_fetched = true;
    let mut pg = crate::gui::ServerConnection { url: "https://public.guide".into(), identified: true, channels: rooms(), ..Default::default() };
    pg.ws = Some(crate::net::ws_client::WsClient::recording().0);
    pg.messages = (0..10).map(watchdog).collect();
    gs.chat.connections.push(pg);
    gs.chat.federation_links.link_for_tests(base, "https://public.guide");
    gs.chat.federation_links.link_for_tests("https://public.guide", base);
    gs
}

/// Open Commons #announcements and take united-humanity.us's newest page (posts 50 to 99, older
/// ones from row 50), as the room's pump takes it.
fn open_announcements(gs: &mut GuiState) {
    open_commons_room(gs, ROOM);
    gs.chat.history_fetched = true; // the newest page is given here, as the pump would take it
    take_room(gs, ROOM, &page(50, 99, 50));
}

/// The merged view's lines, oldest first, as the Chat page draws them: "D<i>" for Deploy Bot post
/// `i`, "W<j>" for Watchdog post `j`.
fn merged(gs: &GuiState) -> Vec<String> {
    let linked = commons_carriers(gs, ROOM);
    let horizon = commons_horizon(gs, ROOM, &linked);
    crate::gui::pages::chat::rows::in_conversation(&gs.chat.chat_messages, &gs.chat.connections, Some(&linked), horizon, &gs.chat.chat_active_channel)
        .iter()
        .map(|m| match m.sender_name.as_str() {
            "Deploy Bot" => format!("D{}", (m.timestamp_ms - T0) / HOUR),
            _ => format!("W{}", (m.timestamp_ms - T0 - 20 * HOUR) / 60_000 - 1),
        })
        .collect()
}

/// THE COMMONS VIEW SHOWS EVERY CARRIER'S LINES BY TIME, WITH NOTHING MISSING BETWEEN THEM, AND IS
/// READ BACK THROUGH THE ACTIVE CARRIER. Opened on united-humanity.us's newest page (posts 50 to 99,
/// older ones on the server), the list holds those posts and none of public.guide's older Watchdog
/// lines, which would stand above a gap of posts 21 to 49 the app has not read. At the list's top
/// sits united-humanity.us's oldest post read, post 50. Scrolled up there, the page before it is
/// read (posts 0 to 49): it goes in above post 50, which stays where the reader saw it, and the
/// Watchdog lines come in at their time, between posts 20 and 21. Both carriers' lines are then in
/// the one list, in time order.
///
/// Seen red 2026-12-20 with the merge as it was (every parked line, however old): "opened, the view
/// holds united-humanity.us's newest page and no older line of public.guide's" (left: W0 to W9, then
/// D50 to D99: the Watchdog lines at the top, above the gap of posts 21 to 49).
#[test]
fn a_commons_room_shows_every_carrier_by_time_and_reads_back_through_the_active_one() {
    let older_page: &'static str = Box::leak(page(0, 49, 0).into_boxed_str());
    let (base, seen, release) = serve_held(vec![("/api/messages", older_page), ("/api/reactions", r#"{"reactions":[]}"#)]);
    let (ctx, theme) = ctx_theme();
    let mut gs = operators_desktop(&base);
    assert!(commons_rooms(&gs).iter().any(|r| r.name == ROOM), "#announcements is a Commons room of the two servers");
    open_announcements(&mut gs);

    let wanted: Vec<String> = (50..100).map(|i| format!("D{i}")).collect();
    assert_eq!(merged(&gs), wanted, "opened, the view holds united-humanity.us's newest page and no older line of public.guide's");
    let out = settled(&ctx, &theme, &mut gs);
    assert!(deploy_at(&out, 99).is_some(), "the newest post is drawn");

    let top = scroll_to_top(&ctx, &theme, &mut gs);
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.rx.is_some()), "at the top, the page before is asked for (asked {:?})", seen.lock().unwrap());
    assert!((0..10).all(|j| drawn(&top, &watchdog(j).content).is_none()), "the top of the list is united-humanity.us's oldest post read, not public.guide's older lines");
    let was = deploy_at(&top, 50).expect("post 50 is drawn at the top");

    release.send(()).unwrap();
    read_back_done(&mut gs);
    let out = frame(&ctx, &theme, &mut gs, Vec::new());
    let now = deploy_at(&out, 50).expect("post 50 is still drawn");
    assert!((now.top() - was.top()).abs() <= 1.0, "post 50 stays where the reader saw it: {was:?} then {now:?}");
    let mut wanted: Vec<String> = (0..=20).map(|i| format!("D{i}")).collect();
    wanted.extend((0..10).map(|j| format!("W{j}")));
    wanted.extend((21..100).map(|i| format!("D{i}")));
    assert_eq!(merged(&gs), wanted, "read back, both carriers' lines are in the one list, in time order");
}

/// The ten Watchdog lines, then Deploy Bot posts 21 to 30: the list when nothing holds a parked
/// line back.
fn all_of_it() -> Vec<String> {
    let mut wanted: Vec<String> = (0..10).map(|j| format!("W{j}")).collect();
    wanted.extend((21..=30).map(|i| format!("D{i}")));
    wanted
}

// The horizon holds only while the active carrier has older posts to read. The three tests below
// are the cases where nothing could ever bring the lines it would hold back, so every parked line
// shows, as before BUG-570. Seen red 2026-12-20, all three at once, with the horizon's two conditions
// dropped (the active server a carrier, its read back's `older` above 0): the first two lost the
// Watchdog lines (left: D21 to D30), the same-named room every line (left: []).

/// ONCE THE ACTIVE CARRIER'S FIRST POST IS SHOWN (`older` 0), EVERY PARKED LINE SHOWS.
#[test]
fn every_parked_line_shows_once_the_active_carriers_first_post_is_shown() {
    let mut gs = operators_desktop("http://127.0.0.1:9");
    open_commons_room(&mut gs, ROOM);
    gs.chat.history_fetched = true;
    take_room(&mut gs, ROOM, &page(21, 30, 0)); // posts 21 to 30 are the whole room there
    assert_eq!(merged(&gs), all_of_it(), "the active carrier's first post is shown: every parked line shows");
}

/// A SERVER THAT NEVER SAYS WHAT IS OLDER (older than BUG-552) IS NEVER READ BACK, SO EVERY PARKED LINE
/// SHOWS.
#[test]
fn every_parked_line_shows_when_the_active_server_never_says_what_is_older() {
    let mut gs = operators_desktop("http://127.0.0.1:9");
    open_commons_room(&mut gs, ROOM);
    gs.chat.history_fetched = true;
    take_room(&mut gs, ROOM, &json!({ "messages": (21..=30).map(deploy).collect::<Vec<_>>(), "cursor": 30 }).to_string());
    assert_eq!(merged(&gs), all_of_it(), "no `older`: every parked line shows");
}

/// A SAME-NAMED ROOM OF THE ACTIVE SERVER THAT IS NOT BRIDGED HOLDS NO PARKED LINE BACK. The active
/// server's own #announcements (local, read back with older posts to read) is a different room; the
/// Commons room is public.guide's and a third server's, and all of their lines show.
#[test]
fn a_same_named_room_of_the_active_server_holds_no_parked_line_back() {
    let mut gs = operators_desktop("http://127.0.0.1:9");
    gs.chat.chat_channels.iter_mut().filter(|c| c.id == ROOM).for_each(|c| c.federated = false);
    gs.chat.chat_active_channel = ROOM.into(); // the active server's own #announcements, read
    take_room(&mut gs, ROOM, &page(50, 99, 50));
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.channel == ROOM && r.older == Some(50)), "its room has older posts to read");
    gs.chat.connections.push(crate::gui::ServerConnection { url: "https://third.example".into(), identified: true, channels: vec![ChatChannel { id: ROOM.into(), name: ROOM.into(), federated: true, ..Default::default() }], ..Default::default() });
    gs.chat.federation_links.link_for_tests("https://public.guide", "https://third.example");
    gs.chat.chat_active_channel = format!("commons:{ROOM}");
    assert!(!commons_carriers(&gs, ROOM).active, "the active server is no carrier of the Commons room");
    assert_eq!(merged(&gs), (0..10).map(|j| format!("W{j}")).collect::<Vec<_>>(), "the parked carriers' lines all show");
}

/// A server at this machine's loopback address that closes every connection at once: a room read
/// from it fails at once.
fn serve_closed() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for stream in listener.incoming().take(20) {
            drop(stream);
        }
    });
    base
}

/// Pump the room until its read is answered (ten seconds at most).
fn room_read_done(gs: &mut GuiState) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while gs.chat.history_rx.is_some() || !gs.chat.history_fetched {
        assert!(std::time::Instant::now() < deadline, "the room's read never came");
        std::thread::sleep(std::time::Duration::from_millis(5));
        crate::gui::pages::chat::room_history::pump(gs);
    }
}

/// OPENED, A COMMONS ROOM SHOWS NONE OF A PARKED CARRIER'S LINES UNTIL THE ACTIVE CARRIER'S FIRST READ
/// OF IT HAS COME (GitHub #84, BUG-603, 2026-12-21). The operator, on united-humanity.us with
/// public.guide parked, opened Commons #global and saw old lines for a second, then the list
/// "switches to the current but, flickers a bunch as it is doing so": until united-humanity.us's read
/// of the room came, the view was public.guide's kept lines alone, with no horizon (no read back
/// yet), and when the read came the list was swapped for the newest page. Now, while that read is on
/// its way the room says it is loading and draws none of public.guide's lines; when it comes the list
/// is its newest page, drawn at its newest post from then on, and nothing older is asked for until the
/// reader scrolls up. A read that fails, or an active server that is not connected, shows the parked
/// carrier's lines: a room never stands empty because one of its servers did not answer. (The
/// website has no Commons view: docs/design/web-native-parity.md.)
///
/// Seen red 2026-12-21 with `first_read_pending` answering false, as before: "while the read is on
/// its way, no line of public.guide's" (left: W0 to W9).
#[test]
fn bug_603_a_commons_room_shows_no_parked_line_until_the_active_carriers_first_read_comes() {
    let newest: &'static str = Box::leak(page(50, 99, 50).into_boxed_str());
    let (base, seen, release) = serve_held(vec![("/api/messages", newest), ("/api/reactions", r#"{"reactions":[]}"#)]);
    let (ctx, theme) = ctx_theme();
    let mut gs = operators_desktop(&base);
    gs.chat.history_fetched = false;
    open_commons_room(&mut gs, ROOM);
    let out = settled(&ctx, &theme, &mut gs);
    assert!(gs.chat.history_rx.is_some(), "the room's read is on its way (asked {:?})", seen.lock().unwrap());
    assert_eq!(merged(&gs), Vec::<String>::new(), "while the read is on its way, no line of public.guide's");
    assert!((0..10).all(|j| drawn(&out, &watchdog(j).content).is_none()), "none is drawn");
    assert!(drawn(&out, &humanity_core::i18n::t("chat.rows.commons_loading")).is_some(), "the room says it is loading");

    release.send(()).unwrap();
    room_read_done(&mut gs);
    let wanted: Vec<String> = (50..100).map(|i| format!("D{i}")).collect();
    assert_eq!(merged(&gs), wanted, "the read came: its newest page, and no older line of public.guide's");
    // Drawn at its newest post from the first frame after, and steady there (no jumping list).
    let mut at = Vec::new();
    for _ in 0..8 {
        let out = frame(&ctx, &theme, &mut gs, Vec::new());
        at.push(deploy_at(&out, 99).map(|r| r.top().round() as i32));
    }
    assert!(at.iter().skip(1).all(|y| y.is_some() && *y == at[1]), "the newest post is drawn and stays put: {at:?}");
    assert!(gs.chat.read_back.as_ref().is_some_and(|r| r.rx.is_none()), "and nothing older is asked for (asked {:?})", seen.lock().unwrap());

    // A read that failed: public.guide's lines, not an empty room.
    let mut gs = operators_desktop(&serve_closed());
    gs.chat.history_fetched = false;
    open_commons_room(&mut gs, ROOM);
    frame(&ctx, &theme, &mut gs, Vec::new());
    room_read_done(&mut gs);
    let parked: Vec<String> = (0..10).map(|j| format!("W{j}")).collect();
    assert_eq!(merged(&gs), parked, "a read that failed shows the parked carrier's lines");
    // And with the active server not connected.
    let mut gs = operators_desktop(&base);
    open_commons_room(&mut gs, ROOM);
    gs.chat.ws_client = None;
    assert_eq!(merged(&gs), parked, "so does an active server that is not connected");
}
