//! Form row widget — label + control pair with consistent label-column width
//! and theme-driven spacing.
//!
//! Replaces ad-hoc `ui.horizontal(|ui| { ui.label("..."); ui.add(...); });`
//! patterns scattered across settings, ai_usage, onboarding, and server_settings.
//!
//! Two flavours:
//! - `form_row(ui, theme, label, content)` — standard label width
//! - `form_row_wide(ui, theme, label, content)` — wider label column for long labels
//! - `form_row_with_help(ui, theme, label, help, content)` — adds a small help string under the label

use egui::{RichText, Ui};
use super::super::theme::Theme;

/// Standard label-column width in pixels. Matches the pattern used in
/// settings.rs Appearance and Account sections.
const LABEL_WIDTH: f32 = 140.0;
const LABEL_WIDTH_WIDE: f32 = 200.0;
/// The least room a control needs beside its label; with less the row stacks (`form_row_inner`).
const NARROW_CONTROL: f32 = 200.0;
/// The same on a phone (BUG-432, 2026-11-29): at 200, a phone's 348 points kept the 140-point label
/// beside a 200-point box and its Save button, or a 320-point list, which ran past the screen and
/// widened every row of Settings after it. A desktop's narrow pane keeps the rows side by side.
const NARROW_CONTROL_PHONE: f32 = 300.0;

/// Render a label-on-the-left, control-on-the-right form row.
///
/// ```ignore
/// widgets::form_row(ui, theme, "Display name", |ui| {
///     ui.add(egui::TextEdit::singleline(&mut state.display_name));
/// });
/// ```
pub fn form_row(ui: &mut Ui, theme: &Theme, label: &str, content: impl FnOnce(&mut Ui)) {
    form_row_inner(ui, theme, label, None, LABEL_WIDTH, content);
}

/// Same as `form_row` but with a wider label column for long captions.
pub fn form_row_wide(ui: &mut Ui, theme: &Theme, label: &str, content: impl FnOnce(&mut Ui)) {
    form_row_inner(ui, theme, label, None, LABEL_WIDTH_WIDE, content);
}

/// Form row with a small help string rendered under the label.
pub fn form_row_with_help(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    help: &str,
    content: impl FnOnce(&mut Ui),
) {
    form_row_inner(ui, theme, label, Some(help), LABEL_WIDTH, content);
}

fn form_row_inner(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    help: Option<&str>,
    label_width: f32,
    content: impl FnOnce(&mut Ui),
) {
    // Too narrow for the label column and a usable control beside it (a phone held upright, a
    // page beside its sidebar): the label above, the control under it with the whole width
    // (2026-11-27, docs/design/phone-tester-path.md: Profile's boxes were squeezed to 32 points).
    let least = if humanity_core::platform::device::phone() { NARROW_CONTROL_PHONE } else { NARROW_CONTROL };
    if ui.available_width() < label_width + least {
        let words = ui.label(RichText::new(label).size(theme.font_size_body).color(theme.text_primary()));
        super::finder::note(ui, label, words.rect);
        if let Some(h) = help {
            ui.label(RichText::new(h).size(theme.font_size_small).color(theme.text_secondary()));
        }
        content(ui);
        ui.add_space(theme.spacing_sm);
        return;
    }
    let row = ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(label_width, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                // PIN the label column. allocate_ui_with_layout's size is
                // only a hint — without this the cell shrinks to the
                // label's text width, so the control starts at a
                // different x on every row and ragged toggles/inputs
                // don't line up into a column (operator 2026-05-16:
                // "the sharing & policy toggles compared to the
                // others"). Same fix kv_row got in v0.254; applied here
                // it aligns EVERY form_row across the app.
                ui.set_min_width(label_width);
                ui.label(
                    RichText::new(label)
                        .size(theme.font_size_body)
                        .color(theme.text_primary()),
                );
                if let Some(h) = help {
                    ui.label(
                        RichText::new(h)
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                }
            },
        );
        ui.add_space(theme.spacing_md);
        content(ui);
    });
    super::finder::note(ui, label, row.response.rect);
    ui.add_space(theme.spacing_sm);
}
