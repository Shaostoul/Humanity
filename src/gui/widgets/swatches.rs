//! COLOURS TO PRESS (2027-01-01, docs/design/ui-system.md, "Lively controls"): round patches beside each other, the
//! chosen one with a ring of its own colour round it. The last is the full picker, for a colour that is none of them.

use egui::{Color32, Id, Rgba, Sense, Stroke, Ui, Vec2};

use super::hint::Hint;
use super::lively;
use crate::gui::theme::Theme;

/// One of them: its colour as egui's picker keeps it (amounts of light), and its name.
#[derive(Debug, Clone, Copy)]
pub struct Swatch<'a> {
    pub color: [f32; 3],
    pub name: &'a str,
}

fn ink(c: [f32; 3]) -> Color32 {
    Rgba::from_rgb(c[0], c[1], c[2]).into()
}

/// Which of them `color` is, to the last step a screen can show.
fn which(color: [f32; 3], all: &[Swatch]) -> Option<usize> {
    all.iter().position(|s| ink(s.color) == ink(color))
}

/// Draw them. True when another colour was chosen.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, all: &[Swatch], color: &mut [f32; 3]) -> bool {
    let base = Id::unique(("hos_swatches", id_salt));
    let room = Vec2::splat(34.0_f32.max(super::touch::min(ui).x));
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(theme.spacing_xs);
        let chosen = which(*color, all);
        for (i, s) in all.iter().enumerate() {
            let (rect, _) = ui.allocate_exact_size(room, Sense::hover());
            let id = base.with(i);
            let resp = ui.interact(rect, id, Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen == Some(i), s.name));
            if resp.clicked() && chosen != Some(i) {
                *color = s.color;
                changed = true;
            }
            let ctx = ui.ctx().clone();
            let under = lively::eased(&ctx, theme, id.with("under"), resp.hovered() || resp.has_focus());
            let on = lively::eased(&ctx, theme, id.with("on"), chosen == Some(i));
            let (at, r, c) = (rect.center(), 11.0 + 1.5 * under, ink(s.color));
            let round = egui::CornerRadius::same(r as u8);
            lively::glow(ui.painter(), egui::Rect::from_center_size(at, Vec2::splat(2.0 * r)), round, c, 12.0, 0.6 * on.max(under * 0.6));
            ui.painter().circle(at, r - 1.5 * on, c, Stroke::new(1.0_f32, theme.border()));
            if on > 0.02 {
                // A colour as dark as the page still has a ring one can see.
                ui.painter().circle_stroke(at, r + 3.0, Stroke::new(2.0 * on, c.lerp_to_gamma(theme.text_strong(), 0.35)));
            }
            super::focus_ring(ui, theme, &resp);
            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            resp.called(s.name).hint("lively.swatch_hint");
        }
        ui.add_space(theme.spacing_sm);
        changed |= ui.color_edit_button_rgb(color).called(humanity_core::i18n::t("lively.own_color")).hint("lively.own_color_hint").changed();
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chosen patch is the one of the same colour on the screen; a colour of one's own is none of them.
    #[test]
    fn the_chosen_one_is_the_one_of_that_colour() {
        let all = [Swatch { color: [0.0, 0.1, 0.2], name: "a" }, Swatch { color: [0.8, 0.1, 0.2], name: "b" }];
        assert_eq!(which([0.8, 0.10001, 0.2], &all), Some(1));
        assert_eq!(which([0.8, 0.3, 0.2], &all), None);
    }
}
