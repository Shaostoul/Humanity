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
