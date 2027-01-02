//! World persistence — save/load game state to JSON files.
//!
//! Save directory: platform data dir + "/saves/"
//! - Windows: `%APPDATA%/HumanityOS/saves/`
//! - Linux:   `$XDG_DATA_HOME/HumanityOS/saves/` or `~/.local/share/HumanityOS/saves/`
//! - macOS:   `~/Library/Application Support/HumanityOS/saves/`

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use humanity_core::atomic_write::write_atomic;

/// Which save is live, the restore hold, and the choices waiting for a slot's fresh save: the
/// session's state of the save files (ship homes increment 6; the crate split's rung 0, part B).
#[cfg(feature = "native")]
pub mod live_save;

/// Complete world save state. A "home" (the homes-as-save-profiles model, v0.380)
/// IS a WorldSave that knows its `kind` and its `start`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSave {
    pub name: String,
    pub timestamp: u64,
    pub game_time: f64,
    /// THE WORLD'S CALENDAR (2026-12-24, docs/design/game-clock.md): the date it began, as a person
    /// writes one ("2026-12-24"); the sky, the seasons, the weather and the crops follow from it and
    /// `game_time`. A save that names none, or a word that is no date: the date it was written on was
    /// the real one (`clock`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub starts_on: String,
    /// Days that passed on that calendar while the game was closed (`time::GameTime::days_away`).
    #[serde(default)]
    pub days_away: f64,
    pub player_position: [f32; 3],
    pub player_rotation: [f32; 4],
    pub inventory: Vec<(String, u32)>,
    /// Wear and grade of each saved backpack stack, in the same order as
    /// `inventory` (2026-09-26: a restart used to renew every carried tool
    /// and erase its grade). An older save without it restores unworn.
    #[serde(default)]
    pub inventory_state: Vec<(u32, u8)>,
    /// How long each saved backpack stack of food has aged, in the same order as `inventory`
    /// (2026-10-04, first-hour audit S6, `ItemStack::age_s`): a restart used to make all food
    /// fresh again. A save without it loads every stack fresh. (Home storage keeps its ages
    /// inside `placed_items`, a vessel inside `machine_levels`.)
    #[serde(default)]
    pub inventory_age: Vec<f64>,
    pub skills: HashMap<String, (u32, u32)>,
    /// What was practised when and the guides read per stage (skills rung 2, 2026-11-15), so
    /// quitting does not reset a day's repeats or let a guide's bonus be taken twice.
    #[serde(default)]
    pub practice: crate::skills::quality::PracticeMemory,
    pub constructions: Vec<ConstructionSave>,
    /// Craft batches in flight (2026-09-25); see CraftSave.
    #[serde(default)]
    pub crafts: Vec<crate::crafting::CraftSave>,
    /// False for a save written while "Start every session from the default
    /// home" was on and no progress save existed yet: it carries the
    /// character only, so applying it must never replace the default home
    /// (an empty inventory in it means "not recorded", not "empty").
    #[serde(default = "default_true_save")]
    pub progress_saved: bool,
    pub weather_state: String,
    /// Which world this save is for (the "who owns the truth" axis): "offline" (your own home,
    /// saves/offline_home.json) or "server" (your home and things on one server, kept on this
    /// computer: `SaveSlot::Server`, ship homes increment 6). Defaults to "offline" so pre-v0.380
    /// saves load unchanged.
    #[serde(default = "default_kind")]
    pub kind: String,
    /// The start this home is (data/homes/starts.ron: "cabin", "homestead"): the design it
    /// builds, the household files it may load, what a new character carried (ship homes
    /// increment 6). A save from before the starts is a homestead, as every home then was. It
    /// replaced `design` ("fibonacci"), which nothing but the picker's detail row ever read.
    #[serde(default = "default_start")]
    pub start: String,
    /// Who lives there, one of the start's households ("family", "solo"); it picks the machine
    /// file (`machines::home_ron_path`). A save from before is a family, the old default (the
    /// per-install Family or Solo setting it replaces is not carried over).
    #[serde(default = "default_household")]
    pub household: String,
    /// A server save's server (its normalized address, as the picker keys servers); empty for
    /// your own home. The FILE never names it (`slot_path`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub server: String,
    /// Where the home stood on a ship when this was saved: which ship (id and hash) and plot.
    /// The next world load builds the home there when it is still this ship (a ship file that
    /// changed is not trusted). None: no place yet (a save from before, or one never aboard).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_place: Option<ShipPlace>,
    /// Where this character wakes after a death, by place id (game-setting-and-intro.md 5.6,
    /// rung 2, crates/humanity-ship/src/respawners.rs): None is "home", their home's respawner;
    /// else the zone id of a public one ("town-centre"). Changed by pressing E at a
    /// respawner (engine/wake.rs); the death screen lists it first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wake_at: Option<String>,
    /// The rooms of this home its owner closed to visitors (true) or opened to them (false), by id; a room not in it goes by
    /// its kind (`home_copy::closed_rooms`). One list for everything a visitor can see: a copy of the home, and the home itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub closed_to_visitors: BTreeMap<String, bool>,
    /// Whether the ship stands by a star or at a stop between two (docs/design/ship-lamps.md, section 6).
    #[serde(default, skip_serializing_if = "humanity_ship::ship_lamps::Stands::is_by_a_star")]
    pub ship_stands: humanity_ship::ship_lamps::Stands,
    /// The ship's stores' meals and water this save has had away from a server (the mess hall's
    /// counter offline, increment 6): counted on this computer. Zero in a save from before.
    #[serde(default)]
    pub ship_meals: ShipMeals,
    /// The GAME character's name (v0.448), DECOUPLED from the chat/network profile name
    /// (which is the Dilithium identity). A character lives in the save (self-custodial,
    /// local), separate from who you are in chat. serde-default for old saves.
    #[serde(default = "default_character_name")]
    pub character_name: String,
    /// The player's avatar appearance (v0.440). serde-default so pre-v0.440 saves load
    /// unchanged (they get the default blockman).
    #[serde(default)]
    pub appearance: humanity_core::ecs::components::Appearance,
    /// The player's equipped cosmetic outfit (v0.440). serde-default for old saves.
    #[serde(default)]
    pub outfit: humanity_core::ecs::components::Outfit,
    /// The organize-layer container contents (v0.516): every item that lives in a
    /// container other than the live backpack, tagged with its container path. The
    /// backpack itself is `inventory` above. None means this save never wrote a
    /// pool (a fresh character), and the seeded default stays; Some(empty) is a
    /// home whose storage really is empty and comes back empty (2026-09-27: an
    /// empty Vec used to mean both, so emptying every container, saving, then
    /// stashing and pressing ESC > Play kept the live pool beside the rewound
    /// backpack and doubled the stashed goods).
    #[serde(default)]
    pub placed_items: Option<Vec<crate::inventory::placed::PlacedItem>>,
    /// Vehicles standing in the world (economy Phase 2 Stage 1, v0.677), deployed
    /// from kit items. serde-default so older saves load with none. NOTE: the
    /// separate `constructions` field above is dormant schema (never written or
    /// read by the live save path) — do not conflate the two.
    #[serde(default)]
    pub deployed_vehicles: Vec<VehicleSave>,
    /// Growing crops (v0.863): every CropInstance round-trips so the garden
    /// survives restarts (operator: "We should just be able to load up and have
    /// our changes persist"). serde-default so older saves load with none, and
    /// the showcase auto-seed then fills the grow surfaces instead.
    #[serde(default)]
    pub crops: Vec<humanity_core::ecs::components::CropInstance>,
    /// Each saved crop's soil (2026-09-26, N-P-K), parallel to `crops`;
    /// None for a crop that had no soil record yet.
    #[serde(default)]
    pub crop_soil: Vec<Option<humanity_core::ecs::components::CropSoil>>,
    /// Each saved crop's pollination record (2026-09-26,
    /// farming::pollination), parallel to `crops`; None for a crop without
    /// one. serde-default so a save from before it loads with none.
    #[serde(default)]
    pub crop_pollination: Vec<Option<humanity_core::ecs::components::CropPollination>>,
    /// Each saved crop's picking state (2026-09-26, farming::picking),
    /// parallel to `crops`; None for a crop without one (not yet ripe, or
    /// harvested once). serde-default so a save from before it loads with
    /// none, and a ripe picked crop then starts its window afresh.
    #[serde(default)]
    pub crop_picking: Vec<Option<humanity_core::ecs::components::CropPicking>>,
    /// What each emptied unit's soil still held, for the next crop sown there.
    #[serde(default)]
    pub soil_memory: humanity_core::ecs::components::SoilMemory,
    /// What each grow area and the air still owed on the farm's own clock when this was written
    /// (2026-10-31, farm-clock.md rung 2, the seam review's B): the garden is saved as it stands,
    /// each area at its own last turn, and the load owes each this again.
    #[serde(default)]
    pub farm_owed: crate::farming::clock::Owed,
    /// The produce the player has picked toward each next whole item (2026-11-21,
    /// farming::basket): a radish cup picks 4 g of a 300 g bunch, and those grams wait for the
    /// next harvest instead of being rounded away. A save without it has nothing kept.
    #[serde(default)]
    pub harvest_basket: crate::farming::basket::HarvestBasket,
    /// Quest progress (v0.748, ladder rung 4). None = a pre-quest-save file;
    /// the player then starts fresh with the auto-accepted First Steps chain,
    /// exactly as before. Some = the full tracker round-trips, so completing
    /// gs_first_steps twice is no longer the player experience.
    #[serde(default)]
    pub quests: Option<crate::quests::QuestTracker>,
    /// The homestead animals' yield timers (2026-09-27, offline progression):
    /// (herd slot, seconds since last collected), one per living animal. The
    /// herd respawns from data/entities/livestock.ron on world entry, so
    /// without this every restart made every animal ready to collect again.
    #[serde(default)]
    pub herd: Vec<(String, f32)>,
    /// What each living homestead animal has been given and how long it has gone
    /// short of feed and water (2026-10-12, first-hour audit S6), by herd slot
    /// (`systems::animal_care`).
    #[serde(default)]
    pub herd_care: Vec<crate::animal_care::CareSave>,
    /// The homestead animals that died, by herd slot, with what they died of: world
    /// entry does not spawn them again (2026-10-12; before this every restart brought
    /// them back).
    #[serde(default)]
    pub herd_lost: Vec<crate::animal_care::LostAnimal>,
    /// The asteroids as they stood (2026-09-27), the tonnes of rock left in each.
    /// None = not recorded, keep the fresh set; Some = authoritative, and an
    /// asteroid missing from it was mined out.
    #[serde(default)]
    pub asteroids: Option<Vec<humanity_core::ecs::components::AsteroidBody>>,
    /// The mining drone in flight, with its cargo (2026-09-27): the ore in its
    /// hold has already left the asteroid, so dropping it lost the rock.
    #[serde(default)]
    pub drone: Option<humanity_core::ecs::components::Drone>,
    /// The drone's standing order ("Keep mining"): the id of the asteroid it goes back to.
    #[serde(default)]
    pub keep_mining: Option<String>,
    /// The parts of a gram the refinery has made toward the next whole one, by item
    /// (2026-12-22, systems::refining): a batch of rock holds a thousandth of a gram of gold.
    #[serde(default)]
    pub machine_parts_kept: crate::refining::Kept,
    /// The home's mining craft between trips (systems::mining::Hangar): which one flies, and each
    /// one's battery charge, wear since its last service and launch waiting for the battery. None is a
    /// new drone, full and unworn.
    #[serde(default)]
    pub mining_craft: Option<crate::mining::Hangar>,
    /// The share of the ship's hauler the home asked for, and how far the next load has come
    /// (systems::hauler).
    #[serde(default)]
    pub hauler_share: crate::hauler::Share,
    /// Tonnes of metal the home gave the yard for the ship's next ring (systems::yard).
    #[serde(default)]
    pub yard_given_t: f64,
    /// What is on its way between the ship's stores and the home (systems::parcels).
    #[serde(default)]
    pub parcels: crate::parcels::Parcels,
    /// What the person set on the home's machines (companion play rung 2, 2026-11-29,
    /// `home_actions::MachineSetting`): what each automated machine makes and keeps, what is
    /// switched off, each thermostat. Put back on the machines after they spawn from the layout
    /// (`home_actions::enforce`, through the judge's checks). The only record of them: since
    /// BUG-433 `machine_levels` no longer carries a machine's recipe.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub machine_settings: Vec<crate::home_actions::MachineSetting>,
    /// What each home machine holds, by instance id (2026-09-27): a battery
    /// bank's charge, a water tank's litres, a vessel's contents. Before it
    /// every launch reset each bank and tank to half and emptied every
    /// vessel. A machine missing from it (a save from before, or one placed
    /// since) keeps its spawn level. See systems::machine_levels.
    #[serde(default)]
    pub machine_levels: Vec<crate::machine_levels::MachineLevels>,
    /// What each placed machine drew over its last game day, by its machine
    /// instance id (2026-10-22, `machines::day_energy`): the rolling record the
    /// power meters, the machine cards and the time away
    /// (`crafting::away::day_power_balance`) read in place of a figure measured
    /// once by hand. It replaced `heater_draw_w`, a space heater's draw at the
    /// moment of the save. Empty for a new game, where every machine is charged
    /// its data's estimate until it has run a whole day.
    #[serde(default, skip_serializing_if = "humanity_ship::machines::day_energy::DayEnergy::is_empty")]
    pub machine_day_energy: humanity_ship::machines::day_energy::DayEnergy,
    /// What the home has drawn from and returned to the ship's supply
    /// (2026-09-27, systems::ship_power): the reactor's kWh, metered. Empty in
    /// a save from before it; the meter then starts at zero.
    #[serde(default)]
    pub ship_supply: crate::ship_power::ShipSupplyLedger,
    /// The ship's own air, each ring's (2026-12-21, systems::ship_air), and the moment it stands
    /// at. Empty until the ship's air has first run; it then starts settled.
    #[serde(default, skip_serializing_if = "crate::ship_air::ShipAir::is_empty")]
    pub ship_air: crate::ship_air::ShipAir,
    /// The refuge at the foot of the home's lift (2026-12-22, systems::sealing::refuge): its air, and what is gone
    /// from its canisters and its bottle. Empty until the home has one; it then starts full of good air.
    #[serde(default, skip_serializing_if = "crate::sealing::refuge::Kept::is_empty")]
    pub refuge: crate::sealing::refuge::Kept,
    /// The attacks on the ship (2026-12-22, systems::attacks): hours played, when the next one
    /// comes, the one under way and the doors still broken.
    #[serde(default)]
    pub attacks: crate::attacks::Attacks,
    /// The gifts whose items this backpack has already handed over, or had back, by id
    /// (systems::inventory::Gifts). Saved with the inventory they changed, so a restart can neither
    /// settle one twice nor lose one.
    #[serde(default)]
    pub settled_gifts: Vec<String>,
    /// The id this home goes by with a server's fleet, and the gives whose items have left
    /// the backpack and still wait for that server's answer (2026-10-04,
    /// systems::inventory::Gifts, engine/fleet.rs). Empty in a save from before
    /// them: the id is made at the first give.
    #[serde(default)]
    pub home_id: String,
    #[serde(default)]
    pub fleet_held: Vec<crate::inventory::FleetHeld>,
    /// What was put down in a server's world while that server has not said that it has it (2026-12-23, engine/giving.rs):
    /// it has left the backpack, and is saved with the backpack that it left.
    #[serde(default)]
    pub drops_held: Vec<crate::inventory::DropHeld>,
    /// The box of the plot the player's home stood on when this was saved, [min, max] in
    /// ship metres (ship homes increment 1b, docs/design/ship-homes-and-logistics.md). The
    /// pieces built aboard and the parked vehicles are saved where they stood; a load carries
    /// the ones inside this box to the plot the home stands on then, wherever that is
    /// (engine/home_plot.rs `carry_saved_pieces`). None in a save of the legacy layout, or
    /// from before 1b: nothing is carried.
    #[serde(default)]
    pub home_plot_box: Option<[[f32; 3]; 2]>,
    /// The player's body when this was saved (first-hour audit S1, 2026-10-04): health, the
    /// vitals (food, water, energy, blood oxygen, core temperature and the waste meter), the
    /// status effects still running, and a death. Before it, quitting healed and refilled
    /// everything. None in a save from before it, and in a character-only save ("Start every
    /// session from the default home"): the body then starts as a new character's does.
    /// (The never-written `player_health` field this replaced is gone; a save that still has
    /// it loads, the field ignored.)
    #[serde(default)]
    pub body: Option<BodySave>,
    /// Person-days of urine in the home's sealed tank (`food::UrineTank`, first-hour audit S1).
    /// 0 in a save from before it: the tank starts empty.
    #[serde(default)]
    pub urine_tank_person_days: f64,
    /// The character's OWN home, as they built it with the build editor outside the Dev mode
    /// (2026-10-04, engine/own_home.rs): the home design and the household's machines. None:
    /// the character lives in the default home, the data files', and a change to those reaches
    /// them. Before this every play mode wrote the editor's edits into the shared data files,
    /// so a machine placed in Normal mode survived a fresh start for free, came back after a
    /// snapshot restore that had given its item back, and stood in every other character's home
    /// on the install. Applied on load outside the Dev mode (which authors the data files).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<SavedHome>,
    /// The packs left where the player fell in the Death setting's Realistic mode (2026-10-04,
    /// systems::death_pack): what each holds, where it lies, and the play time it has counted,
    /// which the time the game was closed never adds to. Empty in a save from before them.
    #[serde(default)]
    pub left_packs: Vec<crate::death_pack::LeftPack>,
    /// What the player put down in this world of their own and nobody has picked up yet (2026-12-23, systems::giving).
    #[serde(default)]
    pub dropped: Vec<crate::giving::Dropped>,
}

/// One character's own home (`WorldSave::home`): what a build-editor edit outside the Dev mode
/// changes, kept in that character's save instead of the shared data files. The precedent is
/// `WorldSave::constructions` (the blueprint builds went into the save for the same reason).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedHome {
    /// The home design (data/homes/<kind>.ron's shape): its body (walls, openings, lights,
    /// stairs, spawn point) and the door point its plot's corridor meets. Assembled onto the
    /// player's plot at world load in place of the data file's design of the same kind.
    pub design: humanity_ship::ship_structure::HomeDesign,
    /// The household's machine rows and what was paid for them (the catalog stays the data's).
    #[serde(default)]
    pub machines: humanity_ship::machines::HouseholdMachines,
}

/// The player's body in a save (first-hour audit S1, 2026-10-04). Put back exactly as it was
/// left: the time the game was closed costs no food, water or sleep and runs no effect's
/// timer (`save_load::catch_up_world` advances nothing that consumes).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BodySave {
    /// Health, now and at most.
    pub health: humanity_core::ecs::components::Health,
    /// Food, water, energy, blood oxygen, core temperature and the waste meter, with their maxima.
    pub vitals: humanity_core::ecs::components::Vitals,
    /// The status effects still running, each with the seconds it has left.
    #[serde(default)]
    pub effects: humanity_core::ecs::components::StatusEffects,
    /// What killed them, when they were dead at the save: they come back to the death screen
    /// with it, and Respawn. None: alive.
    #[serde(default)]
    pub dead: Option<String>,
    /// What the body took in over the last game day, hour by hour (2026-11-20, P3;
    /// `intake.rs`), so a save and load keeps a quest's "in one day" count.
    #[serde(default)]
    pub intake: crate::intake::IntakeLedger,
}

impl BodySave {
    /// The death the body comes back to: the saved cause, or "injuries" for a body saved with
    /// no health and no cause (a living body at zero health would never die again).
    pub fn death(&self) -> Option<String> {
        self.dead.clone().or_else(|| (self.health.current <= 0.0).then(|| "injuries".to_string()))
    }
}

/// Where a save's home stood aboard (`WorldSave::ship_place`, ship homes increment 6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipPlace {
    /// The ship file's `id` ("mothership-1").
    pub ship_id: String,
    /// The ship file's hash (`ShipStructure::ship_hash`): a ship that changed since is not trusted.
    pub ship_hash: String,
    /// The plot id ("c2", "p1").
    pub plot: String,
}

/// The ship's stores' meals and water a save has had away from a server (`WorldSave::ship_meals`,
/// the mess hall's counter offline, increment 6): the counter on this computer. In a server's
/// world the server counts them instead (its fleet ledger).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShipMeals {
    /// Crew meals taken.
    pub taken: u32,
    /// The world clock (game seconds) at which the next meal is ready.
    pub next_at_game_s: f64,
    /// Litres of drinking water drawn.
    pub water_l: f64,
}

/// Which save is live (ship homes increment 6, docs/design/ship-homes-increment-6-plan.md 3.6):
/// your own home, or your home and things on one server, each its own file. A server world starts
/// you fresh from the start you choose there (the operator's rule of 2026-10-04); only your name,
/// look and outfit come along. Which one is live follows the pairing the picker made, never a
/// moment's step out of the shared world (engine/save_slot.rs `wanted`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SaveSlot {
    /// Your own home: saves/offline_home.json.
    #[default]
    Offline,
    /// One server, for one identity: saves/servers/<server hash>-<identity>.json.
    Server {
        /// The server's normalized address (gui/connections.rs `GuiState::active_server_key`).
        server: String,
        /// The identity's public key, hex.
        identity: String,
    },
    /// A copy of a home being looked round (engine/home_look.rs): never written to disk. `n` tells one look from the next.
    Shown { n: u64 },
}

/// Your own home's save file, in the saves folder.
pub const OFFLINE_SAVE_FILE: &str = "offline_home.json";
/// The folder under the saves folder that holds the server saves. The picker scans only the
/// saves folder's top level, so a server save never shows as a character of its own.
pub const SERVER_SAVES_DIR: &str = "servers";

/// The file of a save slot under `saves_dir`. A server save's name is the first 16 hex digits of
/// the BLAKE3 hash of the server's address, then the first 16 hex digits of the identity: one
/// file per server and identity, and no address in a file name (a file list says nothing about
/// where you play). Native only: only the game names its own save files. A copy looked round has a name and no file.
#[cfg(feature = "native")]
pub fn slot_path(saves_dir: &Path, slot: &SaveSlot) -> PathBuf {
    match slot {
        SaveSlot::Offline => saves_dir.join(OFFLINE_SAVE_FILE),
        SaveSlot::Shown { n } => saves_dir.join("shown").join(format!("{n}.json")),
        SaveSlot::Server { server, identity } => {
            let server_tag = blake3::hash(server.as_bytes()).to_hex();
            let who: String = identity.chars().filter(|c| c.is_ascii_hexdigit()).take(16).collect::<String>().to_ascii_lowercase();
            saves_dir.join(SERVER_SAVES_DIR).join(format!("{}-{who}.json", humanity_core::text::prefix(&server_tag, 16)))
        }
    }
}

/// Where the picture of a slot's character is kept (engine/portrait.rs): beside the save, under its name. A copy of a home being
/// looked round has none.
#[cfg(feature = "native")]
pub fn picture_path(saves_dir: &Path, slot: &SaveSlot) -> Option<PathBuf> {
    (!matches!(slot, SaveSlot::Shown { .. })).then(|| slot_path(saves_dir, slot).with_extension("png"))
}

/// One deployed vehicle in a save: what it is + where it stands.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleSave {
    /// The ASSEMBLED vehicle's items.csv id (e.g. "truck_pickup_0").
    pub item_id: String,
    pub position: [f32; 3],
    /// Yaw around +Y in radians (deployed vehicles only ever yaw).
    pub yaw: f32,
    /// It stood where the home stood when saved but was not the home's (engine/home_plot.rs
    /// `NotTheHomes`: a truck left on the plot a boot built the home on, while the home's
    /// own plot is another): the next move of the home leaves it where it is. Round 4 of the
    /// 1b review: the mark lived only in memory, so a save before the welcome adopted the
    /// truck into the home on the next launch. Absent from older saves: not marked.
    #[serde(default)]
    pub outside_home: bool,
    /// Delivered and not parked yet (`ToPark`): its length and width, metres.
    #[serde(default)]
    pub to_park: Option<(f32, f32)>,
}

fn default_kind() -> String {
    "offline".to_string()
}
/// The start of a save from before the starts (ship homes increment 6): every home then was a
/// homestead. (The default a NEW player gets is data/homes/starts.ron's `default`.)
pub fn default_start() -> String {
    "homestead".to_string()
}
/// The household of a save that names none: one person, the homestead's only household since the
/// ship generator's goal 3 (2026-12-18).
pub fn default_household() -> String {
    "solo".to_string()
}
fn default_character_name() -> String {
    "Wanderer".to_string()
}

impl WorldSave {
    /// The world's clock and calendar as this save left them.
    pub fn clock(&self) -> crate::time::SavedClock {
        use humanity_core::civil_date::{day_of_text, today};
        let elapsed_s = self.game_time.max(0.0);
        let starts_on = day_of_text(&self.starts_on).unwrap_or_else(|| {
            let written = if self.timestamp > 0 { (self.timestamp / 86_400) as i64 } else { today(0) };
            written - (elapsed_s / crate::time::EARTH_DAY_S) as i64
        });
        crate::time::SavedClock { elapsed_s, starts_on, days_away: self.days_away }
    }

    /// Keep the world's clock and calendar in this save.
    pub fn keep_clock(&mut self, clock: crate::time::SavedClock) {
        self.game_time = clock.elapsed_s;
        self.starts_on = humanity_core::civil_date::day_text(clock.starts_on);
        self.days_away = clock.days_away;
    }

    /// A fresh OFFLINE home of the given start (data/homes/starts.ron, "homestead" or "cabin"),
    /// with empty progress, the family household, no place aboard and no meals counted. The
    /// "save wrapper" entry point: a home is a WorldSave that knows its kind and start. A start
    /// with no "family" household gets its first one wherever the household is read
    /// (`Starts::household`). `timestamp` is left 0; the save flow stamps it when the file is
    /// written.
    pub fn new_offline(name: impl Into<String>, start: impl Into<String>) -> Self {
        WorldSave {
            name: name.into(),
            timestamp: 0,
            game_time: 0.0,
            starts_on: String::new(),
            days_away: 0.0,
            player_position: [0.0, 0.0, 0.0],
            player_rotation: [0.0, 0.0, 0.0, 1.0],
            inventory: Vec::new(),
            skills: HashMap::new(),
            practice: Default::default(),
            constructions: Vec::new(),
            crafts: Vec::new(),
            progress_saved: true,
            weather_state: "clear".to_string(),
            kind: "offline".to_string(),
            start: start.into(),
            household: default_household(),
            server: String::new(),
            ship_place: None,
            wake_at: None,
            closed_to_visitors: Default::default(),
            ship_stands: Default::default(),
            ship_meals: ShipMeals::default(),
            character_name: default_character_name(),
            appearance: Default::default(),
            outfit: Default::default(),
            placed_items: None,
            deployed_vehicles: Vec::new(),
            crops: Vec::new(),
            crop_soil: Vec::new(),
            crop_pollination: Vec::new(),
            crop_picking: Vec::new(),
            inventory_state: Vec::new(),
            inventory_age: Vec::new(),
            soil_memory: Default::default(),
            farm_owed: Default::default(),
            harvest_basket: Default::default(),
            quests: None,
            herd: Vec::new(),
            herd_care: Vec::new(),
            herd_lost: Vec::new(),
            asteroids: None,
            drone: None,
            keep_mining: None,
            machine_parts_kept: Default::default(),
            mining_craft: None,
            hauler_share: Default::default(),
            yard_given_t: 0.0,
            parcels: Default::default(),
            machine_settings: Vec::new(),
            machine_levels: Vec::new(),
            machine_day_energy: Default::default(),
            ship_supply: Default::default(),
            ship_air: Default::default(),
            refuge: Default::default(),
            attacks: Default::default(),
            settled_gifts: Vec::new(),
            home_id: String::new(),
            fleet_held: Vec::new(),
            drops_held: Vec::new(),
            home_plot_box: None,
            body: None,
            urine_tank_person_days: 0.0,
            home: None,
            left_packs: Vec::new(),
            dropped: Vec::new(),
        }
    }
}

/// A saved construction/building in the world: one ECS entity carrying either
/// a finished `Structure` or an in-progress `Construction` (2026-09-25; the
/// field existed from the start but nothing wrote it, so every build was
/// discarded at exit). Carries what the blueprint registry would otherwise
/// supply, because the save is applied where no registry is in reach.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConstructionSave {
    pub blueprint_id: String,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    /// The box the renderer draws is the Transform scale (blueprint size).
    #[serde(default = "unit_scale")]
    pub scale: [f32; 3],
    pub health: f32,
    #[serde(default)]
    pub max_health: f32,
    /// What the finished structure provides (Structure.provides).
    #[serde(default)]
    pub provides: Option<String>,
    /// Some((progress, build_time)) in seconds while still under
    /// construction; None once it is a finished Structure.
    #[serde(default)]
    pub building: Option<(f32, f32)>,
    /// The finished structure's stable uid (Structure.uid, 2026-09-27): a
    /// built chest's contents are filed under it, so it must come back as
    /// the same number. 0 for a scaffold, which has none yet.
    #[serde(default)]
    pub uid: u32,
    /// A door set into the piece stands open (2026-09-28, the `DoorOpen`
    /// marker). Absent from older saves: the door is shut.
    #[serde(default)]
    pub open: bool,
    /// The planet build site the piece stands in (2026-09-27, BUG-102): its
    /// body and the site origin in the body's frame, in f64, and then
    /// `position`/`rotation` are site-local. None (and absent from saves
    /// written before sites existed) = the home frame, aboard.
    #[serde(default)]
    pub site: Option<crate::construction::PlanetSite>,
    /// Standing where the home stood when saved but not the home's (`VehicleSave::outside_home`,
    /// engine/home_plot.rs `NotTheHomes`). Absent from older saves: not marked.
    #[serde(default)]
    pub outside_home: bool,
    /// A built fire's game seconds of burning left (BUG-153, 2026-10-05,
    /// `construction::fires::FireFuel`), 0 when it is out. None for a piece
    /// that is not a fire. Absent from saves written before fires: none.
    #[serde(default)]
    pub fire_s: Option<f32>,
}

fn default_true_save() -> bool {
    true
}

fn unit_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

/// Get the platform-appropriate saves directory.
///
/// Falls back to `./saves/` if the platform data directory cannot be determined.
pub fn saves_dir() -> PathBuf {
    // Beside a portable exe (v0.707), else in the OS folder (`%APPDATA%\HumanityOS`,
    // `~/Library/Application Support/HumanityOS`, `$XDG_DATA_HOME` or `~/.local/share/HumanityOS`; on
    // Android the app's private folder); a test build's in its stand-in folder (BUG-443).
    humanity_core::storage::saves_dir()
}

/// Save the world state to a JSON file at the given path.
///
/// Two protections since 2026-10-03, both in `write_save_bytes`: the save
/// that is about to be overwritten is first kept as a snapshot under
/// `backups/saves/` (at most one every `SNAPSHOT_SPACING_SECS`, the newest
/// `SNAPSHOTS_KEPT` kept), and the new bytes reach the file through a temp
/// file and a rename, so a crash mid-write can never leave a torn save.
/// Before this the save was rewritten in place with `std::fs::write`, which
/// truncates the file first: a crash at the wrong moment lost the home.
pub fn save_world(path: &Path, save: &WorldSave) -> Result<(), String> {
    // Its two halves on the Performance page's clock (stutter survey 2, 2026-10-31).
    let serialize = humanity_core::frame_costs::stage("cpu.save.serialize");
    let json = serde_json::to_string_pretty(save)
        .map_err(|e| format!("Failed to serialize world save: {e}"))?;
    drop(serialize);

    let _disk = humanity_core::frame_costs::stage("cpu.save.disk");
    write_save_bytes(path, json.as_bytes(), &snapshots_root_for(path), now_ms())?;

    log::info!("World saved to {}", path.display());
    Ok(())
}

// ── Save snapshots and crash-safe writes (2026-10-03) ──────────────────────
//
// Layout, beside the saves folder in the app data dir (so portable mode keeps
// them beside the exe, and the Settings > Data storage migration, whose
// MIGRATE_DIRS already lists "backups", carries them along):
//
//   HumanityOS/
//     saves/offline_home.json                  the live save
//     backups/saves/offline_home/              one folder per save slot
//       offline_home_2026-10-03_03-41-12.345Z.json
//       offline_home_2026-10-03_03-58-40.002Z.json
//
// The names are the UTC moment the snapshot was taken, readable by a person
// who opens the folder and sortable by name. The GUI for all of this is
// Settings > Data > "Save snapshots" (src/gui/pages/settings.rs).

/// How many snapshots of each save slot are kept.
///
/// Ten automatic snapshots, spaced at least `SNAPSHOT_SPACING_SECS` apart,
/// reach back at least two and a quarter hours of play (nine gaps of 15
/// minutes; this said two and a half until 2026-10-24), and usually across
/// several sessions, because a snapshot is only taken when a save is about to
/// be overwritten (time with the game closed costs none). A forced snapshot
/// (a "Snapshot now" click, or the copy a restore keeps) can come sooner, but
/// only when the save has changed since the last copy, so clicking the button
/// again and again cannot roll the old copies out. A played home is about
/// 0.6 MB (558 KB on the operator's machine, 2026-10-03), so this is a few
/// megabytes per slot. Fewer would let one long evening roll every copy past
/// the moment something went wrong; many more only costs disk for copies
/// nobody scrolls back to.
pub const SNAPSHOTS_KEPT: usize = 10;

/// The least time between two AUTOMATIC snapshots of one slot.
///
/// The home is saved every two minutes while you play
/// (`save_load::periodic_save_due`), so a snapshot at every write would roll
/// all ten copies in twenty minutes: a save spoiled by a bug or a regretted
/// trade would push every good copy out before anyone noticed. A forced
/// snapshot ("Snapshot now" in Settings, and the copy a restore keeps of what
/// it replaces) ignores this spacing, though not the "unchanged" check.
///
/// The spacing is measured from the newest snapshot taken at or before the
/// current time, so a clock that was set back (a newest snapshot stamped "in
/// the future") cannot switch it off. See `snapshot_save_protecting`.
pub const SNAPSHOT_SPACING_SECS: u64 = 15 * 60;

/// Wall-clock milliseconds since the Unix epoch (0 if the clock is broken).
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The app data dir's `backups/` folder: beside `saves/`, which puts it at
/// `%APPDATA%\HumanityOS\backups` on Windows, or beside the exe in portable
/// mode. Shown in Settings > Data with an Open button.
pub fn backups_dir() -> PathBuf {
    match saves_dir().parent() {
        Some(root) if !root.as_os_str().is_empty() => root.join("backups"),
        _ => PathBuf::from("backups"),
    }
}

/// Where the snapshots of the save at `save_path` are kept: the `backups/saves/`
/// folder beside the folder the save sits in. For a real save that is
/// `backups_dir()/saves`. Deriving it from the save's own path (rather than
/// always from `saves_dir()`) keeps a test's throwaway save beside its own
/// throwaway backups, never in the player's real backups folder.
///
/// A server save (saves/servers/<name>.json, ship homes increment 6) keeps its snapshots with all
/// the others, in `backups/saves/<name>/`: its folder is the one under the saves folder, so the
/// saves folder is one up. Without that its snapshots went into saves/backups/saves/, where
/// Settings > Data never lists them.
pub fn snapshots_root_for(save_path: &Path) -> PathBuf {
    let mut saves = save_path.parent();
    if saves.and_then(|dir| dir.file_name()).is_some_and(|name| name == SERVER_SAVES_DIR) {
        saves = saves.and_then(|dir| dir.parent());
    }
    match saves.and_then(|saves| saves.parent()) {
        Some(root) if !root.as_os_str().is_empty() => root.join("backups").join("saves"),
        _ => PathBuf::from("backups").join("saves"),
    }
}

/// The save a snapshot slot belongs to, under `saves_dir`: the slot is the save file's name
/// (`backups/saves/<slot>/`), and the save is saves/<slot>.json, or for a server save
/// saves/servers/<slot>.json (ship homes increment 6). The server folder is chosen when a save of
/// that name is there and none is at the top, so a restore puts a server save's snapshot back
/// where the game reads it, never beside your own home as a new character.
pub fn snapshot_slot_save(saves_dir: &Path, slot: &str) -> PathBuf {
    let top = saves_dir.join(format!("{slot}.json"));
    let server = saves_dir.join(SERVER_SAVES_DIR).join(format!("{slot}.json"));
    if !top.exists() && server.exists() {
        server
    } else {
        top
    }
}

/// The snapshots root for the real saves folder (`backups/saves/`).
pub fn save_snapshots_root() -> PathBuf {
    snapshots_root_for(&saves_dir().join("any.json"))
}

/// One kept copy of a save.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveSnapshot {
    pub path: PathBuf,
    /// When it was taken, Unix milliseconds (read back from its file name).
    pub taken_ms: u64,
    /// Tie-breaker for two snapshots taken in the same millisecond.
    pub seq: u32,
    /// Size on disk, for the Settings list.
    pub bytes: u64,
}

/// Days since 1970-01-01 to a (year, month, day) civil date (proleptic
/// Gregorian, UTC). Howard Hinnant's public-domain `civil_from_days`.
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// The inverse: days since 1970-01-01 of a (year, month, day) civil date. Howard Hinnant's
/// public-domain `days_from_civil`: the one copy, shared by the save snapshots' names here, the
/// How-to run times (how_to/time.rs) and the chat's local times (2026-10-24, when the copies in
/// this file and how_to/time.rs became this one).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The UTC date of `ms` (Unix milliseconds) as yyyy-mm-dd: the day an erased account's server save
/// is set aside under (engine/save_slot.rs `set_aside`, ship homes increment 6).
pub fn utc_day(ms: u64) -> String {
    let (y, m, d) = civil_from_days((ms / 86_400_000) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

/// `offline_home_2026-10-03_03-41-12.345Z.json` (and `..Z_2.json` for a second
/// snapshot in the same millisecond). No colons: Windows forbids them.
fn snapshot_file_name(stem: &str, taken_ms: u64, seq: u32) -> String {
    let secs = (taken_ms / 1000) as i64;
    let milli = taken_ms % 1000;
    let (y, mo, d) = civil_from_days(secs.div_euclid(86_400));
    let sod = secs.rem_euclid(86_400);
    let stamp = format!(
        "{y:04}-{mo:02}-{d:02}_{:02}-{:02}-{:02}.{milli:03}Z",
        sod / 3600,
        (sod % 3600) / 60,
        sod % 60
    );
    if seq == 0 {
        format!("{stem}_{stamp}.json")
    } else {
        format!("{stem}_{stamp}_{seq}.json")
    }
}

/// Read a snapshot's moment back from its file name; None for any file that
/// is not one of ours (a stray file a person dropped in the folder, or a
/// half-written `.tmp`), which listing and pruning then leave alone.
fn parse_snapshot_name(stem: &str, file_name: &str) -> Option<(u64, u32)> {
    let rest = file_name.strip_prefix(stem)?.strip_prefix('_')?.strip_suffix(".json")?;
    let (stamp, seq) = match rest.split_once("Z_") {
        Some((stamp, seq)) => (stamp, seq.parse::<u32>().ok()?),
        None => (rest.strip_suffix('Z')?, 0),
    };
    // YYYY-MM-DD_HH-MM-SS.mmm
    let b = stamp.as_bytes();
    if b.len() != 23 || b[4] != b'-' || b[7] != b'-' || b[10] != b'_' || b[13] != b'-' || b[16] != b'-' || b[19] != b'.' {
        return None;
    }
    let num = |from: usize, to: usize| stamp.get(from..to)?.parse::<u64>().ok();
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, s, ms) = (num(11, 13)?, num(14, 16)?, num(17, 19)?, num(20, 23)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 59 {
        return None;
    }
    let days = days_from_civil(y as i64, mo as i64, d as i64);
    let secs = days * 86_400 + (h * 3600 + mi * 60 + s) as i64;
    if secs < 0 {
        return None;
    }
    Some((secs as u64 * 1000 + ms, seq))
}

/// One slot's snapshots, newest first. The slot is the folder's own name (the
/// save file's stem). A missing folder is simply no snapshots.
pub fn list_snapshots(slot_dir: &Path) -> Vec<SaveSnapshot> {
    let Some(stem) = slot_dir.file_name().and_then(|n| n.to_str()) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(slot_dir) else {
        return Vec::new();
    };
    let mut out: Vec<SaveSnapshot> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name();
            let (taken_ms, seq) = parse_snapshot_name(stem, name.to_str()?)?;
            let meta = e.metadata().ok()?;
            meta.is_file().then(|| SaveSnapshot { path: e.path(), taken_ms, seq, bytes: meta.len() })
        })
        .collect();
    out.sort_by(|a, b| (b.taken_ms, b.seq).cmp(&(a.taken_ms, a.seq)));
    out
}

/// Every slot that has snapshots, as (slot name, its snapshots newest first),
/// slots in name order. For the Settings list.
pub fn list_snapshot_slots(root: &Path) -> Vec<(String, Vec<SaveSnapshot>)> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut slots: Vec<(String, Vec<SaveSnapshot>)> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| {
            let slot = e.file_name().to_str()?.to_string();
            let snaps = list_snapshots(&e.path());
            (!snaps.is_empty()).then_some((slot, snaps))
        })
        .collect();
    slots.sort_by(|a, b| a.0.cmp(&b.0));
    slots
}

/// Delete all but the newest `keep` snapshots in a slot folder. A snapshot in
/// `protect` is never deleted, even when it sorts oldest: it then stays as one
/// over the count until a later prune. Two callers protect one: a restore
/// protects the snapshot it is restoring from, and every snapshot protects
/// itself in the prune that follows it being taken (see
/// `snapshot_save_protecting` for why that matters when the clock is behind).
/// Returns how many were removed.
pub fn prune_snapshots(slot_dir: &Path, keep: usize, protect: &[&Path]) -> usize {
    // Compared by file name: every path here is inside the one slot folder.
    let protect_names: Vec<std::ffi::OsString> =
        protect.iter().filter_map(|p| p.file_name()).map(|n| n.to_os_string()).collect();
    let mut removed = 0;
    for old in list_snapshots(slot_dir).into_iter().skip(keep) {
        let name = old.path.file_name().map(|n| n.to_os_string());
        if name.is_some_and(|n| protect_names.contains(&n)) {
            continue;
        }
        match std::fs::remove_file(&old.path) {
            Ok(()) => removed += 1,
            Err(e) => log::warn!("Could not remove old save snapshot {}: {e}", old.path.display()),
        }
    }
    removed
}

/// Keep a copy of the save at `save_path` exactly as it is on disk now, in
/// `root/<slot>/`, then prune the slot to `SNAPSHOTS_KEPT`.
///
/// Nothing is taken, and Ok(None) comes back, when:
/// - there is no save there yet;
/// - `force` is false (the automatic path) and the previous snapshot (the
///   newest one taken at or before `now_ms`) is younger than
///   `SNAPSHOT_SPACING_SECS`;
/// - the save is byte for byte the same as the last snapshot kept, forced or
///   not. An identical copy is already there, and a second one would only
///   push the oldest copy out: ten "Snapshot now" clicks in a row used to
///   replace the whole history with ten copies of one save (review finding,
///   2026-10-03).
///
/// Ok(Some(path)) = the new copy.
pub fn snapshot_save(save_path: &Path, root: &Path, now_ms: u64, force: bool) -> Result<Option<PathBuf>, String> {
    snapshot_save_protecting(save_path, root, now_ms, force, None)
}

fn snapshot_save_protecting(
    save_path: &Path,
    root: &Path,
    now_ms: u64,
    force: bool,
    protect: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    if !save_path.is_file() {
        return Ok(None);
    }
    let stem = save_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("save file {} has no usable name", save_path.display()))?;
    let slot_dir = root.join(stem);
    let kept = list_snapshots(&slot_dir);
    // The snapshot a new one follows: the newest one taken at or before now.
    // Normally that is simply the newest. When the clock has been set back
    // (a dual boot with a clock out by hours, or a person changing it), the
    // newest by name is stamped in the future. The spacing used to skip its
    // check altogether in that case, so every 2-minute save kept a snapshot
    // and 16 minutes of play rolled six old copies out (review finding,
    // 2026-10-03). Measured from the newest one at or before now, the spacing
    // keeps working on whatever the clock says: two copies taken after the
    // clock went back are always a spacing apart. The price is a gap: as the
    // set-back clock walks into the stretch it had already stamped, each of
    // those copies becomes the previous one in turn, so no new copy is due
    // until the clock is past them. The old copies are all kept meanwhile,
    // which is the safe side. Only when EVERY copy is in the future is there
    // nothing to measure from (see the prune below).
    let previous = kept.iter().find(|s| s.taken_ms <= now_ms);
    if !force {
        if let Some(previous) = previous {
            let spacing_ms = SNAPSHOT_SPACING_SECS * 1000;
            if now_ms - previous.taken_ms < spacing_ms {
                return Ok(None);
            }
        }
    }
    let bytes = std::fs::read(save_path).map_err(|e| format!("could not read {}: {e}", save_path.display()))?;
    // Already kept: compare with EVERY copy in the slot, not just the last
    // one (review, 2026-10-03). After a Restore the live save is a byte copy
    // of the snapshot just restored, which is often not the newest, so
    // checking only the newest kept a duplicate on the next Restore and
    // pushed the oldest copy out: stepping back one copy at a time to find a
    // save from before a bug destroyed the copies it was heading toward. The
    // listing already holds each size, so a file is only read when its size
    // matches. A copy that cannot be read simply does not count as a match.
    let _ = previous;
    for copy in kept.iter() {
        if copy.bytes == bytes.len() as u64 && std::fs::read(&copy.path).is_ok_and(|b| b == bytes) {
            log::info!(
                "Not keeping another snapshot of {}: it has not changed since {}",
                save_path.display(),
                copy.path.display()
            );
            return Ok(None);
        }
    }
    std::fs::create_dir_all(&slot_dir)
        .map_err(|e| format!("could not create {}: {e}", slot_dir.display()))?;
    // Never overwrite an existing snapshot: a second one in the same
    // millisecond gets a sequence number.
    let mut seq = 0u32;
    let mut target = slot_dir.join(snapshot_file_name(stem, now_ms, seq));
    while target.exists() {
        seq += 1;
        target = slot_dir.join(snapshot_file_name(stem, now_ms, seq));
    }
    // The copy goes through the same temp-then-rename as a save, so a crash
    // mid-copy leaves a stray .tmp (ignored by listing) rather than a torn
    // snapshot that pruning would keep in place of a good one.
    write_atomic(&target, &bytes)?;
    // The new copy is protected in its own prune. Normally it sorts newest
    // and pruning never reaches it. But when the clock is behind EVERY kept
    // snapshot its name sorts oldest, and unprotected it was deleted the
    // moment it was written, so no new copy was kept until the clock caught
    // up. Protected, it stays as one over the count, the older copies are
    // untouched, and the next snapshot (spaced from this one) replaces it.
    let mut protected: Vec<&Path> = vec![target.as_path()];
    protected.extend(protect);
    prune_snapshots(&slot_dir, SNAPSHOTS_KEPT, &protected);
    log::info!("Kept a snapshot of {} as {}", save_path.display(), target.display());
    Ok(Some(target))
}

// The crash-safe write (stage to a temp file, flush, rename over: `write_atomic`) is the core's,
// `humanity_core::atomic_write`, since the crate split's rung 0: the settings, the protected setup's
// file, the how-to runs and the GUI's own files write the same way.


/// Write a save's bytes: keep a snapshot of what is about to be replaced
/// (subject to the spacing), then write crash-safely. A snapshot that fails
/// (disk full, a permissions problem in backups/) is logged and the save goes
/// ahead anyway: the live save matters more than its history.
pub fn write_save_bytes(path: &Path, bytes: &[u8], snapshots_root: &Path, now_ms: u64) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create save directory: {e}"))?;
        }
    }
    if let Err(e) = snapshot_save(path, snapshots_root, now_ms, false) {
        log::warn!("Could not keep a snapshot before saving {} (saving anyway): {e}", path.display());
    }
    write_atomic(path, bytes).map_err(|e| format!("Failed to write save file: {e}"))
}

/// Put a snapshot back as the save at `save_path`. The snapshot must parse as
/// a save first (a damaged copy is refused and nothing changes). Then the
/// save it replaces is itself kept as a snapshot (forced, so a restore can
/// always be undone; when the last copy kept already holds exactly those
/// bytes, that copy serves and no second one is taken), and only then are
/// the snapshot's bytes written over the save, crash-safely. The snapshot restored from stays in its folder.
/// Returns the restored save, so the caller can load it into the game.
pub fn restore_snapshot(snapshot: &Path, save_path: &Path, now_ms: u64) -> Result<WorldSave, String> {
    let bytes = std::fs::read(snapshot).map_err(|e| format!("could not read the snapshot: {e}"))?;
    let restored: WorldSave = serde_json::from_slice(&bytes)
        .map_err(|e| format!("the snapshot is not a readable save: {e}"))?;
    if let Some(parent) = save_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("could not create the saves folder: {e}"))?;
        }
    }
    snapshot_save_protecting(save_path, &snapshots_root_for(save_path), now_ms, true, Some(snapshot))
        .map_err(|e| format!("could not keep a copy of the current save first: {e}"))?;
    write_atomic(save_path, &bytes)?;
    log::info!("Restored {} from snapshot {}", save_path.display(), snapshot.display());
    Ok(restored)
}

/// Load a world save from a JSON file at the given path.
pub fn load_world(path: &Path) -> Result<WorldSave, String> {
    let json = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read save file: {e}"))?;

    let save: WorldSave = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to deserialize world save: {e}"))?;

    log::info!("World loaded from {}", path.display());
    Ok(save)
}

/// List all save files in the saves directory with their names and timestamps.
///
/// Returns a list of `(name, timestamp)` pairs sorted by timestamp descending
/// (most recent first).
pub fn list_saves(saves_dir: &Path) -> Vec<(String, u64)> {
    let entries = match std::fs::read_dir(saves_dir) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };

    let mut saves: Vec<(String, u64)> = entries
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext == "json")
                .unwrap_or(false)
        })
        .filter_map(|e| {
            let path = e.path();
            let json = std::fs::read_to_string(&path).ok()?;
            let save: WorldSave = serde_json::from_str(&json).ok()?;
            Some((save.name, save.timestamp))
        })
        .collect();

    // Sort by timestamp, most recent first.
    saves.sort_by(|a, b| b.1.cmp(&a.1));
    saves
}

/// Auto-save the world to `auto_save.json` in the given directory.
pub fn auto_save(saves_dir: &Path, save: &WorldSave) {
    let path = saves_dir.join("auto_save.json");
    match save_world(&path, save) {
        Ok(_) => log::info!("Auto-save complete"),
        Err(e) => log::error!("Auto-save failed: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn test_save() -> WorldSave {
        WorldSave {
            name: "Test Save".to_string(),
            timestamp: 1700000000,
            game_time: 3600.0,
            starts_on: "2026-12-24".into(),
            days_away: 1.5,
            player_position: [10.0, 5.0, -3.0],
            player_rotation: [0.0, 0.0, 0.0, 1.0],
            inventory: vec![
                ("wood".to_string(), 50),
                ("stone".to_string(), 25),
            ],
            skills: {
                let mut m = HashMap::new();
                m.insert("mining".to_string(), (5, 1200));
                m.insert("farming".to_string(), (3, 450));
                m
            },
            practice: Default::default(),
            constructions: vec![
                ConstructionSave {
                    blueprint_id: "wooden_wall".to_string(),
                    position: [20.0, 0.0, 15.0],
                    rotation: [0.0, 0.0, 0.0, 1.0],
                    scale: [2.0, 3.0, 0.2],
                    health: 100.0,
                    max_health: 100.0,
                    provides: None,
                    building: None,
                    uid: 1,
                    open: false,
                    site: None,
                    outside_home: false,
                    fire_s: None,
                },
            ],
            crafts: Vec::new(),
            progress_saved: true,
            weather_state: "clear".to_string(),
            kind: "offline".to_string(),
            start: "cabin".to_string(),
            household: "solo".to_string(),
            server: String::new(),
            ship_place: Some(ShipPlace { ship_id: "mothership-1".into(), ship_hash: "abc".into(), plot: "c2".into() }),
            wake_at: Some("town-centre".into()),
            closed_to_visitors: [("room-wet".to_string(), false), ("room-command".to_string(), true)].into(),
            ship_stands: humanity_ship::ship_lamps::Stands::BetweenTheStars,
            ship_meals: ShipMeals { taken: 2, next_at_game_s: 28_800.0, water_l: 1.5 },
            character_name: "Test Character".to_string(),
            appearance: Default::default(),
            outfit: Default::default(),
            placed_items: None,
            deployed_vehicles: Vec::new(),
            crops: Vec::new(),
            crop_soil: Vec::new(),
            crop_pollination: Vec::new(),
            crop_picking: Vec::new(),
            inventory_state: Vec::new(),
            inventory_age: Vec::new(),
            soil_memory: Default::default(),
            farm_owed: Default::default(),
            harvest_basket: Default::default(),
            quests: None,
            herd: Vec::new(),
            herd_care: Vec::new(),
            herd_lost: Vec::new(),
            asteroids: None,
            drone: None,
            keep_mining: None,
            machine_parts_kept: Default::default(),
            mining_craft: None,
            hauler_share: Default::default(),
            yard_given_t: 0.0,
            parcels: Default::default(),
            machine_settings: Vec::new(),
            machine_levels: Vec::new(),
            machine_day_energy: Default::default(),
            ship_supply: Default::default(),
            ship_air: Default::default(),
            refuge: Default::default(),
            attacks: Default::default(),
            settled_gifts: Vec::new(),
            home_id: String::new(),
            fleet_held: Vec::new(),
            drops_held: Vec::new(),
            home_plot_box: None,
            body: None,
            urine_tank_person_days: 0.0,
            home: None,
            left_packs: Vec::new(),
            dropped: Vec::new(),
        }
    }

    /// A new offline save: the homestead's one person ("solo", since the ship generator's goal 3 of
    /// 2026-12-18; "family" until then).
    #[test]
    fn new_offline_has_defaults() {
        let h = WorldSave::new_offline("My Homestead", "homestead");
        assert_eq!(h.kind, "offline");
        assert_eq!((h.start.as_str(), h.household.as_str()), ("homestead", "solo"));
        assert!(h.server.is_empty() && h.ship_place.is_none() && h.ship_meals == ShipMeals::default());
        assert_eq!(h.name, "My Homestead");
        assert!(h.inventory.is_empty());
    }

    /// A save written before the starts (ship homes increment 6) loads as a homestead for one
    /// person (for a family until 2026-12-18, when the homestead's only household became one
    /// person) with no place aboard and no meals counted, whatever else it holds: the operator's
    /// own home must come through the update unchanged. The fixture is a save the v0.1484.0 exe
    /// wrote in a probe rig's sandbox on 2026-10-11 (.probe-rig/clips/saves/offline_home.json),
    /// copied unedited; WorldSave's shape did not change between v0.1484 and v0.1488. It still
    /// carries the old `"design": "fibonacci"`, which now loads as nothing.
    ///
    /// Seen red 2026-10-12 with `start` lacking its default (`#[serde(default = ...)]` taken off):
    /// "a save from before the starts loads" failed with "missing field `start`".
    #[test]
    fn a_save_from_before_this_increment_loads_as_a_homestead_with_no_place() {
        let path = Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/saves/offline_home_v1484.json");
        let text = std::fs::read_to_string(&path).expect("the fixture is in the repo");
        assert!(text.contains("\"design\": \"fibonacci\"") && !text.contains("\"start\""), "the fixture is from before the starts");
        let save = load_world(&path).unwrap_or_else(|e| panic!("a save from before the starts loads: {e}"));
        assert_eq!(save.kind, "offline");
        assert_eq!(save.start, "homestead");
        assert_eq!(save.household, "solo");
        assert!(save.server.is_empty());
        assert_eq!(save.ship_place, None);
        assert_eq!(save.ship_meals, ShipMeals::default());
        assert_eq!(save.character_name, "Player", "and the rest of it as it was");
    }

    /// NO MONEY IN A SAVE (2026-12-24, docs/design/ship-stores.md): a save from when there were credits opens and keeps
    /// none, and a new one never has any. What the file held before is not read, so it is gone at the first save.
    #[test]
    fn a_save_holds_no_credits() {
        let path = Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/saves/offline_home_v1484.json");
        assert!(std::fs::read_to_string(&path).unwrap().contains("\"credits\""), "the fixture is from when there were credits");
        for (which, save) in [("an old", load_world(&path).unwrap()), ("a new", WorldSave::new_offline("Home", "homestead"))] {
            let written = serde_json::to_string(&save).unwrap().to_lowercase();
            for word in ["credit", "wallet", "price"] {
                assert!(!written.contains(word), "{which} save says \"{word}\"");
            }
        }
    }

    /// Each server keeps its own save for each identity, and no file name says where you play:
    /// two servers and two identities give four files, all in the servers folder, none holding
    /// either address; your own home stays offline_home.json, where every save before was.
    ///
    /// Seen red 2026-10-12 with the identity left out of the name: "fa621e5b03e851bf.json does
    /// not end with its identity" failed.
    #[cfg(feature = "native")]
    #[test]
    fn server_saves_are_one_file_per_server_and_identity() {
        let saves = Path::new("saves");
        assert_eq!(slot_path(saves, &SaveSlot::Offline), saves.join("offline_home.json"));
        let servers = ["wss://united-humanity.us/ws", "ws://192.168.1.5:3210/ws"];
        let identities = ["A1b2C3d4E5f60718293a4b5c6d7e8f90aa", "ffeeddccbbaa99887766554433221100bb"];
        let mut paths = std::collections::BTreeSet::new();
        for server in servers {
            for identity in identities {
                let p = slot_path(saves, &SaveSlot::Server { server: server.into(), identity: identity.into() });
                assert_eq!(p.parent(), Some(saves.join(SERVER_SAVES_DIR).as_path()), "{}", p.display());
                let name = p.file_name().unwrap().to_string_lossy().to_string();
                for leak in ["united-humanity", "192.168", "ws:", "wss:", "3210"] {
                    assert!(!name.contains(leak), "{name} names where you play ({leak})");
                }
                assert!(name.ends_with(&format!("-{}.json", humanity_core::text::prefix(&identity, 16).to_ascii_lowercase())), "{name} does not end with its identity");
                assert_eq!(slot_path(saves, &SaveSlot::Server { server: server.into(), identity: identity.into() }), p, "the same slot, the same file");
                paths.insert(p);
            }
        }
        assert_eq!(paths.len(), 4, "two servers and two identities give four files: {paths:#?}");
    }

    #[test]
    fn round_trip_save_load() {
        let dir = std::env::temp_dir().join(format!("humanity_test_saves_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test_roundtrip.json");

        let save = test_save();
        save_world(&path, &save).expect("save should succeed");
        let loaded = load_world(&path).expect("load should succeed");

        assert_eq!(loaded.name, save.name);
        assert_eq!(loaded.timestamp, save.timestamp);
        assert_eq!(loaded.clock(), save.clock());
        assert_eq!(loaded.clock(), crate::time::SavedClock { elapsed_s: 3600.0, starts_on: 20_811, days_away: 1.5 });
        assert_eq!(loaded.inventory.len(), save.inventory.len());
        assert_eq!(loaded.constructions.len(), save.constructions.len());
        assert_eq!(loaded.kind, save.kind);
        assert_eq!((&loaded.start, &loaded.household, &loaded.server), (&save.start, &save.household, &save.server));
        assert_eq!(loaded.ship_place, save.ship_place);
        assert_eq!(loaded.ship_meals, save.ship_meals);
        assert_eq!(loaded.ship_stands, save.ship_stands);
        assert_eq!((loaded.closed_to_visitors.len(), &loaded.closed_to_visitors), (2, &save.closed_to_visitors));
        // Where the character wakes after a death (game-setting-and-intro.md rung 2).
        assert_eq!(loaded.wake_at.as_deref(), Some("town-centre"));

        // Clean up
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn legacy_save_without_kind_design_defaults() {
        // A pre-v0.380 save has no kind/start fields; serde defaults must fill them
        // (kind=offline, start=homestead) so old saves load unchanged.
        let dir = std::env::temp_dir().join(format!("humanity_test_legacy_save_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("legacy.json");
        let legacy = r#"{"name":"Old","timestamp":1,"game_time":0.0,"player_position":[0.0,0.0,0.0],"player_rotation":[0.0,0.0,0.0,1.0],"player_health":100.0,"inventory":[],"skills":{},"constructions":[],"weather_state":"clear"}"#;
        std::fs::write(&path, legacy).unwrap();
        let loaded = load_world(&path).expect("legacy load should succeed");
        assert_eq!(loaded.kind, "offline");
        assert_eq!(loaded.start, "homestead");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }

    /// A SAVE WITH NO DATE IN IT was written on the real date: 1 December 2026, ten days into its
    /// world, began on 21 November. A word that is no date is read the same way, never as day 0.
    #[test]
    fn a_save_without_a_date_was_written_on_the_real_one() {
        let mut save = WorldSave::new_offline("t", "homestead");
        save.timestamp = 1_796_083_200 + 3_600; // 2026-12-01 01:00
        save.game_time = 10.5 * crate::time::EARTH_DAY_S;
        let day = humanity_core::civil_date::day_of_text;
        assert_eq!(Some(save.clock().starts_on), day("2026-11-21"));
        save.starts_on = "the first of May".into();
        assert_eq!(Some(save.clock().starts_on), day("2026-11-21"));
        save.starts_on = "2027-05-01".into();
        assert_eq!(Some(save.clock().starts_on), day("2027-05-01"));
        let kept = save.clock();
        save.keep_clock(kept);
        assert_eq!((save.starts_on.as_str(), save.game_time), ("2027-05-01", 10.5 * crate::time::EARTH_DAY_S));
    }

    /// A SAVE FROM BEFORE THE BODY SLIDERS (2026-11-09) loads with the body as made: its appearance
    /// has a body, a height and colours but no `shape`, which reads as empty (every slider at its
    /// middle); a save written now keeps the sliders' values.
    /// Seen red 2026-11-09 with `#[serde(default)]` taken off `Appearance::shape`: "legacy load
    /// should succeed: \"Failed to deserialize world save: missing field `shape` at line 1 column
    /// 358\"".
    #[test]
    fn a_save_from_before_the_body_sliders_loads_with_the_body_as_made() {
        let dir = std::env::temp_dir().join(format!("humanity_test_shape_save_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("before_sliders.json");
        let before = r#"{"name":"Old","timestamp":1,"game_time":0.0,"player_position":[0.0,0.0,0.0],"player_rotation":[0.0,0.0,0.0,1.0],"player_health":100.0,"inventory":[],"skills":{},"constructions":[],"weather_state":"clear","appearance":{"body_type":"female","height_scale":1.1,"skin_tone":[0.5,0.4,0.3],"hair_style":"short","hair_color":[0.1,0.1,0.1],"eye_color":[0.3,0.4,0.5]}}"#;
        std::fs::write(&path, before).unwrap();
        let loaded = load_world(&path).expect("legacy load should succeed");
        assert_eq!(loaded.appearance.body_type, "female");
        assert_eq!(loaded.appearance.height_scale, 1.1);
        assert!(loaded.appearance.shape.is_empty(), "{:?}", loaded.appearance.shape);
        let mut now = loaded.clone();
        now.appearance.shape.insert("muscle".into(), 0.8);
        std::fs::write(&path, serde_json::to_string(&now).unwrap()).unwrap();
        assert_eq!(load_world(&path).unwrap().appearance.shape.get("muscle").copied(), Some(0.8));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }

    // ── Save snapshots and crash-safe writes (2026-10-03) ──

    /// A throwaway tree shaped like the app data dir: `<tmp>/saves/home.json`,
    /// whose snapshots then land in `<tmp>/backups/saves/home/`, never in the
    /// player's real backups folder.
    fn snap_tree(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("hos_snapshot_test_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("saves")).unwrap();
        (root.clone(), root.join("saves").join("home.json"))
    }

    /// A moment well into 2025, so the file names carry a real date.
    const T0: u64 = 1_759_400_000_123;

    /// Rotation keeps exactly SNAPSHOTS_KEPT, and they are the newest ones, in
    /// order, each holding the version that was about to be overwritten.
    ///
    /// Red check (2026-10-03): with the `prune_snapshots(...)` call removed
    /// from `snapshot_save_protecting`, this failed with
    /// `assertion left == right failed: rotation keeps exactly the newest 10
    /// (left: 13, right: 10)`. Restored byte for byte, it passes.
    #[test]
    fn rotation_keeps_exactly_n_and_the_newest() {
        let (root, save) = snap_tree("rotation");
        let snaps_root = snapshots_root_for(&save);
        assert_eq!(snaps_root, root.join("backups").join("saves"));
        let spacing = SNAPSHOT_SPACING_SECS * 1000;
        let total = SNAPSHOTS_KEPT + 3;
        // Write version 0 (nothing to overwrite yet), then versions 1..=total,
        // each one spacing later, so every overwrite keeps a snapshot.
        for i in 0..=total {
            let at = T0 + i as u64 * spacing;
            write_save_bytes(&save, format!("version {i}").as_bytes(), &snaps_root, at).unwrap();
        }
        let kept = list_snapshots(&snaps_root.join("home"));
        assert_eq!(kept.len(), SNAPSHOTS_KEPT, "rotation keeps exactly the newest {SNAPSHOTS_KEPT}");
        for (k, snap) in kept.iter().enumerate() {
            // Newest first: the snapshot taken by write `total - k` holds the
            // version that write replaced, and its name carries that moment.
            let replaced = total - 1 - k;
            assert_eq!(std::fs::read_to_string(&snap.path).unwrap(), format!("version {replaced}"));
            assert_eq!(snap.taken_ms, T0 + (replaced as u64 + 1) * spacing, "the time read back from the name");
        }
        assert_eq!(std::fs::read_to_string(&save).unwrap(), format!("version {total}"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Automatic snapshots wait out SNAPSHOT_SPACING_SECS, and a forced one
    /// does not. (What a clock set back does to the spacing has its own two
    /// tests below; this test used to end with a "future-stamped newest does
    /// not block" step, which only checked the half that could not lose
    /// history.)
    ///
    /// Red checks:
    /// - 2026-10-03 (build): with the `if !force { ... }` spacing block
    ///   removed from `snapshot_save_protecting`, this failed with
    ///   `assertion left == right failed: a save 1 s after the last snapshot
    ///   keeps no new one (left: 2, right: 1)`.
    /// - 2026-10-03 (after the review fixes, re-run because the test changed):
    ///   the same break failed with the same message, `left: 2, right: 1`.
    /// Restored byte for byte, it passes.
    #[test]
    fn automatic_snapshots_wait_out_the_spacing() {
        let (root, save) = snap_tree("spacing");
        let snaps_root = snapshots_root_for(&save);
        let slot = snaps_root.join("home");
        let spacing = SNAPSHOT_SPACING_SECS * 1000;
        write_save_bytes(&save, b"a", &snaps_root, T0).unwrap();
        assert_eq!(list_snapshots(&slot).len(), 0, "a first save has nothing to keep");
        write_save_bytes(&save, b"b", &snaps_root, T0 + 1_000).unwrap();
        assert_eq!(list_snapshots(&slot).len(), 1, "the first overwrite keeps one");
        write_save_bytes(&save, b"c", &snaps_root, T0 + 2_000).unwrap();
        assert_eq!(list_snapshots(&slot).len(), 1, "a save 1 s after the last snapshot keeps no new one");
        write_save_bytes(&save, b"d", &snaps_root, T0 + 1_000 + spacing).unwrap();
        assert_eq!(list_snapshots(&slot).len(), 2, "a save after the spacing keeps another");
        assert!(snapshot_save(&save, &snaps_root, T0 + 1_001 + spacing, true).unwrap().is_some());
        assert_eq!(list_snapshots(&slot).len(), 3, "a forced snapshot ignores the spacing");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Fill a slot the way play does: versions 0..=SNAPSHOTS_KEPT written one
    /// spacing apart from T0, so the slot holds "version 0" .. "version 9",
    /// "version k" stamped T0 + (k + 1) spacings, and the save holds
    /// "version 10".
    fn fill_slot(save: &Path, snaps_root: &Path) {
        let spacing = SNAPSHOT_SPACING_SECS * 1000;
        for i in 0..=SNAPSHOTS_KEPT {
            write_save_bytes(save, format!("version {i}").as_bytes(), snaps_root, T0 + i as u64 * spacing).unwrap();
        }
    }

    /// What each kept snapshot of a slot holds, newest first.
    fn slot_contents(slot: &Path) -> Vec<String> {
        list_snapshots(slot).iter().map(|s| std::fs::read_to_string(&s.path).unwrap()).collect()
    }

    /// Clicking "Snapshot now" again and again cannot push the history out.
    /// The first click keeps the save (it changed since the last copy); every
    /// click after it finds the save unchanged and keeps nothing.
    ///
    /// Red check (2026-10-03): with the "Unchanged since the last copy" loop
    /// removed from `snapshot_save_protecting`, this failed with
    /// `ten clicks keep one new copy, and only version 0 rotated out`,
    /// `left: ["version 10" ten times], right: ["version 10", "version 9",
    /// ..., "version 1"]`: ten clicks had replaced the whole history, the
    /// reviewer's finding exactly. Restored byte for byte, it passes.
    #[test]
    fn repeated_snapshot_now_clicks_keep_the_history() {
        let (root, save) = snap_tree("clicks");
        let snaps_root = snapshots_root_for(&save);
        let slot = snaps_root.join("home");
        fill_slot(&save, &snaps_root);
        let click_at = T0 + (SNAPSHOTS_KEPT as u64 + 1) * SNAPSHOT_SPACING_SECS * 1000;
        // Ten forced snapshots a second apart, the save unchanged throughout.
        let kept_a_copy: Vec<bool> = (0..10u64)
            .map(|click| snapshot_save(&save, &snaps_root, click_at + click * 1_000, true).unwrap().is_some())
            .collect();
        // The history first, so a regression shows what it destroyed.
        let mut expected = vec!["version 10".to_string()];
        expected.extend((1..=9).rev().map(|v| format!("version {v}")));
        assert_eq!(
            slot_contents(&slot),
            expected,
            "ten clicks keep one new copy, and only version 0 rotated out"
        );
        assert!(kept_a_copy[0], "the first click keeps the save, which changed since the last copy");
        assert!(kept_a_copy[1..].iter().all(|k| !k), "a click on an unchanged save keeps nothing");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A clock set back an hour does not switch the spacing off. The
    /// reviewer's case: 16 minutes of 2-minute saves used to keep a copy at
    /// every save and roll six old copies out. Now they keep none, and the
    /// history is whole. Saving on, the first new copy comes 15 minutes after
    /// the clock has passed the newest copy's stamp: 38 saves (76 minutes)
    /// keep exactly one.
    ///
    /// Why none in the first 16 minutes, when a right clock would have kept
    /// one: the spacing is measured from the newest copy stamped at or before
    /// now, and as the set-back clock advances it walks into the copies it
    /// had already stamped ("version 6" at 15 minutes, "version 7" at 30, and
    /// so on). Each counts as the previous copy in turn, so the clock has to
    /// get past them before a new one is due. A gap in new copies is the safe
    /// side of that trade: the old copies are all still there.
    ///
    /// Red check (2026-10-03): with the spacing measured from the newest by
    /// name again (`kept.first()` with the old `taken_ms <= now_ms &&` guard,
    /// so a future-stamped newest skipped the check), this failed with
    /// `16 minutes of saves after the clock went back keep the history whole`,
    /// `left: ["version 9", "version 8", "version 7", "late 7", "version 6",
    /// "late 6", "late 5", "late 4", "late 3", "late 2"], right: ["version 9",
    /// ..., "version 0"]`: every save kept a copy and versions 0 to 5 were
    /// gone, the reviewer's finding exactly. Restored byte for byte, it passes.
    #[test]
    fn a_clock_set_back_does_not_switch_the_spacing_off() {
        let (root, save) = snap_tree("clock_back");
        let snaps_root = snapshots_root_for(&save);
        let slot = snaps_root.join("home");
        fill_slot(&save, &snaps_root);
        let history: Vec<String> = (0..=9).rev().map(|v| format!("version {v}")).collect();
        // The newest copy ("version 9") is stamped T0 + 10 spacings; the
        // clock now reads an hour earlier than that, so the newest four
        // copies are "in the future" and "version 5" is stamped exactly now.
        let newest_stamp = T0 + (SNAPSHOTS_KEPT as u64) * SNAPSHOT_SPACING_SECS * 1000;
        let back = newest_stamp - 3_600_000;
        for k in 1..=8u64 {
            write_save_bytes(&save, format!("late {k}").as_bytes(), &snaps_root, back + k * 120_000).unwrap();
        }
        assert_eq!(
            slot_contents(&slot),
            history,
            "16 minutes of saves after the clock went back keep the history whole"
        );
        // Save 37 is 14 minutes past the newest stamp, save 38 is 16 minutes
        // past it: only save 38 keeps a copy (of "late 37", the save it
        // overwrote), and only "version 0" rotates out.
        for k in 9..=38u64 {
            write_save_bytes(&save, format!("late {k}").as_bytes(), &snaps_root, back + k * 120_000).unwrap();
        }
        let mut expected = vec!["late 37".to_string()];
        expected.extend(history[..SNAPSHOTS_KEPT - 1].iter().cloned());
        assert_eq!(slot_contents(&slot), expected, "76 minutes of saves keep exactly one copy");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// With the clock behind EVERY kept snapshot, a new one is still kept
    /// (its name sorts oldest, so its own prune used to delete it at once),
    /// none of the older copies is lost, and the spacing still holds, measured
    /// from that new one.
    ///
    /// Red checks (2026-10-03):
    /// - with the new copy left out of its own prune's protect list (`vec![]`
    ///   instead of `vec![target.as_path()]`), this failed with `assertion
    ///   left == right failed: a copy is kept while the clock is behind every
    ///   snapshot (left: 10, right: 11)`;
    /// - with the spacing measured from the newest by name again (the same
    ///   break as the test above), it failed with `the spacing holds while
    ///   the clock is behind`, the behind-copy holding `"behind 7"` where it
    ///   should still hold `"version 10"`.
    /// Each restored byte for byte, it passes.
    #[test]
    fn with_every_snapshot_in_the_future_a_new_one_is_still_kept() {
        let (root, save) = snap_tree("all_future");
        let snaps_root = snapshots_root_for(&save);
        let slot = snaps_root.join("home");
        fill_slot(&save, &snaps_root);
        let history: Vec<String> = (0..=9).rev().map(|v| format!("version {v}")).collect();
        // A day before the oldest copy.
        let behind = T0 - 86_400_000;
        write_save_bytes(&save, b"behind 1", &snaps_root, behind).unwrap();
        let after_one = slot_contents(&slot);
        assert_eq!(after_one.len(), SNAPSHOTS_KEPT + 1, "a copy is kept while the clock is behind every snapshot");
        assert_eq!(after_one[..SNAPSHOTS_KEPT], history[..], "none of the older copies is lost");
        assert_eq!(after_one[SNAPSHOTS_KEPT], "version 10", "the new copy holds the save it replaced");
        // Saves for the next 14 minutes keep nothing: spaced from that copy.
        // Compared by contents, not by count: a copy at every save would also
        // leave eleven files (each new one replacing the last), only holding
        // a later save.
        for k in 1..=7u64 {
            write_save_bytes(&save, format!("behind {}", k + 1).as_bytes(), &snaps_root, behind + k * 120_000).unwrap();
        }
        assert_eq!(slot_contents(&slot), after_one, "the spacing holds while the clock is behind");
        // 16 minutes on, the next copy replaces the previous one, not an old one.
        write_save_bytes(&save, b"behind 9", &snaps_root, behind + 8 * 120_000).unwrap();
        let after_two = slot_contents(&slot);
        assert_eq!(after_two[..SNAPSHOTS_KEPT], history[..], "still none of the older copies is lost");
        assert_eq!(after_two[SNAPSHOTS_KEPT..], ["behind 8".to_string()], "the newer behind-copy replaced the older one");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A crash after the new save's bytes went to the temp file and before
    /// the rename leaves the previous save byte for byte, still loadable, and
    /// the next save goes through over the leftover temp file.
    ///
    /// Red check (2026-10-03): with `stage_write` writing straight to `path`
    /// (the old in-place `std::fs::write` behaviour) instead of the staging
    /// path, this failed at the first assertion with `the previous save is
    /// byte for byte intact` (the save held half of the unfinished one).
    /// Restored byte for byte, it passes.
    #[test]
    fn a_crash_between_write_and_rename_leaves_the_previous_save() {
        let (root, save) = snap_tree("crash");
        let mut before_save = test_save();
        before_save.name = "Before the crash".to_string();
        save_world(&save, &before_save).unwrap();
        let before = std::fs::read(&save).unwrap();

        // The next save dies part-way: only half its bytes were written, and
        // the process ended before the rename.
        let mut unfinished = test_save();
        unfinished.name = "Never finished".to_string();
        let full = serde_json::to_string_pretty(&unfinished).unwrap();
        humanity_core::atomic_write::stage_write(&save, &full.as_bytes()[..full.len() / 2]).unwrap();

        assert!(std::fs::read(&save).unwrap() == before, "the previous save is byte for byte intact");
        assert_eq!(load_world(&save).unwrap().name, "Before the crash");
        // The half-written temp file is not mistaken for a save.
        assert_eq!(list_saves(&root.join("saves")).len(), 1);

        // The next save replaces the leftover temp file and lands whole.
        save_world(&save, &unfinished).unwrap();
        assert_eq!(load_world(&save).unwrap().name, "Never finished");
        assert!(!humanity_core::atomic_write::staging_path(&save).exists(), "no temp file is left behind");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Restoring a snapshot puts its exact bytes back as the save, and the
    /// save it replaced is kept as the newest snapshot (even inside the
    /// spacing), so a restore can be undone. A damaged snapshot is refused
    /// and changes nothing.
    ///
    /// Red checks (2026-10-03):
    /// - with the `snapshot_save_protecting(...)` call removed from
    ///   `restore_snapshot`, this failed with `assertion left == right
    ///   failed: the restore kept a copy of what it replaced (left: 1,
    ///   right: 2)`;
    /// - with the `serde_json::from_slice::<WorldSave>` check removed (the
    ///   bytes restored without parsing), it failed with `a damaged
    ///   snapshot is refused`.
    /// Each restored byte for byte, it passes.
    #[test]
    fn restoring_a_snapshot_puts_its_bytes_back_and_keeps_what_it_replaced() {
        let (root, save) = snap_tree("restore");
        let snaps_root = snapshots_root_for(&save);
        let slot = snaps_root.join("home");
        let mut good = test_save();
        good.name = "Good home".to_string();
        let good_bytes = serde_json::to_string_pretty(&good).unwrap().into_bytes();
        let mut bad = test_save();
        bad.name = "Spoiled home".to_string();
        let bad_bytes = serde_json::to_string_pretty(&bad).unwrap().into_bytes();

        write_save_bytes(&save, &good_bytes, &snaps_root, T0).unwrap();
        write_save_bytes(&save, &bad_bytes, &snaps_root, T0 + 1_000).unwrap();
        let snaps = list_snapshots(&slot);
        assert_eq!(snaps.len(), 1);
        let good_snapshot = snaps[0].path.clone();
        assert!(std::fs::read(&good_snapshot).unwrap() == good_bytes);

        // Restore, well inside the spacing of that snapshot.
        let restored = restore_snapshot(&good_snapshot, &save, T0 + 2_000).unwrap();
        assert_eq!(restored.name, "Good home");
        assert!(std::fs::read(&save).unwrap() == good_bytes, "the snapshot's exact bytes are the save again");
        let after = list_snapshots(&slot);
        assert_eq!(after.len(), 2, "the restore kept a copy of what it replaced");
        assert!(std::fs::read(&after[0].path).unwrap() == bad_bytes, "the newest snapshot is the replaced save");
        assert!(good_snapshot.exists(), "the snapshot restored from stays");

        // A damaged snapshot is refused and nothing changes.
        let broken = slot.join(snapshot_file_name("home", T0 + 3_000, 0));
        std::fs::write(&broken, b"{ not a save").unwrap();
        assert!(restore_snapshot(&broken, &save, T0 + 4_000).is_err(), "a damaged snapshot is refused");
        assert!(std::fs::read(&save).unwrap() == good_bytes);
        assert_eq!(list_snapshots(&slot).len(), 3, "no copy kept for a refused restore");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Stepping back through the copies one Restore at a time keeps the
    /// whole history (review, 2026-10-03). After a Restore the live save is a
    /// byte copy of the snapshot just restored, and that snapshot is usually
    /// not the newest; the unchanged check used to compare only with the
    /// newest, so the NEXT Restore kept a duplicate and pushed the oldest copy
    /// out. A full slot of ten real saves, restored to version 6 and then to
    /// version 4, must still hold all ten versions plus the save the first
    /// Restore replaced, minus only the one rotation that copy needed.
    ///
    /// Red check (2026-10-03): with the unchanged check comparing only the
    /// previous and the newest copy again (the round-two code), this failed
    /// with `two restores keep every version but the one rotation`, left
    /// ["v10", "v2", ..., "v6", "v6", ..., "v9"]: v1 was traded for a second v6.
    /// Restored byte for byte, it passes.
    #[test]
    fn stepping_back_through_restores_keeps_the_history() {
        let (root, save) = snap_tree("restore_steps");
        let snaps_root = snapshots_root_for(&save);
        let slot = snaps_root.join("home");
        let spacing = SNAPSHOT_SPACING_SECS * 1000;
        let save_named = |n: &str| {
            let mut s = test_save();
            s.name = n.to_string();
            serde_json::to_string_pretty(&s).unwrap().into_bytes()
        };
        // Versions 0 to 10 written 15 minutes apart: the slot keeps 0 to 9,
        // and version 10 is the live save.
        for i in 0..=SNAPSHOTS_KEPT {
            write_save_bytes(&save, &save_named(&format!("v{i}")), &snaps_root, T0 + i as u64 * spacing).unwrap();
        }
        let names = |slot: &Path| -> Vec<String> {
            list_snapshots(slot)
                .iter()
                .map(|s| serde_json::from_slice::<WorldSave>(&std::fs::read(&s.path).unwrap()).unwrap().name)
                .collect()
        };
        let path_of = |v: &str| {
            list_snapshots(&slot)
                .into_iter()
                .find(|s| serde_json::from_slice::<WorldSave>(&std::fs::read(&s.path).unwrap()).unwrap().name == v)
                .unwrap()
                .path
        };
        let now = T0 + (SNAPSHOTS_KEPT as u64 + 2) * spacing;
        restore_snapshot(&path_of("v6"), &save, now).unwrap();
        restore_snapshot(&path_of("v4"), &save, now + 1_000).unwrap();
        let mut got = names(&slot);
        got.sort();
        // The first Restore kept the live save v10 (it was new) and rotated v0
        // out; the second found v6 already kept and kept nothing.
        let mut want: Vec<String> = (1..=10).map(|v| format!("v{v}")).collect();
        want.sort();
        assert_eq!(got, want, "two restores keep every version but the one rotation");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Restoring the OLDEST snapshot of a full slot must not prune it away
    /// in the same step (the restore's own copy makes one too many).
    ///
    /// Red check (2026-10-03): with `restore_snapshot` passing `None` instead
    /// of `Some(snapshot)` as the protected path, this failed with `the
    /// snapshot restored from survives the restore's own pruning`.
    /// Restored byte for byte, it passes.
    #[test]
    fn restoring_the_oldest_of_a_full_slot_keeps_it() {
        let (root, save) = snap_tree("restore_oldest");
        let snaps_root = snapshots_root_for(&save);
        let slot = snaps_root.join("home");
        let spacing = SNAPSHOT_SPACING_SECS * 1000;
        for i in 0..=SNAPSHOTS_KEPT {
            let mut s = test_save();
            s.name = format!("home {i}");
            let bytes = serde_json::to_string_pretty(&s).unwrap();
            write_save_bytes(&save, bytes.as_bytes(), &snaps_root, T0 + i as u64 * spacing).unwrap();
        }
        let full = list_snapshots(&slot);
        assert_eq!(full.len(), SNAPSHOTS_KEPT);
        let oldest = full.last().unwrap().path.clone();
        let restored = restore_snapshot(&oldest, &save, T0 + (SNAPSHOTS_KEPT as u64 + 1) * spacing).unwrap();
        assert_eq!(restored.name, "home 0");
        assert!(oldest.exists(), "the snapshot restored from survives the restore's own pruning");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn list_saves_works() {
        let dir = std::env::temp_dir().join(format!("humanity_test_list_saves_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);

        let mut s1 = test_save();
        s1.name = "Save One".to_string();
        s1.timestamp = 1000;
        save_world(&dir.join("save1.json"), &s1).unwrap();

        let mut s2 = test_save();
        s2.name = "Save Two".to_string();
        s2.timestamp = 2000;
        save_world(&dir.join("save2.json"), &s2).unwrap();

        let saves = list_saves(&dir);
        assert_eq!(saves.len(), 2);
        // Most recent first
        assert_eq!(saves[0].0, "Save Two");
        assert_eq!(saves[1].0, "Save One");

        // Clean up
        let _ = std::fs::remove_file(dir.join("save1.json"));
        let _ = std::fs::remove_file(dir.join("save2.json"));
        let _ = std::fs::remove_dir(&dir);
    }
}
