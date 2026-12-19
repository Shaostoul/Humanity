//! A reading on its scale, with the band where it is good drawn under it (2026-12-18, Your home's
//! dashboard, rung D9; docs/design/companion-play.md, "The dashboard").
//!
//! WHY. "Oxygen 20.8%" says nothing to someone who does not know that 19.5 to 23.5 is safe. A bar
//! from the scale's low end to its high end, the safe band drawn on it and a mark where the reading
//! stands, shows at a glance whether it is inside, near an edge or out, and how far. The words beside
//! it say the reading and whether it is in its band, so colour is never the only sign.
//!
//! The scale and the band are the caller's (the page's layout file holds them: they are figures a
//! person may want to change). Colours come from theme tokens only.

use egui::{CornerRadius, Rect, Sense, Stroke, Ui, Vec2};

use crate::gui::theme::Theme;

/// Where `value` stands on the scale `lo..hi`, 0 to 1 (clamped: a reading off the scale stands at
/// its end); 0 for an empty scale.
pub fn place(value: f32, lo: f32, hi: f32) -> f32 {
    if hi <= lo || !value.is_finite() {
        return 0.0;
    }
    ((value - lo) / (hi - lo)).clamp(0.0, 1.0)
}

/// Is `value` inside its good band `good.0..=good.1`?
pub fn inside(value: f32, good: (f32, f32)) -> bool {
    value >= good.0 && value <= good.1
}

/// Draw the bar the whole width: the scale `scale`, the good band `good` in `band_colour`, and a
/// mark at `value` in `mark_colour`.
pub fn show(ui: &mut Ui, theme: &Theme, value: f32, scale: (f32, f32), good: (f32, f32), band_colour: egui::Color32, mark_colour: egui::Color32) {
    let height = theme.spacing_sm.max(8.0);
    let mark_h = height * 2.2;
    let width = ui.available_width().max(mark_h);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, mark_h), Sense::hover());
    let track = Rect::from_center_size(rect.center(), Vec2::new(width, height));
    let radius = CornerRadius::same((height / 2.0).round().clamp(0.0, 255.0) as u8);
    let painter = ui.painter();
    painter.rect_filled(track, radius, theme.slider_track());
    let (a, b) = (place(good.0, scale.0, scale.1), place(good.1, scale.0, scale.1));
    if b > a {
        let band = Rect::from_min_max(egui::pos2(track.min.x + a * width, track.min.y), egui::pos2(track.min.x + b * width, track.max.y));
        painter.rect_filled(band, radius, band_colour);
    }
    let x = track.min.x + place(value, scale.0, scale.1) * width;
    let w = (height * 0.45).max(3.0);
    painter.rect(Rect::from_center_size(egui::pos2(x, rect.center().y), Vec2::new(w, mark_h)), CornerRadius::same(2), mark_colour, Stroke::new(1.0, theme.bg_card()), egui::StrokeKind::Outside);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A reading's mark stands where it is on the scale, at the end when it is off it, and the band
    /// says whether it is good: oxygen at 20.8 on 15 to 25 is 58% along and inside 19.5 to 23.5.
    #[test]
    fn a_reading_stands_where_it_is_on_its_scale() {
        assert!((place(20.8, 15.0, 25.0) - 0.58).abs() < 1e-4);
        assert_eq!(place(30.0, 15.0, 25.0), 1.0, "off the scale: at its end");
        assert_eq!(place(1.0, 5.0, 5.0), 0.0, "an empty scale");
        assert!(inside(20.8, (19.5, 23.5)));
        assert!(!inside(18.0, (19.5, 23.5)));
    }
}
