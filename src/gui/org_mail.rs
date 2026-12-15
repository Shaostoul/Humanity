//! Organisations, rung 2 (docs/design/organisations.md, section 3; 2026-11-15): every change an
//! organisation's log takes reaches every other member, and my own other devices, as a sealed DM,
//! with nobody copying text. The rules here have no socket, so each has a unit test
//! (org_mail_tests.rs); the half that sends and receives is src/engine/org_mail.rs, and the
//! website's twin of these rules is web/shared/org-mail.js.
//!
//! THE NOTE. `[[hum:org:v1]]` and then the carried text (`org::bundle_text`: the organisation's
//! id and whole signed objects), the text of an ordinary signed sealed-sender v2 DM, sealed only to
//! the Kyber768 key on the member's own key card, checked and pinned by this app (engine/dm.rs
//! `control_puts_at`; docs/design/key-cards.md). A server sees padded sealed mail in a member's
//! mailbox: how many, the padded size, which day; never the organisation, the sender or a word of
//! it. It travels through the member's "who can reach me" like any message: when their setting
//! keeps the sender out, the server refuses it (`dm_put_refused`, reason `reach`) and the page says
//! so, with the text to copy as the fallback. A change bigger than one note is split, each note
//! carrying whole objects; the merge takes them in any order and a repeat changes nothing.
//!
//! WHO GETS WHAT ([`recipients`]). My own entry goes to every member of the organisation as it is
//! once the entry applies, except me (so a removed member stops receiving), plus the person a
//! removal names (so they learn they were removed: nothing after it), plus my own mailbox (my other
//! devices). An invitation also goes, as the invitation text (the chain that proves it, never the
//! member list), to the person invited. When the invitee accepts, their app sends the acceptance to
//! the members its invitation names; the inviter's app, seeing an acceptance of its own invitation
//! applied ([`joined_by_my_invitation`]), forwards it to every other member and sends the new member
//! the whole log.
//!
//! WHAT IS TAKEN ([`judge`]). Nothing is applied that does not verify: whatever is taken is merged
//! into the log and the fold (`humanity_protocol::org`) checks every signature, rank and order, and
//! holds an entry until what it follows arrives. Taking is the spam gate in front of that: a note
//! from my own key (another device of mine); from a member of an organisation I am in (or someone
//! with an open invitation or handover there, whose acceptance it carries); or an invitation for me
//! signed by its sender. Anything else is not merged, so someone who was removed, or a stranger,
//! cannot fill my log; a note from someone this device does not know as a member YET (the log that
//! proves them has not arrived) is parked in memory and judged again after every merge.

use std::collections::BTreeSet;

use humanity_protocol::object::Object;
use humanity_protocol::org::{self, Act, OrgState};
use humanity_protocol::org_answers::{self, Rsvp};
use humanity_protocol::org_chat::{self, Line};

use crate::net::dm_pq::CTL_ORG;

/// The most bytes of text one note carries, counted as the sealed inner payload carries it (the
/// text JSON-escaped, passes included: D6 of docs/reference/research/2026-12-08-org-round8/
/// design.md, "packing by bytes"). With the inner's two keys and signature (about 12.3 KB) the
/// inner then fits the largest padding bucket, 65,536 (`dm_pq::DM_PAD_BUCKETS`), and the whole
/// `dm_put` frame, with the recipient's key and an organisation pass of the 8,192-byte maximum on
/// it, stays near 101,100 bytes: about 7 entries a note, or 6 that each follow 16 others.
pub const NOTE_BYTES_MAX: usize = 53_000;

/// The largest `dm_put` frame this app sends (D6): the relay ends the connection of a socket whose
/// message passes 131,072 bytes (src/relay/mod.rs `max_message_size`, T2), so a frame stays under it
/// by 8,192. The packer keeps every note far below; a frame still above it is never sent (BUG-491).
pub const FRAME_MAX: usize = 131_072 - 8_192;

/// At most this many notes wait parked in memory for the log that proves their sender.
pub const PARKED_MAX: usize = 64;

/// Whether a DM's text is an organisation note.
pub fn is_note(text: &str) -> bool {
    text.starts_with(CTL_ORG)
}

fn note_of(org_id: &str, objects: &[Object]) -> String {
    format!("{CTL_ORG}{}", org::bundle_text(org_id, objects))
}

/// The bytes `text` takes inside the sealed inner payload: its JSON string, quotes and escapes
/// included (the inner is JSON, so every `"` of a note's own JSON travels as `\"`).
pub fn carried_bytes(text: &str) -> usize {
    serde_json::to_string(text).map(|s| s.len()).unwrap_or(usize::MAX)
}

/// One note as it goes: its text, and whether it carries organisation passes (its `dm_put` is then
/// marked `carries_pass`, so the relay keeps it 30 days, D7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub text: String,
    pub carries: bool,
}

/// The notes carrying `objects` of organisation `org_id` and the organisation `passes` ([`pack_step`],
/// every note). So a note never grows past the limit however many passes wait (BUG-491: a forwarder
/// holding ten passes for one member once built a 139,930-byte frame and the relay ended its
/// connection).
pub fn pack_notes(org_id: &str, objects: &[Object], passes: &[crate::gui::org_door::NotePass]) -> Vec<Note> {
    pack_step(org_id, objects, passes, &[], &[], usize::MAX).notes.into_iter().map(|n| n.note).collect()
}

/// One note of a packing step ([`pack_step`]): the note, the objects it carries (a range of the
/// objects given), the passes, the answers and the chat lines it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepNote {
    pub note: Note,
    pub objects: std::ops::Range<usize>,
    pub passes: Vec<crate::gui::org_door::NotePass>,
    pub rsvp: Vec<Rsvp>,
    pub say: Vec<Line>,
}

/// What one packing step packed: its notes, and how many of the objects, the passes, the answers and
/// the lines given they carry (always the first ones: what is left waits for the next step).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Step {
    pub notes: Vec<StepNote>,
    pub objects: usize,
    pub passes: usize,
    pub rsvp: usize,
    pub say: usize,
}

/// One packing step (D6, packing by bytes; the website's packStep): at most `max_notes` notes
/// carrying the first of `objects` of organisation `org_id`, the first of the organisation `passes`
/// and the first of the answers `rsvp` (rung 3e, humanity_protocol::org_answers), each note within
/// [`NOTE_BYTES_MAX`] carried bytes. A note takes the waiting passes first, then the answers (at most
/// `org_answers::NOTE_MAX` a note, as the reader takes them), then the chat lines `say` (rung 3g,
/// humanity_protocol::org_chat, at most `org_chat::NOTE_MAX` a note: five lines typed in a row to
/// one member go in one note), then as many whole objects as fit (one object always goes, alone if it
/// must). Answers and lines count in the note's bytes like every other piece ("answers counted in the
/// note's bytes", the 3e row of section 8c.10). Each object's and
/// each pass's carried size is reckoned once and the notes are packed with a running total, so a step
/// is linear in what waits and packs only the notes it can send (BUG-513: re-serialising a whole note
/// for every pass tried took 14 s in a browser with 1,000 passes waiting, and the pump packed every
/// waiting pass to send six notes). The carried size of a note is the empty note's plus each piece's
/// escaped bytes plus a comma between two (JSON escapes character by character, so the sum is exact).
pub fn pack_step(org_id: &str, objects: &[Object], passes: &[crate::gui::org_door::NotePass], rsvp: &[Rsvp], say: &[Line], max_notes: usize) -> Step {
    use crate::gui::org_door::with_passes;
    let empty = carried_bytes(&bare_note(org_id));
    let escaped = |s: &str| carried_bytes(s).saturating_sub(2);
    // An object's bytes inside a note: a note of it alone, less the empty note.
    let object_size: Vec<usize> = objects.iter().map(|o| carried_bytes(&note_of(org_id, std::slice::from_ref(o))).saturating_sub(empty)).collect();
    let pass_size: Vec<usize> = passes.iter().map(|p| escaped(&p.to_json().to_string())).collect();
    let passes_open = escaped(",\"passes\":[]");
    let rsvp_size: Vec<usize> = rsvp.iter().map(|r| escaped(&r.to_json().to_string())).collect();
    let rsvp_open = escaped(",\"rsvp\":[]");
    let say_size: Vec<usize> = say.iter().map(|l| escaped(&l.to_json().to_string())).collect();
    let say_open = escaped(",\"say\":[]");
    let mut step = Step::default();
    let (mut o, mut p, mut r, mut l) = (0, 0, 0, 0);
    while (o < objects.len() || p < passes.len() || r < rsvp.len() || l < say.len()) && step.notes.len() < max_notes {
        let (start_o, start_p, start_r, start_l) = (o, p, r, l);
        let mut size = empty;
        while p < passes.len() {
            let add = pass_size[p] + if p > start_p { 1 } else { passes_open };
            if p > start_p && size + add > NOTE_BYTES_MAX {
                break;
            }
            size += add;
            p += 1;
        }
        while r < rsvp.len() && r - start_r < org_answers::NOTE_MAX {
            let add = rsvp_size[r] + if r > start_r { 1 } else { rsvp_open };
            if (r > start_r || p > start_p) && size + add > NOTE_BYTES_MAX {
                break;
            }
            size += add;
            r += 1;
        }
        while l < say.len() && l - start_l < org_chat::NOTE_MAX {
            let add = say_size[l] + if l > start_l { 1 } else { say_open };
            if (l > start_l || p > start_p || r > start_r) && size + add > NOTE_BYTES_MAX {
                break;
            }
            size += add;
            l += 1;
        }
        while o < objects.len() {
            let add = object_size[o] + usize::from(o > start_o);
            if (o > start_o || p > start_p || r > start_r || l > start_l) && size + add > NOTE_BYTES_MAX {
                break;
            }
            size += add;
            o += 1;
        }
        let ps = passes[start_p..p].to_vec();
        let rs = rsvp[start_r..r].to_vec();
        let ls = say[start_l..l].to_vec();
        let text = org_chat::with_lines(&org_answers::with_answers(&with_passes(&note_of(org_id, &objects[start_o..o]), &ps), &rs), &ls);
        step.notes.push(StepNote { note: Note { carries: !ps.is_empty(), text }, objects: start_o..o, passes: ps, rsvp: rs, say: ls });
    }
    step.objects = o;
    step.passes = p;
    step.rsvp = r;
    step.say = l;
    step
}

/// What a refusal of an organisation note means (D4; the website's onRefused).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// The day's door budget: none go until the relay's next day; it waits.
    BudgetOut,
    /// The server's burst, or a pass of theirs that ran out by the relay's day: it goes again (the
    /// latter the ordinary way, the pass forgotten).
    Again,
    /// Every other refusal (a withdrawn pass, a mute, an unwritable mailbox: the relay's `other`):
    /// the passes it carried for others wait again, and they are listed as not reachable.
    PassesBack,
    /// Its size: dropped (the packer keeps every note far below the limit).
    Drop,
}

/// What the relay's refusal `reason` of a note means; `ran_out` whether the pass of theirs I held ran
/// out by the relay's day. "A note refused for any reason but its size puts its passes back"
/// (BUG-512: only reach, rate and door_budget did, and a forwarder muted by one member lost every
/// pass it carried for them).
pub fn on_refused(reason: &str, ran_out: bool) -> Refused {
    match reason {
        "door_budget" => Refused::BudgetOut,
        "rate" => Refused::Again,
        "reach" if ran_out => Refused::Again,
        "size" => Refused::Drop,
        _ => Refused::PassesBack,
    }
}

/// The notes carrying `objects` of organisation `org_id`, no passes ([`pack_notes`]).
pub fn note_texts(org_id: &str, objects: &[Object]) -> Vec<String> {
    pack_notes(org_id, objects, &[]).into_iter().map(|n| n.text).collect()
}

/// A note carrying no objects, only passes (the organisation door, gui/org_door.rs `with_passes`).
pub fn bare_note(org_id: &str) -> String {
    note_of(org_id, &[])
}

/// The organisation id and objects a note carries, or `None` when it is not a readable note.
pub fn parse_note(text: &str) -> Option<(String, Vec<Object>)> {
    org::parse_bundle(text.strip_prefix(CTL_ORG)?).ok()
}

/// Who an entry I signed goes to, besides my own mailbox: every member of `after` (the
/// organisation with the entry applied) except me, plus the person a removal names. Sorted, once
/// each.
pub fn recipients(after: &OrgState, me: &[u8], act: &Act) -> Vec<Vec<u8>> {
    let mut out: BTreeSet<Vec<u8>> = after.members.values().map(|m| m.key.clone()).filter(|k| k.as_slice() != me).collect();
    if let Act::Remove { who } = act {
        if who.as_slice() != me {
            out.insert(who.clone());
        }
    }
    out.into_iter().collect()
}

/// One delivery of the objects `ids` of `org_id` to `to`: the pump packs it by bytes into as many
/// notes as it takes, a burst at a time at the server's pace (BUG-511: chunks of 7 ids each split
/// into a full note and a note of one).
pub fn delivery(org_id: &str, to: &str, ids: &[String]) -> OutItem {
    OutItem { org: org_id.to_string(), to: to.to_string(), ids: ids.to_vec(), ..OutItem::default() }
}

/// A join's whole log for the newcomer `to`, as one outbox item (section 6, B4): the log of `org_id`
/// from position `from` on, as this device stores it (org::merge only appends); the pump moves the
/// position on as notes go, so the outbox holds one small item per newcomer however long the log
/// (BUG-510: one item per 7 ids, and a write of the whole outbox after every send).
pub fn join_stream(org_id: &str, to: &str, from: usize) -> OutItem {
    OutItem { org: org_id.to_string(), to: to.to_string(), from: Some(from), ..OutItem::default() }
}

/// What to queue when this device signed entry `entry_id`, applied in `after`: the entry to my own
/// mailbox (my other devices) and to every [`recipients`], and for an invitation, the invitation
/// (`invitation`: the ids it carries, `OrgState::invite_bundle`'s) to the person invited.
pub fn deliveries(after: &OrgState, me: &[u8], entry_id: &str, act: &Act, invitation: Option<&[String]>) -> Vec<OutItem> {
    let ids = [entry_id.to_string()];
    let mut out = vec![delivery(&after.org_id, &hex::encode(me), &ids)];
    for k in recipients(after, me, act) {
        out.push(delivery(&after.org_id, &hex::encode(&k), &ids));
    }
    if let (Act::Invite { who, .. }, Some(chain)) = (act, invitation) {
        out.push(delivery(&after.org_id, &hex::encode(who), chain));
    }
    out
}

/// What to do with an organisation note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Take {
    /// Merge it into the log (the fold then checks every entry).
    Merge,
    /// Its sender is not (yet) known here as a member: keep it in memory and judge it again after
    /// the next merge.
    Park,
    /// Not merged: the word says why (logged, never shown).
    Drop(&'static str),
}

/// Whether `objects` (folded as an invitation is) hold an open invitation for `me` made by `from`.
fn invites_me(org_id: &str, objects: &[Object], me: &[u8], from: &[u8], now_ms: u64) -> bool {
    org::fold_invitation(org_id, objects, now_ms).is_ok_and(|st| st.member(me).is_none() && st.open_invites(now_ms).iter().any(|i| i.who == me && i.by == from))
}

/// Judge a note from `from` carrying `incoming` for organisation `org_id`, of which this device
/// holds `mine` (empty: none). See the module's WHAT IS TAKEN.
pub fn judge(org_id: &str, mine: &[Object], incoming: &[Object], me: &[u8], from: &[u8], now_ms: u64) -> Take {
    if from == me {
        return Take::Merge; // another device of mine: only my seed signs as me
    }
    let mut both = mine.to_vec();
    both.extend(incoming.iter().cloned());
    let Ok(view) = org::fold_invitation(org_id, mine, now_ms) else {
        // An organisation this device does not hold: only an invitation for me, from its inviter.
        return if invites_me(org_id, incoming, me, from, now_ms) { Take::Merge } else { Take::Drop("not_invited") };
    };
    let in_it = view.member(me).is_some() || view.open_invites(now_ms).iter().any(|i| i.who == me);
    if !in_it {
        // Removed, left, or never joined: only a new invitation for me.
        return if invites_me(org_id, &both, me, from, now_ms) { Take::Merge } else { Take::Drop("not_mine") };
    }
    let known = |st: &OrgState| {
        st.member(from).is_some() || st.open_invites(now_ms).iter().any(|i| i.who == from) || st.open_transfer(now_ms).is_some_and(|t| t.who == from)
    };
    if known(&view) || org::fold_invitation(org_id, &both, now_ms).is_ok_and(|st| known(&st)) {
        return Take::Merge;
    }
    Take::Park
}

/// The members whose joining applied in `after` but not in `before`, through an invitation `me`
/// made: (their key, the id of their acceptance). The inviter's app forwards each acceptance to the
/// other members and sends the new member the whole log.
pub fn joined_by_my_invitation(before: &OrgState, after: &OrgState, me: &[u8]) -> Vec<(Vec<u8>, String)> {
    let mut out = Vec::new();
    for m in after.members.values() {
        if before.members.contains_key(&m.did) {
            continue;
        }
        let accepted = after.log.iter().find(|l| {
            l.refused.is_none()
                && l.actor == m.key
                && matches!(&l.act, Some(Act::Accept { invite }) if after.invites.get(invite).is_some_and(|i| i.by == me))
        });
        if let Some(line) = accepted {
            out.push((m.key.clone(), line.entry_id.clone()));
        }
    }
    out
}

/// One delivery waiting to go: the objects `ids` of organisation `org`, to the person whose key is
/// `to` (lowercase hex; my own key: my other devices). Kept in the organisations file until sent
/// (src/gui/orgs_store.rs), so a crash or a closed app loses nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OutItem {
    pub org: String,
    pub to: String,
    pub ids: Vec<String>,
    /// Organisation passes the note carries (the door, rung 0, gui/org_door.rs): passes I forward
    /// for a newcomer. My own owed passes are added as it goes out (engine/org_door.rs).
    pub passes: Vec<crate::gui::org_door::NotePass>,
    /// A STREAM (a join's whole log, section 6, B4): the log of `org` from this position on, as
    /// this device stores it (the store only appends), instead of `ids`. The outbox holds a join as
    /// this one item per newcomer, its position moving on as notes go, so the state record stays
    /// small however long the log (BUG-510).
    pub from: Option<usize>,
    /// Answers to the organisation's events (rung 3e, humanity_protocol::org_answers): mine, to every
    /// other member and my own mailbox when I answer, one per event and occurrence (a later answer
    /// takes an earlier one's place while the item waits, `org_answers::merged`).
    pub rsvp: Vec<Rsvp>,
    /// Lines of the organisation's chat (rung 3g, humanity_protocol::org_chat): mine, to every other
    /// member and my own mailbox when I write one; lines written while it waits join it, each once
    /// (`org_chat::merged`), so five lines typed in a row to one member go in one note.
    pub say: Vec<Line>,
}

impl OutItem {
    pub fn to_json(&self) -> serde_json::Value {
        let mut v = serde_json::json!({ "org": self.org, "to": self.to, "ids": self.ids });
        if !self.passes.is_empty() {
            v["passes"] = self.passes.iter().map(crate::gui::org_door::NotePass::to_json).collect();
        }
        if !self.rsvp.is_empty() {
            v["rsvp"] = self.rsvp.iter().map(Rsvp::to_json).collect();
        }
        if !self.say.is_empty() {
            v["say"] = self.say.iter().map(Line::to_json).collect();
        }
        if let Some(n) = self.from {
            v["from"] = n.into();
        }
        v
    }
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        let ids = v["ids"].as_array()?.iter().map(|i| i.as_str().map(str::to_string)).collect::<Option<Vec<_>>>()?;
        let passes = v["passes"].as_array().map(|a| a.iter().filter_map(crate::gui::org_door::NotePass::from_json).collect()).unwrap_or_default();
        let rsvp = org_answers::read_list(v.get("rsvp")).unwrap_or_default();
        let say = org_chat::read_list(v.get("say")).unwrap_or_default();
        Some(Self { org: v["org"].as_str()?.to_string(), to: v["to"].as_str()?.to_string(), ids, passes, from: v["from"].as_u64().map(|n| n as usize), rsvp, say })
    }
}

/// What the page shows of delivery for one organisation, kept in memory by the engine.
#[derive(Debug, Default, Clone)]
pub struct MailState {
    /// Sends whose answer has not come: their `ref`, what they carried, and when they went (one
    /// unanswered for two minutes, or when the connection ends, goes back in the queue, BUG-491).
    pub sent: Vec<(String, OutItem, std::time::Instant)>,
    /// (org, member key hex) the server refused because of the member's "who can reach me".
    pub unreachable: BTreeSet<(String, String)>,
    /// Notes from people not yet known here as members: (org, from hex, objects).
    pub parked: Vec<(String, String, Vec<Object>)>,
}

#[cfg(test)]
#[path = "org_mail_tests.rs"]
mod tests;
