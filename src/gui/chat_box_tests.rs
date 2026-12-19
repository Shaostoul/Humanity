//! The chat box's tests (docs/design/navigation-redesign.md 13.17), drawn for real under a headless
//! context in engine/frame_ui_run.rs's order: the top menu (the button), the bottom strip, the box,
//! the corners' tint, then a page in the room left. Each was seen red once on 2026-12-18; what it saw
//! is at the test.

use super::*;
use crate::gui::bottom_strip;
use crate::gui::ChatMessage;

const SCREEN: egui::Vec2 = egui::vec2(1280.0, 720.0);
/// A fixed "now" for the strip (seconds since 1970).
const NOW: i64 = 1_800_000_000;

fn ctx_theme() -> (egui::Context, Theme) {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

fn line(name: &str, words: &str, ts: u64) -> ChatMessage {
    ChatMessage { sender_name: name.into(), sender_key: format!("key-{name}"), content: words.into(), timestamp_ms: ts, channel: "global".into(), ..Default::default() }
}

/// Signed in to a server, on `page` (reached from Humanity, so Back has somewhere to go), with two
/// lines in #global and the box `open`.
fn state_on(page: GuiPage, open: bool) -> GuiState {
    crate::config::keep_saves_off_disk(); // opening and resizing keep the choice: never in the real config.json
    let mut s = GuiState::default();
    s.shell.onboarding_complete = true;
    s.go(GuiPage::Humanity, How::Replace);
    if page != GuiPage::Humanity {
        s.go(page, How::Beside);
    }
    s.chat.connected_server_url = "https://chat.example.test".into();
    s.chat.chat_active_channel = "global".into();
    s.chat.chat_channels = vec![crate::gui::ChatChannel { id: "global".into(), name: "global".into(), ..Default::default() }];
    s.chat.chat_messages = vec![line("Ada", "the seeds are in", 1_000), line("Grace", "the tomatoes are ripe", 2_000)];
    s.chat.chat_box.open = open;
    s
}

fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        em::draw_nav_bar(ctx, theme, state);
        bottom_strip::draw_at(ctx, theme, state, "0.0.0-test", NOW);
        // The strip's height holds for its own pass only (bottom_strip::height): kept for after it.
        let strip = bottom_strip::height(ctx);
        ctx.data_mut(|d| d.insert_temp(Id::unique(STRIP_KEPT), strip));
        draw(ctx, theme, state);
        corners::tint(ctx, theme, state);
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| ui.label("the page")));
    })
}

/// Where [`frame`] keeps the bottom strip's height for the test to read after the pass.
const STRIP_KEPT: &str = "chat_box_tests_strip";

/// The bottom strip's height in the last frame drawn.
fn strip_height(ctx: &egui::Context) -> f32 {
    ctx.data(|d| d.get_temp::<f32>(Id::unique(STRIP_KEPT))).expect("a frame was drawn")
}

/// A few frames, so the measured bars settle; the last one's.
fn settle(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    for _ in 0..4 {
        frame(ctx, theme, state, Vec::new());
    }
    frame(ctx, theme, state, Vec::new())
}

fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, at: egui::Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

fn drag(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, from: egui::Pos2, by: egui::Vec2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(from)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: from, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(from + by * 0.5)]);
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(from + by)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: from + by, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

fn drawn_text(out: &egui::FullOutput, words: &str) -> Option<Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|f| f.rect)
}

fn area(ctx: &egui::Context, id: &str) -> Option<Rect> {
    ctx.memory(|m| m.area_rect(Id::unique(id)))
}

fn alt_c() -> egui::Event {
    egui::Event::Key { key: egui::Key::C, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::ALT }
}

/// THE BUTTON OPENS THE BOX, AND THE ICON IN ITS TOP-LEFT CORNER CLOSES IT (the operator: "Like the
/// button expands. The top left of the box remains the chat icon but when expanded it collapses the
/// chat window"): on the Library a press on the button opens the box at the window's bottom right,
/// standing on the warning, under the top menu, with the conversation and Open in Chat in it; a
/// press on the icon in the box's corner closes it, and the choice is kept.
///
/// Seen red 2026-12-18 twice: with the box's Area given egui's default first size (600 points wide,
/// moved left to keep it on the screen, and measured from there for good), "at its first size:
/// [[680.0 216.0] - [1280.0 696.0]]"; and with a press on the corner's icon ignored, "a press on the
/// icon in the box's corner closes it".
#[test]
fn the_button_opens_the_box_and_its_corner_icon_closes_it() {
    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Library, false);
    let out = settle(&ctx, &theme, &mut s);
    assert!(area(&ctx, BOX_ID).is_none_or(|_| drawn_text(&out, t("chat_box.open_in_chat")).is_none()), "closed, no box");
    let button = area(&ctx, BUTTON_ID).expect("the chat button is drawn");
    click(&ctx, &theme, &mut s, button.center());
    assert!(s.chat.chat_box.open, "a press on the button opens the box");
    let out = settle(&ctx, &theme, &mut s);
    let b = area(&ctx, BOX_ID).expect("a press on the button opens the box: the box is drawn");
    let strip = SCREEN.y - strip_height(&ctx);
    assert!(strip < SCREEN.y, "the warning is drawn under the box: the strip is {} points", strip_height(&ctx));
    assert!((b.right() - SCREEN.x).abs() < 0.5, "its right edge is the window's: {b:?}");
    assert!((b.bottom() - strip).abs() < 0.5, "it stands on the warning: {b:?}, the strip's top {strip}");
    assert!(b.top() >= em::rows_height(&ctx, &theme), "it stays under the top menu: {b:?}");
    assert!((b.width() - DEFAULT_WIDTH).abs() < 0.5 && (b.height() - DEFAULT_HEIGHT).abs() < 0.5, "at its first size: {b:?}");
    assert!(drawn_text(&out, t("chat_box.open_in_chat")).is_some_and(|r| b.contains_rect(r)), "Open in Chat is in the box");
    assert!(drawn_text(&out, "the tomatoes are ripe").is_some_and(|r| b.contains_rect(r)), "the conversation is in the box");
    // The icon in its top-left corner, a square the header's height.
    let corner = b.left_top() + egui::Vec2::splat(em::corner_size(&ctx, &theme) / 2.0 + theme.spacing_xs);
    click(&ctx, &theme, &mut s, corner);
    assert!(!s.chat.chat_box.open, "a press on the icon in the box's corner closes it");
    settle(&ctx, &theme, &mut s);
    assert!(drawn_text(&frame(&ctx, &theme, &mut s, Vec::new()), t("chat_box.open_in_chat")).is_none(), "closed, it is gone");
}

/// THE KEY OPENS AND CLOSES IT; ON THE CHAT PAGE THE BUTTON GOES BACK AND NO BOX IS DRAWN: Alt+C (the
/// keymap's `chat_box`) opens the box on the Library and closes it again; on the Chat page, where
/// the whole page is the chat, the box is not drawn even when open, and the button takes you back to
/// the page you were on, where the box is again.
///
/// Seen red 2026-12-18 with `press` toggling the box on the Chat page too: "on the Chat page the
/// button goes back, left: Chat, right: Library".
#[test]
fn the_key_toggles_it_and_on_chat_the_button_goes_back() {
    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Library, false);
    settle(&ctx, &theme, &mut s);
    frame(&ctx, &theme, &mut s, vec![alt_c()]);
    assert!(s.chat.chat_box.open, "Alt+C opens it");
    frame(&ctx, &theme, &mut s, vec![alt_c()]);
    assert!(!s.chat.chat_box.open, "and closes it again");

    frame(&ctx, &theme, &mut s, vec![alt_c()]);
    s.go(GuiPage::Chat, How::From);
    let out = settle(&ctx, &theme, &mut s);
    assert!(!shows(&s) && drawn_text(&out, t("chat_box.open_in_chat")).is_none(), "no box on the Chat page");
    let button = area(&ctx, BUTTON_ID).expect("the chat button is drawn on the Chat page");
    click(&ctx, &theme, &mut s, button.center());
    assert_eq!(s.shell.active_page, GuiPage::Library, "on the Chat page the button goes back");
    assert!(s.chat.chat_box.open, "and the box is still open there");
    let out = settle(&ctx, &theme, &mut s);
    assert!(drawn_text(&out, t("chat_box.open_in_chat")).is_some(), "the box is back on the Library");
}

/// ON A PHONE THE BUTTON OPENS THE CHAT PAGE: a phone's screen holds no box beside a page, so the
/// press opens the Chat page, and an open box from a computer's config.json is never drawn there.
///
/// Seen red 2026-12-18 with `shows` not asking about the phone: "no box on a phone".
#[test]
fn on_a_phone_the_button_opens_the_chat_page() {
    let (ctx, theme) = ctx_theme();
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let mut s = state_on(GuiPage::Library, true);
    assert!(!shows(&s), "no box on a phone");
    press(&mut s);
    assert_eq!(s.shell.active_page, GuiPage::Chat, "on a phone the button opens the Chat page");
    press(&mut s);
    assert_eq!(s.shell.active_page, GuiPage::Library, "and from it, back");
    let _ = (ctx, theme);
    humanity_core::platform::device::set_phone_preview_here(Some(false));
}

/// THE BOX IS HELD IN ITS ROOM, ANCHORED AT THE BOTTOM RIGHT: its kept size where it fits; no wider
/// than 90% of the room, no taller than the room; never under its least unless the room is.
///
/// Seen red 2026-12-18 with the width clamped to the room's whole width: "no wider than 90% of the
/// room: 1280".
#[test]
fn place_holds_the_box_in_its_room() {
    let room = Rect::from_min_max(egui::pos2(0.0, 80.0), egui::pos2(1280.0, 696.0));
    let r = place(room, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(r.right_bottom(), room.right_bottom(), "anchored at the room's bottom right");
    assert_eq!(r.size(), egui::vec2(DEFAULT_WIDTH, DEFAULT_HEIGHT), "its kept size where it fits");
    let big = place(room, 5000.0, 5000.0);
    assert!((big.width() - room.width() * MAX_WIDTH_SHARE).abs() < 0.01, "no wider than 90% of the room: {}", big.width());
    assert!((big.height() - room.height()).abs() < 0.01 && big.top() >= room.top(), "no taller than the room: {big:?}");
    let small = place(room, 10.0, 10.0);
    assert_eq!(small.size(), egui::vec2(MIN_WIDTH, MIN_HEIGHT), "never under its least");
    let tiny = Rect::from_min_max(egui::pos2(0.0, 80.0), egui::pos2(300.0, 200.0));
    let t = place(tiny, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert!(tiny.contains_rect(t), "a room smaller than its least holds it whole: {t:?} in {tiny:?}");
}

/// ITS TOP AND LEFT EDGES RESIZE IT, AND THE SIZE IS KEPT: dragged up 60 points it is 60 taller,
/// dragged left 100 it is 100 wider, and config.json's record says so.
///
/// Seen red 2026-12-18 with the drag read in the wrong sense (`r.height() + delta`): "dragged up 60:
/// 420".
#[test]
fn its_top_and_left_edges_resize_it_and_the_size_is_kept() {
    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Library, true);
    settle(&ctx, &theme, &mut s);
    let b = area(&ctx, BOX_ID).expect("the box is drawn");
    drag(&ctx, &theme, &mut s, egui::pos2(b.center().x, b.top() + 1.0), egui::vec2(0.0, -60.0));
    settle(&ctx, &theme, &mut s);
    let h = area(&ctx, BOX_ID).expect("the box").height();
    assert!((h - (DEFAULT_HEIGHT + 60.0)).abs() < 1.5, "dragged up 60: {h}");
    assert!((s.chat.chat_box.height - h).abs() < 1.5, "and kept: {}", s.chat.chat_box.height);
    let b = area(&ctx, BOX_ID).expect("the box");
    drag(&ctx, &theme, &mut s, egui::pos2(b.left() + 1.0, b.center().y), egui::vec2(-100.0, 0.0));
    settle(&ctx, &theme, &mut s);
    let w = area(&ctx, BOX_ID).expect("the box").width();
    assert!((w - (DEFAULT_WIDTH + 100.0)).abs() < 1.5, "dragged left 100: {w}");
    assert!((s.chat.chat_box.width - w).abs() < 1.5, "and kept: {}", s.chat.chat_box.width);
}

/// WIDE, THE ROOMS STAND BESIDE THE CONVERSATION; NARROW, BEHIND ROOMS: from `ROOMS_BESIDE` wide the
/// Chat page's own list (the Notices row in it) stands at the box's left with the conversation; at
/// the first size the conversation has the box and Rooms shows the list in its place, and picking a
/// row (the Notices) opens it in the box and puts the list away.
///
/// Seen red 2026-12-18 with the narrow list kept after a pick, in the place the Notices would show:
/// "the Notices show in the box".
#[test]
fn wide_the_rooms_stand_beside_narrow_behind_rooms() {
    let notices = t("notifications.channel");
    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Library, true);
    s.chat.chat_box.width = 760.0;
    let out = settle(&ctx, &theme, &mut s);
    let b = area(&ctx, BOX_ID).expect("the box is drawn");
    let row = drawn_text(&out, notices).expect("wide, the rooms list is drawn");
    assert!(b.contains_rect(row) && row.center().x < b.center().x, "the list stands at the box's left: {row:?} in {b:?}");
    assert!(drawn_text(&out, "the tomatoes are ripe").is_some(), "beside the conversation");
    assert!(drawn_text(&out, t("chat_box.rooms")).is_none(), "no Rooms button when the list shows");

    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Library, true);
    let out = settle(&ctx, &theme, &mut s);
    assert!(drawn_text(&out, notices).is_none(), "narrow, the list is put away");
    let rooms = drawn_text(&out, t("chat_box.rooms")).expect("narrow, Rooms is in the header");
    click(&ctx, &theme, &mut s, rooms.center());
    let out = settle(&ctx, &theme, &mut s);
    let row = drawn_text(&out, notices).expect("Rooms shows the list");
    assert!(drawn_text(&out, "the tomatoes are ripe").is_none(), "in the conversation's place");
    click(&ctx, &theme, &mut s, row.center());
    assert_eq!(s.chat.chat_active_channel, crate::gui::pages::chat::notices::CHANNEL, "a pick opens it in the box");
    let out = settle(&ctx, &theme, &mut s);
    assert!(drawn_text(&out, t("notifications.list_empty")).is_some(), "the Notices show in the box");
    assert_eq!(s.shell.active_page, GuiPage::Library, "on the page you were on");
    assert!(drawn_text(&out, t("chat_box.rooms")).is_some_and(|r| drawn_text(&out, notices).is_none_or(|n| n.top() < r.bottom() + 1.0)), "a pick puts the list away");
}

/// A LINE TYPED IN THE BOX GOES OUT THROUGH THE CHAT PAGE'S SEND PATH: the box's composer is the
/// Chat page's own (one `chat_input`), so Enter sends into the open room and empties the draft.
///
/// Seen red 2026-12-18 with the box's conversation drawn without the composer: "the composer is
/// drawn"; and with the narrow box's bar kept in one row: "the text box takes the bar's width:
/// [[869.0 657.0] - [1019.0 679.0]] in [[840.0 216.0] - [1280.0 696.0]]".
#[test]
fn a_line_typed_in_the_box_goes_out_through_the_chat_pages_send_path() {
    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Library, true);
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    s.chat.ws_client = Some(client);
    s.chat.ws_identified = true; // signed in: nothing goes before (chat/outbox.rs)
    settle(&ctx, &theme, &mut s);
    let input = ctx.read_response(Id::unique(crate::gui::pages::chat::composer::INPUT_ID)).expect("the composer is drawn").rect;
    // At the first size the bar is stacked as a phone's: the text box takes its width, its tools
    // and Send in the row under it (composer.rs `BOX_TEXT_MIN`), never squeezed beside them.
    let b = area(&ctx, BOX_ID).expect("the box is drawn");
    assert!(input.width() >= b.width() - crate::gui::pages::chat::composer::COMPOSER_MARGINS - 12.0, "the text box takes the bar's width: {input:?} in {b:?}");
    let box_at = input.center();
    click(&ctx, &theme, &mut s, box_at);
    frame(&ctx, &theme, &mut s, vec![egui::Event::Text("hello from the Library".into())]);
    assert_eq!(s.chat.chat_input, "hello from the Library", "the box writes the Chat page's draft");
    let enter = egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::default() };
    frame(&ctx, &theme, &mut s, vec![enter]);
    let frames: Vec<String> = sent.try_iter().collect();
    let line = frames.iter().find(|f| f.contains("hello from the Library")).unwrap_or_else(|| panic!("the line left on the socket: {frames:?}"));
    let v: serde_json::Value = serde_json::from_str(line).expect("a JSON frame");
    assert_eq!(v["channel"], "global", "into the room the chat has open: {line}");
    assert!(s.chat.chat_input.is_empty(), "and the draft is empty, here and on the Chat page");
    assert_eq!(s.shell.active_page, GuiPage::Library, "without leaving the page");
}

/// THE BOX'S EDGE IS THE CHAT'S COLOUR WITH THE FOUR CORNERS, THE BORDER WITH THE ROWS (13.13's rule:
/// what the tint runs along is edged in full colour).
///
/// Seen red 2026-12-18 with the edge always the border: "with the corners, Society's blue".
#[test]
fn the_edge_is_the_chats_colour_with_the_corners() {
    let theme = crate::gui::theme::load_theme();
    let mut s = state_on(GuiPage::Library, true);
    assert_eq!(edge_for_test(&theme, &s), theme.border(), "with the rows, the border");
    s.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
    assert_eq!(Some(edge_for_test(&theme, &s)), corners::chat_colour(&theme), "with the corners, Society's blue");
}

/// THE UNREAD COUNT IS THE CHAT PAGE'S OWN MARKS: two rooms and a DM marked here, and a room on
/// another signed-in server; the active server's own entry in the saved list is not counted twice.
/// (The chat footer's test, 2026-11-15, moved here with the count.)
///
/// Seen red 2026-12-18 with the active server's own saved entry counted as well: "left: 5, right: 4".
#[test]
fn the_unread_count_reads_the_chat_pages_marks() {
    let mut s = state_on(GuiPage::Library, false);
    s.chat.chat_channels.clear();
    assert_eq!(unread_count(&s), 0);
    let room = |id: &str, unread: bool| crate::gui::ChatChannel { id: id.into(), name: id.into(), unread, ..Default::default() };
    s.chat.chat_channels = vec![room("global", false), room("garden", true), room("tools", true)];
    s.chat.chat_dms = vec![crate::gui::ChatDm { user_name: "Ada".into(), user_key: "k".into(), last_message: String::new(), timestamp: String::new(), unread: true }];
    let mut other = crate::gui::ServerConnection::default();
    other.url = "https://other.example.test".into();
    other.channels = vec![room("news", true)];
    let mut here = crate::gui::ServerConnection::default();
    here.url = s.chat.connected_server_url.clone();
    here.channels = vec![room("garden", true)];
    s.chat.connections = vec![other, here];
    assert_eq!(unread_count(&s), 4);
}

/// config.json's record is read leniently: one this build cannot read is the default and never
/// fails the whole file; a size that is not a number is the default size; a good one comes back as
/// written.
///
/// Seen red 2026-12-18 with the record read strictly: "the file still loads: invalid type".
#[test]
fn the_kept_record_reads_leniently() {
    #[derive(serde::Deserialize)]
    struct Holder {
        #[serde(default, deserialize_with = "read_kept")]
        f: ChatBox,
    }
    let read = |json: &str| serde_json::from_str::<Holder>(json).expect("the file still loads").f;
    assert_eq!(read(r#"{"f":{"open":true,"width":500,"height":300}}"#), ChatBox { open: true, width: 500.0, height: 300.0 });
    assert_eq!(read(r#"{"f":{"open":"sideways"}}"#), ChatBox::default());
    assert_eq!(read(r#"{"f":"nonsense"}"#), ChatBox::default());
    assert_eq!(read(r#"{"f":{"open":true}}"#), ChatBox { open: true, ..ChatBox::default() });
    assert_eq!(read(r#"{}"#), ChatBox::default());
    assert_eq!(serde_json::to_string(&ChatBox::default()).unwrap(), r#"{"open":false,"width":440.0,"height":480.0}"#);
}
