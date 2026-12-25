//! A tile that says how one thing stands, in a band of them across the top of a dashboard
//! (2026-12-18, Your home's dashboard, rung D5; docs/design/companion-play.md, "The dashboard").
//!
//! WHAT IT SHOWS: a picture (an emoji, drawn as the pack's picture), the thing's name, one headline
//! figure large enough to read across a room, and its state in words in its colour, with a bar of
//! that colour along its top edge. The words always say the state, so the colour is never the only
//! sign. The whole tile is one button: a click goes to the thing's own widget (the caller's).
//!
//! It is the dashboard's twin of `stat_card` (a label, a value and a trend), with a picture, a state
//! colour and a click. Colours come from theme tokens only.

use egui::{Color32, CornerRadius, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::gui::theme::Theme;
use crate::gui::widgets::Hint;

/// What one tile says.
#[derive(Debug, Clone, PartialEq)]
pub struct Stat<'a> {
    pub icon: &'a str,
    pub name: &'a str,
    pub headline: String,
    pub words: String,
    pub colour: Color32,
}

/// The size to draw `text` at in the width left: `size` when it fits there, else `smaller` (a phone's
/// narrow tile shows "21.0% oxygen" whole a size down rather than cut to "21.0% oxy..."); a text that
/// fits at neither is cut at `smaller`, whole on hover.
fn fit(ui: &Ui, text: &str, size: f32, smaller: f32) -> f32 {
    let w = ui.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), egui::FontId::proportional(size), Color32::WHITE).size().x);
    if w <= ui.available_width() { size } else { smaller }
}

/// Draw the tile `width` points wide, at least `height` tall. Returns true when it was clicked.
/// `id_salt` must be unique on the page; `hint` is its hover hint's key.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl std::hash::Hash + std::fmt::Debug, stat: &Stat, width: f32, height: f32, hint: &'static str) -> bool {
    let id = egui::Id::unique(("stat_tile", id_salt));
    let pad = theme.card_padding;
    let block = ui.allocate_ui(Vec2::new(width, height), |ui| {
        ui.set_min_size(Vec2::new(width, height));
        ui.set_max_width(width);
        // The words on a clickable tile are part of it (ui-system.md, rule 3 of "Verifying").
        ui.style_mut().interaction.selectable_labels = false;
        egui::Frame::NONE
            .fill(theme.bg_card())
            .corner_radius(CornerRadius::same(theme.border_radius as u8))
            .inner_margin(egui::Margin { left: pad as i8, right: pad as i8, top: (pad + 3.0) as i8, bottom: pad as i8 })
            .stroke(Stroke::new(1.0, theme.border()))
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(width - 2.0 * pad, height - 2.0 * pad - 3.0));
                ui.horizontal(|ui| {
                    let icon = theme.font_size_heading * 1.5;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(icon), Sense::hover());
                    crate::gui::widgets::emoji::inline::text(ui.painter(), r.center(), egui::Align2::CENTER_CENTER, stat.icon, egui::FontId::proportional(icon * 0.86), theme.text_primary());
                    // A long name takes two rows a size down: one row read "How your home closes its lo...".
                    let size = fit(ui, stat.name, theme.font_size_heading, theme.font_size_body);
                    crate::gui::widgets::cards::clamped(ui, theme, stat.name, size, theme.text_primary(), 2);
                });
                let size = fit(ui, &stat.headline, theme.font_size_title, theme.font_size_heading);
                ui.add(egui::Label::new(RichText::new(&stat.headline).size(size).strong().color(theme.text_strong())).truncate());
                // Two rows at most, so a band's tiles stand one height (the whole on hover).
                crate::gui::widgets::cards::clamped(ui, theme, &stat.words, theme.font_size_body, stat.colour, 2);
            });
    });
    let rect = block.response.rect;
    // Its state's colour along its top edge.
    let top = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), 4.0));
    ui.painter().with_clip_rect(top).rect_filled(rect, CornerRadius::same(theme.border_radius as u8), stat.colour);
    let resp = ui.interact(rect, id, Sense::click()).hint(hint);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, humanity_core::i18n::labelled(&stat.name, humanity_core::i18n::clauses(&[&stat.headline, &stat.words]))));
    if resp.hovered() {
        ui.painter().rect(rect, CornerRadius::same(theme.border_radius as u8), Color32::TRANSPARENT, theme.hover_stroke(), StrokeKind::Outside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}
