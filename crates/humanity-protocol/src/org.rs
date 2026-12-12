//! Organisations (rung 1, 2026-11-14, docs/design/organisations.md): a group with members, roles
//! and permissions, invitations the invitee accepts, a directory with privacy levels and an audit
//! log every member can read.
//!
//! An organisation is NOT a server row. It is a founding object (`org_v1`) and an append-only log
//! of signed entries (`org_entry_v1`), each a canonical-CBOR [`Object`] signed by its author's
//! Dilithium3 / ML-DSA-65 key (docs/reference/cryptography.md, "Organisations"; no new
//! algorithm). Every app computes the current state the same way, [`fold`], so membership and
//! roles are proven by entries the members hold and any app checks for itself (the certificate
//! pattern, docs/ai/storage.md), never by a table a server keeps. The relay refuses `org_` objects
//! outright (`put_signed_object`, src/relay/storage/signed_objects.rs), so a log is never stored in the clear by mistake.
//!
//! The website's twin is `web/shared/org-log.js`; both fold the frozen log
//! scripts/tests/fixtures/org-log-v1.json (built by the website's code) to the state recorded beside it.
//!
//! RUNG 2 (2026-11-15): every entry names what it follows, `references = [org id, prev...]`, the
//! heads of its signer's log when they signed it ([`OrgState::heads`]). An entry whose `prev` is not
//! all here yet is HELD (counted, never applied, never refused) until it arrives, so changes can be
//! delivered in any order; entries are applied in an order that keeps every entry after what it
//! names (ties by `(created_at, object_id)`). A removal, a demotion or a handover is a CHECKPOINT:
//! an entry by the person it took a role from that its signer had not seen (not in its `prev`
//! history) and that would come before it is VOIDED, so a removed admin cannot backdate a change
//! (section 2.5 of the design). The owner hands the organisation on with `transfer`, which only the
//! named member's `accept_transfer` completes.
//!
//! RUNG 3c (2026-12-10, section 8c.2): two more changes, `event` (an organisation's event, by
//! `calendar.edit`) and `announce` (an announcement, by `announce.post`), both enforced by the fold
//! like every other permission, so a removed organiser's unseen event is voided by the same
//! checkpoint. The first entry with an id creates the event or announcement; each later applied one
//! with that id replaces every field; a cancelled event and a withdrawn announcement stay, marked.
//! A field over its limit is refused by name ([`Refusal::OverLimit`]).
//!
//! BUG-516 (2026-12-10): both apps read the same signed bytes the same way, or neither reads them,
//! so the fold stays one answer. A payload must be exactly the canonical encoding of what it holds
//! ([`from_canonical_bytes_strict`]: a founding that is not is dropped, a change refused as
//! malformed); an object's JSON fields are read by [`object_from_json`] as the website's
//! `submissionFields` reads them; a carried text is refused for what either app's JSON reader
//! refuses ([`parse_bundle`]). scripts/tests/fixtures/org-canonical-v1.json holds the cases.

use std::collections::{BTreeMap, BTreeSet};

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use ciborium::Value;

use crate::did::did_for_pubkey;
use crate::encoding::{cbor_bytes, cbor_int, cbor_map, cbor_text, from_canonical_bytes_strict};
use crate::object::{Object, ObjectBuilder};
use crate::pq_crypto::DilithiumKeypair;

/// The founding object's type.
pub const FOUNDING_TYPE: &str = "org_v1";
/// One change's type.
pub const ENTRY_TYPE: &str = "org_entry_v1";
/// The carried text's version (`{"hum_org": 1, ...}`).
pub const BUNDLE_VERSION: u64 = 1;
/// Most entries one log may hold in rung 1 (bounds the fold; rung 7's checkpoints lift it).
pub const MAX_ENTRIES: usize = 10_000;
/// An entry dated further ahead of the reader's clock than this waits until it is not.
pub const FUTURE_SLACK_MS: u64 = 5 * 60 * 1000;
/// The most entries one entry names as what it follows (`references[1..]`).
pub const PREV_MAX: usize = 16;
/// The owner's role id. Exactly one member holds it (rung 2 adds handing it on).
pub const OWNER: &str = "owner";
/// The role every organisation has for people with no other.
pub const MEMBER: &str = "member";
/// The admin role every organisation starts with.
pub const ADMIN: &str = "admin";
/// The ranks run 0 to this; the owner holds it.
pub const TOP_RANK: u64 = 100;

/// Text limits, in characters.
pub const NAME_MAX: usize = 80;
pub const ABOUT_MAX: usize = 500;
pub const ROLE_NAME_MAX: usize = 40;
pub const ROLE_ID_MAX: usize = 32;
pub const LISTING_NAME_MAX: usize = 60;
pub const PERMS_MAX: usize = 64;
pub const ROLES_MAX: usize = 64;

/// An event's or an announcement's id: this many lowercase hex digits (128 random bits).
pub const ITEM_ID_HEX: usize = 32;
/// An event's title, in characters (at least one).
pub const TITLE_MAX: usize = 120;
/// An event's place, in characters.
pub const PLACE_MAX: usize = 200;
/// An event's details, in characters.
pub const DETAILS_MAX: usize = 2_000;
/// An announcement's text, in characters (at least one).
pub const ANNOUNCE_MAX: usize = 4_000;
/// The latest `at` or `until` (Unix ms) an event may name: 2^53 - 1, the largest whole number the
/// website's numbers hold exactly, so both apps compare the two the same way.
pub const TIME_MAX: u64 = (1 << 53) - 1;

/// The rung of the plan whose fold this is (docs/design/organisations.md, section 7). Every
/// permission `data/orgs/roles.json` lists with `enforced_from` this rung or lower is one
/// [`perm::ENFORCED`] holds, and no other (`the_catalogue_says_what_the_fold_enforces`).
pub const FOLD_RUNG: u64 = 3;

/// The permissions the fold enforces: rung 1's six, and since rung 3c `calendar.edit` and
/// `announce.post`. Others (signups.manage, ...) are carried in roles and enforced when their rung
/// lands (data/orgs/roles.json lists them all, each with the rung it is enforced from).
pub mod perm {
    pub const INVITE: &str = "members.invite";
    pub const REMOVE: &str = "members.remove";
    pub const ASSIGN: &str = "roles.assign";
    pub const DEFINE: &str = "roles.define";
    pub const SETTINGS: &str = "org.settings";
    pub const SEE_ALL: &str = "directory.see_all";
    /// Add, change or cancel an organisation's events (rung 3c).
    pub const CALENDAR: &str = "calendar.edit";
    /// Post, change or withdraw an announcement (rung 3c).
    pub const ANNOUNCE: &str = "announce.post";
    /// Every permission the fold enforces.
    pub const ENFORCED: [&str; 8] = [INVITE, REMOVE, ASSIGN, DEFINE, SETTINGS, SEE_ALL, CALENDAR, ANNOUNCE];
}

/// One role: who may do what, and how high it ranks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    /// Lowercase letters, digits and `_`, 1 to 32.
    pub id: String,
    /// The organisation's own word for it; empty for owner, admin and member (the apps show their
    /// own words for those, by key).
    pub name: String,
    /// 0 to 100. You act only on people and roles ranked below you.
    pub rank: u64,
    /// The permissions it grants, exactly these.
    pub perms: Vec<String>,
}

impl Role {
    /// Whether this role grants `p`.
    pub fn grants(&self, p: &str) -> bool {
        self.perms.iter().any(|x| x == p)
    }
    /// Whether this is one of the three every organisation has.
    pub fn is_built_in(&self) -> bool {
        is_built_in(&self.id)
    }
}

/// Whether `id` names owner, admin or member.
pub fn is_built_in(id: &str) -> bool {
    id == OWNER || id == ADMIN || id == MEMBER
}

/// Who may read the member directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Directory {
    /// Members only (the default).
    Members,
    /// Only those with `directory.see_all`.
    Organisers,
    /// Anyone the log is shared with.
    Public,
}

impl Directory {
    pub fn as_str(self) -> &'static str {
        match self {
            Directory::Members => "members",
            Directory::Organisers => "organisers",
            Directory::Public => "public",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "members" => Some(Directory::Members),
            "organisers" => Some(Directory::Organisers),
            "public" => Some(Directory::Public),
            _ => None,
        }
    }
}

/// How one member appears in the directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// Named to everyone who can read the directory (the default).
    Members,
    /// Named only to organisers; counted, not named, to everyone else.
    Organisers,
}

impl Listing {
    pub fn as_str(self) -> &'static str {
        match self {
            Listing::Members => "members",
            Listing::Organisers => "organisers",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "members" => Some(Listing::Members),
            "organisers" => Some(Listing::Organisers),
            _ => None,
        }
    }
}

/// What the founding object says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Founding {
    pub name: String,
    pub about: String,
    pub directory: Directory,
    pub roles: Vec<Role>,
}

/// How an event repeats (rung 3c). Occurrences step in the reader's own calendar from the first
/// one's local date and time (section 8c.2): the Calendar's to work out, not the fold's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Repeat {
    pub fn as_str(self) -> &'static str {
        match self {
            Repeat::Daily => "daily",
            Repeat::Weekly => "weekly",
            Repeat::Monthly => "monthly",
            Repeat::Yearly => "yearly",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "daily" => Some(Repeat::Daily),
            "weekly" => Some(Repeat::Weekly),
            "monthly" => Some(Repeat::Monthly),
            "yearly" => Some(Repeat::Yearly),
            _ => None,
        }
    }
}

/// An organisation's event (rung 3c, docs/design/organisations.md section 8c.2): the fields one
/// `event` entry carries, named as on the wire. Each later applied entry with the same id replaces
/// all of them. The Calendar's own event record (rung 3a) has the same fields and adds `remind`,
/// `updated_at` and `deleted` for my own events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgEvent {
    /// [`ITEM_ID_HEX`] lowercase hex digits, 128 random bits.
    pub id: String,
    /// 1 to [`TITLE_MAX`] characters, one line.
    pub title: String,
    /// An all-day event's first day, `YYYY-MM-DD`. Exactly one of `day` and `at`.
    pub day: Option<String>,
    /// An all-day event's last day, for one of several days: only with `day`, never before it.
    pub last_day: Option<String>,
    /// A timed event's start, Unix ms. Exactly one of `day` and `at`.
    pub at: Option<u64>,
    /// A timed event's end, Unix ms, after `at`: required with `at`, only with it.
    pub until: Option<u64>,
    pub repeat: Option<Repeat>,
    /// The last date an occurrence may fall on, only with `repeat`; without it the event repeats
    /// for ever.
    pub repeat_until: Option<String>,
    /// Up to [`PLACE_MAX`] characters, one line.
    pub place: Option<String>,
    /// Up to [`DETAILS_MAX`] characters; line breaks and tabs allowed.
    pub details: Option<String>,
    /// `#rrggbb`.
    pub color: Option<String>,
    /// Called off: kept and shown struck through, never removed, so members see it was.
    pub cancelled: bool,
}

impl OrgEvent {
    /// The event as JSON, with its wire names (what the frozen log's record writes, and the shape my
    /// own calendar keeps, section 8c.2): absent fields left out, `cancelled` always there.
    pub fn to_json(&self) -> serde_json::Value {
        let mut v = serde_json::json!({ "id": self.id, "title": self.title, "cancelled": self.cancelled });
        for (k, s) in [("day", &self.day), ("last_day", &self.last_day), ("repeat_until", &self.repeat_until), ("place", &self.place), ("details", &self.details), ("color", &self.color)] {
            if let Some(s) = s {
                v[k] = serde_json::json!(s);
            }
        }
        for (k, n) in [("at", self.at), ("until", self.until)] {
            if let Some(n) = n {
                v[k] = serde_json::json!(n);
            }
        }
        if let Some(r) = self.repeat {
            v["repeat"] = serde_json::json!(r.as_str());
        }
        v
    }
}

/// One change, as an entry's payload says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    Invite { who: Vec<u8>, role: String, until: u64 },
    Withdraw { invite: String },
    Accept { invite: String },
    Remove { who: Vec<u8> },
    Leave,
    Assign { who: Vec<u8>, role: String },
    RoleSet { role: Role },
    RoleDrop { role: String },
    Listing { name: String, level: Listing },
    Settings { name: Option<String>, about: Option<String>, directory: Option<Directory> },
    /// The owner offers the organisation to member `who` until `until` (rung 2).
    Transfer { who: Vec<u8>, until: u64 },
    /// The member named in handover `transfer` takes it: only now does the owner role move.
    AcceptTransfer { transfer: String },
    /// Add an event, or replace every field of the one with its id (rung 3c, `calendar.edit`).
    Event { event: OrgEvent },
    /// Post an announcement, or replace the one with id `id`: change its text or withdraw it (rung
    /// 3c, `announce.post`).
    Announce { id: String, text: String, withdrawn: bool },
}

impl Act {
    /// The `act` word on the wire, which is also the end of its i18n key (`orgs.act.<word>`).
    pub fn word(&self) -> &'static str {
        match self {
            Act::Invite { .. } => "invite",
            Act::Withdraw { .. } => "withdraw",
            Act::Accept { .. } => "accept",
            Act::Remove { .. } => "remove",
            Act::Leave => "leave",
            Act::Assign { .. } => "assign",
            Act::RoleSet { .. } => "role_set",
            Act::RoleDrop { .. } => "role_drop",
            Act::Listing { .. } => "listing",
            Act::Settings { .. } => "settings",
            Act::Transfer { .. } => "transfer",
            Act::AcceptTransfer { .. } => "accept_transfer",
            Act::Event { .. } => "event",
            Act::Announce { .. } => "announce",
        }
    }
}

// ── Checking text ──

/// Whether `s` holds no control character (a line break included) and at most `max` characters.
fn plain(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(|c| c.is_control())
}

/// Whether `s` holds no control character but line breaks and tabs, and at most `max` characters
/// (an event's details, an announcement's text).
fn lines(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(|c| c.is_control() && c != '\n' && c != '\t')
}

/// Whether `s` is exactly `n` lowercase hex digits.
fn hex_of_len(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Whether `s` is a real date written `YYYY-MM-DD` (the Gregorian calendar: 29 February only in a
/// leap year). Two such dates compare as text the way they do in time.
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    // Every byte of a range is checked to be an ASCII digit before the text is sliced there.
    let num = |r: std::ops::Range<usize>| -> Option<u32> { b[r.clone()].iter().all(u8::is_ascii_digit).then(|| s[r].parse().ok()).flatten() };
    let (Some(y), Some(m), Some(d)) = (num(0..4), num(5..7), num(8..10)) else { return false };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&d)
}

/// Whether `s` is a colour written `#rrggbb`.
fn is_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s.bytes().skip(1).all(|b| b.is_ascii_hexdigit())
}

/// What makes an event unreadable, or `None`: the field's name. The fold refuses such an entry as
/// [`Refusal::Malformed`] (the website's `eventShapeProblem` gives the same answer).
pub fn event_shape_problem(ev: &OrgEvent) -> Option<&'static str> {
    if !hex_of_len(&ev.id, ITEM_ID_HEX) {
        return Some("id");
    }
    if !plain(&ev.title, usize::MAX) {
        return Some("title");
    }
    match (&ev.day, ev.at) {
        (Some(day), None) => {
            if !is_date(day) || ev.until.is_some() || ev.last_day.as_ref().is_some_and(|l| !is_date(l) || l < day) {
                return Some("when");
            }
        }
        (None, Some(at)) => {
            if ev.last_day.is_some() || at > TIME_MAX || !ev.until.is_some_and(|u| u > at && u <= TIME_MAX) {
                return Some("when");
            }
        }
        _ => return Some("when"),
    }
    if let Some(r) = &ev.repeat_until {
        if ev.repeat.is_none() || !is_date(r) || ev.day.as_ref().is_some_and(|d| r < d) {
            return Some("repeat");
        }
    }
    if ev.place.as_ref().is_some_and(|p| !plain(p, usize::MAX)) {
        return Some("place");
    }
    if ev.details.as_ref().is_some_and(|d| !lines(d, usize::MAX)) {
        return Some("details");
    }
    if ev.color.as_ref().is_some_and(|c| !is_color(c)) {
        return Some("color");
    }
    None
}

/// Which of an event's fields is empty where words are needed or longer than its limit, or `None`.
/// The fold refuses such an entry as [`Refusal::OverLimit`] (the website's `eventLimitProblem`).
pub fn event_limit_problem(ev: &OrgEvent) -> Option<&'static str> {
    let n = |s: &str| s.chars().count();
    if ev.title.is_empty() || n(&ev.title) > TITLE_MAX {
        return Some("title");
    }
    if ev.place.as_deref().is_some_and(|p| n(p) > PLACE_MAX) {
        return Some("place");
    }
    if ev.details.as_deref().is_some_and(|d| n(d) > DETAILS_MAX) {
        return Some("details");
    }
    None
}

/// Everything wrong with an event, its shape first, or `None`: what an app checks before signing one.
pub fn event_problem(ev: &OrgEvent) -> Option<&'static str> {
    event_shape_problem(ev).or_else(|| event_limit_problem(ev))
}

/// Everything wrong with an announcement, or `None`: `id` or `text` (unreadable: the fold refuses it
/// as malformed), or `text_limit` (empty or over [`ANNOUNCE_MAX`]: refused as over the limit).
pub fn announce_problem(id: &str, text: &str) -> Option<&'static str> {
    if !hex_of_len(id, ITEM_ID_HEX) {
        return Some("id");
    }
    if !lines(text, usize::MAX) {
        return Some("text");
    }
    if text.is_empty() || text.chars().count() > ANNOUNCE_MAX {
        return Some("text_limit");
    }
    None
}

fn role_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= ROLE_ID_MAX && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn perm_id_ok(p: &str) -> bool {
    !p.is_empty() && p.len() <= 48 && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.')
}

/// Why a role map is not acceptable, or `None`.
pub fn role_problem(r: &Role) -> Option<&'static str> {
    if !role_id_ok(&r.id) {
        return Some("role_id");
    }
    if !plain(&r.name, ROLE_NAME_MAX) {
        return Some("role_name");
    }
    if r.rank > TOP_RANK {
        return Some("role_rank");
    }
    if r.perms.len() > PERMS_MAX || r.perms.iter().any(|p| !perm_id_ok(p)) {
        return Some("role_perms");
    }
    let unique: BTreeSet<&String> = r.perms.iter().collect();
    if unique.len() != r.perms.len() {
        return Some("role_perms");
    }
    None
}

/// Why a founding is not acceptable, or `None`: a name, text within limits, unique valid roles,
/// owner at the top rank alone, member present.
pub fn founding_problem(f: &Founding) -> Option<&'static str> {
    if f.name.trim().is_empty() || !plain(&f.name, NAME_MAX) {
        return Some("name");
    }
    if !plain(&f.about, ABOUT_MAX) {
        return Some("about");
    }
    if f.roles.is_empty() || f.roles.len() > ROLES_MAX {
        return Some("roles");
    }
    let mut ids = BTreeSet::new();
    for r in &f.roles {
        if let Some(p) = role_problem(r) {
            return Some(p);
        }
        if !ids.insert(r.id.as_str()) {
            return Some("roles");
        }
        if r.id != OWNER && r.rank >= TOP_RANK {
            return Some("role_rank");
        }
    }
    match f.roles.iter().find(|r| r.id == OWNER) {
        Some(o) if o.rank == TOP_RANK => {}
        _ => return Some("owner"),
    }
    if !ids.contains(MEMBER) || !ids.contains(ADMIN) {
        return Some("roles");
    }
    None
}

// ── Roles as data (data/orgs/roles.json) ──

/// The roles a new organisation starts with and every permission's id, read from the text of
/// `data/orgs/roles.json` (the app reads the file; the tests read the shipped one).
#[derive(Debug, Clone)]
pub struct RoleBook {
    /// The starting roles, built-in names left empty.
    pub roles: Vec<Role>,
    /// Every permission id the file lists, in its order.
    pub permissions: Vec<String>,
}

/// Read a role book from the JSON text of `data/orgs/roles.json`.
pub fn role_book_from_json(text: &str) -> Result<RoleBook, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("roles.json: {e}"))?;
    let permissions: Vec<String> = v["permissions"]
        .as_array()
        .ok_or("roles.json: no permissions")?
        .iter()
        .filter_map(|p| p["id"].as_str().map(str::to_string))
        .collect();
    let mut roles = Vec::new();
    for r in v["roles"].as_array().ok_or("roles.json: no roles")? {
        let role = Role {
            id: r["id"].as_str().ok_or("roles.json: a role without an id")?.to_string(),
            name: String::new(),
            rank: r["rank"].as_u64().ok_or("roles.json: a role without a rank")?,
            perms: r["perms"]
                .as_array()
                .ok_or("roles.json: a role without perms")?
                .iter()
                .filter_map(|p| p.as_str().map(str::to_string))
                .collect(),
        };
        if let Some(bad) = role.perms.iter().find(|p| !permissions.contains(p)) {
            return Err(format!("roles.json: role {} names {bad}, which is not in permissions", role.id));
        }
        roles.push(role);
    }
    Ok(RoleBook { roles, permissions })
}

// ── Encoding ──

fn role_value(r: &Role) -> Value {
    cbor_map(vec![
        ("id", cbor_text(&r.id)),
        ("name", cbor_text(&r.name)),
        ("perms", Value::Array(r.perms.iter().map(|p| cbor_text(p)).collect())),
        ("rank", cbor_int(r.rank)),
    ])
}

fn founding_value(f: &Founding) -> Value {
    cbor_map(vec![
        ("about", cbor_text(&f.about)),
        ("directory", cbor_text(f.directory.as_str())),
        ("name", cbor_text(&f.name)),
        ("roles", Value::Array(f.roles.iter().map(role_value).collect())),
    ])
}

fn act_value(a: &Act) -> Value {
    let mut e: Vec<(&str, Value)> = vec![("act", cbor_text(a.word()))];
    match a {
        Act::Invite { who, role, until } => {
            e.push(("who", cbor_bytes(who)));
            e.push(("role", cbor_text(role)));
            e.push(("until", cbor_int(*until)));
        }
        Act::Withdraw { invite } | Act::Accept { invite } => e.push(("invite", cbor_text(invite))),
        Act::Remove { who } => e.push(("who", cbor_bytes(who))),
        Act::Leave => {}
        Act::Assign { who, role } => {
            e.push(("who", cbor_bytes(who)));
            e.push(("role", cbor_text(role)));
        }
        Act::RoleSet { role } => e.push(("role", role_value(role))),
        Act::RoleDrop { role } => e.push(("role", cbor_text(role))),
        Act::Listing { name, level } => {
            e.push(("name", cbor_text(name)));
            e.push(("level", cbor_text(level.as_str())));
        }
        Act::Settings { name, about, directory } => {
            if let Some(n) = name {
                e.push(("name", cbor_text(n)));
            }
            if let Some(a) = about {
                e.push(("about", cbor_text(a)));
            }
            if let Some(d) = directory {
                e.push(("directory", cbor_text(d.as_str())));
            }
        }
        Act::Transfer { who, until } => {
            e.push(("who", cbor_bytes(who)));
            e.push(("until", cbor_int(*until)));
        }
        Act::AcceptTransfer { transfer } => e.push(("transfer", cbor_text(transfer))),
        Act::Event { event } => e.push(("event", event_value(event))),
        Act::Announce { id, text, withdrawn } => {
            e.push(("id", cbor_text(id)));
            e.push(("text", cbor_text(text)));
            if *withdrawn {
                e.push(("withdrawn", Value::Bool(true)));
            }
        }
    }
    cbor_map(e)
}

/// An event's CBOR map: the fields it has (absent ones left out), `cancelled` only when true.
fn event_value(ev: &OrgEvent) -> Value {
    let mut e: Vec<(&str, Value)> = vec![("id", cbor_text(&ev.id)), ("title", cbor_text(&ev.title))];
    for (k, s) in [("day", &ev.day), ("last_day", &ev.last_day), ("repeat_until", &ev.repeat_until), ("place", &ev.place), ("details", &ev.details), ("color", &ev.color)] {
        if let Some(s) = s {
            e.push((k, cbor_text(s)));
        }
    }
    for (k, n) in [("at", ev.at), ("until", ev.until)] {
        if let Some(n) = n {
            e.push((k, cbor_int(n)));
        }
    }
    if let Some(r) = ev.repeat {
        e.push(("repeat", cbor_text(r.as_str())));
    }
    if ev.cancelled {
        e.push(("cancelled", Value::Bool(true)));
    }
    cbor_map(e)
}

/// Sign the founding of a new organisation. Its `object_id` is the organisation's id.
pub fn build_founding(kp: &DilithiumKeypair, f: &Founding, now_ms: u64) -> Result<Object, String> {
    if let Some(p) = founding_problem(f) {
        return Err(format!("founding: {p}"));
    }
    ObjectBuilder::new(FOUNDING_TYPE)
        .created_at(now_ms)
        .payload_cbor(&founding_value(f))
        .and_then(|b| b.sign(kp))
        .map_err(|e| e.to_string())
}

/// Sign one change to organisation `org_id`, following `prev` (the heads of the signer's log,
/// [`OrgState::heads`]; empty when it holds no applied entry yet). `prev` is written sorted.
pub fn build_entry(kp: &DilithiumKeypair, org_id: &str, act: &Act, prev: &[String], now_ms: u64) -> Result<Object, String> {
    let mut prev: Vec<String> = prev.to_vec();
    prev.sort();
    prev.dedup();
    if prev.len() > PREV_MAX {
        return Err("prev: too many".into());
    }
    let mut b = ObjectBuilder::new(ENTRY_TYPE).created_at(now_ms).reference(org_id);
    for p in &prev {
        b = b.reference(p);
    }
    b.payload_cbor(&act_value(act)).and_then(|b| b.sign(kp)).map_err(|e| e.to_string())
}

/// Whether `s` is an object id as text: 64 lowercase hex digits.
fn is_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// What an entry says it follows (`references[1..]`), or `None` when that list is not acceptable:
/// more than [`PREV_MAX`], a repeat, something that is not an object id, or the organisation itself.
pub fn prev_of(obj: &Object) -> Option<Vec<String>> {
    let prev: Vec<String> = obj.references.iter().skip(1).cloned().collect();
    if prev.len() > PREV_MAX {
        return None;
    }
    let mut seen = BTreeSet::new();
    for p in &prev {
        if !is_id(p) || Some(p) == obj.references.first() || !seen.insert(p.as_str()) {
            return None;
        }
    }
    Some(prev)
}

// ── Decoding ──

fn map_get<'a>(m: &'a [(Value, Value)], k: &str) -> Option<&'a Value> {
    m.iter().find(|(key, _)| key.as_text() == Some(k)).map(|(_, v)| v)
}
fn text_of(m: &[(Value, Value)], k: &str) -> Option<String> {
    map_get(m, k).and_then(|v| v.as_text()).map(str::to_string)
}
fn bytes_of(m: &[(Value, Value)], k: &str) -> Option<Vec<u8>> {
    map_get(m, k).and_then(|v| v.as_bytes()).cloned()
}
fn uint_of(m: &[(Value, Value)], k: &str) -> Option<u64> {
    map_get(m, k).and_then(|v| v.as_integer()).and_then(|i| u64::try_from(i).ok())
}
/// An optional field: `Some(None)` when absent, `Some(Some(x))` when it reads as `read` says, and
/// `None` when it is there but of another type (the entry is then malformed).
fn optional<T>(m: &[(Value, Value)], k: &str, read: impl Fn(&Value) -> Option<T>) -> Option<Option<T>> {
    match map_get(m, k) {
        None => Some(None),
        Some(v) => read(v).map(Some),
    }
}
fn as_text(v: &Value) -> Option<String> {
    v.as_text().map(str::to_string)
}
fn as_uint(v: &Value) -> Option<u64> {
    v.as_integer().and_then(|i| u64::try_from(i).ok())
}

/// The event a payload's `event` map holds, or `None` when a field is of the wrong type or the
/// event's shape is not acceptable ([`event_shape_problem`]).
fn event_from(v: &Value) -> Option<OrgEvent> {
    let m = v.as_map()?;
    let repeat = match optional(m, "repeat", as_text)? {
        Some(r) => Some(Repeat::parse(&r)?),
        None => None,
    };
    let ev = OrgEvent {
        id: text_of(m, "id")?,
        title: text_of(m, "title")?,
        day: optional(m, "day", as_text)?,
        last_day: optional(m, "last_day", as_text)?,
        at: optional(m, "at", as_uint)?,
        until: optional(m, "until", as_uint)?,
        repeat,
        repeat_until: optional(m, "repeat_until", as_text)?,
        place: optional(m, "place", as_text)?,
        details: optional(m, "details", as_text)?,
        color: optional(m, "color", as_text)?,
        cancelled: optional(m, "cancelled", Value::as_bool)?.unwrap_or(false),
    };
    if event_shape_problem(&ev).is_some() {
        return None;
    }
    Some(ev)
}

fn role_from(v: &Value) -> Option<Role> {
    let m = v.as_map()?;
    let perms = map_get(m, "perms")?.as_array()?.iter().map(|p| p.as_text().map(str::to_string)).collect::<Option<Vec<_>>>()?;
    let role = Role { id: text_of(m, "id")?, name: text_of(m, "name")?, rank: uint_of(m, "rank")?, perms };
    if role_problem(&role).is_some() {
        return None;
    }
    Some(role)
}

/// The payload's map, or `None` when its bytes are not exactly the canonical encoding of what they
/// hold (BUG-516): a repeated key at any depth, unsorted keys, a longer integer or length than
/// needed, an indefinite length, a float, bytes left over. The two apps read such bytes differently
/// (the first of two repeated keys here, the last on the website; a float refused here, taken as a
/// whole number there), so neither reads them: the founding is dropped, a change refused as
/// malformed, the same in both (the website's `payloadOf`).
fn payload_map(obj: &Object) -> Option<Vec<(Value, Value)>> {
    match from_canonical_bytes_strict(&obj.payload).ok()? {
        Value::Map(m) => Some(m),
        _ => None,
    }
}

/// What a founding object says, or `None` when it is not a valid founding.
pub fn parse_founding(obj: &Object) -> Option<Founding> {
    if obj.object_type != FOUNDING_TYPE {
        return None;
    }
    let m = payload_map(obj)?;
    let roles = map_get(&m, "roles")?.as_array()?.iter().map(role_from).collect::<Option<Vec<_>>>()?;
    let f = Founding {
        name: text_of(&m, "name")?,
        about: text_of(&m, "about")?,
        directory: Directory::parse(&text_of(&m, "directory")?)?,
        roles,
    };
    if founding_problem(&f).is_some() {
        return None;
    }
    Some(f)
}

/// What an entry's payload says, or `None` when it is malformed.
pub fn parse_act(obj: &Object) -> Option<Act> {
    let m = payload_map(obj)?;
    let act = match text_of(&m, "act")?.as_str() {
        "invite" => Act::Invite { who: bytes_of(&m, "who")?, role: text_of(&m, "role")?, until: uint_of(&m, "until")? },
        "withdraw" => Act::Withdraw { invite: text_of(&m, "invite")? },
        "accept" => Act::Accept { invite: text_of(&m, "invite")? },
        "remove" => Act::Remove { who: bytes_of(&m, "who")? },
        "leave" => Act::Leave,
        "assign" => Act::Assign { who: bytes_of(&m, "who")?, role: text_of(&m, "role")? },
        "role_set" => Act::RoleSet { role: role_from(map_get(&m, "role")?)? },
        "role_drop" => Act::RoleDrop { role: text_of(&m, "role")? },
        "listing" => {
            let name = text_of(&m, "name")?;
            if !plain(&name, LISTING_NAME_MAX) {
                return None;
            }
            Act::Listing { name, level: Listing::parse(&text_of(&m, "level")?)? }
        }
        "settings" => {
            let name = text_of(&m, "name");
            let about = text_of(&m, "about");
            // A directory that is there but not text is malformed, as on the website (BUG-516: it was
            // read as absent here, so the same change applied here and was refused there).
            let directory = match optional(&m, "directory", as_text)? {
                Some(d) => Some(Directory::parse(&d)?),
                None => None,
            };
            if name.as_deref().is_some_and(|n| n.trim().is_empty() || !plain(n, NAME_MAX)) || about.as_deref().is_some_and(|a| !plain(a, ABOUT_MAX)) {
                return None;
            }
            if name.is_none() && about.is_none() && directory.is_none() {
                return None;
            }
            Act::Settings { name, about, directory }
        }
        "transfer" => Act::Transfer { who: bytes_of(&m, "who")?, until: uint_of(&m, "until")? },
        "accept_transfer" => Act::AcceptTransfer { transfer: text_of(&m, "transfer")? },
        // Rung 3c. Only the shape is checked here (an unreadable one is malformed); the limits are the
        // fold's, refused by name once the signer is known to hold the permission.
        "event" => Act::Event { event: event_from(map_get(&m, "event")?)? },
        "announce" => {
            let (id, text) = (text_of(&m, "id")?, text_of(&m, "text")?);
            let withdrawn = optional(&m, "withdrawn", Value::as_bool)?.unwrap_or(false);
            if matches!(announce_problem(&id, &text), Some("id" | "text")) {
                return None;
            }
            Act::Announce { id, text, withdrawn }
        }
        _ => return None,
    };
    Some(act)
}

// ── The carried text and the file (one JSON shape) ──

/// One signed object as the JSON `POST /api/v2/objects` takes (`SignedObjectSubmission`).
pub fn object_to_json(o: &Object) -> serde_json::Value {
    let mut v = serde_json::json!({
        "protocol_version": o.protocol_version,
        "object_type": o.object_type,
        "author_public_key_b64": B64.encode(&o.author_public_key),
        "references": o.references,
        "payload_schema_version": o.payload_schema_version,
        "payload_encoding": o.payload_encoding,
        "payload_b64": B64.encode(&o.payload),
        "signature_b64": B64.encode(&o.signature),
    });
    if let Some(t) = o.created_at {
        v["created_at"] = serde_json::json!(t);
    }
    if let Some(s) = &o.space_id {
        v["space_id"] = serde_json::json!(s);
    }
    if let Some(c) = &o.channel_id {
        v["channel_id"] = serde_json::json!(c);
    }
    v
}

/// A JSON number that is a whole number from 0 to 2^53 - 1, however it is written (`1800000000000`,
/// `1800000000000.0`, `1.8e12`), or `None`. JSON has one kind of number and the website reads every
/// one as a double, so it cannot tell `1.0` from `1`: the desktop does not either, and neither reads
/// a number it cannot hold exactly ([`TIME_MAX`], the same bound). BUG-516.
fn json_uint(v: &serde_json::Value) -> Option<u64> {
    if let Some(n) = v.as_u64() {
        return (n <= TIME_MAX).then_some(n);
    }
    let f = v.as_f64()?;
    (f >= 0.0 && f <= TIME_MAX as f64 && f.fract() == 0.0).then_some(f as u64)
}

/// The object a submission-shaped JSON value holds, read field by field the one way both apps read
/// it (the website's `submissionFields`), or why not. Its id and signature are worked out over the
/// canonical encoding of these fields, so a field the two apps read differently would give one
/// object two ids, or a signature that checks in one app only (BUG-516). Each field is exactly
/// its kind or the object is refused: the three numbers [`json_uint`]; `space_id`, `channel_id`
/// absent, null or text, `created_at` absent, null or a number; the bytes in standard base64 in its
/// one form (padded, no spaces or line breaks, nothing in the unused bits: what `B64` decodes).
pub fn object_from_json(v: &serde_json::Value) -> Result<Object, String> {
    let s = |k: &str| v[k].as_str().map(str::to_string).ok_or_else(|| format!("object: no {k}"));
    let n = |k: &str| json_uint(&v[k]).ok_or_else(|| format!("object: {k} is not a whole number up to 2^53 - 1"));
    let b = |k: &str| -> Result<Vec<u8>, String> { B64.decode(s(k)?).map_err(|e| format!("object: {k} is not base64: {e}")) };
    let optional_text = |k: &str| match &v[k] {
        serde_json::Value::Null => Ok(None),
        serde_json::Value::String(t) => Ok(Some(t.clone())),
        _ => Err(format!("object: {k} is not text")),
    };
    Ok(Object {
        protocol_version: n("protocol_version")?,
        object_type: s("object_type")?,
        space_id: optional_text("space_id")?,
        channel_id: optional_text("channel_id")?,
        author_public_key: b("author_public_key_b64")?,
        created_at: match &v["created_at"] {
            serde_json::Value::Null => None,
            t => Some(json_uint(t).ok_or("object: created_at is not a whole number up to 2^53 - 1")?),
        },
        references: v["references"]
            .as_array()
            .ok_or("object: no references")?
            .iter()
            .map(|r| r.as_str().map(str::to_string).ok_or_else(|| "object: a reference is not text".to_string()))
            .collect::<Result<_, _>>()?,
        payload_schema_version: n("payload_schema_version")?,
        payload_encoding: s("payload_encoding")?,
        payload: b("payload_b64")?,
        signature: b("signature_b64")?,
    })
}

/// The most arrays and objects a carried text may nest (BUG-516). The website's JSON reader goes as
/// deep as its stack and serde_json stops at 128, so a text between the two opened on the website
/// only, and the website sent it on: this limit is ours, the same in both. A carried text nests
/// four deep (the bundle, its objects, an object, its references).
pub const BUNDLE_MAX_NESTING: usize = 32;

/// Whether nothing in `v` sits inside more than [`BUNDLE_MAX_NESTING`] arrays and objects; `nesting`
/// is how many `v` sits inside.
fn json_nesting_ok(v: &serde_json::Value, nesting: usize) -> bool {
    if nesting > BUNDLE_MAX_NESTING {
        return false;
    }
    match v {
        serde_json::Value::Array(items) => items.iter().all(|x| json_nesting_ok(x, nesting + 1)),
        serde_json::Value::Object(fields) => fields.values().all(|x| json_nesting_ok(x, nesting + 1)),
        _ => true,
    }
}

/// The text a person carries (and the file a log is kept in):
/// `{"hum_org": 1, "org": "<id>", "objects": [...]}`.
pub fn bundle_text(org_id: &str, objects: &[Object]) -> String {
    let objs: Vec<serde_json::Value> = objects.iter().map(object_to_json).collect();
    serde_json::json!({ "hum_org": BUNDLE_VERSION, "org": org_id, "objects": objs }).to_string()
}

/// The organisation id and objects a carried text holds. Surrounding words (a message it was
/// pasted from) are ignored: the text from the first `{` to the last `}` is read.
///
/// The refusal is a word (`orgs.bad.<word>`), the same as the website's `parseBundle` gives for the
/// same text (BUG-516): `no_bundle` for text that is not JSON both apps read (serde_json refuses an
/// unpaired surrogate escape and a number past a double's range, which the website's reader takes,
/// so the website refuses them too) or nests past [`BUNDLE_MAX_NESTING`]; `unreadable` when any one
/// object is not read by [`object_from_json`], so the whole text is refused in both apps.
pub fn parse_bundle(text: &str) -> Result<(String, Vec<Object>), String> {
    let (Some(a), Some(z)) = (text.find('{'), text.rfind('}')) else {
        return Err("no_bundle".into());
    };
    if z < a {
        return Err("no_bundle".into());
    }
    let v: serde_json::Value = serde_json::from_str(&text[a..=z]).map_err(|_| "no_bundle".to_string())?;
    if !json_nesting_ok(&v, 0) {
        return Err("no_bundle".into());
    }
    if json_uint(&v["hum_org"]) != Some(BUNDLE_VERSION) {
        return Err("bundle_version".into());
    }
    let org = v["org"].as_str().ok_or("no_bundle")?.to_string();
    if org.len() != 64 || !org.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("no_bundle".into());
    }
    let arr = v["objects"].as_array().ok_or("no_bundle")?;
    if arr.len() > MAX_ENTRIES + 1 {
        return Err("too_many".into());
    }
    let objects = arr.iter().map(object_from_json).collect::<Result<Vec<_>, _>>().map_err(|_| "unreadable".to_string())?;
    Ok((org, objects))
}

/// Merge `incoming` into `log` by `object_id` (opening the same text twice changes nothing; texts
/// may arrive in any order). Keeps only this organisation's founding and entries. Returns how many
/// were new.
pub fn merge(org_id: &str, log: &mut Vec<Object>, incoming: Vec<Object>) -> usize {
    let mut have: BTreeSet<String> = log.iter().filter_map(|o| o.object_id().ok().map(|h| h.to_hex())).collect();
    let mut added = 0;
    for o in incoming {
        let belongs = match o.object_type.as_str() {
            FOUNDING_TYPE => true,
            ENTRY_TYPE => o.references.first().map(String::as_str) == Some(org_id),
            _ => false,
        };
        if !belongs || log.len() > MAX_ENTRIES {
            continue;
        }
        let Ok(id) = o.object_id().map(|h| h.to_hex()) else { continue };
        if o.object_type == FOUNDING_TYPE && id != org_id {
            continue;
        }
        if have.insert(id) {
            log.push(o);
            added += 1;
        }
    }
    added
}

// ── The fold ──

/// Why an entry was not applied. Each word is the end of an i18n key (`orgs.refused.<word>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Malformed,
    BeforeFounding,
    NotAMember,
    LacksPermission,
    RankTooLow,
    NoSuchRole,
    AlreadyMember,
    NoSuchInvite,
    NotTheInvitee,
    InviteUsed,
    InviteWithdrawn,
    InviteExpired,
    InviterCannot,
    RemovedSince,
    OwnerStays,
    BuiltInRole,
    /// Only the owner hands the organisation on (and a handover lapses when its giver no longer is).
    OwnerOnly,
    NoSuchHandover,
    /// The handover was taken, withdrawn, replaced by a newer one, or ran out.
    HandoverClosed,
    /// Only the member a handover names can take it.
    NotTheRecipient,
    /// Its signer lost their role (removed, demoted, or the organisation handed on) by a change whose
    /// signer had not seen it: a checkpoint (section 2.5).
    Voided,
    /// A field of an event or announcement is empty where words are needed, or longer than its
    /// limit (rung 3c: the title, the place, the details, an announcement's text).
    OverLimit,
}

impl Refusal {
    pub fn word(self) -> &'static str {
        match self {
            Refusal::Malformed => "malformed",
            Refusal::BeforeFounding => "before_founding",
            Refusal::NotAMember => "not_a_member",
            Refusal::LacksPermission => "lacks_permission",
            Refusal::RankTooLow => "rank_too_low",
            Refusal::NoSuchRole => "no_such_role",
            Refusal::AlreadyMember => "already_member",
            Refusal::NoSuchInvite => "no_such_invite",
            Refusal::NotTheInvitee => "not_the_invitee",
            Refusal::InviteUsed => "invite_used",
            Refusal::InviteWithdrawn => "invite_withdrawn",
            Refusal::InviteExpired => "invite_expired",
            Refusal::InviterCannot => "inviter_cannot",
            Refusal::RemovedSince => "removed_since",
            Refusal::OwnerStays => "owner_stays",
            Refusal::BuiltInRole => "built_in_role",
            Refusal::OwnerOnly => "owner_only",
            Refusal::NoSuchHandover => "no_such_handover",
            Refusal::HandoverClosed => "handover_closed",
            Refusal::NotTheRecipient => "not_the_recipient",
            Refusal::Voided => "voided",
            Refusal::OverLimit => "over_limit",
        }
    }
}

/// One member, as the fold leaves them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub key: Vec<u8>,
    /// `did:hum:...` of the key: the member's id everywhere.
    pub did: String,
    pub role: String,
    /// The name they gave this organisation (`listing`), if any.
    pub name: Option<String>,
    pub listing: Listing,
    pub joined_at: u64,
    /// The entry ids that gave this member their standing (invite, acceptance, role changes, the
    /// definition of their role), and theirs in turn back to the founder: what proves it.
    pub standing: BTreeSet<String>,
}

/// An invitation not yet accepted, withdrawn or void.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invite {
    pub id: String,
    pub who: Vec<u8>,
    pub who_did: String,
    pub role: String,
    pub until: u64,
    pub by: Vec<u8>,
    pub at: u64,
    /// What proves the inviter could invite (their standing when they did).
    pub support: BTreeSet<String>,
    pub used: bool,
    pub withdrawn: bool,
}

/// A handover the owner offered (rung 2): open until taken, withdrawn, replaced or past `until`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub id: String,
    pub who: Vec<u8>,
    pub until: u64,
    pub by: Vec<u8>,
    pub at: u64,
    /// The giver's standing when they offered it.
    pub support: BTreeSet<String>,
    pub used: bool,
    /// Withdrawn by the owner, or replaced by a newer handover.
    pub withdrawn: bool,
}

/// An organisation's event as the fold leaves it (rung 3c): the fields the latest applied `event`
/// entry with its id set, and who signed that entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecord {
    pub event: OrgEvent,
    /// The signer of the entry that set these fields.
    pub by: Vec<u8>,
    /// That entry's date, and its id.
    pub at: u64,
    pub entry: String,
    /// The date of the entry that first added it.
    pub first_at: u64,
}

/// An announcement as the fold leaves it (rung 3c): as the latest applied `announce` entry with its
/// id set it. A withdrawn one stays, marked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    pub id: String,
    pub text: String,
    pub withdrawn: bool,
    /// The signer of the entry that set this text.
    pub by: Vec<u8>,
    /// That entry's date, and its id.
    pub at: u64,
    pub entry: String,
    /// The date of the entry that first posted it.
    pub first_at: u64,
}

/// One line of the audit log: an entry whose signature verified, applied or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    pub entry_id: String,
    pub at: u64,
    /// The signer: the entry's own author key, whose signature verified.
    pub actor: Vec<u8>,
    /// The act, when the payload parsed.
    pub act: Option<Act>,
    /// The person the act was about (invite, remove, assign: `who`; accept and leave: the actor).
    pub subject: Option<Vec<u8>>,
    pub refused: Option<Refusal>,
}

/// The current state of an organisation: the fold of its log.
#[derive(Debug, Clone)]
pub struct OrgState {
    pub org_id: String,
    pub founded_at: u64,
    pub founder: Vec<u8>,
    pub name: String,
    pub about: String,
    pub directory: Directory,
    pub roles: Vec<Role>,
    /// Keyed by `did:hum:`.
    pub members: BTreeMap<String, Member>,
    /// Every invitation, by its entry id.
    pub invites: BTreeMap<String, Invite>,
    /// Every handover, by its entry id.
    pub transfers: BTreeMap<String, Transfer>,
    /// Every event by its id (rung 3c); a cancelled one stays, marked.
    pub events: BTreeMap<String, EventRecord>,
    /// Every announcement by its id (rung 3c); a withdrawn one stays, marked.
    pub announcements: BTreeMap<String, Announcement>,
    /// Every verified entry in fold order, the founding first (held entries are not in it).
    pub log: Vec<LogLine>,
    /// The applied entries no other applied entry follows: what a new entry names as its `prev`.
    pub heads: Vec<String>,
    /// Entries waiting for an entry they follow that is not here yet (rung 2): never applied.
    pub held: usize,
    /// Entries dated too far ahead of the reader's clock, waiting.
    pub waiting: usize,
    /// Objects dropped before the fold: bad signatures, another organisation's, no date.
    pub dropped: usize,
}

/// Why a log does not fold at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoldError {
    /// No founding object whose id is the organisation's and whose signature verifies.
    NoFounding,
}

impl OrgState {
    pub fn role(&self, id: &str) -> Option<&Role> {
        self.roles.iter().find(|r| r.id == id)
    }
    pub fn member(&self, key: &[u8]) -> Option<&Member> {
        self.members.get(&did_for_pubkey(key))
    }
    /// The rank of `key`'s role, `None` for a non-member.
    pub fn rank_of(&self, key: &[u8]) -> Option<u64> {
        self.member(key).and_then(|m| self.role(&m.role)).map(|r| r.rank)
    }
    /// Whether `key` is a member whose role grants `p`.
    pub fn can(&self, key: &[u8], p: &str) -> bool {
        self.member(key).and_then(|m| self.role(&m.role)).is_some_and(|r| r.grants(p))
    }
    /// Invitations still open at `now_ms`.
    pub fn open_invites(&self, now_ms: u64) -> Vec<&Invite> {
        self.invites.values().filter(|i| !i.used && !i.withdrawn && i.until >= now_ms).collect()
    }
    /// The handover open at `now_ms`, if any (a newer one replaces an older one).
    pub fn open_transfer(&self, now_ms: u64) -> Option<&Transfer> {
        self.transfers.values().find(|t| !t.used && !t.withdrawn && t.until >= now_ms)
    }
    /// The owner's key (exactly one member holds the owner role).
    pub fn owner(&self) -> Option<&[u8]> {
        self.members.values().find(|m| m.role == OWNER).map(|m| m.key.as_slice())
    }
    /// How many of the log's [`MAX_ENTRIES`] changes this copy holds (the Settings line "Changes
    /// used: N of 10,000", section 8c.1): every entry kept, applied or not, held, waiting, or dropped
    /// for a broken signature, since the cap counts what is stored.
    pub fn changes_used(&self) -> usize {
        self.log.len().saturating_sub(1) + self.held + self.waiting + self.dropped
    }
}

/// One verified entry, as the fold holds it.
struct Verified<'a> {
    at: u64,
    obj: &'a Object,
    /// What it follows; `None` when its `prev` list is not acceptable (refused as malformed).
    prev: Option<Vec<String>>,
}

/// Fold `objects` (organisation `org_id`'s founding and entries, in any order, duplicates
/// allowed) into the current state, as every app does. `now_ms` is the reader's clock.
///
/// Rung 2: an entry following one that is not here waits (`held`); the rest are applied in an order
/// that keeps every entry after what it follows, ties by `(created_at, object_id)`; then each
/// checkpoint (an applied removal, demotion or handover) voids the entries of the person it took a
/// role from that came before it unseen by its signer, and the fold runs again until none is new.
pub fn fold(org_id: &str, objects: &[Object], now_ms: u64) -> Result<OrgState, FoldError> {
    fold_as(org_id, objects, now_ms, true)
}

/// The fold for someone who holds only part of a log: an invitation, which carries the founding, the
/// invite and the entries that prove the inviter (never the member list, section 3.1). An entry
/// following one that is not here is placed by what is here instead of held. Used only to find and
/// show an invitation before joining; what a member's app applies is always [`fold`].
pub fn fold_invitation(org_id: &str, objects: &[Object], now_ms: u64) -> Result<OrgState, FoldError> {
    fold_as(org_id, objects, now_ms, false)
}

fn fold_as(org_id: &str, objects: &[Object], now_ms: u64, hold: bool) -> Result<OrgState, FoldError> {
    let mut founding: Option<(&Object, Founding)> = None;
    let mut entries: BTreeMap<String, Verified> = BTreeMap::new();
    let mut dropped = 0usize;
    let mut waiting = 0usize;
    for o in objects {
        let Ok(id) = o.object_id().map(|h| h.to_hex()) else {
            dropped += 1;
            continue;
        };
        match o.object_type.as_str() {
            FOUNDING_TYPE if id == org_id && founding.is_none() => {
                if o.verify_signature().is_err() {
                    dropped += 1;
                    continue;
                }
                match parse_founding(o) {
                    Some(f) if o.created_at.is_some() => founding = Some((o, f)),
                    _ => dropped += 1,
                }
            }
            ENTRY_TYPE if o.references.first().map(String::as_str) == Some(org_id) => {
                let Some(at) = o.created_at else {
                    dropped += 1;
                    continue;
                };
                if entries.contains_key(&id) {
                    continue;
                }
                if o.verify_signature().is_err() {
                    dropped += 1;
                    continue;
                }
                if at > now_ms.saturating_add(FUTURE_SLACK_MS) {
                    waiting += 1;
                    continue;
                }
                entries.insert(id, Verified { at, obj: o, prev: prev_of(o) });
            }
            FOUNDING_TYPE => {}
            _ => dropped += 1,
        }
        if entries.len() > MAX_ENTRIES {
            break;
        }
    }
    let (fobj, f) = founding.ok_or(FoldError::NoFounding)?;

    // Verified: an entry that follows one not here, or one that is itself held, waits.
    let mut held: BTreeSet<String> = BTreeSet::new();
    loop {
        let mut more = false;
        for (id, e) in &entries {
            if hold && !held.contains(id) && e.prev.as_ref().is_some_and(|p| p.iter().any(|q| !entries.contains_key(q) || held.contains(q))) {
                held.insert(id.clone());
                more = true;
            }
        }
        if !more {
            break;
        }
    }
    let order = causal_order(&entries, &held);
    let pos: BTreeMap<&str, usize> = order.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
    let mut voided: BTreeSet<String> = BTreeSet::new();
    loop {
        let (st, checkpoints) = run(org_id, fobj, &f, &entries, &order, &voided, (held.len(), waiting, dropped));
        if !hold {
            // Part of a log cannot tell what a checkpoint's signer had seen: no voiding here.
            return Ok(st);
        }
        let mut more: BTreeSet<String> = BTreeSet::new();
        for (r, who) in &checkpoints {
            let past = causal_past(&entries, r);
            let Some(&at) = pos.get(r.as_str()) else { continue };
            for id in &order[..at] {
                if !past.contains(id.as_str()) && entries[id].obj.author_public_key == *who && !voided.contains(id) {
                    more.insert(id.clone());
                }
            }
        }
        if more.is_empty() {
            return Ok(st);
        }
        voided.extend(more);
    }
}

/// The entries not held, each after every entry it follows; among those ready, the earliest
/// `(created_at, object_id)` first (Kahn's algorithm). The website's twin orders the same way.
fn causal_order(entries: &BTreeMap<String, Verified>, held: &BTreeSet<String>) -> Vec<String> {
    let mut left: BTreeMap<&str, usize> = BTreeMap::new();
    let mut followers: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut ready: BTreeSet<(u64, &str)> = BTreeSet::new();
    for (id, e) in entries {
        if held.contains(id) {
            continue;
        }
        // Only what is here counts (a held fold holds the rest; an invitation's places by it).
        let prev: Vec<&String> = e.prev.as_deref().unwrap_or(&[]).iter().filter(|p| entries.contains_key(*p)).collect();
        left.insert(id.as_str(), prev.len());
        for p in &prev {
            followers.entry(p.as_str()).or_default().push(id.as_str());
        }
        if prev.is_empty() {
            ready.insert((e.at, id.as_str()));
        }
    }
    let mut order = Vec::with_capacity(left.len());
    while let Some((_, id)) = ready.pop_first() {
        order.push(id.to_string());
        for f in followers.get(id).map(Vec::as_slice).unwrap_or(&[]) {
            if let Some(n) = left.get_mut(f) {
                *n -= 1;
                if *n == 0 {
                    ready.insert((entries[*f].at, f));
                }
            }
        }
    }
    order
}

/// Every entry `from` follows, directly or through others: what its signer had seen.
fn causal_past<'a>(entries: &'a BTreeMap<String, Verified>, from: &str) -> BTreeSet<&'a str> {
    let mut past = BTreeSet::new();
    let mut stack: Vec<&str> = entries.get(from).and_then(|e| e.prev.as_deref()).map(|p| p.iter().map(String::as_str).collect()).unwrap_or_default();
    while let Some(id) = stack.pop() {
        let Some((k, e)) = entries.get_key_value(id) else { continue };
        if past.insert(k.as_str()) {
            if let Some(p) = &e.prev {
                stack.extend(p.iter().map(String::as_str));
            }
        }
    }
    past
}

/// One pass of the fold over `order` with `voided` refused: the state, and each checkpoint applied
/// (the entry, and the key of the person it took a role from).
fn run(
    org_id: &str,
    fobj: &Object,
    f: &Founding,
    entries: &BTreeMap<String, Verified>,
    order: &[String],
    voided: &BTreeSet<String>,
    (held, waiting, dropped): (usize, usize, usize),
) -> (OrgState, Vec<(String, Vec<u8>)>) {
    let founded_at = fobj.created_at.unwrap_or(0);
    let founder = fobj.author_public_key.clone();
    let mut st = OrgState {
        org_id: org_id.to_string(),
        founded_at,
        founder: founder.clone(),
        name: f.name.clone(),
        about: f.about.clone(),
        directory: f.directory,
        roles: f.roles.clone(),
        members: BTreeMap::new(),
        invites: BTreeMap::new(),
        transfers: BTreeMap::new(),
        events: BTreeMap::new(),
        announcements: BTreeMap::new(),
        log: Vec::new(),
        heads: Vec::new(),
        held,
        waiting,
        dropped,
    };
    st.members.insert(
        did_for_pubkey(&founder),
        Member { key: founder.clone(), did: did_for_pubkey(&founder), role: OWNER.into(), name: None, listing: Listing::Members, joined_at: founded_at, standing: BTreeSet::new() },
    );
    st.log.push(LogLine { entry_id: org_id.to_string(), at: founded_at, actor: founder, act: None, subject: None, refused: None });
    // When each removed or departed member last left: an invitation made before then is void.
    let mut left_at: BTreeMap<String, u64> = BTreeMap::new();
    // Each custom role's defining entries (with their support), for a holder's standing.
    let mut role_support: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut checkpoints: Vec<(String, Vec<u8>)> = Vec::new();

    for id in order {
        let e = &entries[id];
        let at = e.at;
        let actor = e.obj.author_public_key.clone();
        let act = parse_act(e.obj);
        let subject = match &act {
            Some(Act::Invite { who, .. } | Act::Remove { who } | Act::Assign { who, .. } | Act::Transfer { who, .. }) => Some(who.clone()),
            Some(Act::Accept { .. } | Act::Leave | Act::Listing { .. } | Act::AcceptTransfer { .. }) => Some(actor.clone()),
            _ => None,
        };
        let refused = match &act {
            None => Some(Refusal::Malformed),
            Some(_) if e.prev.is_none() => Some(Refusal::Malformed),
            Some(_) if at < founded_at => Some(Refusal::BeforeFounding),
            Some(_) if voided.contains(id) => Some(Refusal::Voided),
            Some(a) => apply(&mut st, &mut left_at, &mut role_support, &mut checkpoints, id, at, &actor, a).err(),
        };
        st.log.push(LogLine { entry_id: id.clone(), at, actor, act, subject, refused });
    }
    // The heads: applied entries no applied entry follows, the latest PREV_MAX of them.
    let applied: Vec<&str> = st.log.iter().skip(1).filter(|l| l.refused.is_none()).map(|l| l.entry_id.as_str()).collect();
    let followed: BTreeSet<&str> = applied.iter().filter_map(|id| entries[*id].prev.as_ref()).flatten().map(String::as_str).collect();
    let mut heads: Vec<(u64, &str)> = applied.iter().filter(|id| !followed.contains(*id)).map(|id| (entries[*id].at, *id)).collect();
    heads.sort_unstable();
    let skip = heads.len().saturating_sub(PREV_MAX);
    let mut heads: Vec<String> = heads[skip..].iter().map(|(_, id)| id.to_string()).collect();
    heads.sort();
    st.heads = heads;
    (st, checkpoints)
}

/// The actor's standing plus their own membership-making entries: what an entry they sign leans on.
fn support_of(st: &OrgState, actor: &[u8]) -> BTreeSet<String> {
    st.member(actor).map(|m| m.standing.clone()).unwrap_or_default()
}

fn apply(
    st: &mut OrgState,
    left_at: &mut BTreeMap<String, u64>,
    role_support: &mut BTreeMap<String, BTreeSet<String>>,
    checkpoints: &mut Vec<(String, Vec<u8>)>,
    id: &str,
    at: u64,
    actor: &[u8],
    act: &Act,
) -> Result<(), Refusal> {
    let actor_did = did_for_pubkey(actor);
    let actor_rank = st.rank_of(actor);
    // Everything but an acceptance is signed by a member.
    if !matches!(act, Act::Accept { .. }) && actor_rank.is_none() {
        return Err(Refusal::NotAMember);
    }
    let need = |st: &OrgState, p: &str| if st.can(actor, p) { Ok(()) } else { Err(Refusal::LacksPermission) };
    let ar = actor_rank.unwrap_or(0);
    match act {
        Act::Invite { who, role, until } => {
            need(st, perm::INVITE)?;
            let r = st.role(role).ok_or(Refusal::NoSuchRole)?;
            if r.rank >= ar {
                return Err(Refusal::RankTooLow);
            }
            if st.member(who).is_some() {
                return Err(Refusal::AlreadyMember);
            }
            let support = support_of(st, actor);
            st.invites.insert(
                id.to_string(),
                Invite { id: id.to_string(), who: who.clone(), who_did: did_for_pubkey(who), role: role.clone(), until: *until, by: actor.to_vec(), at, support, used: false, withdrawn: false },
            );
        }
        Act::Withdraw { invite } => {
            // The field names the entry withdrawn: an invitation, or (rung 2) a handover.
            if let Some(t) = st.transfers.get(invite) {
                if t.by != actor {
                    return Err(Refusal::OwnerOnly);
                }
                if t.used {
                    return Err(Refusal::HandoverClosed);
                }
                st.transfers.get_mut(invite).expect("checked").withdrawn = true;
                return Ok(());
            }
            let inv = st.invites.get(invite).ok_or(Refusal::NoSuchInvite)?;
            if inv.by != actor {
                need(st, perm::INVITE)?;
            }
            if inv.used {
                return Err(Refusal::InviteUsed);
            }
            st.invites.get_mut(invite).expect("checked").withdrawn = true;
        }
        Act::Accept { invite } => {
            let inv = st.invites.get(invite).ok_or(Refusal::NoSuchInvite)?.clone();
            if inv.who != actor {
                return Err(Refusal::NotTheInvitee);
            }
            if inv.used {
                return Err(Refusal::InviteUsed);
            }
            if inv.withdrawn {
                return Err(Refusal::InviteWithdrawn);
            }
            if at > inv.until {
                return Err(Refusal::InviteExpired);
            }
            if st.member(actor).is_some() {
                return Err(Refusal::AlreadyMember);
            }
            if left_at.get(&actor_did).is_some_and(|&t| t >= inv.at) {
                return Err(Refusal::RemovedSince);
            }
            // The inviter must still be able to invite to that role when it is accepted.
            let role = if st.role(&inv.role).is_some() { inv.role.clone() } else { MEMBER.to_string() };
            let role_rank = st.role(&role).map(|r| r.rank).unwrap_or(0);
            match st.rank_of(&inv.by) {
                Some(r) if st.can(&inv.by, perm::INVITE) && role_rank < r => {}
                _ => return Err(Refusal::InviterCannot),
            }
            let mut standing = inv.support.clone();
            standing.insert(inv.id.clone());
            standing.insert(id.to_string());
            if let Some(s) = role_support.get(&role) {
                standing.extend(s.iter().cloned());
            }
            st.invites.get_mut(invite).expect("checked").used = true;
            st.members.insert(actor_did.clone(), Member { key: actor.to_vec(), did: actor_did, role, name: None, listing: Listing::Members, joined_at: at, standing });
        }
        Act::Remove { who } => {
            need(st, perm::REMOVE)?;
            let target = st.member(who).ok_or(Refusal::NotAMember)?;
            if target.role == OWNER {
                return Err(Refusal::OwnerStays);
            }
            if st.rank_of(who).unwrap_or(0) >= ar {
                return Err(Refusal::RankTooLow);
            }
            let did = target.did.clone();
            st.members.remove(&did);
            left_at.insert(did, at);
            checkpoints.push((id.to_string(), who.clone()));
        }
        Act::Leave => {
            let m = st.member(actor).ok_or(Refusal::NotAMember)?;
            if m.role == OWNER {
                return Err(Refusal::OwnerStays);
            }
            st.members.remove(&actor_did);
            left_at.insert(actor_did, at);
        }
        Act::Assign { who, role } => {
            need(st, perm::ASSIGN)?;
            let target = st.member(who).ok_or(Refusal::NotAMember)?.clone();
            let r = st.role(role).ok_or(Refusal::NoSuchRole)?;
            if target.role == OWNER {
                return Err(Refusal::OwnerStays);
            }
            let (new_rank, old_rank) = (r.rank, st.rank_of(who).unwrap_or(0));
            if new_rank >= ar || old_rank >= ar {
                return Err(Refusal::RankTooLow);
            }
            if new_rank < old_rank {
                // A demotion is a checkpoint: what they signed that the demoter had not seen is void.
                checkpoints.push((id.to_string(), who.clone()));
            }
            let mut standing = target.standing.clone();
            standing.extend(support_of(st, actor));
            standing.insert(id.to_string());
            if let Some(s) = role_support.get(role) {
                standing.extend(s.iter().cloned());
            }
            let m = st.members.get_mut(&target.did).expect("checked");
            m.role = role.clone();
            m.standing = standing;
        }
        Act::RoleSet { role } => {
            need(st, perm::DEFINE)?;
            if role.is_built_in() {
                return Err(Refusal::BuiltInRole);
            }
            if role.rank >= ar {
                return Err(Refusal::RankTooLow);
            }
            if let Some(old) = st.role(&role.id) {
                if old.rank >= ar {
                    return Err(Refusal::RankTooLow);
                }
            } else if st.roles.len() >= ROLES_MAX {
                return Err(Refusal::Malformed);
            }
            if role.perms.iter().any(|p| !st.can(actor, p)) {
                return Err(Refusal::LacksPermission);
            }
            let mut support = support_of(st, actor);
            support.insert(id.to_string());
            role_support.entry(role.id.clone()).or_default().extend(support);
            match st.roles.iter_mut().find(|r| r.id == role.id) {
                Some(r) => *r = role.clone(),
                None => st.roles.push(role.clone()),
            }
        }
        Act::RoleDrop { role } => {
            need(st, perm::DEFINE)?;
            if is_built_in(role) {
                return Err(Refusal::BuiltInRole);
            }
            let r = st.role(role).ok_or(Refusal::NoSuchRole)?;
            if r.rank >= ar {
                return Err(Refusal::RankTooLow);
            }
            st.roles.retain(|r| &r.id != role);
            role_support.remove(role);
            for m in st.members.values_mut() {
                if &m.role == role {
                    m.role = MEMBER.into();
                }
            }
        }
        Act::Listing { name, level } => {
            let m = st.members.get_mut(&actor_did).ok_or(Refusal::NotAMember)?;
            m.name = if name.trim().is_empty() { None } else { Some(name.trim().to_string()) };
            m.listing = *level;
        }
        Act::Settings { name, about, directory } => {
            need(st, perm::SETTINGS)?;
            if let Some(n) = name {
                st.name = n.trim().to_string();
            }
            if let Some(a) = about {
                st.about = a.clone();
            }
            if let Some(d) = directory {
                st.directory = *d;
            }
        }
        Act::Transfer { who, until } => {
            if st.member(actor).map(|m| m.role.as_str()) != Some(OWNER) {
                return Err(Refusal::OwnerOnly);
            }
            if who.as_slice() == actor {
                return Err(Refusal::Malformed);
            }
            if st.member(who).is_none() {
                return Err(Refusal::NotAMember);
            }
            let support = support_of(st, actor);
            // A newer handover replaces any still open.
            for t in st.transfers.values_mut().filter(|t| !t.used) {
                t.withdrawn = true;
            }
            st.transfers.insert(id.to_string(), Transfer { id: id.to_string(), who: who.clone(), until: *until, by: actor.to_vec(), at, support, used: false, withdrawn: false });
        }
        Act::AcceptTransfer { transfer } => {
            let t = st.transfers.get(transfer).ok_or(Refusal::NoSuchHandover)?.clone();
            if t.who != actor {
                return Err(Refusal::NotTheRecipient);
            }
            if t.used || t.withdrawn || at > t.until {
                return Err(Refusal::HandoverClosed);
            }
            // The owner role moves only from the owner: both signatures, the offer and this, stand.
            let giver = match st.member(&t.by) {
                Some(m) if m.role == OWNER => m.clone(),
                _ => return Err(Refusal::OwnerOnly),
            };
            let heir = st.member(actor).ok_or(Refusal::NotAMember)?.clone();
            let both = [t.id.clone(), id.to_string()];
            let m = st.members.get_mut(&heir.did).expect("checked");
            m.role = OWNER.into();
            m.standing.extend(t.support.iter().cloned());
            m.standing.extend(both.iter().cloned());
            let g = st.members.get_mut(&giver.did).expect("checked");
            g.role = ADMIN.into();
            g.standing.extend(both.iter().cloned());
            st.transfers.get_mut(transfer).expect("checked").used = true;
            // The handover is a checkpoint for the giver, as a demotion is.
            checkpoints.push((id.to_string(), t.by.clone()));
        }
        Act::Event { event } => {
            need(st, perm::CALENDAR)?;
            if event_limit_problem(event).is_some() {
                return Err(Refusal::OverLimit);
            }
            // The first applied entry with an id adds the event; each later one replaces every field.
            let first_at = st.events.get(&event.id).map_or(at, |r| r.first_at);
            st.events.insert(event.id.clone(), EventRecord { event: event.clone(), by: actor.to_vec(), at, entry: id.to_string(), first_at });
        }
        Act::Announce { id: item, text, withdrawn } => {
            need(st, perm::ANNOUNCE)?;
            if announce_problem(item, text).is_some() {
                return Err(Refusal::OverLimit);
            }
            let first_at = st.announcements.get(item).map_or(at, |a| a.first_at);
            st.announcements.insert(item.clone(), Announcement { id: item.clone(), text: text.clone(), withdrawn: *withdrawn, by: actor.to_vec(), at, entry: id.to_string(), first_at });
        }
    }
    Ok(())
}

// ── What a reader may see ──

/// Why a reader may not read something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadRefusal {
    /// The reader is not a member and the directory is not public (or it is the audit log).
    NotAMember,
    /// The directory is for organisers and the reader is not one.
    OrganisersOnly,
}

/// One person as a reader is shown them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shown {
    /// Named: their id, the name they gave (if any) and their role id.
    Named { did: String, name: Option<String>, role: Option<String> },
    /// A member who keeps their listing to organisers, to a reader who is not one.
    Private,
}

/// The directory as one reader may see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryView {
    /// The members the reader may see named, in id order.
    pub named: Vec<Shown>,
    /// How many members keep their listing to organisers (counted, not named, for this reader).
    pub private: usize,
}

impl OrgState {
    /// Whether `viewer` sees `m` named.
    fn names(&self, viewer: &[u8], m: &Member) -> bool {
        m.listing == Listing::Members || m.key == viewer || self.can(viewer, perm::SEE_ALL)
    }

    fn shown(&self, viewer: &[u8], key: &[u8]) -> Shown {
        match self.member(key) {
            Some(m) if !self.names(viewer, m) => Shown::Private,
            Some(m) => Shown::Named { did: m.did.clone(), name: m.name.clone(), role: Some(m.role.clone()) },
            None => Shown::Named { did: did_for_pubkey(key), name: None, role: None },
        }
    }

    /// The member directory as `viewer` may read it. A non-member reads a private organisation's
    /// directory never; an `organisers` directory only those with `directory.see_all` read.
    pub fn directory_for(&self, viewer: &[u8]) -> Result<DirectoryView, ReadRefusal> {
        let member = self.member(viewer).is_some();
        match self.directory {
            Directory::Public => {}
            Directory::Members if !member => return Err(ReadRefusal::NotAMember),
            Directory::Organisers if !member => return Err(ReadRefusal::NotAMember),
            Directory::Organisers if !self.can(viewer, perm::SEE_ALL) => return Err(ReadRefusal::OrganisersOnly),
            _ => {}
        }
        let mut view = DirectoryView { named: Vec::new(), private: 0 };
        for m in self.members.values() {
            if self.names(viewer, m) {
                view.named.push(Shown::Named { did: m.did.clone(), name: m.name.clone(), role: Some(m.role.clone()) });
            } else {
                view.private += 1;
            }
        }
        Ok(view)
    }

    /// The audit log as `viewer` may read it: members only, newest first, every line's actor and
    /// subject named unless they keep their listing to organisers and the reader is not one.
    pub fn audit_log_for(&self, viewer: &[u8]) -> Result<Vec<(LogLine, Shown, Option<Shown>)>, ReadRefusal> {
        if self.member(viewer).is_none() {
            return Err(ReadRefusal::NotAMember);
        }
        Ok(self
            .log
            .iter()
            .rev()
            .map(|l| {
                let actor = self.shown(viewer, &l.actor);
                let subject = l.subject.as_ref().map(|s| self.shown(viewer, s));
                (l.clone(), actor, subject)
            })
            .collect())
    }

    /// What an invitation carries: the founding, the invite, and the entries that gave the inviter
    /// their standing, never the rest of the log (a private organisation's member list stays with
    /// its members until the invitee joins).
    pub fn invite_bundle(&self, objects: &[Object], invite_id: &str) -> Option<String> {
        let inv = self.invites.get(invite_id)?;
        let mut want: BTreeSet<String> = inv.support.clone();
        want.insert(invite_id.to_string());
        want.insert(self.org_id.clone());
        let picked: Vec<Object> = objects.iter().filter(|o| o.object_id().is_ok_and(|h| want.contains(&h.to_hex()))).cloned().collect();
        Some(bundle_text(&self.org_id, &picked))
    }
}

#[cfg(test)]
#[path = "org_tests.rs"]
mod tests;
