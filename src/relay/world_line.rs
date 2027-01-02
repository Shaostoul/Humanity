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
//! - **Whoever still gets the app holds no seat.** Somebody who stands in line on the website cannot say yes before their
//!   app runs. They move up to the front and stand there for `app_minutes`, and everybody else goes in past them; once
//!   their app asks they are next ([`Answer::Next`], 2027-01-01).
//! - **A friend goes ahead** when somebody in the world brings them ([`WorldLine::bring`]) and the owner allows it, up
//!   to a share of the places, so the rest of them always go to the line.
//! - Who is in the world is read from the world itself once a second ([`run`]), so no way out of it can be missed.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::by_key::ByKey;
use super::flood::{key_id, KeyId, Tier};
use super::handlers::game_state::GameWorld;
use humanity_protocol::chat_access::{PostLevel, ReadLevel};

use super::chat_access::rank_of;
use super::owner_rules::OwnerRules;
use super::relay::RelayState;
use super::world_room::Room;

/// Everybody's place, kept so that a restart of the server does not empty the line.
const PLACES_KEY: &str = "world_line_places";
/// How often the rules are read again, and the places written, in seconds.
const READ_EVERY_S: u64 = 10;
/// Farther than this, or turned by more than this, since the last look: they are there.
const MOVED_M: f32 = 0.1;
const TURNED: f32 = 0.01;
/// The least one address may have where nobody has set how many people there may be.
const SHARE_WHILE_IT_FILLS: usize = 20;
/// How often the server looks how many it has room for, seconds.
const ROOM_EVERY_S: u64 = 3;
/// How long a friend who may go ahead has to come, and over how long the friends one person brings are counted.
const FRIENDS_HOUR: Duration = Duration::from_secs(3_600);

/// WHO MAY ENTER THE SHARED WORLD. As words in the file and in Server Settings: "verified", "visitors", "everybody", "nobody".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    /// People the owner checked, and staff.
    Verified,
    /// Everybody: whoever is not verified is a visitor, who looks and changes nothing (visitors.rs).
    Visitors,
    /// Everybody, as people who live here. For a server somebody hosts for their friends.
    Everybody,
    /// Nobody but staff: the world is closed for now.
    Nobody,
}

impl Who {
    /// For the log and the answer to an admin.
    pub fn words(self) -> &'static str {
        match self {
            Who::Verified => "verified people only",
            Who::Visitors => "verified people, and to everybody else as a visitor",
            Who::Everybody => "everybody",
            Who::Nobody => "nobody but moderators, admins and the owner",
        }
    }
}

/// The numbers (data/server/world_line.ron says what each one does; owner_rules.rs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub who: Who,
    pub visitors_share_percent: u32,
    pub sent_out_minutes: u32,
    pub people: u32,
    pub late_ms: u32,
    pub late_percent: u32,
    pub more_percent: u32,
    pub more_people: u32,
    pub calm_seconds: u32,
    pub longest_wait_seconds: u32,
    pub address_share_percent: u32,
    pub staff_go_ahead: bool,
    pub members_go_ahead: bool,
    pub friends_share_percent: u32,
    pub friends_an_hour: u32,
    pub turn_seconds: u32,
    pub turns: u32,
    pub kept_minutes: u32,
    pub app_minutes: u32,
    pub idle_minutes_in_line: u32,
    pub idle_minutes_always: u32,
    pub idle_warning_seconds: u32,
    pub rate_minutes: u32,
    pub most_waiting: u32,
    pub ask_first_seconds: u32,
    pub ask_last_seconds: u32,
    pub ask_apart_seconds: u32,
    pub asks_kept: u32,
    pub asks_kept_days: u32,
    pub asks_an_address_a_day: u32,
}

impl OwnerRules for Rules {
    const REL: &'static str = "server/world_line.ron";
    const KEY: &'static str = "world_line";

    /// Every number in a range the line works with.
    fn in_range(mut self) -> Rules {
        self.visitors_share_percent = self.visitors_share_percent.clamp(1, 100);
        self.sent_out_minutes = self.sent_out_minutes.clamp(1, 10_080);
        self.people = self.people.min(100_000);
        self.late_ms = self.late_ms.clamp(20, 10_000);
        self.late_percent = self.late_percent.clamp(1, 100);
        self.more_percent = self.more_percent.clamp(1, 100);
        self.more_people = self.more_people.clamp(1, 10_000);
        self.calm_seconds = self.calm_seconds.clamp(5, 3_600);
        self.longest_wait_seconds = self.longest_wait_seconds.clamp(self.calm_seconds, 86_400);
        self.address_share_percent = self.address_share_percent.clamp(1, 100);
        self.friends_share_percent = self.friends_share_percent.min(100);
        self.friends_an_hour = self.friends_an_hour.clamp(1, 1_000);
        self.turn_seconds = self.turn_seconds.clamp(20, 900);
        self.turns = self.turns.clamp(1, 20);
        self.kept_minutes = self.kept_minutes.clamp(1, 60);
        self.app_minutes = self.app_minutes.clamp(5, 1_440);
        self.idle_minutes_in_line = self.idle_minutes_in_line.min(1_440);
        self.idle_minutes_always = self.idle_minutes_always.min(1_440);
        self.idle_warning_seconds = self.idle_warning_seconds.clamp(20, 600);
        self.rate_minutes = self.rate_minutes.clamp(1, 240);
        self.most_waiting = self.most_waiting.clamp(1, 100_000);
        self.ask_first_seconds = self.ask_first_seconds.clamp(2, 60);
        self.ask_last_seconds = self.ask_last_seconds.clamp(self.ask_first_seconds, 600);
        self.ask_apart_seconds = self.ask_apart_seconds.clamp(1, 60);
        self.asks_kept = self.asks_kept.clamp(1, 100_000);
        self.asks_kept_days = self.asks_kept_days.clamp(1, 365);
        self.asks_an_address_a_day = self.asks_an_address_a_day.clamp(1, 10_000);
        self
    }
}

/// What the month's traffic allows (traffic.rs), under the owner's own number.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Allowed {
    /// How many people at once. None: as many as the owner says.
    pub people: Option<u32>,
    /// Nobody new until the day the next month of traffic begins (days since 1970, by UTC).
    pub closed_until: Option<i64>,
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
    /// A friend brought them ahead.
    brought: bool,
    /// They had no badge when they asked last: they leave the line once the lock is turned on, and where visitors may come in they wait for
    /// one of the visitors' places. Not known after a restart, and then they keep their place: the door looks anyway when it is their turn.
    unverified: bool,
    /// They stand in line on the website and no app of theirs has asked yet: they are given no turn, and hold no seat.
    getting_app: bool,
    /// It was their turn first at that time, and their place is kept until then (`getting_app`).
    next_until: Option<Instant>,
}

/// Somebody in the shared world.
#[derive(Debug)]
struct Inside {
    /// Their key's, worked out once: it is looked at every second.
    id: KeyId,
    /// None for whoever was in the world before this server started.
    address: Option<KeyId>,
    staff: bool,
    /// They hold one of the visitors' places ([`Who::Visitors`]).
    visitor: bool,
    /// A friend brought them ahead of the line.
    brought: bool,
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
    /// Whether a friend in the world brought them ahead. None: here nobody goes ahead for a friend.
    pub friend: Option<bool>,
}

/// Why a friend is not brought ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotAhead {
    /// The owner allows it to nobody.
    Off,
    /// Whoever asks is not in the shared world.
    Outside,
    /// They brought as many as they may in an hour.
    Enough,
    /// People brought ahead hold all the places they may.
    Full,
}

impl NotAhead {
    fn word(self) -> &'static str {
        match self {
            NotAhead::Off => "off",
            NotAhead::Outside => "outside",
            NotAhead::Enough => "enough",
            NotAhead::Full => "full",
        }
    }
}

/// The answer to somebody at the door.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// They are in the world, or may go in now.
    In,
    /// It is their turn: `seconds` are left to say yes.
    Turn { seconds: u64, ticket: KeyId },
    Wait { place: Place, ticket: KeyId },
    /// They would go in now, and still get the app: for `seconds` more they go in ahead of everybody who came after them.
    Next { seconds: u64, again_s: u64, ticket: KeyId },
    /// The line itself is full.
    Full,
    /// Nobody new until that day (`Allowed::closed_until`): the month's traffic is nearly used up.
    Closed { until: i64 },
    /// Nobody but staff for now ([`Who::Nobody`]).
    Shut,
    /// A moderator sent this visitor out, `minutes` ago at most so many that they may come back then (visitors.rs).
    SentOut { minutes: u64 },
    /// Verified people only ([`Who::Verified`]), and they are not. `owner`: the name of whoever runs this server; empty where
    /// nobody with a name does. `asked`: they asked to be let in (world_asks.rs), which is kept for `days`.
    VerifiedOnly { owner: String, asked: bool, days: u32 },
}

/// The words for [`Answer::Full`] and [`Answer::Closed`], for an app that does not know them by key.
pub const LINE_FULL: &str = "The line for the shared world is full. Try again in a few minutes.";
pub const CLOSED: &str = "The shared world takes nobody new for now: this server has nearly used up its traffic for the month. The chat goes on.";
pub const VERIFIED_ONLY: &str = "The shared world here is open to verified people only. You can ask to be let in on the Game page of the app or the website.";

pub const SHUT: &str = "The shared world here is closed for now. The chat and your own world go on.";
pub const SENT_OUT: &str = "A moderator sent you out of the shared world. You can come back in a while.";

impl Answer {
    /// What an app is told, the same over the socket (`game_line`) and in answer to a request.
    pub fn json(&self) -> Value {
        match self {
            Answer::In => json!({ "in": true }),
            Answer::Turn { seconds, ticket } => json!({ "turn": true, "seconds": seconds, "ticket": hex::encode(ticket) }),
            Answer::Wait { place: p, ticket } => json!({
                "place": p.place, "of": p.of, "again_s": p.again_s, "minutes": p.minutes, "why": if p.address { "address" } else { "full" }, "friend": p.friend, "ticket": hex::encode(ticket),
            }),
            Answer::Next { seconds, again_s, ticket } => json!({ "next": true, "seconds": seconds, "again_s": again_s, "ticket": hex::encode(ticket) }),
            Answer::Full => json!({ "full": true, "message": LINE_FULL }),
            Answer::Closed { until } => json!({ "closed": true, "until": humanity_protocol::calendar::date_string(*until), "message": CLOSED }),
            Answer::Shut => json!({ "shut": true, "message": SHUT }),
            Answer::SentOut { minutes } => json!({ "sent_out": true, "minutes": minutes, "message": SENT_OUT }),
            Answer::VerifiedOnly { owner, asked, days } => json!({ "verified_only": true, "owner": owner, "asked": asked, "days": days, "message": VERIFIED_ONLY }),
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
pub type Present<'a> = ByKey<&'a str, ([f32; 3], [f32; 4])>;

/// The door and the line in front of it.
#[derive(Debug)]
pub struct WorldLine {
    pub rules: Rules,
    pub allowed: Allowed,
    /// How many the server has room for by its own look at it (world_room.rs). None before the first.
    room: Option<usize>,
    /// It is too much now: nobody new goes in.
    is_full: bool,
    order: BTreeMap<Spot, KeyId>,
    waiting: HashMap<KeyId, Waiting>,
    /// Each address's people, by when they came.
    here: HashMap<KeyId, Vec<KeyId>>,
    tickets: HashMap<KeyId, KeyId>,
    /// The round being served, of whoever goes ahead and of the rest.
    round: [u64; 2],
    came: u64,
    inside: ByKey<String, Inside>,
    /// When places came free, and whose address left them.
    freed: VecDeque<(Instant, Option<KeyId>)>,
    /// Whose turn it is now.
    turns: Vec<KeyId>,
    /// Who may go ahead when they come, until then.
    invited: HashMap<KeyId, Instant>,
    /// Visitors a moderator sent out, until they may come back. Not kept over a restart.
    out_until: HashMap<KeyId, Instant>,
    /// When each person brought a friend, in the last hour.
    brought_by: HashMap<KeyId, Vec<Instant>>,
    since: Instant,
    swept: Option<Instant>,
}

impl WorldLine {
    /// With the owner's numbers.
    pub fn load(db: &super::storage::Storage, now: Instant) -> WorldLine {
        WorldLine::new(Rules::load(db), now)
    }

    pub fn new(rules: Rules, now: Instant) -> WorldLine {
        WorldLine {
            rules,
            allowed: Allowed::default(),
            room: None,
            is_full: false,
            order: BTreeMap::new(),
            waiting: HashMap::new(),
            here: HashMap::new(),
            tickets: HashMap::new(),
            round: [0; 2],
            came: 0,
            inside: ByKey::default(),
            freed: VecDeque::new(),
            turns: Vec::new(),
            invited: HashMap::new(),
            out_until: HashMap::new(),
            brought_by: HashMap::new(),
            since: now,
            swept: None,
        }
    }

    /// How many people may be in the world at once: as many as it has room for (world_room.rs), no more than the owner's
    /// number, and fewer so that the month's traffic lasts.
    fn people(&self) -> usize {
        self.set().min(self.room.unwrap_or(usize::MAX))
    }

    /// What the owner and the month's traffic say of it.
    fn set(&self) -> usize {
        let most = if self.rules.people == 0 { usize::MAX } else { self.rules.people as usize };
        self.allowed.people.map_or(most, |n| most.min(n as usize))
    }

    /// How many of them one address may have.
    fn share(&self) -> usize {
        match self.people() {
            usize::MAX => usize::MAX,
            n => {
                // (While the world fills it takes some at a time, and that is no small world.)
                let least = if n < self.set() { SHARE_WHILE_IT_FILLS } else { 5 };
                (n * self.rules.address_share_percent as usize / 100).max(least)
            }
        }
    }

    /// How many places visitors may hold, so that a flood of them never keeps out the people who live here.
    fn visitors_share(&self) -> usize {
        match self.people() {
            usize::MAX => usize::MAX,
            n => (n * self.rules.visitors_share_percent as usize / 100).max(1),
        }
    }

    /// How many more of them may come in.
    fn room_for_visitors(&self) -> usize {
        let held = self.inside.values().filter(|i| i.visitor).count() + self.turns.iter().filter(|who| self.is_visitor(&self.waiting[*who])).count();
        self.visitors_share().saturating_sub(held)
    }

    fn is_visitor(&self, w: &Waiting) -> bool {
        self.rules.who == Who::Visitors && w.unverified
    }

    /// A moderator sends a visitor out: not back in before `until`. Their place in line goes too.
    pub fn send_out(&mut self, key: &str, until: Instant) {
        self.leave(key);
        self.out_until.insert(key_id(key), until);
    }

    /// How many minutes somebody who was sent out still has to wait, at least one; None: they were not, or may come back.
    pub fn sent_out(&mut self, key: &str, now: Instant) -> Option<u64> {
        self.out_until.retain(|_, until| *until > now);
        self.out_until.get(&key_id(key)).map(|until| until.saturating_duration_since(now).as_secs().div_ceil(60).max(1))
    }

    /// Somebody in the world was verified, or is not any more: whose place they hold. True when it changed.
    pub fn visits(&mut self, key: &str, visitor: bool) -> bool {
        self.inside.get_mut(key).is_some_and(|i| std::mem::replace(&mut i.visitor, visitor) != visitor)
    }

    /// How many places people brought ahead by friends may hold: at least one, when the owner allows it at all.
    fn friends_share(&self) -> usize {
        match (self.rules.friends_share_percent as usize, self.people()) {
            (0, _) => 0,
            (_, usize::MAX) => usize::MAX,
            (percent, n) => (n * percent / 100).max(1),
        }
    }

    /// How many hold one, or are about to.
    fn friends_now(&self) -> usize {
        self.inside.values().filter(|i| i.brought).count() + self.waiting.values().filter(|w| w.brought).count()
    }

    /// `by` asks for `friend` to go ahead of the others, now or when they come within the hour. The answer never
    /// says whether the friend is waiting: that would tell of somebody who hides their presence.
    pub fn bring(&mut self, by: &str, friend: KeyId, now: Instant) -> Result<(), NotAhead> {
        let most = self.friends_share();
        if most == 0 {
            return Err(NotAhead::Off);
        }
        if !self.inside.contains_key(by) {
            return Err(NotAhead::Outside);
        }
        let mine = self.brought_by.entry(key_id(by)).or_default();
        mine.retain(|at| now.saturating_duration_since(*at) < FRIENDS_HOUR);
        if mine.len() >= self.rules.friends_an_hour as usize {
            return Err(NotAhead::Enough);
        }
        if self.friends_now() >= most {
            return Err(NotAhead::Full);
        }
        self.brought_by.entry(key_id(by)).or_default().push(now);
        self.invited.insert(friend, now + FRIENDS_HOUR);
        Ok(())
    }

    /// `id` waits and was invited: before everybody nobody brought, while friends hold fewer places than they may.
    fn go_ahead(&mut self, id: KeyId, now: Instant) {
        if self.invited.get(&id).is_none_or(|until| *until <= now) || self.friends_now() >= self.friends_share() {
            return;
        }
        let Some((old, address)) = self.waiting.get(&id).filter(|w| w.spot.0 && w.turn.is_none()).map(|w| (w.spot, w.address)) else { return };
        let spot = self.last_spot(&address, false);
        self.invited.remove(&id);
        self.order.remove(&old);
        self.order.insert(spot, id);
        if let Some(w) = self.waiting.get_mut(&id) {
            (w.spot, w.brought) = (spot, true);
        }
    }

    pub fn people_inside(&self) -> usize {
        self.inside.len()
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
        let brought = self.waiting.get(&id).is_some_and(|w| w.brought);
        if let Some(w) = self.waiting.get(&id) {
            // Their round is served: whoever comes now stands behind those who waited in it.
            let served = &mut self.round[w.spot.0 as usize];
            *served = w.spot.1.max(*served);
        }
        self.leave_id(&id);
        let visitor = self.rules.who == Who::Visitors && tier < Tier::Verified;
        self.inside.insert(key.to_string(), Inside { id, address: Some(key_id(address)), staff, visitor, brought, at: Default::default(), there: now, asked: None, kept: None });
        Answer::In
    }

    /// Where `key` stands, taking a place at the end when they have none. Their app asks, so they can go in.
    pub fn ask(&mut self, key: &str, address: &str, tier: Tier, now: Instant) -> Answer {
        self.ask_from(key, address, tier, false, now)
    }

    /// [`Self::ask`], where the website may ask (`getting_app`), for somebody whose app has not asked yet.
    pub fn ask_from(&mut self, key: &str, address: &str, tier: Tier, getting_app: bool, now: Instant) -> Answer {
        if self.inside.contains_key(key) {
            return Answer::In;
        }
        self.sweep(now);
        if let Some(until) = self.allowed.closed_until {
            return Answer::Closed { until };
        }
        let id = key_id(key);
        let came_before = self.waiting.contains_key(&id);
        // Where visitors may come in, whoever lives here stands before all of them.
        let ahead = (self.rules.members_go_ahead && tier.known()) || (self.rules.who == Who::Visitors && tier >= Tier::Verified);
        if !came_before && !self.stand(id, key_id(address), ahead, now) {
            return Answer::Full;
        }
        if let Some(w) = self.waiting.get_mut(&id) {
            w.unverified = tier < Tier::Verified;
            // Once their app has asked it is there, whatever the website asks afterwards.
            w.getting_app = getting_app && (w.getting_app || !came_before);
        }
        self.look(id, now)
    }

    /// Where the holder of `ticket` stands. None: there is no such place (any more).
    pub fn ask_again(&mut self, ticket: &KeyId, now: Instant) -> Option<Answer> {
        self.sweep(now);
        let id = *self.tickets.get(ticket)?;
        if let Some(until) = self.allowed.closed_until {
            self.leave_id(&id);
            return Some(Answer::Closed { until });
        }
        if self.rules.who == Who::Nobody {
            self.leave_id(&id);
            return Some(Answer::Shut);
        }
        if self.rules.who == Who::Verified && self.waiting.get(&id).is_some_and(|w| w.unverified) {
            self.leave_id(&id);
            return Some(Answer::VerifiedOnly { owner: String::new(), asked: false, days: self.rules.asks_kept_days });
        }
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
        let kept = if !self.somebody_could_go_in() || self.people() == usize::MAX { 0 } else { self.people().saturating_sub(self.inside.len()) };
        (kept, self.inside.values().map(|i| i.id).chain(self.turns.iter().copied()).collect())
    }

    /// Whether anybody waits who could go in this moment. Whoever still gets the app needs no connection kept and puts
    /// nobody out of the world who does nothing in it: else one person with a slow download did both for an hour. The same goes for
    /// a visitor while visitors hold all the places they may: nobody who lives here leaves for them.
    fn somebody_could_go_in(&self) -> bool {
        let visitors_too = self.room_for_visitors() > 0;
        self.waiting.values().any(|w| !w.getting_app && (visitors_too || !self.is_visitor(w)))
    }

    /// Whether a visitor waits who could go in once another one leaves.
    fn a_visitor_waits(&self) -> bool {
        self.waiting.values().any(|w| !w.getting_app && self.is_visitor(w))
    }

    /// What Server Settings shows.
    pub fn status(&self) -> Value {
        let getting_app = self.waiting.values().filter(|w| w.getting_app).count();
        json!({ "rules": self.rules, "people_now": self.allowed.people, "room_now": self.room, "full": self.is_full, "in_world": self.inside.len(), "visitors": self.inside.values().filter(|i| i.visitor).count(), "waiting": self.waiting.len() - getting_app, "getting_app": getting_app, "freed": self.freed.len() })
    }

    fn look(&mut self, id: KeyId, now: Instant) -> Answer {
        self.go_ahead(id, now);
        let Some(me) = self.waiting.get(&id) else { return Answer::Full };
        let (spot, address, ticket) = (me.spot, me.address, me.ticket);
        let friend = (self.friends_share() > 0).then_some(me.brought);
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
        let mut free = self.people().saturating_sub(held);
        if self.is_visitor(&self.waiting[&id]) {
            free = free.min(self.room_for_visitors());
        }
        let share = self.share();
        let shut = |a: &KeyId| at.get(a).is_some_and(|n| *n >= share);
        // Who goes in before them: whoever is not away, and whose address may still send somebody.
        let (mut ahead, mut before) = (0, 0);
        for other in self.order.range(..spot).map(|(_, who)| &self.waiting[who]).filter(|w| w.turn.is_none()) {
            ahead += 1;
            if other.due >= now && !other.getting_app && !shut(&other.address) {
                before += 1;
            }
        }
        let shut_out = shut(&address);
        let here = &self.here[&address];
        let rank = here.iter().position(|w| *w == id).unwrap_or(0);
        let (place, of) = if shut_out { (rank + 1, here.len()) } else { (ahead + 1, self.waiting.len() - self.turns.len()) };
        let r = &self.rules;
        let app = Duration::from_secs(u64::from(r.app_minutes) * 60);
        if let Some(me) = self.waiting.get_mut(&id).filter(|me| me.getting_app && !shut_out && before < free) {
            let until = *me.next_until.get_or_insert(now + app);
            me.kept_until = until;
            return Answer::Next { seconds: until.saturating_duration_since(now).as_secs(), again_s: u64::from(r.ask_last_seconds), ticket };
        }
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
            let kept_until = if me.getting_app { me.next_until.unwrap_or(now + app) } else { now + kept };
            (me.due, me.kept_until) = (now + Duration::from_secs(again_s * 2 + 5), kept_until);
        }
        Answer::Wait { place: Place { place, of, again_s, minutes, address: shut_out, friend }, ticket }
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
        let spot = self.last_spot(&address, !ahead);
        self.put(id, spot, address, ticket, false, false, now);
        true
    }

    /// The last place for somebody from `address`: one round behind those of it who wait already, among whoever goes
    /// ahead or (`rest`) the others.
    fn last_spot(&mut self, address: &KeyId, rest: bool) -> Spot {
        let mine = self.here.get(address).into_iter().flatten().map(|w| self.waiting[w].spot).filter(|s| s.0 == rest).map(|s| s.1).max().unwrap_or(0);
        self.came += 1;
        (rest, mine.max(self.round[rest as usize]) + 1, self.came)
    }

    fn put(&mut self, id: KeyId, spot: Spot, address: KeyId, ticket: KeyId, brought: bool, getting_app: bool, now: Instant) {
        let minutes = if getting_app { self.rules.app_minutes } else { self.rules.kept_minutes };
        let kept_until = now + Duration::from_secs(u64::from(minutes) * 60);
        self.order.insert(spot, id);
        self.here.entry(address).or_default().push(id);
        self.tickets.insert(ticket, id);
        self.waiting.insert(id, Waiting { spot, address, ticket, due: now, kept_until, turn: None, turns: 0, brought, unverified: false, getting_app, next_until: None });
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
        self.invited.retain(|_, until| *until > now);
        self.brought_by.retain(|_, at| at.last().is_some_and(|last| now.saturating_duration_since(*last) < FRIENDS_HOUR));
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
                self.inside.insert(key.to_string(), Inside { id: key_id(key), address: None, staff: false, visitor: false, brought: false, at: *at, there: now, asked: None, kept: None });
                continue;
            };
            let far = |a: &[f32], b: &[f32], by: f32| a.iter().zip(b).any(|(a, b)| (a - b).abs() > by);
            if far(&i.at.0, &at.0, MOVED_M) || far(&i.at.1, &at.1, TURNED) {
                (i.at, i.there, i.asked) = (*at, now, None);
            }
        }
        let r = &self.rules;
        let (anybody, a_visitor) = (self.somebody_could_go_in(), self.a_visitor_waits());
        // While only visitors wait and hold all they may, only a visitor who does nothing leaves for one.
        let limit_for = |visitor: bool| [if anybody || (visitor && a_visitor) { r.idle_minutes_in_line } else { 0 }, r.idle_minutes_always].into_iter().filter(|m| *m > 0).min();
        let limits = [limit_for(false), limit_for(true)];
        let warning = Duration::from_secs(u64::from(r.idle_warning_seconds));
        let mut quiet = Vec::new();
        for (key, i) in self.inside.iter_mut().filter(|(_, i)| !i.staff) {
            let Some(limit) = limits[usize::from(i.visitor)] else {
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
        let all: Vec<_> = self.order.iter().map(|(spot, id)| (hex::encode(id), hex::encode(self.waiting[id].address), spot, hex::encode(self.waiting[id].ticket), self.waiting[id].brought, self.waiting[id].getting_app)).collect();
        if all.is_empty() { String::new() } else { json!(all).to_string() }
    }

    /// The line as it stood before this server restarted. Everybody has the usual minutes to ask again.
    fn restore(&mut self, places: &str, now: Instant) {
        let Ok(all) = serde_json::from_str::<Vec<(String, String, Spot, String, bool, bool)>>(places) else { return };
        let id = |s: &str| hex::decode(s).ok().and_then(|b| KeyId::try_from(b).ok());
        for (who, address, spot, ticket, brought, getting_app) in &all {
            if let (Some(who), Some(address), Some(ticket)) = (id(who), id(address), id(ticket)) {
                self.came = self.came.max(spot.2);
                self.put(who, *spot, address, ticket, *brought, *getting_app, now);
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

/// THE LOCK: what to tell `key` when the shared world is not for them (`Rules::who`). None: they may come in. Who is verified is the
/// rule of a channel for verified people (chat_access.rs), so moderators, admins and the owner may come in too, and a database that
/// does not answer keeps the door shut.
pub fn locked_out(state: &RelayState, key: &str) -> Option<Answer> {
    let who = state.line().rules.who;
    match who {
        Who::Everybody => None,
        Who::Visitors => super::visitors::sent_out(state, key),
        Who::Nobody => (!PostLevel::Mods.admits(rank_of(&state.db, key))).then_some(Answer::Shut),
        Who::Verified if ReadLevel::Verified.admits(rank_of(&state.db, key)) => None,
        Who::Verified => Some(verified_only(state, key)),
    }
}

/// What to tell `key` while being verified would change anything for them: they are not, and could ask to be. In the world of visitors
/// that is no lock, and says so.
pub fn unverified(state: &RelayState, key: &str) -> Option<Value> {
    let who = state.line().rules.who;
    if !matches!(who, Who::Verified | Who::Visitors) || ReadLevel::Verified.admits(rank_of(&state.db, key)) {
        return None;
    }
    let mut told = verified_only(state, key).json();
    if who == Who::Visitors {
        told["verified_only"] = json!(false);
        told["visitor"] = json!(true);
    }
    Some(told)
}

/// Who runs this server and whether `key` asked them to be let in, for whoever is not verified.
fn verified_only(state: &RelayState, key: &str) -> Answer {
    let asked = state.db.asks_in(key).unwrap_or(false);
    Answer::VerifiedOnly { owner: owner_name(state), asked, days: state.line().rules.asks_kept_days }
}

/// The name of whoever runs this server; empty where nobody with a name does.
pub fn owner_name(state: &RelayState) -> String {
    let owners = state.db.owner_keys().unwrap_or_default();
    owners.iter().find_map(|k| state.db.current_name_for_key(k).ok().flatten()).unwrap_or_default()
}

/// The lock before a `game_join`: true when `key` may not come in, which they are told; a place they had in line goes.
pub fn refuses_join(state: &RelayState, key: &str) -> bool {
    let Some(why) = locked_out(state, key) else { return false };
    state.line().leave(key);
    tell_answer(state, key, &why);
    true
}

/// The `game_*` messages of somebody who is NOT in the world that the lock lets by: the join, which answers for itself, leaving, and
/// what only reads (one's own home, ledger and list, the map). Everything else has to do with the world, so a new kind of
/// message is locked until it is named here.
const OUTSIDE_TOO: [&str; 10] = [
    "game_join", "game_leave", "game_home_request", "game_transport_list", "game_friends_homes", "game_fleet_ledger_request", "game_fleet_gives_request",
    "game_fleet_totals_request", "game_map_suns_request", "game_moves_request",
];

/// The lock for every other message about the shared world: true when nothing is done with it, because its sender is not in the
/// world and may not come in. Whoever is in it was let in, and is looked at again by [`badges_are_looked_at`].
pub fn refuses(state: &RelayState, key: &str, id: &KeyId, kind: &str) -> bool {
    if !kind.starts_with("game_") || OUTSIDE_TOO.contains(&kind) || state.game_world.crowd.walker(id).is_some() {
        return false;
    }
    let Some(why) = locked_out(state, key) else { return false };
    tell_answer(state, key, &why);
    true
}

/// Everybody in the world is asked for their badge again once in [`READ_EVERY_S`] seconds, a part of them each second: whoever has
/// none any more (taken away, or the lock was just turned on) leaves the world and is told why. Where visitors may come in, whoever
/// was verified meanwhile is one no more, and the other way round (visitors.rs).
pub async fn badges_are_looked_at(state: &Arc<RelayState>, second: u64) {
    if state.line().rules.who == Who::Everybody {
        return;
    }
    let of_now: Vec<String> = {
        let world = state.game_world.read().await;
        let players = world.entities.people().iter().filter(|(id, _)| **id % READ_EVERY_S == second % READ_EVERY_S);
        players.filter_map(|(_, e)| e.owner.clone()).collect()
    };
    for key in of_now {
        super::visitors::looked_at(state, &key).await;
        if let Some(why) = locked_out(state, &key) {
            tracing::info!("Game: somebody the shared world is not open to any more stepped out of it");
            super::handlers::msg_handlers::despawn_player_now(state, &key).await;
            tell_answer(state, &key, &why);
        }
    }
}

/// The door, for a `game_join`: true when `key` may go in. When not, they are told their place (`game_line`). The
/// caller holds the world, so nobody comes or goes in between.
pub fn let_in(state: &RelayState, world: &GameWorld, key: &str, (address, tier): (&str, Tier)) -> bool {
    if world.find_player_entity(key).is_some() {
        return true;
    }
    // Verified since their connection began: they are, from now on.
    let tier = if ReadLevel::Verified.admits(rank_of(&state.db, key)) { tier.max(Tier::Verified) } else { tier };
    let answer = state.line().enter(key, address, tier, Instant::now());
    if answer != Answer::In {
        tell_answer(state, key, &answer);
    }
    answer == Answer::In
}

/// `game_line`: where `key` stands.
pub(super) fn tell_answer(state: &RelayState, key: &str, answer: &Answer) {
    let mut place = answer.json();
    place["type"] = json!("game_line");
    tell(state, key, place);
}

/// `game_bring {id}`: `key` asks for the person of that short id to go ahead of the line, and is told whether they do.
pub fn bring(state: &RelayState, key: &str, asked: &Value) {
    let Some(friend) = asked["id"].as_str().and_then(humanity_protocol::did::parse_code).filter(|id| *id != key_id(key)) else { return };
    let said = state.line().bring(key, friend, Instant::now());
    tell(state, key, json!({ "type": "game_brought", "id": asked["id"], "why_not": said.err().map(NotAhead::word) }));
}

/// Whether somebody who comes into the world may bring friends ahead, for the welcome.
pub fn friends_ahead(state: &RelayState) -> bool {
    state.line().friends_share() > 0
}

/// Everybody in the shared world, for [`WorldLine::tick`].
fn present(world: &GameWorld) -> Present<'_> {
    world.entities.people().values().filter_map(|e| Some((e.owner.as_deref()?, (e.position, e.rotation)))).collect()
}

/// The line for as long as the server runs: once a second, whoever left or went quiet; every ten, the rules from
/// their file and the places into the database.
pub async fn run(state: Arc<RelayState>) {
    let places = state.db.get_state(PLACES_KEY).ok().flatten().unwrap_or_default();
    state.line().restore(&places, Instant::now());
    let mut kept = places;
    let mut room = Room::default();
    let mut every = tokio::time::interval(Duration::from_secs(1));
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    for second in 0u64.. {
        every.tick().await;
        if second % ROOM_EVERY_S == 0 {
            // (The line's lock is taken once and let go: two of it in one statement wait for each other for ever.)
            let (inside, rules) = {
                let line = state.line();
                (line.people_inside(), line.rules.clone())
            };
            let late = state.game_world.crowd.late(Duration::from_millis(rules.late_ms.into()));
            let most = room.looks(inside, late, &rules, Instant::now());
            let full = room.is_full(&rules, Instant::now());
            let was = {
                let mut line = state.line();
                line.room = Some(most);
                std::mem::replace(&mut line.is_full, full)
            };
            match (was, full) {
                (false, true) => tracing::info!("Shared world: full for now with {inside} people in it, {} of {} see the others late", late.late, late.of),
                (true, false) => tracing::info!("Shared world: room again, {inside} people in it"),
                _ => {}
            }
        }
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
        badges_are_looked_at(&state, second).await;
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
pub(super) fn tell(state: &RelayState, key: &str, message: Value) {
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
