//! TWO PICTURES OF ONE PLACE, AND A LINE BETWEEN THEM (2027-01-01, docs/design/ui-system.md, "Lively controls"; the
//! operator: "is there any way to show a live preview for settings that it is appropriate for?"). At the left of the
//! line is how it is now, at its right how it would be. The line goes where it is dragged, glides to where the
//! picture is pressed, and moves by the arrow keys; each side says what it is in its lower corner, and the words go
//! as the line comes near them.

use egui::{Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

use super::lively::{self, Picture};
use crate::gui::theme::Theme;

/// One of the two pictures.
pub struct Side<'a> {
    pub picture: Picture<'a>,
    /// What it shows: "Now: Medium".
    pub name: &'a str,
}

/// How far the arrow keys move the line.
const KEY_STEP: f32 = 0.05;

/// From how many points between the line and a name on it is as plain as it gets.
const CLEAR: f32 = 16.0;

/// How plain a name is that ends `room` points before the line (below 0: the line stands on it).
fn plain(room: f32) -> f32 {
    (room / CLEAR).clamp(0.0, 1.0)
}

/// How wide a name's words may run in a picture `wide` across, so that both are plain with the line in the middle: what is
/// longer goes on another line.
fn words_wide(wide: f32, edge: f32, pad: f32) -> f32 {
    (wide / 2.0 - CLEAR - edge - 2.0 * pad).max(24.0)
}

/// Draw both in `size`. `at` is where the line stands: 0 at the left edge, 1 at the right.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, size: Vec2, left: &Side, right: &Side, at: &mut f32) -> Response {
    let id = Id::unique(("hos_before_after", id_salt));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = ui.interact(rect, id, Sense::click_and_drag()); // hint-exempt: the caller's hint is waiting, and the next line puts it on
    let resp = super::hint::apply_pending(ui, resp);
    let moving = id.with("line");
    let ctx = ui.ctx().clone();
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
        *at = ((p.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
        if resp.dragged() {
            lively::put(&ctx, moving, *at);
        }
    }
    if resp.has_focus() {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { horizontal_arrows: true, ..Default::default() }));
        let by = ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f32 - i.num_presses(egui::Key::ArrowLeft) as f32);
        *at = (*at + by * KEY_STEP).clamp(0.0, 1.0);
        for (key, to) in [(egui::Key::Home, 0.0), (egui::Key::End, 1.0)] {
            if ui.input(|i| i.key_pressed(key)) {
                *at = to;
            }
        }
    }
    let said = format!("{} | {}", left.name, right.name);
    resp.widget_info(|| egui::WidgetInfo::slider(true, f64::from(*at), &said));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let shown = lively::toward(&ctx, theme, moving, *at, 0.3);
    let held = lively::eased(&ctx, theme, id.with("held"), resp.hovered() || resp.dragged() || resp.has_focus());
    let x = egui::lerp(rect.left()..=rect.right(), shown);
    let round = CornerRadius::same(theme.border_radius_lg as u8);
    let painter = ui.painter().clone();
    let half = |from: f32, to: f32| painter.with_clip_rect(Rect::from_x_y_ranges(from..=to, rect.y_range()).intersect(painter.clip_rect()));
    left.picture.paint(&half(rect.left(), x), theme, rect, round, 1.0);
    right.picture.paint(&half(x, rect.right()), theme, rect, round, 1.0);
    // Their names.
    let pad = Vec2::new(theme.spacing_sm, theme.spacing_xs);
    let font = FontId::proportional(theme.font_size_small);
    for (side, name) in [(Align2::LEFT_BOTTOM, left.name), (Align2::RIGHT_BOTTOM, right.name)] {
        let words = painter.layout(name.to_string(), font.clone(), Color32::PLACEHOLDER, words_wide(rect.width(), theme.spacing_md, pad.x));
        let pill = side.align_size_within_rect(words.size() + 2.0 * pad, rect.shrink(theme.spacing_md));
        let clear = plain(if side == Align2::LEFT_BOTTOM { x - pill.right() } else { pill.left() - x });
        if clear > 0.0 {
            painter.rect_filled(pill, theme.border_radius, theme.bg_primary().gamma_multiply(0.72 * clear));
            painter.galley(pill.min + pad, words, theme.text_strong().gamma_multiply(clear));
        }
    }
    // The line, and the knob to take hold of it by.
    let ink = theme.text_strong();
    let line = Rect::from_center_size(Pos2::new(x, rect.center().y), Vec2::new(2.0, rect.height()));
    let inside = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    lively::glow(&inside, line, CornerRadius::ZERO, theme.bg_primary(), 10.0, 0.6);
    inside.rect_filled(line, 0.0, ink);
    let least = super::touch::min(ui).x / 2.0;
    let r = 15.0_f32.max(least) + 2.0 * held;
    // At either end the knob stays whole.
    let knob = Pos2::new(x.clamp(rect.left() + r + 2.0, (rect.right() - r - 2.0).max(rect.left() + r + 2.0)), rect.center().y);
    lively::glow(&inside, Rect::from_center_size(knob, Vec2::splat(2.0 * r)), CornerRadius::same(r as u8), theme.accent(), 18.0, 0.55 * held);
    inside.circle(knob, r, theme.bg_primary().gamma_multiply(0.85), Stroke::new(2.0_f32, ink.lerp_to_gamma(theme.accent(), held)));
    for way in [-1.0_f32, 1.0] {
        let tip = knob + Vec2::new(way * (r * 0.58 + 1.5 * held), 0.0);
        let back = Vec2::new(-way * r * 0.28, r * 0.28);
        inside.add(Shape::line(vec![tip + back, tip, tip + Vec2::new(back.x, -back.y)], Stroke::new(2.0_f32, ink)));
    }
    painter.rect_stroke(rect, round, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    super::focus_ring(ui, theme, &resp);
    if resp.hovered() || resp.dragged() {
        ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    resp
}

/// [`show`] with the line kept where the person left it, in the middle at first.
pub fn show_kept(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt + Copy, size: Vec2, left: &Side, right: &Side) -> Response {
    let id = Id::unique(("hos_before_after_at", id_salt));
    let mut at = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(0.5);
    let resp = show(ui, theme, id_salt, size, left, right, &mut at);
    ui.ctx().data_mut(|d| d.insert_temp(id, at));
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With the line in the middle both names are plain, however narrow the picture is and however long they are.
    #[test]
    fn both_names_are_plain_with_the_line_in_the_middle() {
        for wide in [960.0_f32, 480.0, 380.0, 190.0] {
            let (edge, pad) = (12.0, 8.0);
            let pill = words_wide(wide, edge, pad) + 2.0 * pad;
            assert_eq!(plain(wide / 2.0 - edge - pill), 1.0, "{wide} points wide: a name {pill} wide");
        }
    }

    /// A name is gone before the line reaches it, and plain once there is room.
    #[test]
    fn a_name_goes_as_the_line_comes() {
        assert_eq!(plain(-5.0), 0.0);
        assert_eq!(plain(0.0), 0.0);
        assert!(plain(CLEAR / 2.0) > 0.4 && plain(CLEAR / 2.0) < 0.6);
        assert_eq!(plain(80.0), 1.0);
    }

    /// Pressed a quarter of the way across, the line goes there; dragged, it follows the pointer.
    #[test]
    fn the_line_goes_where_it_is_pressed() {
        let ctx = egui::Context::default();
        let mut at = 0.5;
        let mut rect = Rect::NOTHING;
        let mut frame = |events: Vec<egui::Event>, at: &mut f32| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                let side = |name| Side { picture: Picture::Waiting, name };
                rect = show(ui, Theme::as_shipped(), "test", Vec2::new(400.0, 200.0), &side("Now"), &side("Then"), at).rect;
            });
            out.textures_delta.clear();
            rect
        };
        let rect = frame(vec![], &mut at);
        let press = |p: Pos2, down| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
        let quarter = Pos2::new(rect.left() + 100.0, rect.center().y);
        frame(vec![egui::Event::PointerMoved(quarter)], &mut at);
        frame(vec![press(quarter, true)], &mut at);
        frame(vec![press(quarter, false)], &mut at);
        assert!((at - 0.25).abs() < 0.01, "pressed: {at}");
        let far = Pos2::new(rect.left() + 320.0, rect.center().y);
        frame(vec![press(quarter, true)], &mut at);
        frame(vec![egui::Event::PointerMoved(far)], &mut at);
        frame(vec![press(far, false)], &mut at);
        assert!((at - 0.8).abs() < 0.01, "dragged: {at}");
    }
}
