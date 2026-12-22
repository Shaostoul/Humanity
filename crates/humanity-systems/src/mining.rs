//! Mining system — autonomous drones that fly to asteroids, fill their hold with rock,
//! return home, and unload it into the home's storage.
//!
//! The operator's core acquisition loop: send the drone to an asteroid → it spends
//! time travelling + breaking a FINITE asteroid → returns its rock, by weight, for the
//! refinery (`crate::refining`; until 2026-12-22 it brought ten units of a chosen ore).
//! When an asteroid is fully consumed its entity is deleted. (The MMO swarm + abandoned-deletion is the
//! server-authoritative #5b follow-up; this is the single-player loop.)
//!
//! RUNNING COSTS (first-hour audit S5, 2026-10-12). The drone used to fly for nothing
//! but a click. Now it is a real machine with a battery and parts that wear, its numbers
//! in data/mining/drones.ron (`DroneSpec`, a DJI FlyCart 100, the cargo drone that
//! carries the hold):
//!
//! - ENERGY. Each trip takes a full charge of its battery (`trip_wh`). Between trips its
//!   dock charges it from the home's power: the dock is an optional load on the home's
//!   grid (`DroneCharger`, a `PowerConsumer` the ElectricalSystem feeds or sheds like any
//!   other), so a trip's energy comes out of the home's panels and batteries, and from the
//!   ship's reactor (metered) where the home is tied to it. It takes off only with a
//!   trip's charge on board.
//! - WEAR. Each trip wears it; after `service_trips` it stays docked until it is
//!   serviced from the Mining panel with `service_parts`, taken from the backpack and
//!   then home storage (the way a hand craft draws, `crafting::home_store`).
//! - TWO MODES (CLAUDE.md "Dual modes"; Settings > Gameplay > Mining drone, `MODE_KEY`).
//!   Realistic: a dock the home cannot power does not charge it, and a Launch without a
//!   trip's charge is refused with the reason. Simplified (the default): the dock charges
//!   it anyway, so a flat home only delays the trip (a Launch waits for the charge and
//!   then goes by itself), and it wears at `simplified_wear_share` of the rate.
//! - SAVED with the home (`WorldSave::mining_craft`): each craft's charge, its wear and a launch
//!   waiting for its charge. A save without them gets a new drone: full, unworn.
//!
//! MORE THAN ONE CRAFT (docs/design/ore-to-parts.md section 4.5, 2026-12-22). The file has a row a craft
//! (`Drones`): the drone the home comes with, and a tug a person builds, whose load the rocket equation
//! sets (`Rocket`). The home's `Hangar` holds those it has, each as it was left; one of them flies at a
//! time, the one chosen on the Mining panel.
//!
//! With no `DroneSpec` registered (the tests that predate it, a headless relay) the
//! drone runs as it always did, free.

use serde::{Deserialize, Serialize};

use humanity_core::ecs::components::{AsteroidBody, Controllable, Drone, DronePhase, PowerCircuit, PowerConsumer};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use crate::inventory::{Inventory, ItemRegistry};
use crate::refining::{RockBook, BOOK_KEY};
use crate::words;
use std::sync::Mutex;

/// DataStore key of the craft there are (`Drones`), registered at startup by `register`.
pub const CRAFT_KEY: &str = "mining_craft";
/// DataStore key of the home's own (`Mutex<Hangar>`): saved with the home.
pub const HANGAR_KEY: &str = "mining_hangar";
/// DataStore key of the Mining panel's request (`Mutex<Option<DroneRequest>>`).
pub const REQUEST_KEY: &str = "mining_drone_request";
/// DataStore key of what the Mining panel shows (`Mutex<Option<DroneReadout>>`), written
/// by the DroneSystem every tick.
pub const READOUT_KEY: &str = "mining_drone_readout";
/// DataStore key of the Settings level (`Mutex<Mode>`), published each frame from Settings >
/// Gameplay > Mining drone (`publish_mode`).
pub const MODE_KEY: &str = "mining_drone_mode";

/// The levels of Settings > Gameplay > Mining drone (data/gameplay/levels.json): the house rule's
/// two modes, and Off (2026-11-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// The drone's running costs turned off: its battery is always full (the dock asks the home
    /// for nothing), a trip takes no charge and adds no wear, and wear it already has never keeps
    /// it docked.
    Off,
    /// The default: the dock charges the drone even when the home cannot, so a flat home
    /// only delays a trip, and it wears at `DroneSpec::simplified_wear_share` of the rate.
    #[default]
    Simplified,
    /// A trip needs a charge the home really gave, and every trip wears it a full trip.
    Realistic,
}

impl Mode {
    /// The Settings mode. Absent (headless tests, the relay) is Realistic: the physics
    /// the tests measure, the convention `life_support::is_realistic` uses.
    pub fn from_store(data: &DataStore) -> Self {
        data.get::<Mutex<Mode>>(MODE_KEY).and_then(|m| m.lock().ok().map(|v| *v)).unwrap_or(Mode::Realistic)
    }

    /// The mode a level of data/gameplay/levels.json names, None for one this system does not know.
    pub fn from_level(level: &str) -> Option<Self> {
        match level {
            "off" => Some(Mode::Off),
            "simplified" => Some(Mode::Simplified),
            "realistic" => Some(Mode::Realistic),
            _ => None,
        }
    }
}

/// data/mining/drones.ron (whose comments carry the sources): every craft that mines for a home, the one
/// it comes with first.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drones {
    pub drones: Vec<DroneSpec>,
}

/// One craft and its running costs.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DroneSpec {
    pub id: String,
    /// Its name's key.
    pub words: String,
    /// The item that brings one into service; None for the one every home comes with.
    #[serde(default)]
    pub item: Option<String>,
    /// The real machine the numbers come from, for the panel and the log.
    pub model: String,
    /// A line about it for the Mining panel, while it is the one that flies.
    #[serde(default)]
    pub about: Option<String>,
    /// Kilograms its hold takes at the most: what a trip brings home, where `rocket` allows it.
    pub payload_kg: f32,
    /// Watt-hours one round trip takes out of its battery.
    pub trip_wh: f32,
    /// Watt-hours its battery holds.
    pub pack_wh: f32,
    /// Watts its dock draws from the home's grid while charging it.
    pub charger_w: f32,
    /// The dock's place in the home's load shedding (1 critical, 5 optional).
    pub charger_priority: u8,
    /// Trips between services.
    pub service_trips: f32,
    /// Share of a trip's wear each trip adds in the Simplified mode.
    pub simplified_wear_share: f32,
    /// What a service takes: (item id, quantity).
    pub service_parts: Vec<(String, u32)>,
    /// The engine of a craft that flies on its own propellant.
    #[serde(default)]
    pub rocket: Option<Rocket>,
}

/// A craft's own engine: what it can bring home falls with the distance.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rocket {
    pub dry_kg: f64,
    pub propellant_kg: f64,
    /// How fast its engine throws the propellant.
    pub exhaust_m_s: f64,
    /// The share of the propellant it never plans to use.
    pub reserve: f64,
    /// How long a flight one way takes: a further rock is flown to faster.
    pub leg_minutes: f64,
    /// The water a trip's propellant is made of, litres.
    pub water_l: f32,
}

impl Rocket {
    /// The most it can bring home from `km` away, kilograms: out empty, back with the load, speeding up and
    /// slowing down on each leg, with the reserve still aboard. The rocket equation, worked for the load.
    pub fn brings_kg(&self, km: f64) -> f64 {
        let cruise = km.max(0.0) * 1000.0 / (self.leg_minutes * 60.0);
        // Mass before over mass after, for one leg's two changes of speed.
        let k = crate::det_math::exp(2.0 * cruise / self.exhaust_m_s);
        let at_the_rock = (self.dry_kg + self.propellant_kg) / k;
        let home = self.dry_kg + self.propellant_kg * self.reserve;
        ((at_the_rock - k * home) / (k - 1.0).max(1e-9)).max(0.0)
    }
}

impl Drones {
    /// Path of the file, relative to the data directory.
    pub const FILE: &'static str = "mining/drones.ron";

    /// Parse and check the file's text: every craft is named once, the first needs no item and the rest do,
    /// and each one's numbers hold (`DroneSpec::check`).
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let all: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if all.drones.is_empty() {
            return Err("no craft is listed".to_string());
        }
        for (i, s) in all.drones.iter().enumerate() {
            if all.drones[..i].iter().any(|o| o.id == s.id) {
                return Err(format!("the craft {:?} is listed twice", s.id));
            }
            if (i == 0) != s.item.is_none() {
                return Err(format!("{:?}: the first craft comes with the home and names no item; every other names one", s.id));
            }
            s.check().map_err(|e| format!("{:?}: {e}", s.id))?;
        }
        Ok(all)
    }

    /// Disk first (modding), the copy built into the game when the disk copy is missing
    /// or this version cannot read it (`embedded_data::load_text_or_embedded`). None when
    /// neither loads: the drone then flies free, which the log says.
    pub fn load(data_dir: &std::path::Path) -> Option<Self> {
        match humanity_core::embedded_data::load_text_or_embedded(data_dir, Self::FILE, Self::from_ron) {
            Ok(s) => Some(s),
            Err(e) => {
                log::warn!("{e}; the mining drone flies free (no energy, no wear) until it is fixed");
                None
            }
        }
    }

    /// The craft `id`, or the one a home comes with for an id the file no longer has.
    pub fn of(&self, id: &str) -> &DroneSpec {
        self.drones.iter().find(|s| s.id == id).unwrap_or(&self.drones[0])
    }
}

impl DroneSpec {
    /// A trip fits in the battery, the dock charges, a service takes something, and an engine works.
    fn check(&self) -> Result<(), String> {
        let s = self;
        if !(s.trip_wh > 0.0 && s.trip_wh <= s.pack_wh) {
            return Err(format!("trip_wh {} must be above 0 and no more than pack_wh {}", s.trip_wh, s.pack_wh));
        }
        if !(s.payload_kg > 0.0 && s.payload_kg < 1.0e6) {
            return Err(format!("payload_kg {} must be above 0 and under a million", s.payload_kg));
        }
        if !(s.charger_w > 0.0) {
            return Err(format!("charger_w {} must be above 0", s.charger_w));
        }
        if !(s.service_trips >= 1.0) {
            return Err(format!("service_trips {} must be at least 1", s.service_trips));
        }
        if !(s.simplified_wear_share > 0.0 && s.simplified_wear_share <= 1.0) {
            return Err(format!("simplified_wear_share {} must be above 0 and at most 1", s.simplified_wear_share));
        }
        if s.service_parts.is_empty() || s.service_parts.iter().any(|(_, q)| *q == 0) {
            return Err("service_parts must name at least one part, each at least 1".to_string());
        }
        if let Some(r) = &s.rocket {
            let all = [r.dry_kg, r.propellant_kg, r.exhaust_m_s, r.leg_minutes, f64::from(r.water_l)];
            if all.iter().any(|v| !(*v > 0.0 && v.is_finite())) || !(0.0..1.0).contains(&r.reserve) {
                return Err("rocket's numbers must be above 0, its reserve from 0 up to 1".to_string());
            }
        }
        Ok(())
    }

    /// Grams of rock it brings home from `km` away.
    pub fn load_g(&self, km: f32) -> u32 {
        let hold = f64::from(self.payload_kg);
        let kg = self.rocket.as_ref().map_or(hold, |r| r.brings_kg(f64::from(km)).min(hold));
        (kg * 1000.0).round() as u32
    }

    /// The wear one trip adds in `mode`, in trips.
    pub fn wear_per_trip(&self, mode: Mode) -> f32 {
        match mode {
            Mode::Off => 0.0,
            Mode::Realistic => 1.0,
            Mode::Simplified => self.simplified_wear_share,
        }
    }
}

/// The drone's own state between trips, saved with the home.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DroneUnit {
    /// Watt-hours in its battery now. In flight it has already spent the trip's.
    pub pack_wh: f32,
    /// Wear since its last service, in trips.
    #[serde(default)]
    pub wear_trips: f32,
    /// The asteroid a Launch waiting for the battery is for (the Simplified mode). It takes
    /// off by itself once the battery holds a trip.
    #[serde(default)]
    pub waiting_for: Option<String>,
    /// The player has been told it is due for its service (said once per wear-out).
    #[serde(default)]
    pub told_worn: bool,
}

impl DroneUnit {
    /// A new drone: a full battery, no wear.
    pub fn new(spec: &DroneSpec) -> Self {
        DroneUnit { pack_wh: spec.pack_wh, wear_trips: 0.0, waiting_for: None, told_worn: false }
    }

    /// Due for its service: it does not take off until it has one.
    /// Kept docked by its wear in `mode`: worn out, unless the drone's costs are Off (2026-11-11).
    pub fn stays_docked(&self, spec: &DroneSpec, mode: Mode) -> bool {
        mode != Mode::Off && self.worn_out(spec)
    }

    pub fn worn_out(&self, spec: &DroneSpec) -> bool {
        self.wear_trips >= spec.service_trips - 1e-4
    }

    /// Holds a trip's charge.
    pub fn charged(&self, spec: &DroneSpec) -> bool {
        self.pack_wh >= spec.trip_wh - 1e-3
    }
}

/// The craft a home has, by the file's id, each as it was left, and the one that flies.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Hangar {
    pub flies: String,
    pub craft: std::collections::BTreeMap<String, DroneUnit>,
}

impl Hangar {
    /// A new home's: the drone it comes with.
    pub fn new(all: &Drones) -> Self {
        Self::with(&all.drones[0], DroneUnit::new(&all.drones[0]))
    }

    /// One craft of `spec`, as `unit`, and it flies.
    pub fn with(spec: &DroneSpec, unit: DroneUnit) -> Self {
        Hangar { flies: spec.id.clone(), craft: [(spec.id.clone(), unit)].into() }
    }
}

/// What the Mining panel asks of the drone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DroneRequest {
    /// Service it with the parts `DroneSpec::service_parts` names.
    Repair,
    /// Drop a Launch that is waiting for the battery.
    CancelHeld,
    /// Have this craft fly from now on. One the home does not have yet is brought into service first, out
    /// of its item.
    Fly(String),
    /// From now on, a share of the ship's hauler in this kind of rock, or none (`crate::hauler`).
    Share(Option<String>),
}

/// One craft of the file as the Mining panel offers it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Craft {
    pub id: String,
    pub name: String,
    pub flies: bool,
    /// The home has it, in service.
    pub owned: bool,
    /// Its item is in the backpack or home storage, so it could be brought into service now.
    pub built: bool,
}

/// One part of a service, with how many the player can reach now.
#[derive(Debug, Clone, PartialEq)]
pub struct ServicePart {
    pub id: String,
    pub name: String,
    pub need: u32,
    /// In the backpack and, where it counts, home storage.
    pub have: u32,
}

/// What the Mining panel shows of the drone, rebuilt every tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DroneReadout {
    pub realistic: bool,
    /// Every craft of the file, the one that flies among them.
    pub craft: Vec<Craft>,
    /// What there is to say about the one that flies.
    pub about: Option<String>,
    /// The home's share of the ship's hauler.
    pub share: Option<crate::hauler::Shown>,
    /// At its dock (no trip in the air).
    pub docked: bool,
    pub trip_wh: f32,
    pub pack_wh: f32,
    pub pack_capacity_wh: f32,
    /// Real seconds until the battery holds a trip at the rate it charges now; None when
    /// it already holds one or is not charging.
    pub ready_in_s: Option<f64>,
    /// What its battery is doing, in plain words.
    pub power_line: String,
    /// Wear since the last service and the service interval, in trips.
    pub wear_trips: f32,
    pub service_trips: f32,
    /// Whole trips it can still fly before its service.
    pub trips_left: u32,
    pub service_parts: Vec<ServicePart>,
    /// A service would go through now: some wear, and every part on hand.
    pub can_service: bool,
    /// The asteroid a Launch waiting for the battery is for.
    pub held_target: Option<String>,
    /// Why it cannot take off now, in plain words; None when it can.
    pub blocked: Option<String>,
}

impl DroneReadout {
    /// Share of its service interval still to fly, 0 to 1.
    pub fn wear_left(&self) -> f32 {
        if self.service_trips <= 0.0 {
            return 1.0;
        }
        (1.0 - self.wear_trips / self.service_trips).clamp(0.0, 1.0)
    }
}

/// Register the drone's data, its state (a new drone), the panel's request and readout,
/// and the mode (Simplified until the Settings value is published). lib.rs, at startup.
pub fn register(data_store: &mut DataStore) {
    let Some(all) = Drones::load(&humanity_core::storage::data_dir()) else { return };
    data_store.insert(HANGAR_KEY, Mutex::new(Hangar::new(&all)));
    data_store.insert(CRAFT_KEY, all);
    data_store.insert(REQUEST_KEY, Mutex::new(Option::<DroneRequest>::None));
    data_store.insert(READOUT_KEY, Mutex::new(Option::<DroneReadout>::None));
    data_store.insert(MODE_KEY, Mutex::new(Mode::Simplified));
    crate::hauler::register(data_store);
}

/// Publish the Settings level (each frame, and before a save's time away is run).
pub fn publish_mode(data: &DataStore, mode: Mode) {
    if let Some(Ok(mut v)) = data.get::<Mutex<Mode>>(MODE_KEY).map(|m| m.lock()) {
        *v = mode;
    }
}

/// The home's craft as they stand, for the save. None with no drone data registered.
pub fn hangar(data: &DataStore) -> Option<Hangar> {
    data.get::<Mutex<Hangar>>(HANGAR_KEY).and_then(|m| m.lock().ok().map(|h| h.clone()))
}

/// Put back the craft a save carried; None is a new home's.
pub fn set_hangar(data: &DataStore, saved: Option<Hangar>) {
    let Some(all) = data.get::<Drones>(CRAFT_KEY) else { return };
    if let Some(Ok(mut h)) = data.get::<Mutex<Hangar>>(HANGAR_KEY).map(|m| m.lock()) {
        *h = saved.unwrap_or_else(|| Hangar::new(all));
    }
}

/// The craft that flies and its state; None with no drone data registered.
fn in_use(data: &DataStore) -> Option<(DroneSpec, DroneUnit)> {
    let all = data.get::<Drones>(CRAFT_KEY)?;
    let h = hangar(data).unwrap_or_else(|| Hangar::new(all));
    let spec = all.of(&h.flies);
    Some((spec.clone(), h.craft.get(&spec.id).cloned().unwrap_or_else(|| DroneUnit::new(spec))))
}

/// The state of the craft that flies. None with no drone data registered.
pub fn unit(data: &DataStore) -> Option<DroneUnit> {
    in_use(data).map(|(_, u)| u)
}

/// Keep the state of the craft that flies.
fn keep_unit(data: &DataStore, spec: &DroneSpec, u: &DroneUnit) {
    if let Some(Ok(mut h)) = data.get::<Mutex<Hangar>>(HANGAR_KEY).map(|m| m.lock()) {
        h.flies = spec.id.clone();
        h.craft.insert(spec.id.clone(), u.clone());
    }
}

/// Ask the drone for something (the Mining panel's Repair and Cancel, through the main loop).
pub fn request(data: &DataStore, req: DroneRequest) {
    if let Some(Ok(mut r)) = data.get::<Mutex<Option<DroneRequest>>>(REQUEST_KEY).map(|m| m.lock()) {
        *r = Some(req);
    }
}

/// What the Mining panel shows, as of the last tick.
pub fn readout(data: &DataStore) -> Option<DroneReadout> {
    data.get::<Mutex<Option<DroneReadout>>>(READOUT_KEY).and_then(|m| m.lock().ok().and_then(|r| r.clone()))
}

/// The drone's dock on the home's grid: an optional load the ElectricalSystem feeds or
/// sheds. Spawned by the DroneSystem on the home's main power island (the one holding
/// the most battery capacity) and moved if the home's islands change.
#[derive(Debug, Clone, Copy, Default)]
pub struct DroneCharger;

/// Settings > Gameplay > Mining drone's hint: what each mode does, with the numbers read
/// from the data it describes, so the two cannot drift.
pub fn mode_hint() -> String {
    static SHIPPED: std::sync::OnceLock<Option<Drones>> = std::sync::OnceLock::new();
    hint_text(SHIPPED.get_or_init(|| Drones::load(&humanity_core::storage::data_dir())).as_ref().map(|all| &all.drones[0]))
}

/// The hint's words for `spec` (none: the drone flies free in both modes).
fn hint_text(spec: Option<&DroneSpec>) -> String {
    let Some(s) = spec else {
        return words::t("mining.hint_no_data").to_string();
    };
    let charge_s = f64::from(s.trip_wh) * 3600.0 / f64::from(s.charger_w);
    let whole = |v: f32| format!("{v:.0}");
    let (power, kw, time) = (kwh(s.trip_wh), format!("{:.1}", s.charger_w / 1000.0), span(charge_s));
    let (trips, easy_trips) = (whole(s.service_trips), whole(s.service_trips / s.simplified_wear_share));
    if (s.simplified_wear_share - 0.5).abs() < 1e-3 {
        words::tf(
            "mining.hint_half_as_fast",
            &[("kwh", &power), ("kw", &kw), ("time", &time), ("trips", &trips), ("easy_trips", &easy_trips)],
        )
    } else {
        let pct = whole(s.simplified_wear_share * 100.0);
        words::tf(
            "mining.hint_share_of_rate",
            &[("kwh", &power), ("kw", &kw), ("time", &time), ("trips", &trips), ("pct", &pct), ("easy_trips", &easy_trips)],
        )
    }
}

/// Kilowatt-hours, for the player: "4.3 kWh".
pub fn kwh(wh: f32) -> String {
    let kwh = wh / 1000.0;
    format!("{kwh:.*} kWh", usize::from(kwh < 100.0))
}

/// Minutes or hours, for the player: "about 43 min", "about 2.5 h".
pub fn duration_words(secs: f64) -> String {
    words::tf("time_words.about", &[("time", &span(secs))])
}

/// The same length alone: "43 min", "2.5 h".
fn span(secs: f64) -> String {
    let mins = (secs / 60.0).ceil().max(1.0);
    if mins < 90.0 {
        words::tf("away.span_minutes", &[("m", &format!("{mins:.0}"))])
    } else if mins >= 48.0 * 60.0 {
        words::tn("your_home.span_days", (mins / 1440.0).round() as i64, &[])
    } else {
        words::tf("maps.fact.hours", &[("n", &format!("{:.1}", mins / 60.0))])
    }
}

/// Grams of rock a trip brings home where the drone's own data is missing: the 85 kg of
/// data/mining/drones.ron's first row.
const DEFAULT_LOAD_G: u32 = 85_000;

/// Grams of rock the craft that flies brings home from `km` away.
pub fn load_g(data: &DataStore, km: f32) -> u32 {
    in_use(data).map_or(DEFAULT_LOAD_G, |(s, _)| s.load_g(km))
}

/// What a drone needs done to OTHER entities this tick — computed while iterating
/// drones (a `&mut Drone` query) and applied afterwards, so the cross-entity
/// `&mut World` borrows never overlap the drone query.
enum DroneIntent {
    /// Fill the drone's hold with rock from its ONE target asteroid (bounded by what that
    /// asteroid holds; no cross-asteroid spillover).
    Mine { drone: hecs::Entity, target: String, km: f32 },
    /// Deliver the drone's whole `cargo` into `home`'s inventory, then despawn it.
    /// `target` is the trip's, for when it comes back empty.
    Deliver { drone: hecs::Entity, home: u64, target: String, cargo: Vec<(String, u32)> },
}

pub struct DroneSystem;

impl DroneSystem {
    pub fn new() -> Self {
        Self
    }
}

impl Default for DroneSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl System for DroneSystem {
    fn name(&self) -> &str {
        "DroneSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        let item_registry = data.get::<ItemRegistry>("item_registry");
        let mode = Mode::from_store(data);
        let sdt = crate::time::scaled_dt(dt, data);
        // The panel's Repair, Cancel and choice of craft, the choice first: the rest is about the chosen one.
        let mut req = data.get::<Mutex<Option<DroneRequest>>>(REQUEST_KEY).and_then(|m| m.lock().ok().and_then(|mut r| r.take()));
        match req.take() {
            Some(DroneRequest::Fly(id)) => fly(world, data, &id),
            Some(DroneRequest::Share(rock)) => crate::hauler::ask_for(data, rock),
            other => req = other,
        }
        crate::hauler::tick(data, f64::from(sdt));
        // Running costs (first-hour audit S5): with no drone data the drone flies free.
        let (spec, mut unit) = in_use(data).unzip();
        let mut charge = Charging::Aboard;
        if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_mut()) {
            match req {
                Some(DroneRequest::Repair) => service(world, data, spec, u, item_registry),
                Some(DroneRequest::CancelHeld) => {
                    if u.waiting_for.take().is_some() {
                        reply(data, words::t("mining.launch_cancelled").to_string());
                    }
                }
                Some(DroneRequest::Fly(_) | DroneRequest::Share(_)) | None => {}
            }
            // Off (2026-11-11): the battery is always full, so the dock never asks the home for power.
            if mode == Mode::Off {
                u.pack_wh = spec.pack_wh;
            }
            // What the dock gave the battery since the last tick.
            charge = charge_at_dock(world, spec, mode, u, sdt);
        }

        // ── COMMISSION: drain the channel (the Mining panel writes a TARGET asteroid id)
        //    and launch ONE drone — home = the player, target = that asteroid.
        let order: Option<String> =
            data.get::<Mutex<Option<String>>>("commission_drone").and_then(|m| m.lock().ok().and_then(|mut s| s.take()));
        if let Some(target) = order {
            // ONE drone per player: skip a new launch if one is already in flight.
            let already_flying = world.query::<&Drone>().iter().next().is_some();
            if already_flying {
                log::info!("[Mining] a drone is already in flight (one per player)");
            } else {
                match (spec.as_ref(), unit.as_mut()) {
                    // Only launch if the TARGET asteroid still exists — a depleted/stale id
                    // shouldn't burn the player's single drone slot on a dud trip. Its
                    // position scales the travel time + the map dot.
                    (None, _) | (_, None) => {
                        launch(world, data, &target);
                    }
                    (Some(spec), Some(u)) => {
                        commission_with_costs(world, data, spec, mode, u, &charge, &target);
                    }
                }
            }
        }

        // ── A LAUNCH WAITING FOR THE BATTERY (Simplified) goes once it holds a trip.
        if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_mut()) {
            let docked = world.query::<&Drone>().iter().next().is_none();
            if docked && u.charged(spec) && !u.stays_docked(spec, mode) {
                if let Some(target) = u.waiting_for.take() {
                    if launch(world, data, &target) {
                        pay_for_trip(world, spec, mode, u);
                    }
                }
            }
        }

        // ── STANDING ORDER refire (economy automation Phase 1, v0.663): while a
        //    standing order exists and NOTHING is flying or queued, re-commission
        //    it. Living at tick level (not inside the Deliver arm) makes the loop
        //    self-healing: it resumes after a world reload that despawned an
        //    in-flight drone, not just after a clean delivery. Runs AFTER the
        //    drain above, so it takes effect next tick (no same-tick relaunch).
        //    With running costs it waits at the dock for a trip's charge and for
        //    a service when one is due, so it never asks for a trip that would be
        //    refused (and never repeats a refusal's notice every tick).
        {
            let any_drone = world.query::<&Drone>().iter().next().is_some();
            let ready = match (spec.as_ref(), unit.as_ref()) {
                (Some(spec), Some(u)) => u.waiting_for.is_none() && u.charged(spec) && !u.stays_docked(spec, mode) && !dry(world, spec, mode),
                _ => true,
            };
            if !any_drone && ready {
                if let (Some(target), Some(Ok(mut s))) =
                    (standing_order(data), data.get::<Mutex<Option<String>>>("commission_drone").map(|m| m.lock()))
                {
                    if s.is_none() {
                        log::info!("[Mining] standing order: re-commissioning {target}");
                        *s = Some(target);
                    }
                }
            }
        }

        // ── ADVANCE: tick each drone's phase machine, recording cross-entity intents.
        // Phase timers run on GAME time (v0.663, `sdt` above): accelerated testing
        // speeds the trips too, not just the clock. Absent game_time (unit tests) = raw dt.
        let mut intents: Vec<DroneIntent> = Vec::new();
        for (entity, drone) in world.query_mut::<(hecs::Entity, &mut Drone)>() {
            drone.phase_time += sdt;
            let dur = drone.phase_duration(drone.phase);
            match drone.phase {
                DronePhase::Outbound if drone.phase_time >= dur => {
                    drone.phase = DronePhase::Mining;
                    drone.phase_time = 0.0;
                    intents.push(DroneIntent::Mine { drone: entity, target: drone.target.clone(), km: drone.distance() });
                }
                DronePhase::Mining if drone.phase_time >= dur => {
                    drone.phase = DronePhase::Returning;
                    drone.phase_time = 0.0;
                }
                DronePhase::Returning if drone.phase_time >= dur => {
                    drone.phase = DronePhase::Done;
                    drone.phase_time = 0.0;
                    intents.push(DroneIntent::Deliver {
                        drone: entity,
                        home: drone.home,
                        target: drone.target.clone(),
                        cargo: drone.cargo.clone(),
                    });
                }
                _ => {}
            }
        }

        // ── APPLY: mutate the asteroid / home inventory / despawn the drone (the drone
        //    query borrow is released now, so these &mut World gets are conflict-free).
        for intent in intents {
            match intent {
                DroneIntent::Mine { drone, target, km } => {
                    let collected = mine(world, data, &target, load_g(data, km));
                    if let Ok(mut d) = world.get::<&mut Drone>(drone) {
                        d.cargo = collected;
                    }
                }
                DroneIntent::Deliver { drone, home, target, cargo } => {
                    deliver_haul(world, data, item_registry, home, &cargo);
                    let _ = world.despawn(drone);
                    // (Standing-order relaunch happens at TICK level above, not
                    // here -- see the refire block after the commission drain.)
                    if !cargo.iter().any(|(_, q)| *q > 0) {
                        came_back_empty(world, data, &target);
                    }
                    if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_mut()) {
                        tell_if_worn(data, spec, mode, u, item_registry);
                    }
                }
            }
        }

        remove_mined_out(world);

        // ── The dock's draw for the next tick, what the panel shows, and the state kept.
        if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_ref()) {
            let docked = world.query::<&Drone>().iter().next().is_none();
            set_charger_draw(world, spec, docked && u.pack_wh < spec.pack_wh - 1e-3);
            let shown = build_readout(world, data, spec, mode, u, docked, &charge, item_registry);
            if let Some(Ok(mut r)) = data.get::<Mutex<Option<DroneReadout>>>(READOUT_KEY).map(|m| m.lock()) {
                *r = Some(shown);
            }
            keep_unit(data, spec, u);
        }
    }
}

// ── Running costs (first-hour audit S5, 2026-10-12) ─────────────────

/// What the dock did for the battery this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Charging {
    /// The drone is out: its battery is aboard.
    Aboard,
    /// Docked and holding a full battery.
    Full,
    /// Charging from the home's grid at these watts.
    FromHome(f32),
    /// The home's grid shed the dock (it is short of power). Simplified charges
    /// anyway at the dock's rate, Realistic does not charge.
    Shed,
    /// The home has no battery bank or ship tie for a dock to draw on.
    NoGrid,
}

/// Post one line for the player from the drone itself (a trip's end, its wear): the world speaking
/// on its own, held until the person enters a world (crate::notices).
fn notice(data: &DataStore, line: String) {
    log::info!("[Mining] {line}");
    crate::notices::world(data, line);
}

/// Post one line answering the Mining panel (Launch, Repair, Cancel): a reply, shown at once, in a
/// world or not (BUG-258, crate::notices).
fn reply(data: &DataStore, line: String) {
    log::info!("[Mining] {line}");
    crate::notices::reply(data, line);
}

/// A part list for the player: "2 Carbon Fiber Sheet and 1 Rubber Sheet".
fn parts_words(parts: &[(String, u32)], item_registry: Option<&ItemRegistry>) -> String {
    let named: Vec<String> = parts
        .iter()
        .map(|(id, q)| humanity_core::amount::named(id, *q, item_registry.and_then(|r| r.items.get(id)).map_or(id, |d| &d.name)))
        .collect();
    words::list_and(&named)
}

/// The home's main power island, where the dock goes: the island holding the most
/// battery capacity (the lowest such island number on a tie), else the first island
/// tied to the ship's bus. `None` when the home has neither: nothing to charge from.
/// `Some(None)` is the bucket of power entities without a circuit (tests, older spawns).
fn dock_island(world: &hecs::World) -> Option<Option<u32>> {
    let mut by: std::collections::BTreeMap<Option<u32>, f32> = std::collections::BTreeMap::new();
    for (b, pc) in world.query::<(&humanity_core::ecs::components::Battery, Option<&PowerCircuit>)>().iter() {
        *by.entry(pc.map(|p| p.island)).or_default() += b.capacity_wh.max(0.0);
    }
    let best = by.iter().fold(None::<(Option<u32>, f32)>, |acc, (k, v)| match acc {
        Some((_, bv)) if bv >= *v => acc,
        _ => Some((*k, *v)),
    });
    if let Some((island, _)) = best {
        return Some(island);
    }
    let taps = crate::ship_power::taps(world);
    let mut islands: Vec<Option<u32>> = taps.keys().copied().collect();
    islands.sort();
    islands.into_iter().next()
}

/// The dock's entity, put on the home's main island (spawned the first time, moved
/// when the home's islands change, removed when the home has none). Returns it.
fn ensure_charger(world: &mut hecs::World, spec: &DroneSpec) -> Option<hecs::Entity> {
    let island = dock_island(world);
    let existing: Vec<hecs::Entity> = world.query::<(hecs::Entity, &DroneCharger)>().iter().map(|(e, _)| e).collect();
    let Some(island) = island else {
        for e in existing {
            let _ = world.despawn(e);
        }
        return None;
    };
    let e = match existing.first() {
        Some(e) => *e,
        None => world.spawn((DroneCharger, PowerConsumer { draw_watts: 0.0, priority: spec.charger_priority, enabled: true })),
    };
    for extra in existing.iter().skip(1) {
        let _ = world.despawn(*extra);
    }
    let on = world.get::<&PowerCircuit>(e).ok().map(|p| p.island);
    if on != island {
        match island {
            Some(i) => {
                let _ = world.insert_one(e, PowerCircuit { island: i });
            }
            None => {
                let _ = world.remove_one::<PowerCircuit>(e);
            }
        }
    }
    Some(e)
}

/// Set what the dock asks of the home's grid for the next tick: its charger's watts
/// while the docked battery is not full, nothing otherwise.
fn set_charger_draw(world: &mut hecs::World, spec: &DroneSpec, wants: bool) {
    for (_c, pc) in world.query_mut::<(&DroneCharger, &mut PowerConsumer)>() {
        pc.draw_watts = if wants { spec.charger_w } else { 0.0 };
    }
}

/// Charge the docked battery for one tick of `sdt` game seconds and say how. The dock
/// asked the grid for its watts last tick (`set_charger_draw`); the ElectricalSystem,
/// which ticks first, has fed it (the home's generation, then its batteries, then the
/// ship where the home is tied to it, metered) or shed it, and charged the home for what
/// it fed. The battery gets exactly that. A shed dock charges it anyway in Simplified.
fn charge_at_dock(world: &mut hecs::World, spec: &DroneSpec, mode: Mode, u: &mut DroneUnit, sdt: f32) -> Charging {
    let charger = ensure_charger(world, spec);
    if world.query::<&Drone>().iter().next().is_some() {
        return Charging::Aboard;
    }
    if u.pack_wh >= spec.pack_wh - 1e-3 {
        return Charging::Full;
    }
    let fed = charger
        .and_then(|e| world.get::<&PowerConsumer>(e).ok().map(|c| (c.enabled, c.draw_watts)));
    let how = match fed {
        Some((true, w)) if w > 0.0 => Charging::FromHome(w),
        // Asked for nothing last tick (it just came home): it asks this tick.
        Some((true, _)) => Charging::FromHome(spec.charger_w),
        Some((false, _)) => Charging::Shed,
        None => Charging::NoGrid,
    };
    let watts = match (how, mode) {
        (Charging::FromHome(w), _) => fed.map_or(0.0, |(_, d)| d).min(w),
        (Charging::Shed | Charging::NoGrid, Mode::Simplified) => spec.charger_w,
        _ => 0.0,
    };
    u.pack_wh = (u.pack_wh + watts.max(0.0) * sdt.max(0.0) / 3600.0).min(spec.pack_wh);
    how
}

/// The water a trip takes out of the home's tanks, litres: a rocket's propellant, in Realistic. In the other
/// modes the ship's stores fill it.
fn water_l(spec: &DroneSpec, mode: Mode) -> f32 {
    spec.rocket.as_ref().filter(|_| mode == Mode::Realistic).map_or(0.0, |r| r.water_l)
}

/// Are the home's tanks too low for a trip's water?
fn dry(world: &hecs::World, spec: &DroneSpec, mode: Mode) -> bool {
    crate::fluids::tank_litres(world) < water_l(spec, mode)
}

/// Have the craft `id` fly from now on, bringing it into service out of its item where the home has none yet.
/// Not while one is out, and a launch waiting for the battery of the one put away is dropped.
fn fly(world: &mut hecs::World, data: &DataStore, id: &str) {
    let Some(spec) = data.get::<Drones>(CRAFT_KEY).and_then(|all| all.drones.iter().find(|s| s.id == id)) else { return };
    if world.query::<&Drone>().iter().next().is_some() {
        reply(data, words::t("mining.craft.wait_home").to_string());
        return;
    }
    let owned = hangar(data).is_some_and(|h| h.craft.contains_key(id));
    if let Some(item) = spec.item.as_ref().filter(|_| !owned) {
        if !free_resources(data) && !take_one(world, data, item) {
            reply(data, words::tf("mining.craft.build_first", &[("name", &words::t_dyn(&spec.words))]));
            return;
        }
    }
    if let Some(Ok(mut h)) = data.get::<Mutex<Hangar>>(HANGAR_KEY).map(|m| m.lock()) {
        let was = std::mem::replace(&mut h.flies, id.to_string());
        if let Some(u) = h.craft.get_mut(&was) {
            u.waiting_for = None;
        }
        // One just built has made no propellant yet.
        h.craft.entry(id.to_string()).or_insert_with(|| DroneUnit { pack_wh: 0.0, ..DroneUnit::new(spec) });
    }
    reply(data, words::tf("mining.craft.flies_now", &[("name", &words::t_dyn(&spec.words))]));
}

/// Take one of `item` from the backpack, else home storage; whether there was one.
fn take_one(world: &mut hecs::World, data: &DataStore, item: &str) -> bool {
    for (_c, inv) in world.query_mut::<(&Controllable, &mut Inventory)>() {
        if inv.count_item(item) > 0 {
            inv.remove_item(item, 1);
            return true;
        }
    }
    let store = crate::crafting::home_store::HomeStore::here(data);
    let there = store.count(item) > 0;
    store.take(item, u32::from(there));
    there
}

/// A trip leaves: its charge comes out of the battery, its water out of the tanks, and it wears the drone.
fn pay_for_trip(world: &mut hecs::World, spec: &DroneSpec, mode: Mode, u: &mut DroneUnit) {
    crate::fluids::draw_from_tanks(world, water_l(spec, mode));
    u.pack_wh = (u.pack_wh - spec.trip_wh).max(0.0);
    u.wear_trips += spec.wear_per_trip(mode);
}

/// A Launch from the Mining panel (or a standing order's refire) with running costs:
/// a drone due for its service is refused, one without a trip's charge is refused in
/// Realistic and waits for it in Simplified, and otherwise it takes off and pays. What it says is a
/// reply to the Launch press (BUG-258): a standing order refires only once the drone is charged and
/// serviced, so a refusal here always answers the person.
#[allow(clippy::too_many_arguments)]
fn commission_with_costs(
    world: &mut hecs::World,
    data: &DataStore,
    spec: &DroneSpec,
    mode: Mode,
    u: &mut DroneUnit,
    charge: &Charging,
    target: &str,
) {
    let item_registry = data.get::<ItemRegistry>("item_registry");
    if u.stays_docked(spec, mode) {
        reply(
            data,
            words::tf("mining.stays_docked", &[("parts", &parts_words(&spec.service_parts, item_registry))]),
        );
        return;
    }
    if !u.charged(spec) {
        let rate = match (charge, mode) {
            (Charging::FromHome(w), _) => *w,
            (Charging::Shed | Charging::NoGrid, Mode::Simplified) => spec.charger_w,
            _ => 0.0,
        };
        let wait = (rate > 0.0).then(|| f64::from(spec.trip_wh - u.pack_wh) * 3600.0 / f64::from(rate));
        let scale = crate::time::scaled_dt(1.0, data).max(1e-6) as f64;
        let when = wait.map(|w| duration_words(w / scale));
        match mode {
            Mode::Simplified | Mode::Off => {
                u.waiting_for = Some(target.to_string());
                let when = when.unwrap_or_else(|| words::t("time_words.a_while").to_string());
                reply(data, words::tf("mining.takes_off_in", &[("kwh", &kwh(spec.trip_wh)), ("when", &when)]));
            }
            Mode::Realistic => {
                let keep = standing_order(data).is_some_and(|t| t == target);
                let why = match when {
                    Some(w) => words::tf("mining.cannot_charging", &[("kwh", &kwh(spec.trip_wh)), ("when", &w)]),
                    None => words::tf("mining.cannot_no_power", &[("have", &kwh(u.pack_wh)), ("kwh", &kwh(spec.trip_wh))]),
                };
                let then = if keep { words::t("mining.keep_sends_it") } else { words::t("mining.launch_again") };
                reply(data, words::sentences(&[&why, then]));
            }
        }
        return;
    }
    if dry(world, spec, mode) {
        reply(data, words::tf("mining.cannot_dry", &[("l", &format!("{:.0}", water_l(spec, mode)))]));
        return;
    }
    let km = world.query::<&AsteroidBody>().iter().find(|a| a.id == target).map(|a| glam::Vec3::from(a.position).length());
    if km.is_some_and(|km| spec.load_g(km) == 0) {
        reply(data, words::t("mining.cannot_too_far").to_string());
        return;
    }
    if launch(world, data, target) {
        pay_for_trip(world, spec, mode, u);
        u.waiting_for = None;
    }
}

/// When the trip just home has worn the drone out, say so once.
fn tell_if_worn(data: &DataStore, spec: &DroneSpec, mode: Mode, u: &mut DroneUnit, item_registry: Option<&ItemRegistry>) {
    if u.stays_docked(spec, mode) && !u.told_worn {
        u.told_worn = true;
        notice(
            data,
            words::tf("mining.now_due", &[("parts", &parts_words(&spec.service_parts, item_registry))]),
        );
    }
}

/// Is Creative's free-resources switch on (the systems that take items skip it then)?
fn free_resources(data: &DataStore) -> bool {
    data.get::<Mutex<bool>>("creative_mode").and_then(|m| m.lock().ok().map(|v| *v)).unwrap_or(false)
}

/// How many of each service part the player can reach now: the backpack, then home
/// storage where it counts (`crafting::home_store::HomeStore`).
fn parts_on_hand(world: &hecs::World, data: &DataStore, spec: &DroneSpec, item_registry: Option<&ItemRegistry>) -> Vec<ServicePart> {
    let store = crate::crafting::home_store::HomeStore::here(data);
    let pack = world.query::<(&Inventory, &Controllable)>().iter().next().map(|(inv, _)| inv.clone());
    spec.service_parts
        .iter()
        .map(|(id, need)| ServicePart {
            id: id.clone(),
            name: item_registry.and_then(|r| r.items.get(id)).map(|d| d.name.clone()).unwrap_or_else(|| id.clone()),
            need: *need,
            have: pack.as_ref().map_or(0, |p| p.count_item(id)) + store.count(id),
        })
        .collect()
}

/// Service the drone: take its parts (the backpack first, then home storage) and
/// clear its wear. Nothing is taken unless every part is there, and the player is
/// told what is missing.
fn service(world: &mut hecs::World, data: &DataStore, spec: &DroneSpec, u: &mut DroneUnit, item_registry: Option<&ItemRegistry>) {
    if u.wear_trips <= 0.0 {
        reply(data, words::t("mining.not_due").to_string());
        return;
    }
    if !free_resources(data) {
        let parts = parts_on_hand(world, data, spec, item_registry);
        let missing: Vec<(String, u32)> =
            parts.iter().filter(|p| p.have < p.need).map(|p| (p.id.clone(), p.need - p.have)).collect();
        if !missing.is_empty() {
            reply(data, words::tf("mining.service_needs_more", &[("parts", &parts_words(&missing, item_registry))]));
            return;
        }
        let store = crate::crafting::home_store::HomeStore::here(data);
        let player = world.query::<(hecs::Entity, (&Inventory, &Controllable))>().iter().next().map(|(e, _)| e);
        for (id, need) in &spec.service_parts {
            let in_pack = player.and_then(|e| world.get::<&Inventory>(e).ok().map(|i| i.count_item(id))).unwrap_or(0);
            let from_pack = in_pack.min(*need);
            if let Some(Ok(mut inv)) = player.map(|e| world.get::<&mut Inventory>(e)) {
                inv.remove_item(id, from_pack);
            }
            store.take(id, need - from_pack);
        }
    }
    u.wear_trips = 0.0;
    u.told_worn = false;
    reply(
        data,
        words::tf("mining.serviced", &[("parts", &parts_words(&spec.service_parts, item_registry)), ("trips", &format!("{:.0}", spec.service_trips))]),
    );
}

/// What the Mining panel shows, in numbers and plain words.
#[allow(clippy::too_many_arguments)]
fn build_readout(
    world: &hecs::World,
    data: &DataStore,
    spec: &DroneSpec,
    mode: Mode,
    u: &DroneUnit,
    docked: bool,
    charge: &Charging,
    item_registry: Option<&ItemRegistry>,
) -> DroneReadout {
    let scale = crate::time::scaled_dt(1.0, data).max(1e-6) as f64;
    let rate = match (charge, mode) {
        (Charging::FromHome(w), _) => *w,
        (Charging::Shed | Charging::NoGrid, Mode::Simplified) => spec.charger_w,
        _ => 0.0,
    };
    let ready_in_s = (docked && !u.charged(spec) && rate > 0.0)
        .then(|| f64::from(spec.trip_wh - u.pack_wh) * 3600.0 / f64::from(rate) / scale);
    let when = ready_in_s.map(duration_words);
    let kw = format!("{:.1}", spec.charger_w / 1000.0);
    let in_when = when.clone().unwrap_or_else(|| words::t("time_words.a_while").to_string());
    let power_line = match charge {
        Charging::Aboard => words::t("mining.power_out").to_string(),
        Charging::Full => words::t("mining.power_full").to_string(),
        Charging::FromHome(_) => match &when {
            Some(w) => words::tf("mining.power_charging_in", &[("kw", &kw), ("when", w)]),
            None => words::tf("mining.power_charging", &[("kw", &kw)]),
        },
        Charging::Shed => match mode {
            Mode::Realistic => words::t("mining.power_none_to_spare").to_string(),
            Mode::Simplified | Mode::Off => words::tf("mining.power_anyway", &[("when", &in_when)]),
        },
        Charging::NoGrid => match mode {
            Mode::Realistic => words::t("mining.power_no_bank").to_string(),
            Mode::Simplified | Mode::Off => words::tf("mining.power_no_bank_anyway", &[("when", &in_when)]),
        },
    };
    let parts = parts_on_hand(world, data, spec, item_registry);
    let free = free_resources(data);
    let can_service = u.wear_trips > 0.0 && (free || parts.iter().all(|p| p.have >= p.need));
    let per = spec.wear_per_trip(mode).max(1e-6);
    let trips_left = ((spec.service_trips - u.wear_trips).max(0.0) / per + 1e-3).floor() as u32;
    let blocked = if u.stays_docked(spec, mode) {
        Some(words::t("mining.blocked_service").to_string())
    } else if docked && dry(world, spec, mode) {
        Some(words::tf("mining.cannot_dry", &[("l", &format!("{:.0}", water_l(spec, mode)))]))
    } else if docked && !u.charged(spec) && mode == Mode::Realistic {
        Some(words::tf("mining.blocked_battery", &[("have", &kwh(u.pack_wh)), ("kwh", &kwh(spec.trip_wh))]))
    } else {
        None
    };
    let held_target = u.waiting_for.as_ref().map(|t| {
        world.query::<&AsteroidBody>().iter().find(|a| a.id == *t).map(|a| a.name.clone()).unwrap_or_else(|| t.clone())
    });
    let store = crate::crafting::home_store::HomeStore::here(data);
    let have = hangar(data).unwrap_or_default();
    let in_pack = |item: &str| world.query::<(&Controllable, &Inventory)>().iter().any(|(_, inv)| inv.count_item(item) > 0);
    let craft = data.get::<Drones>(CRAFT_KEY).map(|all| all.drones.as_slice()).unwrap_or_default().iter().map(|s| Craft {
        id: s.id.clone(),
        name: words::t_dyn(&s.words).to_string(),
        flies: s.id == spec.id,
        owned: have.craft.contains_key(&s.id),
        built: s.item.as_ref().is_some_and(|i| free || store.count(i) > 0 || in_pack(i)),
    });
    DroneReadout {
        realistic: mode == Mode::Realistic,
        craft: craft.collect(),
        about: spec.about.as_deref().map(|k| words::t_dyn(k).to_string()),
        share: crate::hauler::shown(data, scale, duration_words),
        docked,
        trip_wh: spec.trip_wh,
        pack_wh: u.pack_wh,
        pack_capacity_wh: spec.pack_wh,
        ready_in_s,
        power_line,
        wear_trips: u.wear_trips,
        service_trips: spec.service_trips,
        trips_left,
        service_parts: parts,
        can_service,
        held_target,
        blocked,
    }
}

/// Launch the drone at `target`, home = the player, when that asteroid still exists. A standing order aimed at an asteroid that is gone
/// (mined out and deleted) is ended here, or it would refire a dead
/// commission every trip forever (v0.663). Shared by the tick's commission
/// and the time away (`advance_away`). Returns whether a drone launched.
fn launch(world: &mut hecs::World, data: &DataStore, target: &str) -> bool {
    // Only launch if the TARGET asteroid still exists: a depleted or stale id
    // shouldn't burn the player's single drone slot on a dud trip. Its
    // position scales the travel time + the map dot.
    let target_pos = world
        .query::<&AsteroidBody>()
        .iter()
        .find(|a| a.id == target)
        .map(|a| a.position);
    let home: Option<u64> = world
        .query::<(hecs::Entity, (&Inventory, &Controllable))>()
        .iter()
        .next()
        .map(|(e, _)| e.to_bits().into());
    match (target_pos, home) {
        (Some(target_pos), Some(home)) => {
            world.spawn((Drone {
                home,
                target: target.to_string(),
                phase: DronePhase::Outbound,
                phase_time: 0.0,
                cargo: Vec::new(),
                home_pos: [0.0, 0.0, 0.0],
                target_pos,
            },));
            log::info!("[Mining] commissioned a drone for {target}");
            true
        }
        (None, _) => {
            log::info!("[Mining] target asteroid '{target}' not found; not launching");
            if end_standing_order(data, target) {
                log::info!("[Mining] standing order for '{target}' ended (target gone)");
            }
            false
        }
        _ => false,
    }
}

/// Fill a hold of `grams` with rock from the ONE target asteroid, bounded by what it
/// holds. No spillover to other asteroids: one run mines one asteroid.
fn mine(world: &mut hecs::World, data: &DataStore, target: &str, grams: u32) -> Vec<(String, u32)> {
    let target_e = world
        .query::<(hecs::Entity, &AsteroidBody)>()
        .iter()
        .find(|(_, a)| a.id == target)
        .map(|(e, _)| e);
    let mut collected: Vec<(String, u32)> = Vec::new();
    if let Some(Ok(mut body)) = target_e.map(|e| world.get::<&mut AsteroidBody>(e)) {
        // A kind the rock table does not list is no rock anybody can name: nothing is taken.
        if let Some(kind) = data.get::<RockBook>(BOOK_KEY).and_then(|b| b.kind(&body.kind)) {
            let took = body.take(grams);
            if took > 0 {
                collected.push((kind.item.clone(), took));
            }
        }
    }
    log::info!("[Mining] drone extracted {collected:?} from {target}");
    collected
}

/// Land a haul at home and train Mining for it. Returns the units delivered.
///
/// HOME STORAGE takes it whenever the home has storage (BUG-150, 2026-10-04):
/// the haul goes on the "home_stock_outputs" channel, which the main loop
/// files into the Barn after the tick exactly as it files an automated
/// machine's batch (engine::stock_piles::receive_machine_outputs). A drone
/// that brings ore home unloads it into the home's store, not into the
/// player's pockets, and home storage is the only store the home's automated
/// machines draw on since BUG-150, so drone ore still becomes iron and
/// hammers untouched. Where there is no home storage (headless, the older
/// tests) it lands in the backpack (`home` = the player's entity bits) as it
/// always did.
fn deliver_haul(
    world: &mut hecs::World,
    data: &DataStore,
    item_registry: Option<&ItemRegistry>,
    home: u64,
    cargo: &[(String, u32)],
) -> u32 {
    let Some(home_e) = hecs::Entity::from_bits(home) else { return 0 };
    if let Some(slot) = data.get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs") {
        let landed: Vec<(String, u32)> = cargo.iter().filter(|(_, q)| *q > 0).cloned().collect();
        let total: u32 = landed.iter().map(|(_, q)| q).sum();
        if let Ok(mut out) = slot.lock() {
            out.extend(landed);
        }
        if total > 0 {
            log::info!("[Mining] drone delivered {total} units to home storage");
            // No Mining XP: a machine left to run alone trains nobody (docs/design/skills.md).
        }
        return total;
    }
    let mut total = 0u32;
    for (ore, qty) in cargo {
        if *qty == 0 {
            continue;
        }
        let max_stack = crate::inventory::stack_limit(item_registry, ore);
        if let Ok(mut inv) = world.get::<&mut Inventory>(home_e) {
            // Deliberately NOT volume-gated (Stage A slice 2): the operator
            // ruling below (never vanish a haul) predates and outranks the
            // volume gate here; the home stock behaves as base storage.
            // Revisit when home storage gets its own Container volumes.
            let overflow = inv.add_item(ore, *qty, max_stack);
            if overflow > 0 {
                // A hauled load must NEVER vanish because the backpack is
                // packed (operator field report 2026-07-04: a 36/36
                // seed-filled backpack silently ate an entire iron haul,
                // starving the smelter). Grow the home stock -- the same
                // ensure_slots the dev-stock path uses -- and land the rest.
                let occupied = inv.slots.iter().filter(|s| s.is_some()).count();
                let extra = (overflow as usize).div_ceil(max_stack.max(1) as usize);
                inv.ensure_slots(occupied + extra);
                inv.add_item(ore, overflow, max_stack);
            }
            total += *qty;
        }
    }
    if total > 0 {
        log::info!("[Mining] drone delivered {total} units home");
        // No Mining XP: a machine left to run alone trains nobody (docs/design/skills.md).
    }
    total
}

/// A trip came home with nothing: there was no rock left to take, so every trip
/// after it would come home empty too. A standing order for that asteroid ends
/// here, and the player is told either way (first-hour audit 2026-10-04,
/// Friction 5: Keep mining used to relaunch empty trips forever, with the drone
/// never home). The order is matched by its asteroid, as `launch` ends one whose
/// asteroid is gone.
fn came_back_empty(world: &hecs::World, data: &DataStore, target: &str) {
    let ended = end_standing_order(data, target);
    let rock = world
        .query::<&AsteroidBody>()
        .iter()
        .find(|a| a.id == target)
        .map(|a| a.name.clone())
        .unwrap_or_else(|| target.to_string());
    let mut line = words::tf("mining.came_back_empty", &[("rock", &rock)]);
    if ended {
        words::add_sentence(&mut line, words::t("mining.keep_is_off"));
    }
    log::info!("[Mining] {line}");
    if let Some(slot) = data.get::<std::sync::Mutex<Vec<String>>>("player_notices") {
        if let Ok(mut n) = slot.lock() {
            n.push(line);
        }
    }
}

/// DELETE fully-consumed asteroids (the operator's "deleted when consumed").
fn remove_mined_out(world: &mut hecs::World) {
    let depleted: Vec<hecs::Entity> = world
        .query::<(hecs::Entity, &AsteroidBody)>()
        .iter()
        .filter(|(_, a)| a.mined_out())
        .map(|(e, _)| e)
        .collect();
    for e in depleted {
        let _ = world.despawn(e);
        log::info!("[Mining] asteroid depleted and removed");
    }
}

// ── The time away (offline progression, 2026-09-27) ─────────────────

/// The drone's standing order ("Keep mining"): the asteroid it goes back to, as the save stores it.
pub fn standing_order(data: &DataStore) -> Option<String> {
    data.get::<Mutex<Option<String>>>("auto_mine_order").and_then(|m| m.lock().ok().and_then(|s| s.clone()))
}

/// End the standing order if it is for `target`; whether it was.
fn end_standing_order(data: &DataStore, target: &str) -> bool {
    let ends = standing_order(data).is_some_and(|t| t == target);
    if ends {
        set_standing_order(data, None);
    }
    ends
}

/// Put back the standing order a save carried (save_load::resume_home). It is
/// the player's own setting, like a craft batch they started, so it returns
/// whether or not the time away counts.
pub fn set_standing_order(data: &DataStore, target: Option<String>) {
    if let Some(Ok(mut s)) = data.get::<Mutex<Option<String>>>("auto_mine_order").map(|m| m.lock()) {
        *s = target;
    }
}

/// Most trips one return may catch up. A trip is at least nine seconds and
/// every one that brings rock home takes it from a finite asteroid, so a real
/// home never comes near this; it only bounds a pathological save.
const MAX_AWAY_TRIPS: usize = 100_000;

/// Fly the drone through `secs` of time the player was away (offline
/// progression, docs/design/offline-progression.md), with exactly the
/// session's rules: the trip in flight finishes, and while a standing order
/// is set it keeps flying the same trip until its asteroid is mined out. Rock
/// comes only out of the asteroid, so a haul is bounded by what is really
/// there, and it lands where a session haul does (home storage, BUG-150).
/// A trip still in the air when the time runs out is left mid-flight, where
/// the player finds it.
///
/// Returns each haul as (seconds into the time away, cargo), so the
/// automated machines, which run through the same hours afterwards
/// (crafting::away), use rock only from the moment it arrived.
///
/// RUNNING COSTS (first-hour audit S5, 2026-10-12), with the drone's data
/// registered: while it is docked its battery charges, at its dock's watts
/// but no faster than `spare_w`, the power the home could give it while away
/// (the ship's reactor where the home is tied to it, else the home's own day
/// average past its loads, `crafting::away::day_power_balance`; the
/// Simplified mode charges at the dock's rate whatever the home can spare).
/// A trip leaves only with a trip's charge, pays it and wears the drone, a
/// drone due for its service stays docked, and a Launch that was waiting for
/// the battery goes first. What the home gave the dock comes back in
/// `Away::drawn_wh`, for the machines' share of the same spare power.
///
/// Nothing here destroys anything: the wear only counts toward a service, and
/// the charge is the home's spare power.
pub fn advance_away(world: &mut hecs::World, data: &DataStore, secs: f64, spare_w: f64) -> Away {
    let mut away = Away::default();
    if secs <= 0.0 {
        return away;
    }
    let item_registry = data.get::<ItemRegistry>("item_registry");
    let mode = Mode::from_store(data);
    let (spec, mut unit) = in_use(data).unzip();
    // The dock's rate while away, W: what the home pays, and in all (Simplified
    // makes up the rest).
    let (paid_w, rate_w) = match &spec {
        Some(s) => {
            let paid = f64::from(s.charger_w).min(spare_w.max(0.0));
            (paid, if mode == Mode::Simplified { f64::from(s.charger_w) } else { paid })
        }
        None => (0.0, 0.0),
    };
    // Charge the docked battery for `span` seconds.
    let charge = |u: &mut DroneUnit, spec: &DroneSpec, span: f64, drawn: &mut f64| {
        if span <= 0.0 || rate_w <= 0.0 {
            return;
        }
        let added = (rate_w * span / 3600.0).min(f64::from((spec.pack_wh - u.pack_wh).max(0.0)));
        u.pack_wh = (u.pack_wh + added as f32).min(spec.pack_wh);
        *drawn += added * paid_w / rate_w;
    };
    let mut t = 0.0_f64;
    let first_drone = |world: &hecs::World| world.query::<(hecs::Entity, &Drone)>().iter().next().map(|(e, _)| e);
    'trips: for _ in 0..MAX_AWAY_TRIPS {
        let in_flight = first_drone(world);
        let drone_e = match in_flight {
            Some(e) => e,
            None => {
                // In a session the standing order relaunches the trip on the
                // next frame; here, at once. A Launch waiting for the battery
                // goes first.
                let held = unit.as_ref().and_then(|u| u.waiting_for.clone());
                let Some(target) = held.or_else(|| standing_order(data)) else { break };
                if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_mut()) {
                    // Worn out, or no water left to make its propellant of.
                    if u.stays_docked(spec, mode) || dry(world, spec, mode) {
                        break;
                    }
                    // Off: always charged, the time away included.
                    if mode == Mode::Off {
                        u.pack_wh = spec.pack_wh;
                    }
                    let need = f64::from((spec.trip_wh - u.pack_wh).max(0.0));
                    if need > 1e-3 {
                        if rate_w <= 0.0 {
                            break;
                        }
                        let wait = need * 3600.0 / rate_w;
                        if t + wait > secs {
                            break;
                        }
                        charge(u, spec, wait, &mut away.drawn_wh);
                        t += wait;
                    }
                }
                if !launch(world, data, &target) {
                    if let Some(u) = unit.as_mut() {
                        u.waiting_for = None;
                    }
                    break;
                }
                if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_mut()) {
                    pay_for_trip(world, spec, mode, u);
                    u.waiting_for = None;
                }
                match first_drone(world) {
                    Some(e) => e,
                    None => break,
                }
            }
        };
        // Step this drone phase by phase until it is home or the time is up.
        let delivered = loop {
            let Ok(d) = world.get::<&Drone>(drone_e).map(|d| (*d).clone()) else { break None };
            let left = f64::from((d.phase_duration(d.phase) - d.phase_time).max(0.0));
            if t + left > secs {
                if let Ok(mut live) = world.get::<&mut Drone>(drone_e) {
                    live.phase_time += (secs - t) as f32;
                }
                t = secs;
                break 'trips;
            }
            t += left;
            match d.phase {
                DronePhase::Outbound => {
                    let cargo = mine(world, data, &d.target, load_g(data, d.distance()));
                    if let Ok(mut live) = world.get::<&mut Drone>(drone_e) {
                        live.phase = DronePhase::Mining;
                        live.phase_time = 0.0;
                        live.cargo = cargo;
                    }
                }
                DronePhase::Mining => {
                    if let Ok(mut live) = world.get::<&mut Drone>(drone_e) {
                        live.phase = DronePhase::Returning;
                        live.phase_time = 0.0;
                    }
                }
                DronePhase::Returning | DronePhase::Done => {
                    deliver_haul(world, data, item_registry, d.home, &d.cargo);
                    let _ = world.despawn(drone_e);
                    break Some(d);
                }
            }
        };
        let Some(d) = delivered else {
            remove_mined_out(world);
            break;
        };
        if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_mut()) {
            tell_if_worn(data, spec, mode, u, item_registry);
        }
        if !d.cargo.iter().any(|(_, q)| *q > 0) {
            // An empty trip: the asteroid has no rock left, so every further
            // trip would come home empty too. It ends
            // the order, as in a session, rather than leaving the session one
            // more empty trip to fly on its first frame back.
            came_back_empty(world, data, &d.target);
            remove_mined_out(world);
            break;
        }
        remove_mined_out(world);
        away.hauls.push((t, d.cargo));
    }
    // The rest of the time at the dock charges the battery (a trip still in
    // the air carries its own, already paid).
    if let (Some(spec), Some(u)) = (spec.as_ref(), unit.as_mut()) {
        if first_drone(world).is_none() {
            charge(u, spec, secs - t, &mut away.drawn_wh);
        }
        keep_unit(data, spec, u);
    }
    away
}

/// What the drone did while the player was away (`advance_away`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Away {
    /// Each haul as (seconds into the time away, cargo).
    pub hauls: Vec<(f64, Vec<(String, u32)>)>,
    /// Watt-hours its dock took from the home (and through it the ship's bus) while away.
    pub drawn_wh: f64,
}

#[cfg(test)]
mod drone_tests {
    use super::*;
    use std::sync::Mutex;

    /// One hold of rock with no drone data: the shipped drone's.
    const LOAD: u32 = DEFAULT_LOAD_G;

    /// The shipped items and rock table, and the channel a Launch is written on.
    fn make_store() -> DataStore {
        let mut data = DataStore::new();
        let items = ItemRegistry::from_csv(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/items.csv"))).expect("items.csv");
        data.insert("item_registry", items);
        let book = RockBook::from_ron(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/asteroids/rock.ron"))).expect("rock.ron");
        data.insert(BOOK_KEY, book);
        data.insert("commission_drone", Mutex::new(Option::<String>::None));
        data
    }

    fn commission(data: &DataStore, target: &str) {
        *data.get::<Mutex<Option<String>>>("commission_drone").unwrap().lock().unwrap() = Some(target.to_string());
    }

    fn set_order(data: &mut DataStore, target: Option<&str>) {
        data.insert("auto_mine_order", Mutex::new(target.map(String::from)));
    }

    /// An asteroid of metal with `kg` of rock left, where the ship is.
    fn asteroid(id: &str, kg: f64) -> AsteroidBody {
        AsteroidBody { id: id.into(), name: format!("Asteroid {id}"), kind: "metallic".into(), diameter_m: 100.0, rock_t: kg / 1000.0, position: [0.0; 3] }
    }

    /// A world with one player, whose backpack is `player`'s.
    fn world_with(rocks: Vec<AsteroidBody>) -> (hecs::World, hecs::Entity) {
        let mut world = hecs::World::new();
        let player = world.spawn((Inventory::new(16), Controllable));
        for r in rocks {
            world.spawn((r,));
        }
        (world, player)
    }

    fn run(sys: &mut DroneSystem, world: &mut hecs::World, data: &DataStore, ticks: usize) {
        for _ in 0..ticks {
            sys.tick(world, 1.0, data);
        }
    }

    /// Grams of metallic rock in the player's backpack.
    fn rock_g(world: &hecs::World, player: hecs::Entity) -> u32 {
        world.get::<&Inventory>(player).unwrap().count_item("rock_metal_g")
    }

    fn flying(world: &hecs::World) -> usize {
        world.query::<&Drone>().iter().count()
    }

    /// Kilograms left of the asteroid `id`; None once it is gone.
    fn left_kg(world: &hecs::World, id: &str) -> Option<f64> {
        world.query::<&AsteroidBody>().iter().find(|a| a.id == id).map(|a| a.rock_t * 1000.0)
    }

    /// A TRIP BRINGS HOME A HOLD OF ROCK, BY WEIGHT (docs/design/ore-to-parts.md section 4.1): 85 kg of
    /// the kind the asteroid is made of, counted in grams, and the asteroid is that much lighter.
    ///
    /// Seen red 2026-12-22 with `AsteroidBody::take` leaving the rock where it was: "the asteroid is a
    /// load lighter" (left: Some(1000.0), right: Some(915.0)).
    #[test]
    fn a_trip_brings_home_a_hold_of_rock() {
        let data = make_store();
        let (mut world, player) = world_with(vec![asteroid("m", 1000.0), asteroid("other", 1000.0)]);
        let mut sys = DroneSystem::new();
        commission(&data, "m");
        sys.tick(&mut world, 1.0, &data);
        assert_eq!(flying(&world), 1, "the drone took off");
        run(&mut sys, &mut world, &data, 20);
        assert_eq!(rock_g(&world, player), 85_000, "one hold");
        assert_eq!(left_kg(&world, "m").map(f64::round), Some(915.0), "the asteroid is a load lighter");
        assert_eq!(left_kg(&world, "other"), Some(1000.0), "and only that one");
        assert_eq!(flying(&world), 0, "the drone is home");
    }

    /// The last trip brings what is left, and a mined-out asteroid is gone.
    #[test]
    fn the_last_trip_brings_what_is_left() {
        let data = make_store();
        let (mut world, player) = world_with(vec![asteroid("m", 30.0)]);
        commission(&data, "m");
        run(&mut DroneSystem::new(), &mut world, &data, 20);
        assert_eq!(rock_g(&world, player), 30_000);
        assert_eq!(left_kg(&world, "m"), None, "mined out and removed");
    }

    /// The drone unloads into HOME STORAGE when the home has storage (BUG-150,
    /// 2026-10-04): it is the store the home's automated machines are fed
    /// from, and the only one they draw on now, so a haul left in the
    /// backpack would never reach the refinery. The haul goes on the channel
    /// the main loop files into the Barn, as an automated machine's batch
    /// does; the backpack is untouched. Nobody's Mining is trained by it (2026-11-16).
    ///
    /// Seen red before the fix: "the haul is filed for home storage" (left:
    /// 0, right: 8): it landed in the backpack.
    #[test]
    fn the_drone_unloads_into_home_storage_when_the_home_has_it() {
        let mut data = make_store();
        data.insert("home_stock_outputs", Mutex::new(Vec::<(String, u32)>::new()));
        data.insert("xp_grants", Mutex::new(Vec::<crate::skills::SkillXPEvent>::new()));
        let (mut world, player) = world_with(vec![asteroid("m", 1000.0)]);
        commission(&data, "m");
        run(&mut DroneSystem::new(), &mut world, &data, 20);
        let filed = data.get::<Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap().clone();
        assert_eq!(filed, vec![("rock_metal_g".to_string(), LOAD)], "the haul is filed for home storage");
        assert_eq!(rock_g(&world, player), 0, "not into the backpack");
        // A drone left to run alone trains nobody (docs/design/skills.md: "a machine left to run
        // alone makes standard goods and trains nobody, which is why hand work stays worth doing";
        // the skills rung 2 builder flagged the grant, 2026-11-16). Seen red with the old grant:
        // "left: 8, right: 0".
        let grants = data.get::<Mutex<Vec<crate::skills::SkillXPEvent>>>("xp_grants").unwrap().lock().unwrap();
        assert!(!grants.iter().any(|e| e.skill_id == "mining"), "a drone's haul trains nobody's Mining");
    }

    /// Standing order (economy automation Phase 1, v0.663): with Keep mining on, the drone flies the
    /// same trip again after each delivery, with no further clicks. It lives at TICK level (2026-07-01),
    /// so it also starts by itself after a world reload lost the drone in the air: here no trip was
    /// ever commissioned.
    #[test]
    fn a_standing_order_keeps_the_drone_flying() {
        let mut data = make_store();
        set_order(&mut data, Some("m"));
        let (mut world, player) = world_with(vec![asteroid("m", 10_000.0)]);
        let mut sys = DroneSystem::new();
        run(&mut sys, &mut world, &data, 3);
        assert_eq!(flying(&world), 1, "the standing order alone launches a trip");
        run(&mut sys, &mut world, &data, 12);
        let first = rock_g(&world, player);
        assert!(first >= LOAD, "the first haul: {first} g");
        run(&mut sys, &mut world, &data, 25);
        assert!(rock_g(&world, player) > first, "a second haul without a click");
    }

    /// Review fix (2026-07-01): when the standing order's asteroid no longer exists (mined out and
    /// deleted), the order is CLEARED instead of relaunching a dead trip forever; and a Launch for an
    /// asteroid that is not there spends no trip.
    #[test]
    fn an_asteroid_that_is_gone_ends_the_order_and_launches_nothing() {
        let mut data = make_store();
        set_order(&mut data, Some("gone"));
        let (mut world, _) = world_with(vec![asteroid("m", 1000.0)]);
        let mut sys = DroneSystem::new();
        run(&mut sys, &mut world, &data, 3);
        assert_eq!(standing_order(&data), None, "a standing order aimed at a gone target must end");
        assert_eq!(flying(&world), 0, "nothing launched");
        commission(&data, "ghost");
        run(&mut sys, &mut world, &data, 1);
        assert_eq!(flying(&world), 0, "no drone for a missing target");
    }

    /// One drone per player: a second commission while one is in flight is ignored.
    #[test]
    fn one_drone_per_player() {
        let data = make_store();
        let (mut world, _) = world_with(vec![asteroid("m", 1000.0)]);
        let mut sys = DroneSystem::new();
        for _ in 0..2 {
            commission(&data, "m");
            sys.tick(&mut world, 1.0, &data);
        }
        assert_eq!(flying(&world), 1, "still exactly one drone");
    }

    /// A hauled load must never vanish because the backpack is full (operator
    /// field report 2026-07-04: a 36/36 seed-packed backpack silently ate an
    /// entire iron haul, add_item's overflow return was discarded, so the
    /// smelter starved while the player watched the drone "deliver"). Delivery
    /// now grows the inventory (dev-stock's ensure_slots pattern) and lands the
    /// remainder.
    #[test]
    fn delivery_grows_a_full_backpack_instead_of_losing_the_haul() {
        let data = make_store();
        let (mut world, player) = world_with(vec![asteroid("m", 1000.0)]);
        // A 2-slot inventory PACKED full (unstackable junk), like the seed-full backpack.
        let mut inv = Inventory::new(2);
        inv.add_item("hammer_0", 1, 1);
        inv.add_item("bandage_0", 1, 1);
        assert_eq!(inv.slots.iter().filter(|s| s.is_none()).count(), 0, "no free slot");
        *world.get::<&mut Inventory>(player).unwrap() = inv;
        commission(&data, "m");
        run(&mut DroneSystem::new(), &mut world, &data, 60);
        assert_eq!(rock_g(&world, player), LOAD, "the full haul landed: the backpack grew instead of eating it");
    }

    /// While the player is away the standing order keeps the drone flying, out of the asteroid's real
    /// rock and no more: 200 kg comes home as 85, 85 and 30, the mined-out asteroid is deleted and the
    /// order ends, all as a session would. Each haul carries the moment it landed. Seen red with
    /// `advance_away` returning at once (no hauls, no ore).
    #[test]
    fn a_standing_order_keeps_mining_while_away_until_the_asteroid_is_empty() {
        let mut data = make_store();
        set_order(&mut data, Some("m"));
        let (mut world, player) = world_with(vec![asteroid("m", 200.0)]);

        let hauls = advance_away(&mut world, &data, 8.0 * 3600.0, 0.0).hauls;

        let got: Vec<u32> = hauls.iter().map(|(_, c)| c.iter().map(|(_, q)| q).sum()).collect();
        assert_eq!(got, vec![85_000, 85_000, 30_000]);
        // A trip at the origin is 2 s out, 5 s mining, 2 s back.
        let times: Vec<f64> = hauls.iter().map(|(t, _)| *t).collect();
        assert_eq!(times, vec![9.0, 18.0, 27.0]);
        assert_eq!(rock_g(&world, player), 200_000);
        assert_eq!(left_kg(&world, "m"), None, "mined out and deleted");
        assert_eq!(standing_order(&data), None, "the order ended with its asteroid");
        assert_eq!(flying(&world), 0);
    }

    /// Without a standing order only the trip in flight comes home; a short
    /// absence leaves the next one in the air where the player finds it.
    /// Seen red with `advance_away` returning at once (no haul).
    #[test]
    fn the_trip_in_flight_finishes_and_the_next_is_left_in_the_air() {
        let mut data = make_store();
        set_order(&mut data, None);
        let (mut world, player) = world_with(vec![asteroid("m", 1000.0)]);
        commission(&data, "m");
        DroneSystem::new().tick(&mut world, 0.0, &data); // launched, 0 s into the trip

        let hauls = advance_away(&mut world, &data, 3600.0, 0.0).hauls;
        assert_eq!(hauls.len(), 1, "one trip, no order to send another");
        assert_eq!(rock_g(&world, player), LOAD);

        // With the order, 12 s away: one trip home (9 s), the next 3 s out.
        set_order(&mut data, Some("m"));
        let hauls = advance_away(&mut world, &data, 12.0, 0.0).hauls;
        assert_eq!(hauls.len(), 1);
        let (_, d) = world.query::<(hecs::Entity, &Drone)>().iter().next().map(|(e, d)| (e, d.clone())).expect("in the air");
        assert_eq!((d.phase, d.phase_time), (DronePhase::Mining, 1.0), "2 s out, then 1 s of mining");
        assert_eq!(d.cargo, vec![("rock_metal_g".to_string(), LOAD)], "its hold already filled");
    }

    /// KEEP MINING ENDS WHEN A TRIP COMES BACK EMPTY, and says so (first-hour
    /// audit 2026-10-04, Friction 5): the standing order used to relaunch an
    /// empty trip forever, so the drone was never home and the Keep mining box
    /// could not be reached from the Mining page. An asteroid is one kind of rock
    /// since 2026-12-22 and is gone when it is mined out, so a trip comes back
    /// empty only from a rock nobody can take: here one of a kind the rock table
    /// does not list (a mod's typing slip). In a session and while away.
    ///
    /// Seen red 2026-10-04 on the code before the fix: "the order ends when a
    /// trip comes back empty / left: Some((\"rock\", [(\"iron_ore_0\", 10)])) / right: None".
    #[test]
    fn an_empty_trip_ends_keep_mining_and_says_so() {
        for away in [false, true] {
            let mut data = make_store();
            crate::notices::register(&mut data);
            set_order(&mut data, Some("m"));
            let strange = AsteroidBody { kind: "cheese".into(), name: "Asteroid R-1".into(), ..asteroid("m", 1000.0) };
            let (mut world, player) = world_with(vec![strange]);
            let mut sys = DroneSystem::new();
            if away {
                assert!(advance_away(&mut world, &data, 3600.0, 0.0).hauls.is_empty());
            } else {
                run(&mut sys, &mut world, &data, 60);
            }
            assert_eq!(rock_g(&world, player), 0);
            let order = standing_order(&data);
            assert_eq!(order, None, "the order ends when a trip comes back empty / left: {order:?} / right: None");
            let notices = crate::notices::said(&data);
            assert!(
                notices.iter().any(|n| n.contains("came back empty") && n.contains("Asteroid R-1") && n.contains("Keep mining is off")),
                "the player is told why the drone stopped: {notices:?}"
            );
            run(&mut sys, &mut world, &data, 60);
            assert_eq!(flying(&world), 0, "no more empty trips");
        }
    }
}

/// The running costs (first-hour audit S5, 2026-10-12).
#[cfg(test)]
#[path = "mining_costs_tests.rs"]
mod costs_tests;
