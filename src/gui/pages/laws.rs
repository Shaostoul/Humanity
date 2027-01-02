//! Laws page (v0.496): the rules that apply where you live, in folders inside folders:
//! Earth, the countries in it, their states, down to a town. It opens on Earth until a place is chosen,
//! then on that place. Apart from them, under its own heading, stands the HumanityOS base set (our
//! framework, distilled from the Humanity Accord), which is no law. Data-driven from `data/laws/laws.json` via `gui::laws`.
//! See docs/design/laws.md.

use egui::{Frame, Margin, RichText, CornerRadius, Stroke};

use humanity_core::i18n::{t, t_marked, tf};
use crate::gui::laws::{Jurisdiction, Nest, Rule};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint, TouchField as _};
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

fn heading(ui: &mut egui::Ui, theme: &Theme, words: &str) {
    ui.label(RichText::new(words).strong().color(theme.text_primary()));
}

fn small(ui: &mut egui::Ui, theme: &Theme, words: &str, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(words).color(color).size(theme.font_size_small)).wrap());
}

/// Which folders stand open before anybody opens or closes one.
struct OpenLevels {
    /// The levels down to the person's place, or Earth.
    path: Vec<String>,
    /// The one of them whose rules are laid out at once ([`crate::gui::laws::Laws::nearest_with_laws`]).
    nearest: String,
    /// A category or a search: what it found is laid out.
    filtering: bool,
    /// A place is chosen: other places then stay closed, whatever was found in them.
    chosen: bool,
}

/// One place: its sentence, its folders of rules, then the places inside it, each the same again.
fn level<'a>(ui: &mut egui::Ui, theme: &Theme, nest: &Nest<'a>, open: &OpenLevels, j: &'a Jurisdiction) {
    let count = nest.count(&j.id);
    if open.filtering && count == 0 {
        return;
    }
    let title = tf("laws.place_count", &[("name", &j.name), ("level", &j.level), ("count", &count)]);
    let is_open = open.path.contains(&j.id) || (open.filtering && !open.chosen);
    widgets::with_hint(ui, "laws.level_hint", |ui| {
        widgets::collapsible_section(ui, &title, is_open, |ui| {
            if !j.about.is_empty() {
                small(ui, theme, &j.about, theme.text_secondary());
            }
            let folders = nest.folders(j);
            if folders.is_empty() && !open.filtering {
                small(ui, theme, t("laws.level_empty"), theme.text_muted());
            }
            for f in &folders {
                let title = tf("laws.folder_count", &[("name", &f.name), ("count", &f.rules.len())]);
                widgets::with_hint(ui, "laws.folder_hint", |ui| {
                    widgets::collapsible_section(ui, &title, open.filtering || open.nearest == j.id, |ui| {
                        if !f.about.is_empty() {
                            small(ui, theme, f.about, theme.text_secondary());
                        }
                        for r in &f.rules {
                            rule_row(ui, theme, r, false);
                        }
                    });
                });
            }
            for inner in nest.inside(&j.id).iter().copied() {
                level(ui, theme, nest, open, inner);
            }
        });
    });
}

/// One compact row for a rule, for reading many at a glance: BASE or REAL, the category where no folder
/// has said it, the title, then the start of the summary on what is left of the line. It opens in place
/// into the whole summary, its source, when it was checked and its tags.
fn rule_row(ui: &mut egui::Ui, theme: &Theme, r: &Rule, with_category: bool) {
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
            if with_category && !r.category.is_empty() {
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
            let _line = ui.add(
                egui::Label::new(
                    RichText::new(preview)
                        .color(theme.text_secondary())
                        .size(theme.font_size_small),
                )
                .truncate(),
            );
            // The start of the summary, cut in every language where the line ends: the row opens to all of
            // it (`every_law_opens_to_its_whole_summary_in_spanish`), so the fit test lets it be cut. The
            // line of a rule nobody has checked opens to no summary and is not marked.
            #[cfg(test)]
            if !r.is_gated() {
                crate::gui::translation_fit_tests::preview(&_line);
            }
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
}

/// The warning, in one line that always stands there; the whole of it, the data file's own words, behind a press.
fn warning(ui: &mut egui::Ui, theme: &Theme, whole: &str) {
    widgets::alert(ui, theme, widgets::AlertKind::Warning, t("laws.warning"));
    if !whole.is_empty() {
        let name = RichText::new(t("laws.warning_more")).size(theme.font_size_small).color(theme.text_secondary());
        egui::CollapsingHeader::new(name).id_salt("laws_warning").show(ui, |ui| small(ui, theme, whole, theme.text_secondary())).header_response.hint("laws.warning_more_hint");
    }
}

/// Where the person lives, asked first and large (2027-01-01, docs/design/page-walk-2027-01.md: it stood under sixteen filters,
/// and it is what decides everything below it). Once answered it is one quiet line: the place, and what it lies in.
/// Chosen here or on How-to and kept for both; until then the page says so and opens on Earth.
fn where_you_live(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, laws: &crate::gui::laws::Laws) {
    let chosen = !laws.chosen(&state.prefs.settings.place).is_empty();
    widgets::card(ui, theme, |ui| {
        let mut ask = |ui: &mut egui::Ui| {
            if !chosen {
                ui.label(RichText::new(t("laws.where")).size(theme.font_size_title).color(theme.text_primary()));
                ui.add_space(theme.spacing_xs);
            }
            if widgets::place_picker::show(ui, theme, laws, &mut state.prefs.settings.place) {
                state.prefs.settings_dirty = true;
            }
            ui.add_space(theme.spacing_xs);
            let line = match laws.chosen(&state.prefs.settings.place) {
                "" => t("laws.place_none").to_string(),
                place => laws.location_breadcrumb(place),
            };
            small(ui, theme, &line, theme.text_secondary());
        };
        if chosen || ui.available_width() < 560.0 {
            return ask(ui);
        }
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(208.0, 117.0), egui::Sense::hover());
            let round = CornerRadius::same(theme.border_radius as u8);
            widgets::lively::drawing(ui.ctx(), "shelf_where_you_are").paint(ui.painter(), theme, rect, round, 1.0);
            ui.add_space(theme.spacing_md);
            ui.vertical(ask);
        });
    });
}

/// The search, and the filters behind one button: three kinds and every category of the data file. Choosing one closes them
/// again; the button names what is on, and Show all takes it off.
fn find(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, laws: &crate::gui::laws::Laws) {
    const KINDS: [(&str, &str); 3] = [("laws.kind_all", "laws.kind_all_hint"), ("laws.kind_base", "laws.kind_base_hint"), ("laws.kind_real", "laws.kind_real_hint")];
    let g = &mut state.governance;
    // A category chosen in another language is no longer one of the list's.
    if !laws.categories.contains(&g.laws_category) {
        g.laws_category.clear();
    }
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::TextEdit::singleline(&mut g.laws_search).hint_text(t("laws.search_placeholder")).desired_width(280.0).touch(ui)).hint("laws.search_hint");
        let kind = (g.laws_filter_tab > 0).then(|| t(KINDS[g.laws_filter_tab.min(2)].0));
        let on: Vec<&str> = kind.into_iter().chain((!g.laws_category.is_empty()).then_some(g.laws_category.as_str())).collect();
        let label = if on.is_empty() { t("laws.filter").to_string() } else { tf("laws.filter_on", &[("what", &on.join(t("common.list_separator")))]) };
        let none = on.is_empty();
        if widgets::Button::secondary(&label).hint("laws.filter_hint").show(ui, theme) {
            g.laws_filters_open = !g.laws_filters_open;
        }
        if !none && widgets::Button::ghost(t("laws.show_all")).hint("laws.show_all_hint").show(ui, theme) {
            (g.laws_filter_tab, g.laws_filters_open) = (0, false);
            g.laws_category.clear();
        }
    });
    if !g.laws_filters_open {
        return;
    }
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        for (i, (label, hint)) in KINDS.into_iter().enumerate() {
            if widgets::Button::tab(t(label), i == g.laws_filter_tab).hint(hint).show(ui, theme) {
                (g.laws_filter_tab, g.laws_filters_open) = (i, false);
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::tab(t("laws.all_categories"), g.laws_category.is_empty()).hint("laws.all_categories_hint").show(ui, theme) {
            g.laws_category.clear();
            g.laws_filters_open = false;
        }
        for cat in &laws.categories {
            let active = g.laws_category == *cat;
            if widgets::Button::tab(cat, active).hint("laws.category_hint").show(ui, theme) {
                g.laws_category = if active { String::new() } else { cat.clone() };
                g.laws_filters_open = false;
            }
        }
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

                warning(ui, theme, &laws.disclaimer);
                ui.add_space(theme.spacing_sm);
                where_you_live(ui, theme, state, laws);
                let place = laws.chosen(&state.prefs.settings.place).to_string();
                ui.add_space(theme.spacing_sm);
                find(ui, theme, state, laws);
                ui.add_space(theme.spacing_sm);

                // What the category and the search let through. The kinds are two parts of the page, each
                // under its own heading, so our own base set is never read as one of the laws.
                let q = state.governance.laws_search.trim().to_lowercase();
                let category = state.governance.laws_category.clone();
                let keep = |r: &Rule| {
                    (category.is_empty() || r.category == category)
                        && (q.is_empty() || format!("{} {} {} {}", r.title, r.summary, r.category, r.tags.join(" ")).to_lowercase().contains(&q))
                };
                let filtering = !q.is_empty() || !category.is_empty();
                let nest = laws.nest(keep);
                let real: usize = nest.top().iter().map(|j| nest.count(&j.id)).sum();
                let mut shown = 0usize;
                if state.governance.laws_filter_tab != 1 && (real > 0 || !filtering) {
                    shown += real;
                    heading(ui, theme, t("laws.real_title"));
                    let open = OpenLevels { path: laws.open_levels(&place), nearest: laws.nearest_with_laws(&place), filtering, chosen: !place.is_empty() };
                    // A new choice of place, or a filter put on or taken off, opens its own folders afresh.
                    ui.push_id((place.as_str(), filtering), |ui| {
                        for j in nest.top().iter().copied() {
                            level(ui, theme, &nest, &open, j);
                        }
                    });
                    if !filtering {
                        small(ui, theme, t("laws.more_places"), theme.text_muted());
                    }
                    ui.add_space(theme.spacing_md);
                }
                let base: Vec<&Rule> = laws.rules.iter().filter(|r| r.is_base() && keep(r)).collect();
                if state.governance.laws_filter_tab != 2 && !base.is_empty() {
                    shown += base.len();
                    widgets::card(ui, theme, |ui| {
                        heading(ui, theme, t("laws.base_title"));
                        small(ui, theme, t("laws.base_about"), theme.text_secondary());
                        for r in base {
                            rule_row(ui, theme, r, true);
                        }
                    });
                }
                if shown == 0 {
                    ui.add_space(theme.spacing_md);
                    ui.label(
                        RichText::new(t("laws.no_match"))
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

    fn place(shapes: &[egui::epaint::ClippedShape], text: &str) -> Option<egui::Rect> {
        crate::gui::screen_surface::find_text_in_shapes(shapes, text).map(|f| f.rect)
    }

    fn folder(laws: &crate::gui::laws::Laws, id: &str) -> String {
        let j = laws.jurisdictions.iter().find(|j| j.id == id).unwrap();
        tf("laws.place_count", &[("name", &j.name), ("level", &j.level), ("count", &laws.nest(|_| true).count(id))])
    }

    /// NOBODY IS TOLD THEY LIVE WHERE THEY DO NOT (BUG-869), and nobody is left without a rule to read:
    /// until a place is chosen the page says so and opens on Earth, its three folders laid out, the
    /// countries closed below them (operator, 2026-12-25: "I guess we should default to Earth laws?"). It
    /// opened on Silverdale's laws for every reader in the world, the last place in the file. The place
    /// chosen then opens every level down to it.
    #[test]
    fn it_opens_on_earth_and_no_place_is_anyones_until_they_choose_it() {
        let laws = crate::gui::laws::install();
        let has = |shapes: &[egui::epaint::ClippedShape], text: &str| place(shapes, text).is_some();
        let first = |id: &str| laws.rules.iter().find(|r| r.jurisdiction == id).unwrap().title.clone();
        let mut state = GuiState::default();
        let shapes = drawn(&mut state);
        assert!(has(&shapes, t("laws.place_none")), "it says no place is chosen");
        for r in laws.rules.iter().filter(|r| r.jurisdiction == "earth") {
            assert!(has(&shapes, &r.title), "Earth's own: {}", r.title);
        }
        assert!(has(&shapes, &folder(laws, "usa")), "the next level down is there to open");
        for id in ["usa", "wa", "kitsap"] {
            assert!(!has(&shapes, &first(id)), "{id} is nobody's yet: {}", first(id));
        }
        // Chosen, and a place that has left the file, which is no place.
        for (chosen, shows) in [("silverdale", true), ("atlantis", false)] {
            state.prefs.settings.place = chosen.into();
            let shapes = drawn(&mut state);
            for id in ["wa", "kitsap", "silverdale"] {
                assert_eq!(has(&shapes, &folder(laws, id)), shows, "{chosen}: {id}");
            }
            assert_eq!(has(&shapes, &first("kitsap")), shows, "{chosen}: the nearest place with laws is laid out");
            assert_eq!(has(&shapes, t("laws.level_empty")), shows, "{chosen}: a town without a law of its own says so");
            assert_eq!(has(&shapes, t("laws.place_none")), !shows, "{chosen}");
        }
    }

    /// EVERY LAW CAN BE READ WHOLE IN EVERY LANGUAGE (2026-12-28): a row's one line may be cut, in Spanish
    /// sooner than in English, because pressing the row's arrow shows the summary whole. Each law of the
    /// file, its row opened, in Spanish: all of its summary under the row, not shortened, inside the window.
    #[test]
    fn every_law_opens_to_its_whole_summary_in_spanish() {
        assert!(humanity_core::i18n::set_language("es"));
        let laws = crate::gui::laws::install();
        let slavery = laws.rules.iter().find(|r| r.id == "earth-slavery").expect("the law on slavery");
        assert!(slavery.summary.contains("país"), "in Spanish: {}", slavery.summary);
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut unread = Vec::new();
        for r in laws.rules.iter().filter(|r| !r.is_gated()) {
            let mut shapes = Vec::new();
            for _ in 0..2 {
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960.0, 2_000.0))), ..Default::default() };
                shapes = ctx.run_pass(input, |ctx| {
                    egui::Area::new(egui::Id::unique(("one law", &r.id))).fixed_pos(egui::pos2(20.0, 20.0)).show(ctx, |ui| {
                        ui.set_width(800.0);
                        let id = ui.make_persistent_id(("law", r.id.as_str()));
                        let mut row = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
                        row.set_open(true);
                        row.store(ui.ctx());
                        rule_row(ui, &theme, r, false);
                    });
                }).shapes;
            }
            // The row's own line stands first; what counts is the text under it.
            let whole = shapes.iter().any(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let all = t.visual_bounding_rect();
                    t.galley.text() == r.summary && !t.galley.elided && all.top() > 36.0 && c.clip_rect.expand(1.0).contains_rect(all)
                }
                _ => false,
            });
            if !whole {
                unread.push(r.title.clone());
            }
        }
        humanity_core::i18n::set_language("en");
        assert!(unread.is_empty(), "opened, and still not whole: {unread:?}");
    }

    /// WHERE WE ARE AND WHERE WE WANT TO GO ARE NEVER ONE LIST: real laws under their heading, Earth's
    /// sentence before its first folder and the folders in the file's order; our own base set below, under
    /// a heading that says it is no law. Each tab shows its one part.
    #[test]
    fn the_base_set_stands_apart_from_real_laws() {
        let laws = crate::gui::laws::install();
        let earth = laws.jurisdictions.iter().find(|j| j.id == "earth").unwrap();
        let mut state = GuiState::default();
        let base = &laws.rules.iter().find(|r| r.is_base()).unwrap().title;
        let shapes = drawn(&mut state);
        let mut order = vec![t("laws.real_title").to_string(), folder(laws, "earth"), earth.about.chars().take(40).collect()];
        order.extend(earth.folders.iter().map(|f| f.name.clone()));
        order.extend([folder(laws, "usa"), t("laws.base_title").to_string(), base.clone()]);
        let tops: Vec<f32> = order.iter().map(|words| place(&shapes, words).unwrap_or_else(|| panic!("not on the page: {words}")).top()).collect();
        assert!(tops.windows(2).all(|w| w[0] < w[1]), "top to bottom: {order:?} {tops:?}");
        for (tab, real, ours) in [(1, false, true), (2, true, false)] {
            state.governance.laws_filter_tab = tab;
            let shapes = drawn(&mut state);
            assert_eq!((place(&shapes, &folder(laws, "earth")).is_some(), place(&shapes, base).is_some()), (real, ours), "tab {tab}");
        }
    }

    /// WHERE THEY LIVE IS ASKED FIRST (2027-01-01), over the search and every rule, the warning stands over it in one line, and no
    /// filter is in the way until Filter is pressed. The button names the filter that is on. Once a place is chosen the
    /// question is gone. Seen red 2027-01-01 with the rows of filters drawn whether open or not: "no category yet".
    #[test]
    fn where_they_live_is_asked_first_and_the_filters_wait() {
        let laws = crate::gui::laws::install();
        let mut state = GuiState::default();
        let shapes = drawn(&mut state);
        let top = |words: &str| place(&shapes, words).unwrap_or_else(|| panic!("not on the page: {words}")).top();
        assert!(top(&t("laws.warning").chars().take(30).collect::<String>()) < top(t("laws.where")), "the warning");
        assert!(top(t("laws.where")) < top(t("laws.filter")) && top(t("laws.filter")) < top(t("laws.real_title")), "then the question, then the rest");
        assert!(place(&shapes, t("laws.all_categories")).is_none(), "no category yet");
        state.governance.laws_filters_open = true;
        assert!(place(&drawn(&mut state), t("laws.all_categories")).is_some(), "one press away");
        (state.governance.laws_filters_open, state.governance.laws_category) = (false, laws.categories[0].clone());
        state.prefs.settings.place = "kitsap".into();
        let shapes = drawn(&mut state);
        assert!(place(&shapes, &tf("laws.filter_on", &[("what", &laws.categories[0])])).is_some(), "the button names it");
        assert!(place(&shapes, t("laws.show_all")).is_some() && place(&shapes, t("laws.where")).is_none(), "the way back, and no question once it is answered");
    }

    /// A search lays out what it found, wherever it is, and leaves out every folder it found nothing in.
    #[test]
    fn a_search_opens_the_folders_it_found_something_in() {
        let laws = crate::gui::laws::install();
        let mut state = GuiState::default();
        let rule = laws.rules.iter().find(|r| r.jurisdiction == "kitsap").unwrap();
        state.governance.laws_search = rule.title.clone();
        let shapes = drawn(&mut state);
        assert!(place(&shapes, &rule.summary.chars().take(30).collect::<String>()).is_some(), "{} is laid out, four folders down", rule.title);
        let earth = laws.jurisdictions.iter().find(|j| j.id == "earth").unwrap();
        assert!(place(&shapes, &earth.folders[0].name).is_none(), "a folder without it is gone");
        state.governance.laws_search = "no law says this".into();
        assert!(place(&drawn(&mut state), t("laws.no_match")).is_some());
    }
}
