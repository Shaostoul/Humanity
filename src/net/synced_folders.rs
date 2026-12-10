//! Synced folders (docs/design/synced-folders.md, rung 1, 2026-12-10): a folder kept the same on
//! every device signed in as the same person. The records, the path rules, the notes that carry
//! versions and manifests, the merge, and the encrypted file that keeps it all on this device. No
//! socket, no drawing and no folder on disk, so every rule here has a unit test
//! (`synced_folders_tests.rs`); the half that reads and writes the folders and the sockets is
//! src/engine/synced_folders.rs.
//!
//! WHY IT EXISTS. Asked for on 2026-12-10 so Claude's memory folder (which Claude Code keeps per
//! computer) stays the same on the operator's PC and his Linux laptop, and built general because the
//! Files page's sync was already wanted.
//!
//! HOW A CHANGE TRAVELS. As a sealed note to myself in my own mailbox, the way my own tasks travel
//! (gui/mine_tasks.rs): `[[hum:files:v1]]{...}`, signed by me, sealed to my own key, padded to the DM
//! buckets. A server holds padded sealed mail to my mailbox, never a file name or a byte of a file.
//!
//! THE MERGE, in one line: a version made on top of the one held replaces it; two made without
//! seeing each other keep both (the later keeps the name, the other becomes a conflict copy), an
//! edit always beats a deletion, and the same bytes on both sides are simply one file. Which
//! version was made on top of which is told exactly by each version's VERSION VECTOR (one counter
//! per device that changed the file, the technique Syncthing uses), never by a window of earlier
//! ids, so notes may arrive in any order, any number of times, after any number of changes. The
//! design document gives the reasons; [`decide`] is the rule.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use aes_gcm::{
    aead::{Aead, Generate, KeyInit, Nonce},
    Aes256Gcm,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};

use crate::net::dm_pq::CTL_FILES;

/// The most bytes of a file one part carries: base64 makes it 43,692 characters, which with the
/// longest path, the fullest version vector and the note's own words keeps a note under
/// [`NOTE_TEXT_MAX`] (the test `every_note_fits_once_escaped_even_at_the_limits` builds that note).
pub const PART_BYTES: usize = 32_768;
/// The most text one note carries, measured as the inner payload carries it (escaped as a JSON
/// string, [`escaped_len`]). With the inner payload's two keys and signature (about 12.3 KB) a note
/// then fits the largest padding bucket (65,536, `dm_pq::DM_PAD_BUCKETS`), as an organisation note
/// does, so no note's size stands out.
pub const NOTE_TEXT_MAX: usize = 50_000;
/// The most devices one version vector names. Each device that ever changed the file is one; a
/// person has a handful, and a device whose state starts over is a new one. Past this the smallest
/// counters are dropped ([`cap`]), which can only make a later version read as made apart (a
/// conflict copy), never as older.
pub const VV_MAX: usize = 64;
/// The longest path inside a folder, in bytes, and the longest single name in it.
pub const PATH_MAX: usize = 1024;
pub const NAME_PART_MAX: usize = 255;
/// The most names in a path (folders deep, the file included). A reading goes no deeper, so no file
/// it cannot see is ever held (and then taken for deleted).
pub const DEPTH_MAX: usize = 32;
/// The longest folder name a person gives, in characters.
pub const FOLDER_NAME_MAX: usize = 80;
/// Parts of a version still waiting for the rest are dropped after a week (the rest is sent
/// again by the next manifest exchange).
const PARTIAL_KEEP_MS: u64 = 7 * 24 * 3600 * 1000;
/// The prefix of every temporary or kept name this feature makes; never carried.
pub const OWN_PREFIX: &str = ".hum-sync";

/// BLAKE3 domain for the state file's key. Distinct from every other seed-derived key.
const FILE_KEY_DOMAIN: &str = "hum/synced-folders/v1";

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn one() -> u32 {
    1
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A folder id: exactly 32 lowercase hex.
pub fn is_folder_id(id: &str) -> bool {
    is_hex(id, 32)
}

/// 16 random bytes from the operating system, as hex (a folder id, a device id).
pub fn random_id() -> String {
    let mut bytes = [0u8; 16];
    if getrandom::fill(&mut bytes).is_err() {
        // No OS randomness (never seen on a desktop): the time and a hash still give an id no
        // other device picks by chance.
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        bytes.copy_from_slice(&blake3::hash(&nanos.to_le_bytes()).as_bytes()[..16]);
    }
    hex::encode(bytes)
}

// ---------------------------------------------------------------------------------------------
// Limits (data/synced_folders.toml)
// ---------------------------------------------------------------------------------------------

/// The limits a person can change in `data/synced_folders.toml` with any text editor; read again
/// at every scan, so a change takes effect within one scan, no restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Limits {
    /// Seconds between two readings of each folder.
    pub scan_seconds: u64,
    /// The largest file carried, in bytes.
    pub file_max_bytes: u64,
    /// The most files a folder carries.
    pub folder_max_files: usize,
    /// The most bytes a folder carries in all.
    pub folder_max_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { scan_seconds: 5, file_max_bytes: 1 << 20, folder_max_files: 2_000, folder_max_bytes: 16 << 20 }
    }
}

impl Limits {
    /// Read the limits from the file's text; anything missing or unreadable is the default, and
    /// each is held inside what the mailbox can carry (a scan at least every second and at most
    /// hourly, a file at most 8 MiB, a folder at most 100,000 files and 256 MiB).
    pub fn parse(text: &str) -> Limits {
        let raw: Limits = toml::from_str(text).unwrap_or_default();
        Limits {
            scan_seconds: raw.scan_seconds.clamp(1, 3_600),
            file_max_bytes: raw.file_max_bytes.clamp(1, 8 << 20),
            folder_max_files: raw.folder_max_files.clamp(1, 100_000),
            folder_max_bytes: raw.folder_max_bytes.clamp(1, 256 << 20),
        }
    }

    /// The limits in `data/synced_folders.toml`, or the defaults when it is not there.
    pub fn load() -> Limits {
        let path = humanity_core::storage::data_dir().join("synced_folders.toml");
        std::fs::read_to_string(path).map(|t| Limits::parse(&t)).unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------------------------

/// Is this file name one that is carried? Never this feature's own temporary and kept names, and
/// never another program's temporary ones (`*.tmp`, `*~`): those are half-written by design.
pub fn is_carried_name(name: &str) -> bool {
    !name.starts_with(OWN_PREFIX) && !name.ends_with(".tmp") && !name.ends_with('~')
}

/// Is `path` a path a folder may hold on every computer? Relative, `/`-separated, no `.` or `..`,
/// no name Windows cannot hold (its reserved names, a trailing dot or space, `<>:"|?*\` or a
/// control character), no name of this feature's own, each name at most [`NAME_PART_MAX`] bytes,
/// at most [`DEPTH_MAX`] names and the whole at most [`PATH_MAX`], and its file name one that is
/// carried. A note's paths are checked with this before anything is written, so no note can reach
/// outside its folder.
pub fn path_ok(path: &str) -> bool {
    if path.is_empty() || path.len() > PATH_MAX || path.split('/').count() > DEPTH_MAX {
        return false;
    }
    let mut last = "";
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.len() > NAME_PART_MAX || part.starts_with(OWN_PREFIX) {
            return false;
        }
        if part.chars().any(|c| c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '\\' | '|' | '?' | '*')) {
            return false;
        }
        if part.ends_with('.') || part.ends_with(' ') {
            return false;
        }
        // Windows reads a device name with spaces before its extension as the device too ("NUL .txt").
        let stem = part.split('.').next().unwrap_or("").trim_end_matches(' ').to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit());
        if reserved {
            return false;
        }
        last = part;
    }
    is_carried_name(last)
}

/// The file `path` (a checked folder path) names under `root`.
pub fn file_under(root: &Path, path: &str) -> PathBuf {
    let mut out = root.to_path_buf();
    for part in path.split('/') {
        out.push(part);
    }
    out
}

/// The name a conflict copy of `path` holding bytes whose hash is `hash` is kept under, beside it:
/// `notes/MEMORY.md` and `1a2b...` give `notes/MEMORY.conflict-1a2b3c4d.md`. Named by the bytes, not
/// by a version's id: the same bytes can reach a conflict as different versions (once as they were
/// made, once inside a conflict another device already settled), and every device must name them
/// the same way, so the copies themselves are one file everywhere. A name too long to take the tag
/// is shortened at its stem (its extension too, when that alone leaves no room), so the copy's name
/// still fits [`NAME_PART_MAX`] and its path [`PATH_MAX`]; a copy that still cannot be named is
/// never made, and then nothing is replaced ([`take_in`]).
pub fn conflict_path(path: &str, hash: &str) -> String {
    let (dir, name) = match path.rsplit_once('/') {
        Some((d, n)) => (format!("{d}/"), n),
        None => (String::new(), path),
    };
    let tag = format!(".conflict-{}", humanity_core::text::prefix(hash, 8));
    let (stem, mut ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem, format!(".{ext}")),
        _ => (name, String::new()),
    };
    let room = NAME_PART_MAX.min(PATH_MAX.saturating_sub(dir.len()));
    if tag.len() + ext.len() >= room {
        ext.clear();
    }
    let mut keep = room.saturating_sub(tag.len() + ext.len()).min(stem.len());
    while !stem.is_char_boundary(keep) {
        keep -= 1;
    }
    format!("{dir}{}{tag}{ext}", &stem[..keep])
}

/// Do two paths name the same file on a disk that ignores letter case (Windows, macOS)?
pub fn same_ignoring_case(a: &str, b: &str) -> bool {
    a != b && a.to_lowercase() == b.to_lowercase()
}

// ---------------------------------------------------------------------------------------------
// Versions and version vectors
// ---------------------------------------------------------------------------------------------

/// A version vector: for each device that changed the file (its id's first 16 hex), the counter of
/// its latest change. A version made on top of another carries every counter of that one, its own
/// device's raised; so one vector at least as large in every counter as another, and larger in
/// one, is a version made after seeing the other, and two each larger somewhere were made apart.
pub type Vv = BTreeMap<String, u64>;

/// This device's key in a version vector: the first 16 hex of its id.
pub fn vv_key(dev: &str) -> String {
    humanity_core::text::prefix(dev, 16).to_string()
}

/// Is `a` at least `b` in every counter (a device `a` does not name counts as 0)?
fn covers(a: &Vv, b: &Vv) -> bool {
    b.iter().all(|(k, n)| a.get(k).copied().unwrap_or(0) >= *n)
}

/// Every counter of either, the larger of the two.
pub fn merged(a: &Vv, b: &Vv) -> Vv {
    let mut out = a.clone();
    for (k, n) in b {
        let e = out.entry(k.clone()).or_insert(0);
        *e = (*e).max(*n);
    }
    out
}

/// Hold a vector to [`VV_MAX`] devices by dropping the smallest counters. A version whose vector
/// lost a counter can only read as made apart from one that names it (a conflict copy), never as
/// older, so no change is lost by it.
pub fn cap(mut vv: Vv) -> Vv {
    while vv.len() > VV_MAX {
        let Some(k) = vv.iter().min_by_key(|(k, n)| (**n, (*k).clone())).map(|(k, _)| k.clone()) else { break };
        vv.remove(&k);
    }
    vv
}

/// BLAKE3 of a file's bytes, as 64 hex.
pub fn hash_of(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// A version's id: the first 16 hex of BLAKE3 over what makes it the version it is, its vector
/// included (in key order), so two devices that settle the same conflict the same way make the same
/// id and each sees at once that the other holds it.
pub fn vid_of(path: &str, hash: &str, at: u64, deleted: bool, vv: &Vv) -> String {
    let counters: String = vv.iter().map(|(k, n)| format!("{k}={n},")).collect();
    let h = blake3::hash(format!("hum-synced-file-v1\n{path}\n{hash}\n{at}\n{}\n{counters}", deleted as u8).as_bytes());
    humanity_core::text::prefix(&h.to_hex(), 16).to_string()
}

/// One version of one file: its bytes' hash and size (none for a deletion), when it was made, its
/// version vector and its id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub path: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hash: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub size: u64,
    pub at: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deleted: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vv: Vv,
    pub vid: String,
}

impl Version {
    /// A version of `path` made at `at` with vector `vv`: these bytes' hash and size, or a deletion
    /// for `None`.
    pub fn new(path: &str, content: Option<(&str, u64)>, at: u64, vv: Vv) -> Version {
        let (hash, size, deleted) = match content {
            Some((h, s)) => (h.to_string(), s, false),
            None => (String::new(), 0, true),
        };
        let vid = vid_of(path, &hash, at, deleted, &vv);
        Version { path: path.to_string(), hash, size, at, deleted, vv, vid }
    }

    /// Does it read as a version may? Its path is one a folder may hold, a deletion carries no
    /// bytes and anything else a 64-hex hash, its vector names at most [`VV_MAX`] devices by 16 hex,
    /// and its id is the one its fields give.
    pub fn valid(&self) -> bool {
        let content_ok = if self.deleted { self.hash.is_empty() && self.size == 0 } else { is_hex(&self.hash, 64) };
        path_ok(&self.path)
            && content_ok
            && self.vv.len() <= VV_MAX
            && self.vv.keys().all(|k| is_hex(k, 16))
            && self.vid == vid_of(&self.path, &self.hash, self.at, self.deleted, &self.vv)
    }

    /// Does it hold the same bytes as `other` (both deletions, or the same hash)?
    pub fn same_content(&self, other: &Version) -> bool {
        self.deleted == other.deleted && self.hash == other.hash
    }

    /// The order two versions made apart are ranked in: the later, then the larger id, so every
    /// device picks the same one.
    fn rank(&self) -> (u64, &str) {
        (self.at, self.vid.as_str())
    }

    /// The bytes it holds, as [`Version::new`] takes them.
    fn content(&self) -> Option<(&str, u64)> {
        (!self.deleted).then_some((self.hash.as_str(), self.size))
    }
}

/// A version made on this device (`dev`): the file now holds `content` (its hash and size), or is
/// gone for `None`, seen at `at`. None when nothing changed. Its vector is the held one's with this
/// device's counter raised to at least one past it and at least the time in milliseconds (so a
/// device whose state was put back from an older copy still makes a later version, Syncthing's
/// rule), and its time is at least one past the held one's (a clock set back still ranks it later).
pub fn local_change(held: Option<&Version>, path: &str, content: Option<(&str, u64)>, at: u64, dev: &str) -> Option<Version> {
    let unchanged = match (held, content) {
        (None, None) => true,
        (None, Some(_)) => false,
        (Some(h), Some((hash, _))) => !h.deleted && h.hash == hash,
        (Some(h), None) => h.deleted,
    };
    if unchanged {
        return None;
    }
    let at = held.map_or(at, |h| at.max(h.at + 1));
    let mut vv = held.map(|h| h.vv.clone()).unwrap_or_default();
    let key = vv_key(dev);
    let next = vv.get(&key).map_or(1, |n| n + 1).max(at);
    vv.insert(key, next);
    Some(Version::new(path, content, at, cap(vv)))
}

/// What taking in a version that arrived asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Take {
    /// Already held, or older than what is held (my own note coming back, a repeat, an old note):
    /// nothing.
    Nothing,
    /// Made after seeing what is held: written to the folder (removed, for a deletion) and held.
    Replace,
    /// Made apart from what is held: both devices settle it the same way into `settled` (the
    /// winner's bytes and time, both vectors merged, so it is newer than both). `write` when the
    /// winner is the version that arrived (its bytes go to the folder); `copy` names the conflict
    /// copy kept beside it of the loser's bytes, `mine` when the loser is what this device held.
    Settle { settled: Version, write: bool, copy: Option<(String, bool)> },
}

/// THE RULE for a version that arrived, against what this device holds for its path.
pub fn decide(held: Option<&Version>, v: &Version) -> Take {
    let Some(h) = held else { return Take::Replace };
    if h.vid == v.vid {
        return Take::Nothing;
    }
    let (held_covers, theirs_covers) = (covers(&h.vv, &v.vv), covers(&v.vv, &h.vv));
    if held_covers && !theirs_covers {
        return Take::Nothing;
    }
    if theirs_covers && !held_covers {
        return Take::Replace;
    }
    // Made apart (or, from a state file copied between computers, one vector for two versions).
    let vv = cap(merged(&h.vv, &v.vv));
    if v.same_content(h) {
        let later = if v.rank() > h.rank() { v } else { h };
        return Take::Settle { settled: Version::new(&h.path, h.content(), later.at, vv), write: false, copy: None };
    }
    let theirs_wins = match (v.deleted, h.deleted) {
        // An edit beats a deletion, whatever the times: a deletion only wins over what it saw.
        (true, false) => false,
        (false, true) => true,
        _ => v.rank() > h.rank(),
    };
    let (winner, loser) = if theirs_wins { (v, h) } else { (h, v) };
    let settled = Version::new(&h.path, winner.content(), winner.at, vv);
    // A deletion that loses leaves nothing to keep; an edit that loses is kept beside.
    let copy = (!loser.deleted).then(|| (conflict_path(&loser.path, &loser.hash), theirs_wins));
    Take::Settle { settled, write: theirs_wins, copy }
}

/// The version a conflict copy is kept as: its path and the bytes it holds, time 0 and no counters,
/// so every device that makes the same copy makes the same version, whichever version carried the
/// bytes to it (any change to it afterwards is newer than it everywhere).
pub fn copy_version(copy: &str, bytes: &[u8]) -> Version {
    Version::new(copy, Some((&hash_of(bytes), bytes.len() as u64)), 0, Vv::new())
}

// ---------------------------------------------------------------------------------------------
// Notes
// ---------------------------------------------------------------------------------------------

/// One part of a version: the version, which part this is of how many, and that part's bytes in
/// base64 (none for a deletion).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    #[serde(flatten)]
    pub version: Version,
    #[serde(default)]
    pub part: u32,
    #[serde(default = "one")]
    pub parts: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub data: String,
}

/// One line of a manifest: a path and the id of the version held for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Have {
    pub p: String,
    pub v: String,
}

/// A note's body: versions' parts (`files`), or a part of a manifest (`have`, covering the paths
/// from `from`, included, to `to`, not included; an open end has none).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub folder: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Part>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub have: Option<Vec<Have>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// The device that sent a manifest, so a device ignores its own coming back.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dev: String,
}

/// Does this DM text start with the marker? Such a text is never shown as a message, whether or
/// not the rest reads.
pub fn is_note(text: &str) -> bool {
    text.starts_with(CTL_FILES)
}

/// The parts that carry version `v` with these bytes (none for a deletion).
pub fn parts_of(v: &Version, bytes: &[u8]) -> Vec<Part> {
    if v.deleted || bytes.is_empty() {
        return vec![Part { version: v.clone(), part: 0, parts: 1, data: String::new() }];
    }
    let chunks: Vec<&[u8]> = bytes.chunks(PART_BYTES).collect();
    let parts = chunks.len() as u32;
    chunks
        .iter()
        .enumerate()
        .map(|(i, c)| Part { version: v.clone(), part: i as u32, parts, data: B64.encode(c) })
        .collect()
}

fn note_text(note: &Note) -> Option<String> {
    serde_json::to_string(note).ok().map(|json| format!("{CTL_FILES}{json}"))
}

/// How long `text` is once the inner payload carries it as a JSON string: each `"` and `\` takes
/// two bytes and each other control character six (`\u00XX`; serde_json writes `\n` and the
/// like in two, so this never counts short). [`NOTE_TEXT_MAX`] is held on this length, not the
/// raw one: a manifest is mostly quotes.
pub fn escaped_len(text: &str) -> usize {
    text.len() + text.bytes().map(|b| match b {
        b'"' | b'\\' => 1,
        0..=0x1f => 5,
        _ => 0,
    }).sum::<usize>()
}

fn fits(text: &str) -> bool {
    escaped_len(text) <= NOTE_TEXT_MAX
}

/// The notes that carry `parts` of folder `folder` (named `name`), as many parts in each as fit
/// [`NOTE_TEXT_MAX`]; a single part always fits.
pub fn version_notes(folder: &str, name: &str, parts: Vec<Part>) -> Vec<String> {
    let mut notes = Vec::new();
    let mut body = Note { folder: folder.to_string(), name: name.to_string(), ..Note::default() };
    for part in parts {
        body.files.push(part);
        let fits = note_text(&body).is_some_and(|t| fits(&t));
        if !fits && body.files.len() > 1 {
            let last = body.files.pop();
            notes.extend(note_text(&body));
            body.files = last.into_iter().collect();
        }
    }
    if !body.files.is_empty() {
        notes.extend(note_text(&body));
    }
    notes
}

/// The notes that carry folder `folder`'s manifest from device `dev`: `haves` sorted by path,
/// split into notes that each fit [`NOTE_TEXT_MAX`] and each say which paths they cover, so each
/// is read on its own. No paths still makes one note (it says "I hold nothing").
pub fn manifest_notes(folder: &str, name: &str, dev: &str, haves: &[Have]) -> Vec<String> {
    let mut groups: Vec<Vec<Have>> = vec![Vec::new()];
    let mut size = 0usize;
    // The note's own words besides its lines, escaped as the inner payload carries them: the
    // marker, the ids, the name (each character up to six bytes) and two bounds.
    let base = CTL_FILES.len() + 300 + 6 * name.len() + 2 * PATH_MAX;
    for h in haves {
        // {"p":"…","v":"…"}, each quote escaped: 25 bytes besides the path and the id.
        let line = escaped_len(&h.p) + h.v.len() + 26;
        if size + line + base > NOTE_TEXT_MAX && !groups.last().is_some_and(|g| g.is_empty()) {
            groups.push(Vec::new());
            size = 0;
        }
        size += line;
        if let Some(g) = groups.last_mut() {
            g.push(h.clone());
        }
    }
    let starts: Vec<Option<String>> = groups.iter().map(|g| g.first().map(|h| h.p.clone())).collect();
    let count = groups.len();
    groups
        .into_iter()
        .enumerate()
        .filter_map(|(i, have)| {
            let note = Note {
                folder: folder.to_string(),
                name: name.to_string(),
                have: Some(have),
                from: if i == 0 { None } else { starts[i].clone() },
                to: if i + 1 == count { None } else { starts[i + 1].clone() },
                dev: dev.to_string(),
                ..Note::default()
            };
            note_text(&note)
        })
        .collect()
}

/// The body of a note, checked: None for a text that is not a note, or whose body does not read
/// or names no folder. Parts that do not read as a version are left out, and so are manifest lines
/// whose path or id does not read.
pub fn parse_note(text: &str) -> Option<Note> {
    let json = text.strip_prefix(CTL_FILES)?;
    let mut note: Note = serde_json::from_str(json).ok()?;
    if !is_folder_id(&note.folder) {
        return None;
    }
    note.name = clean_name(&note.name);
    note.files.retain(|p| p.version.valid() && p.parts >= 1 && p.part < p.parts && (p.version.deleted == p.data.is_empty()));
    if let Some(have) = note.have.as_mut() {
        have.retain(|h| path_ok(&h.p) && is_hex(&h.v, 16));
    }
    Some(note)
}

/// A folder name as kept: no control characters, trimmed, at most [`FOLDER_NAME_MAX`] characters.
pub fn clean_name(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(FOLDER_NAME_MAX).collect::<String>().trim().to_string()
}

/// Is `path` inside a manifest part's bounds (`from` included, `to` not)?
pub fn in_bounds(path: &str, from: Option<&str>, to: Option<&str>) -> bool {
    from.is_none_or(|f| path >= f) && to.is_none_or(|t| path < t)
}

/// What another device's manifest part asks of this one: the paths whose current version to send
/// it (it holds another version, or none, of a file held here alive), and whether it holds a
/// version other than this device's anywhere (then this device sends its own manifest back, so
/// that device sends its version; whichever is older is simply ignored where it lands). The two
/// manifests at most once per few minutes each (the engine's ANSWER_EVERY) keep this from going
/// back and forth: once each side has taken in the other's newer versions, the ids agree.
pub fn answer_manifest(folder: &Folder, note: &Note) -> (Vec<String>, bool) {
    let Some(have) = note.have.as_ref() else { return (Vec::new(), false) };
    let theirs: BTreeMap<&str, &str> = have.iter().map(|h| (h.p.as_str(), h.v.as_str())).collect();
    let mut send = Vec::new();
    for (path, held) in &folder.files {
        if !in_bounds(path, note.from.as_deref(), note.to.as_deref()) {
            continue;
        }
        match theirs.get(path.as_str()) {
            Some(v) if *v == held.vid => {}
            Some(_) => send.push(path.clone()),
            // It holds nothing for a file deleted here: nothing to tell it.
            None if held.deleted => {}
            None => send.push(path.clone()),
        }
    }
    let differs = have.iter().any(|h| folder.files.get(&h.p).is_none_or(|held| held.vid != h.v));
    (send, differs)
}

/// The manifest lines for a folder: every file held, deletions included, by path.
pub fn haves_of(folder: &Folder) -> Vec<Have> {
    folder.files.iter().map(|(p, v)| Have { p: p.clone(), v: v.vid.clone() }).collect()
}

// ---------------------------------------------------------------------------------------------
// The folders and the state file
// ---------------------------------------------------------------------------------------------

/// What the Settings row says about a folder; worked out on this run, never saved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    /// Files too big to carry, or past the folder's limits (data/synced_folders.toml).
    pub too_big: Vec<String>,
    /// Paths not written because a kept one differs only in letter case and this disk ignores case.
    pub clashes: Vec<String>,
    /// Folders inside it that could not be read (a permission; at a drive's root, the system's own):
    /// their files are left as they are, never judged deleted.
    pub unreadable: Vec<String>,
    /// Changes not taken in because the conflict copy that must be kept first could not be made
    /// (its name cannot be held, or a different file already has it): nothing was replaced.
    pub not_taken: Vec<String>,
    /// A file that blocked another (a letter-case clash) was removed: ask my other devices again
    /// (the engine sends this folder's manifest, and they send what waited).
    pub ask_again: bool,
    /// The folder could not be read (missing, a permission), in the system's words. Nothing is
    /// judged deleted while this is set.
    pub error: Option<String>,
    /// Conflict copies made on this run.
    pub conflicts: usize,
    /// Files written or removed here for my other devices' changes, on this run.
    pub taken_in: usize,
}

/// One synced folder as this device holds it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    /// Where it is on this computer; empty while it is offered and not placed here.
    #[serde(default)]
    pub path: String,
    /// Not on this device (said by the person): its notes are ignored.
    #[serde(default, skip_serializing_if = "is_false")]
    pub declined: bool,
    /// Every file held, deletions included, by path: the version held for each.
    #[serde(default)]
    pub files: BTreeMap<String, Version>,
    /// Paths whose current version waits to go to my other devices, oldest first.
    #[serde(default)]
    pub outbox: Vec<String>,
    /// False until the first reading of the folder here: that reading takes the files already in
    /// it as versions made here, sends a manifest instead of every file, and until then nothing
    /// that arrives is written into it.
    #[serde(default)]
    pub scanned: bool,
    #[serde(skip)]
    pub status: Status,
}

impl Folder {
    /// Placed on this computer?
    pub fn placed(&self) -> bool {
        !self.path.is_empty() && !self.declined
    }

    /// Offered by another device and neither placed nor declined here?
    pub fn offered(&self) -> bool {
        self.path.is_empty() && !self.declined
    }

    /// Queue `path`'s current version to go (once).
    pub fn queue(&mut self, path: &str) {
        if !self.outbox.iter().any(|p| p == path) {
            self.outbox.push(path.to_string());
        }
    }

    /// The path that would hold `path` on a disk that ignores case, other than itself, if another
    /// file held alive differs from it only in letter case.
    pub fn case_clash(&self, path: &str) -> Option<&str> {
        self.files.iter().find(|(p, v)| !v.deleted && same_ignoring_case(p, path)).map(|(p, _)| p.as_str())
    }

    fn note_once(list: &mut Vec<String>, path: &str) {
        if !list.iter().any(|p| p == path) {
            list.push(path.to_string());
        }
    }

}

/// Parts of a version that arrived, waiting for the rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Partial {
    pub folder: String,
    pub version: Version,
    pub parts: Vec<Option<String>>,
    pub got_at: u64,
}

/// What is encrypted into the file.
#[derive(Default, Serialize, Deserialize)]
struct Body {
    #[serde(default)]
    dev: String,
    /// [`machine_tag`] of the computer and place the file was written at.
    #[serde(default)]
    machine: String,
    #[serde(default)]
    folders: Vec<Folder>,
    #[serde(default)]
    partial: Vec<Partial>,
}

/// Why the state kept on this device did not open as it was (the Settings row says so).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenProblem {
    /// The file was there but did not open: renamed aside to this path, and the folders start
    /// empty (each is added again; its files are all still in it).
    KeptAside(PathBuf),
    /// The file could not be read for a reason other than not being there, or could not be set
    /// aside: nothing is saved over it until the app starts again. Why, in the system's words.
    Unreadable(String),
}

/// The synced folders of one identity on this device.
pub struct Synced {
    /// None for state kept in memory only (tests, page snapshots): never written.
    path: Option<PathBuf>,
    key: [u8; 32],
    me: String,
    /// This device's own id (a manifest carries it, so its own manifest coming back is ignored).
    pub dev: String,
    pub folders: Vec<Folder>,
    partial: Vec<Partial>,
    problem: Option<OpenProblem>,
}

/// This computer and this state file's place, as 16 hex: the computer's name (or Linux's machine id)
/// and the file's own path. A state file that opens with another tag was copied from another
/// computer (or this one was renamed, or the data folder moved): it takes a new device id, since
/// two computers counting under one id in the version vectors would take one's edit for an older
/// version of the other's and write over it.
fn machine_tag(path: &Path) -> String {
    let name = std::env::var("COMPUTERNAME")
        .ok()
        .or_else(|| std::fs::read_to_string("/etc/machine-id").ok())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .unwrap_or_default();
    let h = blake3::hash(format!("hum-synced-machine
{}
{}", name.trim(), path.display()).as_bytes());
    humanity_core::text::prefix(&h.to_hex(), 16).to_string()
}

fn open_body(key: &[u8; 32], raw: &[u8]) -> Option<Body> {
    if raw.len() <= 12 {
        return None;
    }
    let (nonce, ct) = raw.split_at(12);
    let plain = Aes256Gcm::new(key.into()).decrypt(&Nonce::<Aes256Gcm>::try_from(nonce).ok()?, ct).ok()?;
    serde_json::from_slice::<Body>(&plain).ok()
}

/// Rename a file that does not open to `<name>.unreadable-<unix seconds>` beside it, so nothing is
/// ever written over it (the tasks file's own rule, gui/mine_tasks.rs).
fn set_aside(path: &Path) -> OpenProblem {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut aside = path.with_file_name(format!("{name}.unreadable-{secs}"));
    let mut n = 1;
    while aside.exists() {
        aside = path.with_file_name(format!("{name}.unreadable-{secs}-{n}"));
        n += 1;
    }
    match std::fs::rename(path, &aside) {
        Ok(()) => {
            log::warn!("[synced] the synced folders' state did not open; kept aside as {}", aside.display());
            OpenProblem::KeptAside(aside)
        }
        Err(e) => {
            log::warn!("[synced] the synced folders' state did not open and could not be set aside ({e}); not saving over it");
            OpenProblem::Unreadable(format!("could not be set aside: {e}"))
        }
    }
}

impl Synced {
    /// Load (or start empty) the synced folders of `identity_hex`, keyed by its seed, from its
    /// state file in `home` (the engine passes `<data folder>/synced`, beside config.json, so a
    /// portable install or `HUMANITY_DATA_DIR` keeps its own). The file's name is a hash of the
    /// identity, so a copied file names nobody.
    pub fn load(seed: &[u8], identity_hex: &str, home: &Path) -> Self {
        let tag = blake3::hash(format!("synced-folders\n{identity_hex}").as_bytes());
        let file = home.join(format!("{}.state", humanity_core::text::prefix(&tag.to_hex(), 24)));
        Self::load_at(seed, identity_hex, Some(file))
    }

    pub(crate) fn load_at(seed: &[u8], identity_hex: &str, path: Option<PathBuf>) -> Self {
        let mut s = Self {
            path,
            key: blake3::derive_key(FILE_KEY_DOMAIN, seed),
            me: identity_hex.to_string(),
            dev: random_id(),
            folders: Vec::new(),
            partial: Vec::new(),
            problem: None,
        };
        let Some(path) = s.path.clone() else { return s };
        let raw = match std::fs::read(&path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return s,
            Err(e) => {
                log::warn!("[synced] the synced folders' state could not be read ({e}); not saving over it");
                s.problem = Some(OpenProblem::Unreadable(e.to_string()));
                return s;
            }
        };
        match open_body(&s.key, &raw) {
            Some(body) => {
                if is_folder_id(&body.dev) && body.machine == machine_tag(&path) {
                    s.dev = body.dev;
                } else if is_folder_id(&body.dev) {
                    log::info!("[synced] the synced folders' state was written on another computer or at another place: this device takes a new id");
                }
                s.folders = body.folders;
                s.partial = body.partial;
            }
            None => s.problem = Some(set_aside(&path)),
        }
        s
    }

    /// State kept in memory only, never written (tests, page snapshots).
    pub fn in_memory(identity_hex: &str) -> Self {
        Self::load_at(&[0u8; 32], identity_hex, None)
    }

    /// Whose folders these are.
    pub fn identity(&self) -> &str {
        &self.me
    }

    pub fn problem(&self) -> Option<&OpenProblem> {
        self.problem.as_ref()
    }

    /// Persist: encrypt, then write crash-safely. Called after every change.
    pub fn save(&self) {
        let Some(path) = self.path.as_ref() else { return };
        if matches!(self.problem, Some(OpenProblem::Unreadable(_))) {
            return;
        }
        let body = Body { dev: self.dev.clone(), machine: machine_tag(path), folders: self.folders.clone(), partial: self.partial.clone() };
        let Ok(json) = serde_json::to_vec(&body) else { return };
        let cipher = Aes256Gcm::new((&self.key).into());
        let nonce = Nonce::<Aes256Gcm>::generate();
        let Ok(ct) = cipher.encrypt(&nonce, json.as_slice()) else { return };
        let mut out = Vec::with_capacity(12 + ct.len());
        out.extend_from_slice(nonce.as_slice());
        out.extend_from_slice(&ct);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = humanity_core::atomic_write::write_atomic(path, &out) {
            log::warn!("[synced] the synced folders' state was not saved: {e}");
        }
    }

    pub fn folder(&self, id: &str) -> Option<&Folder> {
        self.folders.iter().find(|f| f.id == id)
    }

    pub fn folder_mut(&mut self, id: &str) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|f| f.id == id)
    }

    /// A new folder made on this device, at `path`. Returns its id.
    pub fn add(&mut self, name: &str, path: &str) -> String {
        let id = random_id();
        self.folders.push(Folder { id: id.clone(), name: clean_name(name), path: path.to_string(), ..Folder::default() });
        id
    }

    /// A folder another device keeps, first heard of in a note: offered here until placed or
    /// declined. False when it was already known.
    pub fn offer(&mut self, id: &str, name: &str) -> bool {
        if self.folder(id).is_some() || !is_folder_id(id) {
            return false;
        }
        self.folders.push(Folder { id: id.to_string(), name: clean_name(name), ..Folder::default() });
        true
    }

    /// Place a folder (offered, or declined before) at `path` on this computer. Its first reading
    /// takes what is already there as versions made here.
    pub fn place(&mut self, id: &str, path: &str) -> bool {
        let Some(f) = self.folder_mut(id) else { return false };
        f.path = path.to_string();
        f.declined = false;
        f.scanned = false;
        f.files.clear();
        f.outbox.clear();
        f.status = Status::default();
        true
    }

    /// Stop syncing a folder on this device: every file stays where it is; what is held about it
    /// is forgotten and its notes are ignored from now on (it can be placed again later).
    pub fn decline(&mut self, id: &str) -> bool {
        let Some(f) = self.folder_mut(id) else { return false };
        f.path.clear();
        f.declined = true;
        f.scanned = false;
        f.files.clear();
        f.outbox.clear();
        f.status = Status::default();
        self.partial.retain(|p| p.folder != id);
        true
    }

    /// Add one part of a version that arrived. Returns the whole version's bytes once every part
    /// is here and they hash to the version's hash; a set whose bytes do not hash right is dropped.
    /// A single-part version comes straight back. Old partial sets are dropped on the way.
    pub fn join_part(&mut self, folder: &str, part: Part, now_ms: u64) -> Option<(Version, Vec<u8>)> {
        self.partial.retain(|p| now_ms.saturating_sub(p.got_at) < PARTIAL_KEEP_MS);
        let check = |v: &Version, bytes: Vec<u8>| {
            if v.deleted || hash_of(&bytes) == v.hash {
                Some((v.clone(), bytes))
            } else {
                log::warn!("[synced] a version of {} whose bytes did not match its hash was dropped", v.path);
                None
            }
        };
        if part.parts == 1 {
            let bytes = B64.decode(part.data.as_bytes()).ok()?;
            return check(&part.version, bytes);
        }
        let n = part.parts as usize;
        let i = self.partial.iter().position(|p| p.folder == folder && p.version.vid == part.version.vid && p.parts.len() == n);
        let i = match i {
            Some(i) => i,
            None => {
                self.partial.push(Partial { folder: folder.to_string(), version: part.version.clone(), parts: vec![None; n], got_at: now_ms });
                self.partial.len() - 1
            }
        };
        self.partial[i].parts[part.part as usize] = Some(part.data);
        if self.partial[i].parts.iter().any(|p| p.is_none()) {
            return None;
        }
        let whole = self.partial.remove(i);
        let mut bytes = Vec::with_capacity(whole.version.size as usize);
        for p in whole.parts.into_iter().flatten() {
            bytes.extend(B64.decode(p.as_bytes()).ok()?);
        }
        check(&whole.version, bytes)
    }

}

// ---------------------------------------------------------------------------------------------
// Taking in: what a reading of the folder, or a note, does to it
// ---------------------------------------------------------------------------------------------

/// A folder's files as the merge reads and writes them, by checked path. The engine's is the real
/// folder (src/engine/synced_folders.rs, which also keeps a copy of what it replaces); the tests'
/// is a map. On a disk that ignores letter case, a path names only a file whose name matches it
/// exactly: `notes.md` is not read, written over or removed for `Notes.md`.
pub trait Disk {
    /// The file's bytes, None when there is no file by exactly that name, or an error when that
    /// cannot be told (the folder is not there, a permission, a file held open): then nothing is
    /// judged from it.
    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, String>;
    /// Put these bytes at `path` (crash-safely), making folders on the way; an error when a file
    /// whose name differs only in letter case is there on a disk that ignores case.
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String>;
    /// Remove the file at `path`; one that is not there (by exactly that name) is fine.
    fn remove(&mut self, path: &str) -> Result<(), String>;
    /// Does this disk treat `A.md` and `a.md` as one file (Windows, macOS)?
    fn ignores_case(&self) -> bool;
}

/// Hold version `v` as the file's current version, and queue it to go when `send`.
fn hold(folder: &mut Folder, v: Version, send: bool) {
    let path = v.path.clone();
    folder.files.insert(path.clone(), v);
    if send {
        folder.queue(&path);
    }
}

/// Write a conflict copy and hold its version, queued to go (a device that settled the same
/// conflict made the same version, and ignores it). Fine when that path already holds these bytes
/// (the copy was made before); an error when its name cannot be held or a different file already
/// has it, and then the caller replaces nothing.
fn keep_copy(folder: &mut Folder, disk: &mut dyn Disk, copy: &str, bytes: &[u8]) -> Result<(), String> {
    if !path_ok(copy) {
        return Err(format!("the conflict copy's name {copy} cannot be held"));
    }
    let v = copy_version(copy, bytes);
    if let Some(held) = folder.files.get(copy).filter(|h| !h.deleted) {
        return if held.hash == v.hash { Ok(()) } else { Err(format!("{copy} already holds another file")) };
    }
    disk.write(copy, bytes)?;
    hold(folder, v, true);
    folder.status.conflicts += 1;
    Ok(())
}

/// Take in a whole version that arrived from my other device (its bytes already joined and
/// checked), at `now`, on this device `dev`. A change made here that no reading has caught yet is
/// taken in first, so it is judged against rather than written over. Anything that cannot be done
/// safely (the folder cannot be read, a letter-case clash, a conflict copy that cannot be made)
/// leaves the version not taken in, so the manifest exchange brings it again. True when anything
/// held changed (the caller saves).
pub fn take_in(folder: &mut Folder, v: Version, bytes: Vec<u8>, disk: &mut dyn Disk, now: u64, dev: &str) -> bool {
    let path = v.path.clone();
    // A disk that ignores case cannot hold this file beside a live one whose name differs only in
    // letter case: it waits, and is asked for again once that one is gone.
    if !v.deleted && disk.ignores_case() {
        if let Some(other) = folder.case_clash(&path) {
            log::warn!("[synced] {path} was not written: {other} differs from it only in letter case, and this disk ignores case");
            Folder::note_once(&mut folder.status.clashes, &path);
            return false;
        }
    }
    let on_disk = match disk.read(&path) {
        Ok(b) => b,
        Err(e) => {
            log::warn!("[synced] {path} was not taken in: {e}");
            return false;
        }
    };
    let content = on_disk.as_ref().map(|b| (hash_of(b), b.len() as u64));
    let mut changed = false;
    if let Some(local) = local_change(folder.files.get(&path), &path, content.as_ref().map(|(h, s)| (h.as_str(), *s)), now, dev) {
        hold(folder, local, true);
        changed = true;
    }
    let theirs_vid = v.vid.clone();
    let (settled, write, copy) = match decide(folder.files.get(&path), &v) {
        Take::Nothing => return changed,
        Take::Replace => (v, true, None),
        Take::Settle { settled, write, copy } => (settled, write, copy),
    };
    if let Some((copy_path, mine)) = copy {
        let copy_bytes = if mine { on_disk.clone().unwrap_or_default() } else { bytes.clone() };
        if let Err(e) = keep_copy(folder, disk, &copy_path, &copy_bytes) {
            log::warn!("[synced] {path} was not taken in: {e}");
            Folder::note_once(&mut folder.status.not_taken, &path);
            return changed;
        }
    }
    if write {
        let done = if settled.deleted { disk.remove(&path) } else { disk.write(&path, &bytes) };
        if let Err(e) = done {
            log::warn!("[synced] {path} was not {}: {e}", if settled.deleted { "removed" } else { "written" });
            return true;
        }
        folder.status.taken_in += 1;
        if settled.deleted && folder.status.clashes.iter().any(|c| same_ignoring_case(c, &path)) {
            folder.status.clashes.retain(|c| !same_ignoring_case(c, &path));
            folder.status.ask_again = true;
        }
    }
    folder.status.not_taken.retain(|p| p != &path);
    // A settled conflict is a version this device made: it goes, for a device that has not seen
    // the conflict yet (one that has made the same version ignores it). One that simply replaced
    // what was held came from my other devices, which have it.
    let send = settled.vid != theirs_vid;
    hold(folder, settled, send);
    true
}

/// One file a reading of the folder found: its path, its bytes' hash and size (None when it was
/// not judged this time: too big, past the folder's limits, written in the last moments, or not
/// readable just now), and when it was last changed (milliseconds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub path: String,
    pub content: Option<(String, u64)>,
    pub at: u64,
}

/// Take in a reading of the folder made at `now` on this device `dev`: each file whose bytes differ
/// from its current version is a version made here, and each file held alive that the reading did
/// not find at all is a deletion made here, unless it lies in one of the folders the reading could
/// not list (`unreadable`); each goes to my other devices. The first reading after the folder was
/// added or placed takes what is there without sending it (a manifest is sent instead). True when
/// anything held changed.
pub fn take_scan(folder: &mut Folder, listed: &[Listed], unreadable: &[String], now: u64, dev: &str) -> bool {
    let send = folder.scanned;
    let mut changed = !folder.scanned;
    folder.scanned = true;
    let found: std::collections::HashSet<&str> = listed.iter().map(|l| l.path.as_str()).collect();
    for l in listed {
        let Some((hash, size)) = l.content.as_ref() else { continue };
        if let Some(v) = local_change(folder.files.get(&l.path), &l.path, Some((hash, *size)), l.at, dev) {
            hold(folder, v, send);
            changed = true;
        }
    }
    let unseen = |p: &str| unreadable.iter().any(|d| p.strip_prefix(d.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')));
    let gone: Vec<String> = folder.files.iter().filter(|(p, v)| !v.deleted && !found.contains(p.as_str()) && !unseen(p)).map(|(p, _)| p.clone()).collect();
    for path in gone {
        if let Some(v) = local_change(folder.files.get(&path), &path, None, now, dev) {
            hold(folder, v, send);
            changed = true;
        }
    }
    changed
}

/// What one note did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arrival {
    /// Something held changed (the caller saves).
    pub changed: bool,
    /// It named a folder this device had not heard of: it is offered now.
    pub offered: bool,
    /// Send this folder's manifest: another device's manifest named versions other than mine (at
    /// most every few minutes, the engine's ANSWER_EVERY).
    pub send_manifest: bool,
    /// Send it now, whatever the last one's time: a file that blocked a version waiting (a letter-case
    /// clash) was removed, so my other devices send that version again (a rename by letter case
    /// alone then arrives within seconds).
    pub ask_now: bool,
}

/// Take in a note from my other device (already checked to be from me to me), for the folder on
/// `disk`, at `now`. A folder not heard of before is offered; one not placed here, or not read here
/// yet, ignores the note (the manifest exchange brings it again once it is).
pub fn take_note(s: &mut Synced, note: Note, disk: &mut dyn Disk, now: u64) -> Arrival {
    if s.offer(&note.folder, &note.name) {
        return Arrival { changed: true, offered: true, ..Arrival::default() };
    }
    let ready = s.folder(&note.folder).is_some_and(|f| f.placed() && f.scanned);
    if !ready {
        return Arrival::default();
    }
    if note.have.is_some() {
        if note.dev == s.dev {
            return Arrival::default();
        }
        let Some(folder) = s.folder_mut(&note.folder) else { return Arrival::default() };
        let (send, differs) = answer_manifest(folder, &note);
        let changed = !send.is_empty();
        for path in send {
            folder.queue(&path);
        }
        return Arrival { changed, send_manifest: differs, ..Arrival::default() };
    }
    // Any part changes what is held (a part kept to wait for the rest, or a whole version).
    let mut changed = !note.files.is_empty();
    let mut wholes = Vec::new();
    for part in note.files {
        if let Some(whole) = s.join_part(&note.folder, part, now) {
            wholes.push(whole);
        }
    }
    let dev = s.dev.clone();
    let Some(folder) = s.folder_mut(&note.folder) else { return Arrival::default() };
    for (v, bytes) in wholes {
        changed |= take_in(folder, v, bytes, disk, now, &dev);
    }
    let ask_now = std::mem::take(&mut folder.status.ask_again);
    Arrival { changed, ask_now, ..Arrival::default() }
}

/// The parts that carry `path`'s current version, its bytes read from `disk`: None when the file
/// on disk no longer holds that version (a reading will make a new one, which goes instead), an
/// error when the folder cannot be read just now (it stays queued).
pub fn current_parts(folder: &Folder, path: &str, disk: &dyn Disk) -> Result<Option<Vec<Part>>, String> {
    let Some(held) = folder.files.get(path) else { return Ok(None) };
    if held.deleted {
        return Ok(Some(parts_of(held, &[])));
    }
    let Some(bytes) = disk.read(path)? else { return Ok(None) };
    Ok((hash_of(&bytes) == held.hash).then(|| parts_of(held, &bytes)))
}

#[cfg(test)]
#[path = "synced_folders_tests.rs"]
mod tests;
