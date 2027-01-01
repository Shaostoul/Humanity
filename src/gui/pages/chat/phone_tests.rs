//! The Chat page's first phone cleanups (2026-11-23; the full phone layout is planned in
//! docs/design/chat-layout.md, "The phone layout"). The operator, 2026-11-23, on his OnePlus 9 Pro: "the
//! chat page UI needs work ... the go live and open studio buttons could be hidden in the studio page
//! instead of also being in the chat page." Each test was seen to fail before it passed; what it saw
//! red is in its comment.

use super::*;

/// The operator's phone, in points.
const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);
const DESKTOP: egui::Vec2 = egui::vec2(1280.0, 800.0);

fn headless() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// A few headless frames (no GPU) of `draw` on a `screen`; the last frame's output.
fn frames(ctx: &egui::Context, screen: egui::Vec2, mut draw: impl FnMut(&egui::Context)) -> egui::FullOutput {
    let mut out = None;
    for _ in 0..4 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)), ..Default::default() };
        out = Some(ctx.run_pass(input, |ctx| draw(ctx)));
    }
    out.expect("frames ran")
}

/// Where the text exactly `text` is drawn, if it is.
fn drawn(out: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, text).filter(|f| f.text == text).map(|f| f.rect)
}

/// Where a text beginning with `start` is drawn (as much of it as shows), if it is.
fn drawn_starting(out: &egui::FullOutput, start: &str) -> Option<egui::Rect> {
    fn walk(shape: &egui::Shape, start: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(t) if t.galley.text().starts_with(start) => Some(t.galley.rect.translate(t.pos.to_vec2())),
            egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, start)),
            _ => None,
        }
    }
    out.shapes.iter().find_map(|cs| walk(&cs.shape, start))
}

/// GO LIVE AND OPEN STUDIO ARE THE STUDIO PAGE'S: the Chat page draws neither, on a desktop or on a
/// phone (the rooms list or a room open; the page's `draw` is the same above its columns on both, so
/// the phone's columns are drawn directly, the phone preview being a switch every test shares). Going live, its status and the stream's address are on the
/// Studio page (pages/studio.rs); the streams live now are listed on the Watch page.
///
/// Seen red 2026-11-23 with a panel across the top of the page drawing the strip's Go Live button
/// as the strip did (`widgets::Button::primary("Go Live")`): "the Chat page on a desktop draws
/// \"Go Live\"".
#[test]
fn the_chat_page_has_no_go_live_or_open_studio() {
    let (ctx, theme) = headless();
    let mut state = GuiState::default();
    state.chat.chat_active_channel = "general".into();
    let desktop = frames(&ctx, DESKTOP, |ctx| draw(ctx, &theme, &mut state));
    for word in ["Go Live", "Open Studio", "End Stream"] {
        assert!(drawn(&desktop, word).is_none(), "the Chat page on a desktop draws {word:?}");
    }
    for rooms in [true, false] {
        let (ctx, theme) = headless();
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), rooms));
        let phone = frames(&ctx, PHONE, |ctx| {
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), rooms));
            super::phone::columns(ctx, &theme, &mut state);
        });
        for word in ["Go Live", "Open Studio", "End Stream"] {
            assert!(drawn(&phone, word).is_none(), "the Chat page on a phone (rooms list {rooms}) draws {word:?}");
        }
    }
}

/// THE CHANNEL'S DESCRIPTION NEVER RUNS UNDER THE ROOM MENU: on a 412-point phone, a room whose
/// description is longer than the header shows it cut short with an ellipsis inside the title's
/// place, before the room's menu (which holds Copy link since the one-row header of 2026-11-27,
/// chat/phone_header.rs), and the menu stays whole on the screen.
///
/// Seen red 2026-11-23 with the description laid out at its full length (not cut short): "the
/// description [[133.2 51.5] - [888.9 67.5]] runs under Copy link [[318.4 46.0] - [387.0 68.0]]".
/// Seen red again 2026-11-27 with the one-row header's description laid out without its one-line
/// width: "the description [...] runs under the room menu [...]".
#[test]
fn the_channel_description_stops_before_the_room_menu() {
    let (ctx, theme) = headless();
    let mut state = GuiState::default();
    state.chat.chat_channels = vec![crate::gui::state_types::ChatChannel {
        id: "general".into(),
        name: "general".into(),
        description: "Talk about anything here: introductions, questions, what you are growing this season, and the projects you are building with everyone".into(),
        ..Default::default()
    }];
    state.chat.chat_active_channel = "general".into();
    let out = frames(&ctx, PHONE, |ctx| {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), false));
        super::phone::columns(ctx, &theme, &mut state);
    });
    let menu = super::phone::drawn(&ctx, "room_menu").expect("the room menu is drawn");
    let desc = drawn_starting(&out, "Talk about anything").expect("the description is drawn");
    assert!(desc.right() <= menu.left() + 0.5, "the description {desc:?} runs under the room menu {menu:?}");
    assert!(menu.right() <= PHONE.x + 0.5, "the room menu {menu:?} runs off the {}-point screen", PHONE.x);
}

/// THE TOP MENU'S CORNER ON A PHONE: help ("?") and the notices bell with its count stand inside the
/// primary row and inside the 412-point screen from the first frame on, clear of the server strip's
/// Switch (the operator's phone, 2026-11-23: the bell with its badge over Switch or off the right
/// edge, the "?" cut off at the edge). A phone's controls are a finger tall (the theme's
/// `touch_target`, set here as the theme sets it on a phone, without the phone switch every test
/// shares).
///
/// Seen red 2026-11-23 with the two anchored by their last frame's size, as they were: "on frame 1
/// help [[0.0 11.0] - [44.0 55.0]] is not inside the primary row [[0.0 0.0] - [412.0 48.0]]" (at the
/// left edge on its first frame, and a finger tall from 11 points down, below its 48-point row).
#[test]
fn the_corner_buttons_stay_in_the_primary_row() {
    let (ctx, theme) = headless();
    ctx.global_style_mut(|s| s.spacing.interact_size.y = s.spacing.interact_size.y.max(theme.touch_target));
    let mut state = GuiState::default();
    state.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
    let now = crate::notifications::now_secs();
    for (i, who) in ["Ann", "Ben", "Cy", "Dana"].iter().enumerate() {
        let c = crate::notifications::Candidate { kind: "dm".into(), server: "https://united-humanity.us".into(), conversation: format!("dm:k{i}"), sender: who.to_string(), ..Default::default() };
        state.updates.notify.list.add(&c, crate::notifications::Show::Name, now - 60);
    }
    let row = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(PHONE.x, theme.nav_primary_height));
    for frame in 1..=4 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| {
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, &theme, &mut state);
            crate::gui::pages::server_strip::draw(ctx, &theme, &mut state);
            crate::gui::pages::keymap::draw_help_toggle(ctx, &theme, &mut state);
        });
        let switch = drawn(&out, crate::gui::pages::server_strip::switch_label());
        for (what, id) in [("help", "help_toggle_button"), ("the chat button", "hos_chat_button")] {
            let r = ctx.memory(|m| m.area_rect(egui::Id::unique(id))).unwrap_or_else(|| panic!("{what} is drawn"));
            assert!(row.expand(0.5).contains_rect(r), "on frame {frame} {what} {r:?} is not inside the primary row {row:?}");
            if let Some(s) = switch {
                assert!(!r.intersects(s), "on frame {frame} {what} {r:?} lies over Switch {s:?}");
            }
        }
    }
}

/// A click at `at` (press and release), as a finger's tap reaches egui.
fn tap(at: egui::Pos2) -> Vec<egui::Event> {
    let b = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    vec![egui::Event::PointerMoved(at), b(true), b(false)]
}

/// One headless frame of the phone's columns with `events` arriving.
fn phone_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| super::phone::columns(ctx, theme, state))
}

fn rooms_state() -> GuiState {
    let mut state = GuiState::default();
    state.chat.connected_server_url = "https://united-humanity.us".into();
    state.chat.chat_channels = vec![
        crate::gui::state_types::ChatChannel { id: "global".into(), name: "global".into(), ..Default::default() },
        crate::gui::state_types::ChatChannel { id: "garden".into(), name: "garden".into(), ..Default::default() },
    ];
    state.chat.chat_active_channel = "global".into();
    state
}

/// The first drawn text containing `needle`, with where it is.
fn drawn_containing(out: &egui::FullOutput, needle: &str) -> Option<egui::Rect> {
    fn walk(shape: &egui::Shape, needle: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(t) if t.galley.text().contains(needle) => Some(t.galley.rect.translate(t.pos.to_vec2())),
            egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, needle)),
            _ => None,
        }
    }
    out.shapes.iter().find_map(|cs| walk(&cs.shape, needle))
}

/// Settle a few frames (no events), returning the last.
fn settle(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
    let mut out = phone_frame(ctx, theme, state, vec![]);
    for _ in 0..3 {
        out = phone_frame(ctx, theme, state, vec![]);
    }
    out
}

/// CHAT OPENS ON A CONVERSATION (operator, 2026-11-23: "when I log in on my phone and go to chat have
/// it load the last channel or default to global. Right now it loads the server list"): a fresh
/// phone page, nothing remembered about which column shows, draws the open room (its Rooms button
/// above it) and not the list's Close button, whether the room is the default #global or the last
/// one this person had open.
///
/// Seen red 2026-11-23 (the column defaulting to the rooms list): "a fresh phone Chat (global) shows
/// the rooms list, not the conversation".
#[test]
fn chat_opens_on_a_conversation() {
    for room in ["global", "garden"] {
        let (ctx, theme) = headless();
        let mut state = rooms_state();
        state.chat.chat_active_channel = room.into();
        let out = settle(&ctx, &theme, &mut state);
        let _ = &out;
        assert!(super::phone::drawn(&ctx, "rooms").is_some(), "a fresh phone Chat ({room}) shows the rooms list, not the conversation");
        assert!(drawn(&out, humanity_core::i18n::t("chat.phone.close")).is_none(), "the list's Close is drawn over the conversation of {room}");
    }
}

/// TAPPING THE SELECTED ROOM OPENS IT (operator: "when I click on the global channel it doesn't load
/// the channel text chat area"): with the list up and a room already selected, a tap on it
/// closes the list and shows its conversation. The list moved on only when the selection CHANGED.
///
/// Seen red 2026-11-23: "tapping the selected room left the rooms list up".
#[test]
fn tapping_the_selected_room_opens_it() {
    let (ctx, theme) = headless();
    let mut state = rooms_state();
    state.chat.chat_active_channel = "scratchpad".into();
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), true));
    let out = settle(&ctx, &theme, &mut state);
    assert!(super::phone::drawn(&ctx, "rooms").is_none(), "the list is up to begin with");
    // The scratchpad is a room row that is always listed (a server's rooms need a saved, connected
    // server); its tap takes the same path as any room's (left_panel.rs calls phone::room_tapped).
    let row = drawn_containing(&out, "scratchpad").expect("the scratchpad row is listed");
    phone_frame(&ctx, &theme, &mut state, tap(row.center()));
    let out = settle(&ctx, &theme, &mut state);
    assert_eq!(state.chat.chat_active_channel, "scratchpad");
    let _ = &out;
    assert!(super::phone::drawn(&ctx, "rooms").is_some(), "tapping the selected room left the rooms list up");
}

/// THE ROOMS LIST CLOSES WITHOUT SWITCHING ROOMS (operator: "I have no way of closing the rooms list
/// without switching channels"): the list has a Close button, and pressing it shows the room that
/// was open.
///
/// Seen red 2026-11-23: "the rooms list draws no Close button".
#[test]
fn the_rooms_list_has_a_close_button() {
    let (ctx, theme) = headless();
    let mut state = rooms_state();
    state.chat.chat_active_channel = "garden".into();
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("chat_phone_shows_rooms"), true));
    let out = settle(&ctx, &theme, &mut state);
    let close = drawn(&out, humanity_core::i18n::t("chat.phone.close")).expect("the rooms list draws no Close button");
    phone_frame(&ctx, &theme, &mut state, tap(close.center()));
    let out = settle(&ctx, &theme, &mut state);
    assert_eq!(state.chat.chat_active_channel, "garden", "Close switched rooms");
    let _ = &out;
    assert!(super::phone::drawn(&ctx, "rooms").is_some(), "Close left the rooms list up");
}

/// NO DESKTOP SHORTCUTS "?" ON A PHONE (operator: "the mobile shows the ? button at the top right
/// that displays desktop shortcuts like F1. I can't do F1 on my phone"): the help button is drawn on
/// a desktop and not on a phone, and the bell takes the corner (at the right edge) either way.
///
/// Seen red 2026-11-23 (`draw_help_toggle_as` drawing for a phone too): "the help button is drawn on
/// a phone".
#[test]
fn no_shortcuts_help_button_on_a_phone() {
    for phone in [false, true] {
        let (ctx, theme) = headless();
        let mut state = GuiState::default();
        state.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)), ..Default::default() };
            let _ = ctx.run_pass(input, |ctx| crate::gui::pages::keymap::draw_help_toggle_as(ctx, &theme, &mut state, phone));
        }
        let drawn_help = ctx.memory(|m| m.area_rect(egui::Id::unique("help_toggle_button"))).is_some();
        assert_eq!(drawn_help, !phone, "the help button is drawn: {drawn_help} (phone: {phone})");
        let slot = crate::gui::pages::escape_menu::chat_slot(phone);
        assert_eq!(slot, if phone { 0 } else { 1 }, "the chat button stands in the help button's place on a phone");
    }
}

/// A SMALL WINDOW ON A COMPUTER SHOWS THE CONVERSATION (BUG-NEW-17, 2027-01-01). Chat put its three
/// columns in a window of any width: at 412 points the rooms and the people took all of it and the
/// messages had no room at all. Under 720 points it shows one at a time, as a phone does; at 720 and
/// over, three, the messages keeping at least 260 points however wide the side lists were dragged or
/// fixed; and the message bar stays inside the window.
///
/// Seen red 2027-01-01 on the page before, "412 points wide: the messages have 53 points", and with the
/// lists' first width not held to the room, "900 points wide: the messages have 100 points".
#[test]
fn a_small_window_leaves_the_messages_room() {
    for (width, lists, fixed) in [
        (412.0_f32, 220.0_f32, false),
        (560.0, 220.0, false),
        (719.0, 220.0, true),
        (720.0, 220.0, false),
        (900.0, 400.0, false),
        (900.0, 400.0, true),
        (1280.0, 220.0, false),
    ] {
        let (ctx, theme) = headless();
        let mut state = GuiState::default();
        (state.chat.chat_left_panel_width, state.chat.chat_right_panel_width) = (lists, lists);
        (state.chat.chat_left_panel_locked, state.chat.chat_right_panel_locked) = (fixed, fixed);
        state.chat.chat_active_channel = "general".into();
        for i in 0..4 {
            state.chat.chat_messages.push(crate::gui::ChatMessage {
                channel: "general".into(),
                sender_name: "Ben".into(),
                content: format!("message {i}: are you coming to the garden at noon?"),
                ..Default::default()
            });
        }
        let screen = egui::vec2(width, 800.0);
        let _ = frames(&ctx, screen, |ctx| draw(ctx, &theme, &mut state));
        let rect = |id: &'static str| ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::unique(id)));
        let list = rect(super::phone::MESSAGES_RECT_ID).unwrap_or(egui::Rect::NOTHING);
        assert!(list.width() >= 260.0, "{width} points wide: the messages have {:.0} points", list.width());
        let bar = rect(super::phone::INPUT_BAR_RECT_ID).unwrap_or(egui::Rect::NOTHING);
        assert!(bar.left() >= 0.0 && bar.right() <= width + 0.5, "{width} points wide: the message bar is {bar:?}");
    }
}
