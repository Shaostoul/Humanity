//! The Roadmap as a plain list, for whoever prefers one, for a screen reader, and for a window the path has no
//! room in: the newest three update cards with Every update, which opens the Devlog; how much is done; a
//! filter by status; the Right now queue; each theme with its progress (folded or open); Recently shipped.
//! An item is its name and its plain line; pressing it opens the whole text.

use std::collections::BTreeSet;

use egui::{CornerRadius, Frame, RichText, Sense, Stroke};
use humanity_core::i18n::{t, tf};

use super::{status_colour, status_word, words, Item, Roadmap, STATUSES};
use crate::gui::pages::devlog;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, update_card, Hint};
use crate::gui::GuiState;

/// Whether an item shows under the filter.
pub fn passes(filter: &str, item: &Item) -> bool {
    filter == "all" || item.status == filter
}

/// `room`: the path has room here too, so the list offers it.
pub(super) fn page(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, map: Option<&Roadmap>, room: bool) {
    let server = state.servers.server_url.clone();
    devlog::pump_list(ui.ctx(), &mut state.governance.roadmap.updates, &server, 3);
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the page going (widgets/fling.rs)
    widgets::single_column::scroll(ui, theme, "roadmap_page", reduce, |ui| body(ui, theme, state, map, room));
}

fn body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, map: Option<&Roadmap>, room: bool) {
    widgets::section_header(ui, theme, t("roadmap.title"));
    widgets::cards::prose(ui, theme, t("roadmap.intro"), theme.text_secondary());
    if room && widgets::Button::secondary(t("roadmap.as_path")).hint("roadmap.as_path_hint").show(ui, theme) {
        state.prefs.settings.roadmap_list = false;
        state.prefs.settings_dirty = true;
    }
    ui.add_space(theme.spacing_md);

    let Some(map) = map else {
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
                    item_row(ui, theme, &mut state.governance.roadmap.read, item, Some(i + 1));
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
                    item_row(ui, theme, &mut state.governance.roadmap.read, item, None);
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

/// One item: its icon, its name and its status, its plain line under them, and the whole text once the row
/// is pressed. `nth` is its number in the Right now queue.
fn item_row(ui: &mut egui::Ui, theme: &Theme, read: &mut BTreeSet<String>, item: &Item, nth: Option<usize>) {
    let open = read.contains(&item.id);
    let name = words(&item.id, "name");
    let row = ui
        .vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                let (fold, _) = ui.allocate_exact_size(egui::Vec2::splat(theme.font_size_small), Sense::hover());
                let paint = if open { widgets::icons::paint_triangle_down } else { widgets::icons::paint_triangle_right };
                paint(ui.painter(), fold.shrink(2.0), theme.text_muted());
                let (icon, _) = ui.allocate_exact_size(egui::Vec2::splat(theme.font_size_body * 1.2), Sense::hover());
                if let Some(i) = widgets::icons::named(&item.icon) {
                    i.paint(ui.painter(), icon, status_colour(theme, &item.status));
                }
                if let Some(n) = nth {
                    ui.label(RichText::new(format!("{n}")).size(theme.font_size_body).strong().color(theme.accent()));
                }
                ui.label(RichText::new(name).size(theme.font_size_body).strong().color(theme.text_primary()));
                status_pill(ui, theme, &status_word(&item.status), status_colour(theme, &item.status));
            });
            ui.label(RichText::new(words(&item.id, "line")).size(theme.font_size_body).color(theme.text_secondary()));
        })
        .response;
    // A widget of its own over the words, as the theme's header: their selectable text took the press.
    let press = ui
        .interact(row.rect, ui.scope_id().with(("roadmap_item", &item.id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .hint("roadmap.item_hint");
    press.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    widgets::focus_ring(ui, theme, &press);
    if press.clicked() && !read.remove(&item.id) {
        read.insert(item.id.clone());
    }
    if open {
        ui.label(RichText::new(&item.text).size(theme.font_size_small).color(theme.text_primary()));
        if let Some(v) = item.version.as_deref().filter(|v| !v.is_empty()) {
            ui.label(RichText::new(v).size(theme.font_size_small).monospace().color(theme.text_muted()));
        }
    }
    ui.add_space(theme.spacing_sm);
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

fn status_pill(ui: &mut egui::Ui, theme: &Theme, words: &str, colour: egui::Color32) {
    Frame::NONE
        .fill(theme.bg_card().lerp_to_gamma(colour, 0.18))
        .corner_radius(CornerRadius::same(theme.badge_radius.round().clamp(0.0, 255.0) as u8))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small * 0.9).strong().color(colour)).extend());
        });
}
