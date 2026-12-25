//! The block list (docs/design/blocking-and-safe-mode.md 10d): the people this person has blocked,
//! the same on every device that holds their recovery phrase, a new one included (2026-12-24,
//! BUG-437). No socket and no GUI, so every rule here has a unit test; the half that acts on the
//! app is src/engine/block.rs, and the website's twin of this file is web/shared/block.js. The two
//! must read each other's lists (scripts/tests/fixtures/block-list-v2.json, held by a test in each).
//!
//! WHAT IT IS. One mark for each person ever blocked: when they were last blocked, when they were last
//! unblocked, and the name they went by. The later of the two decides (blocked, when both are the same
//! millisecond). Two copies are joined person by person, each date the later of the two, so joining the
//! same copies in any order, any number of times, gives the same list, and a server that hands out an
//! old copy undoes nothing. A change is always dated after the ones known, even by a clock that runs
//! behind; two devices that had not heard of each other's change yet go by their clocks. Both dates are
//! kept because what a person was given before the last block is void, whoever has unblocked them since.
//!
//! WHERE IT LIVES. In one encrypted file for each identity on this device, not one for each server:
//! a key is the same person everywhere, and the Commons shows posts from several servers together.
//! And, sealed under the same key, on every server the person uses (relay/handlers/block_lists.rs),
//! which is how their other devices learn it. The key comes from the recovery phrase, so no server
//! can read whom somebody blocked, which says at least as much about them as whom they befriend. A
//! server sees that there is a list, when it changes, and its size to the next power of two.
//!
//! WHO A MARK IS ABOUT. The start of their identity key and a BLAKE3 hash of all of it ([`id_of`]):
//! a whole key is 3,904 characters, and a list of those would not fit in a message. Somebody met in a server's world
//! whose name nobody tells us is marked by the server's code for them instead (docs/design/names-in-the-world.md); once
//! their key is known too, they have two marks with one date and one name ([`BlockList::same`]), and are listed once.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use humanity_core::sealed_file::{self, Problem};
use humanity_core::text::{prefix, prefix_bytes};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The sealing key's BLAKE3 domain (docs/reference/cryptography.md). The website uses the same.
const DOMAIN: &str = "hum/block-list/v2";

/// How many people a server's copy names, the latest changed first, so that it fits in a message:
/// 600 marks are 60 KB at the most. This device's own list has no limit.
const SENT_MOST: usize = 600;

/// The longest name kept, in bytes.
const NAME_MOST: usize = 32;

/// How much of the start of a key a mark's id begins with.
const LEAD: usize = 8;

/// The latest date a mark may have: the largest whole number the website reads exactly.
const LATEST: u64 = (1 << 53) - 1;

/// What is known of one person: when they were last blocked and last unblocked (ms, 0 for never), and
/// while they are blocked, the name they went by. `[1766600000000,0,"Ann"]` in the list's JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Mark(u64, u64, String);

impl Mark {
    fn blocked(&self) -> bool {
        self.0 >= self.1
    }

    fn latest(&self) -> u64 {
        self.0.max(self.1)
    }

    /// Does `other` know something later? Never decided by the name: two devices that blocked somebody
    /// in the same millisecond under two names would send each other theirs for ever.
    fn lacks(&self, other: &Mark) -> bool {
        other.0 > self.0 || other.1 > self.1
    }

    fn join(&mut self, other: &Mark) {
        if other.0 > self.0 {
            self.2 = other.2.clone();
        }
        (self.0, self.1) = (self.0.max(other.0), self.1.max(other.1));
        if !self.blocked() {
            self.2.clear();
        }
    }
}

/// Every mark, by [`id_of`] the person.
type Marks = BTreeMap<String, Mark>;

/// A person on the list, as Settings > Safety shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocked {
    pub id: String,
    /// The name they went by when they were blocked; the start of their key when none was known.
    pub name: String,
    pub at: u64,
}

/// `name` as a mark keeps it.
fn kept_name(name: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '\\')).collect();
    prefix_bytes(name.trim(), NAME_MOST).to_string()
}

fn is_hex(text: &str) -> bool {
    text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn lead_of(key: &str) -> Option<String> {
    let lead = prefix(key, LEAD).to_ascii_lowercase();
    (lead.len() == LEAD && is_hex(&lead)).then_some(lead)
}

/// The person `key` belongs to, as the list names them: the start of the key, then the first 32
/// characters of the BLAKE3 hash of the whole key, which decides (anybody can make a key that
/// starts like another's). Always 40 hex characters, whatever it is given: an id of any other
/// shape is skipped by whoever reads the list.
pub fn id_of(key: &str) -> String {
    let hash = blake3::hash(key.to_ascii_lowercase().as_bytes()).to_hex();
    match lead_of(key) {
        Some(lead) => lead + prefix(&hash, 32),
        None => prefix(&hash, LEAD + 32).to_string(),
    }
}

/// The marks of a list's text, or None when it is no list. One mark that is not as this version
/// writes them is skipped, never the list with it.
fn read(text: &[u8]) -> Option<Marks> {
    let all: BTreeMap<String, Value> = serde_json::from_slice(text).ok()?;
    let fine = |(id, mark): (String, Value)| {
        let mark: Mark = serde_json::from_value(mark).ok()?;
        (id.len() == LEAD + 32 && is_hex(&id) && mark.latest() <= LATEST).then_some((id, mark))
    };
    Some(all.into_iter().filter_map(fine).collect())
}

/// What a server last said it holds: the version, and the marks in it.
#[derive(Default)]
struct Held {
    version: u64,
    marks: Marks,
}

/// The block list of one identity on this device.
pub struct BlockList {
    path: PathBuf,
    key: [u8; 32],
    /// Our own identity key: never blockable, and how a loaded list is matched to the identity
    /// that is unlocked now.
    me: String,
    marks: Marks,
    /// What each server said, by its address, since the app started.
    held: HashMap<String, Held>,
    /// The servers that could not give the list when they were last asked for it.
    unread: BTreeSet<String>,
    /// The file could not be read, so nothing is saved over it.
    problem: Option<Problem>,
}

impl BlockList {
    /// Load (or start empty) the list of `identity_hex`.
    pub fn load(keys: &crate::net::keys::IdentityKeys, identity_hex: &str) -> Self {
        Self::load_at(keys, identity_hex, sealed_file::path_in(&super::dm_store::DmStore::store_dir(), "block-list", identity_hex, "blocks"))
    }

    fn load_at(keys: &crate::net::keys::IdentityKeys, identity_hex: &str, path: PathBuf) -> Self {
        let key = keys.file_key(DOMAIN);
        let (marks, problem) = match sealed_file::read_json::<Marks>(&path, &key, |_| true, "blocks") {
            Ok(marks) => (marks.unwrap_or_default(), None),
            Err(problem) => (Marks::new(), Some(problem)),
        };
        Self { path, key, me: identity_hex.to_string(), marks, held: HashMap::new(), unread: BTreeSet::new(), problem }
    }

    /// A list in its own file under the temp directory, for tests (never the real folder).
    #[cfg(test)]
    pub(crate) fn in_temp(keys: &crate::net::keys::IdentityKeys, identity_hex: &str, tag: &str) -> Self {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        Self::load_at(keys, identity_hex, std::env::temp_dir().join(format!("hum-block-test-{tag}-{nanos}.blocks")))
    }

    #[cfg(test)]
    pub(crate) fn remove_file_for_test(&self) {
        let _ = std::fs::remove_file(&self.path);
    }

    /// Write the file.
    pub fn save(&self) {
        if self.problem.as_ref().is_some_and(Problem::blocks_saving) {
            return;
        }
        let Ok(text) = serde_json::to_vec(&self.marks) else { return };
        if let Err(e) = sealed_file::write(&self.path, &self.key, &text) {
            log::warn!("[blocks] the list could not be saved: {e}");
        }
    }

    /// Whose list this is.
    pub fn identity(&self) -> &str {
        &self.me
    }

    pub fn is_empty(&self) -> bool {
        !self.marks.values().any(Mark::blocked)
    }

    /// Is `key` blocked? Asked for every message drawn, so a key is hashed only when somebody on
    /// the list has one that starts the same.
    pub fn is_blocked(&self, key: &str) -> bool {
        self.blocked_at(key).is_some()
    }

    /// Whether a key that begins with `starts` may be a blocked one.
    pub fn may_have(&self, starts: &str) -> bool {
        lead_of(starts).is_some_and(|lead| self.marks.range(lead.clone()..).take_while(|(id, _)| id.starts_with(&lead)).any(|(_, m)| m.blocked()))
    }

    /// When `key` was blocked, if it is.
    pub fn blocked_at(&self, key: &str) -> Option<u64> {
        if let Some(lead) = lead_of(key) {
            self.marks.range(lead.clone()..).next().filter(|(id, _)| id.starts_with(&lead))?;
        }
        self.marks.get(&id_of(key)).filter(|m| m.blocked()).map(|m| m.0)
    }

    /// Block `key`, who goes by `name` (empty when not known). False when nothing changed: they
    /// are blocked already (the first date stands), or it is our own key, or none.
    pub fn block(&mut self, key: &str, name: &str, now: u64) -> bool {
        !key.is_empty() && !key.eq_ignore_ascii_case(&self.me) && self.set(id_of(key), true, name, now)
    }

    /// Unblock the person listed as `id` ([`id_of`] their key, [`Blocked::id`]), by whichever marks they have. False
    /// when they were not blocked. The marks stay, so a copy from before does not block them again.
    pub fn unblock(&mut self, id: &str, now: u64) -> bool {
        let Some(mark) = self.marks.get(id).filter(|m| m.blocked()).cloned() else { return false };
        let theirs = |(other, m): &(&String, &Mark)| *other == id || (!mark.2.is_empty() && m.blocked() && m.0 == mark.0 && m.2 == mark.2);
        for id in self.marks.iter().filter(theirs).map(|(id, _)| id.clone()).collect::<Vec<_>>() {
            self.set(id, false, "", now);
        }
        true
    }

    /// Is one person's code blocked and not their key, or the other way round, or at another date?
    pub fn apart(&self, who: &str, key: &str) -> bool {
        self.blocked_at(who) != self.blocked_at(key)
    }

    /// The code `who` and the key `key` are one person's: what was done last with either holds for both from now on, at one
    /// date and under one name. True when anything changed.
    pub fn same(&mut self, who: &str, key: &str, name: &str, now: u64) -> bool {
        if !self.apart(who, key) {
            return false;
        }
        let ids = [id_of(who), id_of(key)];
        let known: Vec<Mark> = ids.iter().filter_map(|id| self.marks.get(id).cloned()).collect();
        let blocked = known.iter().max_by_key(|m| (m.latest(), m.blocked())).is_some_and(Mark::blocked);
        let at = known.iter().map(|m| m.latest() + 1).max().unwrap_or(0).max(now);
        for id in ids {
            let (was_blocked, was_lifted) = self.marks.get(&id).map_or((0, 0), |m| (m.0, m.1));
            self.marks.insert(id, if blocked { Mark(at, was_lifted, kept_name(name)) } else { Mark(was_blocked, at, String::new()) });
        }
        true
    }

    fn set(&mut self, id: String, blocked: bool, name: &str, now: u64) -> bool {
        let old = self.marks.get(&id);
        if old.is_some_and(Mark::blocked) == blocked {
            return false;
        }
        let (was_blocked, was_lifted) = old.map_or((0, 0), |m| (m.0, m.1));
        let at = now.max(was_blocked.max(was_lifted) + 1);
        self.marks.insert(id, if blocked { Mark(at, was_lifted, kept_name(name)) } else { Mark(was_blocked, at, String::new()) });
        true
    }

    /// Everyone blocked, newest first, each once.
    pub fn entries(&self) -> Vec<Blocked> {
        let mut out: Vec<Blocked> = self
            .marks
            .iter()
            .filter(|(_, m)| m.blocked())
            .map(|(id, m)| Blocked { id: id.clone(), name: if m.2.is_empty() { prefix(id, LEAD).to_string() } else { m.2.clone() }, at: m.0 })
            .collect();
        out.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.name.cmp(&b.name)).then_with(|| a.id.cmp(&b.id)));
        out.dedup_by(|b, a| (b.at, &b.name) == (a.at, &a.name));
        out
    }

    /// `server` said what it holds (its `block_list` frame): what is later there than here is taken
    /// in. True when this list changed. A copy that does not open undoes nothing here, and is written
    /// over by what this device knows; a server that could not read its own is given nothing. Either
    /// way [`Self::unread`] names it.
    pub fn heard(&mut self, server: &str, frame: &Value) -> bool {
        if frame.get("failed").is_some() {
            self.held.remove(server);
            self.unread.insert(server.to_string());
            return false;
        }
        let marks = match frame.get("data") {
            None | Some(Value::Null) => Some(Marks::new()),
            Some(data) => data.as_str().and_then(|d| B64.decode(d).ok()).and_then(|raw| sealed_file::open(&self.key, &raw)).and_then(|text| read(&text)),
        };
        match marks {
            Some(_) => self.unread.remove(server),
            None => self.unread.insert(server.to_string()),
        };
        let marks = marks.unwrap_or_default();
        let mut changed = false;
        for (id, theirs) in &marks {
            if self.marks.get(id).is_none_or(|mine| mine.lacks(theirs)) {
                self.marks.entry(id.clone()).and_modify(|mine| mine.join(theirs)).or_insert_with(|| theirs.clone());
                changed = true;
            }
        }
        let version = frame.get("version").and_then(Value::as_u64).unwrap_or(0);
        self.held.insert(server.to_string(), Held { version, marks });
        changed
    }

    /// `server` finished signing this device in. One that never said what it holds is named by
    /// [`Self::unread`]: a new device must not take its silence for "nobody is blocked".
    pub fn signed_in(&mut self, server: &str) {
        if !self.held.contains_key(server) {
            self.unread.insert(server.to_string());
        }
    }

    /// The servers that could not give this list: people blocked on another device only may not be
    /// blocked here yet.
    pub fn unread(&self) -> &BTreeSet<String> {
        &self.unread
    }

    /// This device's own file could not be read, so the list started again from what servers hold.
    pub fn lost_here(&self) -> bool {
        self.problem.is_some()
    }

    /// Is `key` blocked, or were they at any time since `ts`? What I gave them before that is no
    /// longer given, unblocked since or not.
    pub fn blocked_since(&self, key: &str, ts: u64) -> bool {
        self.marks.get(&id_of(key)).is_some_and(|m| m.blocked() || m.0 >= ts)
    }

    /// `now`, or just after the last block of `key` when a device whose clock runs ahead made that one:
    /// the date of what I give them now, which [`Self::blocked_since`] would take for older than it is.
    pub fn after_block(&self, key: &str, now: u64) -> u64 {
        self.marks.get(&id_of(key)).map_or(now, |m| now.max(m.0 + 1))
    }

    /// When each person was last blocked, unblocked since or not: what `engine::block::sweep` compares
    /// with what a server's store has acted on.
    pub fn dates(&self) -> BTreeMap<String, u64> {
        self.marks.iter().map(|(id, m)| (id.clone(), m.0)).collect()
    }

    /// The `block_list_put` that brings `server` up to date; None when it is, or has not said yet
    /// what it holds.
    pub fn owed(&self, server: &str) -> Option<Value> {
        let held = self.held.get(server)?;
        let mut latest: Vec<(&String, &Mark)> = self.marks.iter().collect();
        latest.sort_by(|a, b| b.1.latest().cmp(&a.1.latest()).then_with(|| a.0.cmp(b.0)));
        latest.truncate(SENT_MOST);
        if latest.iter().all(|(id, mark)| held.marks.get(*id).is_some_and(|m| !m.lacks(mark))) {
            return None;
        }
        let mut text = serde_json::to_string(&latest.into_iter().collect::<BTreeMap<_, _>>()).ok()?;
        // Spaces to the next power of two, so its size does not say how many people it names.
        text.extend(std::iter::repeat_n(' ', text.len().next_power_of_two().max(1024) - text.len()));
        let sealed = sealed_file::seal(&self.key, text.as_bytes())?;
        Some(json!({ "type": "block_list_put", "data": B64.encode(sealed), "after": held.version }))
    }
}

#[cfg(test)]
#[path = "block_list_tests.rs"]
mod tests;
