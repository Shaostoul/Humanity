// Child of widgets/mod.rs (#[path]): `settings_row`'s label column keeps every control in one
// column (operator, 2026-08-12: "align the settings, they're still stair stepping"). A label longer
// than the column wraps inside it; it never pushes its control to the right.
//
// Seen red 2026-12-12 before the label wrapped: "Fly mode: no gravity, through walls" ran past the
// column on the Cheats page and its box started 14 points right of the others; here the long
// row's control started right of the short row's (the assertion message is at the test).

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

/// A label far longer than any column, so it has to wrap.
const LONG: &str = "A label far too long for the column it is given, so it has to wrap inside it";

/// Draw two rows, one short label and one long, with a button as each row's control; return where
/// each button was laid out and what was drawn.
fn two_rows(ctx: &egui::Context, theme: &Theme) -> (egui::Rect, egui::Rect, egui::FullOutput) {
    let mut short = egui::Rect::NOTHING;
    let mut long = egui::Rect::NOTHING;
    let mut out = None;
    // Twice: egui settles a layout on its second pass.
    for _ in 0..2 {
        let time = Some(ctx.input(|i| i.time) + 0.5);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0));
        let input = egui::RawInput { screen_rect: Some(screen), time, ..Default::default() };
        out = Some(ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    settings_row(ui, theme, "FOV", |ui| short = ui.button("short").rect);
                    settings_row(ui, theme, LONG, |ui| long = ui.button("long").rect);
                });
            });
        }));
    }
    (short, long, out.expect("two passes ran"))
}

#[test]
fn a_long_label_wraps_in_its_column_and_every_control_lines_up() {
    let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    let (short, long, out) = two_rows(&ctx, &theme);
    assert!(short.is_positive() && long.is_positive(), "both rows drew their control");
    assert!(
        (short.left() - long.left()).abs() < 0.5,
        "a long label pushed its control sideways: the short row's starts at x {}, the long row's at x {}",
        short.left(),
        long.left()
    );
    // The long label stays inside the column, on more than one line, and its control sits at the
    // row's top beside the first line.
    let label = find_text_in_shapes(&out.shapes, "A label far too long").expect("the long label is drawn").rect;
    assert!(label.right() <= long.left(), "the long label stays left of its control");
    assert!(label.height() > short.height(), "the long label wrapped onto more than one line");
    assert!(long.top() <= label.top() + short.height(), "the control sits at the row's top, beside the first line");
}

/// A switch on a screen `width` points wide (`toggle` lays a settings row when the label column fits
/// beside its box, its words then its box in the room left when it does not): one pass with
/// `events`; what was drawn.
fn switch(ctx: &egui::Context, theme: &Theme, width: f32, on: &mut bool, events: Vec<egui::Event>) -> egui::FullOutput {
    let time = Some(ctx.input(|i| i.time) + 0.5);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 300.0));
    let input = egui::RawInput { screen_rect: Some(screen), time, events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                toggle(ui, theme, "Open where I left it", on);
            });
        });
    })
}

/// A switch's words flip it (2026-12-18, src/gui/click_trap_tests.rs): plain selectable words took
/// the press for a text selection, and over a clickable surface (the Maps page's "Open where I left
/// it", on the map) the press reached neither the switch nor the map. Seen red 2026-12-18 with the
/// words drawn as before: "in a settings row, pressing the switch's words flips it", the switch
/// still off.
#[test]
fn pressing_a_switchs_words_flips_it() {
    let (_, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
    // In a settings row, and in a row too narrow for its label column.
    for (width, row) in [(1000.0, "a settings row"), (theme.settings_label_width, "a narrow row")] {
        let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
        let mut on = false;
        let mut out = None;
        for _ in 0..2 {
            out = Some(switch(&ctx, &theme, width, &mut on, Vec::new()));
        }
        let words = find_text_in_shapes(&out.expect("passes ran").shapes, "Open where").expect("the switch's words are drawn").rect.center();
        let m = egui::Modifiers::default();
        switch(&ctx, &theme, width, &mut on, vec![egui::Event::PointerMoved(words)]);
        switch(&ctx, &theme, width, &mut on, vec![egui::Event::PointerButton { pos: words, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        switch(&ctx, &theme, width, &mut on, vec![egui::Event::PointerButton { pos: words, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
        assert!(on, "in {row}, pressing the switch's words flips it");
    }
}
