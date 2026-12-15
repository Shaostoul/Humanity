//! The organisation door, rung 0 (2026-12-09; docs/reference/research/2026-12-08-org-round8/design.md,
//! section 3, D1 to D5): the desktop's rules, with no socket, so each has a unit test
//! (org_door_tests.rs). The half that talks to the relay is src/engine/org_door.rs; the website's
//! twin of these rules is web/shared/org-door.js.
//!
//! WHAT A PASS IS. Each member's app gives every other member an organisation pass (pq_crypto
//! `build_org_pass`): "this member's notes of this organisation may come into my mailbox until day
//! N, whatever my message settings". The relay checks it (handlers/door.rs) and marks what came in
//! through it, so this app takes door mail into the organisation layer only, never as a message.
//! A pass names no organisation; its serial is derived from my seed, the organisation and the
//! member, the same on every device of mine, so one withdrawal covers every renewal.
//!
//! WHAT THIS FILE DECIDES.
//! - Which passes a note carries ([`NotePass`], the `passes` field of the note's bundle, which
//!   rung 2's reader ignores): the invitation carries the inviter's 30-day pass, the acceptance
//!   the newcomer's pass for the inviter, and a newcomer's passes for members it has proven go
//!   through a forwarder (a member whose pass it holds), who puts each in that member's note.
//! - Which door notes are taken ([`gate`], D3): only an organisation note of the organisation its
//!   pass was given for, from my own key, a current member, or (before I am a member) one my stored
//!   copy knows; from a member who lost membership here it is dropped and its serial marked, so a
//!   removal row is written at the next read of my rows.
//! - Who lost membership ([`turned_lost`]): removed, invitation withdrawn, joining voided; leaving
//!   withdraws nothing. The KEEPING ENTRY a removal row's tag names ([`keeping_entries`]).
//! - What a read of my rows (`cert_rows`) leads to ([`reconcile`]): removal rows kept, deleted
//!   or written, switches renewed, passes renewed or sent again.
//!
//! THE RECORD ([`DoorRecord`]) is saved beside the organisations file, in a file of its own
//! (`<hash>.door`, encrypted under the same key: gui/orgs_store.rs), so its marks and named tags
//! survive a restart even when the copy itself cannot be saved. Nothing in it is a copy of the
//! relay's rows (the no-caches rule): rows are read fresh before every batch.

use std::collections::{BTreeMap, BTreeSet};

use humanity_protocol::org::{Act, OrgState};
use humanity_protocol::pq_crypto::{
    org_pass_serial, org_pass_tag, verify_org_pass, ORG_PASS_ALL, ORG_PASS_DAYS, ORG_PASS_INVITE_DAYS,
};

/// A pass is renewed once fewer than this many days remain (`ORG_PASS_DAYS` / 2, D4), and a switch
/// row withdrawn again (D5, *One record*).
pub const RENEW_UNDER_DAYS: i64 = ORG_PASS_DAYS / 2;
/// A pass not yet used goes again after this many days (D4, *Resend until used*).
pub const RESEND_DAYS: i64 = 7;
/// A day in milliseconds (X3's "signed nothing for a day").
const DAY_MS: u64 = 86_400_000;
/// The most organisation rows a key holds at the relay (storage/org_rows.rs `ORG_ROWS_MAX`): a
/// dropped note never writes a row past it.
pub const ROWS_MAX: usize = 4_096;
/// The share of a day's door budget kept for this person's own changes (D4, *A reserve*): below it
/// the app stops answering and streaming histories.
pub const RESERVE_BYTES: u64 = 64 * 1024 * 1024;

/// One pass carried in a note: `pass` is the JSON text; `from` the key that signed it when that is
/// not the note's sender (a pass a forwarder passes on), `to` the key it lets in when that is not
/// the note's recipient (a newcomer's pass for a member, in its note to the forwarder).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotePass {
    pub from: Option<String>,
    pub to: Option<String>,
    pub pass: String,
}

impl NotePass {
    pub fn to_json(&self) -> serde_json::Value {
        let mut v = serde_json::json!({ "pass": self.pass });
        if let Some(f) = &self.from {
            v["from"] = f.clone().into();
        }
        if let Some(t) = &self.to {
            v["to"] = t.clone().into();
        }
        v
    }
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
        Some(Self { from: s("from"), to: s("to"), pass: s("pass")? })
    }
}

/// A note's text with `passes` added to its bundle (rung 2's reader ignores the field).
pub fn with_passes(note_text: &str, passes: &[NotePass]) -> String {
    if passes.is_empty() {
        return note_text.to_string();
    }
    let Some(z) = note_text.rfind('}') else { return note_text.to_string() };
    let list = serde_json::Value::Array(passes.iter().map(NotePass::to_json).collect());
    format!("{},\"passes\":{}}}", &note_text[..z], list)
}

/// The passes a note's text carries (none when it carries none, or does not read).
pub fn passes_of(note_text: &str) -> Vec<NotePass> {
    let (Some(a), Some(z)) = (note_text.find('{'), note_text.rfind('}')) else { return Vec::new() };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&note_text[a..=z]) else { return Vec::new() };
    v["passes"].as_array().map(|list| list.iter().filter_map(NotePass::from_json).take(64).collect()).unwrap_or_default()
}

/// A pass I gave: its serial, last day and text, the relay day it last went out, whether a door
/// note of its grantee came through it (with that `until` or a later one) since, and how many times
/// it went (a resend through a forwarder takes the next forwarder in turn, D4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Given {
    pub serial: String,
    pub until: i64,
    pub pass: String,
    pub sent_day: i64,
    pub used: bool,
    pub sends: u32,
}

/// A pass someone gave me: its text, serial and last day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub pass: String,
    pub serial: String,
    pub until: i64,
}

/// A serial this device dropped a door note through (D5, *Reconciling*): the organisation and key,
/// and the keeping entries it has named in rows written on dropped notes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mark {
    pub org: String,
    pub who: String,
    pub pending: bool,
    pub named: Vec<String>,
}

/// The door's record for one identity (saved beside the organisations file).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DoorRecord {
    /// (org, grantee hex) -> the pass I gave.
    pub given: BTreeMap<(String, String), Given>,
    /// (org, issuer hex) -> the pass they gave me.
    pub held: BTreeMap<(String, String), Held>,
    /// (org, grantee hex or "all") I turned off: each member's own switch, and the whole
    /// organisation's, a row of its own under the serial of "all" (D5, *Kinds*: turning "all" back
    /// on deletes only that row, so a member turned off one by one stays off, BUG-497).
    pub off: BTreeSet<(String, String)>,
    /// Switches the relay was seen holding (a switch row read back), with that row's `org_until`:
    /// one later missing while that day is still ahead was turned back on by another device of
    /// mine; one missing after it ran out at the relay is written again (BUG-496: a device away
    /// longer than the row's days read it as turned back on, and minted a pass).
    pub confirmed: BTreeMap<(String, String), i64>,
    /// Switches turned back on here that the relay may still hold (turned on while offline): the
    /// next read restores them rather than adopting them.
    pub unswitch: BTreeSet<(String, String)>,
    /// (org, grantee hex) owed a pass, and for how many days (30 for an invitation, 180 otherwise).
    pub owed: BTreeMap<(String, String), i64>,
    /// (org, key hex) that turned lost here and still wait for their removal row.
    pub lost: BTreeSet<(String, String)>,
    /// serial -> the mark of a dropped note.
    pub marks: BTreeMap<String, Mark>,
    /// (org, to hex) -> passes a newcomer asked me to put in that member's note (I am its forwarder).
    pub forward: BTreeMap<(String, String), Vec<NotePass>>,
    /// (org, member hex) whose switch row was written because "all" was turned off (not by name):
    /// deleted when "all" turns back on (D5, *Kinds*; BUG-505).
    pub from_all: BTreeSet<(String, String)>,
    /// (org, entry id) this device signed itself, kept until the relay-free time in ms beside it (an
    /// invitation while it can be accepted, anything else a day): only the device that signed an
    /// invitation streams its join, and another device of mine only if no other device of mine has
    /// signed anything for a day (X3; BUG-504).
    pub signed: BTreeMap<(String, String), u64>,
    /// (org, member hex) -> the relay day this device first saw that member current with no pass of
    /// theirs held: the Members page says it cannot reach them yet, until about 90 days after (a
    /// member renews its pass under `ORG_PASS_DAYS` / 2, D4's "Send my pass again", LV14).
    pub unreached: BTreeMap<(String, String), i64>,
}

fn pair_key(v: &serde_json::Value) -> Option<(String, String)> {
    Some((v["org"].as_str()?.to_string(), v["who"].as_str()?.to_string()))
}

impl DoorRecord {
    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::json;
        json!({
            "v": 1,
            "given": self.given.iter().map(|((o, w), g)| json!({ "org": o, "who": w, "serial": g.serial, "until": g.until, "pass": g.pass, "sent_day": g.sent_day, "used": g.used, "sends": g.sends })).collect::<Vec<_>>(),
            "held": self.held.iter().map(|((o, w), h)| json!({ "org": o, "who": w, "serial": h.serial, "until": h.until, "pass": h.pass })).collect::<Vec<_>>(),
            "off": self.off.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "confirmed": self.confirmed.iter().map(|((o, w), u)| json!({ "org": o, "who": w, "until": u })).collect::<Vec<_>>(),
            "unswitch": self.unswitch.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "owed": self.owed.iter().map(|((o, w), d)| json!({ "org": o, "who": w, "days": d })).collect::<Vec<_>>(),
            "lost": self.lost.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "marks": self.marks.iter().map(|(s, m)| json!({ "serial": s, "org": m.org, "who": m.who, "pending": m.pending, "named": m.named })).collect::<Vec<_>>(),
            "forward": self.forward.iter().map(|((o, w), ps)| json!({ "org": o, "who": w, "passes": ps.iter().map(NotePass::to_json).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "from_all": self.from_all.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "signed": self.signed.iter().map(|((o, e), keep)| json!({ "org": o, "who": e, "keep": keep })).collect::<Vec<_>>(),
            "unreached": self.unreached.iter().map(|((o, w), d)| json!({ "org": o, "who": w, "day": d })).collect::<Vec<_>>(),
        })
    }

    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        if v["v"].as_u64() != Some(1) {
            return None;
        }
        let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
        let mut r = DoorRecord::default();
        for g in list("given") {
            let Some(k) = pair_key(&g) else { continue };
            let (Some(serial), Some(until), Some(pass)) = (g["serial"].as_str(), g["until"].as_i64(), g["pass"].as_str()) else { continue };
            let sends = g["sends"].as_u64().unwrap_or(0).min(u64::from(u32::MAX)) as u32;
            r.given.insert(k, Given { serial: serial.into(), until, pass: pass.into(), sent_day: g["sent_day"].as_i64().unwrap_or(0), used: g["used"].as_bool().unwrap_or(false), sends });
        }
        for h in list("held") {
            let Some(k) = pair_key(&h) else { continue };
            let (Some(serial), Some(until), Some(pass)) = (h["serial"].as_str(), h["until"].as_i64(), h["pass"].as_str()) else { continue };
            r.held.insert(k, Held { serial: serial.into(), until, pass: pass.into() });
        }
        r.off = list("off").iter().filter_map(pair_key).collect();
        r.confirmed = list("confirmed").iter().filter_map(|c| Some((pair_key(c)?, c["until"].as_i64().unwrap_or(0)))).collect();
        r.unswitch = list("unswitch").iter().filter_map(pair_key).collect();
        r.owed = list("owed").iter().filter_map(|o| Some((pair_key(o)?, o["days"].as_i64()?))).collect();
        r.lost = list("lost").iter().filter_map(pair_key).collect();
        for m in list("marks") {
            let (Some(serial), Some((org, who))) = (m["serial"].as_str(), pair_key(&m)) else { continue };
            let named = m["named"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            r.marks.insert(serial.into(), Mark { org, who, pending: m["pending"].as_bool().unwrap_or(false), named });
        }
        for f in list("forward") {
            let Some(k) = pair_key(&f) else { continue };
            let ps: Vec<NotePass> = f["passes"].as_array().map(|a| a.iter().filter_map(NotePass::from_json).collect()).unwrap_or_default();
            if !ps.is_empty() {
                r.forward.insert(k, ps);
            }
        }
        r.from_all = list("from_all").iter().filter_map(pair_key).collect();
        r.signed = list("signed").iter().filter_map(|s| Some((pair_key(s)?, s["keep"].as_u64()?))).collect();
        r.unreached = list("unreached").iter().filter_map(|u| Some((pair_key(u)?, u["day"].as_i64()?))).collect();
        Some(r)
    }

    /// Whether the door is off for `who`'s notes of `org` (the whole organisation, or that member).
    pub fn is_off(&self, org: &str, who: &str) -> bool {
        self.off.contains(&(org.to_string(), ORG_PASS_ALL.to_string())) || self.off.contains(&(org.to_string(), who.to_string()))
    }

    /// Turn the door off (`off`) or on for `who` (a member's key hex, or "all" for the whole
    /// organisation) in `org`; `members` are the organisation's other members (key hex). A member's
    /// switch is one row, the member's own. The whole organisation's is a row under the serial of
    /// "all" (D5, *Kinds*), which no pass carries, so the relay cannot refuse by it: turning "all"
    /// off also writes each member's own switch row, marked as from "all" (`from_all`), and turning
    /// "all" back on deletes those, unless that member was off by name (BUG-497 kept a member turned
    /// off by name; BUG-505: with "all" alone, every member's pass still held at the relay for up to
    /// 180 days, its notes downloaded and dropped). Returns the frames to send: (serial owner, true
    /// for `cert_revoke`, false for `cert_restore`).
    pub fn set_switch(&mut self, org: &str, who: &str, off: bool, members: &[String]) -> Vec<(String, bool)> {
        let mut frames = vec![(who.to_string(), off)];
        self.switch_one(org, who, off);
        if who != ORG_PASS_ALL {
            self.from_all.remove(&(org.to_string(), who.to_string()));
            return frames;
        }
        for m in members {
            let k = (org.to_string(), m.clone());
            if off && !self.off.contains(&k) {
                self.switch_one(org, m, true);
                self.from_all.insert(k);
                frames.push((m.clone(), true));
            } else if !off && self.from_all.remove(&k) {
                self.switch_one(org, m, false);
                frames.push((m.clone(), false));
            }
        }
        frames
    }

    /// One switch, as `set_switch` turns it.
    fn switch_one(&mut self, org: &str, who: &str, off: bool) {
        let k = (org.to_string(), who.to_string());
        self.confirmed.remove(&k);
        if off {
            self.unswitch.remove(&k);
            self.off.insert(k);
        } else {
            self.off.remove(&k);
            self.unswitch.insert(k);
        }
    }

    /// The pass `issuer` gave me for `org`, while it is good on `today`.
    pub fn held_for(&self, org: &str, issuer: &str, today: i64) -> Option<&Held> {
        self.held.get(&(org.to_string(), issuer.to_string())).filter(|h| h.until >= today)
    }

    /// Whether the pass `issuer` gave me for `org` ran out by the relay's `today`: its last day is
    /// before today. On its last day it still holds (the relay takes `until == today`,
    /// pq_crypto `verify_org_pass`), so a refusal then means it was withdrawn (BUG-506: `<=` read a
    /// withdrawal on the last day as running out, and the note went the ordinary way).
    pub fn ran_out(&self, org: &str, issuer: &str, today: i64) -> bool {
        self.held.get(&(org.to_string(), issuer.to_string())).is_some_and(|h| h.until < today)
    }

    /// Owe `who` a pass for `org` lasting `days` (the longer of two owings stands).
    pub fn owe(&mut self, org: &str, who: &str, days: i64) {
        let e = self.owed.entry((org.to_string(), who.to_string())).or_insert(days);
        *e = (*e).max(days);
    }

    /// Keep a pass `from` gave me (checked: `verify_org_pass` with me as grantee, on the relay's
    /// `today`), when it ends later than the one I hold. False when it does not check.
    pub fn keep_held(&mut self, org: &str, from: &str, me: &str, pass: &str, today: i64) -> bool {
        let Ok(p) = verify_org_pass(from, me, pass, today) else { return false };
        let key = (org.to_string(), from.to_string());
        if self.held.get(&key).is_some_and(|h| h.until >= p.until) {
            return true;
        }
        self.held.insert(key, Held { pass: pass.to_string(), serial: p.serial, until: p.until });
        true
    }

    /// This device signed entry `id` of `org` (X3): remembered until `keep_until` (ms; a day after
    /// it was signed, or for an invitation until it can no longer be accepted), and older ones are
    /// let go.
    pub fn note_signed(&mut self, org: &str, id: &str, keep_until: u64, now_ms: u64) {
        self.signed.retain(|_, keep| *keep >= now_ms);
        self.signed.insert((org.to_string(), id.to_string()), keep_until);
    }

    /// Whether this device streams the join that came through invitation `invite` of `org` (X3: "A
    /// join is streamed by the device that signed the invitation; another device of the inviter
    /// streams it only if that device has signed nothing for a day"): it signed the invitation, or
    /// no entry of my key that another device signed is under a day old in `st` (BUG-504: every
    /// device of the inviter streamed each join, twice the bytes against one key's budget).
    pub fn streams_join(&self, org: &str, invite: &str, st: &OrgState, me: &[u8], now_ms: u64) -> bool {
        if self.signed.contains_key(&(org.to_string(), invite.to_string())) {
            return true;
        }
        !st.log.iter().any(|l| {
            l.act.is_some() && l.actor == me && l.at + DAY_MS >= now_ms && !self.signed.contains_key(&(org.to_string(), l.entry_id.clone()))
        })
    }

    /// The members of `org` this device cannot reach yet (no pass of theirs held, D4), each with the
    /// relay day by which, at the latest, a renewal of the pass they gave me reaches me (they renew
    /// under `ORG_PASS_DAYS` / 2 remaining, LV14), sooner if any of them presses "Send my pass again".
    pub fn unreached_until(&self, org: &str) -> Vec<(String, i64)> {
        self.unreached.iter().filter(|((o, _), _)| o == org).map(|((_, w), d)| (w.clone(), d + RENEW_UNDER_DAYS)).collect()
    }

    /// A door note of `who` came through `serial` with `until` (D2 reports both): the pass I gave
    /// them under it is used, when `until` is its own or later (D4, *Resend until used*).
    pub fn used(&mut self, org: &str, who: &str, serial: &str, until: i64) {
        if let Some(g) = self.given.get_mut(&(org.to_string(), who.to_string())) {
            if g.serial == serial && until >= g.until {
                g.used = true;
            }
        }
    }
}

/// The serial of the pass `seed`'s key gives `who` (lowercase hex, or "all") for `org`.
pub fn serial(keys: &crate::net::keys::IdentityKeys, org: &str, who: &str) -> String {
    keys.lend_secret(crate::net::keys::Signing::Organisation, |s| org_pass_serial(s, org, who))
}

/// Whether `key` holds membership in `st`.
pub fn is_member(st: &OrgState, key: &[u8]) -> bool {
    st.member(key).is_some()
}

/// Whether `key` left `st` by its own act, its leaving its last word on its membership.
fn left(st: &OrgState, key: &[u8]) -> bool {
    st.log
        .iter()
        .rev()
        .filter(|l| l.refused.is_none() && l.actor == key)
        .find(|l| matches!(l.act, Some(Act::Leave) | Some(Act::Accept { .. })))
        .is_some_and(|l| matches!(l.act, Some(Act::Leave)))
}

/// Whether `key` once held membership in `st` (its acceptance is in the stored history, applied or
/// since voided, or it founded the organisation).
fn ever_joined(st: &OrgState, key: &[u8]) -> bool {
    st.founder == key || st.log.iter().any(|l| l.actor == key && matches!(l.act, Some(Act::Accept { .. })))
}

/// Whether `key` has LOST membership in `st`: it held membership once and is no member now, not
/// because it left (D4: leaving withdraws nothing).
pub fn is_lost(st: &OrgState, key: &[u8]) -> bool {
    !is_member(st, key) && ever_joined(st, key) && !left(st, key)
}

/// Every key `st`'s history knows: its members, its founder, and everyone whose acceptance it holds
/// (applied or not).
fn known_keys(st: &OrgState) -> BTreeSet<Vec<u8>> {
    let mut keys: BTreeSet<Vec<u8>> = st.members.values().map(|m| m.key.clone()).collect();
    keys.insert(st.founder.clone());
    keys.extend(st.log.iter().filter(|l| matches!(l.act, Some(Act::Accept { .. }))).map(|l| l.actor.clone()));
    keys
}

/// Whether `key` appears anywhere in `st`'s history (signer or subject of an entry, or founder).
fn seen(st: &OrgState, key: &[u8]) -> bool {
    st.founder == key || st.log.iter().any(|l| l.actor == key || l.subject.as_deref() == Some(key))
}

/// The keys (beside me) that are lost in `after` and were not lost in `before` (D5, *Removal rows
/// follow membership*), over every key `after` knows, "even when it stores the joining and the loss
/// together" (BUG-501: only keys current in `before` were looked at, so a member whose joining and
/// removal arrived in one merge kept an open door). A key that left is not lost; an invitee who
/// never joined is not either.
pub fn turned_lost(before: &OrgState, after: &OrgState, me: &[u8]) -> Vec<Vec<u8>> {
    if !is_member(before, me) && !is_member(after, me) {
        return Vec::new();
    }
    known_keys(after).into_iter().filter(|k| k.as_slice() != me && is_lost(after, k) && !is_lost(before, k)).collect()
}

/// Whether an act takes `key`'s standing away: a removal of them, or a reassignment of their role.
fn against(act: &Option<Act>, key: &[u8]) -> bool {
    matches!(act, Some(Act::Remove { who }) | Some(Act::Assign { who, .. }) if who.as_slice() == key)
}

/// The KEEPING ENTRIES of `key` in `st` (D5): the entries that keep it lost, newest stored first
/// (`stored`: this device's entry ids in the order it stored them; ids it lacks count as oldest, and
/// with `stored` empty the fold's order stands in). A removal row's tag names the first. Exactly
/// D5's list (BUG-495: removals since undone by a rejoin, any removal or reassignment of the
/// inviter, and a fallback to anyone's newest removal were named too, so a device behind on the real
/// loss could match the tag and delete the row):
/// - a loss in force: an applied removal of `key` after its last applied joining (its last applied
///   acceptance, or the founding), or an applied withdrawal of the invitation of an acceptance of
///   its after that joining;
/// - its joining voided: for an acceptance voided by a checkpoint against the key, that checkpoint;
///   for one whose invitation was voided or whose inviter could no longer invite, the applied
///   removals and reassignments of that inviter;
/// - a void of a void, to any depth: for each keeping entry, an applied removal or reassignment of
///   the signer of an entry that would have taken that keeping entry's signer's standing away and
///   was refused because its own signer had lost standing (voided, not a member, lacking the
///   permission or the rank), so the loss stands again.
pub fn keeping_entries(st: &OrgState, key: &[u8], stored: &[String]) -> Vec<String> {
    if !is_lost(st, key) {
        return Vec::new();
    }
    let joined = st.log.iter().rposition(|l| l.refused.is_none() && l.actor == key && matches!(l.act, Some(Act::Accept { .. })));
    let from = match joined {
        Some(at) => at + 1,
        None if st.founder == key => 1,
        None => 0,
    };
    let from = from.min(st.log.len());
    let later = &st.log[from..];
    // Each acceptance of its after that joining: its invitation, why it was refused, and where it
    // stands in the fold's order.
    let accepts: Vec<(&str, Option<humanity_protocol::org::Refusal>, usize)> = later
        .iter()
        .enumerate()
        .filter(|(_, l)| l.actor == key)
        .filter_map(|(i, l)| match &l.act {
            Some(Act::Accept { invite }) => Some((invite.as_str(), l.refused, from + i)),
            _ => None,
        })
        .collect();
    let mut keep: BTreeSet<String> = BTreeSet::new();
    for l in later.iter().filter(|l| l.refused.is_none()) {
        let loss = match &l.act {
            Some(Act::Remove { who }) => who == key,
            Some(Act::Withdraw { invite }) => accepts.iter().any(|(i, _, _)| i == invite),
            _ => false,
        };
        if loss {
            keep.insert(l.entry_id.clone());
        }
    }
    use humanity_protocol::org::Refusal;
    for (invite, why, at) in &accepts {
        // The joining itself voided (a checkpoint against the key): that checkpoint, which the fold
        // places after the acceptance it voided. Only removals and reassignments AFTER the voided
        // acceptance count (a removal before it was undone by a rejoin, the B5 class: BUG-503).
        if matches!(why, Some(Refusal::Voided)) {
            keep.extend(st.log[at + 1..].iter().filter(|l| l.refused.is_none() && against(&l.act, key)).map(|l| l.entry_id.clone()));
            continue;
        }
        // Its invitation voided, or its inviter no longer able to invite: what took the inviter's
        // standing away.
        if !matches!(why, Some(Refusal::NoSuchInvite) | Some(Refusal::InviterCannot)) {
            continue;
        }
        let Some(inviter) = st.log.iter().find(|l| l.entry_id == *invite).map(|l| l.actor.clone()) else { continue };
        keep.extend(st.log.iter().filter(|l| l.refused.is_none() && against(&l.act, &inviter)).map(|l| l.entry_id.clone()));
    }
    let actor = |id: &str| st.log.iter().find(|l| l.entry_id == id).map(|l| l.actor.clone());
    // The refusals that mean the signer had lost standing (removed or demoted) when it signed.
    let stopping = |r: Option<Refusal>| matches!(r, Some(Refusal::Voided) | Some(Refusal::NotAMember) | Some(Refusal::LacksPermission) | Some(Refusal::RankTooLow));
    let mut todo: Vec<String> = keep.iter().cloned().collect();
    while let Some(e) = todo.pop() {
        let Some(signer) = actor(&e) else { continue };
        let stopped: Vec<Vec<u8>> = st.log.iter().filter(|l| stopping(l.refused) && against(&l.act, &signer)).map(|l| l.actor.clone()).collect();
        for d in stopped {
            for l in st.log.iter().filter(|l| l.refused.is_none() && against(&l.act, &d)) {
                if keep.insert(l.entry_id.clone()) {
                    todo.push(l.entry_id.clone());
                }
            }
        }
    }
    let at_stored: BTreeMap<&str, usize> = stored.iter().enumerate().map(|(i, id)| (id.as_str(), i + 1)).collect();
    let at_fold: BTreeMap<&str, usize> = st.log.iter().enumerate().map(|(i, l)| (l.entry_id.as_str(), i)).collect();
    let mut out: Vec<String> = keep.into_iter().collect();
    out.sort_by_key(|id| std::cmp::Reverse(if stored.is_empty() { at_fold.get(id.as_str()).copied().unwrap_or(0) } else { at_stored.get(id.as_str()).copied().unwrap_or(0) }));
    out
}

/// What a door note is (D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// Take it into the organisation layer (rung 2's judge still decides what merges).
    Take,
    /// Drop it unread by the organisation layer; the word says why (logged, never shown).
    Drop(&'static str),
    /// Drop it, and mark its serial: its sender lost membership here (D5, *Reconciling*).
    DropAndMark,
}

/// The gate for a door note (D3): from `from` (key hex) carrying organisation `org`'s note, which
/// came through pass serial `pass` (None: a self-copy), into my copy `st` of it (None: not held;
/// the member's fold where I am a member, else the invitation's fold, `org::fold_invitation`).
/// Taken only from my own key, a current member (or an open invitee or handover recipient), or a
/// key my copy has never seen (its joining has not reached me yet; rung 2's judge parks it). A key
/// that lost membership here is dropped and its serial marked; one that left, or whose joining was
/// refused, is dropped (BUG-498: any key not lost was taken). Before I am a member, only while an
/// invitation for me stands, and only from its inviter, a member in my stored copy, or my
/// forwarder (a member whose pass I hold).
pub fn gate(rec: &DoorRecord, keys: &crate::net::keys::IdentityKeys, me: &str, org: &str, st: Option<&OrgState>, from: &str, pass: Option<&str>, now_ms: u64) -> Gate {
    if from == me {
        return Gate::Take; // a self-copy: my own key
    }
    let Some(pass) = pass else { return Gate::Drop("no_pass") };
    if serial(keys, org, from) != pass {
        return Gate::Drop("another_org"); // a note of organisation Q through a pass given for R
    }
    if rec.is_off(org, from) {
        return Gate::Drop("switched_off");
    }
    let (Ok(me_b), Ok(from_b)) = (hex::decode(me), hex::decode(from)) else { return Gate::Drop("bad_key") };
    let Some(st) = st else { return Gate::Drop("not_held") };
    if is_member(st, &me_b) {
        if is_member(st, &from_b) || st.open_invites(now_ms).iter().any(|i| i.who == from_b) || st.open_transfer(now_ms).is_some_and(|t| t.who == from_b) {
            return Gate::Take;
        }
        if is_lost(st, &from_b) {
            return Gate::DropAndMark;
        }
        return if seen(st, &from_b) { Gate::Drop("not_a_member") } else { Gate::Take };
    }
    // Not a member: only while an invitation for me is open; after leaving or removal, door notes
    // are dropped.
    let invited = st.open_invites(now_ms).iter().any(|i| i.who == me_b) || (!ever_joined(st, &me_b) && st.invites.values().any(|i| i.who == me_b && !i.withdrawn));
    if !invited {
        return Gate::Drop("not_a_member");
    }
    let inviter = st.invites.values().any(|i| i.who == me_b && i.by == from_b);
    if inviter || is_member(st, &from_b) || rec.held.contains_key(&(org.to_string(), from.to_string())) {
        Gate::Take
    } else {
        Gate::Drop("not_from_the_organisation")
    }
}

/// The gate for an organisation note that came by the ORDINARY path, with no pass (a friend, or a
/// member whose setting is "anyone"; engine/org_mail.rs `screens_dm`, the website's
/// `takeEnvelope`): the door's switches and losses hold here too (BUG-492). A note from a sender I
/// turned off (or of an organisation I turned off for everyone) is dropped. While I am a member there
/// it is judged as the door judges (D3, "or not a member, is dropped unread"; BUG-507: a key that
/// left, or whose joining was refused, went on to the judge): taken from a current member, an open
/// invitee or a handover's recipient; a key that lost membership is dropped and marked; one my copy
/// has seen that is no member is dropped; a key never seen goes on (its joining may not have reached
/// me; rung 2's judge parks it). Before I am a member, everything goes on to rung 2's judge, which
/// still decides what merges (an invitation for me, a parked note from a key not known yet).
pub fn ordinary_gate(rec: &DoorRecord, me: &str, org: &str, st: Option<&OrgState>, from: &str, now_ms: u64) -> Gate {
    if from == me {
        return Gate::Take;
    }
    if rec.is_off(org, from) {
        return Gate::Drop("switched_off");
    }
    let (Some(st), Ok(me_b), Ok(from_b)) = (st, hex::decode(me), hex::decode(from)) else { return Gate::Take };
    if !is_member(st, &me_b) {
        return Gate::Take;
    }
    let back = st.open_invites(now_ms).iter().any(|i| i.who == from_b) || st.open_transfer(now_ms).is_some_and(|t| t.who == from_b);
    if is_member(st, &from_b) || back {
        return Gate::Take;
    }
    if is_lost(st, &from_b) {
        return Gate::DropAndMark;
    }
    if seen(st, &from_b) { Gate::Drop("not_a_member") } else { Gate::Take }
}

/// One organisation row as `cert_list` gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub serial: String,
    pub kind: String,
    pub org_until: i64,
    pub tag: Option<String>,
}

impl Row {
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        Some(Self { serial: v["serial"].as_str()?.to_string(), kind: v["org"].as_str()?.to_string(), org_until: v["org_until"].as_i64()?, tag: v["tag"].as_str().map(str::to_string) })
    }
}

/// What a read of my rows leads to (D5, *Reconciling*).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// `cert_revoke` frames: (serial, "switch" or "removal", tag).
    pub revoke: Vec<(String, String, Option<String>)>,
    /// `cert_restore` frames: (serial, kind).
    pub restore: Vec<(String, String)>,
    /// Serials no pass may be renewed or sent under while their row stands (undecided rows).
    pub blocked: BTreeSet<String>,
    /// (org, who hex, days): passes to mint or renew.
    pub mint: Vec<(String, String, i64)>,
    /// (org, who hex): passes to send again as they are.
    pub resend: Vec<(String, String)>,
}

/// Decide what a read of my rows leads to. `orgs` is each organisation I hold, folded; `stored`
/// each one's entry ids in the order this device stored them (for naming the newest keeping entry;
/// an organisation missing from it falls back to the fold's order); `rows` the relay's answer and
/// `today` its day.
pub fn reconcile(rec: &mut DoorRecord, keys: &crate::net::keys::IdentityKeys, me: &str, orgs: &[(String, OrgState)], stored: &BTreeMap<String, Vec<String>>, rows: &[Row], today: i64) -> Plan {
    let mut plan = Plan::default();
    let Ok(me_b) = hex::decode(me) else { return plan };
    let by_serial: BTreeMap<&str, &Row> = rows.iter().map(|r| (r.serial.as_str(), r)).collect();
    let mut row_count = rows.len();
    let none: Vec<String> = Vec::new();
    for (org, st) in orgs {
        if !is_member(st, &me_b) {
            continue;
        }
        let ids: Vec<&str> = st.log.iter().map(|l| l.entry_id.as_str()).collect();
        let order = stored.get(org).unwrap_or(&none);
        // Every key this organisation's history knows beside me (members, former members).
        let mut others: BTreeSet<Vec<u8>> = st.members.values().map(|m| m.key.clone()).collect();
        others.extend(st.log.iter().filter(|l| matches!(l.act, Some(Act::Accept { .. }))).map(|l| l.actor.clone()));
        others.remove(&me_b);
        // The whole organisation's switch (the serial of "all", which no pass carries): a row of its
        // own beside each member's (D5, *Kinds*).
        let all_s = serial(keys, org, ORG_PASS_ALL);
        switch_state(rec, &mut plan, org, ORG_PASS_ALL, &all_s, by_serial.get(all_s.as_str()).copied(), today);
        let all_off = rec.off.contains(&(org.clone(), ORG_PASS_ALL.to_string()));
        for key in others {
            let who = hex::encode(&key);
            let s = serial(keys, org, &who);
            let lost = is_lost(st, &key);
            let off_key = (org.clone(), who.clone());
            let row = by_serial.get(s.as_str()).copied();
            let current = is_member(st, &key) && !lost;
            // "All" off: each current member has a switch row of its own (BUG-505). One with no row
            // yet (it joined while "all" was off) is turned off here, marked from "all"; a row already
            // there (another device of mine wrote it) is adopted by switch_state as it stands, never
            // marked, so turning "all" back on here can only leave it off (the safe direction). "All"
            // back on (here or on another device): the members marked from "all" are turned back on.
            if all_off && current && !rec.off.contains(&off_key) && row.is_none() {
                rec.switch_one(org, &who, true);
                rec.from_all.insert(off_key.clone());
            }
            if !all_off && rec.from_all.remove(&off_key) {
                rec.switch_one(org, &who, false);
            }
            if !rec.off.contains(&off_key) {
                rec.from_all.remove(&off_key);
            }
            // Whether I can reach this current member (a pass of theirs held): the Members page says
            // which I cannot yet, from the first read that saw it (D4, LV14; BUG-508).
            if current && rec.held_for(org, &who, today).is_none() {
                rec.unreached.entry(off_key.clone()).or_insert(today);
            } else {
                rec.unreached.remove(&off_key);
            }
            if row.is_none_or(|r| r.kind == "switch") {
                switch_state(rec, &mut plan, org, &who, &s, row, today);
            }
            match row {
                Some(r) if r.kind == "switch" => {
                    plan.blocked.insert(s.clone());
                }
                Some(r) if r.kind == "removal" => {
                    rec.lost.remove(&off_key);
                    if lost {
                        plan.blocked.insert(s.clone()); // stays
                    } else if let Some(tag) = r.tag.as_deref() {
                        if ids.iter().any(|id| keys.lend_secret(crate::net::keys::Signing::Organisation, |s| org_pass_tag(s, id, &who)) == tag) {
                            plan.restore.push((s.clone(), "removal".into())); // I hold the entry, and what undid it
                        } else {
                            plan.blocked.insert(s.clone()); // undecided: X2's catch-up is a later rung
                        }
                    } else {
                        plan.blocked.insert(s.clone());
                    }
                    if let Some(m) = rec.marks.get_mut(&s) {
                        m.pending = false; // a row is there: the mark spends nothing
                    }
                }
                _ => {
                    // No row. A key that turned lost here gets its removal row now.
                    if lost && rec.lost.remove(&off_key) {
                        if let Some(entry) = keeping_entries(st, &key, order).into_iter().next() {
                            plan.revoke.push((s.clone(), "removal".into(), Some(keys.lend_secret(crate::net::keys::Signing::Organisation, |s| org_pass_tag(s, &entry, &who)))));
                            row_count += 1;
                            plan.blocked.insert(s.clone());
                        }
                    }
                    // A marked serial (a dropped note): a row naming a keeping entry not named yet.
                    if let Some(m) = rec.marks.get_mut(&s).filter(|m| m.pending) {
                        m.pending = false;
                        if lost && row_count < ROWS_MAX {
                            if let Some(entry) = keeping_entries(st, &key, order).into_iter().find(|e| !m.named.contains(e)) {
                                m.named.push(entry.clone());
                                plan.revoke.push((s.clone(), "removal".into(), Some(keys.lend_secret(crate::net::keys::Signing::Organisation, |s| org_pass_tag(s, &entry, &who)))));
                                row_count += 1;
                                plan.blocked.insert(s.clone());
                            }
                        }
                    }
                }
            }
            // Renew or resend my pass for a current member (never under a serial with a row standing).
            if lost || !is_member(st, &key) || plan.blocked.contains(&s) || rec.is_off(org, &who) {
                continue;
            }
            match rec.given.get(&(org.clone(), who.clone())) {
                Some(g) if g.serial == s && g.until - today >= RENEW_UNDER_DAYS => {
                    if !g.used && today - g.sent_day >= RESEND_DAYS {
                        plan.resend.push((org.clone(), who.clone()));
                    }
                }
                _ => plan.mint.push((org.clone(), who.clone(), ORG_PASS_DAYS)),
            }
        }
    }
    plan
}

/// One switch against the rows (D5, *One record*): a switch row is mine to keep (another device of
/// mine may have written it) and is withdrawn again when fewer than 90 days remain. A switch this
/// device holds off with no row is written, unless the relay held it before (`confirmed`) and its
/// day is still ahead: then another device of mine has turned it back on. One missing after its day
/// passed lapsed at the relay (a device away longer than its days) and is written again (BUG-496).
fn switch_state(rec: &mut DoorRecord, plan: &mut Plan, org: &str, who: &str, s: &str, row: Option<&Row>, today: i64) {
    let k = (org.to_string(), who.to_string());
    match row {
        Some(r) if r.kind == "switch" && rec.unswitch.contains(&k) => {
            plan.restore.push((s.to_string(), "switch".into())); // turned on here while the relay held it
        }
        Some(r) if r.kind == "switch" => {
            rec.off.insert(k.clone());
            rec.confirmed.insert(k, r.org_until);
            if r.org_until - today < RENEW_UNDER_DAYS {
                plan.revoke.push((s.to_string(), "switch".into(), None));
            }
        }
        Some(_) => {
            rec.unswitch.remove(&k);
        }
        None if rec.off.contains(&k) => match rec.confirmed.remove(&k) {
            Some(until) if today <= until => {
                rec.off.remove(&k);
            }
            _ => plan.revoke.push((s.to_string(), "switch".into(), None)),
        },
        None => {
            rec.unswitch.remove(&k);
        }
    }
}

/// The forwarder for a pass of mine that cannot go straight to its grantee (D4): the inviter only
/// until a member who holds my pass has answered me (a door note of theirs came through the pass I
/// gave them, `Given::used`, and I hold theirs); then that member, rotating on each resend (`turn`:
/// how many times this pass went before) among those who have, so an inviter who goes offline
/// mid-join stalls nothing past one resend (the delivery critic's finding 1, BUG-502: the inviter
/// stayed the forwarder for every resend while it was a member). With neither, any member whose pass
/// I hold.
pub fn forwarder(rec: &DoorRecord, org: &str, st: &OrgState, me: &[u8], today: i64, turn: u32) -> Option<String> {
    let inviter = st.log.iter().rev().find_map(|l| match &l.act {
        Some(Act::Accept { invite }) if l.actor == me => st.invites.get(invite).map(|i| hex::encode(&i.by)),
        _ => None,
    });
    let holds = |k: &str| rec.held_for(org, k, today).is_some();
    let member = |k: &str| hex::decode(k).is_ok_and(|b| is_member(st, &b) && b != me);
    // The other members in key order (the website's forwarder walks the same order).
    let mut members: Vec<String> = st.members.values().filter(|m| m.key.as_slice() != me).map(|m| hex::encode(&m.key)).collect();
    members.sort();
    let mut answered: Vec<String> = members
        .iter()
        .filter(|k| Some(*k) != inviter.as_ref() && holds(k) && rec.given.get(&(org.to_string(), (*k).clone())).is_some_and(|g| g.used))
        .cloned()
        .collect();
    if !answered.is_empty() {
        let at = turn as usize % answered.len();
        return Some(answered.swap_remove(at));
    }
    inviter.filter(|k| holds(k) && member(k)).or_else(|| members.into_iter().find(|k| holds(k)))
}

/// The door's memory for one run of the app (engine/org_door.rs), never saved: the relay's day, when
/// my rows were last read, today's own door bytes, and what the page says.
#[derive(Debug, Clone, Default)]
pub struct DoorLive {
    /// The relay's day, from its last `dm_batch` (passes are minted from it, never the clock).
    pub today: Option<i64>,
    /// The relay's own daily door allowance in bytes (its `door_day_mib`, stated beside `today` in
    /// every `dm_batch`), which the reserve counts against (BUG-499: the default was assumed).
    pub budget: Option<u64>,
    /// When `cert_list` last went out on this connection (once per connection, then daily).
    pub asked_at: Option<std::time::Instant>,
    /// Serials holding a removal row at the last read (a former member there is refused already).
    pub removal_rows: BTreeSet<String>,
    /// Serials no pass may be renewed or sent under, from the last read (undecided rows).
    pub blocked: BTreeSet<String>,
    /// The relay day this device's door notes were refused for the budget (none go until the next).
    pub budget_out: Option<i64>,
    /// (relay day, bytes) put through the door today (D4, *A reserve*): the relay's own count for
    /// this key when it stated one ([`DoorLive::spent_at_relay`]), plus this device's sends since.
    pub spent: (i64, u64),
    /// The relay refused a switch: every row a switch (D5, *Places*).
    pub full: bool,
    /// Something asked for a read of my rows (a key turned lost, a new member, a switch turned on).
    pub ask: bool,
}

impl DoorLive {
    /// Whether my rows are read now (D5, *Reconciling*): not yet on this connection, something
    /// asked for a read, or `every` has passed since the last one (a connection held for days reads
    /// them daily).
    pub fn read_due(&self, now: std::time::Instant, every: std::time::Duration) -> bool {
        self.ask || self.asked_at.is_none_or(|t| now.duration_since(t) >= every)
    }
    /// Count `bytes` of door notes put on relay day `today`.
    pub fn spend(&mut self, today: i64, bytes: u64) {
        if self.spent.0 != today {
            self.spent = (today, 0);
        }
        self.spent.1 += bytes;
    }
    /// The relay stated `bytes` spent through the door today by this KEY, every device of it (its
    /// `door_spent` in `dm_batch` and `dm_put_ok`): the count the reserve reckons from from now on
    /// (BUG-504: each device counted only its own sends, in memory, so two devices streaming at once
    /// both passed the key's budget).
    pub fn spent_at_relay(&mut self, today: i64, bytes: u64) {
        self.spent = (today, bytes);
    }
    /// Whether answering and streaming histories should wait (D4, *A reserve*): less than the
    /// reserve is left of the day's allowance (the relay's stated one, else `default`), or the
    /// allowance is spent. The reserve is 64 MiB, or a quarter of an allowance smaller than 256 MiB,
    /// so a server set low still lets histories go before the reserve is reached.
    pub fn in_reserve(&self, today: i64, default: u64) -> bool {
        let budget = self.budget.unwrap_or(default);
        let reserve = RESERVE_BYTES.min(budget / 4);
        self.budget_out == Some(today) || (self.spent.0 == today && self.spent.1 + reserve > budget)
    }
}

/// How long a pass for an invitee lasts (D1): 30 days, shown on the accept card.
pub const INVITE_DAYS: i64 = ORG_PASS_INVITE_DAYS;

#[cfg(test)]
#[path = "org_door_tests.rs"]
mod tests;
