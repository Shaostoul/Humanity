//! "For experts": what only an expert touches, folded away behind one row that says in a sentence when somebody
//! needs it (2026-12-25, Server settings; the operator: "Just gotta make it tech illiterate friendly is the main
//! thing."). It is never hidden: the row is always there, and a page's search opens it.

use egui::{Rect, RichText, Ui, Vec2};
use humanity_core::i18n::t;

use super::{icons, Hint as _};
use crate::gui::theme::Theme;

/// Draw the row; a press turns `open`. `id` tells it from the others on the page, `when` says when it is needed.
pub fn fold(ui: &mut Ui, theme: &Theme, id: impl std::hash::Hash + std::fmt::Debug, when: &str, colour: egui::Color32, open: &mut bool) {
    let name = t("server_settings.topics.experts");
    // Its ground is drawn behind the words, once it is known how high they are.
    let ground = ui.painter().add(egui::Shape::Noop);
    let side = theme.font_size_small;
    let row = ui.horizontal_top(|ui| {
        ui.add_space(theme.spacing_md);
        let line = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_body)));
        ui.vertical(|ui| {
            ui.add_space(theme.spacing_sm);
            let (mark, _) = ui.allocate_exact_size(Vec2::new(side, line), egui::Sense::hover());
            let mark = Rect::from_center_size(mark.center(), Vec2::splat(side));
            if *open {
                icons::paint_triangle_down(ui.painter(), mark, colour);
            } else {
                icons::paint_triangle_right(ui.painter(), mark, colour);
            }
        });
        ui.vertical(|ui| {
            ui.add_space(theme.spacing_sm);
            ui.spacing_mut().item_spacing.y = theme.spacing_xs;
            for (words, size, ink) in [(name, theme.font_size_body, theme.text_primary()), (when, theme.font_size_small, theme.text_secondary())] {
                ui.add(egui::Label::new(RichText::new(words).size(size).color(ink)).wrap().selectable(false));
            }
            ui.add_space(theme.spacing_sm);
        });
    });
    let rect = Rect::from_min_size(row.response.rect.min, Vec2::new(ui.max_rect().width(), row.response.rect.height()));
    let resp = ui.interact(rect, ui.scope_id().with(("experts", id)), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle, true, name));
    let resp = resp.hint(if *open { "server_settings.topics.experts_fold_hint" } else { "server_settings.topics.experts_open_hint" });
    let edge = if resp.hovered() || resp.has_focus() { theme.accent() } else { theme.border() };
    let shape = egui::epaint::RectShape::new(rect, theme.border_radius, theme.bg_card(), egui::Stroke::new(1.0_f32, edge), egui::StrokeKind::Inside);
    ui.painter().set(ground, shape);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *open = !*open;
    }
}
