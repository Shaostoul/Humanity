//! My own events on the Calendar (docs/design/organisations.md section 8c.6, rung 3a, 2026-12-10):
//! the per-identity encrypted file that keeps them on this device, and the changes made here. The
//! record and its rules (limits, repeats, the merge) are `humanity_protocol::calendar`; the page is
//! src/gui/pages/calendar.rs; the website's twin is web/shared/calendar-mine.js.
//!
//! WHERE THEY LIVE. One file per identity, `<data folder>/calendar/<hash>.mine` (beside config.json,
//! so a portable install keeps its own), named by 24 hex of BLAKE3(`calendar-mine\n<identity>`),
//! AES-256-GCM under BLAKE3 `derive_key("hum/calendar-mine/v1", seed)` (docs/reference/
//! cryptography.md, "My own events"), written crash-safely: the rule crates/humanity-core/src/sealed_file.rs holds
//! once. Inside, JSON `{"v":1,"events":[...]}`, live events and the deletions kept as markers, the
//! same text the website seals (scripts/tests/fixtures/calendar-event-v1.json holds both to it).
//! Until this rung an event lived in the desktop's plain `personal.json` beside the notes, readable
//! by anyone with the file; that half of personal.json is gone, with no migration (CLAUDE.md, no
//! backwards compatibility before v1.0).
//!
//! A FILE THAT DOES NOT OPEN IS NEVER WRITTEN OVER: renamed aside to `<name>.unreadable-<seconds>`
//! and the list starts empty; one that cannot be read at all keeps this session from saving. The
//! page says which. A record inside an opened file that breaks a rule is dropped, the rest kept.
//!
//! CHANGES. Each change made here is stamped with now, or just after the version it changes (a
//! slow clock never loses an edit); a deletion leaves a marker with the id and time, so an older
//! copy arriving from another device cannot bring the event back. [`Keep::apply`] is that merge
//! (`calendar::wins`: the larger `updated_at`, a deletion winning a tie).
//!
//! BETWEEN MY OWN DEVICES (rung 3b, 2026-12-14, docs/design/organisations.md section 8c.6). Each
//! change made here goes to my other devices exactly as my own tasks do (docs/design/tasks.md
//! sections 2 to 4): a note to myself, `[[hum:cal:v1]]{"events":[...]}` ([`note_texts`], as many
//! records as fit 19,000 bytes, packed by gui/mine_tasks.rs `pack_notes`), signed by me, sealed to my
//! own key, in my own mailbox on every server this device is connected to; my other devices merge
//! it ([`parse_note`], read strictly, then [`Keep::apply`]). The sending and the arrival rule are
//! src/engine/calendar_notes.rs. A change is kept before it is sent: its id waits in `"unsent"` in
//! the same sealed text (left out while empty) until the note went, so a crash or no connection
//! loses nothing. ONLY the events travel, with their deletion markers: the ticks, the reminder
//! chosen for each organisation's event and what rang stay on this device (below). The website's
//! twin of all of it is web/shared/calendar-mine.js, held to the same bytes by
//! scripts/tests/fixtures/calendar-note-v1.json.
//!
//! WHICH CALENDARS SHOW (rung 3d, 2026-12-10). The Calendar's ticks (Mine, then each organisation I
//! belong to) are kept in the same sealed text, as `"hidden"`: the calendars ticked off, left out
//! while none is (so a body with nothing hidden is the fixture's bytes). Kept here, sealed, rather
//! than in config.json, because the organisations' ids would tell anyone holding the file which
//! organisations I belong to. They stay on this device: rung 3b carries records, not this list.
//!
//! REMINDERS (rung 3f, 2026-12-14, docs/design/organisations.md section 8c.4). Two more lists ride
//! in the same sealed text, each left out while empty: `"org_remind"`, the reminder chosen on this
//! device for each organisation's event (its signed entry carries none: it is the same for every
//! member), and `"rang"`, the occurrences whose reminder rang here, so each rings once, also after
//! a restart. Their rules and their strict reading, alike in both apps, are
//! `humanity_protocol::calendar_remind`; the ringing is src/engine/reminders.rs. Sealed here for the
//! same reason as the ticks (the organisations' ids, and when I meant to be where), and on this
//! device only. Not a cache (CLAUDE.md's no-caches rule): they are what this device did and what
//! the person chose; forgetting them changes what rings, not how fast.
//!
//! WHEN. Read the first frame the Calendar draws with the identity unlocked (and again if the
//! identity changes); written on the frame the list changed, once per change. Locked, nothing is
//! read or written and the page says my events open with the identity. Test builds never touch the
//! person's file: `sync` only marks the list ready under a test, and the tests drive `sync_at` and
//! `save_if_changed_at` on folders of their own.

use std::path::{Path, PathBuf};

use humanity_protocol::calendar::{self, Event, Invalid};
use humanity_protocol::calendar_remind::{self as remind, Choice, Rang};
use serde::{Deserialize, Serialize};

use humanity_core::sealed_file::{self, Problem};
use crate::gui::GuiState;
use crate::net::dm_pq::CTL_CAL;

/// The key-derivation domain of the file's key (docs/reference/cryptography.md).
const FILE_KEY_DOMAIN: &str = "hum/calendar-mine/v1";
/// The record's version.
const BODY_VERSION: u32 = 1;
/// The id of my own calendar among the ticks (an organisation's is its id).
pub const MINE: &str = "mine";
/// The most calendars kept ticked off (far more than anyone belongs to; a guard for the file).
const HIDDEN_MAX: usize = 1_000;

/// A calendar's id as the ticks keep it: [`MINE`], or an organisation's id (64 lowercase hex).
pub fn is_calendar_id(id: &str) -> bool {
    id == MINE || (id.len() == 64 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// What is read from the file: the events as JSON first, so one record that does not read drops
/// only itself.
#[derive(Deserialize)]
struct BodyIn {
    v: u32,
    #[serde(default)]
    events: Vec<serde_json::Value>,
    /// The calendars ticked off (the module's words).
    #[serde(default)]
    hidden: Vec<String>,
    /// The organisations' events' reminder choices and what rang (the module's REMINDERS), read
    /// strictly by `calendar_remind`: one item read otherwise refuses its whole list.
    #[serde(default)]
    org_remind: Option<serde_json::Value>,
    #[serde(default)]
    rang: Option<serde_json::Value>,
    /// The ids of events whose latest version has not gone to my other devices yet (rung 3b).
    #[serde(default)]
    unsent: Vec<String>,
}

/// What is written.
#[derive(Serialize)]
struct BodyOut<'a> {
    v: u32,
    events: &'a [Event],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    hidden: &'a [String],
    #[serde(skip_serializing_if = "<[Choice]>::is_empty")]
    org_remind: &'a [Choice],
    #[serde(skip_serializing_if = "<[Rang]>::is_empty")]
    rang: &'a [Rang],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    unsent: &'a [String],
}

/// The lists sealed beside the events, each left out of the text while empty: the calendars ticked
/// off, the two reminder lists (this device's own) and the ids still waiting to go to my other
/// devices.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Lists<'a> {
    pub hidden: &'a [String],
    pub org_remind: &'a [Choice],
    pub rang: &'a [Rang],
    pub unsent: &'a [String],
}

/// The text sealed into the file for `records` and the lists beside them (with none of those, the
/// calendar-event fixture's `body` for its records; with the ticks and both reminder lists, the
/// calendar-remind fixture's; with the ids waiting to go, the calendar-note fixture's).
pub(crate) fn body_text(records: &[Event], l: Lists) -> String {
    serde_json::to_string(&BodyOut { v: BODY_VERSION, events: records, hidden: l.hidden, org_remind: l.org_remind, rang: l.rang, unsent: l.unsent }).unwrap_or_default()
}

/// My own events as GuiState keeps them: every record (live and deleted), whose file they came
/// from, and how the last read and write went.
#[derive(Debug, Default)]
pub struct Keep {
    /// Every record held, live events and deletions, in the order made here or read.
    records: Vec<Event>,
    /// The calendars ticked off on this device (the module's words), sorted.
    hidden: Vec<String>,
    /// The reminder chosen on this device for each organisation's event (the module's REMINDERS).
    org_remind: Vec<Choice>,
    /// The occurrences whose reminder rang on this device (the module's REMINDERS).
    rang: Vec<Rang>,
    /// The ids of events changed here whose latest version has not gone to my other devices yet,
    /// oldest first (the module's BETWEEN MY OWN DEVICES): kept in the file.
    unsent: Vec<String>,
    /// A change marked an id unsent since engine/calendar_notes.rs last looked: it tries to send on
    /// its next look, once (with no server connected the ids wait for the next connection's member
    /// list). In memory only.
    send_due: bool,
    /// The identity whose file was read; None before the first read (or while locked).
    loaded_for: Option<String>,
    /// The file's text as last read or written, so an unchanged frame writes nothing.
    last: Option<String>,
    /// Set when the file did not open as it was.
    pub problem: Option<Problem>,
    /// A write of this text failed, and why: tried once per change, not every frame.
    pub failed: Option<(String, String)>,
}

impl Keep {
    /// Records for an already-unlocked identity, never written anywhere (the page snapshots and
    /// tests). Records that break a rule are dropped.
    pub fn in_memory_for(identity_hex: &str, records: Vec<Event>) -> Keep {
        let records: Vec<Event> = records.into_iter().filter_map(|r| r.normalized().ok()).collect();
        let last = Some(body_text(&records, Lists::default()));
        Keep { records, loaded_for: Some(identity_hex.to_lowercase()), last, ..Keep::default() }
    }

    /// The text this list seals into its file.
    fn text(&self) -> String {
        body_text(&self.records, Lists { hidden: &self.hidden, org_remind: &self.org_remind, rang: &self.rang, unsent: &self.unsent })
    }

    /// The ids of events whose latest version waits to go to my other devices, oldest first.
    pub fn unsent(&self) -> &[String] {
        &self.unsent
    }

    /// Remember that the latest versions of `ids` have not gone to my other devices yet; the next
    /// look of engine/calendar_notes.rs tries to send them.
    pub fn mark_unsent(&mut self, ids: &[String]) {
        for id in ids {
            if !self.unsent.contains(id) {
                self.unsent.push(id.clone());
            }
        }
        self.send_due = true;
    }

    /// The latest versions of `ids` went to my other devices: they no longer wait.
    pub fn sent(&mut self, ids: &[String]) {
        self.unsent.retain(|id| !ids.contains(id));
    }

    /// Was a change marked unsent since the last look? Clears the flag (the look tries once).
    pub fn take_send_due(&mut self) -> bool {
        std::mem::take(&mut self.send_due)
    }

    /// The record held for `id`, a live event or its deletion marker.
    pub fn record(&self, id: &str) -> Option<&Event> {
        self.records.iter().find(|r| r.id == id)
    }

    /// The reminder chosen on this device for the event `event` of the organisation `org_id`:
    /// Some(minutes, or None for no reminder) when one is kept; None when none is, and the default
    /// applies (`data/calendar/event_form.json`'s `org_remind_default`).
    pub fn org_remind(&self, org_id: &str, event: &str) -> Option<Option<u32>> {
        remind::choice_of(&self.org_remind, org_id, event)
    }

    /// Keep `minutes` (or no reminder) as this device's choice for the organisation's event; saved
    /// with the file like any change. False when nothing changed or the choice is not one to keep.
    pub fn set_org_remind(&mut self, org_id: &str, event: &str, minutes: Option<u32>) -> bool {
        remind::set_choice(&mut self.org_remind, org_id, event, minutes)
    }

    /// Has this occurrence's reminder rung on this device?
    pub fn has_rung(&self, r: &Rang) -> bool {
        self.rang.contains(r)
    }

    /// This occurrence's reminder rang: remembered (saved with the file), so it never rings again.
    pub fn note_rang(&mut self, r: Rang) {
        if !self.has_rung(&r) {
            self.rang.push(r);
        }
    }

    /// Forget what rang more than a day before `now_ms` (`calendar_remind::prune`).
    pub fn forget_old_rang(&mut self, now_ms: i64) -> bool {
        remind::prune(&mut self.rang, now_ms)
    }

    /// Whether the calendar `id` (`MINE` or an organisation's) is ticked to show.
    pub fn shows(&self, id: &str) -> bool {
        !self.hidden.iter().any(|h| h == id)
    }

    /// Tick the calendar `id` on or off; saved with the file like any change.
    pub fn set_shown(&mut self, id: &str, on: bool) {
        match (on, self.hidden.binary_search_by(|h| h.as_str().cmp(id))) {
            (true, Ok(i)) => {
                self.hidden.remove(i);
            }
            (false, Err(i)) if is_calendar_id(id) && self.hidden.len() < HIDDEN_MAX => self.hidden.insert(i, id.to_string()),
            _ => {}
        }
    }

    /// The live events, in the order they were made or read.
    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.records.iter().filter(|r| !r.deleted)
    }

    /// The live event with this id.
    pub fn get(&self, id: &str) -> Option<&Event> {
        self.events().find(|e| e.id == id)
    }

    /// Every record held, deletions included (what the file and a note carry).
    pub fn records(&self) -> &[Event] {
        &self.records
    }

    /// The time a change made here at `now` carries: now, or just after the version it changes.
    fn stamp(&self, id: &str, now: u64) -> u64 {
        let before = self.records.iter().find(|r| r.id == id).map(|r| r.updated_at).unwrap_or(0);
        now.max(before + 1)
    }

    /// Put a version in place of whatever is held for its id (the caller decided it wins).
    fn put(&mut self, record: Event) {
        match self.records.iter_mut().find(|r| r.id == record.id) {
            Some(slot) => *slot = record,
            None => self.records.push(record),
        }
    }

    /// Keep `event` as made or changed here at `now`: a new one (its id not held) or a new version
    /// of a live one. It is stamped, then checked against the record's rules; refused, nothing
    /// changes. A deleted event is not brought back this way. Kept, it waits to go to my other
    /// devices (marked unsent, rung 3b).
    pub fn save_event(&mut self, mut event: Event, now: u64) -> Result<(), Invalid> {
        if self.records.iter().any(|r| r.id == event.id && r.deleted) {
            return Err(Invalid::Id);
        }
        event.deleted = false;
        event.updated_at = self.stamp(&event.id, now);
        let event = event.normalized()?;
        let id = event.id.clone();
        self.put(event);
        self.mark_unsent(&[id]);
        Ok(())
    }

    /// Delete the live event `id` at `now`: a deletion marker takes its place, and waits to go to
    /// my other devices. False when no live event has that id.
    pub fn delete(&mut self, id: &str, now: u64) -> bool {
        if self.get(id).is_none() {
            return false;
        }
        let at = self.stamp(id, now);
        self.put(Event::gone(id, at));
        self.mark_unsent(&[id.to_string()]);
        true
    }

    /// Take in records from elsewhere (the notes from my other devices, rung 3b): each replaces what
    /// is held when it wins the merge (`calendar::wins`); one that breaks a rule is dropped. Nothing
    /// taken in is marked unsent (it came from a device that sent it). True when anything changed.
    pub fn apply(&mut self, records: Vec<Event>) -> bool {
        let mut changed = false;
        for record in records.into_iter().filter_map(|r| r.normalized().ok()) {
            let wins = match self.records.iter().find(|r| r.id == record.id) {
                Some(held) => calendar::wins(&record, held),
                None => true,
            };
            if wins {
                self.put(record);
                changed = true;
            }
        }
        changed
    }
}

/// The unlocked identity: its key holder and its public key (hex). None while locked or before an
/// identity exists.
fn identity(state: &GuiState) -> Option<(crate::net::keys::IdentityKeys, String)> {
    let keys = state.identity.identity_keys.clone()?;
    let key = state.profile.profile_public_key.trim();
    (!key.is_empty()).then(|| (keys, key.to_lowercase()))
}

/// Whether my events may be shown and changed now: the identity is unlocked and its file was read.
pub fn ready(state: &GuiState) -> bool {
    identity(state).is_some_and(|(_, key)| state.tools.calendar.loaded_for.as_deref() == Some(key.as_str()))
}

/// The folder the files live in (beside config.json, so a portable install keeps its own).
fn dir() -> PathBuf {
    crate::config::AppConfig::config_path().with_file_name("calendar")
}

pub(crate) fn path_in(dir: &Path, identity_hex: &str) -> PathBuf {
    sealed_file::path_in(dir, "calendar-mine", identity_hex, "mine")
}

/// Read this identity's file in `dir` into the list, once per identity.
pub(crate) fn sync_at(state: &mut GuiState, dir: &Path) {
    let Some((keys, me)) = identity(state) else { return };
    if state.tools.calendar.loaded_for.as_deref() == Some(me.as_str()) {
        return;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    let (records, mut hidden, org_remind, rang, mut unsent, problem) = match sealed_file::read_json::<BodyIn>(&path_in(dir, &me), &key, |b| b.v == BODY_VERSION, "calendar") {
        Ok(Some(body)) => (
            body.events
                .into_iter()
                .filter_map(|v| serde_json::from_value::<Event>(v).ok())
                .filter_map(|e| e.normalized().ok())
                .collect(),
            body.hidden,
            remind::read_choices(body.org_remind.as_ref()),
            remind::read_rang(body.rang.as_ref()),
            body.unsent,
            None,
        ),
        Ok(None) => (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), None),
        Err(p) => (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Some(p)),
    };
    hidden.retain(|h| is_calendar_id(h));
    hidden.sort();
    hidden.dedup();
    hidden.truncate(HIDDEN_MAX);
    // An id waits only for a record held, and once.
    let mut seen = std::collections::HashSet::new();
    unsent.retain(|id| records.iter().any(|r: &Event| &r.id == id) && seen.insert(id.clone()));
    let last = Some(body_text(&records, Lists { hidden: &hidden, org_remind: &org_remind, rang: &rang, unsent: &unsent }));
    // What waited from the last run tries to go on the next look (engine/calendar_notes.rs).
    let send_due = !unsent.is_empty();
    state.tools.calendar = Keep { records, hidden, org_remind, rang, unsent, send_due, loaded_for: Some(me), last, problem, failed: None };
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
    if !ready(state) || state.tools.calendar.problem.as_ref().is_some_and(Problem::blocks_saving) {
        return Save::Nothing;
    }
    let Some((keys, me)) = identity(state) else { return Save::Nothing };
    let text = state.tools.calendar.text();
    if state.tools.calendar.last.as_deref() == Some(text.as_str()) || state.tools.calendar.failed.as_ref().is_some_and(|(t, _)| *t == text) {
        return Save::Nothing;
    }
    let key = keys.file_key(FILE_KEY_DOMAIN);
    match sealed_file::write(&path_in(dir, &me), &key, text.as_bytes()) {
        Ok(_written) => {
            state.tools.calendar.last = Some(text);
            state.tools.calendar.failed = None;
            Save::Written
        }
        Err(e) => {
            log::warn!("[calendar] my events were not saved: {e}");
            state.tools.calendar.failed = Some((text, e));
            Save::Failed
        }
    }
}

/// Read the person's file before the page draws. Under a test it only marks the list ready for the
/// unlocked identity, touching no file.
pub fn sync(state: &mut GuiState) {
    if cfg!(test) {
        if let Some((_, me)) = identity(state) {
            if state.tools.calendar.loaded_for.as_deref() != Some(me.as_str()) {
                let records = std::mem::take(&mut state.tools.calendar.records);
                let (org_remind, rang) = (std::mem::take(&mut state.tools.calendar.org_remind), std::mem::take(&mut state.tools.calendar.rang));
                let (unsent, send_due) = (std::mem::take(&mut state.tools.calendar.unsent), state.tools.calendar.send_due);
                state.tools.calendar = Keep { org_remind, rang, unsent, send_due, ..Keep::in_memory_for(&me, records) };
                state.tools.calendar.last = Some(state.tools.calendar.text());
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

// ── The note to myself that carries my events (rung 3b) ───────────────────────────────────────

/// A record's fields in a note: these two always, the rest when not empty (the writer leaves empty
/// ones out, `calendar::Event`'s field order).
const NOTE_REQUIRED: [&str; 2] = ["id", "updated_at"];
const NOTE_OPTIONAL: [&str; 13] = ["deleted", "title", "day", "last_day", "at", "until", "repeat", "repeat_until", "place", "details", "color", "cancelled", "remind"];

/// Does this DM text start with the marker? Such a text is never shown as a message, whether or not
/// the rest reads.
pub fn is_note(text: &str) -> bool {
    text.starts_with(CTL_CAL)
}

/// The notes that carry `records` (live events and deletion markers), in order, as many in each as
/// fit 19,000 bytes: `[[hum:cal:v1]]{"events":[...]}`, each record written as the file and the
/// website write it (`calendar::json`).
pub fn note_texts(records: &[Event]) -> Vec<String> {
    crate::gui::mine_tasks::pack_notes(CTL_CAL, "events", records.iter().map(calendar::json))
}

/// The records a note carries, read strictly and alike in both apps (BUG-517's rule; the website's
/// `parseNote` is its twin, both held to scripts/tests/fixtures/calendar-note-v1.json): nothing for
/// a text that is not a note, whose JSON does not read by the strict JSON rule
/// (`humanity_protocol::strict_json`: no key named twice, every number a whole number written as one
/// up to 2^53 - 1, Unicode), or that holds anything beside `events` (so a note never carries this
/// device's ticks, reminder choices or what rang); and each record exactly the event record's
/// fields, `id` and `updated_at` always there, none written null, each of its kind, then the
/// record's own rules (`Event::normalized`: a deletion keeps its id and time only), or that record
/// is left out.
pub fn parse_note(text: &str) -> Vec<Event> {
    use humanity_protocol::strict_json;
    let Some(json) = text.strip_prefix(CTL_CAL) else { return Vec::new() };
    let Ok(value) = strict_json::parse(json) else { return Vec::new() };
    if !strict_json::exact_fields(&value, &["events"], &[]) {
        return Vec::new();
    }
    let Some(list) = value["events"].as_array() else { return Vec::new() };
    list.iter()
        .filter(|r| strict_json::exact_fields(r, &NOTE_REQUIRED, &NOTE_OPTIONAL) && r.as_object().is_some_and(|o| o.values().all(|v| !v.is_null())))
        .filter_map(|r| serde_json::from_value::<Event>(r.clone()).ok())
        .filter_map(|e| e.normalized().ok())
        .collect()
}

#[cfg(test)]
#[path = "calendar_mine_tests.rs"]
mod tests;
