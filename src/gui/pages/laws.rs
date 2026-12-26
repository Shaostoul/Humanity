//! Laws page (v0.496): the rules that apply where you live, nested from Humanity
//! down to your town. Two kinds: the HumanityOS base set (our framework,
//! distilled from the Humanity Accord) and real laws (plain-language summaries
//! with a source). Data-driven from `data/laws/laws.json` via `gui::laws`.
//! See docs/design/laws.md.

use egui::{Frame, Margin, RichText, CornerRadius, Stroke};

use humanity_core::i18n::{t, t_marked, tf};
use crate::gui::laws::Rule;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

/// How far a rule has been checked, in the person's language: the words of
/// `Rule::provenance_line`, by key, so the website's twin shares them.
fn provenance(r: &Rule) -> String {
    match &r.verified {
        Some(v) if v.human_reviewed => tf("laws.checked_reviewed", &[("date", &v.on)]),
        Some(v) => tf("laws.checked_not_reviewed", &[("date", &v.on)]),
        None => t("laws.never_checked").to_string(),
    }
}

/// A small bordered chip (BASE / REAL kind badge). Outline + colored text so it
/// reads as a real chip (operator ask, 2026-07-01) without any literal colors.
fn kind_chip(ui: &mut egui::Ui, theme: &Theme, label: &str, color: egui::Color32) {
    Frame::NONE
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(6, 1))
        .stroke(Stroke::new(1.0_f32, color))
        .show(ui, |ui| {
            ui.label(RichText::new(label).strong().color(color).size(theme.font_size_small));
        });
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let laws = crate::gui::laws::install();
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(widgets::page_frame(theme))
        .show(root, |ui| {
            widgets::single_column::scroll(ui, theme, "laws_page", state.prefs.settings.reduce_motion, |ui| {
                widgets::section_header(ui, theme, t("laws.title"));
                widgets::glossary_words(ui, theme, t_marked("laws.intro"), theme.font_size_small, theme.text_muted());
                ui.add_space(theme.spacing_sm);

                if !laws.disclaimer.is_empty() {
                    widgets::card(ui, theme, |ui| {
                        ui.label(
                            RichText::new(&laws.disclaimer)
                                .color(theme.text_muted())
                                .size(theme.font_size_small),
                        );
                    });
                }

                // Your place, chosen here or on How-to and kept for both; the breadcrumb shows the nest.
                // Until it is chosen the page says so and shows the rules everyone shares.
                widgets::card(ui, theme, |ui| {
                    if widgets::place_picker::show(ui, theme, laws, &mut state.prefs.settings.place) {
                        state.prefs.settings_dirty = true;
                    }
                    ui.add_space(theme.spacing_xs);
                    let line = match laws.chosen(&state.prefs.settings.place) {
                        "" => t("laws.place_none").to_string(),
                        place => laws.location_breadcrumb(place),
                    };
                    ui.label(RichText::new(line).color(theme.text_secondary()).size(theme.font_size_small));
                });
                let place = laws.chosen(&state.prefs.settings.place).to_string();

                ui.add_space(theme.spacing_sm);
                // The kind tabs: what widgets::tab_bar draws, with each tab's own hint.
                let kinds: [(&'static str, &'static str); 3] = [
                    ("laws.kind_all", "laws.kind_all_hint"),
                    ("laws.kind_base", "laws.kind_base_hint"),
                    ("laws.kind_real", "laws.kind_real_hint"),
                ];
                ui.horizontal(|ui| {
                    for (i, &(label, hint)) in kinds.iter().enumerate() {
                        let active = i == state.governance.laws_filter_tab;
                        if widgets::Button::tab(t(label), active).hint(hint).show(ui, theme) && !active {
                            state.governance.laws_filter_tab = i;
                        }
                    }
                });
                // Category chips from the data file's own `categories` list
                // (loaded since v0.496 but never surfaced until 2026-07-01).
                // Click to filter to one category; click again to clear.
                // A category chosen in another language is no longer one of the list's.
                if !laws.categories.contains(&state.governance.laws_category) {
                    state.governance.laws_category.clear();
                }
                if !laws.categories.is_empty() {
                    ui.add_space(theme.spacing_xs);
                    ui.horizontal_wrapped(|ui| {
                        if widgets::Button::tab(t("laws.all_categories"), state.governance.laws_category.is_empty())
                            .hint("laws.all_categories_hint")
                            .show(ui, theme)
                        {
                            state.governance.laws_category.clear();
                        }
                        for cat in &laws.categories {
                            let active = state.governance.laws_category == *cat;
                            if widgets::Button::tab(cat, active).hint("laws.category_hint").show(ui, theme) {
                                state.governance.laws_category = if active { String::new() } else { cat.clone() };
                            }
                        }
                    });
                }
                ui.add_space(theme.spacing_xs);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t("laws.search"))
                            .color(theme.text_secondary())
                            .size(theme.font_size_small),
                    );
                    ui.text_edit_singleline(&mut state.governance.laws_search).hint("laws.search_hint");
                });
                ui.add_space(theme.spacing_sm);

                // Applicable rules, broadest (Humanity) first down to local,
                // grouped under each jurisdiction.
                let rules = laws.applicable_rules(if place.is_empty() { laws.everyone() } else { &place });
                let q = state.governance.laws_search.trim().to_lowercase();
                let mut last_jur = String::new();
                let mut shown = 0usize;
                for r in rules {
                    if state.governance.laws_filter_tab == 1 && !r.is_base() {
                        continue;
                    }
                    if state.governance.laws_filter_tab == 2 && r.is_base() {
                        continue;
                    }
                    if !state.governance.laws_category.is_empty() && r.category != state.governance.laws_category {
                        continue;
                    }
                    if !q.is_empty() {
                        let hay = format!(
                            "{} {} {} {}",
                            r.title,
                            r.summary,
                            r.category,
                            r.tags.join(" ")
                        )
                        .to_lowercase();
                        if !hay.contains(&q) {
                            continue;
                        }
                    }
                    if r.jurisdiction != last_jur {
                        last_jur = r.jurisdiction.clone();
                        ui.add_space(theme.spacing_xs);
                        ui.label(
                            RichText::new(laws.jurisdiction_name(&r.jurisdiction))
                                .strong()
                                .color(theme.text_primary()),
                        );
                    }
                    // One compact row per rule for fast scanning of the bulk:
                    // [BASE/REAL] [category] [title] then the summary fills the
                    // remaining width (one line, ellipsized). Click to expand the
                    // row IN PLACE (no modal) into the full summary + source + tags,
                    // pushing the rows below it down.
                    let (badge, badge_col) = if r.is_base() {
                        (t("laws.badge_base"), theme.accent())
                    } else {
                        (t("laws.badge_real"), theme.success())
                    };
                    widgets::expandable_row(
                        ui,
                        ("law", r.id.as_str()),
                        false,
                        None,
                        |ui| {
                            // All left-aligned natural flow: a small BASE/REAL chip,
                            // the category, the title (bold, never clipped), then the
                            // summary taking whatever's left on the line, ellipsized.
                            // No fixed-width cells -- those clipped long titles and left
                            // gaps before short ones.
                            kind_chip(ui, theme, badge, badge_col);
                            if !r.category.is_empty() {
                                ui.label(
                                    RichText::new(&r.category)
                                        .color(theme.text_muted())
                                        .size(theme.font_size_small),
                                );
                            }
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&r.title).strong().color(theme.text_primary()),
                                )
                                .wrap_mode(egui::TextWrapMode::Extend),
                            );
                            // Gated rules do not leak their summary into the
                            // collapsed preview either, which is the easy half
                            // to forget: the preview is what a person reads
                            // while scrolling, without ever opening the row.
                            let preview = if r.is_gated() {
                                t("laws.gated_preview").to_string()
                            } else {
                                r.summary.clone()
                            };
                            ui.add(
                                egui::Label::new(
                                    RichText::new(preview)
                                        .color(theme.text_secondary())
                                        .size(theme.font_size_small),
                                )
                                .truncate(),
                            );
                        },
                        |ui| {
                            ui.add_space(theme.spacing_xs);
                            if r.is_gated() {
                                ui.label(
                                    // Two keys because the website sets the first
                                    // sentence in bold; the desktop shows them as one.
                                    RichText::new(format!(
                                        "{} {}",
                                        t("laws.gated_lead"),
                                        t("laws.gated_rest")
                                    ))
                                    .color(theme.text_primary()),
                                );
                            } else {
                                ui.label(RichText::new(&r.summary).color(theme.text_secondary()));
                            }
                            if !r.source.is_empty() {
                                ui.add_space(theme.spacing_xs);
                                ui.label(
                                    RichText::new(tf("laws.source", &[("source", &r.source)]))
                                        .color(theme.text_muted())
                                        .size(theme.font_size_small),
                                );
                            }
                            // Provenance on EVERY rule, gated or not, so no row
                            // can be read as checked when it never was.
                            ui.add_space(theme.spacing_xs);
                            ui.label(
                                RichText::new(provenance(r))
                                    .color(theme.text_muted())
                                    .size(theme.font_size_small),
                            );
                            if !r.tags.is_empty() {
                                ui.label(
                                    RichText::new(tf("laws.tags", &[("tags", &r.tags.join(t("common.list_separator")))]))
                                        .color(theme.text_muted())
                                        .size(theme.font_size_small),
                                );
                            }
                            ui.add_space(theme.spacing_xs);
                        },
                    );
                    shown += 1;
                }
                if shown == 0 {
                    ui.add_space(theme.spacing_md);
                    ui.label(
                        // Every law is some place's, so without a place there are none to show.
                        RichText::new(t(if place.is_empty() && state.governance.laws_filter_tab == 2 { "laws.place_first" } else { "laws.no_match" }))
                            .color(theme.text_muted()),
                    );
                }
            });
        }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(state: &mut GuiState) -> Vec<egui::epaint::ClippedShape> {
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..3 {
            // Tall enough that no rule waits below the edge.
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 20_000.0))), ..Default::default() };
            shapes = ctx.run_pass(input, |ctx| draw(ctx, &theme, state)).shapes;
        }
        shapes
    }

    /// NOBODY IS TOLD THEY LIVE WHERE THEY DO NOT (BUG-NEW). Until a place is chosen the page shows the
    /// rules everyone shares and says so; it opened on Silverdale's laws for every reader in the world,
    /// the last place in the file. The place chosen then shows its own and every larger place's.
    #[test]
    fn no_place_is_anyones_until_they_choose_it() {
        let laws = crate::gui::laws::install();
        let has = |shapes: &[egui::epaint::ClippedShape], text: &str| crate::gui::screen_surface::find_text_in_shapes(shapes, text).is_some();
        let mut state = GuiState::default();
        let shapes = drawn(&mut state);
        assert!(has(&shapes, t("laws.place_none")), "it says no place is chosen");
        for j in laws.jurisdictions.iter().filter(|j| laws.rules.iter().any(|r| r.jurisdiction == j.id)) {
            let title = &laws.rules.iter().find(|r| r.jurisdiction == j.id).unwrap().title;
            assert_eq!(has(&shapes, title), j.id == laws.everyone(), "{}: {title}", j.name);
        }
        state.governance.laws_filter_tab = 2;
        assert!(has(&drawn(&mut state), t("laws.place_first")), "Real laws wait for a place");
        state.governance.laws_filter_tab = 0;
        // Chosen, and a place that has left the file, which is no place.
        for (place, shows) in [("silverdale", true), ("atlantis", false)] {
            state.prefs.settings.place = place.into();
            let shapes = drawn(&mut state);
            for id in ["usa", "wa", "kitsap"] {
                let title = &laws.rules.iter().find(|r| r.jurisdiction == id).unwrap().title;
                assert_eq!(has(&shapes, title), shows, "{place}: {title}");
            }
            assert_eq!(has(&shapes, t("laws.place_none")), !shows, "{place}");
        }
    }
}
