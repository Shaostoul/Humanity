//! Crops picked over a season, not harvested once (2026-09-26, gardening
//! depth). The crops, every number and its source live in
//! data/garden/harvest_windows.ron; this file is the model.
//!
//! plants.csv `growth_days` is the days to a crop's FIRST ripe harvest and
//! its yield is the whole season's, per plant (data/garden/yields.ron). Until
//! this rung every crop was harvested once at growth_days and the unit
//! emptied, so a tomato, a pepper or a cut herb delivered its whole season at
//! its first ripe fruit, and a unit replanted back to back yielded a season
//! every growth_days (a tower basil about twelve a year).
//!
//! THE LOOP:
//!
//! 1. A crop the data lists as `Picked` gets a `CropPicking` the first time
//!    it is seen ripe (`Picking::step`), and from then its garden clock counts
//!    `days_ripe`. Its season is split into `Plan::picks` equal shares; share
//!    `k` comes ripe `k x every_days` after the plant ripened, so the first is
//!    ready the day it ripens.
//! 2. Harvest on a ripe picked plant takes the shares that are ready
//!    (`take`); pressing it again before the next comes ripe gives nothing.
//!    Each share is `1 / picks` of the plant's season yield, rolled ONCE for
//!    the plant (`CropPicking::roll`) and scaled by season health and fruit set
//!    exactly as a once harvest is. What a pick picks goes into the player's
//!    harvest basket (basket.rs, 2026-11-21), which hands over the whole items
//!    and keeps the fraction toward the next, so a plant picked every time
//!    gives its season yield and never more.
//! 3. The plant is spent after its last share (`spent`), and leaves its unit
//!    empty the way a once harvest does (farming/mod.rs `vacate_unit`). The
//!    player can also clear a plant early (the crop card's Clear button, the
//!    "clear_crop_request" channel).
//! 4. A crop harvested `Once` behaves as before: one roll, one harvest, the
//!    unit emptied.
//!
//! THREE LEVELS (the house rule for a deep system; Settings > Gameplay, data/gameplay/levels.json,
//! 2026-11-12): "garden_picking_mode", a [`Mode`]. Off: picking over a season is off, so every
//! crop is harvested once when ripe, its whole season in one harvest, and its unit is free at
//! once (a plant already part picked gives what it has left and is done). Forgiving (the default
//! and the absent case): ripe produce waits on the plant, a harvest takes every share that has
//! come ripe since the last one, and the plant is spent only when its last share has been
//! picked. Realistic: a share is at its best for one interval and passes over if it is not
//! picked before the next comes ripe, and the plant is spent when its window ends. The sources
//! for why are in harvest_windows.ron.
//!
//! SEED. A survival harvest returns seed in proportion to what it harvested:
//! `SEEDS_PER_FULL_HARVEST` for a full season (every share, full health, full
//! fruit set), less for a smaller one, none from a crop that set no fruit
//! (`seed_count`). Until this rung every harvest returned 2 seeds whatever it
//! gave, so a zucchini nothing pollinated still gave seed. A fungus returns
//! none at all (`harvest_returns_seed`): its spawn comes from the ship's stores.
//!
//! The window runs on the farming tick's garden days (the time speed
//! applies, light does not: a plant bears through the night) and not
//! during the offline catch-up (save_load.rs), so produce the player could not
//! have picked while away does not pass over.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use rand::RngExt;
use serde::Deserialize;

use humanity_core::ecs::components::{CropInstance, CropPicking, STAGE_DEAD};
use humanity_core::hot_reload::data_store::DataStore;
use crate::words;

/// The shipped copy, so a bare exe with no data folder still has it.
pub const HARVEST_WINDOWS_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/garden/harvest_windows.ron"));

/// DataStore key of the loaded data (registered by the main loop).
pub const DATA_KEY: &str = "garden_harvest_windows";
/// DataStore key of the level, a `Mutex<Mode>`. Absent = Forgiving.
pub const MODE_KEY: &str = "garden_picking_mode";

/// Settings > Gameplay > Picking's level (data/gameplay/levels.json).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Every crop is harvested once when ripe, its whole season at once.
    Off,
    /// Picked over its season; ripe produce waits on the plant.
    #[default]
    Forgiving,
    /// Picked over its season; a pick not taken before the next comes ripe is lost.
    Realistic,
}

impl Mode {
    /// The mode a level of data/gameplay/levels.json names, None for one this system does not know.
    pub fn from_level(level: &str) -> Option<Self> {
        match level {
            "off" => Some(Mode::Off),
            "forgiving" => Some(Mode::Forgiving),
            "realistic" => Some(Mode::Realistic),
            _ => None,
        }
    }
}
/// DataStore key of the crop card's Clear button, a `Mutex<Option<u64>>`
/// holding a crop entity's bits.
pub const CLEAR_KEY: &str = "clear_crop_request";

/// Seed items a whole season's harvest returns in survival (the saved-seed
/// loop, "plant one, get two back"). A GAME RULE, not a seed yield: one seed
/// item sows a whole unit, and a real tomato's fruit holds hundreds of seeds.
/// What is cited is the proportion: seed forms only in flowers that were
/// pollinated and fruit that set (data/garden/pollination.ron, "A crop whose
/// harvest is a fruit or a seed only makes it from a pollinated flower"), so a
/// harvest returns seed in step with what it harvested.
pub const SEEDS_PER_FULL_HARVEST: f64 = 2.0;

/// A whisker of garden days, so a pick due at exactly `k x every_days` is not
/// missed by the float sum of many ticks.
const DUE_EPS: f64 = 1e-6;

// -- Data: data/garden/harvest_windows.ron -------------------------------------------

/// How a crop is harvested (harvest_windows.ron `harvest`).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Harvest {
    /// Harvested whole when ripe; the unit is then empty.
    Once,
    /// Once ripe, picked every `every_days` for `window_days` garden days.
    Picked { window_days: f64, every_days: f64 },
}

/// One crop's row.
#[derive(Debug, Clone, Deserialize)]
pub struct CropHarvest {
    pub plant: String,
    pub harvest: Harvest,
}

/// What data/garden/harvest_windows.ron holds. Its comments carry every source.
#[derive(Debug, Clone, Deserialize)]
pub struct HarvestWindows {
    pub crops: Vec<CropHarvest>,
    /// `crops` by plant id, built by `parse`.
    #[serde(skip)]
    index: HashMap<String, Harvest>,
}

/// A picked crop's season: how many picks, and how far apart (garden days).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    pub picks: u32,
    pub every_days: f64,
}

impl Plan {
    /// The window the picks span, garden days.
    pub fn window_days(&self) -> f64 {
        f64::from(self.picks) * self.every_days
    }
}

impl HarvestWindows {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut d: HarvestWindows = ron::from_str(text).map_err(|e| e.to_string())?;
        for c in &d.crops {
            if let Harvest::Picked { window_days, every_days } = c.harvest {
                if !(every_days.is_finite() && every_days > 0.0 && window_days.is_finite() && window_days >= every_days) {
                    return Err(format!("{}: a picked crop needs 0 < every_days <= window_days", c.plant));
                }
            }
            if d.index.insert(c.plant.clone(), c.harvest).is_some() {
                return Err(format!("{} is listed twice", c.plant));
            }
        }
        Ok(d)
    }

    /// The data folder's copy first (so it can be modded), the shipped copy
    /// if that is missing or does not parse. The shipped copy always parses:
    /// a test pins it.
    pub fn load() -> Self {
        let path = humanity_core::storage::data_dir().join("garden").join("harvest_windows.ron");
        if let Ok(text) = std::fs::read_to_string(&path) {
            match Self::parse(&text) {
                Ok(d) => return d,
                Err(e) => {
                    humanity_core::embedded_data::note_unreadable("garden/harvest_windows.ron", format_args!("{} does not parse ({e})", path.display()));
                    return Self::parse(HARVEST_WINDOWS_RON).expect("the shipped data/garden/harvest_windows.ron parses");
                }
            }
        }
        Self::shipped().clone()
    }

    /// The shipped copy, parsed once: `load`'s fallback, and the DataStore
    /// readers' when nothing registered the data (tests).
    pub fn shipped() -> &'static Self {
        static SHIPPED: OnceLock<HarvestWindows> = OnceLock::new();
        SHIPPED.get_or_init(|| {
            // Whoever asks gets the copy compiled into the exe: say so, once
            // (BUG-133; a rig refuses a run that served a built-in copy).
            humanity_core::embedded_data::note_builtin_copy(
                "garden/harvest_windows.ron",
                "HarvestWindows::shipped served the built-in table",
            );
            Self::parse(HARVEST_WINDOWS_RON).expect("the shipped data/garden/harvest_windows.ron parses")
        })
    }

    /// `load` (the data folder's copy first), done once, for the pure models
    /// with no DataStore, such as self_sufficiency's food supply. 2026-10-03:
    /// that model read `shipped` and so ignored an edited file until a
    /// rebuild, which the source stamp (BUG-133) could not see.
    pub fn current() -> &'static Self {
        static CURRENT: OnceLock<HarvestWindows> = OnceLock::new();
        CURRENT.get_or_init(Self::load)
    }

    /// How this plant is harvested; a plant not listed is harvested once.
    pub fn harvest(&self, plant: &str) -> Harvest {
        self.index.get(plant).copied().unwrap_or(Harvest::Once)
    }

    /// A picked plant's season plan at the level `mode`: None for one harvested once, and for
    /// every plant with picking Off.
    pub fn plan_at(&self, plant: &str, mode: Mode) -> Option<Plan> {
        if mode == Mode::Off {
            return None;
        }
        self.plan(plant)
    }

    /// A picked plant's season plan; None for one harvested once.
    pub fn plan(&self, plant: &str) -> Option<Plan> {
        match self.harvest(plant) {
            Harvest::Once => None,
            Harvest::Picked { window_days, every_days } => {
                Some(Plan { picks: ((window_days / every_days).round() as u32).max(1), every_days })
            }
        }
    }

    /// Garden days one season of this plant holds its unit: its growth days,
    /// plus its picking window if it is picked. A food model that crops a
    /// unit back to back gets one season's harvest per this many days, not
    /// per `growth_days`.
    pub fn season_days(&self, plant: &str, growth_days: f64) -> f64 {
        growth_days.max(0.0) + self.plan(plant).map_or(0.0, |p| p.window_days())
    }
}

// -- The model (pure) ------------------------------------------------------------------

/// The share that is ripe now, 0-based: `floor(days_ripe / every_days)`;
/// `plan.picks` or more means the window is over.
pub fn due(rec: &CropPicking, plan: &Plan) -> u32 {
    let k = (rec.days_ripe.max(0.0) / plan.every_days + DUE_EPS).floor();
    if k >= f64::from(plan.picks) {
        plan.picks
    } else {
        k as u32
    }
}

/// How many shares a harvest would take now (0: nothing is ready). Forgiving:
/// every share from the first not yet taken to the one ripe now. Realistic:
/// only the one ripe now, if it has not been taken.
pub fn ready(rec: &CropPicking, plan: &Plan, realistic: bool) -> u32 {
    let d = due(rec, plan);
    if realistic {
        u32::from(d < plan.picks && rec.next_pick <= d)
    } else {
        let last = d.min(plan.picks.saturating_sub(1));
        if rec.next_pick <= last {
            last - rec.next_pick + 1
        } else {
            0
        }
    }
}

/// Take what is ready: returns the shares taken and moves the plant on.
pub fn take(rec: &mut CropPicking, plan: &Plan, realistic: bool) -> u32 {
    let n = ready(rec, plan, realistic);
    if n > 0 {
        rec.next_pick = due(rec, plan).min(plan.picks.saturating_sub(1)) + 1;
        rec.taken += n;
    }
    n
}

/// The first share not taken and not passed over: in Realistic mode the
/// shares before the ripe one that were never picked have passed.
fn frontier(rec: &CropPicking, plan: &Plan, realistic: bool) -> u32 {
    if realistic {
        rec.next_pick.max(due(rec, plan))
    } else {
        rec.next_pick
    }
    .min(plan.picks)
}

/// Shares still to come or ready, of `plan.picks`.
pub fn left(rec: &CropPicking, plan: &Plan, realistic: bool) -> u32 {
    plan.picks - frontier(rec, plan, realistic)
}

/// Shares that passed over unpicked (Realistic only; Forgiving loses none).
pub fn passed_over(rec: &CropPicking, plan: &Plan, realistic: bool) -> u32 {
    frontier(rec, plan, realistic).saturating_sub(rec.taken)
}

/// Is the plant done bearing? Every share taken or passed over; in Realistic
/// mode also when its window is over.
pub fn spent(rec: &CropPicking, plan: &Plan, realistic: bool) -> bool {
    rec.next_pick >= plan.picks || (realistic && due(rec, plan) >= plan.picks)
}

/// Garden days until the next share comes ripe (0 when one is ready).
pub fn next_in(rec: &CropPicking, plan: &Plan, realistic: bool) -> f64 {
    if ready(rec, plan, realistic) > 0 {
        return 0.0;
    }
    let next = rec.next_pick.max(due(rec, plan) + 1);
    (f64::from(next) * plan.every_days - rec.days_ripe).max(0.0)
}

/// A plant's season, in (fractional) items: its roll in the plants.csv
/// yield range, scaled by season health x fruit set. Per plant; the caller
/// passes the range already times the plants in the unit.
///
/// THE YIELD MODEL (2026-09-26, moved here from `farming::harvest_quantity`
/// when the harvest basket took over its rounding, 2026-11-21). `roll` is a
/// uniform draw in [0, 1): the continuous yield is rolled in [ymin, ymax] and
/// then SCALED BY SEASON HEALTH: a crop kept well all season gets the full
/// range, one that spent the season at half health gets half, one that barely
/// survived gets next to nothing. The linear shape is the standard crop-water
/// production function (FAO Irrigation and Drainage Paper 33, Doorenbos and
/// Kassam 1979: relative yield loss is proportional to the relative water
/// deficit over the season, 1 - Ya/Ym = Ky (1 - ETa/ETm)). Season health
/// stands in for the deficit, since stress (thirst above all, and RF and hard
/// acceleration) is what drives crop health down here. Ky is taken as 1
/// because plants.csv carries no per-crop response factor yet; FAO's Ky runs
/// above and below 1 by crop and by growth stage, so a per-crop column is the
/// natural next rung, not a number invented here.
///
/// The result is NOT rounded: it goes into the player's harvest basket
/// (basket.rs), which hands over the whole items and keeps the fraction, so a
/// fractional crop (saffron, a radish cup) is never rounded up to a full unit
/// nor floored to permanent zero. (Until 2026-11-21 it was rounded
/// probabilistically, which kept the average right but gave a radish grower a
/// bunch in about one harvest in sixty and nothing in the rest.)
pub fn season_items(ymin: f32, ymax: f32, roll: f32, scale: f32) -> f64 {
    let (lo, hi) = (f64::from(ymin), f64::from(ymax));
    (lo + f64::from(roll) * (hi - lo)) * f64::from(scale.clamp(0.0, 1.0))
}

/// What one take picks, in (fractional) items: `shares` of `picks` of the
/// plant's season. Nothing is rounded here: the take goes into the player's
/// harvest basket (basket.rs, 2026-11-21), which hands over the whole items
/// and keeps the fraction toward the next, so small picks (a strawberry
/// plant's daily berries are 0.01 of an item) add up instead of rounding to
/// nothing. Until 2026-11-21 each plant carried its own fraction from pick to
/// pick and its last pick rounded it probabilistically; the basket carries it
/// across plants and harvests alike.
pub fn pick_share(season: f64, shares: u32, picks: u32) -> f64 {
    if picks == 0 {
        return 0.0;
    }
    season.max(0.0) * f64::from(shares) / f64::from(picks)
}

/// Whether a harvest of this plant hands back its planting stock
/// (`seed_<plant>_0`) at all (2026-09-27). A fungus does not: what a grower
/// plants is spawn, and "The spawn production process begins by sterilizing
/// a mixture of grain plus water and chalk. Once the mixture is sterilized,
/// mycelium is added" from "a stored culture" (Penn State Extension,
/// "Mushrooms Production and Harvesting", undated page, read 2026-09-27),
/// never the mushrooms picked, and the game has no sterilizer or culture to
/// make it with, so spawn comes from the ship's stores (data/ship/stores.ron). plants.csv marks
/// the fungi with `needs_light` false ("false for the fungi"), the flag
/// humidity.rs reads for them too. An unknown plant keeps the seed rule.
pub fn harvest_returns_seed(def: Option<&super::PlantDef>) -> bool {
    def.map_or(true, |d| d.needs_light)
}

/// Seed items a survival harvest returns: `SEEDS_PER_FULL_HARVEST` times the
/// share of a full season this take harvested (`harvested` of `full`, both in
/// items, the fractional amounts before rounding), rounded probabilistically.
/// A pick of one share in 36 returns a seed now and then; a crop that set no
/// fruit returns none.
pub fn seed_count(harvested: f64, full: f64, round: f64) -> u32 {
    if !(full > 0.0) {
        return 0;
    }
    let s = (SEEDS_PER_FULL_HARVEST * harvested / full).max(0.0);
    s.floor() as u32 + u32::from(round < s.fract())
}

// -- The farming tick's part -------------------------------------------------------------

/// What one press of Harvest took from a ripe crop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Taken {
    /// Items of its harvest item it picked, FRACTIONAL (a radish cup picks
    /// about 0.018 of a Radish): the caller puts them in the player's harvest
    /// basket (basket.rs), which hands over the whole items.
    pub got: f64,
    /// Seed items to return in survival.
    pub seeds: u32,
    /// The plant is done: harvested once, or its last share picked. The
    /// caller empties the unit.
    pub ends_plant: bool,
    /// The first take from this plant (a crop harvested once is always its
    /// first): the harvest's stressed-crop notice counts a plant once.
    pub first: bool,
    /// It is a picked crop (for the "finished bearing" notice).
    pub picked: bool,
}

/// Why a crop leaves its unit without a harvest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaving {
    /// Realistic mode: its window ended.
    Spent,
    /// The player cleared it.
    Cleared,
}

/// The level. Absent = Forgiving.
pub fn mode(data: &DataStore) -> Mode {
    data.get::<std::sync::Mutex<Mode>>(MODE_KEY).and_then(|m| m.lock().ok().map(|v| *v)).unwrap_or_default()
}

/// Is the level Realistic?
pub fn realistic(data: &DataStore) -> bool {
    mode(data) == Mode::Realistic
}

/// Register the data and the two channels (the main loop, at boot).
pub fn register(data_store: &mut DataStore) {
    data_store.insert(DATA_KEY, HarvestWindows::load());
    data_store.insert(MODE_KEY, std::sync::Mutex::new(Mode::default()));
    data_store.insert(CLEAR_KEY, std::sync::Mutex::new(Option::<u64>::None));
}

/// The Garden panel's side, for the main loop each frame: the Settings level
/// and the crop the player chose to clear.
pub fn publish(data: &DataStore, mode: Mode, clear: Option<u64>) {
    if let Some(Ok(mut v)) = data.get::<std::sync::Mutex<Mode>>(MODE_KEY).map(|m| m.lock()) {
        *v = mode;
    }
    if let (Some(bits), Some(m)) = (clear, data.get::<std::sync::Mutex<Option<u64>>>(CLEAR_KEY)) {
        if let Ok(mut v) = m.lock() {
            *v = Some(bits);
        }
    }
}

/// Is this crop at its plant's last (ripe) stage?
fn ripe(crop: &CropInstance, plants: Option<&super::PlantRegistry>) -> bool {
    crop.growth_stage != STAGE_DEAD
        && plants.and_then(|r| r.get(&crop.crop_def_id)).map_or(false, |d| crop.growth_stage == d.last_stage())
}

/// FarmingSystem's picking state: the data (read on the first tick; a
/// "garden_harvest_windows" entry in the DataStore wins over it) and the
/// grow areas told that produce passed over, and the harvests' draws.
#[derive(Debug)]
pub struct Picking {
    data: Option<HarvestWindows>,
    told_over: HashSet<String>,
    /// How much a harvest gives and its seeds, drawn from the run's seed when it set one (BUG-333,
    /// `sim_seed::Stream`): a 30-day routine soak harvests.
    draws: crate::sim_seed::Stream,
}

impl Default for Picking {
    fn default() -> Self {
        Picking { data: None, told_over: HashSet::new(), draws: crate::sim_seed::Stream::new(crate::sim_seed::HARVEST) }
    }
}

impl Picking {
    pub fn new() -> Self {
        Self::default()
    }

    /// Read the data file on first use, unless the DataStore has it.
    fn ensure_loaded(&mut self, data: &DataStore) {
        if data.get::<HarvestWindows>(DATA_KEY).is_none() && self.data.is_none() {
            self.data = Some(HarvestWindows::load());
        }
    }

    /// The DataStore's data, else this system's own copy (after `ensure_loaded`).
    fn windows<'a>(own: &'a Option<HarvestWindows>, data: &'a DataStore) -> &'a HarvestWindows {
        data.get::<HarvestWindows>(DATA_KEY).or(own.as_ref()).unwrap_or_else(|| HarvestWindows::shipped())
    }

    /// The Clear request, a command: the farming tick's commands run takes it
    /// (2026-10-31, farm-clock.md rung 2) and empties the crop's unit
    /// (farming/mod.rs `vacate_unit`).
    pub fn take_clear(&mut self, world: &hecs::World, data: &DataStore) -> Vec<(hecs::Entity, Leaving)> {
        data.get::<std::sync::Mutex<Option<u64>>>(CLEAR_KEY)
            .and_then(|m| m.lock().ok().and_then(|mut s| s.take()))
            .and_then(hecs::Entity::from_bits)
            .filter(|e| world.get::<&CropInstance>(*e).is_ok())
            .map(|e| vec![(e, Leaving::Cleared)])
            .unwrap_or_default()
    }

    /// One farming step of `days` garden days for the areas `scope` advances
    /// (every area, until 2026-10-31): every ripe picked plant's clock there
    /// (a first-seen one gets its record), then, in Realistic mode, the one
    /// notice per area whose produce passed over. Returns the crops that
    /// leave their unit now; the caller empties each unit (farming/mod.rs
    /// `vacate_unit`).
    pub fn step(&mut self, world: &mut hecs::World, data: &DataStore, days: f64, scope: &super::clock::Scope) -> Vec<(hecs::Entity, Leaving)> {
        let mut out = Vec::new();
        let mode = mode(data);
        let realistic = mode == Mode::Realistic;
        if !realistic {
            self.told_over.clear();
        }
        let plants = data.get::<super::PlantRegistry>("plant_registry");
        self.ensure_loaded(data);
        let windows = Self::windows(&self.data, data);
        let mut fresh: Vec<hecs::Entity> = Vec::new();
        let mut over_areas: Vec<String> = Vec::new();
        for (e, (crop, rec, mark)) in world.query_mut::<(hecs::Entity, (&CropInstance, Option<&mut CropPicking>, Option<&super::clock::FarmArea>))>() {
            if !scope.crop(mark) {
                continue;
            }
            // Off: no plant bears over a season, so none keeps a clock (`plan_at`).
            let Some(plan) = windows.plan_at(&crop.crop_def_id, mode) else { continue };
            if !ripe(crop, plants) {
                continue;
            }
            let Some(rec) = rec else {
                fresh.push(e);
                continue;
            };
            let before = passed_over(rec, &plan, realistic);
            if days > 0.0 {
                rec.days_ripe += days;
            }
            if realistic && passed_over(rec, &plan, realistic) > before {
                over_areas.push(crop.tower_id.clone().unwrap_or_default());
            }
            if realistic && spent(rec, &plan, realistic) {
                out.push((e, Leaving::Spent));
            }
        }
        for e in fresh {
            let _ = world.insert_one(e, CropPicking::default());
        }
        over_areas.sort();
        over_areas.dedup();
        let new: Vec<String> = over_areas.into_iter().filter(|a| self.told_over.insert(a.clone())).collect();
        if !new.is_empty() {
            super::push_notice(data, over_notice(&new));
        }
        out
    }

    /// One press of Harvest on a ripe crop whose plant yields `per_plant`
    /// items (plants.csv yield_min, yield_max) in a unit of `plants` plants, at
    /// `scale` = season health x fruit set. None when a picked plant has
    /// nothing ready (the press gives nothing). A crop harvested once gives
    /// its season (`season_items`) and ends. What it gives is fractional
    /// (`Taken::got`); the caller's harvest basket makes whole items of it.
    #[allow(clippy::too_many_arguments)]
    pub fn harvest(
        &mut self,
        world: &mut hecs::World,
        data: &DataStore,
        entity: hecs::Entity,
        plant_id: &str,
        per_plant: (f32, f32),
        plants: u32,
        scale: f32,
    ) -> Option<Taken> {
        let n = plants.max(1) as f32;
        let (ymin, ymax) = (per_plant.0 * n, per_plant.1 * n);
        let full = (f64::from(ymin) + f64::from(ymax)) / 2.0;
        let mode = mode(data);
        let realistic = mode == Mode::Realistic;
        self.ensure_loaded(data);
        let windows = Self::windows(&self.data, data);
        // Off: harvested once (`plan_at`), unless the plant is already part picked (picking was
        // on when it ripened): then it gives every share it has left, at once, and is done, so
        // switching to Off never hands out a season twice.
        let part_picked = world.get::<&CropPicking>(entity).map_or(false, |r| r.next_pick > 0);
        let plan = match mode {
            Mode::Off if part_picked => windows.plan(plant_id),
            _ => windows.plan_at(plant_id, mode),
        };
        let rng = self.draws.rng(data);
        let Some(plan) = plan else {
            let roll = rng.random::<f32>();
            let got = season_items(ymin, ymax, roll, scale);
            let seeds = seed_count(got, full, rng.random::<f64>());
            return Some(Taken { got, seeds, ends_plant: true, first: true, picked: false });
        };
        let mut rec = world.get::<&CropPicking>(entity).map(|r| (*r).clone()).unwrap_or_default();
        let first = rec.taken == 0;
        let shares = if mode == Mode::Off {
            let left = plan.picks.saturating_sub(rec.next_pick);
            rec.next_pick = plan.picks;
            rec.taken += left;
            left
        } else {
            take(&mut rec, &plan, realistic)
        };
        if shares == 0 {
            return None;
        }
        let roll = *rec.roll.get_or_insert_with(|| rng.random::<f32>());
        let season = season_items(ymin, ymax, roll, scale);
        let ends = spent(&rec, &plan, realistic);
        let got = pick_share(season, shares, plan.picks);
        let seeds = seed_count(got, full, rng.random::<f64>());
        let had = match world.get::<&mut CropPicking>(entity) {
            Ok(mut r) => {
                *r = rec.clone();
                true
            }
            Err(_) => false,
        };
        if !had {
            let _ = world.insert_one(entity, rec);
        }
        Some(Taken { got, seeds, ends_plant: ends, first, picked: true })
    }
}

/// The one line said the first time ripe produce passes over in an area
/// (Realistic mode).
fn over_notice(areas: &[String]) -> String {
    let place = match areas {
        [one] if one.is_empty() => words::t("garden.hand_planted").to_string(),
        [one] => one.replace('_', " "),
        many => words::tn("your_home.crops_areas", many.len() as i64, &[]),
    };
    words::tf("garden.pick.over_notice", &[("place", &place)])
}

/// "2.5 garden days", "1 garden day", "less than a garden day".
fn days_words(days: f64) -> String {
    if days < 0.95 {
        return words::t("garden.days_less").to_string();
    }
    let s = format!("{days:.1}");
    match s.strip_suffix(".0").unwrap_or(&s) {
        "1" => words::t("garden.days_one").to_string(),
        t => words::tf("garden.days_many", &[("n", &t)]),
    }
}

/// The crop card's "Picking" row for a picked crop: before it ripens, how it
/// will be picked; once ripe, what is ready, what is left and when the next
/// share comes, and in Realistic mode what passed over.
pub fn card_row(plan: &Plan, rec: Option<&CropPicking>, ripe: bool, realistic: bool) -> String {
    if !ripe {
        return words::tf("garden.pick.before", &[("picks", &plan.picks), ("days", &days_words(plan.every_days))]);
    }
    let fresh = CropPicking::default();
    let rec = rec.unwrap_or(&fresh);
    let (now, left, total) = (ready(rec, plan, realistic), left(rec, plan, realistic), plan.picks);
    let row = match now {
        0 => words::tf("garden.pick.none_now", &[("left", &left), ("total", &total), ("days", &days_words(next_in(rec, plan, realistic)))]),
        1 => words::tf("garden.pick.one_now", &[("left", &left), ("total", &total)]),
        n => words::tf("garden.pick.many_now", &[("n", &n), ("left", &left), ("total", &total)]),
    };
    let over = passed_over(rec, plan, realistic);
    if over > 0 {
        words::tf("garden.pick.with_over", &[("row", &row), ("n", &over)])
    } else {
        row
    }
}

/// What the Garden panel knows of one crop's picking (`GuiView::row`): its
/// card's "Picking" row, and for a ripe picked plant with nothing to pick
/// yet, when its next pick comes. Carried on `GuiCrop::picking`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickRow {
    /// The crop card's "Picking" row; "" for a crop harvested once.
    pub card: String,
    /// A ripe picked plant between picks: garden days until its next pick
    /// comes ripe. None for anything else (not ripe yet, a pick ready now,
    /// or a crop harvested once).
    pub bearing_next_in: Option<f64>,
}

impl PickRow {
    /// No picking row: a crop harvested once.
    pub fn is_empty(&self) -> bool {
        self.card.is_empty()
    }
}

/// The word a crop's slot tile shows under it, and (`long`) its card's
/// "Stage" row: "dead"; "ready" when there is something to harvest now
/// (`ready`, which for a picked crop means a pick is ready); "bearing" and
/// when the next pick comes for a ripe picked plant between picks (its
/// growth stage is its last, "ripe", but nothing on it can be harvested
/// yet); else its growth stage, in words. The tile's form is two short lines ("bearing"
/// over "next 1.5d"); the card's is a phrase.
pub fn stage_word(dead: bool, ready: bool, stage: &str, row: &PickRow, long: bool) -> String {
    let mut out = String::new();
    // Writing into a String cannot fail.
    let _ = write_stage_word(&mut out, dead, ready, stage, row, long);
    out
}

/// [`stage_word`], written into any `fmt::Write` instead of a new String (2026-10-31). The
/// Avatar page's Garden section hashes every slot tile's word every frame, to know whether a
/// tile changed size while it was off screen (gui/widgets/offscreen.rs), and a String per crop per
/// frame is the cost that exists to avoid. One function, so a tile and its hash never disagree.
pub fn write_stage_word(
    out: &mut impl std::fmt::Write,
    dead: bool,
    ready: bool,
    stage: &str,
    row: &PickRow,
    long: bool,
) -> std::fmt::Result {
    use std::fmt::Write as _;
    if dead {
        out.write_str(words::t("garden.stage.dead"))
    } else if ready {
        out.write_str(words::t("garden.stage.ready"))
    } else if let Some(days) = row.bearing_next_in {
        if long {
            out.write_str(&words::tf("garden.stage.bearing", &[("days", &days_words(days))]))
        } else if days < 0.95 {
            out.write_str(words::t("garden.stage.bearing_soon"))
        } else {
            // The words either side of the number, written straight out: no String (above).
            let said = words::t("garden.stage.bearing_next");
            let (before, after) = said.split_once("{{n}}").unwrap_or((said, ""));
            out.write_str(before)?;
            // "1.5", or "2" for "2.0", printed onto the stack (a huge number falls back to a String).
            let mut num = ShortNumber::default();
            match write!(num, "{days:.1}") {
                Ok(()) => {
                    let s = num.as_str();
                    out.write_str(s.strip_suffix(".0").unwrap_or(s))?;
                }
                Err(_) => {
                    let s = format!("{days:.1}");
                    out.write_str(s.strip_suffix(".0").unwrap_or(&s))?;
                }
            }
            out.write_str(after)
        }
    } else {
        // The stage's words by key (`things.value.growth_stages.<id>`, which the Library's catalog
        // shows too), said mid-line as the words above are; a mod's own stage as its file writes it.
        let mut key = OnStack::<96>::default();
        let words = match write!(key, "things.value.growth_stages.{stage}") {
            Ok(()) => words::known(key.as_str()),
            Err(_) => None,
        };
        let mut said = words.unwrap_or(stage).chars();
        match said.next() {
            Some(first) => {
                for c in first.to_lowercase() {
                    out.write_char(c)?;
                }
                out.write_str(said.as_str())
            }
            None => Ok(()),
        }
    }
}

/// A short number printed onto the stack, for [`write_stage_word`]: up to 32 bytes, else an error.
type ShortNumber = OnStack<32>;

/// A short text written onto the stack: up to `N` bytes, else an error.
struct OnStack<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> Default for OnStack<N> {
    fn default() -> Self {
        Self { buf: [0; N], len: 0 }
    }
}

impl<const N: usize> OnStack<N> {
    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> std::fmt::Write for OnStack<N> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        if end > self.buf.len() {
            return Err(std::fmt::Error);
        }
        self.buf[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// The Garden panel's view, built once a frame by the main loop's crop
/// bridge: each picked crop's card row, and whether a pick is ready (which is
/// what "ready" and the bulk "Harvest N ready" button mean for a picked crop).
#[derive(Debug, Default)]
pub struct GuiView {
    rows: HashMap<hecs::Entity, (PickRow, Option<bool>)>,
}

impl GuiView {
    pub fn new(world: &hecs::World, data: &DataStore) -> Self {
        let all: Vec<hecs::Entity> = world.query::<(hecs::Entity, &CropInstance)>().iter().map(|(e, _)| e).collect();
        Self::for_crops(world, data, &all)
    }

    /// The view for these crops only (2026-10-31, docs/design/sim-frame-cost.md, "The Garden views
    /// by area"): the Garden page's data builds the rows of the grow areas that changed, not every
    /// crop's every time. A row reads only its own crop and its record, so it is the row `new`
    /// gives that crop.
    pub fn for_crops(world: &hecs::World, data: &DataStore, crops: &[hecs::Entity]) -> Self {
        let mut v = Self::default();
        let windows = data.get::<HarvestWindows>(DATA_KEY).unwrap_or_else(|| HarvestWindows::shipped());
        let plants = data.get::<super::PlantRegistry>("plant_registry");
        let mode = mode(data);
        let realistic = mode == Mode::Realistic;
        for &e in crops {
            let mut q = world.query_one::<(&CropInstance, Option<&CropPicking>)>(e);
            let Ok((crop, rec)) = q.get() else { continue };
            // Off: no picking row, a crop harvested once.
            let Some(plan) = windows.plan_at(&crop.crop_def_id, mode) else { continue };
            if crop.growth_stage == STAGE_DEAD {
                continue;
            }
            let is_ripe = ripe(crop, plants);
            let fresh = CropPicking::default();
            let now = is_ripe.then(|| ready(rec.unwrap_or(&fresh), &plan, realistic) > 0);
            // Ripe with nothing to pick yet: bearing, the next pick this far off.
            let bearing_next_in = (now == Some(false)).then(|| next_in(rec.unwrap_or(&fresh), &plan, realistic));
            let row = PickRow { card: card_row(&plan, rec, is_ripe, realistic), bearing_next_in };
            v.rows.insert(e, (row, now));
        }
        v
    }

    /// This crop's picking row (empty for a crop harvested once).
    pub fn row(&self, e: hecs::Entity) -> PickRow {
        self.rows.get(&e).map(|(r, _)| r.clone()).unwrap_or_default()
    }

    /// Is this crop ready to harvest? For a ripe picked crop, whether a pick
    /// is ready now; for any other crop, `mature` as the bridge found it.
    pub fn ready(&self, e: hecs::Entity, mature: bool) -> bool {
        self.rows.get(&e).and_then(|(_, r)| *r).unwrap_or(mature)
    }
}
