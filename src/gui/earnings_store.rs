//! Your earnings, kept: the encrypted file that holds what you earned, sold and paid on this device (2027-01-01,
//! docs/design/earnings.md, rung 1). The entries and the sums are `humanity_protocol::earnings`; the page is
//! src/gui/pages/earnings.rs.
//!
//! What somebody earns, and from whom, is nobody's business but theirs, so it is kept as the Stuff list is
//! (stuff_store.rs, which says when a list is read and written): `<data folder>/earnings/<hash>.earnings`, AES-256-GCM
//! under BLAKE3 `derive_key("hum/earnings/v1", seed)` (docs/reference/cryptography.md, "Your earnings"). Never sent.
//!
//! A file kept with an entry (a statement, a receipt) lies beside it, sealed with the same key, as
//! `<data folder>/earnings/proofs/<hash>.proof` ([`Proofs`]). It is deleted only after the list was written without it.
//!
//! Test builds never touch the person's real file: `sync` and `save_if_changed` only mark the list ready under a test,
//! and the tests drive the `_at` functions on a folder of their own.

use std::path::{Path, PathBuf};

use humanity_core::sealed_file::{self, Problem};
use humanity_protocol::earnings::{Entry, Kind, Proof, FILE_BYTES_MAX, MONEY};
use serde::{Deserialize, Serialize};

use crate::gui::GuiState;

/// The key-derivation domain of the file's key.
const FILE_KEY_DOMAIN: &str = "hum/earnings/v1";
/// The record's version.
const BODY_VERSION: u32 = 1;

/// What is sealed into the file.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Record {
    v: u32,
    #[serde(default)]
    items: Vec<Entry>,
}

/// The list as GuiState keeps it: the entries, whose file they came from, and how the last read and write went.
#[derive(Debug, Default)]
pub struct Keep {
    /// The entries, in the order they were added.
    pub items: Vec<Entry>,
    /// The identity whose file was read; None before the first read (or while locked).
    loaded_for: Option<String>,
    /// The record's text as last read or written, so an unchanged frame writes nothing.
    last: Option<String>,
    /// Set when the file did not open as it was.
    pub problem: Option<Problem>,
    /// A write of this text failed, and why: tried once per change, not every frame.
    pub failed: Option<(String, String)>,
}

impl Keep {
    /// The entries for an already-unlocked identity, never written anywhere (the page snapshots).
    pub fn in_memory_for(identity_hex: &str, items: Vec<Entry>) -> Keep {
        Keep { last: Some(record_text(&items)), items, loaded_for: Some(identity_hex.to_lowercase()), ..Keep::default() }
    }
}

/// A new entry of `day`, in the country's money until the person says otherwise. Which coins were sold is theirs to write.
pub fn new_entry(kind: Kind, day: String, zone: i32, now: u64) -> Entry {
    let unit = if kind == Kind::Sold { String::new() } else { MONEY.to_string() };
    Entry { id: crate::gui::mine_tasks::new_id(), kind, day, zone, unit, created_at: now, updated_at: now, ..Entry::default() }
}

/// The unlocked identity: its key holder and its public key (hex). None while locked or before an identity exists.
fn identity(state: &GuiState) -> Option<(crate::net::keys::IdentityKeys, String)> {
    let keys = state.identity.identity_keys.clone()?;
    let key = state.profile.profile_public_key.trim();
    (!key.is_empty()).then(|| (keys, key.to_lowercase()))
}

/// Whether the list may be shown and changed now: the identity is unlocked and its file was read.
pub fn ready(state: &GuiState) -> bool {
    identity(state).is_some_and(|(_, key)| state.tools.earnings.loaded_for.as_deref() == Some(key.as_str()))
}

/// The folder the files live in (beside config.json, so a portable install keeps its own).
fn dir() -> PathBuf {
    crate::config::AppConfig::config_path().with_file_name("earnings")
}

fn path_in(dir: &Path, identity_hex: &str) -> PathBuf {
    sealed_file::path_in(dir, "earnings", identity_hex, "earnings")
}

fn record_text(items: &[Entry]) -> String {
    serde_json::to_string(&Record { v: BODY_VERSION, items: items.to_vec() }).unwrap_or_default()
}

/// The files kept with the entries of one identity.
pub struct Proofs {
    key: [u8; 32],
    me: String,
    dir: PathBuf,
}

/// Why a file was not kept.
#[derive(Debug, PartialEq)]
pub enum NotKept {
    TooBig,
    Because(String),
}

impl Proofs {
    fn at(&self, id: &str) -> PathBuf {
        sealed_file::path_in(&self.dir, "earnings-proof", &format!("{}\n{id}", self.me), "proof")
    }

    /// Keep a sealed copy of the file at `from`. The original stays where it is.
    pub fn keep(&self, from: &Path) -> Result<Proof, NotKept> {
        let words = |e: std::io::Error| NotKept::Because(e.to_string());
        if std::fs::metadata(from).map_err(words)?.len() > FILE_BYTES_MAX {
            return Err(NotKept::TooBig);
        }
        let id = crate::gui::mine_tasks::new_id();
        // Its id is sealed in front of it, so that no kept file can be put in another's place.
        let plain = [id.as_bytes(), &std::fs::read(from).map_err(words)?].concat();
        sealed_file::write(&self.at(&id), &self.key, &plain).map_err(NotKept::Because)?;
        Ok(Proof { id, name: from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() })
    }

    /// What is in a kept file; None when it is not here or does not open.
    pub fn open(&self, id: &str) -> Option<Vec<u8>> {
        let mut plain = sealed_file::open(&self.key, &std::fs::read(self.at(id)).ok()?)?;
        plain.starts_with(id.as_bytes()).then(|| plain.split_off(id.len()))
    }
}

fn proofs_in(state: &GuiState, dir: &Path) -> Option<Proofs> {
    let (keys, me) = identity(state)?;
    Some(Proofs { key: keys.file_key(FILE_KEY_DOMAIN), me, dir: dir.join("proofs") })
}

/// The person's kept files; None while locked. A test has a folder of its own.
pub fn proofs(state: &GuiState) -> Option<Proofs> {
    proofs_in(state, &if cfg!(test) { std::env::temp_dir().join("hum-earnings-page") } else { dir() })
}

/// The kept files that stand in the record `before` and in no entry any more.
fn gone(before: &str, items: &[Entry]) -> Vec<String> {
    let was = serde_json::from_str::<Record>(before).map(|r| r.items).unwrap_or_default();
    was.iter().flat_map(|e| &e.files).filter(|f| !items.iter().any(|e| e.files.contains(f))).map(|f| f.id.clone()).collect()
}

/// Read this identity's file in `dir` into the list, once per identity.
pub(crate) fn sync_at(state: &mut GuiState, dir: &Path) {
    let Some((keys, me)) = identity(state) else { return };
    if state.tools.earnings.loaded_for.as_deref() == Some(me.as_str()) {
        return;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    let (items, problem) = match sealed_file::read_json::<Record>(&path_in(dir, &me), &key, |r| r.v == BODY_VERSION, "earnings") {
        Ok(Some(r)) => (r.items.into_iter().filter_map(Entry::clamped).collect(), None),
        Ok(None) => (Vec::new(), None),
        Err(p) => (Vec::new(), Some(p)),
    };
    let last = Some(record_text(&items));
    state.tools.earnings = Keep { items, loaded_for: Some(me), last, problem, failed: None };
}

/// Write the list to this identity's file in `dir` when it changed since the last read or write: true when it wrote.
/// Nothing while locked, before the file was read, or after it could not be read.
pub(crate) fn save_if_changed_at(state: &mut GuiState, dir: &Path) -> bool {
    if !ready(state) || state.tools.earnings.problem.as_ref().is_some_and(Problem::blocks_saving) {
        return false;
    }
    let Some((keys, me)) = identity(state) else { return false };
    let text = record_text(&state.tools.earnings.items);
    if state.tools.earnings.last.as_deref() == Some(text.as_str()) || state.tools.earnings.failed.as_ref().is_some_and(|(t, _)| *t == text) {
        return false;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    match sealed_file::write(&path_in(dir, &me), &key, text.as_bytes()) {
        Ok(_) => {
            let before = state.tools.earnings.last.replace(text).unwrap_or_default();
            for id in gone(&before, &state.tools.earnings.items) {
                if let Some(Err(e)) = proofs_in(state, dir).map(|p| std::fs::remove_file(p.at(&id))) {
                    log::warn!("[earnings] a file kept with a deleted entry stayed behind, sealed: {e}");
                }
            }
            state.tools.earnings.failed = None;
            true
        }
        Err(e) => {
            log::warn!("[earnings] the list was not saved: {e}");
            state.tools.earnings.failed = Some((text, e));
            false
        }
    }
}

/// Read the person's file before the page draws. Under a test it only marks the list ready for the unlocked identity,
/// touching no file.
pub fn sync(state: &mut GuiState) {
    if cfg!(test) {
        if let Some((_, me)) = identity(state) {
            if state.tools.earnings.loaded_for.as_deref() != Some(me.as_str()) {
                let items = std::mem::take(&mut state.tools.earnings.items);
                state.tools.earnings = Keep::in_memory_for(&me, items);
            }
        }
        return;
    }
    sync_at(state, &dir());
}

/// Write the person's file after the page drew, when the list changed. Never under a test.
pub fn save_if_changed(state: &mut GuiState) {
    if cfg!(test) {
        return;
    }
    save_if_changed_at(state, &dir());
}

#[cfg(test)]
#[path = "earnings_store_tests.rs"]
mod tests;
