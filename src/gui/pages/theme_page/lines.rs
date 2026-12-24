//! The Theme page's Lines and borders: the lines round boxes, panels and buttons and between things
//! (gui/theme/line_look.rs), their colours, and how round the corners are.

use egui::{CornerRadius, Frame, RichText, Stroke};
use humanity_core::i18n::t;

use super::rows::{heading, size, Look};
use crate::gui::theme::line_look::{LineLook, Pattern};
use crate::gui::theme::{Theme, LINE};
use crate::gui::widgets::{self, with_hint, Button, Hint, TouchField};

/// Draw the part. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme) -> bool {
    let look = Look::of(theme);
    let drawn = theme.clone();
    let mut lines = theme.lines.clone();
    let mut changed = false;
    look.card(ui, t("theme_page.lines.title"), t("theme_page.lines.note"), |ui| {
        look.ready_made(ui, &drawn, &mut lines);
        let from = lines.glow_color;
        ui.add_space(drawn.spacing_sm);
        widgets::columns_or_stacked(ui, 2, 360.0, |ui, column| {
            if column == 0 {
                heading(ui, &drawn, t("theme_page.lines.line"));
                with_hint(ui, "theme_page.lines.width_hint", |ui| look.stepped(ui, t("theme_page.icons.look.line"), &mut lines.width, LineLook::WIDTH, 0.5));
                pattern(ui, &drawn, &look, &mut lines);
                with_hint(ui, "theme_page.lines.fade_hint", |ui| look.percent(ui, t("theme_page.icons.look.border_fade"), &mut lines.fade, LineLook::SHARE));
                with_hint(ui, "theme_page.lines.border_hint", |ui| changed |= look.named_color(ui, t("theme_page.lines.border"), &mut theme.border));
                with_hint(ui, "theme_page.lines.border_focus_hint", |ui| changed |= look.named_color(ui, t("theme_page.lines.border_focus"), &mut theme.border_focus));
            } else {
                heading(ui, &drawn, t("theme_page.icons.look.glow"));
                with_hint(ui, "theme_page.lines.glow_hint", |ui| look.stepped(ui, t("theme_page.icons.look.glow_width"), &mut lines.glow, LineLook::GLOW, 1.0));
                with_hint(ui, "theme_page.lines.glow_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.glow_color"), &mut lines.glow_color));
                ui.add_space(drawn.spacing_md);
                heading(ui, &drawn, t("theme_page.lines.corners"));
                changed |= look.slider(ui, t("theme_page.lines.border_radius"), &mut theme.border_radius, size("border_radius"));
                changed |= look.slider(ui, t("theme_page.lines.border_radius_lg"), &mut theme.border_radius_lg, size("border_radius_lg"));
                changed |= look.slider(ui, t("theme_page.lines.border_radius_widget"), &mut theme.border_radius_widget, size("border_radius_widget"));
                changed |= look.slider(ui, t("theme_page.lines.badge_radius"), &mut theme.badge_radius, size("badge_radius"));
                changed |= look.slider(ui, t("theme_page.lines.pill_radius"), &mut theme.pill_radius, size("pill_radius"));
            }
            ui.add_space(drawn.spacing_md);
        });
        // A colour picked for a glow that is not there starts one, as the icons' rows do.
        if lines.glow_color != from && !lines.has_glow() {
            lines.glow = 6.0;
        }
    });
    changed |= lines != theme.lines;
    theme.lines = lines;
    look.card(ui, t("theme_page.text.sample"), "", |ui| sample(ui, &drawn));
    changed
}

fn pattern(ui: &mut egui::Ui, theme: &Theme, look: &Look, lines: &mut LineLook) {
    look.named(ui, t("theme_page.lines.pattern"), egui::Sense::hover(), |ui| {
        for (which, words, hint) in [
            (Pattern::Solid, "theme_page.lines.solid", "theme_page.lines.solid_hint"),
            (Pattern::Dashed, "theme_page.lines.dashed", "theme_page.lines.dashed_hint"),
            (Pattern::Dotted, "theme_page.lines.dotted", "theme_page.lines.dotted_hint"),
        ] {
            if Button::secondary(humanity_core::i18n::t_dyn(words)).hint(hint).active(lines.pattern == which).show(ui, theme) {
                lines.pattern = which;
            }
        }
    });
}

/// A box in a box, a line between two things, and a control of each kind that has an edge.
fn sample(ui: &mut egui::Ui, theme: &Theme) {
    let boxed = |fill, radius: f32| Frame::NONE.fill(fill).corner_radius(CornerRadius::same(radius as u8)).inner_margin(theme.card_padding + 8.0).stroke(Stroke::new(LINE, theme.border()));
    ui.add_space(theme.spacing_sm);
    boxed(theme.bg_panel(), theme.border_radius_lg).show(ui, |ui| {
        ui.set_max_width(560.0);
        ui.label(RichText::new(t("theme_page.lines.sample_panel")).size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_sm);
        ui.separator();
        ui.add_space(theme.spacing_sm);
        boxed(theme.bg_card(), theme.border_radius).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t("theme_page.lines.sample_card")).size(theme.font_size_body).color(theme.text_secondary()));
            ui.add_space(theme.spacing_sm);
            ui.horizontal_wrapped(|ui| {
                Button::primary(t("theme_page.controls.bench_primary")).hint("theme_page.controls.bench_primary_hint").show(ui, theme);
                Button::secondary(t("theme_page.controls.bench_secondary")).hint("theme_page.controls.bench_secondary_hint").show(ui, theme);
                let id = egui::Id::unique("theme_lines_sample");
                let mut words = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| t("theme_page.sample_words").to_string());
                ui.add(egui::TextEdit::singleline(&mut words).touch(ui).desired_width(160.0)).hint("theme_page.sample_hint");
                ui.data_mut(|d| d.insert_temp(id, words));
            });
        });
    });
    ui.add_space(theme.spacing_sm);
}
