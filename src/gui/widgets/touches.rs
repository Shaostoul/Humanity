//! SMALL TOUCHES (2027-01-01, docs/design/ui-system.md, "Lively controls"; the operator: "we can make infinite visual
//! tricks to make something cool looking just for the hell of it"): a light that follows the pointer over a card, a
//! soft glow when something is done, numbers that count up, a quiet ground behind a heading. Each answers a hand
//! or something that has just happened; none moves while a page is read (`lively.rs` has the rules).

use egui::{Color32, Context, CornerRadius, Id, Rect, Shape, Stroke, Ui, Vec2};

use super::lively;
use crate::gui::theme::Theme;

/// A card as `widgets::card` draws it, with a light under the words that follows the pointer.
pub fn lit_card<R>(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, add: impl FnOnce(&mut Ui) -> R) -> R {
    let id = Id::unique(("hos_lit_card", id_salt));
    let under = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new()
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .corner_radius(theme.border_radius)
        .inner_margin(theme.card_padding)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        });
    let rect = inner.response.rect;
    let over = ui.rect_contains_pointer(rect);
    let how = lively::eased(ui.ctx(), theme, id, over);
    let round = CornerRadius::same(theme.border_radius as u8);
    let mut shapes = vec![Shape::rect_filled(rect, round, theme.bg_card())];
    if let Some(p) = ui.ctx().pointer_hover_pos().filter(|_| how > 0.01) {
        shapes.extend(lively::light_shape(rect, p, 190.0, theme.text_strong(), 0.10 * how));
    }
    ui.painter().set(under, Shape::Vec(shapes));
    if how > 0.01 {
        ui.painter().rect_stroke(rect, round, Stroke::new(1.0_f32, theme.text_muted().gamma_multiply(how)), egui::StrokeKind::Inside);
    }
    inner.inner
}

/// How strong a glow is, `s` seconds after what it is for: up in a fifth of its time, down in the rest, once.
fn swell(s: f32, long: f32) -> f32 {
    let t = s / long;
    if !(0.0..1.0).contains(&t) {
        return 0.0;
    }
    if t < 0.2 { egui::emath::easing::sin_in_out(t / 0.2) } else { 1.0 - egui::emath::easing::sin_in_out((t - 0.2) / 0.8) }
}

/// A light round `rect` that swells and goes, once, in the moment `done` comes true while it is looked at. With
/// Reduce motion on there is none: what is done says so in words.
pub fn done_glow(ui: &Ui, theme: &Theme, id: Id, rect: Rect, round: CornerRadius, color: Color32, done: bool) {
    const LONG_S: f32 = 1.1;
    let (ctx, now) = (ui.ctx(), ui.input(|i| i.time));
    // None until it was seen undone, so what was done before the page opened does not light up.
    let (was, since) = ctx.data(|d| d.get_temp::<(bool, f64)>(id)).unwrap_or((true, f64::NEG_INFINITY));
    let since = if done && !was { now } else { since };
    ctx.data_mut(|d| d.insert_temp(id, (done, since)));
    let how = if lively::moves(ctx, theme) { swell((now - since) as f32, LONG_S) } else { 0.0 };
    if now - since < f64::from(LONG_S) {
        ctx.request_repaint();
    }
    lively::glow(ui.painter(), rect, round, color, 26.0, 0.75 * how);
}

/// A number on its way to `to`: it counts up from nothing when it is first seen, and from there on goes from each
/// value to the next, in under a second.
pub fn counted(ctx: &Context, theme: &Theme, id_salt: impl egui::AsIdSalt, to: f32) -> f32 {
    let id = Id::unique(("hos_counted", id_salt));
    if ctx.data(|d| d.get_temp::<f32>(id)).is_none() {
        lively::put(ctx, id, 0.0);
    }
    lively::toward(ctx, theme, id, to, 0.8)
}

/// How many points of light stand in a heading's ground.
const STARS: u32 = 46;

/// A number from 0 to 1 for a star, always the same one for the same star.
pub(super) fn of_star(k: u32, what: u32) -> f32 {
    let mut h = k.wrapping_mul(0x9E37_79B9) ^ what.wrapping_mul(0x85EB_CA6B).wrapping_add(0x1234_5678);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// How far the nearest star shifts, in points.
const MOST_SHIFT: f32 = 15.0;

/// A quiet ground behind a heading: three soft lights and a handful of stars at different depths, which shift a
/// little against each other as the pointer moves over the window, and stand still when it does.
pub fn heading_ground<R>(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, add: impl FnOnce(&mut Ui) -> R) -> R {
    let id = Id::unique(("hos_heading_ground", id_salt));
    let under = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new().inner_margin(egui::Margin::symmetric(theme.spacing_lg as i8, theme.spacing_lg as i8)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.scope(add)
    });
    let rect = inner.response.rect;
    // No star among the words: one beside a letter reads as a comma.
    let words = inner.inner.response.rect.expand(MOST_SHIFT + 2.0);
    let ctx = ui.ctx();
    let window = ctx.input(|i| i.viewport_rect());
    // Where the pointer is in the window, -1 to 1 each way; where it was last, once it has left.
    let to = ctx.pointer_latest_pos().map_or(Vec2::ZERO, |p| ((p - window.center()) / (window.size() * 0.5).max(Vec2::splat(1.0))).clamp(Vec2::splat(-1.0), Vec2::splat(1.0)));
    let lean = Vec2::new(lively::toward(ctx, theme, id.with("x"), to.x, 0.9), lively::toward(ctx, theme, id.with("y"), to.y, 0.9));
    let round = CornerRadius::same(theme.border_radius_lg as u8);
    let mut shapes = vec![Shape::rect_filled(rect, round, theme.bg_card())];
    let wide = rect.width().max(1.0);
    for (x, y, far, color, how) in [(0.12, 0.2, 26.0, theme.accent(), 0.20), (0.55, 1.1, 14.0, theme.info(), 0.14), (0.92, 0.1, 40.0, theme.success(), 0.10)] {
        let at = rect.min + Vec2::new(x * wide, y * rect.height()) - lean * far;
        shapes.extend(lively::light_shape(rect, at, (wide * 0.30).clamp(120.0, 420.0), color, how));
    }
    for k in 0..STARS {
        let near = of_star(k, 3);
        let rests = rect.min + Vec2::new(of_star(k, 1) * wide, of_star(k, 2) * rect.height());
        let at = rests - lean * (3.0 + (MOST_SHIFT - 3.0) * near);
        let r = 0.5 + 0.9 * near * near;
        if !words.contains(rests) && rect.shrink(r + 1.0).contains(at) {
            shapes.push(Shape::circle_filled(at, r, theme.text_strong().gamma_multiply(0.18 + 0.45 * near)));
        }
    }
    shapes.push(Shape::Rect(egui::epaint::RectShape::stroke(rect, round, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside)));
    ui.painter().set(under, Shape::Vec(shapes));
    inner.inner.inner
}

/// Where a star stands at rest, for the website's twin, which draws the same ones (scripts/tests/lively-web.test.js).
#[cfg(test)]
fn star(k: u32) -> egui::Pos2 {
    egui::Pos2::new(of_star(k, 1), of_star(k, 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A glow swells once: up, down, and gone, and never more than one top.
    #[test]
    fn a_glow_swells_once() {
        let s: Vec<f32> = (0..=110).map(|k| swell(k as f32 * 0.01, 1.1)).collect();
        assert_eq!((s[0], *s.last().unwrap()), (0.0, 0.0));
        let tops = s.windows(3).filter(|w| w[1] > w[0] && w[1] >= w[2]).count();
        assert_eq!(tops, 1);
        assert!(s.iter().copied().fold(0.0, f32::max) > 0.99);
        assert!(s.windows(2).all(|w| (w[1] - w[0]).abs() < 0.09), "no step one could call a flash");
    }

    /// The stars are spread over the whole ground, and stand where they stood.
    #[test]
    fn the_stars_are_spread() {
        let quarter = |k: u32| (star(k).x > 0.5, star(k).y > 0.5);
        for q in [(false, false), (false, true), (true, false), (true, true)] {
            let n = (0..STARS).filter(|k| quarter(*k) == q).count();
            assert!((5..=20).contains(&n), "{q:?}: {n}");
        }
        assert_eq!(star(7), star(7));
    }
}
