// Child of pages/ship_status.rs, headless: what the page paints with no world running. That it shows
// every number game_home_state reports is tested on the engine's side, engine/home_probe_page_tests.rs
// (the crate-layers lint: the gui's tests may not reach the engine). Each test was seen failing once;
// what it saw red is at the test.

use crate::gui::theme::load_theme;
use crate::gui::GuiState;

/// Every text the page painted, after three settled frames at a wall screen's 1280 x 720.
fn painted(gs: &mut GuiState) -> Vec<String> {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    fn visit(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
            _ => {}
        }
    }
    let mut last = None;
    for _ in 0..3 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0))), ..Default::default() };
        last = Some(ctx.run_pass(input, |ctx| super::draw(ctx, &theme, gs)));
    }
    let mut found = Vec::new();
    for cs in &last.expect("three frames ran").shapes {
        visit(&cs.shape, &mut found);
    }
    found
}

/// WITH NO WORLD RUNNING THE PAGE SAYS SO instead of showing a row of zeros as though they were
/// readings (the page opened from the app before entering the world).
///
/// Seen red 2026-11-27 with the `running` check removed: the zero cards were drawn ("0 W").
#[test]
fn with_no_world_running_the_page_says_so() {
    let mut gs = GuiState::default();
    let texts = painted(&mut gs);
    assert!(texts.iter().any(|t| t.contains("while you are in the world")), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "0 W"), "no zero readings: {texts:?}");
}

/// ON A PHONE THE PAGE SAYS THE WORLD NEEDS THE DESKTOP (CLAUDE.md's hardware-notice rule): a phone
/// never enters the world, so "while you are in the world" would promise numbers that never come.
/// The page is in the phone's Play row and on Play's hub, so it shows the 3D world's notice there,
/// as Play's own page does (pages/play.rs), what it needs and what works instead.
///
/// Seen red 2026-11-28 before the change: the phone's page painted only "Nothing is running yet:
/// these numbers come from your home's machines while you are in the world."
#[test]
fn on_a_phone_the_page_says_the_world_needs_the_desktop() {
    use humanity_core::platform::device::{self, Capability};
    struct Back;
    impl Drop for Back {
        fn drop(&mut self) {
            device::set_phone_preview_here(None);
        }
    }
    let _back = Back;
    device::set_phone_preview_here(Some(true));
    let mut gs = GuiState::default();
    let texts = painted(&mut gs);
    let notice = humanity_core::i18n::t(device::notice_key(Capability::World3d));
    let first = notice.split(". ").next().unwrap_or(notice);
    assert!(texts.iter().any(|t| t.contains(first)), "the 3D world's notice {first:?} is shown: {texts:?}");
    assert!(!texts.iter().any(|t| t.contains("while you are in the world")), "no promise of numbers from a world a phone cannot enter: {texts:?}");
}
