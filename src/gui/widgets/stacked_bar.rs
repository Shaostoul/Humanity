//! Shares of one whole as one bar, with a legend that names each part and its count (2026-12-18,
//! Your home's dashboard, rung D4; docs/design/companion-play.md, "The dashboard").
//!
//! WHY A BAR AND NOT A PIE. A pie (`widgets::pie`) is the honest shape for a budget, where a slice
//! grows only by taking from its neighbours. The states of a garden's places (ripe, growing, dead,
//! empty) are counts of one whole too, but a person reads them in order along one line far more
//! easily than as wedges, and a thin part (three dead crops of eight hundred) still shows as a sliver
//! with its count beside its name. The operator: "a pie or bar for shares".
//!
//! THE LEGEND is under the bar, each part's swatch, name and count side by side, wrapping onto a
//! new line when the width runs out, so each number stands next to its own name (the pie's lesson,
//! BUG-254). A part of 0 is left out of the bar and the legend. Colours come from the caller's theme
//! tokens only; the words say every part, so colour is never the only sign.

use egui::{Color32, CornerRadius, Rect, RichText, Sense, Ui, Vec2};

use crate::gui::theme::Theme;

/// One part of the whole: its name, its count, the count as words ("412 ripe"), its colour.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: String,
    pub value: f64,
    pub words: String,
    pub colour: Color32,
}

/// Each part's width along a bar `width` wide, in order (the parts above 0 only; empty with none).
pub fn widths(parts: &[Part], width: f32) -> Vec<f32> {
    let total: f64 = parts.iter().map(|p| p.value.max(0.0)).sum();
    if total <= 0.0 {
        return Vec::new();
    }
    parts.iter().filter(|p| p.value > 0.0).map(|p| (p.value / total) as f32 * width).collect()
}

/// Draw the bar the whole width, `height` points tall, and its legend under it.
pub fn show(ui: &mut Ui, theme: &Theme, parts: &[Part], height: f32) {
    let width = ui.available_width().max(height);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let radius = CornerRadius::same((height / 2.0).round().clamp(0.0, 255.0) as u8);
    ui.painter().rect_filled(rect, radius, theme.slider_track());
    let shown: Vec<&Part> = parts.iter().filter(|p| p.value > 0.0).collect();
    let mut x = rect.min.x;
    // The bar is clipped to its rounded ground, so its two ends are round and its joins square.
    let painter = ui.painter().with_clip_rect(rect);
    for (p, w) in shown.iter().zip(widths(parts, width)) {
        let part = Rect::from_min_max(egui::pos2(x, rect.min.y), egui::pos2((x + w).min(rect.max.x), rect.max.y));
        painter.rect_filled(part, CornerRadius::ZERO, p.colour);
        x += w;
    }
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = theme.spacing_md;
        for p in shown {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = theme.spacing_xs;
                let s = theme.font_size_small;
                let (sw, _) = ui.allocate_exact_size(Vec2::splat(s), Sense::hover());
                ui.painter().rect_filled(sw.shrink(1.0), CornerRadius::same(2), p.colour);
                ui.add(egui::Label::new(RichText::new(&p.words).size(theme.font_size_body).color(theme.text_secondary())).selectable(false));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts share the bar by their counts, a part of 0 takes none, and the widths add up to the
    /// bar: 3 ripe, 1 dead and 0 thirsty of a 400-point bar are 300 and 100.
    #[test]
    fn the_parts_share_the_bar_by_their_counts() {
        let part = |v: f64| Part { name: String::new(), value: v, words: String::new(), colour: Color32::TRANSPARENT };
        let w = widths(&[part(3.0), part(0.0), part(1.0)], 400.0);
        assert_eq!(w, vec![300.0, 100.0]);
        assert!(widths(&[part(0.0)], 400.0).is_empty(), "nothing to share");
    }
}
