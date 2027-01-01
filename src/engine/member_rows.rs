//! Who is on the server, as far as this app asked (2026-12-24, relay/handlers/member_list.rs,
//! docs/design/flood-defense.md section 19). Until then the server sent every sign-in the whole list,
//! some 4 KB for each account ever made there.
//!
//! WHAT THE APP KEEPS. `chat_users` holds the people whose WHOLE KEY this app has: itself, the owner, and
//! everyone it named to the server because they are in front of the person ([`people_here`]: friends,
//! whoever they write with, a group's members, whoever wrote what the open room shows). The server answers
//! with each one's name, role and presence, and says when one of them changes. [`Members`] holds the LIST as
//! the server gives it, a page at a time while it is on the screen: a row has a name and an id, and no key.
//!
//! AN ID is what stands after `did:hum:` in the person's DID, about 22 letters. A WHOLE KEY is asked for when
//! somebody in the list is opened ([`open`]), and is only taken when it has the id it was asked for by
//! ([`on_key`]). It is their public name and nothing is sealed with it: a key to seal with comes only from
//! their own signed key card (engine/key_cards.rs).
//!
//! The server we are on and the servers in the background (engine/bg_connections.rs) keep both the same way;
//! a background one has no list on a screen.
//!
//! A person's other devices (BUG-454) have keys of their own: a device this app knows by its key is asked
//! about by that key's id, and answered under the person's name.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use humanity_protocol::did::{code_of, fingerprint_of_text};
use humanity_protocol::names::folded;
use serde_json::{json, Value};

use crate::gui::pages::chat::norm_server_url;
use crate::gui::{ChatUser, GuiState, ServerConnection};
use crate::net::roles::is_owner_role;
use crate::notifications::Candidate;

/// The most people named to one server (the relay's `WATCH_MOST`, less this app itself).
const WATCH_MOST: usize = 399;
/// The most names asked about in one question (the relay's `NAMES_MOST`).
const NAMES_MOST: usize = 60;
/// The most senders of the open room's lines that are named, the newest first.
const SENDERS_MOST: usize = 150;
/// How often the people in front of the person are looked over for new ones.
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// How long typing must rest before the server is asked to search.
const TYPING_RESTS: Duration = Duration::from_millis(250);
/// How long after it was last drawn the list counts as closed.
const CLOSED_AFTER: Duration = Duration::from_secs(20);
/// How long an answer may take before the same is asked again.
const ASK_AGAIN: Duration = Duration::from_secs(10);
/// How long a notice waits for the name of a sender this app does not know.
const NAME_WITHIN: Duration = Duration::from_secs(2);

/// The id a server's list has `key` under.
pub(crate) fn id_of(key: &str) -> String {
    code_of(&fingerprint_of_text(key))
}

/// One member of the list. `key` is their whole key when this app has it, or empty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Row {
    pub id: String,
    pub key: String,
    pub name: String,
    pub role: String,
    /// "online", "away", "busy", "dnd" or "offline".
    pub status: String,
    /// When they said "I'm live" in their public links (Unix ms).
    pub live: Option<u64>,
    /// The time of the key card the server holds for them.
    pub card: Option<u64>,
    /// A bot of the server's own.
    pub bot: bool,
}

impl Row {
    fn read(v: &Value) -> Option<Row> {
        Self::of_anybody(v).filter(|row| !row.name.is_empty())
    }

    /// [`Row::read`] for somebody who may have no name.
    fn of_anybody(v: &Value) -> Option<Row> {
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let status = match (v["online"].as_bool().unwrap_or(false), text("status")) {
            (false, _) => "offline".to_string(),
            (true, s) if s.is_empty() => "online".to_string(),
            (true, s) => s,
        };
        let row = Row { id: text("id"), key: String::new(), name: text("name"), role: text("role"), status, live: v["live"].as_u64(), card: v["card"].as_u64(), bot: v["bot"].as_bool().unwrap_or(false) };
        (!row.id.is_empty()).then_some(row)
    }

    fn of(u: &ChatUser) -> Row {
        Row { id: id_of(&u.public_key), key: u.public_key.clone(), name: u.name.clone(), role: u.role.clone(), status: u.status.clone(), bot: u.public_key.starts_with("bot_"), ..Default::default() }
    }

    fn user(&self) -> ChatUser {
        ChatUser { name: self.name.clone(), public_key: self.key.clone(), role: self.role.clone(), status: self.status.clone() }
    }

    fn here(&self) -> bool {
        self.status != "offline"
    }
}

fn rows_of(v: &Value) -> Vec<Row> {
    v.as_array().into_iter().flatten().filter_map(Row::read).collect()
}

/// What a person's whole key was asked for: what happens once it is here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum For {
    /// Their card opens.
    Card,
    /// The owner's page takes them as the one to hand the server to, or to succeed the owner.
    Successor,
    /// The confirm of "Erase their data" opens (an admin's).
    Erase,
}

/// What the list is shown for, and what the server was asked for it.
#[derive(Debug, Default)]
struct Page {
    /// The search a screen draws the list with, when it last did, and since when it has been that search.
    drawn: Option<(String, Instant, Instant)>,
    /// The end of the rows is on the screen.
    end_shown: bool,
    /// The search the server holds the list open with for this app.
    open: Option<String>,
    /// When a page was asked for that has not come.
    asked: Option<Instant>,
}

/// The names this app came across and does not know (asked from `&self`: a message being drawn).
#[derive(Debug, Default)]
struct Names {
    asked: HashSet<String>,
    to_ask: Vec<String>,
}

/// What this app knows of one server's members, beside the people in `chat_users`.
#[derive(Debug, Default)]
pub struct Members {
    /// The list as far as it has come, whoever is here first and then by name, and the search it answers;
    /// None: no page has come since the sign-in.
    rows: Vec<Row>,
    rows_for: Option<String>,
    /// There are more after them.
    more: bool,
    /// How many members the server has, and how many of them are here.
    total: usize,
    online: usize,
    page: Page,
    /// Each key this app has by its id, and its id by the key. (reuse: not a reuse, a key's id never changes.)
    keys: HashMap<String, String>,
    ids: HashMap<String, String>,
    /// Everyone the server told of, by id, and by name as a mention writes it.
    seen: HashMap<String, Row>,
    by_name: HashMap<String, String>,
    names: Mutex<Names>,
    /// Whom the server was told about on this socket; None: nobody yet.
    watched: Option<HashSet<String>>,
    looked_at: Option<Instant>,
    /// Ask about everybody again at this time (the server said this socket missed something).
    again_at: Option<Instant>,
    /// A name being written, since when it has been that, and whether it was asked about.
    writing: Option<(String, Instant, bool)>,
    /// Whose key is on its way and what for, and since when it was asked.
    wanted: Option<(String, For)>,
    pub(super) keys_asked: HashMap<String, Instant>,
    /// The keys that were asked for by their id: this app watches these people too.
    fetched: Vec<String>,
    /// When the people drawn in the shared world were last looked over (engine/whose_key.rs).
    pub(super) world_looked: Option<Instant>,
}

impl Members {
    /// The id of `key`, remembering both.
    pub(super) fn learn(&mut self, key: &str) -> String {
        if let Some(id) = self.ids.get(key) {
            return id.clone();
        }
        let id = id_of(key);
        self.ids.insert(key.to_string(), id.clone());
        self.keys.insert(id.clone(), key.to_string());
        id
    }

    /// `row` with its whole key, when this app has it.
    fn with_key(&self, row: &Row) -> Row {
        Row { key: self.keys.get(&row.id).cloned().unwrap_or_default(), ..row.clone() }
    }

    /// The whole key of `id`, when this app has it.
    pub(super) fn whole_key(&self, id: &str) -> Option<&str> {
        self.keys.get(id).map(String::as_str)
    }

    fn note(&mut self, row: &Row) {
        self.by_name.insert(spoken(&row.name), row.id.clone());
        self.seen.insert(row.id.clone(), row.clone());
    }

    /// The frame that names `people` (keys, the nearest first) to the server, and whether it says these
    /// alone; None when the server knows them.
    fn watch(&mut self, people: &[String]) -> Option<(Value, bool)> {
        let ids: Vec<String> = people.iter().take(WATCH_MOST).map(|key| self.learn(key)).collect();
        let known = self.watched.get_or_insert_with(HashSet::new);
        let new: Vec<String> = ids.iter().filter(|id| !known.contains(*id)).cloned().collect();
        if new.is_empty() {
            return None;
        }
        if known.is_empty() || known.len() + new.len() > WATCH_MOST {
            *known = ids.iter().cloned().collect();
            return Some((json!({ "type": "members_watch", "ids": ids }), true));
        }
        known.extend(new.iter().cloned());
        Some((json!({ "type": "members_watch", "ids": new, "more": true }), false))
    }

    /// The frame that opens the list, asks for its next page, searches it or closes it, when it is time to.
    fn list(&mut self, now: Instant) -> Option<Value> {
        let shown = self.page.drawn.clone().filter(|(_, at, _)| now.duration_since(*at) < CLOSED_AFTER);
        let Some((search, _, since)) = shown else {
            return self.page.open.take().map(|_| json!({ "type": "members_list", "open": false }));
        };
        let from = if self.page.open.as_ref() != Some(&search) {
            if self.page.open.is_some() && now.duration_since(since) < TYPING_RESTS {
                return None;
            }
            0
        } else if let Some(at) = self.page.asked {
            if now.duration_since(at) < ASK_AGAIN {
                return None;
            }
            // No answer came: the same again.
            if self.rows_for.as_ref() == Some(&search) { self.rows.len() } else { 0 }
        } else if self.more && self.page.end_shown {
            self.rows.len()
        } else {
            return None;
        };
        self.page.open = Some(search.clone());
        self.page.asked = Some(now);
        Some(json!({ "type": "members_list", "open": true, "search": search, "from": from }))
    }

    /// The frame that asks who goes by the names this app came across, and whom a name being written could be.
    fn ask_names(&mut self, now: Instant) -> Option<Value> {
        let names = self.names.get_mut().unwrap_or_else(|e| e.into_inner());
        let some = names.to_ask.len().min(NAMES_MOST);
        let wanted: Vec<String> = names.to_ask.drain(..some).collect();
        let start = match self.writing.as_mut() {
            Some((start, since, asked)) if !*asked && now.duration_since(*since) >= TYPING_RESTS => {
                *asked = true;
                start.clone()
            }
            _ => String::new(),
        };
        (!wanted.is_empty() || !start.is_empty()).then(|| json!({ "type": "members_named", "names": wanted, "start": start }))
    }

    fn counts(&mut self, v: &Value) {
        if let (Some(total), Some(online)) = (v["total"].as_u64(), v["online"].as_u64()) {
            (self.total, self.online) = (total as usize, online as usize);
        }
    }

    /// Each of `rows` in its place in the list, or out of it when it belongs after its end.
    fn place(&mut self, rows: &[Row]) {
        let Some(search) = self.rows_for.as_deref().map(folded) else { return };
        for row in rows {
            // One row a name: a second device of theirs is the same member, under the list's own id.
            let name = folded(&row.name);
            let same = self.rows.iter().find(|r| folded(&r.name) == name).map(|r| r.id.clone());
            let row = Row { id: same.unwrap_or_else(|| row.id.clone()), ..row.clone() };
            self.rows.retain(|r| r.id != row.id && folded(&r.name) != name);
            if !search.is_empty() && !name.contains(&search) {
                continue;
            }
            let order = |r: &Row| (!r.here(), r.name.to_lowercase());
            let at = self.rows.partition_point(|r| order(r) < order(&row));
            if at < self.rows.len() || !self.more {
                self.rows.insert(at, row);
            }
        }
    }
}

/// `members` from a server: what it says of the people this app named, and of the list. Whoever's key this
/// app has takes their place in `users`; each of them is returned, for what else waits on knowing them.
fn take(members: &mut Members, users: &mut Vec<ChatUser>, v: &Value) -> Vec<Row> {
    members.counts(v);
    let rows = rows_of(&v["rows"]);
    rows.iter().for_each(|row| members.note(row));
    members.place(&rows);
    for id in v["gone"].as_array().into_iter().flatten().filter_map(|id| id.as_str()) {
        members.rows.retain(|r| r.id != id);
        members.seen.remove(id);
        members.by_name.retain(|_, of| of.as_str() != id);
        if let Some(key) = members.keys.get(id) {
            users.retain(|u| &u.public_key != key);
        }
    }
    let known: Vec<Row> = rows.iter().map(|row| members.with_key(row)).filter(|row| !row.key.is_empty()).collect();
    known.iter().for_each(|row| put(users, row.user()));
    known
}

/// `user` in place of the row of that key, or beside the others.
fn put(users: &mut Vec<ChatUser>, user: ChatUser) {
    match users.iter_mut().find(|u| u.public_key == user.public_key) {
        Some(old) => *old = user,
        None => users.push(user),
    }
}

/// The server watches other people for this app from now on: what it knows of the rest gets old, so it is let
/// go. Itself and the owner stay.
fn keep_watched(members: &Members, users: &mut Vec<ChatUser>, me: &str) {
    let watched = |key: &str| members.ids.get(key).is_some_and(|id| members.watched.as_ref().is_some_and(|w| w.contains(id)));
    users.retain(|u| u.public_key == me || is_owner_role(&u.role) || watched(&u.public_key));
}

// ── What comes in ──

/// The server took our sign-in (`peer_list`): nothing is known of its members yet but ourselves and the owner.
pub(crate) fn signed_in(gs: &mut GuiState, v: &Value) {
    let mut members = Members::default();
    members.counts(v);
    for u in &gs.chat.chat_users {
        members.learn(&u.public_key);
        members.note(&Row::of(u));
    }
    gs.chat.members = members;
    crate::engine::owner::on_users(gs);
}

/// `members` from the server we are on.
pub(crate) fn on_members(gs: &mut GuiState, v: &Value) {
    let known = take(&mut gs.chat.members, &mut gs.chat.chat_users, v);
    for row in &known {
        match row.live {
            Some(at) => gs.chat.chat_live.insert(row.key.clone(), at),
            None => gs.chat.chat_live.remove(&row.key),
        };
        crate::engine::key_cards::note_listed(gs, &row.key, row.card);
        gs.chat.chat_dms.iter_mut().filter(|d| d.user_key == row.key).for_each(|d| d.user_name = row.name.clone());
    }
    // Every device knows the server's owner by their key (engine/owner.rs); the server tells everybody when
    // that is somebody else now.
    let owners: Vec<String> = rows_of(&v["rows"]).into_iter().filter(|r| is_owner_role(&r.role)).map(|r| r.id).collect();
    owners.iter().for_each(|id| ask_key(gs, id));
    after(gs);
}

/// `members` from server `ci` in the background.
pub(crate) fn on_members_of(gs: &mut GuiState, ci: usize, v: &Value) {
    let conn = &mut gs.chat.connections[ci];
    let known = take(&mut conn.members, &mut conn.users, v);
    for row in &known {
        conn.dms.iter_mut().filter(|d| d.user_key == row.key).for_each(|d| d.user_name = row.name.clone());
    }
    known.iter().for_each(|row| crate::engine::key_cards::note_listed(gs, &row.key, row.card));
}

/// `members_page` from the server we are on: a page of the list, unless another search was asked for since.
pub(crate) fn on_page(gs: &mut GuiState, v: &Value) {
    let members = &mut gs.chat.members;
    members.counts(v);
    if members.page.open.as_deref() != v["search"].as_str() {
        return;
    }
    (members.page.asked, members.page.end_shown) = (None, false);
    if v["from"].as_u64() == Some(0) {
        members.rows.clear();
    }
    members.rows_for = members.page.open.clone();
    members.more = v["more"].as_bool().unwrap_or(false);
    for row in rows_of(&v["rows"]) {
        members.note(&row);
        if !members.rows.iter().any(|r| r.id == row.id) {
            members.rows.push(row);
        }
    }
}

/// `members_named` from the server we are on.
pub(crate) fn on_named(gs: &mut GuiState, v: &Value) {
    rows_of(&v["rows"]).iter().for_each(|row| gs.chat.members.note(row));
}

/// `member_key` from the server we are on: taken only when it is the key of the id it was asked for by, and
/// then what waited for it is done. A server that hands out another person's key is not believed.
pub(crate) fn on_key(gs: &mut GuiState, v: &Value) {
    let (id, key) = (v["id"].as_str().unwrap_or_default(), v["public_key"].as_str().unwrap_or_default());
    let members = &mut gs.chat.members;
    let asked = members.keys_asked.remove(id).is_some();
    let wanted = members.wanted.take_if(|w| w.0 == id);
    if !asked || key.is_empty() {
        return;
    }
    if id_of(key) != id {
        log::warn!("members: the server gave a key that is not the one asked for; not taken");
        return;
    }
    members.learn(key);
    members.fetched.push(key.to_string());
    // Their row as the server told it, so whatever opens on them knows their name and role at once.
    let row = members.seen.get(id).map(|row| members.with_key(row)).unwrap_or_else(|| Row { id: id.into(), key: key.into(), ..Default::default() });
    if !row.name.is_empty() {
        put(&mut gs.chat.chat_users, row.user());
    }
    if let Some((_, what)) = wanted {
        open(gs, &row, what);
    }
    crate::engine::owner::on_users(gs); // a check that waited to know the owner
}

/// The server said this socket missed some of what it sent (`resync`): one of them may have been a change,
/// so everything is asked again in ten to twenty seconds. Not at once: what makes one socket miss something
/// usually makes them all, and the answers would do it again (2026-12-23, the load test's 400 people).
pub(crate) fn on_resync(gs: &mut GuiState) {
    let spread = u64::from(fingerprint_of_text(&gs.profile.profile_public_key)[0]);
    gs.chat.members.again_at.get_or_insert(Instant::now() + Duration::from_millis(10_000 + 40 * spread));
}

/// What waits on knowing who is here: the friends mirror (follows removal, 2026-08-24: the local
/// store holds the sets, `chat_users` supplies the rows), passes owed and withdrawals unconfirmed,
/// and a check that waited to know the owner.
fn after(gs: &mut GuiState) {
    crate::engine::dm::refresh_social_mirrors(gs);
    crate::engine::dm::sweep_friend_passes(gs);
    crate::engine::owner::on_users(gs);
}

// ── What the screens ask ──

/// What the server is asked to search for: nothing longer than a name, and of a whole key its start.
fn asked_as(search: &str) -> String {
    let search = search.trim();
    let key = search.len() > 64 && search.bytes().all(|b| b.is_ascii_hexdigit());
    search.chars().take(if key { 16 } else { 64 }).collect()
}

/// A screen shows the list now, with this search. While it says so each frame, the server keeps it true.
pub(crate) fn shows(gs: &mut GuiState, search: &str) {
    let (search, now) = (asked_as(search), Instant::now());
    let since = gs.chat.members.page.drawn.as_ref().filter(|(was, ..)| *was == search).map_or(now, |(_, _, since)| *since);
    gs.chat.members.page.drawn = Some((search, now, since));
}

/// The end of the list is on the screen: the next page is wanted.
pub(crate) fn end_shown(gs: &mut GuiState) {
    gs.chat.members.page.end_shown = true;
}

/// The list for `search`, whoever is here first and then by name. Until the server's answer is here: what this
/// app already has of it, or the people it knows.
pub(crate) fn listed(gs: &GuiState, search: &str) -> Vec<Row> {
    let members = &gs.chat.members;
    let search = asked_as(search);
    let mut rows: Vec<Row> = if members.rows_for.is_some() {
        members.rows.iter().map(|row| members.with_key(row)).collect()
    } else {
        gs.chat.chat_users.iter().map(Row::of).collect()
    };
    if members.rows_for.is_none() {
        rows.sort_by_cached_key(|r| (!r.here(), r.name.to_lowercase()));
    }
    if members.rows_for.as_ref() != Some(&search) && !search.is_empty() {
        let (wanted, start) = (folded(&search), search.to_lowercase());
        let hex = start.len() >= 8 && start.bytes().all(|b| b.is_ascii_hexdigit());
        rows.retain(|r| folded(&r.name).contains(&wanted) || r.id == search || (hex && r.key.starts_with(&start)));
    }
    rows
}

/// Everybody with powers here, as the server's `members.powers` last said (src/relay/admin/members.rs): the owner
/// first, then admins, then moderators, somebody no list shows by name among them. None until it has answered.
pub(crate) fn with_powers(gs: &GuiState) -> Option<Vec<Row>> {
    let said = gs.servers.admin_console.answers.get("members.powers")?;
    Some(said["people"].as_array().into_iter().flatten().filter_map(Row::of_anybody).map(|row| gs.chat.members.with_key(&row)).collect())
}

/// Whether the server was asked for the list with this search and has not answered.
pub(crate) fn waiting(gs: &GuiState, search: &str) -> bool {
    gs.chat.ws_identified && gs.chat.members.rows_for.as_ref() != Some(&asked_as(search))
}

/// Whether the server has more of the list than is here.
pub(crate) fn more(gs: &GuiState) -> bool {
    gs.chat.members.rows_for.is_some() && gs.chat.members.more
}

/// How many members the server has, and how many of them are here.
pub(crate) fn counts(gs: &GuiState) -> (usize, usize) {
    match gs.chat.members.total {
        0 => (gs.chat.chat_users.len(), gs.chat.chat_users.iter().filter(|u| u.status != "offline").count()),
        total => (total, gs.chat.members.online),
    }
}

/// A name as a mention writes it, folded: a bot's spaces are dashes.
fn spoken(name: &str) -> String {
    folded(&name.replace(' ', "-"))
}

/// The people this app knows, by [`spoken`] name: for whoever looks up many names at once.
pub(crate) fn by_name(gs: &GuiState) -> HashMap<String, Row> {
    let row = |u: &ChatUser| Row { key: u.public_key.clone(), name: u.name.clone(), role: u.role.clone(), status: u.status.clone(), ..Default::default() };
    gs.chat.chat_users.iter().map(|u| (spoken(&u.name), row(u))).collect()
}

/// Whoever goes by `name` (as a mention has it, folded) of all the server's members. With `ask`, somebody the
/// server has not told of is asked about, so the answer may be another one in a moment. Only for what the
/// server has seen, a room's line: a name in a private message, a group or a note stays on this device.
pub(crate) fn called(gs: &GuiState, known: &HashMap<String, Row>, name: &str, ask: bool) -> Option<Row> {
    let members = &gs.chat.members;
    if let Some(row) = known.get(name) {
        return Some(row.clone());
    }
    if let Some(row) = members.by_name.get(name).and_then(|id| members.seen.get(id)) {
        return Some(members.with_key(row));
    }
    let mut names = members.names.lock().unwrap_or_else(|e| e.into_inner());
    if ask && gs.chat.ws_identified && names.asked.len() < 5_000 && names.asked.insert(name.to_string()) {
        names.to_ask.push(name.to_string());
    }
    None
}

/// The names a mention being written (`typed`) could be, eight at the most: of the people this app knows at
/// once, and in a room of everybody as soon as the server answers. What is written in private is not asked about.
pub(crate) fn could_be(gs: &mut GuiState, typed: &str) -> Vec<String> {
    let start = folded(typed);
    let private = crate::gui::pages::chat::is_private_channel(&gs.chat.chat_active_channel);
    let members = &mut gs.chat.members;
    if members.writing.as_ref().is_none_or(|(was, ..)| *was != start) {
        members.writing = Some((start.clone(), Instant::now(), private || start.is_empty()));
    }
    let mut names: Vec<String> = gs.chat.chat_users.iter().map(|u| u.name.replace(' ', "-")).filter(|n| folded(n).starts_with(&start)).collect();
    let mut others: Vec<String> = members.by_name.iter().filter(|(name, _)| name.starts_with(&start)).filter_map(|(_, id)| members.seen.get(id)).map(|r| r.name.replace(' ', "-")).collect();
    others.sort();
    others.retain(|n| !names.contains(n));
    names.extend(others);
    names.truncate(8);
    names
}

/// Do `what` with the member `row`: at once with their whole key, else when the server has said it.
pub(crate) fn open(gs: &mut GuiState, row: &Row, what: For) {
    if row.key.is_empty() {
        gs.chat.members.wanted = Some((row.id.clone(), what));
        ask_key(gs, &row.id);
        return;
    }
    match what {
        For::Card => crate::gui::pages::chat::open_profile(gs, &row.key, &row.name),
        For::Successor => crate::engine::owner::pick(gs, &row.key, &row.name),
        For::Erase => gs.identity.admin_erase.confirm = Some(crate::net::admin_erase::EraseConfirm { target: row.key.clone(), name: row.name.clone(), typed: String::new() }),
    }
}

/// Ask for the whole key of `id`, unless this app has it or asked a moment ago.
pub(crate) fn ask_key(gs: &mut GuiState, id: &str) {
    let now = Instant::now();
    let members = &mut gs.chat.members;
    if id.is_empty() || members.keys.contains_key(id) || members.keys_asked.get(id).is_some_and(|at| now.duration_since(*at) < ASK_AGAIN) {
        return;
    }
    members.keys_asked.insert(id.to_string(), now);
    send(gs, &json!({ "type": "member_key", "id": id }));
}

// ── A notice says who, not the start of a key ──

/// A notice that waits for its sender's name.
#[derive(Debug)]
pub struct Unnamed {
    since: Instant,
    key: String,
    notice: Candidate,
}

/// The name `key` has on `server`, None while this app knows none.
fn name_on(gs: &GuiState, server: &str, key: &str) -> Option<String> {
    let start: String = key.chars().take(8).collect();
    let conn = gs.chat.connections.iter().find(|c| norm_server_url(&c.url) == server);
    let there = conn.and_then(|c| {
        let user = c.users.iter().find(|u| u.public_key == key).map(|u| &u.name);
        user.or_else(|| c.dms.iter().find(|d| d.user_key == key).map(|d| &d.user_name)).filter(|n| !n.is_empty() && *n != "Anonymous" && **n != start).cloned()
    });
    there.or_else(|| Some(crate::engine::dm::dm_display_name(gs, key)).filter(|n| *n != start))
}

/// Whether `server` can be asked about its members now.
fn can_ask(gs: &GuiState, server: &str) -> bool {
    let active = norm_server_url(&gs.servers.server_url) == server;
    if active { gs.chat.ws_identified } else { gs.chat.connections.iter().any(|c| c.identified && norm_server_url(&c.url) == server) }
}

/// `notice` under its sender's name; None when that name is asked for first (up to [`NAME_WITHIN`], and then
/// [`named_by_now`] has it).
pub(crate) fn when_named(gs: &mut GuiState, mut notice: Candidate) -> Option<Candidate> {
    let Some(key) = notice.conversation.strip_prefix("dm:").filter(|_| !notice.from_me).map(str::to_string) else { return Some(notice) };
    match name_on(gs, &notice.server, &key) {
        Some(name) => notice.sender = name,
        None if can_ask(gs, &notice.server) => {
            // Looked for with the next frame, on whichever server it is.
            gs.chat.members.looked_at = None;
            gs.chat.connections.iter_mut().for_each(|c| c.members.looked_at = None);
            gs.chat.unnamed_notices.push(Unnamed { since: Instant::now(), key, notice });
            return None;
        }
        None => {}
    }
    Some(notice)
}

/// The notices whose sender has a name now, or that waited long enough.
pub(crate) fn named_by_now(gs: &mut GuiState, now: Instant) -> Vec<Candidate> {
    let mut out = Vec::new();
    for mut waits in std::mem::take(&mut gs.chat.unnamed_notices) {
        match name_on(gs, &waits.notice.server, &waits.key) {
            Some(name) => {
                waits.notice.sender = name;
                out.push(waits.notice);
            }
            None if now.duration_since(waits.since) < NAME_WITHIN => gs.chat.unnamed_notices.push(waits),
            None => out.push(waits.notice),
        }
    }
    out
}

/// The senders of `server`'s notices that wait.
fn unnamed_on(unnamed: &[Unnamed], server: &str) -> Vec<String> {
    unnamed.iter().filter(|w| w.notice.server == server).map(|w| w.key.clone()).collect()
}

// ── What goes out ──

/// The people in front of the person, the nearest first: whose card is open, who sent a notice, the open
/// conversation, the owner, whoever wrote what the open room shows, whoever this app may seal to, the
/// groups, whoever was picked from the list, and whoever is blocked (the Settings page names them).
fn people_here(gs: &GuiState) -> Vec<String> {
    let chat = &gs.chat;
    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::from([gs.profile.profile_public_key.clone(), String::new()]);
    let mut add = |key: &str| {
        if !key.starts_with("bot_") && seen.insert(key.to_string()) {
            out.push(key.to_string());
        }
    };
    if chat.chat_user_modal_open {
        add(&chat.chat_user_modal_key);
    }
    unnamed_on(&chat.unnamed_notices, &norm_server_url(&gs.servers.server_url)).iter().for_each(|key| add(key));
    let room = chat.chat_active_channel.as_str();
    room.strip_prefix("dm:").into_iter().for_each(&mut add);
    chat.chat_users.iter().filter(|u| is_owner_role(&u.role)).for_each(|u| add(&u.public_key));
    if let Some(group) = room.strip_prefix("p2pgroup:").and_then(|id| chat.p2p_groups.iter().find(|g| g.group_id == id)) {
        group.members.iter().for_each(|key| add(key));
    }
    let shown = crate::gui::pages::chat::commons_room_of(room).unwrap_or(room);
    chat.chat_messages.iter().rev().filter(|m| m.channel == shown).map(|m| m.sender_key.as_str()).take(SENDERS_MOST).for_each(&mut add);
    crate::engine::key_cards::people_to_seal_to(gs).iter().for_each(|key| add(key));
    chat.p2p_groups.iter().flat_map(|g| &g.members).for_each(|key| add(key));
    chat.members.fetched.iter().rev().for_each(|key| add(key));
    out
}

/// Each frame, for the server we are on: say who is in front of the person, and ask what the screens want to
/// show.
pub(crate) fn pump(gs: &mut GuiState, now: Instant) {
    if !gs.chat.ws_identified || !gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) {
        return;
    }
    for frame in frames(gs, now) {
        send(gs, &frame);
    }
}

/// What [`pump`] says now.
fn frames(gs: &mut GuiState, now: Instant) -> Vec<Value> {
    if gs.chat.members.again_at.is_some_and(|at| now >= at) {
        let members = &mut gs.chat.members;
        (members.again_at, members.watched, members.looked_at, members.page.open) = (None, None, None, None);
    }
    let mut out = Vec::new();
    if gs.chat.members.looked_at.is_none_or(|at| now.duration_since(at) >= LOOK_EVERY) {
        gs.chat.members.looked_at = Some(now);
        let people = people_here(gs);
        if let Some((frame, alone)) = gs.chat.members.watch(&people) {
            out.push(frame);
            if alone {
                keep_watched(&gs.chat.members, &mut gs.chat.chat_users, &gs.profile.profile_public_key);
            }
        }
    }
    out.extend(gs.chat.members.list(now));
    out.extend(gs.chat.members.ask_names(now));
    out
}

/// Each frame, for the servers in the background: whoever this person writes with there, and no list.
pub(crate) fn pump_behind(gs: &mut GuiState, now: Instant) {
    let me = gs.profile.profile_public_key.as_str();
    for conn in gs.chat.connections.iter_mut().filter(|c| c.identified && c.ws.as_ref().is_some_and(|w| w.is_connected())) {
        for frame in frames_behind(conn, me, &gs.chat.unnamed_notices, now) {
            if let Some(ws) = conn.ws.as_ref() {
                ws.send(&frame.to_string());
            }
        }
    }
}

/// What [`pump_behind`] says to one of them now.
fn frames_behind(conn: &mut ServerConnection, me: &str, unnamed: &[Unnamed], now: Instant) -> Vec<Value> {
    if conn.members.looked_at.is_some_and(|at| now.duration_since(at) < LOOK_EVERY) {
        return Vec::new();
    }
    conn.members.looked_at = Some(now);
    let mut people = unnamed_on(unnamed, &norm_server_url(&conn.url));
    people.extend(conn.dms.iter().map(|d| d.user_key.clone()));
    people.extend(conn.following_keys.iter().chain(&conn.followers).cloned());
    let mut seen = HashSet::from([me.to_string(), String::new()]);
    people.retain(|key| seen.insert(key.clone()));
    let mut out = Vec::new();
    if let Some((frame, alone)) = conn.members.watch(&people) {
        out.push(frame);
        if alone {
            keep_watched(&conn.members, &mut conn.users, me);
        }
    }
    // The list this person had open here, before they went to another server.
    out.extend(conn.members.page.open.take().map(|_| json!({ "type": "members_list", "open": false })));
    out
}

/// The soonest time any of this has something to do that only time brings (`GuiState::next_connection_due`).
pub(crate) fn next_due(gs: &GuiState) -> Option<Instant> {
    let named = gs.chat.unnamed_notices.iter().map(|w| w.since + NAME_WITHIN);
    named.chain(gs.chat.members.again_at).min()
}

fn send(gs: &GuiState, frame: &Value) {
    if let Some(ws) = gs.chat.ws_client.as_ref() {
        ws.send(&frame.to_string());
    }
}

#[cfg(test)]
#[path = "member_rows_tests.rs"]
mod tests;
