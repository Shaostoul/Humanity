//! Settings > Controls: the keys (2026-12-08; the grid itself since 2026-08-12).
//!
//! Every key the game reads is listed here by its group, each action's words and hint from
//! data/i18n/en.json (`controls.action.<id>`), its keys from the live keymap: data/keybinds.toml's
//! defaults with the person's own keybinds.toml over them. A change here writes ONLY that file of
//! theirs (`GuiState.prefs.keybinds_dirty`, written by the frame's tail through
//! `config::keybinds_file::save_if_changed`); config.json holds no key.
//!
//! Operator, 2026-12-08: "Can we not make all bindings rebindable in a human readable format
//! editable with a text editor like notepad++?" So the page says, in plain words, that the same
//! keys are in a text file anyone can change by hand, and opens it in the system's text editor; a
//! file that did not read is shown here with the line to fix. The keys the operating system keeps
//! (the Windows key, Alt+F4, ...) are listed with why, so nobody looks for them in the grid.

use egui::{CornerRadius, RichText, Vec2};

use crate::config::keybinds_file;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, ButtonSize, Hint};
use crate::gui::{GuiState, ToastKind};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_core::input::key_names;

/// The keys part of the Controls page: how a key is changed, the capture's status, the move-or-keep
/// question, the problems of a key file that did not read, the actions by group, each group behind one
/// line (2027-01-01: they stood in one list of a hundred), and Reset all.
pub(crate) fn draw_keys(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    let back = state.prefs.keybinds.key_words(GameAction::MenuBack);
    widgets::card_titled(ui, theme, hint, t("controls.keybinds_title"), &tf("controls.keybinds_hint", &[("back", &back)]), |ui| {
        problems(ui, theme, state);
        status_and_conflict(ui, theme, state);
        if widgets::Button::ghost(t("controls.reset_all")).hint("controls.reset_all_hint").show(ui, theme) {
            state.prefs.keybinds.reset_all();
            state.prefs.keybind_capture = None;
            state.prefs.keybind_conflict = None;
            state.prefs.keybind_status.clear();
            state.prefs.keybinds_dirty = true;
        }
    });
    let groups: Vec<String> = state.prefs.keybinds.defaults().groups().into_iter().map(str::to_string).collect();
    let mut open = std::mem::take(&mut state.prefs.settings.folds);
    for group in groups {
        let actions: Vec<GameAction> = state.prefs.keybinds.defaults().in_group(&group).collect();
        // What is in it: its first few actions, by name.
        let some: Vec<&str> = actions.iter().take(4).map(|a| a.label()).collect();
        let says = if actions.len() > some.len() { tf("controls.group_says", &[("some", &some.join(t("common.list_separator")))]) } else { some.join(t("common.list_separator")) };
        widgets::fold::show(ui, theme, &mut open, widgets::fold::id_of(&format!("keys_{group}")), t_dyn(&format!("controls.group.{group}")), &says, |ui| {
            for action in actions {
                key_row(ui, theme, state, action);
            }
        });
    }
    state.prefs.settings.folds.append(&mut open);
}

/// One action: what it is called, with what it does over it, and its keys, at the same places in every group. A phone held
/// upright has no room for that (the settings rows' rule): there the keys stand under the name. Measured 2026-12-09: a
/// grid of four columns laid the Settings scroll out 657 points wide on a 412-point phone (gui::phone_path_tests).
fn key_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, action: GameAction) {
    /// The width of a key and of what may stand after them, in points.
    const KEY: f32 = 120.0;
    const AFTER: f32 = 110.0;
    let name = |ui: &mut egui::Ui| ui.add(egui::Label::new(RichText::new(action.label()).color(theme.text_secondary())).wrap()).hint_dyn(&action.hint_key()).rect;
    let place;
    if widgets::settings_row_stacks(ui, theme) {
        place = name(ui);
        ui.horizontal_wrapped(|ui| {
            key_cell(ui, theme, state, action, false);
            key_cell(ui, theme, state, action, true);
            more_and_reset(ui, theme, state, action);
        });
    } else {
        let high = ui.spacing().interact_size.y;
        let names = (ui.available_width() - 2.0 * KEY - AFTER).clamp(120.0, 260.0);
        let cell = |ui: &mut egui::Ui, wide: f32, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.allocate_ui_with_layout(Vec2::new(wide, high), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(wide);
                ui.set_max_width(wide);
                add(ui);
            });
        };
        place = ui
            .horizontal(|ui| {
                cell(ui, names, &mut |ui| {
                    name(ui);
                });
                cell(ui, KEY, &mut |ui| key_cell(ui, theme, state, action, false));
                cell(ui, KEY, &mut |ui| key_cell(ui, theme, state, action, true));
                more_and_reset(ui, theme, state, action);
            })
            .response
            .rect;
    }
    widgets::named_rows::note(ui, action.label(), place);
}

/// After an action's two key slots: that it has more keys than the page shows (they are in the
/// person's key file), and Reset when its keys are not the defaults.
fn more_and_reset(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, action: GameAction) {
    let more = state.prefs.keybinds.keys(action).len().saturating_sub(2);
    if more > 0 {
        let n = more.to_string();
        ui.label(RichText::new(tf("controls.more_keys", &[("n", &n)])).color(theme.text_muted()).size(theme.font_size_small));
    }
    if !state.prefs.keybinds.is_default(action) && widgets::Button::secondary(t("controls.reset")).size(ButtonSize::Small).hint("controls.reset_hint").show(ui, theme) {
        state.prefs.keybinds.reset(action);
        state.prefs.keybind_capture = None;
        state.prefs.keybinds_dirty = true;
    }
}

/// One key slot as a button: its key, or "Press a key..." while it waits for one. A click arms the
/// capture (engine/keybind_capture.rs takes the next key press); a click on the armed cell disarms.
pub(crate) fn key_cell(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, action: GameAction, secondary: bool) {
    let capturing = state.prefs.keybind_capture == Some((action, secondary));
    let (p, s) = state.prefs.keybinds.pair(action);
    let raw = if secondary { s } else { p };
    let text = if capturing { t("controls.press_a_key").to_string() } else { pretty_key_name(raw) };
    let (fill, color) = if capturing {
        (theme.accent(), theme.text_on_accent())
    } else if raw.is_empty() {
        (theme.bg_tertiary(), theme.text_muted())
    } else {
        (theme.bg_tertiary(), theme.text_primary())
    };
    let resp = ui
        .add(egui::Button::new(RichText::new(text).color(color).size(theme.font_size_small).strong()).fill(fill).corner_radius(CornerRadius::same(3)))
        .hint("controls.key_cell_hint");
    // Only a real POINTER click toggles the cell. egui also reports clicked() when Space/Enter
    // activates the focused button, but while capturing those keystrokes are capture INPUT (the raw
    // handler binds them), not a toggle request; without this gate, binding Space would instantly
    // re-arm the cell it just closed.
    if resp.clicked() && ui.input(|i| i.pointer.any_click()) {
        if capturing {
            state.prefs.keybind_capture = None;
        } else {
            state.prefs.keybind_capture = Some((action, secondary));
            state.prefs.keybind_capture_modifier = None;
            state.prefs.keybind_conflict = None;
            state.prefs.keybind_status.clear();
        }
    }
    if capturing {
        // Keep egui focus off the armed cell so the captured key can never double as a button
        // activation.
        resp.surrender_focus();
    }
}

/// The last capture's one line (a key the system keeps, and why), and the question when the key
/// pressed belongs to another action: move it here, or keep the keys as they are.
pub(crate) fn status_and_conflict(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !state.prefs.keybind_status.is_empty() {
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(state.prefs.keybind_status.clone()).size(theme.font_size_small).color(theme.warning()));
    }
    let Some((action, secondary, key, holder)) = state.prefs.keybind_conflict.clone() else { return };
    ui.add_space(theme.spacing_xs);
    egui::Frame::NONE
        .fill(theme.bg_tertiary())
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Vec2::new(10.0, 8.0))
        .show(ui, |ui| {
            let key_words = pretty_key_name(&key);
            ui.label(RichText::new(tf("controls.conflict", &[("key", &key_words), ("holder", &holder.label())])).color(theme.text_primary()));
            ui.add_space(theme.spacing_xs);
            ui.horizontal_wrapped(|ui| {
                let move_label = tf("controls.move_to", &[("action", &action.label())]);
                if widgets::Button::primary(&move_label).size(ButtonSize::Small).hint("controls.move_to_hint").show(ui, theme) {
                    state.prefs.keybinds.force_bind(action, secondary, &key);
                    state.prefs.keybind_conflict = None;
                    state.prefs.keybinds_dirty = true;
                }
                if widgets::Button::secondary(t("common.cancel")).size(ButtonSize::Small).hint("controls.keep_hint").show(ui, theme) {
                    state.prefs.keybind_conflict = None;
                }
            });
        });
}

/// A key file that did not read: which file, that the keys stayed as they were, and each line to
/// fix in words (`humanity_core::input::keymap_file`). For the person's own file it says too what the
/// game uses meanwhile and that a change here keeps the file in a copy before writing it (BUG-479),
/// and, once a copy was kept, where it is. Nothing when both files read.
fn problems(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let person_file = t("controls.person_file");
    for (file, lines) in &state.prefs.keybind_file_problems {
        let kept = if file == person_file { "controls.problem_kept_person" } else { "controls.problem_kept" };
        ui.add_space(theme.spacing_xs);
        egui::Frame::NONE
            .fill(theme.warning_bg())
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Vec2::new(10.0, 8.0))
            .show(ui, |ui| {
                ui.label(RichText::new(tf("controls.problem_title", &[("file", file)])).color(theme.warning()).strong());
                ui.add(egui::Label::new(RichText::new(t(kept)).color(theme.text_primary()).size(theme.font_size_small)).wrap());
                for line in lines {
                    ui.label(RichText::new(line).color(theme.text_primary()).size(theme.font_size_small));
                }
            });
    }
    if let Some(copy) = &state.prefs.keybind_file_kept {
        ui.add_space(theme.spacing_xs);
        let words = tf("controls.kept_copy", &[("path", &copy.display().to_string())]);
        egui::Frame::NONE
            .fill(theme.bg_card())
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Vec2::new(10.0, 8.0))
            .show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(words).color(theme.text_primary()).size(theme.font_size_small)).wrap());
            });
    }
}

/// The card about the key files: that the keys are plain text anyone may change by hand, where
/// the two files are, and buttons that open them in a text editor or show the folder. On a phone,
/// which has no text editor to open them in (the seam review, 2026-12-09: the buttons did nothing
/// useful there), the card says so instead, with no buttons and no paths.
pub(crate) fn draw_file_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if humanity_core::platform::device::phone() {
        widgets::card_titled(ui, theme, state.prefs.settings.hint_display, t("controls.file_title"), "", |ui| {
            ui.add(egui::Label::new(RichText::new(t("controls.phone_no_editor")).color(theme.text_primary())).wrap());
        });
        return;
    }
    let hint = state.prefs.settings.hint_display;
    let person = keybinds_file::person_path();
    let defaults = keybinds_file::defaults_path(&humanity_core::storage::data_dir());
    widgets::card_titled(ui, theme, hint, t("controls.file_title"), t("controls.file_intro"), |ui| {
        let person_words = person.display().to_string();
        let defaults_words = defaults.display().to_string();
        ui.label(RichText::new(tf("controls.file_path", &[("path", &person_words)])).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(RichText::new(tf("controls.file_defaults_path", &[("path", &defaults_words)])).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_xs);
        let mut outcome: Option<Result<(), String>> = None;
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("controls.open_file")).hint("controls.open_file_hint").show(ui, theme) {
                outcome = Some(keybinds_file::open_person_file(&state.prefs.keybinds));
            }
            if widgets::Button::secondary(t("controls.show_folder")).hint("controls.show_folder_hint").show(ui, theme) {
                if let Some(dir) = person.parent() {
                    let _ = std::fs::create_dir_all(dir);
                    super::settings::open_in_file_manager(dir);
                }
            }
            if widgets::Button::secondary(t("controls.open_defaults")).hint("controls.open_defaults_hint").show(ui, theme) {
                outcome = Some(keybinds_file::open_defaults_file(&humanity_core::storage::data_dir()));
            }
        });
        if let Some(Err(e)) = outcome {
            state.shell.pending_toasts.push((e, ToastKind::Error));
        }
    });
}

/// The keys the operating system keeps, each with why, grouped by reason (the two Windows keys are
/// one line). No action can have them; the files refuse them in words too.
pub(crate) fn draw_reserved_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    super::settings::folded(ui, theme, state, "reserved_keys", t("controls.reserved_title"), t("controls.reserved_intro"), |ui, _| {
        let mut rows: Vec<(&'static str, Vec<String>)> = Vec::new();
        for (written, why) in key_names::OS_RESERVED {
            let words = pretty_key_name(written);
            match rows.iter_mut().find(|(w, _)| w == why) {
                Some((_, keys)) => keys.push(words),
                None => rows.push((why, vec![words])),
            }
        }
        // One line per reason: the keys, then why (a grid of framed cells drew the rows out of step).
        for (why, keys) in rows {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(keys.join(t("common.list_separator"))).color(theme.text_primary()).size(theme.font_size_small).strong());
                ui.label(RichText::new(t_dyn(why)).color(theme.text_secondary()).size(theme.font_size_small));
            });
        }
    });
}

/// Settings > Sound's push key: the same capture as the Controls grid (it is the keymap's
/// push_to_talk), with the same move-or-keep question when the key is taken.
pub(crate) fn push_key_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    let action = GameAction::PushToTalk;
    widgets::settings_row(ui, theme, action.label(), |ui| key_cell(ui, theme, state, action, false));
    widgets::setting_hint(ui, theme, hint, t_dyn(&action.hint_key()));
    status_and_conflict(ui, theme, state);
    // Caps Lock also switches capitals at every push: a fact about that key, said when it is the one.
    if state.prefs.keybinds.keys(action).first().is_some_and(|k| k == "CapsLock") {
        widgets::body_hint(ui, theme, t("controls.caps_lock_note"));
    }
}

#[cfg(test)]
#[path = "settings_controls_tests.rs"]
mod tests;
