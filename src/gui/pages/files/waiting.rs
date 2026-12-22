//! On the Files page, under the uploads in progress: the person's own uploads waiting to be put on
//! Media (`/api/files/mine`'s `waiting`), with Put it on the Files page and Remove; and their unfinished
//! uploads the SERVER lists that this app has no record of (`uploads_in_progress`, the relay's
//! R3-7, round 3 of docs/design/files-showcase.md), with Cancel: one started on another device,
//! or one whose record was lost, which would otherwise hold part of the person's share for a day
//! with no way to see it. A row stays until the server confirmed its cancel (round 4, D4-2).

use egui::RichText;
use serde_json::Value;

use super::add::{Form, Source};
use super::api::{self, RemoveTarget, Waiting};
use super::uploading::{self, After};
use super::{spawn, Job};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf};

/// One of the person's own resumable uploads the server holds (`uploads_in_progress`, R3-7).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InProgress {
    pub id: String,
    /// The file's own name, as the person's app sent it.
    pub filename: String,
    pub size: i64,
    /// How much of it the server has.
    pub offset: i64,
    /// When a piece last arrived (Unix ms): the server drops it a day after.
    pub touched_at: i64,
}

/// Read `uploads_in_progress: [{id, filename, size, offset, touched_at}]`.
pub fn parse_in_progress(v: Option<&Value>) -> Vec<InProgress> {
    let s = |o: &Value, k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let i = |o: &Value, k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0);
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|o| InProgress { id: s(o, "id"), filename: s(o, "filename"), size: i(o, "size"), offset: i(o, "offset"), touched_at: i(o, "touched_at") })
                .filter(|p| !p.id.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The server's unfinished uploads this app is neither running nor offering to carry on.
pub(crate) fn unknown_sessions(state: &GuiState) -> Vec<InProgress> {
    let offered = uploading::offered(state);
    let Some(mine) = state.tools.files.mine.as_ref() else { return Vec::new() };
    mine.in_progress
        .iter()
        .filter(|p| !state.tools.files.uploads.iter().any(|e| e.record.id == p.id))
        .filter(|p| !offered.iter().any(|u| u.id == p.id))
        .cloned()
        .collect()
}

/// The waiting uploads and the server's unfinished ones, if there are any.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !super::signed_in_here(state) {
        return;
    }
    let small = widgets::ButtonSize::Small;
    let sessions = unknown_sessions(state);
    if !sessions.is_empty() {
        widgets::subsection_label(ui, theme, t("files.waiting.sessions_heading"));
        // What is said above the server's unfinished uploads.
        widgets::body_hint(ui, theme, t("files.waiting.sessions_line"));
        for p in sessions {
            ui.horizontal_wrapped(|ui| {
                let shown = if p.filename.trim().is_empty() { t("files.waiting.a_file") } else { p.filename.trim() };
                ui.label(RichText::new(tf("files.waiting.arrived", &[("name", &shown), ("done", &api::size_words(p.offset)), ("size", &api::size_words(p.size))])).size(theme.font_size_small).color(theme.text_primary()));
                // The row stays until the server confirmed the cancel (round 4, D4-2: round 3 took it
                // off at the press, even when the server answered 409 busy).
                if state.tools.files.cancelling.contains(&p.id) {
                    ui.label(RichText::new(t("files.uploading.cancelling")).size(theme.font_size_small).color(theme.text_muted()));
                } else if widgets::Button::secondary(t("common.cancel")).size(small).hint("files.uploading.cancel_it_hint").show(ui, theme) {
                    uploading::cancel_on_server(state, &p.id);
                }
            });
        }
    }

    // What is being published now is not offered again here.
    let mut busy: Vec<String> = state
        .tools.files
        .uploads
        .iter()
        .filter_map(|e| match &e.after {
            After::Publishing { filename } | After::NotPublished { filename, .. } => Some(filename.clone()),
            After::Uploading => None,
        })
        .collect();
    busy.extend(state.tools.files.form.as_ref().and_then(|f| f.stored().map(str::to_string)));
    let waiting: Vec<Waiting> = state.tools.files.mine.as_ref().map(|m| m.waiting.iter().filter(|w| !busy.contains(&w.filename)).cloned().collect()).unwrap_or_default();
    if waiting.is_empty() {
        return;
    }
    widgets::subsection_label(ui, theme, t("files.waiting.waiting_heading"));
    widgets::body_hint(ui, theme, t("files.waiting.waiting_note"));
    let sending = state.tools.files.form.as_ref().is_some_and(|f| f.sending);
    for w in waiting {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(humanity_core::i18n::clauses(&[w.shown_name(), &api::size_words(w.size_bytes)])).size(theme.font_size_small).color(theme.text_primary()));
            if widgets::Button::secondary(t("files.uploading.publish")).size(small).disabled(sending).hint("files.waiting.publish_hint").show(ui, theme) {
                let source = Source::Waiting { filename: w.filename.clone(), name: w.shown_name().to_string(), len: w.size_bytes.max(0) as u64 };
                state.tools.files.form = Some(Form::new(source));
            }
            if widgets::Button::danger(t("files.waiting.remove")).size(small).hint("files.waiting.remove_hint").show(ui, theme) {
                state.tools.files.confirm_waiting = Some(w.clone());
            }
        });
    }
}

/// The waiting upload's Remove confirmation: it is deleted from the server.
pub(crate) fn draw_confirm_waiting(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(w) = state.tools.files.confirm_waiting.clone() else { return };
    let mut open = true;
    let mut confirmed = false;
    let mut cancelled = false;
    widgets::dialog(ctx, theme, "media_confirm_waiting", t("files.waiting.remove_title"), &mut open, |ui| {
        ui.label(RichText::new(w.shown_name()).size(theme.font_size_body).color(theme.text_primary()).strong());
        ui.label(RichText::new(api::remove_deletes()).size(theme.font_size_body).color(theme.text_secondary()));
        ui.horizontal(|ui| {
            confirmed = widgets::Button::danger(t("files.waiting.remove")).hint("files.waiting.remove_confirm_hint").show(ui, theme);
            cancelled = widgets::Button::secondary(t("common.cancel")).hint("files.waiting.remove_cancel_hint").show(ui, theme);
        });
    });
    if confirmed {
        if let Some(signer) = super::signer_or_say(state) {
            let req = api::remove_request(&signer, &RemoveTarget::Upload(w.filename.clone()));
            spawn(state, Job::Remove { id: None, from_admin: false }, req);
        }
    }
    if confirmed || cancelled || !open {
        state.tools.files.confirm_waiting = None;
    }
}
