//! Settings > Data > "Live data files" (hot reload rung 1, 2026-12-11; docs/design/hot-reload.md,
//! section 2 "The registries live"). Child of settings.rs.
//!
//! The game reads its registry files (items, recipes, plants, skills, creatures, quests, ...) again
//! the moment one is saved (engine/registry_reload.rs). This block says so in the app, so nobody
//! needs the log or a terminal to learn why an edit did or did not take (the GUI-first rule):
//! - how many files and folders the game watches, or that this folder cannot be watched;
//! - what the last reload did: which files it read again, or which did not read and why;
//! - "Reload data files now", for a folder the watcher cannot see and for anyone who wants to be sure.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::{GuiState, HintDisplay};

/// The registries' live reload as Settings > Data shows it (hot reload rung 1, 2026-12-11;
/// engine/registry_reload.rs). Runtime only, never saved.
#[derive(Debug, Clone, Default)]
pub struct DataReloadState {
    /// reuse: a request: "Reload data files now" was pressed; the frame's hot-reload step takes it.
    pub requested: bool,
    /// How many data files and folders the game is watching for a save.
    pub watched: usize,
    /// The data folder's watcher is running, so a save is noticed by itself (false: only the button
    /// and the world opening read an edit).
    pub saves_noticed: bool,
    /// The last reload that read or refused something, or a press that found nothing to read.
    pub last: Option<LastDataReload>,
    /// The messages about files that did not read (gui/unread_files.rs).
    pub(crate) unread: crate::gui::unread_files::Unread,
}

impl DataReloadState {
    /// The last reload was refused for this file, so the game keeps what it had of it, and the block
    /// below says so.
    pub(super) fn refused(&self, rel: &str) -> bool {
        self.last.as_ref().is_some_and(|l| l.problems.iter().any(|(file, _)| file == rel))
    }
}

/// One reload, for Settings > Data's line.
#[derive(Debug, Clone, Default)]
pub struct LastDataReload {
    /// When, in seconds since 1970.
    pub at: u64,
    /// The files that had changed since the game read them.
    pub changed: Vec<String>,
    /// The changed files that are no lists of the game's: read by whatever uses them.
    pub others: Vec<String>,
    /// Each changed file that did not read, and why (empty when it was read).
    pub problems: Vec<(String, String)>,
    /// The data was read again and swapped in.
    pub swapped: bool,
}

/// The block, drawn inside Settings > Data's card, after the data folder's.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    ui.add_space(theme.spacing_lg);
    ui.label(RichText::new(t("data_reload.title")).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    widgets::setting_hint(ui, theme, hint, t("data_reload.desc"));
    let reload = &state.world_dev.data_reload;
    let count = reload.watched;
    if reload.saves_noticed {
        small(ui, theme, &tf("data_reload.watching", &[("count", &count)]), theme.text_secondary());
    } else {
        small(ui, theme, &tf("data_reload.not_watching", &[("count", &count)]), theme.warning());
    }
    if let Some(last) = &reload.last {
        let when = crate::gui::pages::chat::format_full_timestamp(last.at.saturating_mul(1000));
        match last.problems.split_first() {
            Some(((file, why), more)) => {
                small(ui, theme, &tf("data_reload.last_refused", &[("when", &when), ("file", file), ("why", why)]), theme.danger());
                for (file, why) in more {
                    small(ui, theme, &tf("data_reload.also_refused", &[("file", file), ("why", why)]), theme.danger());
                }
            }
            None if last.swapped => {
                small(ui, theme, &tf("data_reload.last_swapped", &[("when", &when), ("files", &last.changed.join(t("common.list_separator")))]), theme.success());
            }
            None if last.others.is_empty() => small(ui, theme, &tf("data_reload.last_unchanged", &[("when", &when)]), theme.text_muted()),
            None => {}
        }
        if !last.others.is_empty() {
            small(ui, theme, &tf("data_reload.last_others", &[("when", &when), ("files", &last.others.join(t("common.list_separator")))]), theme.text_secondary());
        }
    }
    ui.add_space(theme.spacing_xs);
    if widgets::Button::secondary(t("data_reload.button")).hint("data_reload.button_hint").show(ui, theme) {
        state.world_dev.data_reload.requested = true;
    }
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).size(theme.font_size_small).color(color));
}
