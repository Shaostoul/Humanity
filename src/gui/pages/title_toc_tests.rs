//! The title screen as a table of contents (title.rs `draw_hub`, 2026-12-10): every page of the
//! menu file listed by chapter, a click on one opens it, and where the 3D world cannot run its
//! entries stay greyed in their place and open to say why. Drawn headless (no GPU) at the operator's
//! TV (2560 x 1440) and his phone (412 x 915, this thread's phone preview); what was drawn is read
//! back from the frame's painted text and egui's last pass, never from what the code meant to draw.

use super::*;
use crate::gui::theme::Theme;
use humanity_core::i18n::{t, t_dyn};
use humanity_core::platform::device::{self, Capability};

const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);
const TV: egui::Vec2 = egui::vec2(2560.0, 1440.0);

/// The phone preview for this thread while it lives, off again when dropped.
struct Preview;
impl Drop for Preview {
    fn drop(&mut self) {
        device::set_phone_preview_here(None);
    }
}

fn app(phone: bool) -> (egui::Context, Theme, GuiState, Preview) {
    device::set_phone_preview_here(Some(phone));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| {
        s.animation_time = 0.0;
        s.interaction.tooltip_delay = 1.0e6;
    });
    let mut state = GuiState::default();
    state.shell.onboarding_complete = true;
    state.shell.active_page = GuiPage::Title;
    (ctx, theme, state, Preview)
}

fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, size: egui::Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| draw(ctx, theme, state))
}

/// Every text the frame painted, with where.
fn texts(out: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
    fn visit(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => out.push((t.galley.text().to_string(), t.visual_bounding_rect())),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    out.shapes.iter().for_each(|cs| visit(&cs.shape, &mut found));
    found
}

fn tap(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, size: egui::Vec2, at: egui::Pos2) {
    let m = egui::Modifiers::NONE;
    frame(ctx, theme, state, size, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, theme, state, size, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, size, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// Three frames, the last's output. The title's first frame lays it out hidden to measure its height
/// and the second stands it where it stays (`the_title_opens_where_it_settles`), but a test reading
/// where a row stands needs a third. Between passes, egui's `read_response` answers from the pass
/// before last: egui moves a pass's widget rects aside when the pass ends and clears the older ones
/// only when the next pass begins (measured 2026-12-19: after the second frame a heading still read
/// at its hidden frame's place).
fn settle(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, size: egui::Vec2) -> egui::FullOutput {
    frame(ctx, theme, state, size, vec![]);
    frame(ctx, theme, state, size, vec![]);
    frame(ctx, theme, state, size, vec![])
}

/// Where the game's title is painted on each of four frames at `size` (None: not painted).
fn title_painted_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, size: egui::Vec2) -> Vec<Option<egui::Pos2>> {
    let probe = t("base.game_title");
    (0..4).map(|_| texts(&frame(ctx, theme, state, size, vec![])).into_iter().find(|(w, _)| w == probe).map(|(_, r)| r.min)).collect()
}

/// THE TITLE OPENS WHERE IT SETTLES (the orchestrator, 2026-12-19: "so it opens where it
/// settles"). It stands in the middle of a window taller than it by the height it measured on the
/// pass before; with none, its first frame stood at the top and the next in the middle, a jump on
/// opening. In a window taller than the title, the game's title stands in one place on every frame
/// it is painted, and is painted by the second: on the first opening, and on opening it again after
/// the window changed size while it was away (a height measured at the old size is no height).
/// Seen red 2026-12-19 before the fix: "opened: one place on every frame it is painted", the first
/// frame at y 38 and the rest at 1073.5; and with the pass number left out of the kept height,
/// "opened again, the window narrower", 1073.5 then 993.5.
#[test]
fn the_title_opens_where_it_settles() {
    let (ctx, theme, mut state, _p) = app(false);
    let check = |seen: Vec<Option<egui::Pos2>>, when: &str| {
        let shown: Vec<egui::Pos2> = seen.iter().flatten().copied().collect();
        assert!(seen[1].is_some(), "{when}: painted by its second frame: {seen:?}");
        assert!(shown.windows(2).all(|p| (p[0] - p[1]).length() < 0.5), "{when}: one place on every frame it is painted: {seen:?}");
    };
    check(title_painted_at(&ctx, &theme, &mut state, egui::vec2(TV.x, 3000.0)), "opened");
    // A frame away from the title (another page on screen), then back in a narrower window, where its
    // chapters take three columns rather than four and it stands taller.
    let narrower = egui::vec2(700.0, 3000.0);
    let _ = ctx.run_pass(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, narrower)), ..Default::default() }, |_| {});
    check(title_painted_at(&ctx, &theme, &mut state, narrower), "opened again, the window narrower");
}

/// The columns: as many as fit at the least width, up to the file's most, each at most the widest;
/// one column takes the whole width.
#[test]
fn the_columns_fit_the_width_up_to_the_files_most() {
    assert_eq!(toc_columns(392.0, 18.0, 200.0, 300.0, 4), (1, 392.0), "a phone: one column its whole width");
    assert_eq!(toc_columns(2540.0, 18.0, 200.0, 300.0, 4), (4, 300.0), "a TV: the file's four, each the widest");
    let (cols, w) = toc_columns(900.0, 18.0, 200.0, 300.0, 4);
    assert_eq!(cols, 4, "four fit in 900 at 200 with 18 between");
    assert!((w * 4.0 + 18.0 * 3.0 - 900.0).abs() < 0.01, "they share the width: {w}");
    assert_eq!(toc_columns(2540.0, 18.0, 200.0, 300.0, 0), (1, 2540.0), "a file asking for none still has one");
}

/// The chapters split in order, every chapter in exactly one column, never more columns than asked
/// and never an empty one, the columns near an even share.
#[test]
fn the_chapters_split_in_order_into_even_columns() {
    let weights = [11, 10, 6, 7, 7, 3, 9, 3];
    for cols in 1..=10 {
        let ranges = split_columns(&weights, cols);
        assert!(ranges.len() <= cols && !ranges.is_empty(), "{cols} columns: {ranges:?}");
        assert_eq!(ranges.first().unwrap().start, 0, "{ranges:?}");
        assert_eq!(ranges.last().unwrap().end, weights.len(), "{ranges:?}");
        for pair in ranges.windows(2) {
            assert_eq!(pair[0].end, pair[1].start, "in order, nothing skipped: {ranges:?}");
        }
        assert!(ranges.iter().all(|r| !r.is_empty()), "{ranges:?}");
    }
    let four: Vec<usize> = split_columns(&weights, 4).iter().map(|r| weights[r.clone()].iter().sum()).collect();
    assert_eq!(four.len(), 4, "{four:?}");
    assert!(four.iter().max().unwrap() - four.iter().min().unwrap() <= 11, "near even: {four:?}");
}

/// On the TV every page of the menu file is listed, each chapter's heading and every one of its
/// pages, and Enter World and Quit are there; a click on a page opens it.
#[test]
fn every_page_is_listed_and_a_click_opens_it() {
    let (ctx, theme, mut state, _p) = app(false);
    frame(&ctx, &theme, &mut state, TV, vec![]);
    let out = frame(&ctx, &theme, &mut state, TV, vec![]);
    let painted = texts(&out);
    let has = |words: &str| painted.iter().any(|(w, _)| w == words);
    let menu = crate::gui::navigation::menu();
    for cat in &menu.desktop {
        assert!(has(t_dyn(&cat.button.label)), "the chapter {} is listed", cat.id);
        for b in &cat.items {
            assert!(has(t_dyn(&b.label)), "the page {} of {} is listed", b.id, cat.id);
        }
    }
    assert!(has(t("title.enter_world")) && has(t("title.quit")), "Enter World and Quit are there");

    let notes = painted.iter().find(|(w, _)| w == t_dyn("nav.notes")).expect("Notes is listed").1;
    tap(&ctx, &theme, &mut state, TV, notes.center());
    assert_eq!(state.shell.active_page, GuiPage::Notes, "a click on Notes opens Notes");
}

/// On a phone Enter World stays in its place greyed, its reason not written until it is tapped;
/// tapped, the reason shows and the title screen stays (nothing goes into a world that cannot run).
/// Characters, an entry into the world too, is greyed the same way.
#[test]
fn on_a_phone_enter_world_is_greyed_and_a_tap_says_why() {
    let (ctx, theme, mut state, _p) = app(true);
    assert!(!device::has(Capability::World3d), "the phone preview has no 3D world");
    let reason = t(device::notice_key(Capability::World3d));
    frame(&ctx, &theme, &mut state, PHONE, vec![]);
    let out = frame(&ctx, &theme, &mut state, PHONE, vec![]);
    let painted = texts(&out);
    let enter = painted.iter().find(|(w, _)| w == t("title.enter_world")).expect("Enter World stays in its place").1;
    assert!(!painted.iter().any(|(w, _)| w == reason), "closed, the reason is not written");
    assert!(ctx.read_response(egui::Id::unique(("title_toc", "characters"))).is_none(), "Characters is not an ordinary entry on a phone");

    tap(&ctx, &theme, &mut state, PHONE, enter.center());
    let out = frame(&ctx, &theme, &mut state, PHONE, vec![]);
    assert!(texts(&out).iter().any(|(w, _)| w == reason), "tapped, the reason is written");
    assert_eq!(state.shell.active_page, GuiPage::Title, "the title screen stays");
}

/// WITH THE FOUR CORNERS THE TITLE IS THE FOUR REALMS IN THEIR CORNERS (13.20, the operator,
/// 2026-12-18: "We should make the title menu match the four corners menu"). On the TV: every realm's
/// heading, groups and pages, from the file's `realms` (on the TV's width, a window tall enough for
/// all of it: what scrolls past the bottom is not painted); the top left's realm left of the top
/// right's and above the bottom left's, the bottom right's under the top right's, each row starting
/// level; a press on a realm's heading opens the realm's own page, as its corner does (13.22, 2026-12-21;
/// its table of contents until then), a press on a page opens the page; Enter World and Quit are there. The columns are
/// shared two sides by the file's columns. In a window one column wide the same realms read in the
/// corners' order. Without the corners, no realm: the categories.
#[test]
fn with_the_corners_the_title_is_the_four_realms_in_their_corners() {
    use crate::gui::navigation::Corner;
    use crate::gui::pages::menu::{corners, prefs};
    let menu = crate::gui::navigation::menu();
    let id_of = |c: Corner| menu.realms.iter().find(|r| r.corner == c).expect("a realm in every corner").id.clone();
    let heading = |ctx: &egui::Context, id: &str| ctx.read_response(egui::Id::unique(("title_toc_realm", id))).map(|r| r.rect);
    let corners_on = |state: &mut GuiState| state.shell.nav.top_bar = Some(prefs::TopBar::Corners);
    assert_eq!(corner_split(4), (2, 2), "the TV's four columns: two sides, two a realm");
    assert_eq!(corner_split(3), (2, 1), "three: two sides of one");
    assert_eq!(corner_split(1), (1, 1), "one: one side of one");
    let tall = egui::vec2(TV.x, 3000.0);
    let (ctx, theme, mut state, _p) = app(false);
    corners_on(&mut state);
    assert!(corners::on(&state), "a computer that chose them has them");
    let out = settle(&ctx, &theme, &mut state, tall);
    let painted = texts(&out);
    let has = |words: &str| painted.iter().any(|(w, _)| w == words);
    for r in &menu.realms {
        assert!(heading(&ctx, &r.id).is_some(), "{}: its heading is a button", r.id);
        assert!(has(t_dyn(&r.label)), "{}: its name", r.id);
        for (group, items) in corners::sorted(r) {
            assert!(has(group), "{}: its group {group}", r.id);
            for b in items {
                assert!(has(t_dyn(&b.label)), "{}: its page {}", r.id, b.id);
            }
        }
    }
    assert!(has(t("title.enter_world")) && has(t("title.quit")), "Enter World and Quit are there");
    let [tl, tr, bl, br] = Corner::ALL.map(|c| heading(&ctx, &id_of(c)).expect("drawn"));
    assert!(tl.right() < tr.left() && (tl.top() - tr.top()).abs() < 1.0, "the top two side by side, level: {tl:?} {tr:?}");
    assert!(bl.top() > tl.bottom() && (bl.left() - tl.left()).abs() < 1.0, "the bottom left under the top left: {tl:?} {bl:?}");
    assert!(br.top() > tr.bottom() && (br.left() - tr.left()).abs() < 1.0, "the bottom right under the top right: {tr:?} {br:?}");
    assert!((bl.top() - br.top()).abs() < 1.0, "the bottom two level: {bl:?} {br:?}");
    // A press on the bottom left's heading opens its own page, never a submenu.
    let play = menu.realms.iter().find(|r| r.corner == Corner::BottomLeft).expect("a realm in the bottom left");
    // In none of its groups since 2026-12-31: the Game page is its corner's alone.
    let own = play.corner_page().or_else(|| play.groups.iter().flat_map(|g| g.items.iter()).find(|b| b.id == play.page)).expect("its own page").page;
    tap(&ctx, &theme, &mut state, tall, bl.center());
    assert_eq!((state.shell.active_page, state.shell.nav.realm.clone()), (own, None), "its heading opens its own page");
    // A press on a page opens it.
    let (ctx, theme, mut state, _p) = app(false);
    corners_on(&mut state);
    let out = settle(&ctx, &theme, &mut state, tall);
    let planner = texts(&out).into_iter().find(|(w, _)| w == t_dyn("realm.planner")).expect("Planner is listed").1;
    tap(&ctx, &theme, &mut state, tall, planner.center());
    assert_eq!(state.shell.active_page, GuiPage::Tasks, "a click on Planner opens its first page, Tasks (13.23)");
    // One column: the corners' order down the screen.
    let narrow = egui::vec2(theme.sidebar_width * 1.5, 8000.0);
    assert_eq!(toc_columns(narrow.x - 2.0 * theme.spacing_md, theme.spacing_xl, theme.sidebar_width, theme.modal_width, 4).0, 1, "one column fits");
    let (ctx, theme, mut state, _p) = app(false);
    corners_on(&mut state);
    settle(&ctx, &theme, &mut state, narrow);
    let tops: Vec<f32> = Corner::ALL.iter().map(|c| heading(&ctx, &id_of(*c)).expect("drawn").top()).collect();
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "one column, in the corners' order: {tops:?}");
    // Without the corners, the categories and no realm.
    let (ctx, theme, mut state, _p) = app(false);
    settle(&ctx, &theme, &mut state, TV);
    assert!(menu.realms.iter().all(|r| heading(&ctx, &r.id).is_none()), "the two rows: no realm on the title");
}
