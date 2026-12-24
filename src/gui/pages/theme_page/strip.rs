//! The strip that stays at the top of the Theme page: a sample of each everyday control, which changes as
//! a slider moves in any part, and the page's three ways to keep or drop a change: Save theme, Undo (back
//! to the last saved look) and Back to the start (the look the app comes with).
//!
//! Back to the start is always drawn in that shipped look, so a theme with its words and its buttons one
//! colour can still be put right (docs/design/theme-page.md, section 3).

use egui::{RichText, Sense, Vec2};
use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, icons::pictures, touch, with_hint, Button, Hint, TouchField};
use crate::gui::{GuiState, ToastKind};

/// What the samples hold, kept while the app runs and nowhere else.
#[derive(Clone)]
struct Sample {
    on: bool,
    amount: f32,
    words: String,
}

/// Draw the strip; the samples only where there is room for them. True when the whole theme was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState, room: bool) -> bool {
    if room {
        samples(ui, theme);
        ui.add_space(theme.spacing_sm);
    }
    // WCAG's least contrast for words of this size, on the two things words are written on most.
    let hard = [theme.text_primary(), theme.text_secondary()]
        .iter()
        .any(|ink| [theme.bg_panel(), theme.bg_card()].iter().any(|on| Theme::contrast(*ink, *on) < 4.5));
    if hard {
        ui.add(egui::Label::new(RichText::new(t("theme_page.hard_to_read")).size(theme.font_size_body).color(Theme::as_shipped().warning())).wrap());
    }
    if super::icon_rows::hard_to_see(theme) {
        ui.add(egui::Label::new(RichText::new(t("theme_page.icons.look.hard_to_see")).size(theme.font_size_body).color(Theme::as_shipped().warning())).wrap());
    }
    let now = ui.input(|i| i.time);
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        if Button::primary(t("theme_page.save")).hint("theme_page.save_hint").show(ui, theme) {
            if theme.save() {
                state.prefs.theme_page.unsaved = false;
                state.toast(t("theme_page.saved"), ToastKind::Success, now);
            } else {
                state.toast(t("theme_page.not_saved"), ToastKind::Error, now);
            }
        }
        if Button::secondary(t("theme_page.undo")).hint("theme_page.undo_hint").show(ui, theme) {
            theme.take_part(&crate::gui::theme::load_theme(), None);
            state.prefs.theme_page.unsaved = false;
            changed = true;
        }
        if Button::secondary(t("theme_page.start")).hint("theme_page.start_hint").as_shipped().show(ui, theme) {
            theme.take_part(Theme::as_shipped(), None);
            state.prefs.theme_page.unsaved = true;
            changed = true;
        }
        if state.prefs.theme_page.unsaved {
            ui.label(RichText::new(t("theme_page.unsaved")).size(theme.font_size_small).color(theme.text_secondary()));
        }
    });
    changed
}

/// One of each everyday control. None of them does anything.
fn samples(ui: &mut egui::Ui, theme: &Theme) {
    let id = egui::Id::unique("theme_page_sample");
    let mut held = ui
        .data(|d| d.get_temp::<Sample>(id))
        .unwrap_or_else(|| Sample { on: true, amount: 0.6, words: t("theme_page.sample_words").to_string() });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = theme.spacing_md;
        for name in ["home", "settings", "chat"] {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(theme.icon_size.clamp(20.0, 40.0)), Sense::hover());
            pictures::paint(ui.painter(), rect, theme.text_primary(), name);
        }
        Button::primary(t("theme_page.controls.bench_primary")).hint("theme_page.controls.bench_primary_hint").show(ui, theme);
        Button::secondary(t("theme_page.controls.bench_secondary")).hint("theme_page.controls.bench_secondary_hint").show(ui, theme);
        Button::danger(t("theme_page.controls.bench_danger")).hint("theme_page.controls.bench_danger_hint").show(ui, theme);
        // The box alone: with its words it took the settings' name column, a gap in the middle of the strip.
        widgets::hint::with_name(ui, t("theme_page.controls.bench_sample_toggle"), |ui| {
            with_hint(ui, "theme_page.controls.bench_sample_toggle_hint", |ui| widgets::custom_checkbox(ui, theme, &mut held.on));
        });
        ui.allocate_ui(Vec2::new(160.0, touch::min(ui).y.max(theme.input_height)), |ui| {
            with_hint(ui, "theme_page.sample_hint", |ui| widgets::custom_slider(ui, theme, &mut held.amount, 0.0..=1.0));
        });
        ui.add(egui::TextEdit::singleline(&mut held.words).touch(ui).desired_width(160.0)).hint("theme_page.sample_hint");
        ui.label(RichText::new(t("theme_page.sample_quiet")).size(theme.font_size_body).color(theme.text_muted()));
    });
    ui.data_mut(|d| d.insert_temp(id, held));
}
