//! The Profile page's sections kept on this device only: Body & Measurements, Private Notes and
//! the Interests tags (BUG-427, 2026-11-28). No drawing: the sections are pages/profile.rs.
//!
//! WHY. Until this, both lived only in `GuiState`: every measurement and every private note was
//! gone when the app closed, while the Notes section said "These notes are stored locally". The
//! website's Profile page keeps the same boxes in this browser (web/pages/profile-app.js,
//! localStorage `humanity_profile_full_v1`), and says they are never transmitted. Here they are
//! the person's own and never sent anywhere, so they are kept encrypted where the app keeps its
//! other private things (the rule of src/gui/orgs_store.rs and src/gui/mine_tasks.rs), never in a
//! plain file: a measurement or a note can be as private as a medical record.
//!
//! WHERE THEY LIVE. One encrypted file per identity, `<data folder>/profile/<hash>.private`
//! (beside config.json, so a portable install or `HUMANITY_DATA_DIR` keeps its own), written
//! crash-safely (`humanity_core::atomic_write::write_atomic`): AES-256-GCM with a random 96-bit
//! nonce per save, under BLAKE3 `derive_key("hum/profile-private/v1", seed)` (its own domain,
//! docs/reference/cryptography.md, "The Profile's private sections"), the file named by 24 hex of
//! BLAKE3(`profile-private\n{identity}`). That name holds no name or key in plain sight, but anyone
//! who already has the public key (it is public: every server a person uses shows it) can work it
//! out and so tell whose file it is; what is inside opens for no one without the seed.
//! Inside, JSON `{"v": 1, "notes": "...", "body": {"height": "...", ...}, "interests": [...]}`.
//!
//! A WRITE THAT FAILS (a full disk, a folder that cannot be made) is tried once per change, not
//! every frame, and the section says on the page that its words are not saved and why
//! (`Keep::write_error`), until a later write of a changed record succeeds.
//!
//! WHEN. Read the first frame a private section is drawn with the identity unlocked (and again if
//! the identity changes: a restored recovery phrase is someone else's file); written on the frame
//! the words change, as Notes and Calendar are (gui/personal_store.rs). Locked, nothing can be read
//! or written, and the page draws the boxes read-only with a line saying why.
//!
//! A FILE THAT DOES NOT OPEN IS NEVER WRITTEN OVER (the rule of src/gui/mine_tasks.rs): it is
//! renamed aside to `<name>.unreadable-<unix seconds>` and the page says so; one that cannot be read
//! at all keeps this session from saving.
//!
//! Test builds never read or write the person's real file: `sync` and `save_if_changed` only mark
//! the sections ready under a test, and the tests drive the `_at` functions on a folder of their own.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, Generate, KeyInit, Nonce};
use aes_gcm::Aes256Gcm;

use crate::gui::GuiState;

/// The key-derivation domain of the file's key.
const FILE_KEY_DOMAIN: &str = "hum/profile-private/v1";
/// The body's version.
const BODY_VERSION: u32 = 1;

/// The private record as saved.
#[derive(serde::Serialize, serde::Deserialize, Default, PartialEq, Debug)]
struct Record {
    v: u32,
    #[serde(default)]
    notes: String,
    /// Body & Measurements, by field (`body_fields!`'s names); an empty field is left out.
    #[serde(default)]
    body: BTreeMap<String, String>,
    /// The Interests section's tags, in the order added (the website keeps its interests on the
    /// device too, never sent).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    interests: Vec<String>,
}

/// Each Body & Measurements field: its name in the file and its `GuiState` field.
macro_rules! body_fields {
    ($($name:literal => $field:ident),* $(,)?) => {
        fn body_of(state: &GuiState) -> BTreeMap<String, String> {
            let mut m = BTreeMap::new();
            $(if !state.$field.is_empty() { m.insert($name.to_string(), state.$field.clone()); })*
            m
        }
        fn set_body(state: &mut GuiState, m: &BTreeMap<String, String>) {
            $(state.$field = m.get($name).cloned().unwrap_or_default();)*
        }
    };
}
body_fields! {
    "height" => profile_height,
    "weight" => profile_weight,
    "eye_color" => profile_eye_color,
    "blood_type" => profile_blood_type,
    "hair_color" => profile_hair_color,
    "hair_length" => profile_hair_length,
    "hair_style" => profile_hair_style,
    "hair_texture" => profile_hair_texture,
    "neck" => profile_neck,
    "shoulders" => profile_shoulders,
    "chest" => profile_chest,
    "waist" => profile_waist,
    "hips" => profile_hips,
    "thighs" => profile_thighs,
    "inseam" => profile_inseam,
    "shoe_size" => profile_shoe_size,
    "shirt_size" => profile_shirt_size,
    "pants_size" => profile_pants_size,
}

/// Why the file on disk could not be used this run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// It did not open (damaged, or another identity's) and was renamed to this path; the
    /// sections started empty and save to a new file.
    KeptAside(PathBuf),
    /// It could not be read or set aside; nothing is saved this session.
    Unreadable(String),
}

/// What the app keeps about the private sections' file (`GuiState::private_profile`).
#[derive(Default)]
pub struct Keep {
    /// The identity (public key hex) whose file the sections hold, once read.
    loaded_for: Option<String>,
    /// The record text last read or written, so an unchanged frame writes nothing.
    last: Option<String>,
    problem: Option<Problem>,
    /// The record text whose write failed, and why: not tried again until the words change.
    failed: Option<(String, String)>,
}

impl Keep {
    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }
    /// Why the last write of the sections failed, while their words are not saved.
    pub fn write_error(&self) -> Option<&str> {
        self.failed.as_ref().map(|(_, why)| why.as_str())
    }
    /// For a page test: the last write failed for `why`.
    #[cfg(test)]
    pub(crate) fn fail_for_tests(&mut self, why: &str) {
        self.failed = Some((String::new(), why.to_string()));
    }
}

/// What a `save_if_changed_at` call did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Save {
    /// Nothing to write: not ready, unchanged, or this very record already failed to write.
    Nothing,
    Written,
    Failed,
}

/// The record of the sections as they stand, as the JSON text the file holds.
pub(crate) fn record_text(state: &GuiState) -> String {
    let r = Record { v: BODY_VERSION, notes: state.profile_private_notes.clone(), body: body_of(state), interests: state.profile_interests.clone() };
    serde_json::to_string(&r).unwrap_or_default()
}

/// Put what a record holds into the sections (every field, so a field the record lacks is empty).
fn apply(state: &mut GuiState, r: &Record) {
    state.profile_private_notes = r.notes.clone();
    set_body(state, &r.body);
    state.profile_interests = r.interests.clone();
}

/// The unlocked identity: its 32-byte seed and its public key (hex). None while locked or before
/// an identity exists.
fn identity(state: &GuiState) -> Option<(Vec<u8>, String)> {
    let seed = state.private_key_bytes.as_deref().filter(|s| s.len() == 32)?.to_vec();
    let key = state.profile_public_key.trim();
    (!key.is_empty()).then(|| (seed, key.to_lowercase()))
}

/// Whether the sections may be written now: the identity is unlocked and its file was read.
pub fn ready(state: &GuiState) -> bool {
    identity(state).is_some_and(|(_, key)| state.private_profile.loaded_for.as_deref() == Some(key.as_str()))
}

/// The folder the files live in (beside config.json).
fn dir() -> PathBuf {
    crate::config::AppConfig::config_path().with_file_name("profile")
}

/// This identity's file in `dir`.
pub(crate) fn path_in(dir: &Path, identity_hex: &str) -> PathBuf {
    let tag = blake3::hash(format!("profile-private\n{identity_hex}").as_bytes());
    dir.join(format!("{}.private", humanity_core::text::prefix(&tag.to_hex(), 24)))
}

fn seal(seed: &[u8], text: &str) -> Option<Vec<u8>> {
    let key = blake3::derive_key(FILE_KEY_DOMAIN, seed);
    let nonce = Nonce::<Aes256Gcm>::generate();
    let ct = Aes256Gcm::new((&key).into()).encrypt(&nonce, text.as_bytes()).ok()?;
    let mut bytes = nonce.as_slice().to_vec();
    bytes.extend_from_slice(&ct);
    Some(bytes)
}

fn open(seed: &[u8], raw: &[u8]) -> Option<Record> {
    if raw.len() <= 12 {
        return None;
    }
    let key = blake3::derive_key(FILE_KEY_DOMAIN, seed);
    let (nonce, ct) = raw.split_at(12);
    let plain = Aes256Gcm::new((&key).into()).decrypt(&Nonce::<Aes256Gcm>::try_from(nonce).ok()?, ct).ok()?;
    serde_json::from_slice::<Record>(&plain).ok().filter(|r| r.v == BODY_VERSION)
}

fn set_aside(path: &Path) -> Problem {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let aside = path.with_file_name(format!("{name}.unreadable-{secs}"));
    match std::fs::rename(path, &aside) {
        Ok(()) => {
            log::warn!("[profile] the private profile file did not open; kept aside as {}", aside.display());
            Problem::KeptAside(aside)
        }
        Err(e) => {
            log::warn!("[profile] the private profile file did not open and could not be set aside ({e}); not saving over it");
            Problem::Unreadable(e.to_string())
        }
    }
}

/// Read this identity's file in `dir` into the sections, once per identity: what is there opens
/// into every field (an absent file is an empty start); a file that does not open is set aside.
pub(crate) fn sync_at(state: &mut GuiState, dir: &Path) {
    let Some((seed, key)) = identity(state) else { return };
    if state.private_profile.loaded_for.as_deref() == Some(key.as_str()) {
        return;
    }
    let path = path_in(dir, &key);
    let mut problem = None;
    let record = match std::fs::read(&path) {
        Ok(raw) => open(&seed, &raw).unwrap_or_else(|| {
            problem = Some(set_aside(&path));
            Record::default()
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Record::default(),
        Err(e) => {
            log::warn!("[profile] the private profile file could not be read: {e}");
            problem = Some(Problem::Unreadable(e.to_string()));
            Record::default()
        }
    };
    apply(state, &record);
    state.private_profile = Keep { loaded_for: Some(key), last: Some(record_text(state)), problem, failed: None };
}

/// Write the sections to this identity's file in `dir` when they changed since the last read or
/// write. Nothing while locked, before the file was read, or after it could not be read.
pub(crate) fn save_if_changed_at(state: &mut GuiState, dir: &Path) -> Save {
    if !ready(state) || matches!(state.private_profile.problem, Some(Problem::Unreadable(_))) {
        return Save::Nothing;
    }
    let Some((seed, key)) = identity(state) else { return Save::Nothing };
    let text = record_text(state);
    // Unchanged since the last write, or this same record already failed: once per change, not
    // every frame (it re-encrypted, retried and warned every frame until 2026-11-28).
    if state.private_profile.last.as_deref() == Some(text.as_str())
        || state.private_profile.failed.as_ref().is_some_and(|(t, _)| *t == text)
    {
        return Save::Nothing;
    }
    let Some(bytes) = seal(&seed, &text) else { return Save::Nothing };
    let path = path_in(dir, &key);
    let made = std::fs::create_dir_all(dir).map_err(|e| e.to_string());
    match made.and_then(|()| humanity_core::atomic_write::write_atomic(&path, &bytes)) {
        Ok(()) => {
            state.private_profile.last = Some(text);
            state.private_profile.failed = None;
            Save::Written
        }
        Err(e) => {
            log::warn!("[profile] could not save the private profile file: {e}");
            state.private_profile.failed = Some((text, e.to_string()));
            Save::Failed
        }
    }
}

/// Read the person's file before a private section draws (see the module notes). Under a test it
/// only marks the sections ready for the unlocked identity, touching no file.
pub fn sync(state: &mut GuiState) {
    if cfg!(test) {
        if let Some((_, key)) = identity(state) {
            if state.private_profile.loaded_for.as_deref() != Some(key.as_str()) {
                state.private_profile = Keep { loaded_for: Some(key), last: Some(record_text(state)), problem: None, failed: None };
            }
        }
        return;
    }
    sync_at(state, &dir());
}

/// Write the person's file after a private section drew, when its words changed. Never under a test.
pub fn save_if_changed(state: &mut GuiState) {
    if cfg!(test) {
        return;
    }
    save_if_changed_at(state, &dir());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let d = std::env::temp_dir().join(format!("hum-profile-private-{tag}-{nanos}"));
        std::fs::create_dir_all(&d).expect("a test folder");
        d
    }

    /// A FILE SEALED BEFORE A LIBRARY UPGRADE STILL OPENS (2026-12-06, the cryptography upgrade):
    /// nonce(12) || AES-256-GCM under BLAKE3 derive_key("hum/profile-private/v1", seed), made by
    /// Node's own AES-GCM and the vendored BLAKE3, not by this crate.
    #[test]
    fn a_frozen_private_profile_opens() {
        let raw = hex::decode("606162636465666768696a6b398d524829dfb5d7952f6477d7e78267f602e821caa7587a6f66f11a7f47d341b327955fa7e2c19d5bad6e666963b175f2a71943d430f72c40ed7ab62d85604a607d06453e083678d403eeeb7a7527968590a0bbcab9").unwrap();
        let r = open(&[7u8; 32], &raw).expect("the frozen file opens");
        assert_eq!(r.notes, "sealed before the upgrade");
        assert_eq!(r.body.get("height").map(String::as_str), Some("180 cm"));
        assert!(open(&[8u8; 32], &raw).is_none(), "another seed opens nothing");
    }

    fn unlocked(seed: u8, key: &str) -> GuiState {
        let mut s = GuiState::default();
        s.private_key_bytes = Some(vec![seed; 32]);
        s.profile_public_key = key.to_string();
        s
    }

    /// WHAT IS TYPED COMES BACK AFTER A RESTART (BUG-427): a private note and a measurement, saved,
    /// then a fresh app on the same identity reads them back; the file holds neither in plain text,
    /// and another identity's app opens nothing of them. Seen red 2026-11-28 with the record leaving
    /// the notes out: "the note comes back, left: \"\", right: \"Allergic to penicillin.\"".
    #[test]
    fn what_is_typed_comes_back_after_a_restart() {
        let dir = temp_dir("roundtrip");
        let mut a = unlocked(7, "abc123");
        sync_at(&mut a, &dir);
        assert!(ready(&a), "the sections are ready once the file is read");
        a.profile_private_notes = "Allergic to penicillin.".into();
        a.profile_inseam = "32 in".into();
        a.profile_interests = vec!["Beekeeping".into(), "Fire spinning".into()];
        save_if_changed_at(&mut a, &dir);

        let raw = std::fs::read(path_in(&dir, "abc123")).expect("the file was written");
        let shown = String::from_utf8_lossy(&raw);
        assert!(!shown.contains("penicillin") && !shown.contains("32 in") && !shown.contains("Beekeeping"), "the file is encrypted");

        let mut b = unlocked(7, "abc123");
        sync_at(&mut b, &dir);
        assert_eq!(b.profile_private_notes, "Allergic to penicillin.", "the note comes back");
        assert_eq!(b.profile_inseam, "32 in", "the measurement comes back");
        assert_eq!(b.profile_interests, vec!["Beekeeping".to_string(), "Fire spinning".to_string()], "the interests come back, in order");
        assert_eq!(b.private_profile.problem(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// LOCKED, NOTHING IS READ OR WRITTEN, and a file another identity saved is set aside, never
    /// written over, the sections starting empty.
    #[test]
    fn locked_nothing_moves_and_a_file_that_does_not_open_is_kept_aside() {
        let dir = temp_dir("aside");
        let mut locked = GuiState::default();
        locked.profile_public_key = "abc123".into();
        locked.profile_private_notes = "typed while locked".into();
        sync_at(&mut locked, &dir);
        save_if_changed_at(&mut locked, &dir);
        assert!(!ready(&locked), "locked is never ready");
        assert!(!path_in(&dir, "abc123").exists(), "nothing written while locked");

        let mut a = unlocked(1, "abc123");
        sync_at(&mut a, &dir);
        a.profile_private_notes = "Mine.".into();
        save_if_changed_at(&mut a, &dir);
        // The same file name opened with another seed (a damaged file reads the same way).
        let mut other = unlocked(2, "abc123");
        other.profile_private_notes = "left over".into();
        sync_at(&mut other, &dir);
        let Some(Problem::KeptAside(aside)) = other.private_profile.problem().cloned() else { panic!("set aside: {:?}", other.private_profile.problem()) };
        assert!(aside.exists() && !path_in(&dir, "abc123").exists(), "renamed aside, never written over");
        assert_eq!(other.profile_private_notes, "", "the sections start empty, nothing of the last identity left");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A restored recovery phrase is someone else: the sections are read again for the new identity.
    #[test]
    fn another_identity_reads_its_own_file() {
        let dir = temp_dir("switch");
        let mut s = unlocked(3, "aaa");
        sync_at(&mut s, &dir);
        s.profile_private_notes = "Ann's".into();
        save_if_changed_at(&mut s, &dir);
        s.private_key_bytes = Some(vec![4u8; 32]);
        s.profile_public_key = "bbb".into();
        assert!(!ready(&s), "not ready for the new identity until its file is read");
        sync_at(&mut s, &dir);
        assert_eq!(s.profile_private_notes, "", "Bob does not see Ann's notes");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A WRITE THAT FAILS IS TRIED ONCE PER CHANGE AND SAID (2026-11-28, the review of BUG-427):
    /// the folder cannot be made (a file stands where it would be), so the write fails; the same
    /// words are not tried again every frame, the reason is kept for the page, a change tries once
    /// more, and a write that then succeeds clears it. Seen red 2026-11-28 with the failure only
    /// logged: "the same words are not tried again, left: Failed, right: Nothing".
    #[test]
    fn a_write_that_fails_is_tried_once_per_change_and_said() {
        let base = temp_dir("fails");
        let blocked = base.join("profile");
        std::fs::write(&blocked, b"a file where the folder would be").expect("the blocking file");
        let mut s = unlocked(5, "ccc");
        sync_at(&mut s, &blocked);
        s.profile_private_notes = "Remember the seed order.".into();
        assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Failed, "the folder cannot be made");
        assert!(s.private_profile.write_error().is_some(), "the reason is kept for the page");
        assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Nothing, "the same words are not tried again");
        s.profile_private_notes.push_str(" Twice.");
        assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Failed, "a change tries once more");
        // The folder can be made again: the next change is written and the reason goes.
        std::fs::remove_file(&blocked).expect("unblocked");
        s.profile_private_notes.push_str(" Done.");
        assert_eq!(save_if_changed_at(&mut s, &blocked), Save::Written);
        assert!(s.private_profile.write_error().is_none(), "a write that succeeds clears it");
        let _ = std::fs::remove_dir_all(&base);
    }
}
