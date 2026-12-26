//! The server's settings as this page edits them, a few fields at a time (2026-12-25).
//!
//! One working copy (`state.servers.server_settings_draft`) holds what was typed in every topic and is not
//! saved. Each topic saves ITS OWN fields and no others: the relay leaves what a
//! `server_settings_update` does not name as it is. Until then every Save sent the whole copy, so a
//! word half written under another heading went along, and another admin's change was put back.
//!
//! WHEN NEW SETTINGS ARRIVE ([`arrived`]) every field nobody touched here follows them; a field with an
//! edit keeps the edit, and when the server's own value of that field changed meanwhile, its topic says so
//! ([`changed_underneath_note`]).
//!
//! ONE PRESS LEADS BACK: before a Save it drops what was typed in the topic; after one it saves what the topic
//! held before ([`step_back`]).
//!
//! The copy is made from the server's REAL settings only ([`page_draft`]): until they
//! arrive there is no form and nothing to save.

use std::collections::BTreeSet;

use egui::RichText;
use humanity_core::i18n::{t, tf};
use serde_json::{json, Map, Value};

use crate::gui::areas::servers::StatusLine;
use crate::gui::theme::Theme;
use crate::gui::widgets::save_row::{self, Hints, Pressed};
use crate::gui::widgets;
use crate::gui::GuiState;
use crate::relay::storage::ServerSettings;

/// The settings a form edits, by their names in the relay's record.
pub(crate) type Fields = [&'static str];

pub(crate) const NAME: &Fields = &["server_name", "server_description"];
pub(crate) const FILES_SPACE: &Fields = &["max_total_upload_mb"];
pub(crate) const FILES_KINDS: &Fields = &["allowed_file_extensions"];
pub(crate) const KEEP_ROOMS: &Fields = &["message_keep_minutes"];
pub(crate) const KEEP_MAIL: &Fields = &["dm_mailbox_ttl_days"];
pub(crate) const KEEP_ORG_MAIL: &Fields = &["org_mail_ttl_days", "door_day_mib"];
pub(crate) const ERASED: &Fields = &["erased_accounts_ttl_days", "erased_accounts_cap"];
/// The Services table's one switch.
pub(crate) const SERVICES: &Fields = &["p2p_distribution_enabled"];
/// The whole server's switches, over every role's (roles.rs).
pub(crate) const MASTER: &Fields = &["video_streaming_enabled", "voice_channels_enabled", "image_sharing_enabled", "file_sharing_enabled"];
/// The room that never travels, a box under Linked servers.
pub(crate) const LOCAL_ROOM: &Fields = &["local_channel_enabled"];
/// The Files page's Admin place (pages/files/admin.rs).
pub(crate) const MEDIA: &Fields = &["media_visibility", "media_budget_mb", "media_per_person_mb"];

fn record(s: &ServerSettings) -> Map<String, Value> {
    match serde_json::to_value(s) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

/// The message that saves `fields` of `draft`, and says nothing about the rest.
pub(crate) fn update_frame(draft: &ServerSettings, fields: &Fields) -> Value {
    let all = record(draft);
    let mut frame = json!({ "type": "server_settings_update" });
    for f in fields {
        frame[*f] = all.get(*f).cloned().unwrap_or_default();
    }
    frame
}

/// Whether any of `fields` is edited.
pub(crate) fn edited(draft: &ServerSettings, cached: &ServerSettings, fields: &Fields) -> bool {
    if draft == cached {
        return false;
    }
    let (a, b) = (record(draft), record(cached));
    fields.iter().any(|f| a.get(*f) != b.get(*f))
}

/// [`edited`], for the page's own copy.
pub(crate) fn unsaved(state: &GuiState, fields: &Fields) -> bool {
    match (&state.servers.server_settings_draft, &state.servers.server_settings) {
        (Some(draft), Some(cached)) => edited(draft, cached, fields),
        _ => false,
    }
}

/// `into` with `fields` as `from` has them.
fn copy_fields<'a>(into: &mut ServerSettings, from: &ServerSettings, fields: impl IntoIterator<Item = &'a str>) {
    let (mut to, from) = (record(into), record(from));
    for f in fields {
        if let Some(v) = from.get(f) {
            to.insert(f.to_string(), v.clone());
        }
    }
    if let Ok(mut s) = serde_json::from_value::<ServerSettings>(Value::Object(to)) {
        // The one field a parse skips (the relay's own words, never read from a client).
        s.media_members_note = std::mem::take(&mut into.media_members_note);
        *into = s;
    }
}

/// The working copy this frame: the one there is, or a fresh one of the server's settings. None while those
/// have not arrived, so the page shows no form and nothing can be saved (review of BUG-135 option 2, second
/// round, finding 3: a copy made from DEFAULTS before they came, saved, wrote every default back).
pub(crate) fn page_draft(draft: Option<&ServerSettings>, cached: Option<&ServerSettings>) -> Option<ServerSettings> {
    let cached = cached?;
    Some(draft.unwrap_or(cached).clone())
}

/// The working copy when the server's settings `now` arrive over `before`: every field without an edit
/// follows them. `changed` holds the edited fields whose value on the server is no longer the one the edit
/// began from.
pub(crate) fn arrived(draft: Option<ServerSettings>, before: Option<&ServerSettings>, now: &ServerSettings, changed: &mut BTreeSet<String>) -> Option<ServerSettings> {
    let (Some(draft), Some(before)) = (&draft, before) else {
        // No copy, or one with nothing real under it.
        changed.clear();
        return draft.map(|_| now.clone());
    };
    let (mine, was, is) = (record(draft), record(before), record(now));
    let mut kept = Vec::new();
    for (f, value) in &mine {
        if was.get(f) == Some(value) || is.get(f) == Some(value) {
            changed.remove(f);
            continue;
        }
        kept.push(f.as_str());
        if was.get(f) != is.get(f) {
            changed.insert(f.clone());
        }
    }
    let mut out = now.clone();
    copy_fields(&mut out, draft, kept);
    Some(out)
}

/// `fields` as the server has them again.
pub(crate) fn put_back(state: &mut GuiState, fields: &Fields) {
    let Some(cached) = &state.servers.server_settings else { return };
    if let Some(draft) = &mut state.servers.server_settings_draft {
        copy_fields(draft, cached, fields.iter().copied());
    }
    state.servers.server_settings_changed.retain(|f| !fields.contains(&f.as_str()));
}

/// Send `fields` to the server. True when they went out: the page then shows the server's own values until
/// its answer brings the new ones. With no connection what was typed stays, and the page says so.
pub(crate) fn save(state: &mut GuiState, fields: &Fields) -> bool {
    let frame = state.servers.server_settings_draft.as_ref().map(|d| update_frame(d, fields));
    let client = state.chat.ws_client.as_ref().filter(|c| c.is_connected());
    let (Some(client), Some(frame)) = (client, frame) else {
        state.servers.server_settings_status = StatusLine::problem(t("server_settings.page.status_not_connected"));
        return false;
    };
    client.send(&frame.to_string());
    state.servers.server_settings_before = state.servers.server_settings.clone().map(|before| (fields.to_vec(), before));
    state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_policy_sent"));
    put_back(state, fields);
    true
}

/// Whether the last Save was of `fields` and the server has something else now than before it.
pub(crate) fn undoes(state: &GuiState, fields: &Fields) -> bool {
    match (&state.servers.server_settings_before, &state.servers.server_settings) {
        (Some((of, before)), Some(cached)) => of == fields && edited(before, cached, fields),
        _ => false,
    }
}

/// One step back: what is typed in `fields` and not saved is dropped; with nothing typed, the last Save of them is
/// undone, by saving what they were before.
pub(crate) fn step_back(state: &mut GuiState, fields: &Fields) {
    if unsaved(state, fields) {
        put_back(state, fields);
        return;
    }
    if !undoes(state, fields) {
        return;
    }
    let Some((_, before)) = state.servers.server_settings_before.clone() else { return };
    let Some(mut draft) = page_draft(state.servers.server_settings_draft.as_ref(), state.servers.server_settings.as_ref()) else { return };
    copy_fields(&mut draft, &before, fields.iter().copied());
    state.servers.server_settings_draft = Some(draft);
    if save(state, fields) {
        // As it was: nothing is left to undo.
        state.servers.server_settings_before = None;
    } else {
        put_back(state, fields);
    }
}

/// Save and the way back for `fields`, in the caller's row, and what a press on them does.
pub(crate) fn save_buttons(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, fields: &Fields) {
    let hints = Hints { save: "server_settings.page.save_changes_hint", undo: "save_row.put_back_saved_hint" };
    match save_row::show(ui, theme, unsaved(state, fields), undoes(state, fields), hints) {
        Some(Pressed::Save) => {
            save_and_say(ui, state, fields, "server_settings.page.toast_policy_sent");
        }
        Some(Pressed::PutBack) => step_back(state, fields),
        None => {}
    }
}

/// [`save`], and a notice when it went out.
pub(crate) fn save_and_say(ui: &egui::Ui, state: &mut GuiState, fields: &Fields, said: &'static str) -> bool {
    let sent = save(state, fields);
    if sent {
        let now = ui.input(|i| i.time);
        state.toast(t(said), crate::gui::ToastKind::Success, now);
    }
    sent
}

/// Said over a form's Save while somebody else has changed on the server what is being edited here.
pub(crate) fn changed_underneath_note(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, fields: &Fields) {
    if fields.iter().any(|f| state.servers.server_settings_changed.contains(*f)) {
        ui.add(egui::Label::new(RichText::new(t("server_settings.page.changed_underneath")).size(theme.font_size_small).color(theme.warning())).wrap());
    }
}

/// A form over the working copy: `add` draws the boxes with the copy and the server's own settings. Until
/// those have arrived there is no form (the topic says it waits, contents.rs).
pub(super) fn edit(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, add: impl FnOnce(&mut egui::Ui, &Theme, &mut ServerSettings, &ServerSettings)) {
    let Some(cached) = state.servers.server_settings.clone() else { return };
    let Some(mut draft) = page_draft(state.servers.server_settings_draft.as_ref(), Some(&cached)) else { return };
    add(ui, theme, &mut draft, &cached);
    state.servers.server_settings_draft = Some(draft);
}

/// Under a topic's forms: Save, the way back, and who saved last.
pub(super) fn save_bar(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, fields: &Fields) {
    let Some(saved) = &state.servers.server_settings else { return };
    let last = if saved.updated_at == 0 {
        t("server_settings.page.policy_never_modified").to_string()
    } else {
        let by = match saved.updated_by.as_str() {
            "" => "?".to_string(),
            key if key.len() > 16 => format!("{}…{}", humanity_core::text::prefix(key, 6), humanity_core::text::suffix(key, 6)),
            name => name.to_string(),
        };
        let when = crate::gui::pages::chat::format_date_minute(saved.updated_at.max(0) as u64);
        tf("server_settings.page.policy_last_updated", &[("when", &when), ("who", &by)])
    };
    ui.add_space(theme.spacing_md);
    changed_underneath_note(ui, theme, state, fields);
    ui.horizontal_wrapped(|ui| save_buttons(ui, theme, state, fields));
    widgets::body_hint(ui, theme, &last);
}

#[cfg(test)]
#[path = "settings_draft_tests.rs"]
mod tests;
