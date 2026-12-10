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

/// A pass I gave: its serial, last day and text, the relay day it last went out, and whether a door
/// note of its grantee came through it (with that `until` or a later one) since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Given {
    pub serial: String,
    pub until: i64,
    pub pass: String,
    pub sent_day: i64,
    pub used: bool,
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
    /// (org, grantee hex or "all") I turned off.
    pub off: BTreeSet<(String, String)>,
    /// Switches the relay was seen holding (a switch row read back): one later missing was turned
    /// back on by another device of mine.
    pub confirmed: BTreeSet<(String, String)>,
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
}

fn pair_key(v: &serde_json::Value) -> Option<(String, String)> {
    Some((v["org"].as_str()?.to_string(), v["who"].as_str()?.to_string()))
}

impl DoorRecord {
    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::json;
        json!({
            "v": 1,
            "given": self.given.iter().map(|((o, w), g)| json!({ "org": o, "who": w, "serial": g.serial, "until": g.until, "pass": g.pass, "sent_day": g.sent_day, "used": g.used })).collect::<Vec<_>>(),
            "held": self.held.iter().map(|((o, w), h)| json!({ "org": o, "who": w, "serial": h.serial, "until": h.until, "pass": h.pass })).collect::<Vec<_>>(),
            "off": self.off.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "confirmed": self.confirmed.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "unswitch": self.unswitch.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "owed": self.owed.iter().map(|((o, w), d)| json!({ "org": o, "who": w, "days": d })).collect::<Vec<_>>(),
            "lost": self.lost.iter().map(|(o, w)| json!({ "org": o, "who": w })).collect::<Vec<_>>(),
            "marks": self.marks.iter().map(|(s, m)| json!({ "serial": s, "org": m.org, "who": m.who, "pending": m.pending, "named": m.named })).collect::<Vec<_>>(),
            "forward": self.forward.iter().map(|((o, w), ps)| json!({ "org": o, "who": w, "passes": ps.iter().map(NotePass::to_json).collect::<Vec<_>>() })).collect::<Vec<_>>(),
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
            r.given.insert(k, Given { serial: serial.into(), until, pass: pass.into(), sent_day: g["sent_day"].as_i64().unwrap_or(0), used: g["used"].as_bool().unwrap_or(false) });
        }
        for h in list("held") {
            let Some(k) = pair_key(&h) else { continue };
            let (Some(serial), Some(until), Some(pass)) = (h["serial"].as_str(), h["until"].as_i64(), h["pass"].as_str()) else { continue };
            r.held.insert(k, Held { serial: serial.into(), until, pass: pass.into() });
        }
        r.off = list("off").iter().filter_map(pair_key).collect();
        r.confirmed = list("confirmed").iter().filter_map(pair_key).collect();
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
        Some(r)
    }

    /// Whether the door is off for `who`'s notes of `org` (the whole organisation, or that member).
    pub fn is_off(&self, org: &str, who: &str) -> bool {
        self.off.contains(&(org.to_string(), ORG_PASS_ALL.to_string())) || self.off.contains(&(org.to_string(), who.to_string()))
    }

    /// The pass `issuer` gave me for `org`, while it is good on `today`.
    pub fn held_for(&self, org: &str, issuer: &str, today: i64) -> Option<&Held> {
        self.held.get(&(org.to_string(), issuer.to_string())).filter(|h| h.until >= today)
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
pub fn serial(seed: &[u8], org: &str, who: &str) -> String {
    org_pass_serial(seed, org, who)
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

/// The keys current in `before` (beside me) that are lost in `after` (D5, *Removal rows follow
/// membership*). A key that left is not lost; an invitee who never joined is not either.
pub fn turned_lost(before: &OrgState, after: &OrgState, me: &[u8]) -> Vec<Vec<u8>> {
    if !is_member(before, me) && !is_member(after, me) {
        return Vec::new();
    }
    before.members.values().filter(|m| m.key.as_slice() != me && is_lost(after, &m.key)).map(|m| m.key.clone()).collect()
}

/// The entries that keep `key` lost in `st`, newest first (the tag of a removal row names the first,
/// D5). Rung 0's reading of "keeping entry": the applied removals of `key`, the withdrawal of the
/// invitation it accepted, and the entries that voided its inviter (a removal or a reassignment of
/// the inviter); when none of these is found (a void of a void), the newest applied removal or
/// reassignment. The full rule (X2's catch-up, volumes' summaries) lands with later rungs.
pub fn keeping_entries(st: &OrgState, key: &[u8]) -> Vec<String> {
    let accepted: Option<&str> = st.log.iter().rev().find_map(|l| match &l.act {
        Some(Act::Accept { invite }) if l.actor == key => Some(invite.as_str()),
        _ => None,
    });
    let inviter: Option<&[u8]> = accepted.and_then(|i| st.invites.get(i)).map(|i| i.by.as_slice());
    let mut out: Vec<String> = st
        .log
        .iter()
        .rev()
        .filter(|l| l.refused.is_none())
        .filter(|l| match &l.act {
            Some(Act::Remove { who }) => who == key || inviter.is_some_and(|b| b == who.as_slice()),
            Some(Act::Withdraw { invite }) => accepted == Some(invite.as_str()),
            Some(Act::Assign { who, .. }) => inviter.is_some_and(|b| b == who.as_slice()),
            _ => false,
        })
        .map(|l| l.entry_id.clone())
        .collect();
    if out.is_empty() {
        out = st.log.iter().rev().filter(|l| l.refused.is_none() && matches!(l.act, Some(Act::Remove { .. }) | Some(Act::Assign { .. }))).map(|l| l.entry_id.clone()).take(1).collect();
    }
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
/// came through pass serial `pass` (None: a self-copy), into my copy `st` of it (None: not held).
pub fn gate(rec: &DoorRecord, seed: &[u8], me: &str, org: &str, st: Option<&OrgState>, from: &str, pass: Option<&str>, now_ms: u64) -> Gate {
    if from == me {
        return Gate::Take; // a self-copy: my own key
    }
    let Some(pass) = pass else { return Gate::Drop("no_pass") };
    if serial(seed, org, from) != pass {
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
        return if is_lost(st, &from_b) { Gate::DropAndMark } else { Gate::Take }; // unknown yet: rung 2 parks it
    }
    // Not a member: only while an invitation for me is open (from its inviter, forwarder or anyone
    // my stored copy counts as a member); after leaving or removal, door notes are dropped.
    if st.open_invites(now_ms).iter().any(|i| i.who == me_b) || (!ever_joined(st, &me_b) && st.invites.values().any(|i| i.who == me_b && !i.withdrawn)) {
        return Gate::Take;
    }
    Gate::Drop("not_a_member")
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

/// Decide what a read of my rows leads to. `orgs` is each organisation I hold, folded; `rows` the
/// relay's answer and `today` its day.
pub fn reconcile(rec: &mut DoorRecord, seed: &[u8], me: &str, orgs: &[(String, OrgState)], rows: &[Row], today: i64) -> Plan {
    let mut plan = Plan::default();
    let Ok(me_b) = hex::decode(me) else { return plan };
    let by_serial: BTreeMap<&str, &Row> = rows.iter().map(|r| (r.serial.as_str(), r)).collect();
    let mut row_count = rows.len();
    for (org, st) in orgs {
        if !is_member(st, &me_b) {
            continue;
        }
        let ids: Vec<&str> = st.log.iter().map(|l| l.entry_id.as_str()).collect();
        // Every key this organisation's history knows beside me (members, former members).
        let mut keys: BTreeSet<Vec<u8>> = st.members.values().map(|m| m.key.clone()).collect();
        keys.extend(st.log.iter().filter(|l| matches!(l.act, Some(Act::Accept { .. }))).map(|l| l.actor.clone()));
        keys.remove(&me_b);
        // The whole organisation's switch (the serial of "all", which no pass carries).
        switch_state(rec, &mut plan, org, ORG_PASS_ALL, &serial(seed, org, ORG_PASS_ALL), by_serial.get(serial(seed, org, ORG_PASS_ALL).as_str()).copied(), today);
        for key in keys {
            let who = hex::encode(&key);
            let s = serial(seed, org, &who);
            let lost = is_lost(st, &key);
            let off_key = (org.clone(), who.clone());
            let row = by_serial.get(s.as_str()).copied();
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
                        if ids.iter().any(|id| org_pass_tag(seed, id, &who) == tag) {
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
                        if let Some(entry) = keeping_entries(st, &key).into_iter().next() {
                            plan.revoke.push((s.clone(), "removal".into(), Some(org_pass_tag(seed, &entry, &who))));
                            row_count += 1;
                            plan.blocked.insert(s.clone());
                        }
                    }
                    // A marked serial (a dropped note): a row naming a keeping entry not named yet.
                    if let Some(m) = rec.marks.get_mut(&s).filter(|m| m.pending) {
                        m.pending = false;
                        if lost && row_count < ROWS_MAX {
                            if let Some(entry) = keeping_entries(st, &key).into_iter().find(|e| !m.named.contains(e)) {
                                m.named.push(entry.clone());
                                plan.revoke.push((s.clone(), "removal".into(), Some(org_pass_tag(seed, &entry, &who))));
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
/// mine may have written it) and is withdrawn again when fewer than 90 days remain; a switch this
/// device holds off with no row is written, unless the relay held it before (`confirmed`), when
/// another device of mine has turned it back on.
fn switch_state(rec: &mut DoorRecord, plan: &mut Plan, org: &str, who: &str, s: &str, row: Option<&Row>, today: i64) {
    let k = (org.to_string(), who.to_string());
    match row {
        Some(r) if r.kind == "switch" && rec.unswitch.contains(&k) => {
            plan.restore.push((s.to_string(), "switch".into())); // turned on here while the relay held it
        }
        Some(r) if r.kind == "switch" => {
            rec.off.insert(k.clone());
            rec.confirmed.insert(k);
            if r.org_until - today < RENEW_UNDER_DAYS {
                plan.revoke.push((s.to_string(), "switch".into(), None));
            }
        }
        Some(_) => {
            rec.unswitch.remove(&k);
        }
        None if rec.off.contains(&k) => {
            if rec.confirmed.remove(&k) {
                rec.off.remove(&k);
            } else {
                plan.revoke.push((s.to_string(), "switch".into(), None));
            }
        }
        None => {
            rec.unswitch.remove(&k);
        }
    }
}

/// The forwarder for a newcomer's passes (D4): the inviter first, else any member whose pass I hold.
pub fn forwarder(rec: &DoorRecord, org: &str, st: &OrgState, me: &[u8], today: i64) -> Option<String> {
    let inviter = st.log.iter().rev().find_map(|l| match &l.act {
        Some(Act::Accept { invite }) if l.actor == me => st.invites.get(invite).map(|i| hex::encode(&i.by)),
        _ => None,
    });
    let holds = |k: &str| rec.held_for(org, k, today).is_some();
    inviter.filter(|k| holds(k) && hex::decode(k).is_ok_and(|b| is_member(st, &b))).or_else(|| {
        st.members.values().filter(|m| m.key.as_slice() != me).map(|m| hex::encode(&m.key)).find(|k| holds(k))
    })
}

/// The door's memory for one run of the app (engine/org_door.rs), never saved: the relay's day, when
/// my rows were last read, today's own door bytes, and what the page says.
#[derive(Debug, Clone, Default)]
pub struct DoorLive {
    /// The relay's day, from its last `dm_batch` (passes are minted from it, never the clock).
    pub today: Option<i64>,
    /// When `cert_list` last went out on this connection (once per connection, then daily).
    pub asked_at: Option<std::time::Instant>,
    /// Serials holding a removal row at the last read (a former member there is refused already).
    pub removal_rows: BTreeSet<String>,
    /// Serials no pass may be renewed or sent under, from the last read (undecided rows).
    pub blocked: BTreeSet<String>,
    /// The relay day this device's door notes were refused for the budget (none go until the next).
    pub budget_out: Option<i64>,
    /// (relay day, bytes) this device put through the door today (D4, *A reserve*).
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
    /// Whether answering and streaming histories should wait (D4, *A reserve*): less than 64 MiB of
    /// the day's `budget` bytes is left, or the budget is spent.
    pub fn in_reserve(&self, today: i64, budget: u64) -> bool {
        self.budget_out == Some(today) || (self.spent.0 == today && self.spent.1 + RESERVE_BYTES > budget)
    }
}

/// How long a pass for an invitee lasts (D1): 30 days, shown on the accept card.
pub const INVITE_DAYS: i64 = ORG_PASS_INVITE_DAYS;

#[cfg(test)]
#[path = "org_door_tests.rs"]
mod tests;
