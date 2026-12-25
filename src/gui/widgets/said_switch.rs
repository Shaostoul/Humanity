//! A switch that says in words what it does now (2026-12-25, Server settings > Channels): its box, its name, and
//! under the name "On: people can start a call here." or what holds while it is off. The operator: "Just gotta
//! make it tech illiterate friendly is the main thing." A press on any of the words flips it, as on its box.

use egui::{RichText, Sense, Ui};

use super::{custom_checkbox, hint, named_rows};
use crate::gui::theme::Theme;

/// Draw it; true when it was flipped. Its hint is the caller's `with_hint`, for the box and the words alike.
pub fn said_switch(ui: &mut Ui, theme: &Theme, name: &str, value: &mut bool, on: &str, off: &str) -> bool {
    let mut flipped = false;
    let row = ui.horizontal_top(|ui| {
        flipped = hint::with_name(ui, name, |ui| custom_checkbox(ui, theme, value)); // hint-exempt: the caller's with_hint reaches it
        let words = ui.vertical(|ui| {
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
