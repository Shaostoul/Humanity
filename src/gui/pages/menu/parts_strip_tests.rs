// Child of pages/menu/parts_strip.rs (#[path]): the pages folded together (navigation-redesign.md
// 13.23, 2026-12-21, the operator: "Fold them all"), as tabs in the top bar (13.28) and as a strip under it,
// drawn headless and read back from egui's last pass. Each test was seen red once; what it saw is at the test.

use super::*;
use crate::gui::pages::menu::prefs::TopBar;
use crate::gui::theme::load_theme;
use crate::gui::{How, NavDisplayMode};

const TV: Vec2 = egui::vec2(2560.0, 1440.0);
const PHONE: Vec2 = egui::vec2(412.0, 915.0);

/// The phone preview off again when dropped, so the next test on the thread is a computer.
struct Preview;
impl Drop for Preview {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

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

/// A state with `bar` chosen, on the page `b` opens, as a press on its button leaves it.
fn on(bar: TopBar, b: &NavButton) -> GuiState {
    let mut state = GuiState::default();
    state.go(GuiPage::Settings, How::Replace);
    state.shell.nav.top_bar = Some(bar);
    super::super::choose(&mut state, b);
    state
}

/// Frames as the app draws them: the top bar, then the page with its strip.
fn frames(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    let mut events = Some(events);
    let mut last = None;
    for _ in 0..3 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)), events: events.take().unwrap_or_default(), ..Default::default() };
        last = Some(ctx.run_pass(input, |ctx| {
            crate::gui::history::frame(ctx, state);
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
            crate::gui::dispatch::draw_tool_page(ctx, state.shell.active_page, theme, state);
        }));
    }
    last.expect("three frames")
}

fn click(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, size: Vec2, at: egui::Pos2) {
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    for e in [egui::Event::PointerMoved(at), press(true), press(false)] {
        frames(ctx, theme, state, size, vec![e]);
    }
}

/// Where each of `parts` was laid out last pass, by id.
fn drawn(ctx: &egui::Context, parts: &[NavButton]) -> Vec<(String, Rect)> {
    parts.iter().filter_map(|b| ctx.read_response(part_id(&b.id)).map(|r| (b.id.clone(), r.rect))).collect()
}

/// Every button of the realms that holds pages folded together.
fn folded(menu: &Menu) -> Vec<NavButton> {
    menu.realms.iter().flat_map(|r| r.items.iter()).filter(|b| !b.parts.is_empty()).cloned().collect()
}

/// THE OPERATOR'S FOLDS: 45 BUTTONS MADE 27 (2026-12-21, "Fold them all"), THEN 16 ICONS (13.33,
/// 2026-12-24, "Cut to 16"), AND NO PAGE LOST: Life 5 icons, System 4 (and More), Play 2, Society 5, and
/// the page each corner opens, which has none; what folds into what as he was shown it; each page still
/// in the realms, the button's own page the first of its parts, by its own name.
/// Seen red 2026-12-22 with `desktop_realms` leaving the parts out: "what folds into what".
#[test]
fn the_operators_folds_lose_no_page() {
    use super::super::realm_buttons as rb;
    let menu = navigation::menu();
    let count = |id: &str| menu.realms.iter().find(|r| r.id == id).map(|r| (rb::column_pages(r).len(), rb::pages(r).len()));
    assert_eq!(["life", "system", "play", "society"].map(count), [Some((5, 6)), Some((4, 5)), Some((2, 3)), Some((5, 6))], "16 icons, and a page behind each corner");
    let got: Vec<(String, Vec<String>)> = folded(&menu).into_iter().map(|b| (b.id, b.parts.into_iter().map(|p| p.id).collect())).collect();
    let mut want: Vec<(&str, Vec<&str>)> = vec![
        ("apps", vec!["apps", "calculator", "music", "websites"]),
        ("library", vec!["library", "how_to"]),
        ("own_life", vec!["own_life", "maps"]),
        ("profile", vec!["profile", "wallet"]),
        ("stuff", vec!["stuff", "files", "market"]),
        ("tasks", vec!["tasks", "calendar", "notes"]),
        ("dev", vec!["dev", "ai", "claude", "journal", "performance", "planet_tuner", "testing"]),
        ("relay_control", vec!["relay_control", "server_settings"]),
        ("settings", vec!["settings", "theme"]),
        ("your_home", vec!["your_home", "colony"]),
        ("humanity", vec!["humanity", "mission", "roadmap", "devlog"]),
        ("people", vec!["people", "orgs"]),
        ("rules", vec!["rules", "governance", "laws"]),
        ("watch", vec!["watch", "studio"]),
    ];
    let mut got: Vec<(&str, Vec<&str>)> = got.iter().map(|(b, p)| (b.as_str(), p.iter().map(String::as_str).collect())).collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "what folds into what");
    for b in folded(&menu) {
        assert_eq!((b.parts[0].page, &b.parts[0].section), (b.page, &b.section), "{}: its button opens the first of its parts", b.id);
        assert!(b.parts.iter().all(|p| p.parts.is_empty()), "{}: a part holds no parts", b.id);
    }
}

/// A FOLDED PAGE'S TABS GO BETWEEN ITS PAGES: on every page folded together a button for each, in the
/// file's order, side by side inside the window: on the TV in the top bar with their names (13.28, the
/// operator, 2026-12-23: "Let's move the other pages to the top to the right of the back/forward arrows"),
/// in a 640 wide window, whose bar has no room for them, in the strip under it; the page on screen is marked
/// and it alone, the corner's button of the fold with it; and a press on another opens that page, with
/// the tabs still there. A page that stands alone has none.
/// Seen red 2026-12-22 with `draw` drawing nothing: "library: a button for
/// each page"; and with `here` reading the page without its Dev part: "ai alone is marked".
#[test]
fn the_tabs_go_between_the_pages_folded_together() {
    let menu = navigation::menu();
    for size in [TV, egui::vec2(640.0, 480.0)] {
        for b in folded(&menu) {
            for (i, part) in b.parts.iter().enumerate() {
                let (ctx, mut theme, _p) = app(false);
                let mut state = on(TopBar::Corners, part);
                let out = frames(&ctx, &mut theme, &mut state, size, Vec::new());
                let at = drawn(&ctx, &b.parts);
                assert_eq!(at.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), b.parts.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), "{}: a button for each page", b.id);
                let (bar, sides) = (corners::row_height(&ctx, &theme), corners::layout(&ctx, &theme, &menu));
                let in_bar = size == TV;
                for (id, r) in &at {
                    if in_bar {
                        assert!(r.top() >= 0.0 && r.bottom() <= bar + 0.5, "{id} stands in the top bar: {r:?}, the bar {bar}");
                    } else {
                        assert!((r.top() - bar).abs() < 1.0, "{id} stands under the top bar: {r:?}, the bar {bar}");
                    }
                    assert!(r.left() >= sides.left - 0.5 && r.right() <= size.x - sides.right + 0.5, "{id} stands between the corners' columns: {r:?}");
                }
                if in_bar {
                    for p in &b.parts {
                        let words = places_of(&out, humanity_core::i18n::t_dyn(&p.label));
                        assert!(words.iter().any(|w| at.iter().any(|(id, r)| *id == p.id && r.contains(*w))), "{}: its name is on it: {words:?}", p.id);
                    }
                }
                for pair in at.windows(2) {
                    assert!(pair[1].1.left() >= pair[0].1.right() - 0.5, "{} then {}", pair[0].0, pair[1].0);
                }
                let (ri, here) = menu.realm_button(part.page, part.section.as_deref().unwrap_or("dev")).expect("in a realm");
                assert_eq!(here.id, b.id, "{}: the corner marks the button it is folded into", part.id);
                let tint = crate::gui::pages::escape_menu::tint(corners::colour(&theme, &menu.realms[ri]), 40);
                let bright = corners::shades(&theme, &menu.realms[ri]).bright;
                let marked: Vec<&str> = at.iter().filter(|(_, r)| if in_bar { foot(&out, *r, bright) } else { filled(&out, *r, tint) }).map(|(id, _)| id.as_str()).collect();
                assert_eq!(marked, [part.id.as_str()], "{} alone is marked", part.id);
                // A press on the next one.
                let k = (i + 1) % b.parts.len();
                click(&ctx, &mut theme, &mut state, size, at[k].1.center());
                let next = &b.parts[k];
                assert_eq!(state.shell.active_page, next.page, "{}: a press on {} opens it", part.id, next.id);
                if let Some(s) = &next.section {
                    assert_eq!(&state.shell.active_dev_section, s, "{}: at its part", next.id);
                }
                assert_eq!(drawn(&ctx, &b.parts).len(), b.parts.len(), "{}: the tabs still there", next.id);
            }
        }
    }
    let (ctx, mut theme, _p) = app(false);
    let donate = menu.realm_button(GuiPage::Donate, "").expect("Donate is in a realm").1.clone();
    let mut state = on(TopBar::Corners, &donate);
    frames(&ctx, &mut theme, &mut state, TV, Vec::new());
    assert!(ctx.read_response(part_id("donate")).is_none(), "a page that stands alone has no tabs");
}

/// THE TABS LEAN LIKE THE CLOCK WITH A LINE ON EVERY SLANT (13.28, the operator: "to the right of the
/// back/forward arrows. Make sure to put a diagnol border between those."): right of Forward and before the
/// bell; before the first, between each two and after the last a line of the realm's colour as wide as the
/// sections' edge, at 45 degrees; each tab a step darker than the one before (13.29); the page is not pushed
/// down by a strip.
#[test]
fn slanted_lines_stand_between_the_tabs() {
    let menu = navigation::menu();
    let notes = menu.realm_button(GuiPage::Notes, "").expect("Notes is in a realm").1.clone();
    let part = notes.parts.iter().find(|p| p.page == GuiPage::Notes).expect("Notes is folded into it").clone();
    let (ctx, mut theme, _p) = app(false);
    let mut state = on(TopBar::Corners, &part);
    let out = frames(&ctx, &mut theme, &mut state, TV, Vec::new());
    let (h, line) = (corners::row_height(&ctx, &theme), line_width(&theme));
    let shades = theme.realm_life();
    // The ground under the whole run has no edge of its own; the clock's band, as long, has.
    let slabs = |fills: &[egui::Color32], edged: bool| -> Vec<Vec<egui::Pos2>> {
        out.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Path(p) if p.points.len() == 4 && fills.contains(&p.fill) && (p.stroke.width > 0.0) == edged => Some(p.points.clone()),
            _ => None,
        }).collect()
    };
    let whole = slabs(&[shades.middle], false).into_iter().find(|s| s[0].y == 0.0 && s[2].y == h).expect("the lines' ground under the whole run");
    let whole = &whole;
    let tabs: Vec<Vec<egui::Pos2>> = (0..3).map(|k| {
        let own = slabs(&[shades.faded(RealmShades::tab(k, 3))], true);
        assert_eq!(own.len(), 1, "a tab for each of Planner's pages, a step darker than the one before; tab {k}: {own:?}");
        own.into_iter().next().expect("one")
    }).collect();
    for s in tabs.iter().chain([whole]) {
        for (top, foot) in [(s[0], s[3]), (s[1], s[2])] {
            assert!(((top.x - foot.x) - (foot.y - top.y)).abs() < 0.01, "its ends lean 45 degrees as the clock's do: {s:?}");
        }
    }
    let gaps: Vec<f32> = [tabs[0][0].x - whole[0].x, tabs[1][0].x - tabs[0][1].x, tabs[2][0].x - tabs[1][1].x, whole[1].x - tabs[2][1].x].into();
    assert!(gaps.iter().all(|g| (g - line).abs() < 0.01) && line > 1.0, "a line on every slant: {gaps:?}, {line}");
    let forward = ctx.read_response(Id::unique("nav_forward")).expect("Forward").rect;
    assert!((whole[3].x - (forward.right() - h / 2.0)).abs() < 0.01 && whole[1].x < corners::top_right_start(&ctx, &theme, &menu), "along Forward's end {forward:?} and before the bell: {whole:?}");
}

/// WHERE THE NAMES DO NOT FIT THE ICONS STAND ALONE, THEN THE STRIP TAKES OVER: as the window narrows the
/// tabs of Dev's seven pages keep to the room before the bell, and there is always one row of them.
#[test]
fn the_tabs_give_way_as_the_window_narrows() {
    let menu = navigation::menu();
    let dev = menu.realm_button(GuiPage::Testing, "").expect("Testing is in a realm").1.clone();
    let testing = dev.parts.iter().find(|p| p.page == GuiPage::Testing).expect("Testing is folded into Dev").clone();
    let mut seen = Vec::new();
    for w in [2560.0_f32, 1920.0, 1600.0, 1280.0, 1024.0, 800.0, 640.0] {
        let (ctx, mut theme, _p) = app(false);
        let mut state = on(TopBar::Corners, &testing);
        let size = egui::vec2(w, 720.0);
        let out = frames(&ctx, &mut theme, &mut state, size, Vec::new());
        let at = drawn(&ctx, &dev.parts);
        assert_eq!(at.len(), dev.parts.len(), "{w}: every page has its button");
        let bar = corners::row_height(&ctx, &theme);
        let in_bar = at.iter().all(|(_, r)| r.bottom() <= bar + 0.5);
        assert!(in_bar || at.iter().all(|(_, r)| r.top() >= bar - 0.5), "{w}: one row of them: {at:?}");
        let named = places_of(&out, humanity_core::i18n::t_dyn(&testing.label)).iter().any(|p| at.iter().any(|(_, r)| r.contains(*p)));
        if in_bar {
            let last = at.last().expect("one at least").1.right() + bar / 2.0;
            assert!(last <= corners::top_right_start(&ctx, &theme, &menu), "{w}: clear of the bell: {last}");
        }
        println!("{w}: {}, names {named}", if in_bar { "in the bar" } else { "a strip" });
        seen.push((in_bar, named));
    }
    assert_eq!(seen.first(), Some(&(true, true)), "on the TV: names, in the bar");
    assert!(seen.contains(&(true, false)), "somewhere between: the icons alone, in the bar: {seen:?}");
    assert!(!seen.last().expect("sizes").0, "the narrowest: the strip");
    assert!(seen.windows(2).all(|p| p[0].0 >= p[1].0), "once out of the bar, out of it: {seen:?}");
}

/// Whether the frame painted a bright foot under the tab at `r`.
fn foot(out: &egui::FullOutput, r: Rect, bright: egui::Color32) -> bool {
    out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Path(p) if p.fill == bright && r.x_range().contains(p.visual_bounding_rect().center().x) && p.visual_bounding_rect().height() <= FOOT + 0.5 && p.visual_bounding_rect().bottom() <= r.bottom() + 1.0))
}

/// Whether the frame painted `r` filled with `colour`.
fn filled(out: &egui::FullOutput, r: Rect, colour: egui::Color32) -> bool {
    fn any(s: &egui::Shape, r: Rect, c: egui::Color32) -> bool {
        match s {
            egui::Shape::Vec(v) => v.iter().any(|s| any(s, r, c)),
            egui::Shape::Rect(x) => x.rect == r && x.fill == c,
            _ => false,
        }
    }
    out.shapes.iter().any(|s| any(&s.shape, r, colour))
}

/// ONLY WHERE THE REALMS ARE HOW THE PAGES ARE REACHED: the corners have the tabs; a phone showing the
/// realms has the strip, a finger tall, since its Menu lists the buttons alone; the two rows and a phone with its own bar have
/// none (their menus still list every page); and a page drawn while another is on screen (a screen in
/// the world) has none, as its buttons would move the person's own window.
/// The last part draws the same page both ways, on screen and beside it, so its count can fail.
#[test]
fn the_strip_shows_only_where_the_realms_do() {
    let menu = navigation::menu();
    let planner = menu.realm_button(GuiPage::Calendar, "").expect("Calendar is in a realm").1.clone();
    let calendar = planner.parts.iter().find(|p| p.page == GuiPage::Calendar).expect("Calendar is folded into it").clone();
    for (phone, bar, shows) in [(false, TopBar::Corners, true), (false, TopBar::Rows, false), (false, TopBar::Menu, false), (true, TopBar::Corners, true), (true, TopBar::Menu, false)] {
        let (ctx, mut theme, _p) = app(phone);
        let mut state = on(bar, &calendar);
        frames(&ctx, &mut theme, &mut state, if phone { PHONE } else { TV }, Vec::new());
        let at = drawn(&ctx, &planner.parts);
        assert_eq!(at.len(), if shows { 3 } else { 0 }, "phone {phone}, {bar:?}");
        assert!(!phone || at.iter().all(|(_, r)| r.height() >= theme.touch_target - 0.5 && r.right() <= PHONE.x), "a finger tall on a phone, inside it: {at:?}");
    }
    // More pages than a phone is wide keep their names and slide, the page on screen in view (an icon
    // alone says nothing to a finger, which rests on nothing). Seen red 2026-12-22 with `slides` false:
    // "their names shown"; and as first written, sliding there by egui's animation: "the page on screen
    // is in view: [[605.1 45.0] - [708.8 89.0]]" on a phone 412 across.
    let (ctx, mut theme, _p) = app(true);
    let dev = menu.realm_button(GuiPage::Testing, "").expect("Testing is in a realm").1.clone();
    let testing = dev.parts.iter().find(|p| p.page == GuiPage::Testing).expect("Testing is folded into Dev").clone();
    let mut state = on(TopBar::Corners, &testing);
    frames(&ctx, &mut theme, &mut state, PHONE, Vec::new());
    let out = frames(&ctx, &mut theme, &mut state, PHONE, Vec::new());
    let shown = part_id(&testing.id);
    let at = ctx.read_response(shown).expect("Testing has its button").rect;
    assert!(at.left() >= -0.5 && at.right() <= PHONE.x + 0.5, "the page on screen is in view: {at:?}");
    // The bar at the top names the page too, so any of them may be the strip's.
    let words = places_of(&out, humanity_core::i18n::t_dyn(&testing.label));
    assert!(words.iter().any(|p| at.contains(*p)), "their names shown: {words:?} in {at:?}");
    for (beside, buttons) in [(false, 3), (true, 0)] {
        let (ctx, theme, _p) = app(false);
        let mut state = on(TopBar::Corners, &calendar);
        if beside {
            state.go(GuiPage::Settings, How::Beside);
        }
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, TV)), ..Default::default() };
            let _ = ctx.run_pass(input, |ctx| draw(ctx, &theme, &mut state, GuiPage::Calendar));
        }
        assert_eq!(drawn(&ctx, &planner.parts).len(), buttons, "a screen in the world has no strip (another page on screen: {beside})");
    }
}

/// "HOW BUTTONS SHOW" SETS THE CORNERS' OWN CHOICE WHILE THE CORNERS ARE ON (13.23), and the other
/// bars' while they are not, so neither changes the other: the corners' icons alone stay the look for
/// someone who had icon and text in the two rows.
/// Seen red 2026-12-22 with `bar_choices` setting `display` always: "the corners' own choice".
#[test]
fn how_buttons_show_sets_the_bar_in_force() {
    for (bar, corners) in [(TopBar::Corners, true), (TopBar::Rows, false)] {
        let (ctx, theme, _p) = app(false);
        let mut state = GuiState::default();
        state.shell.nav.top_bar = Some(bar);
        let run = |state: &mut GuiState, events: Vec<egui::Event>| -> egui::FullOutput {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, TV)), events, ..Default::default() };
            ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        super::super::bar_choices(ui, &theme, state);
                    });
                });
            })
        };
        let words = humanity_core::i18n::t("nav.display_text");
        run(&mut state, Vec::new());
        let out = run(&mut state, Vec::new());
        let at = place_of(&out, words).expect("Text only is offered");
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
        for e in [egui::Event::PointerMoved(at), press(true), press(false)] {
            run(&mut state, vec![e]);
        }
        let want = if corners { (Some(NavDisplayMode::TextOnly), NavDisplayMode::default()) } else { (None, NavDisplayMode::TextOnly) };
        assert_eq!((state.shell.nav.corner_display, state.shell.nav.display), want, "{bar:?}: {}", if corners { "the corners' own choice" } else { "the other bars'" });
    }
}

/// The middle of the first text reading `words` in the frame.
fn place_of(out: &egui::FullOutput, words: &str) -> Option<egui::Pos2> {
    places_of(out, words).first().copied()
}

/// The middle of every text reading `words` in the frame, in the order they were drawn.
fn places_of(out: &egui::FullOutput, words: &str) -> Vec<egui::Pos2> {
    fn find(s: &egui::Shape, words: &str, found: &mut Vec<egui::Pos2>) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|s| find(s, words, found)),
            egui::Shape::Text(t) if t.galley.text() == words => found.push(t.visual_bounding_rect().center()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    out.shapes.iter().for_each(|s| find(&s.shape, words, &mut found));
    found
}
