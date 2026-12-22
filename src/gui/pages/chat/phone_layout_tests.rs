//! THE CHAT PAGE'S PHONE LAYOUT, measured over the whole page (2026-11-27; the plan is
//! docs/design/chat-layout.md, "The phone layout"). The operator, 2026-11-27: "We still want to work
//! on the phone since we need it to be usable to have people test it for us." His screenshots of
//! 2026-11-23 showed the rows above the messages taking about a quarter of his phone's screen.
//!
//! Each test lays out what the app's frame draws on a page (engine/frame_ui_run.rs: the top menu,
//! the bottom strip, then the page through the one dispatch table, the server strip included) on
//! the operator's OnePlus 9 Pro in points, with what Android lays over it taken off the screen the
//! way the app's frame loop takes it (gui/visible_area.rs): the status bar, the navigation bar (at
//! the bottom in portrait, at the side when the phone is turned) and the keyboard. The phone's
//! touch sizes come from the theme as on a phone, through this thread's phone preview
//! (`device::set_phone_preview_here`), so the tests beside these keep their own view. Everything is
//! MEASURED from what egui drew: the list's rectangle as drawn, the controls' rectangles as drawn,
//! the words' shapes as painted.
//!
//! Each test was seen to fail before it passed, against the old layout with only these
//! measuring hooks added; what it saw red is in its comment. Upright with the keyboard down (412 x
//! 843 points visible) the old layout had 257 points above the messages and a 166-point input bar.

use super::*;
use crate::gui::visible_area::Covered;

/// One way the operator's phone can stand: its screen in points and what covers it.
#[derive(Clone, Copy, Debug)]
struct Stance {
    name: &'static str,
    screen: Vec2,
    cover: Covered,
    keyboard: bool,
}

/// The OnePlus 9 Pro (1440 x 3216 pixels at Android's 3.5, about 412 x 915 points): the status bar
/// (24) and the navigation bar (48) in portrait.
const PORTRAIT: Stance = Stance { name: "portrait", screen: egui::vec2(412.0, 915.0), cover: Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 }, keyboard: false };
/// The keyboard up in portrait: about 343 points (the plan's figure), over the navigation bar.
const PORTRAIT_KEYS: Stance = Stance { name: "portrait, keyboard up", screen: egui::vec2(412.0, 915.0), cover: Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 343.0 + 48.0 }, keyboard: true };
/// Turned: the status bar along the top, the navigation bar at the side.
const LANDSCAPE: Stance = Stance { name: "landscape", screen: egui::vec2(915.0, 412.0), cover: Covered { left: 0.0, top: 24.0, right: 48.0, bottom: 0.0 }, keyboard: false };
/// Turned with the keyboard up: about 200 points (a phone keyboard's rows and its suggestion strip
/// on a screen 412 points tall; not measured on his phone).
const LANDSCAPE_KEYS: Stance = Stance { name: "landscape, keyboard up", screen: egui::vec2(915.0, 412.0), cover: Covered { left: 0.0, top: 24.0, right: 48.0, bottom: 200.0 }, keyboard: true };

const ALL: [Stance; 4] = [PORTRAIT, PORTRAIT_KEYS, LANDSCAPE, LANDSCAPE_KEYS];

/// A smaller phone upright, 360 x 780 points (a common small Android screen), the bars as on his.
const SMALL: Stance = Stance { name: "360 x 780", screen: egui::vec2(360.0, 780.0), cover: Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 }, keyboard: false };
/// The same with the keyboard up (the same 343 points as on his phone).
const SMALL_KEYS: Stance = Stance { name: "360 x 780, keyboard up", screen: egui::vec2(360.0, 780.0), cover: Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 343.0 + 48.0 }, keyboard: true };

/// This thread's phone preview, off again when the test ends (even when it fails).
struct PhoneHere;
impl Drop for PhoneHere {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

fn phone_ctx() -> (egui::Context, Theme, PhoneHere) {
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx); // the phone's touch sizes, as on a phone
    (ctx, theme, PhoneHere)
}

/// A server, a room with a description longer than any phone's line, and a conversation.
fn chat_state() -> GuiState {
    let mut state = GuiState::default();
    state.go(crate::gui::GuiPage::Chat, crate::gui::How::Replace);
    state.chat.connected_server_url = "https://united-humanity.us".into();
    state.chat.chat_channels = vec![crate::gui::state_types::ChatChannel {
        id: "general".into(),
        name: "general".into(),
        description: "Talk about anything here: introductions, questions, what you are growing this season".into(),
        ..Default::default()
    }];
    state.chat.chat_active_channel = "general".into();
    for (i, (who, words)) in [("Ann", "Morning, everyone."), ("Ben", "The tomatoes are up."), ("Cy", "Who has spare seed trays?"), ("Ann", "I do, two of them.")].iter().enumerate() {
        state.chat.chat_messages.push(crate::gui::state_types::ChatMessage {
            sender_name: who.to_string(),
            sender_key: format!("k{who}"),
            content: words.to_string(),
            timestamp: format!("09:0{i}"),
            timestamp_ms: 1_760_000_000_000 + i as u64 * 60_000,
            channel: "general".into(),
            ..Default::default()
        });
    }
    state
}

/// One pass of the app's frame on a page, as engine/frame_ui_run.rs makes it, on `stance`.
fn page_pass(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, stance: &Stance, events: Vec<egui::Event>) -> egui::FullOutput {
    let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, stance.screen)), events, ..Default::default() };
    crate::gui::visible_area::apply(ctx, &mut input, stance.cover);
    let mut theme = theme.clone();
    ctx.run_pass(input, |ctx| {
        if !phone::typing_on_short_screen(ctx, &theme, state.shell.active_page) {
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, &theme, state);
        }
        crate::gui::bottom_strip::draw_for_version(ctx, &theme, state, "0.0.0-test");
        crate::gui::dispatch::draw_tool_page(ctx, crate::gui::GuiPage::Chat, &mut theme, state);
    })
}

/// A few passes, so every measurement egui keeps between frames has settled; the last.
fn settled(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, stance: &Stance) -> egui::FullOutput {
    let mut out = page_pass(ctx, theme, state, stance, vec![]);
    for _ in 0..5 {
        out = page_pass(ctx, theme, state, stance, vec![]);
    }
    out
}

/// What was measured of one laid-out page.
struct Measured {
    visible: egui::Rect,
    list: egui::Rect,
    bar: egui::Rect,
}

fn measure(ctx: &egui::Context) -> Measured {
    let visible = ctx.content_rect();
    let list = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::unique(phone::MESSAGES_RECT_ID))).expect("the message list is drawn");
    let bar = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::unique(phone::INPUT_BAR_RECT_ID))).expect("the input bar is drawn");
    Measured { visible, list, bar }
}

/// Every painted text shape exactly `text`, with where it is.
fn texts_exactly(out: &egui::FullOutput, text: &str) -> Vec<egui::Rect> {
    fn walk(shape: &egui::Shape, text: &str, found: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => found.push(t.galley.rect.translate(t.pos.to_vec2())),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    out.shapes.iter().for_each(|cs| walk(&cs.shape, text, &mut found));
    found
}

/// The first painted text containing `needle`, with where it is.
fn text_containing(out: &egui::FullOutput, needle: &str) -> Option<egui::Rect> {
    fn walk(shape: &egui::Shape, needle: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(t) if t.galley.text().contains(needle) => Some(t.galley.rect.translate(t.pos.to_vec2())),
            egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, needle)),
            _ => None,
        }
    }
    out.shapes.iter().find_map(|cs| walk(&cs.shape, needle))
}

/// A control's rectangle as drawn this frame (`phone::drawn`), by its name.
fn control(ctx: &egui::Context, name: &'static str, stance: &Stance) -> egui::Rect {
    phone::drawn(ctx, name).unwrap_or_else(|| panic!("{}: the {name} control is not drawn", stance.name))
}

/// One line of a message as the list draws it: a body line and the space between rows.
fn message_line(ctx: &egui::Context, theme: &Theme) -> f32 {
    let row = ctx.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_body)));
    row + ctx.global_style().spacing.item_spacing.y
}

/// THE HEADER IS ONE ROW: on a phone the open room's header is the Rooms arrow, the server and the
/// room as one line, and its menu, side by side in one row a finger tall, in every stance; the
/// server strip and the Rooms row above it are folded into it (their words and their Switch are
/// not drawn), and the room's long description never runs under the menu.
///
/// Seen red 2026-11-27 before the compact header: "portrait: the rooms control is not drawn" (the
/// phone drew the server strip, a row with a Rooms button, and the room's own header).
#[test]
fn the_header_is_one_row_on_a_phone() {
    for stance in ALL {
        let (ctx, theme, _here) = phone_ctx();
        let mut state = chat_state();
        let out = settled(&ctx, &theme, &mut state, &stance);
        if phone::typing_on_short_screen(&ctx, &theme, state.shell.active_page) {
            // Turned with the keyboard up, the conversation takes the screen: no header, no menus.
            assert!(phone::drawn(&ctx, "header").is_none(), "{}: the header is drawn while the conversation takes the short screen", stance.name);
            assert!(texts_exactly(&out, humanity_core::i18n::t("nav.more")).is_empty(), "{}: the top menu is drawn while the conversation takes the short screen", stance.name);
            continue;
        }
        let rooms = control(&ctx, "rooms", &stance);
        let title = control(&ctx, "title", &stance);
        let menu = control(&ctx, "room_menu", &stance);
        let header = control(&ctx, "header", &stance);
        let row = theme.touch_target + 2.0 * theme.spacing_xs + 2.0;
        assert!(header.height() <= row, "{}: the header {header:?} is taller than one row of {row}", stance.name);
        for (what, r) in [("the Rooms arrow", rooms), ("the title", title), ("the menu", menu)] {
            assert!(header.expand(0.5).contains_rect(r), "{}: {what} {r:?} is not inside the header {header:?}", stance.name);
        }
        assert!(rooms.right() <= title.left() + 0.5 && title.right() <= menu.left() + 0.5, "{}: the arrow {rooms:?}, the title {title:?} and the menu {menu:?} are not side by side", stance.name);
        let name = text_containing(&out, "# general").unwrap_or_else(|| panic!("{}: the room's name is not painted", stance.name));
        assert!(title.expand(0.5).contains_rect(name), "{}: the room's name {name:?} runs out of its place {title:?}", stance.name);
        assert!(texts_exactly(&out, crate::gui::pages::server_strip::switch_label()).is_empty(), "{}: the server strip's Switch is drawn on the phone's Chat", stance.name);
        assert!(texts_exactly(&out, humanity_core::i18n::t("chat.phone.rooms")).is_empty(), "{}: a separate Rooms button row is drawn", stance.name);
    }
}

/// ONE MORE: on a phone the top menu shows at most one More (the primary row's); the secondary row shows
/// its tabs from its left edge and scrolls sideways for any that do not fit.
///
/// Seen red 2026-11-27: "portrait: 2 More buttons are drawn" (one in each row, as the operator's
/// screenshots showed). Since 2026-11-30 a phone shows the one-row bar by default (pages/menu/bar.rs);
/// the two rows are a choice there, and this holds them when chosen. The Chat row's tabs are read
/// from data/gui/navigation.json: seen red 2026-12-11 with them written here, "portrait: the
/// secondary row lost Files", after Files moved to the Stuff row (0014f113d).
#[test]
fn one_more_on_a_phone() {
    for stance in ALL.into_iter().filter(|s| !s.keyboard) {
        let (ctx, theme, _here) = phone_ctx();
        let mut state = chat_state();
        state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Rows);
        let out = settled(&ctx, &theme, &mut state, &stance);
        let mores = texts_exactly(&out, humanity_core::i18n::t("nav.more")).len();
        assert!(mores <= 1, "{}: {mores} More buttons are drawn", stance.name);
        // The Chat category's own tabs are all reachable in its row, whichever the menu file lists.
        let menu = crate::gui::navigation::menu();
        let chat = menu.desktop.iter().find(|c| c.button.page == crate::gui::GuiPage::Chat).expect("the menu has a Chat category");
        assert!(!chat.items.is_empty(), "the menu's Chat category has no tabs to check");
        for item in &chat.items {
            let page = humanity_core::i18n::t_dyn(&item.label);
            assert!(!texts_exactly(&out, page).is_empty() || text_containing(&out, page).is_some(), "{}: the secondary row lost {page}", stance.name);
        }
    }
}

/// AT MOST A FIFTH ABOVE THE MESSAGES: on the operator's phone held upright with the keyboard down,
/// the rows above the message list (the two menu rows and the room's header) take at most a fifth
/// of the 843 points the bars leave, and the input bar under it at most a tenth.
///
/// Seen red 2026-11-27 before the change: "portrait: the rows above the messages take 257.0 of
/// 843.0 points" (more than the plan's table counted), the input bar 166.0.
#[test]
fn the_rows_above_the_messages_take_at_most_a_fifth() {
    let (ctx, theme, _here) = phone_ctx();
    let mut state = chat_state();
    let _ = settled(&ctx, &theme, &mut state, &PORTRAIT);
    let m = measure(&ctx);
    let above = m.list.top() - m.visible.top();
    let bar = m.bar.height();
    eprintln!("portrait: above the messages {above:.1}, the input bar {bar:.1}, the list {:.1}, visible {:.1}", m.list.height(), m.visible.height());
    assert!(above <= m.visible.height() / 5.0 + 0.5, "portrait: the rows above the messages take {above:.1} of {:.1} points", m.visible.height());
    assert!(bar <= m.visible.height() / 10.0 + 0.5, "portrait: the input bar takes {bar:.1} of {:.1} points", m.visible.height());
}

/// THE MESSAGES KEEP THEIR ROOM in every stance: at least four lines of messages show above the
/// box, with the keyboard up (the plan's rule) and with the phone turned. On a phone turned with
/// the keyboard up the screen is too short for the menus, the header, the box and four lines
/// together, so while the keyboard is up there the conversation takes the screen
/// (`phone::typing_on_short_screen`) and the menus come back when it goes down.
///
/// Seen red 2026-11-27 before the change, on its first stance: "portrait: the input bar [[0.0 553.0] -
/// [416.0 719.0]] is not inside the visible area [[0.0 24.0] - [412.0 867.0]]" (the old bar ran 4
/// points past the phone's right edge).
#[test]
fn the_messages_keep_four_lines_in_every_stance() {
    for stance in ALL {
        let (ctx, theme, _here) = phone_ctx();
        let mut state = chat_state();
        let _ = settled(&ctx, &theme, &mut state, &stance);
        let m = measure(&ctx);
        let four = 4.0 * message_line(&ctx, &theme);
        eprintln!("{}: the list {:.1} (four lines {four:.1}), above {:.1}, the bar {:.1}, visible {:.1}", stance.name, m.list.height(), m.list.top() - m.visible.top(), m.bar.height(), m.visible.height());
        assert!(m.list.height() >= four, "{}: the list is {:.1} points tall, under four lines ({four:.1})", stance.name, m.list.height());
        assert!(m.list.bottom() <= m.bar.top() + 0.5, "{}: the list {:?} runs under the input bar {:?}", stance.name, m.list, m.bar);
        assert!(m.visible.expand(0.5).contains_rect(m.bar), "{}: the input bar {:?} is not inside the visible area {:?}", stance.name, m.bar, m.visible);
    }
}

/// TYPING KEEPS THE MENUS WHERE THEY FIT (2026-11-28): with the message box focused and the keyboard
/// up, the conversation takes the screen only when the menus, the header, the box and four lines of
/// messages do not fit in what the keyboard leaves. The choice weighs what is drawn while typing:
/// on a phone the bottom strip's warning steps aside while a box is typed in (bottom_strip.rs), so
/// a warning that is not drawn must not count. Upright on a 360 x 780 phone and on his 412 x 915
/// the menus stay; turned with the keyboard up the screen is too short, and the conversation
/// takes it.
///
/// The other tests here never focus the box, so none saw this. Seen red 2026-11-28 before the
/// change: "360 x 780, keyboard up: the conversation took the screen while typing, though the
/// menus, the header, the box and four lines fit" (the choice still weighed the warning's height
/// from before the box was tapped).
#[test]
fn typing_keeps_the_menus_where_they_fit() {
    for (down, up, room) in [(SMALL, SMALL_KEYS, true), (PORTRAIT, PORTRAIT_KEYS, true), (LANDSCAPE, LANDSCAPE_KEYS, false)] {
        let (ctx, theme, _here) = phone_ctx();
        let mut state = chat_state();
        // The conversation as it stands before the box is tapped: the warning drawn at the bottom.
        let _ = settled(&ctx, &theme, &mut state, &down);
        ctx.memory_mut(|m| m.request_focus(egui::Id::unique(composer::INPUT_ID)));
        let _ = settled(&ctx, &theme, &mut state, &up);
        assert!(ctx.egui_wants_keyboard_input(), "{}: the message box has the keyboard", up.name);
        let took = phone::typing_on_short_screen(&ctx, &theme, state.shell.active_page);
        let m = measure(&ctx);
        let four = 4.0 * message_line(&ctx, &theme);
        eprintln!("{}: typing, the conversation took the screen: {took}; the list {:.1} (four lines {four:.1}), above {:.1}, the bar {:.1}, visible {:.1}", up.name, m.list.height(), m.list.top() - m.visible.top(), m.bar.height(), m.visible.height());
        if room {
            assert!(!took, "{}: the conversation took the screen while typing, though the menus, the header, the box and four lines fit", up.name);
            assert!(ctx.read_response(egui::Id::unique("nav_back")).is_some(), "{}: the top menu is not drawn while typing", up.name);
            assert!(phone::drawn(&ctx, "header").is_some(), "{}: the room's header is not drawn while typing", up.name);
        } else {
            assert!(took, "{}: the menus stayed while typing on a screen too short for them", up.name);
        }
        assert!(m.list.height() >= four, "{}: the list is {:.1} points tall while typing, under four lines ({four:.1})", up.name, m.list.height());
        assert!(m.visible.expand(0.5).contains_rect(m.bar), "{}: the input bar {:?} is not inside the visible area {:?} while typing", up.name, m.bar, m.visible);
    }
}

/// THE MESSAGE BOX SPANS THE WIDTH: on a phone the box you type in has the bar's whole width, and
/// Attach, the tools menu (search, pins, the commands' help) and Send stand in one row under it.
/// Turned with the keyboard up the screen is too short for two rows: the box and the three share
/// one row, the box taking all the width they leave (most of the bar on a screen that wide).
///
/// Seen red 2026-11-27: "portrait: the box is 120.5 of 412.0 points wide" (five buttons shared
/// its row).
#[test]
fn the_message_box_spans_the_width() {
    for stance in ALL {
        let (ctx, theme, _here) = phone_ctx();
        let mut state = chat_state();
        let _ = settled(&ctx, &theme, &mut state, &stance);
        let m = measure(&ctx);
        let boxed = ctx.read_response(egui::Id::unique(composer::INPUT_ID)).expect("the box is drawn").rect;
        let row: Vec<(&str, egui::Rect)> = ["attach", "tools", "send"].iter().map(|n| (*n, control(&ctx, *n, &stance))).collect();
        if phone::typing_on_short_screen(&ctx, &theme, state.shell.active_page) && m.bar.width() >= 600.0 {
            let tools: f32 = row.iter().map(|(_, r)| r.width()).sum();
            let least = m.bar.width() - tools - 2.0 * 16.0 - 2.0 * 8.0 - 4.0 * ctx.global_style().spacing.item_spacing.x - 2.0;
            assert!(boxed.width() >= least, "{}: the box is {:.1} of {:.1} points wide beside its tools", stance.name, boxed.width(), m.bar.width());
            for (name, r) in &row {
                assert!(r.left() >= boxed.right() - 0.5 && r.top() < boxed.bottom() && r.bottom() > boxed.top(), "{}: {name} {r:?} is not in the box's row after it {boxed:?}", stance.name);
            }
            continue;
        }
        let least = m.bar.width() - 2.0 * 16.0 - 2.0 * 12.0 - 2.0;
        assert!(boxed.width() >= least, "{}: the box is {:.1} of {:.1} points wide", stance.name, boxed.width(), m.visible.width());
        for (name, r) in &row {
            assert!(r.top() >= boxed.bottom() - 0.5, "{}: {name} {r:?} is not under the box {boxed:?}", stance.name);
            assert!(m.bar.expand(0.5).contains_rect(*r), "{}: {name} {r:?} is outside the bar {:?}", stance.name, m.bar);
        }
        let (send, tools) = (row[2].1, row[1].1);
        assert!(send.left() > tools.right(), "{}: Send {send:?} is not at the row's end", stance.name);
    }
}

/// NOTHING IS CUT OFF OR OVERLAPPING: the header's controls and the input bar's stand inside the
/// visible area and clear of each other, in every stance.
///
/// Seen red 2026-11-27 before the change: "portrait: the attach control is not drawn" (Attach shared
/// the box's row; the phone's row under the box did not exist).
#[test]
fn nothing_is_cut_off_or_overlapping() {
    for stance in ALL {
        let (ctx, theme, _here) = phone_ctx();
        let mut state = chat_state();
        let _ = settled(&ctx, &theme, &mut state, &stance);
        let visible = ctx.content_rect();
        let mut names = vec!["attach", "tools", "send"];
        if !phone::typing_on_short_screen(&ctx, &theme, state.shell.active_page) {
            names.extend(["rooms", "title", "room_menu"]);
        }
        let rects: Vec<(&str, egui::Rect)> = names.iter().map(|n| (*n, control(&ctx, *n, &stance))).collect();
        for (i, (a, ra)) in rects.iter().enumerate() {
            assert!(visible.expand(0.5).contains_rect(*ra), "{}: {a} {ra:?} is cut off by the visible area {visible:?}", stance.name);
            for (b, rb) in rects.iter().skip(i + 1) {
                assert!(!ra.shrink(0.5).intersects(rb.shrink(0.5)), "{}: {a} {ra:?} overlaps {b} {rb:?}", stance.name);
            }
        }
    }
}

/// What a desktop window of 1280 x 800 shows of the Chat page, laid out with this thread's view
/// being a phone or not: Ok when it is the desktop's (the room header's Copy link, Attach, Send in
/// the box's row, no server strip since 2026-12-19, none of the phone's controls), else what is
/// missing.
fn desktop_check(phone_view: bool) -> Result<(), String> {
    humanity_core::platform::device::set_phone_preview_here(Some(phone_view));
    let _here = PhoneHere;
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = chat_state();
    let desktop = Stance { name: "desktop", screen: egui::vec2(1280.0, 800.0), cover: Covered::default(), keyboard: false };
    let out = settled(&ctx, &theme, &mut state, &desktop);
    let need = |ok: bool, what: &str| if ok { Ok(()) } else { Err(what.to_string()) };
    need(phone::drawn(&ctx, "header").is_none(), "the desktop draws the phone's header")?;
    // The operator, 2026-12-19: "On the dedicated chat page we have two locations where it shows
    // what server is our active one. The top just under the life button that we want to get rid
    // of". The rooms list names the server; the strip's Switch is not drawn.
    need(texts_exactly(&out, crate::gui::pages::server_strip::switch_label()).is_empty(), "the desktop's Chat draws the server strip")?;
    need(!texts_exactly(&out, humanity_core::i18n::t("chat.copy_link")).is_empty(), "the desktop lost the room header's Copy link")?;
    need(!texts_exactly(&out, humanity_core::i18n::t("chat.attach")).is_empty(), "the desktop lost Attach")?;
    let boxed = ctx.read_response(egui::Id::unique(composer::INPUT_ID)).ok_or_else(|| "the box is not drawn".to_string())?.rect;
    let send = texts_exactly(&out, humanity_core::i18n::t("chat.send"));
    need(send.iter().any(|s| (s.center().y - boxed.center().y).abs() < boxed.height()), "the desktop's Send left the box's row")
}

/// THE DESKTOP DOES NOT CHANGE: on a desktop window the room's own header with Copy link and the
/// input bar's buttons beside the box are drawn as before, and none of the phone's controls (nor,
/// since 2026-12-19, the server strip: seen red that day with Chat still among the strip's pages,
/// "the desktop's Chat draws the server strip"). The rest passed before the phone layout too (it guards what must
/// stay); that it can fail is the next test.
#[test]
fn the_desktop_layout_does_not_change() {
    if let Err(what) = desktop_check(false) {
        panic!("{what}");
    }
}

/// The desktop check fails when the phone's layout is drawn in the same window, so it is not a
/// check that cannot fail: the window drawn with the phone's view gets the phone's header and
/// folds the room header's Copy link into its menu.
#[test]
fn the_desktop_check_fails_on_the_phone_layout() {
    let got = desktop_check(true);
    assert!(got.is_err(), "the desktop check passed with the phone's layout drawn");
}

/// A CALL FROM THE PHONE'S CONVERSATION (2026-12-01): with a direct message open, the header's
/// menu holds Call, and a tap on it rings that person through the call gate (the ringing bar's
/// `call_outgoing`). The operator's phone test of v0.1581.0 found no way to start a call on a
/// phone: the only Call was on the person card, reached through People.
///
/// Seen red 2026-12-01 before the menu held it: "the direct message's menu has no Call".
#[test]
fn a_direct_message_menu_calls_the_person() {
    let (ctx, theme, _here) = phone_ctx();
    let mut state = chat_state();
    state.chat.chat_dms.push(crate::gui::ChatDm { user_name: "Ann".into(), user_key: "kAnn".into(), last_message: String::new(), timestamp: String::new(), unread: false });
    state.chat.chat_active_channel = "dm:kAnn".into();
    let _ = settled(&ctx, &theme, &mut state, &PORTRAIT);
    egui::Popup::open_id(&ctx, egui::Id::unique("chat_phone_room_menu_list"));
    let out = settled(&ctx, &theme, &mut state, &PORTRAIT);
    let call = *texts_exactly(&out, humanity_core::i18n::t("chat.phone.call")).first().expect("the direct message's menu has no Call");
    let at = call.center();
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    let _ = page_pass(&ctx, &theme, &mut state, &PORTRAIT, vec![egui::Event::PointerMoved(at), press(true)]);
    let _ = page_pass(&ctx, &theme, &mut state, &PORTRAIT, vec![press(false)]);
    assert_eq!(state.calls.call_outgoing, Some(("kAnn".to_string(), "Ann".to_string())), "a tap on Call rings Ann");
}
