//! Farm animals need care (2026-10-12, first-hour audit S6).
//!
//! Until this the homestead's chickens, goats and sheep needed nothing and a hen laid an egg
//! every five minutes. Now every kept animal of a species listed in `data/livestock/care.ron`
//! eats and drinks real amounts a day, on the game clock (1x is real time):
//!
//! - FEED comes out of home storage (the "home_stock" map the automated machines draw on,
//!   `engine::stock_piles`), one whole item at a time into the animal's own trough, in the order
//!   of its `eats` list. Which items are feed, and how much dry matter each holds, is data.
//! - WATER comes out of the home's water tanks (`fluids::draw_from_tanks`), a day's worth into
//!   its drinker at a time, and when the tanks are dry, out of stored tap water (the fluid
//!   table's `tap` list), the way a machine draws tap water.
//! - Each animal counts the hours it has been short of feed and of water. Short, it makes less
//!   (egg, milk, wool), then nothing; in Realistic mode it then falls sick and dies. In
//!   Forgiving mode the count stops where production stops, so neglect only stops what it makes.
//! - Its yield timer runs here, in f64, and is written to the `Harvestable` the E-press collect
//!   reads. The timer used to run in the component's f32, which stops counting a 60 fps frame
//!   once it passes about three days (a sheep's year of wool would never grow).
//!
//! TWO MODES (CLAUDE.md "Dual modes"): Settings > Gameplay > Farm animals, published each frame
//! by `engine::survival_env` under [`MODE_KEY`], read the way `systems::illness` reads its own.
//!
//! WHILE THE PLAYER IS AWAY (docs/design/offline-progression.md): the character feeds the
//! animals. The first tick after a save comes back draws the time away's feed from home
//! storage; water is taken as given (the tanks do not refill offline, so drawing from them
//! would empty the home's water for want of a simulation that was not running). If storage ran
//! short, the animals come back hungry, never past the point where they stop producing:
//! nothing sickens or dies because the player was away.
//!
//! A DEAD HERD ANIMAL STAYS DEAD: its herd slot is kept in the save's lost list, and world entry
//! does not spawn it again (before this, every restart brought every dead animal back).
//!
//! Pure data, math and ECS: compiles in every feature set (the relay build includes `systems/`).

use std::collections::HashMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use humanity_core::ecs::components::{AIBehavior, Creature, Dead, Harvestable, Name};
use humanity_core::hot_reload::data_store::DataStore;
use crate::inventory::ItemRegistry;
use crate::livestock::HerdSlot;
use crate::words;

/// The data file, under data/.
pub const FILE: &str = "livestock/care.ron";
/// DataStore key of the loaded [`CareData`] (engine::registries).
pub const DATA_KEY: &str = "animal_care_data";
/// DataStore key of the Settings mode (a plain [`Mode`]), published each frame by
/// `engine::survival_env` from Settings > Gameplay > Farm animals.
pub const MODE_KEY: &str = "animal_care_mode";
/// DataStore key of the saved care waiting for the herd (`Mutex<Option<Restore>>`).
pub const RESTORE_KEY: &str = "animal_care_restore";
/// DataStore key of the herd animals that died (`Mutex<Vec<LostAnimal>>`), kept in the save.
pub const LOST_KEY: &str = "animal_care_lost";

/// A day, for the data's amounts a day: the body's day, whatever the calendar's hours.
const DAY_S: f64 = crate::time::EARTH_DAY_S;
const HOUR_S: f64 = crate::time::SECONDS_PER_HOUR;

// ── The two modes ────────────────────────────────────────────────────────────────────────────

/// The levels of Settings > Gameplay > Farm animals (data/gameplay/levels.json): the house rule's
/// two modes, and Off (2026-11-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Farm animals' needs turned off: they take no feed or water from the home and always make
    /// their full yield, never hungry, thirsty, sick or dead of neglect.
    Off,
    /// The default: neglect stops what an animal makes, and nothing worse.
    #[default]
    Forgiving,
    /// Neglect makes an animal sick, and then it dies.
    Realistic,
}

impl Mode {
    /// The Settings mode. Absent (headless tests, the relay) is Realistic: what the data
    /// gives, the convention illness and body heat use.
    pub fn from_store(data: &DataStore) -> Self {
        data.get::<Mode>(MODE_KEY).copied().unwrap_or(Mode::Realistic)
    }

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

// ── The data (data/livestock/care.ron) ───────────────────────────────────────────────────────

/// Hours short of feed (or of water) at which each thing happens.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Limits {
    /// It makes less from here on.
    pub slows_h: f64,
    /// It makes nothing from here on. Forgiving mode's count stops here.
    pub stops_h: f64,
    /// Realistic: it falls sick.
    pub sick_h: f64,
    /// Realistic: it dies.
    pub dies_h: f64,
}

impl Limits {
    /// The share of a full yield it makes at `short_h` hours short: all of it up to
    /// `slows_h`, falling in a straight line to none at `stops_h`.
    pub fn production(&self, short_h: f64) -> f64 {
        if short_h <= self.slows_h {
            1.0
        } else if short_h >= self.stops_h || self.stops_h <= self.slows_h {
            0.0
        } else {
            1.0 - (short_h - self.slows_h) / (self.stops_h - self.slows_h)
        }
    }
}

/// One species' needs: a row of the file's `species`.
#[derive(Debug, Clone, Deserialize)]
pub struct SpeciesCare {
    /// The species in the plural, for what the player is told ("chickens", "sheep").
    pub plural: String,
    /// Dry matter it eats a day, kg.
    pub dry_matter_kg_day: f64,
    /// Water it drinks a day, litres.
    pub water_l_day: f64,
    /// The feed items it eats, in the order it is fed them.
    pub eats: Vec<String>,
    pub feed: Limits,
    pub water: Limits,
    /// Hours short made up for every hour it is cared for (Realistic).
    pub recovery: f64,
    /// What it breathes.
    #[serde(default)]
    pub breath: AnimalBreath,
}

/// What one animal of a species breathes a day, as it was measured (care.ron, THEIR BREATH).
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimalBreath {
    pub co2_l_day: f64,
    pub at_kg: f64,
    pub rq: f64,
    pub methane_kg_year: f64,
}

/// Grams in a litre of carbon dioxide and of oxygen at 0 C and one atmosphere: their molar masses
/// over the 22.414 L a mole of gas fills there.
const CO2_G_L: f64 = 44.0095 / 22.414;
const O2_G_L: f64 = 31.9988 / 22.414;

impl AnimalBreath {
    /// A day's breath of an animal weighing `kg`: grams of carbon dioxide out and of oxygen in. No
    /// water: at most what it drinks (`water_l_day`), beside what a garden breathes out in an hour.
    pub fn day(&self, kg: f64) -> crate::life_support::Breath {
        if !(self.at_kg > 0.0 && kg > 0.0 && self.rq > 0.0) {
            return Default::default();
        }
        let litres = self.co2_l_day * crate::det_math::powf(kg / self.at_kg, 0.75);
        crate::life_support::Breath { co2_g_day: litres * CO2_G_L, o2_g_day: litres / self.rq * O2_G_L, water_g_day: 0.0 }
    }

    /// The methane its gut gives off, grams a day.
    pub fn methane_g_day(&self) -> f64 {
        self.methane_kg_year * 1000.0 / 365.0
    }
}

/// What every living animal at the home breathes a day, together: the herd's part in the home's air
/// (`life_support::HomeInputs::animals`). Nothing with no care data or no creatures loaded.
pub fn herd_breath(world: &hecs::World, data: &DataStore) -> crate::life_support::Breath {
    let (Some(cd), Some(creatures)) = (data.get::<CareData>(DATA_KEY), data.get::<crate::livestock::CreatureRegistry>("creature_registry")) else {
        return Default::default();
    };
    let mut all = crate::life_support::Breath::default();
    for (c, dead) in world.query::<(&Creature, Option<&Dead>)>().iter() {
        if dead.is_some() {
            continue;
        }
        if let (Some(sp), Some(def)) = (cd.species.get(&c.def_id), creatures.get(&c.def_id)) {
            all = all.plus(sp.breath.day(f64::from(def.weight_kg)));
        }
    }
    all
}

/// data/livestock/care.ron.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CareData {
    /// Feed item id to the share of its mass that is dry matter.
    pub feeds: HashMap<String, f64>,
    /// Forgiving mode's recovery: hours short made up for every hour cared for.
    pub forgiving_recovery: f64,
    /// Species id (creatures.csv) to its needs.
    pub species: HashMap<String, SpeciesCare>,
}

impl CareData {
    pub fn from_ron(bytes: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        ron::from_str(text).map_err(|e| format!("{FILE}: {e}"))
    }

    /// The file as the game loads it: the data folder's copy, else the built-in one.
    pub fn load(data_dir: &std::path::Path) -> Self {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Self::from_ron).unwrap_or_else(|e| {
            log::warn!("{e}; farm animals need nothing");
            Self::default()
        })
    }

    /// Dry matter in one unit of `item`, kg: its mass times its dry-matter share. None when
    /// it is not feed or its mass is unknown.
    pub fn unit_dry_matter_kg(&self, item: &str, items: Option<&ItemRegistry>) -> Option<f64> {
        let share = self.feeds.get(item).copied().filter(|s| *s > 0.0)?;
        let mass = items?.items.get(item).map(|d| f64::from(d.mass_kg)).filter(|m| *m > 0.0)?;
        Some(mass * share)
    }
}

// ── The animal's state ──────────────────────────────────────────────────────────────────────

/// What a kept animal has been given and how long it has gone short. A component on each
/// animal of a species with a care row; the first livestock tick puts it on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimalCare {
    /// Dry matter in its trough, kg: taken from storage, not eaten yet.
    pub trough_kg: f64,
    /// Water in its drinker, litres.
    pub drinker_l: f64,
    /// Hours short of feed.
    pub hungry_h: f64,
    /// Hours short of water.
    pub thirsty_h: f64,
    /// It wanted to eat and nothing was there (this tick).
    pub no_feed: bool,
    /// It wanted to drink and nothing was there (this tick).
    pub no_water: bool,
    /// Time away still to feed it through, game seconds.
    pub away_s: f64,
    /// Its yield timer in f64 (game seconds of production), mirrored to its `Harvestable`.
    pub product_s: f64,
    /// What this module last wrote to the `Harvestable`; anything else there means a collect
    /// (or a restore) changed it, and the f64 timer takes the new value.
    pub written: Option<f32>,
    /// What the player has been told, so a state is told once (the `TOLD_*` bits).
    pub told: u8,
}

const TOLD_NO_FEED: u8 = 1;
const TOLD_NO_WATER: u8 = 2;
const TOLD_SICK: u8 = 4;

impl AnimalCare {
    /// The share of a full yield it makes now.
    pub fn production(&self, sp: &SpeciesCare, mode: Mode) -> f64 {
        if self.sick(sp, mode) {
            return 0.0;
        }
        sp.feed.production(self.hungry_h).min(sp.water.production(self.thirsty_h))
    }

    /// Sick from going without (Realistic only).
    pub fn sick(&self, sp: &SpeciesCare, mode: Mode) -> bool {
        mode == Mode::Realistic && (self.hungry_h >= sp.feed.sick_h || self.thirsty_h >= sp.water.sick_h)
    }

    fn record(&self, slot: &str) -> CareSave {
        CareSave {
            slot: slot.to_string(),
            trough_kg: self.trough_kg,
            drinker_l: self.drinker_l,
            hungry_h: self.hungry_h,
            thirsty_h: self.thirsty_h,
        }
    }

    fn from_record(r: &CareSave) -> Self {
        Self { trough_kg: r.trough_kg, drinker_l: r.drinker_l, hungry_h: r.hungry_h, thirsty_h: r.thirsty_h, ..Default::default() }
    }
}

/// One herd animal's care in the save (`WorldSave::herd_care`), by its herd slot ("goat#1").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CareSave {
    pub slot: String,
    pub trough_kg: f64,
    pub drinker_l: f64,
    pub hungry_h: f64,
    pub thirsty_h: f64,
}

/// A herd animal that died (`WorldSave::herd_lost`): its slot is not spawned again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LostAnimal {
    pub slot: String,
    /// What it died of, in plain words ("starved"); "killed" for anything else.
    pub cause: String,
}

/// Saved care waiting for the herd to be spawned, with the time away to feed it through.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Restore {
    pub care: Vec<CareSave>,
    pub away_s: f64,
}

// ── Channels ─────────────────────────────────────────────────────────────────────────────────

/// Put this module's channels in the DataStore (`livestock::register`, at boot).
pub fn register(store: &mut DataStore) {
    store.insert(RESTORE_KEY, Mutex::new(Option::<Restore>::None));
    store.insert(LOST_KEY, Mutex::new(Vec::<LostAnimal>::new()));
}

/// The herd animals that have died, for the save.
pub fn lost(data: &DataStore) -> Vec<LostAnimal> {
    data.get::<Mutex<Vec<LostAnimal>>>(LOST_KEY).and_then(|m| m.lock().ok().map(|v| v.clone())).unwrap_or_default()
}

/// Whether the herd slot `slot` died (world entry does not spawn it).
pub fn is_lost(data: &DataStore, slot: &str) -> bool {
    data.get::<Mutex<Vec<LostAnimal>>>(LOST_KEY)
        .and_then(|m| m.lock().ok().map(|v| v.iter().any(|l| l.slot == slot)))
        .unwrap_or(false)
}

/// The saved care still waiting for the herd, if any (a save written before world entry
/// keeps it rather than forgetting).
pub fn pending_care(data: &DataStore) -> Option<Vec<CareSave>> {
    data.get::<Mutex<Option<Restore>>>(RESTORE_KEY).and_then(|m| m.lock().ok().and_then(|r| r.as_ref().map(|r| r.care.clone())))
}

fn set_restore(data: &DataStore, value: Option<Restore>) {
    if let Some(Ok(mut r)) = data.get::<Mutex<Option<Restore>>>(RESTORE_KEY).map(|m| m.lock()) {
        *r = value;
    }
}

fn take_restore(data: &DataStore) -> Option<Restore> {
    data.get::<Mutex<Option<Restore>>>(RESTORE_KEY).and_then(|m| m.lock().ok().and_then(|mut r| r.take()))
}

/// Each living herd animal's care, for the save, by slot.
pub fn herd_care(world: &hecs::World) -> Vec<CareSave> {
    let mut out: Vec<CareSave> = world
        .query::<(&HerdSlot, &AnimalCare, Option<&Dead>)>()
        .iter()
        .filter(|(_, _, dead)| dead.is_none())
        .map(|(slot, care, _)| care.record(&slot.0))
        .collect();
    out.sort_by(|a, b| a.slot.cmp(&b.slot));
    out
}

/// Put a save's care and dead on the herd (save_load's resume, at startup and on character
/// select): at once when the herd is in the world, else held for world entry. `away_s` is the
/// time away the character fed them through. Replaces whatever was waiting and the lost list.
pub fn restore(world: &mut hecs::World, data: &DataStore, care: Vec<CareSave>, dead: Vec<LostAnimal>, away_s: f64) {
    if let Some(Ok(mut l)) = data.get::<Mutex<Vec<LostAnimal>>>(LOST_KEY).map(|m| m.lock()) {
        *l = dead;
    }
    let herd: Vec<(hecs::Entity, String, String)> = world
        .query::<(hecs::Entity, (&HerdSlot, &Creature))>()
        .iter()
        .map(|(e, (s, c))| (e, s.0.clone(), c.def_id.clone()))
        .collect();
    let cared = data.get::<CareData>(DATA_KEY);
    if herd.is_empty() || cared.is_none() {
        set_restore(data, Some(Restore { care, away_s: away_s.max(0.0) }));
        return;
    }
    let cared = cared.expect("checked above");
    for (e, slot, species) in herd {
        if is_lost(data, &slot) {
            let _ = world.despawn(e);
            continue;
        }
        if !cared.species.contains_key(&species) {
            continue;
        }
        let mut c = care.iter().find(|r| r.slot == slot).map(AnimalCare::from_record).unwrap_or_default();
        c.away_s = away_s.max(0.0);
        let _ = world.insert_one(e, c);
    }
    set_restore(data, None);
}

/// World entry is about to despawn the herd and spawn it anew: keep its care for the new one,
/// unless a save's is already waiting (world_load, before the despawn).
pub fn hold_current(world: &hecs::World, data: &DataStore) {
    if pending_care(data).is_some() {
        return;
    }
    let care = herd_care(world);
    if !care.is_empty() {
        set_restore(data, Some(Restore { care, away_s: 0.0 }));
    }
}

/// The share of a full yield each saved animal was making when the game was saved, by slot:
/// the time away moves its yield on by only that share of the time
/// (`livestock::timers_after_away`). 1 for a slot with no saved care or no care data.
pub fn away_shares(data: &DataStore, care: &[CareSave]) -> HashMap<String, f64> {
    let Some(cd) = data.get::<CareData>(DATA_KEY) else { return HashMap::new() };
    care.iter()
        .filter_map(|r| {
            let species = r.slot.split('#').next().unwrap_or_default();
            let sp = cd.species.get(species)?;
            Some((r.slot.clone(), AnimalCare::from_record(r).production(sp, Mode::Realistic)))
        })
        .collect()
}

// ── The tick ─────────────────────────────────────────────────────────────────────────────────

/// What one tick told the player, by line, so three hens make one line.
#[derive(Default)]
struct Said(Vec<String>);

impl Said {
    fn say(&mut self, line: String) {
        if !self.0.contains(&line) {
            self.0.push(line);
        }
    }
}

/// What the time away's feeding took, for the one notice.
#[derive(Default)]
struct AwayFed {
    /// Item id to units taken from storage.
    taken: Vec<(String, u32)>,
    /// Animals that went short because storage ran out.
    short: u32,
    fed: u32,
}

/// Feed, water and age every cared-for animal by `game_dt` game seconds (`LivestockSystem`,
/// before its own regrowth pass, which leaves these animals to this). Nothing happens without
/// the care data.
pub fn tick(world: &mut hecs::World, game_dt: f32, data: &DataStore) {
    let Some(cd) = data.get::<CareData>(DATA_KEY) else { return };
    let mode = Mode::from_store(data);
    let dt = f64::from(game_dt.max(0.0));
    let mut said = Said::default();

    keep_the_dead(world, data);
    attach(world, data, cd);

    let items = data.get::<ItemRegistry>("item_registry");
    let fluids = data.get::<crate::fluids::FluidTable>("fluid_table");
    let stock_slot = data.get::<Mutex<HashMap<String, u32>>>("home_stock");
    let mut stock_guard = stock_slot.and_then(|m| m.lock().ok());
    let mut away = AwayFed::default();

    let animals: Vec<(hecs::Entity, String, String)> = world
        .query::<(hecs::Entity, (&Creature, &AnimalCare, Option<&Name>, Option<&Dead>))>()
        .iter()
        .filter(|(_, (_, _, _, dead))| dead.is_none())
        .map(|(e, (c, _, n, _))| (e, c.def_id.clone(), n.map_or_else(|| c.def_id.clone(), |n| n.0.clone())))
        .collect();
    for (e, species, name) in animals {
        let Some(sp) = cd.species.get(&species) else { continue };
        let Some(mut care) = world.get::<&AnimalCare>(e).ok().map(|c| (*c).clone()) else { continue };

        // The time away: the character fed it from storage (water taken as given).
        if care.away_s > 0.0 {
            let need = sp.dry_matter_kg_day * care.away_s / DAY_S;
            let (ate, taken) = eat(&mut care, sp, cd, stock_guard.as_deref_mut(), items, need);
            for (id, n) in taken {
                match away.taken.iter_mut().find(|(i, _)| *i == id) {
                    Some(t) => t.1 += n,
                    None => away.taken.push((id, n)),
                }
            }
            let short_h = (need - ate).max(0.0) / sp.dry_matter_kg_day.max(1e-9) * 24.0;
            if short_h > 1e-6 {
                // Hungry, but never past where it stops producing: nothing sickens while away.
                care.hungry_h = (care.hungry_h + short_h).min(care.hungry_h.max(sp.feed.stops_h));
                away.short += 1;
            }
            away.fed += 1;
            care.away_s = 0.0;
        }

        // This tick's feed and water. Off (2026-11-11): the animal needs nothing, so nothing is
        // taken from the home and it counts as fed and watered.
        let need_kg = sp.dry_matter_kg_day * dt / DAY_S;
        let need_l = sp.water_l_day * dt / DAY_S;
        let off = mode == Mode::Off;
        let ate = if off { need_kg } else { eat(&mut care, sp, cd, stock_guard.as_deref_mut(), items, need_kg).0 };
        if !off && care.drinker_l < need_l {
            // A day's water at a time: a tick's sip is too small for the tank's f32 litres.
            let want = (sp.water_l_day - care.drinker_l).max(need_l - care.drinker_l);
            care.drinker_l += f64::from(crate::fluids::draw_from_tanks(world, want as f32));
            while care.drinker_l < need_l {
                let Some((id, litres)) = stored_water(fluids, stock_guard.as_deref()) else { break };
                if let Some(n) = stock_guard.as_deref_mut().and_then(|s| s.get_mut(&id)) {
                    *n -= 1;
                }
                care.drinker_l += litres;
            }
        }
        let drank = if off { need_l } else { care.drinker_l.min(need_l) };
        if !off {
            care.drinker_l -= drank;
        }

        if dt > 0.0 {
            let hours = dt / HOUR_S;
            let recovery = match mode {
                Mode::Realistic => sp.recovery,
                Mode::Forgiving | Mode::Off => cd.forgiving_recovery,
            };
            care.hungry_h = shortfall(care.hungry_h, hours, ate / need_kg.max(1e-12), recovery);
            care.thirsty_h = shortfall(care.thirsty_h, hours, drank / need_l.max(1e-12), recovery);
            if mode == Mode::Forgiving {
                care.hungry_h = care.hungry_h.min(sp.feed.stops_h);
                care.thirsty_h = care.thirsty_h.min(sp.water.stops_h);
            }
            if off {
                care.hungry_h = 0.0;
                care.thirsty_h = 0.0;
            }
            care.no_feed = ate + 1e-12 < need_kg;
            care.no_water = drank + 1e-12 < need_l;
        }

        // What it makes, on its own f64 clock.
        let share = care.production(sp, mode);
        if let Ok(mut h) = world.get::<&mut Harvestable>(e) {
            if care.written != Some(h.time_since_harvest) {
                care.product_s = f64::from(h.time_since_harvest);
            }
            let regrow = f64::from(h.regrow_time);
            if care.product_s < regrow {
                care.product_s = (care.product_s + dt * share).min(regrow);
            }
            h.time_since_harvest = if care.product_s >= regrow { h.regrow_time } else { care.product_s as f32 };
            care.written = Some(h.time_since_harvest);
        }

        // Tell the player, once per state.
        let lower = name.to_lowercase();
        tell(&mut care, &mut said, sp, cd, items, mode, &lower);

        // Realistic: going without long enough kills.
        let died = (mode == Mode::Realistic).then(|| {
            if care.hungry_h >= sp.feed.dies_h {
                Some("starved")
            } else if care.thirsty_h >= sp.water.dies_h {
                Some("died of thirst")
            } else {
                None
            }
        });
        if let Ok(mut c) = world.get::<&mut AnimalCare>(e) {
            *c = care;
        }
        if let Some(Some(cause)) = died {
            said.say(match cause {
                "starved" => words::tf("animals.starved", &[("name", &lower)]),
                _ => words::tf("animals.died_of_thirst", &[("name", &lower)]),
            });
            let _ = world.insert_one(e, Dead { cause: cause.to_string(), ..Default::default() });
        }
    }
    drop(stock_guard);

    if (away.fed > 0 && !away.taken.is_empty()) || away.short > 0 {
        said.say(away_line(&away, items));
    }
    keep_the_dead(world, data);
    if said.0.is_empty() {
        return;
    }
    for line in said.0 {
        crate::notices::home(data, line);
    }
}

/// Hours short after `hours` more, of which `fed_share` (0 to 1) it was cared for: it goes
/// short by the rest and makes up `recovery` hours for every hour cared for.
fn shortfall(short_h: f64, hours: f64, fed_share: f64, recovery: f64) -> f64 {
    let fed = fed_share.clamp(0.0, 1.0);
    (short_h + hours * (1.0 - fed) - hours * fed * recovery.max(0.0)).max(0.0)
}

/// Eat `need_kg` of dry matter from the trough, topping it up from storage one whole item at
/// a time, in the order of `eats`. Returns what it ate and what it took from storage.
fn eat(
    care: &mut AnimalCare,
    sp: &SpeciesCare,
    cd: &CareData,
    mut stock: Option<&mut HashMap<String, u32>>,
    items: Option<&ItemRegistry>,
    need_kg: f64,
) -> (f64, Vec<(String, u32)>) {
    let mut taken: Vec<(String, u32)> = Vec::new();
    while care.trough_kg < need_kg {
        let next = stock.as_deref().and_then(|s| {
            sp.eats.iter().find_map(|id| {
                let kg = cd.unit_dry_matter_kg(id, items)?;
                (s.get(id).copied().unwrap_or(0) > 0).then(|| (id.clone(), kg))
            })
        });
        let Some((id, kg)) = next else { break };
        if let Some(n) = stock.as_deref_mut().and_then(|s| s.get_mut(&id)) {
            *n -= 1;
        }
        care.trough_kg += kg;
        match taken.iter_mut().find(|(i, _)| *i == id) {
            Some(t) => t.1 += 1,
            None => taken.push((id, 1)),
        }
    }
    let ate = care.trough_kg.min(need_kg).max(0.0);
    care.trough_kg -= ate;
    (ate, taken)
}

/// The first stored tap water (the fluid table's `tap` list), with its litres a unit.
fn stored_water(fluids: Option<&crate::fluids::FluidTable>, stock: Option<&HashMap<String, u32>>) -> Option<(String, f64)> {
    let (fluids, stock) = (fluids?, stock?);
    let mut taps: Vec<(&String, &f32)> = fluids.tap.iter().filter(|(_, l)| **l > 0.0).collect();
    taps.sort_by(|a, b| a.0.cmp(b.0));
    taps.into_iter().find(|(id, _)| stock.get(*id).copied().unwrap_or(0) > 0).map(|(id, l)| (id.clone(), f64::from(*l)))
}

/// Put `AnimalCare` on every living farm animal of a species with a care row that has none:
/// a herd animal takes its saved care (and the time away) when a save is waiting.
fn attach(world: &mut hecs::World, data: &DataStore, cd: &CareData) {
    let new: Vec<(hecs::Entity, Option<String>)> = world
        .query::<(hecs::Entity, (&Creature, Option<&HerdSlot>, Option<&AIBehavior>, Option<&Dead>, Option<&AnimalCare>))>()
        .iter()
        .filter(|(_, (c, _, ai, dead, care))| {
            care.is_none() && dead.is_none() && ai.is_none() && cd.species.contains_key(&c.def_id)
        })
        .map(|(e, (_, slot, _, _, _))| (e, slot.map(|s| s.0.clone())))
        .collect();
    if new.is_empty() {
        return;
    }
    let restore = if new.iter().any(|(_, s)| s.is_some()) { take_restore(data) } else { None };
    for (e, slot) in new {
        let mut care = AnimalCare::default();
        if let (Some(r), Some(slot)) = (&restore, &slot) {
            if let Some(saved) = r.care.iter().find(|c| c.slot == *slot) {
                care = AnimalCare::from_record(saved);
            }
            care.away_s = r.away_s;
        }
        let _ = world.insert_one(e, care);
    }
}

/// A herd animal that died goes on the lost list (its corpse is despawned after a while, and
/// its slot must not come back at the next world entry), and a living animal in a lost slot
/// (a herd that was in the world when a save said it had died) leaves.
fn keep_the_dead(world: &mut hecs::World, data: &DataStore) {
    let Some(Ok(mut lost)) = data.get::<Mutex<Vec<LostAnimal>>>(LOST_KEY).map(|m| m.lock()) else { return };
    let mut gone = Vec::new();
    for (e, (slot, dead)) in world.query::<(hecs::Entity, (&HerdSlot, Option<&Dead>))>().iter() {
        let known = lost.iter().any(|l| l.slot == slot.0);
        match (dead, known) {
            (Some(d), false) => {
                let cause = if d.cause.is_empty() { "killed".to_string() } else { d.cause.clone() };
                lost.push(LostAnimal { slot: slot.0.clone(), cause });
            }
            (None, true) => gone.push(e),
            _ => {}
        }
    }
    drop(lost);
    for e in gone {
        let _ = world.despawn(e);
    }
}

/// Tell the player what changed for this animal, once per state, by species.
fn tell(care: &mut AnimalCare, said: &mut Said, sp: &SpeciesCare, cd: &CareData, items: Option<&ItemRegistry>, mode: Mode, name: &str) {
    if care.no_feed && care.told & TOLD_NO_FEED == 0 {
        care.told |= TOLD_NO_FEED;
        said.say(words::tf("animals.nothing_to_eat", &[("animals", &sp.plural), ("feed", &feed_names(sp, cd, items, 3))]));
    } else if !care.no_feed {
        care.told &= !TOLD_NO_FEED;
    }
    if care.no_water && care.told & TOLD_NO_WATER == 0 {
        care.told |= TOLD_NO_WATER;
        said.say(words::tf("animals.no_water", &[("animals", &sp.plural)]));
    } else if !care.no_water {
        care.told &= !TOLD_NO_WATER;
    }
    if care.sick(sp, mode) && care.told & TOLD_SICK == 0 {
        care.told |= TOLD_SICK;
        said.say(if care.hungry_h >= sp.feed.sick_h {
            words::tf("animals.sick_feed_it", &[("name", &name)])
        } else {
            words::tf("animals.sick_water_it", &[("name", &name)])
        });
    } else if !care.sick(sp, mode) {
        care.told &= !TOLD_SICK;
    }
}

/// The time away's one line.
fn away_line(away: &AwayFed, items: Option<&ItemRegistry>) -> String {
    let name = |id: &str| items.and_then(|r| r.items.get(id)).map_or_else(|| id.to_string(), |d| d.name.clone());
    let list: Vec<String> = away.taken.iter().map(|(id, n)| humanity_core::amount::named(id, *n, &name(id))).collect();
    let short = i64::from(away.short);
    if list.is_empty() {
        words::tn("animals.away_found_none", short, &[])
    } else if short > 0 {
        words::tn("animals.away_ran_out", short, &[("items", &words::list_and(&list))])
    } else {
        words::tf("animals.away_ate", &[("items", &words::list_and(&list))])
    }
}

// ── What the player reads ───────────────────────────────────────────────────────────────────

/// The first `n` feeds a species eats, by name: "Hay, Whole Oats or Covered Barley".
pub fn feed_names(sp: &SpeciesCare, cd: &CareData, items: Option<&ItemRegistry>, n: usize) -> String {
    let names: Vec<String> = sp
        .eats
        .iter()
        .filter(|id| cd.feeds.contains_key(*id))
        .take(n)
        .map(|id| items.and_then(|r| r.items.get(id)).map_or_else(|| id.clone(), |d| d.name.clone()))
        .collect();
    if names.is_empty() {
        words::t("animals.any_feed").to_string()
    } else {
        words::list_or(&names)
    }
}

/// A mass as people say it: "110 g", "2.4 kg", "22 kg".
fn mass_words(kg: f64) -> String {
    if kg < 1.0 {
        format!("{:.0} g", (kg * 1000.0 / 5.0).round() * 5.0)
    } else if kg < 10.0 {
        format!("{kg:.1} kg")
    } else {
        format!("{kg:.0} kg")
    }
}

/// Litres as people say them: "0.25 L", "8.4 L", "83 L".
fn litre_words(l: f64) -> String {
    if l < 1.0 {
        format!("{l:.2} L")
    } else if l < 10.0 {
        format!("{l:.1} L")
    } else {
        format!("{l:.0} L")
    }
}

/// A wait as people say it: "4 min", "18 h 20 min", "12 days".
pub fn wait_words(seconds: f64) -> String {
    let s = seconds.max(0.0);
    if s < 60.0 {
        words::t("time_words.under_a_minute").to_string()
    } else if s < 36.0 * HOUR_S {
        crate::construction::fires::span(s as f32)
    } else {
        words::tn("your_home.span_days", (s / DAY_S).round() as i64, &[])
    }
}

/// What it eats and drinks a day: "Eats about 110 g of Corn Grain and drinks about 0.25 L of
/// water a day." The feed named is the first in its list that home storage has (the one it is
/// eating), else the first in its list.
pub fn needs_line(sp: &SpeciesCare, cd: &CareData, items: Option<&ItemRegistry>, stock: Option<&HashMap<String, u32>>) -> String {
    let (feed, water) = needs_parts(sp, cd, items, stock);
    match feed {
        Some(feed) => words::tf("animals.eats_and_drinks", &[("feed", &feed), ("water", &water)]),
        None => words::tf("animals.drinks", &[("water", &water)]),
    }
}

/// The two halves of [`needs_line`] apart, for the Home page's table: the feed a day ("110 g of
/// Corn Grain"; None for an animal that eats nothing the data names) and the water a day ("0.25 L").
pub fn needs_parts(sp: &SpeciesCare, cd: &CareData, items: Option<&ItemRegistry>, stock: Option<&HashMap<String, u32>>) -> (Option<String>, String) {
    let in_stock = |id: &&String| stock.is_some_and(|s| s.get(*id).copied().unwrap_or(0) > 0);
    let pick = sp.eats.iter().filter(|id| cd.feeds.contains_key(*id)).find(in_stock).or_else(|| sp.eats.iter().find(|id| cd.feeds.contains_key(*id)));
    let feed = pick.map(|id| {
        let as_fed = sp.dry_matter_kg_day / cd.feeds[id].max(1e-9);
        let name = items.and_then(|r| r.items.get(id)).map_or_else(|| id.clone(), |d| d.name.clone());
        words::tf("animals.mass_of", &[("mass", &mass_words(as_fed)), ("feed", &name)])
    });
    (feed, litre_words(sp.water_l_day))
}

/// How it is, in plain words: "Fed and watered", "Hungry and very thirsty", "Sick from hunger".
pub fn condition_words(care: &AnimalCare, sp: &SpeciesCare, mode: Mode) -> String {
    let feed = if care.hungry_h <= sp.feed.slows_h {
        None
    } else if mode == Mode::Realistic && care.hungry_h >= sp.feed.sick_h {
        Some(words::t("animals.sick_hunger"))
    } else if care.hungry_h >= sp.feed.stops_h {
        Some(words::t("animals.very_hungry"))
    } else {
        Some(words::t("animals.hungry"))
    };
    let how = if care.thirsty_h <= sp.water.slows_h {
        feed.unwrap_or(words::t("animals.fine")).to_string()
    } else if mode == Mode::Realistic && care.thirsty_h >= sp.water.sick_h {
        match feed {
            Some(hunger) => words::tf("animals.and_sick_thirst", &[("hunger", &hunger)]),
            None => words::t("animals.sick_thirst").to_string(),
        }
    } else if care.thirsty_h >= sp.water.stops_h {
        match feed {
            Some(hunger) => words::tf("animals.and_very_thirsty", &[("hunger", &hunger)]),
            None => words::t("animals.very_thirsty").to_string(),
        }
    } else {
        match feed {
            Some(hunger) => words::tf("animals.and_thirsty", &[("hunger", &hunger)]),
            None => words::t("animals.thirsty").to_string(),
        }
    };
    let mut why = Vec::new();
    if care.no_feed {
        why.push(words::t("animals.why_no_feed"));
    }
    if care.no_water {
        why.push(words::t("animals.why_no_water"));
    }
    if why.is_empty() {
        how
    } else {
        words::tf("animals.condition_why", &[("how", &how), ("why", &why.join(words::t("common.list_separator")))])
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// When its next yield is due, in plain words: "Egg in 18 h", "Egg ready to collect",
/// "Egg in about 3 days at half rate", "No Egg until it is fed and watered".
fn yield_words(h: &Harvestable, item: &str, share: f64) -> String {
    if h.time_since_harvest + f32::EPSILON >= h.regrow_time {
        return words::tf("animals.ready", &[("item", &item)]);
    }
    if share <= 0.0 {
        return words::tf("animals.none_until", &[("item", &item)]);
    }
    let left = f64::from(h.regrow_time - h.time_since_harvest) / share;
    if share < 0.999 {
        words::tf("animals.in_slower", &[("item", &item), ("time", &wait_words(left))])
    } else {
        words::tf("animals.in_time", &[("item", &item), ("time", &wait_words(left))])
    }
}

/// The two lines under the crosshair for the animal (or forage plant) `e` the player faces:
/// the prompt ("[E] collect Egg (Chicken)", "Chicken: Egg in 18 h") and, for a cared-for
/// animal, how it is and what it needs (empty otherwise). lib.rs's walk-up block shows them.
pub fn walk_up_lines(world: &hecs::World, e: hecs::Entity, data: &DataStore) -> (String, String) {
    let name = world.get::<&Name>(e).map(|n| n.0.clone()).unwrap_or_else(|_| words::t("animals.an_animal").to_string());
    let Ok(h) = world.get::<&Harvestable>(e) else {
        // No renewable product: a wild creature, for abilities or a swing.
        return (words::tf("animals.wild_prompt", &[("name", &name)]), String::new());
    };
    let items = data.get::<ItemRegistry>("item_registry");
    let item = items.and_then(|r| r.items.get(&h.resource)).map_or_else(|| h.resource.clone(), |d| d.name.clone());
    let mode = Mode::from_store(data);
    let cd = data.get::<CareData>(DATA_KEY);
    let care = world.get::<&AnimalCare>(e).ok().map(|c| (*c).clone());
    let species = world.get::<&Creature>(e).ok().map(|c| c.def_id.clone()).unwrap_or_default();
    let sp = cd.and_then(|cd| cd.species.get(&species));
    let share = match (&care, sp) {
        (Some(c), Some(sp)) => c.production(sp, mode),
        _ => 1.0,
    };
    let prompt = if h.time_since_harvest + f32::EPSILON >= h.regrow_time {
        words::tf("animals.collect_prompt", &[("item", &item), ("name", &name)])
    } else {
        words::tf("animals.named_line", &[("name", &name), ("words", &yield_words(&h, &item, share))])
    };
    let line = match (care, sp, cd) {
        (Some(c), Some(sp), Some(cd)) => {
            let stock = data.get::<Mutex<HashMap<String, u32>>>("home_stock").and_then(|m| m.lock().ok().map(|s| s.clone()));
            words::tf("animals.condition_and_needs", &[("how", &condition_words(&c, sp, mode)), ("needs", &needs_line(sp, cd, items, stock.as_ref()))])
        }
        _ => String::new(),
    };
    (prompt, line)
}

/// One row of the Home page's Animals card: the whole lines its cards show, and the same facts
/// apart for its table's columns (2026-10-30, the operator's "multiview list"). Serde since
/// 2026-11-28: the home's view (`home_view::HomeView`) carries the rows as the Home page's
/// Animals, the same rows this card draws.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HerdRow {
    /// "Chicken 1".
    pub title: String,
    /// "Fed and watered. Egg in 18 h."
    pub status: String,
    /// "Eats about 110 g of Corn Grain and drinks about 0.25 L of water a day."
    pub needs: String,
    /// Something is wrong (hungry, thirsty, sick, dead): drawn in the warning colour.
    pub alert: bool,
    /// The kind of animal: "Chicken".
    pub kind: String,
    /// Its id in data/creatures.csv, for its picture: "chicken".
    pub species: String,
    /// How it is, alone: "Fed and watered", "Hungry (no feed in home storage)", "Starved to death".
    pub condition: String,
    /// What it makes and when: "Egg in 18 h", "Egg ready to collect"; empty when it makes nothing.
    pub product: String,
    /// What it makes is ready to collect now.
    pub ready: bool,
    /// Its feed a day, "110 g of Corn Grain"; empty when it eats nothing named, or is dead.
    pub feed: String,
    /// Its water a day, "0.25 L"; empty when dead.
    pub water: String,
    /// It died (starved, of thirst).
    pub dead: bool,
}

/// "Chicken 1" for the herd slot "chicken#0", by the species' name.
fn slot_title(slot: &str, species_name: &str) -> String {
    match slot.rsplit_once('#').and_then(|(_, n)| n.parse::<u32>().ok()) {
        Some(n) => format!("{species_name} {}", n + 1),
        None => species_name.to_string(),
    }
}

/// Every cared-for animal, and every herd animal that died, as the Home page's Animals card
/// shows them (lib.rs puts these in `GuiState.world_people.herd` each frame). Herd animals first, in slot
/// order; empty with no care data.
pub fn herd_rows(world: &hecs::World, data: &DataStore) -> Vec<HerdRow> {
    let Some(cd) = data.get::<CareData>(DATA_KEY) else { return Vec::new() };
    let mode = Mode::from_store(data);
    let items = data.get::<ItemRegistry>("item_registry");
    let creatures = data.get::<crate::livestock::CreatureRegistry>("creature_registry");
    let species_name = |id: &str| creatures.and_then(|r| r.get(id)).map_or_else(|| capitalise(id), |d| d.name.clone());
    let stock = data.get::<Mutex<HashMap<String, u32>>>("home_stock").and_then(|m| m.lock().ok().map(|s| s.clone()));
    let mut rows: Vec<(String, HerdRow)> = Vec::new();
    for (c, care, h, slot, name, dead) in world
        .query::<(&Creature, &AnimalCare, Option<&Harvestable>, Option<&HerdSlot>, Option<&Name>, Option<&Dead>)>()
        .iter()
    {
        if dead.is_some() {
            continue;
        }
        let Some(sp) = cd.species.get(&c.def_id) else { continue };
        let title = match slot {
            Some(s) => slot_title(&s.0, &species_name(&c.def_id)),
            None => name.map_or_else(|| species_name(&c.def_id), |n| n.0.clone()),
        };
        let share = care.production(sp, mode);
        let product = h
            .map(|h| {
                let item = items.and_then(|r| r.items.get(&h.resource)).map_or_else(|| h.resource.clone(), |d| d.name.clone());
                yield_words(h, &item, share)
            })
            .unwrap_or_default();
        let ready = h.is_some_and(|h| h.time_since_harvest + f32::EPSILON >= h.regrow_time);
        let alert = care.hungry_h > sp.feed.slows_h || care.thirsty_h > sp.water.slows_h || care.no_feed || care.no_water;
        let key = slot.map_or_else(|| format!("~{title}"), |s| s.0.clone());
        let condition = condition_words(care, sp, mode);
        let (feed, water) = needs_parts(sp, cd, items, stock.as_ref());
        rows.push((
            key,
            HerdRow {
                title,
                status: if product.is_empty() {
                    words::tf("animals.status_one", &[("how", &condition)])
                } else {
                    words::tf("animals.status_two", &[("how", &condition), ("makes", &product)])
                },
                needs: needs_line(sp, cd, items, stock.as_ref()),
                alert,
                kind: species_name(&c.def_id),
                species: c.def_id.clone(),
                condition,
                product,
                ready,
                feed: feed.unwrap_or_default(),
                water,
                dead: false,
            },
        ));
    }
    for l in lost(data) {
        let species = l.slot.split('#').next().unwrap_or_default();
        let how = match l.cause.as_str() {
            "starved" => words::t("animals.gone_starved"),
            "died of thirst" => words::t("animals.gone_thirst"),
            _ => words::t("animals.gone"),
        };
        rows.push((
            l.slot.clone(),
            HerdRow {
                title: slot_title(&l.slot, &species_name(species)),
                status: words::tf("animals.status_one", &[("how", &how)]),
                alert: true,
                kind: species_name(species),
                species: species.to_string(),
                condition: how.to_string(),
                dead: true,
                ..HerdRow::default()
            },
        ));
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows.into_iter().map(|(_, r)| r).collect()
}

/// Settings > Gameplay > Farm animals's hint: what each mode does, with the chicken's numbers
/// read from the data it describes, so the two cannot drift.
pub fn mode_hint() -> String {
    static SHIPPED: std::sync::OnceLock<CareData> = std::sync::OnceLock::new();
    hint_text(SHIPPED.get_or_init(|| CareData::load(&humanity_core::storage::data_dir())))
}

fn hint_text(cd: &CareData) -> String {
    let days = |h: f64| crate::illness::duration_words((h * HOUR_S) as f32);
    let mut said = vec![words::t("animals.hint_realistic").to_string()];
    if let Some(c) = cd.species.get("chicken") {
        said.push(words::tf(
            "animals.hint_chicken",
            &[
                ("water_stops", &days(c.water.stops_h)),
                ("water_sick", &days(c.water.sick_h)),
                ("water_dies", &days(c.water.dies_h)),
                ("feed_stops", &days(c.feed.stops_h)),
            ],
        ));
    }
    said.push(words::t("animals.hint_forgiving").to_string());
    words::sentences_of(&said)
}

#[cfg(test)]
#[path = "animal_care_tests.rs"]
mod tests;
