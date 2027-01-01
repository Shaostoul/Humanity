// Child of server_settings.rs: the line under the page carries its own kind, said by whoever
// writes it, and the banner draws that kind, never one read out of the words (BUG-527). Each test
// was seen red once on purpose, recorded at the test.

use egui::Color32;

use super::*;

/// One context with the app's fonts and theme, the way the page is drawn.
fn page() -> (egui::Context, Theme) {
    crate::config::keep_saves_off_disk();
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One headless frame of `draw` in a plain panel.
fn frame(ctx: &egui::Context, draw: impl FnOnce(&mut egui::Ui)) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 800.0))),
        ..Default::default()
    };
    let mut draw = Some(draw);
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                if let Some(d) = draw.take() {
                    d(ui)
                }
            })
        });
    })
}

/// Every stroke colour of the rectangles a frame painted (the alert banner's border is its kind's
/// accent).
fn rect_strokes(out: &egui::FullOutput) -> Vec<Color32> {
    fn walk(shape: &egui::Shape, into: &mut Vec<Color32>) {
        match shape {
            egui::Shape::Rect(r) => into.push(r.stroke.color),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, into)),
            _ => {}
        }
    }
    let mut colours = Vec::new();
    out.shapes.iter().for_each(|cs| walk(&cs.shape, &mut colours));
    colours
}

/// THE BANNER IS DRAWN IN THE KIND ITS LINE CARRIES, WHATEVER THE WORDS SAY: a problem in the
/// danger colour and never the success one, a done line the other way round, even one that starts
/// "Error" (the old banner read that word, and no line the page writes starts with it).
///
/// Seen red 2026-12-15 with the banner's kind put back to the old test of the words: "a problem is
/// drawn in its kind's colour (\"Not connected, can't save.\")", its border the success green.
#[test]
fn the_banner_draws_the_kind_its_line_carries() {
    let (ctx, theme) = page();
    let cases = [
        (StatusLine::problem("Not connected, can't save."), theme.danger(), theme.success(), "a problem"),
        (StatusLine::done("Error 404 is this channel's name, and it was created."), theme.success(), theme.danger(), "a done line"),
    ];
    for (line, drawn, never, what) in cases {
        let out = frame(&ctx, |ui| draw_status_banner(ui, &theme, &line));
        let strokes = rect_strokes(&out);
        assert!(strokes.contains(&drawn), "{what} is drawn in its kind's colour ({:?}): {strokes:?}", line.text);
        assert!(!strokes.contains(&never), "{what} is not drawn in the other kind's colour ({:?}): {strokes:?}", line.text);
    }
}
