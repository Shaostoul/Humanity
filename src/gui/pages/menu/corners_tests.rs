// Child of pages/menu/corners.rs (#[path]): the four corners (docs/design/navigation-redesign.md
// 13.8, rung 1, 2026-12-14; 13.11, the same day). The realms as data (every page in one realm's
// group, each realm in a corner of its own), the corners drawn headless at the operator's TV (2560 x
// 1440) and read back from egui's last pass, what a click on one opens, the chat button's place, the
// windows that stand on the bottom bar, the slanted corners' click area, the ink on each colour, the
// frame cost, and (13.11) the operator's colours, the corners' sections with their slanted ends in
// place of a line across the bars, and the WIP badge that stands in for the warning strip; (13.12)
// white words, the chat button's band (the bell's until 13.17), the page's tint and the lit word's
// colour cycle; (13.17) the tint split round the chat box. Each test was seen red once on 2026-12-14 (the first by an edit of the data file, the slanted corners' by a
// real fault, the rest by one breakage each in a build of its batch); what it saw is at the test.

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

/// Play holding `n` pages on this thread until dropped (realm_buttons.rs `play_holding`, put on the
/// thread by navigation.rs `set_menu_here`): its own pages first, then Life's, so a test of a corner
/// holding several pages stands whatever Play's lane leaves in it (one page, once Play holds all of
/// Play).
struct PlayHolding;
impl PlayHolding {
    /// `n` pages in the other order (Z to A: no alphabet's, as the operator's "Avatar · Home ·
    /// Colony · Market" is none).
    fn reversed(n: usize) -> Self {
        let mut m = super::super::realm_buttons::play_holding(n);
        let play = m.realms.iter_mut().find(|r| r.corner == Corner::BottomLeft).expect("a realm in the bottom left");
        for g in &mut play.groups {
            g.items.reverse();
        }
        play.groups.reverse();
        navigation::set_menu_here(Some(std::sync::Arc::new(m)));
        PlayHolding
    }
    /// `n` pages, with the words slanted (the file's `realms.label_style` "diagonal").
    fn slanted(n: usize) -> Self {
        let mut m = super::super::realm_buttons::play_holding(n);
        m.file.realms.label_style = LabelStyle::Diagonal;
        navigation::set_menu_here(Some(std::sync::Arc::new(m)));
        PlayHolding
    }
}
impl Drop for PlayHolding {
    fn drop(&mut self) {
        navigation::set_menu_here(None);
    }
}

/// The page ids of the realm in `corner`, in the file's order.
fn page_ids(menu: &navigation::Menu, corner: Corner) -> Vec<String> {
    menu.realms.iter().find(|r| r.corner == corner).map(|r| r.groups.iter().flat_map(|g| g.items.iter().map(|b| b.id.clone())).collect()).unwrap_or_default()
}

/// A fresh state on `page` with the four corners chosen.
fn on(page: GuiPage) -> GuiState {
    let mut state = GuiState::default();
    state.go(page, How::Replace);
    state.shell.nav.top_bar = Some(prefs::TopBar::Corners);
    state
}

/// One frame as the app draws a page: the top menu (the corners with it), the chat box when open and
/// the tint round it (engine/frame_ui_run.rs's order), the page.
fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    frame_at(ctx, theme, state, TV, events)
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

/// Where `realm`'s corner and its buttons stand this pass ([`layout`]).
fn placed(ctx: &egui::Context, theme: &Theme, realm: &str) -> Placed {
    let menu = navigation::menu();
    layout(ctx, theme, &menu).placed[menu.realm_index(realm).expect("a realm")].clone()
}

/// Where the inner side of corner `c`'s section meets the window's edge: as far in as the section is
/// tall (its own rows, 13.22), on the TV.
fn inner_edge(ctx: &egui::Context, theme: &Theme, c: Corner) -> Pos2 {
    let h = section_height(ctx, theme, &navigation::menu(), c);
    Pos2::new(if c.left() { 0.0 } else { TV.x }, if c.top() { h } else { TV.y - h })
}

/// The shipped file's text.
fn shipped_text() -> String {
    std::fs::read_to_string(std::path::Path::new("data").join(FILE)).expect("data/gui/navigation.json is there")
}

/// THE FOUR REALMS ARE THE OPERATOR'S, EACH IN ITS OWN CORNER IN ITS OWN COLOUR, AND EVERY PAGE OF THE
/// APP SITS IN ONE OF THEM (13.7). Life top left (red), System top right (grey), Play bottom left
/// (green), Society bottom right (blue), in that order (the order screen readers meet them); every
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
    assert_eq!(realm(GuiPage::Avatar, ""), Some("play"), "the Avatar page is Play's (the one it keeps once it holds all of Play)");
    assert_eq!(realm(GuiPage::Chat, ""), Some("society"));
    assert_eq!(realm(GuiPage::Governance, ""), Some("society"));
    let (_, claude) = menu.realm_button(GuiPage::Dev, "claude").expect("a Dev part has a realm");
    assert_eq!(claude.id, "dev", "a page folded into another is that one's button (13.23)");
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
    let lost = text.replacen(r#""parts": ["wallet"]"#, r#""parts": []"#, 1);
    assert_ne!(lost, text, "the test's edit applies");
    let e = parse(&lost).err().unwrap_or_else(|| panic!("a page in no group is refused: Ok(..)"));
    assert!(e.contains("`wallet`") && e.contains("no realm"), "it names the page: {e}");
    let twice = text.replacen(r#""items": ["chat"]"#, r#""items": ["chat", "wallet"]"#, 1);
    let e = parse(&twice).err().expect("a page in two groups is refused");
    assert!(e.contains("`wallet`") && e.contains("already"), "it names the page and its first place: {e}");
    // 13.23: a page folded into another keeps the same rules, and a button's own icon has a picture.
    // Seen red 2026-12-22 with the parts left out of `check_realms`: "a page folded in twice is refused".
    let folded_twice = text.replacen(r#""parts": ["wallet"]"#, r#""parts": ["wallet", "calendar"]"#, 1);
    assert_ne!(folded_twice, text, "the test's edit applies");
    let e = parse(&folded_twice).err().expect("a page folded in twice is refused");
    assert!(e.contains("`calendar`") && e.contains("already"), "it names the page and its first place: {e}");
    let no_part = text.replacen(r#""parts": ["wallet"]"#, r#""parts": ["wallet", "no_such_page"]"#, 1);
    assert!(parse(&no_part).err().is_some_and(|e| e.contains("no_such_page")), "a part that is no entry is refused");
    let picture = text.replacen(r#""icon": "plan""#, r#""icon": "no_such_picture""#, 1);
    assert_ne!(picture, text, "the test's edit applies");
    assert!(parse(&picture).err().is_some_and(|e| e.contains("no_such_picture")), "an icon with no picture is refused");
    let corner = text.replacen(r#""corner": "top_right""#, r#""corner": "top_left""#, 1);
    let e = parse(&corner).err().expect("two realms in one corner are refused");
    assert!(e.contains("corner"), "{e}");
    let colour = text.replacen(r#""colour": "realm_play""#, r#""colour": "realm_purple""#, 1);
    let e = parse(&colour).err().expect("a colour the theme has no token for is refused");
    assert!(e.contains("realm_purple"), "{e}");
    let nobody = text.replacen(r#""items": ["chat"]"#, r#""items": ["chat", "no_such_page"]"#, 1);
    assert!(parse(&nobody).err().is_some_and(|e| e.contains("no_such_page")), "an id that is no entry is refused");
    // 13.22: a corner's own page is one of its realm's own, its hint is a key, and its buttons have a
    // row to stand in. Seen red 2026-12-21, each check taken out: "a page of another realm's is
    // refused", "words in place of a key are refused", "no row at all is refused".
    let elsewhere = text.replacen(r#""page": "profile", "corner_hint""#, r#""page": "settings", "corner_hint""#, 1);
    assert_ne!(elsewhere, text, "the test's edit applies");
    let e = parse(&elsewhere).err().expect("a page of another realm's is refused");
    assert!(e.contains("life") && e.contains("settings"), "it names the realm and the page: {e}");
    let words = text.replacen(r#""corner_hint": "realm.life_corner_hint""#, r#""corner_hint": "Opens your Profile""#, 1);
    assert_ne!(words, text, "the test's edit applies");
    assert!(parse(&words).err().expect("words in place of a key are refused").contains("Opens your Profile"));
    let no_row = text.replacen(r#""rows_up_to": 2"#, r#""rows_up_to": 0"#, 1);
    assert_ne!(no_row, text, "the test's edit applies");
    assert!(parse(&no_row).err().expect("no row at all is refused").contains("rows_up_to"));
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
    // The own-life category goes by its page's name here (13.8's exception), and so does Play's, whose
    // page is Avatar (2026-12-20).
    let life = &menu.realms[menu.realm_index("life").expect("Life")];
    let homes = life.groups.iter().flat_map(|g| g.items.iter()).find(|b| b.id == "own_life").expect("the home planner is in Life");
    assert_eq!(t_dyn(&homes.label), "Home plans", "named for its page, not its category");
    let play = &menu.realms[menu.realm_index("play").expect("Play")];
    let avatar = play.groups.iter().flat_map(|g| g.items.iter()).find(|b| b.id == "play").expect("the Avatar page is in Play");
    assert_eq!(t_dyn(&avatar.label), "Avatar", "named for its page, not its category");
    // So no button after a corner says its corner's word again (13.18), and the check sees it when
    // one does: the shipped file with Play's page named by its category, as it was before this
    // (Avatar's commit, 16d892012), says "Play" after "Play".
    assert_eq!(repeats_its_corner(&menu), Vec::<String>::new(), "no button after a corner says its corner's word again");
    let by_category = shipped_text().replacen(r#"{ "id": "play", "label": "nav.avatar", "hint": "nav.avatar_hint" }"#, r#""play""#, 1);
    assert_ne!(by_category, shipped_text(), "the shipped file gives Play's page its own words");
    assert_eq!(parse(&by_category).map(|m| repeats_its_corner(&m)), Ok(vec!["play: play".to_string()]), "named by its category, Play's page repeats the corner's word");
}

/// Each page of a realm whose words are its realm's own (`"<realm>: <page>"`): a button after a corner
/// that would say the corner's word a second time (13.18).
fn repeats_its_corner(menu: &crate::gui::navigation::Menu) -> Vec<String> {
    menu.realms
        .iter()
        .flat_map(|r| r.groups.iter().flat_map(|g| g.items.iter()).filter(|b| t_dyn(&b.label) == t_dyn(&r.label)).map(move |b| format!("{}: {}", r.id, b.id)))
        .collect()
}

/// THE CORNERS STAND IN THE WINDOW'S FOUR CORNERS, THE BAR'S PIECES BETWEEN THE TOP TWO, AND A CORNER
/// OPENS ITS REALM'S OWN PAGE, NEVER A SUBMENU (13.8 rung 1; 13.22, the operator, 2026-12-21: "Instead
/// of clicking on life and going to a submenu, just go to the life page with its data and what not.
/// Life could be a combination of things, including profile."): Life's Profile, System's Settings,
/// Play's Avatar, Society's Humanity, by a click and by Enter, its hint saying so; Back returns to the
/// page it was pressed over. System's More, the last of its buttons, opens System's table of contents
/// (Help and How buttons show close it), where a row opens its page.
/// Seen red 2026-12-14 with the bar's left room left at nothing: "Back stands clear of Life's corner:
/// Back [[8.0 6.0] - [44.0 42.0]], Life [[0.0 0.0] - [80.9 48.0]]"; 2026-12-21 with `own_page` giving
/// none: "life's corner opens its own page, never a submenu", left: (Menu, Some("life")).
#[test]
fn the_corners_stand_in_the_corners_and_open_their_realms_own_page() {
    use super::super::realm_buttons as rb;
    let (ctx, mut theme, _p) = app();
    let menu = navigation::menu();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let r = |id: &str| drawn(&ctx, corner_id(id)).unwrap_or_else(|| panic!("the {id} corner is drawn"));
    let (life, system, play, society) = (r("life"), r("system"), r("play"), r("society"));
    assert_eq!(life.min, Pos2::ZERO, "Life is top left: {life:?}");
    assert_eq!((system.right(), system.top()), (TV.x, 0.0), "System is top right: {system:?}");
    assert_eq!((play.left(), play.bottom()), (0.0, TV.y), "Play is bottom left: {play:?}");
    assert_eq!((society.right(), society.bottom()), (TV.x, TV.y), "Society is bottom right: {society:?}");
    let row = row_height(&ctx, &theme);
    for (id, c) in [("life", life), ("system", system), ("play", play), ("society", society)] {
        assert!((c.height() - row).abs() < 0.5, "{id}'s level corner is one row tall: {c:?}");
    }
    let back = drawn(&ctx, Id::unique("nav_back")).expect("Back is drawn");
    assert!(back.left() >= placed(&ctx, &theme, "life").cell.right(), "Back stands clear of Life's corner and its buttons: Back {back:?}, Life {life:?}");
    let forward = drawn(&ctx, Id::unique("nav_forward")).expect("Forward is drawn");
    assert!(forward.right() < placed(&ctx, &theme, "system").cell.left(), "the bar's pieces end before System's");
    // Each corner opens its realm's own page, no table of contents; Back returns.
    let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    for (id, at, want) in [("life", life, GuiPage::Profile), ("system", system, GuiPage::Settings), ("play", play, GuiPage::Avatar), ("society", society, GuiPage::Humanity)] {
        click(&ctx, &mut theme, &mut state, at.center());
        assert_eq!((state.shell.active_page, state.shell.nav.realm.as_deref()), (want, None), "{id}'s corner opens its own page, never a submenu");
        assert!(state.back());
        assert_eq!(state.shell.active_page, GuiPage::Notes, "Back returns to the page the corner was pressed over");
        settle(&ctx, &mut theme, &mut state);
        ctx.memory_mut(|m| m.request_focus(corner_id(id)));
        settle(&ctx, &mut theme, &mut state);
        frame(&ctx, &mut theme, &mut state, vec![enter(true), enter(false)]);
        assert_eq!((state.shell.active_page, state.shell.nav.realm.as_deref()), (want, None), "Enter on {id}'s corner opens it too");
        assert!(state.back());
        settle(&ctx, &mut theme, &mut state);
        let r = &menu.realms[menu.realm_index(id).expect("a realm")];
        assert_eq!(rb::hint(&menu, r), r.corner_hint, "{id}: its hint says what it opens");
    }
    // System's More: its table of contents, over Notes; a row opens its page.
    let more = drawn(&ctx, rb::more_id("system")).expect("System's buttons end in More");
    click(&ctx, &mut theme, &mut state, more.center());
    assert_eq!((state.shell.active_page, state.shell.nav.realm.as_deref()), (GuiPage::Menu, Some("system")), "More opens System's table of contents");
    settle(&ctx, &mut theme, &mut state);
    for id in page_ids(&menu, Corner::TopRight) {
        assert!(drawn(&ctx, Id::unique(("menu_page_row", id.as_str()))).is_some(), "{id} is listed");
    }
    assert!(drawn(&ctx, Id::unique(("menu_page_row", "notes"))).is_none(), "and no other realm's");
    let row = drawn(&ctx, Id::unique(("menu_page_row", "settings"))).expect("System lists Settings");
    click(&ctx, &mut theme, &mut state, row.center());
    assert_eq!(state.shell.active_page, GuiPage::Settings, "a row opens its page");
    assert!(state.back());
    assert_eq!(state.shell.active_page, GuiPage::Notes, "Back returns to the page the corner was pressed over");
}

/// WITH THE WORDS SLANTED A CORNER OPENS ITS TABLE OF CONTENTS, OR ITS ONE PAGE (13.18; 2026-12-20): a
/// triangle leaves no room in the bar for buttons, so its pages are listed on the Menu page (13.22 kept
/// it so). With Play holding three pages (`PlayHolding`) a press on Play's corner opens Play's table of
/// contents, its pages and no other realm's listed; nothing opens beside it; another corner switches
/// the realm in place, a row opens its page and Back returns to the page the first was pressed over.
/// One page opens at once; none the table of contents.
/// Seen red 2026-12-20 on the corners as they stood (a press showed Play's pages in a list beside the
/// corner): "the press opens Play's table of contents, as Life's", left: (Settings, None), right:
/// (Menu, Some("play")).
#[test]
fn a_slanted_corner_opens_its_table_of_contents_or_its_one_page() {
    use super::super::realm_buttons::{self as rb, Opens};
    let (ctx, mut theme, _p) = app();
    let _play = PlayHolding::slanted(3);
    let menu = navigation::menu();
    let play = menu.realms.iter().find(|r| r.corner == Corner::BottomLeft).expect("a realm in the bottom left");
    let other = page_ids(&menu, Corner::TopLeft).into_iter().next().expect("Life keeps a page");
    let pages = rb::pages(play);
    assert_eq!(pages.len(), 3, "Play holds the three it was given");
    for r in &menu.realms {
        assert_eq!((rb::in_section(&menu, r), rb::own_page(&menu, r)), (None, None), "{}: with the words slanted, no buttons in the bar and no page of its own", r.id);
        assert_eq!(rb::hint(&menu, r), r.hint, "{}: its hint says it opens its pages", r.id);
    }
    let mut state = on(GuiPage::Settings);
    settle(&ctx, &mut theme, &mut state);
    let corner = drawn(&ctx, corner_id("play")).expect("Play's corner");
    click(&ctx, &mut theme, &mut state, corner.center());
    assert_eq!((state.shell.active_page, state.shell.nav.realm.as_deref()), (GuiPage::Menu, Some("play")), "the press opens Play's table of contents, as Life's");
    settle(&ctx, &mut theme, &mut state);
    for b in &pages {
        assert!(drawn(&ctx, rb::button_id(&b.id)).is_none(), "{}: no button beside the corner", b.id);
        assert!(drawn(&ctx, Id::unique(("menu_page_row", b.id.as_str()))).is_some(), "{} is listed in Play's table of contents", b.id);
    }
    assert!(drawn(&ctx, Id::unique(("menu_page_row", other.as_str()))).is_none(), "and no other realm's ({other})");
    assert!(drawn(&ctx, Id::unique("nav_back")).is_some(), "the bar stays over the Menu, its Back the Menu's");
    // Another corner switches the realm in place: Back still returns to Settings.
    let society = drawn(&ctx, corner_id("society")).expect("Society's corner");
    click(&ctx, &mut theme, &mut state, society.center());
    assert_eq!(state.shell.nav.realm.as_deref(), Some("society"));
    settle(&ctx, &mut theme, &mut state);
    // Society's pages can run past the screen's foot (since 2026-12-17, when Mission and Rules got
    // desktop pages, Chat's row lay below a 1440-point screen and the click landed on nothing):
    // the wheel brings the row into view first, as a person scrolls to it.
    let row = Id::unique(("menu_page_row", "chat"));
    for _ in 0..20 {
        let shown = ctx.read_response(row).expect("Society lists Chat");
        if shown.interact_rect.height() >= shown.rect.height() - 0.5 {
            break;
        }
        let wheel = egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -200.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: egui::Modifiers::default() };
        frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(egui::pos2(TV.x / 2.0, TV.y / 2.0)), wheel]);
        settle(&ctx, &mut theme, &mut state);
    }
    let chat = drawn(&ctx, row).expect("Society lists Chat");
    click(&ctx, &mut theme, &mut state, chat.center());
    assert_eq!(state.shell.active_page, GuiPage::Chat, "a row opens its page");
    assert!(state.back());
    assert_eq!(state.shell.active_page, GuiPage::Settings, "Back returns to the page the corner was pressed over");
    // From the keyboard: Enter on the corner does the same.
    let mut state = on(GuiPage::Settings);
    settle(&ctx, &mut theme, &mut state);
    ctx.memory_mut(|m| m.request_focus(corner_id("play")));
    settle(&ctx, &mut theme, &mut state);
    let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    frame(&ctx, &mut theme, &mut state, vec![enter(true), enter(false)]);
    assert_eq!((state.shell.active_page, state.shell.nav.realm.as_deref()), (GuiPage::Menu, Some("play")), "Enter on the corner opens Play's table of contents");
    // One page opens at once (2026-12-19: a table of contents of one would be a step for nothing);
    // none, or more than one, the table of contents.
    let one = NavRealm { groups: vec![navigation::NavGroup { id: "one".into(), label: String::new(), items: vec![pages[0].clone()] }], ..play.clone() };
    assert_eq!(rb::opens(&menu, &one), Opens::Page(pages[0]), "one page: at once");
    let none = NavRealm { groups: Vec::new(), ..play.clone() };
    assert_eq!(rb::opens(&menu, &none), Opens::Contents, "none: the table of contents");
    assert_eq!(rb::opens(&menu, play), Opens::Contents, "three: the table of contents");
}

/// A CORNER'S BUTTONS TAKE THE FEWEST ROWS, THEN THE ICONS ALONE, THEN MORE (13.22), in the same
/// numbers as the website's test (scripts/tests/corners-web.test.js): names in one row where they
/// fit, else in two, the first the fuller; else the icons in one row, then two; else every row full,
/// the last place More. Where the realm holds the Menu's chapters, More is the last button always.
/// Seen red 2026-12-21 with the names' second row left out of `block`: "sixteen names in two rows of
/// eight", left: the icons in one row.
#[test]
fn a_corners_buttons_take_the_fewest_rows_then_the_icons_alone_then_more() {
    use super::super::realm_buttons::{block, Block, Slot, Widths};
    let corner = |n: usize, chapters: bool| Widths { names: true, name: vec![100.0; n], icon: vec![40.0; n], more_name: 90.0, more_icon: 40.0, chapters };
    // As the website writes them: a page's place, -1 for More.
    let rows = |rows: &[&[i32]]| -> Vec<Vec<Slot>> { rows.iter().map(|r| r.iter().map(|&i| usize::try_from(i).map_or(Slot::More, Slot::Page)).collect()).collect() };
    let all: Vec<i32> = (0..16).collect();
    assert_eq!(block(&corner(4, false), 400.0, 2), Block { icons: false, rows: rows(&[&[0, 1, 2, 3]]), width: 400.0 }, "four names in one row");
    assert_eq!(block(&corner(16, false), 800.0, 2), Block { icons: false, rows: rows(&[&all[..8], &all[8..]]), width: 800.0 }, "sixteen names in two rows of eight");
    assert_eq!(block(&corner(5, false), 300.0, 2).rows, rows(&[&[0, 1, 2], &[3, 4]]), "five in two rows, the first the fuller");
    assert_eq!(block(&corner(16, false), 700.0, 2), Block { icons: true, rows: rows(&[&all]), width: 640.0 }, "no room for the names in two rows: the icons alone, one row");
    assert_eq!(block(&corner(16, false), 320.0, 2).rows, rows(&[&all[..8], &all[8..]]), "the icons in two rows");
    assert_eq!(block(&corner(16, false), 200.0, 2), Block { icons: true, rows: rows(&[&[0, 1, 2, 3, 4], &[5, 6, 7, 8, -1]]), width: 200.0 }, "not even the icons: every row full, the last place More");
    assert_eq!(block(&corner(14, true), 800.0, 2).rows, rows(&[&all[..8], &[8, 9, 10, 11, 12, 13, -1]]), "More counts as a button where the realm holds the chapters, last");
    assert!(block(&corner(16, false), 800.0, 1).icons, "one row at most: the icons sooner");
    let icons_chosen = Widths { names: false, ..corner(4, false) };
    assert_eq!(block(&icons_chosen, 400.0, 2), Block { icons: true, rows: rows(&[&[0, 1, 2, 3]]), width: 160.0 }, "the icons alone chosen (13.23): no names, whatever the room");
    let none = block(&corner(3, false), 0.0, 2);
    assert_eq!(none.rows, rows(&[&[0], &[-1]]), "no room at all: a button a row, More the last, so every page is still a press away");
}

/// A BAR'S TWO CORNERS SHARE ITS WIDTH SO NEITHER IS SPOILED FOR THE OTHER (13.22), in the same numbers
/// as the website's test: names for both where they fit; the corner that gives way is the one that
/// costs least; the clock keeps its room while the buttons can leave it (13.14), and gives way before a
/// page does; where no pair of looks fits, both end in More.
/// Seen red 2026-12-21 with the clock's room left out of `share`: "the clock keeps its room: both in
/// two rows", left: ((false, [4]), (false, [6, 6])).
#[test]
fn a_bars_two_corners_share_its_width() {
    use super::super::realm_buttons::{share, Slot, Widths};
    let corner = |n: usize| Widths { names: true, name: vec![100.0; n], icon: vec![40.0; n], more_name: 90.0, more_icon: 40.0, chapters: false };
    let shapes = |a: usize, b: usize, free: f32, clock: f32| {
        let (x, y) = share(Some(&corner(a)), Some(&corner(b)), free, clock, 2);
        let (x, y) = (x.expect("the left one"), y.expect("the right one"));
        assert!(x.width + y.width <= free, "the two fit in {free}: {} and {}", x.width, y.width);
        let of = |b: &super::super::realm_buttons::Block| (b.icons, b.rows.iter().map(Vec::len).collect::<Vec<_>>());
        (of(&x), of(&y))
    };
    assert_eq!(shapes(4, 12, 1600.0, 0.0), ((false, vec![4]), (false, vec![12])), "both in one row of names");
    assert_eq!(shapes(4, 12, 1000.0, 0.0), ((false, vec![4]), (false, vec![6, 6])), "the longer one takes the second row");
    assert_eq!(shapes(4, 12, 700.0, 0.0), ((false, vec![2, 2]), (true, vec![12])), "four names in two rows, the twelve in icons");
    assert_eq!(shapes(4, 12, 1000.0, 200.0), ((false, vec![2, 2]), (false, vec![6, 6])), "the clock keeps its room: both in two rows");
    assert_eq!(shapes(4, 12, 320.0, 200.0), ((true, vec![2, 2]), (true, vec![6, 6])), "it gives way before a page does");
    let (a, b) = share(Some(&corner(4)), Some(&corner(12)), 200.0, 0.0, 2);
    for x in [a, b] {
        let last = x.expect("both corners").rows.last().and_then(|r| r.last().copied());
        assert_eq!(last, Some(Slot::More), "no pair fits: each ends in More");
    }
    let (a, b) = share(Some(&corner(4)), None, 400.0, 0.0, 2);
    assert_eq!((a.map(|b| b.width), b), (Some(400.0), None), "a bar holding one corner gives it all");
}

/// EVERY PAGE OF EVERY REALM IS A BUTTON IN ITS CORNER'S SECTION (13.22, the operator, 2026-12-21:
/// "Let's add all the buttons for the four corners menus to their respective spot"): on his TV every
/// page stands in one row of icons (13.23, his pick of the two pictures: "I actually like the one with
/// the with small texture"), or with "Icon and text" chosen by name too, in the file's order row by
/// row, each in its own section, each row one after another, and only System ends in More (Help and
/// How buttons show close its table of contents). At every size a computer's window takes, a page with no button of its own has More at
/// its corner's end, so no page is out of reach.
/// Seen red 2026-12-21 with `in_section` leaving out a realm of more than ten pages, as the old number
/// did: "life has its buttons".
#[test]
fn every_page_is_a_button_in_its_corners_section() {
    use super::super::realm_buttons as rb;
    let menu = navigation::menu();
    let sizes = [(2560.0, 1440.0), (1920.0, 1080.0), (1280.0, 720.0), (1024.0, 768.0), (800.0, 600.0), (640.0, 480.0)];
    for (w, h, chosen) in sizes.into_iter().flat_map(|(w, h)| [(w, h, None), (w, h, Some(crate::gui::NavDisplayMode::Both))]) {
        let (ctx, mut theme, _p) = app();
        let mut state = on(GuiPage::Notes);
        state.shell.nav.corner_display = chosen;
        for _ in 0..3 {
            frame_at(&ctx, &mut theme, &mut state, egui::vec2(w, h), Vec::new());
        }
        let l = layout(&ctx, &theme, &menu);
        // How each corner's buttons stand, for the design's figures (13.22 item 4): `--nocapture`.
        for (r, p) in menu.realms.iter().zip(&l.placed) {
            let (b, _) = p.buttons.as_ref().unwrap_or_else(|| panic!("{} has its buttons", r.id));
            println!("{w}x{h} {}: {} {:?}, clock {}", r.id, if b.icons { "icons" } else { "names" }, b.rows.iter().map(Vec::len).collect::<Vec<_>>(), drawn(&ctx, Id::unique("nav_clock")).is_some());
        }
        for (r, p) in menu.realms.iter().zip(&l.placed) {
            let pages = rb::pages(r);
            let at: Vec<(&str, Rect)> = pages.iter().filter_map(|b| drawn(&ctx, rb::button_id(&b.id)).map(|at| (b.id.as_str(), at))).collect();
            let more = drawn(&ctx, rb::more_id(&r.id));
            assert!(at.len() == pages.len() || more.is_some(), "{w}x{h}: {}: {} pages, {} buttons, no More", r.id, pages.len(), at.len());
            let order: Vec<&str> = pages.iter().map(|b| b.id.as_str()).take(at.len()).collect();
            assert_eq!(at.iter().map(|(id, _)| *id).collect::<Vec<_>>(), order, "{w}x{h}: {}: the first pages have the buttons", r.id);
            for pair in at.windows(2) {
                let (a, b) = (pair[0].1, pair[1].1);
                let beside = (b.top() - a.top()).abs() < 0.5 && b.left() >= a.right() - 0.5;
                assert!(beside || b.top() >= a.bottom() - 0.5, "{w}x{h}: {}: {} then {}, row by row", r.id, pair[0].0, pair[1].0);
            }
            for (id, at) in at.iter().map(|(id, at)| (*id, *at)).chain(more.map(|m| ("more", m))) {
                assert!(p.cell.expand(0.5).contains_rect(at), "{w}x{h}: {}: {id} stands in its section: {at:?}, {:?}", r.id, p.cell);
            }
            if w == TV.x {
                let block = &p.buttons.as_ref().unwrap_or_else(|| panic!("{} has its buttons", r.id)).0;
                assert_eq!(block.icons, chosen.is_none(), "{}: on the TV the icons alone, or every button with its name where that is chosen", r.id);
                assert!(chosen.is_some() || block.rows.len() == 1, "{}: on the TV the icons stand in one row", r.id);
                assert_eq!(at.len(), pages.len(), "{}: on the TV every page has its button", r.id);
                assert_eq!(more.is_some(), r.corner == Corner::TopRight, "{}: only System ends in More", r.id);
            }
        }
    }
}

/// PLAY'S CORNER, THEN ITS PAGES AS BUTTONS IN ITS SECTION, AS EVERY REALM'S (13.22; 2026-12-20,
/// the operator on Play's corner: "Let's have that green section just have all the buttons to pages
/// there", then that evening: "Play should probably still be a button, like life, system, and
/// society"). With the words level (the shipped style) and Play holding three pages in an order no
/// alphabet gives (`PlayHolding::reversed`): Play's corner is the same button as Life's, its triangle,
/// icon and word, a row tall, its hint where the pointer rests, and a press opens Play's own page;
/// after its word its section holds a button for each page in the file's order, a row tall, each clear
/// of the next, the last ending before the door's band (on the section's slanted end). A press on a
/// page opens it, and its button is then marked (selected for a screen reader); Tab goes from
/// System's last button to Play's corner, along the row in the file's order, then to the door.
/// Seen red 2026-12-20 on the corners as they stood (the triangle Play's mark, its word left out, its
/// pages A to Z): "Play's corner is drawn, a button as Life's".
#[test]
fn plays_corner_has_its_pages_as_buttons_after_it() {
    use super::super::realm_buttons as rb;
    let (ctx, mut theme, _p) = app();
    let _play = PlayHolding::reversed(3);
    let menu = navigation::menu();
    let play = menu.realms.iter().find(|r| r.corner == Corner::BottomLeft).expect("a realm in the bottom left");
    let pages = rb::pages(play);
    let file_order: Vec<String> = play.groups.iter().flat_map(|g| g.items.iter().map(|b| humanity_core::i18n::t_dyn(&b.label).to_lowercase())).collect();
    let mut a_to_z = file_order.clone();
    a_to_z.sort();
    assert_ne!(file_order, a_to_z, "the test's Play holds its pages in an order no alphabet gives");
    assert_eq!(rb::in_section(&menu, play).map(|p| p.len()), Some(3), "with the words level, Play's three pages stand in its section");
    let mut state = on(GuiPage::Settings);
    let out = settle(&ctx, &mut theme, &mut state);
    let s = side(&ctx, &theme, LabelStyle::Level);
    let bar = bottom_height(&ctx, &theme);
    // Play's corner: the same button as Life's.
    let corner = drawn(&ctx, corner_id("play")).expect("Play's corner is drawn, a button as Life's");
    let life = drawn(&ctx, corner_id("life")).expect("Life's corner");
    assert_eq!((corner.left(), corner.bottom()), (0.0, TV.y), "Play's corner stands in the bottom left: {corner:?}");
    assert!((corner.height() - life.height()).abs() < 0.5 && (corner.height() - bar).abs() < 0.5, "the bar's height, as Life's: {corner:?}, Life {life:?}");
    let word = humanity_core::i18n::t_dyn(&play.label).to_string();
    let said = texts(&out).into_iter().find(|(w, r)| *w == word && corner.contains(r.center()));
    assert!(said.is_some(), "Play's corner says its word, \"{word}\", as Life's says Life");
    let door = drawn(&ctx, Id::unique("nav_door")).expect("the door is drawn");
    let row = |ctx: &egui::Context| -> Vec<(String, Rect)> {
        let mut row: Vec<(String, Rect)> = pages
            .iter()
            .map(|b| (humanity_core::i18n::t_dyn(&b.label).to_lowercase(), drawn(ctx, rb::button_id(&b.id)).unwrap_or_else(|| panic!("{} has its button in Play's section", b.id))))
            .collect();
        row.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        row
    };
    let buttons = row(&ctx);
    let words: Vec<String> = buttons.iter().map(|(w, _)| w.clone()).collect();
    assert_eq!(words, file_order, "the file's order, left to right");
    let first = buttons[0].1;
    assert!(first.left() >= corner.right() - 0.5 && first.left() <= corner.right() + 2.0 * WORD_GAP, "the row starts just after Play's word: {first:?}, the corner {corner:?}");
    for (w, r) in &buttons {
        assert!((r.bottom() - TV.y).abs() < 0.5 && (r.height() - bar).abs() < 0.5, "{w}: the bar's height, in the bottom bar: {r:?}");
    }
    for pair in buttons.windows(2) {
        assert!(pair[0].1.right() <= pair[1].1.left() + 0.5, "{} and {} stand clear of each other", pair[0].0, pair[1].0);
    }
    let last = buttons[buttons.len() - 1].1;
    assert!(last.right() <= door.left() + 0.5, "the last button ends before the door's band: {last:?}, the door {door:?}");
    // The corner: its hint where the pointer rests.
    ctx.global_style_mut(|st| {
        st.interaction.tooltip_delay = 0.0;
        st.interaction.show_tooltips_only_when_still = false;
    });
    for _ in 0..3 {
        frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(Pos2::new(s * 0.25, TV.y - s * 0.25))]);
    }
    let hinted = ctx.memory(|m| m.areas().visible_layer_ids().iter().any(|l| l.order == egui::Order::Tooltip));
    assert!(hinted, "Play's corner shows its hint where the pointer rests");
    // A press on a page opens it; its button is marked then.
    let pick = pages[1];
    let at = drawn(&ctx, rb::button_id(&pick.id)).expect("the page's button");
    click(&ctx, &mut theme, &mut state, at.center());
    assert_eq!(state.shell.active_page, pick.page, "a press on {} opens it", pick.id);
    let out = settle(&ctx, &mut theme, &mut state);
    let tinted = shapes(&out).into_iter().any(|sh| matches!(sh, Shape::Rect(r) if r.rect == at && r.fill == em::tint(colour(&theme, play), 40)));
    assert!(tinted, "{}'s button is marked in Play's colour while its page shows", pick.id);
    // Tab: from System's corner to Play's, along the row in the file's order, to the door; each page
    // said selected only while its page shows.
    ctx.enable_accesskit();
    ctx.memory_mut(|m| m.request_focus(rb::more_id("system")));
    settle(&ctx, &mut theme, &mut state);
    let tab = || {
        vec![
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE },
        ]
    };
    frame(&ctx, &mut theme, &mut state, tab());
    assert_eq!(ctx.memory(|m| m.focused()), Some(corner_id("play")), "Tab reaches Play's corner after System's More");
    for b in &pages {
        let out = frame(&ctx, &mut theme, &mut state, tab());
        assert_eq!(ctx.memory(|m| m.focused()), Some(rb::button_id(&b.id)), "Tab reaches {} next", b.id);
        let info = out.platform_output.events.iter().find_map(|e| match e {
            egui::output::OutputEvent::FocusGained(i) => Some(i.clone()),
            _ => None,
        });
        assert_eq!(info.and_then(|i| i.selected), Some(b.id == pick.id), "{}: said selected only while its page shows", b.id);
    }
    frame(&ctx, &mut theme, &mut state, tab());
    assert_eq!(ctx.memory(|m| m.focused()), Some(Id::unique("nav_door")), "then the door");
    // The corner's press: Play's own page.
    let corner = drawn(&ctx, corner_id("play")).expect("Play's corner");
    click(&ctx, &mut theme, &mut state, corner.center());
    assert_eq!((Some(state.shell.active_page), state.shell.nav.realm.as_deref()), (rb::own_page(&menu, play).map(|b| b.page), None), "Play's corner opens Play's own page");
}

/// THE TOP LEFT SAYS EACH THING ONCE (13.19, the operator, 2026-12-18: "It also seems like the life
/// menu is still showing redundant buttons"; his screen showed Life's house and word, Back, Forward,
/// the Menu button and the path "H · Menu"): with the corners the top bar holds Back and Forward
/// alone, each half as wide again as it is tall, on a page and on a realm's table of contents; no
/// Menu button and no path. Help and How buttons show close System's table of contents and no other
/// realm's, so System's buttons end in More, which opens it (13.22). Closed while the keyboard was in
/// it, a table of contents gives the keyboard back to what opened it (More), which never takes it
/// while the table of contents still shows. A realm's table of contents draws
/// no "You are here" line (2026-12-19: its heading names the realm; the line named the page it was
/// opened over), and the two rows' and the one-row bar's Menu page still do.
/// Seen red 2026-12-18 with bar.rs drawing the Menu button and the path with the corners again:
/// "None: no nav_menu_button with the corners"; 2026-12-19 with mod.rs drawing the line with the
/// corners: "Some(\"life\"): no \"You are here:\" line on a realm's table of contents"; 2026-12-21 with
/// the keyboard given back to the corner: "closed, the keyboard goes back to System's More".
#[test]
fn the_top_left_says_each_thing_once() {
    use super::super::realm_buttons as rb;
    let (ctx, mut theme, _p) = app();
    let menu = navigation::menu();
    let bh = em::primary_button_height(&ctx, &theme);
    let not_drawn = [crate::gui::pages::menu::bar::MENU_BUTTON_ID, "nav_crumb_home", "nav_crumb_parent", "nav_crumb_more", "nav_crumb_current"];
    // "You are here: ...", the Menu page's line naming the page it was opened over.
    let here = tf("menu.you_are_here", &[("path", &String::new())]).trim_end().to_string();
    let says_where = |out: &egui::FullOutput| texts(out).iter().any(|(w, _)| w.starts_with(&here));
    let mut state = on_notes_from_apps();
    settle(&ctx, &mut theme, &mut state);
    for realm in [None, Some("life")] {
        if let Some(r) = realm {
            open_realm(&mut state, r);
            let out = settle(&ctx, &mut theme, &mut state);
            // Its heading names the realm and its corner is lit: no line naming Notes (the operator's
            // screen of 2026-12-18 read "You are here: Humanity · Chat" over Play's pages).
            assert!(!says_where(&out), "{realm:?}: no \"{here}\" line on a realm's table of contents");
        }
        for id in ["nav_back", "nav_forward"] {
            let r = drawn(&ctx, Id::unique(id)).unwrap_or_else(|| panic!("{realm:?}: {id} is drawn"));
            assert!((r.width() - bh * crate::gui::pages::menu::bar::ARROW_WIDE).abs() < 0.5 && (r.height() - bh).abs() < 0.5, "{realm:?}: {id} is half as wide again as it is tall: {r:?}");
        }
        for id in not_drawn {
            assert!(drawn(&ctx, Id::unique(id)).is_none(), "{realm:?}: no {id} with the corners");
        }
    }
    // Help and How buttons show close System's table of contents, and no other realm's.
    let help = Id::unique("menu_report_problem");
    let choices = Id::unique(("menu_radio", "nav.display_both"));
    assert!(drawn(&ctx, help).is_none() && drawn(&ctx, choices).is_none(), "not on Life's table of contents");
    open_realm(&mut state, "system");
    settle(&ctx, &mut theme, &mut state);
    assert!(drawn(&ctx, help).is_some(), "Help closes System's table of contents");
    assert!(drawn(&ctx, choices).is_some(), "and How buttons show");
    for r in &menu.realms {
        assert_eq!(rb::holds_chapters(&menu, r), r.id == "system", "{}: More always ends System's buttons, no other's", r.id);
    }
    // The keyboard: in System's table of contents, it stays there; Back gives it to System's More.
    let row = Id::unique(("menu_page_row", "settings"));
    ctx.memory_mut(|m| m.request_focus(row));
    settle(&ctx, &mut theme, &mut state);
    assert_eq!(ctx.memory(|m| m.focused()), Some(row), "nothing takes the keyboard while its table of contents shows");
    assert!(state.back());
    settle(&ctx, &mut theme, &mut state);
    assert_eq!(state.shell.active_page, GuiPage::Notes);
    assert_eq!(ctx.memory(|m| m.focused()), Some(rb::more_id("system")), "closed, the keyboard goes back to System's More");
    // Without the corners the Menu page keeps the line: it is the one place the two rows and the
    // one-row bar's Menu say where you were.
    for bar in [prefs::TopBar::Rows, prefs::TopBar::Menu] {
        let mut state = on_notes_from_apps();
        state.shell.nav.top_bar = Some(bar);
        crate::gui::pages::menu::open(&ctx, &mut state, false);
        let out = settle(&ctx, &mut theme, &mut state);
        assert!(says_where(&out), "{bar:?}: the Menu page says where you were");
    }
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
    assert_eq!((state.shell.active_page, lit(&menu, &state)), (GuiPage::Menu, None), "every page listed: no realm lit");
    for r in &menu.realms {
        for b in r.groups.iter().flat_map(|g| g.items.iter()) {
            assert!(drawn(&ctx, Id::unique(("menu_page_row", b.id.as_str()))).is_some(), "`{}` ({}) is listed", b.id, r.id);
        }
    }
}

/// THE CHAT BUTTON STANDS IN THE BOTTOM BAR ON ITS OWN BAND AT THE END OF SOCIETY'S CORNER (13.1: the
/// bell beside chat; 13.12, the operator: "the bell could be in a slanted sliver like the WIP badge";
/// 13.17: "the bell should just open chat"): a light cyan band (`realm_chat`) along Society's slanted
/// end, the button in its middle; the chat box opens up and to the left from there, its right edge on
/// the window's ("Like the button expands"). Seen red 2026-12-14 with escape_menu.rs `bell_rect`
/// still giving its top slot: "the bell is in the bottom bar: [[2526.0 11.0] - [2552.0 37.0]]"; the
/// band's part seen red the same day with the band left unpainted: "the band is the theme's
/// realm_chat" (then `realm_bell`).
#[test]
fn the_chat_button_stands_on_its_band_at_societys_end() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    let out = settle(&ctx, &mut theme, &mut state);
    let society = placed(&ctx, &theme, "society").cell;
    let button = ctx.memory(|m| m.area_rect(Id::unique("hos_chat_button"))).expect("the chat button is drawn");
    let bar = bottom_height(&ctx, &theme);
    assert!(button.top() >= TV.y - bar && button.bottom() <= TV.y, "the chat button is in the bottom bar: {button:?}");
    let band = chat_band(&ctx, &theme).expect("Society's corner has the chat button's band");
    assert_eq!((band[3], band[0]), (Pos2::new(society.left(), TV.y - bar), Pos2::new(society.left() - bar, TV.y)), "the band lies along Society's slanted end: {band:?}");
    assert!(band_rect(&band).contains(button.center()), "the chat button stands on its band: {button:?}, band {band:?}");
    let painted = shapes(&out).into_iter().any(|s| matches!(s, Shape::Path(p) if p.closed && p.points == band.to_vec() && p.fill == theme.realm_chat()));
    assert!(painted, "the band is the theme's realm_chat");
    // Its whole band takes the press, as the clock's, the door's and the WIP badge's do: a press at
    // the band's end, beside the button, opens the box (2026-12-17; seen red with the press on the
    // bell's own square alone: "a press at the band's end, beside the bell, opens the list").
    let mid = band_rect(&band);
    let beside = Pos2::new(mid.left() + 3.0, mid.center().y);
    assert!(!Rect::from_center_size(mid.center(), Vec2::splat(em::corner_size(&ctx, &theme))).contains(beside), "the press is beside the button, not on it");
    click(&ctx, &mut theme, &mut state, beside);
    assert!(state.chat.chat_box.open, "a press at the band's end, beside the button, opens the chat box");
    settle(&ctx, &mut theme, &mut state);
    let chat_box = ctx.memory(|m| m.area_rect(Id::unique("hos_chat_box"))).expect("the chat box opens");
    assert!(chat_box.bottom() <= button.top() + 0.5, "the box stands above the button's bar: {chat_box:?}, the button {button:?}");
    assert!((chat_box.right() - TV.x).abs() < 0.5, "the box's right edge is the window's: {chat_box:?}");
    assert!((chat_box.bottom() - (TV.y - bar)).abs() < 0.5, "the box stands on the bottom bar: {chat_box:?}, the bar {bar}");
    // Pressed again, the button closes it.
    click(&ctx, &mut theme, &mut state, button.center());
    assert!(!state.chat.chat_box.open, "a press on the button again closes the chat box");
}

/// THE TINT SPLITS ROUND THE CHAT BOX (13.17, the operator, 2026-12-18: "The chat would have the blue
/// facing inwards to the chat and the red of life would adjust to the edge of the expanded chat"): on
/// Notes (Life's) with the box open, Life's tint keeps off the box and runs along its edge, full just
/// outside it; inside the box Society's blue (the chat's realm) faces inward from its edges, full at
/// them, half half its depth in (`realm_area_depth` of the box's shorter side), clear in its middle.
/// The box's edge is the chat's colour too. Closed, Life's tint reaches the window's bottom right
/// again and no blue is drawn.
///
/// Seen red 2026-12-18 with the box left out of the shapes the page's tint keeps off: "Life's tint
/// keeps off the box: some at [2340.0 1152.0], the box [[2120.0 912.0] - [2560.0 1392.0]]".
#[test]
fn the_tint_splits_round_the_chat_box() {
    let (ctx, mut theme, _p) = app();
    let menu = crate::gui::navigation::menu();
    let full = theme.realm_area_alpha;
    let life = super::colour(&theme, &menu.realms[menu.realm_index("life").expect("Life")]);
    let blue = chat_colour(&theme).expect("a realm holds the Chat page");
    assert_eq!(blue, super::colour(&theme, &menu.realms[menu.realm_index("society").expect("Society")]), "the chat's colour is Society's");
    let mut state = on(GuiPage::Notes);
    state.chat.chat_box.open = true;
    let out = settle(&ctx, &mut theme, &mut state);
    let b = ctx.memory(|m| m.area_rect(Id::unique("hos_chat_box"))).expect("the chat box is drawn");
    assert_eq!(crate::gui::chat_box::edge_for_test(&theme, &state), blue, "the box's edge is the chat's colour");
    let outer = tints(&out);
    assert_eq!(outer.len(), 1, "one page tint");
    let m = &outer[0];
    assert!(m.vertices.iter().any(|v| v.color == life.gamma_multiply(full)), "Life's colour at full strength");
    for p in [b.center(), b.left_top() + Vec2::splat(4.0), b.right_bottom() - Vec2::splat(4.0)] {
        assert!(strength_at(m, p).is_none(), "Life's tint keeps off the box: some at {p:?}, the box {b:?}");
    }
    let depth = TV.x.min(TV.y) * theme.realm_area_depth;
    let off_left = Pos2::new(b.left() - 1.5, b.center().y);
    let got = strength_at(m, off_left);
    assert!(got.is_some_and(|g| (g - full * (1.0 - 1.5 / depth)).abs() < 0.012), "Life's tint full just left of the box: {got:?} at {off_left:?}");
    // The box's own tint: a mesh over the box exactly, in the chat's colour.
    let inner: Vec<egui::Mesh> = shapes(&out)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Mesh(m) if !m.vertices.is_empty() && (m.calc_bounds().min - b.min).length() < 0.01 && (m.calc_bounds().max - b.max).length() < 0.01 => Some((*m).clone()),
            _ => None,
        })
        .collect();
    assert_eq!(inner.len(), 1, "one tint inside the box");
    let i = &inner[0];
    assert!(i.vertices.iter().any(|v| v.color == blue.gamma_multiply(full)), "the chat's blue at full strength at the box's edges");
    let in_depth = b.width().min(b.height()) * theme.realm_area_depth;
    let near = |p: Pos2, want: f32, what: &str| {
        let got = strength_at(i, p);
        assert!(got.is_some_and(|g| (g - want).abs() < 0.012), "{what}: strength {got:?} at {p:?}, wanted {want:.3}");
    };
    near(Pos2::new(b.left() + 0.5, b.center().y), full * (1.0 - 0.5 / in_depth), "full at the box's left edge, inside");
    near(Pos2::new(b.center().x, b.top() + in_depth / 2.0), full / 2.0, "half half its depth below the box's top");
    assert!(strength_at(i, b.center()).is_none_or(|g| g == 0.0), "clear in the box's middle");
    // Closed: no blue, and Life's tint reaches the window's bottom right corner region again.
    state.chat.chat_box.open = false;
    let out = settle(&ctx, &mut theme, &mut state);
    assert!(!shapes(&out).into_iter().any(|s| matches!(s, Shape::Mesh(m) if (m.calc_bounds().min - b.min).length() < 0.01)), "closed, no tint inside where the box stood");
    let m = &tints(&out)[0];
    let p = Pos2::new(b.left() - 1.5, b.center().y);
    assert!(strength_at(m, p).is_none_or(|g| g < full * 0.5), "closed, the tint no longer runs along the box's edge: {:?} at {p:?}", strength_at(m, p));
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

/// THE CORNERS' WORDS AND ICONS ARE WHITE AND STAND OUT (13.12, the operator: "Let's do white text
/// on all text by default so they're all consistent looking"): the theme's `realm_ink`, white, on every
/// corner, at WCAG's 4.5 to 1 on the full colours (the slanted words sit on them) and 3 to 1 on the
/// dimmed ones (the icon), in the shipped theme and the defaults; the two bands, yellow and light
/// cyan, take the ink that stands out on them. Seen red 2026-12-14 (rung 1's form, the ink picked per
/// colour, with `ink_on` always light: "the ink on realm_life is 3.1 to 1"); in this form the same day
/// with the shipped theme's System put back to rung 1's light grey: "the shipped theme: white on
/// realm_system is 1.9 to 1". A light theme keeps it white (2026-12-17: the ink was `text_strong`,
/// black there, 2.6 to 1 on Society's blue; seen red with `ink` put back to `text_strong`: "a light
/// theme: the corners' ink is white").
#[test]
fn the_ink_on_each_corner_is_white_and_stands_out() {
    let mut light = load_theme();
    light.text_strong = (0.0, 0.0, 0.0, 1.0);
    light.bg_card = (0.96, 0.96, 0.96, 1.0);
    assert_eq!(ink(&light), Color32::WHITE, "a light theme: the corners' ink is white");
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", crate::gui::theme::default_theme())] {
        assert_eq!(ink(&theme), Color32::WHITE, "{whose}: white on every corner");
        for (name, full) in [("realm_life", theme.realm_life()), ("realm_system", theme.realm_system()), ("realm_play", theme.realm_play()), ("realm_society", theme.realm_society())] {
            let r = contrast(ink(&theme), full);
            assert!(r >= 4.5, "{whose}: white on {name} is {r:.1} to 1");
            let dim = full.lerp_to_gamma(theme.bg_card(), DIM);
            let r = contrast(ink(&theme), dim);
            assert!(r >= 3.0, "{whose}: white on dimmed {name} is {r:.1} to 1");
        }
        for (name, band) in [("warning", theme.warning()), ("realm_chat", theme.realm_chat()), ("realm_clock", theme.realm_clock()), ("realm_door", theme.realm_door())] {
            let r = contrast(ink_on(band, theme.text_strong(), theme.text_on_accent()), band);
            assert!(r >= 4.5, "{whose}: the band's ink on {name} is {r:.1} to 1");
            let r = contrast(Theme::ink_on(band), band);
            assert!(r >= 4.5, "{whose}: the band icon's ink on {name} is {r:.1} to 1");
        }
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

/// THE CORNERS ASK FOR ONE FRAME A SECOND, FOR THE CLOCK, AND COST LITTLE. An idle frame with the
/// corners drawn asks egui for nothing sooner than the clock's next second (13.14; before the clock,
/// for nothing at all), so an app left alone on a page draws once a second. The time is a guard against a blow-up (a file read or a
/// parse each frame, a layout egui does not keep), not 13.8's budget of 0.1 ms, which is for the
/// release build: tests run unoptimized, where egui itself is several times slower (the first run
/// here, 2026-12-14, beside other compiles: fastest 0.408 ms, median 0.463). Seen red 2026-12-14
/// with a `ctx.request_repaint()` put into `draw`: "an idle frame with the corners asks for no
/// repaint: 0ns" (the fastest frame that run: 0.287 ms); in this form 2026-12-15 with the clock's
/// frame request taken out: "an idle frame with the corners asks for one frame, at the clock's next
/// second: 18446744073709551615.999999999s".
#[test]
fn the_corners_ask_for_one_frame_a_second_and_cost_little() {
    let _pin = Pinned::at(PINNED);
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let mut ms: Vec<f64> = Vec::new();
    let mut idle = std::time::Duration::ZERO;
    for _ in 0..200 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), ..Default::default() };
        let mut took = 0.0;
        let out = ctx.run_pass(input, |ctx| {
            let t0 = std::time::Instant::now();
            draw_first(ctx, &theme, &mut state);
            let first = t0.elapsed();
            let end = crate::gui::pages::menu::bar::draw(ctx, &theme, &mut state);
            let t1 = std::time::Instant::now();
            draw(ctx, &theme, &mut state, end);
            took = (first + t1.elapsed()).as_secs_f64() * 1000.0;
        });
        idle = out.viewport_output.get(&egui::ViewportId::ROOT).map_or(std::time::Duration::MAX, |v| v.repaint_delay);
        ms.push(took);
    }
    ms.sort_by(f64::total_cmp);
    let (best, median) = (ms[0], ms[ms.len() / 2]);
    println!("the four corners, 2560x1440: fastest {best:.3} ms a frame, median {median:.3} (test build)");
    // 6 ms: a blow-up is several times the frame (a file read or a parse each frame), while a test
    // build beside other sessions' compiles runs up to half again slower than alone (alone 1.08 ms,
    // 2026-12-17; beside them 1.571 in v0.1591.0's release run and 1.648 the day before, both over
    // the old 1.5 and both passing run alone, recorded FLAKY). Since 2026-12-21 every page is a
    // button there (13.22: about fifty, not five): 2.198 alone, 3.181 beside them.
    assert!(best < 6.0, "the corners took {best:.3} ms on their fastest frame of 200 (median {median:.3}): a blow-up");
    // Held to a whole second, the clock's next one is a second away.
    assert!(idle <= std::time::Duration::from_secs(1) && idle > std::time::Duration::from_millis(900), "an idle frame with the corners asks for one frame, at the clock's next second: {idle:?}");
    // The tint's mesh alone (13.13), round the shapes the corners stand on over Notes.
    let shapes = frame_shapes(&ctx, &theme, &crate::gui::navigation::menu(), TV.x * 0.2);
    let screen = Rect::from_min_size(Pos2::ZERO, TV);
    let mut tint: Vec<f64> = (0..200)
        .map(|_| {
            let t0 = std::time::Instant::now();
            std::hint::black_box(vignette_mesh(screen, &shapes, theme.realm_life(), theme.realm_area_alpha, TV.y * theme.realm_area_depth));
            t0.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    tint.sort_by(f64::total_cmp);
    let m = vignette_mesh(screen, &shapes, theme.realm_life(), theme.realm_area_alpha, TV.y * theme.realm_area_depth);
    println!("the tint's mesh: fastest {:.3} ms, median {:.3}, {} points, {} triangles (test build)", tint[0], tint[100], m.vertices.len(), m.indices.len() / 3);
    // 0.31 ms when written (2026-12-15, a busy machine). With two rows in the top sections (13.22) it
    // has twice as much edge to run along: 0.793 alone, 1.1 to 1.3 beside other sessions' compiles. The ceiling catches a blow-up, not noise.
    assert!(tint[0] < 2.0, "the tint's mesh took {:.3} ms on its fastest of 200: a blow-up", tint[0]);
}

// ── 13.11: the operator's colours, the sections, the WIP badge (2026-12-14) ─────────────────────

/// Every shape of a pass, with its `Vec`s opened.
fn shapes(out: &egui::FullOutput) -> Vec<Shape> {
    fn open(s: &Shape, into: &mut Vec<Shape>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|s| open(s, into)),
            s => into.push(s.clone()),
        }
    }
    let mut all = Vec::new();
    for c in &out.shapes {
        open(&c.shape, &mut all);
    }
    all
}

/// The sections' edges in a pass: open lines of three points that start where a section's inner side
/// meets the window's edge ([`inner_edge`]; a chevron of an arrow button starts nowhere near one).
fn edges(ctx: &egui::Context, theme: &Theme, out: &egui::FullOutput) -> Vec<(Vec<Pos2>, egui::epaint::PathStroke)> {
    let starts = Corner::ALL.map(|c| inner_edge(ctx, theme, c));
    let on_edge = |p: Pos2| starts.iter().any(|s| (p - *s).length() < 0.01);
    shapes(out)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Path(p) if !p.closed && p.points.len() == 3 && on_edge(p.points[0]) => Some((p.points, p.stroke)),
            _ => None,
        })
        .collect()
}

/// The words drawn in a pass, each with where.
fn texts(out: &egui::FullOutput) -> Vec<(String, Rect)> {
    shapes(out)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Text(t) => Some((t.galley.text().to_string(), t.visual_bounding_rect())),
            _ => None,
        })
        .collect()
}

/// THE CORNERS' COLOURS ARE THE OPERATOR'S (13.11, 2026-12-14: "The play button should be green and
/// the chat should be blue. Settings is gray."), in the shipped theme and in the defaults: Life red,
/// System grey, Play green, Society blue (not the cyan rung 1 shipped), and the chat button's band light
/// cyan (13.12: "Lighter cyan color that pairs with colorblindness?"). Seen red 2026-12-14 with
/// data/gui/theme.ron's `realm_play` put back to rung 1's blue: "the shipped theme: Play is green:
/// (68, 119, 170)".
#[test]
fn the_realm_colours_are_the_operators() {
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", crate::gui::theme::default_theme())] {
        let rgb = |c: Color32| (c.r() as i32, c.g() as i32, c.b() as i32);
        let (r, g, b) = rgb(theme.realm_life());
        assert!(r > g + 60 && r > b + 60, "{whose}: Life is red: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_system());
        assert!(r == g && g == b, "{whose}: System is grey: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_play());
        assert!(g > r + 60 && g > b + 60, "{whose}: Play is green: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_society());
        assert!(b > r + 60 && b > g + 40, "{whose}: Society is blue, not cyan: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_chat());
        assert!(g > r + 60 && b > r + 60 && g + b > 380, "{whose}: the chat button's band is light cyan: {:?}", (r, g, b));
        // 13.14: the clock's band a lighter partner of Life's red, the door's of Play's green.
        let (r, g, b) = rgb(theme.realm_clock());
        assert!(r > g + 60 && r > b + 60 && r + g + b > 550, "{whose}: the clock's band is light pink: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_door());
        assert!(g >= r && g > b + 100 && r + g > 350, "{whose}: the door's band is light pear: {:?}", (r, g, b));
    }
}

/// EACH CORNER'S SECTION ENDS AT 45 DEGREES BACK TO THE WINDOW'S EDGE (13.11: "end after \"Notes\"
/// and curve up in a 45 degree angle"), in all four corners: its inner side runs `reach` along the
/// bar, then turns away from its corner, the bar's height across for the bar's height up or down, so
/// its side along the window is the longer; the WIP band lies along the outside of that slant, its
/// far side parallel to it. Seen red 2026-12-14 with the window-edge end put at `reach` (a square
/// end): "the TopLeft section's end is at 45 degrees: [0.0 -48.0]".
#[test]
fn each_corners_section_ends_at_45_degrees() {
    let screen = Rect::from_min_size(Pos2::ZERO, TV);
    let (bar, reach, w) = (48.0, 300.0, 30.0);
    for c in Corner::ALL {
        let s = section(screen, c, bar, reach);
        let p = triangle(screen, c, 1.0)[0];
        assert_eq!(s[0], p, "the {c:?} section starts in its corner");
        assert!((s[3].y - s[2].y).abs() < 0.01 && ((s[3].y - p.y).abs() - bar).abs() < 0.01, "the {c:?} inner side is the bar's edge: {s:?}");
        assert!(((s[2].x - s[3].x).abs() - reach).abs() < 0.01, "the {c:?} inner side is `reach` long: {s:?}");
        let slant = s[1] - s[2];
        assert!((slant.x.abs() - bar).abs() < 0.01 && (slant.y.abs() - bar).abs() < 0.01, "the {c:?} section's end is at 45 degrees: {slant:?}");
        assert!((s[1].y - p.y).abs() < 0.01, "the {c:?} end reaches the window's edge: {s:?}");
        assert!((s[1].x - p.x).abs() > (s[2].x - p.x).abs(), "the {c:?} end turns away from its corner: {s:?}");
        let band = sliver(&s, c, w);
        assert_eq!((band[0], band[3]), (s[1], s[2]), "the {c:?} band's inner side is the slant");
        assert!(((band[1] - band[0]).x.abs() - w).abs() < 0.01 && (band[1] - band[0]).y == 0.0, "the {c:?} band is {w} wide: {band:?}");
        assert_eq!(band[2] - band[1], band[3] - band[0], "the {c:?} band's far side is parallel to the slant");
        assert!((band[1].x - p.x).abs() > (band[0].x - p.x).abs(), "the {c:?} band is outside the slant: {band:?}");
    }
}

/// THE BARS HOLD THE CORNERS' SECTIONS, NOT A LINE ACROSS (13.11: "What if we got rid of the full
/// line and instead added slanted end caps to the life/play/etc. sections"): nothing runs the width
/// of either bar, both are the page's own colour, the top-left section ends just after Forward (the
/// breadcrumb's last word until 13.19), on Notes and on Wallet alike, the bottom-right one
/// ends at the first of its buttons (its corner's word until 13.22), and every section's edge is its realm's full colour at the active width,
/// lit or not (13.13: "The corner widgets should all have active borders where the vignette runs
/// along"; "In a couple shots the play button has no border just showing the text"). Seen red
/// 2026-12-15 with Play's edge dimmed again: "Notes: play's edge is its full colour at the active
/// width (lit: false)", left: (1.0, #14_4C_1D_FF). Seen red 2026-12-14 with the top menu's RGB line
/// drawn under the bar with the corners again: "a line runs across a bar"; and with the bottom-right
/// section reaching 40 points past its word: "Notes: the bottom-right section ends at its corner's
/// word (the bell has a band of its own): [[2560.0 1392.0], [2412.1 1392.0], [2364.1 1440.0]]",
/// left: 2412.125.
#[test]
fn the_bars_hold_sections_not_a_line_across() {
    let (ctx, mut theme, _p) = app();
    let menu = crate::gui::navigation::menu();
    for page in [GuiPage::Notes, GuiPage::Wallet] {
        let mut state = on(page);
        let out = settle(&ctx, &mut theme, &mut state);
        let (top, bottom) = (top_height(&ctx, &theme), bottom_height(&ctx, &theme));
        for s in shapes(&out) {
            let r = s.visual_bounding_rect();
            let in_a_bar = r.center().y <= top + 4.0 || r.center().y >= TV.y - bottom - 4.0;
            assert!(!(in_a_bar && r.width() >= TV.x * 0.9 && r.height() <= 4.0), "a line runs across a bar: {r:?}");
            if let Shape::Rect(rs) = &s {
                if rs.rect.width() >= TV.x * 0.9 && (rs.rect.top() == 0.0 || rs.rect.bottom() == TV.y) && rs.rect.height() <= top.max(bottom) + 0.5 {
                    assert_eq!(rs.fill, theme.bg_primary(), "the bars are the page's own colour: {:?}", rs.rect);
                }
            }
        }
        let edges = edges(&ctx, &theme, &out);
        let start = |c: Corner| inner_edge(&ctx, &theme, c);
        let points: Vec<&Vec<Pos2>> = edges.iter().map(|(e, _)| e).collect();
        assert_eq!(edges.len(), 4, "{page:?}: each corner's section has its edge: {points:?}");
        let last = drawn(&ctx, Id::unique("nav_forward")).expect("Forward");
        let life = edges.iter().find(|(e, _)| e[0] == start(Corner::TopLeft)).expect("the top-left section's edge");
        let turn = life.0[1].x - last.right();
        assert!(turn > 0.0 && turn <= 12.0, "{page:?}: the top-left section ends just after Forward: {:?}, Forward {last:?}", life.0);
        assert_eq!(life.0[2], Pos2::new(life.0[1].x + start(Corner::TopLeft).y, 0.0), "{page:?}: and turns up at 45 degrees to the window's top");
        let society = edges.iter().find(|(e, _)| e[0] == start(Corner::BottomRight)).expect("the bottom-right section's edge");
        let cell = placed(&ctx, &theme, "society").cell;
        assert_eq!(society.0[1].x, cell.left(), "{page:?}: the bottom-right section ends at the first of its buttons (the chat button has a band of its own): {:?}", society.0);
        // Every edge, the lit realm's and the rest: its realm's full colour at the active width.
        let lit = lit(&menu, &state);
        for (i, r) in menu.realms.iter().enumerate() {
            let (_, stroke) = edges.iter().find(|(e, _)| e[0] == start(r.corner)).unwrap_or_else(|| panic!("{}'s edge", r.id));
            let colour = match &stroke.color {
                egui::epaint::ColorMode::Solid(c) => *c,
                _ => panic!("{}'s edge is one colour", r.id),
            };
            assert_eq!((stroke.width, colour), (theme.nav_active_border_width, super::colour(&theme, r)), "{page:?}: {}'s edge is its full colour at the active width (lit: {})", r.id, lit == Some(i));
        }
        assert_eq!(lit, menu.realm_index("life"), "{page:?} is Life's");
    }
}

/// THE WIP BADGE STANDS ON THE SLANTED END OF SYSTEM'S SECTION AND OPENS THE WARNING (13.11: "Have the
/// text just be WIP and the background/border yellow ... Hovering/clicking on it could bring up a
/// popup with the exact warning and a button leading to the library page"): left of System's corner,
/// the bar's height, the letters WIP on it; a press opens the warning's sentence under it, What this
/// means opens the Library on the warning's page and closes it, and Escape or a click outside closes
/// it too. Shown on every version before 1.0, as the strip is. Its letters lie along the slant (13.13:
/// "Can we also rotate the wip text 45 degrees so it looks in line with its spot?"). Seen red
/// 2026-12-14 with a press leaving it shut: "a press opens the warning"; the letters' part
/// 2026-12-15 with them left level: "the letters lie along the slant, 45 degrees down to the right:
/// Some(0.0)".
#[test]
fn the_wip_badge_stands_on_systems_end_and_opens_the_warning() {
    use super::super::wip_badge;
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    state.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
    let out = settle(&ctx, &mut theme, &mut state);
    let badge = drawn(&ctx, Id::unique("nav_wip_badge"));
    assert_eq!(badge.is_some(), crate::gui::bottom_strip::wip_shown(crate::gui::VERSION), "the badge shows exactly when the warning does");
    let Some(badge) = badge else { return };
    let system = placed(&ctx, &theme, "system").cell;
    let bar = section_height(&ctx, &theme, &navigation::menu(), Corner::TopRight);
    assert!(badge.right() <= system.left() && badge.right() > system.left() - bar, "on the slanted end left of System's section: {badge:?}, System {system:?}");
    assert!(badge.top() == 0.0 && (badge.bottom() - bar).abs() < 0.5, "its section's height: {badge:?}");
    let letters = humanity_core::i18n::t("wip.badge");
    assert!(texts(&out).iter().any(|(s, r)| s == letters && badge.contains(r.center())), "the letters {letters:?} are on it");
    let turned = shapes(&out).into_iter().find_map(|s| match s {
        Shape::Text(t) if t.galley.text() == letters => Some(t.angle),
        _ => None,
    });
    assert!(turned.is_some_and(|a| (a - std::f32::consts::FRAC_PI_4).abs() < 0.01), "the letters lie along the slant, 45 degrees down to the right: {turned:?}");
    // A press opens the warning under it, with its sentence.
    click(&ctx, &mut theme, &mut state, badge.center());
    let out = settle(&ctx, &mut theme, &mut state);
    assert!(wip_badge::is_open(&ctx), "a press opens the warning");
    let popup = ctx.memory(|m| m.area_rect(Id::unique("nav_wip_popup"))).expect("the warning is drawn");
    assert!(popup.top() >= bar && popup.left() >= 0.0 && popup.right() <= TV.x, "under the bar, on the window: {popup:?}");
    let inside: String = texts(&out).into_iter().filter(|(_, r)| popup.contains(r.center())).map(|(s, _)| s).collect::<Vec<_>>().join(" ");
    // Drawn with its glossary mark (glossary_words), so its plain words are what shows.
    let line = humanity_core::i18n::plain(humanity_core::i18n::t_marked("wip.line"));
    assert!(inside.contains(&line), "the warning's own sentence, {line:?}, is in it: {inside:?}");
    // Escape closes it; so does a click outside it.
    let esc = egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::default() };
    frame(&ctx, &mut theme, &mut state, vec![esc]);
    assert!(!wip_badge::is_open(&ctx), "Escape closes the warning");
    click(&ctx, &mut theme, &mut state, badge.center());
    assert!(wip_badge::is_open(&ctx), "it opens again");
    click(&ctx, &mut theme, &mut state, Pos2::new(TV.x * 0.5, TV.y * 0.6));
    assert!(!wip_badge::is_open(&ctx), "a click outside closes it");
    // What this means opens the Library on the warning's page.
    click(&ctx, &mut theme, &mut state, badge.center());
    let out = settle(&ctx, &mut theme, &mut state);
    let more = humanity_core::i18n::t("wip.more");
    let at = texts(&out).into_iter().find(|(s, r)| s == more && popup.contains(r.center())).map(|(_, r)| r.center()).expect("What this means is in the warning");
    click(&ctx, &mut theme, &mut state, at);
    assert_eq!(state.shell.active_page, GuiPage::Library, "What this means opens the Library");
    assert_eq!(crate::gui::pages::library::shown_doc(&state).as_deref(), Some(crate::gui::bottom_strip::DETAILS_SLUG), "on the warning's page");
    assert!(!wip_badge::is_open(&ctx), "and the warning closes");
}

/// WITH THE CORNERS THE STRIP GIVES WAY TO THE BADGE (13.11: "That way we can get rid of the big
/// yellow bar but, still have the WIP logo always present"): no warning strip on a page the corners
/// draw on; the title screen keeps it, and so do the other top bars. Seen red 2026-12-14 with the
/// strip drawn whatever the top bar: "with the corners, the strip gives way to the badge".
#[test]
fn with_the_corners_the_strip_gives_way_to_the_badge() {
    let (ctx, theme, _p) = app();
    let strip = |state: &mut GuiState| {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| crate::gui::bottom_strip::draw_at(ctx, &theme, state, "0.9.0", 0));
        shapes(&out).iter().any(|s| matches!(s, Shape::Rect(r) if r.fill == theme.warning_bg()))
    };
    let mut state = on(GuiPage::Notes);
    state.shell.onboarding_complete = true;
    assert!(!strip(&mut state), "with the corners, the strip gives way to the badge");
    state.shell.nav.top_bar = Some(prefs::TopBar::Rows);
    assert!(strip(&mut state), "with the two rows, the strip shows");
    state.shell.nav.top_bar = Some(prefs::TopBar::Menu);
    assert!(strip(&mut state), "with the one-row bar, the strip shows");
    let mut title = on(GuiPage::Title);
    title.shell.onboarding_complete = true;
    assert!(strip(&mut title), "on the title screen the strip shows, the corners chosen or not");
}

// ── 13.12: the page's tint, the lit word's colour cycle (2026-12-14) ────────────────────────────

/// The tints in a pass: meshes that reach all four of the window's edges.
fn tints(out: &egui::FullOutput) -> Vec<egui::Mesh> {
    shapes(out)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Mesh(m) if !m.vertices.is_empty() && (m.calc_bounds().min - Pos2::ZERO).length() < 0.01 && (m.calc_bounds().max - TV.to_pos2()).length() < 0.01 => Some((*m).clone()),
            _ => None,
        })
        .collect()
}

/// How strong the tint `m` is at `p`: its colour's alpha there, 0 to 1 (premultiplied, so the
/// strength the theme asked for), or None where no part of it lies.
fn strength_at(m: &egui::Mesh, p: Pos2) -> Option<f32> {
    let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
    for t in m.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize]);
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

/// THE TINT RUNS TO THE WINDOW'S EDGES AND ROUND THE CORNERS (13.12, the operator: "We can also add a
/// vignette to the interior window area of the color of the page"; 13.13: "that vignette should be
/// into those black bar spots so the window looks fuller. The vignette should adjust to fit the corner
/// widget shape/size"): one tint in the lit realm's colour, Life's on Notes and System's on Settings,
/// at the theme's `realm_area_alpha` at the window's edges, in the bars between the sections too, and
/// along every corner's border (each section's inner side, each band's far side: since 13.14 every
/// slant holds a band, the clock and the door on the left ones); half
/// that half its depth in (`realm_area_depth` of the window's shorter side); nothing on a section or
/// a band; none with every page listed (no realm lit), none at strength 0. Seen red 2026-12-14 with
/// the tint left undrawn: "one tint round the page between the bars", left: 0, right: 1; in this form
/// 2026-12-15 with the tint kept between the bars: "Notes: one tint, reaching all four of the window's
/// edges", left: 0; and with the cells left uncut: "Notes: full just off a section's inner side:
/// strength Some(0.15747549) at [244.4 49.5], wanted 0.178"; and with the door's band left out of
/// what it keeps off (13.14): "Notes: full just beyond a band: strength Some(0.15483661) at [170.9
/// 1416.0], wanted 0.179".
#[test]
fn the_tint_runs_to_the_windows_edges_and_round_the_corners() {
    use super::super::wip_badge;
    let (ctx, mut theme, _p) = app();
    let menu = crate::gui::navigation::menu();
    let full = theme.realm_area_alpha;
    let depth = TV.x.min(TV.y) * theme.realm_area_depth;
    for (page_id, realm) in [(GuiPage::Notes, "life"), (GuiPage::Settings, "system")] {
        let mut state = on(page_id);
        let out = settle(&ctx, &mut theme, &mut state);
        let found = tints(&out);
        assert_eq!(found.len(), 1, "{page_id:?}: one tint, reaching all four of the window's edges");
        let m = &found[0];
        let colour = super::colour(&theme, &menu.realms[menu.realm_index(realm).expect("the realm")]);
        assert!(m.vertices.iter().any(|v| v.color == colour.gamma_multiply(full)), "{page_id:?}: {realm}'s colour at full strength at the edges");
        let near = |p: Pos2, want: f32, what: &str| {
            let got = strength_at(m, p);
            assert!(got.is_some_and(|g| (g - want).abs() < 0.012), "{page_id:?}: {what}: strength {got:?} at {p:?}, wanted {want:.3}");
        };
        let clear = |p: Pos2, what: &str| assert!(strength_at(m, p).is_none(), "{page_id:?}: nothing on {what}, at {p:?}");
        near(Pos2::new(1.0, TV.y / 2.0), full, "full at the window's left edge");
        near(Pos2::new(depth / 2.0, TV.y / 2.0), full / 2.0, "half half its depth in from the window's left edge");
        assert!(strength_at(m, Pos2::new(TV.x / 2.0, TV.y / 2.0)).is_none_or(|g| g == 0.0), "{page_id:?}: clear in the window's middle");
        // Each section: full just off its inner side and its bare slant, nothing on it.
        let edges = edges(&ctx, &theme, &out);
        let edge_of = |c: Corner| edges.iter().find(|(e, _)| e[0] == inner_edge(&ctx, &theme, c)).unwrap_or_else(|| panic!("the {c:?} section's edge"));
        assert_eq!(edges.len(), 4, "{page_id:?}: four sections' edges");
        for (e, _) in &edges {
            let top = e[0].y < TV.y / 2.0;
            let off = if top { 1.5 } else { -1.5 };
            let side = Pos2::new((e[0].x + e[1].x) / 2.0, e[0].y);
            near(side + Vec2::new(0.0, off), full * (1.0 - 1.5 / depth), "full just off a section's inner side");
            clear(side - Vec2::new(0.0, 2.0 * off), "a section");
        }
        // Half its depth below Life's section, half the strength. Since 13.19 the section holds Back and
        // Forward alone, narrower than the tint's depth, so the point is taken three quarters along its
        // inner side, where the section is plainly nearer than the window's left edge (the mesh's cells,
        // half the depth across, blend the two where they are about as near: at the middle, 0.105 for
        // 0.090).
        let life = edge_of(Corner::TopLeft);
        let under = Pos2::new(life.0[0].x + (life.0[1].x - life.0[0].x) * 0.75, life.0[0].y + depth / 2.0);
        assert!(under.x > depth / 2.0, "{page_id:?}: the section is nearer than the left edge at {under:?}");
        near(under, full / 2.0, "half half its depth below Life's section");
        // The bands: full just beyond the far side, nothing on them.
        let (system, play) = (edge_of(Corner::TopRight), edge_of(Corner::BottomLeft));
        let mut bands = vec![
            chat_band(&ctx, &theme).expect("the chat button's band"),
            super::super::clock::band(&ctx, &theme, &[Pos2::ZERO, life.0[2], life.0[1], life.0[0]]),
            super::super::door::band(&ctx, &theme, &[Pos2::new(0.0, TV.y), play.0[2], play.0[1], play.0[0]]),
        ];
        if wip_badge::shown() {
            bands.push(wip_badge::band(&ctx, &theme, &[Pos2::new(TV.x, 0.0), system.0[2], system.0[1], system.0[0]]));
        }
        // Between the two sections of each bar, their bands past: full to the window's edge.
        for (top, y) in [(true, 1.0), (false, TV.y - 1.0)] {
            let xs = |left: bool| bands.iter().filter(move |b| (b[0].y < TV.y / 2.0) == top && (b[0].x < b[1].x) == left).flat_map(|b| b.iter().map(|p| p.x));
            let (from, to) = (xs(true).fold(0.0_f32, f32::max), xs(false).fold(TV.x, f32::min));
            assert!(to - from >= 8.0, "{page_id:?}: the bar shows between its sections: {from} to {to}");
            near(Pos2::new((from + to) / 2.0, y), full, "full at the window's edge, in the bar between the sections");
        }
        for b in bands {
            let (near_mid, far_mid) = (b[0] + (b[3] - b[0]) * 0.5, b[1] + (b[2] - b[1]) * 0.5);
            let away = (far_mid.x - near_mid.x).signum();
            near(far_mid + Vec2::new(2.0 * away, 0.0), full * (1.0 - std::f32::consts::SQRT_2 / depth), "full just beyond a band");
            clear(near_mid + (far_mid - near_mid) * 0.5, "a band");
        }
    }
    let mut state = on(GuiPage::Notes);
    crate::gui::pages::menu::open(&ctx, &mut state, false);
    let out = settle(&ctx, &mut theme, &mut state);
    assert!(tints(&out).is_empty(), "every page listed, no realm lit: no tint");
    theme.realm_area_alpha = 0.0;
    let mut state = on(GuiPage::Notes);
    let out = settle(&ctx, &mut theme, &mut state);
    assert!(tints(&out).is_empty(), "at strength 0: no tint");
}

/// THE TINT IS CUT ROUND A SLANTED CORNER'S TRIANGLE (13.13: "The vignette should adjust to fit the
/// corner widget shape/size"): with the words set slanted, each corner's triangle reaches over the
/// page's corner; the tint lies on none of it and is full along its slope. Seen red 2026-12-15 with
/// the cells left uncut: "nothing on the TopLeft triangle".
#[test]
fn the_tint_is_cut_round_a_slanted_corners_triangle() {
    let screen = Rect::from_min_size(Pos2::ZERO, TV);
    let (side, depth, full) = (150.0, 170.0, 0.2);
    let shapes: Vec<Vec<Pos2>> = Corner::ALL.iter().map(|&c| triangle(screen, c, side).to_vec()).collect();
    let m = vignette_mesh(screen, &shapes, Color32::RED, full, depth);
    for c in Corner::ALL {
        let t = triangle(screen, c, side);
        let middle = Pos2::new((t[0].x + t[1].x + t[2].x) / 3.0, (t[0].y + t[1].y + t[2].y) / 3.0);
        assert!(strength_at(&m, middle).is_none(), "nothing on the {c:?} triangle");
        let off = t[1] + (t[2] - t[1]) * 0.5 + inward(c).normalized() * 2.0;
        let got = strength_at(&m, off);
        assert!(got.is_some_and(|g| (g - full * (1.0 - 2.0 / depth)).abs() < 0.005), "full just off the {c:?} triangle's slope: {got:?}");
    }
    for t in m.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize].pos);
        if ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() < 0.1 {
            continue;
        }
        let centre = Pos2::new((a.x + b.x + c.x) / 3.0, (a.y + b.y + c.y) / 3.0);
        assert!(shapes.iter().all(|s| polygon_distance(s, centre) > 0.0), "a part of the tint lies on a triangle: {a:?} {b:?} {c:?}");
    }
}

/// THE LIT CORNER'S WORD TAKES THE MENU'S CHANNELING COLOUR (13.12, the operator: "The active page
/// text and/or icon could also do the animated RGB effect"): with the RGB cycle it changes with the
/// clock and always reads at 4.5 to 1 on its section; with the animation solid, or animations off,
/// it is white. Seen red 2026-12-14 with `lit_word` giving white whatever the theme: "the lit word
/// cycles: 1 colours over 4 moments".
#[test]
fn the_lit_corners_word_cycles_and_stays_readable() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let bar = em::primary_height(&ctx, &theme);
    let words = humanity_core::i18n::t("realm.life");
    let mut word_at = |theme: &Theme, time: f64| -> Color32 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), time: Some(time), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| {
            crate::gui::history::frame(ctx, &mut state);
            em::draw_nav_bar(ctx, theme, &mut state);
        });
        shapes(&out)
            .into_iter()
            .find_map(|s| match s {
                Shape::Text(t) if t.galley.text() == words && t.pos.x < TV.x * 0.25 && t.pos.y < bar => Some(t.galley.job.sections[0].format.color),
                _ => None,
            })
            .unwrap_or_else(|| {
                let near: Vec<(String, Rect)> = texts(&out).into_iter().filter(|(_, r)| r.left() < TV.x * 0.25 && r.top() < bar).collect();
                panic!("Life's word is drawn in its corner; the words there: {near:?}")
            })
    };
    theme.animations_enabled = true;
    theme.nav_active_border_animation = crate::gui::theme::anim::RGB_CYCLE;
    theme.nav_separator_animation_speed = 1.0;
    // The clock only moves forward, past settle's frames: egui fades an Area in from when it became
    // visible (egui's area.rs), so a clock set back gives the corners no opacity and nothing is drawn.
    let seen: Vec<Color32> = [100.0, 101.0, 102.0, 103.0].iter().map(|&t| word_at(&theme, t)).collect();
    for c in &seen {
        let r = contrast(*c, theme.bg_card());
        assert!(r >= 4.5, "the lit word {c:?} reads at {r:.1} to 1 on its section");
    }
    let mut distinct = seen.clone();
    distinct.dedup();
    assert!(distinct.len() >= 3, "the lit word cycles: {} colours over {} moments", distinct.len(), seen.len());
    theme.nav_active_border_animation = crate::gui::theme::anim::SOLID;
    assert_eq!(word_at(&theme, 104.0), theme.text_strong(), "a solid animation leaves it white");
    theme.nav_active_border_animation = crate::gui::theme::anim::RGB_CYCLE;
    theme.animations_enabled = false;
    assert_eq!(word_at(&theme, 105.0), theme.text_strong(), "animations off leave it white");
}

// ── 13.14: the clock on Life's end, the door into the world on Play's (2026-12-15) ───────────────

/// 2026-12-15 14:03:09 UTC, the time the clock is held to.
const PINNED: i64 = 1_797_343_389;

/// The clock held to one time on this thread while it lives (clock.rs `pin`), let go when dropped.
struct Pinned;

impl Pinned {
    fn at(unix_secs: i64) -> Self {
        super::super::clock::pin(Some(unix_secs));
        Pinned
    }
}

impl Drop for Pinned {
    fn drop(&mut self) {
        super::super::clock::pin(None);
    }
}

/// THE CLOCK STANDS JUST AFTER FORWARD AND OPENS THE CALENDAR (after the breadcrumb until 13.19; 13.14, the operator: "Let's do
/// the clock on life. Form YYYY:MM:DD:HH:MM:SS"): the date and time in the operator's form, every
/// number its full figures, on a light pink band (`realm_clock`) along the slanted end of Life's
/// section, level and inside the band, clear of the WIP badge and System's corner; a press opens the
/// Calendar on the day it shows. In UTC it says so (2026-12-17: the operator's zone was UTC and
/// nothing on the clock said why it read the next day). Seen red 2026-12-15 with the seconds one too many: "the operator's form,
/// YYYY:MM:DD:HH:MM:SS", left: "2026:12:15:14:03:10"; and with a press opening nothing: "a press
/// opens the Calendar", left: Notes.
#[test]
fn the_clock_stands_after_forward_and_opens_the_calendar() {
    use super::super::clock;
    let _pin = Pinned::at(PINNED);
    assert_eq!(clock::words(PINNED, 0), "2026:12:15:14:03:09", "the operator's form, YYYY:MM:DD:HH:MM:SS");
    assert_eq!(clock::words(PINNED, -8 * 3600), "2026:12:15:06:03:09", "eight hours west of UTC");
    assert_eq!(clock::words(0, 0), "1970:01:01:00:00:00", "every number its full figures");
    assert_eq!(clock::shown(PINNED, 0, true), "2026:12:15:14:03:09 UTC", "in UTC it says so");
    assert_eq!(clock::shown(PINNED, 0, false), "2026:12:15:14:03:09", "in this computer's zone it says nothing more");
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    let out = settle(&ctx, &mut theme, &mut state);
    let at = drawn(&ctx, Id::unique("nav_clock")).expect("the clock is drawn");
    let life = edges(&ctx, &theme, &out).into_iter().find(|(e, _)| e[0] == inner_edge(&ctx, &theme, Corner::TopLeft)).expect("Life's section's edge").0;
    let band = clock::band(&ctx, &theme, &[Pos2::ZERO, life[2], life[1], life[0]]);
    assert_eq!((band[0], band[3]), (life[2], life[1]), "the band lies along Life's slanted end: {band:?}");
    assert!(band_rect(&band).contains(at.center()), "the clock takes clicks on its band: {at:?}, band {band:?}");
    let painted = shapes(&out).into_iter().any(|s| matches!(s, Shape::Path(p) if p.closed && p.points == band.to_vec() && p.fill == theme.realm_clock()));
    assert!(painted, "the band is the theme's realm_clock");
    let words = clock::shown(PINNED, 0, clock::utc());
    let (_, r) = texts(&out).into_iter().find(|(s, _)| *s == words).expect("the time is written");
    for p in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()] {
        assert_eq!(polygon_distance(&band, p), 0.0, "the time stands inside its band: {r:?}, band {band:?}");
    }
    let right = top_right_start(&ctx, &theme, &crate::gui::navigation::menu());
    assert!(band[1].x <= right, "clear of the WIP badge and System's corner: band {band:?}, they start at {right}");
    click(&ctx, &mut theme, &mut state, at.center());
    assert_eq!(state.shell.active_page, GuiPage::Calendar, "a press opens the Calendar");
    assert_eq!((state.tools.cal_year, state.tools.cal_month, state.tools.cal_selected_day), (2026, 12, 15), "on the day it shows");
}

/// THE DOOR GOES STRAIGHT INTO THE WORLD (13.14, the operator: "for play I like the idea of the door
/// for immediate entry on the sliver"): a light pear band (`realm_door`) along the slanted end of
/// Play's section, a door in its middle; a press goes into the world (pages/avatar.rs `enter_world`),
/// with nothing played yet through the character picker; Play's corner still opens Play's own page.
/// Seen red 2026-12-15 with a press doing nothing: "a press goes into the world", left: Notes; and
/// with the band painted in the bell's colour: "the band is the theme's realm_door".
#[test]
fn the_door_goes_straight_into_the_world() {
    use super::super::door;
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    let out = settle(&ctx, &mut theme, &mut state);
    let at = drawn(&ctx, Id::unique("nav_door")).expect("the door is drawn");
    // Play's corner and its buttons.
    let play = placed(&ctx, &theme, "play").cell;
    let bar = section_height(&ctx, &theme, &navigation::menu(), Corner::BottomLeft);
    let band = door::band(&ctx, &theme, &section(Rect::from_min_size(Pos2::ZERO, TV), Corner::BottomLeft, bar, play.width()));
    assert_eq!((band[3], band[0]), (Pos2::new(play.right(), TV.y - bar), Pos2::new(play.right() + bar, TV.y)), "the band lies along Play's slanted end: {band:?}");
    assert!(band_rect(&band).contains(at.center()), "the door takes clicks on its band: {at:?}, band {band:?}");
    let painted = shapes(&out).into_iter().any(|s| matches!(s, Shape::Path(p) if p.closed && p.points == band.to_vec() && p.fill == theme.realm_door()));
    assert!(painted, "the band is the theme's realm_door");
    let ink = ink_on(theme.realm_door(), theme.text_strong(), theme.text_on_accent());
    let door = shapes(&out).into_iter().any(|s| matches!(s, Shape::Path(p) if p.closed && p.fill == ink && p.points.iter().all(|q| band_rect(&band).contains(*q))));
    assert!(door, "the door is drawn on its band in the band's ink");
    click(&ctx, &mut theme, &mut state, at.center());
    assert_eq!(state.shell.active_page, GuiPage::None, "a press goes into the world");
    assert!(state.player.launcher_open_select, "with nothing played yet, through the character picker");
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let play = drawn(&ctx, corner_id("play")).expect("Play's corner");
    click(&ctx, &mut theme, &mut state, play.center());
    assert_eq!(state.shell.active_page, GuiPage::Avatar, "Play's corner opens Play's own page");
}

// ── 2026-12-17, the corners at 100% (the operator: "I really want to get that working 100%") ──

/// One frame of a window `size` as the app draws a page (as [`frame`], any size).
fn frame_at(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        crate::gui::history::frame(ctx, state);
        em::draw_nav_bar(ctx, theme, state);
        crate::gui::chat_box::draw(ctx, theme, state);
        super::tint(ctx, theme, state);
        crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
    })
}

/// Every control in the bars by name, with the id it takes clicks and the keyboard by: the four
/// corners, the top bar's (Back and Forward: no Menu button and no path with the corners, 13.19), the
/// bands' (the clock, the WIP badge, the door) and the chat button.
fn bar_controls(ctx: &egui::Context, theme: &Theme) -> Vec<(String, Id)> {
    use super::super::realm_buttons as rb;
    let menu = navigation::menu();
    // A realm's corner, then its buttons as they stand this pass, row by row: each page's,
    // "<realm>:<page>", and More's, "<realm>:more" (realm_buttons.rs `rows`).
    let corner = |id: &str| -> Vec<(String, Id)> {
        let mut out = vec![(id.to_string(), corner_id(id))];
        let r = menu.realms.iter().find(|r| r.id == id).expect("a realm");
        let (pages, slots) = (rb::pages(r), placed(ctx, theme, id).buttons.map(|(b, _)| b.rows.concat()).unwrap_or_default());
        out.extend(slots.iter().map(|s| match s {
            rb::Slot::Page(i) => (format!("{id}:{}", pages[*i].id), rb::button_id(&pages[*i].id)),
            rb::Slot::More => (format!("{id}:more"), rb::more_id(id)),
        }));
        out
    };
    let named = |n: &str, id: &str| (n.to_string(), Id::unique(id));
    let mut out = corner("life");
    out.extend([named("back", "nav_back"), named("forward", "nav_forward"), named("clock", "nav_clock"), named("wip", "nav_wip_badge")]);
    out.extend(corner("system"));
    out.extend(corner("play"));
    out.push(named("door", "nav_door"));
    out.extend(corner("society"));
    out
}

/// Where each control in the bars stands this frame, the chat button's band included.
fn bar_rects(ctx: &egui::Context, theme: &Theme) -> Vec<(String, Rect)> {
    let mut out: Vec<(String, Rect)> = bar_controls(ctx, theme).into_iter().filter_map(|(n, id)| drawn(ctx, id).map(|r| (n, r))).collect();
    out.extend(ctx.memory(|m| m.area_rect(Id::unique("hos_chat_button"))).map(|r| ("chat".to_string(), r)));
    out
}

/// Notes, reached from Apps (a path of three levels), with the corners.
fn on_notes_from_apps() -> GuiState {
    let mut state = on(GuiPage::Apps);
    // The Notes page shows the notes only for an unlocked identity (kept encrypted per identity since
    // BUG-533; locked, it is one notice with nothing to reach, and Tab after the chat button found nothing):
    // unlock one, the page a person with an identity uses (under a test the page reads no file).
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    state.profile.profile_public_key = "ab".repeat(32);
    state.go(GuiPage::Notes, How::Beside);
    state
}

/// THE KEYBOARD READS THE BARS LEFT TO RIGHT, THE TOP ONE FIRST (13.6 item 7: the corners named in a
/// fixed order): from nothing held, Tab reaches Life, Back (Forward rests: nothing to go forward to),
/// the clock (the Menu button and the path's levels before 13.19), the WIP badge, System, then Play, the door, Society
/// and the chat button (the bell until 2026-12-18), and then the page; each with its name for a screen reader, the corners "selected"
/// when lit, and each showing its hint while it holds the keyboard. Seen red 2026-12-17 (the audit
/// before corners.rs `draw_first`): the four corners after the door, "back, menu, crumb_home,
/// crumb_parent, clock, wip, door, life, system, play, society, bell". Since 2026-12-21 each realm's
/// corner is followed by its buttons, row by row in the file's order (Play's alone since 2026-12-20),
/// System's ending in More.
#[test]
fn tab_reads_the_bars_left_to_right() {
    let _pin = Pinned::at(PINNED);
    let (ctx, mut theme, _p) = app();
    ctx.enable_accesskit();
    ctx.global_style_mut(|s| {
        s.interaction.tooltip_delay = 0.0;
        s.interaction.show_tooltips_only_when_still = false;
    });
    let mut state = on_notes_from_apps();
    settle(&ctx, &mut theme, &mut state);
    let tab = || {
        vec![
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE },
        ]
    };
    let controls = bar_controls(&ctx, &theme);
    let mut walk: Vec<String> = Vec::new();
    for _ in 0..controls.len() + 4 {
        let out = frame(&ctx, &mut theme, &mut state, tab());
        let id = ctx.memory(|m| m.focused()).expect("Tab gives something the keyboard");
        let info = out.platform_output.events.iter().find_map(|e| match e {
            egui::output::OutputEvent::FocusGained(i) => Some(i.clone()),
            _ => None,
        });
        let name = match controls.iter().find(|(_, i)| *i == id) {
            Some((n, _)) => n.clone(),
            None if info.as_ref().and_then(|i| i.label.clone()) == Some(crate::gui::widgets::chat_button::label_with(0, 0)) => "chat".to_string(),
            None => break,
        };
        let info = info.unwrap_or_else(|| panic!("{name}: a screen reader hears it when it takes the keyboard"));
        assert!(info.label.as_deref().is_some_and(|l| !l.is_empty()), "{name}: it has a name: {info:?}");
        if ["life", "system", "play", "society"].contains(&name.as_str()) {
            assert_eq!(info.selected, Some(name == "life"), "{name}: selected for a screen reader only while lit (Notes is Life's)");
        } else if name.contains(':') {
            assert_eq!(info.selected, Some(name == "life:tasks"), "{name}: a page's button, selected only while its page shows (Notes is folded into Planner, 13.23)");
        }
        frame(&ctx, &mut theme, &mut state, Vec::new());
        let hinted = ctx.memory(|m| m.areas().visible_layer_ids().iter().any(|l| l.order == egui::Order::Tooltip));
        assert!(hinted, "{name}: its hint shows while it holds the keyboard");
        walk.push(name);
    }
    // Forward is greyed with nothing to go forward to: no keyboard stop.
    let want: Vec<String> = controls.iter().map(|(n, _)| n.clone()).filter(|n| n != "forward").chain(["chat".to_string()]).collect();
    assert!(want.len() >= 35 && want.iter().any(|n| n == "system:more"), "every realm's buttons are in the walk: {want:?}");
    assert_eq!(walk, want, "Tab reads the top bar left to right, then the bottom bar, then the page");
}

/// NOTHING IN THE BARS OVERLAPS OR LEAVES THE WINDOW, AT ANY WIDTH A COMPUTER'S WINDOW TAKES: from the
/// TV's 2560 points to 640, on Notes reached from Apps and on Settings. On a narrow window the clock
/// gives way (clock.rs `fits`). Until 13.19 the path stood here too and kept its page's name. Seen red 2026-12-17 (the audit before `fits`):
/// at 800 wide the page's name had 12 points ("crumb_current is 11.9 wide"); at 640 the clock ran
/// over System's corner and the WIP badge ("system and clock overlap 28.7 x 48.0", "clock and wip
/// 42.4 x 48.0").
#[test]
fn nothing_in_the_bars_overlaps_at_any_width() {
    let _pin = Pinned::at(PINNED);
    for (w, h) in [(2560.0, 1440.0), (1920.0, 1080.0), (1280.0, 720.0), (1024.0, 768.0), (800.0, 600.0), (640.0, 480.0)] {
        for notes in [true, false] {
            let size = egui::vec2(w, h);
            let (ctx, mut theme, _p) = app();
            let mut state = if notes { on_notes_from_apps() } else { on(GuiPage::Settings) };
            for _ in 0..3 {
                frame_at(&ctx, &mut theme, &mut state, size, Vec::new());
            }
            let rects = bar_rects(&ctx, &theme);
            let names: Vec<&str> = rects.iter().map(|(n, _)| n.as_str()).collect();
            for must in ["life", "system", "play", "society", "back", "forward", "wip", "door", "chat"] {
                assert!(names.contains(&must), "{w}x{h}: {must} is drawn: {names:?}");
            }
            for (i, (a, ra)) in rects.iter().enumerate() {
                assert!(ra.left() >= -0.5 && ra.right() <= w + 0.5 && ra.top() >= -0.5 && ra.bottom() <= h + 0.5, "{w}x{h}: {a} stays in the window: {ra:?}");
                for (b, rb) in &rects[i + 1..] {
                    let o = ra.intersect(*rb);
                    assert!(o.width() <= 0.5 || o.height() <= 0.5, "{w}x{h}: {a} and {b} overlap {:.1} x {:.1}", o.width(), o.height());
                }
            }
            // The clock shows wherever it fits: down to 1280 wide since the pages folded together and
            // the buttons became their icons (13.23), every page still having its button there.
            if w >= 1280.0 {
                assert!(names.contains(&"clock"), "{w}x{h}: the clock shows");
                assert!(!names.iter().any(|n| *n == "life:more"), "{w}x{h}: every one of Life's pages has its button: {names:?}");
            }
        }
    }
}


/// EVERY CONTROL IN THE BARS ANSWERS THE POINTER: resting on each (the four corners, Back, the Menu
/// button, the path's levels, the clock, the WIP badge, the door and the chat button), it is the one a press
/// would reach and its hint shows; Forward, greyed with nothing to go forward to, takes no press and
/// still says why. Seen red 2026-12-17 with the bell's band claimed at a rect of the
/// screen's inside its Area (notice_bell.rs): the Area grew to 204 x 400 points and Society's corner
/// stopped taking the pointer (its response read hovered: false, the pointer on its word).
#[test]
fn every_control_in_the_bars_answers_the_pointer() {
    let _pin = Pinned::at(PINNED);
    let (ctx, mut theme, _p) = app();
    ctx.global_style_mut(|s| {
        s.interaction.tooltip_delay = 0.0;
        s.interaction.show_tooltips_only_when_still = false;
    });
    let mut state = on_notes_from_apps();
    settle(&ctx, &mut theme, &mut state);
    let controls = bar_controls(&ctx, &theme);
    let rects = bar_rects(&ctx, &theme);
    assert!(rects.len() >= 10, "the bars' controls are drawn: {rects:?}");
    for (name, r) in rects {
        for _ in 0..3 {
            frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(r.center())]);
        }
        let want = controls.iter().find(|(n, _)| *n == name).map(|(_, id)| *id);
        let greyed = want.and_then(|id| ctx.read_response(id)).is_some_and(|r| !r.enabled());
        let reached = ctx.viewport(|vp| vp.hits.click.map(|w| (w.id, w.layer_id)));
        if greyed {
            assert_ne!(reached.map(|(id, _)| id), want, "{name}: greyed, it takes no press");
        } else {
            let (id, layer) = reached.unwrap_or_else(|| panic!("{name}: a press at its middle reaches something"));
            match want {
                Some(want) => assert_eq!(id, want, "{name}: a press at its middle reaches it"),
                None => assert_eq!(layer.id, Id::unique("hos_chat_button"), "{name}: a press at its middle reaches it"),
            }
        }
        let hinted = ctx.memory(|m| m.areas().visible_layer_ids().iter().any(|l| l.order == egui::Order::Tooltip));
        assert!(hinted, "{name}: its hint shows while the pointer rests on it");
    }
}

// ── 13.15: whatever is under the pointer, seen plainly (2026-12-17) ────────────────────────────

/// Where a shape is outlined plainly, if it is: a rectangle's edge in the hover stroke, or a path at
/// the hover outline's width whose line stands out from the path's own fill at 3 to 1 or more (WCAG's
/// minimum for a control's edge; a band), or, round no fill of its own (a corner's triangle, drawn
/// over its colour), in a colour `Theme::hover_stroke_on` gives. 2026-12-17: the clock's band was
/// outlined in white on its light pink, under 2 to 1, which an exact match of the stroke passed.
fn outlined_in(s: &Shape, hover: egui::Stroke) -> Option<Rect> {
    match s {
        Shape::Rect(r) if r.stroke == hover => Some(r.rect),
        Shape::Path(p) if p.stroke.width == hover.width => match p.stroke.color {
            egui::epaint::ColorMode::Solid(c) if p.fill.a() == 255 && contrast(c, p.fill) >= 3.0 => Some(Rect::from_points(&p.points)),
            egui::epaint::ColorMode::Solid(c) if p.fill.a() == 0 && [hover.color, Color32::WHITE, Color32::BLACK].contains(&c) => {
                Some(Rect::from_points(&p.points))
            }
            _ => None,
        },
        _ => None,
    }
}

/// EVERY CONTROL IN THE BARS IS PLAIN UNDER THE POINTER (the operator, 2026-12-17: "the way the
/// buttons highlight as I mouse over them is almost imperceptible. We need to make it more drastic so
/// people with poor vision see it clearly."): with the pointer on each control of the two bars, an
/// outline in the hover tokens' stroke stands round it. Seen red before the hover tokens: Back's face
/// went from #000000 to #010101 and nothing more, "back: under the pointer it has the hover outline
/// round it".
#[test]
fn every_control_in_the_bars_is_plain_under_the_pointer() {
    let _pin = Pinned::at(PINNED);
    let (ctx, mut theme, _p) = app();
    let mut state = on_notes_from_apps();
    settle(&ctx, &mut theme, &mut state);
    let hover = theme.hover_stroke();
    let controls = bar_controls(&ctx, &theme);
    for (name, r) in bar_rects(&ctx, &theme) {
        let mut out = frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(r.center())]);
        for _ in 0..2 {
            out = frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(r.center())]);
        }
        // Greyed (Forward with nowhere to go): it takes no press, and says so by not lighting.
        let want = controls.iter().find(|(n, _)| *n == name).map(|(_, id)| *id);
        if want.and_then(|id| ctx.read_response(id)).is_some_and(|r| !r.enabled()) {
            continue;
        }
        let outlined = shapes(&out).iter().filter_map(|s| outlined_in(s, hover)).any(|o| o.intersects(r));
        assert!(outlined, "{name}: under the pointer it has the hover outline round it");
    }
}

/// THE HOVER IS PLAIN IN THE THEME THE APP SHIPS, AND IN ITS DEFAULTS: the hover fill over each
/// ground a control stands on is at least 1.5 to 1 from it, and the outline at least 3 to 1 (WCAG
/// 1.4.11's contrast for the parts of a control). Seen red with hover still `bg_tertiary`: the
/// shipped theme's #010101 over a #040404 card is 0.97 to 1, darker under the pointer.
#[test]
fn the_hover_is_plain_in_the_shipped_theme_and_the_defaults() {
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", crate::gui::theme::default_theme())] {
        for (name, ground) in [("bg_primary", theme.bg_primary()), ("bg_secondary", theme.bg_secondary()), ("bg_card", theme.bg_card())] {
            let r = contrast(theme.hover_over(ground), ground);
            assert!(r >= 1.5, "{whose}: the hover fill over {name} is {r:.2} to 1");
            let r = contrast(theme.hover_stroke().color, ground);
            assert!(r >= 3.0, "{whose}: the hover outline on {name} is {r:.2} to 1");
            // And the words on a control under the pointer still read (2026-12-17: at 22% the fill,
            // mixed in linear light, made the face #848484 and the words on it 3.1 to 1).
            let r = contrast(theme.text_primary(), theme.hover_over(ground));
            assert!(r >= 4.5, "{whose}: the words on {name} under the pointer are {r:.2} to 1");
        }
        // On a coloured ground the outline takes a colour that stands out from it (2026-12-17: white
        // on the clock's light pink band was under 2 to 1): every band and every corner's colour.
        for (name, ground) in [
            ("warning", theme.warning()),
            ("realm_chat", theme.realm_chat()),
            ("realm_clock", theme.realm_clock()),
            ("realm_door", theme.realm_door()),
            ("realm_life", theme.realm_life()),
            ("realm_system", theme.realm_system()),
            ("realm_play", theme.realm_play()),
            ("realm_society", theme.realm_society()),
        ] {
            let edge = theme.hover_stroke_on(ground);
            let r = contrast(edge.color, ground);
            assert!(r >= 3.0, "{whose}: the hover outline on {name} is {r:.2} to 1");
            assert_eq!(edge.width, theme.hover_stroke().width, "{whose}: on {name}, the hover outline's width");
        }
    }
}
