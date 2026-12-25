//! The whole ship's air (2026-12-21): what each ring's plants, soil, people and
//! machines do to the air everyone in it breathes.
//!
//! The operator, 2026-12-21, on giving the ship its own air as his home has:
//! "Yes, give it to a lane". The design, with every figure worked and sourced, is
//! docs/design/ship-life-support.md section 12; the numbers are
//! data/ship/air.ron. The home's own air is `life_support` (one home, its grow
//! rooms and its machines); this is the ring around it, and it solves with the
//! same exact balance (`life_support::relax`, `life_support::pull_share`).
//!
//! ONE AIR A RING. Each ring is sealed by its own edge walls (master plan 1.16,
//! 1.18), so each keeps its own. How much air a ring holds and how many homes
//! stand on it are read from the ship generator's plan (`RingSize`), never
//! written down again.
//!
//! WHERE THE CARBON IS. Five places, all counted in grams of carbon dioxide a
//! cubic metre of the ring's air, so they add up as they stand:
//!
//! ```text
//! the air  --caught by the plants-->  fresh sugar  --grown-->  what rots or is eaten
//!    ^------ burned within days ----------'                          |
//!    ^------ rotted over years, breathed out by people and animals --'
//! ```
//!
//! The other two are the methane the animals give off and what the scrubbers are
//! holding. Nothing leaves the five: a test adds them up over a year
//! (`the_carbon_only_moves`). Without the sugar and the soil the crops would empty
//! the air in weeks, because the ring's air holds only a few days of what they catch.
//!
//! OXYGEN goes the other way, 32 grams for every 44 of carbon dioxide, in every
//! one of those steps (a person's breath too, which really takes a little more:
//! their food's own oxygen balance is not modelled), so it closes as exactly.
//!
//! COST. Areas and heads are counted, never plants: a step is a few sums a ring,
//! the same for 16,005 gardens as for one. `a_step_is_cheap` measures it. Only
//! gameplay state; nothing is drawn.
//!
//! TWO PLAYERS AGREE WITH NOTHING SENT. Every game steps the air on the same quarter
//! hours of the shared clock (`SLICES_A_DAY`) and starts it the same way, a month
//! before it is first asked for (`RUN_UP_D`), so whoever joins a server when reads
//! the same figures (`two_players_on_one_clock_agree`). What has failed is the one thing
//! a game cannot work out from the clock, so it is a list of its own (`ShipAir::events`):
//! which kind, on which ring, from when to when. The air is worked out from the clock and
//! that list together, and worked out again from before the first event when the list
//! changes, so one who joins late still agrees with one who stayed.
//!
//! WHO READS IT. The ship's shared places (`engine::survival_env`, through
//! `ring_air`), and the Colony page's card (`ShipAirStatus`).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::farming::humidity::HumidityData;
use crate::life_support::{self, LifeSupportData, Slice};
use crate::sealing::{self, Hole, Hull};
use humanity_core::ecs::components::{lung_o2_kpa, SEA_LEVEL_KPA};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;

/// The numbers' path under the data folder. The copy built into the exe is
/// `embedded_data::SHIP_AIR_RON`.
pub const SHIP_AIR_FILE: &str = "ship/air.ron";

/// DataStore key of the `ShipAirModel`, read with the game's registries (absent
/// when there is no ship to size).
pub const MODEL_KEY: &str = "ship_air_model";

/// DataStore key of the air itself, `Mutex<ShipAir>`.
pub const STATE_KEY: &str = "ship_air";

/// DataStore key of what the Colony page's card shows, `Mutex<Option<ShipAirStatus>>`:
/// None until the air's first reading.
pub const STATUS_KEY: &str = "ship_air_status";

/// The ring the player's home stands on, counted from 0 at the bow: the world ship's
/// homes stand on its first ring (`humanity_ship::ring_plots`).
pub const HOME_RING: usize = 0;

/// The longest slice of a day solved in one go, in days: a quarter of an hour,
/// the home's own (`life_support::MAX_SLICE_H`), since a plant's catch is taken
/// from the air as the slice found it.
const MAX_SLICE_D: f64 = life_support::MAX_SLICE_H / 24.0;

/// The air moves on the day's own quarter hours, never on the moment a frame
/// happens to fall, so that every game on one clock takes the same steps.
const SLICES_A_DAY: f64 = 24.0 / life_support::MAX_SLICE_H;

/// A clock set back by less than this, in days, leaves the air where it is until the clock
/// catches up: on a server each word of the shared clock moves a player's by the trip's delay, and
/// a quarter hour must not be lived twice for it.
const NUDGE_BACK_D: f64 = 1.0 / 24.0;

/// How long before its first reading a new air starts, in days: from the start's
/// settled air into the day's own swing.
const RUN_UP_D: f64 = 30.0;

/// How far ahead the next line is looked for while something is failing, in days.
const LOOK_AHEAD_D: f64 = 60.0;

/// The longest gap caught up after a jump of the clock, in days. A ring left
/// alone is steady, so a longer time away ends where this one does.
const MAX_CATCH_UP_D: f64 = 90.0;

/// The longest a ring is worked out again over when something has failed on it, in days.
const LONGEST_RUN_UP_D: f64 = 3_650.0;

/// How long after everything lost in an event is back the air is still worked out from it,
/// in days: by then it has forgotten.
const FORGOTTEN_AFTER_D: f64 = 365.0;

/// Molar masses, g: a mole of each gas.
const CO2_MOL: f64 = 44.0095;
const O2_MOL: f64 = 31.9988;
const CH4_MOL: f64 = 16.0425;
/// Dry air's (the 1976 US Standard Atmosphere).
const AIR_MOL: f64 = 28.9644;

/// Grams of oxygen for every gram of carbon dioxide, caught or given back: one
/// molecule each.
const O2_PER_CO2: f64 = O2_MOL / CO2_MOL;

/// Grams of carbon dioxide holding the carbon of a gram of methane.
const CO2_PER_CH4: f64 = CO2_MOL / CH4_MOL;

// -- Data: data/ship/air.ron -----------------------------------------------------

/// One kind of planted ground (air.ron, THE PLANTS).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantCover {
    pub id: String,
    pub m2_per_home: f64,
    pub co2_g_m2_day: f64,
    pub at_ppm: f64,
    pub burned: f64,
    pub water_l_m2_day: f64,
}

/// What the air holds when a world starts.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartAir {
    pub co2_ppm: f64,
    pub o2_pct: f64,
    pub humidity: f64,
}

/// One kind of animal kept at the homes (air.ron, THE ANIMALS).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimalRow {
    /// Its data/creatures.csv and data/livestock/care.ron id.
    pub creature: String,
    pub per_home: f64,
}

/// The ring's condensers.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condensers {
    pub hold_humidity: f64,
    pub air_changes_h: f64,
}

/// The ring's carbon dioxide scrubbers.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scrubbers {
    pub rated_kg_day: f64,
    pub on_above_ppm: f64,
    pub give_back_below_ppm: f64,
}

/// The air a ring keeps to spare, and how what a hole lets out is made up (air.ron, THE SPARE AIR).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpareAir {
    pub share_of_ring: f64,
    pub let_in_t_h: f64,
    pub made_t_day: f64,
}

/// Where a reading stops being ordinary: `watch` is worth knowing, `act` is harming
/// people or about to (air.ron, THE LINES).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lines {
    pub watch_co2_ppm: f64,
    pub act_co2_ppm: f64,
    pub act_o2_pct: f64,
    pub act_o2_kpa: f64,
    pub watch_humidity: f64,
    pub act_humidity: f64,
}

/// What a failure turns down (air.ron, WHAT CAN FAIL).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Takes {
    Lamps,
    Condensers,
    Scrubbers,
    /// One kind of plant, by its id in `plants`.
    Plants(String),
    /// One kind of animal, by its creature's id: one of `animals`, or of the ring's herds.
    Animals(String),
}

/// One kind of failure.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FailureKind {
    pub id: String,
    pub takes: Takes,
    /// The share of it lost, 0 to 1.
    pub lost: f64,
    /// Days until all of it is back once mended, a little more each day; 0 is at once.
    pub back_days: f64,
}

/// What data/ship/air.ron holds. Its comments carry every source.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipAirData {
    pub temp_c: f64,
    pub start: StartAir,
    pub people_per_home: f64,
    pub kcal_per_person_day: f64,
    pub plants: Vec<PlantCover>,
    /// The id of the row above that the herds' pasture grows like. Its size is the ship generator's
    /// (`RingSize::pasture_m2`).
    pub pasture: String,
    pub animals: Vec<AnimalRow>,
    pub fresh_days: f64,
    pub rot_years: f64,
    pub condensers: Condensers,
    pub scrubbers: Scrubbers,
    pub methane_burner_air_changes_h: f64,
    pub spare_air: SpareAir,
    pub failures: Vec<FailureKind>,
    pub lines: Lines,
}

impl ShipAirData {
    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(d.fresh_days > 0.0 && d.rot_years > 0.0) {
            return Err("fresh_days and rot_years must be above 0".to_string());
        }
        if let Some(p) = d.plants.iter().find(|p| !(0.0..=1.0).contains(&p.burned) || p.m2_per_home < 0.0 || p.co2_g_m2_day < 0.0) {
            return Err(format!("plants row {}: burned is a share from 0 to 1, and the areas and rates are not below 0", p.id));
        }
        if !d.plants.iter().any(|p| p.id == d.pasture) {
            return Err(format!("pasture: '{}' is none of the plants named here", d.pasture));
        }
        let s = &d.spare_air;
        if !(0.0..=1.0).contains(&s.share_of_ring) || !(s.let_in_t_h >= 0.0 && s.made_t_day >= 0.0) {
            return Err("spare_air: share_of_ring is a share from 0 to 1, and the tonnes are not below 0".to_string());
        }
        for f in &d.failures {
            let known = match &f.takes {
                Takes::Plants(id) => d.plants.iter().any(|p| p.id == *id),
                // The herds are another file's: `ShipAirModel::load` looks for the animals.
                _ => true,
            };
            if !known || !(0.0..=1.0).contains(&f.lost) || !(f.back_days >= 0.0 && f.back_days.is_finite()) {
                return Err(format!("failures row {}: it takes one of the plants named here, lost is a share from 0 to 1, and back_days is not below 0", f.id));
            }
        }
        Ok(d)
    }

    /// The data folder's copy, else the one built into the exe, said in the log.
    /// Read through the shared loader, so saving the file in a running game reads it
    /// again (`engine::registry_reload`).
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, SHIP_AIR_FILE, Self::parse)
    }
}

// -- The ring's size, from the ship generator --------------------------------------

/// One ring as the air sees it: how much air it holds and how many homes share it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingSize {
    pub volume_m3: f64,
    pub homes: f64,
    /// The grass its herds have, m2, where no home stands (data/ship/animal_sections.ron).
    pub pasture_m2: f64,
}

/// The world ship's rings, alike in size: one of them, and how many. The ship is
/// the one data/ship/drums.ron names, planned by the generator; its air's volume is
/// the air's mass the plan reports over the density the plan weighed it at.
pub fn world_ship_rings(data_dir: &Path) -> Result<(RingSize, usize), String> {
    use humanity_ship::ship_gen::{self, GenData};
    let drums = humanity_ship::drums::Drums::load(data_dir)?;
    let data = GenData::load(data_dir)?;
    let (id, order) = data
        .orders
        .iter()
        .find(|(id, _)| *id == drums.world_ship)
        .ok_or_else(|| format!("no order for the world ship '{}'", drums.world_ship))?;
    let plan = ship_gen::generate(id, order, &data.rules, &data.bow);
    let (f, plot) = (&plan.figures, &data.rules.grid);
    let (rings, density) = (f.rings as f64, data.rules.air.floor_density_kg_m3);
    let grass = plan.rings.first().map_or(0, |r| r.grid.grass) as f64;
    let size = RingSize { volume_m3: f.mass.air_t * 1000.0 / density / rings, homes: f.homes_per_ring as f64, pasture_m2: grass * plot.cell_along_m * plot.cell_around_m };
    if !(rings >= 1.0 && size.volume_m3.is_finite() && size.volume_m3 > 0.0 && size.homes > 0.0) {
        return Err(format!("the world ship '{id}' has no ring with homes and air"));
    }
    Ok((size, f.rings as usize))
}

// -- The air -----------------------------------------------------------------------

/// How much of each thing is working, 1 all of it and 0 none: what a failure turns
/// down (`ShipAirModel::working_at`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Working {
    /// The sunline, over the plants.
    pub lights: f64,
    pub condensers: f64,
    pub scrubbers: f64,
    /// The share of each kind of plant standing (air.ron's ids); one not named is whole.
    #[serde(default)]
    pub plants: BTreeMap<String, f64>,
    /// The share of each kind of animal living, the same way.
    #[serde(default)]
    pub animals: BTreeMap<String, f64>,
    /// What the holes under the ring draw from it, as m2 of hole straight out of it, by the clock's seconds.
    #[serde(default)]
    pub hole_m2: f64,
}

impl Default for Working {
    fn default() -> Self {
        Self { lights: 1.0, condensers: 1.0, scrubbers: 1.0, plants: BTreeMap::new(), animals: BTreeMap::new(), hole_m2: 0.0 }
    }
}

impl Working {
    /// The reason (`words`) that names what is not whole, the most urgent first: a hole, the
    /// condensers' hours, the lights' days, then what takes weeks.
    fn failed(&self) -> Option<&'static str> {
        let lost = |m: &BTreeMap<String, f64>| m.values().any(|v| *v < 1.0);
        [
            (self.hole_m2 > 0.0, words::HOLE),
            (self.condensers < 1.0, words::CONDENSERS),
            (self.lights < 1.0, words::LIGHTS),
            (lost(&self.plants), words::PLANTS),
            (self.scrubbers < 1.0, words::SCRUBBERS),
            (lost(&self.animals), words::ANIMALS),
        ]
        .into_iter()
        .find_map(|(failed, why)| failed.then_some(why))
    }
}

/// One day's traffic in one ring's air. The gases are grams of carbon dioxide a
/// cubic metre, the water grams a cubic metre; `ShipAirModel::kg` turns one into
/// the ring's kilograms.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub caught: f64,
    pub burned: f64,
    pub rotted: f64,
    pub people: f64,
    #[serde(default)]
    pub animals: f64,
    /// Methane the animals gave off, g of methane a cubic metre.
    #[serde(default)]
    pub methane: f64,
    pub scrubbed: f64,
    pub given_back: f64,
    pub water_in: f64,
    pub condensed: f64,
    /// Water that found no room in the air: fog, and drips off cold panes.
    pub dew: f64,
    pub co2_low_ppm: f64,
    pub co2_high_ppm: f64,
    pub humidity_high: f64,
}

/// One ring's air and the carbon around it, all grams a cubic metre of the ring's
/// air (the carbon as carbon dioxide).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RingAir {
    pub co2_g_m3: f64,
    pub o2_g_m3: f64,
    pub vapour_g_m3: f64,
    /// Methane, g of methane a cubic metre.
    #[serde(default)]
    pub ch4_g_m3: f64,
    /// The sugar each kind of plant has caught and not yet used, by air.ron's id.
    pub fresh: BTreeMap<String, f64>,
    /// Everything grown and not yet rotted or eaten: soil, litter, stores of food.
    pub rot: f64,
    /// What the scrubbers have taken out and hold.
    pub held: f64,
    /// The carbon that went out through holes.
    #[serde(default)]
    pub lost: f64,
    /// What holes have let out and nothing has made up yet, kPa: the ring's pressure is that far under sea level's.
    #[serde(default)]
    pub missing_kpa: f64,
    /// The spare air used and not made again yet, in kPa of the ring's.
    #[serde(default)]
    pub spare_used_kpa: f64,
    #[serde(default)]
    pub working: Working,
    /// The day so far, and the last whole one.
    #[serde(default)]
    pub today: Day,
    #[serde(default)]
    pub yesterday: Day,
}

impl RingAir {
    /// All the carbon there is, as carbon dioxide, g a cubic metre of the ring.
    pub fn carbon(&self) -> f64 {
        self.co2_g_m3 + self.ch4_g_m3 * CO2_PER_CH4 + self.fresh.values().sum::<f64>() + self.rot + self.held + self.lost
    }
}

/// The ship's air: each ring's, and the moment of the game clock it stands at.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShipAir {
    /// Days on the game clock. The day is the clock's own, whatever its length.
    pub at_day: f64,
    pub rings: Vec<RingAir>,
    /// What has failed on them, and what has been mended lately. Changed only through
    /// `set_events`: the air is worked out from it. The shared world's server keeps it, so it is
    /// never in a game's own save.
    #[serde(skip)]
    pub events: Vec<AirEvent>,
    /// The ship's holes, open and mended, taken from `sealing` each tick (`set_holes`).
    #[serde(skip)]
    pub holes: Vec<Hole>,
}

/// The days something on a list changes, in order. Between two of them nothing does, so what was worked out for one
/// quarter hour of such a stretch holds for the rest of it: ten years are 350,000 quarter hours, and a server may
/// send as long a list as it likes.
struct Turns(Vec<f64>);

impl Turns {
    fn new(days: impl Iterator<Item = f64>) -> Self {
        let mut days: Vec<f64> = days.collect();
        days.sort_by(f64::total_cmp);
        Self(days)
    }

    /// The number of the stretch day `day` is in.
    fn stretch(&self, day: f64) -> usize {
        self.0.partition_point(|d| *d <= day)
    }

    /// The stretch `from..to` lies in; None when something changes in the middle of it.
    fn whole(&self, from: f64, to: f64) -> Option<usize> {
        let n = self.stretch(from);
        (self.0.partition_point(|d| *d < to) == n).then_some(n)
    }
}

/// A hall or strip with holes to space in it, while its ring is worked out.
struct HoledPart<'a> {
    part: &'a str,
    holes: Vec<&'a Hole>,
    /// The last share of its ring's pressure worked out for it, and for what: m2 open, and the ring's kPa.
    share: (f64, f64, f64),
}

impl HoledPart<'_> {
    /// What it draws from its ring at `kpa`, as m2 of hole straight out of it by the clock's seconds, with each hole
    /// open as `open` says (`Hole::open_share`).
    fn draws(&mut self, hull: &Hull, kpa: f64, open: impl Fn(&Hole) -> (f64, f64)) -> f64 {
        let (m2, real) = self.holes.iter().map(|h| (h.m2, open(h))).fold((0.0, 0.0), |sum, (m2, o)| (sum.0 + m2 * o.0, sum.1 + m2 * o.1));
        if m2 <= 0.0 {
            return 0.0;
        }
        if (self.share.0, self.share.1) != (m2, kpa) {
            self.share = (m2, kpa, hull.share_left(self.part, m2, kpa));
        }
        real * self.share.2
    }
}

/// Every hole to space under one ring, while its air is worked out. The ring's pressure is taken to the nearest half
/// kPa, which is within 1 part in 5,000 of what they draw.
struct Holed<'a> {
    hull: Option<&'a Hull>,
    parts: Vec<HoledPart<'a>>,
    turns: Turns,
    /// The last sum that holds for a whole stretch: which one, at what pressure, and what it came to.
    known: Option<(usize, f64, f64)>,
}

impl<'a> Holed<'a> {
    fn under(hull: Option<&'a Hull>, holes: &'a [Hole], ring: usize) -> Self {
        let mut parts: BTreeMap<&str, Vec<&Hole>> = BTreeMap::new();
        for h in holes.iter().filter(|h| h.to == sealing::SPACE && hull.and_then(|hull| hull.ring_of(&h.part)) == Some(ring)) {
            parts.entry(&h.part).or_default().push(h);
        }
        let turns = Turns::new(parts.values().flatten().flat_map(|h| h.speeds.iter().map(|s| s.0).chain(h.mended)));
        Self { hull, parts: parts.into_iter().map(|(part, holes)| HoledPart { part, holes, share: (0.0, 0.0, 0.0) }).collect(), turns, known: None }
    }

    /// What they draw together at `kpa` with each open as `open` says.
    fn sum(&mut self, near: f64, open: impl Fn(&Hole) -> (f64, f64)) -> f64 {
        #[cfg(test)]
        tests::WORKED.with(|n| n.set(n.get() + 1));
        self.hull.map_or(0.0, |hull| self.parts.iter_mut().map(|p| p.draws(hull, near, &open)).sum())
    }

    /// The same over `from..to`, days on the clock.
    fn draws(&mut self, kpa: f64, from: f64, to: f64) -> f64 {
        let near = nearest_half(kpa);
        let whole = self.turns.whole(from, to);
        match self.known {
            Some((n, at, m2)) if whole == Some(n) && at == near => m2,
            _ => {
                let m2 = self.sum(near, |h| h.open_share(from, to));
                self.known = whole.map(|n| (n, near, m2));
                m2
            }
        }
    }

    /// The same as they stand now.
    fn draws_now(&mut self, kpa: f64) -> f64 {
        self.sum(nearest_half(kpa), Hole::open_now)
    }
}

fn nearest_half(kpa: f64) -> f64 {
    (kpa * 2.0).round() / 2.0
}

/// The most failures a world keeps, and the most a game takes from its server.
pub const MOST_EVENTS: usize = 64;

/// Something that failed on a ring: which kind (air.ron's `failures` id), and when.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirEvent {
    pub kind: String,
    /// The ring, counted from 0 at the bow.
    pub ring: usize,
    /// The day of the game clock it began on, and the day it was mended.
    pub began: f64,
    #[serde(default)]
    pub mended: Option<f64>,
}

impl ShipAir {
    /// Take `events` as what has failed. When that is news, the air is worked out again at the
    /// next step, from before the first of them. The first `MOST_EVENTS`: a server that sends more is not one of ours.
    pub fn set_events(&mut self, mut events: Vec<AirEvent>) {
        events.truncate(MOST_EVENTS);
        if self.events != events {
            self.events = events;
            self.rings.clear();
        }
    }

    /// The same for the ship's holes.
    pub fn set_holes(&mut self, holes: Vec<Hole>) {
        if self.holes != holes {
            self.holes = holes;
            self.rings.clear();
        }
    }

    /// Not started yet: a new game's, which its first step settles.
    pub fn is_empty(&self) -> bool {
        self.rings.is_empty()
    }
}

/// One kind of animal on a ring: how many, and what one breathes a day.
#[derive(Debug, Clone, PartialEq)]
pub struct Herd {
    pub creature: String,
    pub heads: f64,
    pub co2_g_day: f64,
    pub methane_g_day: f64,
}

/// The animals on a ring of `size`: the homes' own (`data`) and the ring's herds
/// (data/ship/animal_sections.ron, whose young count as so many more breaths), each kind's breath from
/// data/livestock/care.ron at its weight in data/creatures.csv. One of the homes' animals either file does not
/// know is said in the log and left out. A herds file that breaks its own rules is refused for the copy built in.
pub fn herds(data: &ShipAirData, size: RingSize, data_dir: &Path) -> Result<Vec<Herd>, String> {
    let care = crate::animal_care::CareData::load(data_dir);
    let creatures = humanity_core::embedded_data::load_data_or_embedded(data_dir, "creatures.csv", crate::livestock::CreatureRegistry::from_csv)?;
    // Each kind, its heads, and how many of it breathe for each head.
    let mut kinds: Vec<(String, f64, f64)> = data.animals.iter().map(|a| (a.creature.clone(), a.per_home.max(0.0) * size.homes, 1.0)).collect();
    match crate::ship_herds::ShipHerds::load(data_dir) {
        Ok(h) => kinds.extend(h.animals().map(|a| (a.creature.clone(), a.heads, 1.0 + a.young))),
        Err(e) => log::warn!("{}: {e}; the ring keeps no herds", crate::ship_herds::SECTIONS_FILE),
    }
    let mut out = Vec::new();
    for (creature, heads, breathing) in kinds {
        let (Some(sp), Some(def)) = (care.species.get(&creature), creatures.get(&creature)) else {
            log::warn!("the ring's animals: data/livestock/care.ron and data/creatures.csv do not both hold '{creature}'; it breathes nothing");
            continue;
        };
        out.push(Herd {
            creature,
            heads,
            co2_g_day: sp.breath.day(f64::from(def.weight_kg)).co2_g_day * breathing,
            methane_g_day: sp.breath.methane_g_day() * breathing,
        });
    }
    Ok(out)
}

/// Everything the balance needs that does not change while the game runs.
#[derive(Debug, Clone)]
pub struct ShipAirModel {
    pub data: ShipAirData,
    /// The halls under the rings, for what a hole in one draws. None: a hole draws nothing.
    pub hull: Option<Hull>,
    pub size: RingSize,
    pub rings: usize,
    pub herds: Vec<Herd>,
    life: LifeSupportData,
    gases: HumidityData,
    /// The sunline's day as shares of a whole one: when it lights the plants and
    /// when it stops.
    day: (f64, f64),
}

impl ShipAirModel {
    pub fn new(data: ShipAirData, size: RingSize, rings: usize, herds: Vec<Herd>, life: LifeSupportData, gases: HumidityData, sunline_h: (f64, f64)) -> Self {
        Self { data, hull: None, size, rings, herds, life, gases, day: (sunline_h.0 / 24.0, sunline_h.1 / 24.0) }
    }

    /// The world ship's, from the data folder. Err says why there is none.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let (size, rings) = world_ship_rings(data_dir)?;
        let sun = humanity_ship::sunline::Sunline::load(data_dir)?;
        let data = ShipAirData::load(data_dir)?;
        let herds = herds(&data, size, data_dir)?;
        for f in &data.failures {
            if let Takes::Animals(id) = &f.takes {
                if !herds.iter().any(|h| h.creature == *id) {
                    log::warn!("{SHIP_AIR_FILE}: failures row {} takes '{id}', and the ring has none, so it takes nothing", f.id);
                }
            }
        }
        let hull = Hull::of_ship(data_dir).map_err(|e| log::warn!("the ship's parts: {e}; a hole takes nothing from a ring")).ok();
        let model = Self::new(
            data,
            size,
            rings,
            herds,
            LifeSupportData::load(),
            HumidityData::load(),
            (f64::from(sun.dawn_h), f64::from(sun.dusk_h)),
        );
        Ok(Self { hull, ..model })
    }

    /// The ring's air a home's share of it is, m3.
    pub fn m3_per_home(&self) -> f64 {
        self.size.volume_m3 / self.size.homes
    }

    /// `g_m3` of anything in the whole ring's air, kg.
    pub fn kg(&self, g_m3: f64) -> f64 {
        g_m3 * self.size.volume_m3 / 1000.0
    }

    pub fn co2_ppm(&self, air: &RingAir) -> f64 {
        life_support::co2_ppm(&self.gases, air.co2_g_m3, self.data.temp_c)
    }

    /// The oxygen's share of the air by volume, percent.
    pub fn o2_pct(&self, air: &RingAir) -> f64 {
        air.o2_g_m3 / life_support::pure_g_m3(&self.gases, self.life.o2_molar_mass, self.data.temp_c) * 100.0
    }

    /// A ring's air, tonnes, at sea level's pressure.
    pub fn full_t(&self) -> f64 {
        life_support::pure_g_m3(&self.gases, AIR_MOL, self.data.temp_c) * self.size.volume_m3 / 1.0e6
    }

    /// The ring's pressure, kPa. Plants, people and soil put back about what they take, so only a hole moves it.
    pub fn pressure_kpa(&self, air: &RingAir) -> f64 {
        (f64::from(SEA_LEVEL_KPA) - air.missing_kpa).max(0.0)
    }

    /// Parts of methane in a million by volume.
    pub fn methane_ppm(&self, air: &RingAir) -> f64 {
        air.ch4_g_m3 / life_support::pure_g_m3(&self.gases, CH4_MOL, self.data.temp_c) * 1e6
    }

    /// Relative humidity, 0 to 1.
    pub fn humidity(&self, air: &RingAir) -> f64 {
        self.gases.rh_of(air.vapour_g_m3, self.data.temp_c)
    }

    /// The ground `p` covers on a ring, m2: the homes' share of it, and the pasture's if it is that grass.
    fn m2(&self, p: &PlantCover) -> f64 {
        p.m2_per_home * self.size.homes + if p.id == self.data.pasture { self.size.pasture_m2 } else { 0.0 }
    }

    /// What a day of full light lets `p` catch in air at `ppm`, g of carbon dioxide
    /// a cubic metre of the ring.
    fn catch_g_m3_day(&self, p: &PlantCover, ppm: f64) -> f64 {
        let at = self.life.co2_factor(p.at_ppm);
        if at <= 0.0 {
            return 0.0;
        }
        self.m2(p) * p.co2_g_m2_day * self.life.co2_factor(ppm) / at / self.size.volume_m3
    }

    /// What one person takes in of oxygen and gives out of carbon dioxide in a day, kg.
    pub fn breath_kg_day(&self) -> (f64, f64) {
        let b = self.life.breath(self.data.kcal_per_person_day);
        (b.o2_g_day / 1000.0, b.co2_g_day / 1000.0)
    }

    /// What the ring's people breathe out a day, g of carbon dioxide a cubic metre.
    fn people_g_m3_day(&self) -> f64 {
        self.life.breath(self.data.kcal_per_person_day).co2_g_day * self.data.people_per_home / self.m3_per_home()
    }

    /// What the ring's animals give off a day, each kind at the share of it living: grams of carbon
    /// dioxide and of methane a cubic metre.
    fn animals_g_m3_day(&self, living: &BTreeMap<String, f64>) -> (f64, f64) {
        let mut sum = (0.0, 0.0);
        for h in &self.herds {
            let heads = h.heads * living.get(&h.creature).copied().unwrap_or(1.0).clamp(0.0, 1.0);
            sum.0 += heads * h.co2_g_day;
            sum.1 += heads * h.methane_g_day;
        }
        (sum.0 / self.size.volume_m3, sum.1 / self.size.volume_m3)
    }

    /// The water people breathe out a day, g a cubic metre.
    fn people_water_g_m3_day(&self) -> f64 {
        self.life.breath(self.data.kcal_per_person_day).water_g_day * self.data.people_per_home / self.m3_per_home()
    }

    /// A ring as a new world finds it: the start's air, over plants and soil that
    /// match it, so that with nothing wrong the air stays where it starts. What has
    /// grown and not rotted is as much as makes the rotting and the eating come to
    /// what grows.
    pub fn settled(&self) -> RingAir {
        let d = &self.data;
        let mut air = RingAir {
            co2_g_m3: life_support::co2_g_m3(&self.gases, d.start.co2_ppm, d.temp_c),
            o2_g_m3: d.start.o2_pct / 100.0 * life_support::pure_g_m3(&self.gases, self.life.o2_molar_mass, d.temp_c),
            vapour_g_m3: self.gases.vapour_at(d.start.humidity, d.temp_c),
            ..RingAir::default()
        };
        let mut grown = 0.0;
        for p in &d.plants {
            let day = self.catch_g_m3_day(p, d.start.co2_ppm);
            air.fresh.insert(p.id.clone(), day * d.fresh_days);
            grown += day * (1.0 - p.burned);
        }
        let (co2, methane) = self.animals_g_m3_day(&BTreeMap::new());
        air.rot = (grown - self.people_g_m3_day() - co2 - methane * CO2_PER_CH4).max(0.0) * d.rot_years * 365.0;
        air
    }

    /// The share of `from..to` (days) the sunline lights the plants, over the share
    /// of a day it does: 1 on average, so a day's catch is the daily rate.
    fn light(&self, from: f64, to: f64) -> f64 {
        let (dawn, dusk) = self.day;
        if to <= from || dusk <= dawn {
            return 0.0;
        }
        let start = from.floor();
        let mut lit = 0.0;
        for d in [start, start + 1.0] {
            lit += (to.min(d + dusk) - from.max(d + dawn)).max(0.0);
        }
        lit / (to - from) / (dusk - dawn)
    }

    /// Carry one ring's air from day `from` to day `to` of the game clock.
    pub fn step(&self, air: &mut RingAir, from: f64, to: f64) {
        let mut t = from;
        while t < to {
            // Never across midnight, so a day's figures are that day's.
            let midnight = t.floor() + 1.0;
            let end = to.min(t + MAX_SLICE_D).min(midnight);
            self.slice(air, t, end);
            if end >= midnight {
                air.yesterday = std::mem::take(&mut air.today);
            }
            if end <= t {
                break; // the clock is past what an f64 day can split
            }
            t = end;
        }
    }

    /// One slice, `from..to` inside one day.
    fn slice(&self, air: &mut RingAir, from: f64, to: f64) {
        let d = &self.data;
        let (days, hours) = (to - from, (to - from) * 24.0);
        if days <= 0.0 {
            return;
        }
        let ppm = self.co2_ppm(air);
        let light = self.light(from, to) * air.working.lights.clamp(0.0, 1.0);

        // THE PLANTS: what they reach for, and what they do with what they held.
        let burn_share = 1.0 - crate::det_math::exp(-days / d.fresh_days);
        let (mut reach, mut burned, mut grown, mut water) = (0.0, 0.0, 0.0, 0.0);
        let mut wants = Vec::with_capacity(d.plants.len());
        for p in &d.plants {
            let standing = air.working.plants.get(&p.id).copied().unwrap_or(1.0).clamp(0.0, 1.0);
            let want = self.catch_g_m3_day(p, ppm) * days * light * standing;
            wants.push(want);
            reach += want;
            water += self.m2(p) * p.water_l_m2_day * 1000.0 / self.size.volume_m3 * days * light * standing;
            if let Some(f) = air.fresh.get_mut(&p.id) {
                let used = *f * burn_share;
                *f -= used;
                burned += used * p.burned;
                grown += used * (1.0 - p.burned);
            }
        }
        // WHAT ROTS AND WHAT IS EATEN comes out of what grew.
        let rotted = air.rot * (1.0 - crate::det_math::exp(-days / (d.rot_years * 365.0)));
        let (animals, methane) = self.animals_g_m3_day(&air.working.animals);
        let wanted = (self.people_g_m3_day() + animals + methane * CO2_PER_CH4) * days;
        // With nothing left to eat, nobody breathes: the same share short for all.
        let fed = if wanted > 0.0 { ((air.rot - rotted).max(0.0) / wanted).min(1.0) } else { 0.0 };
        let (people, animals, methane) = (self.people_g_m3_day() * days * fed, animals * days * fed, methane * days * fed);
        air.rot += grown - rotted - people - animals - methane * CO2_PER_CH4;

        // THE METHANE, and the burner that turns it into carbon dioxide.
        let changes = self.data.methane_burner_air_changes_h.max(0.0);
        let r = life_support::relax(air.ch4_g_m3, methane / hours, &[(changes, 0.0)], hours, f64::INFINITY);
        air.ch4_g_m3 = r.x;
        let flared = r.to_sink(changes, 0.0, hours) * CO2_PER_CH4;

        // THE SCRUBBERS: a pull on the air above their line, and their store given
        // back below the other.
        let pure = life_support::co2_g_m3(&self.gases, 1.0, d.temp_c);
        let rated = d.scrubbers.rated_kg_day * 1000.0 / 24.0 / self.size.volume_m3 / (self.life.scrubber_rated_ppm.max(1.0) * pure);
        let gain = rated.max(0.0) * air.working.scrubbers.clamp(0.0, 1.0);
        let given_back = if ppm < d.scrubbers.give_back_below_ppm {
            let short = (d.scrubbers.give_back_below_ppm - ppm) * pure;
            (d.scrubbers.rated_kg_day.max(0.0) * 1000.0 / self.size.volume_m3 * days).min(short).min(air.held)
        } else {
            0.0
        };

        // THE CARBON DIOXIDE.
        let source = (burned + rotted + people + animals + flared + given_back - reach) / hours;
        let slice = Slice { source, sinks: &[], hours, ceiling: f64::INFINITY };
        let share = life_support::pull_share(air.co2_g_m3, d.scrubbers.on_above_ppm * pure, gain, 0.0, &slice);
        let r = life_support::relax(air.co2_g_m3, source, &[(share * gain, 0.0)], hours, f64::INFINITY);
        let scrubbed = r.to_sink(share * gain, 0.0, hours);
        air.co2_g_m3 = r.x;
        air.held += scrubbed - given_back;
        // The plants caught what they reached for, less what was not there to catch.
        let caught = (reach - r.short).max(0.0);
        for (p, want) in d.plants.iter().zip(wants) {
            if want > 0.0 {
                *air.fresh.entry(p.id.clone()).or_insert(0.0) += want * caught / reach;
            }
        }

        // THE OXYGEN, the same steps the other way. A gut makes its methane without any, so that much
        // less is breathed in; burning it takes two molecules for each.
        let made_without = methane * CO2_PER_CH4;
        air.o2_g_m3 = (air.o2_g_m3 + (caught - burned - rotted - people - (animals - made_without) - 2.0 * flared) * O2_PER_CO2).max(0.0);

        // THE WATER: breathed out by the plants and the people, taken by the cold
        // coils, and past saturation it is fog and dew.
        let water_in = water + self.people_water_g_m3_day() * days;
        let full = self.gases.vapour_at(1.0, d.temp_c);
        let coil = life_support::coil_vapour(&self.gases, &self.life, d.temp_c);
        let changes = d.condensers.air_changes_h.max(0.0) * air.working.condensers.clamp(0.0, 1.0);
        let slice = Slice { source: water_in / hours, sinks: &[], hours, ceiling: full };
        let share = life_support::pull_share(air.vapour_g_m3, d.condensers.hold_humidity * full, changes, coil, &slice);
        let r = life_support::relax(air.vapour_g_m3, water_in / hours, &[(share * changes, coil)], hours, full);
        air.vapour_g_m3 = r.x;

        if air.working.hole_m2 > 0.0 || air.spare_used_kpa > 0.0 || air.missing_kpa > 0.0 {
            self.holed(air, hours);
        }

        // The day's figures.
        let now = self.co2_ppm(air) * self.of_what_is_left(air);
        let rh = self.humidity(air);
        let day = &mut air.today;
        let first = day.co2_high_ppm == 0.0;
        day.co2_low_ppm = if first { now } else { day.co2_low_ppm.min(now) };
        day.co2_high_ppm = day.co2_high_ppm.max(now);
        day.humidity_high = day.humidity_high.max(rh);
        day.caught += caught;
        day.burned += burned;
        day.rotted += rotted;
        day.people += people;
        day.animals += animals;
        day.methane += methane;
        day.scrubbed += scrubbed;
        day.given_back += given_back;
        day.water_in += water_in;
        day.condensed += r.to_sink(share * changes, coil, hours);
        day.dew += r.over;
    }

    /// THE HOLES take the same share of everything in `hours`; the spare air makes it up while there is any, and
    /// the fleet makes more of that.
    fn holed(&self, air: &mut RingAir, hours: f64) {
        let took = -crate::det_math::exp_m1(-sealing::out_m3_s_m2() * air.working.hole_m2 * hours * 3600.0 / self.size.volume_m3);
        let gone = self.pressure_kpa(air) * took;
        air.lost += (air.co2_g_m3 + air.ch4_g_m3 * CO2_PER_CH4) * took;
        for g in [&mut air.co2_g_m3, &mut air.o2_g_m3, &mut air.vapour_g_m3, &mut air.ch4_g_m3] {
            *g *= 1.0 - took;
        }
        let (full, s) = (f64::from(SEA_LEVEL_KPA), &self.data.spare_air);
        let a_tonne = full / self.full_t();
        air.spare_used_kpa = (air.spare_used_kpa - s.made_t_day * hours / 24.0 * a_tonne).max(0.0);
        let left = (s.share_of_ring * full - air.spare_used_kpa).max(0.0);
        let short = air.missing_kpa + gone;
        let fill = short.min(left).min(s.let_in_t_h * hours * a_tonne);
        air.missing_kpa = short - fill;
        air.spare_used_kpa += fill;
        air.o2_g_m3 += fill / full * self.data.start.o2_pct / 100.0 * life_support::pure_g_m3(&self.gases, self.life.o2_molar_mass, self.data.temp_c);
    }

    /// The parts under ring `ring` with a hole to space open in them, each once.
    fn holed_parts(&self, holes: &[Hole], ring: usize) -> Vec<String> {
        let Some(hull) = &self.hull else { return Vec::new() };
        let mut parts: Vec<String> = holes.iter().filter(|h| h.mended.is_none() && h.to == sealing::SPACE && hull.ring_of(&h.part) == Some(ring)).map(|h| h.part.clone()).collect();
        parts.sort();
        parts.dedup();
        parts
    }

    /// What is working on ring `ring` at day `day`, from what has failed there. Of two failures of
    /// one thing the worse counts, since what is lost already cannot be lost again.
    pub fn working_at(&self, events: &[AirEvent], ring: usize, day: f64) -> Working {
        #[cfg(test)]
        tests::WORKED.with(|n| n.set(n.get() + 1));
        let mut w = Working::default();
        for e in events.iter().filter(|e| e.ring == ring && e.began <= day) {
            let Some(kind) = self.data.failures.iter().find(|f| f.id == e.kind) else { continue };
            let still_lost = match e.mended {
                Some(m) if day >= m && kind.back_days > 0.0 => (1.0 - (day - m) / kind.back_days).max(0.0),
                Some(m) if day >= m => 0.0,
                _ => 1.0,
            };
            let left = 1.0 - kind.lost * still_lost;
            if left >= 1.0 {
                continue;
            }
            let least = |of: &mut BTreeMap<String, f64>, id: &String| {
                let v = of.entry(id.clone()).or_insert(1.0);
                *v = v.min(left);
            };
            match &kind.takes {
                Takes::Lamps => w.lights = w.lights.min(left),
                Takes::Condensers => w.condensers = w.condensers.min(left),
                Takes::Scrubbers => w.scrubbers = w.scrubbers.min(left),
                Takes::Plants(id) => least(&mut w.plants, id),
                Takes::Animals(id) => least(&mut w.animals, id),
            }
        }
        w
    }

    /// The day all that `e` took is back; None while it is not mended.
    fn back_by(&self, e: &AirEvent) -> Option<f64> {
        let back = self.data.failures.iter().find(|f| f.id == e.kind).map_or(0.0, |f| f.back_days);
        e.mended.map(|m| m + back)
    }

    /// Whether the air has forgotten `e` by day `day`: all it took has been back for a year.
    fn forgotten(&self, e: &AirEvent, day: f64) -> bool {
        self.back_by(e).is_some_and(|back| day - back > FORGOTTEN_AFTER_D)
    }

    /// Carry ring `ring`'s air from quarter hour `from` to quarter hour `to` (days on the clock,
    /// both on the grid) through what has failed there. It is left with what is working NOW, a little after
    /// `to`, so what fails or is mended inside a quarter hour is known at once and not at the end of it.
    fn run(&self, air: &mut RingAir, events: &[AirEvent], holes: &[Hole], ring: usize, from: f64, to: f64, now: f64) {
        if events.iter().all(|e| e.ring != ring) && holes.is_empty() {
            air.working = Working::default();
            return self.step(air, from, to);
        }
        let mut holed = Holed::under(self.hull.as_ref(), holes, ring);
        let here = || events.iter().filter(|e| e.ring == ring);
        let turns = Turns::new(here().flat_map(|e| [Some(e.began), e.mended, self.back_by(e)]).flatten());
        // The stretch `air.working` is worked out for. None while something is coming back, a little each quarter hour.
        let mut known = None;
        let on_grid = |day: f64| (day * SLICES_A_DAY).round() as i64;
        for q in on_grid(from)..on_grid(to) {
            let (a, b) = (q as f64 / SLICES_A_DAY, (q + 1) as f64 / SLICES_A_DAY);
            let stretch = turns.stretch(a);
            if known != Some(stretch) {
                air.working = self.working_at(events, ring, a);
                let coming_back = here().any(|e| e.mended.is_some_and(|m| m <= a) && self.back_by(e).is_some_and(|back| a < back));
                known = (!coming_back).then_some(stretch);
            }
            air.working.hole_m2 = holed.draws(self.pressure_kpa(air), a, b);
            self.step(air, a, b);
        }
        // All on the lists has happened, though a game's clock may be a moment behind its server's.
        let now = events.iter().map(|e| e.mended.unwrap_or(e.began)).fold(now, f64::max);
        air.working = Working { hole_m2: holed.draws_now(self.pressure_kpa(air)), ..self.working_at(events, ring, now) };
    }

    /// Bring the whole ship's air up to the last quarter hour before day `now`; true when
    /// it moved. A ship with no air yet, one saved with another number of rings, or one whose
    /// events have changed starts settled `RUN_UP_D` before, or that long before the first event;
    /// a clock set back (past `NUDGE_BACK_D`) only takes the new time, unless something has failed.
    pub fn advance(&self, ship: &mut ShipAir, now: f64) -> bool {
        if !now.is_finite() {
            return false;
        }
        // The hair more is for a quarter hour an f64 holds as just under itself.
        let to = (now * SLICES_A_DAY + 1e-6).floor() / SLICES_A_DAY;
        ship.events.retain(|e| !self.forgotten(e, to));
        let gone = to - ship.at_day;
        let failing = !(ship.events.is_empty() && ship.holes.is_empty());
        if ship.rings.len() != self.rings || (failing && gone <= -NUDGE_BACK_D) {
            let first = ship.events.iter().map(|e| e.began).chain(ship.holes.iter().map(|h| h.began)).map(f64::floor).fold(to.floor(), f64::min).max(to.floor() - LONGEST_RUN_UP_D);
            ship.rings = (0..self.rings)
                .map(|ring| {
                    let mut air = self.settled();
                    self.run(&mut air, &ship.events, &ship.holes, ring, first - RUN_UP_D, to, now);
                    air
                })
                .collect();
            ship.at_day = to;
            return true;
        }
        if gone > 0.0 {
            // Whole days are left out of a long gap, so the hour the air stands at is kept; none
            // are while something is failing, since the air is not steady then.
            let longest = if failing { LONGEST_RUN_UP_D } else { MAX_CATCH_UP_D };
            let from = ship.at_day + (gone - longest).max(0.0).ceil();
            for (i, ring) in ship.rings.iter_mut().enumerate() {
                self.run(ring, &ship.events, &ship.holes, i, from, to, now);
            }
        } else if gone > -NUDGE_BACK_D {
            return false;
        }
        ship.at_day = to;
        true
    }

    /// `o2_pct`, `co2_ppm` and `methane_ppm` count what there is against a full ring's air. Times this, they are
    /// its share of the air that is left: what a person there breathes, and what the card says.
    fn of_what_is_left(&self, air: &RingAir) -> f64 {
        let kpa = self.pressure_kpa(air);
        if kpa > 0.0 { f64::from(SEA_LEVEL_KPA) / kpa } else { 0.0 }
    }

    /// The air a person breathes on a ring whose air is `air`.
    pub fn breathed(&self, air: &RingAir) -> BreathedAir {
        let of = self.of_what_is_left(air);
        BreathedAir {
            temp_c: self.data.temp_c as f32,
            humidity: self.humidity(air).clamp(0.0, 1.0) as f32,
            pressure_kpa: self.pressure_kpa(air) as f32,
            o2_pct: (self.o2_pct(air) * of) as f32,
            co2_ppm: (self.co2_ppm(air) * of) as f32,
        }
    }
}

// -- What a person breathes, and what the page shows -----------------------------------

/// The air at a place on the ring, as the survival context wants it. A holed ring's pressure is under the
/// ordinary one, and a holed hall's under its ring's (`sealing`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreathedAir {
    pub temp_c: f32,
    /// Relative humidity, 0 to 1.
    pub humidity: f32,
    pub pressure_kpa: f32,
    /// Oxygen, percent of the mix.
    pub o2_pct: f32,
    /// Carbon dioxide, parts per million.
    pub co2_ppm: f32,
}

/// Let `grams` of oxygen into the home ring's air: what a refinery frees from rock. Nothing with no ship, or
/// before its air has first run (it then starts settled).
pub fn free_oxygen(data: &DataStore, grams: f64) {
    let Some(model) = data.get::<ShipAirModel>(MODEL_KEY) else { return };
    if let Some(Ok(mut ship)) = data.get::<Mutex<ShipAir>>(STATE_KEY).map(|m| m.lock()) {
        if let Some(air) = ship.rings.get_mut(HOME_RING) {
            air.o2_g_m3 += grams / model.size.volume_m3;
        }
    }
}

/// The gases of a ring's air, g a cubic metre: what a home that stands open under the ship's roof
/// airs into (`farming::humidity`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RingGases {
    pub vapour_g_m3: f64,
    pub co2_g_m3: f64,
    pub o2_g_m3: f64,
}

/// The gases on ring `ring` now; None with no ship, or before its first step.
pub fn ring_gases(data: &DataStore, ring: usize) -> Option<RingGases> {
    let ship = data.get::<Mutex<ShipAir>>(STATE_KEY)?.lock().ok()?;
    ship.rings.get(ring).map(|a| RingGases { vapour_g_m3: a.vapour_g_m3, co2_g_m3: a.co2_g_m3, o2_g_m3: a.o2_g_m3 })
}

/// The air on ring `ring` now; None with no ship, or before its first step.
pub fn ring_air(data: &DataStore, ring: usize) -> Option<BreathedAir> {
    let model = data.get::<ShipAirModel>(MODEL_KEY)?;
    let ship = data.get::<Mutex<ShipAir>>(STATE_KEY)?.lock().ok()?;
    ship.rings.get(ring).map(|air| model.breathed(air))
}

/// Every key a `ShipAirStatus` can carry, in data/i18n/en.json.
pub mod words {
    pub const GOOD: &str = "ship_air.state.good";
    pub const WATCH: &str = "ship_air.state.watch";
    pub const ACT: &str = "ship_air.state.act";
    /// The reason is one whole sentence: what has failed, else which line is passed.
    pub const STEADY: &str = "ship_air.reason.steady";
    pub const HOLE: &str = "ship_air.reason.hole";
    pub const THIN: &str = "ship_air.reason.thin";
    pub const LIGHTS: &str = "ship_air.reason.lights";
    pub const CONDENSERS: &str = "ship_air.reason.condensers";
    pub const PLANTS: &str = "ship_air.reason.plants";
    pub const ANIMALS: &str = "ship_air.reason.animals";
    pub const SCRUBBERS: &str = "ship_air.reason.scrubbers";
    pub const CO2_HARM: &str = "ship_air.reason.co2_harm";
    pub const O2_LOW: &str = "ship_air.reason.o2_low";
    pub const FOG: &str = "ship_air.reason.fog";
    pub const CO2_HIGH: &str = "ship_air.reason.co2_high";
    pub const DAMP: &str = "ship_air.reason.damp";
    /// The lines `next` can name.
    pub const LINE_THIN: &str = "ship_air.line.thin";
    pub const LINE_CO2_WATCH: &str = "ship_air.line.co2_watch";
    pub const LINE_CO2_ACT: &str = "ship_air.line.co2_act";
    pub const LINE_O2_ACT: &str = "ship_air.line.o2_act";
    pub const LINE_DAMP: &str = "ship_air.line.damp";
    pub const LINE_FOG: &str = "ship_air.line.fog";
    /// Who takes carbon dioxide in and who gives it back.
    pub const BY_PLANTS: &str = "ship_air.flow.plants";
    pub const BY_SOIL: &str = "ship_air.flow.soil";
    pub const BY_PEOPLE: &str = "ship_air.flow.people";
    pub const BY_ANIMALS: &str = "ship_air.flow.animals";
    pub const BY_MACHINES: &str = "ship_air.flow.machines";

    pub const ALL: [&str; 27] = [
        GOOD, WATCH, ACT, STEADY, HOLE, THIN, LIGHTS, CONDENSERS, PLANTS, ANIMALS, SCRUBBERS, CO2_HARM, O2_LOW, FOG, CO2_HIGH, DAMP,
        LINE_THIN, LINE_CO2_WATCH, LINE_CO2_ACT, LINE_O2_ACT, LINE_DAMP, LINE_FOG, BY_PLANTS, BY_SOIL, BY_PEOPLE, BY_ANIMALS, BY_MACHINES,
    ];
}

/// The next line the air will pass if nobody mends what has failed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirNext {
    /// Its words' key.
    pub line: &'static str,
    pub days: f32,
}

/// One row of who takes carbon dioxide in, or gives it back: the ring's kilograms a day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirFlow {
    /// Its words' key.
    pub key: &'static str,
    pub kg_day: f32,
}

/// What a hole has done to a ring.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HoleFigures {
    /// The parts with an open hole, by their ids ("hall-1-18"), each once.
    pub parts: Vec<String>,
    pub pressure_kpa: f32,
    /// Tonnes going out each hour of the clock.
    pub lost_t_h: f32,
    pub spare_t: f32,
}

/// What the Colony page's card shows of one ring's air. Words are keys (`words`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShipAirStatus {
    /// Which ring, counted from 1 at the bow.
    pub ring: usize,
    pub state: &'static str,
    pub reason: &'static str,
    /// Only while something is failing.
    pub next: Option<AirNext>,
    pub co2_ppm: f32,
    /// The last whole day's lowest and highest.
    pub co2_low_ppm: f32,
    pub co2_high_ppm: f32,
    pub o2_pct: f32,
    /// Relative humidity, 0 to 1.
    pub humidity: f32,
    pub methane_ppm: f32,
    /// Only while a hole is open, or what one let out is not made up.
    pub hole: Option<HoleFigures>,
    /// The last whole day's, none of them 0.
    pub takes_in: Vec<AirFlow>,
    pub gives_back: Vec<AirFlow>,
}

impl ShipAirModel {
    /// The lines `air` is past, the worst first: (the line, the reason it gives, whether
    /// people are being harmed).
    fn lines_passed(&self, air: &RingAir) -> Vec<(&'static str, &'static str, bool)> {
        let l = &self.data.lines;
        let (co2, rh, b) = (self.co2_ppm(air), self.humidity(air), self.breathed(air));
        let o2_low = f64::from(b.o2_pct) < l.act_o2_pct || f64::from(lung_o2_kpa(b.o2_pct, b.pressure_kpa)) < l.act_o2_kpa;
        [
            (co2 >= l.act_co2_ppm, words::LINE_CO2_ACT, words::CO2_HARM, true),
            (o2_low, words::LINE_O2_ACT, words::O2_LOW, true),
            (rh >= l.act_humidity, words::LINE_FOG, words::FOG, true),
            (air.missing_kpa > 0.0, words::LINE_THIN, words::THIN, false),
            (co2 >= l.watch_co2_ppm, words::LINE_CO2_WATCH, words::CO2_HIGH, false),
            (rh >= l.watch_humidity, words::LINE_DAMP, words::DAMP, false),
        ]
        .into_iter()
        .filter(|p| p.0)
        .map(|(_, line, reason, harm)| (line, reason, harm))
        .collect()
    }

    /// The next line `air`, standing at day `at`, passes with its failures left as they
    /// are: the same balance run ahead.
    fn next_line(&self, air: &RingAir, at: f64) -> Option<AirNext> {
        let already: Vec<_> = self.lines_passed(air).iter().map(|p| p.0).collect();
        let mut ahead = air.clone();
        for i in 0..(LOOK_AHEAD_D * SLICES_A_DAY) as u32 {
            let from = at + f64::from(i) / SLICES_A_DAY;
            self.step(&mut ahead, from, at + f64::from(i + 1) / SLICES_A_DAY);
            if let Some(p) = self.lines_passed(&ahead).into_iter().find(|p| !already.contains(&p.0)) {
                return Some(AirNext { line: p.0, days: (f64::from(i + 1) / SLICES_A_DAY) as f32 });
            }
        }
        None
    }

    fn hole_figures(&self, air: &RingAir) -> Option<HoleFigures> {
        let (full, m2) = (f64::from(SEA_LEVEL_KPA), air.working.hole_m2);
        if m2 <= 0.0 && air.missing_kpa <= 0.0 && air.spare_used_kpa <= 0.0 {
            return None;
        }
        let kpa = self.pressure_kpa(air);
        Some(HoleFigures {
            parts: Vec::new(),
            pressure_kpa: kpa as f32,
            lost_t_h: (sealing::out_m3_s_m2() * m2 * 3600.0 / self.size.volume_m3 * self.full_t() * kpa / full) as f32,
            spare_t: ((self.data.spare_air.share_of_ring - air.spare_used_kpa / full).max(0.0) * self.full_t()) as f32,
        })
    }

    /// What the page shows of ring `ring` (counted from 0), whose air is `air` at day `at`.
    pub fn status(&self, ring: usize, air: &RingAir, at: f64) -> ShipAirStatus {
        let passed = self.lines_passed(air);
        let failed = air.working.failed();
        let state = match (passed.iter().any(|p| p.2), passed.is_empty() && failed.is_none()) {
            (true, _) => words::ACT,
            (false, true) => words::GOOD,
            (false, false) => words::WATCH,
        };
        let day = &air.yesterday;
        let (mut takes_in, mut gives_back) = (Vec::new(), Vec::new());
        for (key, given) in [
            (words::BY_PLANTS, day.burned - day.caught),
            (words::BY_SOIL, day.rotted),
            (words::BY_PEOPLE, day.people),
            (words::BY_ANIMALS, day.animals),
            (words::BY_MACHINES, day.given_back - day.scrubbed),
        ] {
            let kg_day = self.kg(given.abs()) as f32;
            if kg_day > 0.0 {
                let side = if given < 0.0 { &mut takes_in } else { &mut gives_back };
                side.push(AirFlow { key, kg_day });
            }
        }
        ShipAirStatus {
            ring: ring + 1,
            state,
            reason: failed.or(passed.first().map(|p| p.1)).unwrap_or(words::STEADY),
            next: failed.and_then(|_| self.next_line(air, at)),
            co2_ppm: self.breathed(air).co2_ppm,
            co2_low_ppm: day.co2_low_ppm as f32,
            co2_high_ppm: day.co2_high_ppm as f32,
            o2_pct: self.breathed(air).o2_pct,
            humidity: self.humidity(air) as f32,
            methane_ppm: (self.methane_ppm(air) * self.of_what_is_left(air)) as f32,
            hole: self.hole_figures(air),
            takes_in,
            gives_back,
        }
    }
}

// -- In the game ---------------------------------------------------------------------

/// Hold an air not yet started (at startup). Its model comes with the registries
/// (`MODEL_KEY`), so that it reloads with them and the air itself does not.
pub fn register(data_store: &mut DataStore) {
    data_store.insert(STATE_KEY, Mutex::new(ShipAir::default()));
    data_store.insert(STATUS_KEY, Mutex::new(None::<ShipAirStatus>));
}

/// The air as it stands, for the save. Air something has failed in is the shared world's, whose
/// server keeps what failed: the game's own starts settled again.
pub fn for_save(data: &DataStore) -> ShipAir {
    data.get::<Mutex<ShipAir>>(STATE_KEY)
        .and_then(|m| m.lock().ok().map(|a| a.clone()))
        .filter(|a| a.events.is_empty() && a.holes.is_empty())
        .unwrap_or_default()
}

/// Take `events` as what has failed in the ship's air (`ShipAir::set_events`).
pub fn set_events(data: &DataStore, events: Vec<AirEvent>) {
    if let Some(Ok(mut a)) = data.get::<Mutex<ShipAir>>(STATE_KEY).map(|m| m.lock()) {
        a.set_events(events);
    }
}

/// Put a saved air back. An empty one (a new game) starts settled at the next step.
pub fn restore(data: &DataStore, saved: &ShipAir) {
    if let Some(Ok(mut a)) = data.get::<Mutex<ShipAir>>(STATE_KEY).map(|m| m.lock()) {
        *a = saved.clone();
    }
}

/// The day of the game's clock, its hour with it; None with no clock.
pub fn today(data: &DataStore) -> Option<f64> {
    data.get::<Mutex<crate::time::GameTime>>("game_time").and_then(|m| m.lock().ok().map(|g| g.elapsed_seconds / g.seconds_per_day().max(1.0)))
}

/// Steps the ship's air on the game clock, and says how the home's ring stands each time it moves.
#[derive(Default)]
pub struct ShipAirSystem;

impl System for ShipAirSystem {
    fn name(&self) -> &str {
        "ShipAirSystem"
    }

    fn tick(&mut self, _world: &mut hecs::World, _dt: f32, data: &DataStore) {
        let Some(model) = data.get::<ShipAirModel>(MODEL_KEY) else { return };
        let Some(now) = today(data) else { return };
        if let Some(Ok(mut ship)) = data.get::<Mutex<ShipAir>>(STATE_KEY).map(|m| m.lock()) {
            if let Some(holes) = sealing::ship_holes_unless(data, &ship.holes) {
                ship.set_holes(holes);
            }
            if model.advance(&mut ship, now) {
                if let Some(Ok(mut s)) = data.get::<Mutex<Option<ShipAirStatus>>>(STATUS_KEY).map(|m| m.lock()) {
                    *s = ship.rings.get(HOME_RING).map(|air| model.status(HOME_RING, air, ship.at_day));
                    if let Some(h) = s.as_mut().and_then(|s| s.hole.as_mut()) {
                        h.parts = model.holed_parts(&ship.holes, HOME_RING);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "ship_air_tests.rs"]
mod tests;
