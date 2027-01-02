//! A thing's tile (2027-01-02, docs/design/emoji.md, "Pictures of things"): its picture on a ground with a little of its
//! kind's own color, and its kind's small picture in the corner where one is given (seeds). What has no picture shows the
//! first letter of its name on a colored square, as every thing did before.

use egui::{Align2, CornerRadius, FontId, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::emoji::inline;
use crate::gui::item_pictures::Shown;
use crate::gui::theme::Theme;

/// How much of its kind's color the ground has: enough that a picture's black lines stand out on a dark theme.
const TINT: f32 = 0.24;
/// The font size of the picture, and the width of the mark's disc, as shares of the tile (a picture is 1.2 of its font's size).
const PICTURE: f32 = 0.68;
const MARK: f32 = 0.44;

/// A thing's picture alone, `size` points square, before its name in a line or a table's cell. A thing with no picture
/// leaves the same room, so the names keep their column.
pub fn in_line(ui: &mut Ui, theme: &Theme, size: f32, shown: Option<Shown<'_>>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if let Some(shown) = shown.filter(|_| ui.is_rect_visible(rect)) {
        inline::text(ui.painter(), rect.center(), Align2::CENTER_CENTER, shown.picture, FontId::proportional(size / 1.2), theme.text_strong());
    }
}

/// A tile of `size` points for the thing called `name`, its ground colored by `kind`.
pub fn thing_tile(ui: &mut Ui, theme: &Theme, size: f32, kind: &str, name: &str, shown: Option<Shown<'_>>) {
    let Some(shown) = shown else {
        let letter = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
        return super::placeholder_tile(ui, theme, super::swatch_color(name), size, &letter);
    };
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let round = CornerRadius::same(theme.border_radius_lg.min(size / 4.0).round() as u8);
    let (painter, edge) = (ui.painter(), Stroke::new(1.0_f32, theme.border()));
    let ground = theme.bg_tertiary().lerp_to_gamma(super::swatch_color(kind), TINT);
    painter.rect(rect, round, ground, edge, StrokeKind::Inside);
    inline::text(painter, rect.center(), Align2::CENTER_CENTER, shown.picture, FontId::proportional(size * PICTURE), theme.text_strong());
    if !shown.mark.is_empty() {
        // On a disc of its own, so a thin one is seen over the picture.
        let disc = rect.max - Vec2::splat(size * MARK * 0.42);
        painter.circle(disc, size * MARK / 2.0, ground, edge);
        inline::text(painter, disc, Align2::CENTER_CENTER, shown.mark, FontId::proportional(size * MARK * 0.72), theme.text_strong());
    }
}
