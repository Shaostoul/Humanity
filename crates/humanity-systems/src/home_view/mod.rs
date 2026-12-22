//! THE HOME'S VIEW (companion play rung 1, 2026-11-28; docs/design/companion-play.md sections 4.2
//! and 11): the whole home in one small summary, built from what the systems already publish, for
//! the Your home page.
//!
//! WHY. The operator, 2026-11-24: "We also need to think of how players could do some gameplay
//! stuff in a non-3D game wise. Like tending to crops, equipment, or something else." The plan:
//! one host runs each home, and the 3D game and a panel on the desktop or the phone are both
//! windows onto it. This is what the panel reads. In rung 1 it is built from the world running on
//! this computer and drawn by the desktop's Your home page; in rung 6 the server builds the same
//! value from the home it hosts and sends it to a phone, so the type and its builder are the real
//! ones and only where the view comes from changes later.
//!
//! WHAT IT CARRIES, by section: each grow area (its crops, how many are ripe, when the next one
//! ripens, its water and health, the pests noticed there); the herd (the Home page's own
//! `animal_care::HerdRow`s); water (the tanks, the pumps, what is made and used); power (what is
//! made and used, the batteries, the generators, the ship's feed); air (the home's own and each
//! grow room's); home storage's totals; every automated machine with what it is doing; every switch
//! and thermostat, folded by type (rung 2: `home_actions::switch_folds`, the controls the one judge
//! accepts, so the page draws only those and a change to one moves the version); the drone;
//! and "Needs you in the world", the hand jobs (a ripe crop, an egg waiting, a generator to
//! refuel), each a line, never a button (section 3: the panel never does what needs a body).
//!
//! RULES IT KEEPS:
//! - **No English.** It is a contract the server will send (docs/crates/humanity-systems.md: this
//!   crate "speaks in word keys and arguments, never English"), so it carries ids, numbers and
//!   states, and the page says them in the person's language. Two exceptions, both data names or
//!   reused rows: the display names the data files give (a plant's, an item's, a recipe's), and the
//!   herd's rows, which `animal_care::herd_rows` makes in English for the Home page today (the
//!   systems' English is PRIORITIES TIER 0 NOW item 3's open work, and the page reuses those rows
//!   rather than redrawing them, as the plan asks).
//! - **Times are game-time instants** ("ripe at"), never countdowns, so a device turns them into
//!   "in 3 h 20 min" and ticks them itself: nothing has to be sent every second (section 4.2).
//! - **Like machines fold**: ten solar panels are one row with a count.
//! - **Numbers at the resolution a person reads them** (a watt, a tenth of a litre), so a view
//!   built again a second later with nothing a person could see changed is the SAME view, and its
//!   host keeps its version (`same_as`).
//! - **Small**: at most 16 KB of JSON for the shipped family homestead (the gate in
//!   engine/home_view_tests.rs; section 5's budget for one panel).
//!
//! WHAT IT DOES NOT DO. `build` reads only: it takes `&hecs::World` and writes nothing, so a
//! caller that wants every grow area brought up to now first (farm-clock rung 2: "What reads the
//! farm brings it up to now first") settles the farm before calling it, inside its own
//! home-storage window, because a settle can draw fertilizer from home storage
//! (engine/stock_piles.rs `settle_farm`). The engine does exactly that (engine/home_view.rs).
//! Which home this is (its start, household and plot) and which rules run now are the host's to
//! say, not the world's, so the host fills `home` and `rules` after `build`.
//!
//! No feature gate: the relay compiles it (`cargo check --features relay --no-default-features`),
//! beside `construction::shared`, the precedent for a contract both sides compile.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use humanity_core::ecs::components::{
    AirHandler, AutoRefine, Battery, BurnsFuels, CropInstance, Drone, DronePhase, MachineInstanceId, MachineType,
    PowerConsumer, PowerGenerator, SoilMemory, SolarPanel, WaterConsumer, WaterProducer, WaterTank, STAGE_DEAD,
};
use humanity_core::hot_reload::data_store::DataStore;

use crate::animal_care::HerdRow;
use crate::crafting::auto_lines::{self, AutoState};
use crate::farming::{self, PlantRegistry};

pub mod history;
pub mod tiles;

#[cfg(test)]
mod tests;

/// The cap on the view's JSON for the shipped family homestead, bytes (section 4.2): what one
/// panel is sent whole on opening, at most once per 30 s (section 5).
pub const JSON_CAP_BYTES: usize = 16 * 1024;

/// How many of home storage's items the view names (the most first); the rest are counted.
pub const STORAGE_TOP: usize = 8;

/// How many noticed pests a grow area names (the worst first).
pub const PESTS_PER_AREA: usize = 2;

/// Which rules the home runs by now (section 2): the full rules while its person is in the world,
/// the away rules while they are out of it (rung 3b), or held still (the world loaded and not
/// entered this session, BUG-253; or "Keep growing while away" off).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rules {
    #[default]
    Full,
    Away,
    Held,
}

/// Which home this is, as its host knows it: the start and household it was made from (starts.ron
/// ids) and its plot ("" for a home on no plot).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeIdent {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub start: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub household: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub plot: String,
}

/// The whole home, read only (the module notes).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeView {
    /// Goes up by one for every change a watcher would see; the host sets it (`same_as`).
    pub version: u64,
    /// The game clock the view is current to, game seconds (whole seconds).
    pub as_of: f64,
    /// The clock's speed, game seconds a real second, so a device ticks countdowns itself.
    pub time_speed: f32,
    pub rules: Rules,
    pub home: HomeIdent,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crops: Vec<GrowArea>,
    /// The display name of each plant the grow areas name (plants.csv id -> name), once each
    /// rather than once an area: a home with every grow machine planted has 91 areas.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub plant_names: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub herd: Vec<HerdRow>,
    pub water: Water,
    pub power: Power,
    pub air: Air,
    pub storage: Storage,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub machines: Vec<AutoMachine>,
    /// The machines with a switch or a thermostat, folded by type (rung 2: `home_actions`, the
    /// controls the judge accepts, so the page draws only those).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub switches: Vec<crate::home_actions::SwitchFold>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drone: Option<DroneView>,
    /// "Needs you in the world": the hand jobs waiting, each a line on the page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Need>,
}

/// One grow area (a crop's `tower_id`: a tower, a bed, a rack, a field; "" for hand-planted
/// crops in none) and its crops. Every grow machine of the home is one, planted or not (the
/// dashboard, rung D1, 2026-12-18): a tower's crops tagged with its design id ("nutrition", the
/// Garden panel's tower Plant button) count under the tower that owns that id, as the farm sows
/// them (`farming::sowing::places`). A ship's machine is not the home's, so its crops are left out.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GrowArea {
    pub area: String,
    /// The grow machine's type (data/machines/: "aeroponic_tower_nutrition", "grow_bed"), so the
    /// page groups like machines and names them; "" for crops in no machine of the home (planted
    /// by hand, or left from a home the save no longer has).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub machine: String,
    /// How many places it has to plant in (a tower's cups, a bed's plots, a rack's shelves); 0 when
    /// the farm does not say (crops in no machine, or a world not drawn yet).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub places: u32,
    /// What one place is called, as the farm calls it: "cup", "plot" or "shelf" (the page says it
    /// in words); "" with `places` 0.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    /// The plant most of its living crops are (plants.csv id; its name is in `plant_names`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub plant: String,
    /// How many other plants grow there besides `plant`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub others: u32,
    /// Living crops.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub crops: u32,
    /// Crops at their last stage: ripe, or bearing between picks.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ripe: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub dead: u32,
    /// Living crops short of water that nothing waters automatically.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub thirsty: u32,
    /// When the next crop that is not ripe yet ripens at its present health, game seconds
    /// (`farming::outlook::ripe_in_game_s`); None when none is growing toward it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_ripe_at: Option<f64>,
    /// The living crops' mean health and mean water level, whole percent (0 to 100).
    pub health: u8,
    pub water: u8,
    /// Nothing waters it automatically (`farming::outlook::WaterSupply::holds` holds it at no
    /// level over the stress line): a hand job. The usual case, irrigated, is left out of the
    /// JSON (every area of a fully planted home carried `"irrigated":true`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub by_hand: bool,
    /// An outdoor field (the weather's air and rain).
    #[serde(default, skip_serializing_if = "is_false")]
    pub outdoors: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pests: Vec<PestSeen>,
}

/// A pest noticed in a grow area (the garden told the person of it): its id, name and how bad it
/// is, 0 to 1.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PestSeen {
    pub pest: String,
    pub name: String,
    pub level: f32,
}

/// The home's water (PlumbingSystem's `WaterStatus`, and its machines folded by type).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Water {
    pub stored_l: f32,
    pub capacity_l: f32,
    pub making_lpm: f32,
    pub using_lpm: f32,
    /// Days the stored water meets what is used now with nothing made.
    pub days_left: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tanks: Vec<TankFold>,
    /// The machines that bring water into the home (a well pump), by type: a producer the plumbing
    /// counts that is no tank, no air handler and draws no water itself.
    ///
    /// Until 2026-11-28 (BUG-428) this listed every machine PlumbingSystem counts as a producer:
    /// the air handlers' condensate lines (their coils, "0.0 L a minute" while nothing condenses),
    /// the cistern's own rain inlet and the water heater, which heats the water it draws and makes
    /// none. Those go where they are true: the coils in `from_air`, a tank's inlet on its tank's
    /// fold, and the heater in `treats` (its draw and its output both count in plumbing's totals,
    /// so they cancel in `making_lpm` against `using_lpm`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub makers: Vec<MakerFold>,
    /// The machines that draw water and send it on changed (a water heater heats it), by type,
    /// with the litres a minute through the running ones. They make none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub treats: Vec<MakerFold>,
    /// The air handlers by type: the water their cold coils condense out of the air and send back
    /// to the tanks (systems::life_support sets each one's litres a minute). Not made: given back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub from_air: Vec<MakerFold>,
}

/// Tanks of one machine type: how many, and their litres together.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TankFold {
    pub machine: String,
    pub count: u32,
    pub litres: f32,
    pub capacity_l: f32,
    /// What flows into these tanks from outside the home's plumbing, litres a minute: a cistern's
    /// rain inlet (its data's water out port), which PlumbingSystem counts as made.
    #[serde(default, skip_serializing_if = "no_flow")]
    pub inflow_lpm: f32,
}

fn no_flow(x: &f32) -> bool {
    *x == 0.0
}

/// Water makers of one machine type: how many, how many are running (powered, or needing no
/// power), and what the running ones make, litres a minute.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MakerFold {
    pub machine: String,
    pub count: u32,
    pub running: u32,
    pub lpm: f32,
}

/// The home's power (ElectricalSystem's `PowerStatus`, and its machines folded by type).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Power {
    pub making_w: f32,
    pub using_w: f32,
    pub balance_w: f32,
    pub battery_wh: f32,
    pub battery_capacity_wh: f32,
    /// Hours the stored charge runs what is used now with nothing made.
    pub hours_left: f32,
    /// The ship's reactor feed, when some island of the home is tied to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship: Option<ShipFeed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generators: Vec<GeneratorFold>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub batteries: Vec<BatteryFold>,
}

/// What the home takes from the ship's reactor and gives back, now (W) and in all (kWh).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShipFeed {
    pub drawn_w: f32,
    pub returned_w: f32,
    pub drawn_kwh: f32,
    pub returned_kwh: f32,
}

/// Generators of one machine type: how many, how many run now, what they make now (W), whether
/// they are solar or burn fuel, the fuel units in their drums together, and how many have a dry
/// drum (a hand job: refuelling).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GeneratorFold {
    pub machine: String,
    pub count: u32,
    pub running: u32,
    pub watts: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub solar: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub fuelled: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fuel_units: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub dry: u32,
}

/// Batteries of one machine type: how many, and their charge and capacity together, Wh.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BatteryFold {
    pub machine: String,
    pub count: u32,
    pub charge_wh: f32,
    pub capacity_wh: f32,
}

/// The home's air: its own (AtmosphereSystem's `AirStatus`; `known` false when the home has no
/// air space of its own, as a Cabin on the ship's ventilation) and each grow room's and tent's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Air {
    pub known: bool,
    pub o2_pct: f32,
    pub co2_pct: f32,
    pub pressure_atm: f32,
    pub temp_c: f32,
    pub breathable: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<RoomAirView>,
}

/// One grow room's or tent's own air (farming::humidity): its relative humidity (percent), its
/// carbon dioxide where the game tracks it (ppm) and its temperature (C).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RoomAirView {
    pub id: String,
    pub name: String,
    pub rh_pct: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub co2_ppm: Option<f32>,
    pub temp_c: f32,
    /// A tent inside a room (a fruiting tent), not a room of the home.
    #[serde(default, skip_serializing_if = "is_false")]
    pub tent: bool,
}

/// Home storage's totals (the "home_stock" counts the systems draw on): how many kinds of thing,
/// how many things, and the most-held items by name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Storage {
    pub kinds: u32,
    pub items: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub top: Vec<StoredItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StoredItem {
    pub item: String,
    pub name: String,
    pub count: u32,
}

/// Automated machines (AutoRefine) of one type running one recipe with one keep target, in one
/// state: their instance ids (the count is how many), and what they are doing as the crafting tick
/// reported it (`crafting::auto_lines`); None when the tick has not reported them (the world held,
/// or not ticked yet).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AutoMachine {
    pub ids: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub machine: String,
    pub recipe: String,
    pub recipe_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<AutoState>,
    /// What it is on now, where that is not `recipe`: the rock the refinery took, a thing on its list.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub doing: String,
    /// Its list (`home_actions::Act::Order`): each recipe, its name, and how many are still to be made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub list: Vec<Listed>,
}

/// One line of a machine's list.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Listed {
    pub recipe: String,
    pub name: String,
    pub left: u32,
}

/// Where the mining drone is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DronePhaseView {
    #[default]
    Docked,
    Outbound,
    Mining,
    Returning,
}

/// The mining drone: where it is, the asteroid it is on (or for), when it is back (game seconds),
/// what it carries of its hold, its battery (percent), the trips before its service, its "Keep
/// mining" order and a launch waiting for its battery.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DroneView {
    pub phase: DronePhaseView,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back_at: Option<f64>,
    /// Grams of rock in its hold, and what the hold carries.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cargo: u32,
    pub capacity: u32,
    pub pack_pct: f32,
    pub trips_left: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_mining: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_launch: Option<String>,
}

/// One hand job waiting (section 3: "Needs you in the world"), a line on the page, never a button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "need", rename_all = "snake_case")]
pub enum Need {
    /// `count` crops ripe in grow area `area`.
    Harvest { area: String, count: u32 },
    /// `count` crops thirsty in `area` that nothing waters automatically.
    Water { area: String, count: u32 },
    /// A pest noticed in `area`, to treat by hand.
    Pest { area: String, pest: String, name: String },
    /// `count` animals of `kind` with their product ready to collect (eggs, milk, wool).
    Collect { kind: String, count: u32 },
    /// `count` animals that need care (hungry, thirsty, sick).
    AnimalCare { count: u32 },
    /// `count` generators of type `machine` with a dry drum, to refuel by hand.
    Refuel { machine: String, count: u32 },
}

impl HomeView {
    /// The same home as `other` as a person would see it: everything but the version and the
    /// clock the view is current to. The host keeps the version while this holds.
    pub fn same_as(&self, other: &HomeView) -> bool {
        let strip = |v: &HomeView| HomeView { version: 0, as_of: 0.0, ..v.clone() };
        strip(self) == strip(other)
    }

    /// The version a view just built takes, given the one shown before it: the same number while
    /// nothing a person would see changed, the next one when something did (the first view is 1).
    pub fn next_version(kept: Option<&HomeView>, built: &HomeView) -> u64 {
        match kept {
            Some(k) if k.same_as(built) => k.version,
            Some(k) => k.version + 1,
            None => 1,
        }
    }

    /// The view as JSON, the shape a server sends (rung 6).
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// Build the home's view from the world and the DataStore at game time `now` (the module notes:
/// it reads only; settle the farm first for grow areas exactly at now).
pub fn build(world: &hecs::World, data: &DataStore, now: f64) -> HomeView {
    let (_, time_speed) = farming::outlook::clock(data);
    let crops = crops(world, data, now);
    let plants = data.get::<PlantRegistry>("plant_registry");
    let plant_names: BTreeMap<String, String> = crops
        .iter()
        .filter(|a| !a.plant.is_empty())
        .map(|a| (a.plant.clone(), plants.and_then(|p| p.get(&a.plant)).map_or_else(|| a.plant.clone(), |d| d.name.clone())))
        .collect();
    let herd = crate::animal_care::herd_rows(world, data);
    let power = power(world, data);
    let needs = needs(&crops, &herd, &power);
    HomeView {
        version: 0,
        as_of: now.floor(),
        time_speed: r2(time_speed),
        rules: Rules::Full,
        home: HomeIdent::default(),
        crops,
        plant_names,
        herd,
        water: water(world, data),
        power,
        air: air(world, data),
        storage: storage(data),
        machines: machines(world, data),
        switches: crate::home_actions::switch_folds(world),
        drone: drone(world, data, now),
        needs,
    }
}

// ── The sections ────────────────────────────────────────────────────────────────────────────

/// Each grow machine of the home, planted or not, and each other tag its crops carry, in natural
/// order (`natural_order`).
fn crops(world: &hecs::World, data: &DataStore, now: f64) -> Vec<GrowArea> {
    let grow = HomeGrow::read(world, data);
    let plants = data.get::<PlantRegistry>("plant_registry");
    let supply = farming::outlook::WaterSupply::now(world, data);
    let pest_data = data.get::<farming::pests::PestData>("garden_pests");
    let outdoors: Vec<String> = data
        .get::<Vec<farming::lighting::GrowPlot>>("grow_plots")
        .map(|plots| plots.iter().filter(|p| p.outdoors).flat_map(|p| std::iter::once(p.id.clone()).chain(p.aliases.iter().cloned())).collect())
        .unwrap_or_default();
    // (area) -> (the area, the living crops' health and water summed, crops by plant)
    let mut areas: BTreeMap<String, (GrowArea, f64, f64, BTreeMap<String, u32>)> = BTreeMap::new();
    for p in &grow.places {
        let a = GrowArea { area: p.id.clone(), machine: p.machine.clone(), places: p.places, unit: p.unit.to_string(), ..Default::default() };
        areas.insert(p.id.clone(), (a, 0.0, 0.0, BTreeMap::new()));
    }
    for crop in world.query::<&CropInstance>().iter() {
        let Some(tag) = grow.area_of(crop.tower_id.as_deref()) else { continue };
        let machine = grow.machine_of(&tag);
        let entry = areas.entry(tag.clone()).or_insert_with(|| (GrowArea { area: tag.clone(), machine, ..Default::default() }, 0.0, 0.0, BTreeMap::new()));
        let a = &mut entry.0;
        if crop.growth_stage == STAGE_DEAD {
            a.dead += 1;
            continue;
        }
        a.crops += 1;
        entry.1 += f64::from(crop.health);
        entry.2 += f64::from(crop.water_level);
        *entry.3.entry(crop.crop_def_id.clone()).or_insert(0) += 1;
        let def = plants.and_then(|p| p.get(&crop.crop_def_id));
        match def {
            Some(d) if crop.growth_stage == d.last_stage() => a.ripe += 1,
            Some(d) => {
                let at = (now + farming::outlook::ripe_in_game_s(crop, d, now)).ceil();
                a.next_ripe_at = Some(a.next_ripe_at.map_or(at, |t| t.min(at)));
            }
            None => {}
        }
        // As the Garden card judges it (outlook::outlook): watered when the irrigation holds the
        // area at or above the stress line, else thirsty below it.
        let held = supply.holds(crop.tower_id.as_deref()).is_some_and(|l| l >= farming::WATER_STRESS_THRESHOLD);
        if !held && crop.water_level < farming::WATER_STRESS_THRESHOLD {
            a.thirsty += 1;
        }
    }
    let soil_pests = world.query::<&SoilMemory>().iter().next().map(|m| m.pests.clone()).unwrap_or_default();
    let mut out: Vec<GrowArea> = areas
        .into_values()
        .map(|(mut a, health, water, by_plant)| {
            if a.crops > 0 {
                a.health = pct(health / f64::from(a.crops) / 100.0);
                a.water = pct(water / f64::from(a.crops));
            }
            let mut by: Vec<(String, u32)> = by_plant.into_iter().collect();
            by.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
            if let Some((plant, _)) = by.first() {
                a.plant = plant.clone();
            }
            a.others = by.len().saturating_sub(1) as u32;
            a.by_hand = a.crops > 0 && !supply.holds(Some(a.area.as_str()).filter(|s| !s.is_empty())).is_some_and(|l| l >= farming::WATER_STRESS_THRESHOLD);
            a.outdoors = farming::is_field_area(&a.area) || outdoors.iter().any(|o| o == &a.area);
            if let (Some(pd), Some(ap)) = (pest_data, soil_pests.get(&a.area)) {
                let mut seen: Vec<PestSeen> = ap
                    .pressure
                    .iter()
                    .filter(|(_, s)| s.told)
                    .filter_map(|(id, s)| pd.pest(id).map(|p| PestSeen { pest: id.clone(), name: p.name.clone(), level: r2(s.level as f32) }))
                    .collect();
                seen.sort_by(|x, y| y.level.total_cmp(&x.level).then_with(|| x.pest.cmp(&y.pest)));
                seen.truncate(PESTS_PER_AREA);
                a.pests = seen;
            }
            a
        })
        .collect();
    out.sort_by(|x, y| natural_order(&x.area, &y.area));
    out
}

/// The ids of the ship's own machines in the world (`ship_power::ShipMachine`): a grow machine of
/// the ship's Commons is the ship's, so its crops are not the home's (the operator's screenshot of
/// 2026-12-18 listed the Commons' towers and racks as "Apothecary tower" twice and "Variety tower").
pub fn ship_machine_ids(world: &hecs::World) -> HashSet<String> {
    world.query::<&MachineInstanceId>().with::<&crate::ship_power::ShipMachine>().iter().map(|id| id.0.clone()).collect()
}

/// Ids in the order a person counts them: the runs of digits compared as numbers, so "tower_2"
/// comes before "tower_10" (a text sort put `ntower_10` before `ntower_2`), and "" (crops in no
/// machine) last.
pub fn natural_order(a: &str, b: &str) -> Ordering {
    match (a.is_empty(), b.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    let (mut x, mut y) = (a.as_bytes(), b.as_bytes());
    loop {
        match (x.first(), y.first()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(cx), Some(cy)) if cx.is_ascii_digit() && cy.is_ascii_digit() => {
                let nx = x.iter().take_while(|c| c.is_ascii_digit()).count();
                let ny = y.iter().take_while(|c| c.is_ascii_digit()).count();
                // Compared as numbers without parsing (a run may be longer than any integer): the
                // leading zeros dropped, then the longer run is the bigger number, then digit by digit.
                let tx: &[u8] = { let r = &x[..nx]; &r[r.iter().take_while(|c| **c == b'0').count().min(nx - 1)..] };
                let ty: &[u8] = { let r = &y[..ny]; &r[r.iter().take_while(|c| **c == b'0').count().min(ny - 1)..] };
                let o = tx.len().cmp(&ty.len()).then_with(|| tx.cmp(ty));
                if o != Ordering::Equal {
                    return o;
                }
                x = &x[nx..];
                y = &y[ny..];
            }
            (Some(cx), Some(cy)) => {
                if cx != cy {
                    return cx.cmp(cy);
                }
                x = &x[1..];
                y = &y[1..];
            }
        }
    }
}

/// One grow machine of the home as the farm sows it: its instance id, its type, how many places it
/// has and what one is called.
#[derive(Debug, Clone, PartialEq)]
struct HomePlace {
    id: String,
    machine: String,
    places: u32,
    unit: &'static str,
}

/// The home's grow machines and how a crop's tag finds its machine, read once per build.
struct HomeGrow {
    places: Vec<HomePlace>,
    /// Every tag a crop of the home may carry -> its area: a machine's own id, and a tower design's
    /// id for the tower that owns it (the first listing it, `farming::sowing::places`).
    to_area: HashMap<String, String>,
    /// The ship's machines' ids: their crops are the ship's.
    ship: HashSet<String>,
    /// Every machine in the world by id -> its type, for a tag the farm has not published a plot
    /// for (a world not drawn yet, a headless one).
    types: HashMap<String, String>,
}

impl HomeGrow {
    fn read(world: &hecs::World, data: &DataStore) -> Self {
        let mut ship = ship_machine_ids(world);
        let types: HashMap<String, String> =
            world.query::<(&MachineInstanceId, &MachineType)>().iter().map(|(id, mt)| (id.0.clone(), mt.0.clone())).collect();
        let plots: &[farming::lighting::GrowPlot] = data.get::<Vec<farming::lighting::GrowPlot>>("grow_plots").map(Vec::as_slice).unwrap_or(&[]);
        let instances = data.get::<HashMap<String, Vec<(String, u32)>>>("grow_instances");
        // The grow media are read when there are plots to match (the farm reads them per sowing the
        // same way, farming::sowing): a small file, read at most once a second while the page shows.
        let media = if plots.is_empty() { Vec::new() } else { crate::grow_machines::load_grow_media(&humanity_core::storage::data_dir()) };
        let of_instance: HashMap<&str, &str> =
            instances.into_iter().flatten().flat_map(|(ty, list)| list.iter().map(move |(id, _)| (id.as_str(), ty.as_str()))).collect();
        let mut places = Vec::new();
        let mut to_area = HashMap::new();
        for p in farming::sowing::places(plots, instances, &media) {
            let id = p.also.clone().unwrap_or_else(|| p.tag.clone());
            if ship.contains(&id) {
                // A tower design's id the ship's tower owns is the ship's too.
                ship.insert(p.tag.clone());
                continue;
            }
            // A bed's type is the farm's own list; a tower is not on it, so its type is the world's,
            // or its design's ("aeroponic_tower_" and the design id, as the engine names the type).
            let design = || plots.iter().find(|q| q.id == id).and_then(|q| q.aliases.first()).map(|a| format!("aeroponic_tower_{a}"));
            let machine = of_instance.get(id.as_str()).map(|t| t.to_string()).or_else(|| types.get(&id).cloned()).or_else(design).unwrap_or_default();
            to_area.insert(p.tag.clone(), id.clone());
            to_area.insert(id.clone(), id.clone());
            places.push(HomePlace { id, machine, places: p.capacity, unit: p.unit });
        }
        Self { places, to_area, ship, types }
    }

    /// The area a crop tagged `tag` counts under; None for a ship's machine's crop.
    fn area_of(&self, tag: Option<&str>) -> Option<String> {
        let tag = tag.unwrap_or("");
        if self.ship.contains(tag) {
            return None;
        }
        Some(self.to_area.get(tag).cloned().unwrap_or_else(|| tag.to_string()))
    }

    /// The machine type of area `area`, "" for one that is no machine in the world.
    fn machine_of(&self, area: &str) -> String {
        self.places.iter().find(|p| p.id == area).map(|p| p.machine.clone()).or_else(|| self.types.get(area).cloned()).unwrap_or_default()
    }
}

/// The machine type of an entity, or "" for one with none.
fn type_of(mt: Option<&MachineType>) -> String {
    mt.map(|m| m.0.clone()).unwrap_or_default()
}

fn water(world: &hecs::World, data: &DataStore) -> Water {
    let mut w = Water::default();
    if let Some(ws) = data.get::<Mutex<crate::plumbing::WaterStatus>>("water_status").and_then(|m| m.lock().ok().map(|s| *s)) {
        w.stored_l = r1(ws.stored_l);
        w.capacity_l = r1(ws.capacity_l);
        w.making_lpm = r2(ws.production_lpm);
        w.using_lpm = r2(ws.demand_lpm);
        w.days_left = r1(ws.days_autonomy);
    }
    let mut tanks: BTreeMap<String, TankFold> = BTreeMap::new();
    for (tank, mt) in world.query::<(&WaterTank, Option<&MachineType>)>().iter() {
        let t = type_of(mt);
        let f = tanks.entry(t.clone()).or_insert_with(|| TankFold { machine: t, ..Default::default() });
        f.count += 1;
        f.litres += tank.liters;
        f.capacity_l += tank.capacity_l;
    }
    // Every producer PlumbingSystem counts, sorted by what it truly is (BUG-428): an air handler's
    // condensate is water given back from the air, a tank's own inlet is water arriving into that
    // tank, a machine that also draws water (a heater) changes water and makes none, and what is
    // left brings water into the home.
    let mut makers: BTreeMap<String, MakerFold> = BTreeMap::new();
    let mut from_air: BTreeMap<String, MakerFold> = BTreeMap::new();
    let mut treats: BTreeMap<String, MakerFold> = BTreeMap::new();
    for (wp, pc, mt, coil, tank, draws) in world
        .query::<(&WaterProducer, Option<&PowerConsumer>, Option<&MachineType>, Option<&AirHandler>, Option<&WaterTank>, Option<&WaterConsumer>)>()
        .iter()
    {
        let t = type_of(mt);
        let running = !wp.needs_power || pc.is_some_and(|p| p.enabled);
        if tank.is_some() {
            if running {
                if let Some(f) = tanks.get_mut(&t) {
                    f.inflow_lpm += wp.lpm;
                }
            }
            continue;
        }
        let into = if coil.is_some() {
            &mut from_air
        } else if draws.is_some() {
            &mut treats
        } else {
            &mut makers
        };
        let f = into.entry(t.clone()).or_insert_with(|| MakerFold { machine: t, ..Default::default() });
        f.count += 1;
        if running {
            f.running += 1;
            f.lpm += wp.lpm;
        }
    }
    w.tanks = tanks
        .into_values()
        .map(|mut f| {
            f.litres = r1(f.litres);
            f.capacity_l = r1(f.capacity_l);
            f.inflow_lpm = if f.inflow_lpm > 0.0 { r2(f.inflow_lpm).max(0.01) } else { 0.0 };
            f
        })
        .collect();
    let fold = |m: BTreeMap<String, MakerFold>| {
        m.into_values()
            .map(|mut f| {
                // A trickle under a hundredth of a litre a minute is still water coming: kept as
                // the least the page shows, so only a coil condensing nothing reads as none.
                f.lpm = if f.lpm > 0.0 { r2(f.lpm).max(0.01) } else { 0.0 };
                f
            })
            .collect()
    };
    w.makers = fold(makers);
    w.from_air = fold(from_air);
    w.treats = fold(treats);
    w
}

fn power(world: &hecs::World, data: &DataStore) -> Power {
    let mut p = Power::default();
    if let Some(ps) = data.get::<Mutex<crate::electrical::PowerStatus>>("power_status").and_then(|m| m.lock().ok().map(|s| *s)) {
        p.making_w = r0(ps.generation);
        p.using_w = r0(ps.consumption);
        p.balance_w = r0(ps.balance);
        p.battery_wh = r0(ps.battery_wh);
        p.battery_capacity_wh = r0(ps.battery_capacity_wh);
        p.hours_left = r1(ps.autonomy_hours);
        if ps.ship.fed {
            p.ship = Some(ShipFeed {
                drawn_w: r0(ps.ship.drawn_w),
                returned_w: r0(ps.ship.returned_w),
                drawn_kwh: r1((ps.ship.drawn_wh / 1000.0) as f32),
                returned_kwh: r1((ps.ship.returned_wh / 1000.0) as f32),
            });
        }
    }
    let mut gens: BTreeMap<String, GeneratorFold> = BTreeMap::new();
    for (g, solar, burns, drum, mt) in world
        .query::<(&PowerGenerator, Option<&SolarPanel>, Option<&BurnsFuels>, Option<&crate::inventory::containers::Container>, Option<&MachineType>)>()
        .iter()
    {
        let t = type_of(mt);
        let f = gens.entry(t.clone()).or_insert_with(|| GeneratorFold { machine: t, ..Default::default() });
        f.count += 1;
        f.solar |= solar.is_some();
        let fuelled = g.fuel_per_second > 0.0;
        f.fuelled |= fuelled;
        // A solar panel is always "active" and makes what the sun gives it; a genset runs only
        // while the ElectricalSystem has it on.
        let runs = g.active && g.output_watts > 0.0;
        if runs {
            f.running += 1;
            f.watts += g.output_watts;
        }
        if fuelled {
            // Fuel in its drum that it burns (an empty drum, or one holding anything else, runs
            // nothing: electrical.rs).
            let units = drum
                .filter(|c| c.current_content_item.as_deref().is_some_and(|i| burns.is_some_and(|b| b.0.iter().any(|fuel| fuel == i))))
                .map_or(0, |c| c.current_qty);
            f.fuel_units += units;
            if units == 0 {
                f.dry += 1;
            }
        }
    }
    p.generators = gens
        .into_values()
        .map(|mut f| {
            f.watts = r0(f.watts);
            f
        })
        .collect();
    let mut bats: BTreeMap<String, BatteryFold> = BTreeMap::new();
    for (b, mt) in world.query::<(&Battery, Option<&MachineType>)>().iter() {
        let t = type_of(mt);
        let f = bats.entry(t.clone()).or_insert_with(|| BatteryFold { machine: t, ..Default::default() });
        f.count += 1;
        f.charge_wh += b.charge_wh;
        f.capacity_wh += b.capacity_wh;
    }
    p.batteries = bats
        .into_values()
        .map(|mut f| {
            f.charge_wh = r0(f.charge_wh);
            f.capacity_wh = r0(f.capacity_wh);
            f
        })
        .collect();
    p
}

fn air(world: &hecs::World, data: &DataStore) -> Air {
    let mut a = Air::default();
    let home = world.query::<&crate::atmosphere::HomeAir>().iter().next().is_some();
    if let Some(s) = data.get::<Mutex<crate::atmosphere::AirStatus>>("air_status").and_then(|m| m.lock().ok().map(|s| *s)) {
        a.known = home && s.pressure_atm > 0.0;
        a.o2_pct = r1(s.o2_pct);
        a.co2_pct = r2(s.co2_pct);
        a.pressure_atm = r2(s.pressure_atm);
        a.temp_c = r1(s.temp_c);
        a.breathable = s.breathable;
    }
    let Some(d) = data.get::<farming::humidity::HumidityData>(farming::humidity::DATA_KEY) else { return a };
    let state: HashMap<String, humanity_core::ecs::components::RoomAir> = world.query::<&SoilMemory>().iter().next().map(|m| m.rooms.clone()).unwrap_or_default();
    let map = farming::humidity::AirMap::new(world, data, d);
    // (Not the rooms open to the ring: that air is the ring's, on the Colony page.)
    for (i, room) in map.rooms.iter().enumerate().filter(|(_, r)| !r.open) {
        let Some(st) = state.get(&room.id) else { continue };
        let t = farming::humidity::room_temp_at(d, st.warmed_k);
        a.rooms.push(RoomAirView {
            id: room.id.clone(),
            name: room.name.clone(),
            rh_pct: r0((d.rh_of(st.vapour_g_m3, t).min(1.0) * 100.0) as f32),
            co2_ppm: (st.co2_g_m3 > 0.0).then(|| r0(crate::life_support::co2_ppm(d, st.co2_g_m3, t) as f32)),
            temp_c: r1(t as f32),
            tent: !map.is_root(i),
        });
    }
    a
}

fn storage(data: &DataStore) -> Storage {
    let Some(stock) = data.get::<Mutex<HashMap<String, u32>>>("home_stock").and_then(|m| m.lock().ok().map(|s| s.clone())) else {
        return Storage::default();
    };
    let items = data.get::<crate::inventory::ItemRegistry>("item_registry");
    let mut held: Vec<(String, u32)> = stock.into_iter().filter(|(_, n)| *n > 0).collect();
    held.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
    Storage {
        kinds: held.len() as u32,
        items: held.iter().map(|(_, n)| *n).sum(),
        top: held
            .iter()
            .take(STORAGE_TOP)
            .map(|(id, n)| StoredItem { item: id.clone(), name: items.and_then(|r| r.items.get(id)).map_or_else(|| id.clone(), |d| d.name.clone()), count: *n })
            .collect(),
    }
}

/// The home's automated machines, like ones together: for the view, and each step for the pages that
/// set them (`GuiState.homes.makers`).
pub fn machines(world: &hecs::World, data: &DataStore) -> Vec<AutoMachine> {
    let recipes = data.get::<crate::crafting::RecipeRegistry>("recipe_registry");
    let lines = auto_lines::lines(data);
    let mut lists = crate::home_actions::orders(data);
    let named = |id: &str| recipes.and_then(|r| r.running(id)).map_or_else(|| id.to_string(), |r| r.name.clone());
    let mut out: Vec<AutoMachine> = Vec::new();
    // The home's own machines only: the page sets these (rung 2), and the ship's are not the home's
    // (`home_actions::home_machine`).
    let mut rows: Vec<(String, AutoMachine)> = world
        .query::<(hecs::Entity, (&AutoRefine, Option<&MachineInstanceId>, Option<&MachineType>))>()
        .without::<&crate::ship_power::ShipMachine>()
        .iter()
        .map(|(_e, (auto, id, mt))| {
            let id = id.map(|i| i.0.clone()).unwrap_or_default();
            let line = lines.iter().find(|l| !id.is_empty() && l.machine.as_deref() == Some(id.as_str()));
            let recipe_name = named(&auto.recipe_id);
            let doing = line.map(|l| l.recipe_name.clone()).filter(|n| *n != recipe_name).unwrap_or_default();
            let list = lists.remove(&id).unwrap_or_default().into_iter().map(|o| Listed { name: named(&o.recipe), recipe: o.recipe, left: o.left }).collect();
            let row = AutoMachine { machine: type_of(mt), recipe: auto.recipe_id.clone(), recipe_name, keep: auto.keep, state: line.map(|l| l.state.clone()), doing, list, ..Default::default() };
            (id, row)
        })
        .collect();
    rows.sort_by(|x, y| x.0.cmp(&y.0));
    for (id, row) in rows {
        // Like machines fold: the same in everything but their ids. One with a list is a row of its own,
        // for a list is one machine's.
        match out.iter_mut().find(|f| f.list.is_empty() && AutoMachine { ids: Vec::new(), ..(**f).clone() } == row) {
            Some(f) => f.ids.push(id),
            None => out.push(AutoMachine { ids: vec![id], ..row }),
        }
    }
    out
}

fn drone(world: &hecs::World, data: &DataStore, now: f64) -> Option<DroneView> {
    let readout = crate::mining::readout(data);
    let flying = world.query::<&Drone>().iter().next().map(|d| d.clone());
    if readout.is_none() && flying.is_none() {
        return None;
    }
    // What it can bring home from where it is going; from no distance at all, the hold.
    let km = flying.as_ref().map_or(0.0, |d| d.distance());
    let mut v = DroneView { capacity: crate::mining::load_g(data, km), ..Default::default() };
    if let Some(r) = &readout {
        v.pack_pct = if r.pack_capacity_wh > 0.0 { r0((r.pack_wh / r.pack_capacity_wh * 100.0).clamp(0.0, 100.0)) } else { 100.0 };
        v.trips_left = r.trips_left;
        v.held_launch = r.held_target.clone();
    }
    v.keep_mining = crate::mining::standing_order(data);
    if let Some(d) = flying {
        v.phase = match d.phase {
            DronePhase::Outbound => DronePhaseView::Outbound,
            DronePhase::Mining => DronePhaseView::Mining,
            DronePhase::Returning => DronePhaseView::Returning,
            DronePhase::Done => DronePhaseView::Docked,
        };
        v.target = d.target.clone();
        v.cargo = d.cargo_total();
        // What is left of this phase, then the phases after it (the trip's own times, game seconds).
        let left = (d.phase_duration(d.phase) - d.phase_time).max(0.0);
        let after = match d.phase {
            DronePhase::Outbound => d.phase_duration(DronePhase::Mining) + d.phase_duration(DronePhase::Returning),
            DronePhase::Mining => d.phase_duration(DronePhase::Returning),
            _ => 0.0,
        };
        if v.phase != DronePhaseView::Docked {
            v.back_at = Some((now + f64::from(left + after)).ceil());
        }
    }
    Some(v)
}

/// The hand jobs, from the sections already built.
fn needs(crops: &[GrowArea], herd: &[HerdRow], power: &Power) -> Vec<Need> {
    let mut out = Vec::new();
    for a in crops {
        if a.ripe > 0 {
            out.push(Need::Harvest { area: a.area.clone(), count: a.ripe });
        }
    }
    for a in crops {
        if a.thirsty > 0 {
            out.push(Need::Water { area: a.area.clone(), count: a.thirsty });
        }
    }
    for a in crops {
        for p in &a.pests {
            out.push(Need::Pest { area: a.area.clone(), pest: p.pest.clone(), name: p.name.clone() });
        }
    }
    let mut ready: BTreeMap<String, u32> = BTreeMap::new();
    for r in herd.iter().filter(|r| r.ready && !r.dead) {
        *ready.entry(r.kind.clone()).or_insert(0) += 1;
    }
    out.extend(ready.into_iter().map(|(kind, count)| Need::Collect { kind, count }));
    let care = herd.iter().filter(|r| r.alert && !r.dead).count() as u32;
    if care > 0 {
        out.push(Need::AnimalCare { count: care });
    }
    for g in power.generators.iter().filter(|g| g.dry > 0) {
        out.push(Need::Refuel { machine: g.machine.clone(), count: g.dry });
    }
    out
}

// ── Small helpers ───────────────────────────────────────────────────────────────────────────

/// A number to whole units, a tenth and a hundredth (a number that is not one reads 0).
fn r0(x: f32) -> f32 {
    if x.is_finite() { x.round() } else { 0.0 }
}
fn r1(x: f32) -> f32 {
    if x.is_finite() { (x * 10.0).round() / 10.0 } else { 0.0 }
}
fn r2(x: f32) -> f32 {
    if x.is_finite() { (x * 100.0).round() / 100.0 } else { 0.0 }
}

/// A share (0 to 1) as a whole percent.
fn pct(share: f64) -> u8 {
    if share.is_finite() { (share * 100.0).round().clamp(0.0, 100.0) as u8 } else { 0 }
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}
fn is_false(b: &bool) -> bool {
    !*b
}
