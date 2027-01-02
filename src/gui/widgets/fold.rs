//! A GROUP OF SETTINGS UNDER ONE LINE, WHICH OPENS (2027-01-01, docs/design/settings-page.md, section 7): its name and
//! what is in it; a press shows its rows. While "Find a setting" listens to the whole page every group is open and has no
//! line ([`open_all`]), so a setting in a closed one is found too, and a press on it there opens its group: each row heard
//! says which it stood in ([`super::named_rows::NamedRow::fold`]).

use std::collections::BTreeSet;

use egui::{Color32, Context, CornerRadius, FontId, Id, Margin, Pos2, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};

use super::{lively, Hint};
use crate::gui::theme::Theme;

fn all_id() -> Id {
    Id::unique("hos_folds_all_open")
}

fn now_id() -> Id {
    Id::unique("hos_fold_now")
}

/// Every group open and without its line from here on, or as the person left them.
pub fn open_all(ctx: &Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(all_id(), on));
}

/// A group's id made from a name out of a data file: one copy of each is kept for as long as the program runs.
pub fn id_of(name: &str) -> &'static str {
    static KEPT: std::sync::Mutex<BTreeSet<&'static str>> = std::sync::Mutex::new(BTreeSet::new());
    let mut kept = KEPT.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(same) = kept.get(name) {
        return *same;
    }
    let new: &'static str = Box::leak(name.to_string().into_boxed_str());
    kept.insert(new);
    new
}

/// The group being drawn, for the rows in it. Empty: none.
pub(super) fn now(ui: &Ui) -> &'static str {
    ui.data(|d| d.get_temp::<&'static str>(now_id())).unwrap_or_default()
}

/// The group `id`, called `name`, with `says` for what is in it, and its rows by `draw` while it is open. `open` holds the
/// ids of the open ones.
pub fn show(ui: &mut Ui, theme: &Theme, open: &mut BTreeSet<&'static str>, id: &'static str, name: &str, says: &str, draw: impl FnOnce(&mut Ui)) {
    let all = ui.ctx().data(|d| d.get_temp::<bool>(all_id())).unwrap_or(false);
    if !all && !head(ui, theme, open, id, name, says) {
        ui.add_space(theme.spacing_sm);
        return;
    }
    ui.data_mut(|d| d.insert_temp(now_id(), id));
    if all {
        // Its own name is looked for too, and found with its rows.
        super::named_rows::note(ui, name, egui::Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 1.0)));
        super::named_rows::take_last(ui);
    }
    egui::Frame::NONE.inner_margin(Margin { left: 14, right: 4, top: 10, bottom: 12 }).show(ui, draw);
    ui.data_mut(|d| d.insert_temp(now_id(), ""));
}

/// The line of a group. True: it is open.
fn head(ui: &mut Ui, theme: &Theme, open: &mut BTreeSet<&'static str>, id: &'static str, name: &str, says: &str) -> bool {
    let (pad, arrow) = (theme.spacing_md, 10.0);
    let width = ui.available_width();
    let room = (width - pad * 3.0 - arrow).max(1.0);
    let lay = |ui: &Ui, words: &str, size: f32, ink: Color32| ui.painter().layout(words.to_string(), FontId::proportional(size), ink, room);
    let name_words = lay(ui, name, theme.font_size_heading, theme.text_strong());
    let says_words = lay(ui, says, theme.font_size_small, theme.text_muted());
    let tall = (name_words.size().y + says_words.size().y + pad * 1.5).max(super::touch::min(ui).y);
    let (place, _) = ui.allocate_exact_size(Vec2::new(width, tall), Sense::hover());
    let button = ui.interact(place, Id::unique(("hos_fold", id)), Sense::click());
    if button.clicked() && !open.remove(id) {
        open.insert(id);
    }
    let is_open = open.contains(id);
    button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_open, name));
    let ctx = ui.ctx().clone();
    if ui.is_rect_visible(place) {
        let lit = lively::eased(&ctx, theme, button.id.with("lit"), button.hovered() || button.has_focus());
        let turned = lively::eased(&ctx, theme, button.id.with("turned"), is_open);
        let round = CornerRadius::same(theme.border_radius_lg as u8);
        let painter = ui.painter();
        painter.rect_filled(place, round, theme.bg_secondary().lerp_to_gamma(theme.hover_over(theme.bg_secondary()), lit));
        painter.rect_stroke(place, round, Stroke::new(1.0_f32, theme.border().lerp_to_gamma(theme.accent(), lit.max(turned * 0.6))), StrokeKind::Inside);
        // The arrow: to the right while it is folded, down while it is open.
        let (at, turn) = (Pos2::new(place.left() + pad + arrow / 2.0, place.center().y), turned * std::f32::consts::FRAC_PI_2);
        let tip = |x: f32, y: f32| at + Vec2::new(x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos()) * arrow;
        let ink = theme.text_muted().lerp_to_gamma(theme.accent(), lit.max(turned));
        painter.add(Shape::line(vec![tip(-0.25, -0.5), tip(0.25, 0.0), tip(-0.25, 0.5)], Stroke::new(2.0_f32, ink)));
        let left = place.left() + pad * 2.0 + arrow;
        let top = place.center().y - (name_words.size().y + says_words.size().y) / 2.0;
        let under = top + name_words.size().y;
        painter.galley(Pos2::new(left, top), name_words, theme.text_strong());
        painter.galley(Pos2::new(left, under), says_words, theme.text_muted());
    }
    super::focus_ring(ui, theme, &button);
    super::named_rows::note(ui, name, place);
    super::named_rows::take_last(ui);
    if button.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    button.hint("settings.fold_hint");
    is_open
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Rect;
    use crate::gui::pages::apps::tests::texts;
    use crate::gui::widgets::named_rows;

    /// A CLOSED GROUP SHOWS ITS LINE AND NOT ITS ROWS; a press opens it; and while everything is listened to its rows are
    /// heard, each with the group it stands in.
    ///
    /// Seen red 2027-01-01 with the press ignored: "a press opens it".
    #[test]
    fn a_group_opens_when_pressed_and_is_heard_closed() {
        let theme = Theme::as_shipped();
        let ctx = crate::gui::headless::context();
        let mut open = BTreeSet::new();
        let run = |open: &mut BTreeSet<&'static str>, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 400.0))), events, ..Default::default() };
            let out = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        show(ui, theme, open, "light", "Light and shadows", "Lamps, the Sun", |ui| {
                            super::super::toggle(ui, theme, "Lamps", &mut true);
                        });
                    })
                });
            });
            texts(&out)
        };
        let has = |said: &[(String, Rect)], what: &str| said.iter().any(|(w, _)| w == what);
        run(&mut open, vec![]);
        let said = run(&mut open, vec![]);
        assert!(has(&said, "Light and shadows") && !has(&said, "Lamps"), "its line alone: {said:?}");
        open_all(&ctx, true);
        named_rows::listen(&ctx);
        run(&mut open, vec![]);
        let heard = named_rows::take(&ctx);
        named_rows::stop(&ctx);
        open_all(&ctx, false);
        assert_eq!(heard.iter().map(|r| (r.name.as_str(), r.fold)).collect::<Vec<_>>(), [("Light and shadows", "light"), ("Lamps", "light")]);
        let pos = said.iter().find(|(w, _)| w == "Light and shadows").unwrap().1.center();
        let press = |pressed| vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }];
        // A press is matched against what the pass before it drew: the line, not the open group heard just now.
        run(&mut open, vec![]);
        run(&mut open, press(true));
        run(&mut open, press(false));
        assert!(has(&run(&mut open, vec![]), "Lamps"), "a press opens it");
    }
}
