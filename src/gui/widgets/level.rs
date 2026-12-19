//! How full something is, as a picture of it: a tank of water or a battery (2026-12-18, Your home's
//! dashboard, rungs D7 and D8; docs/design/companion-play.md, "The dashboard").
//!
//! WHY. Across a room, a tank half full or a battery nearly flat is read from its shape and its
//! level before any number: the operator's TV is four feet away. The figure itself is the caller's
//! words beside it, so the picture is never the only sign.
//!
//! A tank fills from the bottom inside a rounded body; a battery is a body on its side with a cap at
//! its right end, filling from the left. Colours come from the caller's theme tokens only.

use egui::{CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::gui::theme::Theme;

/// The shape drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Upright, filling from the bottom.
    Tank,
    /// On its side with a cap at its right end, filling from the left.
    Battery,
}

/// The share full, 0 to 1 (0 with nothing to hold).
pub fn share(have: f32, of: f32) -> f32 {
    if of <= 0.0 || !have.is_finite() || !of.is_finite() {
        return 0.0;
    }
    (have / of).clamp(0.0, 1.0)
}

/// Draw `shape` `size` points (width, height), `have` of `of` full, its fill in `colour`.
pub fn show(ui: &mut Ui, theme: &Theme, shape: Shape, size: Vec2, have: f32, of: f32, colour: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let f = share(have, of);
    let painter = ui.painter();
    let line = Stroke::new((size.min_elem() * 0.04).clamp(1.5, 3.0), theme.border());
    match shape {
        Shape::Tank => {
            let r = CornerRadius::same((size.x * 0.18).round().clamp(0.0, 255.0) as u8);
            painter.rect_filled(rect, r, theme.slider_track());
            if f > 0.0 {
                let fill = Rect::from_min_max(egui::pos2(rect.min.x, rect.max.y - rect.height() * f), rect.max);
                painter.with_clip_rect(fill).rect_filled(rect, r, colour);
            }
            // Quarter marks on its side, as a real tank's sight glass has.
            for q in 1..4 {
                let y = rect.max.y - rect.height() * q as f32 / 4.0;
                painter.line_segment([egui::pos2(rect.min.x, y), egui::pos2(rect.min.x + size.x * 0.22, y)], Stroke::new(1.0, theme.border()));
            }
            painter.rect(rect, r, egui::Color32::TRANSPARENT, line, StrokeKind::Inside);
        }
        Shape::Battery => {
            let cap_w = (size.x * 0.06).max(3.0);
            let body = Rect::from_min_max(rect.min, egui::pos2(rect.max.x - cap_w, rect.max.y));
            let cap = Rect::from_center_size(egui::pos2(rect.max.x - cap_w / 2.0, rect.center().y), Vec2::new(cap_w, size.y * 0.42));
            let r = CornerRadius::same((size.y * 0.16).round().clamp(0.0, 255.0) as u8);
            painter.rect_filled(cap, CornerRadius::same(2), theme.border());
            painter.rect_filled(body, r, theme.slider_track());
            if f > 0.0 {
                let pad = line.width + 2.0;
                let inner = body.shrink(pad);
                let fill = Rect::from_min_max(inner.min, egui::pos2(inner.min.x + inner.width() * f, inner.max.y));
                painter.rect_filled(fill, CornerRadius::same(r.nw.saturating_sub(2)), colour);
            }
            painter.rect(body, r, egui::Color32::TRANSPARENT, line, StrokeKind::Inside);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The level is what it holds of what it can: 3,976 of 8,000 litres is about half, more than it
    /// can hold is full, and nothing to hold is empty.
    #[test]
    fn the_level_is_what_it_holds_of_what_it_can() {
        assert!((share(3976.0, 8000.0) - 0.497).abs() < 1e-3);
        assert_eq!(share(9000.0, 8000.0), 1.0);
        assert_eq!(share(5.0, 0.0), 0.0);
    }
}
