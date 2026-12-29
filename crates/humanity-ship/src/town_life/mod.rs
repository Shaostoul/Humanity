//! A TOWN'S PEOPLE THROUGH THE DAY (2026-12-23, docs/design/crowd-simulation.md, "One town's day"):
//! who is on a town square at a moment, where each stands or walks and which way they face, worked out
//! from three things every computer has: the timetable (data/crowd/town_day.ron), the ship's walls and
//! furniture, and the game's clock. Nothing is sent and the server does nothing: two computers that ask
//! about the same second get the same people at the same places, to the bit.
//!
//! WHY NOT STEERING. A crowd that steers round itself a step at a time (`crowd_nav::avoid`) holds where
//! everybody was a step ago, so a computer that joins at six in the evening would have to run the whole
//! day to know where they are, and two that step at different rates never agree. Here a person's whole
//! visit, from the door they come out of to the door they leave by, is worked out at once, against the
//! visits already worked out (`plan`): they wait at a door or walk round, so nobody passes through
//! anybody, and that can be checked rather than hoped for. (Prioritized planning; Silver, "Cooperative
//! Pathfinding", AIIDE 2005, on a walking map instead of a grid.)
//!
//! HOW A COMPUTER THAT JOINS KNOWS. Time is cut into half hours. The even ones are planned without
//! looking at each other, the odd ones round the two beside them (a visit never lasts longer than one),
//! so any moment needs a handful of half hours, never the day before it.
//!
//! THE LEVELS (`TownDay::levels`) are planned from the fewest people up, each round the ones before it,
//! so the people of a lower level are the same people at the same places on every computer, whatever its
//! own level.
//!
//! All places here are metres from the town centre's own corner, x along the ship and z round the ring,
//! as (x, z), and heights over its floor.

use people::Folk;
use serde::Deserialize;
use std::path::Path;
use std::sync::{Arc, RwLock};

pub mod aside;
pub mod ground;
pub mod people;
pub mod plan;
pub mod written;

#[cfg(test)]
mod tests;

/// The timetable, under the data folder.
pub const FILE: &str = "crowd/town_day.ron";
/// The names and the colours its people are given.
pub const FOLK_FILE: &str = "crowd/townspeople.ron";
/// The level of Settings > Graphics > Townspeople a new player has, and the one an unknown name falls back to.
pub const DEFAULT_LEVEL: &str = "busy";

/// What the two files said when they were last read, and how often they were.
#[derive(Clone, Debug, Default)]
pub struct Told {
    pub times: u64,
    /// None until the file has been read and was right.
    pub day: Option<Arc<TownDay>>,
    pub folk: Arc<Folk>,
}

static TOLD: RwLock<Option<Told>> = RwLock::new(None);

/// What the files say, read the first time it is asked for.
pub fn told() -> Told {
    if let Some(t) = TOLD.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return t.clone();
    }
    reload(&humanity_core::storage::data_dir())
}

/// Read the files again (one was saved). One that does not read changes nothing, and the log says why.
pub fn reload(data_dir: &Path) -> Told {
    let text = |file: &str| std::fs::read_to_string(data_dir.join(file)).map_err(|e| e.to_string());
    let day = text(FILE).and_then(|t| TownDay::parse(&t)).map_err(|e| log::error!("data/{FILE} is not used: {e}"));
    let folk = text(FOLK_FILE).and_then(|t| Folk::parse(&t)).map_err(|e| log::error!("data/{FOLK_FILE} is not used: {e}"));
    let mut told = TOLD.write().unwrap_or_else(|e| e.into_inner());
    let now = told.get_or_insert_with(Told::default);
    if let Ok(day) = day {
        now.day = Some(Arc::new(day));
    }
    if let Ok(folk) = folk {
        now.folk = Arc::new(folk);
    }
    now.times += 1;
    now.clone()
}

/// The day's timetable (data/crowd/town_day.ron, which says what each number is).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownDay {
    pub people: u32,
    pub seed: u64,
    pub levels: Vec<Level>,
    pub seen_within_m: f32,
    pub named_within_m: f32,
    pub apart_m: f32,
    pub make_way_m: f32,
    pub stair_pace: f32,
    pub square: String,
    pub ground: ((f32, f32), (f32, f32)),
    pub shifts: Vec<Shift>,
    pub ways_in: Vec<WayIn>,
    pub places: Vec<Place>,
    pub errands: Vec<Errand>,
    #[serde(default)]
    pub elsewhere: written::Elsewhere,
}

/// A level of Settings > Graphics > Townspeople: how many are shown, times "as in life".
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub id: String,
    pub people: f32,
}

/// When a share of the people sleep and work, each from an hour to an hour (over midnight too).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shift {
    pub id: String,
    pub share: f32,
    pub asleep: (f32, f32),
    pub at_work: (f32, f32),
}

/// A way in and out: the points walked, (x, height, z), from out of sight to the open floor (`come`)
/// and from it (`go`), measured from the corner of the place `of`, the town centre when it says none.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WayIn {
    pub id: String,
    #[serde(default)]
    pub of: Option<String>,
    pub come: Vec<(f32, f32, f32)>,
    pub go: Vec<(f32, f32, f32)>,
}

/// A kind of place people stop at, and how it is found on the square.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub id: String,
    pub find: Find,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Find {
    /// Beside the square's own walls so high and so long.
    Walls { high: (f32, f32), long: (f32, f32), gap_m: f32 },
    /// Round anything there called so.
    Round { what: String, gap_m: f32 },
    /// Open ground.
    Open { clear_m: f32, apart_m: f32 },
}

/// Something that brings people to the square.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Errand {
    pub id: String,
    /// The crew at work: so many at once at every level, each on a round of stops.
    #[serde(default)]
    pub rounds: bool,
    /// How many are on the square at once, by the hour from midnight: 24 numbers.
    pub here: Vec<f32>,
    pub takes_min: (f32, f32),
    pub stops: (u32, u32),
    pub together: (u32, u32),
    pub pace: (f32, f32),
    pub from: Vec<(String, f32)>,
    pub to: Vec<(String, f32)>,
    pub at: Vec<(String, f32)>,
}

impl TownDay {
    /// The timetable out of its file's text, or what is wrong with it in words.
    pub fn parse(text: &str) -> Result<TownDay, String> {
        let day: TownDay = ron::from_str(text).map_err(|e| e.to_string())?;
        day.check()?;
        Ok(day)
    }

    fn check(&self) -> Result<(), String> {
        let good = |v: f32| v.is_finite() && v >= 0.0;
        if self.people == 0 || self.levels.is_empty() || self.shifts.is_empty() || self.ways_in.is_empty() {
            return Err("it needs people, levels, shifts and ways in".into());
        }
        if self.levels.iter().any(|l| !good(l.people) || l.people > 20.0) {
            return Err("a level's people must be from 0 to 20".into());
        }
        if self.shifts.iter().any(|s| !good(s.share)) || self.shifts.iter().map(|s| s.share).sum::<f32>() <= 0.0 {
            return Err("the shifts need shares".into());
        }
        if !(good(self.apart_m) && self.apart_m <= 2.0 && self.stair_pace > 0.05 && good(self.seen_within_m) && good(self.named_within_m)) {
            return Err("apart_m, stair_pace, seen_within_m or named_within_m is out of range".into());
        }
        if !(good(self.make_way_m) && self.make_way_m <= 1.5) {
            return Err("make_way_m must be from 0 to 1.5".into());
        }
        let ((x0, z0), (x1, z1)) = self.ground;
        if !(x1 > x0 && z1 > z0 && (x1 - x0) * (z1 - z0) < 40_000.0) {
            return Err("ground: from its low corner to its high one, at most 40,000 square metres".into());
        }
        if let Some(w) = self.ways_in.iter().find(|w| w.come.is_empty() || w.go.is_empty()) {
            return Err(format!("way in {:?} needs a point to come from and one to go to", w.id));
        }
        for e in &self.errands {
            let err = |what: &str| Err(format!("errand {:?}: {what}", e.id));
            if e.here.len() != 24 || !e.here.iter().all(|h| good(*h)) {
                return err("`here` is 24 numbers, one an hour");
            }
            if !(e.pace.0 > 0.1 && e.pace.1 >= e.pace.0 && e.pace.1 < 4.0) {
                return err("`pace` is from a slowest to a quickest, metres a second");
            }
            if !(good(e.takes_min.0) && e.takes_min.1 >= e.takes_min.0) || e.stops.1 < e.stops.0 || e.together.0 == 0 || e.together.1 < e.together.0 {
                return err("`takes_min`, `stops` and `together` each run from a least to a most");
            }
            if e.stops.1 > 0 && e.at.is_empty() {
                return err("it stops somewhere, so it needs places in `at`");
            }
            if e.from.is_empty() || e.to.is_empty() {
                return err("it needs a way in `from` and one in `to`");
            }
            for (id, w) in e.from.iter().chain(&e.to) {
                if !good(*w) || !self.ways_in.iter().any(|x| x.id == *id) {
                    return err(&format!("there is no way in called {id:?}"));
                }
            }
            for (id, w) in &e.at {
                if !good(*w) || !self.places.iter().any(|x| x.id == *id) {
                    return err(&format!("there is no place called {id:?}"));
                }
            }
        }
        let (from, to) = self.elsewhere.hours;
        if ![from, to].iter().all(|h| (0.0..=24.0).contains(h)) || !good(self.elsewhere.break_min) {
            return Err("elsewhere: `hours` are from 0 to 24, and `break_min` is minutes".into());
        }
        self.elsewhere.rounds.iter().try_for_each(written::Round::check)
    }

    /// The people in the order they are planned: from so many times "as in life" to so many, the fewest
    /// first. Level "life" over "few" is one such group: the people it adds.
    pub fn groups(&self) -> Vec<(f32, f32)> {
        let mut tops: Vec<f32> = self.levels.iter().map(|l| l.people).filter(|p| *p > 0.0).collect();
        tops.sort_by(f32::total_cmp);
        tops.dedup();
        let mut from = 0.0;
        tops.into_iter().map(|to| (std::mem::replace(&mut from, to), to)).collect()
    }

    /// How many of those groups the level `id` shows; for a level the file does not list, the new
    /// player's.
    pub fn groups_of(&self, id: &str) -> usize {
        let level = |id: &str| self.levels.iter().find(|l| l.id == id);
        let people = level(id).or_else(|| level(DEFAULT_LEVEL)).map_or(0.0, |l| l.people);
        self.groups().iter().filter(|g| g.1 <= people).count()
    }
}

/// A well-mixed number from a seed and what it is for (splitmix64's finaliser, a part at a time).
pub(crate) fn mix(seed: u64, parts: &[u64]) -> u64 {
    parts.iter().fold(seed, |s, p| {
        let mut z = (s ^ p.wrapping_mul(0xA24B_AED4_963E_E407)).wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    })
}

/// The seed of the town that stands as the place `id`.
pub fn seed_of(id: &str, seed: u64) -> u64 {
    id.bytes().fold(mix(seed, &[0x70_77]), |s, b| mix(s, &[u64::from(b)]))
}

/// Draws that come out the same on every computer: one seed, one row of numbers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dice(pub u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = mix(self.0, &[1]);
        self.0
    }
    /// From 0 up to 1, not 1 itself.
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u32 << 24) as f32
    }
    pub fn between(&mut self, (lo, hi): (f32, f32)) -> f32 {
        lo + (hi - lo) * self.unit()
    }
    /// A whole number from `lo` to `hi`, both among them.
    pub fn whole(&mut self, (lo, hi): (u32, u32)) -> u32 {
        lo + (self.next() % (u64::from(hi.saturating_sub(lo)) + 1)) as u32
    }
    /// One of `weights` by its weight; None when none weighs anything.
    pub fn weighted(&mut self, weights: impl Iterator<Item = f32> + Clone) -> Option<usize> {
        let whole: f32 = weights.clone().sum();
        if !(whole > 0.0) {
            return None;
        }
        let mut left = self.unit() * whole;
        let mut last = None;
        for (i, w) in weights.enumerate() {
            if w > 0.0 {
                if left < w {
                    return Some(i);
                }
                left -= w;
                last = Some(i);
            }
        }
        last
    }
}
