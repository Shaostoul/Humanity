// Child of pages/ship_status.rs, headless: what the page paints with no world running. That it shows
// every number game_home_state reports is tested on the engine's side, engine/home_probe_page_tests.rs
// (the crate-layers lint: the gui's tests may not reach the engine). Each test was seen failing once;
// what it saw red is at the test.

use crate::gui::theme::load_theme;
use crate::gui::GuiState;

/// Every text the page painted, after three settled frames at a wall screen's 1280 x 720.
fn painted(gs: &mut GuiState) -> Vec<String> {
    let ctx = egui::Context::default();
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
        last = Some(ctx.run(input, |ctx| super::draw(ctx, &theme, gs)));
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
