//! The organisations an identity belongs to, kept on this device (docs/design/organisations.md,
//! section 3; rung 1, 2026-11-14). No drawing: the page is src/gui/pages/orgs.rs, the rules are
//! `humanity_protocol::org`.
//!
//! WHERE THEY LIVE. Encrypted files per identity in `<data folder>/orgs/` (beside config.json),
//! sealed by sealed_file: AES-256-GCM with a random 96-bit nonce per seal, under BLAKE3
//! `derive_key("hum/orgs/v1", seed)` (its own domain; docs/reference/cryptography.md,
//! "Organisations"), every name made from a hash of the identity (`orgs` its tag), so a copied file
//! names nobody and says nothing without the seed. The main file and the door's record are written
//! whole and crash-safely by `sealed_file::write`; a part is appended to, each record sealed by
//! `sealed_file::seal`. No server holds any of it.
//! - `<hash>.orgs`: JSON `{"v": 2, "outbox": [...]}`, the deliveries not sent yet (rung 2,
//!   `gui::org_mail::OutItem`).
//! - `<hash>.<org hash>.org`, ONE RECORD PER OBJECT (2026-12-09, BUG-494; X5 and section 6 of
//!   docs/reference/research/2026-12-08-org-round8/design.md v16: "each entry, turn and summary part
//!   is sealed and put once, when stored ... nothing ever rewrites the whole copy"): each object of
//!   that organisation sealed on its own (the carried shape of one object, `org::bundle_text`) and
//!   appended as `[4-byte big-endian length][sealed bytes]`, in the order stored. A record torn by a
//!   crash at the end is cut off at the next open; the objects before it stand.
//! - `<hash>.door`, THE DOOR'S RECORD (rung 0, gui/org_door.rs): passes given and held, switches,
//!   marks and named tags, its own file so it is saved even when the others cannot be (D5).
//! - `<hash>.answers`, THE ANSWERS to the organisations' events (rung 3e,
//!   `humanity_protocol::org_answers`): JSON `{"<org id>": [{"at", "event", "n", "say", "who"}]}`,
//!   written whole with the batch, only when an answer was kept since the last write.
//! - `<hash>.<chat hash>.say`, THE CHAT of one organisation (rung 3g, `humanity_protocol::org_chat`;
//!   gui/orgs_store_chat.rs): ONE RECORD PER LINE, appended and sealed like a part's objects, plus a
//!   small record each time I read the conversation (when, so the unread dot survives a restart).
//!   Nothing rewrites it.
//!
//! SAVED ONCE PER BATCH (BUG-494). [`OrgStore::flush`] appends the objects stored since the last
//! write (each once) and writes the small changing state (the main file and the door's record). The
//! person's own acts flush at once, so an entry is saved before it is sent (gui/pages/orgs.rs); a
//! mailbox page flushes before its read position is saved (engine/mailbox.rs: a note is never counted
//! read before it is kept); the delivery pump flushes after a 2-second quiet spell, or at most 10 s
//! after the first change so a stream that never pauses is still saved ([`OrgStore::flush_due`]);
//! dropping the store flushes. A join of 8,200 entries used to rewrite the whole copy after every
//! note (the website: 10.2 minutes of sealing, 143 GB written); one record per object writes about
//! the copy once (v16-store-parts: 204 MB).
//!
//! A FILE THAT DOES NOT OPEN IS NEVER WRITTEN OVER (the rule of sealed_file, shared by every private
//! store): it is renamed aside to `<name>.unreadable-<unix seconds>` and the page says so. A main
//! file of the earlier shape (`"v": 1`, every log inside) is one that does not open: kept aside,
//! never read (no compatibility code before v1.0).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use humanity_core::sealed_file::{self, Problem};
use humanity_protocol::object::Object;
use humanity_protocol::org;
use humanity_protocol::org_answers::Book;

use crate::gui::org_door::DoorRecord;
use crate::gui::org_mail::OutItem;

#[path = "orgs_store_chat.rs"]
mod chat;
pub use chat::ChatBook;

/// The key-derivation domain of the file's key.
const FILE_KEY_DOMAIN: &str = "hum/orgs/v1";
/// The main file's version (2: the logs moved out into one part per organisation, BUG-494).
const BODY_VERSION: u64 = 2;
/// A batch is written once no change came for this long (v16, X5: "a 2-second quiet spell")...
const QUIET: Duration = Duration::from_secs(2);
/// ...or this long after its first change, whichever is sooner (a stream with no quiet spell).
const AT_MOST: Duration = Duration::from_secs(10);
/// The largest record a part may hold (an object is at most a few hundred KB; a length past this is
/// a torn or foreign file).
const RECORD_MAX: usize = 16 * 1024 * 1024;

/// Every organisation log this identity keeps.
pub struct OrgStore {
    path: Option<PathBuf>,
    key: [u8; 32],
    logs: BTreeMap<String, Vec<Object>>,
    /// Deliveries not sent yet (rung 2), oldest first.
    outbox: Vec<OutItem>,
    /// Bumped on every change: the page refolds an organisation when it moves.
    version: u64,
    problem: Option<Problem>,
    /// The organisation door's record (gui/org_door.rs), saved to `<hash>.door`.
    door: DoorRecord,
    /// The answers to each organisation's events (rung 3e), saved to `<hash>.answers`.
    answers: BTreeMap<String, Book>,
    /// What changed since the last write (BUG-494): organisations with objects not yet on disk, the
    /// main file (the outbox), the door's record; and when the batch began and last grew.
    /// reuse: writes still owed, not a kept result: nothing is read back from them, and turning
    /// reuse off could only lose a change.
    dirty_orgs: BTreeSet<String>,
    /// How many of each organisation's objects its part holds (the log only grows, `org::merge`, so
    /// the rest are appended).
    saved: BTreeMap<String, usize>,
    /// reuse: a write still owed (the outbox changed), not a kept result.
    dirty_main: bool,
    /// reuse: a write still owed (the door's record changed), not a kept result.
    dirty_door: bool,
    /// reuse: a write still owed (an answer was kept), not a kept result.
    dirty_answers: bool,
    /// Each organisation's chat (rung 3g, gui/orgs_store_chat.rs), its records not yet on disk with it.
    chats: BTreeMap<String, ChatBook>,
    /// reuse: writes still owed (lines kept, a read marked), not a kept result.
    dirty_chats: BTreeSet<String>,
    /// Bumped when a chat changes (a line kept, a read marked), apart from `version`: a line changes
    /// no fold, so the folds are not made again for it.
    chat_version: u64,
    /// My own id (`did:hum:...`): my own lines (from another device of mine) are never unread.
    me_did: String,
    first_change: Option<Instant>,
    last_change: Option<Instant>,
    /// How many files the store has written, and how many bytes (a test reads them to prove a batch
    /// writes only what is new).
    writes: u64,
    bytes_written: u64,
}

/// Whether a main file's JSON is this version's shape (`{"v": 2, "outbox": [...]}`); an earlier
/// version's is one that does not open.
fn is_main(v: &serde_json::Value) -> bool {
    v["v"].as_u64() == Some(BODY_VERSION)
}

/// The deliveries waiting in a main file's JSON.
fn outbox_of(v: &serde_json::Value) -> Vec<OutItem> {
    v["outbox"].as_array().map(|a| a.iter().filter_map(OutItem::from_json).collect()).unwrap_or_default()
}

/// What sealed bytes hold, as text (None when they do not open, or are not UTF-8).
fn open_text(key: &[u8; 32], raw: &[u8]) -> Option<String> {
    String::from_utf8(sealed_file::open(key, raw)?).ok()
}

fn main_text(outbox: &[OutItem]) -> String {
    let outbox: Vec<serde_json::Value> = outbox.iter().map(OutItem::to_json).collect();
    serde_json::json!({ "v": BODY_VERSION, "outbox": outbox }).to_string()
}

/// One record's text: the carried shape of one object (`org::bundle_text`).
pub fn record_text(org_id: &str, object: &Object) -> String {
    org::bundle_text(org_id, std::slice::from_ref(object))
}

/// The organisation and object of one record's text.
pub fn parse_record(text: &str) -> Option<(String, Object)> {
    let (id, mut objects) = org::parse_bundle(text).ok()?;
    (objects.len() == 1).then(|| (id, objects.remove(0)))
}

/// The records of a part's bytes, opened: (organisation, object) each, and how many bytes of the
/// file they cover (a torn or unreadable tail is past that).
fn open_records(key: &[u8; 32], raw: &[u8]) -> (Vec<(String, Object)>, usize) {
    records(key, raw, parse_record)
}

/// The records of an appended file's bytes (`[4-byte big-endian length][sealed bytes]` each), each
/// opened and read by `read`, up to the first that does not open or read; and how many bytes of the
/// file they cover (a torn or unreadable tail is past that).
fn records<T>(key: &[u8; 32], raw: &[u8], read: impl Fn(&str) -> Option<T>) -> (Vec<T>, usize) {
    let mut out = Vec::new();
    let mut at = 0;
    while raw.len() >= at + 4 {
        let len = u32::from_be_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]]) as usize;
        if len > RECORD_MAX || raw.len() < at + 4 + len {
            break;
        }
        let Some(rec) = open_text(key, &raw[at + 4..at + 4 + len]).and_then(|t| read(&t)) else { break };
        out.push(rec);
        at += 4 + len;
    }
    (out, at)
}

/// This identity's main file in `dir`: `<24 hex of BLAKE3("orgs\n<identity>")>.orgs` (its parts
/// and its door's record are named after it).
pub(crate) fn path_in(dir: &Path, identity_hex: &str) -> PathBuf {
    sealed_file::path_in(dir, "orgs", identity_hex, "orgs")
}

impl OrgStore {
    /// This identity's store from its file (an empty one when there is none yet).
    pub fn load(keys: &crate::net::keys::IdentityKeys, identity_hex: &str) -> Self {
        let dir = crate::config::AppConfig::config_path().with_file_name("orgs");
        Self::load_at(keys, Some(path_in(&dir, identity_hex)))
    }

    /// A store at `path` (`None`: kept in memory only, as for a test or no identity yet).
    pub fn load_at(keys: &crate::net::keys::IdentityKeys, path: Option<PathBuf>) -> Self {
        let mut s = Self {
            path,
            key: keys.file_key(FILE_KEY_DOMAIN),
            logs: BTreeMap::new(),
            outbox: Vec::new(),
            version: 0,
            problem: None,
            door: DoorRecord::default(),
            answers: BTreeMap::new(),
            dirty_orgs: BTreeSet::new(),
            saved: BTreeMap::new(),
            dirty_main: false,
            dirty_door: false,
            dirty_answers: false,
            chats: BTreeMap::new(),
            dirty_chats: BTreeSet::new(),
            chat_version: 0,
            me_did: String::new(),
            first_change: None,
            last_change: None,
            writes: 0,
            bytes_written: 0,
        };
        let Some(path) = s.path.clone() else { return s };
        // The door's record opens on its own: a file of it that does not open starts empty.
        s.door = std::fs::read(path.with_extension("door"))
            .ok()
            .and_then(|raw| open_text(&s.key, &raw))
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|v| DoorRecord::from_json(&v))
            .unwrap_or_default();
        // Each organisation's part, found by its name (`<stem>.<org hash>.org`), its records in the
        // order stored. One whose first record does not open (another identity's, or damaged) is set
        // aside, never written over, and the others still open; a tail torn by a crash is cut off.
        for part in s.part_files() {
            let raw = std::fs::read(&part).unwrap_or_default();
            let (records, good) = open_records(&s.key, &raw);
            let id = records.first().map(|(id, _)| id.clone());
            let Some(id) = id.filter(|id| s.part_path(id).as_ref() == Some(&part) && records.iter().all(|(r, _)| r == id)) else {
                s.problem = Some(sealed_file::set_aside(&part, "orgs"));
                continue;
            };
            if good < raw.len() {
                log::warn!("[orgs] the last {} bytes of an organisation's part did not open (a write cut short); kept the {} objects before them", raw.len() - good, records.len());
                if let Ok(f) = std::fs::OpenOptions::new().write(true).open(&part) {
                    let _ = f.set_len(good as u64);
                }
            }
            let mut log = Vec::new();
            org::merge(&id, &mut log, records.into_iter().map(|(_, o)| o).collect());
            s.saved.insert(id.clone(), log.len());
            s.logs.insert(id, log);
        }
        match sealed_file::read_json::<serde_json::Value>(&path, &s.key, is_main, "orgs") {
            Ok(Some(main)) => s.outbox = outbox_of(&main),
            Ok(None) => {}
            Err(problem) => s.problem = Some(problem),
        }
        // The answers: a file that does not open is set aside like the main file, never written over.
        match sealed_file::read_json::<serde_json::Value>(&path.with_extension("answers"), &s.key, serde_json::Value::is_object, "orgs") {
            Ok(Some(v)) => {
                for (id, book) in v.as_object().into_iter().flatten() {
                    s.answers.insert(id.clone(), Book::from_json(book));
                }
            }
            Ok(None) => {}
            Err(problem) => {
                s.problem.get_or_insert(problem);
            }
        }
        s.load_chats();
        s
    }

    /// Where organisation `org_id`'s part is kept: `<stem>.<24 hex of BLAKE3(org id)>.org` beside
    /// the main file, so a part's name says nothing of the organisation.
    fn part_path(&self, org_id: &str) -> Option<PathBuf> {
        let path = self.path.as_ref()?;
        let stem = path.file_stem()?.to_string_lossy().into_owned();
        let tag = blake3::hash(format!("org part\n{org_id}").as_bytes());
        Some(path.with_file_name(format!("{stem}.{}.org", humanity_core::text::prefix(&tag.to_hex(), 24))))
    }

    /// The part files on disk beside the main file.
    fn part_files(&self) -> Vec<PathBuf> {
        self.files_ending(".org")
    }

    /// The files beside the main file named `<stem>.<24 hex><ending>` (the parts, the chats).
    fn files_ending(&self, ending: &str) -> Vec<PathBuf> {
        let Some(path) = self.path.as_ref() else { return Vec::new() };
        let (Some(dir), Some(stem)) = (path.parent(), path.file_stem()) else { return Vec::new() };
        let prefix = format!("{}.", stem.to_string_lossy());
        let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
        let mut parts: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).is_some_and(|n| n.starts_with(&prefix) && n.ends_with(ending) && n.len() == prefix.len() + 24 + ending.len()))
            .collect();
        parts.sort();
        parts
    }

    /// A change happened: the batch it belongs to is written by [`Self::flush`] or [`Self::flush_due`].
    fn touched(&mut self) {
        let now = Instant::now();
        self.first_change.get_or_insert(now);
        self.last_change = Some(now);
    }

    /// Whether anything waits to be written.
    pub fn dirty(&self) -> bool {
        self.dirty_main || self.dirty_door || self.dirty_answers || !self.dirty_orgs.is_empty() || !self.dirty_chats.is_empty()
    }

    /// How many files this store has written.
    pub fn writes(&self) -> u64 {
        self.writes
    }

    /// How many bytes this store has written.
    pub fn bytes_written(&self) -> u64 {
        self.bytes_written
    }

    /// Write the batch when it is due: no change for 2 s, or 10 s since its first change.
    pub fn flush_due(&mut self, now: Instant) {
        let due = match (self.first_change, self.last_change) {
            (Some(first), Some(last)) => now.saturating_duration_since(last) >= QUIET || now.saturating_duration_since(first) >= AT_MOST,
            _ => false,
        };
        if due {
            self.flush();
        }
    }

    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    /// The organisation ids kept here.
    pub fn ids(&self) -> Vec<String> {
        self.logs.keys().cloned().collect()
    }
    pub fn objects(&self, org_id: &str) -> &[Object] {
        self.logs.get(org_id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Merge `objects` into organisation `org_id`'s log (each new one is appended to its part with
    /// the batch); how many were new.
    pub fn add(&mut self, org_id: &str, objects: Vec<Object>) -> usize {
        let log = self.logs.entry(org_id.to_string()).or_default();
        let added = org::merge(org_id, log, objects);
        if log.is_empty() {
            self.logs.remove(org_id);
        }
        if added > 0 {
            self.version += 1;
            self.dirty_orgs.insert(org_id.to_string());
            self.touched();
        }
        added
    }

    /// Forget an organisation on this device (the log stays with its other members): its part is
    /// deleted at once.
    pub fn forget(&mut self, org_id: &str) {
        self.forget_chat(org_id); // its chat too, whatever else is kept of it
        if self.logs.remove(org_id).is_some() {
            self.outbox.retain(|i| i.org != org_id);
            if self.answers.remove(org_id).is_some() {
                self.dirty_answers = true;
            }
            self.dirty_orgs.remove(org_id);
            self.saved.remove(org_id);
            if let Some(part) = self.part_path(org_id) {
                let _ = std::fs::remove_file(part);
            }
            self.version += 1;
            self.dirty_main = true;
            self.flush();
        }
    }

    /// Keep deliveries to send (written with the batch). One that waits already for the same
    /// recipient, organisation and entries takes the new one's passes and answers instead of being
    /// repeated: passes routed to a forwarder ride on its waiting delivery, never dropped (BUG-493); a
    /// later answer takes an earlier one's place (`org_answers::merged`, rung 3e).
    pub fn queue(&mut self, items: Vec<OutItem>) {
        if items.is_empty() {
            return;
        }
        for it in items {
            if let Some(have) = self.outbox.iter_mut().find(|h| h.org == it.org && h.to == it.to && h.ids == it.ids) {
                // A join's stream joins a waiting delivery to the same newcomer from the earlier
                // position (BUG-510).
                if let Some(f) = it.from {
                    have.from = Some(have.from.map_or(f, |h| h.min(f)));
                }
                for p in it.passes {
                    if !have.passes.contains(&p) {
                        have.passes.push(p);
                    }
                }
                if !it.rsvp.is_empty() {
                    have.rsvp = humanity_protocol::org_answers::merged(&have.rsvp, &it.rsvp);
                }
                if !it.say.is_empty() {
                    have.say = humanity_protocol::org_chat::merged(&have.say, &it.say);
                }
            } else {
                self.outbox.push(it);
            }
        }
        self.dirty_main = true;
        self.touched();
    }

    /// The deliveries waiting, oldest first.
    pub fn outbox(&self) -> &[OutItem] {
        &self.outbox
    }

    /// Take the waiting delivery at `index` out (the caller sends it, or queues it again).
    pub fn take_out(&mut self, index: usize) -> Option<OutItem> {
        let out = (index < self.outbox.len()).then(|| self.outbox.remove(index));
        if out.is_some() {
            self.dirty_main = true;
            self.touched();
        }
        out
    }

    /// Put `item` in place of the waiting delivery at `index` (one that could not go yet, now
    /// carrying the passes that joined it, BUG-491).
    pub fn put_back(&mut self, index: usize, item: OutItem) {
        match self.outbox.get_mut(index) {
            Some(slot) => *slot = item,
            None => self.outbox.push(item),
        }
        self.dirty_main = true;
        self.touched();
    }

    /// Write what changed now: the objects stored since the last write (appended to their
    /// organisation's part, each once), the main file, the door's record.
    pub fn flush(&mut self) {
        self.first_change = None;
        self.last_change = None;
        let orgs = std::mem::take(&mut self.dirty_orgs);
        let main = std::mem::take(&mut self.dirty_main);
        let door = std::mem::take(&mut self.dirty_door);
        let answers = std::mem::take(&mut self.dirty_answers);
        if self.path.is_none() {
            self.drop_owed_chats();
        }
        let Some(path) = self.path.clone() else { return };
        if door {
            self.write(&path.with_extension("door"), self.door.to_json().to_string().as_bytes(), "the door record");
        }
        if self.problem.as_ref().is_some_and(Problem::blocks_saving) {
            return;
        }
        if answers {
            let books: serde_json::Map<String, serde_json::Value> = self.answers.iter().map(|(id, b)| (id.clone(), b.to_json())).collect();
            self.write(&path.with_extension("answers"), serde_json::Value::Object(books).to_string().as_bytes(), "the answers");
        }
        for id in orgs {
            let (Some(part), Some(log)) = (self.part_path(&id), self.logs.get(&id)) else { continue };
            let from = self.saved.get(&id).copied().unwrap_or(0).min(log.len());
            let count = log.len();
            let sealed: Option<Vec<Vec<u8>>> = log[from..].iter().map(|o| sealed_file::seal(&self.key, record_text(&id, o).as_bytes())).collect();
            let Some(sealed) = sealed else {
                self.dirty_orgs.insert(id);
                continue;
            };
            let mut bytes = Vec::new();
            for rec in sealed {
                bytes.extend_from_slice(&(rec.len() as u32).to_be_bytes());
                bytes.extend_from_slice(&rec);
            }
            if self.append(&part, &bytes) {
                self.saved.insert(id, count);
            } else {
                self.dirty_orgs.insert(id); // tried again with the next batch
            }
        }
        self.flush_chats();
        if main {
            let text = main_text(&self.outbox);
            self.write(&path, text.as_bytes(), "the organisations file");
        }
    }

    /// The organisation door's record.
    pub fn door(&self) -> &DoorRecord {
        &self.door
    }

    /// Change the door's record (its own file, written with the batch, and even when the others
    /// cannot be).
    pub fn door_edit<T>(&mut self, f: impl FnOnce(&mut DoorRecord) -> T) -> T {
        let out = f(&mut self.door);
        self.dirty_door = true;
        self.touched();
        out
    }

    /// The answers to organisation `org_id`'s events kept here (rung 3e), if any.
    pub fn answers(&self, org_id: &str) -> Option<&Book> {
        self.answers.get(org_id)
    }

    /// Change the answers to `org_id`'s events (written with the batch when `f` says it changed
    /// something). The version does not move: an answer changes no fold.
    pub fn answers_edit(&mut self, org_id: &str, f: impl FnOnce(&mut Book) -> bool) -> bool {
        let changed = f(self.answers.entry(org_id.to_string()).or_default());
        if changed {
            self.dirty_answers = true;
            self.touched();
        }
        changed
    }

    /// The objects of `org_id` whose ids are `ids`, in the log's order.
    pub fn pick(&self, org_id: &str, ids: &[String]) -> Vec<Object> {
        let want: std::collections::BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        self.objects(org_id).iter().filter(|o| o.object_id().is_ok_and(|h| want.contains(h.to_hex().as_str()))).cloned().collect()
    }

    /// Seal `plain` and write it crash-safely to `path` (sealed_file.rs), counting the write.
    fn write(&mut self, path: &Path, plain: &[u8], what: &str) {
        match sealed_file::write(path, &self.key, plain) {
            Ok(len) => {
                self.writes += 1;
                self.bytes_written += len as u64;
            }
            Err(e) => log::warn!("[orgs] could not save {what}: {e}"),
        }
    }

    /// Append `bytes` (whole records) to the part at `path` and flush them to the disk; true when
    /// they are there. A crash mid-write leaves a torn record at the end, cut off at the next open.
    fn append(&mut self, path: &Path, bytes: &[u8]) -> bool {
        use std::io::Write;
        if bytes.is_empty() {
            return true;
        }
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let done = std::fs::OpenOptions::new().create(true).append(true).open(path).and_then(|mut f| {
            f.write_all(bytes)?;
            f.sync_data()
        });
        match done {
            Ok(()) => {
                self.writes += 1;
                self.bytes_written += bytes.len() as u64;
                true
            }
            Err(e) => {
                log::warn!("[orgs] could not save an organisation's objects: {e}");
                false
            }
        }
    }
}

impl Drop for OrgStore {
    /// Nothing changed is lost when the store closes (another identity, the app closing).
    fn drop(&mut self) {
        if self.dirty() {
            self.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        std::env::temp_dir().join(format!("hum-orgs-test-{tag}-{nanos}.orgs"))
    }

    fn frozen() -> (String, Vec<Object>, String) {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-log-v1.json");
        let text = std::fs::read_to_string(path).expect("the frozen log");
        let (id, objs) = org::parse_bundle(&text).expect("parses");
        (id, objs, text)
    }

    /// Every file a store at `path` may have written (main, door, parts), for cleaning up.
    fn remove_all(path: &Path) {
        let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
        for e in std::fs::read_dir(path.parent().unwrap()).unwrap().flatten() {
            if e.file_name().to_string_lossy().starts_with(&format!("{stem}.")) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }

    /// The saved shape's guard (migration-guard style): a record holds one object in the carried
    /// shape (the frozen log's objects, one at a time) and opens to the same object, and a saved
    /// store reopens to what was put in, every file encrypted so it names nobody. A record torn by a
    /// crash at the end of a part is cut off at the next open and the objects before it stand.
    /// Change a record's shape and this fails.
    ///
    /// Red first, 2026-11-14: with `BODY_VERSION` set to 2, "a body saved by rung 1 opens" failed.
    /// 2026-12-09 (BUG-494): the logs moved out of the main file, one record per object.
    #[test]
    fn a_saved_organisation_still_opens() {
        let (id, objs, _) = frozen();
        for o in &objs {
            let (rid, back) = parse_record(&record_text(&id, o)).expect("a record in the carried shape opens");
            assert_eq!((rid.as_str(), back.object_id().unwrap()), (id.as_str(), o.object_id().unwrap()));
        }

        let path = temp_path("roundtrip");
        let seed = [9u8; 32];
        let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        assert_eq!(s.add(&id, objs.clone()), objs.len());
        assert_eq!(s.add(&id, objs.clone()), 0, "the same log twice adds nothing");
        s.flush();
        let part = s.part_path(&id).unwrap();
        let raw = std::fs::read(&part).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("Cart crew"), "the part is encrypted");
        assert!(!part.file_name().unwrap().to_string_lossy().contains(humanity_core::text::prefix(&id, 12)), "its name says nothing of the organisation");
        let back = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        assert_eq!(back.problem(), None);
        assert_eq!(back.objects(&id).len(), objs.len());
        drop(back);
        // A write cut short: half of a last record.
        let mut torn = raw.clone();
        torn.extend_from_slice(&raw[..raw.len().min(4000)]);
        std::fs::write(&part, &torn).unwrap();
        let mut back = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        assert_eq!(back.problem(), None, "a torn tail is not a file that does not open");
        assert_eq!(back.objects(&id).len(), objs.len(), "the objects before it stand");
        assert_eq!(std::fs::read(&part).unwrap().len(), raw.len(), "and the tail is cut off");
        back.forget(&id);
        assert!(!part.exists(), "forgetting deletes the part");
        drop(back);
        remove_all(&path);
    }

    /// A FILE SEALED BEFORE A LIBRARY UPGRADE STILL OPENS (2026-12-06, the cryptography upgrade):
    /// nonce(12) || AES-256-GCM under BLAKE3 derive_key("hum/orgs/v1", seed), made by Node's own
    /// AES-GCM and the vendored BLAKE3, not by this crate, so a changed key derivation or cipher
    /// shows here as the file being set aside. Resealed 2026-12-09 for the main file's version 2
    /// (`{"v":2,"outbox":[]}`, BUG-494); the version-1 file of 2026-12-06 is now one that does not
    /// open and is kept aside (no compatibility code before v1.0).
    #[test]
    fn a_frozen_orgs_file_opens() {
        let path = temp_path("frozen");
        let raw = hex::decode("505152535455565758595a5b6c89a31accf4709f4d94db3a66854b27ea9e978adfd028bb90c42d6218b6b84d26dd7d").unwrap();
        std::fs::write(&path, &raw).unwrap();
        let s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), Some(path.clone()));
        assert_eq!(s.problem(), None, "the frozen file opens");
        assert!(s.ids().is_empty() && s.outbox().is_empty());
        let other = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&[8u8; 32]).unwrap(), Some(path.clone()));
        let Some(Problem::KeptAside(aside)) = other.problem().cloned() else { panic!("another seed does not open it") };
        let _ = std::fs::remove_file(aside);
        let v1 = hex::decode("505152535455565758595a5b6c89a31accf7709f4d93c82b2bc732409de185b25e52dacbcc9f2e5848524e1ac86439ebe3846616e288d1d101").unwrap();
        std::fs::write(&path, &v1).unwrap();
        let old = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]).unwrap(), Some(path.clone()));
        assert!(matches!(old.problem(), Some(Problem::KeptAside(_))), "a version-1 file is kept aside, never read");
        drop((s, other, old));
        remove_all(&path);
    }

    /// THE FILES' NAMES DID NOT MOVE (2026-12-10, the move onto sealed_file): a person's
    /// organisations are found where every earlier version put them. The name was worked out by the
    /// JS BLAKE3 (web/shared/blake3.js) from `orgs\n<identity>`, not by this crate; the parts and the
    /// door's record are named after it. Any change to the tag, the hash or the length shows here.
    #[test]
    fn the_files_keep_their_names() {
        let path = path_in(Path::new("orgs"), &"ab".repeat(32));
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("931c8fc3ff644cadab217050.orgs"));
        assert_eq!(path.with_extension("door").file_name().and_then(|n| n.to_str()), Some("931c8fc3ff644cadab217050.door"));
    }

    /// A part another identity saved does not open, and is set aside, never written over.
    #[test]
    fn a_file_that_does_not_open_is_never_written_over() {
        let (id, objs, _) = frozen();
        let path = temp_path("aside");
        let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&[1u8; 32]).unwrap(), Some(path.clone()));
        s.add(&id, objs);
        s.flush();
        let part = s.part_path(&id).unwrap();
        drop(s);
        let other = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&[2u8; 32]).unwrap(), Some(path.clone()));
        let Some(Problem::KeptAside(aside)) = other.problem().cloned() else { panic!("set aside") };
        assert!(aside.exists() && !part.exists());
        drop(other);
        remove_all(&path);
    }

    /// The bytes one sealed record of `id`'s object `o` takes in its part (length, nonce, tag).
    fn record_bytes(id: &str, o: &Object) -> u64 {
        (4 + 12 + 16 + record_text(id, o).len()) as u64
    }

    /// The bytes the sealed main file takes for `outbox`.
    fn main_bytes(outbox: &[OutItem]) -> u64 {
        (12 + 16 + main_text(outbox).len()) as u64
    }

    /// A SAVE AFTER A NOTE WRITES ONLY THAT NOTE'S NEW OBJECTS AND THE SMALL STATE RECORD, COUNTED IN
    /// BYTES (BUG-494; D10 and X5 of the round-8 design, v16). A page of 23 notes into one
    /// organisation, each merged and its delivery queued, writes each new object once and the main
    /// file once when the batch is flushed; one more note then writes its object and the main file,
    /// not the log again; the other organisation's part is not touched. Before, every merge and
    /// every queue rewrote the whole copy (all the logs and the outbox).
    ///
    /// Seen red 2026-12-09 with each flush writing a changed organisation's whole log again (as one
    /// part per organisation did): "assertion `left == right` failed: a page is its new objects, each
    /// once, and the main file / left: (2, 211968) / right: (2, 203916)".
    #[test]
    fn a_save_after_a_note_writes_only_its_new_objects() {
        let (id, objs, _) = frozen();
        let path = temp_path("batch");
        let seed = [5u8; 32];
        let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        // A second organisation, founded here, whose part the page must not touch.
        let roles_path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
        let roles = org::role_book_from_json(&std::fs::read_to_string(roles_path).unwrap()).unwrap().roles;
        let kp = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[4u8; 32]));
        let founding = org::build_founding(&kp, &org::Founding { name: "Garden".into(), about: String::new(), directory: org::Directory::Members, roles }, 1_800_000_000_000).unwrap();
        let other = founding.object_id().unwrap().to_hex();
        s.add(&other, vec![founding]);
        s.add(&id, objs[..1].to_vec());
        s.flush();
        let other_part = s.part_path(&other).unwrap();
        let other_bytes = std::fs::read(&other_part).unwrap();
        let note = |s: &mut OrgStore, n: usize| {
            let o = &objs[n];
            s.add(&id, vec![o.clone()]);
            s.queue(vec![OutItem { org: id.clone(), to: format!("{n:02x}"), ids: vec![o.object_id().unwrap().to_hex()], passes: Vec::new(), ..OutItem::default() }]);
        };
        let (w0, b0) = (s.writes(), s.bytes_written());
        for n in 1..24 {
            note(&mut s, n);
        }
        assert_eq!(s.writes() - w0, 0, "nothing is written before the batch ends");
        s.flush();
        let page: u64 = objs[1..24].iter().map(|o| record_bytes(&id, o)).sum::<u64>() + main_bytes(s.outbox());
        assert_eq!((s.writes() - w0, s.bytes_written() - b0), (2, page), "a page is its new objects, each once, and the main file");
        let b1 = s.bytes_written();
        note(&mut s, 24);
        s.flush();
        assert_eq!(s.bytes_written() - b1, record_bytes(&id, &objs[24]) + main_bytes(s.outbox()), "one more note writes its object and the small state, not the log");
        assert_eq!(std::fs::read(&other_part).unwrap(), other_bytes, "the other organisation's part is not touched (a fresh seal would differ)");
        let back = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        // The 25 objects stored above (0 to 24), not the whole frozen log: rung 3c (2026-12-10) made it
        // 41 objects, and this compared with its length.
        assert_eq!(back.objects(&id).len(), 25, "the batch reopens whole, in the order stored");
        let ids = |st: &OrgStore| st.objects(&id).iter().map(|o| o.object_id().unwrap().to_hex()).collect::<Vec<_>>();
        assert_eq!(ids(&back), ids(&s));
        assert_eq!(back.objects(&other).len(), 1);
        assert_eq!(back.outbox().len(), s.outbox().len());
        drop((s, back));
        remove_all(&path);
    }

    /// The batch is written after a 2-second quiet spell (or 10 s after its first change when the
    /// changes never pause), and when the store closes: nothing changed is lost (BUG-494).
    /// Seen red 2026-12-09 with the store's drop writing nothing: "assertion `left == right` failed:
    /// closing the store wrote the last change / left: 1 / right: 2".
    #[test]
    fn a_batch_is_written_when_due_and_on_close() {
        let (id, objs, _) = frozen();
        let path = temp_path("due");
        let seed = [6u8; 32];
        let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        let t0 = Instant::now();
        s.add(&id, objs[..1].to_vec());
        s.flush_due(t0 + Duration::from_millis(1500));
        assert_eq!(s.writes(), 0, "not yet due");
        s.flush_due(t0 + Duration::from_millis(2100));
        assert_eq!(s.writes(), 1, "quiet for 2 s: written");
        s.add(&id, objs[1..2].to_vec());
        drop(s);
        let back = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        assert_eq!(back.objects(&id).len(), 2, "closing the store wrote the last change");
        drop(back);
        remove_all(&path);
    }

    /// THE ANSWERS (rung 3e) are kept in their own file, written only when an answer was kept, and
    /// read back; a later answer queued to the same member takes an earlier one's place in the waiting
    /// delivery; forgetting the organisation forgets its answers.
    ///
    /// Red first, 2026-12-13: with `dirty_answers` not set by `answers_edit`, "one write: the
    /// answers file" failed (left 1, right 2: nothing written).
    #[test]
    fn answers_are_kept_in_their_own_file() {
        use humanity_protocol::org_answers::{Rsvp, Say};
        let (id, objs, _) = frozen();
        let path = temp_path("answers");
        let seed = [5u8; 32];
        let ev = "e1".repeat(16);
        let r = |say, at| Rsvp { event: ev.clone(), n: 0, say, at };
        {
            let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
            s.add(&id, objs.clone());
            s.flush();
            let before = s.writes();
            s.flush();
            assert_eq!(s.writes(), before, "nothing changed, nothing written");
            assert!(s.answers_edit(&id, |b| b.keep("did:hum:a", &r(Say::Yes, 10))));
            assert!(!s.answers_edit(&id, |b| b.keep("did:hum:a", &r(Say::No, 9))), "an older answer changes nothing");
            s.flush();
            assert_eq!(s.writes(), before + 1, "one write: the answers file");
            s.queue(vec![OutItem { org: id.clone(), to: "bb".into(), rsvp: vec![r(Say::Yes, 10)], ..OutItem::default() }]);
            s.queue(vec![OutItem { org: id.clone(), to: "bb".into(), rsvp: vec![r(Say::Maybe, 11)], ..OutItem::default() }]);
            assert_eq!(s.outbox().len(), 1);
            assert_eq!(s.outbox()[0].rsvp, vec![r(Say::Maybe, 11)], "the later answer takes the earlier one's place");
        }
        let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        assert_eq!(s.answers(&id).and_then(|b| b.of("did:hum:a", &ev, 0)), Some((Say::Yes, 10)), "the answers are kept across a reopen");
        assert_eq!(s.outbox()[0].rsvp, vec![r(Say::Maybe, 11)], "and the waiting answer");
        s.forget(&id);
        assert!(s.answers(&id).is_none());
        drop(s);
        let s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
        assert!(s.answers(&id).is_none(), "forgetting the organisation forgets its answers");
        drop(s);
        remove_all(&path);
    }

    /// Passes routed to a recipient whose delivery of the same entries already waits ride on that
    /// delivery instead of being dropped as a repeat (BUG-493).
    ///
    /// Seen red 2026-12-09 with `queue` dropping a delivery equal to a waiting one in recipient,
    /// organisation and entries (the build): "assertion `left == right` failed: the second pass joins
    /// the waiting delivery / left: 1 / right: 2".
    #[test]
    fn passes_join_a_waiting_delivery() {
        use crate::gui::org_door::NotePass;
        let mut s = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&[3u8; 32]).unwrap(), None);
        let p = |x: &str| NotePass { from: Some("aa".into()), to: Some(x.into()), pass: format!("pass-{x}") };
        s.queue(vec![OutItem { org: "o".into(), to: "fw".into(), ids: Vec::new(), passes: vec![p("n1")], ..OutItem::default() }]);
        s.queue(vec![OutItem { org: "o".into(), to: "fw".into(), ids: Vec::new(), passes: vec![p("n2")], ..OutItem::default() }]);
        s.queue(vec![OutItem { org: "o".into(), to: "fw".into(), ids: Vec::new(), passes: vec![p("n2")], ..OutItem::default() }]);
        assert_eq!(s.outbox().len(), 1, "one delivery to the forwarder");
        assert_eq!(s.outbox()[0].passes.len(), 2, "the second pass joins the waiting delivery");
    }
}
