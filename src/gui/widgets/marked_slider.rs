//! A SLIDER WITH MARKS (2027-01-01, docs/design/ui-system.md, "Lively controls"): named places along the rail, each a
//! dot the knob holds on to lightly, the best one for most people a diamond in the accent. What the knob stands on
//! is said right over it, in a bubble while it is under the pointer, which swings a little behind a quick hand.
//! Arrow keys step it, and Page Up and Page Down go from mark to mark.

use egui::{Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

use super::lively;
use crate::gui::theme::Theme;

/// A named place on the rail.
#[derive(Debug, Clone, Copy)]
pub struct Mark<'a> {
    pub at: f32,
    /// Under the rail. Empty: a dot without a name.
    pub name: &'a str,
}

/// What a slider goes by.
pub struct Look<'a> {
    pub range: std::ops::RangeInclusive<f32>,
    /// The step an arrow key takes, and what a dragged value is rounded to.
    pub step: f32,
    pub marks: &'a [Mark<'a>],
    /// The mark that is best for most people.
    pub best: Option<f32>,
    /// A value in words: "75 %", "1.2 km".
    pub say: &'a dyn Fn(f32) -> String,
    pub width: f32,
    /// What it is of, for a screen reader; the page writes it beside the slider.
    pub name: &'a str,
}

/// How near a mark the knob is taken to it, in points.
const HOLD: f32 = 7.0;

/// The value at `share` of the way along: a mark that lies within [`HOLD`] points of it on a rail `long` points long,
/// else the nearest step.
fn value_at(share: f32, long: f32, look: &Look) -> f32 {
    let (min, max) = (*look.range.start(), *look.range.end());
    let share = share.clamp(0.0, 1.0);
    let raw = min + share * (max - min);
    let far = |m: &Mark| ((m.at - raw) / (max - min).max(f32::EPSILON) * long).abs();
    if let Some(m) = look.marks.iter().min_by(|a, b| far(a).total_cmp(&far(b))).filter(|m| far(m) <= HOLD) {
        return m.at.clamp(min, max);
    }
    let step = look.step.max(f32::EPSILON);
    (min + ((raw - min) / step).round() * step).clamp(min, max)
}

/// The next mark above (`way` 1) or below (-1) `value`, or the end of the rail.
fn next_mark(value: f32, way: f32, look: &Look) -> f32 {
    let beyond = look.marks.iter().map(|m| m.at).filter(|m| (m - value) * way > look.step * 0.25);
    if way > 0.0 { beyond.fold(*look.range.end(), f32::min) } else { beyond.fold(*look.range.start(), f32::max) }
}

/// Which names fit under the rail, given where each begins and ends: the best one first, then the first and the
/// last, then the others from the left, none nearer another than `gap`.
fn that_fit(spans: &[(f32, f32)], first: Option<usize>, gap: f32) -> Vec<bool> {
    let mut shown = vec![false; spans.len()];
    let order = first.into_iter().chain([0, spans.len().saturating_sub(1)]).chain(0..spans.len());
    for i in order.filter(|i| *i < spans.len()) {
        let free = spans.iter().zip(&shown).all(|(s, on)| !on || spans[i].1 + gap <= s.0 || s.1 + gap <= spans[i].0);
        shown[i] |= free;
    }
    shown
}

/// Draw it. The value changed when the response says so.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, value: &mut f32, look: &Look) -> Response {
    let id = Id::unique(("hos_marked_slider", id_salt));
    let (min, max) = (*look.range.start(), *look.range.end());
    let small = theme.font_size_small;
    let r = (theme.slider_thumb_radius + 2.0).max(8.0);
    let (over, under) = (small + 14.0, if look.marks.iter().any(|m| !m.name.is_empty()) { small + 8.0 } else { 2.0 });
    let rail_room = (2.0 * r + 6.0).max(super::touch::min(ui).y);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(look.width, over + rail_room + under), Sense::hover());
    let mut resp = super::hint::apply_pending(ui, ui.interact(rect, id, Sense::click_and_drag())); // hint-exempt: the caller's hint is waiting, and apply_pending puts it on
    let (left, long) = (rect.left() + r, (rect.width() - 2.0 * r).max(1.0));
    let share = |v: f32| ((v - min) / (max - min).max(f32::EPSILON)).clamp(0.0, 1.0);
    let before = *value;
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
        *value = value_at((p.x - left) / long, long, look);
    }
    if resp.has_focus() {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() }));
        let pressed = |keys: &[egui::Key]| ui.input(|i| keys.iter().map(|k| i.num_presses(*k)).sum::<usize>());
        use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Home, PageDown, PageUp};
        let by = pressed(&[ArrowRight, ArrowUp]) as f32 - pressed(&[ArrowLeft, ArrowDown]) as f32;
        if by != 0.0 {
            *value = (*value + by * look.step).clamp(min, max);
        }
        for (key, to) in [(PageUp, next_mark(*value, 1.0, look)), (PageDown, next_mark(*value, -1.0, look)), (Home, min), (End, max)] {
            if pressed(&[key]) > 0 {
                *value = to;
            }
        }
    }
    if *value != before {
        resp.mark_changed();
    }
    let said = format!("{}: {}", look.name, (look.say)(*value));
    resp.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), f64::from(*value), &said));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let ctx = ui.ctx().clone();
    let held = lively::eased(&ctx, theme, id.with("held"), resp.hovered() || resp.dragged() || resp.has_focus());
    let knob_x = left + lively::toward(&ctx, theme, id.with("knob"), share(*value), if resp.dragged() { 0.05 } else { 0.18 }) * long;
    let middle = rect.top() + over + rail_room / 2.0;
    let painter = ui.painter();
    // The rail: dim past the knob, the accent behind it, brighter towards the knob.
    let thick = (theme.slider_track_height + 1.0).max(4.0);
    let rail = Rect::from_x_y_ranges(rect.left() + r * 0.4..=rect.right() - r * 0.4, middle - thick / 2.0..=middle + thick / 2.0);
    painter.rect_filled(rail, thick / 2.0, theme.slider_track().gamma_multiply(0.55));
    let done = Rect::from_min_max(rail.min, Pos2::new(knob_x, rail.bottom()));
    lively::glow(painter, done, CornerRadius::same(2), theme.accent(), 8.0, 0.12 + 0.2 * held);
    painter.rect_filled(Rect::from_min_size(done.min, Vec2::new(thick.min(done.width()), thick)), thick / 2.0, theme.accent().gamma_multiply(0.45));
    lively::shaded(painter, done.with_min_x((done.left() + thick / 2.0).min(knob_x)), theme.accent().gamma_multiply(0.45), theme.accent());
    // The marks, lit once the knob is past them, and the names that fit.
    let font = FontId::proportional(small);
    let names: Vec<_> = look.marks.iter().map(|m| painter.layout_no_wrap(m.name.to_string(), font.clone(), Color32::PLACEHOLDER)).collect();
    let spans: Vec<(f32, f32)> = look
        .marks
        .iter()
        .zip(&names)
        .map(|(m, g)| {
            let wide = g.size().x;
            let from = (left + share(m.at) * long - wide / 2.0).clamp(rect.left(), (rect.right() - wide).max(rect.left()));
            (from, from + wide)
        })
        .collect();
    let same = |a: f32, b: f32| (a - b).abs() < look.step.max(f32::EPSILON) * 0.5;
    let best = look.best.and_then(|b| look.marks.iter().position(|m| same(m.at, b)));
    let fits = that_fit(&spans, best, theme.spacing_sm);
    for (i, m) in look.marks.iter().enumerate() {
        let p = Pos2::new(left + share(m.at) * long, middle);
        let on = same(m.at, *value);
        let ink = if knob_x + 0.5 >= p.x { theme.accent() } else { theme.text_muted() };
        if best == Some(i) {
            let d = thick * 1.25;
            let corners = [Vec2::new(0.0, -d), Vec2::new(d, 0.0), Vec2::new(0.0, d), Vec2::new(-d, 0.0)].map(|v| p + v);
            painter.add(Shape::convex_polygon(corners.to_vec(), theme.bg_primary(), Stroke::new(1.8_f32, theme.accent())));
        } else {
            painter.circle(p, thick * 0.8, ink, Stroke::new(1.5_f32, theme.bg_primary()));
        }
        if fits[i] {
            let ink = if on { theme.accent() } else if best == Some(i) { theme.text_primary() } else { theme.text_secondary() };
            painter.galley(Pos2::new(spans[i].0, rect.top() + over + rail_room + 2.0), names[i].clone(), ink);
        }
    }
    // The knob.
    let knob = Pos2::new(knob_x, middle);
    lively::glow(painter, Rect::from_center_size(knob, Vec2::splat(2.0 * r)), CornerRadius::same(r as u8), theme.accent(), 16.0, 0.2 + 0.5 * held);
    painter.circle(knob, r + held, theme.text_strong(), Stroke::new(2.5_f32, theme.accent()));
    // What it stands on: plain words at rest, a bubble under the pointer.
    let behind = lively::toward(&ctx, theme, id.with("bubble"), knob_x, 0.22);
    let words = painter.layout_no_wrap((look.say)(*value), font, theme.text_primary().lerp_to_gamma(theme.text_on_accent(), held));
    let size = words.size() + Vec2::new(2.0 * theme.spacing_sm, 4.0);
    let swing = (behind - knob_x).clamp(-10.0, 10.0);
    let wide = size.x / 2.0;
    let x = (knob_x + swing).clamp(rect.left() + wide, (rect.right() - wide).max(rect.left() + wide));
    let bubble = Rect::from_center_size(Pos2::new(x, middle - r - 7.0 - size.y / 2.0 - held), size);
    if held > 0.01 {
        let fill = theme.accent().gamma_multiply(held);
        let (foot, tip) = (bubble.bottom() - 0.5, Pos2::new(knob_x, middle - r - 2.0));
        let near = knob_x.clamp(bubble.left() + 8.0, (bubble.right() - 8.0).max(bubble.left() + 8.0));
        painter.add(Shape::convex_polygon(vec![Pos2::new(near - 5.0, foot), Pos2::new(near + 5.0, foot), tip], fill, Stroke::NONE));
        painter.rect_filled(bubble, theme.border_radius.max(5.0), fill);
    }
    painter.galley(bubble.min + Vec2::new(theme.spacing_sm, 2.0), words, theme.text_primary());
    if resp.hovered() || resp.dragged() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    super::focus_ring(ui, theme, &resp);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARKS: [Mark<'static>; 4] = [Mark { at: 50.0, name: "50" }, Mark { at: 75.0, name: "75" }, Mark { at: 100.0, name: "100" }, Mark { at: 200.0, name: "200" }];

    fn look() -> Look<'static> {
        Look { range: 50.0..=200.0, step: 5.0, marks: &MARKS, best: Some(100.0), say: &|v| format!("{v}"), width: 300.0, name: "" }
    }

    /// Near a mark the knob is on it; elsewhere it goes by steps; it never leaves the rail.
    #[test]
    fn the_knob_holds_on_to_a_mark() {
        let at = |share| value_at(share, 300.0, &look());
        assert_eq!(at(1.0 / 3.0 + 0.02), 100.0, "six points past the mark");
        assert_eq!(at(1.0 / 3.0 + 0.04), 105.0, "twelve points past it");
        assert_eq!(at(0.54), 130.0);
        assert_eq!((at(-3.0), at(7.0)), (50.0, 200.0));
    }

    /// Page Up and Page Down go from mark to mark, and to the ends.
    #[test]
    fn the_page_keys_go_from_mark_to_mark() {
        let l = look();
        assert_eq!(next_mark(75.0, 1.0, &l), 100.0);
        assert_eq!(next_mark(130.0, 1.0, &l), 200.0);
        assert_eq!(next_mark(130.0, -1.0, &l), 100.0);
        assert_eq!(next_mark(50.0, -1.0, &l), 50.0);
    }

    /// Names that would lie on each other are left out, the best one's and the ends' last.
    #[test]
    fn names_never_lie_on_each_other() {
        let spans = [(0.0, 30.0), (20.0, 50.0), (60.0, 90.0), (85.0, 120.0), (200.0, 230.0)];
        assert_eq!(that_fit(&spans, Some(3), 4.0), vec![true, false, false, true, true]);
        assert_eq!(that_fit(&spans, None, 4.0), vec![true, false, true, false, true]);
        assert!(that_fit(&[], None, 4.0).is_empty());
    }
}
