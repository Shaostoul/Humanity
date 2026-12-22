//! THE YARD (docs/design/ore-to-parts.md section 5, rung 7, 2026-12-22): the disc that builds the ship's next ring
//! out of whole asteroids, shown on the Colony page. Its harvesters bring rock, its plant takes the metal out as a
//! home's refinery does (`refining::RockBook::apart`), and its melt heads lay it, sector by sector.
//!
//! IT IS A SUM, NOT A SIMULATION: the least of what the harvesters bring, what the heads lay and what the reactors
//! can melt sets one pace ([`Yard::pace`]), and how far the ring has come is that pace times the game's clock, plus
//! what this home gave it. So it costs nothing a tick, the time away counts by itself, and players on one server's
//! clock see the same ring but for the few tonnes of their own gifts, which each home counts for itself. The amounts are the real ones (a ring is 348 million tonnes, a year's work), so Machine speed,
//! which is a home's own setting, does not touch it.
//!
//! A HOME CAN GIVE IT METAL ([`give`]), out of home storage by the freight door: what it gave is saved with the home
//! (`WorldSave::yard_given_t`) and is in the ring for good.

use crate::crafting::home_store::HomeStore;
use crate::refining::{self, RockBook};
use crate::words;
use humanity_core::hot_reload::data_store::DataStore;
use serde::Deserialize;
use std::sync::Mutex;

/// DataStore key of the file's numbers (`Yard`), registered by `register`.
pub const YARD_KEY: &str = "ships_yard";
/// DataStore key of the tonnes this home gave (`Mutex<f64>`): saved with the home.
pub const GIVEN_KEY: &str = "ships_yard_given_t";

/// data/ship/yard.ron (whose comments say where each number is from).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Yard {
    pub ring_t: f64,
    pub sector_t: f64,
    pub hull_t_m2: f64,
    pub rock: String,
    pub takes: Vec<String>,
    pub harvesters: u32,
    pub hold_t: f64,
    pub trip_hours: f64,
    pub heads: u32,
    pub head_t_an_hour: f64,
    pub power_gw: f64,
    pub kwh_a_tonne: f64,
}

/// What sets the yard's pace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    Rock,
    Heads,
    Power,
}

impl Limit {
    /// The key of its words.
    pub fn words(self) -> &'static str {
        match self {
            Limit::Rock => "yard.limit_rock",
            Limit::Heads => "yard.limit_heads",
            Limit::Power => "yard.limit_power",
        }
    }
}

impl Yard {
    pub const FILE: &'static str = "ship/yard.ron";

    /// Parse and check the file's text.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let y: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let numbers = [y.ring_t, y.sector_t, y.hull_t_m2, y.hold_t, y.trip_hours, y.head_t_an_hour, y.power_gw, y.kwh_a_tonne];
        if !numbers.iter().all(|v| *v > 0.0 && v.is_finite()) || y.harvesters == 0 || y.heads == 0 {
            return Err("every number must be above 0".to_string());
        }
        match y.takes.iter().find(|id| !humanity_core::amount::in_grams(id)) {
            Some(id) => Err(format!("takes: \"{id}\" is not counted in grams (its id does not end in _g)")),
            None if y.takes.is_empty() => Err("takes names nothing".to_string()),
            None => Ok(y),
        }
    }

    /// Disk first (modding), else the copy built into the game. None when neither loads: the page says there is
    /// no yard, and the log says why.
    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        match humanity_core::embedded_data::load_text_or_embedded(data_dir, Self::FILE, Self::from_ron) {
            Ok(y) => Some(y),
            Err(e) => {
                log::warn!("{e}; the ship has no yard until it is fixed");
                None
            }
        }
    }

    /// What of a tonne of its rock goes in the ring, 0 to 1; nothing where the rock table has no such rock.
    pub fn share_of_rock(&self, book: &RockBook) -> f64 {
        let Some(kind) = book.kind(&self.rock) else { return 0.0 };
        book.apart(kind, true).taken.iter().filter(|(id, _)| self.takes.contains(id)).map(|(_, g)| g).sum::<f64>() / 1e6
    }

    /// Tonnes laid an hour, and what keeps it from being more.
    pub fn pace(&self, book: &RockBook) -> (f64, Limit) {
        let rock = f64::from(self.harvesters) * self.hold_t / self.trip_hours * self.share_of_rock(book);
        let heads = f64::from(self.heads) * self.head_t_an_hour;
        let power = self.power_gw * 1e6 / self.kwh_a_tonne;
        [(rock, Limit::Rock), (heads, Limit::Heads), (power, Limit::Power)].into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, Limit::Rock))
    }
}

/// How the yard stands, for the Colony page.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    /// Rings finished since the world began.
    pub built: u32,
    /// Of the one being built: the sector it is on, from 1, of how many, and the tonnes laid of its whole.
    pub sector: u32,
    pub sectors: u32,
    pub laid_t: f64,
    pub ring_t: f64,
    /// Tonnes laid an hour, days until the ring is whole, and what sets the pace.
    pub t_an_hour: f64,
    pub days_left: f64,
    pub limit: Limit,
    /// Hours between one harvester's load and the next as the yard uses them, and a load's tonnes.
    pub load_every_h: f64,
    pub load_t: f64,
    /// How wide an asteroid of this rock a whole ring takes, metres.
    pub asteroid_m: f64,
    pub power_gw: f64,
    /// Tonnes this home gave, and the square metres of hull they come to.
    pub given_t: f64,
    pub given_m2: f64,
    /// Grams of what it takes in the home's storage now, where the person can reach it.
    pub to_give_g: u64,
}

/// Register the file's numbers, and a home that has given nothing yet.
pub fn register(data: &mut DataStore) {
    let Some(y) = Yard::load(&humanity_core::storage::data_dir()) else { return };
    data.insert(YARD_KEY, y);
    data.insert(GIVEN_KEY, Mutex::new(0.0_f64));
}

/// The tonnes this home gave, for the save.
pub fn given_t(data: &DataStore) -> f64 {
    data.get::<Mutex<f64>>(GIVEN_KEY).and_then(|m| m.lock().ok().map(|g| *g)).unwrap_or(0.0)
}

/// Put back what a save says the home gave.
pub fn set_given_t(data: &DataStore, t: f64) {
    if let Some(Ok(mut g)) = data.get::<Mutex<f64>>(GIVEN_KEY).map(|m| m.lock()) {
        *g = if t.is_finite() { t.max(0.0) } else { 0.0 };
    }
}

/// Grams of what the yard takes in the home's storage, where the person can reach it.
fn to_give_g(yard: &Yard, home: &HomeStore) -> u64 {
    yard.takes.iter().map(|id| u64::from(home.count(id))).sum()
}

/// Send `grams` of metal from the home's storage to the yard, in the order the file lists them. Refused, and
/// nothing taken, when there is not that much. What it answers is said to the person.
pub fn give(data: &DataStore, home: &HomeStore, grams: u32) -> Result<String, String> {
    let yard = data.get::<Yard>(YARD_KEY).ok_or_else(|| words::t("yard.none").to_string())?;
    if to_give_g(yard, home) < u64::from(grams) || grams == 0 {
        return Err(words::tf("yard.short", &[("n", &humanity_core::amount::mass_words(f64::from(grams)))]));
    }
    let mut left = grams;
    for id in &yard.takes {
        let n = home.count(id).min(left);
        if n > 0 {
            home.take(id, n);
            left -= n;
        }
    }
    let t = f64::from(grams) / 1e6;
    set_given_t(data, given_t(data) + t);
    Ok(words::tf("yard.gave", &[("n", &humanity_core::amount::mass_words(f64::from(grams)))]))
}

/// How the yard stands; None where there is none, or nothing to mine.
pub fn shown(data: &DataStore) -> Option<Shown> {
    let (yard, book) = (data.get::<Yard>(YARD_KEY)?, data.get::<RockBook>(refining::BOOK_KEY)?);
    let clock_s = data.get::<Mutex<crate::time::GameTime>>("game_time").and_then(|m| m.lock().ok().map(|g| g.elapsed_seconds)).unwrap_or(0.0);
    let (t_an_hour, limit) = yard.pace(book);
    let share = yard.share_of_rock(book);
    if t_an_hour <= 0.0 || share <= 0.0 {
        return None;
    }
    let given_t = given_t(data);
    let whole = t_an_hour * clock_s.max(0.0) / 3600.0 + given_t;
    let laid_t = whole.rem_euclid(yard.ring_t);
    let sectors = (yard.ring_t / yard.sector_t).ceil().max(1.0) as u32;
    let rock_t = yard.ring_t / share;
    let density = book.kind(&yard.rock).map_or(1.0, |k| k.density_t_m3);
    Some(Shown {
        built: (whole / yard.ring_t) as u32,
        sector: ((laid_t / yard.sector_t) as u32 + 1).min(sectors),
        sectors,
        laid_t,
        ring_t: yard.ring_t,
        t_an_hour,
        days_left: (yard.ring_t - laid_t) / t_an_hour / 24.0,
        limit,
        load_every_h: yard.hold_t * share / t_an_hour,
        load_t: yard.hold_t,
        asteroid_m: crate::det_math::cbrt(rock_t / density * 6.0 / std::f64::consts::PI),
        power_gw: yard.power_gw,
        given_t,
        given_m2: given_t / yard.hull_t_m2,
        to_give_g: to_give_g(yard, &HomeStore::here(data)),
    })
}

#[cfg(test)]
#[path = "yard_tests.rs"]
mod tests;
