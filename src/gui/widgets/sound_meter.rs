//! A LEVEL THAT MOVES WITH SOUND (2027-01-01, docs/design/ui-system.md, "Lively controls"): a row of bars that
//! light from the left, green while it is fine, yellow near the top, red where it would be cut off, and a thin mark
//! at the loudest of the last second. It goes up with the sound at once and comes down softly, so it never flickers.

use egui::{Color32, Id, Pos2, Rect, Response, Sense, Ui, Vec2};

use super::lively;
use crate::gui::theme::Theme;

/// The share from which it is loud, and too loud.
const LOUD: f32 = 0.7;
const TOO_LOUD: f32 = 0.88;
/// How much of the whole it comes down in a second.
const FALL: f32 = 1.6;
/// How long the mark at the loudest stays, in seconds.
const STAYS_S: f64 = 1.0;

/// What is kept between frames.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Kept {
    shown: f32,
    top: f32,
    top_at: f64,
}

/// The next frame's, `dt` seconds on, with the sound at `level`.
fn next(k: Kept, level: f32, now: f64, dt: f32) -> Kept {
    let level = if level.is_finite() { level.clamp(0.0, 1.0) } else { 0.0 };
    let shown = level.max(k.shown - FALL * dt);
    let (top, top_at) = if shown >= k.top { (shown, now) } else if now - k.top_at > STAYS_S { ((k.top - FALL * 0.5 * dt).max(shown), k.top_at) } else { (k.top, k.top_at) };
    Kept { shown, top, top_at }
}

/// The colour of the bar that ends at `share`.
fn ink(theme: &Theme, share: f32) -> Color32 {
    if share <= LOUD { theme.success() } else if share <= TOO_LOUD { theme.warning() } else { theme.danger() }
}

/// Draw it, `size` points. `level` is the sound now, 0 to 1 as the bars show it (`humanity_music::score::meter_fraction`
/// turns an amplitude into that). `on`: sound is being listened to, so it is drawn again each frame.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, size: Vec2, level: f32, on: bool) -> Response {
    let id = Id::unique(("hos_sound_meter", id_salt));
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let resp = super::hint::apply_pending(ui, resp);
    let before = ui.ctx().data(|d| d.get_temp::<Kept>(id)).unwrap_or_default();
    let (now, dt) = ui.input(|i| (i.time, i.stable_dt.min(0.1)));
    let kept = next(before, if on { level } else { 0.0 }, now, dt);
    ui.ctx().data_mut(|d| d.insert_temp(id, kept));
    if on || kept.top > 0.0 {
        ui.ctx().request_repaint();
    }
    let painter = ui.painter();
    let gap = 2.0;
    let bars = ((rect.width() + gap) / (5.0 + gap)).floor().max(4.0);
    let wide = (rect.width() + gap) / bars - gap;
    let round = egui::CornerRadius::same((wide / 2.0).min(2.0) as u8);
    for k in 0..bars as usize {
        let (from, to) = (k as f32 / bars, (k + 1) as f32 / bars);
        let bar = Rect::from_min_size(Pos2::new(rect.left() + k as f32 * (wide + gap), rect.top()), Vec2::new(wide, rect.height()));
        // The bar the level ends in is lit as far as it goes.
        let lit = ((kept.shown - from) / (to - from)).clamp(0.0, 1.0);
        let c = ink(theme, to);
        painter.rect_filled(bar, round, theme.slider_track().gamma_multiply(0.35).lerp_to_gamma(c, lit));
        if lit > 0.5 {
            lively::glow(painter, bar, round, c, 6.0, 0.25 * lit);
        }
    }
    if kept.top > 0.01 {
        let x = rect.left() + kept.top * rect.width();
        painter.rect_filled(Rect::from_x_y_ranges(x - 2.0..=x, rect.y_range()), 1.0, ink(theme, kept.top));
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Up at once, down softly; the loudest stays a second and then comes down after it.
    #[test]
    fn it_goes_up_at_once_and_comes_down_softly() {
        let k = next(Kept::default(), 0.8, 10.0, 0.016);
        assert_eq!((k.shown, k.top), (0.8, 0.8));
        let quiet = next(k, 0.0, 10.1, 0.1);
        assert!(quiet.shown > 0.6 && quiet.shown < 0.7, "{}", quiet.shown);
        assert_eq!(quiet.top, 0.8);
        let mut k = quiet;
        for i in 0..40 {
            k = next(k, 0.0, 10.2 + f64::from(i) * 0.1, 0.1);
        }
        assert_eq!((k.shown, k.top), (0.0, 0.0), "and both end, so the drawing does");
        assert_eq!(next(k, f32::NAN, 20.0, 0.1).shown, 0.0);
    }
}
