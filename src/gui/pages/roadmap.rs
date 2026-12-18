//! The Roadmap (built on the desktop 2026-12-17; docs/design/navigation.md section 8, "Roadmap
//! (When), on the desktop"): where HumanityOS is going, by theme, from `data/roadmap.json`, the file
//! the website's /roadmap renders (generated from docs/ROADMAP.md by scripts/roadmap-to-json.js, the
//! same list the maintainers build from). At its top the newest three update cards with Every
//! update, which opens the Devlog; then how much is done, a filter by status, the Right now queue,
//! each theme with its progress (folded or open), and Recently shipped.
//!
//! The website's twin is web/pages/roadmap.html with roadmap-app.js: the same file, the same words by
//! key (`roadmap.*`), the same order; `tests/page_parity_lint.rs` holds both to the file.
//!
//! The file is read again whenever it changes on disk (its modified time is the version it is kept
//! under), so a regenerated roadmap shows without a restart; with the reuse switch off it is read
//! every frame.

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::{CornerRadius, Frame, RichText, ScrollArea, Sense, Stroke};

use crate::gui::pages::devlog::{self, DevlogState};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, update_card, Hint};
use crate::gui::kept_json::KeptJson;
use crate::gui::GuiState;
use humanity_core::i18n::{t, t_dyn, tf};

/// One line of the roadmap: its status, the words, and the version it shipped in (if any).
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Item {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub version: Option<String>,
}

/// A theme: its title, what it is for, its items and how many are done.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct RoadmapTheme {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub done: usize,
    #[serde(default)]
    pub total: usize,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Summary {
    #[serde(default)]
    pub done: usize,
    #[serde(default)]
    pub total: usize,
}

/// `data/roadmap.json`, as the website reads it.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Roadmap {
    #[serde(default)]
    pub now: Vec<Item>,
    #[serde(default)]
    pub themes: Vec<RoadmapTheme>,
    #[serde(default)]
    pub recent: Vec<Item>,
    #[serde(default)]
    pub summary: Summary,
}

/// The statuses an item may have, in the filter's order after All (roadmap-app.js `FILTERS`).
pub const STATUSES: [&str; 5] = ["building", "next", "planned", "future", "done"];

/// The Roadmap page's own state.
pub struct RoadmapState {
    /// The status shown, or "all".
    pub filter: String,
    /// The themes folded away, by their place in the file.
    pub folded: BTreeSet<usize>,
    /// The newest three update cards at the top.
    pub updates: DevlogState,
}

impl Default for RoadmapState {
    fn default() -> Self {
        RoadmapState { filter: "all".into(), folded: BTreeSet::new(), updates: DevlogState::default() }
    }
}

/// The roadmap, read from `data/roadmap.json` again whenever the file's modified time changes; None
/// when it cannot be read (the page says so, as the website does).
pub fn roadmap() -> Option<Arc<Roadmap>> {
    // reuse: site: the parsed roadmap, kept while the file's modified time matches
    // (`reuse::keeps`, in gui/kept_json.rs); with the switch off the file is read again every time.
    static ROADMAP: KeptJson<Roadmap> = KeptJson::new("roadmap.json");
    ROADMAP.get()
}

/// Whether an item shows under the filter.
pub fn passes(filter: &str, item: &Item) -> bool {
    filter == "all" || item.status == filter
}

/// A status's colour: done green, building amber, next the accent, planned blue, future muted (the
/// website's `.status-badge.*`).
fn status_colour(theme: &Theme, status: &str) -> egui::Color32 {
    match status {
        "done" => theme.success(),
        "building" => theme.warning(),
        "next" => theme.accent(),
        "planned" => theme.info(),
        _ => theme.text_muted(),
    }
}

/// A status's word, by key (`roadmap.status_<status>`); an unknown status shows as itself.
fn status_word(status: &str) -> String {
    let s = if status.is_empty() { "planned" } else { status };
    if STATUSES.contains(&s) {
        t_dyn(&format!("roadmap.status_{s}")).to_string()
    } else {
        s.to_string()
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let server = state.servers.server_url.clone();
    devlog::pump_list(ctx, &mut state.governance.roadmap.updates, &server, 3);
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the page going (widgets/fling.rs)
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            widgets::fling::vertical(ui, "roadmap_page", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| body(ui, theme, state));
        })
    });
}

fn body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::section_header(ui, theme, t("roadmap.title"));
    widgets::cards::prose(ui, theme, t("roadmap.intro"), theme.text_secondary());
    ui.add_space(theme.spacing_md);

    let Some(map) = roadmap() else {
        ui.label(RichText::new(t("roadmap.unavailable")).size(theme.font_size_body).italics().color(theme.text_muted()));
        return;
    };

    // How much is done, over every themed item.
    ui.horizontal(|ui| {
        ui.label(RichText::new(tf("roadmap.done_count", &[("n", &map.summary.done)])).size(theme.font_size_small).color(theme.text_secondary()));
        let share = if map.summary.total > 0 { map.summary.done as f32 / map.summary.total as f32 } else { 0.0 };
        ui.scope(|ui| {
            ui.set_width((ui.available_width() - 120.0).clamp(80.0, 480.0));
            widgets::progress_bar(ui, theme, share, None);
        });
        ui.label(RichText::new(tf("roadmap.total_count", &[("n", &map.summary.total)])).size(theme.font_size_small).color(theme.text_secondary()));
    });
    ui.add_space(theme.spacing_md);

    latest_updates(ui, theme, state);

    // The filter: All, then each status.
    ui.horizontal_wrapped(|ui| {
        let filter = state.governance.roadmap.filter.clone();
        if widgets::Button::tab(t("roadmap.filter_all"), filter == "all").hint("roadmap.filter_all_hint").show(ui, theme) { // i18n-exempt: "all" is the filter's id, not words
            state.governance.roadmap.filter = "all".into(); // i18n-exempt: the filter's id, not words
        }
        for s in STATUSES {
            let words = status_word(s);
            let hint: &'static str = match s {
                "building" => "roadmap.filter_building_hint",
                "next" => "roadmap.filter_next_hint",
                "planned" => "roadmap.filter_planned_hint",
                "future" => "roadmap.filter_future_hint",
                _ => "roadmap.filter_done_hint",
            };
            if widgets::Button::tab(&words, filter == s).hint(hint).show(ui, theme) {
                state.governance.roadmap.filter = s.to_string();
            }
        }
    });
    ui.add_space(theme.spacing_md);
    let filter = state.governance.roadmap.filter.clone();

    // Right now: what is being worked on next, numbered (shown whatever the filter, as on the website).
    if !map.now.is_empty() {
        Frame::NONE
            .fill(theme.bg_card())
            .stroke(Stroke::new(1.0_f32, theme.accent().gamma_multiply(0.5)))
            .corner_radius(CornerRadius::same(theme.border_radius_lg.round().clamp(0.0, 255.0) as u8))
            .inner_margin(theme.card_padding)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(t("roadmap.now_title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
                    ui.label(RichText::new(t("roadmap.now_sub")).size(theme.font_size_small).color(theme.text_muted()));
                });
                ui.add_space(theme.spacing_sm);
                for (i, item) in map.now.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        ui.label(RichText::new(format!("{}", i + 1)).size(theme.font_size_small).strong().color(theme.accent()));
                        status_badge(ui, theme, &item.status);
                        // .wrap(): a label in a row does not wrap by itself (it ran off a phone).
                        ui.add(egui::Label::new(RichText::new(&item.text).size(theme.font_size_small).color(theme.text_primary())).wrap());
                    });
                    ui.add_space(theme.spacing_xs);
                }
            });
        ui.add_space(theme.spacing_lg);
    }

    // Each theme: its header folds it; its progress; its items under the filter.
    for (i, th) in map.themes.iter().enumerate() {
        let folded = state.governance.roadmap.folded.contains(&i);
        let pct = if th.total > 0 { ((th.done as f32 / th.total as f32) * 100.0).round() as usize } else { 0 };
        widgets::card(ui, theme, |ui| {
            ui.set_min_width(ui.available_width());
            let row = ui
                .horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::Vec2::splat(theme.font_size_body), Sense::hover());
                    let paint = if folded { widgets::icons::paint_triangle_right } else { widgets::icons::paint_triangle_down };
                    paint(ui.painter(), r.shrink(3.0), theme.text_muted());
                    ui.label(RichText::new(&th.title).size(theme.font_size_heading).strong().color(theme.text_primary()));
                    status_pill(ui, theme, &format!("{pct}%"), theme.accent());
                })
                .response;
            // The press is a widget of its own, made after the row's words so it lies over them: the
            // row's own response given a click (`Response::interact`) keeps its place UNDER the title,
            // whose selectable text took the press (the first draft's header never folded).
            let header = ui
                .interact(row.rect, ui.scope_id().with(("roadmap_theme", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .hint("roadmap.theme_fold_hint");
            // Named for a screen reader: the theme's title (a click area made by hand has none).
            header.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &th.title));
            if header.clicked() {
                let f = &mut state.governance.roadmap.folded;
                if !f.remove(&i) {
                    f.insert(i);
                }
            }
            if !th.description.is_empty() {
                ui.label(RichText::new(&th.description).size(theme.font_size_small).color(theme.text_muted()));
            }
            ui.horizontal(|ui| {
                ui.scope(|ui| {
                    ui.set_width((ui.available_width() - 80.0).max(60.0));
                    let share = if th.total > 0 { th.done as f32 / th.total as f32 } else { 0.0 };
                    widgets::progress_bar(ui, theme, share, None);
                });
                ui.label(RichText::new(tf("roadmap.theme_count", &[("done", &th.done), ("total", &th.total)])).size(theme.font_size_small).color(theme.text_muted()));
            });
            if !folded {
                ui.add_space(theme.spacing_xs);
                let shown: Vec<&Item> = th.items.iter().filter(|it| passes(&filter, it)).collect();
                if shown.is_empty() {
                    ui.label(RichText::new(t("roadmap.filter_empty")).size(theme.font_size_small).italics().color(theme.text_muted()));
                }
                for item in shown {
                    ui.horizontal_top(|ui| {
                        status_badge(ui, theme, &item.status);
                        // A column beside the badge, so its words wrap there (a row's own labels do
                        // not wrap, and ran off a phone): the item, then its version under it.
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&item.text).size(theme.font_size_small).color(theme.text_primary()));
                            if let Some(v) = item.version.as_deref().filter(|v| !v.is_empty()) {
                                ui.label(RichText::new(v).size(theme.font_size_small * 0.9).monospace().color(theme.text_muted()));
                            }
                        });
                    });
                }
            }
        });
        ui.add_space(theme.spacing_md);
    }

    // Recently shipped: the version first, then what it brought (under All and Done only).
    if !map.recent.is_empty() && (filter == "all" || filter == "done") {
        widgets::card(ui, theme, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(t("roadmap.recent_title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
            ui.add_space(theme.spacing_xs);
            for item in &map.recent {
                ui.horizontal_top(|ui| {
                    if let Some(v) = item.version.as_deref().filter(|v| !v.is_empty()) {
                        ui.add_sized([theme.font_size_small * 6.0, theme.font_size_small * 1.4], egui::Label::new(RichText::new(v).size(theme.font_size_small).strong().monospace().color(theme.accent())));
                    }
                    ui.add(egui::Label::new(RichText::new(&item.text).size(theme.font_size_small).color(theme.text_secondary())).wrap());
                });
            }
        });
    }
    ui.add_space(theme.spacing_lg);
}

/// What changed lately: the newest three update cards, and Every update, which opens the Devlog.
fn latest_updates(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let u = &state.governance.roadmap.updates;
    if u.cards.is_empty() && u.asking.is_none() {
        // Nothing to show (the server is away or has no releases): the roadmap below still is.
        if widgets::Button::secondary(t("roadmap.every_update")).hint("roadmap.every_update_hint").show(ui, theme) {
            state.go(crate::gui::GuiPage::Devlog, crate::gui::How::From);
        }
        ui.add_space(theme.spacing_md);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("front_door.updates_title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
        if widgets::Button::ghost(t("roadmap.every_update")).hint("roadmap.every_update_hint").show(ui, theme) {
            state.go(crate::gui::GuiPage::Devlog, crate::gui::How::From);
        }
    });
    ui.add_space(theme.spacing_xs);
    let (min_w, gap) = devlog::card_sizes();
    let cards: Vec<update_card::Update> = state.governance.roadmap.updates.cards.iter().take(3).cloned().collect();
    update_card::grid(ui, theme, "roadmap_updates", &cards, min_w, gap);
    ui.add_space(theme.spacing_md);
}

/// An item's status as a small pill: the word in the status's colour on a faint wash of it.
fn status_badge(ui: &mut egui::Ui, theme: &Theme, status: &str) {
    status_pill(ui, theme, &status_word(status), status_colour(theme, status));
}

fn status_pill(ui: &mut egui::Ui, theme: &Theme, words: &str, colour: egui::Color32) {
    Frame::NONE
        .fill(theme.bg_card().lerp_to_gamma(colour, 0.18))
        .corner_radius(CornerRadius::same(theme.badge_radius.round().clamp(0.0, 255.0) as u8))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small * 0.9).strong().color(colour)).extend());
        });
}

#[cfg(test)]
#[path = "roadmap_tests.rs"]
mod tests;
