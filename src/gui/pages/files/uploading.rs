//! The uploads in progress, as a list of their own (round 3 of docs/design/files-showcase.md, the
//! 2026-10-11 review's finding 1). Each upload carries what its form said when it was sent, and is
//! published from that, by itself, once it is up: no form is held open for it, and opening another
//! form (Put on the Files page from the Files page, a waiting upload's Put it on the Files page) never touches it.
//! Round 2 tied the upload to the one open form, so Put on the Files page during an upload replaced that
//! form, and the finished upload, finding no form, was taken for a Cancel and deleted.
//!
//! Each row of the list has its bar, its words, Pause or Resume (or Retry), and Cancel:
//! - before the file is up, Cancel stops the worker, which tells the server (`DELETE`);
//! - once it is up and its publish is on its way, the publish is undone when it lands, even after
//!   a switch to another server or person (publishing.rs);
//! - a publish that did not go (refused, or no signature to send it with) stays in the list with
//!   its words, Put it on the Files page and Cancel, which is the same `DELETE`: the relay removes a
//!   finished upload's stored file with its session (round 4), so no signature is needed.
//!
//! ADDED TO AN ITEM INSTEAD (Media round 5, lane 1D): a file or a cover picked in an item's Edit
//! window is the same upload, in the same list, carrying the item it goes to (`AttachTo`, kept in
//! its record too); once it is up it is added to that item (`POST /api/files/item-files/add`,
//! publishing.rs `attach`) instead of published, and its Cancel takes it off the item again.
//!
//! "Cancelled" is said only when the server confirmed it (round 4 of the design, D4-2): every
//! cancel is asked again while the server is busy writing (upload_cancel.rs), and one the server
//! did not confirm is said plainly, the upload staying listed with its Cancel until it is.
//!
//! THE RECORDS (`FilesState::unfinished`, kept in the app's config) are each upload the server has
//! named, so one a restart or a switch cut off can be carried on: on the same server, by the same
//! person, from the same file unchanged. A record goes when its upload is published, cancelled or
//! gone from the server. Several uploads can run at once; the relay allows three per person, and a
//! fourth waits, saying so, until one ends.

use std::sync::Arc;
use std::time::Duration;

use egui::RichText;
use serde_json::{json, Value};

use super::add::{self, Form, Of, Source};
use super::api::{self, Refusal};
use super::publishing::{self, Undo};
use super::resumable::{self, Control, Event, Phase, Plan, Run, Transport, Unfinished};
use super::upload_cancel::{self, Told};
use super::{signer_here, spawn_with, Job};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf, tn};

/// What is said when an upload, or its publish, was cancelled, once the server confirmed it.
pub(crate) fn cancelled_line() -> &'static str {
    t("files.uploading.cancelled_line")
}

/// What happens to an upload after its file is up.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum After {
    /// Still uploading: the run's phase says where it is.
    Uploading,
    /// Up, and its publish on its way.
    Publishing { filename: String },
    /// Up, but not on the Files page: why, and the stored name it is published by.
    NotPublished { filename: String, words: String },
}

/// One upload in the list.
pub(crate) struct Entry {
    /// Its number on this page (`media::next_id`): its publish's answer finds it by this.
    pub local: u64,
    pub run: Run,
    /// What it is, where it goes, and what its form said; once the server names it, also in the
    /// config's records.
    pub record: Unfinished,
    pub after: After,
    /// Cancel was pressed: waiting for the worker, the publish or the server to say it stopped.
    pub cancelling: bool,
    /// The server's resumable routes it goes through, which its Cancel asks too once the file is
    /// up (a simulated server in the tests).
    pub transport: Arc<dyn Transport>,
}

fn save_config(state: &GuiState) {
    state.save_settings();
}

/// Keep `record` (one the server has named) in the config, replacing the one with its id.
fn keep_record(state: &mut GuiState, record: Unfinished) {
    state.tools.files.unfinished.retain(|u| u.id != record.id);
    state.tools.files.unfinished.push(record);
    save_config(state);
}

/// Forget the record with `id`, in the config too.
pub(crate) fn forget_record(state: &mut GuiState, id: &str) {
    let before = state.tools.files.unfinished.len();
    state.tools.files.unfinished.retain(|u| u.id != id || id.is_empty());
    if state.tools.files.unfinished.len() != before {
        save_config(state);
    }
}

/// The server's resumable upload routes.
fn transport(state: &GuiState) -> Arc<dyn Transport> {
    Arc::new(resumable::Http::new(&super::base_of(state)))
}

/// The entry with `local`, if it is still in the list.
fn entry(state: &mut GuiState, local: u64) -> Option<&mut Entry> {
    state.tools.files.uploads.iter_mut().find(|e| e.local == local)
}

fn drop_entry(state: &mut GuiState, local: u64) -> Option<Entry> {
    let i = state.tools.files.uploads.iter().position(|e| e.local == local)?;
    Some(state.tools.files.uploads.remove(i))
}

/// Start uploading the form's picked file: a new row in the list, carrying what the form says.
/// Err with the words when it cannot start.
pub(crate) fn start(state: &mut GuiState, form: &Form) -> Result<(), String> {
    let t = transport(state);
    start_with(state, form, t)
}

/// [`start`] through `t` (the tests' simulated server).
pub(crate) fn start_with(state: &mut GuiState, form: &Form, t: Arc<dyn Transport>) -> Result<(), String> {
    let Source::Picked { path, name, len } = &form.source else {
        return Err(humanity_core::i18n::t("files.uploading.only_picked").to_string()); // in full: `t` here is the transport
    };
    let Some(token) = super::token_here(state) else {
        return Err(crate::gui::pages::chat::not_signed_in_yet().to_string());
    };
    let fields = add::fields_of(form, "", &state.tools.files.list.categories, super::members_only_server(state));
    let record = Unfinished {
        server: state.tools.files.server.clone(),
        key: state.tools.files.key.clone(),
        id: String::new(), // until the server gives one: only then is it kept in the config
        path: path.clone(),
        name: name.clone(),
        size: *len,
        modified_ms: resumable::modified_ms(path),
        title: form.title.clone(),
        description: form.description.clone(),
        category_id: fields.category_id,
        labels: fields.labels,
        members_only: form.members_only,
        licence: fields.licence,
        project_use: fields.project_use,
        attach: None,
        more: form.more.clone(),
        post_to: if form.post_on { form.post_to.clone() } else { String::new() },
        origin: Some(super::from_here::Local { path: path.clone(), size: *len, modified_ms: resumable::modified_ms(path) }),
    };
    // "Send anyway" (BUG-264): exactly as picked, with the signed choice, whatever the switch says.
    push_upload(state, record, form.remove && !form.anyway, token, t);
    Ok(())
}

/// Start the upload `record` describes, cleaned on this device first when `clean` (the form's
/// switch) or sent exactly as it is (`keep_metadata`): a new row in the list.
fn push_upload(state: &mut GuiState, record: Unfinished, clean: bool, token: String, t: Arc<dyn Transport>) {
    let plan = Plan {
        path: record.path.clone(),
        name: record.name.clone(),
        size: record.size,
        content_type: crate::gui::pages::chat::mime_for_filename(&record.name).to_string(),
        resume: None,
        file_changed: false,
        clean,
        keep_metadata: !clean,
        keep_signer: if clean { None } else { crate::gui::pages::chat::attach_send::KeepSigner::of(state) },
    };
    let run = Run::start(t.clone(), plan, Arc::new(Control::new(Some(token))));
    state.tools.files.uploads.push(Entry { local: super::next_id(), run, record, after: After::Uploading, cancelling: false, transport: t });
}

/// Start uploading the file at `path` (named `name`, `len` bytes) for an item's edit form (Media
/// round 5, lane 1D): the same upload in pieces and the same row under "Uploads in progress" as
/// Add to Files's, added to the item `to` names as a file or its cover once it is up, instead of
/// published. Cleaned on this device first under the person's own switch ("Remove location and
/// camera details", always on under the protected setup), as a picked file is. Err with the
/// words when it cannot start.
pub(crate) fn start_attach(state: &mut GuiState, path: &std::path::Path, name: &str, len: u64, to: super::api_items::AttachTo) -> Result<(), String> {
    let t = transport(state);
    start_attach_with(state, path, name, len, to, t)
}

/// [`start_attach`] through `t` (the tests' simulated server).
pub(crate) fn start_attach_with(state: &mut GuiState, path: &std::path::Path, name: &str, len: u64, to: super::api_items::AttachTo, t: Arc<dyn Transport>) -> Result<(), String> {
    if let Some(words) = crate::gui::home_look::stays_here(state, name) {
        return Err(words.to_string());
    }
    let Some(token) = super::token_here(state) else {
        return Err(crate::gui::pages::chat::not_signed_in_yet().to_string());
    };
    let record = Unfinished {
        server: state.tools.files.server.clone(),
        key: state.tools.files.key.clone(),
        id: String::new(),
        path: path.to_path_buf(),
        name: name.to_string(),
        size: len,
        modified_ms: resumable::modified_ms(path),
        attach: Some(to),
        origin: Some(super::from_here::Local { path: path.to_path_buf(), size: len, modified_ms: resumable::modified_ms(path) }),
        ..Default::default()
    };
    let clean = crate::gui::pages::chat::attach_step::remove_at_start(state);
    push_upload(state, record, clean, token, t);
    Ok(())
}

/// A file whose hidden details could not be removed (2026-11-07, BUG-264; the operator, of the Files
/// page: "Let's do that."): "Send it anyway, or don't send?", the chat's question and its two
/// answers (chat/attach_step.rs `keep_answers`, "Don't send" first and focused, in its window
/// `keep_ask_window`). It comes up when an upload stops with `Event::Unchecked` (this app's clean
/// could not check the file, before anything was sent: a file added from an item's Edit, which has
/// no look of its own), and since 2026-11-07 (BUG-275) with `Event::CannotClean` (the server could
/// not clean it at the finish and stored nothing: Add to Files and an item's Edit alike). "Send
/// anyway" uploads the file exactly as picked, with the person's signed choice to keep its details,
/// to the same place (published, or added to its item); "Don't send", or closing the question,
/// sends nothing and says so.
pub(crate) fn draw_keep_ask(ctx: &egui::Context, theme: &crate::gui::theme::Theme, state: &mut GuiState) {
    let Some(record) = state.tools.files.keep_ask.take() else { return };
    match crate::gui::pages::chat::attach_step::keep_ask_window(ctx, theme, "files_keep_ask", &record.name) {
        Some(true) => {
            if let Err(words) = send_anyway(state, record) {
                state.tools.files.status = words;
            }
        }
        Some(false) => state.tools.files.status = humanity_core::i18n::t("upload_keep.not_sent").to_string(),
        None => state.tools.files.keep_ask = Some(record),
    }
}

/// `record` as "Send anyway" sends it after the server could not clean it (BUG-275): the file as it
/// was picked (its `origin`: path, size and date), never the cleaned copy its `path` follows once
/// cleaned, and with no server id (that upload is gone). None for an upload of something not picked
/// on this computer, which has no such file to send.
fn as_picked(mut record: Unfinished) -> Option<Unfinished> {
    let origin = record.origin.clone()?;
    record.path = origin.path;
    record.size = origin.size;
    record.modified_ms = origin.modified_ms;
    record.id = String::new();
    Some(record)
}

/// "Send anyway" for `record`: its upload again, exactly as picked (no clean, so the start says
/// `keep_metadata` with the person's signed choice). Err with the words when it cannot start.
pub(crate) fn send_anyway(state: &mut GuiState, record: Unfinished) -> Result<(), String> {
    let t = transport(state);
    send_anyway_with(state, record, t)
}

/// [`send_anyway`] through `t` (the tests' simulated server).
pub(crate) fn send_anyway_with(state: &mut GuiState, record: Unfinished, t: Arc<dyn Transport>) -> Result<(), String> {
    let Some(token) = super::token_here(state) else {
        return Err(crate::gui::pages::chat::not_signed_in_yet().to_string());
    };
    push_upload(state, record, false, token, t);
    Ok(())
}

/// Read what every upload's worker reported, and act on it. Every frame (media.rs `poll_upload`).
pub(crate) fn poll(ctx: &egui::Context, state: &mut GuiState) {
    sweep_cleaned(state);
    if state.tools.files.uploads.is_empty() {
        return;
    }
    let mut events = Vec::new();
    for e in state.tools.files.uploads.iter_mut() {
        for ev in e.run.poll() {
            events.push((e.local, ev));
        }
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(250));
    for (local, ev) in events {
        on_event(state, local, ev);
    }
}

/// Remove the cleaned copies no upload uses any more (an upload published, cancelled or forgotten),
/// once a minute: in use are the copies of the uploads running and of the unfinished records kept in
/// the config; a copy untouched for ten minutes that neither names is removed (2026-10-11).
pub(crate) fn sweep_cleaned(state: &mut GuiState) {
    let minute = std::time::Duration::from_secs(60);
    if state.tools.files.last_sweep.is_some_and(|t| t.elapsed() < minute) {
        return;
    }
    state.tools.files.last_sweep = Some(std::time::Instant::now());
    let in_use: Vec<std::path::PathBuf> = state.tools.files.uploads.iter().map(|e| e.record.path.clone()).chain(state.tools.files.unfinished.iter().map(|u| u.path.clone())).collect();
    crate::net::file_clean::sweep_cleaned(&crate::net::file_clean::cleaned_dir(), &in_use, 10 * minute);
    // A copy of the home made ready to post, a day after: the server keeps an upload waiting to be published as long. One in the
    // open form is not an upload yet.
    if state.tools.files.form.is_none() {
        let endings = [humanity_systems::home_copy::ENDING, "png"];
        crate::net::file_clean::sweep_homes(&crate::net::file_clean::posted_homes_dir(), &endings, &in_use, 24 * 60 * minute);
    }
}

/// One event from upload `local`'s worker.
pub(crate) fn on_event(state: &mut GuiState, local: u64, e: Event) {
    match e {
        Event::Started { id } => {
            let Some(entry) = entry(state, local) else { return };
            entry.record.id = id;
            let record = entry.record.clone();
            keep_record(state, record);
        }
        Event::Done { answer } => {
            let filename = resumable::stored_name_of(&answer);
            let Some(entry) = entry(state, local) else { return };
            if entry.cancelling || entry.run.ctl.is_cancelled() {
                // Cancel came after the last piece went: the file is up but not on Media, and the
                // server removes it with its session (round 4), asked with the upload token, so it
                // goes whether or not the identity is unlocked. Round 3 sent a signed remove here,
                // which with no signature sent nothing and still said "Cancelled".
                entry.after = After::NotPublished { filename, words: String::new() };
                cancel_entry(state, local);
                return;
            }
            publish_entry(state, local, filename);
        }
        Event::Failed { words, gone } => {
            let Some(gone_entry) = drop_entry(state, local) else { return };
            if gone {
                forget_record(state, &gone_entry.record.id);
            }
            state.tools.files.status = humanity_core::i18n::labelled(&gone_entry.record.name, &words);
            super::refresh_mine(state);
        }
        // This app's clean could not check it, before anything was sent: the row goes and the
        // person is asked (BUG-264, `draw_keep_ask`).
        Event::Unchecked => {
            let Some(gone_entry) = drop_entry(state, local) else { return };
            forget_record(state, &gone_entry.record.id);
            // Nothing was cleaned or started, so its record still names the person's own file.
            state.tools.files.keep_ask = Some(gone_entry.record);
            super::refresh_mine(state);
        }
        // The server could not remove its hidden details at the finish (its 422, BUG-260) and
        // dropped the upload, nothing stored: the row goes and the person is asked about the file
        // as picked (BUG-275), as the chat asks at its 422. Never under the protected setup, whose
        // promise is that a file goes only with its details removed: the server's words then.
        Event::CannotClean { words } => {
            let Some(gone_entry) = drop_entry(state, local) else { return };
            forget_record(state, &gone_entry.record.id);
            let name = gone_entry.record.name.clone();
            match as_picked(gone_entry.record) {
                Some(record) if !crate::engine::protected::is_on(state) => state.tools.files.keep_ask = Some(record),
                _ => state.tools.files.status = humanity_core::i18n::labelled(&name, &words),
            }
            super::refresh_mine(state);
        }
        Event::Cancelled { told } => {
            let Some(gone_entry) = drop_entry(state, local) else { return };
            match told {
                Told::Gone | Told::Published => {
                    forget_record(state, &gone_entry.record.id);
                    state.tools.files.status = if told == Told::Gone { cancelled_line() } else { upload_cancel::already_on_files() }.to_string();
                }
                // Not confirmed: its record stays, offered below with Cancel it (D4-2).
                Told::NotConfirmed(why) => state.tools.files.status = upload_cancel::not_cancelled_words(&why),
            }
            super::refresh_mine(state);
        }
        // The worker cleaned the file into a copy, which is what goes up: the record follows the
        // copy, so an upload carried on after a restart reads the same bytes (2026-10-11).
        Event::Cleaned { path, size, modified_ms } => {
            let Some(entry) = entry(state, local) else { return };
            entry.record.path = path;
            entry.record.size = size;
            entry.record.modified_ms = modified_ms;
        }
        _ => {}
    }
}

/// Upload `local`'s file is up as `filename`: publish it with what its own form said, signed now;
/// or, made from an item's edit form (round 5), add it to that item instead.
fn publish_entry(state: &mut GuiState, local: u64, filename: String) {
    let Some(record) = entry(state, local).map(|e| e.record.clone()) else { return };
    if let Some(words) = crate::gui::home_look::stays_here(state, &record.name) {
        if let Some(e) = entry(state, local) {
            e.after = After::NotPublished { filename, words: words.to_string() };
        }
        return;
    }
    match signer_here(state) {
        Some(signer) => {
            match &record.attach {
                Some(to) => publishing::attach(state, local, &signer, to, &filename),
                None => {
                    let fields = fields_of_record(&record, &filename, super::members_only_server(state));
                    publishing::publish(state, Of::Upload, local, &signer, &fields);
                }
            }
            if let Some(e) = entry(state, local) {
                e.after = After::Publishing { filename };
            }
        }
        None => {
            // What an upload that is up says when there is no signature to publish it (or, made
            // from an item's edit form, add it) with.
            let words = if record.attach.is_some() { t("files.uploading.unlock_to_attach") } else { t("files.uploading.unlock_to_publish") };
            if let Some(e) = entry(state, local) {
                e.after = After::NotPublished { filename, words: words.to_string() };
            }
        }
    }
}

/// An item just published with more files chosen beside its own (Add to Files, several files):
/// each starts its own upload to the new item, as Edit's Add a file does, and the line says so.
fn attach_more(state: &mut GuiState, published: &Value, more: Vec<resumable::MoreFile>) {
    let item = published.get("item").and_then(api::Item::from_json).and_then(|i| i.reference().ok());
    let Some(item) = item else {
        humanity_core::i18n::add_sentence(&mut state.tools.files.status, t("files.uploading.more_not_added"));
        return;
    };
    let mut started = 0;
    let mut problems = Vec::new();
    for m in more {
        let to = super::api_items::AttachTo { id: item.id, filename: item.filename.clone(), role: m.role };
        match start_attach(state, &m.path, &m.name, m.size, to) {
            Ok(()) => started += 1,
            Err(words) => problems.push(humanity_core::i18n::tf("common.label_value", &[("label", &m.name), ("value", &words)])),
        }
    }
    let mut line = std::mem::take(&mut state.tools.files.status);
    if started > 0 {
        humanity_core::i18n::add_sentence(&mut line, &tn("files.uploading.more_uploading", started, &[]));
    }
    for p in problems {
        humanity_core::i18n::add_sentence(&mut line, &p);
    }
    state.tools.files.status = line;
}

/// What an upload is published as: what its form said when it was sent.
pub(crate) fn fields_of_record(r: &Unfinished, filename: &str, members_server: bool) -> api::PublishFields {
    api::PublishFields {
        filename: filename.to_string(),
        title: r.title.clone(),
        description: r.description.clone(),
        category_id: r.category_id,
        labels: r.labels.clone(),
        visibility: if members_server || r.members_only { "members" } else { "public" }.to_string(),
        // The licence and the game tick (Media round 5): what the form said.
        licence: r.licence.clone(),
        project_use: r.project_use,
    }
}

/// Upload `local`'s publish is answered (publishing.rs `published`). After a Cancel, `result` is
/// what undoing it got when the publish's own worker undid it (`Undo::Worker`); when the page
/// did (`Undo::Page`), that undoing's own answer says how it went.
pub(crate) fn published(state: &mut GuiState, local: u64, filename: &str, result: Result<Value, Refusal>, undo: Undo) {
    match undo {
        Undo::Worker => {
            drop_entry(state, local);
            state.tools.files.status = match result {
                Ok(_) => cancelled_line().to_string(),
                Err(e) => publishing::not_taken_off_words(&e.words),
            };
            super::refresh_mine(state);
            return;
        }
        Undo::Page => {
            drop_entry(state, local);
            super::refresh_mine(state);
            return;
        }
        Undo::None => {}
    }
    // Made from an item's edit form (round 5): added to that item, not published.
    let attached = entry(state, local).is_some_and(|e| e.record.attach.is_some());
    match result {
        Ok(v) => {
            let gone = drop_entry(state, local);
            if let Some(gone) = &gone {
                forget_record(state, &gone.record.id);
                // The file it came from is on that server's Files page now: noted in this
                // computer's private record, so Your folders marks it (from_here.rs).
                super::from_here::note_published(&gone.record, &v);
            }
            if attached {
                state.tools.files.status = publishing::attached_words(&v);
                super::refresh_mine(state);
            } else {
                state.tools.files.status = publishing::on_media_words(&v);
                // "Also post in chat" (2026-10-17): its title, description and file, in the channel.
                if let Some(g) = gone.as_ref().filter(|g| !g.record.post_to.is_empty()) {
                    add::post_published(state, &v, &g.record.post_to, &g.record.server);
                }
                let more = gone.map(|g| g.record.more).unwrap_or_default();
                if !more.is_empty() {
                    attach_more(state, &v, more);
                }
                super::reload(state);
            }
        }
        Err(e) => {
            let words = if attached {
                tf("files.uploading.not_added", &[("why", &e.words)])
            } else {
                tf("files.uploading.not_published", &[("why", &e.words)])
            };
            match entry(state, local) {
                Some(entry) => entry.after = After::NotPublished { filename: filename.to_string(), words },
                None => state.tools.files.status = e.words,
            }
            super::refresh_mine(state);
        }
    }
}

/// A row's Cancel: the upload stops (and the server drops what arrived); a publish on its way is
/// undone when it lands; an upload that is up but not published is removed from the server now.
pub(crate) fn cancel(state: &mut GuiState, local: u64) {
    let Some(e) = entry(state, local) else { return };
    let (after, id) = (e.after.clone(), e.record.id.clone());
    match after {
        After::Uploading => {
            e.run.ctl.cancel();
            e.cancelling = true;
        }
        After::Publishing { filename } => {
            e.cancelling = true;
            forget_record(state, &id);
            publishing::cancel(state, local, &filename);
        }
        After::NotPublished { .. } => cancel_entry(state, local),
    }
}

/// Ask the server to drop upload `local`'s session and the file stored from it (its file is up
/// but not on Media), through the upload's own routes; the row shows "Cancelling..." until the
/// server answers (`cancel_answered`), and gets its Cancel back when it cannot be asked.
fn cancel_entry(state: &mut GuiState, local: u64) {
    let Some(e) = entry(state, local) else { return };
    e.cancelling = true;
    let (id, t, pace) = (e.record.id.clone(), e.transport.clone(), e.run.ctl.pace);
    if !cancel_on_server_with(state, &id, t, pace) {
        let words = state.tools.files.status.clone();
        if let Some(e) = entry(state, local) {
            e.cancelling = false;
            if let After::NotPublished { words: w, .. } = &mut e.after {
                *w = words;
            }
        }
    }
}

/// Stop every upload where it is, without telling the server (which keeps each a day), for a
/// switch to another server or person: their records stay and are offered there again.
pub(crate) fn abandon_all(uploads: &[Entry]) {
    for e in uploads {
        e.run.ctl.abandon();
    }
}

/// Cancel the upload the record `id` names, on the server too; the record goes once the server
/// confirmed (`cancel_answered`).
pub(crate) fn discard(state: &mut GuiState, id: &str) {
    cancel_on_server(state, id);
}

/// Ask the server to drop its upload `id` (a record's, or one of the person's unfinished uploads
/// the server listed) on a worker. See [`cancel_on_server_with`].
pub(crate) fn cancel_on_server(state: &mut GuiState, id: &str) -> bool {
    let t = transport(state);
    cancel_on_server_with(state, id, t, upload_cancel::CANCEL_PACE)
}

/// Ask the server at `t` to drop its upload `id` on a worker, again while it is busy writing
/// (`pace` the first wait between asks; upload_cancel.rs); the answer comes back as
/// `Job::Discard` (`cancel_answered`), and until then `id` is in `FilesState::cancelling`. False,
/// with the reason said on the page, when it cannot be asked: no id, or no upload token for this
/// server. A cancel already on its way is not asked twice.
pub(crate) fn cancel_on_server_with(state: &mut GuiState, id: &str, t: Arc<dyn Transport>, pace: Duration) -> bool {
    if state.tools.files.cancelling.iter().any(|c| c == id) {
        return true;
    }
    let token = super::token_here(state);
    let (Some(token), false) = (token, id.is_empty()) else {
        state.tools.files.status = upload_cancel::not_cancelled_words(upload_cancel::not_signed_in());
        return false;
    };
    state.tools.files.cancelling.push(id.to_string());
    let id = id.to_string();
    spawn_with(state, Job::Discard { id: id.clone() }, move || match upload_cancel::tell(t.as_ref(), &token, &id, pace) {
        Told::Gone => Ok(json!({ "ok": true })),
        Told::Published => Ok(json!({ "ok": true, "published": true })),
        Told::NotConfirmed(why) => Err(Refusal::new(0, why)),
    });
    true
}

/// The server answered the cancel of its upload `id` (`Job::Discard`). Confirmed: it goes from
/// every list here (the uploads in progress, the records, the server's unfinished uploads) and
/// "Cancelled" is said, or that it is on Media and stays there. Not confirmed: it stays where it
/// was listed, with its Cancel, and the person is told why (round 4, D4-2: round 3 took the row
/// off at the press, even when the server answered 409 busy).
pub(crate) fn cancel_answered(state: &mut GuiState, id: &str, result: Result<Value, Refusal>) {
    state.tools.files.cancelling.retain(|c| c != id);
    match result {
        Ok(v) => {
            if let Some(local) = state.tools.files.uploads.iter().find(|e| e.record.id == id).map(|e| e.local) {
                drop_entry(state, local);
            }
            forget_record(state, id);
            if let Some(m) = state.tools.files.mine.as_mut() {
                m.in_progress.retain(|p| p.id != id);
            }
            let published = v.get("published").and_then(Value::as_bool) == Some(true);
            state.tools.files.status = if published { upload_cancel::already_on_files() } else { cancelled_line() }.to_string();
            super::refresh_mine(state);
        }
        Err(e) => {
            let words = upload_cancel::not_cancelled_words(&e.words);
            for entry in state.tools.files.uploads.iter_mut().filter(|e| e.record.id == id) {
                entry.cancelling = false;
                if let After::NotPublished { words: w, .. } = &mut entry.after {
                    *w = words.clone();
                }
            }
            state.tools.files.status = words;
        }
    }
}

/// The records offered here: this server's and person's, the server named, none of them running.
pub(crate) fn offered(state: &GuiState) -> Vec<Unfinished> {
    state
        .tools.files
        .unfinished
        .iter()
        .filter(|u| !u.id.is_empty() && u.server == state.tools.files.server && u.key == state.tools.files.key)
        .filter(|u| !state.tools.files.uploads.iter().any(|e| e.record.id == u.id))
        .cloned()
        .collect()
}

/// Carry on the upload the record `id` names. It joins the list with what its form said, and only
/// what the server does not have yet is sent, from the same file unchanged. A file changed, moved
/// or gone since is carried on too when the server already has every piece (a 507 kept them, or
/// the finish's answer was lost): it is finished from the server's copy and never needs the file.
/// With pieces still to come from it, the server is told to drop what arrived (round 4, D4-1:
/// round 3 cancelled the server's whole copy here whenever the local file had changed).
pub(crate) fn resume(state: &mut GuiState, id: &str) {
    let t = transport(state);
    resume_with(state, id, t);
}

/// [`resume`] through `t`.
pub(crate) fn resume_with(state: &mut GuiState, id: &str, t: Arc<dyn Transport>) {
    let Some(u) = offered(state).into_iter().find(|u| u.id == id) else { return };
    let Some(token) = super::token_here(state) else {
        state.tools.files.status = crate::gui::pages::chat::not_signed_in_yet().to_string();
        return;
    };
    let content_type = crate::gui::pages::chat::mime_for_filename(&u.name).to_string();
    // Carried on: the server already has the start (and with it any keep_metadata), and the record
    // points at the cleaned copy when there is one, so nothing is cleaned again.
    let plan = Plan { path: u.path.clone(), name: u.name.clone(), size: u.size, content_type, resume: Some(u.id.clone()), file_changed: !u.file_unchanged(), clean: false, keep_metadata: false, keep_signer: None };
    let run = Run::start(t.clone(), plan, Arc::new(Control::new(Some(token))));
    state.tools.files.uploads.push(Entry { local: super::next_id(), run, record: u, after: After::Uploading, cancelling: false, transport: t });
    super::refresh_mine(state);
}

/// The uploads in progress, each with its bar, its words and its buttons; then the records a
/// restart or a switch cut off, with Carry on.
pub(crate) fn draw_list(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !state.tools.files.uploads.is_empty() {
        widgets::subsection_label(ui, theme, t("files.uploading.in_progress"));
    }
    let mut pressed: Vec<(u64, Press)> = Vec::new();
    for e in &state.tools.files.uploads {
        let heading = row_heading(state, &e.record);
        widgets::card(ui, theme, |ui| {
            ui.label(RichText::new(heading).color(theme.text_primary()).strong());
            if let Some(press) = draw_row(ui, theme, e) {
                pressed.push((e.local, press));
            }
        });
    }
    for (local, press) in pressed {
        press_on(state, local, press);
    }

    for u in offered(state) {
        let mut carry_on = false;
        let mut drop_it = false;
        let cancelling = state.tools.files.cancelling.contains(&u.id);
        widgets::card(ui, theme, |ui| {
            ui.label(RichText::new(tf("files.uploading.did_not_finish", &[("name", &u.name), ("size", &api::size_words(u.size as i64))])).color(theme.text_primary()).strong());
            widgets::body_hint(ui, theme, t("files.uploading.did_not_finish_note"));
            if cancelling {
                // Listed until the server confirmed the cancel (round 4, D4-2).
                ui.label(RichText::new(t("files.uploading.cancelling")).size(theme.font_size_small).color(theme.text_muted()));
                return;
            }
            ui.horizontal(|ui| {
                carry_on = widgets::Button::primary(t("files.uploading.carry_on")).hint("files.uploading.carry_on_hint").show(ui, theme);
                drop_it = widgets::Button::secondary(t("files.uploading.cancel_it")).hint("files.uploading.cancel_it_hint").show(ui, theme);
            });
        });
        if carry_on {
            resume(state, &u.id);
        } else if drop_it {
            discard(state, &u.id);
        }
    }
}

/// What a row is headed: the file and its size, and for one made from an item's edit form what
/// it goes to ("textures.zip (4 MB), to add to Dusk", "dusk.jpg (1 MB), the cover for Dusk"), the
/// item named by its title wherever this page shows it, else by its number.
pub(crate) fn row_heading(state: &GuiState, record: &Unfinished) -> String {
    let file = humanity_core::i18n::aside(&record.name, api::size_words(record.size as i64));
    let Some(to) = &record.attach else { return file };
    let page = state.tools.files.item.as_ref().and_then(|p| p.item.as_ref());
    let title = page
        .into_iter()
        .chain(state.tools.files.list.items.iter())
        .chain(state.tools.files.featured.iter())
        .find(|i| i.id == to.id)
        .map(|i| i.display_title())
        .unwrap_or_else(|| tf("files.uploading.item_number", &[("id", &to.id)]));
    match to.role {
        super::api_items::FileRole::File => tf("files.uploading.row_to_add", &[("file", &file), ("title", &title)]),
        super::api_items::FileRole::Cover => tf("files.uploading.row_cover", &[("file", &file), ("title", &title)]),
    }
}

/// A row's button, as pressed (its words are by key, so the press is not told by its label).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Press {
    Cancel,
    /// Put it on the Files page, or add it to its item (one made from an item's edit form).
    Publish,
    Pause,
    Resume,
    Retry,
}

/// A row's button `press` was pressed.
pub(crate) fn press_on(state: &mut GuiState, local: u64, press: Press) {
    match press {
        Press::Cancel => cancel(state, local),
        Press::Publish => {
            if let Some(After::NotPublished { filename, .. }) = entry(state, local).map(|e| e.after.clone()) {
                publish_entry(state, local, filename);
            }
        }
        Press::Pause | Press::Resume | Press::Retry => {
            if let Some(e) = entry(state, local) {
                match press {
                    Press::Pause => e.run.ctl.pause(true),
                    Press::Resume => e.run.ctl.pause(false),
                    _ => e.run.ctl.retry(),
                }
            }
        }
    }
}

/// One upload's bar, words and buttons; the button pressed, if one was.
fn draw_row(ui: &mut egui::Ui, theme: &Theme, e: &Entry) -> Option<Press> {
    let mut pressed = None;
    let small = widgets::ButtonSize::Small;
    if e.cancelling {
        ui.label(RichText::new(t("files.uploading.cancelling")).size(theme.font_size_small).color(theme.text_muted()));
        return None;
    }
    match &e.after {
        After::Uploading => {
            widgets::progress_bar(ui, theme, e.run.fraction(), None);
            let color = match e.run.phase {
                Phase::Waiting { .. } | Phase::NoRoom { .. } | Phase::Reconnecting { .. } | Phase::Stuck { .. } => theme.warning(),
                Phase::Failed { .. } => theme.danger(),
                _ => theme.text_secondary(),
            };
            ui.label(RichText::new(e.run.words()).size(theme.font_size_small).color(color));
            ui.horizontal(|ui| {
                match e.run.phase {
                    Phase::Hashing | Phase::Sending | Phase::Reconnecting { .. } => {
                        if widgets::Button::secondary(t("files.uploading.pause")).size(small).hint("files.uploading.pause_hint").show(ui, theme) {
                            pressed = Some(Press::Pause);
                        }
                    }
                    Phase::Paused | Phase::Waiting { .. } => {
                        if widgets::Button::primary(t("files.uploading.resume")).size(small).hint("files.uploading.resume_hint").show(ui, theme) {
                            pressed = Some(Press::Resume);
                        }
                    }
                    Phase::NoRoom { .. } | Phase::Stuck { .. } => {
                        if widgets::Button::primary(t("files.uploading.retry")).size(small).hint("files.uploading.retry_hint").show(ui, theme) {
                            pressed = Some(Press::Retry);
                        }
                    }
                    _ => {}
                }
                if widgets::Button::secondary(t("common.cancel")).size(small).hint("files.uploading.cancel_upload_hint").show(ui, theme) {
                    pressed = Some(Press::Cancel);
                }
            });
        }
        After::Publishing { .. } => {
            // The same words as the run's own once it is done (upload_run.rs), for one being published.
            let words = if e.record.attach.is_some() { t("files.uploading.adding") } else { t("files.upload_run.done") };
            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()));
            if widgets::Button::secondary(t("common.cancel")).size(small).hint("files.uploading.cancel_publish_hint").show(ui, theme) {
                pressed = Some(Press::Cancel);
            }
        }
        After::NotPublished { words, .. } => {
            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.warning()));
            ui.horizontal(|ui| {
                let again = if e.record.attach.is_some() {
                    widgets::Button::primary(t("files.uploading.add_to_item")).hint("files.uploading.add_to_item_hint")
                } else {
                    widgets::Button::primary(t("files.uploading.publish")).hint("files.uploading.publish_hint")
                };
                if again.size(small).show(ui, theme) {
                    pressed = Some(Press::Publish);
                }
                if widgets::Button::secondary(t("common.cancel")).size(small).hint("files.uploading.cancel_uploaded_hint").show(ui, theme) {
                    pressed = Some(Press::Cancel);
                }
            });
        }
    }
    pressed
}
