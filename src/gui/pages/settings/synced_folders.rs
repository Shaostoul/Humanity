//! Settings > Data > Storage > Synced folders (docs/design/synced-folders.md, rung 1, 2026-12-10):
//! the folders kept the same on all my devices, each with a line saying how it stands; the folders
//! my other devices offer, with a place to put each; and adding one. Child of settings.rs.
//!
//! The rows only read the state and call engine/synced_folders.rs (`add`, `place`, `decline`,
//! `manifest_now`); the typed name and paths wait in egui's temporary memory, one per folder, never
//! in a setting. No web twin: a web page cannot keep a folder on the disk in step while it is closed
//! (the design document says so).

use egui::RichText;
use humanity_core::i18n::{t, t_marked, tf, tn};
use humanity_core::sealed_file::Problem;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiState, HintDisplay};
use crate::net::synced_folders::Folder;

/// Where a typed value waits between frames (`what` names the box, `id` the folder or "new").
fn typed_id(what: &str, id: &str) -> egui::Id {
    egui::Id::unique(("settings_synced_typed", what.to_string(), id.to_string()))
}

/// Where the last failure's words wait, per folder or "new".
fn error_id(id: &str) -> egui::Id {
    egui::Id::unique(("settings_synced_error", id.to_string()))
}

fn small(ui: &mut egui::Ui, theme: &Theme, text: &str, colour: egui::Color32) {
    ui.label(RichText::new(text).color(colour).size(theme.font_size_small));
}

/// A one-line box for a value kept in egui's temporary memory under `id`.
fn text_box(ui: &mut egui::Ui, id: egui::Id, placeholder: &str, hint_key: &'static str) -> String {
    let mut value = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let width = ui.available_width().min(520.0);
    crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut value).desired_width(width).hint_text(placeholder)).hint(hint_key);
    ui.data_mut(|d| d.insert_temp(id, value.clone()));
    value
}

/// The words for a folder path that did not check out (engine/synced_folders.rs `checked_root`).
fn root_problem(reason: &str) -> String {
    match reason {
        "not_absolute" => t("settings.synced.not_absolute").to_string(),
        "not_folder" => t("settings.synced.not_folder").to_string(),
        other => tf("settings.synced.failed", &[("reason", &other)]),
    }
}

/// The last failure for `id`, if any, under its controls.
fn show_error(ui: &mut egui::Ui, theme: &Theme, id: &str) {
    if let Some(line) = ui.data(|d| d.get_temp::<String>(error_id(id))) {
        if !line.is_empty() {
            small(ui, theme, &line, theme.danger());
        }
    }
}

/// A list of names, the first few and how many more.
fn names(list: &[String]) -> String {
    let shown: Vec<&str> = list.iter().take(5).map(String::as_str).collect();
    let more = list.len().saturating_sub(shown.len());
    if more == 0 {
        shown.join(t("common.list_separator"))
    } else {
        format!("{} (+{more})", shown.join(t("common.list_separator")))
    }
}

/// What a placed folder's status line says.
fn status_lines(ui: &mut egui::Ui, theme: &Theme, f: &Folder) {
    let s = &f.status;
    match (&s.error, f.scanned) {
        (Some(reason), _) => small(ui, theme, &tf("settings.synced.error", &[("reason", reason)]), theme.warning()),
        (None, false) => small(ui, theme, t("settings.synced.reading"), theme.text_muted()),
        (None, true) if !f.outbox.is_empty() => small(ui, theme, &tn("settings.synced.waiting", f.outbox.len() as i64, &[]), theme.text_muted()),
        (None, true) => small(ui, theme, t("settings.synced.up_to_date"), theme.success()),
    }
    if !s.too_big.is_empty() {
        small(ui, theme, &tf("settings.synced.too_big", &[("names", &names(&s.too_big))]), theme.warning());
    }
    if !s.clashes.is_empty() {
        small(ui, theme, &tf("settings.synced.clashes", &[("names", &names(&s.clashes))]), theme.warning());
    }
    if !s.unreadable.is_empty() {
        small(ui, theme, &tf("settings.synced.unreadable_inside", &[("names", &names(&s.unreadable))]), theme.warning());
    }
    if !s.not_taken.is_empty() {
        small(ui, theme, &tf("settings.synced.not_taken", &[("names", &names(&s.not_taken))]), theme.warning());
    }
    if s.conflicts > 0 {
        small(ui, theme, &tn("settings.synced.conflicts", s.conflicts as i64, &[]), theme.warning());
    }
    if s.taken_in > 0 {
        small(ui, theme, &tn("settings.synced.taken_in", s.taken_in as i64, &[]), theme.text_muted());
    }
}

/// What a click on these rows asked for (done after drawing, when nothing of the state is borrowed).
enum Asked {
    SendNow(String),
    Stop(String),
    Place(String, String),
    Decline(String),
    Add(String, String),
}

pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    ui.add_space(theme.spacing_lg);
    widgets::section_header(ui, theme, t("settings.synced.title"));
    widgets::setting_hint(ui, theme, hint, t("settings.synced.desc"));
    if !crate::engine::synced_folders::ensure(state) {
        // [[sync]] is a glossary term: drawn with its mark, so it opens its card.
        widgets::glossary_words(ui, theme, t_marked("settings.synced.locked"), theme.font_size_small, theme.text_muted());
        return;
    }
    let Some(synced) = state.tools.synced_folders.state.as_ref() else { return };
    match synced.problem() {
        Some(Problem::KeptAside(path)) => small(ui, theme, &tf("settings.synced.kept_aside", &[("path", &path.display())]), theme.warning()),
        Some(Problem::Unreadable(reason)) => small(ui, theme, &tf("settings.synced.unreadable", &[("reason", reason)]), theme.warning()),
        None => {}
    }

    let mut asked: Option<Asked> = None;
    for f in synced.folders.iter() {
        ui.add_space(theme.spacing_sm);
        if f.placed() {
            ui.label(RichText::new(&f.name).color(theme.text_primary()).strong());
            small(ui, theme, &f.path, theme.text_muted());
            status_lines(ui, theme, f);
            ui.horizontal_wrapped(|ui| {
                if widgets::Button::secondary(t("settings.synced.send_now")).hint("settings.synced.send_now_hint").show(ui, theme) {
                    asked = Some(Asked::SendNow(f.id.clone()));
                }
                if widgets::Button::secondary(t("settings.synced.stop")).hint("settings.synced.stop_hint").show(ui, theme) {
                    asked = Some(Asked::Stop(f.id.clone()));
                }
            });
            continue;
        }
        // Offered by another device, or declined here before: a place to put it.
        let words = if f.declined { tf("settings.synced.declined", &[("name", &f.name)]) } else { tf("settings.synced.offered", &[("name", &f.name)]) };
        small(ui, theme, &words, theme.text_primary());
        let typed = text_box(ui, typed_id("place", &f.id), t("settings.synced.path_placeholder"), "settings.synced.path_hint");
        ui.horizontal_wrapped(|ui| {
            let label = if f.declined { t("settings.synced.place_again") } else { t("settings.synced.place") };
            if widgets::Button::primary(label).hint("settings.synced.place_hint").show(ui, theme) {
                asked = Some(Asked::Place(f.id.clone(), typed.clone()));
            }
            if f.offered() && widgets::Button::secondary(t("settings.synced.decline")).hint("settings.synced.decline_hint").show(ui, theme) {
                asked = Some(Asked::Decline(f.id.clone()));
            }
        });
        show_error(ui, theme, &f.id);
    }

    ui.add_space(theme.spacing_md);
    ui.label(RichText::new(t("settings.synced.add_title")).color(theme.text_primary()).strong());
    small(ui, theme, t("settings.synced.name_label"), theme.text_muted());
    let name = text_box(ui, typed_id("name", "new"), t("settings.synced.name_placeholder"), "settings.synced.name_hint");
    small(ui, theme, t("settings.synced.path_label"), theme.text_muted());
    let path = text_box(ui, typed_id("path", "new"), t("settings.synced.path_placeholder"), "settings.synced.path_hint");
    if widgets::Button::primary(t("settings.synced.add")).hint("settings.synced.add_hint").show(ui, theme) {
        asked = Some(Asked::Add(name, path));
    }
    show_error(ui, theme, "new");

    let set_error = |ui: &mut egui::Ui, id: &str, line: String| {
        ui.data_mut(|d| {
            d.insert_temp(error_id(id), line);
        });
    };
    match asked {
        Some(Asked::SendNow(id)) => state.tools.synced_folders.manifest_now(&id),
        Some(Asked::Stop(id)) => crate::engine::synced_folders::decline(state, &id),
        Some(Asked::Decline(id)) => crate::engine::synced_folders::decline(state, &id),
        Some(Asked::Place(id, typed)) => match crate::engine::synced_folders::checked_root(&typed) {
            Ok(root) => {
                crate::engine::synced_folders::place(state, &id, &root);
                set_error(ui, &id, String::new());
            }
            Err(reason) => set_error(ui, &id, if reason.is_empty() { String::new() } else { root_problem(&reason) }),
        },
        Some(Asked::Add(name, typed)) => match crate::engine::synced_folders::checked_root(&typed) {
            Ok(root) => {
                // No name typed: the folder's own name.
                let name = if name.trim().is_empty() {
                    std::path::Path::new(&root).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                } else {
                    name
                };
                crate::engine::synced_folders::add(state, &name, &root);
                set_error(ui, "new", String::new());
                ui.data_mut(|d| {
                    d.remove::<String>(typed_id("name", "new"));
                    d.remove::<String>(typed_id("path", "new"));
                });
            }
            Err(reason) => set_error(ui, "new", if reason.is_empty() { String::new() } else { root_problem(&reason) }),
        },
        None => {}
    }
}
