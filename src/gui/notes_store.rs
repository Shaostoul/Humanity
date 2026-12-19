//! Your notes: the desktop Notes page's notes, kept encrypted on this device (kept since 2026-10-24,
//! encrypted since 2026-12-17, BUG-533, GitHub issue 4). The page is src/gui/pages/notes.rs.
//!
//! WHY ENCRYPTED. Until 2026-12-17 every note was kept in plain text in `personal.json` beside
//! config.json, so anyone who could read the data folder (another account on the computer, a
//! backup, a synced folder) read them without the identity, while everything else private on the
//! desktop was sealed. They are now kept the way the app keeps its other private things
//! (sealed_file): `<data folder>/notes/<hash>.notes`, AES-256-GCM under BLAKE3
//! `derive_key("hum/notes/v1", seed)` (docs/reference/cryptography.md, "Your notes"). Inside, JSON
//! `{"v": 1, "notes": [...]}`. `personal.json` is no longer read or written, with no migration
//! (CLAUDE.md, no backwards compatibility before v1.0): an old one is left where it is, untouched.
//!
//! WHEN. Read the first frame the page draws with the identity unlocked (and again if the identity
//! changes: a restored recovery phrase is someone else's file); written on the frame the notes
//! changed, once per change (a write that fails is not retried every frame, and the page says the
//! notes are not saved and why). Locked, nothing can be read or written and the page says so.
//!
//! NOTE IDS. A new note takes the next id after the highest one read (BUG-532): counted from 1 at
//! every start, the first new note shared id 1 with a kept note, the page opened and edited the
//! kept note in its place, and Delete removed both.
//!
//! Test builds never read or write the person's real file: `sync` and `save_if_changed` only mark
//! the notes ready under a test, and the tests drive the `_at` functions on a folder of their own.

use std::path::{Path, PathBuf};

use humanity_core::sealed_file::{self, Problem};
use serde::{Deserialize, Serialize};

use crate::gui::{GuiNote, GuiState};

/// The key-derivation domain of the file's key.
const FILE_KEY_DOMAIN: &str = "hum/notes/v1";
/// The record's version.
const BODY_VERSION: u32 = 1;

/// One note as the file keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct NoteRec {
    id: u64,
    title: String,
    content: String,
    modified: u64,
}

/// What is sealed into the file.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Record {
    v: u32,
    #[serde(default)]
    notes: Vec<NoteRec>,
}

/// How the notes' file was read and written; the notes themselves are `state.tools.notes`.
#[derive(Debug, Default)]
pub struct Keep {
    /// The identity whose file was read; None before the first read (or while locked).
    loaded_for: Option<String>,
    /// The record's text as last read or written, so an unchanged frame writes nothing.
    last: Option<String>,
    /// Set when the file did not open as it was.
    pub problem: Option<Problem>,
    /// A write of this text failed, and why: tried once per change, not every frame.
    pub failed: Option<(String, String)>,
}

/// The unlocked identity: its key holder and its public key (hex). None while locked or before
/// an identity exists.
fn identity(state: &GuiState) -> Option<(crate::net::keys::IdentityKeys, String)> {
    let keys = state.identity.identity_keys.clone()?;
    let key = state.profile.profile_public_key.trim();
    (!key.is_empty()).then(|| (keys, key.to_lowercase()))
}

/// Whether the notes may be shown and changed now: the identity is unlocked and its file was read.
pub fn ready(state: &GuiState) -> bool {
    identity(state).is_some_and(|(_, key)| state.tools.notes_file.loaded_for.as_deref() == Some(key.as_str()))
}

/// The folder the files live in (beside config.json, so a portable install keeps its own).
fn dir() -> PathBuf {
    crate::config::AppConfig::config_path().with_file_name("notes")
}

fn path_in(dir: &Path, identity_hex: &str) -> PathBuf {
    sealed_file::path_in(dir, "notes", identity_hex, "notes")
}

fn record_text(notes: &[GuiNote]) -> String {
    let notes = notes.iter().map(|n| NoteRec { id: n.id, title: n.title.clone(), content: n.content.clone(), modified: n.modified }).collect();
    serde_json::to_string(&Record { v: BODY_VERSION, notes }).unwrap_or_default()
}

/// Put these notes in the state, and the next new note's id after the highest of them (never below
/// the counter already reached), so a new note never takes a kept note's id (BUG-532).
fn take_notes(state: &mut GuiState, notes: Vec<GuiNote>) {
    let next = notes.iter().map(|n| n.id.saturating_add(1)).max().unwrap_or(1);
    state.tools.notes_next_id = state.tools.notes_next_id.max(next);
    state.tools.notes = notes;
}

/// Read this identity's file in `dir` into the notes, once per identity.
pub(crate) fn sync_at(state: &mut GuiState, dir: &Path) {
    let Some((keys, me)) = identity(state) else { return };
    if state.tools.notes_file.loaded_for.as_deref() == Some(me.as_str()) {
        return;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    let (notes, problem) = match sealed_file::read_json::<Record>(&path_in(dir, &me), &key, |r| r.v == BODY_VERSION, "notes") {
        Ok(Some(r)) => (r.notes.into_iter().map(|n| GuiNote { id: n.id, title: n.title, content: n.content, modified: n.modified }).collect(), None),
        Ok(None) => (Vec::new(), None),
        Err(p) => (Vec::new(), Some(p)),
    };
    let last = Some(record_text(&notes));
    take_notes(state, notes);
    state.tools.notes_selected = None;
    state.tools.notes_file = Keep { loaded_for: Some(me), last, problem, failed: None };
}

/// What a save did.
#[derive(Debug, PartialEq, Eq)]
pub enum Save {
    Nothing,
    Written,
    Failed,
}

/// Write the notes to this identity's file in `dir` when they changed since the last read or write.
/// Nothing while locked, before the file was read, or after it could not be read.
pub(crate) fn save_if_changed_at(state: &mut GuiState, dir: &Path) -> Save {
    if !ready(state) || state.tools.notes_file.problem.as_ref().is_some_and(Problem::blocks_saving) {
        return Save::Nothing;
    }
    let Some((keys, me)) = identity(state) else { return Save::Nothing };
    let text = record_text(&state.tools.notes);
    if state.tools.notes_file.last.as_deref() == Some(text.as_str()) || state.tools.notes_file.failed.as_ref().is_some_and(|(t, _)| *t == text) {
        return Save::Nothing;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    match sealed_file::write(&path_in(dir, &me), &key, text.as_bytes()) {
        Ok(_) => {
            state.tools.notes_file.last = Some(text);
            state.tools.notes_file.failed = None;
            Save::Written
        }
        Err(e) => {
            log::warn!("[notes] your notes were not saved: {e}");
            state.tools.notes_file.failed = Some((text, e));
            Save::Failed
        }
    }
}

/// Read the person's file before the page draws. Under a test it only marks the notes ready for the
/// unlocked identity, touching no file (the notes already in memory stay, for the page snapshot).
pub fn sync(state: &mut GuiState) {
    if cfg!(test) {
        if let Some((_, me)) = identity(state) {
            if state.tools.notes_file.loaded_for.as_deref() != Some(me.as_str()) {
                let last = Some(record_text(&state.tools.notes));
                state.tools.notes_file = Keep { loaded_for: Some(me), last, ..Keep::default() };
            }
        }
        return;
    }
    sync_at(state, &dir());
}

/// Write the person's file after the page drew, when the notes changed. Never under a test.
pub fn save_if_changed(state: &mut GuiState) {
    if cfg!(test) {
        return;
    }
    save_if_changed_at(state, &dir());
}

#[cfg(test)]
#[path = "notes_store_tests.rs"]
mod tests;
