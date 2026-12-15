// Child of pages/menu/corners.rs (#[path]): the four corners (docs/design/navigation-redesign.md
// 13.8, rung 1, 2026-12-14). The realms as data (every page in one realm's group, each realm in a
// corner of its own), the corners drawn headless at the operator's TV (2560 x 1440) and read back
// from egui's last pass, what a click on one opens, the bell's new place, the windows that stand on
// the bottom bar, the slanted corners' click area, the ink on each colour, and the frame cost. Each
// test was seen red once on 2026-12-14 (the first by an edit of the data file, the slanted corners'
// by a real fault, the rest by one breakage each in one build); what it saw is at the test.

use super::*;
use crate::gui::navigation::{parse, FILE};
use crate::gui::theme::load_theme;

const TV: Vec2 = egui::vec2(2560.0, 1440.0);

/// The phone preview off again when dropped, so the next test on the thread is a computer.
struct Preview;
impl Drop for Preview {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

/// A headless computer: a context with the fonts and the theme.
fn app() -> (egui::Context, Theme, Preview) {
    humanity_core::platform::device::set_phone_preview_here(Some(false));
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

/// A fresh state on `page` with the four corners chosen.
fn on(page: GuiPage) -> GuiState {
    let mut state = GuiState::default();
    state.go(page, How::Replace);
    state.nav.top_bar = Some(prefs::TopBar::Corners);
    state
}

/// One frame as the app draws a page: the top menu (the corners with it), the page.
fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        crate::gui::history::frame(ctx, state);
        em::draw_nav_bar(ctx, theme, state);
        crate::gui::dispatch::draw_tool_page(ctx, state.active_page, theme, state);
    })
}

fn settle(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) -> egui::FullOutput {
    let mut out = frame(ctx, theme, state, Vec::new());
    for _ in 0..2 {
        out = frame(ctx, theme, state, Vec::new());
    }
    out
}

fn click(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, at: Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// Where the widget `id` was laid out last pass, if it was.
fn drawn(ctx: &egui::Context, id: Id) -> Option<Rect> {
    ctx.read_response(id).map(|r| r.rect)
}

/// A corner's keyboard stop (its first click part).
fn corner_id(realm: &str) -> Id {
    Id::unique(("nav_corner_part", realm, 0_usize))
}

/// The shipped file's text.
fn shipped_text() -> String {
    std::fs::read_to_string(std::path::Path::new("data").join(FILE)).expect("data/gui/navigation.json is there")
}

/// THE FOUR REALMS ARE THE OPERATOR'S, EACH IN ITS OWN CORNER IN ITS OWN COLOUR, AND EVERY PAGE OF THE
/// APP SITS IN ONE OF THEM (13.7). Life top left (red), System top right (grey), Play bottom left
/// (blue), Society bottom right (cyan), in that order (the order screen readers meet them); every
/// desktop page but the world, the title screen and the Menu itself has a realm, and the places 13.7
/// gives are kept (a Dev part is System's, an unlisted Dev part the Dev page's). Seen red 2026-12-14
/// with `wallet` moved from Life's Belongings to Society's Talk in the data file: "Wallet is Life's
/// (13.7)", left: Some("society"), right: Some("life").
#[test]
fn every_page_sits_in_one_realm_and_each_realm_in_its_corner() {
    let menu = crate::gui::navigation::menu();
    let got: Vec<(&str, Corner, &str)> = menu.realms.iter().map(|r| (r.id.as_str(), r.corner, r.colour.as_str())).collect();
    assert_eq!(
        got,
        [
            ("life", Corner::TopLeft, "realm_life"),
            ("system", Corner::TopRight, "realm_system"),
            ("play", Corner::BottomLeft, "realm_play"),
            ("society", Corner::BottomRight, "realm_society"),
        ],
        "the operator's four, in his order and corners (13.5 to 13.7)"
    );
    for &page in crate::gui::dispatch::ALL_PAGES {
        if matches!(page, GuiPage::None | GuiPage::Title | GuiPage::Menu) {
            continue;
        }
        assert!(menu.realm_of(page, crate::gui::pages::dev_tab::FIRST_SECTION).is_some(), "{page:?} sits in a realm (13.7)");
    }
    let realm = |page, section: &str| menu.realm_of(page, section).map(|i| menu.realms[i].id.as_str());
    assert_eq!(realm(GuiPage::Wallet, ""), Some("life"), "Wallet is Life's (13.7)");
    assert_eq!(realm(GuiPage::Homes, ""), Some("life"), "Home plans are Life's");
    assert_eq!(realm(GuiPage::Settings, ""), Some("system"));
    assert_eq!(realm(GuiPage::Cheats, ""), Some("system"));
    assert_eq!(realm(GuiPage::RelayControl, ""), Some("system"), "the servers you run are System's");
    assert_eq!(realm(GuiPage::Inventory, ""), Some("play"));
    assert_eq!(realm(GuiPage::Chat, ""), Some("society"));
    assert_eq!(realm(GuiPage::Governance, ""), Some("society"));
    let (_, claude) = menu.realm_button(GuiPage::Dev, "claude").expect("a Dev part has a realm");
    assert_eq!(claude.id, "claude", "a Dev part listed in a group is that part");
    let (ri, dev) = menu.realm_button(GuiPage::Dev, "no_such_part").expect("an unlisted Dev part has a realm");
    assert_eq!((menu.realms[ri].id.as_str(), dev.id.as_str()), ("system", "dev"), "an unlisted Dev part is the Dev page's");
    assert_eq!(menu.realm_of(GuiPage::Menu, ""), None, "the Menu is no realm's page");
}

/// A FILE THAT LOSES A PAGE, PUTS ONE IN TWO PLACES OR TWO REALMS IN ONE CORNER IS REFUSED WHOLE,
/// SAYING WHAT IS WRONG (13.8; the file is read again when saved, so a mistake in Notepad keeps the
/// menu it had). Seen red 2026-12-14 with the every-entry loop of `check_realms` taken out: "a page
/// in no group is refused: Ok(..)".
#[test]
fn a_file_that_loses_or_doubles_a_page_or_a_corner_is_refused() {
    let text = shipped_text();
    assert!(parse(&text).is_ok(), "the shipped file reads");
    let lost = text.replacen(r#""items": ["files", "market", "stuff", "wallet"]"#, r#""items": ["files", "market", "stuff"]"#, 1);
    assert_ne!(lost, text, "the test's edit applies");
    let e = parse(&lost).err().unwrap_or_else(|| panic!("a page in no group is refused: Ok(..)"));
    assert!(e.contains("`wallet`") && e.contains("no realm"), "it names the page: {e}");
    let twice = text.replacen(r#""items": ["chat"]"#, r#""items": ["chat", "wallet"]"#, 1);
    let e = parse(&twice).err().expect("a page in two groups is refused");
    assert!(e.contains("`wallet`") && e.contains("already"), "it names the page and its first place: {e}");
    let corner = text.replacen(r#""corner": "top_right""#, r#""corner": "top_left""#, 1);
    let e = parse(&corner).err().expect("two realms in one corner are refused");
    assert!(e.contains("corner"), "{e}");
    let colour = text.replacen(r#""colour": "realm_play""#, r#""colour": "realm_purple""#, 1);
    let e = parse(&colour).err().expect("a colour the theme has no token for is refused");
    assert!(e.contains("realm_purple"), "{e}");
    let nobody = text.replacen(r#""items": ["chat"]"#, r#""items": ["chat", "no_such_page"]"#, 1);
    assert!(parse(&nobody).err().is_some_and(|e| e.contains("no_such_page")), "an id that is no entry is refused");
    let style = text.replacen(r#""label_style": "level""#, r#""label_style": "diagonal""#, 1);
    assert_eq!(parse(&style).map(|m| m.file.realms.label_style), Ok(LabelStyle::Diagonal), "the slanted words are one word away");
}

/// GROUPS AND THEIR PAGES READ A TO Z IN THE WORDS SHOWN (ui-system.md principle 7: "Sort in the
/// language being shown, not by key"), and the sort loses nothing. Seen red 2026-12-14 with the
/// items' sort taken out of `sorted` (the file's order kept): "system / Server: [\"servers you run\",
/// \"server settings\"] is A to Z" (the file lists Relay Control first; "server " sorts before
/// "servers").
#[test]
fn groups_and_pages_read_a_to_z_in_the_words_shown() {
    let menu = crate::gui::navigation::menu();
    for r in &menu.realms {
        let groups = sorted(r);
        let names: Vec<String> = groups.iter().map(|(w, _)| w.to_lowercase()).collect();
        let mut want = names.clone();
        want.sort();
        assert_eq!(names, want, "{}'s groups are A to Z", r.id);
        let total: usize = r.groups.iter().map(|g| g.items.len()).sum();
        assert_eq!(groups.iter().map(|(_, items)| items.len()).sum::<usize>(), total, "{}: the sort loses nothing", r.id);
        for (words, items) in groups {
            let shown: Vec<String> = items.iter().map(|b| t_dyn(&b.label).to_lowercase()).collect();
            let mut want = shown.clone();
            want.sort();
            assert_eq!(shown, want, "{} / {words}: {shown:?} is A to Z", r.id);
        }
    }
    // The own-life category goes by its page's name here (13.8's one exception).
    let life = &menu.realms[menu.realm_index("life").expect("Life")];
    let homes = life.groups.iter().flat_map(|g| g.items.iter()).find(|b| b.id == "own_life").expect("the home planner is in Life");
    assert_eq!(t_dyn(&homes.label), "Home plans", "named for its page, not its category");
}

/// THE CORNERS STAND IN THE WINDOW'S FOUR CORNERS, THE BAR RUNS BETWEEN THE TOP TWO, AND A CORNER
/// OPENS ITS REALM'S TABLE OF CONTENTS, WHERE A ROW OPENS ITS PAGE AND BACK RETURNS (13.8 rung 1).
/// Seen red 2026-12-14 with the bar's left room left at nothing: "Back stands clear of Life's corner:
/// Back [[8.0 6.0] - [44.0 42.0]], Life [[0.0 0.0] - [80.9 48.0]]".
#[test]
fn the_corners_stand_in_the_corners_and_open_their_realm() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let r = |id: &str| drawn(&ctx, corner_id(id)).unwrap_or_else(|| panic!("the {id} corner is drawn"));
    let (life, system, play, society) = (r("life"), r("system"), r("play"), r("society"));
    assert_eq!(life.min, Pos2::ZERO, "Life is top left: {life:?}");
    assert_eq!((system.right(), system.top()), (TV.x, 0.0), "System is top right: {system:?}");
    assert_eq!((play.left(), play.bottom()), (0.0, TV.y), "Play is bottom left: {play:?}");
    assert_eq!((society.right(), society.bottom()), (TV.x, TV.y), "Society is bottom right: {society:?}");
    let bar = em::primary_height(&ctx, &theme);
    for (id, c) in [("life", life), ("system", system), ("play", play), ("society", society)] {
        assert!((c.height() - bar).abs() < 0.5, "{id}'s level corner is the bar's height: {c:?}");
    }
    let back = drawn(&ctx, Id::unique("nav_back")).expect("Back is drawn");
    assert!(back.left() >= life.right(), "Back stands clear of Life's corner: Back {back:?}, Life {life:?}");
    let menu_button = drawn(&ctx, Id::unique(crate::gui::pages::menu::bar::MENU_BUTTON_ID)).expect("the Menu button is drawn");
    assert!(menu_button.right() < system.left(), "the bar's pieces end before System's corner");
    // A click on Play opens Play's table of contents over Notes.
    click(&ctx, &mut theme, &mut state, play.center());
    assert_eq!((state.active_page, state.nav.realm.as_deref()), (GuiPage::Menu, Some("play")), "Play's corner opens its realm");
    settle(&ctx, &mut theme, &mut state);
    assert!(drawn(&ctx, Id::unique(("menu_page_row", "inventory"))).is_some(), "Play's pages are listed");
    assert!(drawn(&ctx, Id::unique(("menu_page_row", "wallet"))).is_none(), "and no other realm's");
    assert!(drawn(&ctx, Id::unique("nav_back")).is_some(), "the bar stays over the Menu, its Back the Menu's");
    // Another corner switches the realm in place: Back still returns to Notes.
    click(&ctx, &mut theme, &mut state, society.center());
    assert_eq!(state.nav.realm.as_deref(), Some("society"));
    settle(&ctx, &mut theme, &mut state);
    let chat = drawn(&ctx, Id::unique(("menu_page_row", "chat"))).expect("Society lists Chat");
    click(&ctx, &mut theme, &mut state, chat.center());
    assert_eq!(state.active_page, GuiPage::Chat, "a row opens its page");
    assert!(state.back());
    assert_eq!(state.active_page, GuiPage::Notes, "Back returns to the page the corner was pressed over");
}

/// THE CORNER OF THE REALM YOU ARE IN IS LIT, AND THE MENU BUTTON LISTS EVERY REALM (13.8). On a page,
/// its realm; on a realm's table of contents, that realm; with every page listed, none. Seen red
/// 2026-12-14 with `lit` reading the page alone: "on Play's table of contents, Play is lit", left:
/// None, right: Some(2).
#[test]
fn the_realm_you_are_in_is_lit_and_the_menu_lists_every_realm() {
    let menu = crate::gui::navigation::menu();
    let idx = |id: &str| menu.realm_index(id);
    let mut state = on(GuiPage::Notes);
    assert_eq!(lit(&menu, &state), idx("life"));
    state.go(GuiPage::Settings, How::Beside);
    assert_eq!(lit(&menu, &state), idx("system"));
    open_realm(&mut state, "play");
    assert_eq!(lit(&menu, &state), idx("play"), "on Play's table of contents, Play is lit");
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    crate::gui::pages::menu::open(&ctx, &mut state, false);
    settle(&ctx, &mut theme, &mut state);
    assert_eq!((state.active_page, lit(&menu, &state)), (GuiPage::Menu, None), "every page listed: no realm lit");
    for r in &menu.realms {
        for b in r.groups.iter().flat_map(|g| g.items.iter()) {
            assert!(drawn(&ctx, Id::unique(("menu_page_row", b.id.as_str()))).is_some(), "`{}` ({}) is listed", b.id, r.id);
        }
    }
}

/// THE BELL STANDS IN THE BOTTOM BAR JUST INSIDE SOCIETY'S CORNER (13.1: beside chat), and its list
/// opens upward from there. Seen red 2026-12-14 with escape_menu.rs `bell_rect` still giving its top
/// slot: "the bell is in the bottom bar: [[2526.0 11.0] - [2552.0 37.0]]".
#[test]
fn the_bell_stands_beside_societys_corner() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let society = drawn(&ctx, corner_id("society")).expect("Society's corner");
    let bell = ctx.memory(|m| m.area_rect(Id::unique("notice_bell_button"))).expect("the bell is drawn");
    let bar = bottom_height(&ctx, &theme);
    assert!(bell.top() >= TV.y - bar && bell.bottom() <= TV.y, "the bell is in the bottom bar: {bell:?}");
    assert!(bell.right() <= society.left() && society.left() - bell.right() < 20.0, "just inside Society's corner: {bell:?} {society:?}");
    state.notify.panel_open = true;
    settle(&ctx, &mut theme, &mut state);
    let panel = ctx.memory(|m| m.area_rect(Id::unique("notice_panel"))).expect("the list opens");
    assert!(panel.bottom() <= bell.top(), "the list opens upward from the bell: {panel:?}");
}

/// WINDOWS ANCHORED TO THE BOTTOM STAND ON THE CORNERS' BOTTOM BAR (dialogs, toasts, the chat videos'
/// dock and the first minutes' card keep to `bottom_strip::room_above`), and the bottom strip, drawn
/// after it in the frame as lib.rs does, stands on it too. Seen red 2026-12-14 with the bar's height
/// not added to the strip's: "the room above the strip ends on the corners' bar: [[0.0 0.0] - [2560.0
/// 1440.0]], bar 48".
#[test]
fn windows_anchored_to_the_bottom_stand_on_the_corners_bar() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), ..Default::default() };
    let mut room = Rect::NOTHING;
    let _ = ctx.run_pass(input, |ctx| {
        crate::gui::history::frame(ctx, &mut state);
        em::draw_nav_bar(ctx, &theme, &mut state);
        room = crate::gui::bottom_strip::room_above(ctx);
    });
    let bar = bottom_height(&ctx, &theme);
    assert!((room.bottom() - (TV.y - bar)).abs() < 0.5, "the room above the strip ends on the corners' bar: {room:?}, bar {bar}");
}

/// A SLANTED CORNER TAKES CLICKS ONLY INSIDE ITS TRIANGLE (its steps), so the page beside the slope
/// keeps its own; the steps cover most of the triangle, and its corner is the keyboard stop. Seen red
/// 2026-12-14 on its first run, a real fault: the last step, kept at least half a step wide, poked
/// past the slope: "step 5 of the TopLeft corner reaches past the slope: [[0.0 80.0] - [8.0 96.0]]".
#[test]
fn a_slanted_corner_takes_clicks_only_inside_its_triangle() {
    let screen = Rect::from_min_size(Pos2::ZERO, TV);
    let side = 96.0;
    for c in Corner::ALL {
        let p = triangle(screen, c, side)[0];
        let parts = steps(screen, c, side);
        let mut area = 0.0;
        for (k, s) in parts.iter().enumerate() {
            // The step's corner farthest from the window's corner is inside the slope.
            let far = |v: f32, edge: f32| (v - edge).abs();
            let fx = far(s.left(), p.x).max(far(s.right(), p.x));
            let fy = far(s.top(), p.y).max(far(s.bottom(), p.y));
            assert!(fx + fy <= side + 0.01, "step {k} of the {c:?} corner reaches past the slope: {s:?}");
            area += s.area();
        }
        let tri = side * side * 0.5;
        assert!(area >= tri * 0.8, "the {c:?} steps cover {:.0}% of the triangle", area / tri * 100.0);
        // A point beside the slope, inside the square but outside the triangle, is in no step.
        let beside = p + inward(c) * (side * 0.8);
        assert!(parts.iter().all(|s| !s.contains(beside)), "the {c:?} corner leaves the page beside its slope alone");
    }
}

/// THE CORNERS' INK STANDS OUT ON EVERY COLOUR (WCAG's 4.5 to 1 for words, on the full colours; 3 to
/// 1 for the icon on the dimmed ones), so Tol's light cyan and grey take dark ink and the blue light.
/// Seen red 2026-12-14 with `ink_on` always giving the light colour: "the ink on realm_life is 3.1
/// to 1".
#[test]
fn the_ink_on_each_corner_stands_out() {
    let theme = load_theme();
    let ratio = |a: Color32, b: Color32| {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    };
    for (name, full) in [("realm_life", theme.realm_life()), ("realm_system", theme.realm_system()), ("realm_play", theme.realm_play()), ("realm_society", theme.realm_society())] {
        let ink = ink_on(full, theme.text_strong(), theme.text_on_accent());
        let r = ratio(ink, full);
        assert!(r >= 4.5, "the ink on {name} is {r:.1} to 1");
        let dim = full.lerp_to_gamma(theme.bg_card(), DIM);
        let r = ratio(ink_on(dim, theme.text_strong(), theme.text_on_accent()), dim);
        assert!(r >= 3.0, "the icon on dimmed {name} is {r:.1} to 1");
    }
}

/// A PHONE NEVER SHOWS THE CORNERS (13.6: "for phones we should stick to a standard table of contents
/// like menu"): a saved choice draws the one-row bar there (mod.rs `bar_choices` does not offer the
/// choice on a phone; this test holds the drawing). Seen red
/// 2026-12-14 with `top_bar` passing the choice through on a phone: "a phone draws the bar for a saved
/// corners choice", left: Corners, right: Menu.
#[test]
fn a_phone_never_shows_the_corners() {
    assert_eq!(prefs::top_bar(Some(prefs::TopBar::Corners), true), prefs::TopBar::Menu, "a phone draws the bar for a saved corners choice");
    assert!(prefs::menu_bar_on(Some(prefs::TopBar::Corners), true));
    assert!(!prefs::corners_on(Some(prefs::TopBar::Corners), true));
    assert!(prefs::corners_on(Some(prefs::TopBar::Corners), false), "a computer that chose them shows them");
    assert!(prefs::menu_bar_on(Some(prefs::TopBar::Corners), false), "the one-row bar runs between the top two");
    assert_eq!(prefs::top_bar(None, false), prefs::TopBar::Rows, "a computer's own is still the two rows");
}

/// THE CORNERS ASK FOR NO FRAMES AND COST LITTLE. An idle frame with the corners drawn asks egui for
/// no repaint, so an idle app stays idle. The time is a guard against a blow-up (a file read or a
/// parse each frame, a layout egui does not keep), not 13.8's budget of 0.1 ms, which is for the
/// release build: tests run unoptimized, where egui itself is several times slower (the first run
/// here, 2026-12-14, beside other compiles: fastest 0.408 ms, median 0.463). Seen red 2026-12-14
/// with a `ctx.request_repaint()` put into `draw`: "an idle frame with the corners asks for no
/// repaint: 0ns" (the fastest frame that run: 0.287 ms).
#[test]
fn the_corners_ask_for_no_frames_and_cost_little() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let mut ms: Vec<f64> = Vec::new();
    let mut idle = std::time::Duration::ZERO;
    for _ in 0..200 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), ..Default::default() };
        let mut took = 0.0;
        let out = ctx.run_pass(input, |ctx| {
            crate::gui::pages::menu::bar::draw(ctx, &theme, &mut state);
            let t0 = std::time::Instant::now();
            draw(ctx, &theme, &mut state);
            took = t0.elapsed().as_secs_f64() * 1000.0;
        });
        idle = out.viewport_output.get(&egui::ViewportId::ROOT).map_or(std::time::Duration::MAX, |v| v.repaint_delay);
        ms.push(took);
    }
    ms.sort_by(f64::total_cmp);
    let (best, median) = (ms[0], ms[ms.len() / 2]);
    println!("the four corners, 2560x1440: fastest {best:.3} ms a frame, median {median:.3} (test build)");
    assert!(best < 1.5, "the corners took {best:.3} ms on their fastest frame of 200 (median {median:.3}): a blow-up");
    assert_eq!(idle, std::time::Duration::MAX, "an idle frame with the corners asks for no repaint: {idle:?}");
}
