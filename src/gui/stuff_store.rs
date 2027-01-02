//! Your stuff: the things you own in real life, how many, and where each one is kept (2026-12-10,
//! docs/design/stuff.md rung 1). The records and the encrypted file that keeps them on this device;
//! the page is src/gui/pages/stuff.rs.
//!
//! WHY ENCRYPTED. A list of what someone owns and where each thing is kept is a map for a thief, and
//! what they lent to whom says who they know. It is the person's own and never sent anywhere, so it
//! is kept the way the app keeps its other private things (sealed_file), never in a plain
//! file: `<data folder>/stuff/<hash>.stuff`, AES-256-GCM under BLAKE3
//! `derive_key("hum/stuff/v1", seed)` (docs/reference/cryptography.md, "Your stuff"). Inside, JSON
//! `{"v": 1, "items": [...]}`.
//!
//! WHEN. Read the first frame the page draws with the identity unlocked (and again if the identity
//! changes: a restored recovery phrase is someone else's file); written on the frame the list
//! changed, once per change (a write that fails is not retried every frame, and the page says the
//! list is not saved and why). Locked, nothing can be read or written and the page says so.
//!
//! Test builds never read or write the person's real file: `sync` and `save_if_changed` only mark
//! the list ready under a test, and the tests drive the `_at` functions on a folder of their own.

use std::path::{Path, PathBuf};

use humanity_core::sealed_file::{self, Problem};
use serde::{Deserialize, Serialize};

use crate::gui::GuiState;

/// The key-derivation domain of the file's key.
const FILE_KEY_DOMAIN: &str = "hum/stuff/v1";
/// The record's version.
const BODY_VERSION: u32 = 1;
/// The longest name, model number, place and lent-to, in characters (the website's fields have the same
/// `maxlength`).
pub const NAME_MAX: usize = 120;
pub const MODEL_MAX: usize = 60;
pub const PLACE_MAX: usize = 120;
pub const LENT_MAX: usize = 120;
/// The longest notes, in characters.
pub const NOTES_MAX: usize = 2_000;
/// The most of one thing a count holds.
pub const COUNT_MAX: u32 = 1_000_000;

fn one() -> u32 {
    1
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

/// One thing you own. The fields are written in this order and empty ones (and a count of 1) are
/// left out, exactly as the website writes them (web/shared/stuff-store.js); both apps are held to
/// the same bytes by scripts/tests/fixtures/stuff-record-v1.json.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// 32 lowercase hex, made on the device that added it.
    pub id: String,
    pub name: String,
    /// The number on its label. Recalls are looked up by it (pages/stuff_recalls.rs).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    /// How many you have.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub count: u32,
    /// Where it is kept, in your own words ("garage, shelf 3").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub place: String,
    /// It gets used up (food, fuel, batteries) rather than lasting (tools, furniture).
    #[serde(default, skip_serializing_if = "is_false")]
    pub runs_out: bool,
    /// Who has it now, when you lent it out.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lent_to: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

/// Words kept: no control characters but line breaks and tabs in notes, at most `max` characters.
fn clean(text: &str, max: usize, lines: bool) -> String {
    text.chars().filter(|c| !c.is_control() || (lines && (*c == '\n' || *c == '\t'))).take(max).collect()
}

/// An item id: exactly 32 lowercase hex.
pub fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl Item {
    /// A new item named `name`, one of it, at `now`.
    pub fn new(name: &str, now: u64) -> Item {
        Item {
            id: crate::gui::mine_tasks::new_id(),
            name: clean(name, NAME_MAX, false),
            model: String::new(),
            count: 1,
            place: String::new(),
            runs_out: false,
            lent_to: String::new(),
            notes: String::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// The item as it may be kept: None when its id is not one. The words are clamped to the limits
    /// and the count to 0 ..= `COUNT_MAX`.
    pub fn clamped(self) -> Option<Item> {
        if !is_id(&self.id) {
            return None;
        }
        Some(Item {
            name: clean(&self.name, NAME_MAX, false),
            model: clean(&self.model, MODEL_MAX, false),
            count: self.count.min(COUNT_MAX),
            place: clean(&self.place, PLACE_MAX, false),
            lent_to: clean(&self.lent_to, LENT_MAX, false),
            notes: clean(&self.notes, NOTES_MAX, true),
            ..self
        })
    }

    /// The words a search looks in, lower-cased.
    pub fn matches(&self, needle_lower: &str) -> bool {
        needle_lower.is_empty()
            || [&self.name, &self.model, &self.place, &self.lent_to, &self.notes].iter().any(|w| w.to_lowercase().contains(needle_lower))
    }
}

/// What is sealed into the file.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Record {
    v: u32,
    #[serde(default)]
    items: Vec<Item>,
}

/// The list as GuiState keeps it: the items, whose file they came from, and how the last read and
/// write went.
#[derive(Debug, Default)]
pub struct Keep {
    /// The items, in the order they were added.
    pub items: Vec<Item>,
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
    /// Every distinct place written on an item, in the order first seen, for the page's quick picks.
    pub fn places(&self) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        for item in &self.items {
            let p = item.place.trim();
            if !p.is_empty() && !seen.iter().any(|s| s.eq_ignore_ascii_case(p)) {
                seen.push(p.to_string());
            }
        }
        seen
    }

    /// The items for an already-unlocked identity, never written anywhere (the page snapshots).
    pub fn in_memory_for(identity_hex: &str, items: Vec<Item>) -> Keep {
        let mut keep = Keep { items, loaded_for: Some(identity_hex.to_lowercase()), ..Keep::default() };
        keep.last = Some(record_text(&keep.items));
        keep
    }
}

/// The unlocked identity: its key holder and its public key (hex). None while locked or before
/// an identity exists.
fn identity(state: &GuiState) -> Option<(crate::net::keys::IdentityKeys, String)> {
    let keys = state.identity.identity_keys.clone()?;
    let key = state.profile.profile_public_key.trim();
    (!key.is_empty()).then(|| (keys, key.to_lowercase()))
}

/// Whether the list may be shown and changed now: the identity is unlocked and its file was read.
pub fn ready(state: &GuiState) -> bool {
    identity(state).is_some_and(|(_, key)| state.tools.stuff.loaded_for.as_deref() == Some(key.as_str()))
}

/// The folder the files live in (beside config.json, so a portable install keeps its own).
fn dir() -> PathBuf {
    crate::config::AppConfig::config_path().with_file_name("stuff")
}

fn path_in(dir: &Path, identity_hex: &str) -> PathBuf {
    sealed_file::path_in(dir, "stuff", identity_hex, "stuff")
}

fn record_text(items: &[Item]) -> String {
    serde_json::to_string(&Record { v: BODY_VERSION, items: items.to_vec() }).unwrap_or_default()
}

/// Read this identity's file in `dir` into the list, once per identity.
pub(crate) fn sync_at(state: &mut GuiState, dir: &Path) {
    let Some((keys, me)) = identity(state) else { return };
    if state.tools.stuff.loaded_for.as_deref() == Some(me.as_str()) {
        return;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    let (items, problem) = match sealed_file::read_json::<Record>(&path_in(dir, &me), &key, |r| r.v == BODY_VERSION, "stuff") {
        Ok(Some(r)) => (r.items.into_iter().filter_map(Item::clamped).collect(), None),
        Ok(None) => (Vec::new(), None),
        Err(p) => (Vec::new(), Some(p)),
    };
    let last = Some(record_text(&items));
    state.tools.stuff = Keep { items, loaded_for: Some(me), last, problem, failed: None };
}

/// What a save did.
#[derive(Debug, PartialEq, Eq)]
pub enum Save {
    Nothing,
    Written,
    Failed,
}

/// Write the list to this identity's file in `dir` when it changed since the last read or write.
/// Nothing while locked, before the file was read, or after it could not be read.
pub(crate) fn save_if_changed_at(state: &mut GuiState, dir: &Path) -> Save {
    if !ready(state) || state.tools.stuff.problem.as_ref().is_some_and(Problem::blocks_saving) {
        return Save::Nothing;
    }
    let Some((keys, me)) = identity(state) else { return Save::Nothing };
    let text = record_text(&state.tools.stuff.items);
    if state.tools.stuff.last.as_deref() == Some(text.as_str()) || state.tools.stuff.failed.as_ref().is_some_and(|(t, _)| *t == text) {
        return Save::Nothing;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    match sealed_file::write(&path_in(dir, &me), &key, text.as_bytes()) {
        Ok(_) => {
            state.tools.stuff.last = Some(text);
            state.tools.stuff.failed = None;
            Save::Written
        }
        Err(e) => {
            log::warn!("[stuff] your stuff was not saved: {e}");
            state.tools.stuff.failed = Some((text, e));
            Save::Failed
        }
    }
}

/// Read the person's file before the page draws. Under a test it only marks the list ready for the
/// unlocked identity, touching no file.
pub fn sync(state: &mut GuiState) {
    if cfg!(test) {
        if let Some((_, me)) = identity(state) {
            if state.tools.stuff.loaded_for.as_deref() != Some(me.as_str()) {
                let items = std::mem::take(&mut state.tools.stuff.items);
                state.tools.stuff = Keep::in_memory_for(&me, items);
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
#[path = "stuff_store_tests.rs"]
mod tests;
