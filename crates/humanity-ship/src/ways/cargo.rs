//! THE CARGO HALL UNDER THE TOWN (2027-01-01, docs/design/ship-network.md section 4, step 1d): where everything in it is at a moment.
//! A crane puts the homes' crates into a rack and takes them out again, a lifter fetches pallets from the ship's stores and brings
//! them back, and belts carry crates between the packing machine, the crane and the lift up to the town.
//!
//! BY THE CLOCK, like the trams and the carts: a time goes in, a place comes out, and everybody sees the same crane with the same crate.
//! A STORE is an aisle with a rack or two and one machine that runs in it. On every whole `every_s` of the clock, a BEAT, it takes one
//! thing in and gives one out. Things are counted: number `k` goes in on beat `k`, into the place `place(k)`, and comes out `kept` beats
//! later, so what stands where needs nobody to remember it.
//!
//! THE CART STANDS BESIDE THE CRANE (`carts::Round::of` with a dock): the crane takes what it brought off its boards, one crate a beat, and
//! puts on them what goes along on the next round.
//!
//! All places are metres from the hall's corner: x from its fore wall, y over the floor, z round the ring from its cell's first edge.
//! They are all on one plate of the floor.

use std::path::Path;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::carts::{Carts, Handed, Moving, Round};
use super::halls::Halls;
use super::lowest::Lowest;
use super::things::Things;
use crate::tram::Running;

pub const CARGO_FILE: &str = "ways/cargo.ron";

/// The middle of the foot of something that stands there.
pub type Place = (f32, f32, f32);

/// How fast something moves and how hard it starts and stops, m/s and m/s².
pub type Pace = (f64, f64);

/// The machine that runs in an aisle, by its things in data/ways/things.ron: what runs along, what goes up and down on it, and what
/// reaches out to either side.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Machine {
    pub frame: String,
    pub carriage: String,
    pub forks: String,
    pub runs: Pace,
    pub lifts: Pace,
    pub reaches: Pace,
}

/// Where a store's things come from and go to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Hands {
    /// Belts across the ship: one brings a thing from x to `takes`, the other takes it from `gives` to x.
    Belts { takes: Place, from_x: f32, gives: Place, to_x: f32, speed_m_s: f32 },
    /// Places where a thing stands a while and is taken back in, each used in its turn.
    Stands(Vec<Place>),
}

/// An aisle with racks beside it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Store {
    pub id: String,
    pub aisle_x: f32,
    /// The middle of each rack, and how deep it is.
    pub racks: Vec<f32>,
    pub deep_m: f32,
    /// The first place's middle, from one to the next, and how many: round the ring, and up.
    pub columns: (f32, f32, u32),
    pub levels: (f32, f32, u32),
    /// What share of the places is full.
    pub full: f32,
    pub every_s: f64,
    /// The looks of what stands there, each number's drawn by lot; and what has a simpler one while it stands in a rack.
    pub things: Vec<String>,
    #[serde(default)]
    pub stored: std::collections::BTreeMap<String, String>,
    pub machine: Machine,
    pub hands: Hands,
    /// What its racks' posts and boards are made of (rows of halls.ron's `made_of`), and a post every so many places.
    pub posts: String,
    pub boards: String,
    pub post_every: u32,
}

/// data/ways/cargo.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cargo {
    /// The plate of the floor it stands on, counted from the town's own cross path.
    pub plate: i64,
    /// Where people come in and see it all (x, z): where directions to it end.
    pub enter: (f32, f32),
    /// Where a cart stands to be unloaded, the middle of its tug (x, z), and the store whose machine does it.
    pub dock: (f32, f32),
    pub dock_store: String,
    /// What only stands there: a thing of things.ron told from the hall's corner.
    pub stands: String,
    /// What is in the way of a body besides the racks, as boxes: from, and to.
    pub stops: Vec<(Place, Place)>,
    pub stores: Vec<Store>,
}

/// Where people come into the cargo hall of the ship whose lowest floor is `low`, ship metres.
pub fn entrance(data_dir: &Path, low: &Lowest) -> Option<Vec3> {
    let c: Cargo = ron::from_str(&std::fs::read_to_string(data_dir.join(CARGO_FILE)).ok()?).ok()?;
    Some(c.corner(low) + Vec3::new(c.enter.0, 0.0, c.enter.1))
}

/// Where a store's machine is, and what it has done of this beat's work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Work {
    pub beat: i64,
    /// Seconds into the beat.
    pub t: f64,
    /// Its forks: how far round the ring, how high, and how far out of the aisle's middle.
    pub z: f32,
    pub y: f32,
    pub reach: f32,
    /// The thing on them, by its number.
    pub load: Option<i64>,
    /// When in the beat it has taken what comes in, put it away, taken what goes out and given it: seconds.
    pub done: [f64; 4],
    /// Where it takes what comes in, and where it gives what goes out.
    pub takes: Vec3,
    pub gives: Vec3,
    /// When it is back in the aisle after the last of them.
    pub over_s: f64,
    /// Where the moves counted so far leave its forks: round, up, out.
    plan: (f32, f32, f32),
}

impl Work {
    fn has(&self, n: usize) -> bool {
        self.t >= self.done[n]
    }
}

/// What the carts ask of the machine at their dock on a beat: a place on the cart to take a crate from, and one to put a crate on.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Asks {
    pub takes: Option<Vec3>,
    pub gives: Option<Vec3>,
}

/// How high it lifts a thing off what it stands on.
const LIFT_M: f32 = 0.05;
/// The cart has stood at the dock so long before the machine comes near it, and stands so long after, seconds.
const SPARE_S: f64 = 4.0;

impl Cargo {
    pub fn load(data_dir: &Path, halls: &Halls, things: &Things) -> Result<Cargo, String> {
        let text = std::fs::read_to_string(data_dir.join(CARGO_FILE)).map_err(|e| format!("data/{CARGO_FILE}: {e}"))?;
        let c: Cargo = ron::from_str(&text).map_err(|e| format!("data/{CARGO_FILE}: {e}"))?;
        c.check(halls, things).map_err(|e| format!("data/{CARGO_FILE}: {e}"))?;
        Ok(c)
    }

    fn check(&self, halls: &Halls, things: &Things) -> Result<(), String> {
        let mut named = vec![&self.stands];
        for s in &self.stores {
            named.extend(s.things.iter().chain(s.stored.values()).chain([&s.machine.frame, &s.machine.carriage, &s.machine.forks]));
            for of in [&s.posts, &s.boards] {
                halls.made(of).ok_or_else(|| format!("nothing is made of '{of}'"))?;
            }
            if s.things.is_empty() || !(0.0..1.0).contains(&s.full) || s.places().len() < 4 || s.post_every == 0 {
                return Err(format!("the store '{}' has no things, no places or no room left", s.id));
            }
            if matches!(&s.hands, Hands::Stands(places) if places.is_empty()) {
                return Err(format!("the store '{}' has nowhere to put anything", s.id));
            }
            if [s.machine.runs, s.machine.lifts, s.machine.reaches].iter().any(|p| !(p.0 > 0.0 && p.1 > 0.0)) || s.every_s < 10.0 {
                return Err(format!("the machine of '{}' does not move", s.id));
            }
        }
        for id in named {
            things.of(id).ok_or_else(|| format!("data/{} has no '{id}'", super::things::THINGS_FILE))?;
        }
        self.at_dock().map(|_| ()).ok_or_else(|| format!("no store is called '{}'", self.dock_store))
    }

    /// The store whose machine serves the carts.
    pub fn at_dock(&self) -> Option<&Store> {
        self.stores.iter().find(|s| s.id == self.dock_store)
    }

    /// Its corner, ship metres: in the hall under the first town alone, for now (one working before many).
    pub fn corner(&self, low: &Lowest) -> Vec3 {
        Vec3::new(low.halls[low.middle_hall][0] as f32, low.y as f32, low.floor.plate(self.plate).z[0] as f32)
    }

    /// Where a cart stands to be unloaded, ship metres.
    pub fn dock_at(&self, low: &Lowest) -> (f64, f64) {
        let c = self.corner(low);
        (f64::from(c.x + self.dock.0), f64::from(c.z + self.dock.1))
    }

    /// Where the crates on a cart at the dock stand, as the cart counts its places. It stands with its back to the lane it came from.
    pub fn on_the_cart(&self, carts: &Carts) -> Vec<Vec3> {
        carts.parts().flat_map(|(back, r)| r.holds.iter().map(move |h| Vec3::new(self.dock.0 - h.0, h.1, self.dock.1 + back - h.2))).collect()
    }

    /// The beats on which the machine takes off what `round`'s cart brought on its round `n`, and puts on what goes along on the next: the
    /// place on the cart, whether it comes to a home, and the beat.
    fn beats(&self, store: &Store, round: &Round, n: i64) -> Vec<(usize, bool, i64)> {
        let (off, on, stands) = round.at_dock(n);
        let first = ((stands.0 + SPARE_S) / store.every_s).ceil() as i64;
        let last = ((stands.1 - SPARE_S) / store.every_s).floor() as i64 - 1;
        off.into_iter().zip(first..).map(|(hold, k)| (hold, false, k)).chain(on.into_iter().zip(0..).map(|(hold, k)| (hold, true, last - k))).collect()
    }

    /// The round whose cart stands at the dock between two of them.
    pub fn serves(&self, carts: &Carts, low: &Lowest) -> Option<Round> {
        let dock = self.dock_at(low);
        let at = Vec3::new(dock.0 as f32, low.y as f32, dock.1 as f32);
        Round::near(carts, low, at, (60.0, 1.0)).into_iter().filter_map(|w| Round::of(carts, low, w, Some(dock))).find(|r| r.place(0.0).0.distance(at) < 0.5)
    }

    /// What `round`'s cart asks of the machine on beat `k`.
    pub fn asks(&self, store: &Store, carts: &Carts, round: Option<&Round>, k: i64) -> Asks {
        let Some(round) = round.filter(|_| store.id == self.dock_store) else { return Asks::default() };
        let places = self.on_the_cart(carts);
        let n = (k as f64 * store.every_s).div_euclid(carts.every_s) as i64;
        let mut out = Asks::default();
        for (hold, comes, _) in self.beats(store, round, n).into_iter().filter(|b| b.2 == k) {
            *(if comes { &mut out.gives } else { &mut out.takes }) = places.get(hold).copied();
        }
        out
    }

    /// When the crates on and off a cart change hands at the dock, for `Round::crates`: those of the round at `now_s`.
    pub fn handed(&self, carts: &Carts, round: &Round, now_s: f64) -> Vec<Handed> {
        let Some(store) = self.at_dock() else { return Vec::new() };
        let places = store.places();
        self.beats(store, round, now_s.div_euclid(carts.every_s) as i64)
            .into_iter()
            .map(|(hold, comes, k)| {
                let begins = k as f64 * store.every_s;
                let done = store.work(&places, begins, |k| self.asks(store, carts, Some(round), k)).done;
                Handed { hold, comes, at_s: begins + done[if comes { 3 } else { 0 }] }
            })
            .collect()
    }
}

/// Where a home's crate is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whereabouts {
    Shelf,
    Cart,
    /// Waiting for the cart in the cargo hall, or put away there.
    Hall,
}

impl Moving {
    /// Where the crate is that goes to or from `stop` of `round` on its round `n`, ship metres; none once it has left the cargo hall.
    pub fn crate_at(&self, low: &Lowest, round: &Round, (n, stop, comes): (i64, usize, bool), now_s: f64) -> Option<(Vec3, Whereabouts)> {
        let hold = round.held(n, stop, comes)?;
        let (every, s) = (self.carts.every_s, &round.stops[stop]);
        let over = n as f64 * every + s.comes_s + self.carts.running.stand_s * 0.3;
        let corner = self.cargo.corner(low);
        let shelf = || {
            let near = self.carts.shelves_near(low, round.place(s.at_m).0, 12.0);
            near.into_iter().find(|(row, plate, ..)| (*row, low.floor.nearest(*plate)) == (s.row, s.plate)).map(|(_, _, (lo, hi), _)| ((lo + hi) * 0.5, Whereabouts::Shelf))
        };
        // When it changes hands at the dock: before the round that brings it, after the one that fetches it.
        let at = n as f64 * every + if comes { -1.0 } else { every - 1.0 };
        let handed = self.cargo.handed(&self.carts, round, at).into_iter().find(|h| (h.hold, h.comes) == (hold, comes)).map(|h| h.at_s);
        let cart = || (round.place(round.at(now_s).along_m).0, Whereabouts::Cart);
        let hall = corner + Vec3::new(self.cargo.dock.0, 0.0, self.cargo.dock.1);
        if comes {
            return if now_s >= over { shelf() } else if handed.is_none_or(|h| now_s >= h) { Some(cart()) } else { Some((hall, Whereabouts::Hall)) };
        }
        if now_s < over {
            return shelf();
        }
        let Some(taken) = handed else { return Some(cart()) };
        if now_s < taken {
            return Some(cart());
        }
        // The number the crane gave it is the beat it took it on; it stands in its place until that many beats have gone by.
        let store = self.cargo.at_dock()?;
        let (places, beat) = (store.places(), (taken / store.every_s).floor() as i64);
        let w = store.work(&places, now_s, |k| self.cargo.asks(store, &self.carts, Some(round), k));
        if w.load == Some(beat) {
            return Some((corner + Vec3::new(store.aisle_x + w.reach, w.y, w.z), Whereabouts::Hall));
        }
        store.stand(places.len(), &w).into_iter().find(|(_, k)| *k == beat).map(|(p, _)| (corner + places[p], Whereabouts::Hall))
    }
}

impl Store {
    /// Every place in its racks.
    pub fn places(&self) -> Vec<Vec3> {
        let (c, l) = (self.columns, self.levels);
        (0..l.2).flat_map(|v| (0..c.2).flat_map(move |h| self.racks.iter().map(move |x| Vec3::new(*x, l.0 + l.1 * v as f32, c.0 + c.1 * h as f32)))).collect()
    }

    /// The lowest its forks ever come.
    pub fn lowest_m(&self) -> f32 {
        let hands = match &self.hands {
            Hands::Belts { takes, gives, .. } => vec![takes.1, gives.1],
            Hands::Stands(s) => s.iter().map(|p| p.1).collect(),
        };
        hands.into_iter().chain([self.levels.0]).fold(f32::MAX, f32::min)
    }

    /// How many things stand in its racks.
    pub fn holds(&self) -> i64 {
        self.kept(self.places().len())
    }

    /// Which column a place is in, by its place in the list.
    pub fn column(&self, place: usize) -> u32 {
        (place / self.racks.len().max(1)) as u32 % self.columns.2.max(1)
    }

    /// How many things are in its racks.
    fn kept(&self, places: usize) -> i64 {
        ((places as f32 * self.full) as i64).clamp(1, places as i64 - 2)
    }

    /// The place that thing number `n` stands in, by its place in the list: one after another all over the racks.
    fn place(&self, n: i64, places: usize) -> usize {
        let all = places as i64;
        let mut step = (all * 618 / 1000).max(1);
        while gcd(step, all) != 1 {
            step += 1;
        }
        (n.rem_euclid(all) * step).rem_euclid(all) as usize
    }

    /// The look of thing number `n`. One that stands a while and is taken back in comes back as it went.
    pub fn look(&self, n: i64, places: usize) -> &str {
        let n = match &self.hands {
            Hands::Belts { .. } => n,
            Hands::Stands(s) => n.rem_euclid(self.kept(places) + s.len() as i64),
        };
        &self.things[(crate::town_life::mix(0xCA60, &[n as u64]) % self.things.len() as u64) as usize]
    }

    /// How it looks in the racks.
    pub fn look_stored(&self, n: i64, places: usize) -> &str {
        let look = self.look(n, places);
        self.stored.get(look).map_or(look, String::as_str)
    }

    /// Where it takes what comes in on beat `k` and gives what goes out.
    fn hands_at(&self, k: i64, asks: Asks) -> (Vec3, Vec3) {
        let (takes, gives) = match &self.hands {
            Hands::Belts { takes, gives, .. } => (*takes, *gives),
            Hands::Stands(s) => (s[k.rem_euclid(s.len() as i64) as usize], s[k.rem_euclid(s.len() as i64) as usize]),
        };
        (asks.takes.unwrap_or(takes.into()), asks.gives.unwrap_or(gives.into()))
    }

    /// The machine at `now_s`; `asks` says what the carts want of it on a beat.
    pub fn work(&self, places: &[Vec3], now_s: f64, asks: impl Fn(i64) -> Asks) -> Work {
        let (beat, mut left) = (now_s.div_euclid(self.every_s) as i64, now_s.rem_euclid(self.every_s));
        let was = self.hands_at(beat - 1, asks(beat - 1)).1;
        let (takes, gives) = self.hands_at(beat, asks(beat));
        let (into, out) = (places[self.place(beat, places.len())], places[self.place(beat - self.kept(places.len()), places.len())]);
        let goes_out = beat - self.kept(places.len());
        let mut w = Work { beat, t: left, z: was.z, y: was.y, reach: 0.0, load: None, done: [0.0; 4], takes, gives, over_s: 0.0, plan: (was.z, was.y, 0.0) };
        for (n, (spot, lifts, number)) in [(takes, true, beat), (into, false, beat), (out, true, goes_out), (gives, false, goes_out)].into_iter().enumerate() {
            self.fetch(&mut w, n, spot, lifts.then_some(number), &mut left);
        }
        w
    }

    /// Go to `spot`, reach out, take `lifts` up or set down what it has, and come back: `w` as it is `left` seconds into that, and when the
    /// thing changed hands in `w.done[n]`.
    fn fetch(&self, w: &mut Work, n: usize, spot: Vec3, lifts: Option<i64>, left: &mut f64) {
        let side = spot.x - self.aisle_x;
        let high = spot.y + LIFT_M;
        let comes = if lifts.is_some() { spot.y } else { high };
        self.go(w, (spot.z, comes, 0.0), left);
        self.go(w, (spot.z, comes, side), left);
        if lifts.is_none() {
            self.go(w, (spot.z, spot.y, side), left);
        }
        w.done[n] = w.over_s;
        if *left >= 0.0 {
            w.load = lifts;
        }
        if lifts.is_some() {
            self.go(w, (spot.z, high, side), left);
        }
        let y = if lifts.is_some() { high } else { spot.y };
        self.go(w, (spot.z, y, 0.0), left);
    }

    /// The forks on their way to `to` (round, up, out), all at once, for `left` seconds or until they are there.
    fn go(&self, w: &mut Work, to: (f32, f32, f32), left: &mut f64) {
        let m = &self.machine;
        // (From where the last move leaves them, not from where they are: this one may be long after `left`.)
        let from = std::mem::replace(&mut w.plan, to);
        let way = [(f64::from(to.0 - from.0), m.runs), (f64::from(to.1 - from.1), m.lifts), (f64::from(to.2 - from.2), m.reaches)];
        let long = way.iter().map(|(d, p)| pace(*p).hop_s(d.abs())).fold(0.0, f64::max);
        w.over_s += long;
        if *left >= long {
            (w.z, w.y, w.reach) = to;
        } else if *left > 0.0 {
            let [z, y, reach] = way.map(|(d, p)| (pace(p).along(d.abs(), *left).0.copysign(d)) as f32);
            (w.z, w.y, w.reach) = (w.z + z, w.y + y, w.reach + reach);
        }
        // (Where it has not come to yet it stays, for the rest of the work too.)
        *left = if *left >= long { *left - long } else { f64::MIN };
    }

    /// What stands in the racks at `w`: which of its places, and the number of what is there.
    pub fn stand(&self, places: usize, w: &Work) -> Vec<(usize, i64)> {
        let (first, last) = (w.beat - self.kept(places) + i64::from(w.has(2)), w.beat - i64::from(!w.has(1)));
        (first..=last).map(|n| (self.place(n, places), n)).collect()
    }

    /// What is not in the racks nor on a cart: on the forks, on the belts, and where it stands a while.
    pub fn loose(&self, places: &[Vec3], w: &Work, asks: impl Fn(i64) -> Asks) -> Vec<(i64, Vec3)> {
        let kept = self.kept(places.len());
        let mut out = Vec::new();
        if let Some(n) = w.load {
            out.push((n, Vec3::new(self.aisle_x + w.reach, w.y, w.z)));
        }
        match &self.hands {
            Hands::Stands(s) => {
                for back in 0..s.len() as i64 {
                    let k = w.beat - back;
                    let at = Vec3::from(s[k.rem_euclid(s.len() as i64) as usize]);
                    if back == 0 && !w.has(0) {
                        out.push((w.beat, at));
                    } else if back > 0 || w.has(3) {
                        out.push((k - kept, at));
                    }
                }
            }
            Hands::Belts { takes, from_x, gives, to_x, speed_m_s } => {
                let (takes, gives, speed) = (Vec3::from(*takes), Vec3::from(*gives), *speed_m_s);
                let long = |at: Vec3, x: f32| f64::from((x - at.x).abs() / speed);
                let along = |at: Vec3, x: f32, t: f64| at + Vec3::X * ((x - at.x).signum() * speed * t as f32);
                if asks(w.beat).takes.is_none() && !w.has(0) {
                    out.push((w.beat, takes));
                }
                // The next one is on its way, to be there when its beat begins.
                let left = self.every_s - w.t;
                if asks(w.beat + 1).takes.is_none() && left < long(takes, *from_x) {
                    out.push((w.beat + 1, along(takes, *from_x, left)));
                }
                // And what it gave goes away, this beat's and the one's before.
                let last = self.work(places, (w.beat - 1) as f64 * self.every_s, &asks);
                for (k, since) in [(w.beat, w.t - w.done[3]), (w.beat - 1, w.t + self.every_s - last.done[3])] {
                    if asks(k).gives.is_none() && (0.0..long(gives, *to_x)).contains(&since) {
                        out.push((k - kept, along(gives, *to_x, since)));
                    }
                }
            }
        }
        out
    }

    /// Its racks' posts and boards: what each is made of, from where to where.
    pub fn frames(&self) -> Vec<(&str, Vec3, Vec3)> {
        let (c, l) = (self.columns, self.levels);
        let top = l.0 + l.1 * l.2 as f32;
        let mut out = Vec::new();
        for (lo, hi) in self.solids() {
            for k in 0..=c.2.div_ceil(self.post_every) {
                let z = (lo.z + c.1 * (k * self.post_every) as f32).min(hi.z);
                out.extend([lo.x, hi.x - 0.06].map(|x| (self.posts.as_str(), Vec3::new(x, 0.0, z - 0.03), Vec3::new(x + 0.06, top, z + 0.03))));
            }
            out.extend((0..l.2).map(|v| l.0 + l.1 * v as f32).map(|y| (self.boards.as_str(), Vec3::new(lo.x, y - 0.03, lo.z), Vec3::new(hi.x, y, hi.z))));
        }
        out
    }

    /// Its racks, each as a box.
    pub fn solids(&self) -> Vec<(Vec3, Vec3)> {
        let (c, l) = (self.columns, self.levels);
        let z = (c.0 - c.1 * 0.5, c.0 + c.1 * (c.2 as f32 - 0.5));
        self.racks.iter().map(|x| (Vec3::new(x - self.deep_m * 0.5, 0.0, z.0), Vec3::new(x + self.deep_m * 0.5, l.0 + l.1 * l.2 as f32, z.1))).collect()
    }
}

fn pace(p: Pace) -> Running {
    Running { speed_m_s: p.0, push_m_s2: p.1, stand_s: 1.0, doors_s: 0.1, shut_s: 0.0 }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[cfg(test)]
#[path = "cargo_tests.rs"]
mod tests;
