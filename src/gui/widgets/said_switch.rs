//! A switch that says in words what it does now (2026-12-25, Server settings > Channels): its box, its name, and
//! under the name "On: people can start a call here." or what holds while it is off. The operator: "Just gotta
//! make it tech illiterate friendly is the main thing." A press on any of the words flips it, as on its box.

use egui::{RichText, Sense, Ui};

use super::{custom_checkbox, hint, named_rows};
use crate::gui::theme::Theme;

/// Draw it; true when it was flipped. Its hint is the caller's `with_hint`, for the box and the words alike.
pub fn said_switch(ui: &mut Ui, theme: &Theme, name: &str, value: &mut bool, on: &str, off: &str) -> bool {
    let mut flipped = false;
    // The box and the first line stand as high as each other, whichever of the two is the taller (a finger's box is).
    let line = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_body)));
    let lower = (line - super::checkbox_place(ui, theme)) * 0.5;
    let row = ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.add_space(lower.max(0.0));
            flipped = hint::with_name(ui, name, |ui| custom_checkbox(ui, theme, value)); // hint-exempt: the caller's with_hint reaches it
        });
        let words = ui.vertical(|ui| {
            ui.add_space((-lower).max(0.0));
            ui.spacing_mut().item_spacing.y = theme.spacing_xs;
            let mut line = |words: &str, size: f32, ink: egui::Color32| {
                let line = ui.add(egui::Label::new(RichText::new(words).size(size).color(ink)).wrap().selectable(false).sense(Sense::CLICK)); // hint-exempt: the waiting hint is put on it below
                if line.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                hint::apply_pending(ui, line).clicked()
            };
            let on_name = line(name, theme.font_size_body, theme.text_primary());
            let on_state = line(if *value { on } else { off }, theme.font_size_small, theme.text_secondary());
            on_name || on_state
        });
        if words.inner {
            *value = !*value;
            flipped = true;
        }
    });
    named_rows::note(ui, name, row.response.rect);
    flipped
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE BOX IS LEVEL WITH THE NAME BESIDE IT, on a desktop and where a finger needs a bigger one.
    /// Seen red 2026-12-25 with the box at the top of the row.
    #[test]
    fn the_box_is_level_with_its_name() {
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut value = true;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 200.0))), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| {
                said_switch(root, &theme, "Playing", &mut value, "On: they can come aboard and play.", "Off."); // hint-exempt: a test's own switch
            });
        });
        let name = crate::gui::widgets::tint_section::texts_at(&out, "Playing")[0];
        let size = theme.checkbox_size;
        let boxes = out.shapes.iter().map(|s| s.shape.visual_bounding_rect()).filter(|r| (r.width() - size).abs() < 0.5 && (r.height() - size).abs() < 0.5);
        let tick_box = boxes.last().expect("the box is drawn");
        assert!((tick_box.center().y - name.center().y).abs() < 1.5, "the box at {tick_box:?}, its name at {name:?}");
    }

    /// AN EMPTY BOX IS AS BIG AS A TICKED ONE and stays in its own place, so the edge of a pane never cuts it. Each is looked at on a page
    /// of its own, as it stands there: one that is ticked before your eyes glows a little over its edge for a moment.
    #[test]
    fn an_empty_box_is_as_big_as_a_ticked_one() {
        let theme = crate::gui::theme::load_theme();
        let drawn = |ticked: bool| {
            let ctx = crate::gui::headless::context();
            let mut value = ticked;
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0))), ..Default::default() };
            let out = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    custom_checkbox(root, &theme, &mut value); // hint-exempt: a test's own box
                });
            });
            let small = out.shapes.iter().map(|s| s.shape.visual_bounding_rect()).filter(|r| r.is_positive() && r.width() < 60.0);
            small.fold(egui::Rect::NOTHING, egui::Rect::union)
        };
        let (empty, ticked) = (drawn(false), drawn(true));
        assert!(ticked.is_positive(), "the box is drawn");
        assert_eq!(empty, ticked);
    }
}
