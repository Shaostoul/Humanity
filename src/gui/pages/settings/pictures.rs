//! Settings > Graphics > Image, PICTURES (2026-12-24, engine/pictures.rs): the folder the screenshot key, photo mode and
//! the Testing page save to, and whether the key leaves the game's interface out.

use std::path::PathBuf;

use egui::RichText;
use humanity_core::i18n::{t, tf};
use humanity_core::input::bindings::GameAction;

use super::graphics::graphics_hint;
use crate::gui::theme::Theme;
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, Button};
use crate::gui::GuiState;

/// Where the folder chooser is kept while it is open.
const PICKER_SLOT: &str = "picture_folder_picker";

/// The folder pictures go to while the person chose none, inside their Pictures folder.
const FOLDER: &str = "HumanityOS";

/// The person's own Pictures folder, or the game's data folder where there is none.
fn usual() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from);
    let theirs = home.map(|h| h.join("Pictures")).filter(|p| p.is_dir());
    theirs.or_else(humanity_core::storage::writable_data_dir).unwrap_or_else(|| PathBuf::from(".")).join(FOLDER)
}

/// Where pictures go: the folder chosen (`picture_folder` in the settings), or the usual one while it is empty.
pub(crate) fn folder(chosen: &str) -> PathBuf {
    if chosen.trim().is_empty() { usual() } else { PathBuf::from(chosen.trim()) }
}

pub(super) fn draw_pictures(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let small = |text: String| RichText::new(text).size(theme.font_size_small).color(theme.text_muted());
    let folder = folder(&state.prefs.settings.picture_folder);
    ui.label(RichText::new(t("pictures.title")).color(theme.text_secondary()).strong());
    ui.label(small(tf("pictures.key", &[("key", &state.prefs.keybinds.key_words(GameAction::Screenshot))])));
    if state.prefs.keybinds.is(GameAction::Screenshot, "F12") {
        ui.label(small(t("pictures.steam").to_string()));
    }
    ui.label(small(tf("pictures.folder", &[("path", &folder.display())])));
    ui.horizontal_wrapped(|ui| {
        if Button::secondary(t("pictures.choose")).hint("pictures.choose_hint").show(ui, theme) {
            let start = folder.ancestors().find(|p| p.is_dir()).map(std::path::Path::to_path_buf);
            let picker = FilePickerState::new_dir_picker(start).with_pick_verb(t("pictures.pick_verb"));
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(PICKER_SLOT), picker));
        }
        // The folder is made when the first picture is.
        if Button::secondary(t("pictures.show")).hint("pictures.show_hint").disabled(!folder.is_dir()).show(ui, theme) {
            widgets::file_caution::show_in_folder(&folder);
        }
        if !state.prefs.settings.picture_folder.is_empty() && Button::secondary(t("pictures.usual")).hint("pictures.usual_hint").show(ui, theme) {
            state.prefs.settings.picture_folder.clear();
            state.prefs.settings_dirty = true;
        }
    });
    widgets::with_hint(ui, "pictures.clean_hint", |ui| {
        state.prefs.settings_dirty |= widgets::toggle(ui, theme, t("pictures.clean"), &mut state.prefs.settings.picture_without_interface);
    });
    graphics_hint(ui, theme, hint, "pictures");
    draw_picker(ui.ctx(), theme, state);
}

fn draw_picker(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let slot = egui::Id::unique(PICKER_SLOT);
    let Some(mut picker) = ctx.data_mut(|d| d.get_temp::<FilePickerState>(slot)) else { return };
    match file_picker_modal(ctx, theme, &mut picker, t("pictures.picker_title")) {
        FilePickerResult::Open => {
            ctx.data_mut(|d| d.insert_temp(slot, picker));
        }
        FilePickerResult::Cancelled => ctx.data_mut(|d| d.remove::<FilePickerState>(slot)),
        FilePickerResult::Picked(paths) => {
            ctx.data_mut(|d| d.remove::<FilePickerState>(slot));
            if let Some(folder) = paths.first() {
                state.prefs.settings.picture_folder = folder.display().to_string();
                state.prefs.settings_dirty = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_go_where_the_person_chose_and_to_their_pictures_folder_until_then() {
        assert_eq!(folder("  D:/shots "), PathBuf::from("D:/shots"));
        assert!(folder("").ends_with(FOLDER) && folder(" ").ends_with(FOLDER));
    }
}
