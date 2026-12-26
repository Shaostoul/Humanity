//! The Notices' tests (docs/design/notifications.md section 3, 2026-12-18): a place in the chat's
//! list, drawn for real on the Chat page under a headless context. Each was seen red once on
//! 2026-12-18; what it saw is at the test.

use super::*;
use crate::gui::How;

const SCREEN: egui::Vec2 = egui::vec2(1280.0, 720.0);
const SERVER: &str = "https://chat.example.test";

fn ctx_theme() -> (egui::Context, Theme) {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// Signed in to a server with #global and #garden, on `page`, two notices waiting: a mention in
/// #garden from Ada and one in #global from Ben.
fn state_on(page: GuiPage) -> GuiState {
    crate::config::keep_saves_off_disk();
    let mut s = GuiState::default();
    s.shell.onboarding_complete = true;
    s.go(GuiPage::Humanity, How::Replace);
    s.go(page, How::Beside);
    s.servers.server_url = SERVER.into();
    s.chat.connected_server_url = SERVER.into();
    let room = |id: &str| crate::gui::ChatChannel { id: id.into(), name: id.into(), ..Default::default() };
    s.chat.chat_channels = vec![room("global"), room("garden")];
    s.chat.chat_active_channel = "global".into();
    let now = 1_800_000_000;
    for (i, (who, room)) in [("Ada", "garden"), ("Ben", "global")].iter().enumerate() {
        let c = crate::notifications::Candidate {
            kind: "mention".into(),
            server: norm_server_url(SERVER),
            room: Some(room.to_string()),
            conversation: room.to_string(),
            sender: who.to_string(),
            room_name: room.to_string(),
            ..Default::default()
        };
        s.updates.notify.list.add(&c, crate::notifications::Show::Name, now - 60 + i as i64);
    }
    s
}

fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| crate::gui::pages::chat::draw(ctx, theme, state))
}

fn drawn_text(out: &egui::FullOutput, words: &str) -> Option<egui::Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|f| f.rect)
}

fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, at: egui::Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// THE NOTICES ARE THIS DEVICE'S, NEVER A SERVER'S ROOM: the channel's id holds a colon, which no
/// relay takes in a room's name, and it counts as private, so nothing is fetched or sent for it.
///
/// Seen red 2026-12-18 with `is_private_channel` not asking about the Notices: "the Notices are
/// private".
#[test]
fn the_notices_are_this_devices_never_a_servers_room() {
    assert!(CHANNEL.contains(':'), "a colon: never a relay's room name");
    assert!(is_private_channel(CHANNEL), "the Notices are private");
    assert!(is(CHANNEL) && !is("global") && !is("scratchpad"));
}

/// THE ROW SITS UNDER THE SCRATCH PAD AND OPENS THE NOTICES, WHICH SEES THEM: the Notices' row comes
/// just under the scratch pad's in the chat's list; pressed, the list shows where a conversation
/// would, the two notices in it, and the count of the ones not opened goes to 0 (opening sees them).
///
/// Seen red 2026-12-18 with `draw_row` left out of the list (left_panel.rs): "the Notices' row is in
/// the list".
#[test]
fn the_row_sits_under_the_scratch_pad_and_opens_the_notices() {
    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Chat);
    assert_eq!(s.updates.notify.list.unseen(), 2);
    let mut out = frame(&ctx, &theme, &mut s, Vec::new());
    for _ in 0..3 {
        out = frame(&ctx, &theme, &mut s, Vec::new());
    }
    let pad = drawn_text(&out, t("chat.left_panel.scratchpad")).expect("the scratch pad's row is in the list");
    let row = drawn_text(&out, t("notifications.channel")).expect("the Notices' row is in the list");
    assert!(row.top() >= pad.bottom() - 0.5 && row.top() - pad.bottom() < pad.height() * 2.0, "just under the scratch pad: {row:?}, the pad {pad:?}");
    assert_eq!(s.updates.notify.list.unseen(), 2, "a row with a count opens nothing by itself");
    click(&ctx, &theme, &mut s, row.center());
    assert!(is(&s.chat.chat_active_channel), "pressed, the Notices are open");
    let mut out = frame(&ctx, &theme, &mut s, Vec::new());
    for _ in 0..2 {
        out = frame(&ctx, &theme, &mut s, Vec::new());
    }
    assert_eq!(s.updates.notify.list.unseen(), 0, "opening them sees them");
    assert!(drawn_text(&out, t("notifications.list_note")).is_some(), "the list shows where a conversation would");
    let titles: Vec<String> = s.updates.notify.list.entries().map(|e| n::decide::words(n::data::get(), &e.candidate(), n::Show::Name).0).collect();
    assert_eq!(titles.len(), 2);
    for title in &titles {
        assert!(drawn_text(&out, title).is_some(), "the notice {title:?} is in the list");
    }
}

/// THE NOTICES STAND IN THE BELL'S TWO GROUPS, EACH UNDER ITS HEADING (the Orchestrator, 2026-12-25: "the
/// Notices, which get the same two groups with a heading each"): people first though the game's is newer,
/// and a group with nothing in it has no heading.
/// Seen red 2026-12-25 with each group filled with the other's notices.
#[test]
fn the_notices_stand_in_two_groups_each_under_its_heading() {
    let (ctx, theme) = ctx_theme();
    let mut s = state_on(GuiPage::Chat);
    s.chat.chat_active_channel = CHANNEL.into();
    let show = |s: &mut GuiState| {
        for _ in 0..3 {
            frame(&ctx, &theme, s, Vec::new());
        }
        frame(&ctx, &theme, s, Vec::new())
    };
    let out = show(&mut s);
    let people = drawn_text(&out, t("notifications.group_people")).expect("the first group's heading");
    assert!(drawn_text(&out, t("notifications.group_game")).is_none(), "nothing from the game: no heading for it");
    let event = n::data::get().game_events.first().expect("a game event").id.clone();
    let c = n::Candidate { kind: "game_event".into(), event, conversation: "game".into(), ..Default::default() };
    s.updates.notify.list.add(&c, n::Show::Name, 1_800_000_500);
    let out = show(&mut s);
    let game = drawn_text(&out, t("notifications.group_game")).expect("the second group's heading");
    let title = |s: &GuiState, kind: &str| s.updates.notify.list.entries().find(|e| e.kind == kind).map(|e| n::decide::words(n::data::get(), &e.candidate(), n::Show::Name).0).expect("an entry");
    let (mention, home) = (drawn_text(&out, &title(&s, "mention")).expect("a mention"), drawn_text(&out, &title(&s, "game_event")).expect("the game's"));
    assert!(people.bottom() <= mention.top() && mention.bottom() <= game.top() && game.bottom() <= home.top(), "people's heading and notices, then the game's: {people:?} {mention:?} {game:?} {home:?}");
}

/// AN ENTRY OPENS ITS CONVERSATION: from the chat box it opens there, on the page you are on; from
/// the Chat page, a click on a notice of the operating system or a link (`open_entry`), on the Chat
/// page.
///
/// Seen red 2026-12-18 with `in_box` ignored: "from the box, on the page you are on, left: Chat,
/// right: Library".
#[test]
fn an_entry_opens_its_room_in_the_box_on_the_page_or_on_chat() {
    let mut s = state_on(GuiPage::Library);
    let garden = s.updates.notify.list.entries().find(|e| e.conversation == "garden").cloned().expect("the #garden notice");
    open_entry_from(&mut s, &garden, true);
    assert_eq!(s.chat.chat_active_channel, "garden", "the room is open");
    assert_eq!(s.shell.active_page, GuiPage::Library, "from the box, on the page you are on");
    s.chat.chat_active_channel = "global".into();
    open_entry(&mut s, &garden);
    assert_eq!(s.chat.chat_active_channel, "garden");
    assert_eq!(s.shell.active_page, GuiPage::Chat, "from elsewhere, on the Chat page");
}
