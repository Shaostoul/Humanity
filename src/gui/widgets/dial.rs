//! A DIAL (2027-01-01, docs/design/ui-system.md, "Lively controls"): a round rail with a knob to take round it and
//! the value large in the middle. Three quarters of a turn for an amount (how loud, how wide one sees), a whole one
//! for what comes round again (the time of day, a direction). Arrow keys step it, Home and End go
//! to its ends; the mouse's wheel never turns it, so a page scrolled over it changes nothing.

use egui::{Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

use super::lively;
use crate::gui::theme::Theme;

/// What a dial goes by.
pub struct Look<'a> {
    pub range: std::ops::RangeInclusive<f32>,
    pub step: f32,
    /// The end is the beginning again: a whole turn, from the top.
    pub round: bool,
    /// How wide and high it is, in points.
    pub size: f32,
    /// The value in words, in its middle.
    pub say: &'a dyn Fn(f32) -> String,
    /// What it is of, under the value. Empty: none.
    pub name: &'a str,
}

/// The part of a turn the rail takes.
fn sweep(round: bool) -> f32 {
    if round { TAU } else { TAU * 0.75 }
}

/// Where `share` of the way along is, as an angle on the screen (0 to the right, growing clockwise).
fn angle(share: f32, round: bool) -> f32 {
    let from = if round { -FRAC_PI_2 } else { FRAC_PI_2 + TAU / 8.0 };
    from + share * sweep(round)
}

/// How far along the rail the pointer is, `from` the middle of it. `now` is where the knob stands: across the gap of a
/// dial that is no whole turn it stays at its end, and does not jump to the other.
fn share_at(from: Vec2, now: f32, round: bool) -> f32 {
    let turned = (from.angle() - angle(0.0, round)).rem_euclid(TAU) / sweep(round);
    if round {
        return turned.min(1.0);
    }
    let end = |s: f32| if s > 0.5 { 1.0 } else { 0.0 };
    if turned > 1.0 || (turned - now).abs() > 0.6 { end(now) } else { turned }
}

/// An arc round `center`, from one share to another.
fn arc(center: Pos2, r: f32, from: f32, to: f32, round: bool) -> Vec<Pos2> {
    let n = ((to - from).abs() * sweep(round) * r / 3.0).ceil().clamp(1.0, 160.0) as usize;
    (0..=n).map(|k| center + r * Vec2::angled(angle(egui::lerp(from..=to, k as f32 / n as f32), round))).collect()
}

/// Draw it. The value changed when the response says so.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, value: &mut f32, look: &Look) -> Response {
    let id = Id::unique(("hos_dial", id_salt));
    let (min, max) = (*look.range.start(), *look.range.end());
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(look.size), Sense::hover());
    let mut resp = super::hint::apply_pending(ui, ui.interact(rect, id, Sense::click_and_drag())); // hint-exempt: the caller's hint is waiting, and apply_pending puts it on
    let center = rect.center();
    let wide = (look.size * 0.055).clamp(4.0, 10.0);
    let r = look.size / 2.0 - wide - 4.0;
    let share = |v: f32| ((v - min) / (max - min).max(f32::EPSILON)).clamp(0.0, 1.0);
    let before = *value;
    let step = look.step.max(f32::EPSILON);
    // A whole turn's end is its beginning, so a value never stands on it.
    let tidy = |v: f32| {
        let v = min + ((v - min) / step).round() * step;
        if look.round { min + (v - min).rem_euclid(max - min) } else { v.clamp(min, max) }
    };
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
        let from = p - center;
        // Close to the middle a small movement would be half a turn.
        if from.length() > r * 0.25 {
            *value = tidy(min + share_at(from, share(*value), look.round) * (max - min));
        }
    }
    if resp.has_focus() {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() }));
        use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Home};
        let by = ui.input(|i| (i.num_presses(ArrowRight) + i.num_presses(ArrowUp)) as f32 - (i.num_presses(ArrowLeft) + i.num_presses(ArrowDown)) as f32);
        if by != 0.0 {
            *value = tidy(*value + by * step);
        }
        // A whole turn has no end of its own: there End is the last step before the beginning.
        for (key, to) in [(Home, min), (End, if look.round { max - step } else { max })] {
            if ui.input(|i| i.key_pressed(key)) {
                *value = tidy(to);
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
    // Across the top of a whole turn the knob goes the short way: it is put where it is going from.
    let moving = id.with("knob");
    let to = share(*value);
    let at = ctx.data(|d| d.get_temp::<f32>(moving)).unwrap_or(to);
    if look.round && (to - at).abs() > 0.5 {
        lively::put(&ctx, moving, at + (to - at).signum());
    }
    let shown = lively::toward(&ctx, theme, moving, to, if resp.dragged() { 0.05 } else { 0.25 });
    let painter = ui.painter();
    let knob = center + r * Vec2::angled(angle(shown, look.round));
    // The face, lit from where the knob is.
    painter.circle_filled(center, r - wide * 1.6, theme.bg_card());
    lively::light(painter, rect, center + (knob - center) * 0.45, r * 0.55, theme.accent(), 0.10 + 0.12 * held);
    painter.add(Shape::line(arc(center, r, 0.0, 1.0, look.round), Stroke::new(wide, theme.slider_track().gamma_multiply(0.5))));
    let done = arc(center, r, 0.0, shown.max(0.0), look.round);
    for (more, how) in [(10.0, 0.07), (5.0, 0.14)] {
        painter.add(Shape::line(done.clone(), Stroke::new(wide + more * (0.6 + 0.4 * held), theme.accent().gamma_multiply(how * (0.6 + 0.6 * held)))));
    }
    painter.add(Shape::line(done, Stroke::new(wide, theme.accent())));
    let k = wide * (1.05 + 0.15 * held);
    lively::glow(painter, Rect::from_center_size(knob, Vec2::splat(2.0 * k)), CornerRadius::same(k as u8), theme.accent(), 14.0, 0.25 + 0.5 * held);
    painter.circle(knob, k, theme.text_strong(), Stroke::new(2.5_f32, theme.accent()));
    let up = if look.name.is_empty() { 0.0 } else { look.size * 0.05 };
    painter.text(center - Vec2::new(0.0, up), Align2::CENTER_CENTER, (look.say)(*value), FontId::proportional((look.size * 0.19).max(theme.font_size_body)), theme.text_strong());
    if !look.name.is_empty() {
        let g = painter.layout(look.name.to_string(), FontId::proportional(theme.font_size_small), Color32::PLACEHOLDER, r * 1.3);
        painter.galley(center + Vec2::new(-g.size().x / 2.0, look.size * 0.10), g, theme.text_secondary());
    }
    if resp.hovered() || resp.dragged() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    super::focus_ring(ui, theme, &resp);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A point of the rail is read back as the place it is at.
    #[test]
    fn a_place_on_the_rail_is_read_back() {
        for round in [false, true] {
            for share in [0.02_f32, 0.25, 0.5, 0.75, 0.98] {
                let p = 40.0 * Vec2::angled(angle(share, round));
                assert!((share_at(p, share, round) - share).abs() < 0.001, "{share}, round {round}");
            }
        }
    }

    /// Dragged on past its end, or over the gap, the knob of an amount stays at that end.
    #[test]
    fn the_knob_does_not_jump_over_the_gap() {
        let down = Vec2::new(0.0, 40.0);
        assert_eq!(share_at(down, 0.97, false), 1.0);
        assert_eq!(share_at(down, 0.03, false), 0.0);
        assert_eq!(share_at(40.0 * Vec2::angled(angle(0.1, false)), 1.0, false), 1.0, "the other side of the gap");
    }
}
