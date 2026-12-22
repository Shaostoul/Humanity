//! A HOME'S SHARE OF THE SHIP'S HAULER (docs/design/ore-to-parts.md section 4.5, 2026-12-22). A home's own drone
//! and tug bring rock its own refinery works through at 10 kg an hour, which makes tools and furniture, not
//! ships. For tonnes there is the ship's hauler: a home asks for a share of every load, of the kind of rock it
//! chooses, the district's plant takes that share apart, light metals and all (`refining::plant_makes`), and
//! what was in it comes to the home's storage by the freight door. It costs the home nothing and it uses
//! nothing of the home's; the plant's speed is what it takes, at the home's own machine speed
//! (Settings > Gameplay > Machine speed).
//!
//! The numbers are data/mining/hauler.ron's. The home's choice and how far the next load has come are a [`Share`],
//! saved with the home (`WorldSave::hauler_share`). The time away counts, through the same [`advance`] as a
//! tick, and the machines get each load at the hour it came ([`while_away`]).

use crate::refining::{self, RockBook};
use crate::words;
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// DataStore key of the file's numbers (`Hauler`), registered by `register`.
pub const HAULER_KEY: &str = "ships_hauler";
/// DataStore key of the home's share (`Mutex<Share>`): saved with the home.
pub const SHARE_KEY: &str = "ships_hauler_share";

/// data/mining/hauler.ron (whose comments say where each number is from).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hauler {
    pub hold_t: f64,
    pub homes: u32,
    pub plant_t_an_hour: f64,
    pub enough_t: f64,
}

/// A load that came: what was in it, as items and how many of each.
pub type Load = Vec<(String, u32)>;

impl Hauler {
    pub const FILE: &'static str = "mining/hauler.ron";
    /// The most of one material in one place, tonnes: its grams are a 32-bit whole number.
    const CEILING_T: f64 = 4000.0;

    /// Parse and check the file's text.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let h: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if h.homes == 0 || ![h.hold_t, h.plant_t_an_hour, h.enough_t].iter().all(|v| *v > 0.0 && v.is_finite()) {
            return Err("every number must be above 0".to_string());
        }
        if h.enough_t + h.share_t() > Self::CEILING_T {
            return Err(format!("enough_t and one home's share together must stay under {} t", Self::CEILING_T));
        }
        Ok(h)
    }

    /// Disk first (modding), else the copy built into the game. None when neither loads: nobody is offered a
    /// share, which the log says.
    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        match humanity_core::embedded_data::load_text_or_embedded(data_dir, Self::FILE, Self::from_ron) {
            Ok(h) => Some(h),
            Err(e) => {
                log::warn!("{e}; no home gets a share of the ship's hauler until it is fixed");
                None
            }
        }
    }

    /// One home's share of a load, tonnes of rock.
    pub fn share_t(&self) -> f64 {
        self.hold_t / f64::from(self.homes)
    }

    /// Seconds from one load to the next at the machines' real speed.
    pub fn load_s(&self) -> f64 {
        self.hold_t / self.plant_t_an_hour * 3600.0
    }
}

/// What a home asked for, and how far the next load has come.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Share {
    /// The kind of rock (`RockBook`); None asks for nothing.
    pub rock: Option<String>,
    /// How much of the way to the next load, 0 to 1: a changed machine speed keeps it.
    pub done: f64,
}

/// What the Mining panel shows of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shown {
    /// Every kind of rock there is: its id, its name, and whether it is the one asked for.
    pub kinds: Vec<(String, String, bool)>,
    pub line: String,
}

/// Register the file's numbers and a home that has asked for nothing yet.
pub fn register(data: &mut DataStore) {
    let Some(h) = Hauler::load(&humanity_core::storage::data_dir()) else { return };
    data.insert(HAULER_KEY, h);
    data.insert(SHARE_KEY, Mutex::new(Share::default()));
}

/// The home's share as it stands, for the save.
pub fn share(data: &DataStore) -> Share {
    data.get::<Mutex<Share>>(SHARE_KEY).and_then(|m| m.lock().ok().map(|s| s.clone())).unwrap_or_default()
}

/// Put back the share a save carried.
pub fn set_share(data: &DataStore, saved: Share) {
    if let Some(Ok(mut s)) = data.get::<Mutex<Share>>(SHARE_KEY).map(|m| m.lock()) {
        *s = saved;
    }
}

/// Ask for a share of this kind of rock from now on, or for none. The load under way becomes it: nobody loses
/// time by changing their mind.
pub fn ask_for(data: &DataStore, rock: Option<String>) {
    set_share(data, Share { done: if rock.is_some() { share(data).done } else { 0.0 }, rock });
}

/// How much of the way to the next load a second is, at the machine speed in play.
fn rate(data: &DataStore, h: &Hauler) -> f64 {
    refining::pace(data).map_or(1.0, refining::Pace::faster).max(1.0) / h.load_s()
}

/// How many of an item the home's storage holds this tick, wherever the person is.
fn stored(data: &DataStore, id: &str) -> u64 {
    data.get::<Mutex<std::collections::HashMap<String, u32>>>("home_stock").and_then(|m| m.lock().ok().map(|s| u64::from(s.get(id).copied().unwrap_or(0)))).unwrap_or(0)
}

/// What the home would get most of, if it has enough of it already.
fn enough_of(h: &Hauler, load: &[(String, u32)], at_home: impl Fn(&str) -> u64) -> Option<String> {
    let (most, _) = load.iter().filter(|(id, _)| humanity_core::amount::in_grams(id)).max_by_key(|(_, n)| *n)?;
    (at_home(most) as f64 >= h.enough_t * 1e6).then(|| most.clone())
}

/// `secs` of game time go by: every load that comes in them, and when (seconds from their start). A home with
/// enough gets none until it has used some: the load goes to another home, and the next one is on its way.
/// `at_home` says how many of an item its storage holds.
fn advance(data: &DataStore, secs: f64, at_home: impl Fn(&str) -> u64) -> Vec<(f64, Load)> {
    let mut came: Vec<(f64, Load)> = Vec::new();
    let (Some(h), Some(book)) = (data.get::<Hauler>(HAULER_KEY), data.get::<RockBook>(refining::BOOK_KEY)) else { return came };
    let mut s = share(data);
    let Some(kind) = s.rock.as_deref().and_then(|k| book.kind(k)) else { return came };
    let rate = rate(data, h);
    let mut at = 0.0;
    loop {
        let wait = (1.0 - s.done).max(0.0) / rate;
        if at + wait > secs {
            s.done += (secs - at) * rate;
            break;
        }
        at += wait;
        s.done = 0.0;
        let would = refining::plant_would_make(data, kind, h.share_t());
        let landed = |id: &str| came.iter().flat_map(|(_, l)| l).filter(|(i, _)| i == id).map(|(_, n)| u64::from(*n)).sum::<u64>();
        if enough_of(h, &would, |id| at_home(id) + landed(id)).is_some() {
            // Nothing is used until this time is over, so no later load in it would be taken either.
            s.done = ((secs - at) * rate).fract();
            break;
        }
        came.push((at, refining::plant_makes(data, kind, h.share_t())));
    }
    set_share(data, s);
    came
}

/// File a load in the home's storage, as a machine's work is. Nothing where the home has no storage here.
fn land(data: &DataStore, load: &[(String, u32)]) {
    if let Some(Ok(mut out)) = data.get::<Mutex<Load>>("home_stock_outputs").map(|m| m.lock()) {
        out.extend(load.iter().cloned());
    }
}

/// One step of the game: a load that comes is put in storage, and the person is told.
pub fn tick(data: &DataStore, secs: f64) {
    for (_, load) in advance(data, secs, |id| stored(data, id)) {
        land(data, &load);
        if let Some((h, rock)) = data.get::<Hauler>(HAULER_KEY).zip(rock_words(data)) {
            crate::notices::world(data, words::tf("mining.share.came", &[("t", &tonnes(h)), ("rock", &rock)]));
        }
    }
}

/// The loads that came while the person was away, put in storage, each with the second it came.
pub fn while_away(data: &DataStore, secs: f64, at_home: impl Fn(&str) -> u64) -> Vec<(f64, Load)> {
    let came = advance(data, secs, at_home);
    came.iter().for_each(|(_, load)| land(data, load));
    came
}

/// The name of the rock the home asked for.
fn rock_words(data: &DataStore) -> Option<String> {
    let s = share(data);
    let kind = data.get::<RockBook>(refining::BOOK_KEY)?.kind(s.rock.as_deref()?)?;
    Some(words::t_dyn(&kind.words).to_string())
}

fn tonnes(h: &Hauler) -> String {
    humanity_core::amount::mass_words(h.share_t() * 1e6)
}

/// What the Mining panel shows; None with no hauler or no rock table loaded. `clock` is how many seconds of
/// game time a real second is, and `within` says a time in words.
pub fn shown(data: &DataStore, clock: f64, within: impl Fn(f64) -> String) -> Option<Shown> {
    let (h, book) = (data.get::<Hauler>(HAULER_KEY)?, data.get::<RockBook>(refining::BOOK_KEY)?);
    let s = share(data);
    let t = tonnes(h);
    let line = match s.rock.as_deref().and_then(|k| book.kind(k)) {
        None => words::tf("mining.share.ask", &[("t", &t)]),
        Some(kind) => match enough_of(h, &refining::plant_would_make(data, kind, h.share_t()), |id| stored(data, id)) {
            Some(id) => {
                let name = data.get::<crate::inventory::ItemRegistry>("item_registry").and_then(|r| r.items.get(&id)).map_or(id.clone(), |d| d.name.clone());
                words::tf("mining.share.enough", &[("have", &humanity_core::amount::mass_words(h.enough_t * 1e6)), ("item", &name)])
            }
            None => {
                let left = (1.0 - s.done).max(0.0) / rate(data, h) / clock.max(1e-6);
                words::tf("mining.share.next", &[("t", &t), ("rock", &words::t_dyn(&kind.words)), ("when", &within(left))])
            }
        },
    };
    let kinds = book.kinds.iter().map(|k| (k.id.clone(), words::t_dyn(&k.words).to_string(), s.rock.as_deref() == Some(&k.id))).collect();
    Some(Shown { kinds, line })
}

#[cfg(test)]
#[path = "hauler_tests.rs"]
mod tests;
