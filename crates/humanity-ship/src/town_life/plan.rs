//! WHERE EVERYBODY IS AT A MOMENT (docs/design/crowd-simulation.md, "One town's day"; the reasons are in
//! mod.rs): each half hour's visits to a town square, worked out whole, one after another, each round
//! the ones before it.
//!
//! A VISIT is a line through space and time: from out of sight behind a door, over the floor to a place
//! or two, a while at each, and out by a door. Whoever is worked out next looks for a line that comes
//! within `TownDay::apart_m` of nobody's (`Book`): they come out a few seconds later, step round whoever
//! is in the way, wait for them to pass, or stop somewhere else. One who finds no way at all does not
//! come (`Block::turned_away`; the tests hold how few they are).
//!
//! TIME is `Rhythm`'s: real seconds since the game's clock began, so people walk at a person's pace
//! however fast the day goes round.

use super::ground::{flat, Ground, Spot};
use super::people::{is_free, on_a_round, person, Person};
use super::{mix, Dice, Errand, TownDay};
use crate::crowd_nav::path::{worked, Ways};
use glam::{Vec2, Vec3};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

/// How long a block of time is, seconds. No visit lasts longer.
pub const BLOCK_S: f64 = 1800.0;
const LONG: f32 = BLOCK_S as f32;
/// The fastest the game's clock may run with people about, game seconds a real second: past it an hour
/// is over before anybody has crossed the square.
pub const FASTEST: f64 = 120.0;
/// The shortest a stop is made when the clock runs fast, seconds.
const SHORTEST_STOP_S: f32 = 40.0;
/// The share of a block one of the crew's rounds lasts: the rest is their break.
const ROUND: f32 = 0.85;
/// How many places a party looks at before they try it all over, by another door, up to four times. Giving up sooner was tried on
/// 2027-01-01: with 5 after the first time the square held 4 people in a hundred fewer at 18:00 (82.3 on average and not 86.1, over
/// four seeds), for a tenth less work.
const PLACES: u32 = 14;
/// How long somebody turns over as they stop and start, seconds each side.
const TURN_S: f32 = 0.3;
/// Two bodies this far apart in height never meet, metres.
pub(super) const STOREY_M: f32 = 1.6;

/// How the game's day goes round in real time: `rate` game seconds a second, `day_s` game seconds a day,
/// and `ahead_h` how many hours of 24 the ship's own clock is ahead of the game's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rhythm {
    pub rate: f64,
    pub day_s: f64,
    pub ahead_h: f64,
}

impl Rhythm {
    /// The hour of the day at `t`, on a dial of 24 however many hours the game's day has.
    pub fn hour(&self, t: f64) -> f32 {
        let day = t * self.rate / self.day_s + self.ahead_h / 24.0;
        ((day - day.floor()) * 24.0) as f32
    }
    /// True when people can be about at all.
    pub fn walks(&self) -> bool {
        self.rate > 0.0 && self.rate <= FASTEST && self.day_s > 0.0
    }
    /// How long a stop of `minutes` of the day is, seconds.
    pub(super) fn stop_s(&self, minutes: f32) -> f32 {
        let whole = minutes * 60.0;
        (whole / (self.rate.max(1.0) as f32)).max(whole.min(SHORTEST_STOP_S))
    }
}

/// Where somebody is `t` seconds into their block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Key {
    pub t: f32,
    pub at: Vec3,
}

/// A while they stand, and which way they look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stand {
    pub from: f32,
    pub to: f32,
    pub face: Vec2,
    /// A place they came to, not a wait on the way.
    pub stop: bool,
}

/// One person's visit.
#[derive(Clone, Debug, PartialEq)]
pub struct Visit {
    pub id: u32,
    /// Which of `TownDay::errands` brings them.
    pub errand: usize,
    pub(super) keys: Vec<Key>,
    pub(super) stands: Vec<Stand>,
}

/// Somebody at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Here {
    pub id: u32,
    pub errand: usize,
    pub feet: Vec3,
    /// The way they face, level.
    pub face: Vec2,
    /// How fast they cross the floor, metres a second.
    pub pace: f32,
    /// They are at a place they came to.
    pub stopped: bool,
}

/// The visits that begin in one block of time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub visits: Vec<Visit>,
    /// How many people found no way through and did not come.
    pub turned_away: u32,
}

impl Visit {
    fn span(&self) -> (f32, f32) {
        (self.keys.first().map_or(0.0, |k| k.t), self.keys.last().map_or(0.0, |k| k.t))
    }

    fn at(&self, t: f32) -> Vec3 {
        let after = self.keys.partition_point(|k| k.t <= t);
        match (after.checked_sub(1).and_then(|i| self.keys.get(i)), self.keys.get(after)) {
            (Some(a), Some(b)) => a.at.lerp(b.at, (t - a.t) / (b.t - a.t)),
            (Some(only), None) | (None, Some(only)) => only.at,
            (None, None) => Vec3::ZERO,
        }
    }

    /// Where they are `t` seconds into the block; None before they come and after they go.
    pub fn here(&self, t: f32) -> Option<Here> {
        let (from, to) = self.span();
        if !(t >= from && t <= to) {
            return None;
        }
        let (before, after) = ((t - TURN_S).max(from), (t + TURN_S).min(to));
        let gone = flat(self.at(after) - self.at(before)) / (after - before).max(1e-3);
        let pace = gone.length();
        let walking = gone.normalize_or_zero();
        let stand = self.stands.iter().find(|s| t >= s.from - TURN_S && t <= s.to + TURN_S);
        let face = match stand {
            // From the way they walked to the way they look and back again, over the turn.
            Some(s) => {
                let w = (pace / 0.8).clamp(0.0, 1.0);
                let turned = s.face * (1.0 - w) + walking * w + s.face.perp() * (w * (1.0 - w));
                turned.normalize_or(s.face)
            }
            None => gone.normalize_or(Vec2::Y),
        };
        Some(Here { id: self.id, errand: self.errand, feet: self.at(t), face, pace, stopped: stand.is_some_and(|s| s.stop && t >= s.from && t <= s.to) })
    }
}

/// Everybody about at `t`, from the blocks that begin at `BLOCK_S` times each number.
pub fn people_at(blocks: &[(i64, Arc<Block>)], t: f64) -> Vec<Here> {
    blocks.iter().flat_map(|(n, block)| block.visits.iter().filter_map(move |v| v.here((t - *n as f64 * BLOCK_S) as f32))).collect()
}

/// The block that `t` is in.
pub fn block_of(t: f64) -> i64 {
    (t / BLOCK_S).floor() as i64
}

/// One town centre's people, worked out a block at a time as they are asked for.
pub struct Town {
    pub day: Arc<TownDay>,
    pub ground: Arc<Ground>,
    pub seed: u64,
    pub rhythm: Rhythm,
    groups: Vec<(f32, f32)>,
    /// The ways to everywhere from each place somebody comes in at or goes out from: every visit begins and ends at one.
    /// reuse: site: found with the town and as its ground was then; with the switch off every asking makes a new one.
    doors: Vec<Ways>,
    /// How long one of each errand's people is on the square, seconds.
    lasts_s: Vec<f32>,
    /// reuse: site: the blocks worked out so far, which the one switch empties before every asking
    /// (`Town::forget_all`, engine/town_life.rs). A block never changes: what it is made from is above.
    made_cache: BTreeMap<(usize, i64), Arc<Block>>,
}

impl Town {
    pub fn new(day: Arc<TownDay>, ground: Arc<Ground>, seed: u64, rhythm: Rhythm) -> Town {
        let groups = day.groups();
        let mut ends: Vec<Vec2> = Vec::new();
        for p in ground.ways.iter().flatten().flat_map(|w| [w.come.last(), w.go.first()]).flatten().map(|p| flat(*p)) {
            if !ends.contains(&p) {
                ends.push(p);
            }
        }
        let doors = ends.into_iter().filter_map(|p| ground.ways_from(p)).collect();
        let mut town = Town { day, ground, seed, rhythm, groups, doors, lasts_s: Vec::new(), made_cache: BTreeMap::new() };
        town.lasts_s = (0..town.day.errands.len()).map(|e| town.lasts(e)).collect();
        town
    }

    /// The blocks that hold everybody of the first `groups` groups from `t` to a block later.
    pub fn around(&mut self, groups: usize, t: f64) -> Vec<(i64, Arc<Block>)> {
        self.in_turn(groups, t, &|| true, &mut |_, _| ()).unwrap_or_default()
    }

    /// `around`, whoever is wanted first before the others: `tell` hears each group's people of this half hour as soon as they are
    /// worked out, with those of the groups before it and how many groups that is. Those of the next half hour come last. None
    /// when `go_on` said no, asked before every visit; what was worked out by then is kept for the next asking.
    ///
    /// The first group of this half hour needs two or three blocks, all of it together one or two dozen (`block`), and until
    /// 2027-01-01 nobody was seen before the last of them was done.
    pub fn in_turn(&mut self, groups: usize, t: f64, go_on: &dyn Fn() -> bool, tell: &mut dyn FnMut(usize, &[(i64, Arc<Block>)])) -> Option<Vec<(i64, Arc<Block>)>> {
        let (n, groups) = (block_of(t), groups.min(self.groups.len()));
        let mut all = Vec::new();
        for g in 0..groups {
            for m in [n - 1, n] {
                all.push((m, self.block_while(g, m, go_on)?));
            }
            tell(g + 1, &all);
        }
        for g in 0..groups {
            all.push((n + 1, self.block_while(g, n + 1, go_on)?));
        }
        Some(all)
    }

    /// The visits of group `g` that begin in block `n`. The even blocks need only the groups before
    /// theirs, the odd ones their two neighbours as well, so whichever is asked for first comes out the same.
    pub fn block(&mut self, g: usize, n: i64) -> Arc<Block> {
        self.block_while(g, n, &|| true).unwrap_or_default()
    }

    /// `block`, given up as soon as `go_on` says no: it is asked before every visit.
    pub fn block_while(&mut self, g: usize, n: i64, go_on: &dyn Fn() -> bool) -> Option<Arc<Block>> {
        if let Some(made) = self.made_cache.get(&(g, n)) {
            return Some(made.clone());
        }
        let mut book = Book::new(self.day.apart_m);
        for lower in 0..g {
            for m in n - 1..=n + 1 {
                let near = self.block_while(lower, m, go_on)?;
                book.enter_block(&near, (m - n) as f32 * LONG);
            }
        }
        if n.rem_euclid(2) == 1 {
            for m in [n - 1, n + 1] {
                let near = self.block_while(g, m, go_on)?;
                book.enter_block(&near, (m - n) as f32 * LONG);
            }
        }
        let made = Arc::new(self.plan(g, n, book, go_on)?);
        self.made_cache.insert((g, n), made.clone());
        Some(made)
    }

    /// The shortest walk from `a` to `b` (`Ground::walk`). Most begin or end at a door, whose ways are all known.
    fn walk(&self, a: Vec2, b: Vec2) -> Option<Vec<Vec2>> {
        if let Some(door) = self.doors.iter().find(|d| d.from == a) {
            return self.ground.walk_by(door, b);
        }
        if let Some(door) = self.doors.iter().find(|d| d.from == b) {
            return self.ground.walk_by(door, a).map(|p| p.into_iter().rev().collect());
        }
        self.ground.walk(a, b)
    }

    /// Let go of the blocks long over at `t`.
    pub fn forget_before(&mut self, t: f64) {
        let n = block_of(t) - 8;
        self.made_cache.retain(|k, _| k.1 >= n);
    }

    /// Let go of every block: the next is worked out from the start again.
    pub fn forget_all(&mut self) {
        self.made_cache.clear();
    }

    /// How long one of errand `e`'s people is on the square on the average: their stops, and the walk to
    /// them and away.
    fn lasts(&self, e: usize) -> f32 {
        let errand = &self.day.errands[e];
        let ground = &self.ground;
        let pace = (errand.pace.0 + errand.pace.1) * 0.5;
        let middle = Vec2::new((ground.square.min.0 + ground.square.max.0) * 0.5, (ground.square.min.1 + ground.square.max.1) * 0.5);
        let middle = ground.spots.iter().flatten().map(|s| s.at).min_by(|a, b| a.distance(middle).total_cmp(&b.distance(middle))).unwrap_or(middle);
        let walk = |points: &[Vec3]| ground.metres_on_the_square(points) / pace;
        let between = |a: Vec2, b: Vec2| -> Vec<Vec3> { self.walk(a, b).unwrap_or_default().into_iter().map(|p| Vec3::new(p.x, 0.0, p.y)).collect() };
        let way = |id: &str| self.day.ways_in.iter().position(|w| w.id == id).and_then(|i| ground.ways[i].as_ref());
        let stops = (errand.stops.0 + errand.stops.1) as f32 * 0.5;
        let (mut sum, mut weight) = (0.0, 0.0);
        for (from, wf) in &errand.from {
            for (to, wt) in &errand.to {
                let (Some(a), Some(b), true) = (way(from), way(to), stops > 0.0 || from != to) else { continue };
                let (Some(start), Some(end)) = (a.come.last(), b.go.first()) else { continue };
                let on = if stops > 0.0 { walk(&between(flat(*start), middle)) + walk(&between(middle, flat(*end))) } else { walk(&between(flat(*start), flat(*end))) };
                sum += (walk(&a.come) + on + walk(&b.go)) * wf * wt;
                weight += wf * wt;
            }
        }
        let walks = if weight > 0.0 { sum / weight } else { 30.0 };
        // Between two stops they go some way across it.
        let stay = (self.rhythm.stop_s(errand.takes_min.0) + self.rhythm.stop_s(errand.takes_min.1)) * 0.5;
        (walks + stops * stay + (stops - 1.0).max(0.0) * 12.0 / pace).max(1.0)
    }

    /// Who comes in block `n`, when, and for what: the longest stays first, for a place to stand is harder
    /// to find than a way past.
    fn asks(&self, g: usize, n: i64) -> Vec<Ask> {
        let (from, to) = self.groups[g];
        let start = n as f64 * BLOCK_S;
        let here = |e: &Errand, s: f32| e.here[(self.rhythm.hour(start + f64::from(s)) as usize).min(23)];
        let salt = |e: usize, k: u64| mix(self.seed, &[g as u64, n as u64, e as u64, k]);
        let mut out = Vec::new();
        for (e, errand) in self.day.errands.iter().enumerate() {
            if errand.rounds {
                // The crew at work are as many at every level, so they come with the first.
                let crew = if g == 0 { here(errand, 0.0).round() as u32 } else { 0 };
                for k in 0..crew {
                    // Each has a break of their own, the same every half hour.
                    let off = (0.618_034 * e as f32 + 0.381_966 * k as f32).fract();
                    out.push(Ask { errand: e, start: off * (LONG - 1.0), seed: salt(e, u64::from(k)), party: 1, round: Some(k) });
                }
                continue;
            }
            let party = (errand.together.0 + errand.together.1) as f32 * 0.5;
            let rate = |s: f32| here(errand, s) * (to - from) / (self.lasts_s[e] * party);
            // How many parties by each minute of the block, and from that the moment of each.
            const MINUTES: usize = (BLOCK_S / 60.0) as usize;
            let mut by = [0.0f32; MINUTES + 1];
            for m in 0..MINUTES {
                by[m + 1] = by[m] + rate(m as f32 * 60.0 + 30.0) * 60.0;
            }
            let first = Dice(salt(e, u64::MAX)).unit();
            let mut k = 0u32;
            while k as f32 + first < by[MINUTES] {
                let mut dice = Dice(salt(e, u64::from(k)));
                let nth = (k as f32 + first + (dice.unit() - 0.5) * 0.9).clamp(0.0, by[MINUTES]);
                let m = by.partition_point(|b| *b <= nth).clamp(1, MINUTES);
                let part = if by[m] > by[m - 1] { (nth - by[m - 1]) / (by[m] - by[m - 1]) } else { 0.0 };
                let start = ((m as f32 - 1.0 + part.clamp(0.0, 1.0)) * 60.0).min(LONG - 1.0);
                out.push(Ask { errand: e, start, seed: dice.0, party: dice.whole(errand.together), round: None });
                k += 1;
            }
        }
        let long = |a: &Ask| {
            let e = &self.day.errands[a.errand];
            if a.round.is_some() { f32::INFINITY } else { e.takes_min.1 * e.stops.1 as f32 }
        };
        out.sort_by(|a, b| long(b).total_cmp(&long(a)).then(a.start.total_cmp(&b.start)).then(a.errand.cmp(&b.errand)).then(a.seed.cmp(&b.seed)));
        out
    }

    /// The people of group `g` who can come in block `n`, in the order they are taken: half of them for
    /// the even blocks and half for the odd, so nobody is wanted in two places, and those up and off
    /// work first.
    fn who_can_come(&self, g: usize, n: i64) -> VecDeque<Person> {
        let (from, to) = self.groups[g];
        let of = |people: f32| (self.day.people as f32 * people) as u32;
        let ids = (of(from)..of(to)).filter(|id| i64::from(id % 2) == n.rem_euclid(2));
        let hour = self.rhythm.hour((n as f64 + 0.5) * BLOCK_S);
        let mut all: Vec<(bool, u64, Person)> = ids
            .map(|id| {
                let who = person(&self.day, self.seed, id);
                (!is_free(&self.day, &who, hour), mix(self.seed, &[5, n as u64, u64::from(id)]), who)
            })
            .collect();
        all.sort_unstable_by_key(|p| (p.0, p.1, p.2.id));
        all.into_iter().map(|p| p.2).collect()
    }

    fn plan(&self, g: usize, n: i64, book: Book, go_on: &dyn Fn() -> bool) -> Option<Block> {
        let mut out = Block::default();
        let mut people = self.who_can_come(g, n);
        let mut planner = Planner { town: self, book };
        for ask in self.asks(g, n) {
            if !go_on() {
                return None;
            }
            let party: Vec<Person> = match ask.round {
                Some(k) => {
                    let hour = self.rhythm.hour(n as f64 * BLOCK_S + f64::from(ask.start));
                    vec![person(&self.day, self.seed, on_a_round(&self.day, ask.errand, k, hour))]
                }
                None => (0..ask.party).filter_map(|_| people.pop_front()).collect(),
            };
            if party.is_empty() {
                out.turned_away += ask.party;
                continue;
            }
            match (0..4).find_map(|attempt| planner.visit(&ask, &party, attempt)) {
                Some(visits) => out.visits.extend(visits),
                None => {
                    out.turned_away += party.len() as u32;
                    // They stayed at home, so they can come later.
                    if ask.round.is_none() {
                        people.extend(party);
                    }
                }
            }
        }
        Some(out)
    }
}

/// A visit that is wanted.
#[derive(Clone, Copy, Debug)]
struct Ask {
    errand: usize,
    /// When they set out, seconds into the block.
    start: f32,
    seed: u64,
    party: u32,
    /// The crew's: which of the errand's rounds.
    round: Option<u32>,
}

// ---- THE BOOK: where everybody already is ----

/// A straight piece of somebody's line.
#[derive(Clone, Copy, Debug)]
struct Seg {
    who: u32,
    a: Key,
    b: Key,
}

/// Somebody in the way: when, and where both are then.
#[derive(Clone, Copy, Debug)]
struct Hit {
    t: f32,
    me: Vec3,
    them: Vec3,
    their_way: Vec2,
}

/// Everybody's lines so far, by when and where, to find the few near one of them.
struct Book {
    apart: f32,
    segs: Vec<Seg>,
    /// The pieces in each 8 seconds of each 6 m square. Only looked up, never gone through in order.
    cells: HashMap<u64, Vec<u32>>,
    people: u32,
}

const CELL_S: f32 = 8.0;
const CELL_M: f32 = 6.0;

impl Book {
    fn new(apart: f32) -> Book {
        Book { apart, segs: Vec::new(), cells: HashMap::new(), people: 0 }
    }

    /// A number of their own for somebody about to be entered.
    fn newcomer(&mut self) -> u32 {
        self.people += 1;
        self.people
    }

    /// The cells the piece is in, with `grow` metres round it.
    fn cells_of(s: &Seg, grow: f32) -> impl Iterator<Item = u64> {
        let place = |v: f32| ((v / CELL_M).floor() + 512.0).clamp(0.0, 1023.0) as u64;
        let when = |t: f32| (t / CELL_S).floor().max(0.0) as u64;
        let (x0, x1) = (place(s.a.at.x.min(s.b.at.x) - grow), place(s.a.at.x.max(s.b.at.x) + grow));
        let (z0, z1) = (place(s.a.at.z.min(s.b.at.z) - grow), place(s.a.at.z.max(s.b.at.z) + grow));
        (when(s.a.t)..=when(s.b.t)).flat_map(move |t| (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| t << 20 | x << 10 | z)))
    }

    fn enter(&mut self, who: u32, keys: &[Key]) {
        for ab in keys.windows(2) {
            let seg = Seg { who, a: ab[0], b: ab[1] };
            // Over before the block begins, or after everybody who begins in it has gone.
            if seg.b.t < 0.0 || seg.a.t > 2.0 * LONG {
                continue;
            }
            let i = self.segs.len() as u32;
            for c in Self::cells_of(&seg, 0.0) {
                self.cells.entry(c).or_default().push(i);
            }
            self.segs.push(seg);
        }
    }

    fn enter_block(&mut self, block: &Block, off: f32) {
        for v in &block.visits {
            let who = self.newcomer();
            let keys: Vec<Key> = v.keys.iter().map(|k| Key { t: k.t + off, at: k.at }).collect();
            self.enter(who, &keys);
        }
    }

    /// Take out all that was entered since the book held `len` pieces.
    fn back_to(&mut self, len: usize) {
        while self.segs.len() > len {
            let Some(seg) = self.segs.pop() else { return };
            for c in Self::cells_of(&seg, 0.0) {
                if let Some(list) = self.cells.get_mut(&c) {
                    list.pop();
                }
            }
        }
    }

    /// The first time somebody comes too near to `who` on the piece from `a` to `b`.
    fn hit(&self, who: u32, a: Key, b: Key) -> Option<Hit> {
        let mine = Seg { who, a, b };
        let mut first: Option<Hit> = None;
        for c in Self::cells_of(&mine, self.apart) {
            let near = self.cells.get(&c).map_or(&[][..], |n| n.as_slice());
            worked(near.len());
            for i in near {
                let s = &self.segs[*i as usize];
                if s.who == who {
                    continue;
                }
                if let Some(h) = meet(&mine, s, self.apart) {
                    if first.as_ref().is_none_or(|f| h.t < f.t) {
                        first = Some(h);
                    }
                }
            }
        }
        first
    }
}

/// When and where two pieces come nearest, if that is nearer than `apart`.
fn meet(mine: &Seg, theirs: &Seg, apart: f32) -> Option<Hit> {
    let (t0, t1) = (mine.a.t.max(theirs.a.t), mine.b.t.min(theirs.b.t));
    if t0 > t1 {
        return None;
    }
    let at = |s: &Seg, t: f32| if s.b.t > s.a.t { s.a.at.lerp(s.b.at, ((t - s.a.t) / (s.b.t - s.a.t)).clamp(0.0, 1.0)) } else { s.a.at };
    let (r0, r1) = (at(theirs, t0) - at(mine, t0), at(theirs, t1) - at(mine, t1));
    let (f0, f1) = (flat(r0), flat(r1));
    let along = f1 - f0;
    let k = if along.length_squared() > 1e-9 { (-f0.dot(along) / along.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    if (f0 + along * k).length_squared() >= apart * apart || (r0.y + (r1.y - r0.y) * k).abs() > STOREY_M {
        return None;
    }
    let t = t0 + (t1 - t0) * k;
    let their_way = if theirs.b.t > theirs.a.t { flat(theirs.b.at - theirs.a.at) / (theirs.b.t - theirs.a.t) } else { Vec2::ZERO };
    Some(Hit { t, me: at(mine, t), them: at(theirs, t), their_way })
}

// ---- THE PLANNER: a visit round everybody in the book ----

/// A point of a walk: how long they wait there, and whether it is one of a way in's own (a stair, a
/// narrow door), which nobody steps off.
#[derive(Clone, Copy, Debug)]
struct Point {
    at: Vec3,
    wait: f32,
    fixed: bool,
}

/// Somebody part way through working out their visit.
#[derive(Clone, Debug)]
struct Walker {
    who: u32,
    keys: Vec<Key>,
    stands: Vec<Stand>,
    /// The way back off the wall they stand by.
    off: Option<Vec2>,
}

impl Walker {
    fn at(&self) -> Option<Key> {
        self.keys.last().copied()
    }
}

/// The delays tried before setting out: behind a door nobody sees them, on the square they stand on.
const COMING_S: [f32; 9] = [0.0, 1.5, 3.0, 5.0, 8.0, 12.0, 18.0, 26.0, 40.0];
const LEAVING_S: [f32; 7] = [0.0, 1.0, 2.5, 5.0, 9.0, 15.0, 24.0];
/// How many times one walk is mended before another is tried.
const MENDS: usize = 16;
/// How far before and after somebody in the way a walk goes round them, metres.
const ROUND_M: f32 = 1.5;

struct Planner<'a> {
    town: &'a Town,
    book: Book,
}

/// Where a party goes next.
struct Goal {
    /// Where each stands, and the way they look there.
    places: Vec<(Vec2, Vec2)>,
    /// What it is beside.
    toward: Option<Vec2>,
}

impl Planner<'_> {
    /// The party's visit, or None when this try finds no way; the book then holds what it held.
    fn visit(&mut self, ask: &Ask, party: &[Person], attempt: u64) -> Option<Vec<Visit>> {
        let (held, people) = (self.book.segs.len(), self.book.people);
        let made = self.try_visit(ask, party, attempt);
        if made.is_none() {
            self.book.back_to(held);
            self.book.people = people;
        }
        made
    }

    fn try_visit(&mut self, ask: &Ask, party: &[Person], attempt: u64) -> Option<Vec<Visit>> {
        let town = self.town;
        let errand = &town.day.errands[ask.errand];
        let mut dice = Dice(mix(ask.seed, &[attempt]));
        let from = self.a_way(&errand.from, None, &mut dice)?;
        let come: &[Vec3] = &town.ground.ways[from].as_ref()?.come;
        let pace = errand.pace.0 + (errand.pace.1 - errand.pace.0) * party.iter().map(|p| p.quick).fold(1.0, f32::min);
        let stops = if ask.round.is_some() { errand.stops.1 } else { dice.whole(errand.stops) };
        let until = ask.start + LONG * ROUND;
        let mut stays: Vec<f32> = (0..stops).map(|_| town.rhythm.stop_s(dice.between(errand.takes_min))).collect();
        if ask.round.is_none() {
            // All of it, the walks too, inside one block of time.
            let most = LONG - 300.0;
            let all: f32 = stays.iter().sum();
            stays.iter_mut().for_each(|s| *s *= (most / all.max(1.0)).min(1.0));
        }
        let mut walkers: Vec<Walker> = party.iter().map(|_| Walker { who: self.book.newcomer(), keys: Vec::new(), stands: Vec::new(), off: None }).collect();
        let lane = dice.between((0.05, 0.6));
        for mut stay in stays {
            let start = walkers[0].at().map_or(ask.start, |k| k.t);
            if ask.round.is_some() {
                if start + 20.0 > until {
                    break;
                }
                stay = stay.min(until - start);
            }
            if !self.go_and_stop(&mut walkers, errand, ask, (come, start, pace, lane, stay), &mut dice) {
                if walkers[0].keys.is_empty() {
                    return None;
                }
                // A visitor goes on their way; the crew look for the next thing to do.
                if ask.round.is_none() {
                    break;
                }
            }
        }
        // Out again, another way if the first is not to be had.
        for _ in 0..3 {
            let not = (stops == 0).then_some(from);
            let out = self.a_way(&errand.to, not, &mut dice)?;
            let go: &[Vec3] = &town.ground.ways[out].as_ref()?.go;
            let (held, before) = (self.book.segs.len(), walkers.clone());
            let gone = (0..walkers.len()).all(|j| self.walk_to(&mut walkers[j], j, (come, ask.start, pace, lane), flat(go[0]), None, go));
            if gone && walkers.iter().all(|w| w.at().is_some_and(|k| k.t < 2.0 * LONG - 1.0)) {
                return Some(walkers.into_iter().zip(party).map(|(w, p)| Visit { id: p.id, errand: ask.errand, keys: w.keys, stands: w.stands }).collect());
            }
            self.book.back_to(held);
            walkers = before;
        }
        None
    }

    /// One of the ways in `list` that leads onto this square, by its weight.
    fn a_way(&self, list: &[(String, f32)], not: Option<usize>, dice: &mut Dice) -> Option<usize> {
        let ways: Vec<(usize, f32)> = list
            .iter()
            .filter_map(|(id, w)| self.town.day.ways_in.iter().position(|x| x.id == *id).map(|i| (i, *w)))
            .filter(|(i, _)| Some(*i) != not && self.town.ground.ways[*i].is_some())
            .collect();
        dice.weighted(ways.iter().map(|w| w.1)).map(|k| ways[k].0)
    }

    /// A place for a party of `n`, by the errand's weights: where each of them stands and looks.
    fn a_place(&self, errand: &Errand, n: usize, working: bool, dice: &mut Dice) -> Option<Goal> {
        let ground = &self.town.ground;
        let kinds: Vec<(&[Spot], f32)> = errand.at.iter().filter_map(|(id, w)| self.town.day.places.iter().position(|p| p.id == *id).map(|i| (ground.spots[i].as_slice(), *w))).filter(|k| !k.0.is_empty()).collect();
        let spots = kinds[dice.weighted(kinds.iter().map(|k| k.1))?].0;
        let spot = spots[dice.whole((0, spots.len() as u32 - 1)) as usize];
        let turn = |a: f32| {
            let (s, c) = crate::det_math::sin_cos(a * std::f32::consts::TAU);
            Vec2::new(c, s)
        };
        let places: Vec<(Vec2, Vec2)> = match spot.toward {
            // Side by side along it, looking out over the square, or at it when it is what they work on.
            Some(toward) => {
                let look = if working { toward } else { -toward };
                (0..n).map(|j| (spot.at + toward.perp() * ((j as f32 - (n as f32 - 1.0) * 0.5) * 0.75), look)).collect()
            }
            None if n < 2 => vec![(spot.at, turn(dice.unit()))],
            // In a ring, looking at each other.
            None => {
                let round = 0.24 + 0.14 * n as f32;
                let first = dice.unit();
                (0..n).map(|j| turn(first + j as f32 / n as f32)).map(|d| (spot.at + d * round, -d)).collect()
            }
        };
        places.iter().all(|p| ground.open(p.0) && ground.square.contains(p.0.x, p.0.y) && !ground.in_a_door(p.0)).then_some(Goal { places, toward: spot.toward })
    }

    /// The party's walk to a place and their while there. False when no place was to be had, and nothing
    /// has changed then.
    fn go_and_stop(&mut self, walkers: &mut Vec<Walker>, errand: &Errand, ask: &Ask, (come, start, pace, lane, stay): (&[Vec3], f32, f32, f32, f32), dice: &mut Dice) -> bool {
        let here = walkers[0].at().map(|k| flat(k.at)).or(come.last().map(|p| flat(*p)));
        for _ in 0..PLACES {
            let Some(goal) = self.a_place(errand, walkers.len(), ask.round.is_some(), dice) else { continue };
            // Not a place somebody will walk through meanwhile, as near as can be told before the walk.
            let about = start + here.map_or(0.0, |h| h.distance(goal.places[0].0)) / pace + 5.0;
            if goal.places.iter().zip(walkers.iter()).any(|(p, w)| self.free_until(w.who, p.0, about, about + stay * 0.6).is_some()) {
                continue;
            }
            let (held, before) = (self.book.segs.len(), walkers.clone());
            let there = (0..walkers.len()).all(|j| self.walk_to(&mut walkers[j], j, (come, start, pace, lane), goal.places[j].0, goal.toward, &[]));
            let last = walkers.iter().filter_map(|w| w.at()).map(|k| k.t).fold(0.0, f32::max);
            let mut leave = last + stay;
            if there {
                for (w, p) in walkers.iter().zip(&goal.places) {
                    let from = w.at().map_or(last, |k| k.t);
                    if let Some(t) = self.free_until(w.who, p.0, from, leave) {
                        leave = leave.min(t - 1.0);
                    }
                }
            }
            if there && leave >= last + stay * 0.6 {
                for (w, p) in walkers.iter_mut().zip(&goal.places) {
                    self.stand(w, leave, p.1, true);
                }
                return true;
            }
            self.book.back_to(held);
            *walkers = before;
        }
        false
    }

    /// When somebody first comes too near to a body standing at `at` from `from` to `to`; None if nobody.
    fn free_until(&self, who: u32, at: Vec2, from: f32, to: f32) -> Option<f32> {
        let at = Vec3::new(at.x, 0.0, at.y);
        self.book.hit(who, Key { t: from, at }, Key { t: to, at }).map(|h| h.t)
    }

    /// `w` stands where they are until `to`.
    fn stand(&mut self, w: &mut Walker, to: f32, face: Vec2, stop: bool) {
        let Some(k) = w.at().filter(|k| to > k.t) else { return };
        let end = Key { t: to, at: k.at };
        self.book.enter(w.who, &[k, end]);
        w.keys.push(end);
        match w.stands.last_mut().filter(|s| s.to >= k.t && s.stop == stop) {
            Some(s) => s.to = to,
            None => w.stands.push(Stand { from: k.t, to, face, stop }),
        }
    }

    /// Walk `w`, the `j`th of their party, from where they are (or in by `come`) to `to`, and on out by
    /// `go` when it is given. False when there is no way, and nothing has changed then.
    fn walk_to(&mut self, w: &mut Walker, j: usize, (come, start, pace, lane): (&[Vec3], f32, f32, f32), to: Vec2, toward: Option<Vec2>, go: &[Vec3]) -> bool {
        let town = self.town;
        let ground = &town.ground;
        let lag = j as f32 * 1.1 / pace;
        let (from, setting_out) = match w.at() {
            Some(k) => (flat(k.at), k.t),
            None => (come.last().map_or(to, |p| flat(*p)), start),
        };
        let lane = lane + (j % 2) as f32 * 0.35;
        let on = ground.step_off(to, toward);
        let Some(middle) = self.route(w.off.unwrap_or(from), on.unwrap_or(to), lane) else { return false };
        let free = |p: Vec2| Point { at: Vec3::new(p.x, 0.0, p.y), wait: 0.0, fixed: false };
        let fixed = |p: &Vec3| Point { at: *p, wait: 0.0, fixed: true };
        let mut points: Vec<Point> = Vec::new();
        if w.keys.is_empty() {
            points.extend(come[..come.len().saturating_sub(1)].iter().map(fixed));
        }
        points.extend(w.off.map(|_| free(from)));
        points.extend(middle.into_iter().map(free));
        points.extend(on.map(|_| free(to)));
        points.extend(go.iter().skip(1).map(fixed));

        let coming = w.keys.is_empty();
        let mut told = None;
        for wait in if coming { &COMING_S[..] } else { &LEAVING_S[..] } {
            let set_out = setting_out + lag + wait;
            // On the square they stand there till then, and may be in the way.
            if !coming && self.free_until(w.who, from, setting_out, set_out).is_some() {
                return false;
            }
            told = self.mended(w.who, points.clone(), set_out, pace).map(|p| (p, set_out));
            if told.is_some() {
                break;
            }
        }
        let Some((points, set_out)) = told else { return false };
        if !coming {
            let (face, stop) = w.stands.last().map_or((Vec2::Y, false), |s| (s.face, s.stop));
            self.stand(w, set_out, face, stop);
        }
        let keys = self.lay(&points, set_out, pace);
        self.book.enter(w.who, &keys.iter().map(|k| k.0).collect::<Vec<_>>());
        for ab in keys.windows(2).filter(|ab| ab[0].0.at == ab[1].0.at) {
            // A wait on the way: they look where they are going.
            let next = points[ab[0].1 + 1..].iter().map(|p| flat(p.at - ab[0].0.at)).find(|d| d.length_squared() > 1e-4).unwrap_or(Vec2::Y);
            w.stands.push(Stand { from: ab[0].0.t, to: ab[1].0.t, face: next.normalize_or(Vec2::Y), stop: false });
        }
        let skip = usize::from(!w.keys.is_empty());
        w.keys.extend(keys.into_iter().skip(skip).map(|k| k.0));
        w.off = on;
        true
    }

    /// The way from `a` to `b` over the floor, keeping `lane` metres to the right of the shortest line
    /// where there is room, its corners cut: two people who meet head on pass each other, and a hundred
    /// do not walk in one another's steps.
    fn route(&self, a: Vec2, b: Vec2, lane: f32) -> Option<Vec<Vec2>> {
        let ground = &self.town.ground;
        let corners = self.town.walk(a, b)?;
        let mut line = vec![*corners.first()?];
        for ab in corners.windows(2) {
            let n = (ab[0].distance(ab[1]) / 3.0).ceil().max(1.0) as u32;
            line.extend((1..=n).map(|i| ab[0].lerp(ab[1], i as f32 / n as f32)));
        }
        let last = line.len() - 1;
        let mut kept: Vec<Vec2> = (0..line.len())
            .map(|i| {
                if i == 0 || i == last {
                    return line[i];
                }
                let right = (line[i + 1] - line[i - 1]).normalize_or_zero().perp();
                [1.0, 0.7, 0.4].iter().map(|k| line[i] + right * (lane * k)).find(|p| ground.open(*p)).unwrap_or(line[i])
            })
            .collect();
        for _ in 0..3 {
            for i in 0..last {
                if !ground.clear(kept[i], kept[i + 1]) {
                    kept[i] = line[i];
                    kept[i + 1] = line[i + 1];
                }
            }
        }
        if (0..last).any(|i| (kept[i] != line[i] || kept[i + 1] != line[i + 1]) && !ground.clear(kept[i], kept[i + 1])) {
            kept = line;
        }
        let mut out = vec![kept[0]];
        for i in 1..last {
            let (into, on) = (kept[i] - kept[i - 1], kept[i + 1] - kept[i]);
            let (li, lo) = (into.length(), on.length());
            let turns = li > 0.2 && lo > 0.2 && into.dot(on) < 0.94 * li * lo;
            let (p, q) = (kept[i] - into / li.max(1e-6) * (li * 0.4).min(0.45), kept[i] + on / lo.max(1e-6) * (lo * 0.4).min(0.45));
            if turns && ground.clear(p, q) {
                out.extend([p, q]);
            } else {
                out.push(kept[i]);
            }
        }
        out.extend((last > 0).then(|| kept[last]));
        Some(out)
    }

    /// When somebody walking `points` from `t` is at each, with the point it belongs to; a wait gives two.
    fn lay(&self, points: &[Point], mut t: f32, pace: f32) -> Vec<(Key, usize)> {
        let mut out: Vec<(Key, usize)> = Vec::with_capacity(points.len() + 2);
        for (i, p) in points.iter().enumerate() {
            if let Some((k, _)) = out.last() {
                let step = p.at - k.at;
                let long = step.length();
                if long < 1e-4 && p.wait <= 0.0 {
                    continue;
                }
                t += long / if step.y.abs() > 0.02 { pace * self.town.day.stair_pace } else { pace };
            }
            out.push((Key { t, at: p.at }, i));
            if p.wait > 0.0 {
                t += p.wait;
                out.push((Key { t, at: p.at }, i));
            }
        }
        out
    }

    /// The first of everybody in the way of those keys, and the two points its piece is between.
    fn first_hit(&self, who: u32, keys: &[(Key, usize)], after: f32) -> Option<(Hit, usize, usize)> {
        keys.windows(2).filter(|ab| ab[1].0.t >= after).find_map(|ab| self.book.hit(who, ab[0].0, ab[1].0).map(|h| (h, ab[0].1, ab[1].1)))
    }

    /// `points` from `t`, mended until nobody is in the way: a step round whoever is, or a wait for them
    /// to pass, whichever gets farther for less. None when it cannot be.
    fn mended(&self, who: u32, mut points: Vec<Point>, t: f32, pace: f32) -> Option<Vec<Point>> {
        let ground = &self.town.ground;
        // What is before this was looked at already and has not moved.
        let mut after = f32::NEG_INFINITY;
        for _ in 0..MENDS {
            let keys = self.lay(&points, t, pace);
            let Some((hit, p, q)) = self.first_hit(who, &keys, after) else { return Some(points) };
            if p == q {
                // Somebody walks into them where they already wait.
                return None;
            }
            let ends = keys.last().map_or(t, |k| k.0.t);
            // When they leave point `i`: all that is mended after it happens later, and is looked at from then.
            let leaves = |i: usize| keys.iter().rev().find(|k| k.1 <= i).map_or(f32::NEG_INFINITY, |k| k.0.t);
            let changed;
            let mut tries: Vec<Vec<Point>> = Vec::new();
            // The last point of open floor before it, and a wait there, but never where a door swings.
            let Some(back) = (0..=p).rev().find(|&i| !points[i].fixed) else { return None };
            if points[p].fixed || points[q].fixed {
                changed = leaves(back);
                for wait in [1.2, 2.5, 5.0].into_iter().filter(|_| !ground.in_a_door(flat(points[back].at))) {
                    let mut with = points.clone();
                    with[back].wait += wait;
                    tries.push(with);
                }
            } else {
                let (i, a) = go_back(&points, p, hit.me, ROUND_M);
                changed = leaves(i);
                let (k, c) = go_on(&points, q, hit.me, ROUND_M);
                let way = flat(points[q].at - points[p].at).normalize_or(Vec2::Y);
                let theirs = hit.their_way.normalize_or(way);
                let them = flat(hit.them);
                let round = |v: Vec2| -> Option<Vec<Point>> {
                    let (fa, fc) = (flat(a), flat(c));
                    if !(ground.clear(fa, v) && ground.clear(v, fc)) {
                        return None;
                    }
                    let free = |p: Vec2| Point { at: Vec3::new(p.x, 0.0, p.y), wait: 0.0, fixed: false };
                    let mut with = points[..=i].to_vec();
                    with.extend([free(fa), free(v), free(fc)]);
                    with.extend_from_slice(&points[k..]);
                    Some(with)
                };
                for far in [0.7, 1.0, 1.5] {
                    // Right, left, and behind them as they go.
                    for v in [them + way.perp() * far, them - way.perp() * far, them - theirs * far] {
                        tries.extend(round(v));
                    }
                }
                for wait in [0.8, 1.6, 3.2].into_iter().filter(|_| !ground.in_a_door(flat(a))) {
                    let mut with = points[..=i].to_vec();
                    with.push(Point { at: a, wait, fixed: false });
                    with.extend_from_slice(&points[i + 1..]);
                    tries.push(with);
                }
            }
            let mut best: Option<(f32, Vec<Point>)> = None;
            for with in tries {
                let keys = self.lay(&with, t, pace);
                let end = keys.last().map_or(t, |k| k.0.t);
                let next = self.first_hit(who, &keys, after.min(changed)).map_or(f32::INFINITY, |h| h.0.t);
                if next < hit.t + 0.25 {
                    continue;
                }
                let worth = (next - hit.t).min(8.0) - (end - ends) * 0.5;
                if best.as_ref().is_none_or(|b| worth > b.0) {
                    best = Some((worth, with));
                }
            }
            points = best?.1;
            after = after.max(hit.t);
        }
        None
    }
}

/// The place `m` metres back along the walk from `at`, on the piece after point `i`, and the last point
/// before that place; no farther back than open floor or the last wait.
fn go_back(points: &[Point], mut i: usize, mut at: Vec3, mut m: f32) -> (usize, Vec3) {
    loop {
        let d = at.distance(points[i].at);
        if d >= m {
            return (i, at + (points[i].at - at) * (m / d.max(1e-6)));
        }
        m -= d;
        at = points[i].at;
        if i == 0 || points[i].wait > 0.0 || points[i - 1].fixed {
            return (i, at);
        }
        i -= 1;
    }
}

/// The place `m` metres on along the walk from `at`, on the piece before point `i`, and the first point
/// after that place; no farther than open floor goes.
fn go_on(points: &[Point], mut i: usize, mut at: Vec3, mut m: f32) -> (usize, Vec3) {
    loop {
        let d = at.distance(points[i].at);
        if d >= m {
            return (i, at + (points[i].at - at) * (m / d.max(1e-6)));
        }
        m -= d;
        at = points[i].at;
        if i + 1 >= points.len() || points[i].wait > 0.0 || points[i + 1].fixed {
            return (i, at);
        }
        i += 1;
    }
}
