//! An organisation's chat (organisations rung 3g, 2026-12-14, docs/design/organisations.md section
//! 8c.2): the `say` light item of an organisation's note, its strict reader, who a line is taken
//! from, and the lines one device keeps. web/shared/org-chat.js is its twin, held to the same
//! answers by the `say` part of `scripts/tests/fixtures/org-note-v1.json`.
//!
//! A LIGHT ITEM, NOT A SIGNED ENTRY. Hundreds of lines a day would use the log's 10,000 changes in a
//! month, and every member would check and keep each one forever. So a line rides in the
//! organisation's sealed note beside `objects`, `passes` and `rsvp`, as `"say": [{"id": "<32 hex>",
//! "re": "<line id>"?, "text": "...", "ts": <ms>}]`. The sealed message's own signed `from`, which
//! both apps check before reading a note, says whose line it is, so a line carries no key and no
//! signature of its own.
//!
//! READ STRICTLY, THE SAME IN BOTH APPS ([`read_list`]; the class of BUG-516 and BUG-517: a reader
//! the two apps read differently shows members different conversations). The list is read only when
//! it is an array of at most [`NOTE_MAX`] items, each an object holding `id`, `text` and `ts` and
//! perhaps `re`, nothing else (`strict_json::exact_fields`): `id` and `re` 32 lowercase hex, `ts` a
//! whole number from 0 to 2^53 - 1 however written (`strict_json::whole_number`, the envelope's
//! rule, since the note's carrier was parsed before this reader), `text` 1 to [`TEXT_MAX`]
//! characters (Unicode scalar values) holding no control character but the line break and the tab
//! (`calendar::words_ok`, an announcement's rule). One item read otherwise refuses the whole list
//! (the note's entries, passes and answers are still taken).
//!
//! TAKEN ([`take`]) only from a current member of my copy of the organisation (after the note's own
//! entries are merged) or from my own key (my other devices); anything else is dropped unread and,
//! unlike an entry from a key not seen yet, never set aside to wait. Nobody edits or removes a line
//! in rung 3, so a line is kept once, by its sender and id: a member who repeats another member's
//! id keeps their own line, and never hides the other's.
//!
//! NO EARLIER LINES FOR A NEWCOMER. Nothing here looks at dates: a line goes only to the members of
//! the sender's copy when it is written (`OrgsPage::say`), and neither the whole log a newcomer is
//! sent nor the note carrying a member's pass carries lines, so a newcomer's app holds none from
//! before they joined (the P2P groups' default; section 8c.5).

use std::collections::BTreeSet;

use crate::calendar::{is_id, words_ok};
use crate::org::{OrgState, Shown};
use crate::strict_json::{exact_fields, whole_number};

/// The most lines one note carries: a longer list is refused whole. A short line is about 90
/// carried bytes, so 512 fill about 46 KB of a note's 53,000 (src/gui/org_mail.rs `NOTE_BYTES_MAX`);
/// a long one is packed alone.
pub const NOTE_MAX: usize = 512;

/// The longest line, in characters: an ordinary line then stays in the 16,384-byte padding size
/// (section 8c.2).
pub const TEXT_MAX: usize = 2_000;

/// The keys a line holds, always; and the one it may hold.
const KEYS: [&str; 3] = ["id", "text", "ts"];
const OPTIONAL: [&str; 1] = ["re"];

/// One line as a note carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// 32 lowercase hex, 128 random bits.
    pub id: String,
    /// When its writer's app wrote it (Unix ms), as that app said.
    pub ts: u64,
    pub text: String,
    /// The line it answers, by id.
    pub re: Option<String>,
}

/// What is wrong with a line's words, or None: `empty`, `too_long` (past [`TEXT_MAX`] characters) or
/// `control` (a control character other than the line break and the tab).
pub fn text_problem(text: &str) -> Option<&'static str> {
    if text.is_empty() {
        Some("empty")
    } else if !words_ok(text, usize::MAX, true) {
        Some("control")
    } else if text.chars().count() > TEXT_MAX {
        Some("too_long")
    } else {
        None
    }
}

impl Line {
    /// A new line of mine: `id` from 16 random bytes, dated `ts`. Err with [`text_problem`]'s word.
    pub fn new(id: [u8; 16], ts: u64, text: &str, re: Option<&str>) -> Result<Line, &'static str> {
        if let Some(p) = text_problem(text) {
            return Err(p);
        }
        if re.is_some_and(|r| !is_id(r)) {
            return Err("re");
        }
        Ok(Line { id: hex::encode(id), ts, text: text.to_string(), re: re.map(str::to_string) })
    }

    /// The note's shape (keys in byte order, as both apps write them).
    pub fn to_json(&self) -> serde_json::Value {
        let mut v = serde_json::json!({ "id": self.id, "text": self.text, "ts": self.ts });
        if let Some(re) = &self.re {
            v["re"] = re.clone().into();
        }
        v
    }

    /// One line read strictly (the module's READ STRICTLY), or None.
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        if !exact_fields(v, &KEYS, &OPTIONAL) {
            return None;
        }
        let id = v["id"].as_str().filter(|s| is_id(s))?.to_string();
        let ts = whole_number(&v["ts"])?;
        let text = v["text"].as_str().filter(|s| text_problem(s).is_none())?.to_string();
        let re = match v.get("re") {
            None => None,
            Some(r) => Some(r.as_str().filter(|s| is_id(s))?.to_string()),
        };
        Some(Line { id, ts, text, re })
    }
}

/// A note's `say` list read strictly: `None` (the field absent) is no lines; a list read otherwise
/// than the module's rule is refused whole (`None`).
pub fn read_list(v: Option<&serde_json::Value>) -> Option<Vec<Line>> {
    let list = v?.as_array()?;
    if list.len() > NOTE_MAX {
        return None;
    }
    list.iter().map(Line::from_json).collect()
}

/// The lines a note's text carries (none when it carries none, its list is refused, or the text
/// does not read). The note's bundle runs from its first `{` to its last `}`, as `org::parse_bundle`
/// reads it.
pub fn of_note(note_text: &str) -> Vec<Line> {
    let (Some(a), Some(z)) = (note_text.find('{'), note_text.rfind('}')) else { return Vec::new() };
    if z < a {
        return Vec::new();
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&note_text[a..=z]) else { return Vec::new() };
    read_list(v.get("say")).unwrap_or_default()
}

/// A note's text with `lines` added to its bundle as `"say"` (after `objects`, `passes` and `rsvp`).
pub fn with_lines(note_text: &str, lines: &[Line]) -> String {
    if lines.is_empty() {
        return note_text.to_string();
    }
    let Some(z) = note_text.rfind('}') else { return note_text.to_string() };
    let list = serde_json::Value::Array(lines.iter().map(Line::to_json).collect());
    format!("{},\"say\":{}}}", &note_text[..z], list)
}

/// `lines` with `more` added, each id once, in the order written (a waiting delivery takes the lines
/// queued after it: five lines typed in a row to one member go in one note).
pub fn merged(lines: &[Line], more: &[Line]) -> Vec<Line> {
    let mut out = lines.to_vec();
    for l in more {
        if !out.iter().any(|x| x.id == l.id) {
            out.push(l.clone());
        }
    }
    out
}

/// A line as one device keeps it: whose (the sender's id, `did:hum:...`, as the answers' book
/// names a member: a key is 3,904 hex digits, and the log holds it once), the line, and when this
/// device got it (Unix ms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub from: String,
    pub line: Line,
    pub got: u64,
}

impl Kept {
    /// The kept shape (one record of the organisation's lines part, src/gui/orgs_store.rs).
    pub fn to_json(&self, org: &str) -> serde_json::Value {
        serde_json::json!({ "org": org, "from": self.from, "got": self.got, "line": self.line.to_json() })
    }

    /// A kept line and its organisation from the kept shape, or None.
    pub fn from_json(v: &serde_json::Value) -> Option<(String, Kept)> {
        let org = v["org"].as_str()?.to_string();
        let from = v["from"].as_str().filter(|f| f.starts_with("did:hum:") && f.len() <= 64)?.to_string();
        let got = v["got"].as_u64()?;
        let line = Line::from_json(&v["line"])?;
        Some((org, Kept { from, line, got }))
    }
}

/// One organisation's lines as this device keeps them, oldest first (by the writer's date, then the
/// writer and the id, so every device lists them in one order whatever order they came in).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chat {
    lines: Vec<Kept>,
    seen: BTreeSet<(String, String)>,
}

impl Chat {
    /// Keep `k` unless a line of that sender with that id is kept already; true when it was new.
    pub fn keep(&mut self, k: Kept) -> bool {
        if !self.seen.insert((k.from.clone(), k.line.id.clone())) {
            return false;
        }
        let key = |x: &Kept| (x.line.ts, x.from.clone(), x.line.id.clone());
        let at = self.lines.partition_point(|x| key(x) <= key(&k));
        self.lines.insert(at, k);
        true
    }

    /// Every line kept, oldest first.
    pub fn lines(&self) -> &[Kept] {
        &self.lines
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

/// Take the lines a note from `from` carried into `chat`, the organisation as my copy folds it once
/// the note's own entries are merged being `st` (None: my copy does not fold). Taken only from my
/// own key (`me`) or a current member of `st`; anything else is dropped. The lines newly kept.
pub fn take(chat: &mut Chat, st: Option<&OrgState>, me: &[u8], from: &[u8], lines: &[Line], got: u64) -> Vec<Kept> {
    if lines.is_empty() {
        return Vec::new();
    }
    let who = if from == me {
        crate::did::did_for_pubkey(me)
    } else {
        match st.and_then(|s| s.member(from)) {
            Some(m) => m.did.clone(),
            None => return Vec::new(),
        }
    };
    lines.iter().map(|l| Kept { from: who.clone(), line: l.clone(), got }).filter(|k| chat.keep(k.clone())).collect()
}

/// How `viewer` sees the writer of a line kept under `from` (a member's id), by the directory's own
/// rules: named (their listed name, or their id) when `viewer` may read the directory and it names
/// them, `Private` ("a member") when it does not (an organisers-only listing, or a directory only
/// organisers read), so the chat shows no name the directory hides. Someone no longer a member is
/// named by their id only.
pub fn writer(st: &OrgState, viewer: &[u8], from: &str) -> Shown {
    let readable = st.directory_for(viewer).is_ok();
    match st.members.get(from) {
        Some(m) if m.key == viewer || (readable && st.names(viewer, m)) => Shown::Named { did: m.did.clone(), name: m.name.clone(), role: Some(m.role.clone()) },
        Some(_) => Shown::Private,
        None => Shown::Named { did: from.to_string(), name: None, role: None },
    }
}

#[cfg(test)]
#[path = "org_chat_tests.rs"]
mod tests;
