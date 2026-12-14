//! Answers to an organisation's events: Going, Maybe and Can't go (organisations rung 3e, 2026-12-13,
//! docs/design/organisations.md section 8c.2). web/shared/org-answers.js is its twin, held to the same
//! bytes by `scripts/tests/fixtures/org-note-v1.json` (its `answers` part).
//!
//! A LIGHT ITEM, NOT A SIGNED ENTRY. One answer per member per event: 30 members and 100 events a
//! year would use 3,000 of the log's 10,000 changes a year, and every member would check and keep
//! each one forever. So an answer rides in the organisation's sealed note beside `objects` and
//! `passes`, as `"rsvp": [{"at": <ms>, "event": "<event id>", "n": <occurrence>, "say": "yes" |
//! "maybe" | "no"}]`. The sealed message's own signed `from`, which both apps check before reading a
//! note, says whose answer it is, so an answer carries no key and no signature of its own. `n`
//! numbers the event's occurrences (0 for a one-off; humanity_protocol::calendar `Occurrence::n`),
//! which gives the same occurrence in every time zone.
//!
//! READ STRICTLY, THE SAME IN BOTH APPS ([`read_list`]; the class of BUG-516 and BUG-517: a reader
//! the two apps read differently makes members' counts disagree). The list is read only when it is
//! an array of at most [`NOTE_MAX`] items, each an object holding exactly `at`, `event`, `n` and
//! `say`: `event` 32 lowercase hex, `n` and `at` whole numbers from 0 to 2^53 - 1 however written
//! (`strict_json::whole_number`, the envelope's rule), `say` one of the three words. One item read otherwise
//! refuses the whole list (the note's entries are still taken). The note's JSON itself is read by
//! `org::parse_bundle`'s one strict reader before any of this.
//!
//! TAKEN ([`take`]) only from a current member of my copy of the organisation (after the note's own
//! entries are merged) or from my own key (my other devices); anything else is dropped unread and,
//! unlike an entry from a key not seen yet, never set aside to wait. Per member, event and occurrence
//! the larger `at` wins; on the same `at` the larger word in byte order ("yes", then "no", then
//! "maybe"), so every device keeps the same answer whatever order the notes came in. An answer for an
//! event my copy does not hold yet is kept (a newcomer's answers can come before the log that holds
//! the event); at most [`PER_MEMBER_MAX`] are kept per member, the oldest dropped first.
//!
//! RIDING ON THE PASS NOTE TO A NEWCOMER ([`coming`]): a newcomer learns the answers already given
//! from each member's own note carrying that member's pass (the organisation door), with no extra
//! note: the member's answers to occurrences that have not ended ride in it. Answers to what is over,
//! and to an event called off, stay behind.
//!
//! COUNTED AND NAMED ([`tally`]): only current members' answers count, and each is named by the
//! directory's rules: a member who keeps their listing to organisers is counted, not named, to a
//! reader who is not one ("a member"), and a reader who may not read the directory names nobody.

use std::collections::BTreeMap;

use crate::did::did_for_pubkey;
use crate::org::{OrgState, Shown};
use crate::strict_json::whole_number;

/// The most answers one note carries: a longer list is refused whole. At about 90 carried bytes an
/// answer, 512 fill about 46 KB of a note's 53,000 (src/gui/org_mail.rs `NOTE_BYTES_MAX`).
pub const NOTE_MAX: usize = 512;

/// The most answers kept per member of one organisation (the oldest `at` dropped first): enough for
/// a weekly event answered every week for ten years, and a bound on what a member can make my
/// device keep.
pub const PER_MEMBER_MAX: usize = 512;

/// An answer: Going, Maybe or Can't go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Say {
    Yes,
    Maybe,
    No,
}

impl Say {
    /// The three, in the order the card offers them.
    pub const ALL: [Say; 3] = [Say::Yes, Say::Maybe, Say::No];

    /// The word the note carries.
    pub fn word(self) -> &'static str {
        match self {
            Say::Yes => "yes",
            Say::Maybe => "maybe",
            Say::No => "no",
        }
    }

    /// The answer a note's word names, exactly (no other case or spelling).
    pub fn parse(word: &str) -> Option<Say> {
        match word {
            "yes" => Some(Say::Yes),
            "maybe" => Some(Say::Maybe),
            "no" => Some(Say::No),
            _ => None,
        }
    }
}

/// One answer as a note carries it: to occurrence `n` of event `event`, given at `at` (Unix ms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rsvp {
    pub event: String,
    pub n: u64,
    pub say: Say,
    pub at: u64,
}

/// The keys an answer holds, exactly.
const KEYS: [&str; 4] = ["at", "event", "n", "say"];

impl Rsvp {
    /// The note's shape (keys in byte order, as both apps write them).
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({ "at": self.at, "event": self.event, "n": self.n, "say": self.say.word() })
    }

    /// One answer read strictly (the module's READ STRICTLY), or None.
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        let o = v.as_object()?;
        if o.len() != KEYS.len() || !KEYS.iter().all(|k| o.contains_key(*k)) {
            return None;
        }
        let event = o["event"].as_str().filter(|e| crate::calendar::is_id(e))?.to_string();
        let n = whole_number(&o["n"])?;
        let say = Say::parse(o["say"].as_str()?)?;
        let at = whole_number(&o["at"])?;
        Some(Rsvp { event, n, say, at })
    }

    /// Whether this answer wins over one kept as (`say`, `at`): the larger `at`, then the larger word.
    pub fn beats(&self, say: Say, at: u64) -> bool {
        (self.at, self.say.word()) > (at, say.word())
    }
}

/// A note's `rsvp` list read strictly: `None` (the field absent) is no answers; a list read otherwise
/// than the module's rule is refused whole (`None`). See the module's READ STRICTLY.
pub fn read_list(v: Option<&serde_json::Value>) -> Option<Vec<Rsvp>> {
    let list = v?.as_array()?;
    if list.len() > NOTE_MAX {
        return None;
    }
    list.iter().map(Rsvp::from_json).collect()
}

/// The answers a note's text carries (none when it carries none, its list is refused, or the text
/// does not read). The note's bundle runs from its first `{` to its last `}`, as
/// `org::parse_bundle` reads it.
pub fn of_note(note_text: &str) -> Vec<Rsvp> {
    let (Some(a), Some(z)) = (note_text.find('{'), note_text.rfind('}')) else { return Vec::new() };
    if z < a {
        return Vec::new();
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&note_text[a..=z]) else { return Vec::new() };
    read_list(v.get("rsvp")).unwrap_or_default()
}

/// A note's text with `answers` added to its bundle as `"rsvp"` (after `objects` and any `passes`).
pub fn with_answers(note_text: &str, answers: &[Rsvp]) -> String {
    if answers.is_empty() {
        return note_text.to_string();
    }
    let Some(z) = note_text.rfind('}') else { return note_text.to_string() };
    let list = serde_json::Value::Array(answers.iter().map(Rsvp::to_json).collect());
    format!("{},\"rsvp\":{}}}", &note_text[..z], list)
}

/// `answers` with `more` added, one per event and occurrence, the winner kept (an outbox item that
/// takes a later answer before it goes carries only that one).
pub fn merged(answers: &[Rsvp], more: &[Rsvp]) -> Vec<Rsvp> {
    let mut out: Vec<Rsvp> = Vec::with_capacity(answers.len() + more.len());
    for r in answers.iter().chain(more) {
        match out.iter_mut().find(|x| x.event == r.event && x.n == r.n) {
            Some(x) if r.beats(x.say, x.at) => *x = r.clone(),
            Some(_) => {}
            None => out.push(r.clone()),
        }
    }
    out
}

/// The answers one organisation's members gave, as this device keeps them: per member (their
/// `did:hum:` id), event and occurrence, the answer that wins and when it was given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Book {
    answers: BTreeMap<(String, String, u64), (Say, u64)>,
}

impl Book {
    /// How many answers are kept.
    pub fn len(&self) -> usize {
        self.answers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.answers.is_empty()
    }

    /// Keep `r` from the member `did` when it wins over what is kept; true when it changed anything.
    /// Past [`PER_MEMBER_MAX`] for that member, their oldest answer goes.
    pub fn keep(&mut self, did: &str, r: &Rsvp) -> bool {
        let key = (did.to_string(), r.event.clone(), r.n);
        if let Some((say, at)) = self.answers.get(&key) {
            if !r.beats(*say, *at) {
                return false;
            }
        }
        self.answers.insert(key, (r.say, r.at));
        let theirs: Vec<(&(String, String, u64), u64)> = self.answers.iter().filter(|(k, _)| k.0 == did).map(|(k, (_, at))| (k, *at)).collect();
        if theirs.len() > PER_MEMBER_MAX {
            let oldest = theirs.iter().min_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0))).map(|(k, _)| (*k).clone());
            if let Some(k) = oldest {
                self.answers.remove(&k);
            }
        }
        true
    }

    /// The answer the member `did` gave to occurrence `n` of `event`, if any.
    pub fn of(&self, did: &str, event: &str, n: u64) -> Option<(Say, u64)> {
        self.answers.get(&(did.to_string(), event.to_string(), n)).copied()
    }

    /// Every answer the member `did` gave, as a note carries them (in event, then occurrence order).
    pub fn answers_of(&self, did: &str) -> Vec<Rsvp> {
        self.answers.iter().filter(|(k, _)| k.0 == did).map(|((_, event, n), (say, at))| Rsvp { event: event.clone(), n: *n, say: *say, at: *at }).collect()
    }

    /// Every answer to occurrence `n` of `event`: (member did, answer).
    pub fn to(&self, event: &str, n: u64) -> Vec<(&str, Say)> {
        self.answers.iter().filter(|(k, _)| k.1 == event && k.2 == n).map(|(k, (say, _))| (k.0.as_str(), *say)).collect()
    }

    /// The kept shape (the organisations' `answers` file): each answer with the member's id as `who`.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::Value::Array(
            self.answers
                .iter()
                .map(|((who, event, n), (say, at))| {
                    let mut v = Rsvp { event: event.clone(), n: *n, say: *say, at: *at }.to_json();
                    v["who"] = who.clone().into();
                    v
                })
                .collect(),
        )
    }

    /// A book from its kept shape; an item that does not read is left out.
    pub fn from_json(v: &serde_json::Value) -> Self {
        let mut book = Book::default();
        for item in v.as_array().into_iter().flatten() {
            let Some(who) = item.get("who").and_then(|w| w.as_str()).map(str::to_string) else { continue };
            let mut bare = item.clone();
            if let Some(o) = bare.as_object_mut() {
                o.remove("who");
            }
            if let Some(r) = Rsvp::from_json(&bare) {
                book.keep(&who, &r);
            }
        }
        book
    }
}

/// Take the answers a note from `from` carried into `book`, the organisation as my copy folds it once
/// the note's own entries are merged being `st` (None: my copy does not fold). Taken only from my own
/// key (`me`) or a current member of `st`; anything else is dropped. How many changed what is kept.
pub fn take(book: &mut Book, st: Option<&OrgState>, me: &[u8], from: &[u8], answers: &[Rsvp]) -> usize {
    if answers.is_empty() {
        return 0;
    }
    let did = if from == me {
        did_for_pubkey(me)
    } else {
        match st.and_then(|s| s.member(from)) {
            Some(m) => m.did.clone(),
            None => return 0,
        }
    };
    answers.iter().filter(|r| book.keep(&did, r)).count()
}

/// The number of the first occurrence of `event` that has not ended by `now_ms` (a timed one once
/// its end is past, an all-day one at the end of its last day), looking a month ahead and then a year
/// past that, as the Coming up card looks (src/gui/calendar_orgs.rs `coming_up`); None when none is
/// left.
pub fn first_open(event: &crate::org::OrgEvent, now_ms: i64, offset: &dyn Fn(i64) -> i64) -> Option<u64> {
    use crate::calendar::{local_day, occurrences};
    let today = local_day(now_ms, offset);
    let f = event.fields();
    let not_ended = |o: &crate::calendar::Occurrence| match (o.start, o.end) {
        (Some(start), Some(end)) => end.max(start + 1) > now_ms,
        _ => o.last_day >= today,
    };
    [(today, today + 31), (today + 32, today + 400)]
        .into_iter()
        .find_map(|(from, to)| occurrences(&f, from, to, offset).into_iter().find(not_ended))
        .map(|o| u64::from(o.n))
}

/// The answers of the member `did` that ride on their pass note to a newcomer (the module's RIDING
/// ON THE PASS NOTE): those to an event of `st` not called off, for its first occurrence not ended
/// by `now_ms` or a later one.
pub fn coming(st: &OrgState, book: &Book, did: &str, now_ms: i64, offset: &dyn Fn(i64) -> i64) -> Vec<Rsvp> {
    let mut first: BTreeMap<String, Option<u64>> = BTreeMap::new();
    book.answers_of(did)
        .into_iter()
        .filter(|r| {
            let open = first.entry(r.event.clone()).or_insert_with(|| {
                st.events.get(&r.event).filter(|rec| !rec.event.cancelled).and_then(|rec| first_open(&rec.event, now_ms, offset))
            });
            open.is_some_and(|n| r.n >= n)
        })
        .collect()
}

/// The answers to one occurrence as `viewer` may see them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    pub yes: usize,
    pub maybe: usize,
    pub no: usize,
    /// Each answering member, in the directory's order (by id): the answer, and how they are shown
    /// to the viewer (`Shown::Private` for one counted, not named).
    pub who: Vec<(Say, Shown)>,
}

/// The answers of `st`'s current members to occurrence `n` of `event`, as `viewer` may see them (the
/// module's COUNTED AND NAMED).
pub fn tally(st: &OrgState, book: &Book, event: &str, n: u64, viewer: &[u8]) -> Tally {
    let readable = st.directory_for(viewer).is_ok();
    let mut out = Tally::default();
    for (did, say) in book.to(event, n) {
        let Some(m) = st.members.get(did) else { continue };
        match say {
            Say::Yes => out.yes += 1,
            Say::Maybe => out.maybe += 1,
            Say::No => out.no += 1,
        }
        let shown = if readable && st.names(viewer, m) { Shown::Named { did: m.did.clone(), name: m.name.clone(), role: Some(m.role.clone()) } } else { Shown::Private };
        out.who.push((say, shown));
    }
    out
}

#[cfg(test)]
#[path = "org_answers_tests.rs"]
mod tests;
