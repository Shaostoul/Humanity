//! The Theme page's Icons: every icon of the app, by name, with a search (the operator, 2026-12-22: "All
//! icons should be seen here"). They are the files of `data/gui/icons/`, one drawing each for the desktop
//! app and the website (widgets/icons/pictures.rs), so a file added there is here at once. One chosen
//! shows at the sizes the app draws it, with its file. How they are drawn, all of them or one alone, is
//! icon_rows.rs.

use egui::{Align2, CornerRadius, FontId, Sense, Stroke, StrokeKind, Vec2};
use humanity_core::i18n::{t, tf};

use super::icon_rows;
use super::rows::Look;
use crate::gui::theme::Theme;
use crate::gui::widgets::icons::pictures;
use crate::gui::widgets::{search_bar, touch, Button, Hint};
use crate::gui::{GuiState, ToastKind};

/// The sizes a chosen icon shows at, in points: a line of text's, a button's, a corner's, and larger.
const SIZES: [f32; 7] = [14.0, 18.0, 24.0, 32.0, 48.0, 64.0, 96.0];

/// One icon's tile: wide enough for the longest name, high enough for the icon and its name.
const TILE: Vec2 = Vec2::new(112.0, 88.0);

/// Draw the part. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let look = Look::of(theme);
    let names = pictures::names();
    look.note(ui, t("theme_page.icons.intro"));
    ui.add_space(theme.spacing_sm);
    let mut changed = false;
    if let Some(name) = state.prefs.theme_page.icon.clone().filter(|n| pictures::has(n)) {
        changed |= chosen(ui, theme, state, &look, &name);
    }
    changed |= icon_rows::draw(ui, theme, state);
    search_bar::search_bar(ui, theme, &mut state.prefs.theme_page.search, t("theme_page.icons.search"), &mut Vec::new());
    ui.add_space(theme.spacing_sm);

    let wanted = state.prefs.theme_page.search.trim().to_lowercase();
    let shown: Vec<&String> = names.iter().filter(|n| wanted.split_whitespace().all(|w| n.contains(w))).collect();
    look.note(ui, &tf("theme_page.icons.count", &[("shown", &shown.len()), ("all", &names.len())]));
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(theme.spacing_sm);
        for name in shown {
            let on = state.prefs.theme_page.icon.as_ref() == Some(name);
            if tile(ui, theme, name, on) {
                state.prefs.theme_page.icon = if on { None } else { Some(name.clone()) };
            }
        }
    });
    changed
}

/// One icon with its name under it; true when it was pressed.
fn tile(ui: &mut egui::Ui, theme: &Theme, name: &str, on: bool) -> bool {
    let size = TILE.max(touch::min(ui));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    let response = response.hint("theme_page.icons.tile_hint");
    if ui.is_rect_visible(rect) {
        let edge = if on { Stroke::new(2.0_f32, theme.accent()) } else { Stroke::new(1.0_f32, theme.border()) };
        let round = CornerRadius::same(theme.border_radius as u8);
        ui.painter().rect(rect, round, theme.bg_card(), edge, StrokeKind::Inside);
        if response.hovered() {
            ui.painter().rect(rect, round, theme.hover_fill(), theme.hover_stroke(), StrokeKind::Inside);
        }
        let icon = egui::Rect::from_center_size(rect.center_top() + Vec2::new(0.0, 34.0), Vec2::splat(36.0));
        pictures::paint_as(ui.painter(), icon, theme.text_primary(), name, on);
        let words = ui.painter().layout_no_wrap(name.to_string(), FontId::proportional(theme.font_size_small), theme.text_secondary());
        let at = Align2::CENTER_BOTTOM.anchor_size(rect.center_bottom() - Vec2::new(0.0, 7.0), words.size());
        ui.painter().galley(at.min, words, theme.text_secondary());
    }
    crate::gui::widgets::focus_ring(ui, theme, &response);
    response.clicked()
}

/// The chosen icon: its name, each size, its file, and whether it has a look of its own. True when that
/// was changed.
fn chosen(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState, look: &Look, name: &str) -> bool {
    let file = pictures::file(name);
    let own = theme.icons_own.contains_key(name);
    let mut change = false;
    look.card(ui, name, "", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = theme.spacing_lg;
            // Cells of one height, each icon standing on the line its size is written under. (A layout from
            // the bottom up in each took the row's whole height over again: a staircase, 2026-12-23.)
            let line = theme.font_size_small * 1.6;
            for size in SIZES {
                let (cell, _) = ui.allocate_exact_size(Vec2::new(size.max(24.0), SIZES[SIZES.len() - 1] + line), Sense::hover());
                let foot = cell.center_bottom() - Vec2::new(0.0, line);
                pictures::paint(ui.painter(), egui::Rect::from_center_size(foot - Vec2::new(0.0, size * 0.5), Vec2::splat(size)), theme.text_primary(), name);
                ui.painter().text(cell.center_bottom(), Align2::CENTER_BOTTOM, format!("{size:.0}"), FontId::proportional(theme.font_size_small), theme.text_muted());
            }
        });
        ui.add_space(theme.spacing_sm);
        look.note(ui, &tf("theme_page.icons.file", &[("file", &file.display())]));
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            let (words, hint) = if own { ("theme_page.icons.look.own_drop", "theme_page.icons.look.own_drop_hint") } else { ("theme_page.icons.look.own_give", "theme_page.icons.look.own_give_hint") };
            change = Button::secondary(t(words)).hint(hint).show(ui, theme);
            if Button::secondary(t("theme_page.icons.open_folder")).hint("theme_page.icons.open_folder_hint").show(ui, theme) {
                crate::gui::pages::settings::open_in_file_manager(&file);
            }
            if Button::secondary(t("theme_page.icons.copy_name")).hint("theme_page.icons.copy_name_hint").show(ui, theme) {
                ui.ctx().copy_text(name.to_string());
                state.toast(t("theme_page.icons.copied"), ToastKind::Info, ui.input(|i| i.time));
            }
        });
    });
    if change {
        if own {
            theme.icons_own.remove(name);
        } else {
            theme.icons_own.insert(name.to_string(), theme.icons.clone());
        }
    }
    change
}
