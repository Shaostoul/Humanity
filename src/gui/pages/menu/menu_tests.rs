// Child of pages/menu/mod.rs (#[path]): the Menu page, the one-row bar, the breadcrumb, the
// separators, the phone's own Back and the last room kept across a restart (2026-11-30;
// docs/design/navigation-redesign.md rungs 1 to 3). Drawn headless (no GPU) at the operator's
// phone (412 x 915 points, in this thread's phone preview) and at his TV (2560 x 1440); what was
// drawn is read back from egui's last pass (`read_response`) and the frame's shapes, never from
// what the code meant to draw. Each test was seen red once; what it saw is at the test.

use super::*;
use crate::gui::theme::load_theme;

/// The phone preview for this thread while it lives (the theme's touch sizes and the phone's
/// layout), off again when dropped so the next test on the thread is a computer.
struct Preview;
impl Drop for Preview {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

const PHONE: Vec2 = egui::vec2(412.0, 915.0);
const TV: Vec2 = egui::vec2(2560.0, 1440.0);

/// A headless app: a context with the fonts and the theme (a phone's touch sizes when `phone`).
fn app(phone: bool) -> (egui::Context, Theme, Preview) {
    humanity_core::platform::device::set_phone_preview_here(Some(phone));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| {
        s.animation_time = 0.0;
        s.interaction.tooltip_delay = 1.0e6;
    });
    (ctx, theme, Preview)
}

/// One frame as the app draws a page: the top menu (bar or rows), the page.
fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    frame_at(ctx, theme, state, size, None, events)
}

/// [`frame`] at the clock time `time` (seconds), for what moves with time.
fn frame_at(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, time: Option<f64>, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)), time, events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        crate::gui::history::frame(ctx, state);
        em::draw_nav_bar(ctx, theme, state);
        crate::gui::pages::keymap::draw_help_toggle(ctx, theme, state);
        crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
    })
}

fn click(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, at: egui::Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, size, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, theme, state, size, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, size, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

fn key(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, key: egui::Key) -> egui::FullOutput {
    let m = egui::Modifiers::NONE;
    frame(ctx, theme, state, size, vec![
        egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: m },
        egui::Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: m },
    ])
}

/// Where the widget `id` was laid out last pass, if it was.
fn drawn(ctx: &egui::Context, id: Id) -> Option<Rect> {
    ctx.read_response(id).map(|r| r.rect)
}

/// Every text the frame painted, with where.
fn texts(out: &egui::FullOutput) -> Vec<(String, Rect)> {
    fn visit(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(t) => out.push((t.galley.text().to_string(), t.visual_bounding_rect())),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for c in &out.shapes {
        visit(&c.shape, &mut found);
    }
    found
}

/// A fresh state on `page`, with the history on it.
fn on(page: GuiPage) -> GuiState {
    let mut state = GuiState::default();
    state.go(page, How::Replace);
    state
}

/// EVERY PAGE'S PATH STARTS AT HOME AND ENDS AT THE PAGE, AND NAMES NO PAGE TWICE (rung 1's test:
/// "every page has a parent chain ending at Home; no page's chain loops"). And the cases the design
/// names: Home is the H alone; a category's page is H and itself; a page in a row is H, its
/// category, itself; under Home's own category there is no separate parent; Relay Control, outside
/// the rows, is H and itself. Seen red 2026-11-30 with Relay Control's words taken out of the file
/// (its `label` and `hint`): "RelayControl: the path ends at the page itself, not [\"humanity\"];
/// left: Some(Humanity), right: Some(RelayControl)".
#[test]
fn every_pages_path_starts_at_home_and_ends_at_the_page() {
    let menu = crate::gui::navigation::menu();
    let home_page = menu.desktop.iter().find(|c| c.id == menu.file.breadcrumb.home).expect("Home is a category").button.page;
    for &page in crate::gui::dispatch::ALL_PAGES {
        if matches!(page, GuiPage::None | GuiPage::Title) {
            continue;
        }
        let path = crumbs::crumbs(&menu, page, crate::gui::pages::dev_tab::FIRST_SECTION);
        let ids: Vec<&str> = path.iter().map(|c| c.button.id.as_str()).collect();
        assert_eq!(path.first().map(|c| c.role), Some(crumbs::Role::Home), "{page:?}: the path starts at Home: {ids:?}");
        assert_eq!(path.last().map(|c| c.button.page), Some(page), "{page:?}: the path ends at the page itself, not {ids:?}");
        let places: Vec<(GuiPage, Option<String>)> = path.iter().map(|c| (c.button.page, c.button.section.clone())).collect();
        assert!(places.iter().enumerate().all(|(i, p)| !places[..i].contains(p)), "{page:?}: the path names a page twice: {ids:?}");
        assert!(path.len() <= 3, "{page:?}: at most Home, a parent and the page: {ids:?}");
        if page == home_page {
            assert_eq!(path.len(), 1, "Home is the H alone");
        }
    }
    let roles = |page, section: &str| crumbs::crumbs(&menu, page, section).iter().map(|c| (c.role, c.button.id.clone())).collect::<Vec<_>>();
    use crumbs::Role::*;
    assert_eq!(roles(GuiPage::Notes, ""), vec![(Home, "humanity".into()), (Parent, "apps".into()), (Current, "notes".into())]);
    assert_eq!(roles(GuiPage::Apps, ""), vec![(Home, "humanity".into()), (Current, "apps".into())]);
    assert_eq!(roles(GuiPage::Votes, ""), vec![(Home, "humanity".into()), (Current, "votes".into())], "under Home's own category, Home is the parent");
    assert_eq!(roles(GuiPage::Dev, "performance"), vec![(Home, "humanity".into()), (Parent, "dev".into()), (Current, "performance".into())], "a Dev part is a page of the Dev row");
    assert_eq!(roles(GuiPage::RelayControl, ""), vec![(Home, "humanity".into()), (Current, "relay_control".into())]);
}

/// THE BREADCRUMB FITS BY HIDING THE PARENT, THEN CUTTING THE PAGE'S NAME; THE H STAYS (section 2,
/// item 6; the "..." itself goes before the name is cut, since the first phone snapshot showed
/// "H · ... · ...", the page's name cut to nothing). Widths: H 44, separators 12, parent 60, the page 80; the ellipsis 44. Seen red
/// 2026-11-30 with the parent's ellipsis left out (the page was cut instead): "room 200: the parent
/// becomes the ellipsis; left: [('L', 44.0), ('S', 12.0), ('L', 60.0), ('S', 12.0), ('L', 72.0)]".
#[test]
fn the_breadcrumb_fits_by_hiding_the_parent_then_cutting_the_page() {
    let fit = |room| bar::fit_for_test(&[44.0, 60.0, 80.0], Some(1), 12.0, 44.0, room);
    assert_eq!(fit(300.0), vec![('L', 44.0), ('S', 12.0), ('L', 60.0), ('S', 12.0), ('L', 80.0)], "room for all of it");
    assert_eq!(fit(200.0), vec![('L', 44.0), ('S', 12.0), ('E', 44.0), ('S', 12.0), ('L', 80.0)], "room 200: the parent becomes the ellipsis");
    assert_eq!(fit(150.0), vec![('L', 44.0), ('S', 12.0), ('L', 80.0)], "room 150: then the ellipsis goes too, before the page's name is cut");
    assert_eq!(fit(100.0), vec![('L', 44.0), ('S', 12.0), ('L', 44.0)], "room 100: then the page's name is cut");
    assert_eq!(fit(50.0).first(), Some(&('L', 44.0)), "the H always stays");
    // With no parent (H, the page) only the page is cut.
    assert_eq!(bar::fit_for_test(&[44.0, 80.0], None, 12.0, 44.0, 100.0), vec![('L', 44.0), ('S', 12.0), ('L', 44.0)]);
}

/// THE MENU IS A STEP: BACK RETURNS TO THE PAGE UNDER IT, AND A PAGE CHOSEN IN IT TAKES ITS PLACE
/// (question 3, decided: "a page (Back returns, it is in history)"). Seen red 2026-11-30 with
/// `choose` opening the page without `leave_menu`: "Back from the page chosen returns to Notes, not
/// the Menu; left: Menu, right: Notes" (as written).
#[test]
fn the_menu_is_a_step_back_returns_and_a_choice_takes_its_place() {
    let ctx = crate::gui::headless::context();
    let mut state = on(GuiPage::Notes);
    open(&ctx, &mut state, false);
    assert_eq!(state.shell.active_page, GuiPage::Menu);
    assert!(state.back(), "the Menu is in the history");
    assert_eq!(state.shell.active_page, GuiPage::Notes, "Back from the Menu returns to the page under it");
    open(&ctx, &mut state, false);
    state.escape();
    assert_eq!(state.shell.active_page, GuiPage::Notes, "Escape on the Menu returns there too (it opened From that page)");
    open(&ctx, &mut state, false);
    let menu = crate::gui::navigation::menu();
    let calendar = menu.desktop.iter().flat_map(|c| c.items.iter()).find(|b| b.page == GuiPage::Calendar).expect("Calendar").clone();
    choose(&mut state, &calendar);
    assert_eq!(state.shell.active_page, GuiPage::Calendar);
    assert!(state.back());
    assert_eq!(state.shell.active_page, GuiPage::Notes, "Back from the page chosen returns to Notes, not the Menu");
    assert!(state.forward());
    assert_eq!(state.shell.active_page, GuiPage::Calendar, "and Forward to the page chosen");
}

/// THE PHONE'S OWN BACK BUTTON closes what is open nearest first: the Menu (back to the page under
/// it; the bell's list came before it until 2026-12-18, when the notices moved into the chat), the chat's rooms list on a phone (the conversation stays), then the history's
/// Back (question 4, decided "yes"; winit hands the button to engine/frame_keys.rs as the go-back key,
/// whose test is beside it). A device must still confirm it. Seen red 2026-11-30 with the rooms list
/// left out of `phone_back`: "Back closes the rooms list and stays in Chat; left: Notes, right: Chat".
#[test]
fn the_phones_back_button_closes_the_nearest_thing_then_goes_back() {
    let ctx = crate::gui::headless::context();
    let mut state = on(GuiPage::Notes);
    state.go(GuiPage::Chat, How::Beside);
    open(&ctx, &mut state, false);
    assert!(phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Chat, "Back closes the Menu, back to the page under it");
    ctx.data_mut(|d| d.insert_temp(Id::unique("chat_phone_shows_rooms"), true));
    assert!(phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Chat, "Back closes the rooms list and stays in Chat");
    assert_eq!(ctx.data(|d| d.get_temp::<bool>(Id::unique("chat_phone_shows_rooms"))), Some(false), "the list is down");
    assert!(phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Notes, "then Back goes back");
    let mut title = GuiState::default();
    title.show_title();
    assert!(!phone_back(&ctx, &mut title), "on the title screen it does nothing");
}

/// THE PHONE'S OWN BACK BUTTON CLOSES MY CODE, THEN THE PEOPLE LIST, BEFORE IT LEAVES CHAT (BUG-449,
/// 2026-12-01: on the operator's phone Back with the People list or My code up went to the page
/// before Chat). My code is a window over the list, so it goes first; then the list (the
/// conversation stays); then the history's Back. Off Chat a list left up there is not in the way.
/// Seen red 2026-12-01 with `phone_back` as it was: "Back closes My code and stays in Chat; left:
/// Notes, right: Chat".
#[test]
fn the_phones_back_button_closes_my_code_then_the_people_list() {
    use crate::gui::pages::chat::people;
    let ctx = crate::gui::headless::context();
    let mut state = on(GuiPage::Notes);
    state.go(GuiPage::Chat, How::Beside);
    people::set_shown(&ctx, true);
    people::my_code::open(&ctx);
    assert!(phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Chat, "Back closes My code and stays in Chat");
    assert!(!people::my_code::is_open(&ctx) && people::shown(&ctx), "My code is closed, the People list still up");
    assert!(phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Chat, "Back closes the People list and stays in Chat");
    assert!(!people::shown(&ctx), "the People list is down");
    assert!(phone_back(&ctx, &mut state));
    assert_eq!(state.shell.active_page, GuiPage::Notes, "then Back goes back");
    people::set_shown(&ctx, true);
    let _ = phone_back(&ctx, &mut state);
    assert!(people::shown(&ctx), "off Chat, Back leaves the list Chat keeps alone");
}

/// THE LAST ROOM COMES BACK AFTER A RESTART, AND A ROOM THAT IS GONE FALLS BACK TO #GLOBAL (question
/// 6, decided "a small per-server saved field"). The room is noted once the server lists it, saved
/// in config.json's text, read back into a fresh app, opened before the server's list arrives, and
/// kept when the list has it; a list without it opens #global and forgets it. A conversation is
/// never kept. Seen red 2026-11-30 with config.rs not writing the field: "the restarted app opens
/// the room it had; left: \"global\", right: \"ops\"".
#[test]
fn the_last_room_comes_back_after_a_restart_and_a_gone_room_falls_back_to_global() {
    crate::config::keep_saves_off_disk();
    let room = |id: &str| crate::gui::ChatChannel { id: id.into(), name: id.into(), ..Default::default() };
    let mut state = GuiState::default();
    state.servers.server_url = "https://example.test".into();
    state.chat.connected_server_url = "https://example.test".into();
    state.chat.chat_channels = vec![room("global"), room("ops")];
    state.chat.chat_active_channel = "dm:abcd".into();
    assert!(!prefs::remember_room(&mut state), "a conversation is never kept");
    state.chat.chat_active_channel = "ops".into();
    assert!(prefs::remember_room(&mut state), "a listed room is noted");
    assert!(state.prefs.settings_dirty, "and the config is saved at the frame's end");
    let text = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).expect("the config writes");
    let saved: crate::config::AppConfig = serde_json::from_str(&text).expect("and reads");
    let restart = || {
        let mut s = GuiState::default();
        saved.apply_to_gui_state(&mut s);
        s
    };
    let mut after = restart();
    assert_eq!(after.chat.chat_active_channel, "ops", "the restarted app opens the room it had");
    after.chat.connected_server_url = "https://example.test".into();
    after.chat.chat_channels = vec![room("global"), room("ops")];
    prefs::remember_room(&mut after);
    assert_eq!(after.chat.chat_active_channel, "ops", "the server still lists it: it stays");
    let mut gone = restart();
    gone.chat.connected_server_url = "https://example.test".into();
    gone.chat.chat_channels = vec![room("global")];
    prefs::remember_room(&mut gone);
    assert_eq!(gone.chat.chat_active_channel, "global", "a room the server no longer lists opens #global");
    assert!(gone.shell.nav.last_rooms.is_empty(), "and is forgotten");
}

/// EVERY SEPARATOR DRAWS IN THE APP'S FONTS: a character the fonts lack draws as a box (the
/// icon-glyph lint's class of fault, here for a character that comes from a data file). Seen red
/// 2026-11-30 with U+2B9E put in the right bullet's place: "right_bullet: U+2B9E is not in the app's
/// fonts". The three shipped (U+00B7, U+2192, U+2023) are.
#[test]
fn every_separator_draws_in_the_apps_fonts() {
    let (ctx, theme, _p) = app(false);
    let _ = ctx.run_pass(egui::RawInput::default(), |_| {});
    let menu = crate::gui::navigation::menu();
    assert!(!menu.file.breadcrumb.separators.is_empty());
    for s in &menu.file.breadcrumb.separators {
        for c in s.text.chars() {
            let has = ctx.fonts_mut(|f| f.has_glyph(&FontId::proportional(theme.font_size_body), c));
            assert!(has, "{}: U+{:04X} is not in the app's fonts", s.id, c as u32);
        }
    }
    assert_eq!(prefs::separator_text(&menu, ""), "\u{b7}", "the default is the middle dot");
    assert_eq!(prefs::separator_text(&menu, "no_such"), "\u{b7}", "an unknown choice is the default");
}

/// THE PHONE GETS THE ONE-ROW BAR, A COMPUTER KEEPS THE TWO ROWS, AND A CHOICE HOLDS ON EITHER
/// (question 2, decided). Seen red 2026-11-30 with `menu_bar_on` ignoring the choice on a phone:
/// "a phone may choose the rows".
#[test]
fn a_phone_gets_the_bar_a_computer_the_rows_and_a_choice_holds() {
    assert!(prefs::menu_bar_on(None, true), "a phone's own is the bar");
    assert!(!prefs::menu_bar_on(None, false), "a computer's own is the two rows");
    assert!(prefs::menu_bar_on(Some(prefs::TopBar::Menu), false), "a computer may choose the bar");
    assert!(!prefs::menu_bar_on(Some(prefs::TopBar::Rows), true), "a phone may choose the rows");
}

/// THE BAR FITS THE OPERATOR'S PHONE IN ONE ROW (section 3: "At 412 x 915 the bar is one row of the
/// theme's touch_target"): Back, Forward, Menu and the breadcrumb's buttons each a finger either way,
/// nothing past the bell's corner, the bell at the right edge and no "?", and the rows' height one
/// row (the second row's 44 points back to the page). On Notes (H, Apps, Notes) and on the longest
/// path name, Server settings. Seen red 2026-11-30 with the breadcrumb given the whole width (the
/// bell's corner not kept): "Notes: `nav_crumb_parent` ends before the bell: [[298.4 0.0] - [372.2
/// 44.0]], the bell [[360.0 0.0] - [404.0 44.0]]".
#[test]
fn the_bar_fits_a_phone_in_one_row() {
    let (ctx, mut theme, _p) = app(true);
    let finger = theme.touch_target;
    for page in [GuiPage::Notes, GuiPage::ServerSettings, GuiPage::Humanity] {
        let mut state = on(page);
        state.go(GuiPage::Apps, How::Beside);
        state.go(page, How::Beside); // Back has somewhere to go, so it is a button
        for _ in 0..3 {
            frame(&ctx, &mut theme, &mut state, PHONE, Vec::new());
        }
        let bell = em::corner_rect(&ctx, &theme, em::chat_slot(true));
        for id in ["nav_back", "nav_menu_button", "nav_crumb_home", "nav_crumb_parent", "nav_crumb_more"] {
            let Some(r) = drawn(&ctx, Id::unique(id)) else { continue };
            assert!(r.width() >= finger - 0.5 && r.height() >= finger - 0.5, "{page:?}: `{id}` is a finger either way: {r:?}");
            assert!(r.right() <= bell.left(), "{page:?}: `{id}` ends before the bell: {r:?}, the bell {bell:?}");
        }
        assert!(drawn(&ctx, Id::unique("nav_menu_button")).is_some(), "{page:?}: the Menu button is drawn");
        assert!(drawn(&ctx, Id::unique("help_toggle_button")).is_none(), "{page:?}: no help button with the bar");
        if let Some(cur) = drawn(&ctx, Id::unique("nav_crumb_current")) {
            assert!(cur.right() <= bell.left() + 0.5, "{page:?}: the page's name ends before the bell: {cur:?}");
        }
        let one_row = em::primary_height(&ctx, &theme) + theme.nav_separator_height;
        assert_eq!(em::rows_height(&ctx, &theme), one_row, "{page:?}: one row");
        assert!(bell.right() >= PHONE.x - 12.0, "the bell is at the right edge");
    }
}

/// ON A COMPUTER THE BAR (CHOSEN) SHOWS THE WHOLE PATH: on the TV's 2560 points nothing is hidden.
/// Seen red 2026-11-30 with the breadcrumb given a twentieth of its room: "`Apps` is in the bar:
/// [\"Menu\", \"H\", \"Home\", \"·\", \"…\", \"·\", \"Notes\"]" (which also showed the H drawing
/// its word beside it: the H is its icon alone since).
#[test]
fn the_bar_on_a_computer_shows_the_whole_path() {
    let (ctx, mut theme, _p) = app(false);
    let mut state = on(GuiPage::Notes);
    state.shell.nav.top_bar = Some(prefs::TopBar::Menu);
    let mut out = frame(&ctx, &mut theme, &mut state, TV, Vec::new());
    for _ in 0..2 {
        out = frame(&ctx, &mut theme, &mut state, TV, Vec::new());
    }
    let top = em::primary_height(&ctx, &theme);
    let bar: Vec<String> = texts(&out).into_iter().filter(|(_, r)| r.center().y < top).map(|(s, _)| s).collect();
    for want in [t("nav.menu"), t("nav.apps"), t("nav.notes"), "\u{b7}"] {
        assert!(bar.iter().any(|s| s == want), "`{want}` is in the bar: {bar:?}");
    }
    assert!(drawn(&ctx, Id::unique("nav_crumb_more")).is_none(), "nothing is hidden on the TV");
}

/// THE MENU PAGE LISTS EVERY PAGE OF THE ROWS, NOTHING COLLAPSED, AND A TAP ON A ROW OPENS ITS PAGE
/// (section 4). Every row is the whole width, a finger tall at least, and named for screen readers;
/// the page under the Menu is marked. Seen red 2026-11-30 with the categories' own pages left out of
/// their chapters: "the row for `humanity` is drawn".
#[test]
fn the_menu_page_lists_every_page_and_a_tap_opens_it() {
    let (ctx, mut theme, _p) = app(true);
    let mut state = on(GuiPage::Notes);
    open(&ctx, &mut state, false);
    for _ in 0..3 {
        frame(&ctx, &mut theme, &mut state, PHONE, Vec::new());
    }
    let menu = crate::gui::navigation::menu();
    let finger = theme.touch_target;
    for cat in &menu.desktop {
        for b in std::iter::once(&cat.button).chain(cat.items.iter()) {
            let r = drawn(&ctx, Id::unique(("menu_page_row", b.id.as_str()))).unwrap_or_else(|| panic!("the row for `{}` is drawn", b.id));
            assert!(r.height() >= finger - 0.5, "`{}`'s row is a finger tall: {r:?}", b.id);
            assert!(r.width() >= PHONE.x - 40.0, "`{}`'s row takes the width: {r:?}", b.id);
        }
    }
    for ch in &menu.file.menu.chapters_after {
        let _ = ch; // the chapters after are drawn below the pages; their radios are tested by the a11y walk
    }
    // The first row is on screen: tap it. It is the first category of data/gui/navigation.json
    // (Life since 2026-12-11, when the order became Life, Stuff, Chat, Humanity...), read from the
    // data so a new order does not need this test edited.
    let first = &menu.desktop[0].button;
    let want = first.page;
    let row = drawn(&ctx, Id::unique(("menu_page_row", first.id.as_str()))).expect("the first row");
    click(&ctx, &mut theme, &mut state, PHONE, row.center());
    assert_eq!(state.shell.active_page, want, "a tap on a row opens its page");
    assert!(state.back());
    assert_eq!(state.shell.active_page, GuiPage::Notes, "and Back returns to the page the Menu covered");
}

/// OPENED FROM THE KEYBOARD, THE MENU TAKES THE KEYBOARD, AND GIVES IT BACK TO THE MENU BUTTON
/// (section 3, Focus). Seen red 2026-11-30 with the Menu button not asking for it back: "the keyboard
/// is back on the Menu button; left: None, right: Some(F17D)".
#[test]
fn the_menu_takes_the_keyboard_and_gives_it_back() {
    let (ctx, mut theme, _p) = app(false);
    let mut state = on(GuiPage::Notes);
    state.shell.nav.top_bar = Some(prefs::TopBar::Menu);
    let size = egui::vec2(1600.0, 1000.0);
    for _ in 0..2 {
        frame(&ctx, &mut theme, &mut state, size, Vec::new());
    }
    let button = Id::unique(bar::MENU_BUTTON_ID);
    ctx.memory_mut(|m| m.request_focus(button));
    frame(&ctx, &mut theme, &mut state, size, Vec::new());
    key(&ctx, &mut theme, &mut state, size, egui::Key::Enter);
    assert_eq!(state.shell.active_page, GuiPage::Menu, "Enter on the Menu button opens the Menu");
    frame(&ctx, &mut theme, &mut state, size, Vec::new());
    frame(&ctx, &mut theme, &mut state, size, Vec::new());
    let first = crate::gui::navigation::menu().desktop[0].button.id.clone();
    assert_eq!(ctx.memory(|m| m.focused()), Some(Id::unique(("menu_page_row", first.as_str()))), "the keyboard is on the Menu's first row");
    assert!(state.back());
    frame(&ctx, &mut theme, &mut state, size, Vec::new());
    frame(&ctx, &mut theme, &mut state, size, Vec::new());
    assert_eq!(ctx.memory(|m| m.focused()), Some(button), "the keyboard is back on the Menu button");
}

/// A FLICK KEEPS THE MENU SCROLLING, AND IT SLOWS TO A STOP (2026-12-01: on the operator's phone the
/// Menu followed the finger 1:1 and stopped dead on release, widgets/fling.rs). A finger drags the
/// list up at 20 frames a second (a phone draws only on change, engine/redraw.rs, and may draw that
/// few) and lifts while moving at 1,200 points a second: the list follows it 1:1, keeps going after
/// the release, each frame less than the one before, and stops; a new touch stops a fling at once.
/// With Reduce motion on it stops where the finger let go. Measured on where Humanity's row was laid
/// out, never on what the code meant to do.
///
/// Seen red 2026-12-01 with the Menu's list on egui's own ScrollArea: "the list follows the finger
/// 1:1: 180 points for 240 (reduce motion false)" (egui's drag began a frame after the finger moved;
/// its kinetic scrolling, which needs three positions in the finger's last 0.1 s, comes after that
/// check). A first red run with mouse events alone and the row read one frame late printed 120.
#[test]
fn a_flick_keeps_the_menu_scrolling_then_it_slows_to_a_stop() {
    // Where the row was laid out in the pass just run: egui's `prev_pass` once a run ends (`drawn`,
    // `read_response`, looks in `this_pass` first, which then still holds the pass before, one frame
    // late: 2026-12-01, it read 180 of a 240-point drag that had moved the list 240).
    fn tick(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, t: &mut f64, events: Vec<egui::Event>) -> f32 {
        *t += 0.05;
        frame_at(ctx, theme, state, PHONE, Some(*t), events);
        let row = Id::unique(("menu_page_row", "humanity"));
        ctx.viewport(|v| v.prev_pass.widgets.get(row).map(|w| w.rect)).expect("Humanity's row").top()
    }
    let at = |y: f32| egui::pos2(200.0, y);
    // A finger, as egui-winit hands one over on a phone: the touch itself, then the pointer events
    // it stands for (so egui knows the screen is touched: its labels then leave a drag to the list).
    let touch = |y: f32, phase: egui::TouchPhase| egui::Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId(0), phase, pos: at(y), force: None };
    let button = |y: f32, pressed: bool| egui::Event::PointerButton { pos: at(y), button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    let down = |y: f32| vec![touch(y, egui::TouchPhase::Start), egui::Event::PointerMoved(at(y)), button(y, true)];
    let moved = |y: f32| vec![touch(y, egui::TouchPhase::Move), egui::Event::PointerMoved(at(y))];
    // Press at 700, drag up 60 points a frame to 460, then lift at 400 (the last move and the lift
    // in one frame, as a phone hands them over): the row's height before the lift and at it.
    let flick = |ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, t: &mut f64| -> (f32, f32) {
        let start = tick(ctx, theme, state, t, vec![]);
        tick(ctx, theme, state, t, down(700.0));
        let mut held = start;
        for y in [640.0, 580.0, 520.0, 460.0] {
            held = tick(ctx, theme, state, t, moved(y));
        }
        let mut lift = moved(400.0);
        lift.extend([touch(400.0, egui::TouchPhase::End), button(400.0, false), egui::Event::PointerGone]);
        let lifted = tick(ctx, theme, state, t, lift);
        (start - held, lifted)
    };
    for reduce in [false, true] {
        let (ctx, mut theme, _p) = app(true);
        let mut state = on(GuiPage::Notes);
        state.prefs.settings.reduce_motion = reduce;
        open(&ctx, &mut state, false);
        let mut t = 0.0;
        for _ in 0..3 {
            tick(&ctx, &mut theme, &mut state, &mut t, vec![]);
        }
        let (dragged, lifted) = flick(&ctx, &mut theme, &mut state, &mut t);
        assert!((dragged - 240.0).abs() < 2.0, "the list follows the finger 1:1: {dragged} points for 240 (reduce motion {reduce})");
        let mut ys = vec![lifted];
        for _ in 0..40 {
            ys.push(tick(&ctx, &mut theme, &mut state, &mut t, vec![]));
        }
        if reduce {
            assert!(ys.iter().all(|y| (y - lifted).abs() < 0.5), "with Reduce motion the list stops where the finger let go: {ys:?}");
            continue;
        }
        let half_second = lifted - ys[10];
        assert!(half_second > 150.0, "the list keeps going after the finger lifts: {half_second} points in half a second");
        let steps: Vec<f32> = ys.windows(2).map(|w| w[0] - w[1]).collect();
        assert!(steps.windows(2).all(|w| w[1] <= w[0] + 0.5), "each frame it moves less than the one before: {steps:?}");
        assert!(steps[steps.len() - 3..].iter().all(|s| s.abs() < 0.01), "and it stops within two seconds: {steps:?}");
        // A second flick, then a finger down two frames later: the list stops under it.
        let _ = flick(&ctx, &mut theme, &mut state, &mut t);
        tick(&ctx, &mut theme, &mut state, &mut t, vec![]);
        let touched = tick(&ctx, &mut theme, &mut state, &mut t, down(600.0));
        let held: Vec<f32> = (0..3).map(|_| tick(&ctx, &mut theme, &mut state, &mut t, vec![])).collect();
        assert!(held.iter().all(|y| (y - touched).abs() < 0.5), "a new touch stops a fling: {touched} then {held:?}");
    }
}

// ── 13.21: a phone shows the corners partly (the operator, 2026-12-19) ──────────────────────────

/// One frame as the app draws it on a phone: the bar, then the tint (engine/frame_ui_run.rs's order),
/// then the page.
fn frame_tinted(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        crate::gui::history::frame(ctx, state);
        em::draw_nav_bar(ctx, theme, state);
        corners::tint(ctx, theme, state);
        crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
    })
}

/// Every shape the frame painted, its nested lists opened.
fn all_shapes(out: &egui::FullOutput) -> Vec<egui::Shape> {
    fn open(s: &egui::Shape, into: &mut Vec<egui::Shape>) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|s| open(s, into)),
            other => into.push(other.clone()),
        }
    }
    let mut found = Vec::new();
    for c in &out.shapes {
        open(&c.shape, &mut found);
    }
    found
}

/// How strong a mesh is at `p` (its alpha there, 0 to 1), or None where no part of it lies.
fn strength(m: &egui::Mesh, p: egui::Pos2) -> Option<f32> {
    let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
    for tri in m.indices.chunks_exact(3) {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| m.vertices[i as usize]);
        let area = cross(b.pos - a.pos, c.pos - a.pos);
        if area.abs() < 1e-4 {
            continue;
        }
        let wb = cross(p - a.pos, c.pos - a.pos) / area;
        let wc = cross(b.pos - a.pos, p - a.pos) / area;
        let wa = 1.0 - wb - wc;
        if wa >= -1e-4 && wb >= -1e-4 && wc >= -1e-4 {
            return Some((wa * a.color.a() as f32 + wb * b.color.a() as f32 + wc * c.color.a() as f32) / 255.0);
        }
    }
    None
}

/// The realm button for the realm in `corner`, where it was laid out last pass.
fn realm_button(ctx: &egui::Context, menu: &crate::gui::navigation::Menu, corner: crate::gui::navigation::Corner) -> (String, Rect) {
    let r = menu.realms.iter().find(|r| r.corner == corner).expect("a realm in every corner");
    let rect = drawn(ctx, Id::unique(("menu_realm_button", r.id.as_str()))).unwrap_or_else(|| panic!("{}'s button is drawn", r.id));
    (r.id.clone(), rect)
}

/// ON A PHONE THE CORNERS CHOSEN OPEN THE MENU ON THE FOUR REALMS, IN THE CORNERS' ORDER (13.21, the
/// operator, 2026-12-19: "Let's commit to the coloring on pages, even when using the mobile menu so
/// the four corners is at least partly on the web"). Over Notes the Menu keeps its header and opens on
/// Life, Notes' realm: four buttons two by two, Life top left, System top right, Play bottom left,
/// Society bottom right, each a finger tall and about half the width; Life's pages listed under them
/// and Play's not. A tap on Play's lists Play in place, the Menu still open; a tap on a row opens its
/// page and Back returns to Notes. With nothing chosen (a phone's own bar) no buttons, every category.
/// And the top bar's choices on a phone offer the corners, marked once chosen. Seen red 2026-12-19
/// with `realm_grid` left uncalled: "life's button is drawn".
#[test]
fn a_phone_with_the_corners_opens_the_menu_on_the_four_realms() {
    use crate::gui::navigation::Corner;
    let (ctx, mut theme, _p) = app(true);
    let menu = crate::gui::navigation::menu();
    let finger = theme.touch_target;
    let mut state = on(GuiPage::Notes);
    state.shell.nav.top_bar = Some(prefs::TopBar::Corners);
    frame(&ctx, &mut theme, &mut state, PHONE, Vec::new());
    open(&ctx, &mut state, false);
    for _ in 0..3 {
        frame(&ctx, &mut theme, &mut state, PHONE, Vec::new());
    }
    assert_eq!(state.shell.nav.realm.as_deref(), Some("life"), "the Menu opens on the realm of the page under it");
    assert!(drawn(&ctx, Id::unique("menu_page_back")).is_some(), "a phone's Menu keeps its header and its Back");
    let (tl, tr, bl, br) = (realm_button(&ctx, &menu, Corner::TopLeft), realm_button(&ctx, &menu, Corner::TopRight), realm_button(&ctx, &menu, Corner::BottomLeft), realm_button(&ctx, &menu, Corner::BottomRight));
    assert_eq!([tl.0.as_str(), tr.0.as_str(), bl.0.as_str(), br.0.as_str()], ["life", "system", "play", "society"], "the operator's realms in their corners");
    for (id, r) in [&tl, &tr, &bl, &br] {
        assert!(r.height() >= finger - 0.5, "{id}'s button is a finger tall: {r:?}");
        assert!(r.width() >= (PHONE.x - 40.0) / 2.0 - 8.0, "{id}'s button takes about half the width: {r:?}");
    }
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    assert!(near(tl.1.top(), tr.1.top()) && tl.1.right() < tr.1.left(), "Life and System side by side on the first row: {:?} {:?}", tl.1, tr.1);
    assert!(near(bl.1.top(), br.1.top()) && bl.1.right() < br.1.left(), "Play and Society side by side on the second: {:?} {:?}", bl.1, br.1);
    assert!(bl.1.top() > tl.1.bottom() && near(bl.1.left(), tl.1.left()) && near(br.1.left(), tr.1.left()), "Play under Life, Society under System");
    let row = |id: &str| drawn(&ctx, Id::unique(("menu_page_row", id)));
    // Notes is folded into Planner (13.23): the Menu lists that one, and Planner's strip lists Notes.
    assert!(row("tasks").is_some_and(|r| r.top() > bl.1.bottom()), "Life's pages are listed under the buttons");
    assert!(row("notes").is_none(), "a page folded into another has no row of its own");
    assert!(row("your_home").is_none(), "Play's pages are not, with Life listed");
    click(&ctx, &mut theme, &mut state, PHONE, bl.1.center());
    for _ in 0..2 {
        frame(&ctx, &mut theme, &mut state, PHONE, Vec::new());
    }
    assert_eq!((state.shell.active_page, state.shell.nav.realm.as_deref()), (GuiPage::Menu, Some("play")), "a tap on Play lists Play in place");
    assert!(row("tasks").is_none(), "Life's pages are gone with Play listed");
    // Play's first row as the Menu lists it (its groups and pages A to Z, corners.rs `sorted`), read
    // from the data so a new page or group needs no edit here: with Colony added on
    // 2026-12-20, Your home became the last of Play's rows, under a phone's fold, and a tap on it
    // missed (seen red that day: "a tap on a row opens its page; left: Menu, right: YourHome").
    let play = menu.realms.iter().find(|r| r.id == "play").expect("a Play realm");
    let first = super::corners::sorted(play)[0].1[0];
    let at = row(first.id.as_str()).expect("Play's pages are listed");
    click(&ctx, &mut theme, &mut state, PHONE, at.center());
    assert_eq!(state.shell.active_page, first.page, "a tap on a row opens its page");
    assert!(state.back());
    assert_eq!(state.shell.active_page, GuiPage::Notes, "and Back returns to the page the Menu covered");
    // The top bar's choices on a phone: the corners offered, and marked.
    assert!(prefs::realms_on(state.shell.nav.top_bar) && !prefs::corners_on(state.shell.nav.top_bar, true), "a phone draws the bar with the realms");
    // A phone's own bar: no buttons, every category.
    let mut plain = on(GuiPage::Notes);
    frame(&ctx, &mut theme, &mut plain, PHONE, Vec::new());
    open(&ctx, &mut plain, false);
    for _ in 0..3 {
        frame(&ctx, &mut theme, &mut plain, PHONE, Vec::new());
    }
    assert!(plain.shell.nav.realm.is_none(), "a phone's own bar opens every page");
    assert!(drawn(&ctx, Id::unique(("menu_realm_button", "life"))).is_none(), "and no realm buttons");
}

/// WITH LARGE LETTERS THE FOUR REALMS STAND ONE BELOW THE OTHER (2027-01-01; the website cut them to "G..." and "S...", here
/// the words ran out of their buttons): on a phone at twice the size each word is inside its own button, and on one at the
/// plain size they stay two by two.
///
/// Seen red 2027-01-01 with two buttons beside each other at every size: System ran out of its button.
#[test]
fn the_realms_names_fit_their_buttons_at_twice_the_size() {
    use crate::gui::navigation::Corner;
    let menu = crate::gui::navigation::menu();
    for (size, abreast) in [(PHONE, true), (PHONE / 2.0, false)] {
        let (ctx, mut theme, _p) = app(true);
        let mut state = on(GuiPage::Notes);
        state.shell.nav.top_bar = Some(prefs::TopBar::Corners);
        frame(&ctx, &mut theme, &mut state, size, Vec::new());
        open(&ctx, &mut state, false);
        let mut out = frame(&ctx, &mut theme, &mut state, size, Vec::new());
        for _ in 0..2 {
            out = frame(&ctx, &mut theme, &mut state, size, Vec::new());
        }
        let said = texts(&out);
        let buttons = [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight].map(|c| realm_button(&ctx, &menu, c));
        for (id, button) in &buttons {
            let name = t_dyn(&menu.realms[menu.realm_index(id).expect("the realm")].label);
            assert!(said.iter().any(|(w, at)| w == name && button.expand(0.5).contains_rect(*at)), "{name} is inside its button {button:?} at {size:?}");
        }
        assert_eq!(buttons[0].1.top() == buttons[1].1.top(), abreast, "two by two at {size:?}");
    }
}

/// ON A PHONE THE CORNERS CHOSEN COLOUR EVERY PAGE BY ITS REALM (13.21): on Notes one tint in Life's
/// colour from the bar's foot to the screen's other three edges (none on the bar itself), at the
/// theme's strength at the left edge and just under the bar, nothing in the middle; the line under the bar in Life's
/// colour. On Chat, Society's. With a phone's own bar neither. Seen red 2026-12-19 with
/// `phone_vignette` returning at once: "Notes: one tint, from the bar's foot to the screen's edges", left: 0, right: 1.
#[test]
fn a_phone_with_the_corners_colours_every_page_by_its_realm() {
    let (ctx, mut theme, _p) = app(true);
    let menu = crate::gui::navigation::menu();
    let full = theme.realm_area_alpha;
    for (page, realm) in [(GuiPage::Notes, "life"), (GuiPage::Chat, "society")] {
        let mut state = on(page);
        state.shell.nav.top_bar = Some(prefs::TopBar::Corners);
        let mut out = frame_tinted(&ctx, &mut theme, &mut state, PHONE, Vec::new());
        for _ in 0..2 {
            out = frame_tinted(&ctx, &mut theme, &mut state, PHONE, Vec::new());
        }
        let colour = corners::colour(&theme, &menu.realms[menu.realm_index(realm).expect("the realm")]);
        let shapes = all_shapes(&out);
        // The tint keeps off the bar: it spans the screen's width from the bar's foot to the bottom.
        let foot = em::rows_height(&ctx, &theme);
        let tints: Vec<&egui::Mesh> = shapes
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Mesh(m) if !m.vertices.is_empty() && (m.calc_bounds().min - egui::pos2(0.0, foot)).length() < 0.01 && (m.calc_bounds().max - PHONE.to_pos2()).length() < 0.01 => Some(&**m),
                _ => None,
            })
            .collect();
        assert_eq!(tints.len(), 1, "{page:?}: one tint, from the bar's foot to the screen's edges");
        let m = tints[0];
        assert!(m.vertices.iter().any(|v| v.color == colour.gamma_multiply(full)), "{page:?}: {realm}'s colour at full strength at the edges");
        let at = |p: egui::Pos2| strength(m, p);
        assert!(at(egui::pos2(1.0, PHONE.y / 2.0)).is_some_and(|g| (g - full).abs() < 0.012), "{page:?}: full at the left edge: {:?}", at(egui::pos2(1.0, PHONE.y / 2.0)));
        assert!(at(egui::pos2(PHONE.x / 2.0, foot + 0.5)).is_some_and(|g| (g - full).abs() < 0.012), "{page:?}: full just under the bar: {:?}", at(egui::pos2(PHONE.x / 2.0, foot + 0.5)));
        assert!(at(egui::pos2(PHONE.x / 2.0, foot / 2.0)).is_none(), "{page:?}: nothing on the bar");
        assert!(at(egui::pos2(PHONE.x / 2.0, PHONE.y / 2.0)).is_none_or(|g| g == 0.0), "{page:?}: clear in the middle");
        let top = em::primary_height(&ctx, &theme);
        let line = shapes.iter().any(|s| matches!(s, egui::Shape::Rect(r) if (r.rect.top() - top).abs() < 0.5 && r.rect.width() >= PHONE.x - 1.0 && r.fill == colour));
        assert!(line, "{page:?}: the line under the bar in {realm}'s colour");
    }
    let mut plain = on(GuiPage::Notes);
    let mut out = frame_tinted(&ctx, &mut theme, &mut plain, PHONE, Vec::new());
    for _ in 0..2 {
        out = frame_tinted(&ctx, &mut theme, &mut plain, PHONE, Vec::new());
    }
    let life = theme.realm_life().middle;
    let tinted = all_shapes(&out).iter().any(|s| matches!(s, egui::Shape::Mesh(m) if m.vertices.iter().any(|v| v.color == life.gamma_multiply(full))));
    assert!(!tinted, "a phone's own bar: no tint");
}
