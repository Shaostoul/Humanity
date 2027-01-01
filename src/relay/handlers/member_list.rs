//! Who is here: short rows, a page of them to whoever has the list open, and what changes only to
//! whoever is looking (2026-12-24, docs/design/flood-defense.md section 19).
//!
//! WHY. A sign-in was sent a row for every account ever made here, and a row was about 4 KB because it
//! held the member's whole key (3,904 letters). With 10,000 accounts that is 41 MB for one sign-in, and
//! each arrival and each leaving went to everybody with the whole key again, twice. 500 sign-ins an hour
//! would have used up a month's traffic in five days, before anybody walked a step.
//!
//! WHAT IS SENT NOW. A member's row holds their short id ([`crate::relay::flood::key_id`]) and not their
//! key, and nothing that is as usual. A socket is sent what it asks for ([`Ask`]) and then what changes in
//! that ([`View`]): the whole list's changes while its list is open, and otherwise those of the people it
//! watches (friends, whoever it writes with, whoever wrote what is on the screen). Somebody's whole key is
//! asked for by its id when it is needed; whoever is given one checks it against the id, and a key to
//! seal with still comes only from that person's own signed key card (handlers/key_cards.rs).
//!
//! A member's row is found by their NAME, as there is one row a name; a person's second device has an id
//! of its own, and a socket that watches that id is sent the same row under it.
//!
//! Presence privacy (2026-08-23): someone who hides their presence stays LISTED, so friends can find them
//! and fetch their key card, but as offline, with no status, in the list, in an answer and in every
//! change: one builder ([`member`]) makes every row. Their coming and going changes nothing in it, so
//! nobody is told.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use humanity_protocol::did::{code_of, parse_code, DID_HUM_PREFIX};
use humanity_protocol::names::folded;
use serde::{Deserialize, Serialize};

use crate::relay::flood::{key_id, KeyId};
use crate::relay::relay::{RelayMessage, RelayState};

/// How long sign-ins and sign-outs are gathered before anyone is told: a second (a tenth in the
/// tests, which wait for it). A crowd arriving is then one message a second and not one a person.
pub const GATHER_FOR: Duration = Duration::from_millis(if cfg!(test) { 100 } else { 1000 });
/// The rows of one page of the list.
pub const PAGE: usize = 100;
/// The most people one socket watches; more are left out, so an app names the nearest first.
pub const WATCH_MOST: usize = 400;
/// The most names looked up in one question (a page of messages holds fewer mentions than that).
const NAMES_MOST: usize = 60;
/// The people offered while a name is being written.
const START_MOST: usize = 8;
/// The letters of each key kept beside a member, so a list can be searched by how a key begins.
const KEY_START: usize = 16;
/// How often the whole list is read from the database again. Everything that changes a member tells of it
/// ([`tell_of`]), so this finds something only where one of them forgot to.
const READ_AGAIN: Duration = Duration::from_secs(600);

/// One member as everyone here is told of them. What is as usual is left out: a member with no role who
/// is not here is an id and a name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MemberRow {
    /// The short id of their key, about 22 letters, the ones after `did:hum:` in their DID: of the name's
    /// first key in the list, and in an answer about an id, that id.
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub role: String,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub online: bool,
    /// "away", "busy" or "dnd", while online.
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub status: String,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub status_text: String,
    /// When they said "I'm live" in their PUBLIC links (Unix ms; storage/profile.rs `live_times`), shown
    /// while `humanity_protocol::profile_links::live_shown` holds.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub live: Option<u64>,
    /// The time on the key card this server holds for them, so an app that seals to them knows when to
    /// fetch it.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub card: Option<u64>,
    /// A bot of the server's own.
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub bot: bool,
    /// How many devices the name has, from two.
    #[serde(skip_serializing_if = "is_one", default = "one")]
    pub devices: usize,
}

fn one() -> usize {
    1
}
fn is_one(devices: &usize) -> bool {
    *devices <= 1
}

/// What the row says beside the name: read for one member, or for all of them at once ([`Directory`]).
#[derive(Default)]
struct Now {
    online: bool,
    hidden: bool,
    status: Option<(String, String)>,
    live: Option<u64>,
    card: Option<u64>,
}

/// A member as the relay keeps them.
#[derive(Clone, PartialEq)]
struct Member {
    row: MemberRow,
    /// The id of each of the name's keys, the first key's first.
    ids: Vec<KeyId>,
    /// The name as a mention writes it, folded: a bot's spaces are dashes.
    spoken: String,
    /// How each key begins.
    starts: Vec<String>,
}

/// The one builder of rows.
fn member(name: &str, keys: &[String], role: String, now: Now) -> Member {
    let ids: Vec<KeyId> = keys.iter().map(|k| key_id(k)).collect();
    // A bot (a bot_ key) is always shown as online.
    let bot = keys.first().is_some_and(|k| k.starts_with("bot_"));
    let online = !now.hidden && (now.online || bot);
    let (status, status_text) = now.status.filter(|_| online).unwrap_or_default();
    let row = MemberRow {
        id: ids.first().map(code_of).unwrap_or_default(),
        name: name.to_string(),
        role,
        online,
        status: if status == "online" { String::new() } else { status },
        status_text,
        live: now.live,
        card: now.card,
        bot,
        devices: keys.len(),
    };
    let starts = keys.iter().map(|k| k.chars().take(KEY_START).collect::<String>().to_lowercase()).collect();
    Member { row, ids, spoken: folded(&name.replace(' ', "-")), starts }
}

/// Every member as everyone here was last told of them.
///
/// reuse: not a reuse. It is the record of what was SENT, which only telling changes, and it is what a
/// question is answered from: an app that asks between two tellings hears what everybody has heard, and
/// then the change like them.
#[derive(Default)]
struct Directory {
    /// By name in lowercase, so in the order of their names.
    members: BTreeMap<String, Member>,
    /// Whose name (in lowercase) an id belongs to.
    names: HashMap<KeyId, String>,
    online: usize,
}

impl Directory {
    /// `now` in place of what `name` (lowercase) was; None: nobody goes by it any more.
    fn put(&mut self, name: &str, now: Option<Member>) {
        if let Some(was) = self.members.remove(name) {
            self.online -= usize::from(was.row.online);
            for id in &was.ids {
                if self.names.get(id).is_some_and(|n| n == name) {
                    self.names.remove(id);
                }
            }
        }
        if let Some(now) = now {
            self.online += usize::from(now.row.online);
            for id in &now.ids {
                self.names.insert(*id, name.to_string());
            }
            self.members.insert(name.to_string(), now);
        }
    }

    /// The row of whoever `id` belongs to, under that id.
    fn row(&self, id: &KeyId) -> Option<MemberRow> {
        let member = self.members.get(self.names.get(id)?)?;
        Some(MemberRow { id: code_of(id), ..member.row.clone() })
    }

    /// The list from row `from` on, whoever is here first and then by name; with `search`, only those whose
    /// name holds it, whose key begins with it, or whose DID it is. And whether there are more after it.
    fn page(&self, search: &str, from: usize) -> (Vec<MemberRow>, bool) {
        let search = search.trim();
        let did = parse_code(search.strip_prefix(DID_HUM_PREFIX).unwrap_or(search));
        let search = folded(search);
        let start = search.to_lowercase();
        let by_key = (8..=KEY_START).contains(&start.len()) && start.bytes().all(|b| b.is_ascii_hexdigit());
        let wanted = |m: &&Member| search.is_empty() || m.spoken.contains(&search) || folded(&m.row.name).contains(&search) || (by_key && m.starts.iter().any(|s| s.starts_with(&start))) || did.is_some_and(|id| m.ids.contains(&id));
        let here = self.members.values().filter(|m| m.row.online);
        let away = self.members.values().filter(|m| !m.row.online);
        let mut rows: Vec<MemberRow> = here.chain(away).filter(wanted).skip(from).take(PAGE + 1).map(|m| m.row.clone()).collect();
        let more = rows.len() > PAGE;
        rows.truncate(PAGE);
        (rows, more)
    }

    /// Whoever goes by one of `names`, or for a name being written (`start`), the first few it could be.
    fn named(&self, names: &[String], start: &str) -> Vec<MemberRow> {
        let asked: HashSet<String> = names.iter().take(NAMES_MOST).map(|n| folded(n)).collect();
        let mut rows: Vec<MemberRow> = self.members.values().filter(|m| asked.contains(&m.spoken)).map(|m| m.row.clone()).collect();
        let start = folded(start);
        if !start.is_empty() {
            let starts = |m: &&Member| m.spoken.starts_with(&start);
            let here = self.members.values().filter(|m| m.row.online).filter(starts);
            let away = self.members.values().filter(|m| !m.row.online).filter(starts);
            rows.extend(here.chain(away).take(START_MOST).map(|m| m.row.clone()));
        }
        rows
    }
}

/// The relay's part of it.
#[derive(Default)]
pub struct MemberList {
    /// None until someone first signs in, when there is nobody to tell yet.
    told: tokio::sync::Mutex<Option<(Directory, Instant)>>,
    /// Who came or went since the last telling, by name ([`came_or_went`]).
    moved: std::sync::Mutex<HashSet<String>>,
    /// A telling is on its way ([`came_or_went`]).
    waiting: AtomicBool,
}

/// What one telling says, for each socket to take its part of ([`View::part`]).
#[derive(Debug, Clone)]
pub struct Moved(Arc<Told>);

#[derive(Debug, Default)]
struct Told {
    /// Each changed row, with the ids it goes under.
    changed: Vec<(Vec<KeyId>, MemberRow)>,
    /// The ids of people who are no longer members.
    gone: Vec<KeyId>,
    total: usize,
    online: usize,
}

/// Everyone here, read from the database whole. None when it could not be read: nobody is then told that
/// every member is gone.
async fn read_all(state: &RelayState) -> Option<BTreeMap<String, Member>> {
    let all = state.db.members_with_keys().map_err(|e| tracing::error!("member list: {e}")).ok()?;
    let online: HashSet<String> = state.peers.read().await.values().filter_map(|p| p.display_name.as_ref().map(|n| n.to_lowercase())).collect();
    let hidden = state.db.hidden_presence_keys();
    let cards = state.db.key_card_times();
    let lives = state.db.live_times().unwrap_or_default();
    let statuses = state.user_statuses.read().await;
    let built = all.into_iter().map(|(name, keys, role)| {
        let lower = name.to_lowercase();
        let first = keys.first().cloned().unwrap_or_default();
        let now = Now { online: online.contains(&lower), hidden: hidden.contains(&first), status: statuses.get(&lower).cloned(), live: lives.get(&lower).copied(), card: cards.get(&first).copied() };
        let member = member(&name, &keys, role, now);
        (lower, member)
    });
    Some(built.collect())
}

/// Whoever goes by `lower` now, read from the database for them alone; `Ok(None)` when nobody does.
async fn read_one(state: &RelayState, lower: &str) -> Result<Option<Member>, ()> {
    let failed = |e| tracing::error!("member list: {e}");
    let Some((name, keys, role)) = state.db.member_with_keys(lower).map_err(failed)? else { return Ok(None) };
    let first = keys.first().cloned().unwrap_or_default();
    // One after the other, as in live_conns.rs `peer_list_for` (BUG-795).
    let online = state.peers.read().await.values().any(|p| p.display_name.as_ref().is_some_and(|n| n.to_lowercase() == lower));
    let status = state.user_statuses.read().await.get(lower).cloned();
    let now = Now {
        online,
        hidden: state.db.presence_hidden(&first),
        status,
        live: state.db.live_time_of(&name),
        card: state.db.key_card_at(&first),
    };
    Ok(Some(member(&name, &keys, role, now)))
}

/// Everybody who has powers here (storage `with_powers`), the owner first, each as the member list shows them.
/// A key nobody goes by the name of any more has an empty one. None when it could not be read.
pub async fn with_powers(state: &RelayState) -> Option<Vec<MemberRow>> {
    let all = state.db.with_powers().map_err(|e| tracing::error!("who has powers: {e}")).ok()?;
    let mut rows = Vec::with_capacity(all.len());
    for (name, keys, role) in all {
        let listed = if name.is_empty() { None } else { read_one(state, &name.to_lowercase()).await.ok().flatten() };
        rows.push(listed.unwrap_or_else(|| member(&name, &keys, role, Now::default())).row);
    }
    Some(rows)
}

type Here<'a> = tokio::sync::MutexGuard<'a, Option<(Directory, Instant)>>;

/// Everyone as last told, read now if nobody was told of them yet.
async fn here(state: &RelayState) -> Here<'_> {
    let mut told = state.member_list.told.lock().await;
    if told.is_none() {
        if let Some(all) = read_all(state).await {
            let mut dir = Directory::default();
            all.into_iter().for_each(|(name, member)| dir.put(&name, Some(member)));
            *told = Some((dir, Instant::now()));
        }
    }
    told
}

/// How many members there are, and how many of them are here.
pub async fn counts(state: &RelayState) -> (usize, usize) {
    here(state).await.as_ref().map_or((0, 0), |(dir, _)| (dir.members.len(), dir.online))
}

/// Tell whoever is looking what changed about `names`: a role, a name (tell of both), a status, "I'm live",
/// someone erased. Nothing when nothing did, and nothing before anyone was told of anybody. The lock is
/// held from reading to sending, so two tellings at once go out in order.
pub async fn tell_of<S: AsRef<str>>(state: &RelayState, names: &[S]) {
    let mut told = state.member_list.told.lock().await;
    let Some((dir, read_at)) = told.as_mut() else { return };
    let mut now: BTreeMap<String, Option<Member>> = BTreeMap::new();
    if read_at.elapsed() > READ_AGAIN {
        let Some(all) = read_all(state).await else { return };
        now.extend(dir.members.keys().map(|name| (name.clone(), None)));
        now.extend(all.into_iter().map(|(name, member)| (name, Some(member))));
        *read_at = Instant::now();
    } else {
        for name in names {
            let lower = name.as_ref().to_lowercase();
            if let Ok(member) = read_one(state, &lower).await {
                now.insert(lower, member);
            }
        }
    }
    now.retain(|name, member| dir.members.get(name) != member.as_ref());
    if now.is_empty() {
        return;
    }
    let (mut before, mut changed) = (Vec::new(), Vec::new());
    for name in now.keys() {
        before.extend(dir.members.get(name).into_iter().flat_map(|m| m.ids.clone()));
    }
    for (name, member) in now {
        changed.extend(member.iter().map(|m| (m.ids.clone(), m.row.clone())));
        dir.put(&name, member);
    }
    // Only once all of them are in their places: whoever changed their name is under the new one now.
    before.retain(|id| !dir.names.contains_key(id));
    let told = Told { changed, gone: before, total: dir.members.len(), online: dir.online };
    let _ = state.broadcast_tx.send(RelayMessage::MembersMoved(Moved(Arc::new(told))));
}

/// [`tell_of`] whoever `key` belongs to: by the name they go by now, and by the one everyone knows.
pub async fn tell_of_key(state: &RelayState, key: &str) {
    let known = state.member_list.told.lock().await.as_ref().and_then(|(dir, _)| dir.names.get(&key_id(key)).cloned());
    let now = state.db.current_name_for_key(key).ok().flatten().map(|n| n.to_lowercase());
    let names: HashSet<String> = known.into_iter().chain(now).collect();
    tell_of(state, &names.into_iter().collect::<Vec<_>>()).await;
}

/// `name` signed in or out: whoever is looking is told within [`GATHER_FOR`], with whoever else did.
pub fn came_or_went(state: &Arc<RelayState>, name: &str) {
    state.member_list.moved.lock().unwrap_or_else(|e| e.into_inner()).insert(name.to_string());
    if state.member_list.waiting.swap(true, Ordering::SeqCst) {
        return;
    }
    let state = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(GATHER_FOR).await;
        // Before the names are taken: whoever comes while these are told of starts the next telling.
        state.member_list.waiting.store(false, Ordering::SeqCst);
        let moved = std::mem::take(&mut *state.member_list.moved.lock().unwrap_or_else(|e| e.into_inner()));
        tell_of(&state, &moved.into_iter().collect::<Vec<_>>()).await;
    });
}

/// What an app asks about who is here.
#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// The list is on the screen (or off it again), and this page of it is wanted.
    List { open: bool, search: String, from: usize },
    /// The people the app is looking at: these alone from now on, or these as well (`more`).
    Watch { ids: Vec<KeyId>, more: bool },
    /// Who goes by these names, or whose name starts like this.
    Named { names: Vec<String>, start: String },
    /// The whole key of this id.
    Key { id: KeyId },
}

impl Ask {
    /// The kinds of message that ask.
    pub const KINDS: [&'static str; 4] = ["members_list", "members_watch", "members_named", "member_key"];

    /// The question `raw` asks, or None when it is none or not readable.
    pub fn read(raw: &serde_json::Value) -> Option<Ask> {
        let id = |v: &serde_json::Value| -> Option<KeyId> { parse_code(v.as_str()?) };
        // Nothing typed is longer than a name; a cut one finds nobody, as it should.
        let word = |v: &serde_json::Value| v.as_str().unwrap_or_default().chars().take(64).collect::<String>();
        Some(match raw["type"].as_str()? {
            "members_list" => Ask::List { open: raw["open"].as_bool().unwrap_or(true), search: word(&raw["search"]), from: raw["from"].as_u64().unwrap_or(0) as usize },
            "members_watch" => Ask::Watch { ids: raw["ids"].as_array()?.iter().take(WATCH_MOST).filter_map(id).collect(), more: raw["more"].as_bool().unwrap_or(false) },
            "members_named" => Ask::Named { names: raw["names"].as_array().into_iter().flatten().take(NAMES_MOST).map(word).collect(), start: word(&raw["start"]) },
            "member_key" => Ask::Key { id: id(&raw["id"])? },
            _ => return None,
        })
    }
}

/// What one socket is looking at. It lives in the socket's send loop, which answers its questions and hands it
/// its part of each change, so an answer never overtakes a change that came after it.
pub struct View {
    me: KeyId,
    open: bool,
    watch: HashSet<KeyId>,
}

impl View {
    /// A socket of the person `me`, who is always told of themselves (a role they were given).
    pub fn of(me: KeyId) -> View {
        View { me, open: false, watch: HashSet::from([me]) }
    }

    /// The answer to `ask`; None for a list that was closed.
    pub async fn answer(&mut self, state: &RelayState, ask: Ask) -> Option<RelayMessage> {
        if let Ask::Key { id } = ask {
            return Some(RelayMessage::MemberKey { id: code_of(&id), public_key: whole_key(state, &id).await });
        }
        let told = here(state).await;
        let (dir, _) = told.as_ref()?;
        let (total, online) = (dir.members.len(), dir.online);
        Some(match ask {
            Ask::List { open, search, from } => {
                self.open = open;
                if !open {
                    return None;
                }
                let (rows, more) = dir.page(&search, from);
                RelayMessage::MembersPage { search, from, rows, more, total, online }
            }
            Ask::Watch { ids, more } => {
                if !more {
                    self.watch = HashSet::from([self.me]);
                }
                let mut new = if more { Vec::new() } else { vec![self.me] };
                for id in ids {
                    if self.watch.len() < WATCH_MOST && self.watch.insert(id) {
                        new.push(id);
                    }
                }
                let gone = new.iter().filter(|id| !dir.names.contains_key(*id)).map(code_of).collect();
                RelayMessage::Members { rows: new.iter().filter_map(|id| dir.row(id)).collect(), gone, total, online }
            }
            Ask::Named { names, start } => RelayMessage::MembersNamed { rows: dir.named(&names, &start), start },
            Ask::Key { .. } => return None, // answered above
        })
    }

    /// This socket's part of `moved`: every row while its list is open, and those of the people it watches;
    /// and of the server's owner, whom every app knows (it takes an owner's word only from them). None when
    /// nothing in it is for them.
    pub fn part(&self, moved: &Moved) -> Option<RelayMessage> {
        let told = &moved.0;
        let mut rows = Vec::new();
        for (ids, row) in &told.changed {
            for (n, id) in ids.iter().enumerate() {
                if self.watch.contains(id) || (n == 0 && (self.open || row.role == "owner")) {
                    rows.push(MemberRow { id: code_of(id), ..row.clone() });
                }
            }
        }
        let gone: Vec<String> = told.gone.iter().filter(|id| self.open || self.watch.contains(*id)).map(code_of).collect();
        (!rows.is_empty() || !gone.is_empty()).then_some(RelayMessage::Members { rows, gone, total: told.total, online: told.online })
    }
}

/// The key whose id is `id`, while it is a member's.
async fn whole_key(state: &RelayState, id: &KeyId) -> Option<String> {
    let name = here(state).await.as_ref()?.0.names.get(id)?.clone();
    state.db.keys_for_name(&name).ok()?.into_iter().find(|k| key_id(k) == *id)
}

#[cfg(test)]
#[path = "member_list_tests.rs"]
mod tests;
