//! A RING THAT FILLS (2027-01-01, docs/design/ui-system.md, "Lively controls"): how far something is, as an arc from
//! 12 o'clock with words in the middle. It glides to where it is going, and when it is whole a soft light swells
//! round it once. (`widgets::fill_ring` is the small one that fills while a button is held.)

use egui::{Align2, Color32, FontId, Id, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

use super::{lively, touches};
use crate::gui::theme::Theme;

/// Draw it, `size` points wide and high, `share` of it filled in `color`, `middle` in it.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, size: f32, share: f32, color: Color32, middle: &str) -> Response {
    let id = Id::unique(("hos_ring", id_salt));
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let resp = super::hint::apply_pending(ui, resp);
    let share = if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, middle));
    let shown = lively::toward(ui.ctx(), theme, id, share, 0.5);
    let painter = ui.painter();
    let wide = (size * 0.09).clamp(3.0, 9.0);
    let (at, r) = (rect.center(), size / 2.0 - wide / 2.0 - 3.0);
    painter.circle_stroke(at, r, Stroke::new(wide, theme.slider_track().gamma_multiply(0.45)));
    if shown > 0.0 {
        let n = (shown * 96.0).ceil().max(1.0) as usize;
        let point = |k: usize| at + r * Vec2::angled(shown * k as f32 / n as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2);
        let way: Vec<_> = (0..=n).map(point).collect();
        painter.add(Shape::line(way.clone(), Stroke::new(wide + 6.0, color.gamma_multiply(0.14))));
        painter.add(Shape::line(way, Stroke::new(wide, color)));
        // Its two ends are round.
        for k in [0, n] {
            painter.circle_filled(point(k), wide / 2.0, color);
        }
    }
    touches::done_glow(ui, theme, id.with("done"), Rect::from_center_size(at, Vec2::splat(2.0 * r)), (r as u8).into(), color, shown >= 1.0);
    ui.painter().text(at, Align2::CENTER_CENTER, middle, FontId::proportional((size * 0.24).max(theme.font_size_small)), theme.text_primary());
    resp
}
