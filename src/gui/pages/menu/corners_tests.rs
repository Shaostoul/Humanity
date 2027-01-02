// Child of pages/menu/corners.rs (#[path]): the four corners (docs/design/navigation-redesign.md
// 13.8, rung 1, 2026-12-14; 13.11, the same day). The realms as data (every page in one realm's
// group, each realm in a corner of its own), the corners drawn headless at the operator's TV (2560 x
// 1440) and read back from egui's last pass, what a click on one opens, the chat button's place, the
// windows that stand on the bottom bar, the slanted corners' click area, the ink on each colour, the
// frame cost, and (13.11) the operator's colours, the corners' sections with their slanted ends in
// place of a line across the bars, and the WIP badge that stands in for the warning strip; (13.12)
// white words, the chat button's band (the bell's until 13.17), the page's tint and the lit word's
// colour cycle; (13.17) the tint split round the chat box; (13.25, 2026-12-22) the icons in columns from
// the corners, the page between them, and the one-line hint. Each test was seen red once on 2026-12-14 (the first by an edit of the data file, the slanted corners' by a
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

/// Where the edge of corner `c`'s section starts: at its column's inner side, on the bar's (13.25: the two
/// are one shape), on the TV.
fn inner_edge(ctx: &egui::Context, theme: &Theme, c: Corner) -> Pos2 {
    let menu = navigation::menu();
    let r = menu.realms.iter().find(|r| r.corner == c).expect("a realm in every corner");
    let (h, w) = (row_height(ctx, theme), placed(ctx, theme, &r.id).column.map_or(0.0, |c| c.width()));
    Pos2::new(if c.left() { w } else { TV.x - w }, if c.top() { h } else { TV.y - h })
}

/// How far `realm`'s section reaches from its side of the window, along the bar's inner side.
fn section_reach(ctx: &egui::Context, theme: &Theme, realm: &str) -> f32 {
    reach(&placed(ctx, theme, realm))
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
    assert_eq!(realm(GuiPage::Notes, ""), Some("life"), "Notes is Life's (13.7)");
    assert_eq!(realm(GuiPage::Homes, ""), Some("life"), "Home plans are Life's");
    assert_eq!(realm(GuiPage::Settings, ""), Some("system"));
    assert_eq!(realm(GuiPage::Cheats, ""), Some("system"));
    assert_eq!(realm(GuiPage::RelayControl, ""), Some("system"), "the servers you run are System's");
    assert_eq!(realm(GuiPage::Avatar, ""), Some("play"), "the Avatar page is Play's");
    // The Game page is in no group: its corner is its one button (2026-12-31).
    assert_eq!(realm(GuiPage::Game, ""), Some("play"), "the Game page is Play's, by its corner");
    assert_eq!(realm(GuiPage::Title, ""), None, "and a page a table of contents opens with is in no realm");
    assert_eq!(realm(GuiPage::Chat, ""), Some("society"));
    assert_eq!(realm(GuiPage::Votes, ""), Some("society"));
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
    let lost = text.replacen(r#""parts": ["calendar", "notes"]"#, r#""parts": ["calendar"]"#, 1);
    assert_ne!(lost, text, "the test's edit applies");
    let e = parse(&lost).err().unwrap_or_else(|| panic!("a page in no group is refused: Ok(..)"));
    assert!(e.contains("`notes`") && e.contains("no realm"), "it names the page: {e}");
    let twice = text.replacen(r#""items": ["chat"]"#, r#""items": ["chat", "notes"]"#, 1);
    let e = parse(&twice).err().expect("a page in two groups is refused");
    assert!(e.contains("`notes`") && e.contains("already"), "it names the page and its first place: {e}");
    // 13.23: a page folded into another keeps the same rules, and a button's own icon has a picture.
    // Seen red 2026-12-22 with the parts left out of `check_realms`: "a page folded in twice is refused".
    let folded_twice = text.replacen(r#""parts": ["calendar", "notes"]"#, r#""parts": ["calendar", "notes", "music"]"#, 1);
    assert_ne!(folded_twice, text, "the test's edit applies");
    let e = parse(&folded_twice).err().expect("a page folded in twice is refused");
    assert!(e.contains("`music`") && e.contains("already"), "it names the page and its first place: {e}");
    let no_part = text.replacen(r#""parts": ["calendar", "notes"]"#, r#""parts": ["calendar", "notes", "no_such_page"]"#, 1);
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
    // 13.22: a corner's own page is one of its realm's own, its hint is a key. Seen red 2026-12-21, each check taken out: "a page of another realm's is
    // refused", "words in place of a key are refused".
    let elsewhere = text.replacen(r#""page": "profile", "corner_hint""#, r#""page": "settings", "corner_hint""#, 1);
    assert_ne!(elsewhere, text, "the test's edit applies");
    let e = parse(&elsewhere).err().expect("a page of another realm's is refused");
    assert!(e.contains("life") && e.contains("settings"), "it names the realm and the page: {e}");
    let words = text.replacen(r#""corner_hint": "realm.life_corner_hint""#, r#""corner_hint": "Opens your Profile""#, 1);
    assert_ne!(words, text, "the test's edit applies");
    assert!(parse(&words).err().expect("words in place of a key are refused").contains("Opens your Profile"));
    // 13.25: an icon in a corner's column is a size a person can press, and no wall of it.
    for bad in ["12", "400"] {
        let tall = text.replacen(r#""icon_height": 60"#, &format!(r#""icon_height": {bad}"#), 1);
        assert_ne!(tall, text, "the test's edit applies");
        assert!(parse(&tall).err().unwrap_or_else(|| panic!("an icon {bad} tall is refused")).contains("icon_height"));
    }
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
    // The own-life category goes by its page's name here (13.8's exception). Play's page is the Game page,
    // which no column holds: its corner says Game already (2026-12-31).
    let life = &menu.realms[menu.realm_index("life").expect("Life")];
    let homes = life.groups.iter().flat_map(|g| g.items.iter()).find(|b| b.id == "own_life").expect("the home planner is in Life");
    assert_eq!(t_dyn(&homes.label), "Home plans", "named for its page, not its category");
    let play = &menu.realms[menu.realm_index("play").expect("Play")];
    assert_eq!(play.corner_page().map(|b| (b.page, t_dyn(&b.label))), Some((GuiPage::Game, "Game")), "its corner's page, named as the corner is");
    assert_eq!(super::super::realm_buttons::pages(play).iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["avatar", "your_home", "workshop", "colony"], "the operator's order, Avatar nearest the corner, and no second Game");
    // So no button after a corner says its corner's word again (13.18), and the check sees it when
    // one does: the shipped file with the Game page in the column too says "Game" after "Game".
    assert_eq!(repeats_its_corner(&menu), Vec::<String>::new(), "no button after a corner says its corner's word again");
    let in_column = shipped_text().replacen(r#""first": ["play"],"#, "", 1).replacen(r#""items": ["avatar"]"#, r#""items": ["avatar", "play"]"#, 1);
    assert_ne!(in_column, shipped_text(), "the shipped file keeps the Game page out of the column");
    assert_eq!(parse(&in_column).map(|m| repeats_its_corner(&m)), Ok(vec!["play: play".to_string()]), "in the column, the Game page repeats the corner's word");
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
/// Game's own page, Society's Humanity, by a click and by Enter, its hint saying so; Back returns to the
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
    // Society's is the chat button ([`the_bottom_right_corner_is_the_chat_button`]).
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
    assert!(back.left() >= life.right(), "Back stands clear of Life's corner: Back {back:?}, Life {life:?}");
    let forward = drawn(&ctx, Id::unique("nav_forward")).expect("Forward is drawn");
    assert!(forward.right() < system.left(), "the bar's pieces end before System's");
    // Each corner opens its realm's own page, no table of contents; Back returns.
    let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    for (id, at, want) in [("life", life, GuiPage::Profile), ("system", system, GuiPage::Settings), ("play", play, GuiPage::Game)] {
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
/// slanted corner has no column, so its pages are listed on the Menu page (13.22 kept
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
        assert_eq!((rb::in_column(&menu, r), rb::own_page(&menu, r)), (None, None), "{}: with the words slanted, no column and no page of its own", r.id);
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

/// A SIDE'S TWO COLUMNS SHARE THE WINDOW'S HEIGHT, THEN END IN MORE (13.25), in the same numbers as the
/// website's test (scripts/tests/corners-web.test.js): every icon as tall as the file says where they
/// fit, less on a lower window, down to the least; then each column its share by its count of buttons,
/// its last place More; System's always ends in More and the question mark (13.33).
/// Seen red 2026-12-22 with no place kept for More: "lower still: each column's last place is More",
/// left: (28.0, [7, 3]), right: (28.0, [6, 2]).
#[test]
fn a_sides_two_columns_share_the_windows_height_then_end_in_more() {
    use super::super::realm_buttons::{columns, Holds, Slot, ROW_LEAST, ROW_USUAL as tall};
    let of = |pages: usize, chapters: bool| Holds { pages, chapters };
    let (life, play, system, society) = (of(9, false), of(4, false), of(6, true), of(9, false));
    assert_eq!(ROW_LEAST, 28.0);
    assert_eq!(columns(life, play, 13.0 * tall, tall), (tall, [9, 4]), "room for every icon at its usual height");
    assert_eq!(columns(life, play, 5000.0, tall), (tall, [9, 4]), "never taller");
    assert_eq!(columns(life, play, 13.0 * 30.0 + 5.0, tall), (30.0, [9, 4]), "a lower window: every icon, less tall");
    assert_eq!(columns(system, society, 17.0 * 28.0, tall), (28.0, [6, 9]), "as low as they go, every one still");
    assert_eq!(columns(life, play, 280.0, tall), (28.0, [6, 2]), "lower still: each column's last place is More");
    assert_eq!(columns(system, society, 280.0, tall), (28.0, [3, 4]), "System keeps its More and its question mark");
    assert_eq!(columns(life, Holds::default(), 280.0, tall), (31.0, [9, 0]), "a side with one column gives it all");
    assert_eq!(system.slots(2), [Slot::Page(0), Slot::Page(1), Slot::More, Slot::Names], "from the corner on");
    assert_eq!(life.slots(9).last(), Some(&Slot::Page(8)), "every page shown and no chapters: no More");
    assert_eq!(play.slots(2), [Slot::Page(0), Slot::Page(1), Slot::More], "a page left out: More");
}

/// ROOM FOR EACH NAME UNDER ITS ICON (13.36), in the same numbers as the website's test (scripts/tests/corners-web.test.js):
/// the sides' thirteen and seventeen buttons, two slanted ends each, in what a window leaves between its bars. On a lower
/// window the buttons stand less tall, then the ends get shorter, then the names go.
#[test]
fn the_names_ask_for_lower_buttons_then_shorter_ends() {
    use super::super::realm_buttons::{named, named_least, named_most, Named, Side};
    let tall = navigation::menu().file.realms.icon_height;
    assert_eq!([1280.0, 1920.0, 2560.0].map(|w| named_most(w, tall)), [44.0, 57.0, tall], "larger in a wider window, up to the file's height");
    assert_eq!(named_least(&Theme::as_shipped()), 29.0, "as low as a button with its name is, in the shipped sizes");
    let at = |high: f32, most: f32, least: f32| named(&[13, 17].map(|buttons| Side { buttons, columns: 2.0, room: high - 2.0 * 48.0 - 8.0 }), 24.0, least, most);
    let is = |row: f32, slant: f32, air: f32| Some(Named { row, slant, air });
    assert_eq!(at(1440.0, tall, 29.0), is(tall, 24.0, 8.0), "room: as tall as the file says, the first as clear of its corner");
    assert_eq!(at(1080.0, 57.0, 29.0), is(53.0, 24.0, 7.0), "a screen of 1920 by 1080: as tall as its height allows");
    assert_eq!(at(884.0, 44.0, 29.0), is(42.0, 24.0, 6.0), "lower");
    assert_eq!(at(730.0, 44.0, 29.0), is(34.0, 24.0, 0.0), "a laptop: less tall, the ends whole");
    assert_eq!(at(650.0, 44.0, 29.0), is(29.0, 24.0, 0.0), "a smaller one: as low as a name can be read");
    assert_eq!(at(621.0, 44.0, 29.0), is(29.0, 12.0, 0.0), "the lowest window with the names, the ends shorter");
    assert_eq!(at(620.0, 44.0, 29.0), None, "one point lower: the icons alone");
    assert_eq!(at(900.0, 44.0, 44.0), is(44.0, 24.0, 0.0), "a theme of large letters: never less tall than they ask");
}

/// EACH NAME STANDS UNDER ITS ICON, WHOLE, OR NONE DOES (13.36, 2026-12-28, the operator: "Like profile button icon with
/// profile text below it", "Yes, make it normal"): at the sizes people have, in English, Spanish and Chinese, every button
/// of the four columns has its name inside it, centred, a long one smaller and never cut, and the page starts where the
/// column ends; the question mark has the word for what it is for.
#[test]
fn each_name_stands_under_its_icon_whole() {
    use super::super::realm_buttons as rb;
    use humanity_core::i18n::{set_language, t, t_dyn};
    /// English again when the test is done, however it ends.
    struct English;
    impl Drop for English {
        fn drop(&mut self) {
            set_language("en");
        }
    }
    let _english = English;
    let menu = navigation::menu();
    for lang in ["en", "es", "zh"] {
        assert!(set_language(lang), "{lang}");
        for (w, h) in [(1366.0, 650.0), (1536.0, 730.0), (1280.0, 1290.0), (1920.0, 1080.0), (2560.0, 1440.0), (1280.0, 720.0)] {
            let (ctx, mut theme, _p) = app();
            let mut state = on(GuiPage::Notes);
            for _ in 0..2 {
                frame_at(&ctx, &mut theme, &mut state, egui::vec2(w, h), Vec::new());
            }
            let out = frame_at(&ctx, &mut theme, &mut state, egui::vec2(w, h), Vec::new());
            let (l, seen) = (layout(&ctx, &theme, &menu), texts(&out));
            println!("{lang} {w}x{h}: {:?}, sides {} and {}, ends {}", l.show, l.left, l.right, l.slant);
            assert_eq!(l.show, rb::Show::Under, "{lang} {w}x{h}");
            let row = l.placed[0].spots[0].1.height();
            assert!(l.left.max(l.right) <= menu.file.realms.names_width * rb::larger(row), "{lang} {w}x{h}: as wide as the file says at most, in buttons of the usual height");
            for (r, p) in menu.realms.iter().zip(&l.placed) {
                for (slot, at) in &p.spots {
                    let name = match slot {
                        rb::Slot::Page(i) => t_dyn(&rb::pages(r)[*i].label),
                        rb::Slot::More => t("nav.more"),
                        rb::Slot::Names => t("menu.help"),
                    };
                    let who = format!("{lang} {w}x{h}: {name}");
                    let (said, word) = seen.iter().find(|(s, q)| s.replace('\n', " ") == name && at.contains(q.center())).unwrap_or_else(|| panic!("{who} is written whole in its button {at:?}"));
                    assert!(at.shrink2(egui::vec2(2.0, 0.0)).expand2(egui::vec2(0.0, 0.5)).contains_rect(*word), "{who} is inside its button: {word:?}, {at:?}");
                    // What is measured is the ink, which starts a little inside its first letter's own room, the more the larger.
                    assert!((word.center().x - at.center().x).abs() < 1.5 * rb::larger(row) + 0.1, "{who} is centred: {word:?}, {at:?}");
                    let mark = *slot == rb::Slot::Names;
                    assert!(word.top() >= at.top() + if mark { 11.0 } else { rb::UNDER_ICON - 1.0 }, "{who} leaves its icon room: {word:?}, {at:?}");
                    assert!(!mark || word.bottom() <= at.bottom() - 2.0, "{who} stands clear of its frame: {word:?}, {at:?}");
                    // Of several words, too long for the column: on two rows where the button is tall enough.
                    let two = lang == "es" && at.height() >= 44.0 && name == "Planos de casa";
                    assert_eq!(said.contains('\n'), two, "{who}: {said:?}");
                    assert!(word.height() >= 4.0, "{who} can be read: {word:?}");
                }
            }
        }
    }
}

/// EVERY PAGE OF EVERY REALM IS AN ICON IN A COLUMN FROM ITS CORNER (13.25, the operator, 2026-12-22:
/// "Same 4 corners. Icons go vertical from their corner icon with its label. Icons can be by
/// themselves"): along the window's side, the first page nearest the corner, in the file's order, none
/// over another, a bar, the other column or the page; only System's always
/// ends in More (Help and How buttons show close its table of contents) and the question mark after it. On the operator's TV
/// and at 1080 tall every icon stands as tall as the file says; on a lower window less; at every size a
/// computer's window takes, a page with no icon has More at its column's end, so no page is out of reach.
/// Each has its name under it where the window has the room (13.36), else none; "Icon only" and "Text only" as chosen.
/// Seen red 2026-12-22 with each column begun at its far end: "2560x1440: life: the first pages, in the
/// file's order", left: [8, 7, 6, 5, 4, 3, 2, 1, 0].
#[test]
fn every_page_is_an_icon_in_a_column_from_its_corner() {
    use super::super::realm_buttons as rb;
    let menu = navigation::menu();
    let sizes = [(2560.0, 1440.0), (1920.0, 1080.0), (1280.0, 720.0), (1366.0, 650.0), (1024.0, 768.0), (800.0, 600.0), (640.0, 480.0)];
    use crate::gui::NavDisplayMode::{Both, IconOnly, TextOnly};
    assert_eq!(crate::gui::NavDisplayMode::default(), Both, "nothing chosen: icon and name");
    for (w, h, chosen) in sizes.into_iter().flat_map(|(w, h)| [(w, h, Both), (w, h, IconOnly), (w, h, TextOnly)]) {
        let (ctx, mut theme, _p) = app();
        let mut state = on(GuiPage::Notes);
        state.shell.nav.display = chosen;
        for _ in 0..3 {
            frame_at(&ctx, &mut theme, &mut state, egui::vec2(w, h), Vec::new());
        }
        let l = layout(&ctx, &theme, &menu);
        let bar = row_height(&ctx, &theme);
        println!("{w}x{h} {chosen:?}: sides {} and {}, {:?}, ends {}, clock {}", l.left, l.right, l.show, l.slant, drawn(&ctx, Id::unique("nav_clock")).is_some());
        let want = match chosen {
            Both if h >= 650.0 => rb::Show::Under,
            TextOnly if w >= 1920.0 => rb::Show::Words,
            TextOnly if l.show == rb::Show::Words => rb::Show::Words, // where they leave the page most of the window
            _ => rb::Show::Icons,
        };
        assert_eq!(l.show, want, "{w}x{h} {chosen:?}");
        assert!(want != rb::Show::Icons || (l.left, l.right, l.slant) == (bar, bar, bar), "{w}x{h}: the icons alone, each side as wide as a bar is tall");
        assert!(l.left + l.right <= (w * NAMES_SHARE).max(2.0 * bar), "{w}x{h}: the page keeps most of the window: {} and {}", l.left, l.right);
        assert_eq!(l.left, l.right, "{w}x{h} {chosen:?}: both sides as wide, so the page stands in the middle");
        let mut row = 0.0_f32;
        for (r, p) in menu.realms.iter().zip(&l.placed) {
            let pages = rb::pages(r);
            let column = p.column.unwrap_or_else(|| panic!("{} has its column", r.id));
            println!("  {}: {:?}", r.id, p.spots.iter().map(|(s, _)| s).collect::<Vec<_>>());
            // From the corner on, one after another along the window's side.
            let away = |a: Rect| if r.corner.top() { a.top() } else { h - a.bottom() };
            // With the names under tall icons the first stands a little off its corner's bar (13.40).
            let mut at = bar + if want == rb::Show::Under && h >= 1080.0 { (p.spots[0].1.height() / 7.0).floor() } else { 0.0 };
            for (slot, spot) in &p.spots {
                let id = match slot {
                    rb::Slot::Page(i) => rb::button_id(&pages[*i].id),
                    rb::Slot::More => rb::more_id(&r.id),
                    rb::Slot::Names => rb::names_id(),
                };
                assert_eq!(drawn(&ctx, id), Some(*spot), "{w}x{h}: {}: {slot:?} is drawn in its place", r.id);
                assert!((away(*spot) - at).abs() < 0.5, "{w}x{h}: {}: {slot:?} comes next from the corner: {spot:?}", r.id);
                assert!(column.contains_rect(*spot) && if r.corner.left() { spot.left() == 0.0 } else { spot.right() == w }, "{w}x{h}: {}: {slot:?} stands at the window's side", r.id);
                at += spot.height();
                row = row.max(spot.height());
                assert_eq!(spot.height(), row, "{w}x{h}: every icon as tall as the rest, on both sides");
            }
            let shown: Vec<usize> = p.spots.iter().filter_map(|(s, _)| if let rb::Slot::Page(i) = s { Some(*i) } else { None }).collect();
            assert_eq!(shown, (0..shown.len()).collect::<Vec<_>>(), "{w}x{h}: {}: the first pages, in the file's order", r.id);
            let more = p.spots.iter().any(|(s, _)| *s == rb::Slot::More);
            assert_eq!(p.spots.last().is_some_and(|(s, _)| *s == rb::Slot::Names), r.id == "system", "{w}x{h}: {}: the question mark ends System's column alone", r.id);
            assert_eq!(more, r.id == "system" || shown.len() < pages.len(), "{w}x{h}: {}: More where a page has no icon, and System's always", r.id);
            assert!(h < 720.0 && want != rb::Show::Under || shown.len() == pages.len(), "{w}x{h}: {}: every page has its icon", r.id);
        }
        assert!(row >= rb::ROW_LEAST, "{w}x{h}: tall enough to press: {row}");
        let most = if want == rb::Show::Under { rb::named_most(w, menu.file.realms.icon_height) } else { rb::ROW_USUAL };
        assert!(h < 1080.0 || row == most || (w, row) == (1920.0, 53.0), "{w}x{h}: as tall as the file and the window's width say, or its height: {row}");
        // The two of a side clear of each other and of the bars; the page between the sides.
        for (top, bottom) in [("life", "play"), ("system", "society")] {
            let (a, b) = (placed_column(&menu, &l, top), placed_column(&menu, &l, bottom));
            assert!((a.top() - bar).abs() < 0.5 && a.bottom() <= b.top() && (b.bottom() - (h - bar)).abs() < 0.5, "{w}x{h}: {top}'s column, then {bottom}'s: {a:?}, {b:?}");
        }
        assert_eq!(sides_after(&ctx, &theme, &mut state, egui::vec2(w, h)), Rect::from_min_max(Pos2::new(l.left, bar), Pos2::new(w - l.right, h - bar)), "{w}x{h}: the page has the room between them");
    }
}

/// `realm`'s column in `l`.
fn placed_column(menu: &navigation::Menu, l: &Layout, realm: &str) -> Rect {
    l.placed[menu.realm_index(realm).expect("a realm")].column.expect("its column")
}

/// The room the bars leave a page in a window `size` (what egui gives a panel in the middle).
fn sides_after(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, size: Vec2) -> Rect {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
    let mut room = Rect::NOTHING;
    let _ = ctx.run_pass(input, |ctx| {
        em::draw_nav_bar(ctx, theme, state);
        ctx.root_ui(|root| egui::CentralPanel::default().frame(Frame::NONE).show(root, |ui| room = ui.max_rect()));
    });
    room
}

/// PLAY'S CORNER, THEN ITS PAGES UP THE WINDOW'S SIDE FROM IT, AS EVERY REALM'S (13.25; 2026-12-20, the
/// operator: "Play should probably still be a button, like life, system, and society"). With the words
/// level (the shipped style) and Play holding three pages in an order no alphabet gives
/// (`PlayHolding::reversed`): Play's corner is the same button as Life's, its triangle, icon and word, a
/// row tall, its hint where the pointer rests, and a press opens Play's own page; an icon for each page
/// stands up from it in the file's order. A press on a page opens it, and its icon is then marked
/// (selected for a screen reader); Tab goes from System's More to Play's corner, along its pages in the
/// file's order, then to the door.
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
    assert_eq!(rb::in_column(&menu, play).map(|p| p.len()), Some(3), "with the words level, Play's three pages stand in its column");
    let mut state = on(GuiPage::Settings);
    let out = settle(&ctx, &mut theme, &mut state);
    let s = side(&ctx, &theme, LabelStyle::Level);
    let bar = row_height(&ctx, &theme);
    // Play's corner: the same button as Life's.
    let corner = drawn(&ctx, corner_id("play")).expect("Play's corner is drawn, a button as Life's");
    let life = drawn(&ctx, corner_id("life")).expect("Life's corner");
    assert_eq!((corner.left(), corner.bottom()), (0.0, TV.y), "Play's corner stands in the bottom left: {corner:?}");
    assert!((corner.height() - life.height()).abs() < 0.5 && (corner.height() - bar).abs() < 0.5, "the bar's height, as Life's: {corner:?}, Life {life:?}");
    let word = humanity_core::i18n::t_dyn(&play.label).to_string();
    let said = texts(&out).into_iter().find(|(w, r)| *w == word && corner.contains(r.center()));
    assert!(said.is_some(), "Play's corner says its word, \"{word}\", as Life's says Life");
    // Its pages, up from it in the file's order.
    let mut buttons: Vec<(String, Rect)> = pages
        .iter()
        .map(|b| (humanity_core::i18n::t_dyn(&b.label).to_lowercase(), drawn(&ctx, rb::button_id(&b.id)).unwrap_or_else(|| panic!("{} has its icon in Play's column", b.id))))
        .collect();
    buttons.sort_by(|a, b| b.1.bottom().total_cmp(&a.1.bottom()));
    assert_eq!(buttons.iter().map(|(w, _)| w.clone()).collect::<Vec<_>>(), file_order, "the file's order, up from the corner");
    // A seventh of a button's height between them where the window has the room (13.40).
    let air = corner.top() - buttons[0].1.bottom();
    assert!((-0.5..=buttons[0].1.height() / 7.0 + 0.5).contains(&air), "the first stands on Play's corner: {:?}, the corner {corner:?}", buttons[0].1);
    // The corner: its hint where the pointer rests.
    ctx.global_style_mut(|st| {
        st.interaction.tooltip_delay = 0.0;
        st.interaction.show_tooltips_only_when_still = false;
    });
    for _ in 0..3 {
        frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(Pos2::new(s * 0.25, TV.y - s * 0.25))]);
    }
    let hinted = !crate::gui::widgets::hint::audit::up(&ctx).is_empty();
    assert!(hinted, "Play's corner shows its hint where the pointer rests");
    // A press on a page opens it; its button is marked then.
    let pick = pages[1];
    let at = drawn(&ctx, rb::button_id(&pick.id)).expect("the page's button");
    click(&ctx, &mut theme, &mut state, at.center());
    assert_eq!(state.shell.active_page, pick.page, "a press on {} opens it", pick.id);
    let out = settle(&ctx, &mut theme, &mut state);
    let green = shades(&theme, play);
    let marked = |rect: Rect, fill: Color32| shapes(&out).into_iter().any(|sh| matches!(sh, Shape::Rect(r) if r.rect == rect && r.fill == fill));
    assert!(marked(at, green.middle), "{}'s button is marked in Play's colour while its page shows", pick.id);
    assert!(marked(at.with_max_x(at.left() + 4.0), green.bright), "and by a bar of its bright shade at the window's side");
    // Tab: from System's corner to Play's, along the row in the file's order, to the door; each page
    // said selected only while its page shows.
    ctx.enable_accesskit();
    ctx.memory_mut(|m| m.request_focus(rb::names_id()));
    settle(&ctx, &mut theme, &mut state);
    let tab = || {
        vec![
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE },
        ]
    };
    frame(&ctx, &mut theme, &mut state, tab());
    assert_eq!(ctx.memory(|m| m.focused()), Some(corner_id("play")), "Tab reaches Play's corner after System's question mark");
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
/// the Menu button and the path "H · Menu"): with the corners the top bar holds the clock
/// and Back and Forward, each on a band as wide as the bell's (13.29), on a page and on a realm's table of contents; no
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
            assert!((r.width() - icon_band_width(&ctx, &theme)).abs() < 0.5 && (r.height() - row_height(&ctx, &theme)).abs() < 0.5, "{realm:?}: {id} is a band of the bar as wide as the bell's: {r:?}");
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

/// SYSTEM'S TABLE OF CONTENTS OPENS WITH THE TITLE SCREEN (13.39, 2026-12-31; the operator could not find the way back to
/// it): the first row under System's name, above every group, and a press shows it. It is in no column, and in no other
/// realm's list; the website's front page, which the desktop has no page for, is not here.
#[test]
fn systems_list_opens_with_the_title_screen() {
    use super::super::realm_buttons as rb;
    let (ctx, mut theme, _p) = app();
    let row = |id: &str| Id::unique(("menu_page_row", id));
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    assert!(drawn(&ctx, rb::button_id("title_screen")).is_none(), "no button in System's column");
    open_realm(&mut state, "system");
    settle(&ctx, &mut theme, &mut state);
    let title = drawn(&ctx, row("title_screen")).expect("the title screen is listed");
    let menu = navigation::menu();
    let system = menu.realms.iter().find(|r| r.id == "system").expect("System");
    for b in system.groups.iter().flat_map(|g| &g.items) {
        let at = drawn(&ctx, row(&b.id)).unwrap_or_else(|| panic!("{} is listed", b.id));
        assert!(title.bottom() <= at.top(), "above {}: {title:?}, {at:?}", b.id);
    }
    assert!(drawn(&ctx, row("front_door")).is_none(), "the front page is the website's");
    click(&ctx, &mut theme, &mut state, title.center());
    assert_eq!(state.shell.active_page, GuiPage::Title, "a press shows the title screen");
    let mut state = on(GuiPage::Notes);
    open_realm(&mut state, "play");
    settle(&ctx, &mut theme, &mut state);
    assert!(drawn(&ctx, row("title_screen")).is_none(), "and in no other realm's list");
}

/// THE BOTTOM RIGHT CORNER IS THE CHAT BUTTON (13.38, the operator, 2026-12-24: "What if we make the only
/// button on the bottom right the chat button?"; on a band beside Society's corner from 13.12 until then): the
/// corner in the window's very corner says Chat, in Society's colours, with nothing on its slanted end; a press
/// or Enter opens the chat box over the page you are on and closes it again, up and to the left from there,
/// beside the column ("Like the button expands"). It is lit while the box is open, not for being on one of
/// Society's pages, and a conversation unread puts the dot at its word. Humanity, which the corner opened
/// before, is in its column.
#[test]
fn the_bottom_right_corner_is_the_chat_button() {
    use super::super::realm_buttons as rb;
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Votes);
    let out = settle(&ctx, &mut theme, &mut state);
    let bar = row_height(&ctx, &theme);
    let button = drawn(&ctx, corner_id("society")).expect("the corner is drawn");
    assert_eq!((button.right(), button.bottom(), button.height()), (TV.x, TV.y, bar), "in the window's corner, the bar's height: {button:?}");
    let says = |out: &egui::FullOutput| texts(out).into_iter().filter(|(_, r)| button.contains_rect(*r)).map(|(s, _)| s).collect::<Vec<_>>();
    assert_eq!(says(&out), ["Chat"], "its word");
    assert!(ctx.memory(|m| m.area_rect(Id::unique("hos_chat_button"))).is_none(), "and no other chat button");
    assert!(drawn(&ctx, rb::button_id("humanity")).is_some(), "Humanity is in its column");
    let accent = theme.accent();
    let dot = |out: &egui::FullOutput| shapes(out).iter().any(|s| matches!(s, Shape::Circle(c) if c.fill == accent && button.contains(c.center)));
    assert!(!dot(&out), "nothing unread: no dot");
    // On a page of Society's, the box shut: the corner is not lit; its column's icon and the edges say where you are.
    let underlined = |out: &egui::FullOutput| shapes(out).iter().any(|s| matches!(s, Shape::LineSegment { points, stroke } if stroke.width == 2.0 && points.iter().all(|p| button.contains(*p))));
    assert!(!underlined(&out), "not lit while the box is shut");
    state.chat.chat_dms = vec![crate::gui::ChatDm { user_name: "Ada".into(), user_key: "k".into(), last_message: String::new(), timestamp: String::new(), unread: true }];
    click(&ctx, &mut theme, &mut state, button.center());
    assert!(state.chat.chat_box.open && state.shell.active_page == GuiPage::Votes, "a press opens the box over the page");
    let out = settle(&ctx, &mut theme, &mut state);
    assert!(underlined(&out), "lit while it is open");
    assert!(dot(&out), "a conversation unread: the dot at its word");
    let chat_box = ctx.memory(|m| m.area_rect(Id::unique("hos_chat_box"))).expect("the chat box opens");
    assert!(chat_box.bottom() <= button.top() + 0.5, "the box stands above the corner's bar: {chat_box:?}, the corner {button:?}");
    let side = placed(&ctx, &theme, "society").column.expect("Society's column").left();
    assert!((chat_box.right() - side).abs() < 0.5, "the box stands beside Society's column: {chat_box:?}, the column from {side}");
    assert!((chat_box.bottom() - (TV.y - bar)).abs() < 0.5, "the box stands on the bottom bar: {chat_box:?}, the bar {bar}");
    // Pressed again it closes it; Enter on it does as a press.
    click(&ctx, &mut theme, &mut state, button.center());
    assert!(!state.chat.chat_box.open, "a press on it again closes the chat box");
    let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
    ctx.memory_mut(|m| m.request_focus(corner_id("society")));
    settle(&ctx, &mut theme, &mut state);
    frame(&ctx, &mut theme, &mut state, vec![enter(true), enter(false)]);
    assert!(state.chat.chat_box.open, "Enter on it opens the box too");
}

/// THE TINT SPLITS ROUND THE CHAT BOX (13.17, the operator, 2026-12-18: "The chat would have the blue
/// facing inwards to the chat and the red of life would adjust to the edge of the expanded chat"): on
/// Notes (Life's) with the box open, Life's tint keeps off the box and runs along its edge, full just
/// outside it; inside the box Society's blue (the chat's realm) faces inward from its edges, full at
/// them, half half its depth in (`realm_area_depth` of the box's shorter side), clear in its middle.
/// The box's edge is the chat's colour too. Closed, no blue is drawn and
/// Life's tint no longer runs along where the box stood.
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
    let bar = row_height(&ctx, &theme);
    let l = layout(&ctx, &theme, &navigation::menu());
    assert!(l.left > 0.0 && (room.left(), room.right()) == (l.left, TV.x - l.right), "and stands between the corners' columns (13.25): {room:?}");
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

/// THE CORNERS ARE PAINTED IN THEIR SHADES (13.26, 2026-12-22, the operator: "The corner triangle
/// with the main icon is the brightest, then the date area is darker, then the vertical area is
/// darker."), in all four, the corner you are in or not: the triangle in its bright shade, the piece
/// beside it (the clock, the door, the chat button) in its own colour, the word's section in its deep one
/// and the column of icons a step darker (13.30: "Just different from the life button"); System's band is the WIP badge, the warning's yellow. The main icon and the
/// words are in inks that read on them (theme/realm_shades_tests.rs measures those). Seen red 2026-12-23
/// with the triangle in the middle shade: "life's triangle is its bright shade".
#[test]
fn each_corner_is_painted_in_its_shades() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    let out = settle(&ctx, &mut theme, &mut state);
    let menu = crate::gui::navigation::menu();
    let screen = Rect::from_min_size(Pos2::ZERO, TV);
    let filled: Vec<(Vec<Pos2>, Color32)> = shapes(&out)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Path(p) if p.closed && p.fill != Color32::TRANSPARENT => Some((p.points, p.fill)),
            _ => None,
        })
        .collect();
    let fill = |points: &[Pos2]| filled.iter().find(|(p, _)| p == points).map(|(_, c)| *c);
    let bands = [(Corner::TopRight, theme.warning()), (Corner::TopLeft, theme.realm_life().middle), (Corner::BottomLeft, theme.realm_play().middle)];
    let all = layout(&ctx, &theme, &menu);
    for ((r, section), at) in sections(&ctx, &theme, &menu).into_iter().zip(&all.placed) {
        let s = shades(&theme, r);
        let tri = triangle(screen, r.corner, side(&ctx, &theme, LabelStyle::Level));
        // Life's and Play's round pictures stand whole in the corner instead (13.40).
        let round = is_round(corner_icon(&menu, r), LabelStyle::Level);
        assert_eq!(round, matches!(r.id.as_str(), "life" | "play"), "{}: a round picture", r.id);
        assert_eq!(fill(&tri), (!round).then_some(s.bright), "{}'s triangle is its bright shade", r.id);
        assert_eq!(fill(&section), Some(s.deep), "{}'s word stands on its deep shade", r.id);
        let column = column_shape(r.corner, at.column.expect("every corner has its column on the TV"), all.slant);
        assert_eq!(fill(&column), Some(s.column()), "{}'s icons stand a step darker than its word", r.id);
        // The question mark's part, the column's slanted end with it, a step darker again (13.33).
        if let Some((_, q)) = at.spots.iter().find(|(s, _)| *s == super::super::realm_buttons::Slot::Names) {
            let end = column_shape(r.corner, at.column.expect("its column").with_min_y(q.top()), all.slant);
            assert_eq!(fill(&end), Some(s.end()), "the question mark stands on a darker part of {}'s column", r.id);
        }
        // The band shares the section's slanted end.
        let band = filled.iter().find(|(p, _)| p.len() == 4 && *p != section.to_vec() && p.contains(&section[1]) && p.contains(&section[2]));
        let want = bands.iter().find(|(c, _)| *c == r.corner).map(|(_, c)| *c);
        assert_eq!(band.map(|(_, c)| *c), want, "{}'s band", r.id);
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
/// release build: tests run unoptimized, where egui itself is several times slower. Seen red 2026-12-14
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
    let mut yard = crate::gui::headless::Yardstick::new();
    let mut idle = std::time::Duration::ZERO;
    for _ in 0..200 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), ..Default::default() };
        let mut took = 0.0;
        let out = ctx.run_pass(input, |ctx| {
            let t0 = std::time::Instant::now();
            draw_first(ctx, &theme, &mut state);
            let first = t0.elapsed();
            crate::gui::pages::menu::bar::draw(ctx, &theme, &mut state);
            let t1 = std::time::Instant::now();
            draw(ctx, &theme, &mut state);
            took = (first + t1.elapsed()).as_secs_f64() * 1000.0;
        });
        idle = out.viewport_output.get(&egui::ViewportId::ROOT).map_or(std::time::Duration::MAX, |v| v.repaint_delay);
        yard.turn(took);
    }
    println!("the four corners, 2560x1440: {yard}");
    // Judged against a fixed piece of egui drawing on the same machine (gui/headless.rs
    // `Yardstick`, 2026-12-22, BUG-680): 3.1 to 3.6 times it on two of GitHub's kinds of machine, busy
    // or not, and 33 or more with the menu file read each time it is asked for (seen red that day). The
    // limit in milliseconds it had was raised from 1.5 to 4 for busy machines alone, then to 6.
    // 5.5 times in a build optimised a little (GitHub's whole run since 2026-12-31).
    assert!(yard.times() < 12.0, "the corners cost {yard}: a blow-up");
    // Held to a whole second, the clock's next one is a second away.
    assert!(idle <= std::time::Duration::from_secs(1) && idle > std::time::Duration::from_millis(900), "an idle frame with the corners asks for one frame, at the clock's next second: {idle:?}");
    // The tint's mesh alone (13.13), round the shapes the corners stand on over Notes.
    let shapes = frame_shapes(&ctx, &theme, &crate::gui::navigation::menu());
    let screen = Rect::from_min_size(Pos2::ZERO, TV);
    let mut yard = crate::gui::headless::Yardstick::new();
    for _ in 0..200 {
        let t0 = std::time::Instant::now();
        std::hint::black_box(vignette_mesh(screen, &shapes, theme.realm_life().middle, theme.realm_area_alpha, TV.y * theme.realm_area_depth));
        yard.turn(t0.elapsed().as_secs_f64() * 1000.0);
    }
    let m = vignette_mesh(screen, &shapes, theme.realm_life().middle, theme.realm_area_alpha, TV.y * theme.realm_area_depth);
    println!("the tint's mesh: {yard}, {} points, {} triangles", m.vertices.len(), m.indices.len() / 3);
    // 0.8 to 1.1 times it, and 7.2 to 8.6 with cells a quarter the size (seen red 2026-12-22). In a build optimised a little, as GitHub's
    // whole run is since 2026-12-31, 2.8 to 3.1 times: egui's own drawing gains more by it.
    assert!(yard.times() < 5.0, "the tint's mesh costs {yard}: a blow-up");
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

/// The sections' edges in a pass: open lines of three points that start at a column's inner side on
/// its bar's ([`inner_edge`]; a chevron of an arrow button starts nowhere near one).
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
/// System grey, Play green, Society blue (not the cyan rung 1 shipped), and each one's bright shade its
/// lighter partner (13.12: "Lighter cyan color that pairs with colorblindness?"; on the triangles since 13.26). Seen red 2026-12-14 with
/// data/gui/theme.ron's `realm_play` put back to rung 1's blue: "the shipped theme: Play is green:
/// (68, 119, 170)".
#[test]
fn the_realm_colours_are_the_operators() {
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", crate::gui::theme::default_theme())] {
        let rgb = |c: Color32| (c.r() as i32, c.g() as i32, c.b() as i32);
        let (r, g, b) = rgb(theme.realm_life().middle);
        assert!(r > g + 60 && r > b + 60, "{whose}: Life is red: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_system().middle);
        assert!(r == g && g == b, "{whose}: System is grey: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_play().middle);
        assert!(g > r + 60 && g > b + 60, "{whose}: Play is green: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_society().middle);
        assert!(b > r + 60 && b > g + 40, "{whose}: Society is blue, not cyan: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_society().bright);
        assert!(g > r + 60 && b > r + 60 && g + b > 380, "{whose}: Society's bright shade is light cyan: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_life().bright);
        assert!(r > g + 60 && r > b + 60 && r + g + b > 550, "{whose}: Life's bright shade is light pink: {:?}", (r, g, b));
        let (r, g, b) = rgb(theme.realm_play().bright);
        assert!(g >= r && g > b + 100 && r + g > 350, "{whose}: Play's bright shade is light pear: {:?}", (r, g, b));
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
/// of either bar, both are the page's own colour, each section ends just after
/// its corner's word (13.25), on Notes and on Wallet alike, and every section's edge is its realm's full colour at the active width,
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
    for page in [GuiPage::Notes, GuiPage::Calculator] {
        let mut state = on(page);
        let out = settle(&ctx, &mut theme, &mut state);
        let (top, bottom) = (row_height(&ctx, &theme), row_height(&ctx, &theme));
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
        for r in &menu.realms {
            let (e, _) = edges.iter().find(|(e, _)| e[0] == start(r.corner)).unwrap_or_else(|| panic!("{}'s edge", r.id));
            let (own, bar) = (placed(&ctx, &theme, &r.id).own, start(r.corner).y);
            let (word_ends, d) = if r.corner.left() { (own.right(), 1.0) } else { (own.left(), -1.0) };
            let past = (e[1].x - word_ends) * d;
            // Or level with its column's inner side, where that is further ("Chat" is shorter than its column is wide).
            let level = (e[1].x - start(r.corner).x).abs() < 0.5;
            assert!(e[1].y == bar && past > 0.0 && (past <= 12.0 || level), "{page:?}: {}'s section ends just after its corner's word: {e:?}, the corner {own:?}", r.id);
            let edge_y = if r.corner.top() { 0.0 } else { TV.y };
            assert_eq!(e[2], Pos2::new(e[1].x + d * top, edge_y), "{page:?}: {}: and turns at 45 degrees to the window's edge", r.id);
        }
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
    let system = placed(&ctx, &theme, "system").own;
    let bar = row_height(&ctx, &theme);
    assert!(badge.right() <= system.left() && badge.right() > system.left() - bar - WORD_GAP, "on the slanted end left of System's section: {badge:?}, System {system:?}");
    assert!(badge.top() == 0.0 && (badge.bottom() - bar).abs() < 0.5, "the bar's height: {badge:?}");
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
/// along every corner's border (each section's inner side, the far side of the last band on its slant:
/// since 13.14 every slant holds a band, the clock and the door on the left ones; since 13.28 the
/// language button's and the bell's lie past the WIP badge's, and since 13.29 Back's, Forward's and the
/// page's tabs past the clock's); half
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
        // Halfway between the left side's two columns, further from both than the tint is deep.
        let (above, below) = (placed(&ctx, &theme, "life").column.expect("its column"), placed(&ctx, &theme, "play").column.expect("its column"));
        let free = (above.bottom() + below.top()) / 2.0;
        assert!(below.top() - above.bottom() > 2.0 * depth, "{page_id:?}: the window's left edge shows between the columns: {above:?}, {below:?}");
        near(Pos2::new(1.0, free), full, "full at the window's left edge");
        near(Pos2::new(depth / 2.0, free), full / 2.0, "half half its depth in from the window's left edge");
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
        // Each column (13.25): full just off its inner side, half half the depth in, nothing on it.
        for r in &menu.realms {
            let c = placed(&ctx, &theme, &r.id).column.expect("its column");
            let (side, d) = if r.corner.left() { (c.right(), 1.0) } else { (c.left(), -1.0) };
            let at = |x: f32| Pos2::new(side + d * x, c.center().y);
            near(at(1.5), full * (1.0 - 1.5 / depth), "full just off a column's inner side");
            near(at(depth / 2.0), full / 2.0, "half half its depth in from a column");
            clear(at(-3.0), "a column");
        }
        let life = edge_of(Corner::TopLeft);
        // The last band on each slant (the top left's is the row of tabs, or Forward on a page that stands
        // alone): full just beyond the far side, nothing on it.
        let (system, play) = (edge_of(Corner::TopRight), edge_of(Corner::BottomLeft));
        let top_left = TopLeftBands::of(&ctx, &theme, &menu, Some(&[Pos2::ZERO, life.0[2], life.0[1], life.0[0]]));
        let mut bands = vec![
            // Nothing stands on the bottom right one's slant (13.38): its section is the last.
            sections_for_test(&ctx, &theme, &menu, Corner::BottomRight),
            super::super::parts_strip::in_bar_at(&ctx, ctx.cumulative_pass_nr() - 1).unwrap_or(top_left.forward),
            super::super::door::band(&ctx, &theme, &[Pos2::new(0.0, TV.y), play.0[2], play.0[1], play.0[0]]),
        ];
        let top_right = TopRightBands::of(&ctx, &theme, &[Pos2::new(TV.x, 0.0), system.0[2], system.0[1], system.0[0]]);
        bands.push(top_right.bell);
        // The bands another lies on, and the tabs of the pages folded together (Notes' Planner): nothing on them.
        for b in top_right.wip.iter().chain([&top_right.size, &top_right.language]).chain(&top_left.clock).chain([&top_left.back, &top_left.forward]) {
            clear(b[0] + (b[2] - b[0]) * 0.5, "a band");
        }
        let tabs: Vec<(String, Rect)> = tabs_drawn(&ctx, &theme);
        assert_eq!(tabs.len(), if page_id == GuiPage::Notes { 3 } else { 0 }, "{page_id:?}: a tab for each page folded together");
        for (id, r) in &tabs {
            clear(r.center(), id);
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
        let r = contrast(*c, theme.realm_life().deep);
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

/// THE QUESTION MARK CALLS FOR THE EYE (13.34, the operator, 2026-12-28: "Let's make the question mark for
/// revealing all the button logos the animated rgb effect like the channeling"): at rest it has a ring in the
/// menu's channeling colour, which changes with the clock and reads at 4.5 to 1 on its part of the column; with
/// animations off the ring stays and holds still. No other button of a column has one.
#[test]
fn the_question_mark_calls_in_the_menus_moving_colours() {
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let menu = navigation::menu();
    let placed = layout(&ctx, &theme, &menu);
    let (r, mark) = menu.realms.iter().zip(&placed.placed).find_map(|(r, p)| p.spots.iter().find(|(s, _)| *s == rb::Slot::Names).map(|(_, at)| (r, *at))).expect("a column ends in the question mark");
    let others: Vec<Rect> = placed.placed.iter().flat_map(|p| &p.spots).filter(|(s, _)| *s != rb::Slot::Names).map(|(_, at)| *at).collect();
    let mut ring_at = |theme: &Theme, time: f64| -> Color32 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TV)), time: Some(time), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| {
            crate::gui::history::frame(ctx, &mut state);
            em::draw_nav_bar(ctx, theme, &mut state);
        });
        let rings: Vec<(Rect, Color32)> = shapes(&out).into_iter().filter_map(|s| match s { Shape::Rect(q) if q.stroke.width > 0.0 => Some((q.rect, q.stroke.color)), _ => None }).collect();
        assert!(!rings.iter().any(|(at, _)| others.contains(at)), "no other button of a column has a ring at rest");
        let help = humanity_core::i18n::t("menu.help");
        assert!(texts(&out).iter().any(|(w, at)| w == help && mark.contains_rect(*at)), "what it is for stands under it, inside the button");
        rings.iter().find(|(at, _)| *at == mark).map(|(_, c)| *c).expect("the question mark has its ring")
    };
    theme.animations_enabled = true;
    theme.nav_active_border_animation = crate::gui::theme::anim::RGB_CYCLE;
    theme.nav_separator_animation_speed = 1.0;
    let mut seen: Vec<Color32> = [100.0, 101.0, 102.0, 103.0].iter().map(|&t| ring_at(&theme, t)).collect();
    for c in &seen {
        let k = contrast(*c, shades(&theme, r).end());
        assert!(k >= 4.5, "the ring {c:?} reads at {k:.1} to 1 on its part of the column");
    }
    seen.dedup();
    assert!(seen.len() >= 3, "the ring's colour moves: {} over 4 moments", seen.len());
    theme.animations_enabled = false;
    assert_eq!(ring_at(&theme, 104.0), ring_at(&theme, 105.0), "animations off hold it still");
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

/// THE CLOCK STANDS JUST AFTER LIFE AND OPENS THE CALENDAR (13.25, the operator, 2026-12-22: "The top
/// remains the life button but, after that becomes the clock horizontally"; 13.14: "Let's do
/// the clock on life. Form YYYY:MM:DD:HH:MM:SS"): the date and time in the operator's form, every
/// number its full figures, on a band in Life's own colour (13.26) along the slanted end of Life's
/// section, level and inside the band, clear of the WIP badge and System's corner; a press opens the
/// Calendar on the day it shows. In UTC it says so (2026-12-17: the operator's zone was UTC and
/// nothing on the clock said why it read the next day). Seen red 2026-12-15 with the seconds one too many: "the operator's form,
/// YYYY:MM:DD:HH:MM:SS", left: "2026:12:15:14:03:10"; and with a press opening nothing: "a press
/// opens the Calendar", left: Notes.
#[test]
fn the_clock_stands_after_life_and_opens_the_calendar() {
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
    let painted = shapes(&out).into_iter().any(|s| matches!(s, Shape::Path(p) if p.closed && p.points == band.to_vec() && p.fill == theme.realm_life().middle));
    assert!(painted, "the band is Life's colour");
    let words = clock::shown(PINNED, 0, clock::utc());
    let (_, r) = texts(&out).into_iter().find(|(s, _)| *s == words).expect("the time is written");
    for p in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()] {
        assert_eq!(polygon_distance(&band, p), 0.0, "the time stands inside its band: {r:?}, band {band:?}");
    }
    let right = top_right_start(&ctx, &theme, &crate::gui::navigation::menu());
    let back = drawn(&ctx, Id::unique("nav_back")).expect("Back");
    assert!((back.left() - band_rect(&band).right()).abs() < 0.5, "Back stands along its end: {back:?}, band {band:?}");
    assert!(band[1].x <= right, "clear of the bell and what follows it to System's corner: band {band:?}, they start at {right}");
    click(&ctx, &mut theme, &mut state, at.center());
    assert_eq!(state.shell.active_page, GuiPage::Calendar, "a press opens the Calendar");
    assert_eq!((state.tools.cal_year, state.tools.cal_month, state.tools.cal_selected_day), (2026, 12, 15), "on the day it shows");
}

/// THE TOP LEFT FADES TO THE RIGHT AS THE TOP RIGHT DOES TO THE LEFT (13.29, 2026-12-23, the operator, of
/// a picture of Life, the clock, the arrows, Profile and Wallet: "We should have this fade with red like the
/// yellow of the top right corner."): the clock, Back, Forward and each tab after them stand end to end on
/// Life's slant, each darker than the one before, on a page with two tabs, with three, with another realm's
/// and with none; and the page's tint keeps off the arrows as it does off the clock.
#[test]
fn the_top_left_fades_from_the_clock_to_the_last_tab() {
    let _pin = Pinned::at(PINNED);
    let menu = navigation::menu();
    for (page, tabs) in [(GuiPage::Notes, 3), (GuiPage::Laws, 2), (GuiPage::Maps, 0)] {
        let (ctx, mut theme, _p) = app();
        let mut state = on(page);
        let out = settle(&ctx, &mut theme, &mut state);
        let life = sections_for_test(&ctx, &theme, &menu, Corner::TopLeft);
        let bands = TopLeftBands::of(&ctx, &theme, &menu, Some(&life));
        let run = [bands.clock.expect("the TV has room for the clock"), bands.back, bands.forward];
        for (k, pair) in [life, run[0], run[1], run[2]].windows(2).enumerate() {
            assert_eq!((pair[0][1], pair[0][2]), (pair[1][0], pair[1][3]), "{page:?}: band {k} lies along the end of what stands before it");
        }
        let painted: Vec<(Vec<Pos2>, Color32)> = shapes(&out).into_iter().filter_map(|s| match s {
            Shape::Path(p) if p.closed && p.points.len() == 4 && p.stroke.width > 0.0 => Some((p.points, p.fill)),
            _ => None,
        }).collect();
        let mut fills: Vec<(String, Color32)> = Vec::new();
        for (name, band) in ["the clock", "Back", "Forward"].iter().zip(&run) {
            let fill = painted.iter().find(|(at, _)| at == &band.to_vec()).unwrap_or_else(|| panic!("{page:?}: {name} is a band")).1;
            fills.push((name.to_string(), fill));
        }
        let mut at = tabs_drawn(&ctx, &theme);
        at.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        assert_eq!(at.len(), tabs, "{page:?}: its tabs: {at:?}");
        for (id, r) in at {
            let on_it = |points: &[Pos2]| points[0].x > r.left() && points[1].x > r.right() && points[3].x < r.left() + r.height() && points[2].x < r.right();
            let fill = painted.iter().find(|(points, _)| on_it(points)).unwrap_or_else(|| panic!("{page:?}: the tab {id} at {r:?} is painted: {painted:?}")).1;
            fills.push((id, fill));
        }
        for pair in fills.windows(2) {
            let ((a, ca), (b, cb)) = (&pair[0], &pair[1]);
            assert!(Theme::luminance(*ca) > Theme::luminance(*cb), "{page:?}: {b} is darker than {a}: {fills:?}");
        }
        let kept = frame_shapes(&ctx, &theme, &menu);
        for band in run {
            assert!(kept.contains(&band.to_vec()), "{page:?}: the tint keeps off {band:?}");
        }
    }
}

/// THE DOOR GOES STRAIGHT INTO THE WORLD (13.14, the operator: "for play I like the idea of the door
/// for immediate entry on the sliver"): a band in Play's own colour (13.26) along the slanted end of
/// Play's section, a door in its middle; a press goes into the world (pages/avatar.rs `enter_world`),
/// with nothing played yet through the character picker; Play's corner still opens Play's own page.
/// Seen red 2026-12-15 with a press doing nothing: "a press goes into the world", left: Notes; and
/// with the band painted in the bell's colour: "the band is the theme's realm_door" (its own token then).
#[test]
fn the_door_goes_straight_into_the_world() {
    use super::super::door;
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    let out = settle(&ctx, &mut theme, &mut state);
    let at = drawn(&ctx, Id::unique("nav_door")).expect("the door is drawn");
    let (reach, bar) = (section_reach(&ctx, &theme, "play"), row_height(&ctx, &theme));
    let band = door::band(&ctx, &theme, &section(Rect::from_min_size(Pos2::ZERO, TV), Corner::BottomLeft, bar, reach));
    assert_eq!((band[3], band[0]), (Pos2::new(reach, TV.y - bar), Pos2::new(reach + bar, TV.y)), "the band lies along Play's slanted end: {band:?}");
    assert!(band_rect(&band).contains(at.center()), "the door takes clicks on its band: {at:?}, band {band:?}");
    let painted = shapes(&out).into_iter().any(|s| matches!(s, Shape::Path(p) if p.closed && p.points == band.to_vec() && p.fill == theme.realm_play().middle));
    assert!(painted, "the band is Play's colour");
    // It says what it does: Start for who has not played yet, Continue for who has.
    let says = |out: &[Shape], w: &str| out.iter().any(|s| matches!(s, Shape::Text(t) if t.galley.text() == w && band_rect(&band).contains(t.visual_bounding_rect().center())));
    assert!(says(&shapes(&out), "Start") && !says(&shapes(&out), "Continue"), "nobody has played yet");
    state.player.launcher_last_world = "local:home".to_string();
    assert!(says(&shapes(&settle(&ctx, &mut theme, &mut state)), "Continue"), "somebody who has played goes on");
    let ink = theme.realm_ink_on(theme.realm_play().middle);
    let door = shapes(&out).into_iter().any(|s| matches!(s, Shape::Mesh(m) if m.vertices.len() == 4 && m.vertices.iter().all(|v| v.color == ink && band_rect(&band).contains(v.pos))));
    assert!(door, "the door is drawn on its band in the band's ink");
    click(&ctx, &mut theme, &mut state, at.center());
    assert_eq!(state.shell.active_page, GuiPage::None, "a press goes into the world");
    assert!(state.player.launcher_open_select, "with nothing played yet, through the character picker");
    let mut state = on(GuiPage::Notes);
    settle(&ctx, &mut theme, &mut state);
    let play = drawn(&ctx, corner_id("play")).expect("Play's corner");
    click(&ctx, &mut theme, &mut state, play.center());
    assert_eq!(state.shell.active_page, GuiPage::Game, "Play's corner opens Play's own page");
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

/// Every control of the corners by name, with the id it takes clicks and the keyboard by, in the order
/// they read: each corner and its column from it (System's to the question mark); after Life's the clock, Back and Forward, the tabs of
/// the pages folded together ("tab <page>"), the bell, the language, the size and the WIP badge; the door
/// after Play's. The bottom right corner, "society", is the chat button (13.38).
fn bar_controls(ctx: &egui::Context, theme: &Theme) -> Vec<(String, Id)> {
    use super::super::realm_buttons as rb;
    let menu = navigation::menu();
    // A realm's corner, then its column as it stands this pass: "<realm>:<page>", "<realm>:more".
    let corner = |id: &str| -> Vec<(String, Id)> {
        let mut out = vec![(id.to_string(), corner_id(id))];
        let r = menu.realms.iter().find(|r| r.id == id).expect("a realm");
        let pages = rb::pages(r);
        out.extend(placed(ctx, theme, id).spots.iter().map(|(s, _)| match s {
            rb::Slot::Page(i) => (format!("{id}:{}", pages[*i].id), rb::button_id(&pages[*i].id)),
            rb::Slot::More => (format!("{id}:more"), rb::more_id(id)),
            rb::Slot::Names => (format!("{id}:names"), rb::names_id()),
        }));
        out
    };
    let named = |n: &str, id: &str| (n.to_string(), Id::unique(id));
    let mut out = corner("life");
    out.extend([named("clock", "nav_clock"), named("back", "nav_back"), named("forward", "nav_forward")]);
    out.extend(tabs_drawn(ctx, theme).into_iter().map(|(id, _)| (format!("tab {id}"), super::super::parts_strip::part_id(&id))));
    out.extend([named("bell", "nav_bell"), named("language", "nav_language"), named("size", "nav_size"), named("wip", "nav_wip_badge")]);
    out.extend(corner("system"));
    out.extend(corner("play"));
    out.push(named("door", "nav_door"));
    out.extend(corner("society"));
    out
}

/// The tabs of the pages folded together that stand in the top bar this frame, by page (13.28).
fn tabs_drawn(ctx: &egui::Context, theme: &Theme) -> Vec<(String, Rect)> {
    let menu = navigation::menu();
    let parts = menu.realms.iter().flat_map(|r| r.groups.iter().flat_map(|g| g.items.iter())).flat_map(|b| b.parts.iter());
    parts.filter_map(|p| drawn(ctx, super::super::parts_strip::part_id(&p.id)).map(|r| (p.id.clone(), r))).filter(|(_, r)| r.center().y < row_height(ctx, theme)).collect()
}

/// Where each control in the bars stands this frame.
fn bar_rects(ctx: &egui::Context, theme: &Theme) -> Vec<(String, Rect)> {
    bar_controls(ctx, theme).into_iter().filter_map(|(n, id)| drawn(ctx, id).map(|r| (n, r))).collect()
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

/// THE KEYBOARD READS THE CORNERS IN ORDER, THE TOP BAR FIRST (13.6 item 7: the corners named in a
/// fixed order): from nothing held, Tab reaches Life and its pages, the clock, Back (Forward rests:
/// nothing to go forward to), Planner's three tabs, the bell, the language, the size, the WIP badge, System
/// and its pages, then Play and
/// its pages, the door, and the chat corner with Society's pages, and then the page; each with its name for a screen reader, the corners "selected"
/// when lit, and each showing its hint while it holds the keyboard. Seen red 2026-12-17 (the audit
/// before corners.rs `draw_first`): the four corners after the door, "back, menu, crumb_home,
/// crumb_parent, clock, wip, door, life, system, play, society, bell". Each realm's
/// pages follow its corner in the file's order, System's ending in More.
/// Seen red 2026-12-25 with the size drawn before the language.
#[test]
fn tab_reads_each_corner_then_its_pages() {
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
            None => break,
        };
        let info = info.unwrap_or_else(|| panic!("{name}: a screen reader hears it when it takes the keyboard"));
        assert!(info.label.as_deref().is_some_and(|l| !l.is_empty()), "{name}: it has a name: {info:?}");
        if ["life", "system", "play", "society"].contains(&name.as_str()) {
            assert_eq!(info.selected, Some(name == "life"), "{name}: selected for a screen reader only while lit (Notes is Life's)");
        } else if name.contains(':') {
            assert_eq!(info.selected, Some(name == "life:tasks"), "{name}: a page's button, selected only while its page shows (Notes is folded into Planner, 13.23)");
        } else if name.starts_with("tab ") {
            assert_eq!(info.selected, Some(name == "tab notes"), "{name}: a tab, selected only for the page on screen");
        }
        frame(&ctx, &mut theme, &mut state, Vec::new());
        let hinted = !crate::gui::widgets::hint::audit::up(&ctx).is_empty();
        assert!(hinted, "{name}: its hint shows while it holds the keyboard");
        walk.push(name);
    }
    // Forward is greyed with nothing to go forward to: no keyboard stop.
    let want: Vec<String> = controls.iter().map(|(n, _)| n.clone()).filter(|n| n != "forward").collect();
    assert!(want.len() >= 35 && want.iter().any(|n| n == "system:more") && want.iter().any(|n| n == "tab calendar"), "every realm's buttons and Planner's tabs are in the walk: {want:?}");
    assert_eq!(walk, want, "Tab reads each corner then its pages, the top bar first, then the page");
}

/// NOTHING IN THE BARS OVERLAPS OR LEAVES THE WINDOW, AT ANY WIDTH A COMPUTER'S WINDOW TAKES: from the
/// TV's 2560 points to 640, on Notes reached from Apps and on Settings. The columns' icons count too (13.25). On a narrow window the clock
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
            for must in ["life", "system", "play", "society", "back", "forward", "bell", "wip", "language", "size", "door"] {
                assert!(names.contains(&must), "{w}x{h}: {must} is drawn: {names:?}");
            }
            for (i, (a, ra)) in rects.iter().enumerate() {
                assert!(ra.left() >= -0.5 && ra.right() <= w + 0.5 && ra.top() >= -0.5 && ra.bottom() <= h + 0.5, "{w}x{h}: {a} stays in the window: {ra:?}");
                for (b, rb) in &rects[i + 1..] {
                    let o = ra.intersect(*rb);
                    assert!(o.width() <= 0.5 || o.height() <= 0.5, "{w}x{h}: {a} and {b} overlap {:.1} x {:.1}", o.width(), o.height());
                }
            }
            // The clock shows wherever it fits: down to 1024 wide since the bell and the language button
            // stand in the bar (13.28). The same with the tabs of the pages folded together there.
            println!("{w}x{h}: {names:?}");
            if w >= 1024.0 {
                assert!(names.contains(&"clock"), "{w}x{h}: the clock shows");
            }
            if notes && w >= 1280.0 {
                assert!(names.contains(&"tab notes"), "{w}x{h}: Planner's tabs are in the bar");
            }
        }
    }
}


/// EVERY CONTROL OF THE CORNERS ANSWERS THE POINTER: resting on each (the four corners, every icon in
/// their columns, Back, the clock, the tabs, the bell, the language button, the WIP badge, the door and
/// the chat button), it is the one a press
/// would reach and its hint shows, on one line that covers no other control; Forward, greyed with nothing to go forward to, takes no press and
/// still says why. Seen red 2026-12-17 with the bell's band claimed at a rect of the
/// screen's inside its Area (notice_bell.rs): the Area grew to 204 x 400 points and Society's corner
/// stopped taking the pointer (its response read hovered: false, the pointer on its word); and
/// 2026-12-22 with a bar's line begun at the window's side: "life: its line covers life:profile".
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
    let window = Rect::from_min_size(Pos2::ZERO, TV);
    let menu = navigation::menu();
    for (name, r) in rects.clone() {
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
            assert_eq!(Some(id), want, "{name}: a press at its middle reaches it, on {layer:?}");
        }
        let hinted = !crate::gui::widgets::hint::audit::up(&ctx).is_empty();
        assert!(hinted, "{name}: its hint shows while the pointer rests on it");
        // One line (13.25, the operator: "mouse over shows horizontal text then description continue
        // right"): on the window and over no other control; an icon's from its column's inner side, level
        // with it.
        let line = crate::gui::widgets::painted_card::rect(&ctx, Id::unique(crate::gui::widgets::hint::LINE_ID)).unwrap_or_else(|| panic!("{name}: its line is drawn"));
        assert!(window.contains_rect(line), "{name}: its line is on the window: {line:?}");
        for (other, at) in &rects {
            assert!(!line.shrink(0.5).intersects(*at), "{name}: its line {line:?} covers {other} at {at:?}");
        }
        let column = menu.realms.iter().filter_map(|r| placed(&ctx, &theme, &r.id).column.map(|c| (r.corner.left(), c))).find(|(_, c)| c.contains_rect(r));
        if let Some((left, c)) = column {
            let (from, side) = if left { (line.left(), c.right()) } else { (line.right(), c.left()) };
            assert!((from - side).abs() < 0.5 && (line.center().y - r.center().y).abs() < 1.0, "{name}: it goes on from the icon in its own row: {line:?}, the icon {r:?}");
            assert!(line.height() < 2.0 * r.height(), "{name}: on one line: {line:?}");
        }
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
        // on the clock's light pink band was under 2 to 1): every corner's shades and the WIP badge's yellow.
        let corners = [("Life", theme.realm_life()), ("System", theme.realm_system()), ("Play", theme.realm_play()), ("Society", theme.realm_society())];
        let shades = corners.into_iter().flat_map(|(n, s)| [(n, s.bright), (n, s.middle), (n, s.deep), (n, s.column()), (n, s.end())]);
        for (name, ground) in shades.chain([("warning", theme.warning())]) {
            let edge = theme.hover_stroke_on(ground);
            let r = contrast(edge.color, ground);
            assert!(r >= 3.0, "{whose}: the hover outline on {name} is {r:.2} to 1");
            assert_eq!(edge.width, theme.hover_stroke().width, "{whose}: on {name}, the hover outline's width");
        }
    }
}

#[path = "corners_every_name_tests.rs"]
mod every_name;

/// THE WORLD GETTING READY SHOWS IN PLAY'S CORNER (prep_band.rs, the operator, 2026-12-29: "Can we make this preparing 3D
/// world gui in the center of the screen part of the green menu at the bottom left?"): inside the bar along the bottom,
/// between the door and the chat button, as wide for a short step as for a long one so its button stands still, and its
/// button says so when it is pressed. Without the bars there is no band, and world_prep.rs draws its card.
#[test]
fn the_world_getting_ready_shows_in_plays_corner() {
    use super::super::prep_band::{self, Preparing};
    let lines = ["Step 1 of 10: ready".to_string(), "Step 4 of 10: the drawing programs for every kind of surface, the longest step".to_string()];
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Notes);
    let mut pass = |size: Vec2, line: usize, bars: bool, events: Vec<egui::Event>| {
        let mut stay = None;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), events, ..Default::default() };
        let _ = ctx.run_pass(input, |ctx| {
            if bars {
                em::draw_nav_bar(ctx, &mut theme, &mut state);
            }
            stay = prep_band::draw(ctx, &theme, &Preparing { line: &lines[line], lines: &lines, done: 0.3 });
        });
        let at = ctx.memory(|m| m.area_rect(Id::unique(prep_band::BAND_ID)));
        (stay, at, drawn(&ctx, Id::unique("nav_door")), drawn(&ctx, corner_id("society")).map_or(size.x, |r| r.left()), row_height(&ctx, &theme))
    };
    assert_eq!(pass(TV, 1, false, Vec::new()).0, None, "no bars, no band");
    for size in [TV, Vec2::new(1000.0, 700.0)] {
        for _ in 0..3 {
            pass(size, 1, true, Vec::new());
        }
        let (stay, at, door, chat, h) = pass(size, 1, true, Vec::new());
        let (at, door) = (at.expect("the band"), door.expect("the door"));
        assert_eq!(stay, Some(false), "shown, and nothing pressed");
        assert!(at.top() >= size.y - h - 0.5 && at.bottom() <= size.y + 0.5, "{size:?}: inside the bar along the bottom: {at:?}");
        assert!(at.left() > door.left() && at.right() <= chat, "{size:?}: between the door {door:?} and the chat's corner at {chat}: {at:?}");
        assert_eq!(pass(size, 0, true, Vec::new()).1, Some(at), "{size:?}: as wide for a short step");
        // Its button: the last thing before the slant at its end.
        let spot = Pos2::new(at.right() - h - 24.0, at.center().y);
        let button = |pressed| egui::Event::PointerButton { pos: spot, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        pass(size, 1, true, vec![egui::Event::PointerMoved(spot)]);
        pass(size, 1, true, vec![button(true)]);
        assert_eq!(pass(size, 1, true, vec![button(false)]).0, Some(true), "{size:?}: Stay on the pages");
    }
}

/// THE CHAT CORNER'S HINT NEVER LIES OVER ITS OPEN BOX (BUG-945, 2027-01-01): a press on the corner opens
/// the box and leaves the pointer on the corner, and its hint stood across the line to write in. Shut, the
/// hint stands by the corner as every corner's does.
///
/// Seen red 2027-01-01 on the corner before: "the hint [[1552.6 1338.0] - [2458.0 1388.0]] lies over the box
/// Some([[2120.0 960.0] - [2560.0 1440.0]])".
#[test]
fn the_chat_corners_hint_keeps_off_its_open_box() {
    crate::config::keep_saves_off_disk();
    let (ctx, mut theme, _p) = app();
    let mut state = on(GuiPage::Settings);
    settle(&ctx, &mut theme, &mut state);
    ctx.global_style_mut(|st| {
        st.interaction.tooltip_delay = 0.0;
        st.interaction.show_tooltips_only_when_still = false;
    });
    let at = Pos2::new(TV.x - 60.0, TV.y - 10.0);
    for open in [false, true] {
        state.chat.chat_box.open = open;
        for _ in 0..4 {
            frame(&ctx, &mut theme, &mut state, vec![egui::Event::PointerMoved(at)]);
        }
        let hints = crate::gui::widgets::hint::audit::up(&ctx);
        assert!(!hints.is_empty(), "box open {open}: the corner shows its hint");
        let boxed = chat_box::rect(&ctx, &theme, &state);
        assert_eq!(boxed.is_some(), open, "the box is {open}");
        for h in &hints {
            assert!(boxed.is_none_or(|b| !b.intersects(*h)), "the hint {h:?} lies over the box {boxed:?}");
            assert!(open || h.bottom() > TV.y * 0.9, "with the box shut it stands by its corner: {h:?}");
        }
    }
}
