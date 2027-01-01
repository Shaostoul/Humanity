//! Server-side game world authority.
//!
//! Maintains the canonical game state: all entities, positions, and components.
//! The server is the single source of truth — clients send intents, the server
//! validates and broadcasts the authoritative result.
//!
//! Includes ship layout awareness and spatial queries so AI agents (and future
//! headless clients) can perceive the world through structured data instead of
//! rendered frames.

use crate::relay::crowd::ground::Ground;
use crate::relay::crowd::walker::Walker;
use crate::relay::crowd::Crowd;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

// ── Snapshot / entity types ──

/// Snapshot of a single entity for initial world state transfer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub entity_id: u64,
    pub entity_type: String,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub owner: Option<String>,
    pub components: serde_json::Value,
}

/// A game entity tracked by the server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEntity {
    pub entity_type: String,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub owner: Option<String>,
    pub components: serde_json::Value,
    pub last_update: f64,
}

// ── Ship layout types (loaded from data/ships/) ──

/// A ship in the game world.
#[derive(Debug, Clone)]
pub struct ShipLayout {
    pub name: String,
    pub class: String,
    pub length: f32,
    pub width: f32,
    pub height: f32,
    pub decks: Vec<DeckLayout>,
}

/// A deck within a ship.
#[derive(Debug, Clone)]
pub struct DeckLayout {
    pub deck_index: u32,
    pub name: String,
    pub rooms: Vec<ShipRoom>,
}

/// A room within a ship deck, with AABB bounds for spatial lookup.
#[derive(Debug, Clone)]
pub struct ShipRoom {
    pub id: String,
    pub name: String,
    pub room_type: String,
    pub position: [f32; 3],
    pub size: [f32; 3],
    pub doors: Vec<DoorDef>,
    pub deck_name: String,
    pub ship_name: String,
    pub equipment: Vec<String>,
}

/// A door connecting two rooms.
#[derive(Debug, Clone)]
pub struct DoorDef {
    pub connects_to: String,
    pub direction: String,
}

// ── Crew roster (loaded from data/npc/crew.ron) ──

/// One member of the ship's crew (v0.937 infinite-of-x: was a hardcoded match in spawn; since
/// increment 3 of docs/design/ship-homes-and-logistics.md each names its POST, a room of the
/// ship, instead of a Pioneer room type). Who they ARE; data/npc/chores.ron drives what they
/// DO. Disk-first, embedded fallback.
#[derive(Debug, Clone, Deserialize)]
pub struct CrewDef {
    /// The room they belong to (a room id of the relay's world, ship_world.rs): a player's
    /// first visit there earns this crew member's greeting.
    pub post: String,
    pub npc_type: String,
    pub name: String,
    pub role: String,
    pub description: String,
    /// Whether they eat (a maintenance bot does not): an eater comes to the mess hall for its
    /// meals and takes them from the ship's stores, the same stock players take theirs from
    /// (ship_stores.rs).
    #[serde(default = "default_eats")]
    pub eats: bool,
    /// Where their meals come from: "crew" (the ship's company: every meal from the ship's
    /// stores) or "homestead" (an NPC household on a homestead: mostly from its own land,
    /// `npc_homestead_self_provided` in data/food/ship_stores.ron).
    #[serde(default = "default_household")]
    pub household: String,
    pub dialog: Vec<String>,
    pub greetings: Vec<String>,
}

fn default_eats() -> bool {
    true
}

fn default_household() -> String {
    "crew".to_string()
}

fn crew_defs() -> &'static [CrewDef] {
    static REG: std::sync::OnceLock<Vec<CrewDef>> = std::sync::OnceLock::new();
    REG.get_or_init(|| {
        let text = std::fs::read_to_string("data/npc/crew.ron").unwrap_or_else(|e| {
            humanity_core::embedded_data::note_builtin_copy("npc/crew.ron", format_args!("data/npc/crew.ron could not be read ({e})"));
            include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/npc/crew.ron")).to_string()
        });
        match ron::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                tracing::error!("crew.ron parse error ({e}); the ship spawns no crew");
                Vec::new()
            }
        }
    })
}

// ── Crew chores (loaded from data/npc/chores.ron) ──

/// One chore an ambient crew NPC can perform: walk to its site (`spot` in `place`), dwell
/// there "working" for `duration_secs`, then rotate to the next allowed chore.
/// Data-driven per the infinite-of-X rule; see schemas/chore.toml.
#[derive(Debug, Clone, Deserialize)]
pub struct ChoreDef {
    pub id: String,
    pub label: String,
    /// The room it happens in (a room id of the relay's world, ship_world.rs).
    pub place: String,
    /// Where in that room: room-local (x, z) metres from its min corner. Increment 3: the
    /// Pioneer's chores stood at their room's centre, and the Commons' centre is inside its
    /// room block, behind walls.
    pub spot: (f32, f32),
    pub duration_secs: f32,
    /// Roles allowed to do this chore; empty = any crew NPC.
    pub roles: Vec<String>,
    /// A meal (increment 3): never in the rotation; a crew member who eats does it when its
    /// meal is due, and takes one meal from the ship's stores in this place when it is done
    /// (ship_stores.rs).
    #[serde(default)]
    pub meal: bool,
}

/// Event emitted by `GameWorld::tick` when a crew NPC's chore state changes
/// (or, throttled, while it travels). The relay sends the first kind as
/// `game_npc_update` messages so clients can render crew actually doing
/// things: position + the human-readable chore label, and where they walk to
/// (a straight line at `CHORE_WALK_SPEED`, which each game draws by itself).
/// The second kind is for judging who has them in view (game_interest.rs).
#[derive(Debug, Clone, Serialize)]
pub struct NpcChoreEvent {
    pub entity_id: u64,
    pub name: String,
    pub position: [f32; 3],
    pub chore_id: String,
    pub chore_label: String,
    /// "traveling" | "working" | "completed"
    pub chore_state: String,
    pub room_id: String,
    /// Where they are walking to.
    pub to: Option<[f32; 3]>,
    /// They were walking there already: nothing new but the place.
    pub on_the_way: bool,
}

/// Walking speed for a crew NPC traveling to a chore site (m/s). Faster than
/// the old wander drift (0.4) so travel reads as purposeful walking.
pub const CHORE_WALK_SPEED: f32 = 1.1;

/// How often a traveling NPC's position is reported (seconds), so that who
/// has it in view is judged again. State transitions (assigned / working /
/// completed) always are, and those are what clients are sent.
pub const NPC_POSITION_BROADCAST_INTERVAL: f64 = 0.5;

/// Deterministic chore rotation: which entry of an NPC's ALLOWED chore list
/// it does next. `npc_seq` staggers crew so they don't all start on the same
/// chore; `chores_done` advances the rotation one step per completed chore.
/// Pure logic (no world, no RNG) so it is directly unit-testable.
pub fn next_chore_index(npc_seq: usize, chores_done: u64, chore_count: usize) -> Option<usize> {
    if chore_count == 0 {
        return None;
    }
    Some(((npc_seq as u64 + chores_done) % chore_count as u64) as usize)
}

/// Straight-line movement step toward a target (no pathfinding exists in the
/// engine yet -- an accepted, honest limitation of this first slice). Returns
/// the new position and whether the mover arrived this step. Never overshoots:
/// when the remaining distance fits inside this step, snaps to the target.
/// Pure logic so travel timing is directly unit-testable.
pub fn step_toward(pos: [f32; 3], target: [f32; 3], speed: f32, dt: f32) -> ([f32; 3], bool) {
    let d = [target[0] - pos[0], target[1] - pos[1], target[2] - pos[2]];
    let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let step = (speed * dt).max(1e-6);
    if dist <= step {
        (target, true)
    } else {
        let k = step / dist;
        ([pos[0] + d[0] * k, pos[1] + d[1] * k, pos[2] + d[2] * k], false)
    }
}

/// Indices into `chores` that a crew member with `role` may perform in its rotation
/// (a chore with an empty roles list is open to everyone; a meal is never in the rotation,
/// it comes when the meal is due, `GameWorld::meal_due`).
pub fn allowed_chore_indices(chores: &[ChoreDef], role: &str) -> Vec<usize> {
    chores
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.meal && (c.roles.is_empty() || c.roles.iter().any(|r| r == role)))
        .map(|(i, _)| i)
        .collect()
}

// ── Perception response types ──

/// Room info returned by spatial queries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomInfo {
    pub id: String,
    pub name: String,
    pub room_type: String,
    pub deck: String,
    pub ship: String,
    pub exits: Vec<DoorInfo>,
}

/// Door/exit info for perception responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoorInfo {
    pub direction: String,
    pub connects_to: String,
    pub room_name: String,
}

/// Brief entity info for nearby-entity queries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityBrief {
    pub entity_id: u64,
    pub entity_type: String,
    pub name: Option<String>,
    pub distance: f32,
    pub position: [f32; 3],
    pub interactable: bool,
}

/// Quest progress payload returned by `record_room_visit` or
/// `record_npc_talk`. `step_id` is the room id (for explore_ship) or NPC
/// name (for meet_the_crew). `room_id` is kept as an alias of step_id for
/// backward compatibility with AI clients that consumed the v0.167 shape.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestProgress {
    pub quest_id: String,
    pub step_id: String,
    /// Alias of step_id; preserved for v0.167 compatibility.
    pub room_id: String,
    pub visited_count: usize,
    pub total: usize,
    pub complete: bool,
}

/// Reward payload returned by `apply_quest_reward` when a quest finishes.
/// Drives the `game_quest_reward` private event so the player sees what
/// they earned. xp_total / reputation_total are the post-application stats
/// so AI agents don't need a follow-up query to read them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestReward {
    pub quest_id: String,
    pub xp: u64,
    pub reputation: u64,
    pub message: String,
    pub xp_total: u64,
    pub reputation_total: u64,
}

// ── Room equipment definitions (from data/rooms.ron) ──

/// Storage-class equipment that the survey_storage quest cares about.
/// Anything matching gets `"storage": true` in its components and counts
/// toward the quest goal when interacted with.
fn is_storage_equipment(equip: &str) -> bool {
    matches!(
        equip,
        "locker" | "medicine_cabinet" | "tool_cabinet"
        | "spare_parts_bin" | "harvest_bin" | "inventory_terminal"
    )
}

/// One room type's furniture/equipment list, from data/ships/room_equipment.ron
/// (v0.937 infinite-of-x: was a hardcoded match here). Disk-first so a server
/// operator can retheme rooms; embedded fallback so a zero-file install still
/// furnishes the ship.
#[derive(Debug, Clone, Deserialize)]
pub struct RoomEquipmentDef {
    pub room_type: String,
    pub items: Vec<String>,
}

fn room_equipment_defs() -> &'static [RoomEquipmentDef] {
    static REG: std::sync::OnceLock<Vec<RoomEquipmentDef>> = std::sync::OnceLock::new();
    REG.get_or_init(|| {
        let text = std::fs::read_to_string("data/ships/room_equipment.ron").unwrap_or_else(|e| {
            humanity_core::embedded_data::note_builtin_copy(
                "ships/room_equipment.ron",
                format_args!("data/ships/room_equipment.ron could not be read ({e})"),
            );
            include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ships/room_equipment.ron")).to_string()
        });
        match ron::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                tracing::error!("room_equipment.ron parse error ({e}); rooms spawn unfurnished");
                Vec::new()
            }
        }
    })
}

fn room_equipment(room_type: &str) -> Vec<String> {
    room_equipment_defs()
        .iter()
        .find(|d| d.room_type == room_type)
        .map(|d| d.items.clone())
        .unwrap_or_default()
}

// ── GameWorld ──

/// Server-authoritative game world state.
pub struct GameWorld {
    pub entities: HashMap<u64, GameEntity>,
    pub next_entity_id: u64,
    /// The shared world's clock, game seconds since the world began. It runs
    /// `time_scale` game seconds per real second; every game in the world
    /// follows it (`game_time_sync`, `engine::net_route`).
    pub game_time: f64,
    /// Game seconds per real second (the server setting `world_time_scale`,
    /// 1, real time, unless an admin set another). Only the clock runs at it:
    /// the crew walk and do their chores in real seconds, so a figure never
    /// sprints at a faster speed.
    pub time_scale: f64,
    /// THE SHARED WORLD'S CALENDAR (docs/design/game-clock.md): the date it began, a day number
    /// (`humanity_core::civil_date`). A new world begins today; the date everyone in it reads, its
    /// sky, seasons and crops follow from it and the clock. An admin may set the date
    /// (server_settings_update.rs `set_world_date`). Saved with the world.
    pub starts_on: i64,
    pub tick_rate: f32,
    /// The ship's rooms: its shared zones and the labelled volumes in them, from the ship file
    /// (ship_world.rs `shared_rooms`; increment 3, until which these were the Pioneer's).
    pub rooms: Arc<Vec<ShipRoom>>,
    /// Where each of them is (ship_world.rs).
    pub room_finder: Arc<super::ship_world::RoomFinder>,
    /// The ship file's id ("mothership-1").
    pub ship_name: String,
    /// Crew chore catalog from data/npc/chores.ron. Empty when the file is
    /// missing/unparseable -- crew then fall back to the old wander drift.
    pub chores: Vec<ChoreDef>,
    /// The ship's food stores and who eats from them (data/food/ship_stores.ron, ship_stores.rs).
    pub provisions: super::ship_stores::Provisions,
    /// When each PERSON (by key) may next take a meal from the stores, game seconds: a player
    /// takes one meal a meal interval, like the crew (ship_stores.rs `take_meal`). Kept by key,
    /// not on the player's entity, so stepping out of the world and back in does not reset it;
    /// not saved with the world (a restart forgets it, and the next meal is simply allowed).
    pub player_next_meal: HashMap<String, f64>,
    /// When each PERSON (by key) last had a changed look accepted (2026-11-09, the look; seconds of
    /// the relay's own clock, `look_clock`): at most one every `player_look::LOOK_EVERY_S`, so a
    /// modified client cannot flood the people near it or flicker its body at them. By key, not on
    /// the entity, for the same reason as the meals; not saved.
    pub look_accepted: HashMap<String, f64>,
    /// Which mode the fleet's stores run in (the server setting `fleet_supply_mode`, set by
    /// `RelayState::new` and by an admin's change, ship_stores.rs `FleetSupply`): unlimited
    /// unless an admin picked stocked.
    pub fleet_supply: super::ship_stores::FleetSupply,
    /// What the fleet ledger records and what things are worth (data/ship/fleet_ledger.ron,
    /// data/items.csv, data/ship_power.ron; fleet_ledger.rs).
    pub fleet_ledger: super::fleet_ledger::LedgerData,
    /// When each player's game last reported its power (game seconds, by key): how much one
    /// report may carry is held to the time since (fleet_ledger.rs `power_report`). Not saved.
    pub fleet_power_last: HashMap<String, f64>,
    /// Accumulator throttling traveling-NPC position broadcasts (not persisted).
    npc_broadcast_accum: f64,
    /// What has failed in the ship's air, and what was mended lately (ship_air_events.rs). Saved.
    pub air_events: Vec<humanity_systems::ship_air::AirEvent>,
    /// The holes in the ship, and the ones patched lately (ship_air_events.rs). Saved.
    pub air_holes: Vec<humanity_systems::sealing::Hole>,
    /// What this start could not read of the stored world (stored_world.rs), for the owner. Never saved.
    pub unread_at_start: Option<super::stored_world::Unread>,
    /// The mothership's plots (increment 1b of docs/design/ship-homes-and-logistics.md):
    /// what `assign_home` hands out, from the same ship file and home designs the game
    /// assembles from (a ship file on disk that does not load falls back to the copy built
    /// into the exe, `ShipPlots::load`). Empty only when neither loads (logged at startup):
    /// a game, which names its ship, is then refused at the join with its own reason
    /// ("no_ship", home_plots.rs `refused_join`), and a join naming no ship (a scripted
    /// player) spawns where `default_spawn_position` says, with no plot.
    pub ship_plots: Arc<humanity_ship::ship_structure::ShipPlots>,
    /// How fast a person may move aboard and who is in view of whom (increment 4,
    /// data/ship/shared_world.ron; crates/humanity-ship/src/moves.rs).
    pub rules: humanity_ship::moves::SharedWorldRules,
    /// Each player's own cell, by entity id (crowd/walker.rs): where they are, their allowance and corrections, their newest
    /// move, whom they see. Never saved.
    pub walkers: HashMap<u64, Arc<Walker>>,
    /// Everybody who walks here, apart from the world's lock (crowd/mod.rs). Never saved.
    pub crowd: Arc<Crowd>,
    /// How many times somebody had stepped when `entities` were last brought up to date (`places_now`).
    pub(crate) places_at: u64,
    /// Which homes each player was let into, by entity id (home_doors.rs). Never saved.
    pub home_doors: super::home_doors::Doors,
    /// The ship file's transit links in its shared zones (crates/humanity-ship/src/transit.rs), what a declared
    /// jump there is checked against. Empty on today's ship, which has no teleporter aboard.
    pub transit: Arc<Vec<humanity_ship::transit::TransitLink>>,
    /// How far it is right round the ship's floor, metres (`Floor::round_m`): the speed check measures the shorter way.
    pub round_m: Option<f32>,
    /// The ship's tram tracks: by their timetable the relay knows a ride from a leap (move_check.rs).
    pub tracks: Arc<Vec<humanity_ship::tram::KeptTrack>>,
    /// Each vehicle's own speed, metres a second, by its item id (data/vehicles/kits.ron): what a
    /// move declared as driving may go at, when faster than on foot.
    pub vehicle_speeds: Arc<HashMap<String, f32>>,
    /// The bunks that stand on the ship for people no home is free for (data/ship/barracks.ron).
    pub bunks: u32,
    /// Which homes are lived in, as everyone is told it (home_plots.rs). Never saved.
    pub lived_in: super::home_plots::LivedIn,
    /// Who is which sun over the town square's floor map (map_suns.rs). Never saved.
    pub map_suns: super::map_suns::MapSuns,
    /// The building pieces kept in the shared world, and which frames each player has in view
    /// (ship homes increment 5, shared_build.rs). Each piece is its own database row.
    pub pieces: super::shared_build::PieceBook,
    /// The kinds of home a player can start in (ship homes increment 6, data/homes/starts.ron,
    /// crates/humanity-ship/src/starts.rs): which kind of plot a join's `start` asks for, and the words a
    /// `game_home` answer offers each kind in. The same file the game reads.
    pub starts: humanity_ship::starts::Starts,
}

/// Where a joining player lives and arrives (increment 1b): their plot (None for a guest,
/// when no plot of the kind they asked for is free) and the spawn point, in ship metres at eye
/// height. Increment 6 adds which start the plot held is, and for a guest, which kind was full
/// and how many of each kind are free (`add_to_welcome`).
#[derive(Debug, Clone, PartialEq)]
pub struct HomeAssignment {
    pub plot: Option<humanity_ship::ship_structure::PlotArrival>,
    pub spawn: [f32; 3],
    /// The start the plot held is (`start_of_kind`), "" for a guest.
    pub start: String,
    /// The start asked for when no plot of its kind was free and the player held none: why they
    /// are a guest. None for a player with a plot, and for a guest whose join named no ship.
    pub full: Option<String>,
    /// They are a guest because homes on this server are not open yet and none is held for them (homes_away.rs `homes_for`).
    pub not_open: bool,
    /// For a guest: every offered start with how many homes of its kind can be had now (homes_away.rs
    /// `to_be_had`), in the starts file's order. Empty for a player with a plot. Counts only: never who holds the
    /// others (plan 3.11).
    pub free: Vec<(String, u32)>,
}

impl HomeAssignment {
    /// The welcome's `home_plot`: {id, kind, start, origin, size}, or null for a guest.
    pub fn home_plot_json(&self) -> serde_json::Value {
        match &self.plot {
            Some(p) => serde_json::json!({
                "id": p.id,
                "kind": p.kind,
                "start": self.start,
                "origin": [p.origin.0, p.origin.1, p.origin.2],
                "size": [p.size.0, p.size.1, p.size.2],
            }),
            None => serde_json::Value::Null,
        }
    }

    /// For a guest only (ship homes increment 6, plan 3.5): `"home_full"`, the start they asked
    /// for when none of its kind was free, and `"home_free"`, {start id: how many free} for every
    /// offered start, so their game can say which homes they could choose instead (plan 3.7).
    /// While homes on this server are not open yet, `"home_not_open": true` instead of the first. A player with a plot gets
    /// none of them. Counts, never who lives where (plan 3.11).
    pub fn add_to_welcome(&self, welcome: &mut serde_json::Value) {
        if self.plot.is_some() {
            return;
        }
        let Some(w) = welcome.as_object_mut() else { return };
        if let Some(full) = &self.full {
            w.insert("home_full".into(), serde_json::json!(full));
        }
        if self.not_open {
            w.insert("home_not_open".into(), serde_json::json!(true));
        }
        if !self.free.is_empty() {
            let free: serde_json::Map<String, serde_json::Value> = self.free.iter().map(|(id, n)| (id.clone(), serde_json::json!(n))).collect();
            w.insert("home_free".into(), serde_json::Value::Object(free));
        }
    }
}

/// The start a plot of `kind` holds: the first offered start of that kind (`Starts::for_plot_kind`),
/// else the first start of that kind at all, else the kind itself (a plot kind no start names yet,
/// which nobody can ask for).
pub fn start_of_kind(starts: &humanity_ship::starts::Starts, kind: &str) -> String {
    starts
        .for_plot_kind(kind)
        .or_else(|| starts.starts.iter().find(|s| s.plot_kind == kind))
        .map(|s| s.id.clone())
        .unwrap_or_else(|| kind.to_string())
}

/// What a `game_join` says about the joiner's own home (increment 1b), both from the game
/// (engine/home_plot.rs `add_join_fields`):
///   `ship_hash`  the ship the joiner draws. Only a join naming THIS relay's ship claims a
///                plot: a plot is where a home stands, and only a game drawing this ship
///                has a home here. One naming another ship is refused at the join, before
///                anything is spawned (home_plots.rs `refused_join`), and so is one naming
///                an EMPTY ship (a game whose own ship did not load; round 4 of the 1b
///                review: "" was refused as another ship, or, on a relay with no ship,
///                taken as this one). One without the field (a scripted player or an AI
///                agent that has not asked /api/server-info) is a guest (the
///                second review of 1b: such a join used to claim a plot for good, so two
///                quick test bots filled the ship).
///   `home_spawn` [x, z], the player's own home's door, plot-local metres: they arrive there
///                on whichever plot they get, kept inside it (`PlotArrival::arrival`). None:
///                the middle of the plot.
///   `start`      the kind of home they ask for (ship homes increment 6, a row of
///                data/homes/starts.ron: "cabin", "homestead"). Only for a plot they do not hold
///                yet: a plot they hold is kept whatever they ask (`assign_home`). Unknown, not
///                offered or absent: the default start (`Starts::resolve`).
///   `wake`       only on the join a RESPAWN causes (game-setting-and-intro.md 5.6, rung 2;
///                the game's engine/wake.rs `join_field`): the respawner to wake at, which
///                this relay checks and stands them at (`assign_home`, `wake_spawn`), and a
///                new body in their fleet ledger (`fleet_ledger::record_body`). Also on the join of somebody who
///                lives in a friend's home and comes into the world (`JoinWake::rest`).
///   `lives_in`   never read from the join: the home of somebody else they live in and asked to stand in, once this
///                relay has found that their permit works (home_shared.rs `lives_there`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinHome {
    pub ship_hash: Option<String>,
    pub door: Option<(f32, f32)>,
    pub start: Option<String>,
    pub wake: Option<JoinWake>,
    pub lives_in: Option<String>,
}

/// Where a respawning player asks to wake (`JoinHome::wake`): `place` "home" with `at`, the
/// floor outside their own home's pod in PLOT-LOCAL metres (so it holds on whichever plot this
/// relay gives them, upstairs included); or the zone id of one of the ship's respawners
/// (`ShipPlots::wake`, from data/machines/ship.ron), which this relay looks up itself; or the plot of a home they
/// share, with `at` in that home's metres and the household `permit` that says they live there (home_shared.rs).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinWake {
    pub place: String,
    pub at: Option<(f32, f32, f32)>,
    pub permit: Option<humanity_core::build_permission::Permit>,
    /// They come into the world where they live: nobody died, and no new body is written down.
    pub rest: bool,
}

impl JoinWake {
    /// Read from a join's `wake`: a place id (1 to 64 of a-z, 0-9, - and _) and, when given,
    /// exactly three finite numbers. Anything else is no wake at all.
    pub fn from_value(v: &serde_json::Value) -> Option<JoinWake> {
        let place = v.get("place")?.as_str()?;
        let id_ok = !place.is_empty() && place.len() <= 64 && place.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
        if !id_ok {
            return None;
        }
        let at = match v.get("at") {
            None | Some(serde_json::Value::Null) => None,
            Some(a) => match a.as_array()?.as_slice() {
                [x, y, z] => {
                    let (x, y, z) = (x.as_f64()? as f32, y.as_f64()? as f32, z.as_f64()? as f32);
                    if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                        return None;
                    }
                    Some((x, y, z))
                }
                _ => return None,
            },
        };
        let permit = v.get("permit").and_then(|p| serde_json::from_value(p.clone()).ok());
        Some(JoinWake { place: place.to_string(), at, permit, rest: v.get("rest").and_then(|r| r.as_bool()).unwrap_or(false) })
    }
}

/// Where a respawning player is stood (`JoinHome::wake`), when this relay agrees: their own
/// home's pod ("home" with `at`, in the metres of their home's own file, kept inside the plot they hold, its floor anywhere
/// from the plot's deck to its top); one of the ship's respawners, a public one for anyone and a
/// cabin block's for its cabins (`ShipPlots::wake_eye`). A GUEST (no plot) always wakes at the
/// ship's public respawner, General Services, whatever they asked (they have no home pod aboard).
/// None, and the usual arrival at their door, when the ask is not theirs or names nothing here.
pub fn wake_spawn(sp: &humanity_ship::ship_structure::ShipPlots, w: &JoinWake, plot: Option<&humanity_ship::ship_structure::PlotArrival>) -> Option<glam::Vec3> {
    let Some(plot) = plot else { return sp.public_wake_eye() };
    if w.place == humanity_ship::respawners::HOME {
        return in_home(plot, w.at?);
    }
    sp.wake_eye(&w.place, Some(&plot.id))
}

/// The eye of somebody who stands at `at` in the home on `plot`, the metres of that home's own file; None outside it.
fn in_home(plot: &humanity_ship::ship_structure::PlotArrival, (x, y, z): (f32, f32, f32)) -> Option<glam::Vec3> {
    let inside = (0.0..=plot.size.0).contains(&x) && (0.0..=plot.size.1).contains(&y) && (0.0..=plot.size.2).contains(&z);
    inside.then(|| plot.home_to_ship(glam::Vec3::new(x, y + humanity_ship::ship_structure::SPAWN_EYE_HEIGHT_M, z)))
}

/// Why a `game_join` is refused before anything is spawned (home_plots.rs `refused_join`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinRefusal {
    /// It names a ship that is not this relay's: its positions could never agree with ours.
    OtherShip,
    /// It names a ship, and this relay has none (its ship file and the built-in copy both
    /// failed to load): the third review of 1b found such a relay told every game "a
    /// different ship from yours", which was not true and sent players looking for an update.
    NoShip,
    /// Its `ship_hash` is empty: the joiner's own ship did not load, so it draws none (round
    /// 4 of the 1b review: the first 1b game sent "" on the frame Enter World was pressed,
    /// and it was refused as another ship; on a relay with no ship "" matched the relay's
    /// empty hash and the join was taken as this ship's).
    NoShipNamed,
}

// The two below are functions of the relay and not methods of `ShipPlots`, the ship's type: the join
// they judge is the relay's, and once the ship is a crate of its own (the crate split's rung 2,
// 2026-11-02) only it may define methods on its types.

/// Why a join is refused at the join, None when it is not: one naming an empty ship
/// (`NoShipNamed`, whatever this relay has), one naming a ship this relay does not have
/// (`OtherShip`), or one naming a ship when this relay has none (`NoShip`). A join without
/// a `ship_hash` at all (a scripted player) is never refused here.
pub fn join_refusal(plots: &humanity_ship::ship_structure::ShipPlots, join: &JoinHome) -> Option<JoinRefusal> {
    let theirs = join.ship_hash.as_deref()?;
    if theirs.is_empty() {
        Some(JoinRefusal::NoShipNamed)
    } else if plots.ship_hash.is_empty() {
        Some(JoinRefusal::NoShip)
    } else {
        (theirs != plots.ship_hash).then_some(JoinRefusal::OtherShip)
    }
}

/// True when a join names this very ship: only such a join holds a plot. Never for an
/// empty hash, on either side.
pub fn is_this_ship(plots: &humanity_ship::ship_structure::ShipPlots, join: &JoinHome) -> bool {
    !plots.ship_hash.is_empty() && join.ship_hash.as_deref() == Some(plots.ship_hash.as_str())
}

impl JoinHome {
    /// Read from the raw `game_join`. A field of the wrong shape counts as absent, except a
    /// `ship_hash` that is not a string, which is read as empty and refused (`NoShipNamed`).
    /// A `start` is read only when it is a start id (1 to 32 of a-z, 0-9, - and _,
    /// `starts::is_start_id`); anything else asks for the default.
    pub fn from_join(raw: &serde_json::Value) -> Self {
        let ship_hash = raw.get("ship_hash").filter(|v| !v.is_null()).map(|v| v.as_str().unwrap_or("").to_string());
        let door = raw.get("home_spawn").and_then(|v| v.as_array()).and_then(|a| match a.as_slice() {
            [x, z] => Some((x.as_f64()? as f32, z.as_f64()? as f32)),
            _ => None,
        });
        let start = raw.get("start").and_then(|v| v.as_str()).filter(|s| humanity_ship::starts::is_start_id(s)).map(str::to_string);
        let wake = raw.get("wake").and_then(JoinWake::from_value);
        JoinHome { ship_hash, door, start, wake, lives_in: None }
    }
}

/// The id a plot is held under (the player's `did:hum:`), defined beside the table
/// (storage/plots.rs) because an account's erasure and export find its rows by it too.
pub use crate::relay::storage::plot_owner_id;

impl GameWorld {
    /// Initialize the game world from the ship (increment 3 of
    /// docs/design/ship-homes-and-logistics.md): its plots and rooms from the ship file, then
    /// the crew's chores, the ship's stores, and the crew, furniture and stores in the rooms.
    pub fn new() -> Self {
        let rules = humanity_ship::moves::SharedWorldRules::load(std::path::Path::new("data"));
        let mut world = Self {
            entities: HashMap::new(),
            next_entity_id: 1,
            game_time: 0.0,
            time_scale: crate::relay::storage::default_world_time_scale(),
            starts_on: humanity_core::civil_date::today(0),
            tick_rate: 20.0,
            rooms: Default::default(),
            room_finder: Default::default(),
            ship_name: String::new(),
            chores: Vec::new(),
            provisions: super::ship_stores::Provisions::load(),
            player_next_meal: HashMap::new(),
            look_accepted: HashMap::new(),
            fleet_supply: Default::default(),
            fleet_ledger: super::fleet_ledger::LedgerData::load(),
            fleet_power_last: HashMap::new(),
            npc_broadcast_accum: 0.0,
            air_events: Vec::new(),
            air_holes: Vec::new(),
            unread_at_start: None,
            ship_plots: Default::default(),
            crowd: Arc::new(Crowd::new(Ground::bare(rules.clone()))),
            rules,
            walkers: HashMap::new(),
            places_at: 0,
            home_doors: Default::default(),
            transit: Default::default(),
            round_m: None,
            tracks: Default::default(),
            vehicle_speeds: Arc::new(super::move_check::vehicle_speeds(std::path::Path::new("data"))),
            bunks: humanity_ship::barracks::Barracks::load(std::path::Path::new("data")).map_or_else(
                |e| {
                    tracing::error!("Game: no bunks to give: {e}");
                    0
                },
                |b| b.bunks_standing(),
            ),
            lived_in: Default::default(),
            map_suns: Default::default(),
            pieces: Default::default(),
            // Before the ship, whose load counts each start's plots (increment 6).
            starts: humanity_ship::starts::Starts::load(std::path::Path::new("data")),
        };
        world.load_ship();
        world.load_chores();
        world.populate_ship_entities();
        world.crowd.follow(&world);
        world.crowd.crew_is(world.crew());
        world
    }

    /// Load the crew chore catalog from data/npc/chores.ron. A chore whose place is not a room
    /// of the ship, whose spot lies outside that room, or whose site stands on a plot (someone's
    /// home) is dropped with a warning: a typo must not strand an NPC walking forever toward
    /// nowhere, nor walk the crew into a home. A file that is missing or does not parse is
    /// replaced by the copy built into the exe (logged as such, like crew.ron and the ship
    /// file): a relay in a folder with no data/ still gets the ship, the crew and the stores
    /// from their built-in copies, and with no chores its crew stood in the Commons' middle,
    /// inside the walled room block, and wandered through its walls (the review of increment
    /// 3, finding 11). The wander drift now runs only if the built-in copy is empty too, which
    /// a test rules out.
    fn load_chores(&mut self) {
        self.load_chores_at(std::path::Path::new("data/npc/chores.ron"));
    }

    /// `load_chores` from a given file (the tests point it at a missing one and a broken one).
    pub(crate) fn load_chores_at(&mut self, file: &std::path::Path) {
        // The built-in copy is named only AFTER the disk read, in both fallbacks: the rigs'
        // compiled-in check (scripts/lib/compiled-in.js) counts a read as disk-first by that.
        let path = file.display().to_string();
        let contents = std::fs::read_to_string(file).unwrap_or_else(|e| {
            humanity_core::embedded_data::note_builtin_copy("npc/chores.ron", format_args!("{path} could not be read ({e})"));
            include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/npc/chores.ron")).to_string()
        });
        let chores: Vec<ChoreDef> = match ron::from_str(&contents) {
            Ok(v) => v,
            Err(e) => {
                humanity_core::embedded_data::note_builtin_copy("npc/chores.ron", format_args!("{path} does not parse ({e})"));
                ron::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/npc/chores.ron"))).unwrap_or_else(|e| {
                    tracing::error!("The built-in chores do not parse either ({e}); the crew will wander instead of doing chores");
                    Vec::new()
                })
            }
        };
        let (valid, dropped): (Vec<ChoreDef>, Vec<ChoreDef>) = chores.into_iter().partition(|c| self.chore_site_of(c).is_some());
        for c in &dropped {
            tracing::warn!("Chore '{}' at '{}' {:?} is not a place of the ship, is outside it, or stands on a plot -- dropped", c.id, c.place, c.spot);
        }
        tracing::info!("Loaded {} crew chores from {}", valid.len(), path);
        self.chores = valid;
    }

    /// The ship's plots and rooms, from one load of the ship file (`ShipStructure::ship_for_relay`:
    /// the file on disk, else the copy built into the exe), so the two cannot disagree. A
    /// failure of both is logged and leaves no plots and no rooms: a game's join is then
    /// refused with reason "no_ship" (home_plots.rs `refused_join`), and a join naming no ship
    /// spawns with no plot.
    fn load_ship(&mut self) {
        match humanity_ship::ship_structure::ShipStructure::ship_for_relay(std::path::Path::new("data")) {
            Ok(ship) => {
                let mut p = humanity_ship::ship_structure::ShipPlots::of_ship(&ship);
                // Its respawners (a cabin block's, General Services'), from the ship's machine
                // rows: where a respawn's join may ask to wake (game-setting-and-intro.md rung 2);
                // and the spots newcomers arrive on.
                p.read_rows(&ship, std::path::Path::new("data"));
                tracing::info!("Game: ship {} ({}) has {} plot(s), {} respawner(s) of its own and {} spots to arrive on", p.ship_id, p.ship_hash, p.plots.len(), p.wake.len(), p.arrivals.spots.len());
                // Each start a player may ask for, and how many plots of its kind the ship has
                // (increment 6): a start whose kind has no plot here can never be given.
                for s in self.starts.offered() {
                    match p.plots.iter().filter(|q| q.kind == s.plot_kind).count() {
                        0 => tracing::warn!("Game: the {} start lives on {} plots and this ship has none: nobody can be given one", s.id, s.plot_kind),
                        n => tracing::info!("Game: the {} start has {n} {} plot(s)", s.id, s.plot_kind),
                    }
                }
                self.home_doors = super::home_doors::Doors::of(&p);
                self.ship_plots = Arc::new(p);
                self.load_ship_rooms(&ship);
                // Its transit links, by id (increment 4): a declared jump in a shared zone must be one.
                self.transit = Arc::new(ship.transit_links());
                self.round_m = ship.round_m();
                self.tracks = Arc::new(ship.tram_tracks().iter().map(|t| t.kept()).collect());
                // Where pieces may be built, and what they may be (increment 5, shared_build.rs).
                self.pieces.set_ship(&ship);
            }
            Err(e) => tracing::error!("Game: the ship did not load ({e}); nobody gets a plot, and the world has no rooms"),
        }
    }

    /// Where a chore happens: its spot in its place, at standing height. None when the place
    /// is not a room, the spot lies outside the room, or the site stands on a plot.
    pub fn chore_site_of(&self, c: &ChoreDef) -> Option<[f32; 3]> {
        let room = self.room(&c.place)?;
        let (x, z) = c.spot;
        if !(x >= 0.0 && z >= 0.0 && x <= room.size[0] && z <= room.size[2]) {
            return None;
        }
        let site = super::ship_world::room_point(room, Some(c.spot));
        super::ship_world::plot_at(&self.ship_plots.plots, site).is_none().then_some(site)
    }

    /// Furnish each room (data/ships/room_equipment.ron, by room type; one in several parts, as a street is, in its first), stand the ship's food
    /// stores (ship_stores.rs), and put each crew member (data/npc/crew.ron) at work.
    fn populate_ship_entities(&mut self) {
        // The town centre beside Main Street is the one with a crew and with furniture an AI agent is told of.
        let ours = |r: &&ShipRoom| humanity_ship::room_types::whole_room(&r.id) == r.id && super::ship_world::beside_main_street(r);
        let rooms: Vec<ShipRoom> = self.rooms.iter().filter(ours).cloned().collect();
        for room in &rooms {
            let room_center = super::ship_world::room_point(room, None);
            // Spread the room's furniture (data/ships/room_equipment.ron, by room type) on a
            // ring around its middle. The relay's furniture is for AI agents' perception and the
            // survey_storage quest; the game does not draw it.
            let equipment = room_equipment(&room.room_type);
            for (i, equip) in equipment.iter().enumerate() {
                let angle = (i as f32) * std::f32::consts::TAU / equipment.len().max(1) as f32;
                let spread = room.size[0].min(room.size[2]) * 0.3;
                let pos = [
                    room_center[0] + angle.cos() * spread,
                    room_center[1],
                    room_center[2] + angle.sin() * spread,
                ];

                let id = self.next_entity_id;
                self.next_entity_id += 1;
                self.entities.insert(id, GameEntity {
                    entity_type: equip.clone(),
                    position: pos,
                    rotation: [0.0, 0.0, 0.0, 1.0],
                    owner: None,
                    components: serde_json::json!({
                        "interactable": true,
                        // Built from the files at every start (ship_world.rs
                        // `carry_over_ship_state`): a stored world never moves it.
                        "ship_built": true,
                        "room_id": room.id,
                        "description": format!("{} in {}", equip, room.name),
                        // Storage flag for the survey_storage quest (v0.172).
                        // True for cabinets / bins / lockers across rooms.
                        "storage": is_storage_equipment(equip),
                    }),
                    last_update: 0.0,
                });
            }
        }

        // The ship's food stores (ship_stores.rs): the crew and the players eat from them.
        self.spawn_stores();

        // The crew (data/npc/crew.ron, v0.937; posts since increment 3). Each has a wander
        // block so they drift around their post, plus a 'role' field that AI agents see in
        // perception responses, plus a 'dialog' array returned by handle_game_interact so AI
        // agents (and humans) get a bit of personality back when they interact. Makes the
        // ship feel crewed even when no humans are connected.
        //
        // Chore AI (data-driven, see data/npc/chores.ron): each crew NPC is
        // also a `chore_agent` with a stable `npc_seq`. When the chore catalog
        // is loaded, tick() replaces the wander drift with a real task loop
        // (walk to a chore site, dwell "working", rotate to the next chore);
        // the wander block remains only as a fallback for an empty catalog.
        //
        // Each starts AT WORK, on the site of the first chore of its rotation: the Pioneer's
        // crew started in the middle of their room, and the Commons' middle is inside its
        // room block, behind walls. A crew member whose post is not a room of the ship is
        // left out with a warning.
        let mut npc_seq: u64 = 0;
        for crew in crew_defs() {
            let Some(room) = rooms.iter().find(|r| r.id == crew.post) else {
                tracing::warn!("Crew member {} names unknown post '{}'; left out", crew.name, crew.post);
                continue;
            };
            let allowed = allowed_chore_indices(&self.chores, &crew.role);
            let start = next_chore_index(npc_seq as usize, 0, allowed.len())
                .and_then(|slot| self.chore_site_of(&self.chores[allowed[slot]]))
                .unwrap_or_else(|| super::ship_world::room_point(room, None));
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            let components = serde_json::json!({
                "interactable": true,
                // Built from the files at every start; a stored world carries over only its meal
                // clock, meals and place in its rotation (ship_world.rs `carry_over_ship_state`).
                "ship_built": true,
                "room_id": room.id,
                "name": crew.name,
                "role": crew.role,
                "description": crew.description,
                "dialog": crew.dialog,
                "greetings": crew.greetings,
                // Chore AI wiring: stable per-crew rotation offset + the
                // live activity label clients show ("Tending the apothecary
                // towers"). `chores_done` advances the rotation.
                "chore_agent": true,
                "npc_seq": npc_seq,
                "chores_done": 0,
                "activity": crew.description,
                // Meals (ship_stores.rs): whether they eat, and where their meals come from.
                "eats": crew.eats,
                "household": crew.household,
                "wander": {
                    "min_x": room.position[0] + 1.0,
                    "max_x": room.position[0] + room.size[0] - 1.0,
                    "min_z": room.position[2] + 1.0,
                    "max_z": room.position[2] + room.size[2] - 1.0,
                    "speed": 0.4,
                    "y": start[1],
                },
            });
            self.entities.insert(id, GameEntity {
                entity_type: crew.npc_type.clone(),
                position: start,
                rotation: [0.0, 0.0, 0.0, 1.0],
                owner: None,
                components,
                last_update: 0.0,
            });
            npc_seq += 1;
        }

        // Every eater's meal clock, staggered so they come to eat one at a time (ship_stores.rs).
        self.restart_meal_clocks();

        tracing::info!("Populated {} ship entities across {} rooms",
            self.entities.len(), self.rooms.len());
    }

    // ── Entity management ──

    /// Spawn a player entity owned by the given public key, at `position` ([0, 1, 0] means
    /// "nowhere named": `default_spawn_position`, the Commons). Grants the explore_ship starter
    /// quest (ship_world.rs `explore_quest`), the room they spawn in, if any, already visited.
    /// A player who spawns on their own plot is in no room: increment 3 dropped the old
    /// fallback that counted every such spawn as the Pioneer's "quarters".
    pub fn spawn_player(&mut self, owner_key: &str, position: [f32; 3]) -> u64 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;

        let spawn_pos = if position == [0.0_f32, 1.0, 0.0] {
            self.default_spawn_position()
        } else {
            position
        };

        let spawn_room_id = self.room_for_position(spawn_pos).map(|r| r.id);
        let quest = self.explore_quest(spawn_room_id.as_deref());

        let entity = GameEntity {
            entity_type: "player".to_string(),
            position: spawn_pos,
            rotation: [0.0, 0.0, 0.0, 1.0],
            owner: Some(owner_key.to_string()),
            components: serde_json::json!({
                "health": 100.0,
                "stamina": 100.0,
                "inventory": [],
                // RPG-ish progression. Earned by completing quests.
                "xp": 0,
                "reputation": 0,
                "completed_quests": [],
                "current_quest": quest,
                // The plot the relay holds for them (set_home_plot, on every join).
                "home_plot": null,
            }),
            last_update: self.game_time,
        };
        self.entities.insert(id, entity);
        self.walkers.insert(id, Arc::new(Walker::new(id, owner_key, spawn_pos, &self.rules.moving)));
        id
    }

    /// Find the resident NPC in a room (by room_id component) and return
    /// a random greeting line. None if no NPC, no greetings, or empty array.
    /// Used by handle_game_position_update on first room entry to surface
    /// "Welcome to medical, state your symptom" etc.
    pub fn pick_room_greeting(&self, room_id: &str) -> Option<(String, String)> {
        let npc = self.entities.values().find(|e| {
            e.components.get("room_id").and_then(|v| v.as_str()) == Some(room_id)
                && e.components.get("greetings").is_some()
        })?;
        let speaker = npc.components.get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string();
        let lines = npc.components.get("greetings")?.as_array()?;
        if lines.is_empty() { return None; }
        use rand::RngExt;
        let idx = rand::rng().random_range(0..lines.len());
        let line = lines[idx].as_str()?.to_string();
        Some((speaker, line))
    }

    /// Mark a room as visited on the player's current explore_ship quest.
    /// Returns Some(progress) if this visit was new (drives the
    /// `game_quest_progress` / `game_quest_completed` broadcast), None if
    /// the room was already visited or the player has no explore_ship quest.
    /// Does NOT chain to the next quest — caller should call
    /// `apply_quest_reward` then `chain_next_quest` after a completion so
    /// the reward fires for the right quest.
    pub fn record_room_visit(
        &mut self,
        player_id: u64,
        room_id: &str,
    ) -> Option<QuestProgress> {
        let entity = self.entities.get_mut(&player_id)?;
        let quest = entity.components.get_mut("current_quest")?;
        if quest.get("id").and_then(|v| v.as_str()) != Some("explore_ship") {
            return None;
        }
        if quest.get("complete").and_then(|v| v.as_bool()).unwrap_or(false) {
            return None;
        }
        let visited = quest.get_mut("visited")?.as_array_mut()?;
        if visited.iter().any(|v| v.as_str() == Some(room_id)) {
            return None;
        }
        visited.push(serde_json::Value::String(room_id.to_string()));
        let visited_count = visited.len();
        let total = quest.get("total_rooms").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let complete = total > 0 && visited_count >= total;
        if complete {
            quest["complete"] = serde_json::Value::Bool(true);
        }
        Some(QuestProgress {
            quest_id: "explore_ship".to_string(),
            step_id: room_id.to_string(),
            room_id: room_id.to_string(),
            visited_count,
            total,
            complete,
        })
    }

    /// Promote the player to the next quest in the chain after the current
    /// one completes. Returns the new quest payload if a chain exists, None
    /// if the chain has ended. Idempotent: only fires when current_quest is
    /// complete and no follow-up has been set.
    pub fn chain_next_quest(&mut self, player_id: u64) -> Option<serde_json::Value> {
        let total_npcs = self.crew_npc_count();
        let total_storage = self.storage_entity_count();
        let entity = self.entities.get_mut(&player_id)?;
        let current_id = entity.components.get("current_quest")
            .and_then(|q| q.get("id"))
            .and_then(|v| v.as_str())?
            .to_string();
        let complete = entity.components.get("current_quest")
            .and_then(|q| q.get("complete"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !complete { return None; }

        let next = match current_id.as_str() {
            "explore_ship" => Some(serde_json::json!({
                "id": "meet_the_crew",
                "title": "Meet the crew",
                "description": "Talk to every named crew member to learn who's aboard.",
                "talked_to": [],
                "total_npcs": total_npcs,
                "complete": false,
                "reward": {
                    "xp": 200,
                    "reputation": 10,
                    "message": "You know the crew now. They know you.",
                },
            })),
            "meet_the_crew" => Some(serde_json::json!({
                "id": "survey_storage",
                "title": "Survey the storage",
                "description": "Inspect every storage container aboard the ship — lockers, cabinets, and bins.",
                "scanned": [],
                "total": total_storage,
                "complete": false,
                "reward": {
                    "xp": 300,
                    "reputation": 15,
                    "message": "Inventory's tracked. Chief Tan would approve.",
                },
            })),
            // survey_storage is the current end of the starter chain. Future
            // quests can be added here without touching the handlers.
            _ => None,
        };
        if let Some(ref q) = next {
            entity.components["current_quest"] = q.clone();
        }
        next
    }

    /// Total number of named crew NPCs (entities with both a `name` and a
    /// `dialog` field). Drives the meet_the_crew quest goal.
    fn crew_npc_count(&self) -> usize {
        self.entities.values().filter(|e| {
            e.components.get("name").is_some()
                && e.components.get("dialog").is_some()
        }).count()
    }

    /// Total number of storage entities in the world (lockers, cabinets,
    /// bins, etc. — anything with `components.storage == true`). Drives
    /// the survey_storage quest goal.
    fn storage_entity_count(&self) -> usize {
        self.entities.values().filter(|e| {
            e.components.get("storage").and_then(|v| v.as_bool()).unwrap_or(false)
        }).count()
    }

    /// Record that the player scanned a storage entity (interacted with a
    /// locker / cabinet / bin while on the survey_storage quest). Returns
    /// Some(progress) on a new scan, None otherwise.
    pub fn record_storage_scan(
        &mut self,
        player_id: u64,
        entity_id: u64,
    ) -> Option<QuestProgress> {
        // Verify the target is actually storage before doing anything.
        let is_storage = self.entities.get(&entity_id)
            .and_then(|e| e.components.get("storage"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !is_storage { return None; }

        let entity = self.entities.get_mut(&player_id)?;
        let quest = entity.components.get_mut("current_quest")?;
        if quest.get("id").and_then(|v| v.as_str()) != Some("survey_storage") {
            return None;
        }
        if quest.get("complete").and_then(|v| v.as_bool()).unwrap_or(false) {
            return None;
        }
        let scanned = quest.get_mut("scanned")?.as_array_mut()?;
        let id_value = serde_json::Value::Number(entity_id.into());
        if scanned.iter().any(|v| v == &id_value) {
            return None;
        }
        scanned.push(id_value);
        let scanned_count = scanned.len();
        let total = quest.get("total").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let complete = total > 0 && scanned_count >= total;
        if complete {
            quest["complete"] = serde_json::Value::Bool(true);
        }
        Some(QuestProgress {
            quest_id: "survey_storage".to_string(),
            step_id: entity_id.to_string(),
            room_id: entity_id.to_string(),
            visited_count: scanned_count,
            total,
            complete,
        })
    }

    /// Record that the player has spoken with an NPC. Returns Some(progress)
    /// if this NPC was new for the meet_the_crew quest, None otherwise.
    /// Auto-completes the quest when all NPCs have been spoken with.
    pub fn record_npc_talk(
        &mut self,
        player_id: u64,
        npc_name: &str,
    ) -> Option<QuestProgress> {
        let entity = self.entities.get_mut(&player_id)?;
        let quest = entity.components.get_mut("current_quest")?;
        if quest.get("id").and_then(|v| v.as_str()) != Some("meet_the_crew") {
            return None;
        }
        if quest.get("complete").and_then(|v| v.as_bool()).unwrap_or(false) {
            return None;
        }
        let talked = quest.get_mut("talked_to")?.as_array_mut()?;
        if talked.iter().any(|v| v.as_str() == Some(npc_name)) {
            return None;
        }
        talked.push(serde_json::Value::String(npc_name.to_string()));
        let talked_count = talked.len();
        let total = quest.get("total_npcs").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let complete = total > 0 && talked_count >= total;
        if complete {
            quest["complete"] = serde_json::Value::Bool(true);
        }
        Some(QuestProgress {
            quest_id: "meet_the_crew".to_string(),
            step_id: npc_name.to_string(),
            room_id: npc_name.to_string(), // alias for backward-compat
            visited_count: talked_count,
            total,
            complete,
        })
    }

    /// The name a crew member answers to, for an entity the player interacts with: Some only
    /// for a CREW member, an entity with a name AND lines to say (`dialog`), the same test
    /// `crew_npc_count` counts the meet-the-crew quest's total by. The ship's food stores carry
    /// a `name` for agents' perception and say nothing (the review of increment 3, finding 8).
    pub fn crew_name_of(&self, entity_id: u64) -> Option<String> {
        let c = &self.entities.get(&entity_id)?.components;
        c.get("dialog")?;
        c.get("name").and_then(|v| v.as_str()).map(String::from)
    }

    /// What a player's interaction with `entity_id` did to their quest: meeting a crew member
    /// (meet_the_crew), else scanning a storage entity (survey_storage). Called by
    /// handle_game_interact for every interaction that reached its target.
    pub fn record_interaction_quest(&mut self, player_id: u64, entity_id: u64) -> Option<QuestProgress> {
        let talked = self.crew_name_of(entity_id).and_then(|name| self.record_npc_talk(player_id, &name));
        talked.or_else(|| self.record_storage_scan(player_id, entity_id))
    }

    /// Apply the reward block from a player's just-completed current_quest:
    /// adds xp + reputation to the player's stats, appends the quest id to
    /// `completed_quests`, and returns the QuestReward (with running totals).
    /// Returns None if the player has no current_quest or it isn't complete.
    pub fn apply_quest_reward(&mut self, player_id: u64) -> Option<QuestReward> {
        let entity = self.entities.get_mut(&player_id)?;

        // Snapshot the quest reward before mutating anything else.
        let (quest_id, xp, rep, message) = {
            let quest = entity.components.get("current_quest")?;
            if !quest.get("complete").and_then(|v| v.as_bool()).unwrap_or(false) {
                return None;
            }
            let quest_id = quest.get("id")?.as_str()?.to_string();
            let reward = quest.get("reward")?;
            let xp = reward.get("xp").and_then(|v| v.as_u64()).unwrap_or(0);
            let rep = reward.get("reputation").and_then(|v| v.as_u64()).unwrap_or(0);
            let message = reward.get("message").and_then(|v| v.as_str()).unwrap_or("").to_string();
            (quest_id, xp, rep, message)
        };

        // Apply to player stats.
        let cur_xp = entity.components.get("xp").and_then(|v| v.as_u64()).unwrap_or(0);
        let cur_rep = entity.components.get("reputation").and_then(|v| v.as_u64()).unwrap_or(0);
        let xp_total = cur_xp + xp;
        let reputation_total = cur_rep + rep;
        entity.components["xp"] = serde_json::json!(xp_total);
        entity.components["reputation"] = serde_json::json!(reputation_total);

        // Track completion. completed_quests is a Vec<String>.
        if let Some(list) = entity.components.get_mut("completed_quests")
            .and_then(|v| v.as_array_mut())
        {
            if !list.iter().any(|v| v.as_str() == Some(quest_id.as_str())) {
                list.push(serde_json::Value::String(quest_id.clone()));
            }
        }

        Some(QuestReward {
            quest_id,
            xp,
            reputation: rep,
            message,
            xp_total,
            reputation_total,
        })
    }

    /// Where a joining player lives and arrives (increment 1b): for a join naming this ship
    /// (`JoinHome`), the plot they hold on it, whatever its kind, arriving at their own home's door on
    /// it, else in its middle. NOBODY IS GIVEN A HOME BY COMING IN (the operator, 2026-12-24: "We'll have
    /// people go through the in-game sign-up process to claim their first home"): whoever has none, or
    /// names no ship, is a guest, at a free spot by the map in the first town's square
    /// (`humanity_ship::arrivals`; the operator, 2026-12-27: "Let's have people spawn randomly at the town
    /// square at the map of the ring. Town 1."), and picks one there, on the Home page or under Where you live
    /// (home_plots.rs `answer_home`, `move_house`). A guest's welcome says which kinds are free
    /// (`add_to_welcome`). A join naming ANOTHER ship never gets here (refused at the
    /// join). A storage error makes them a guest too (logged): a join is never refused over a
    /// plot.
    pub fn assign_home(&self, db: &crate::relay::storage::Storage, owner_key: &str, join: &JoinHome) -> HomeAssignment {
        let sp = &self.ship_plots;
        let asked = self.start_asked(join);
        let all: Vec<&str> = sp.plots.iter().map(|p| p.id.as_str()).collect();
        let owner = plot_owner_id(owner_key);
        let aboard = !all.is_empty() && is_this_ship(sp, join);
        let held = if aboard {
            db.held_by(&sp.ship_id, &owner).unwrap_or_else(|e| {
                tracing::warn!("Game: could not read who lives where: {e}; joining as a guest");
                None
            })
        } else {
            tracing::info!("Game: a player names no ship (or not ours, {}); a guest", sp.ship_hash);
            None
        };
        let plot = held.and_then(|id| sp.plot(&id).cloned());
        // A respawn's join wakes them at the respawner they chose, when this relay agrees it is
        // theirs (game-setting-and-intro.md 5.6, rung 2), and writes the new body down.
        let shared = join.lives_in.as_ref().and_then(|id| sp.plot(id));
        let woke = join.wake.as_ref().and_then(|w| match shared {
            Some(theirs) => in_home(theirs, w.at?),
            None => wake_spawn(sp, w, plot.as_ref()).filter(|_| !w.rest),
        });
        if join.wake.as_ref().is_some_and(|w| !w.rest) {
            super::fleet_ledger::record_body(self, db, owner_key);
        }
        let spawn = match (woke, &plot, sp.guest_spawn) {
            (Some(at), _, _) => at,
            (None, Some(p), _) => p.arrival(join.door),
            (None, None, Some(g)) => sp.arrivals.free(self.people_but(owner_key), rand::random()).unwrap_or(g),
            (None, None, None) => {
                let d = self.default_spawn_position();
                glam::Vec3::new(d[0], d[1], d[2])
            }
        };
        let start = plot.as_ref().map(|p| start_of_kind(&self.starts, &p.kind)).unwrap_or_default();
        let free = if plot.is_none() && !all.is_empty() { super::homes_away::to_be_had(self, db, owner_key) } else { Vec::new() };
        // Why a guest can pick none, where that is so: homes are not open (and none is held for them), or none of the kind they ask for is free.
        let open = <super::homes_away::Rules as crate::relay::owner_rules::OwnerRules>::load(db).open;
        let guest = aboard && plot.is_none();
        let not_open = guest && !open && free.iter().all(|(_, n)| *n == 0);
        let full = (guest && open && !free.iter().any(|(id, n)| *id == asked.id && *n > 0)).then(|| asked.id.clone());
        HomeAssignment { plot, spawn: [spawn.x, spawn.y, spawn.z], start, full, not_open, free }
    }

    /// Where everybody aboard but `owner_key` is, players and crew (their eyes, ship metres).
    fn people_but<'a>(&'a self, owner_key: &'a str) -> impl Iterator<Item = glam::Vec3> + 'a {
        let person = move |e: &&GameEntity| match e.entity_type.as_str() {
            "player" => e.owner.as_deref() != Some(owner_key),
            _ => e.components.get("role").is_some(),
        };
        self.entities.values().filter(person).map(|e| glam::Vec3::from(e.position))
    }

    /// The ids of this ship's plots of `kind`, in the order they are given out (`ShipPlots::nearest_first`): where a start of that
    /// kind is claimed from, but for the ones held for somebody (homes_away.rs `homes_for`).
    pub fn plot_ids_of_kind(&self, kind: &str) -> Vec<&str> {
        self.ship_plots.nearest_first().filter(|p| p.kind == kind).map(|p| p.id.as_str()).collect()
    }

    /// The start a join asks for. A server never makes a draft for developers (`Start::dev`): asked for one, it gives
    /// the default.
    pub fn start_asked(&self, join: &JoinHome) -> &humanity_ship::starts::Start {
        Some(self.starts.resolve(join.start.as_deref())).filter(|s| !s.dev).unwrap_or_else(|| self.starts.default_start())
    }

    /// Give back the plot the player with `owner_key` holds on this ship (the record only;
    /// geometry is in the ship file). Some(plot id) when they held one, None when they held
    /// none. Two callers: a game that cannot stand its home on the plot it was given gives it
    /// back as it leaves (`game_leave` with `give_up_plot`), and an admin releases a plot from
    /// Server Settings (`game_release_plot`, home_plots.rs `handle_game_release_plot`).
    pub fn release_home(&self, db: &crate::relay::storage::Storage, owner_key: &str) -> Result<Option<String>, rusqlite::Error> {
        db.release_plot(&self.ship_plots.ship_id, &plot_owner_id(owner_key))
    }

    /// True when the player whose plot is held under `owner` (`plot_owner_id`) is in the
    /// world now, whatever the case or spelling of the key that named them: the check the
    /// admin's release makes, by the same id the release deletes by (the third review: the
    /// check compared keys as text, the release decoded them as hex, so a key pasted in upper
    /// case got past "refused while they are in the world").
    pub fn plot_holder_in_world(&self, owner: &str) -> bool {
        self.entities.values().any(|e| e.entity_type == "player" && e.owner.as_deref().is_some_and(|k| plot_owner_id(k) == owner))
    }

    /// Remove the player entity owned by the given key. Returns the entity ID if found.
    pub fn despawn_player(&mut self, owner_key: &str) -> Option<u64> {
        let id = self.entities.iter()
            .find(|(_, e)| e.owner.as_deref() == Some(owner_key) && e.entity_type == "player")
            .map(|(id, _)| *id);
        if let Some(id) = id {
            self.entities.remove(&id);
            // Whoever saw them is told so with the next beat (crowd/mod.rs), and the frames they had in view are forgotten
            // (increment 5).
            if let Some(w) = self.walkers.remove(&id) {
                self.crowd.leaves(&w);
            }
            self.crowd.names.change().forget(owner_key);
            self.home_doors.change().forget(id);
            self.pieces.forget(id);
        }
        id
    }

    /// Find the entity ID for a player by their owner key.
    pub fn find_player_entity(&self, owner_key: &str) -> Option<u64> {
        self.entities.iter()
            .find(|(_, e)| e.owner.as_deref() == Some(owner_key) && e.entity_type == "player")
            .map(|(id, _)| *id)
    }

    /// Put an entity somewhere: a player stands there from now on, whatever their game last said (their steps go another
    /// way, crowd/walker.rs). Returns false if entity not found.
    pub fn update_position(&mut self, id: u64, position: [f32; 3], rotation: [f32; 4]) -> bool {
        if let Some(w) = self.walkers.get(&id) {
            w.is_put(&self.crowd, &self.crowd.ground(), position, rotation);
        }
        if let Some(entity) = self.entities.get_mut(&id) {
            entity.position = position;
            entity.rotation = rotation;
            entity.last_update = self.game_time;
            true
        } else {
            false
        }
    }

    /// Get a full snapshot of the world for new joiners.
    pub fn snapshot(&self) -> Vec<EntitySnapshot> {
        self.entities.iter().map(|(id, e)| EntitySnapshot {
            entity_id: *id,
            entity_type: e.entity_type.clone(),
            position: e.position,
            rotation: e.rotation,
            owner: e.owner.clone(),
            components: e.components.clone(),
        }).collect()
    }

    /// Advance the game simulation by dt REAL seconds. The world's clock
    /// moves `dt * time_scale` game seconds; everything else here (the crew
    /// walking, their chores' dwell, the wander drift) moves in real seconds.
    ///
    /// Crew NPCs (`chore_agent` entities) run a real task loop when the chore
    /// catalog is loaded: pick the next chore in their role's deterministic
    /// rotation, walk straight-line to its room, dwell there "working" for
    /// the chore's duration, then rotate to the next one. State transitions
    /// (plus throttled travel positions) are returned as events for the relay
    /// to broadcast as `game_npc_update`, so clients can show crew actually
    /// completing tasks instead of an endless wander loop.
    ///
    /// Entities with only a `wander` block (or when no chores loaded) keep
    /// the legacy Brownian drift within bounds.
    pub fn tick(&mut self, dt: f64) -> Vec<NpcChoreEvent> {
        self.game_time += dt * self.time_scale;
        let mut events: Vec<NpcChoreEvent> = Vec::new();
        // What the ship's farms (and any NPC homestead) put into the food stores this tick, on
        // the GAME clock: meals come on it (ship_stores.rs `meal_due`), so the farms must fill
        // on it too, or at any speed but 1x the crew eat faster than the stores fill (the review
        // of increment 3, finding 1: at 72x the 90 meals were gone in two real hours).
        self.stock_stores(dt * self.time_scale);

        // Throttle traveling-position broadcasts to NPC_POSITION_BROADCAST_INTERVAL.
        self.npc_broadcast_accum += dt;
        let emit_travel_positions = self.npc_broadcast_accum >= NPC_POSITION_BROADCAST_INTERVAL;
        if emit_travel_positions {
            self.npc_broadcast_accum = 0.0;
        }

        // Random number generator scoped to this tick (wander fallback only;
        // the chore loop is fully deterministic).
        use rand::RngExt;
        let mut rng = rand::rng();
        let dt_f = dt as f32;

        let entity_ids: Vec<u64> = self.entities.keys().copied().collect();
        for id in entity_ids {
            let Some(entity) = self.entities.get(&id) else { continue };

            // Chore-driven crew take the task loop; everything else falls
            // through to the legacy wander drift.
            let is_chore_agent = entity.components.get("chore_agent")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if is_chore_agent && !self.chores.is_empty() {
                self.tick_chore_agent(id, dt_f, emit_travel_positions, &mut events);
                continue;
            }

            let Some(entity) = self.entities.get_mut(&id) else { continue };
            let wander = match entity.components.get("wander").cloned() {
                Some(w) => w,
                None => continue,
            };
            let min_x = wander.get("min_x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let max_x = wander.get("max_x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let min_z = wander.get("min_z").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let max_z = wander.get("max_z").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let speed = wander.get("speed").and_then(|v| v.as_f64()).unwrap_or(0.5) as f32;
            let y = wander.get("y").and_then(|v| v.as_f64()).unwrap_or(entity.position[1] as f64) as f32;

            // Brownian-style step in X/Z within bounds.
            let dx = (rng.random::<f32>() - 0.5) * 2.0 * speed * dt_f;
            let dz = (rng.random::<f32>() - 0.5) * 2.0 * speed * dt_f;
            entity.position[0] = (entity.position[0] + dx).clamp(min_x, max_x);
            entity.position[1] = y;
            entity.position[2] = (entity.position[2] + dz).clamp(min_z, max_z);
            entity.last_update = self.game_time;
        }
        self.crowd.crew_is(self.crew());
        events
    }

    /// One simulation step for a single chore-driven crew NPC. State machine:
    ///
    ///   (no chore) --assign--> traveling --arrive--> working --timer--> done
    ///        ^                                                            |
    ///        +------------------------------------------------------------+
    ///
    /// Chore state lives in the entity's components JSON (`chore` block +
    /// `chores_done` counter + flat `activity` label) so it is included in
    /// world snapshots (AI perception + persistence) automatically.
    fn tick_chore_agent(
        &mut self,
        id: u64,
        dt: f32,
        emit_travel_positions: bool,
        events: &mut Vec<NpcChoreEvent>,
    ) {
        // Snapshot what we need before borrowing mutably.
        let (name, role, npc_seq, chores_done, chore_block) = {
            let Some(e) = self.entities.get(&id) else { return };
            (
                e.components.get("name").and_then(|v| v.as_str()).unwrap_or("Crew").to_string(),
                e.components.get("role").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                e.components.get("npc_seq").and_then(|v| v.as_u64()).unwrap_or(0) as usize,
                e.components.get("chores_done").and_then(|v| v.as_u64()).unwrap_or(0),
                e.components.get("chore").cloned(),
            )
        };

        match chore_block {
            // ── No current chore: a meal if one is due (ship_stores.rs), else the next one in
            //    this crew's rotation ──
            None => {
                let def = match self.meal_due(id, &role) {
                    Some(meal) => self.chores[meal].clone(),
                    None => {
                        let allowed = allowed_chore_indices(&self.chores, &role);
                        let Some(slot) = next_chore_index(npc_seq, chores_done, allowed.len()) else {
                            return; // role has no allowed chores -> stays idle (wander won't run; acceptable)
                        };
                        self.chores[allowed[slot]].clone()
                    }
                };
                let Some(target) = self.chore_site_of(&def) else {
                    // load_chores validates room ids, so this is unreachable in
                    // practice; skip the entry defensively rather than loop on it.
                    if let Some(e) = self.entities.get_mut(&id) {
                        e.components["chores_done"] = serde_json::json!(chores_done + 1);
                    }
                    return;
                };
                let game_time = self.game_time;
                let Some(e) = self.entities.get_mut(&id) else { return };
                e.components["chore"] = serde_json::json!({
                    "id": def.id,
                    "label": def.label,
                    "room_id": def.place,
                    "state": "traveling",
                    "target": target,
                    "speed": CHORE_WALK_SPEED,
                    "remaining": def.duration_secs,
                    "meal": def.meal,
                });
                e.components["activity"] = serde_json::json!(def.label);
                e.last_update = game_time;
                events.push(NpcChoreEvent {
                    entity_id: id,
                    name,
                    position: e.position,
                    chore_id: def.id,
                    chore_label: def.label,
                    chore_state: "traveling".to_string(),
                    room_id: def.place,
                    to: Some(target),
                    on_the_way: false,
                });
            }
            // ── Has a chore: travel to it, then dwell "working" ──
            Some(c) => {
                let chore_id = c.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let label = c.get("label").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let room_id = c.get("room_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let state = c.get("state").and_then(|v| v.as_str()).unwrap_or("traveling").to_string();
                let game_time = self.game_time;

                if state == "traveling" {
                    let target: [f32; 3] = c.get("target")
                        .and_then(|t| {
                            let a = t.as_array()?;
                            if a.len() != 3 { return None; }
                            Some([
                                a[0].as_f64()? as f32,
                                a[1].as_f64()? as f32,
                                a[2].as_f64()? as f32,
                            ])
                        })
                        .unwrap_or_else(|| self.entities.get(&id).map(|e| e.position).unwrap_or([0.0; 3]));
                    let Some(e) = self.entities.get_mut(&id) else { return };
                    let (new_pos, arrived) = step_toward(e.position, target, CHORE_WALK_SPEED, dt);
                    e.position = new_pos;
                    e.last_update = game_time;
                    if arrived {
                        e.components["chore"]["state"] = serde_json::json!("working");
                        events.push(NpcChoreEvent {
                            entity_id: id,
                            name,
                            position: new_pos,
                            chore_id,
                            chore_label: label,
                            chore_state: "working".to_string(),
                            room_id,
                            to: None,
                            on_the_way: false,
                        });
                    } else if emit_travel_positions {
                        events.push(NpcChoreEvent {
                            entity_id: id,
                            name,
                            position: new_pos,
                            chore_id,
                            chore_label: label,
                            chore_state: "traveling".to_string(),
                            room_id,
                            to: Some(target),
                            on_the_way: true,
                        });
                    }
                } else {
                    // "working": count the dwell timer down; complete at zero. A finished meal
                    // takes its meal from the ship's stores there (ship_stores.rs).
                    let remaining = c.get("remaining").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32 - dt;
                    if remaining <= 0.0 && c.get("meal").and_then(|v| v.as_bool()).unwrap_or(false) {
                        self.finish_meal(id, &room_id);
                    }
                    let Some(e) = self.entities.get_mut(&id) else { return };
                    if remaining <= 0.0 {
                        e.components["chores_done"] = serde_json::json!(chores_done + 1);
                        if let Some(obj) = e.components.as_object_mut() {
                            obj.remove("chore");
                        }
                        e.components["activity"] = serde_json::json!("Between tasks");
                        e.last_update = game_time;
                        events.push(NpcChoreEvent {
                            entity_id: id,
                            name,
                            position: e.position,
                            chore_id,
                            chore_label: label,
                            chore_state: "completed".to_string(),
                            room_id,
                            to: None,
                            on_the_way: false,
                        });
                    } else {
                        e.components["chore"]["remaining"] = serde_json::json!(remaining);
                        e.last_update = game_time;
                    }
                }
            }
        }
    }

    /// The `game_time_sync` every game in the shared world sets its clock by
    /// (`engine::net_route`): the world's clock and how fast it runs, so a
    /// game keeps the host's pace between two of them (they come every 5 s:
    /// five game seconds apart at the default 1x, six game minutes at 72x).
    /// `server_time` is the relay's wall clock, Unix seconds (the trams run by it, on both sides).
    pub fn time_sync_json(&self) -> serde_json::Value {
        let server_time = super::move_check::relay_unix_s();
        serde_json::json!({
            "type": "game_time_sync",
            "game_time": self.game_time,
            "time_scale": self.time_scale,
            "starts_on": humanity_core::civil_date::day_text(self.starts_on),
            "date": humanity_core::civil_date::day_text(self.date()),
            "server_time": server_time,
        })
    }

    /// The whole days the shared world has run, on its own clock.
    fn days_run(&self) -> i64 {
        (self.game_time.max(0.0) / humanity_systems::time::EARTH_DAY_S) as i64
    }

    /// Its date now, a day number.
    pub fn date(&self) -> i64 {
        self.starts_on + self.days_run()
    }

    /// Make its date now `day`: the clock runs on as it stood, only what it counts from moves.
    pub fn set_date(&mut self, day: i64) {
        self.starts_on = day - self.days_run();
    }

    /// Get the number of player entities currently in the world.
    pub fn player_count(&self) -> usize {
        self.entities.values().filter(|e| e.entity_type == "player").count()
    }

    /// Get the total entity count.
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    // ── Spatial queries (perception API) ──

    /// Find all entities within `radius` meters of `position`, sorted by distance.
    pub fn entities_near(&self, position: [f32; 3], radius: f32) -> Vec<EntityBrief> {
        let r2 = radius * radius;
        let mut results: Vec<EntityBrief> = self.entities.iter()
            .filter_map(|(id, e)| {
                let dx = e.position[0] - position[0];
                let dy = e.position[1] - position[1];
                let dz = e.position[2] - position[2];
                let dist_sq = dx * dx + dy * dy + dz * dz;
                if dist_sq > r2 { return None; }
                let distance = dist_sq.sqrt();

                let name = e.components.get("description")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| e.owner.clone());

                let interactable = e.components.get("interactable")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);

                Some(EntityBrief {
                    entity_id: *id,
                    entity_type: e.entity_type.clone(),
                    name,
                    distance,
                    position: e.position,
                    interactable,
                })
            })
            .collect();
        results.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap_or(std::cmp::Ordering::Equal));
        results
    }

    /// Build RoomInfo with resolved door target names. (Which room a position is in:
    /// ship_world.rs `room_for_position`.)
    pub(crate) fn room_info(&self, room: &ShipRoom) -> RoomInfo {
        let exits = room.doors.iter().map(|d| {
            let target_name = self.room(&d.connects_to)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| d.connects_to.clone());
            DoorInfo {
                direction: d.direction.clone(),
                connects_to: d.connects_to.clone(),
                room_name: target_name,
            }
        }).collect();

        RoomInfo {
            id: room.id.clone(),
            name: room.name.clone(),
            room_type: room.room_type.clone(),
            deck: room.deck_name.clone(),
            ship: room.ship_name.clone(),
            exits,
        }
    }

    /// Get info for a room by ID.
    pub fn room_by_id(&self, room_id: &str) -> Option<RoomInfo> {
        self.room(room_id).map(|r| self.room_info(r))
    }

    // ── Persistence ────────────────────────────────────────────
    //
    // The live world is in-memory; these methods make it durable across relay
    // restarts via two dedicated SQLite tables (see
    // storage/game_persistence.rs):
    //   * game_world_snapshots — the whole entity set + game_time + next id.
    //   * player_progress       — per-player quest/XP/reputation.
    // Static-ship fields (rooms, ship_name) are NEVER persisted; they reload
    // from the ship file on every boot so layout edits always propagate.

    /// `world_id` used for the single persisted world snapshot row.
    ///
    /// The version suffix is load-bearing: bump it whenever entity *spawn*
    /// logic changes (new ambient NPCs, new equipment, etc.). On the next boot
    /// the old `world_id` row is simply not found, so the relay rebuilds the
    /// world fresh from RON instead of restoring a stale snapshot that would
    /// shadow the newly-added entities. Player *progress* is keyed separately
    /// (by pubkey) and is NOT discarded by a world version bump — returning
    /// players keep their XP/quests even when the shared world is rebuilt.
    ///
    /// v10 (increment 3 of docs/design/ship-homes-and-logistics.md): the world is the ship,
    /// not the Pioneer. The v9 world is not just abandoned: `restore_from_db` hands it to
    /// `upgrade_previous_world` (ship_world.rs), which keeps its players' progress, clock and
    /// id mark and deletes it.
    pub const PERSIST_KEY: &'static str = "game_world_snapshot_v10";

    /// The `world_id` the previous code stored its world under (the Pioneer's), upgraded once
    /// at startup (ship_world.rs `upgrade_previous_world`).
    pub const PREVIOUS_PERSIST_KEY: &'static str = "game_world_snapshot_v9";

    /// Save the world to the `game_world_snapshots` table as a JSON blob.
    /// Called periodically from the relay tick loop (and on graceful shutdown).
    /// Static-ship fields (rooms, ship_name) are NOT saved — they reload from
    /// RON on every startup.
    pub fn save_to_db(&self, db: &crate::relay::storage::Storage) -> Result<(), String> {
        self.save_as(db, Self::PERSIST_KEY)
    }

    /// The same, in the row `world_id` (the copy a start keeps, stored_world.rs).
    pub(crate) fn save_as(&self, db: &crate::relay::storage::Storage, world_id: &str) -> Result<(), String> {
        // Serialize ONLY the dynamic world state. The shape here is the
        // `snapshot_json` blob stored in game_world_snapshots; game_time and
        // next_entity_id are also passed as their own columns for cheap
        // inspection, but the blob remains the authoritative restore source.
        #[derive(Serialize)]
        struct Snapshot<'a> {
            entities: &'a HashMap<u64, GameEntity>,
            next_entity_id: u64,
            game_time: f64,
            starts_on: String,
            air_events: &'a [humanity_systems::ship_air::AirEvent],
            air_holes: &'a [humanity_systems::sealing::Hole],
        }
        let snap = Snapshot {
            entities: &self.entities,
            next_entity_id: self.next_entity_id,
            game_time: self.game_time,
            starts_on: humanity_core::civil_date::day_text(self.starts_on),
            air_events: &self.air_events,
            air_holes: &self.air_holes,
        };
        let json = serde_json::to_string(&snap).map_err(|e| format!("serialize: {e}"))?;
        db.save_game_world(world_id, &json, self.game_time, self.next_entity_id)
            .map_err(|e| format!("save: {e}"))?;
        Ok(())
    }

    /// Restore world entities from the SQLite snapshot if one exists.
    /// Returns true if a snapshot was found and applied. The crew, furniture and
    /// food stores stay as this start built them from the files, with only what
    /// changes about them carried over from the snapshot (ship_world.rs
    /// `carry_over_ship_state`: stock, meal clocks, chore rotation); everything
    /// else in it is put back, and its players are reaped as ghosts below. It is read entry by
    /// entry, and what cannot be read costs only itself (stored_world.rs).
    pub fn restore_from_db(&mut self, db: &crate::relay::storage::Storage) -> bool {
        let (stored, unread) = super::stored_world::load(db);
        self.unread_at_start = unread;
        // None of this version: the previous version's (the Pioneer's), if any, upgrades
        // (increment 3); else a fresh relay builds the world from the ship file.
        let Some(stored) = stored else { return self.upgrade_previous_world(db) };
        // Never hand out an id below either the snapshot's high-water
        // mark OR the freshly-populated world's — avoids id reuse.
        self.next_entity_id = stored.next_entity_id.max(self.next_entity_id);
        self.game_time = stored.game_time;
        // A world stored without a date is on today's.
        match stored.starts_on {
            Some(day) => self.starts_on = day,
            None => self.set_date(humanity_core::civil_date::today(0)),
        }
        self.air_events = stored.air_events;
        self.air_holes = stored.air_holes;
        self.run_clock_at(self.time_scale); // the owner may have changed its speed since this was saved
        // The ship-built things from the files, their changing state from the
        // snapshot (the review of increment 3, finding 10); the rest of the
        // snapshot back in, each under its stored id unless a freshly built
        // thing holds it.
        for (id, e) in self.carry_over_ship_state(stored.entities) {
            let id = if self.entities.contains_key(&id) {
                let fresh = self.next_entity_id;
                self.next_entity_id += 1;
                fresh
            } else {
                id
            };
            self.entities.insert(id, e);
        }
        if stored.older {
            // Every meal of an older copy is long overdue by today's clock.
            self.restart_meal_clocks();
        }
        // Reap GHOST players (v0.779): no sockets exist at startup, so
        // every restored player entity is connectionless — it inflated
        // the public game_players count forever (handle_game_disconnect
        // never fires without a socket) and made its owner's next
        // game_join a silent no-op. Persist each ghost's progress first
        // (the disconnect handler never ran for them), then drop the
        // entity; the owner re-seeds from player_progress on rejoin.
        let ghost_ids: Vec<u64> = self
            .entities
            .iter()
            .filter(|(_, e)| e.entity_type == "player")
            .map(|(id, _)| *id)
            .collect();
        for id in &ghost_ids {
            if let Some((quest, completed, xp, rep)) = self.extract_player_progress(*id) {
                if let Some(owner) =
                    self.entities.get(id).and_then(|e| e.owner.clone())
                {
                    if let Err(e) = db.save_player_progress(
                        &owner,
                        quest.as_deref(),
                        &completed,
                        xp,
                        rep,
                    ) {
                        tracing::warn!("Could not persist a ghost's progress: {e}");
                    }
                }
            }
            self.entities.remove(id);
        }
        if !ghost_ids.is_empty() {
            tracing::info!("Reaped {} ghost player entities on restore", ghost_ids.len());
        }
        // Everything was read, and nobody stands in it any more: the copy to go back to.
        if self.unread_at_start.is_none() {
            if let Err(e) = self.save_as(db, &super::stored_world::before_key()) {
                tracing::warn!("No copy of the stored world was kept: {e}");
            }
        }
        tracing::info!(
            "Restored game world snapshot: {} entities, game_time={:.2}",
            self.entities.len(), self.game_time
        );
        true
    }

    // ── Player progress bridge ──────────────────────────────────
    //
    // Player progression (current quest id, completed quests, xp, reputation)
    // lives inside the player entity's in-memory `components`. These two helpers
    // bridge that in-memory shape to/from the durable `player_progress` table so
    // a returning player keeps what they earned even if the world snapshot was
    // invalidated by a spawn-logic version bump.

    /// Extract a player's persistable progression from their entity, by entity
    /// id. Returns `(current_quest_id, completed_quests, xp, reputation)`, or
    /// `None` if the entity is missing. `current_quest_id` is `None` once the
    /// player has finished the whole starter chain (no `current_quest` block).
    pub fn extract_player_progress(
        &self,
        player_id: u64,
    ) -> Option<(Option<String>, Vec<String>, u64, u64)> {
        let entity = self.entities.get(&player_id)?;
        let current_quest = entity
            .components
            .get("current_quest")
            .and_then(|q| q.get("id"))
            .and_then(|v| v.as_str())
            .map(String::from);
        let completed_quests = entity
            .components
            .get("completed_quests")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let xp = entity.components.get("xp").and_then(|v| v.as_u64()).unwrap_or(0);
        let reputation = entity
            .components
            .get("reputation")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        Some((current_quest, completed_quests, xp, reputation))
    }

    /// Seed a freshly-spawned player entity with previously-persisted
    /// progression: restores xp, reputation, and the completed-quests list, and
    /// fast-forwards the quest chain so the player resumes on the quest they
    /// were last on (rather than restarting at explore_ship).
    ///
    /// `spawn_player` always grants the explore_ship starter quest; this is
    /// called immediately after, on `game_join`, ONLY when the DB had a saved
    /// row for the player. Returns true if anything was applied.
    pub fn seed_player_progress(
        &mut self,
        player_id: u64,
        current_quest: Option<&str>,
        completed_quests: &[String],
        xp: u64,
        reputation: u64,
    ) -> bool {
        // Restore the flat stats + completed list on the entity.
        {
            let Some(entity) = self.entities.get_mut(&player_id) else { return false };
            entity.components["xp"] = serde_json::json!(xp);
            entity.components["reputation"] = serde_json::json!(reputation);
            entity.components["completed_quests"] =
                serde_json::Value::Array(
                    completed_quests
                        .iter()
                        .map(|q| serde_json::Value::String(q.clone()))
                        .collect(),
                );
        }

        // Fast-forward the quest chain to the saved current quest. We walk the
        // chain by repeatedly marking the current quest complete and chaining,
        // WITHOUT re-applying rewards (apply_quest_reward is intentionally not
        // called — the xp/reputation we just restored already include past
        // rewards). This reuses the single source of truth for quest shapes
        // (chain_next_quest) instead of duplicating quest JSON here.
        if let Some(target) = current_quest {
            // explore_ship is what spawn_player granted; if that's the saved
            // quest there's nothing to advance.
            // Bounded loop: the starter chain is 3 long; cap iterations so a
            // future cycle in the chain can never hang the join handler.
            for _ in 0..8 {
                let cur = self
                    .entities
                    .get(&player_id)
                    .and_then(|e| e.components.get("current_quest"))
                    .and_then(|q| q.get("id"))
                    .and_then(|v| v.as_str())
                    .map(String::from);
                match cur {
                    Some(ref id) if id == target => break, // arrived
                    Some(_) => {
                        // Mark current complete so chain_next_quest advances,
                        // then chain. If chaining yields nothing (end of chain)
                        // we stop regardless.
                        if let Some(e) = self.entities.get_mut(&player_id) {
                            if let Some(q) = e.components.get_mut("current_quest") {
                                q["complete"] = serde_json::Value::Bool(true);
                            }
                        }
                        if self.chain_next_quest(player_id).is_none() {
                            break;
                        }
                    }
                    None => break, // no current quest at all
                }
            }
        }
        true
    }
}

/// THE SECOND KIND OF HOME the relay's tests give the shipped world (2026-12-18). Since the seed
/// ship, its cabin block and the cabin start were deleted on the operator's yes of 2026-12-18
/// ("Yes, delete them"), the shipped world ship has one kind of plot, the homestead's; but the
/// rules of a ship with more than one kind are still the relay's (a join's `start` picks the kind,
/// a held plot is kept whatever is asked, a full kind makes a guest, a guest's welcome counts each
/// offered kind, `game_choose_home` claims the kind asked for). So those tests make a second kind
/// by hand with `with_a_second_kind`.
#[cfg(test)]
pub(crate) const SECOND_KIND: &str = "cottage";

/// Give `world` a second kind of home (`SECOND_KIND`): its last `n` homes become that kind, and an
/// offered start of that id lives on them (the default start's row under another id, kind and
/// design), after the shipped starts. Only the relay's own copies change (its plots and its
/// starts); the ship's hash stays the shipped one, so a game's join still names this ship.
#[cfg(test)]
pub(crate) fn with_a_second_kind(world: &mut GameWorld, n: usize) {
    let first = world.starts.default_start().plot_kind.clone();
    let mut homes: Vec<_> = Arc::make_mut(&mut world.ship_plots).plots.iter_mut().filter(|p| p.kind == first).collect();
    assert!(n < homes.len(), "a second kind of {n} plots leaves the homestead some of the {}", homes.len());
    for p in homes.iter_mut().rev().take(n) {
        p.kind = SECOND_KIND.to_string();
    }
    let mut start = world.starts.default_start().clone();
    start.id = SECOND_KIND.to_string();
    start.name = "Cottage".to_string();
    start.plot_kind = SECOND_KIND.to_string();
    start.design = SECOND_KIND.to_string();
    start.opening = None;
    world.starts.starts.push(start);
}

/// A start that is NOT offered (yet), by hand, for the relay's tests: the shipped starts have none
/// since the Apartment went with the seed ship on 2026-12-18, but the rules for one are still the
/// relay's (nobody is given it, `Starts::resolve`; it is never counted free, `Starts::offered`; a
/// choice of it is refused in its own words, home_plots.rs).
#[cfg(test)]
pub(crate) const NOT_OFFERED: &str = "not-offered";

/// The words a choice of `NOT_OFFERED` is refused with (its `not_offered_why`).
#[cfg(test)]
pub(crate) const NOT_OFFERED_WHY: &str = "A test's start nobody may choose.";

/// Add `NOT_OFFERED` to `world`'s starts: the default start's row under that id, not offered.
#[cfg(test)]
pub(crate) fn with_a_start_not_offered(world: &mut GameWorld) {
    let mut start = world.starts.default_start().clone();
    start.id = NOT_OFFERED.to_string();
    start.offered = false;
    start.not_offered_why = NOT_OFFERED_WHY.to_string();
    world.starts.starts.push(start);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::handlers::homes_away::picks_and_joins;

    /// The world and a fresh plot table of the tests below: the shipped ship with a second kind of
    /// home on its last six plots (`with_a_second_kind`). Until 2026-12-18 this was the shipped
    /// ship as it was, with its sixteen cabins (the ship file held them from lane 1A).
    fn world_with_two_kinds(tag: &str) -> (GameWorld, crate::relay::storage::Storage) {
        let mut world = GameWorld::new();
        with_a_second_kind(&mut world, 6);
        (world, crate::relay::storage::Storage::open_temp(&format!("gs_{tag}")))
    }

    /// A RESPAWN WAKES AT THE RESPAWNER CHOSEN, AND A GUEST IN GENERAL SERVICES
    /// (game-setting-and-intro.md 5.6 and rung 2): the join a respawn causes names where to wake
    /// (`wake`), and this relay stands the player there when it is theirs: Ann's own home pod, on a
    /// floor 3 m up at plot-local (10.0, 3.0, 20.0), lands on her plot at that height; Bo, whose door
    /// opens on the street of a residents' pod, wakes at that pod, which Ann may not; anyone may
    /// wake in General Services; a GUEST wakes in General Services whatever it asks, never in the
    /// Commons where a guest ARRIVES; an ask that is not theirs (a pod outside the plot, another
    /// street's residents' pod) falls back to the usual arrival. Every respawn writes one `body`
    /// line, used, worth 0, in the waker's ledger; a join without `wake` writes none.
    ///
    /// Since 2026-12-18 (the seed ship and its cabin block deleted, "Yes, delete them") Bo holds a
    /// homestead too, and the residents' pod is put by hand on the street his plot's door opens on
    /// (the shipped ship has none: Cabin Block A's was the only one), so the residents-only rule
    /// (`ShipPlots::wake_eye`) is still held; Ann's pod moved from the two-storey acre's
    /// (37.5, 3.0, 31.468) to a point on the new 21 x 34 m plot, still 3 m up, because the relay
    /// keeps whatever height the game names.
    ///
    /// Seen red 2026-11-21 with `assign_home` ignoring `wake` (and not calling `record_body`): "Ann
    /// wakes upstairs at her pod: left: [27.5, 1.7, 44.5] right: Vec3(37.5, 4.7, 31.468)" (the
    /// middle of her plot, the usual arrival). The ledger's assertions after it were not reached in
    /// that run. A first run failed earlier, at "General Services' pod": the relay's world read its
    /// plots with `ShipPlots::of_ship` and never the ship's machine rows, which `load_ship` now
    /// reads (`ShipPlots::read_rows`).
    #[test]
    fn a_respawn_wakes_at_the_chosen_respawner_and_a_guest_in_general_services() {
        let mut world = GameWorld::new();
        let db = crate::relay::storage::Storage::open_temp("gs_wake");
        // Ann is given the first homestead and Bo the second, each on a street's part of its own; a residents' pod stands in the middle of Bo's.
        let street_of = |w: &GameWorld, plot: &str| w.ship_plots.door_zones.iter().find(|(p, _)| p == plot).map(|(_, z)| z.clone()).unwrap_or_else(|| panic!("{plot}'s street"));
        let [first, second] = [0, 1].map(|i| world.plot_ids_of_kind("homestead")[i].to_string());
        let (ann_street, bo_street) = (street_of(&world, &first), street_of(&world, &second));
        assert_ne!(ann_street, bo_street, "every plot has a street of its own");
        let pod_eye = super::super::ship_world::room_point(world.rooms.iter().find(|r| r.id == bo_street).expect("Bo's street is a room"), None);
        Arc::make_mut(&mut world.ship_plots).wake.push(humanity_ship::respawners::ShipWake { zone: bo_street.clone(), eye: glam::Vec3::from(pod_eye), residents: true });
        let respawn = |key: &str, start: Option<&str>, wake: serde_json::Value| {
            let mut raw = serde_json::json!({ "type": "game_join", "ship_hash": world.ship_plots.ship_hash, "wake": wake });
            if let Some(s) = start {
                raw["start"] = serde_json::json!(s);
            }
            picks_and_joins(&world, &db, key, &JoinHome::from_join(&raw))
        };
        let near = |a: [f32; 3], b: glam::Vec3| (glam::Vec3::from(a) - b).length() < 1e-3;
        let gs = world.ship_plots.wake_eye("town-centre", None).expect("General Services' pod");

        let ann = respawn("a11ce0", Some("homestead"), serde_json::json!({ "place": "home", "at": [10.0, 3.0, 20.0] }));
        let plot = ann.plot.clone().expect("Ann holds a homestead");
        assert_eq!(plot.id, first, "Ann is given the first homestead");
        let want = plot.home_to_ship(glam::Vec3::new(10.0, 3.0 + humanity_ship::ship_structure::SPAWN_EYE_HEIGHT_M, 20.0));
        assert!(near(ann.spawn, want), "Ann wakes upstairs at her pod: left: {:?} right: {want:?}", ann.spawn);
        let gone = respawn("a11ce0", None, serde_json::json!({ "place": "home", "at": [10.0, 3.0, 300.0] }));
        assert!(near(gone.spawn, plot.arrival(None)), "a pod outside her plot is not hers, so she arrives as usual: {:?}", gone.spawn);
        let not_hers = respawn("a11ce0", None, serde_json::json!({ "place": bo_street }));
        assert!(near(not_hers.spawn, plot.arrival(None)), "the residents' pod of Bo's street is not Ann's: {:?}", not_hers.spawn);
        let ann_gs = respawn("a11ce0", None, serde_json::json!({ "place": "town-centre" }));
        assert!(near(ann_gs.spawn, gs), "anyone may wake in General Services: {:?}", ann_gs.spawn);

        let bo = respawn("b0b0b0", None, serde_json::json!({ "place": bo_street }));
        assert_eq!(bo.plot.as_ref().map(|p| p.id.as_str()), Some(second.as_str()), "Bo is given the second homestead");
        let pod = world.ship_plots.wake_eye(&bo_street, bo.plot.as_ref().map(|p| p.id.as_str())).expect("his street's pod is Bo's");
        assert!(near(bo.spawn, pod), "Bo wakes at his street's pod: {:?}", bo.spawn);

        // A guest: a join naming no ship holds no plot.
        let guest = picks_and_joins(&world, &db, "e7e7e7", &JoinHome::from_join(&serde_json::json!({ "type": "game_join", "wake": { "place": "home", "at": [1.0, 0.0, 1.0] } })));
        assert!(guest.plot.is_none());
        assert!(near(guest.spawn, gs), "a guest wakes in General Services: {:?}", guest.spawn);
        let arrives = picks_and_joins(&world, &db, "e8e8e8", &JoinHome::from_join(&serde_json::json!({ "type": "game_join" })));
        assert!(world.ship_plots.arrivals.spots.iter().any(|s| near(arrives.spawn, *s)), "a guest still ARRIVES at the first town's map: {:?}", arrives.spawn);

        // The ledger: a line per respawn; none for a plain join.
        let bodies = |key: &str| {
            let (kinds, _) = db.fleet_ledger_of(key, 20).expect("the ledger reads");
            kinds.iter().filter(|k| k.kind == "body").map(|k| k.quantity).next()
        };
        assert_eq!(bodies("b0b0b0"), Some(1.0), "one body line per respawn");
        assert_eq!(bodies("a11ce0"), Some(4.0), "Ann respawned four times");
        assert_eq!(bodies("e8e8e8"), None, "an arrival is no new body");
    }

    /// `wake` is read strictly: a place id and three finite numbers, else nothing.
    #[test]
    fn a_joins_wake_is_read_strictly() {
        let w = |v: serde_json::Value| JoinHome::from_join(&serde_json::json!({ "wake": v })).wake;
        assert_eq!(w(serde_json::json!({ "place": "home", "at": [1, 2.5, 3] })), Some(JoinWake { place: "home".into(), at: Some((1.0, 2.5, 3.0)), ..Default::default() }));
        assert_eq!(w(serde_json::json!({ "place": "town-centre" })), Some(JoinWake { place: "town-centre".into(), ..Default::default() }));
        for bad in [serde_json::json!({ "place": "Home" }), serde_json::json!({ "place": "" }), serde_json::json!({ "place": "home", "at": [1, 2] }), serde_json::json!({ "at": [1, 2, 3] }), serde_json::json!("home")] {
            assert_eq!(w(bad.clone()), None, "{bad}");
        }
        assert_eq!(JoinHome::from_join(&serde_json::json!({})).wake, None);
    }

    /// A game's join asking for `start` (None: no `start` field), naming this world's ship.
    fn join_asking(world: &GameWorld, start: Option<&str>) -> JoinHome {
        let mut raw = serde_json::json!({ "type": "game_join", "ship_hash": world.ship_plots.ship_hash });
        if let Some(s) = start {
            raw["start"] = serde_json::json!(s);
        }
        JoinHome::from_join(&raw)
    }

    /// A JOIN ASKING FOR A KIND GETS THAT KIND, AND ONE ASKING FOR A START NOBODY MAY CHOOSE GETS
    /// THE DEFAULT (ship homes increment 6, plan 3.5): Ann asks for the second kind and is given its
    /// first plot, its welcome's `home_plot` naming kind and start "cottage"; Bo asks for nothing and
    /// is given the first homestead; Cy asks for a "palace" (no such row) and Dee for a start not
    /// offered: each the next homestead. Asked again, Ann asking for a homestead keeps her plot of
    /// the second kind. A `start` is read only when it is a start id.
    ///
    /// Until 2026-12-18 the second kind was the shipped Cabin and the start not offered the
    /// Apartment; both went with the seed ship ("Yes, delete them"), so both are made by hand now
    /// (`with_a_second_kind`, `with_a_start_not_offered`).
    ///
    /// Seen red 2026-10-12 with `start` ignored (`self.starts.resolve(None)` in `assign_home`):
    /// "assertion `left == right` failed: Ann asked for a cabin and was given p1, a homestead /
    /// left: Some(\"homestead\") / right: Some(\"cabin\")".
    #[test]
    fn a_join_asking_for_a_kind_gets_that_kind_and_an_unknown_start_the_default() {
        let (mut world, db) = world_with_two_kinds("join_start");
        with_a_start_not_offered(&mut world);
        let seconds = world.plot_ids_of_kind(SECOND_KIND).iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let homesteads = world.plot_ids_of_kind("homestead").iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(seconds.len() >= 1 && homesteads.len() >= 3, "{seconds:?} {homesteads:?}");

        let ann = picks_and_joins(&world, &db, "a11ce0", &join_asking(&world, Some(SECOND_KIND)));
        let got = ann.plot.as_ref().map(|p| (p.id.clone(), p.kind.clone()));
        assert_eq!(
            got.as_ref().map(|(_, k)| k.as_str()),
            Some(SECOND_KIND),
            "Ann asked for the second kind and was given {}",
            got.as_ref().map(|(id, k)| format!("{id}, a {k}")).unwrap_or("nothing".into())
        );
        assert_eq!(got.unwrap().0, seconds[0], "the first plot of the second kind");
        assert_eq!((ann.start.as_str(), ann.full.as_ref(), ann.free.len()), (SECOND_KIND, None, 0), "a player with a plot: no full, no counts");
        let hp = ann.home_plot_json();
        assert_eq!((hp["id"].as_str(), hp["kind"].as_str(), hp["start"].as_str()), (Some(seconds[0].as_str()), Some(SECOND_KIND), Some(SECOND_KIND)));
        let spawn = ann.plot.as_ref().unwrap();
        assert!(spawn.origin.0 <= ann.spawn[0] && ann.spawn[0] <= spawn.origin.0 + spawn.size.0, "she arrives on her plot: {:?}", ann.spawn);

        for (key, start, want) in [("b0b0b0", None, &homesteads[0]), ("c1c1c1", Some("palace"), &homesteads[1]), ("deedee", Some(NOT_OFFERED), &homesteads[2])] {
            let got = picks_and_joins(&world, &db, key, &join_asking(&world, start));
            let p = got.plot.as_ref().unwrap_or_else(|| panic!("asking for {start:?} gave no plot"));
            assert_eq!((&p.id, p.kind.as_str(), got.start.as_str()), (want, "homestead", "homestead"), "asking for {start:?}: the default, a homestead");
        }
        // Ann's next join asks for a homestead: she keeps her plot.
        let again = picks_and_joins(&world, &db, "a11ce0", &join_asking(&world, Some("homestead")));
        assert_eq!(again.plot.map(|p| p.id), Some(seconds[0].clone()), "a held plot is kept whatever is asked");

        // A `start` is read only when it is a start id.
        let j = |v: serde_json::Value| JoinHome::from_join(&v).start;
        assert_eq!(j(serde_json::json!({ "start": SECOND_KIND })).as_deref(), Some(SECOND_KIND));
        for bad in [serde_json::json!("Cottage"), serde_json::json!(""), serde_json::json!("x".repeat(33)), serde_json::json!(3), serde_json::json!(null), serde_json::json!("cot tage")] {
            assert_eq!(j(serde_json::json!({ "start": bad.clone() })), None, "{bad} asks for the default");
        }
    }

    /// A FULL KIND MAKES A GUEST, AND THE WELCOME SAYS WHAT IS FREE (plan 3.5 and 3.7): with every
    /// plot of the second kind held, Eve asking for that kind is a guest (no homestead is handed to
    /// her instead: she chooses), and her welcome carries `home_full: "cottage"` and `home_free` with
    /// every offered start's count. A player with a plot gets neither, and neither does a guest whose
    /// join named no ship (`home_full` absent; only the counts).
    ///
    /// Until 2026-12-18 the full kind was the shipped Cabin; the second kind and the start not
    /// offered are made by hand since the seed ship went ("Yes, delete them").
    ///
    /// Seen red 2026-10-12 with `add_to_welcome` adding nothing (returning first for everyone):
    /// "assertion `left == right` failed: a guest's welcome says which kind was full:
    /// {\"home_plot\":null,\"type\":\"game_welcome\"} / left: Null / right: \"cabin\"".
    #[test]
    fn a_full_kind_makes_a_guest_and_says_what_is_free() {
        let (mut world, db) = world_with_two_kinds("full_kind");
        with_a_start_not_offered(&mut world);
        let seconds = world.plot_ids_of_kind(SECOND_KIND).len() as u64;
        // Those somebody can have: with more columns open the hens' is one of the ship's homes, and nobody's.
        let homesteads = crate::relay::handlers::homes_away::homes_for(&world, &db, "homestead", "").len() as u64;
        for n in 0..seconds {
            let got = picks_and_joins(&world, &db, &format!("ca{n:04x}"), &join_asking(&world, Some(SECOND_KIND)));
            assert_eq!(got.plot.map(|p| p.kind), Some(SECOND_KIND.into()), "second-kind holder {n}");
        }
        let welcome_of = |a: &HomeAssignment| {
            let mut w = serde_json::json!({ "type": "game_welcome", "home_plot": a.home_plot_json() });
            a.add_to_welcome(&mut w);
            w
        };

        let eve = picks_and_joins(&world, &db, "e7e7e7", &join_asking(&world, Some(SECOND_KIND)));
        assert_eq!(eve.plot, None, "no plot of the second kind free: a guest, not a homestead in its place");
        assert!(world.ship_plots.arrivals.spots.contains(&glam::Vec3::from(eve.spawn)), "at the first town's map: {:?}", eve.spawn);
        let w = welcome_of(&eve);
        assert_eq!(w["home_full"], SECOND_KIND, "a guest's welcome says which kind was full: {w}");
        assert_eq!(w["home_free"], serde_json::json!({ SECOND_KIND: 0, "homestead": homesteads }), "and how many of each offered kind are free: {w}");
        assert!(w["home_free"].get(NOT_OFFERED).is_none(), "a start not offered is not counted");

        // A homestead holder: none of it.
        let bo = picks_and_joins(&world, &db, "b0b0b0", &join_asking(&world, None));
        let w = welcome_of(&bo);
        assert!(w.get("home_full").is_none() && w.get("home_free").is_none(), "a player with a plot: {w}");
        let w = welcome_of(&picks_and_joins(&world, &db, "b0b0b0", &join_asking(&world, Some(SECOND_KIND))));
        assert!(w.get("home_full").is_none(), "Bo asking for the second kind keeps his homestead and is not told one was full: {w}");
        // A guest whose join named no ship (a scripted player): the counts, no full kind.
        let w = welcome_of(&picks_and_joins(&world, &db, "f00f00", &JoinHome::from_join(&serde_json::json!({ "start": SECOND_KIND }))));
        assert!(w.get("home_full").is_none(), "{w}");
        assert_eq!(w["home_free"]["homestead"], homesteads - 1, "Bo's homestead counted as held: {w}");
    }

    /// What a `game_join` says about the joiner's home (increment 1b): a ship hash that is
    /// not a string can never match (so it claims nothing), a missing or null one is absent
    /// (a scripted player), and a door is exactly two numbers or nothing. Seen red 2026-10-03
    /// with a non-string hash read as absent: "left: None, right: Some(\"\")" (such a join would
    /// have claimed a plot).
    #[test]
    fn a_join_reads_its_ship_and_door_strictly() {
        let j = |v: serde_json::Value| JoinHome::from_join(&v);
        assert_eq!(j(serde_json::json!({})), JoinHome::default());
        assert_eq!(j(serde_json::json!({ "ship_hash": null })).ship_hash, None);
        assert_eq!(j(serde_json::json!({ "ship_hash": "ab" })).ship_hash.as_deref(), Some("ab"));
        assert_eq!(j(serde_json::json!({ "ship_hash": 7 })).ship_hash.as_deref(), Some(""));
        assert_eq!(j(serde_json::json!({ "home_spawn": [1.5, 2] })).door, Some((1.5, 2.0)));
        for bad in [serde_json::json!([1.0]), serde_json::json!([1.0, 2.0, 3.0]), serde_json::json!(["x", 2.0]), serde_json::json!("1,2")] {
            assert_eq!(j(serde_json::json!({ "home_spawn": bad })).door, None, "{bad}");
        }
    }

    // Since increment 3 the world is the ship (ship_world.rs, whose tests check it is built
    // from the ship file, rooms and all): the Pioneer's tests that stood here are gone with it.

    /// Each room should have a non-zero size: a sanity check that the ship file's boxes came
    /// through.
    #[test]
    fn rooms_have_non_zero_size() {
        let world = GameWorld::new();
        assert!(!world.rooms.is_empty(), "the ship's rooms loaded");
        for room in world.rooms.iter() {
            assert!(room.size[0] > 0.0, "{} has zero width", room.id);
            assert!(room.size[1] > 0.0, "{} has zero height", room.id);
            assert!(room.size[2] > 0.0, "{} has zero depth", room.id);
        }
    }

    /// The ship is furnished (room_equipment.ron, by room type), crewed, and holds its stores.
    #[test]
    fn populates_ship_entities() {
        let world = GameWorld::new();
        assert!(world.entities.len() >= 15, "expected at least 15 ship entities, got {}", world.entities.len());
        let crew = world.entities.values().filter(|e| e.components.get("chore_agent").is_some()).count();
        assert_eq!(crew, crew_defs().len(), "every crew member stands in the world");
        assert!(world.entities.values().any(|e| e.entity_type == "food_store"), "the ship's food stores stand in the world");
    }

    /// entities_near should return only entities within radius, sorted by distance.
    #[test]
    fn entities_near_filters_and_sorts() {
        let world = GameWorld::new();
        let spawn = world.default_spawn_position();
        let nearby = world.entities_near(spawn, 15.0);

        assert!(!nearby.is_empty(), "expected entities near spawn point");

        // Verify sorted ascending by distance.
        for window in nearby.windows(2) {
            assert!(window[0].distance <= window[1].distance, "entities not sorted");
        }

        // Verify all within radius.
        for e in &nearby {
            assert!(e.distance <= 15.0, "entity {} outside radius", e.entity_id);
        }
    }

    // ── Persistence integration (save → restore through SQLite) ──

    /// Throwaway on-disk DB with the full relay schema (mirrors the storage
    /// modules' per-test helper).
    fn make_test_storage() -> crate::relay::storage::Storage {
        crate::relay::storage::Storage::open_temp("gameworld_test")
    }

    /// save_to_db → restore_from_db must reconstruct the dynamic world:
    /// non-player entities, game_time, and next_entity_id all survive a
    /// round-trip through SQLite (simulating a relay restart). PLAYER entities
    /// are deliberately REAPED on restore (v0.779): no sockets exist at
    /// startup, so a restored player is a connectionless ghost that would
    /// inflate the public game_players count forever and silently block its
    /// owner's next game_join. Their progress must be persisted to the
    /// player_progress table before the reap so a rejoin re-seeds it.
    #[test]
    fn world_save_restore_preserves_entities_time_and_next_id() {
        let db = make_test_storage();

        // Build a world, spawn a player, advance the clock, move the player.
        let mut world = GameWorld::new();
        let player_id = world.spawn_player("pk_persist", [0.0, 1.0, 0.0]);
        world.tick(5.0); // advance game_time
        world.update_position(player_id, [12.0, 1.0, 34.0], [0.0, 0.0, 0.0, 1.0]);
        let saved_entity_count = world.entities.len();
        let saved_game_time = world.game_time;
        let saved_next_id = world.next_entity_id;

        // Persist it.
        world.save_to_db(&db).expect("save_to_db");

        // A FRESH world (as if the relay restarted) restores from the snapshot.
        let mut restored = GameWorld::new();
        let did_restore = restored.restore_from_db(&db);
        assert!(did_restore, "restore_from_db should find the saved snapshot");

        // Everything EXCEPT the ghost player survives.
        assert_eq!(
            restored.entities.len(),
            saved_entity_count - 1,
            "non-player entities preserved; the ghost player reaped"
        );
        assert_eq!(restored.game_time, saved_game_time, "game_time preserved");
        assert!(restored.next_entity_id >= saved_next_id, "next_entity_id not regressed");

        // The ghost is GONE (game_players stays honest; the owner can rejoin)...
        assert!(
            restored.entities.get(&player_id).is_none(),
            "ghost player entity reaped on restore"
        );
        assert_eq!(restored.player_count(), 0, "no phantom in-world players after restart");

        // ...and their progress was persisted for the rejoin to re-seed.
        let progress = db
            .load_player_progress("pk_persist")
            .expect("progress query")
            .expect("ghost progress persisted before the reap");
        assert_eq!(progress.xp, 0, "fresh player had zero xp to preserve");
    }

    /// restore_from_db on an empty DB returns false (no snapshot) and leaves
    /// the freshly-built world intact — the relay then keeps the RON-built one.
    #[test]
    fn world_restore_on_empty_db_is_a_noop() {
        let db = make_test_storage();
        let mut world = GameWorld::new();
        let before = world.entities.len();
        assert!(!world.restore_from_db(&db), "no snapshot → returns false");
        assert_eq!(world.entities.len(), before, "world untouched when nothing to restore");
    }

    /// extract_player_progress must read the progression fields off the
    /// player entity (current quest id, completed list, xp, reputation), and
    /// seed_player_progress must fast-forward a fresh player to a saved quest
    /// while restoring xp/reputation/completed — the restore-on-join flow.
    #[test]
    fn player_progress_extract_and_seed_round_trip() {
        let mut world = GameWorld::new();
        let player_id = world.spawn_player("pk_prog", [0.0, 1.0, 0.0]);

        // Fresh player: explore_ship, zeroed stats.
        let (q, completed, xp, rep) =
            world.extract_player_progress(player_id).expect("progress");
        assert_eq!(q.as_deref(), Some("explore_ship"));
        assert!(completed.is_empty());
        assert_eq!(xp, 0);
        assert_eq!(rep, 0);

        // Simulate a returning player who finished explore_ship + meet_the_crew,
        // is now on survey_storage, with earned stats.
        let saved_completed = vec!["explore_ship".to_string(), "meet_the_crew".to_string()];
        let ok = world.seed_player_progress(
            player_id,
            Some("survey_storage"),
            &saved_completed,
            300,
            15,
        );
        assert!(ok, "seed should apply");

        // The entity now reflects the restored progress.
        let (q2, completed2, xp2, rep2) =
            world.extract_player_progress(player_id).expect("progress");
        assert_eq!(q2.as_deref(), Some("survey_storage"), "fast-forwarded to saved quest");
        assert_eq!(completed2, saved_completed, "completed list restored");
        assert_eq!(xp2, 300, "xp restored");
        assert_eq!(rep2, 15, "reputation restored");
    }

    // ── Crew chore AI (v0.663) ──

    /// The rotation is deterministic: one slot forward per completed chore,
    /// wrapping, staggered by npc_seq so crew don't all start on chore 0.
    #[test]
    fn next_chore_index_rotates_deterministically() {
        assert_eq!(next_chore_index(0, 0, 0), None, "empty catalog yields no chore");
        assert_eq!(next_chore_index(0, 0, 4), Some(0));
        assert_eq!(next_chore_index(0, 1, 4), Some(1));
        assert_eq!(next_chore_index(0, 4, 4), Some(0), "wraps after a full cycle");
        assert_eq!(next_chore_index(0, 5, 4), Some(1));
        assert_eq!(next_chore_index(2, 0, 4), Some(2), "npc_seq staggers the start");
        assert_eq!(next_chore_index(3, 2, 4), Some(1));
        // Every chore in the catalog is eventually visited by any single NPC.
        let visited: std::collections::HashSet<usize> =
            (0..4).map(|done| next_chore_index(1, done, 4).unwrap()).collect();
        assert_eq!(visited.len(), 4, "a full rotation covers the whole catalog");
    }

    /// Straight-line travel covers distance at the requested speed, arrives
    /// on the expected step, and never overshoots the target.
    #[test]
    fn step_toward_travels_at_speed_and_never_overshoots() {
        let target = [3.0_f32, 0.0, 0.0];
        let mut pos = [0.0_f32, 0.0, 0.0];
        let mut steps = 0;
        loop {
            let (p, arrived) = step_toward(pos, target, 1.5, 0.5); // 0.75 m per step
            assert!(p[0] <= 3.0 + 1e-4, "must never overshoot the target");
            pos = p;
            steps += 1;
            if arrived { break; }
            assert!(steps < 100, "must converge");
        }
        assert_eq!(pos, target, "arrival snaps exactly onto the target");
        assert_eq!(steps, 4, "3.0 m at 0.75 m/step arrives on the 4th step");
        // Degenerate case: already at the target.
        let (p, arrived) = step_toward(target, target, 1.5, 0.5);
        assert!(arrived);
        assert_eq!(p, target);
    }

    /// data/npc/chores.ron parses, ids are unique, labels/durations are sane,
    /// and every chore's place is a room of the ship (ship_world.rs has its spots on no plot).
    #[test]
    fn chores_file_parses_and_room_ids_resolve() {
        let world = GameWorld::new();
        assert!(!world.chores.is_empty(), "data/npc/chores.ron must load and validate");
        let mut seen = std::collections::HashSet::new();
        for c in &world.chores {
            assert!(seen.insert(c.id.clone()), "duplicate chore id {}", c.id);
            assert!(!c.label.trim().is_empty(), "chore {} needs a label", c.id);
            assert!(!c.label.contains('\u{2014}'), "chore {} label contains an em dash", c.id);
            assert!(c.duration_secs > 0.0, "chore {} needs a positive duration", c.id);
            assert!(
                world.rooms.iter().any(|r| r.id == c.place),
                "chore {} references unknown place {}", c.id, c.place
            );
        }
    }

    /// Every spawned crew NPC's role has at least one allowed chore (so nobody
    /// idles forever), and every role's chores stand at sites at least 5 m apart
    /// (so crew visibly walk between tasks -- the design goal). Increment 3: the
    /// Pioneer's rule was "two rooms", and the ship's rooms are big (the Commons
    /// is 34 x 55 m), so the walk between sites is what shows.
    #[test]
    fn every_crew_role_walks_between_its_chores() {
        let world = GameWorld::new();
        let agents: Vec<&GameEntity> = world.entities.values()
            .filter(|e| e.components.get("chore_agent").and_then(|v| v.as_bool()).unwrap_or(false))
            .collect();
        assert!(!agents.is_empty(), "expected crew chore agents in the world");
        for e in &agents {
            let role = e.components.get("role").and_then(|v| v.as_str()).unwrap_or("");
            let allowed = allowed_chore_indices(&world.chores, role);
            assert!(!allowed.is_empty(), "role {role} has no allowed chores");
            let sites: Vec<[f32; 3]> = allowed.iter().filter_map(|&i| world.chore_site_of(&world.chores[i])).collect();
            let far = sites.iter().any(|a| sites.iter().any(|b| ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() >= 5.0));
            assert!(far, "role {role} chores stand within 5 m of each other ({sites:?}) -- crew should walk between tasks");
        }
    }

    /// Live loop: over 120 simulated seconds every crew NPC completes at least
    /// one chore, the event stream shows the full traveling -> working ->
    /// completed lifecycle in order, and the synced `activity` label is kept.
    #[test]
    fn crew_complete_chores_and_rotate() {
        let mut world = GameWorld::new();
        assert!(!world.chores.is_empty());
        let agent_id = *world.entities.iter()
            .find(|(_, e)| e.components.get("chore_agent").and_then(|v| v.as_bool()).unwrap_or(false))
            .map(|(id, _)| id)
            .expect("at least one crew agent");

        let mut all_events: Vec<NpcChoreEvent> = Vec::new();
        for _ in 0..2400 { // 120 s at the live 50 ms tick
            all_events.extend(world.tick(0.05));
        }

        for (id, e) in &world.entities {
            let is_agent = e.components.get("chore_agent").and_then(|v| v.as_bool()).unwrap_or(false);
            if !is_agent { continue; }
            let done = e.components.get("chores_done").and_then(|v| v.as_u64()).unwrap_or(0);
            assert!(done >= 1, "crew entity {id} completed no chores in 120 s");
            let activity = e.components.get("activity").and_then(|v| v.as_str()).unwrap_or("");
            assert!(!activity.is_empty(), "crew entity {id} lost its activity label");
            // While a chore is in flight, the flat activity label mirrors it.
            if let Some(chore) = e.components.get("chore") {
                assert_eq!(
                    chore.get("label").and_then(|v| v.as_str()),
                    Some(activity),
                    "activity label must match the current chore"
                );
            }
        }

        let states: Vec<&str> = all_events.iter()
            .filter(|ev| ev.entity_id == agent_id)
            .map(|ev| ev.chore_state.as_str())
            .collect();
        let first_travel = states.iter().position(|s| *s == "traveling");
        let first_work = states.iter().position(|s| *s == "working");
        let first_done = states.iter().position(|s| *s == "completed");
        assert!(first_travel.is_some(), "agent never broadcast traveling");
        assert!(first_work.is_some(), "agent never broadcast working");
        assert!(first_done.is_some(), "agent never broadcast completed");
        assert!(first_travel < first_work, "traveling must precede working");
        assert!(first_work < first_done, "working must precede completed");
    }

    /// The dwell at a chore site matches the chore's declared duration_secs
    /// (within one tick of quantization), in REAL seconds: the world's clock
    /// runs at its time scale (1x by default, faster if an admin sets it),
    /// the crew's work does not. Run at 72x, where a dwell counted on the
    /// clock would end 72 times too soon; at the 1x default the two agree.
    #[test]
    fn working_dwell_matches_chore_duration() {
        let mut world = GameWorld::new();
        super::super::ship_stores::at_simplified_speed(&mut world);
        assert!(!world.chores.is_empty());
        let mut working_at: Option<(u64, String, f64)> = None;
        let mut completed_at: Option<f64> = None;
        let mut real_s = 0.0_f64;
        'sim: for _ in 0..20_000 { // up to 1000 simulated seconds
            real_s += 0.05;
            for ev in world.tick(0.05) {
                match (&working_at, ev.chore_state.as_str()) {
                    (None, "working") => {
                        working_at = Some((ev.entity_id, ev.chore_id.clone(), real_s));
                    }
                    (Some((id, _, _)), "completed") if ev.entity_id == *id => {
                        completed_at = Some(real_s);
                        break 'sim;
                    }
                    _ => {}
                }
            }
        }
        let (_, chore_id, started) = working_at.expect("an NPC reached working");
        let finished = completed_at.expect("the same NPC completed its chore");
        let duration = world.chores.iter()
            .find(|c| c.id == chore_id)
            .map(|c| c.duration_secs as f64)
            .expect("chore def exists");
        let dwell = finished - started;
        assert!(
            dwell >= duration - 1e-6 && dwell <= duration + 0.15,
            "dwell {dwell:.2}s should match duration {duration:.2}s within one tick"
        );
    }

    /// THE SHARED WORLD'S CLOCK RUNS AT ITS TIME SCALE (operator, 2026-10-04:
    /// set from the app, and real time by default since that evening). A new
    /// world's clock moves one game second for each real second of ticks, so
    /// a 24-hour day takes a real day; set to the Simplified 72x it moves 72,
    /// a day in 20 real minutes; set to 24x it moves 24, from where it was
    /// (the date never jumps); and the sync every game sets its clock by
    /// carries both the clock and its speed.
    ///
    /// Seen red 2026-10-04 with `tick` back to `game_time += dt`: "one real
    /// second at 72x is 72 game seconds, got 1.0000000000000002". At the 1x
    /// default the two agree, which is why the 72x step is set by hand.
    #[test]
    fn the_shared_world_clock_runs_at_its_time_scale() {
        let mut world = GameWorld::new();
        assert_eq!(world.time_scale, 1.0, "a new world runs in real time (1x)");
        let start = world.game_time;
        for _ in 0..20 {
            world.tick(0.05); // the relay's 20 Hz tick: one real second
        }
        let moved = world.game_time - start;
        assert!((moved - 1.0).abs() < 1e-6, "one real second at 1x is one game second, got {moved}");

        world.time_scale = 72.0;
        let before = world.game_time;
        for _ in 0..20 {
            world.tick(0.05);
        }
        let moved = world.game_time - before;
        assert!((moved - 72.0).abs() < 1e-6, "one real second at 72x is 72 game seconds, got {moved}");
        // A day of 86,400 game seconds in 20 real minutes.
        assert!((86_400.0 / world.time_scale / 60.0 - 20.0).abs() < 1e-9);

        world.time_scale = 24.0;
        let before = world.game_time;
        for _ in 0..20 {
            world.tick(0.05);
        }
        let moved = world.game_time - before;
        assert!((moved - 24.0).abs() < 1e-6, "at 24x a real second is 24 game seconds, got {moved}");

        let sync = world.time_sync_json();
        assert_eq!(sync["type"], "game_time_sync");
        assert_eq!(sync["time_scale"].as_f64(), Some(24.0), "the sync says how fast the clock runs");
        assert_eq!(sync["game_time"].as_f64(), Some(world.game_time));
    }

    /// End-to-end via SQLite: a player's progress saved to player_progress and
    /// re-applied to a fresh player entity (the exact game_join restore path)
    /// keeps them on the right quest with the right stats.
    #[test]
    fn player_progress_persists_and_restores_via_db() {
        let db = make_test_storage();

        // Save a returning player's progress through the storage layer.
        let completed = vec!["explore_ship".to_string()];
        db.save_player_progress("pk_join", Some("meet_the_crew"), &completed, 100, 5)
            .expect("save_player_progress");

        // New world + fresh spawn (relay restarted; player rejoins).
        let mut world = GameWorld::new();
        let player_id = world.spawn_player("pk_join", [0.0, 1.0, 0.0]);

        // Load + seed, exactly like handle_game_join does.
        let loaded = db.load_player_progress("pk_join").unwrap().expect("row present");
        world.seed_player_progress(
            player_id,
            loaded.current_quest.as_deref(),
            &loaded.completed_quests,
            loaded.xp,
            loaded.reputation,
        );

        let (q, completed_out, xp, rep) =
            world.extract_player_progress(player_id).expect("progress");
        assert_eq!(q.as_deref(), Some("meet_the_crew"), "resumed on saved quest");
        assert_eq!(completed_out, completed);
        assert_eq!(xp, 100);
        assert_eq!(rep, 5);
    }

    /// The embedded crew + equipment registries (v0.937 infinite-of-x
    /// migration) must parse and cover the ship (increment 3): every crew member's post is a
    /// room of the ship and they have dialog, greetings and a name; every room type of the
    /// ship is furnished; the stores of data/food/ship_stores.ron are not the only storage
    /// (the survey_storage quest has lockers and bins to find); and every crew household is
    /// one the stores know ("crew" or "homestead"). So the ship never silently spawns empty
    /// because of a data typo.
    #[test]
    fn crew_and_equipment_registries_parse_and_cover_the_ship() {
        let crew: Vec<CrewDef> =
            ron::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/npc/crew.ron"))).expect("crew.ron parses");
        let equip: Vec<RoomEquipmentDef> =
            ron::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ships/room_equipment.ron")))
                .expect("room_equipment.ron parses");
        let world = GameWorld::new();
        assert!(crew.len() >= 5, "the ship has its crew: {}", crew.len());
        for c in &crew {
            assert!(world.rooms.iter().any(|r| r.id == c.post), "{}'s post {} is not a room of the ship", c.name, c.post);
            assert!(
                !c.dialog.is_empty() && !c.greetings.is_empty() && !c.name.is_empty(),
                "crew {} is missing dialog/greetings/name", c.name
            );
            assert!(c.household == "crew" || c.household == "homestead", "{}'s household {} is unknown", c.name, c.household);
            for line in c.dialog.iter().chain(&c.greetings) {
                assert!(!line.contains('—'), "{}'s line has an em dash: {line}", c.name);
            }
        }
        for r in world.rooms.iter() {
            let e = equip.iter().find(|e| e.room_type == r.room_type);
            assert!(e.is_some_and(|e| !e.items.is_empty()), "no equipment for room type {} ({})", r.room_type, r.id);
        }
        let storage = world.entities.values().filter(|e| e.components.get("storage").and_then(|v| v.as_bool()) == Some(true) && e.entity_type != "food_store").count();
        assert!(storage >= 2, "the survey_storage quest has lockers and bins to find: {storage}");
    }
}
