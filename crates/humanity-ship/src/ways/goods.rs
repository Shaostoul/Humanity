//! GOODS UP INTO THE TOWN (2027-01-01, docs/design/ship-network.md section 4): data/ways/goods.ron. A low mover takes a pallet out of the
//! store in the hall, rides up with it in the goods lift, sets it on a stand in the service yard over it, and takes down one that has been
//! unpacked since.
//!
//! BY THE CLOCK ALONE, as the trams and the carts go: where everything is follows from the ship's time, so nothing of it is sent or saved
//! and everybody sees the same pallet come out of the door. With `n` stands, turn `k` fills stand `k mod n` and empties the next one, so one
//! stand is always free for the pallet that comes.

use std::path::Path;

use glam::Vec3;
use serde::Deserialize;

use super::lowest::Lowest;
use super::things::Things;
use crate::crowd_nav::Footprint;

pub const GOODS_FILE: &str = "ways/goods.ron";

/// How much faster than on the average it goes in the middle of a way that it begins and ends at rest.
const FASTEST: f64 = 1.5;
/// So long it waits in the store between two turns at the least, seconds.
const RESTS_S: f64 = 5.0;

/// Where one is: under which yard, by the number on the hall's walls and the plate of the floor.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Yard {
    pub hall: usize,
    pub plate: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lift {
    pub speed_m_s: f64,
    /// How long its doors take.
    pub doors_s: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mover {
    pub speed_m_s: f64,
    /// How high its plate is, down and up, metres, and how long that takes.
    pub plate_m: (f32, f32),
    pub sets_s: f64,
    /// Half of its length (along the ship) and of its width, with a pallet on it.
    pub half_m: (f32, f32),
}

/// What each part is drawn as: things of data/ways/things.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parts {
    /// The lift's house in the yard, and its shaft in the hall.
    pub head: String,
    pub foot: String,
    /// The door of either, hung from its top; what goes up and down in the shaft.
    pub door: String,
    pub platform: String,
    pub mover: String,
    pub plate: String,
    pub stand: String,
}

/// data/ways/goods.ron. Places are (across, along) from the corner of the hall's cell, as in sets.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goods {
    pub every_s: f64,
    pub stand: Vec<Yard>,
    pub shaft_at: (f32, f32),
    /// How high the door hangs, metres over the floor, and how far before the shaft's middle.
    pub door_at: (f32, f32),
    /// Where the mover waits in the store.
    pub store_at: (f32, f32),
    /// The stands in the yard, and how high a pallet is on one.
    pub stands_at: Vec<(f32, f32)>,
    pub stand_m: f32,
    pub lift: Lift,
    pub mover: Mover,
    /// What comes up, drawn by lot: each as it comes, and then as it is unpacked.
    pub brings: Vec<Vec<String>>,
    /// What goes down.
    pub empty: String,
    pub parts: Parts,
}

/// A pallet: the turn that brings it up.
pub type Pallet = i64;

/// A moment of a turn. Until the next one everything goes on evenly, but what the mover carries.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Key {
    at_s: f64,
    mover: Vec3,
    platform_y: f32,
    /// How far open the door below and the one above are, 0 to 1.
    doors: (f32, f32),
    /// How far up the mover's plate is, 0 to 1.
    plate: f32,
    carries: Option<Pallet>,
}

/// Everything at a moment, told from the cell's corner on the yard's own height.
#[derive(Debug, Clone, PartialEq)]
pub struct Moment {
    pub mover: Vec3,
    /// Where it is on its way to, and how fast it goes over the floor.
    pub to: Vec3,
    pub speed_m_s: f32,
    pub lift_m_s: f32,
    pub platform_y: f32,
    pub doors: (f32, f32),
    pub plate_y: f32,
    /// What it carries, as it is drawn, and where.
    pub carries: Option<(String, Vec3)>,
    /// What stands on the stands.
    pub stands: Vec<(String, Vec3)>,
}

/// A turn being written down.
struct Turn {
    keys: Vec<Key>,
    speed_m_s: f64,
}

impl Turn {
    /// `lasts_s` on, `change` has happened.
    fn next(&mut self, lasts_s: f64, change: impl FnOnce(&mut Key)) {
        let mut key = self.keys[self.keys.len() - 1];
        key.at_s += lasts_s;
        change(&mut key);
        self.keys.push(key);
    }

    /// The mover goes there, and there.
    fn go<const N: usize>(&mut self, to: [Vec3; N]) {
        for to in to {
            let far = f64::from(self.keys[self.keys.len() - 1].mover.distance(to));
            self.next(far * FASTEST / self.speed_m_s, |key| key.mover = to);
        }
    }
}

impl Goods {
    pub fn load(data_dir: &Path, things: &Things) -> Result<Goods, String> {
        let text = std::fs::read_to_string(data_dir.join(GOODS_FILE)).map_err(|e| format!("data/{GOODS_FILE}: {e}"))?;
        Goods::from_ron(&text, things)
    }

    pub fn from_ron(text: &str, things: &Things) -> Result<Goods, String> {
        let g: Goods = ron::from_str(text).map_err(|e| format!("data/{GOODS_FILE}: {e}"))?;
        let wrong = |what: String| Err(format!("data/{GOODS_FILE}: {what}"));
        if let Some(id) = g.things().find(|id| things.of(id).is_none()) {
            return wrong(format!("'{id}' is no thing of data/{}", super::things::THINGS_FILE));
        }
        if g.stands_at.len() < 2 || g.brings.is_empty() || g.brings.iter().any(Vec::is_empty) {
            return wrong("it needs two stands or more in `stands_at`, and something to bring in `brings`".into());
        }
        if g.stand.iter().any(|s| s.hall == 0) || !(g.lift.speed_m_s > 0.0 && g.mover.speed_m_s > 0.0 && g.every_s > 0.0) {
            return wrong("halls are counted from 1, and every speed and `every_s` is more than 0".into());
        }
        Ok(g)
    }

    /// Everything it is drawn with.
    pub fn things(&self) -> impl Iterator<Item = &String> {
        let p = &self.parts;
        [&p.head, &p.foot, &p.door, &p.platform, &p.mover, &p.plate, &p.stand, &self.empty].into_iter().chain(self.brings.iter().flatten())
    }

    /// The corner it is told from, for the one nearest to `p` if that is no farther than `reach`, metres along the floor.
    pub fn near(&self, low: &Lowest, p: Vec3, reach: f32) -> Option<Vec3> {
        let shaft = Vec3::new(self.shaft_at.0, 0.0, self.shaft_at.1);
        let far = |c: &Vec3| ((*c + shaft - p) * Vec3::new(1.0, 0.0, 1.0)).length();
        self.corners(low).min_by(|a, b| far(a).total_cmp(&far(b))).filter(|c| far(c) <= reach)
    }

    /// The corner that each is told from.
    fn corners<'a>(&'a self, low: &'a Lowest) -> impl Iterator<Item = Vec3> + 'a {
        self.stand.iter().filter_map(|s| Some(Vec3::new(low.halls.get(s.hall - 1)?[0] as f32, 0.0, low.floor.plate(s.plate).z[0] as f32)))
    }

    fn stand(&self, turn: i64) -> Vec3 {
        let (x, z) = self.stands_at[turn.rem_euclid(self.stands_at.len() as i64) as usize];
        Vec3::new(x, 0.0, z)
    }

    /// Turn `k`, moment by moment, the lowest floor being at `deep` (below 0).
    fn turn(&self, k: i64, deep: f32) -> Vec<Key> {
        let at = |(x, z): (f32, f32), y: f32| Vec3::new(x, y, z);
        let (store, foot, top) = (at(self.store_at, deep), at(self.shaft_at, deep), at(self.shaft_at, 0.0));
        // Before a stand it turns off the way that leads straight out of the lift.
        let before = |turn: i64| Vec3::new(top.x, 0.0, self.stand(turn).z);
        let (doors, sets) = (self.lift.doors_s, self.mover.sets_s);
        let rides = f64::from(-deep) * FASTEST / self.lift.speed_m_s;
        let begins = Key { at_s: 0.0, mover: store, platform_y: deep, doors: (1.0, 0.0), plate: 1.0, carries: Some(k) };
        let mut t = Turn { keys: vec![begins], speed_m_s: self.mover.speed_m_s };
        t.go([foot]);
        t.next(doors, |key| key.doors = (0.0, 0.0));
        t.next(rides, |key| (key.mover, key.platform_y) = (top, 0.0));
        t.next(doors, |key| key.doors = (0.0, 1.0));
        t.go([before(k), self.stand(k)]);
        t.next(sets, |key| key.plate = 0.0);
        t.next(0.0, |key| key.carries = None);
        t.go([before(k), before(k + 1), self.stand(k + 1)]);
        t.next(0.0, |key| key.carries = Some(k + 1 - self.stands_at.len() as i64));
        t.next(sets, |key| key.plate = 1.0);
        t.go([before(k + 1), top]);
        t.next(doors, |key| key.doors = (0.0, 0.0));
        t.next(rides, |key| (key.mover, key.platform_y) = (foot, deep));
        t.next(doors, |key| key.doors = (1.0, 0.0));
        t.go([store]);
        t.keys
    }

    /// The longest turn from one rest to the next, seconds, and how long a turn may take.
    pub fn busy_s(&self, deep: f32) -> (f64, f64) {
        let longest = (0..self.stands_at.len() as i64).filter_map(|k| self.turn(k, deep).last().map(|key| key.at_s)).fold(0.0, f64::max);
        (longest, self.every_s - RESTS_S)
    }

    /// When turn `k` sets its pallet down and when it takes one up, seconds after it begins.
    fn hands(keys: &[Key], k: i64) -> (f64, f64) {
        let set = keys.iter().find(|key| key.carries.is_none()).map_or(0.0, |key| key.at_s);
        let taken = keys.iter().find(|key| key.carries.is_some_and(|p| p != k)).map_or(0.0, |key| key.at_s);
        (set, taken)
    }

    /// A pallet as it is drawn: `gone` of the time it stands in the yard is over, 0 to 1.
    fn look(&self, pallet: Pallet, gone: f64) -> &str {
        let kind = &self.brings[(crate::town_life::mix(0x600D, &[pallet as u64]) % self.brings.len() as u64) as usize];
        kind.get((gone * (kind.len() + 1) as f64) as usize).unwrap_or(&self.empty)
    }

    /// Everything at `now_s` of the ship's time.
    pub fn at(&self, now_s: f64, deep: f32) -> Moment {
        let (k, n) = ((now_s / self.every_s).floor() as i64, self.stands_at.len() as i64);
        let (keys, s) = (self.turn(k, deep), now_s - k as f64 * self.every_s);
        let next = keys.partition_point(|key| key.at_s <= s);
        let a = keys[next.max(1) - 1];
        let b = keys.get(next).copied().unwrap_or(a);
        let lasts = b.at_s - a.at_s;
        let t = if lasts > 0.0 { ((s - a.at_s) / lasts).clamp(0.0, 1.0) } else { 0.0 };
        // At rest at both ends.
        let (even, soft) = (t as f32, (t * t * (3.0 - 2.0 * t)) as f32);
        let mix = |x: f32, y: f32, t: f32| x + (y - x) * t;
        let pushes = if lasts > 0.0 { (6.0 * t * (1.0 - t) / lasts) as f32 } else { 0.0 };
        let mover = a.mover.lerp(b.mover, soft);
        let plate_y = mix(self.mover.plate_m.0, self.mover.plate_m.1, mix(a.plate, b.plate, soft));
        let rides = (b.platform_y - a.platform_y).abs();
        let over_a_stand = self.stands_at.iter().any(|(x, z)| (mover.x - x).abs() < 0.01 && (mover.z - z).abs() < 0.01);
        let carried_y = if over_a_stand { plate_y.max(self.stand_m) } else { plate_y };
        let stands = (k - n..=k).filter_map(|j| {
            let (set, taken) = (self.turn_hands(j, deep).0 + j as f64 * self.every_s, self.turn_hands(j + n - 1, deep).1 + (j + n - 1) as f64 * self.every_s);
            (set..taken).contains(&now_s).then(|| (self.look(j, (now_s - set) / (taken - set)).to_string(), self.stand(j) + Vec3::Y * self.stand_m))
        });
        Moment {
            mover,
            to: b.mover,
            speed_m_s: if rides > 0.0 { 0.0 } else { a.mover.distance(b.mover) * pushes },
            lift_m_s: rides * pushes,
            platform_y: mix(a.platform_y, b.platform_y, soft),
            doors: (mix(a.doors.0, b.doors.0, even), mix(a.doors.1, b.doors.1, even)),
            plate_y,
            carries: a.carries.map(|p| (self.look(p, if p == k { 0.0 } else { 1.0 }).to_string(), mover + Vec3::Y * carried_y)),
            stands: stands.collect(),
        }
    }

    fn turn_hands(&self, k: i64, deep: f32) -> (f64, f64) {
        Self::hands(&self.turn(k, deep), k)
    }

    /// How long until the door in the yard opens with the next pallet, seconds.
    pub fn next_up_s(&self, now_s: f64, deep: f32) -> f64 {
        let k = (now_s / self.every_s).floor() as i64;
        let opens = |k: i64| self.turn(k, deep).iter().find(|key| key.doors.1 > 0.5).map_or(0.0, |key| key.at_s) + k as f64 * self.every_s - now_s;
        [opens(k), opens(k + 1)].into_iter().find(|s| *s >= 0.0).unwrap_or(0.0)
    }

    /// What of it never moves and stands in somebody's way, in the yard (`deep` None) or in the hall: each as a thing and where it stands.
    pub fn stays(&self, deep: Option<f32>) -> Vec<(&str, Vec3)> {
        let shaft = Vec3::new(self.shaft_at.0, deep.unwrap_or(0.0), self.shaft_at.1);
        match deep {
            Some(_) => vec![(self.parts.foot.as_str(), shaft)],
            None => std::iter::once((self.parts.head.as_str(), shaft)).chain((0..self.stands_at.len() as i64).map(|k| (self.parts.stand.as_str(), self.stand(k)))).collect(),
        }
    }

    /// That as the boxes it fills, in ship metres, for the one told from `corner`.
    pub fn stops<'a>(&'a self, things: &'a Things, corner: Vec3, deep: Option<f32>) -> impl Iterator<Item = (Vec3, Vec3)> + 'a {
        self.stays(deep).into_iter().filter_map(move |(id, at)| things.of(id)?.stops().map(|(lo, hi)| (corner + at + lo, corner + at + hi)))
    }

    /// What stands in every yard within `reach` of `p`, for whoever a server moves there (humanity-systems, ai/ship_ground.rs).
    pub fn in_the_yards(&self, things: &Things, low: &Lowest, p: Vec3, reach: f32) -> Vec<Footprint> {
        let all = self.corners(low).flat_map(|c| self.stops(things, c, None)).map(Footprint::of_box);
        all.filter(|f| f.distance(p.x, p.z) <= reach).collect()
    }
}

#[cfg(test)]
#[path = "goods_tests.rs"]
mod tests;
