//! The line for the shared world (2026-12-23, docs/design/flood-defense.md section 15; the operator: "Can we add a
//! join queue where people can sit and wait for their spot in line to join? So they could see like I'm spot 1,356 in
//! line and it might take X minutes to join."). How many people may be in the world, who is next, how long that may
//! take, and who has gone quiet inside while others wait. The numbers: data/server/world_line.ron ([`Rules`]).
//!
//! - **One place a person**, by their key, kept as 16 bytes of its digest. Whoever is away is passed by, and their
//!   place kept for some minutes.
//! - **Fair by address.** Each address's first waiting person stands by when they came, its second one round later,
//!   its third two rounds later (start-time fair queueing). The round is given when they come and never changed, so a
//!   thousand people behind one address move up as one person does, and nobody is ever overtaken by somebody who
//!   came later from an address with nobody else waiting.
//! - **Waiting costs next to nothing.** Nobody holds a connection: the app asks for its place with a ticket
//!   (world_line_api.rs) when it was told to, every few seconds at the front and once a minute far back.
//! - **A turn is held** for somebody to say yes (a `game_join`), then the next one gets it.
//! - Who is in the world is read from the world itself once a second ([`run`]), so no way out of it can be missed.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::flood::{key_id, KeyId, Tier};
use super::handlers::game_state::GameWorld;
use super::relay::RelayState;
use super::storage::Storage;

/// Where the numbers live, under data/.
pub const RULES_REL: &str = "server/world_line.ron";
/// The numbers changed in Server Settings, over the file's (`Storage::set_state`): a JSON object of those alone.
pub const CHANGED_KEY: &str = "world_line";
/// Everybody's place, kept so that a restart of the server does not empty the line.
const PLACES_KEY: &str = "world_line_places";
/// How often the rules are read again, and the places written, in seconds.
const READ_EVERY_S: u64 = 10;
/// Farther than this, or turned by more than this, since the last look: they are there.
const MOVED_M: f32 = 0.1;
const TURNED: f32 = 0.01;

/// The numbers (data/server/world_line.ron says what each one does).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub people: u32,
    pub address_share_percent: u32,
    pub staff_go_ahead: bool,
    pub members_go_ahead: bool,
    pub turn_seconds: u32,
    pub turns: u32,
    pub kept_minutes: u32,
    pub idle_minutes_in_line: u32,
    pub idle_minutes_always: u32,
    pub idle_warning_seconds: u32,
    pub rate_minutes: u32,
    pub most_waiting: u32,
    pub ask_first_seconds: u32,
    pub ask_last_seconds: u32,
    pub ask_apart_seconds: u32,
}

impl Rules {
    /// The file's own numbers.
    pub fn from_file() -> Rules {
        let read = |bytes: &[u8]| -> Result<Rules, String> { ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string()) };
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), RULES_REL, read)
            .unwrap_or_else(|e| panic!("the built-in copy of data/{RULES_REL} does not read: {e}"))
    }

    /// The file's numbers with the ones changed in Server Settings over them.
    pub fn load(db: &Storage) -> Rules {
        let file = Rules::from_file();
        file.with(&changed(db)).unwrap_or(file).in_range()
    }

    /// These with `changes` over them; Err names what does not fit.
    fn with(&self, changes: &Map<String, Value>) -> Result<Rules, String> {
        let mut all = json!(self);
        for (name, value) in changes {
            all[name] = value.clone();
        }
        serde_json::from_value(all).map_err(|e| e.to_string())
    }

    /// Keep `changes` in the server's database, over the file's numbers, and give the rules that now hold. A number
    /// set back to the file's is not kept, so a later change of the file reaches it.
    pub fn change(db: &Storage, changes: &Map<String, Value>) -> Result<Rules, String> {
        let file = Rules::from_file();
        let mut kept = changed(db);
        kept.extend(changes.clone());
        let now = json!(file.with(&kept)?.in_range());
        let was = json!(file);
        kept.retain(|name, value| {
            *value = now[name].clone();
            now[name] != was[name]
        });
        db.set_state(CHANGED_KEY, &Value::Object(kept).to_string()).map_err(|e| e.to_string())?;
        Ok(Rules::load(db))
    }

    /// Every number in a range the line works with.
    fn in_range(mut self) -> Rules {
        self.people = self.people.min(100_000);
        self.address_share_percent = self.address_share_percent.clamp(1, 100);
        self.turn_seconds = self.turn_seconds.clamp(20, 900);
        self.turns = self.turns.clamp(1, 20);
        self.kept_minutes = self.kept_minutes.clamp(1, 60);
        self.idle_minutes_in_line = self.idle_minutes_in_line.min(1_440);
        self.idle_minutes_always = self.idle_minutes_always.min(1_440);
        self.idle_warning_seconds = self.idle_warning_seconds.clamp(20, 600);
        self.rate_minutes = self.rate_minutes.clamp(1, 240);
        self.most_waiting = self.most_waiting.clamp(1, 100_000);
        self.ask_first_seconds = self.ask_first_seconds.clamp(2, 60);
        self.ask_last_seconds = self.ask_last_seconds.clamp(self.ask_first_seconds, 600);
        self.ask_apart_seconds = self.ask_apart_seconds.clamp(1, 60);
        self
    }

    /// How many people one address may have in the world.
    fn share(&self) -> usize {
        match self.people {
            0 => usize::MAX,
            n => (n as usize * self.address_share_percent as usize / 100).max(5),
        }
    }
}

fn changed(db: &Storage) -> Map<String, Value> {
    db.get_state(CHANGED_KEY).ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Where somebody stands: whoever goes ahead first (false before true), then by round, then by who came first.
type Spot = (bool, u64, u64);

#[derive(Debug)]
struct Waiting {
    spot: Spot,
    address: KeyId,
    /// What the app asks with: it says where they stand and nothing else.
    ticket: KeyId,
    /// Not asked again by then: away, and passed by.
    due: Instant,
    /// And by then: gone.
    kept_until: Instant,
    /// It is their turn until then.
    turn: Option<Instant>,
    /// How many turns they had.
    turns: u32,
}

/// Somebody in the shared world.
#[derive(Debug)]
struct Inside {
    /// None for whoever was in the world before this server started.
    address: Option<KeyId>,
    staff: bool,
    at: ([f32; 3], [f32; 4]),
    /// When they last moved, looked round or answered.
    there: Instant,
    /// When they were asked whether they still are.
    asked: Option<Instant>,
    /// Their connection dropped and they are out of the world: the place is theirs until then.
    kept: Option<Instant>,
}

/// Somebody's place, as the app shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// 1 is next.
    pub place: usize,
    pub of: usize,
    /// Ask again after this many seconds.
    pub again_s: u64,
    /// How long it may take, in minutes: the least and the most it may be, the same number twice when that is sure
    /// enough. None when no place came free lately: nobody can tell.
    pub minutes: Option<(u32, u32)>,
    /// Their address holds all it may, so this is their place among the people of that address.
    pub address: bool,
}

/// The answer to somebody at the door.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// They are in the world, or may go in now.
    In,
    /// It is their turn: `seconds` are left to say yes.
    Turn { seconds: u64, ticket: KeyId },
    Wait { place: Place, ticket: KeyId },
    /// The line itself is full.
    Full,
}

/// The words for [`Answer::Full`], for an app that does not know them by key.
pub const LINE_FULL: &str = "The line for the shared world is full. Try again in a few minutes.";

impl Answer {
    /// What an app is told, the same over the socket (`game_line`) and in answer to a request.
    pub fn json(&self) -> Value {
        match self {
            Answer::In => json!({ "in": true }),
            Answer::Turn { seconds, ticket } => json!({ "turn": true, "seconds": seconds, "ticket": hex::encode(ticket) }),
            Answer::Wait { place: p, ticket } => json!({
                "place": p.place, "of": p.of, "again_s": p.again_s, "minutes": p.minutes, "why": if p.address { "address" } else { "full" }, "ticket": hex::encode(ticket),
            }),
            Answer::Full => json!({ "full": true, "message": LINE_FULL }),
        }
    }
}

/// What somebody who has gone quiet in the world is told.
#[derive(Debug, Clone, PartialEq)]
pub enum Quiet {
    /// Are you still there? They have `seconds` to answer (`game_here`) or move.
    Ask { key: String, seconds: u32 },
    /// They step out of the world.
    Out { key: String },
}

/// Where a player stands and looks, by their key.
pub type Present<'a> = HashMap<&'a str, ([f32; 3], [f32; 4])>;

/// The door and the line in front of it.
#[derive(Debug)]
pub struct WorldLine {
    pub rules: Rules,
    order: BTreeMap<Spot, KeyId>,
    waiting: HashMap<KeyId, Waiting>,
    /// Each address's people, by when they came.
    here: HashMap<KeyId, Vec<KeyId>>,
    tickets: HashMap<KeyId, KeyId>,
    /// The round being served, of whoever goes ahead and of the rest.
    round: [u64; 2],
    came: u64,
    inside: HashMap<String, Inside>,
    /// When places came free, and whose address left them.
    freed: VecDeque<(Instant, Option<KeyId>)>,
    /// Whose turn it is now.
    turns: Vec<KeyId>,
    since: Instant,
    swept: Option<Instant>,
}

impl WorldLine {
    pub fn new(rules: Rules, now: Instant) -> WorldLine {
        WorldLine {
            rules,
            order: BTreeMap::new(),
            waiting: HashMap::new(),
            here: HashMap::new(),
            tickets: HashMap::new(),
            round: [0; 2],
            came: 0,
            inside: HashMap::new(),
            freed: VecDeque::new(),
            turns: Vec::new(),
            since: now,
            swept: None,
        }
    }

    /// `key`, at `address`, wants to come in (`game_join`): [`Answer::In`] when they may, else their place.
    pub fn enter(&mut self, key: &str, address: &str, tier: Tier, now: Instant) -> Answer {
        if let Some(i) = self.inside.get_mut(key) {
            // Here already, or back after a dropped connection.
            (i.there, i.asked, i.kept) = (now, None, None);
            return Answer::In;
        }
        let staff = tier >= Tier::Mod;
        let answer = if staff && self.rules.staff_go_ahead { Answer::In } else { self.ask(key, address, tier, now) };
        if !matches!(answer, Answer::In | Answer::Turn { .. }) {
            return answer;
        }
        let id = key_id(key);
        if let Some(w) = self.waiting.get(&id) {
            // Their round is served: whoever comes now stands behind those who waited in it.
            let served = &mut self.round[w.spot.0 as usize];
            *served = w.spot.1.max(*served);
        }
        self.leave_id(&id);
        self.inside.insert(key.to_string(), Inside { address: Some(key_id(address)), staff, at: Default::default(), there: now, asked: None, kept: None });
        Answer::In
    }

    /// Where `key` stands, taking a place at the end when they have none.
    pub fn ask(&mut self, key: &str, address: &str, tier: Tier, now: Instant) -> Answer {
        if self.inside.contains_key(key) {
            return Answer::In;
        }
        self.sweep(now);
        let id = key_id(key);
        if !self.waiting.contains_key(&id) && !self.stand(id, key_id(address), self.rules.members_go_ahead && tier.known(), now) {
            return Answer::Full;
        }
        self.look(id, now)
    }

    /// Where the holder of `ticket` stands. None: there is no such place (any more).
    pub fn ask_again(&mut self, ticket: &KeyId, now: Instant) -> Option<Answer> {
        self.sweep(now);
        let id = *self.tickets.get(ticket)?;
        Some(self.look(id, now))
    }

    /// `key` waits no more.
    pub fn leave(&mut self, key: &str) {
        self.leave_id(&key_id(key));
    }

    /// The holder of `ticket` waits no more.
    pub fn leave_ticket(&mut self, ticket: &KeyId) {
        if let Some(id) = self.tickets.get(ticket).copied() {
            self.leave_id(&id);
        }
    }

    /// `key` says they are still there.
    pub fn here(&mut self, key: &str, now: Instant) {
        if let Some(i) = self.inside.get_mut(key) {
            (i.there, i.asked) = (now, None);
        }
    }

    /// `key`'s connection dropped and did not come back in time: they leave the world, their place stays theirs for
    /// the minutes a place in line would.
    pub fn keep(&mut self, key: &str, now: Instant) {
        if let Some(i) = self.inside.get_mut(key) {
            i.kept = Some(now + Duration::from_secs(u64::from(self.rules.kept_minutes) * 60));
        }
    }

    /// The connections the world needs (flood.rs `world_has`): how many to keep for people who are next, which is the
    /// places in the world nobody is in while anybody waits, and who may have one whatever else is full: whoever
    /// holds a place, or a turn.
    pub fn connections(&self) -> (usize, HashSet<KeyId>) {
        let kept = if self.waiting.is_empty() { 0 } else { (self.rules.people as usize).saturating_sub(self.inside.len()) };
        (kept, self.inside.keys().map(|k| key_id(k)).chain(self.turns.iter().copied()).collect())
    }

    /// What Server Settings shows.
    pub fn status(&self) -> Value {
        json!({ "rules": self.rules, "in_world": self.inside.len(), "waiting": self.waiting.len(), "freed": self.freed.len() })
    }

    fn look(&mut self, id: KeyId, now: Instant) -> Answer {
        let Some(me) = self.waiting.get(&id) else { return Answer::Full };
        let (spot, address, ticket) = (me.spot, me.address, me.ticket);
        if let Some(ends) = me.turn {
            return Answer::Turn { seconds: ends.saturating_duration_since(now).as_secs(), ticket };
        }
        // Who holds a place: in the world, or with a turn. And how many of them at each address.
        let mut at: HashMap<KeyId, usize> = HashMap::new();
        let turns = self.turns.iter().map(|who| Some(self.waiting[who].address));
        let mut held = 0;
        for a in self.inside.values().map(|i| i.address).chain(turns) {
            held += 1;
            if let Some(a) = a {
                *at.entry(a).or_default() += 1;
            }
        }
        let free = if self.rules.people == 0 { usize::MAX } else { (self.rules.people as usize).saturating_sub(held) };
        let share = self.rules.share();
        let shut = |a: &KeyId| at.get(a).is_some_and(|n| *n >= share);
        // Who goes in before them: whoever is not away, and whose address may still send somebody.
        let (mut ahead, mut before) = (0, 0);
        for other in self.order.range(..spot).map(|(_, who)| &self.waiting[who]).filter(|w| w.turn.is_none()) {
            ahead += 1;
            if other.due >= now && !shut(&other.address) {
                before += 1;
            }
        }
        let shut_out = shut(&address);
        let here = &self.here[&address];
        let rank = here.iter().position(|w| *w == id).unwrap_or(0);
        let (place, of) = if shut_out { (rank + 1, here.len()) } else { (ahead + 1, self.waiting.len() - self.turns.len()) };
        let r = &self.rules;
        if !shut_out && before < free {
            let seconds = u64::from(r.turn_seconds);
            if let Some(me) = self.waiting.get_mut(&id) {
                (me.turn, me.turns) = (Some(now + Duration::from_secs(seconds)), me.turns + 1);
                self.turns.push(id);
            }
            return Answer::Turn { seconds, ticket };
        }
        let again_s = (u64::from(r.ask_first_seconds) + ahead as u64 / 10).min(u64::from(r.ask_last_seconds)).max(u64::from(r.ask_apart_seconds) * (rank as u64 + 1));
        let kept = Duration::from_secs((u64::from(r.kept_minutes) * 60).max(again_s * 3));
        let minutes = self.minutes(place, shut_out.then_some(address), now);
        if let Some(me) = self.waiting.get_mut(&id) {
            (me.due, me.kept_until) = (now + Duration::from_secs(again_s * 2 + 5), now + kept);
        }
        Answer::Wait { place: Place { place, of, again_s, minutes, address: shut_out }, ticket }
    }

    /// How long until `place` places come free, going by the last quarter of an hour (`rate_minutes`): those of
    /// `address` alone when somebody waits for one of their own. The least and the most, from how much a count of
    /// that size may vary by chance (one standard deviation of it); one number when the two are close.
    fn minutes(&self, place: usize, address: Option<KeyId>, now: Instant) -> Option<(u32, u32)> {
        let window = now.saturating_duration_since(self.since).min(self.rate_window()).max(Duration::from_secs(60));
        let n = self.freed.iter().filter(|(when, a)| now.saturating_duration_since(*when) <= window && (address.is_none() || *a == address)).count() as f64;
        if n < 1.0 {
            return None;
        }
        let one_each = window.as_secs_f64() / 60.0 * place as f64;
        let (few, many) = ((n - n.sqrt()).max(n / 3.0), n + n.sqrt());
        if many <= few * 1.35 {
            let about = round_minutes(one_each / n);
            return Some((about, about));
        }
        Some((round_minutes(one_each / many), round_minutes(one_each / few)))
    }

    fn rate_window(&self) -> Duration {
        Duration::from_secs(u64::from(self.rules.rate_minutes) * 60)
    }

    /// Put `id` at the end of the line. False when it is full of addresses with as few waiting as theirs.
    fn stand(&mut self, id: KeyId, address: KeyId, ahead: bool, now: Instant) -> bool {
        if self.waiting.len() >= self.rules.most_waiting as usize {
            let mine = self.here.get(&address).map_or(0, Vec::len);
            let last = self.here.values().max_by_key(|h| h.len()).filter(|h| h.len() > mine + 1).and_then(|h| h.last().copied());
            let Some(last) = last else { return false };
            self.leave_id(&last);
        }
        let mut ticket = [0u8; 16];
        if getrandom::fill(&mut ticket).is_err() {
            return false;
        }
        let rest = !ahead;
        let mine = self.here.get(&address).into_iter().flatten().map(|w| self.waiting[w].spot).filter(|s| s.0 == rest).map(|s| s.1).max().unwrap_or(0);
        self.came += 1;
        self.put(id, (rest, mine.max(self.round[rest as usize]) + 1, self.came), address, ticket, now);
        true
    }

    fn put(&mut self, id: KeyId, spot: Spot, address: KeyId, ticket: KeyId, now: Instant) {
        let kept_until = now + Duration::from_secs(u64::from(self.rules.kept_minutes) * 60);
        self.order.insert(spot, id);
        self.here.entry(address).or_default().push(id);
        self.tickets.insert(ticket, id);
        self.waiting.insert(id, Waiting { spot, address, ticket, due: now, kept_until, turn: None, turns: 0 });
    }

    fn leave_id(&mut self, id: &KeyId) {
        let Some(w) = self.waiting.remove(id) else { return };
        self.order.remove(&w.spot);
        self.tickets.remove(&w.ticket);
        self.turns.retain(|other| other != id);
        if let Some(here) = self.here.get_mut(&w.address) {
            here.retain(|other| other != id);
            if here.is_empty() {
                self.here.remove(&w.address);
            }
        }
    }

    /// Whoever has been away too long is gone, and a turn nobody took goes to the next: they keep their place, as
    /// somebody away does, until they have missed `turns` of them.
    fn sweep(&mut self, now: Instant) {
        // Once a second is enough, however many ask in it.
        if self.swept.is_some_and(|last| now.saturating_duration_since(last) < Duration::from_secs(1)) {
            return;
        }
        self.swept = Some(now);
        let kept = Duration::from_secs(u64::from(self.rules.kept_minutes) * 60);
        let mut gone = Vec::new();
        for (id, w) in &mut self.waiting {
            if let Some(ends) = w.turn.filter(|ends| *ends <= now) {
                (w.turn, w.due, w.kept_until) = (None, ends, ends + kept);
                if w.turns >= self.rules.turns {
                    gone.push(*id);
                    continue;
                }
            }
            if w.turn.is_none() && w.kept_until < now {
                gone.push(*id);
            }
        }
        for id in gone {
            self.leave_id(&id);
        }
        let waiting = &self.waiting;
        self.turns.retain(|who| waiting[who].turn.is_some());
    }

    /// Once a second: who has left the world, and who in it has gone quiet. `present` is everybody in it now.
    pub fn tick(&mut self, present: &Present, now: Instant) -> Vec<Quiet> {
        self.sweep(now);
        let freed = &mut self.freed;
        self.inside.retain(|key, i| {
            let stays = present.contains_key(key.as_str()) || i.kept.is_some_and(|until| until > now);
            if !stays {
                freed.push_back((now, i.address));
            }
            stays
        });
        let window = Duration::from_secs(u64::from(self.rules.rate_minutes) * 60);
        while self.freed.front().is_some_and(|(when, _)| now.saturating_duration_since(*when) > window) {
            self.freed.pop_front();
        }
        for (key, at) in present {
            let Some(i) = self.inside.get_mut(*key) else {
                // In the world before this server started.
                self.inside.insert(key.to_string(), Inside { address: None, staff: false, at: *at, there: now, asked: None, kept: None });
                continue;
            };
            let far = |a: &[f32], b: &[f32], by: f32| a.iter().zip(b).any(|(a, b)| (a - b).abs() > by);
            if far(&i.at.0, &at.0, MOVED_M) || far(&i.at.1, &at.1, TURNED) {
                (i.at, i.there, i.asked) = (*at, now, None);
            }
        }
        let r = &self.rules;
        let in_line = if self.waiting.is_empty() { 0 } else { r.idle_minutes_in_line };
        let limit = [in_line, r.idle_minutes_always].into_iter().filter(|m| *m > 0).min();
        let warning = Duration::from_secs(u64::from(r.idle_warning_seconds));
        let mut quiet = Vec::new();
        for (key, i) in self.inside.iter_mut().filter(|(_, i)| !i.staff) {
            let Some(limit) = limit else {
                i.asked = None;
                continue;
            };
            match i.asked {
                Some(asked) if now.saturating_duration_since(asked) >= warning => quiet.push(Quiet::Out { key: key.clone() }),
                None if now.saturating_duration_since(i.there) + warning >= Duration::from_secs(u64::from(limit) * 60) => {
                    i.asked = Some(now);
                    quiet.push(Quiet::Ask { key: key.clone(), seconds: r.idle_warning_seconds });
                }
                _ => {}
            }
        }
        quiet
    }

    /// Everybody's place, for the database: digests and tickets, no key and no address. Empty when nobody waits.
    fn places(&self) -> String {
        let all: Vec<_> = self.order.iter().map(|(spot, id)| (hex::encode(id), hex::encode(self.waiting[id].address), spot, hex::encode(self.waiting[id].ticket))).collect();
        if all.is_empty() { String::new() } else { json!(all).to_string() }
    }

    /// The line as it stood before this server restarted. Everybody has the usual minutes to ask again.
    fn restore(&mut self, places: &str, now: Instant) {
        let Ok(all) = serde_json::from_str::<Vec<(String, String, Spot, String)>>(places) else { return };
        let id = |s: &str| hex::decode(s).ok().and_then(|b| KeyId::try_from(b).ok());
        for (who, address, spot, ticket) in &all {
            if let (Some(who), Some(address), Some(ticket)) = (id(who), id(address), id(ticket)) {
                self.came = self.came.max(spot.2);
                self.put(who, *spot, address, ticket, now);
            }
        }
        // The round being served is the one before the first who waits, of either kind.
        for rest in [false, true] {
            self.round[rest as usize] = self.order.keys().find(|s| s.0 == rest).map_or(0, |s| s.1.saturating_sub(1));
        }
    }
}

/// A number of minutes as a person would say it: to the minute under ten, to five under an hour, to a quarter of an
/// hour under three hours, then whole hours. At least one.
fn round_minutes(minutes: f64) -> u32 {
    let to = match minutes {
        m if m < 10.0 => 1.0,
        m if m < 60.0 => 5.0,
        m if m < 180.0 => 15.0,
        _ => 60.0,
    };
    ((minutes / to).round() * to).clamp(1.0, 60_000.0) as u32
}

/// The door, for a `game_join`: true when `key` may go in. When not, they are told their place (`game_line`). The
/// caller holds the world, so nobody comes or goes in between.
pub fn let_in(state: &RelayState, world: &GameWorld, key: &str, (address, tier): (&str, Tier)) -> bool {
    if world.find_player_entity(key).is_some() {
        return true;
    }
    let answer = state.line().enter(key, address, tier, Instant::now());
    if answer != Answer::In {
        let mut place = answer.json();
        place["type"] = json!("game_line");
        tell(state, key, place);
    }
    answer == Answer::In
}

/// Everybody in the shared world, for [`WorldLine::tick`].
fn present(world: &GameWorld) -> Present<'_> {
    let players = world.entities.values().filter(|e| e.entity_type == "player");
    players.filter_map(|e| Some((e.owner.as_deref()?, (e.position, e.rotation)))).collect()
}

/// The line for as long as the server runs: once a second, whoever left or went quiet; every ten, the rules from
/// their file and the places into the database.
pub async fn run(state: Arc<RelayState>) {
    let places = state.db.get_state(PLACES_KEY).ok().flatten().unwrap_or_default();
    state.line().restore(&places, Instant::now());
    let mut kept = places;
    let mut every = tokio::time::interval(Duration::from_secs(1));
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    for second in 0u64.. {
        every.tick().await;
        let quiet = {
            let world = state.game_world.read().await;
            let present = present(&world);
            let mut line = state.line();
            let quiet = line.tick(&present, Instant::now());
            let (kept, holders) = line.connections();
            drop(line);
            state.flood.world_has(kept, holders);
            quiet
        };
        for q in quiet {
            match q {
                Quiet::Ask { key, seconds } => tell(&state, &key, json!({ "type": "game_idle", "seconds": seconds })),
                Quiet::Out { key } => {
                    tracing::info!("Game: somebody who did nothing while others wait stepped out of the world");
                    super::handlers::msg_handlers::despawn_player_now(&state, &key).await;
                    tell(&state, &key, json!({ "type": "game_idle_out" }));
                }
            }
        }
        if second % READ_EVERY_S == 0 {
            let rules = Rules::load(&state.db);
            let places = {
                let mut line = state.line();
                line.rules = rules;
                line.places()
            };
            if places != kept {
                match state.db.set_state(PLACES_KEY, &places) {
                    Ok(()) => kept = places,
                    Err(e) => tracing::warn!("The line for the shared world was not saved: {e}"),
                }
            }
        }
    }
}

/// One game message to one person.
fn tell(state: &RelayState, key: &str, message: Value) {
    let _ = state.broadcast_tx.send(super::relay::RelayMessage::Private { to: key.to_string(), message: format!("__game__:{message}") });
}

impl RelayState {
    /// The line for the shared world. Whoever holds the world too takes the world first.
    pub fn line(&self) -> std::sync::MutexGuard<'_, WorldLine> {
        self.world_line.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
#[path = "world_line_tests.rs"]
mod tests;
