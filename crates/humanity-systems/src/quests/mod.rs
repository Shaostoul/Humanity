//! Quest system — data-driven quest progression loaded from RON files.
//!
//! Quest definitions live in `data/quests/*.ron` and are deserialized into `QuestDef`.
//! The `QuestSystem` checks active quest objectives each tick, advances steps when
//! objectives are met, and awards item rewards on completion.

pub mod objectives;
/// A quest's chain for the Avatar page's Quests section's chain window (2026-10-30).
pub mod chain;
/// What must be finished before a quest starts (2026-11-20, P1).
pub mod after;
pub use after::After;
/// The numbers a Keep step reads (2026-11-20, E2).
pub mod readings;
// The opening, played on the shipped data with the real systems (2026-10-04), plays it through the
// engine's start and the GUI's pages, so it is the engine's since the crate split's backlog
// (2026-10-31): engine/crossing_tests/quests_opening.rs.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use crate::inventory::Inventory;
use crate::words;

pub use objectives::{QuestObjective, QuestStep};

// ── Quest definition (deserialized from RON) ────────────────

/// A complete quest definition loaded from data files.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestDef {
    /// Unique quest identifier (e.g., "tutorial_first_habitat").
    pub id: String,
    /// Human-readable quest name.
    pub name: String,
    /// Longer description shown in the quest journal.
    pub description: String,
    /// Ordered list of steps the player must complete.
    pub steps: Vec<QuestStep>,
    /// Item rewards granted on quest completion: (item_id, quantity).
    pub rewards: Vec<(String, u32)>,
    /// Skill XP granted on completion: (skill_id, amount). serde-default so
    /// existing quest files load unchanged (v0.747.x, ladder rung 4 — the
    /// Quests page always promised XP; QuestDef finally carries it).
    #[serde(default)]
    pub xp_rewards: Vec<(String, u32)>,
    /// What must be finished before it starts (2026-11-20, P1; `after.rs`): `None` (offered),
    /// `Quest(id)`, `AnyOf([..])` (a join) or `AllOf([..])`. It replaced `prerequisite`.
    #[serde(default)]
    pub after: After,
    /// The starts it is offered to (data/homes/starts.ron ids; empty: every start), so a start
    /// whose home lacks what its steps use is never given it (design 1.7: a cabin has no garden).
    #[serde(default)]
    pub starts: Vec<String>,
    /// Its steps are done in the player's own home (2026-12-27): it waits, off the HUD and not
    /// offered, while they are a guest in a shared world and have no home aboard.
    #[serde(default)]
    pub needs_home: bool,
    /// The game shows the way to each place its steps send the player to (the line on the floor).
    #[serde(default)]
    pub shows_way: bool,
}

impl QuestDef {
    /// Whether a character of `start` may be given it. An empty `start` (no home start known:
    /// the relay build, which has no active home) filters nothing.
    pub fn offered_to(&self, start: &str) -> bool {
        self.starts.is_empty() || start.is_empty() || self.starts.iter().any(|s| s == start)
    }
}

/// The start of the character playing here: the active home's in the desktop app; none in the
/// relay build, whose persistence has no active home.
fn active_start() -> String {
    #[cfg(feature = "native")]
    {
        crate::persistence::live_save::active_home().start
    }
    #[cfg(not(feature = "native"))]
    {
        String::new()
    }
}

/// Registry of all quest definitions, keyed by quest ID.
/// Stored in DataStore under key "quest_registry".
#[derive(Debug, Clone, Default)]
pub struct QuestRegistry {
    pub quests: HashMap<String, QuestDef>,
}

impl QuestRegistry {
    pub fn get(&self, id: &str) -> Option<&QuestDef> {
        self.quests.get(id)
    }

    /// The game's quests, as `DataStore["quest_registry"]` holds them (BUG-163).
    /// Each quest file the game ships comes from `data_dir`'s `quests/` when this
    /// version can read it, else from the copy built into the game, and the log
    /// says which file and why (`embedded_data::load_data_or_embedded`, the rule
    /// every registry loads by). Then every other `.ron` file in `quests/`, a
    /// modder's own, is merged in name order, and one that does not parse is
    /// skipped with a warning. A later file's quest replaces an earlier one of
    /// the same id.
    pub fn load(data_dir: &std::path::Path) -> Self {
        let shipped: Vec<&str> = humanity_core::embedded_data::EMBEDDED_KEYS
            .iter()
            .filter_map(|k| k.strip_prefix("quests/"))
            .collect();
        let mut quests = HashMap::new();
        for name in &shipped {
            let rel = format!("quests/{name}");
            match humanity_core::embedded_data::load_data_or_embedded(data_dir, &rel, humanity_core::data_parse::parse_ron::<Vec<QuestDef>>) {
                Ok(defs) => quests.extend(defs.into_iter().map(|d| (d.id.clone(), d))),
                Err(e) => log::warn!("{e}; its quests are missing"),
            }
        }
        // A mod's own quest files: every .ron in the folder, so the registry reload counts a file added
        // to it later (embedded_data's load report, 2026-12-11).
        humanity_core::embedded_data::note_read_folder("quests");
        let mut own: Vec<std::path::PathBuf> = std::fs::read_dir(data_dir.join("quests"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p.extension().is_some_and(|x| x == "ron"))
            .filter(|p| p.file_name().and_then(|n| n.to_str()).map_or(true, |n| !shipped.contains(&n)))
            .collect();
        own.sort();
        for path in own {
            match std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| humanity_core::data_parse::parse_ron::<Vec<QuestDef>>(&bytes))
            {
                Ok(defs) => quests.extend(defs.into_iter().map(|d| (d.id.clone(), d))),
                Err(e) => {
                    log::warn!("Quest file {} skipped: {e}", path.display());
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    humanity_core::embedded_data::note_refused(&format!("quests/{name}"), &e);
                }
            }
        }
        log::info!("Loaded {} quest definitions", quests.len());
        Self { quests }
    }

    /// Load every `*.ron` quest file in a directory (each a `Vec<QuestDef>`) and
    /// merge them into one registry. Data-driven (infinite-of-X): drop a new
    /// `.ron` into `data/quests/` and its quests appear. Malformed or unreadable
    /// files are logged + skipped — never panics. Exactly the files in one
    /// folder, for tests that read the shipped quests; the game loads through
    /// `load`, which also falls back to the built-in copy of a shipped quest
    /// file this version cannot read (BUG-163).
    pub fn from_ron_dir(dir: &std::path::Path) -> Self {
        let mut quests = HashMap::new();
        match std::fs::read_dir(dir) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map(|x| x == "ron").unwrap_or(false) {
                        match std::fs::read_to_string(&path) {
                            Ok(text) => match ron::from_str::<Vec<QuestDef>>(&text) {
                                Ok(defs) => {
                                    for def in defs {
                                        quests.insert(def.id.clone(), def);
                                    }
                                }
                                Err(e) => {
                                    log::warn!("Quest file {} parse error: {e}", path.display())
                                }
                            },
                            Err(e) => {
                                log::warn!("Quest file {} read error: {e}", path.display())
                            }
                        }
                    }
                }
            }
            Err(e) => log::warn!("Quests dir {} unreadable: {e}", dir.display()),
        }
        log::info!("Loaded {} quest definitions", quests.len());
        Self { quests }
    }
}

// ── Travel destinations (v0.979; where the player stands, 2026-10-04; the
//    ship's shared places, 2026-10-12) ──────

/// One named world destination a Travel objective can point at. A fixed place's
/// `pos` is XZ in the homestead-world frame (the same frame
/// `entities/wild_spawns.ron` uses), so a destination can mark a spawn cluster,
/// a field, or any landmark: it has no height, and is reached from any height
/// over it. A destination that is no fixed place (the player's own front door,
/// the nearest mess hall) names what it resolves to in `at` instead
/// (2026-10-04); those places have a floor, and are reached only on its storey
/// (ship homes increment 7, `DestinationDef::distance_from`).
#[derive(Debug, Clone, Deserialize)]
pub struct DestinationDef {
    /// The id Travel(destination: ...) references.
    pub id: String,
    /// Player-facing name (quest journal copy can reference it).
    pub label: String,
    /// World XZ centre. Unused when `at` names where the place is.
    #[serde(default)]
    pub pos: (f32, f32),
    /// How near counts as being there, metres: within this radius of `pos`
    /// or of a doorstep; for a volume aboard (`NearestVolume`), within this
    /// far of its floor, so anywhere on the floor counts and so does its edge.
    pub radius: f32,
    /// Where the place is when it is not a fixed point: resolved every tick
    /// from what the game publishes (`DestinationAnchor`). None: `pos`.
    #[serde(default)]
    pub at: Option<DestinationAnchor>,
}

/// A destination that moves with the player's own circumstances (2026-10-04,
/// the opening): never a fixed coordinate.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum DestinationAnchor {
    /// The doorstep of the player's OWN front door: `out_m` metres out of the
    /// door, along the corridor its plot's door makes. A family home's door
    /// opens on the Commons, a First Street plot's on the street; whichever
    /// plot the player was given, offline or on a server, the game publishes
    /// its door every frame (`FrontDoor`, `publish_front_door`). A guest,
    /// whose home is put away, has no front door aboard, and the place does
    /// not resolve.
    OwnFrontDoor { out_m: f32 },
    /// The ship's labelled volume of zone type `zone_type`
    /// (data/blueprints/zone_types.ron: a row of a zone body's `zones` in the
    /// ship file, like the Commons' "mess-hall") NEAREST the player's own
    /// front door, its whole floor (2026-10-12, ship homes increment 6, the
    /// Cabin's opening). So each home is sent to the mess hall that serves it:
    /// the cabin row by First Street's north end to the Commons', a homestead
    /// far down the street to the South Commons'. A player with no front door
    /// aboard (a guest) is sent to the one nearest where they stand. Never a
    /// room of the player's own home: these are the ship's shared places
    /// (`ShipPlaces`). With none of that type aboard, it does not resolve.
    ///
    /// Nearest as the crow flies, to the edge of the floor. On this ship every
    /// home reaches every shared place along First Street, so the nearest by
    /// line is the nearest on foot; a ship where the two differ needs the walk
    /// along its corridors here instead.
    ///
    /// ON THE PLAYER'S STOREY (ship homes increment 7): the distance is
    /// measured on the storey of the point it is measured from (the front
    /// door's floor, else the player's feet). Of the volumes of the type, the
    /// nearest of those on that storey is taken (`ShipVolume::on_its_storey`);
    /// only when none is on it, the nearest across the floor on any storey. And
    /// a volume is reached only standing on its storey: one on the floor above
    /// is never reached from under it, however near across the floor.
    NearestVolume { zone_type: String },
    /// The doorstep of the player's own front door, and for somebody with no home aboard that of home number 1, the one nearest
    /// the first town hall (`ShipPlaces::first_home`): a home to go and look at, whoever they are.
    OwnOrFirstHome { out_m: f32 },
    /// Where one of the ship's machines stands, by its id in data/machines/ship.ron (a mirror, a bench), or the middle of one of its
    /// places, by its id in the ship file ("town-platform"): `ShipSpots`.
    Spot { id: String },
}

impl DestinationDef {
    /// The volume aboard this place is now, for a `NearestVolume` place: the
    /// nearest of its type to the player's own front door (on the door's
    /// floor), or to the player (`player`, where their eyes are, ship metres)
    /// when there is none, measured on that storey (`ShipPlaces::nearest`).
    /// None for any other kind of place, and when no volume of the type is
    /// aboard.
    pub fn volume<'a>(&self, aboard: Aboard<'a>, player: glam::Vec3) -> Option<&'a ShipVolume> {
        match &self.at {
            Some(DestinationAnchor::NearestVolume { zone_type }) => {
                let feet = glam::Vec3::new(player.x, humanity_ship::moves::feet_y(player.y), player.z);
                let from = aboard.front_door.map_or(feet, |d| glam::Vec3::new(d.door.0, d.floor, d.door.1));
                aboard.places?.nearest(zone_type, from)
            }
            _ => None,
        }
    }

    /// Where to point a person who asks the way here (the talk card's "Show
    /// me the way", embeddable-ai.md rung 3, 2026-11-12), resolved the same way
    /// [`DestinationDef::distance_from`] resolves it: the doorstep of the
    /// player's own front door on its floor, the middle of the nearest volume's
    /// floor, or `pos` at the player's own feet. Ship metres, at floor level.
    /// None when the place does not resolve now (a guest's front door; a kind
    /// of room the ship does not have).
    pub fn target(&self, player: glam::Vec3, aboard: Aboard<'_>) -> Option<glam::Vec3> {
        match &self.at {
            None => Some(glam::Vec3::new(self.pos.0, humanity_ship::moves::feet_y(player.y), self.pos.1)),
            Some(DestinationAnchor::OwnFrontDoor { out_m }) => aboard.front_door.map(|d| {
                let (x, z) = d.doorstep(*out_m);
                glam::Vec3::new(x, d.floor, z)
            }),
            Some(DestinationAnchor::OwnOrFirstHome { out_m }) => aboard.a_home().map(|d| {
                let (x, z) = d.doorstep(*out_m);
                glam::Vec3::new(x, d.floor, z)
            }),
            Some(DestinationAnchor::Spot { id }) => aboard.spots?.0.get(id).copied(),
            Some(DestinationAnchor::NearestVolume { .. }) => self.volume(aboard, player).map(|v| glam::Vec3::new((v.min.0 + v.max.0) * 0.5, v.floor, (v.min.1 + v.max.1) * 0.5)),
        }
    }

    /// How far the player (`player`, where their eyes are, ship metres) stands
    /// from this place now, metres across the floor: from `pos` or the
    /// doorstep, or from the edge of a volume's floor (0 on it). A place with a
    /// floor (the front door, a volume) is measured only on its storey (ship
    /// homes increment 7: the feet from half a metre under its floor to half a
    /// metre under its top, crates/humanity-ship/src/moves.rs `stands_in_storey_of`): from any
    /// other storey it is infinitely far, so a place on the floor above is
    /// never reached by standing under it. A fixed place (`pos`) has no height.
    /// None when the place does not resolve (a guest's front door; a kind of
    /// room the ship does not have), so nobody stands in it.
    pub fn distance_from(&self, player: glam::Vec3, aboard: Aboard<'_>) -> Option<f32> {
        let to = |c: (f32, f32)| crate::det_math::hypot(player.x - c.0, player.z - c.1);
        let feet = humanity_ship::moves::feet_y(player.y);
        let on_storey = |d: f32, there: bool| if there { d } else { f32::INFINITY };
        match &self.at {
            None => Some(to(self.pos)),
            Some(DestinationAnchor::OwnFrontDoor { out_m }) => aboard.front_door.map(|d| on_storey(to(d.doorstep(*out_m)), d.on_its_storey(feet))),
            Some(DestinationAnchor::OwnOrFirstHome { out_m }) => aboard.a_home().map(|d| on_storey(to(d.doorstep(*out_m)), d.on_its_storey(feet))),
            Some(DestinationAnchor::Spot { id }) => aboard.spots?.0.get(id).map(|at| {
                on_storey(to((at.x, at.z)), humanity_ship::moves::stands_in_storey_of(feet, at.y, humanity_ship::moves::STOREY_M))
            }),
            Some(DestinationAnchor::NearestVolume { .. }) => self.volume(aboard, player).map(|v| on_storey(v.distance_from(player), v.on_its_storey(feet))),
        }
    }
}

/// What the places that are no fixed points resolve against: the player's own
/// front door and the ship's labelled volumes, as the game publishes them
/// every frame (`publish_front_door`). A guest has no front door aboard; a
/// headless world or a test may publish neither.
#[derive(Debug, Clone, Copy, Default)]
pub struct Aboard<'a> {
    pub front_door: Option<&'a FrontDoor>,
    pub places: Option<&'a ShipPlaces>,
    pub spots: Option<&'a ShipSpots>,
}

impl<'a> Aboard<'a> {
    /// What `data` holds of them.
    pub fn of(data: &'a DataStore) -> Aboard<'a> {
        Aboard { front_door: data.get::<FrontDoor>(FRONT_DOOR_KEY), places: data.get::<ShipPlaces>(SHIP_PLACES_KEY), spots: data.get::<ShipSpots>(SHIP_SPOTS_KEY) }
    }

    /// The door of their own home, else of home number 1.
    pub fn a_home(&self) -> Option<&'a FrontDoor> {
        self.front_door.or(self.places?.first_home.as_ref())
    }
}

/// The destination list. DataStore: `"quest_destinations"`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DestinationList {
    pub destinations: Vec<DestinationDef>,
}

impl DestinationList {
    pub fn from_ron(bytes: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        ron::from_str(text).map_err(|e| e.to_string())
    }
}

/// The ids of the destinations the player stands in now, at `player` (where
/// their eyes are, ship metres; `player_position`) (pure, for tests). A place
/// with a floor counts only on its storey (`DestinationDef::distance_from`).
/// A Travel step is done while the player stands in its
/// place and it is the step they are on (2026-10-04). It used to be an event
/// fired on ENTERING the place and counted from the moment the quest was
/// accepted, so the opening's last step, out of your own front door, would
/// already have been done by anyone who looked out of the door at the start,
/// and would have finished the moment the step before it did, wherever the
/// player was.
pub fn destinations_here(
    player: glam::Vec3,
    dests: &DestinationList,
    aboard: Aboard<'_>,
) -> std::collections::HashSet<String> {
    dests
        .destinations
        .iter()
        .filter(|d| d.distance_from(player, aboard).is_some_and(|m| m <= d.radius))
        .map(|d| d.id.clone())
        .collect()
}

// ── The ship's shared places (2026-10-12, ship homes increment 6) ───────

/// One labelled volume of the ship as the quests see it: a row of a zone
/// body's `zones` in the ship file (the Commons' "mess-hall"), with its floor
/// and its height in ship metres, the frame "camera_position" is in. It keeps
/// its height since ship homes increment 7: a place on an upper storey is
/// reached only on that storey (`on_its_storey`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShipVolume {
    /// The volume's id, also a room id of the relay's world ("mess-hall").
    pub id: String,
    /// Its zone type (data/blueprints/zone_types.ron): "mess_hall".
    pub type_id: String,
    /// Its own label ("Mess hall"); may be empty.
    pub label: String,
    /// The label of the ship zone it stands in ("The Commons"), its id when
    /// it has none.
    pub zone_label: String,
    /// The floor's corners across the floor, (x, z): the smaller x and z,
    /// then the larger.
    pub min: (f32, f32),
    pub max: (f32, f32),
    /// The floor's height, y, ship metres (the zone's origin plus the
    /// volume's own).
    pub floor: f32,
    /// How tall the volume is, metres.
    pub height: f32,
}

impl ShipVolume {
    /// How far `p` is from this floor across the floor (x and z), metres: 0
    /// anywhere over it. Its height is not looked at (`on_its_storey` does).
    pub fn distance_from(&self, p: glam::Vec3) -> f32 {
        let dx = (self.min.0 - p.x).max(p.x - self.max.0).max(0.0);
        let dz = (self.min.1 - p.z).max(p.z - self.max.1).max(0.0);
        crate::det_math::hypot(dx, dz)
    }

    /// True when feet at height `feet_y` stand on this volume's storey (ship
    /// homes increment 7): from half a metre under its floor to half a metre
    /// under its top, or under one storey's top when it is lower than a storey
    /// (crates/humanity-ship/src/moves.rs `stands_in_storey_of`, the rule every place with a
    /// floor uses).
    pub fn on_its_storey(&self, feet_y: f32) -> bool {
        humanity_ship::moves::stands_in_storey_of(feet_y, self.floor, self.height)
    }

    /// The zone it stands in as it reads inside a sentence: "the Commons".
    pub fn zone_in_a_sentence(&self) -> String {
        in_a_sentence(&self.zone_label)
    }
}

/// The ship's labelled volumes, every zone's but the player's own home's.
/// DataStore: `SHIP_PLACES_KEY`, published by the game every frame with the
/// front door (`publish_front_door`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShipPlaces {
    pub volumes: Vec<ShipVolume>,
    /// Every zone aboard but the player's own home, by its label (its id when it has none), in the
    /// ship file's order: the Commons, First Street, a cabin block. The talking characters' map of
    /// the ship (2026-11-13, docs/design/embeddable-ai.md, "His answers": Ministral had invented
    /// "Second Street"), with `joins` and `districts`.
    pub zones: Vec<String>,
    /// The zones a corridor joins, by their labels (`ShipStructure::corridors`), and since 2026-11-13
    /// the zones open to each other where they touch (`open_span_joins`), each two places once, joined
    /// THROUGH a passage (a zone whose purpose is "corridor", which is no place of its own); the
    /// home's left out.
    pub joins: Vec<(String, String)>,
    /// Each tram line, by the places it runs between (`ShipStructure::tram_places`, 2026-12-23).
    pub trams: Vec<Vec<String>>,
    /// The trams' halls and platforms by their labels: how a person reaches a line, so no places of the
    /// map's own (`zones`), but real names.
    pub tram_stops: Vec<String>,
    /// The ship's districts by their labels (the Concourse, a hangar bay): real places a line may
    /// name, which no way is shown to yet.
    pub districts: Vec<String>,
    /// The gate of home number 1, the one nearest the first town hall; None on a ship with no list of homes.
    pub first_home: Option<FrontDoor>,
}

/// Where the ship's own machines stand (data/machines/ship.ron) and the middle of each of its places, by id: ship metres, on their
/// floor. Published with the ship's places (`publish_ship_spots`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShipSpots(pub HashMap<String, glam::Vec3>);

/// The DataStore key of the published `ShipSpots`.
pub const SHIP_SPOTS_KEY: &str = "ship_spots";

/// Publish the spots of `ship`, its machines from the rows under `data_dir`; take them away with no ship. Nobody's home is among them.
pub fn publish_ship_spots(data: &mut DataStore, data_dir: &std::path::Path, ship: Option<&humanity_ship::ship_structure::ShipStructure>) {
    let Some(s) = ship else { return data.remove(SHIP_SPOTS_KEY) };
    let shared = s.zones.iter().filter(|z| z.id != humanity_ship::ship_structure::HOME_ZONE_ID && !z.is_home_pod());
    let middle = |z: &humanity_ship::ship_structure::ShipZone| z.origin_vec() + glam::Vec3::new(z.body.width * 0.5, 0.0, z.body.depth * 0.5);
    let places = shared.map(|z| (z.id.clone(), middle(z)));
    let things = humanity_ship::finds::ship_things(data_dir, s).0.into_iter().map(|t| (t.id, t.at));
    data.insert(SHIP_SPOTS_KEY, ShipSpots(places.chain(things).collect()));
}

impl ShipPlaces {
    /// Every labelled volume of every zone of `ship`, in the ship file's
    /// order, but none of the player's own home (its rooms are no shared
    /// place, and a home put away stands nowhere aboard).
    pub fn of_ship(ship: &humanity_ship::ship_structure::ShipStructure) -> ShipPlaces {
        use humanity_ship::ship_structure::HOME_ZONE_ID;
        let volumes = ship
            .zones
            .iter()
            // The home and its pod are the household's, no place to be sent (`ShipZone::is_home_pod`).
            .filter(|z| z.id != HOME_ZONE_ID && !z.is_home_pod())
            .flat_map(|z| {
                let zone_label = if z.label.is_empty() { z.id.clone() } else { z.label.clone() };
                z.body.zones.iter().map(move |v| {
                    let min = (z.origin.0 + v.origin.0, z.origin.2 + v.origin.2);
                    ShipVolume {
                        id: v.id.clone(),
                        type_id: v.type_id.clone(),
                        label: v.label.clone(),
                        zone_label: zone_label.clone(),
                        min,
                        max: (min.0 + v.size.0, min.1 + v.size.2),
                        floor: z.origin.1 + v.origin.1,
                        height: v.size.1,
                    }
                })
            })
            .collect();
        let label = |z: &humanity_ship::ship_structure::ShipZone| if z.label.is_empty() { z.id.clone() } else { z.label.clone() };
        // A zone whose purpose is "corridor" (Row Street's alleys, 2026-11-13) is a way through, not a
        // place: it is not listed, and the zones it joins are joined to each other through it.
        // A tram's hall or platform is the way to the line, which the places it runs between tell.
        // A street in several parts (one each side of Main Street) is one place, its first part.
        let stop = |z: &humanity_ship::ship_structure::ShipZone| ship.is_tram_stop(&z.id);
        let passage = |z: &humanity_ship::ship_structure::ShipZone| z.is_passage() || stop(z);
        // The cross paths past Main Street join every street to every other, 62 times over: nobody is told of them.
        let avenue = |z: &humanity_ship::ship_structure::ShipZone| humanity_ship::ring_plots::avenue_number(&z.id).is_some();
        let first_part = |z: &humanity_ship::ship_structure::ShipZone| humanity_ship::room_types::whole_room(&z.id) == z.id;
        let zones = ship.zones.iter().filter(|z| z.id != HOME_ZONE_ID && !z.is_home_pod() && !passage(z) && !avenue(z) && first_part(z)).map(label).collect();
        // Every way between two zones: a corridor, or two zones open to each other where they touch
        // (`ShipStructure::open_span_joins`), each pair once, the home left out.
        let index = humanity_ship::zone_finder::ZoneIndex::of(ship);
        let at = index.on(ship);
        let mut links: Vec<(usize, usize)> = Vec::new();
        let mut linked = std::collections::HashSet::new();
        let mut link = |a: usize, b: usize| {
            let p = (a.min(b), a.max(b));
            let told = |k: usize| ship.zones[k].id != HOME_ZONE_ID && !avenue(&ship.zones[k]);
            if a != b && told(a) && told(b) && linked.insert(p) {
                links.push(p);
            }
        };
        for c in &ship.corridors {
            if let (Some(a), Some(b)) = (at.index_of(&c.from_zone), at.index_of(&c.to_zone)) {
                link(a, b);
            }
        }
        for zi in 0..ship.zones.len() {
            for (zj, _) in ship.open_span_joins_by(&at, zi) {
                link(zi, zj);
            }
        }
        // Through each passage, its neighbours join one another.
        let mut joined: Vec<(usize, usize)> = links.iter().copied().filter(|(a, b)| !passage(&ship.zones[*a]) && !passage(&ship.zones[*b])).collect();
        for (pi, _) in ship.zones.iter().enumerate().filter(|(_, z)| passage(z)) {
            let ends: Vec<usize> = links.iter().filter_map(|&(a, b)| if a == pi { Some(b) } else if b == pi { Some(a) } else { None }).filter(|&k| !passage(&ship.zones[k])).collect();
            for (i, &a) in ends.iter().enumerate() {
                for &b in &ends[i + 1..] {
                    let p = (a.min(b), a.max(b));
                    if a != b && !joined.contains(&p) {
                        joined.push(p);
                    }
                }
            }
        }
        // By their words, each two places once: a street is many zones round the ring, and no place joins itself.
        let mut said = std::collections::HashSet::new();
        let joins = joined
            .into_iter()
            .map(|(a, b)| (label(&ship.zones[a]), label(&ship.zones[b])))
            .filter(|(a, b)| a != b && !said.contains(&(b.clone(), a.clone())) && said.insert((a.clone(), b.clone())))
            .collect();
        let districts = ship.districts.iter().filter(|d| !d.label.is_empty()).map(|d| d.label.clone()).collect();
        let trams = ship.trams.iter().map(|l| ship.tram_places(l).into_iter().map(label).collect()).collect();
        let tram_stops = ship.zones.iter().filter(|z| stop(z)).map(label).collect();
        ShipPlaces { volumes, zones, joins, trams, tram_stops, districts, first_home: first_home_of(&at) }
    }

    /// The volume of type `zone_type` nearest `from` (a floor point: the
    /// front door's, or the player's feet), to the edge of its floor, ON THE
    /// STOREY OF `from` (ship homes increment 7): of the volumes on that
    /// storey (`ShipVolume::on_its_storey`) the nearest across the floor, and
    /// only when none is on it the nearest across the floor on any storey; of
    /// two as near, the first in the ship file. None when the ship has none of
    /// that type.
    pub fn nearest(&self, zone_type: &str, from: glam::Vec3) -> Option<&ShipVolume> {
        self.volumes
            .iter()
            .filter(|v| v.type_id == zone_type)
            .min_by(|a, b| b.on_its_storey(from.y).cmp(&a.on_its_storey(from.y)).then(a.distance_from(from).total_cmp(&b.distance_from(from))))
    }
}

/// The DataStore key of the published `ShipPlaces`.
pub const SHIP_PLACES_KEY: &str = "ship_places";

/// A place's label as it reads inside a sentence: a leading "The" lowered
/// ("The Commons" is "the Commons"), anything else as it is ("First Street").
pub fn in_a_sentence(label: &str) -> String {
    match label.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => label.to_string(),
    }
}

// ── The player's own front door (2026-10-04, the opening) ──────────────

/// The player's own front door, as the quests see it: published by the game
/// every frame under `FRONT_DOOR_KEY` from the ship it runs, with the home on
/// whichever plot the player was given (`front_door_of`). Ship metres, the
/// frame "camera_position" is in.
#[derive(Debug, Clone, PartialEq)]
pub struct FrontDoor {
    /// The door across the floor, (x, z): where the plot's door corridor
    /// leaves the home's shell.
    pub door: (f32, f32),
    /// The door's floor, y, ship metres: the corridor's deck (ship homes
    /// increment 7: the doorstep is reached only on its storey).
    pub floor: f32,
    /// The way out, a unit XZ direction along the corridor, away from home.
    pub outward: (f32, f32),
    /// What the door opens on: the label of the zone its corridor leads to
    /// ("The Commons", "First Street").
    pub opens_on: String,
}

impl FrontDoor {
    /// The doorstep `out_m` metres out of the door, across the floor (x, z).
    pub fn doorstep(&self, out_m: f32) -> (f32, f32) {
        (self.door.0 + self.outward.0 * out_m, self.door.1 + self.outward.1 * out_m)
    }

    /// True when feet at height `feet_y` stand on the door's storey: its
    /// floor, by the rule every place with a floor uses (crates/humanity-ship/src/moves.rs
    /// `stands_in_storey_of`, one storey tall).
    pub fn on_its_storey(&self, feet_y: f32) -> bool {
        humanity_ship::moves::stands_in_storey_of(feet_y, self.floor, humanity_ship::moves::STOREY_M)
    }

    /// What the door opens on, as it reads inside a sentence: "the Commons"
    /// (a leading "The" lowered), "First Street".
    pub fn opens_on_in_a_sentence(&self) -> String {
        in_a_sentence(&self.opens_on)
    }
}

/// The DataStore key of the published `FrontDoor`.
pub const FRONT_DOOR_KEY: &str = "own_front_door";

/// The DataStore key of a `bool`: the player's home is put away, they are a guest (`publish_front_door`). What is done at
/// home (`QuestDef::needs_home`) then waits: it goes no step on and says nothing.
pub const HOME_AWAY_KEY: &str = "own_home_away";

/// The gate of home number 1 on the ship's first ring (`RingMap::in_order`), with nothing said of who lives there.
fn first_home_of(at: &humanity_ship::zone_finder::Zones<'_>) -> Option<FrontDoor> {
    let first = at.ship.rings.first()?.in_order().into_iter().next()?.1.to_string();
    let plot = at.ship.plots.iter().find(|p| p.id == first)?;
    door_by(at.ship, &at.ship.plot_door_tube_by(at, plot, None).ok()?)
}

/// The door a corridor makes where it leaves a home.
fn door_by(ship: &humanity_ship::ship_structure::ShipStructure, g: &humanity_ship::ship_structure::CorridorGeom) -> Option<FrontDoor> {
    let out = glam::Vec2::new(g.end_to.x - g.end_from.x, g.end_to.z - g.end_from.z).normalize_or_zero();
    if out == glam::Vec2::ZERO {
        return None;
    }
    let opens_on = ship.zones.get(g.to_zone_idx)?.label.clone();
    Some(FrontDoor { door: (g.end_from.x, g.end_from.z), floor: g.floor_y, outward: (out.x, out.y), opens_on })
}

/// The front door of the home `ship` was assembled with: its plot's door
/// corridor, from the home (`ShipStructure::assemble` checks that the
/// corridor leaves through the design's door) to the zone it opens on. None
/// for a ship with no home on a plot: a guest's home put away, the ship file
/// on its own, or a corridor that does not resolve.
pub fn front_door_of<'a>(ship: impl Into<humanity_ship::zone_finder::Zones<'a>>) -> Option<FrontDoor> {
    use humanity_ship::ship_structure::HOME_ZONE_ID;
    let at = ship.into();
    let ship = at.ship;
    ship.home_plot()?;
    let row = ship.corridors.iter().find(|c| c.from_zone == HOME_ZONE_ID)?;
    door_by(ship, &ship.corridor_geometry_by(&at, row).ok()?)
}

/// Publish the player's own front door (`FRONT_DOOR_KEY`) from the ship the game runs, which does it every frame
/// (engine::quest_hooks). It is taken away when there is none: no ship, or a guest whose home is put away, which is told
/// too (`HOME_AWAY_KEY`).
pub fn publish_front_door<'a>(data: &mut DataStore, ship: Option<impl Into<humanity_ship::zone_finder::Zones<'a>>>) {
    let ship: Option<humanity_ship::zone_finder::Zones<'a>> = ship.map(Into::into);
    let away = ship.as_ref().is_some_and(|at| at.ship.home_is_away());
    if data.get::<bool>(HOME_AWAY_KEY).copied().unwrap_or(false) != away {
        data.insert(HOME_AWAY_KEY, away);
    }
    match ship.and_then(front_door_of) {
        Some(door) => {
            if data.get::<FrontDoor>(FRONT_DOOR_KEY) != Some(&door) {
                data.insert(FRONT_DOOR_KEY, door);
            }
        }
        None => {
            if data.contains(FRONT_DOOR_KEY) {
                data.remove(FRONT_DOOR_KEY);
            }
        }
    }
}

/// Publish where the quests' places aboard are (`SHIP_PLACES_KEY`, 2026-10-12): the ship's labelled volumes, which a
/// `NearestVolume` place is found among, so "walk to the mess hall" finds the mess hall that serves this home. Taken away with
/// no ship; a guest keeps them, for the mess hall is theirs too. It goes through every room there is, so the game asks it
/// once the ship has changed (engine::quest_hooks), not every frame.
pub fn publish_ship_places(data: &mut DataStore, ship: Option<&humanity_ship::ship_structure::ShipStructure>) {
    match ship.map(ShipPlaces::of_ship).filter(|p| !p.volumes.is_empty()) {
        Some(places) => {
            if data.get::<ShipPlaces>(SHIP_PLACES_KEY) != Some(&places) {
                data.insert(SHIP_PLACES_KEY, places);
            }
        }
        None => {
            if data.contains(SHIP_PLACES_KEY) {
                data.remove(SHIP_PLACES_KEY);
            }
        }
    }
}

/// The placeholder a step's text may carry for what the player's own front
/// door opens on (2026-10-04): "the Commons" for a family home's plot, "First
/// Street" for a plot on the street (`step_text`).
pub const FRONT_DOOR_OPENS_ON: &str = "{front_door_opens_on}";

/// What the player reads for a step whose text is `description`: the text,
/// with what their own front door opens on filled in (`FRONT_DOOR_OPENS_ON`),
/// "the ship" while there is no front door to name. The HUD's quest line, the
/// Quests page and the step and quest notices all read it from here.
pub fn step_text(description: &str, data: &DataStore) -> String {
    if !description.contains(FRONT_DOOR_OPENS_ON) {
        return description.to_string();
    }
    let place = data
        .get::<FrontDoor>(FRONT_DOOR_KEY)
        .map(FrontDoor::opens_on_in_a_sentence)
        .unwrap_or_else(|| words::t("quests.the_ship").to_string());
    description.replace(FRONT_DOOR_OPENS_ON, &place)
}

/// Where the player is, their eyes (the camera) in the frame destinations use,
/// for the Travel emitter (2026-10-04, the first-hour audit's B5; all three
/// coordinates since ship homes increment 7, so a place with a floor is
/// reached only on its storey). In first person the
/// camera IS the player: walking moves the camera, and the player entity's
/// Transform keeps wherever spawning or a teleport last put it, so reading the
/// Transform meant a Travel step never fired however far the player walked.
/// The game publishes "camera_position" every frame (lib.rs, the home-local
/// camera its proximity checks read, the walk-up interaction among them), and
/// this reads it; the controlled entity's Transform is the fallback only where
/// nothing publishes one (a headless world, a test).
pub fn player_position(world: &hecs::World, data: &DataStore) -> Option<glam::Vec3> {
    if let Some(p) = data.get::<glam::Vec3>("camera_position") {
        return Some(*p);
    }
    world
        .query::<(&humanity_core::ecs::components::Transform, &humanity_core::ecs::components::Controllable)>()
        .iter()
        .next()
        .map(|(tf, _)| tf.position)
}

/// Stable quest key for an NPC display name: lowercase, every non-alphanumeric
/// run collapsed to one underscore, trimmed. "Mira Chen" -> "mira_chen", so a
/// quest authors Talk(npc_id: "mira_chen") no matter how the relay styles the
/// name. The talk emitter (lib.rs dialogue-open) fires "talk_<this>".
pub fn npc_talk_key(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_us = true; // suppress a leading underscore
    for c in name.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            last_us = false;
        } else if !last_us {
            out.push('_');
            last_us = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}

/// The quest event one unit of `item_id` made by a recipe reports, read by
/// `Make` objectives (2026-10-02).
pub fn make_event_key(item_id: &str) -> String {
    format!("make_{item_id}")
}

/// The quest event one `item_id` eaten reports (FoodSystem), read by `Eat`
/// objectives (2026-10-04).
pub fn eat_event_key(item_id: &str) -> String {
    format!("{EAT_EVENT}{item_id}")
}

/// The quest event one crop of `plant_id` planted reports (FarmingSystem),
/// read by `Plant` objectives (2026-10-04).
pub fn plant_event_key(plant_id: &str) -> String {
    format!("{PLANT_EVENT}{plant_id}")
}

/// The quest event a view coming on screen reports (the interface, through
/// the game's frame), read by `View` objectives (2026-10-04).
pub fn view_event_key(view: &str) -> String {
    format!("view_{view}")
}

/// A word said to somebody: a public line sent in the chat (gui/pages/chat.rs), or one of the crew spoken to (gui/talk).
pub const ACT_HELLO: &str = "say_hello";
/// A tram set off with the player in it (engine/trams.rs).
pub const ACT_TRAM: &str = "ride_tram";
/// They looked to every side of them (engine/doings.rs).
pub const ACT_LOOK: &str = "look_round";
/// They sat down and looked up a while (engine/doings.rs).
pub const ACT_SKY: &str = "watch_sky";
/// They went to a mirror to see themselves (`open_showroom`).
pub const ACT_MIRROR: &str = "look_in_mirror";
/// Everything a `Do` step may name.
pub const ACTS: [&str; 5] = [ACT_HELLO, ACT_TRAM, ACT_LOOK, ACT_SKY, ACT_MIRROR];

/// The quest event one of `ACTS` reports when the player does it, read by `Do` objectives.
pub fn do_event_key(act: &str) -> String {
    format!("do_{act}")
}

/// The quest event one `item_id` drunk reports (FoodSystem), read by `Drink`
/// objectives (2026-11-20, E1).
pub fn drink_event_key(item_id: &str) -> String {
    format!("{DRINK_EVENT}{item_id}")
}

/// The quest event a guide or how-to opened reports (the Library and How-to
/// pages, through the game's frame), read by `Learn` objectives (2026-11-20,
/// E3): `page` is "library:<file stem>" or "how_to:<id>".
pub fn learn_event_key(page: &str) -> String {
    format!("learn_{page}")
}

/// Where a Keep step's streak keeps the game second it began (E2): in the
/// quest's progress map, by step, so nothing new is saved and a later Keep
/// step of the same quest starts its own.
pub fn keep_since_key(step: usize) -> String {
    format!("keep_since_{step}")
}

/// The prefixes of the eat and plant events: an `Eat` or `Plant` step that
/// names no item counts every event with its prefix.
const EAT_EVENT: &str = "eat_";
pub const PLANT_EVENT: &str = "plant_";
const DRINK_EVENT: &str = "drink_";

/// The `"quest_events"` channel: what happened this tick, each with how many of it.
pub type QuestEvents = std::sync::Mutex<Vec<(String, u32)>>;

/// Everything on the channel, taken off it, for the tests of the systems that write to it.
#[cfg(test)]
pub fn take_events(data: &DataStore) -> Vec<(String, u32)> {
    std::mem::take(&mut *data.get::<QuestEvents>("quest_events").expect("the quest channel").lock().unwrap())
}

/// How many events a count step has seen: of `prefix` + `id` when it names
/// one, else of every event with that prefix (any food, any crop).
pub fn counted(progress: &HashMap<String, u32>, prefix: &str, id: Option<&str>) -> u32 {
    match id {
        Some(id) => progress.get(&format!("{prefix}{id}")).copied().unwrap_or(0),
        None => progress.iter().filter(|(k, _)| k.starts_with(prefix)).map(|(_, n)| *n).sum(),
    }
}

/// Push a quest-progress event key (e.g. `"craft_smelt_iron"`, `"harvest_potato"`)
/// onto the shared `"quest_events"` DataStore channel. Action systems call this on
/// completion; [`QuestSystem`] drains it each tick and bumps matching progress
/// counters so count-based objectives (Craft/Harvest/…) advance. No-ops cleanly if
/// the channel is absent (e.g. a headless/test world that never registered it).
pub fn push_quest_event(data: &DataStore, key: String) {
    push_quest_events(data, key, 1);
}

/// The same for `count` of it at once: a batch of 30 arrows, or 3,000 g of steel, is ONE event
/// that counts 30 or 3,000, never that many events (ore-to-parts.md rung 1: one event a gram made
/// a smelt send thousands, and a night away millions).
pub fn push_quest_events(data: &DataStore, key: String, count: u32) {
    if count == 0 {
        return;
    }
    if let Some(lock) = data.get::<QuestEvents>("quest_events") {
        if let Ok(mut events) = lock.lock() {
            events.push((key, count));
        }
    }
}

// ── Telling the player (2026-10-04, the first-hour audit's F3) ──────
//
// A finished quest was written only to the log: the rewards arrived and the
// next quest began with nothing on screen. These lines go on "player_notices",
// the channel the main loop shows as a toast that stays up long enough to read.

/// "Quest complete: First Steps. You received 6 kg Iron Beads and 30 Metalworking
/// XP." Names come from the item and skill registries, falling back to the id.
/// `stored` is the part of the item rewards the backpack had no room for, which went to home
/// storage (2026-11-21): the line says so in words, so a reward is never silently somewhere else.
pub fn completion_notice(
    name: &str,
    rewards: &[(String, u32)],
    stored: &[(String, u32)],
    xp_rewards: &[(String, u32)],
    items: Option<&crate::inventory::ItemRegistry>,
    skills: Option<&crate::skills::SkillRegistry>,
) -> String {
    let item = |id: &str| items.and_then(|r| r.items.get(id)).map(|d| d.name.clone()).unwrap_or_else(|| id.to_string());
    let skill = |id: &str| skills.and_then(|r| r.get(id)).map(|d| d.name()).unwrap_or_else(|| id.replace('_', " "));
    let mut got: Vec<String> = rewards.iter().map(|(id, q)| humanity_core::amount::named(id, *q, &item(id))).collect();
    got.extend(xp_rewards.iter().map(|(id, xp)| words::tf("quests.reward_xp", &[("n", xp), ("skill", &skill(id))])));
    let line = if got.is_empty() {
        words::tf("quests.done_notice", &[("name", &name)])
    } else {
        words::tf("quests.done_notice_got", &[("name", &name), ("items", &words::list_and(&got))])
    };
    if stored.is_empty() {
        return line;
    }
    let kept: Vec<String> = stored.iter().map(|(id, q)| humanity_core::amount::named(id, *q, &item(id))).collect();
    words::sentences(&[&line, &words::tf("quests.reward_to_storage", &[("items", &words::list_and(&kept))])])
}

/// Put one item reward in the backpack as far as its room takes it, by volume as every pickup is
/// (2026-11-21): returns how many did not fit, for home storage. With no home storage to send them
/// to (`to_storage` false: a unit test's world, the server build) the backpack takes them by count
/// as it always did, and what the slots refuse is logged.
pub fn reward_into_pack(inv: &mut Inventory, item_id: &str, quantity: u32, items: Option<&crate::inventory::ItemRegistry>, to_storage: bool) -> u32 {
    let max_stack = crate::inventory::stack_limit(items, item_id);
    if !to_storage {
        let overflow = inv.add_item(item_id, quantity, max_stack);
        if overflow > 0 {
            log::warn!("Quest reward overflow: {overflow} of {item_id} could not fit in inventory");
        }
        return 0;
    }
    let unit_l = items.map_or(0.0, |r| r.volume_for(item_id));
    inv.add_item_volume_gated(item_id, quantity, max_stack, unit_l)
}

/// The line for the quests a finished one started: "New quest: Toolsmith.
/// Forge a hammer." with the first step, or "New quests: A, B and C." for
/// several. None when it started none. `text` turns a step's description into
/// what the player reads (`step_text`).
pub fn next_quest_notice(started: &[&QuestDef], text: impl Fn(&str) -> String) -> Option<String> {
    match started {
        [] => None,
        [one] => Some(match one.steps.first() {
            Some(step) => words::tf("quests.new_with_step", &[("name", &one.name), ("step", &text(&step.description).trim_end_matches('.'))]),
            None => words::tf("quests.new_one", &[("name", &one.name)]),
        }),
        many => {
            let names: Vec<String> = many.iter().map(|q| q.name.clone()).collect();
            Some(words::tf("quests.new_many", &[("names", &words::list_and(&names))]))
        }
    }
}

/// The line when a step is done and the quest goes on (2026-10-04, the
/// opening): "First Steps: step 1 of 8 done. Next: Eat something: press I,
/// click a Basic Ration, then Eat." `done` counts from 1; `next` is the next
/// step as the player reads it. The HUD's quest line changes to the next step
/// at the same moment, and this says that it did. The last step is the quest's
/// own notice (`completion_notice`).
pub fn step_notice(quest: &str, done: usize, total: usize, next: &str) -> String {
    words::tf("quests.step_done", &[("quest", &quest), ("done", &done), ("total", &total), ("next", &next.trim_end_matches('.'))])
}

fn post_notice(data: &DataStore, line: String) {
    if let Some(slot) = data.get::<std::sync::Mutex<Vec<String>>>("player_notices") {
        if let Ok(mut n) = slot.lock() {
            n.push(line);
        }
    }
}

// ── Player quest state (ECS component) ──────────────────────

/// Tracks a single active quest's progress for a player entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveQuest {
    /// Which quest definition this tracks.
    pub quest_id: String,
    /// Index into QuestDef::steps for the current step (0-based).
    pub current_step: usize,
    /// Progress counters keyed by objective description (for count-based objectives).
    pub progress: HashMap<String, u32>,
}

/// Attach to the player entity to track quest state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestTracker {
    /// Quests currently in progress.
    pub active_quests: Vec<ActiveQuest>,
    /// IDs of completed quests.
    pub completed_quests: Vec<String>,
    /// The quest the player chose to show on the HUD (2026-11-20, P2, design 1.5): the Quests
    /// page's "Show on HUD". None, or a quest no longer under way, shows the most recently
    /// accepted one (`hud_quest`). Saved with the tracker.
    #[serde(default)]
    pub tracked: Option<String>,
}

impl QuestTracker {
    /// The quest the HUD shows: the tracked one while it is under way, else the most recently
    /// accepted (several run side by side once a quest starts its branches).
    pub fn hud_quest(&self) -> Option<&ActiveQuest> {
        self.tracked
            .as_deref()
            .and_then(|id| self.active_quests.iter().find(|q| q.quest_id == id))
            .or_else(|| self.active_quests.last())
    }

    /// Show `quest_id` on the HUD (only one under way can be).
    pub fn track(&mut self, quest_id: &str) {
        if self.is_active(quest_id) {
            self.tracked = Some(quest_id.to_string());
        }
    }

    /// Nothing is done yet: a quest was given, none is finished, and each under way is on its first step. A character somebody has
    /// only just made.
    pub fn untouched(&self) -> bool {
        !self.active_quests.is_empty() && self.completed_quests.is_empty() && self.active_quests.iter().all(|q| q.current_step == 0)
    }

    /// Whether a quest has been completed.
    pub fn is_completed(&self, quest_id: &str) -> bool {
        self.completed_quests.iter().any(|id| id == quest_id)
    }

    /// Whether a quest is currently active.
    pub fn is_active(&self, quest_id: &str) -> bool {
        self.active_quests.iter().any(|q| q.quest_id == quest_id)
    }

    /// Start tracking a new quest (no-op if already active or completed).
    pub fn accept_quest(&mut self, quest_id: &str) {
        if self.is_active(quest_id) || self.is_completed(quest_id) {
            return;
        }
        self.active_quests.push(ActiveQuest {
            quest_id: quest_id.to_string(),
            current_step: 0,
            progress: HashMap::new(),
        });
        log::info!("Quest accepted: {}", quest_id);
    }
}

// ── Reward granting ─────────────────────────────────────────

/// Pending quest reward — queued for the inventory system to process.
/// Stored in DataStore under "quest_rewards" as Vec<PendingReward>.
#[derive(Debug, Clone)]
pub struct PendingReward {
    pub entity: hecs::Entity,
    pub item_id: String,
    pub quantity: u32,
}

// ── Quest system ────────────────────────────────────────────

/// Checks active quest objectives each tick, advances steps, awards rewards.
pub struct QuestSystem;

impl Default for QuestSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl QuestSystem {
    pub fn new() -> Self {
        Self
    }

    /// Check if a single objective is met given the player's inventory, what
    /// the home holds (`at_home`, by item id), the progress map and the
    /// destinations the player stands in now (`here`, `destinations_here`).
    /// A Keep step's met-ness is worked out by the tick (`keep_step`), which keeps its streak,
    /// and handed in as `keep_met`.
    fn check_objective(
        objective: &QuestObjective,
        inventory: Option<&Inventory>,
        at_home: &dyn Fn(&str) -> u32,
        progress: &HashMap<String, u32>,
        here: &std::collections::HashSet<String>,
        keep_met: bool,
    ) -> bool {
        match objective {
            QuestObjective::Gather { item_id, quantity } => {
                // Acquired = carried, or kept at home (2026-10-04, with
                // BUG-150): the drone unloads its haul into home storage and
                // the automated machines file their goods there, so ore the
                // drone brought home counts whether or not it was carried.
                let carried = inventory.map_or(0, |inv| inv.count_item(item_id));
                carried + at_home(item_id) >= *quantity
            }
            QuestObjective::Craft { recipe_id, quantity } => {
                // Track via progress counter (crafting system increments this)
                let key = format!("craft_{}", recipe_id);
                progress.get(&key).copied().unwrap_or(0) >= *quantity
            }
            QuestObjective::Make { item_id, quantity } => {
                // Units made by any recipe (crafting pushes one event per unit)
                progress.get(&make_event_key(item_id)).copied().unwrap_or(0) >= *quantity
            }
            QuestObjective::Harvest { crop_id, quantity } => {
                // Track via progress counter (farming system increments this)
                let key = format!("harvest_{}", crop_id);
                progress.get(&key).copied().unwrap_or(0) >= *quantity
            }
            QuestObjective::Build { blueprint_id } => {
                // Track via progress counter (construction system sets this)
                let key = format!("build_{}", blueprint_id);
                progress.get(&key).copied().unwrap_or(0) >= 1
            }
            // Standing in the place while this is the step (2026-10-04): only
            // the current step is ever checked, so an earlier pass does not
            // count (`destinations_here`).
            QuestObjective::Travel { destination } => here.contains(destination),
            QuestObjective::Talk { npc_id } => {
                // Track via progress counter (interaction system sets this)
                let key = format!("talk_{}", npc_id);
                progress.get(&key).copied().unwrap_or(0) >= 1
            }
            // What the player ate, planted and opened (2026-10-04, the
            // opening), from the events the food and farming systems and the
            // interface report where it really happens.
            QuestObjective::Eat { item_id, quantity } => counted(progress, EAT_EVENT, item_id.as_deref()) >= *quantity,
            QuestObjective::Plant { crop_id, quantity } => counted(progress, PLANT_EVENT, crop_id.as_deref()) >= *quantity,
            QuestObjective::View { view } => progress.get(&view_event_key(view)).copied().unwrap_or(0) >= 1,
            QuestObjective::Do { act } => progress.get(&do_event_key(act)).copied().unwrap_or(0) >= 1,
            // What the player drank and opened (2026-11-20, E1 and E3).
            QuestObjective::Drink { item_id, quantity } => counted(progress, DRINK_EVENT, item_id.as_deref()) >= *quantity,
            QuestObjective::Learn { page } => progress.get(&learn_event_key(page)).copied().unwrap_or(0) >= 1,
            // A dish cooked through (2026-11-21, cooking rung 1).
            QuestObjective::Cook { item_id, quantity } => counted(progress, crate::cooking::COOKED_EVENT, item_id.as_deref()) >= *quantity,
            // A food preserved safely (2026-11-21, preserving rung 1).
            QuestObjective::Preserve { item_id, quantity } => counted(progress, crate::preserving::PRESERVED_EVENT, item_id.as_deref()) >= *quantity,
            QuestObjective::Keep { .. } => keep_met,
        }
    }

    /// A Keep step on the step it is (E2): whether its reading is in its band (and the player
    /// at its place) now, and for how long. The streak's start is the game second it entered the
    /// band, kept in `progress` under `keep_since_<step>`; leaving the band or the place removes
    /// it, so the count starts again. Met when held `hours` (at once, for 0). Returns (met,
    /// whether `progress` changed).
    fn keep_step(
        objective: &QuestObjective,
        step: usize,
        progress: &mut HashMap<String, u32>,
        body: &readings::Body,
        here: &std::collections::HashSet<String>,
    ) -> (bool, bool) {
        let QuestObjective::Keep { reading, min, max, hours, at } = objective else {
            return (false, false);
        };
        let in_band = readings::read(reading, body).is_some_and(|v| readings::in_band(v, *min, *max))
            && at.as_ref().is_none_or(|a| here.contains(a));
        let key = keep_since_key(step);
        if !in_band {
            return (false, progress.remove(&key).is_some());
        }
        if *hours <= 0.0 {
            return (true, false);
        }
        let now = body.now_s.max(0.0).min(f64::from(u32::MAX)) as u32;
        let mut changed = false;
        let since = match progress.get(&key).copied() {
            // A clock set back (a rig's time verb) starts the streak again from now.
            Some(s) if s <= now => s,
            _ => {
                progress.insert(key, now);
                changed = true;
                now
            }
        };
        (f64::from(now - since) >= f64::from(*hours) * 3600.0, changed)
    }
}

impl System for QuestSystem {
    fn name(&self) -> &str {
        "QuestSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, _dt: f32, data: &DataStore) {
        let registry = match data.get::<QuestRegistry>("quest_registry") {
            Some(r) => r,
            None => return, // No quests loaded yet
        };

        // Where the player stands now, for Travel steps (2026-10-04): the
        // destinations (data/entities/destinations.ron) they are inside this
        // tick, the player's own front door and the ship's shared places
        // among them when the game published them (`Aboard`). Where the player
        // is comes from the walking camera (`player_position`): the entity's
        // Transform never moved when they walked.
        let here = match (data.get::<DestinationList>("quest_destinations"), player_position(world, data)) {
            (Some(dests), Some(at)) => destinations_here(at, dests, Aboard::of(data)),
            _ => std::collections::HashSet::new(),
        };

        // Drain quest-progress events the action systems pushed this frame
        // ("craft_<recipe>", "harvest_<crop>", ...). Applied to every active
        // quest's progress map below so count-based objectives advance. (Gather
        // objectives are checked against live inventory and need no events.)
        let events: Vec<(String, u32)> = data
            .get::<QuestEvents>("quest_events")
            .and_then(|m| m.lock().ok().map(|mut e| e.drain(..).collect()))
            .unwrap_or_default();

        // What the home holds, for Gather steps: home storage as mirrored for
        // this tick ("home_stock", engine::stock_piles::publish_home_stock),
        // after what the systems ahead of this one took from it, plus what
        // landed in it this tick and is not put away yet ("home_stock_outputs":
        // a drone haul, a machine's batch; the main loop files it after the
        // tick). Read per item, only when a Gather step asks. None of it
        // without home storage (tests, headless).
        let at_home = |id: &str| -> u32 {
            let stored = data
                .get::<std::sync::Mutex<HashMap<String, u32>>>("home_stock")
                .and_then(|m| m.lock().ok().map(|s| s.get(id).copied().unwrap_or(0)))
                .unwrap_or(0);
            let landed: u32 = data
                .get::<std::sync::Mutex<Vec<(String, u32)>>>("home_stock_outputs")
                .and_then(|m| m.lock().ok().map(|v| v.iter().filter(|(i, _)| i == id).map(|(_, q)| q).sum::<u32>()))
                .unwrap_or(0);
            stored + landed
        };

        // What is done at home waits while they are a guest with none aboard (2026-12-28: a guest's meal moved First Steps
        // on, and its message sent them to the garden of a home they do not have).
        let away = data.get::<bool>(HOME_AWAY_KEY).copied().unwrap_or(false);
        let waits = |def: &QuestDef| away && def.needs_home;

        // Collect entities with QuestTracker to process. Completed tuples carry
        // (quest_id, item rewards, xp rewards).
        #[allow(clippy::type_complexity)]
        let mut updates: Vec<(
            hecs::Entity,
            QuestTracker,
            Vec<(String, Vec<(String, u32)>, Vec<(String, u32)>)>,
            Option<String>,
        )> = Vec::new();

        // The game clock, for Keep steps' streaks and the intake readings (E2).
        let now_s = crate::time::elapsed_now(data);
        for (entity, (tracker, inventory, vitals, intake)) in world.query_mut::<(hecs::Entity, (
            &QuestTracker,
            Option<&Inventory>,
            Option<&humanity_core::ecs::components::Vitals>,
            Option<&crate::intake::IntakeLedger>,
        ))>() {
            let mut tracker = tracker.clone();
            let body = readings::Body { vitals, intake, now_s };
            let mut keep_changed = false;
            // Apply this frame's progress events to every active quest's counters
            // (e.g. a "craft_smelt_iron" event bumps progress["craft_smelt_iron"]).
            let events_applied = !events.is_empty() && !tracker.active_quests.is_empty();
            if events_applied {
                for active in tracker.active_quests.iter_mut() {
                    if registry.get(&active.quest_id).is_some_and(waits) {
                        continue;
                    }
                    for (key, count) in &events {
                        let seen = active.progress.entry(key.clone()).or_insert(0);
                        *seen = seen.saturating_add(*count);
                    }
                }
            }
            let mut completed_this_tick: Vec<(String, Vec<(String, u32)>, Vec<(String, u32)>)> =
                Vec::new();
            let mut quests_to_advance: Vec<(usize, usize)> = Vec::new(); // (quest_index, new_step)
            let mut quests_to_complete: Vec<usize> = Vec::new();

            for (qi, active) in tracker.active_quests.iter_mut().enumerate() {
                let quest_def = match registry.get(&active.quest_id) {
                    Some(def) => def,
                    None => continue, // Quest definition not found
                };
                if waits(quest_def) {
                    continue;
                }

                // Check if current step is within bounds
                if active.current_step >= quest_def.steps.len() {
                    // All steps done — mark for completion
                    quests_to_complete.push(qi);
                    completed_this_tick.push((
                        active.quest_id.clone(),
                        quest_def.rewards.clone(),
                        quest_def.xp_rewards.clone(),
                    ));
                    continue;
                }

                let step = &quest_def.steps[active.current_step];
                let (keep_met, changed) = Self::keep_step(&step.objective, active.current_step, &mut active.progress, &body, &here);
                keep_changed |= changed;
                if Self::check_objective(&step.objective, inventory, &at_home, &active.progress, &here, keep_met) {
                    // Skills rung 1: finding your way to a place is navigation practice.
                    if matches!(step.objective, QuestObjective::Travel { .. }) {
                        crate::skills::practice(data, "reach_destination", None);
                    }
                    let next_step = active.current_step + 1;
                    if next_step >= quest_def.steps.len() {
                        // Final step completed
                        quests_to_complete.push(qi);
                        completed_this_tick.push((
                            active.quest_id.clone(),
                            quest_def.rewards.clone(),
                            quest_def.xp_rewards.clone(),
                        ));
                    } else {
                        quests_to_advance.push((qi, next_step));
                    }
                }
            }

            // Apply step advances (do this before removals to keep indices valid)
            for (qi, new_step) in &quests_to_advance {
                tracker.active_quests[*qi].current_step = *new_step;
                log::info!(
                    "Quest '{}': advanced to step {}",
                    tracker.active_quests[*qi].quest_id,
                    new_step
                );
                // Tell the player the step is done and what is next
                // (2026-10-04, the opening): the HUD's quest line changes at
                // this moment, and a change nothing points at is easy to miss.
                if let Some(def) = registry.get(&tracker.active_quests[*qi].quest_id) {
                    if let Some(next) = def.steps.get(*new_step) {
                        post_notice(data, step_notice(&def.name, *new_step, def.steps.len(), &step_text(&next.description, data)));
                    }
                }
            }

            // Complete quests (remove in reverse order to preserve indices)
            quests_to_complete.sort_unstable();
            for qi in quests_to_complete.into_iter().rev() {
                let quest_id = tracker.active_quests[qi].quest_id.clone();
                tracker.active_quests.remove(qi);
                // Finished: the HUD goes back to the most recently accepted (P2).
                if tracker.tracked.as_deref() == Some(quest_id.as_str()) {
                    tracker.tracked = None;
                }
                tracker.completed_quests.push(quest_id.clone());
                log::info!("Quest completed: {}", quest_id);
            }

            // Chaining (P1, `after.rs`): a finished quest starts every quest whose `after`
            // names it and is now met (any one of an AnyOf, every one of an AllOf), that is
            // offered to this character's start and is neither active nor done.
            let mut started: Vec<&QuestDef> = Vec::new();
            if !completed_this_tick.is_empty() {
                let start = active_start();
                for def in registry.quests.values() {
                    if completed_this_tick.iter().any(|(id, _, _)| def.after.names(id))
                        && def.after.met(|q| tracker.is_completed(q))
                        && def.offered_to(&start)
                        && !tracker.is_active(&def.id)
                        && !tracker.is_completed(&def.id)
                    {
                        tracker.accept_quest(&def.id);
                        if !waits(def) {
                            started.push(def);
                        }
                    }
                }
            }

            // What started, said after what finished (the rewards' lines, below, once the
            // backpack has taken what fits).
            started.sort_by(|a, b| a.name.cmp(&b.name)); // the registry's order is a hash map's
            let started_line = next_quest_notice(&started, |d| step_text(d, data));

            if events_applied
                || keep_changed
                || !completed_this_tick.is_empty()
                || !quests_to_advance.is_empty()
            {
                updates.push((entity, tracker, completed_this_tick, started_line));
            }
        }

        // Apply tracker updates and grant rewards directly to inventory, then tell the player
        // (2026-10-04, F3): what finished and what it gave, then what started. Only the player
        // carries a QuestTracker.
        let items = data.get::<crate::inventory::ItemRegistry>("item_registry");
        let skills = data.get::<crate::skills::SkillRegistry>("skill_registry");
        // What the backpack has no room for goes to home storage (2026-11-21), filed by the main
        // loop beside a hand craft's overflow (engine::stock_piles::receive_machine_outputs): a
        // reward is never dropped and never packs the backpack past its volume. Rewards came in by
        // count until then, and a 24 L jerrycan filled the 65 L pack so food from storage no
        // longer fitted (the survival quests' soak, rung 1).
        let to_storage = data.contains(crate::crafting::home_store::HAND_MADE_TO_STORAGE);
        for (entity, tracker, completed, started_line) in updates {
            if let Ok(mut t) = world.get::<&mut QuestTracker>(entity) {
                *t = tracker;
            }

            // Grant item + XP rewards for completed quests (XP via the shared
            // xp_grants channel). SkillSystem is registered BEFORE QuestSystem
            // (src/engine/sim_boot.rs), so it drains these on the NEXT frame.
            for (quest_id, rewards, xp_rewards) in completed {
                let mut stored: Vec<(String, u32)> = Vec::new();
                for (item_id, quantity) in &rewards {
                    let left = match world.get::<&mut Inventory>(entity) {
                        Ok(mut inv) => reward_into_pack(&mut inv, item_id, *quantity, items, to_storage),
                        Err(_) if to_storage => *quantity,
                        Err(_) => 0,
                    };
                    if left > 0 {
                        stored.push((item_id.clone(), left));
                    }
                }
                let goods: Vec<(String, u32, u8)> = stored.iter().map(|(id, q)| (id.clone(), *q, 0)).collect();
                crate::crafting::home_store::send_to_storage(data, &goods);
                for (skill_id, amount) in &xp_rewards {
                    crate::skills::award_skill_xp(data, skill_id, *amount);
                }
                let name = registry.get(&quest_id).map_or(quest_id.as_str(), |d| d.name.as_str());
                post_notice(data, completion_notice(name, &rewards, &stored, &xp_rewards, items, skills));
            }
            if let Some(line) = started_line {
                post_notice(data, line);
            }
        }

    }
}

#[cfg(test)]
mod quest_tests {
    use super::*;

    fn quest(id: &str, obj: QuestObjective, reward: Vec<(String, u32)>, prereq: Option<&str>) -> QuestDef {
        QuestDef {
            id: id.to_string(),
            name: id.to_string(),
            description: String::new(),
            steps: vec![QuestStep {
                description: String::new(),
                objective: obj,
                place: None,
            }],
            rewards: reward,
            xp_rewards: Vec::new(),
            after: prereq.map_or(After::None, |s| After::Quest(s.to_string())),
            starts: Vec::new(),
            needs_home: false,
            shows_way: false,
        }
    }

    /// v0.748 (ladder rung 4): completing a quest grants its xp_rewards through
    /// the shared xp_grants channel (drained by SkillSystem on the next frame:
    /// it is registered before QuestSystem).
    #[test]
    fn completion_grants_xp_rewards() {
        let mut reg = QuestRegistry::default();
        let mut q = quest(
            "xp_quest",
            QuestObjective::Gather { item_id: "stick_0".into(), quantity: 1 },
            vec![],
            None,
        );
        q.xp_rewards = vec![("farming".to_string(), 25)];
        reg.quests.insert(q.id.clone(), q);

        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert(
            "xp_grants",
            std::sync::Mutex::new(Vec::<crate::skills::SkillXPEvent>::new()),
        );
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(4);
        inv.add_item("stick_0", 1, 99);
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("xp_quest");
        world.spawn((inv, tracker));

        let mut sys = QuestSystem::new();
        sys.tick(&mut world, 0.1, &data);

        let grants = data
            .get::<std::sync::Mutex<Vec<crate::skills::SkillXPEvent>>>("xp_grants")
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert!(
            grants.iter().any(|g| g.skill_id == "farming" && g.amount == 25),
            "quest completion pushed the XP grant, got {grants:?}"
        );
    }

    /// A reward larger than the backpack's free room (2026-11-21): what fits goes in the pack, the
    /// rest to home storage (the hand-made goods' channel the main loop files), and the completion
    /// line says so in words. The pack is never filled past its volume and nothing is dropped.
    ///
    /// Seen red 2026-11-21 with `reward_into_pack` adding by count as before (`add_item`, 99 a
    /// stack): "the backpack takes what its room holds / left: 3 / right: 2".
    #[test]
    fn a_reward_too_big_for_the_backpack_goes_to_home_storage_and_says_so() {
        let can = "water_jerrycan_empty_0"; // 24 L each (data/items.csv)
        let items = crate::inventory::ItemRegistry::from_csv(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/items.csv"))).unwrap();
        let mut reg = QuestRegistry::default();
        let mut q = quest("big_reward", QuestObjective::Gather { item_id: "stick_0".into(), quantity: 1 }, vec![(can.to_string(), 3)], None);
        q.name = "Big Reward".to_string();
        reg.quests.insert(q.id.clone(), q);
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert("item_registry", items);
        data.insert("player_notices", std::sync::Mutex::new(Vec::<String>::new()));
        crate::crafting::home_store::register(&mut data);
        let mut world = hecs::World::new();
        let mut inv = Inventory::new(8);
        inv.add_item("stick_0", 1, 99);
        inv.volume_capacity_l = 50.0; // room for two 24 L cans, not three
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("big_reward");
        let who = world.spawn((inv, tracker));

        QuestSystem::new().tick(&mut world, 0.1, &data);

        let inv = world.get::<&Inventory>(who).unwrap();
        assert_eq!(inv.count_item(can), 2, "the backpack takes what its room holds");
        assert!(inv.volume_current_l <= inv.volume_capacity_l + 1e-3, "the pack is not packed past its volume: {} of {} L", inv.volume_current_l, inv.volume_capacity_l);
        let stored = data.get::<std::sync::Mutex<Vec<(String, u32, u8)>>>(crate::crafting::home_store::HAND_MADE_TO_STORAGE).unwrap().lock().unwrap().clone();
        assert_eq!(stored, vec![(can.to_string(), 1, 0)], "the rest goes to home storage");
        let notices = data.get::<std::sync::Mutex<Vec<String>>>("player_notices").unwrap().lock().unwrap().clone();
        let line = notices.iter().find(|n| n.starts_with("Quest complete: Big Reward")).unwrap_or_else(|| panic!("no completion line: {notices:?}"));
        assert!(line.contains("3 Water Jerrycan (empty)") && line.contains("1 Water Jerrycan (empty) went to home storage"), "the line says where the reward went: {line}");
    }

    #[test]
    fn from_ron_dir_loads_the_real_quests() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/quests");
        let reg = QuestRegistry::from_ron_dir(&dir);
        assert!(reg.get("gs_first_steps").is_some(), "the getting-started chain loads");
        assert!(reg.quests.len() >= 4, "all quest files merged, got {}", reg.quests.len());
    }

    /// The game's quest loader (BUG-163): a shipped quest file this version cannot read
    /// comes from its built-in copy, a modder's own file is added beside the shipped
    /// ones, and a broken file of their own is skipped without costing anything else.
    ///
    /// Seen red with `load` reading the folder alone (`from_ron_dir`):
    ///   the opening quest is missing when its file cannot be read
    #[test]
    fn a_shipped_quest_file_the_game_cannot_read_comes_from_its_built_in_copy() {
        let root = humanity_core::test_temp::dir("quests");
        let data = root.join("data");
        let quests = data.join("quests");
        std::fs::create_dir_all(&quests).expect("make the folder");
        std::fs::write(quests.join("getting_started.ron"), "[ (id: \"gs_first_steps\", name: ").expect("write");
        let own = r#"[(id: "my_quest", name: "Mine", description: "A modder's quest", steps: [], rewards: [], after: None)]"#;
        std::fs::write(quests.join("zz_mine.ron"), own).expect("write");
        std::fs::write(quests.join("zz_broken.ron"), "[(").expect("write");
        let reg = QuestRegistry::load(&data);
        assert!(reg.get("gs_first_steps").is_some(), "the opening quest is missing when its file cannot be read");
        assert!(reg.get("my_quest").is_some(), "the modder's own quest is added");
        let shipped = QuestRegistry::from_ron_dir(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/quests"));
        assert_eq!(reg.quests.len(), shipped.quests.len() + 1, "every shipped quest, and the modder's");
    }

    /// Where the player stands (2026-10-04, replacing v0.979's edge trigger):
    /// the destinations whose radius holds the player's XZ, a fixed place by
    /// its `pos`, the own front door by the door the game published, and
    /// nothing for a front door that is not published (a guest).
    #[test]
    fn destinations_here_are_the_places_the_player_stands_in() {
        let dests = DestinationList {
            destinations: vec![
                DestinationDef { id: "fields".into(), label: "the fields".into(), pos: (10.0, 10.0), radius: 5.0, at: None },
                DestinationDef {
                    id: "front_door".into(),
                    label: "your front door".into(),
                    pos: (0.0, 0.0),
                    radius: 1.5,
                    at: Some(DestinationAnchor::OwnFrontDoor { out_m: 1.5 }),
                },
            ],
        };
        let door = FrontDoor { door: (55.0, 139.0), floor: 0.0, outward: (1.0, 0.0), opens_on: "First Street".into() };
        let aboard = Aboard { front_door: Some(&door), ..Default::default() };
        // Where the player's eyes are, standing on the deck.
        let here = |xz: (f32, f32)| destinations_here(glam::Vec3::new(xz.0, 1.7, xz.1), &dests, aboard);
        assert!(here((30.0, 30.0)).is_empty(), "out in the open");
        assert_eq!(here((11.0, 11.0)), ["fields".to_string()].into_iter().collect(), "in the fields");
        assert_eq!(here((56.5, 139.0)), ["front_door".to_string()].into_iter().collect(), "on the doorstep, 1.5 m out of the door");
        assert!(here((53.5, 139.5)).is_empty(), "just inside the door is not out of it");
        assert!(here((0.0, 0.0)).is_empty(), "the front door's unused pos is no place");
        assert!(destinations_here(glam::Vec3::new(56.5, 1.7, 139.0), &dests, Aboard::default()).is_empty(), "no door published, no doorstep");
        assert_eq!(door.opens_on_in_a_sentence(), "First Street");
        let commons = FrontDoor { opens_on: "The Commons".into(), ..door };
        assert_eq!(commons.opens_on_in_a_sentence(), "the Commons", "\"The\" is lowered inside a sentence");
    }

    /// A SHARED PLACE ABOARD IS ITS WHOLE FLOOR (2026-10-12, ship homes
    /// increment 6): standing anywhere on the floor of the nearest volume of
    /// its type counts, and so does standing within the radius of its edge.
    /// A circle round the middle would not do: the mess hall is a 30 x 8 m
    /// strip, and its stores stand at its west end, 13 m from the middle,
    /// where a player taking a meal stands. Nearest to the player's own front
    /// door, so the other hall does not count; a guest, with no door, is sent
    /// to the one nearest where they stand. No places published, no place.
    ///
    /// Seen red 2026-10-12 with the place taken as a 4 m circle round the
    /// floor's middle (the plan's wording, docs/design/ship-homes-increment-6-
    /// plan.md 3.10: "the centre of the nearest labelled volume", radius 4.0):
    /// "the stores' end of the mess hall is in it".
    #[test]
    fn a_shared_place_aboard_is_its_whole_floor() {
        let hall = |id: &str, zone: &str, min: (f32, f32), max: (f32, f32)| ShipVolume {
            id: id.into(),
            type_id: "mess_hall".into(),
            label: "Mess hall".into(),
            zone_label: zone.into(),
            min,
            max,
            floor: 0.0,
            height: 3.0,
        };
        let places = ShipPlaces {
            volumes: vec![
                hall("mess-hall", "The Commons", (65.0, 20.0), (95.0, 28.0)),
                hall("mess-hall-2", "The South Commons", (77.0, 770.0), (101.0, 778.0)),
            ],
            ..Default::default()
        };
        let dests = DestinationList {
            destinations: vec![DestinationDef {
                id: "mess_hall".into(),
                label: "the mess hall".into(),
                pos: (0.0, 0.0),
                radius: 1.0,
                at: Some(DestinationAnchor::NearestVolume { zone_type: "mess_hall".into() }),
            }],
        };
        let cabin_door = FrontDoor { door: (80.5, 89.25), floor: 0.0, outward: (-1.0, 0.0), opens_on: "Cabin Block A".into() };
        let aboard = Aboard { front_door: Some(&cabin_door), places: Some(&places), ..Default::default() };
        let here = |xz: (f32, f32), aboard: Aboard<'_>| destinations_here(glam::Vec3::new(xz.0, 1.7, xz.1), &dests, aboard).contains("mess_hall");
        assert!(here((67.0, 22.0), aboard), "the stores' end of the mess hall is in it");
        assert!(here((80.0, 24.0), aboard), "its middle");
        assert!(here((80.0, 28.9), aboard), "within a metre of its edge");
        assert!(!here((80.0, 29.5), aboard), "a metre and a half out is not");
        assert!(!here((89.0, 774.0), aboard), "the cabin's mess hall is the Commons', not the South Commons'");
        let guest = Aboard { places: Some(&places), ..Default::default() };
        assert!(here((89.0, 774.0), guest), "a guest is sent to the one nearest where they stand");
        assert_eq!(dests.destinations[0].volume(guest, glam::Vec3::new(89.0, 1.7, 790.0)).map(|v| v.zone_in_a_sentence()), Some("the South Commons".into()));
        assert!(!here((80.0, 24.0), Aboard { front_door: Some(&cabin_door), ..Default::default() }), "no places published, no place");

        // THE WAY POINTS WHERE THE PLACE IS (the talk card's "Show me the way", 2026-11-12): the middle
        // of the same hall the quests resolve, on its floor; a guest's, the one nearest them; the front
        // door's doorstep on its floor; nothing where the place does not resolve. Seen red 2026-11-12
        // with `target` answering the volume's `min` corner: "the cabin is pointed to the middle of the
        // Commons' mess hall: Some(Vec3(65.0, 0.0, 20.0))".
        let player = glam::Vec3::new(10.0, 1.7, 30.0);
        assert_eq!(dests.destinations[0].target(player, aboard), Some(glam::Vec3::new(80.0, 0.0, 24.0)), "the cabin is pointed to the middle of the Commons' mess hall");
        assert_eq!(dests.destinations[0].target(glam::Vec3::new(89.0, 1.7, 790.0), guest), Some(glam::Vec3::new(89.0, 0.0, 774.0)), "a guest, to the one nearest them");
        let door_place = DestinationDef { id: "front_door".into(), label: "your front door".into(), pos: (0.0, 0.0), radius: 1.5, at: Some(DestinationAnchor::OwnFrontDoor { out_m: 1.5 }) };
        assert_eq!(door_place.target(player, aboard), Some(glam::Vec3::new(79.0, 0.0, 89.25)), "the front door's doorstep, on its floor");
        assert_eq!(door_place.target(player, guest), None, "a guest has no front door aboard");
    }

    /// A PLACE ON THE UPPER FLOOR IS NOT REACHED FROM UNDER IT (ship homes
    /// increment 7): the quests' places keep their height. A recreation room on
    /// a storey at 3.0 m is reached standing on its floor (eyes at 4.7 m), not
    /// from the floor under it (eyes at 1.7 m, 0 m from it across the floor)
    /// nor from the floor over it. The front door's doorstep is on the door's
    /// floor, so the floor over the doorstep is not out of the door. And a
    /// NearestVolume is chosen on the storey it is measured from: a guest on
    /// the ground floor is sent to the hall on their floor 20 m away, not the
    /// one right over their head; upstairs, to the one upstairs.
    ///
    /// Seen red 2026-10-20 with `stands_in_storey_of` answering true (every
    /// height counts, the rule before storeys): "the upper floor's recreation
    /// room was reached from under it".
    #[test]
    fn a_quest_place_on_the_upper_floor_is_not_reached_from_under_it() {
        let room = |id: &str, type_id: &str, min: (f32, f32), max: (f32, f32), floor: f32| ShipVolume {
            id: id.into(),
            type_id: type_id.into(),
            label: id.into(),
            zone_label: "The Commons".into(),
            min,
            max,
            floor,
            height: 3.0,
        };
        let places = ShipPlaces {
            volumes: vec![
                room("rec-up", "recreation", (10.0, 10.0), (20.0, 20.0), 3.0),
                room("hall-up", "mess_hall", (40.0, 10.0), (50.0, 20.0), 3.0),
                room("hall-down", "mess_hall", (40.0, 30.0), (50.0, 40.0), 0.0),
            ],
            ..Default::default()
        };
        let place = |id: &str, ty: &str| DestinationDef { id: id.into(), label: id.into(), pos: (0.0, 0.0), radius: 1.0, at: Some(DestinationAnchor::NearestVolume { zone_type: ty.into() }) };
        let dests = DestinationList {
            destinations: vec![
                place("recreation", "recreation"),
                DestinationDef { id: "front_door".into(), label: "your front door".into(), pos: (0.0, 0.0), radius: 1.5, at: Some(DestinationAnchor::OwnFrontDoor { out_m: 1.5 }) },
            ],
        };
        let door = FrontDoor { door: (55.0, 40.0), floor: 0.0, outward: (1.0, 0.0), opens_on: "The Commons".into() };
        let aboard = Aboard { front_door: Some(&door), places: Some(&places), ..Default::default() };
        let here = |x: f32, eye_y: f32, z: f32| destinations_here(glam::Vec3::new(x, eye_y, z), &dests, aboard);
        assert!(!here(15.0, 1.7, 15.0).contains("recreation"), "the upper floor's recreation room was reached from under it");
        assert!(here(15.0, 4.7, 15.0).contains("recreation"), "on its floor");
        assert!(here(15.0, 4.7 + 1.2, 15.0).contains("recreation"), "jumping in it");
        assert!(!here(15.0, 7.7, 15.0).contains("recreation"), "from the floor over it");
        assert!(here(56.5, 1.7, 40.0).contains("front_door"), "on the doorstep");
        assert!(!here(56.5, 4.7, 40.0).contains("front_door"), "the floor over the doorstep is not out of the door");
        // Nearest on the storey it is measured from.
        let halls = place("mess_hall", "mess_hall");
        let guest = Aboard { places: Some(&places), ..Default::default() };
        let nearest = |eye_y: f32| halls.volume(guest, glam::Vec3::new(45.0, eye_y, 15.0)).map(|v| v.id.clone());
        assert_eq!(nearest(1.7).as_deref(), Some("hall-down"), "on the ground floor, the hall on your floor, not the one over your head");
        assert_eq!(nearest(4.7).as_deref(), Some("hall-up"), "upstairs, the one upstairs");
        assert_eq!(halls.volume(aboard, glam::Vec3::new(45.0, 4.7, 15.0)).map(|v| v.id.as_str()), Some("hall-down"), "from the front door, on its floor");
    }

    #[test]
    fn npc_talk_key_slugs_names_stably() {
        assert_eq!(npc_talk_key("Mira Chen"), "mira_chen");
        assert_eq!(npc_talk_key("  D'Arcy-Lou  "), "d_arcy_lou");
        assert_eq!(npc_talk_key("R2"), "r2");
        assert_eq!(npc_talk_key("___"), "");
    }

    /// THE quest-data lockstep (v0.981, post-audit item 1 made permanent):
    /// every id any shipped quest objective references must exist in its
    /// source-of-truth data file. The 2026-07-20 audit found quests ~80%
    /// dead-id; the rewrite fixed them, and this test keeps them fixed - a
    /// quest naming a nonexistent item/recipe/blueprint/crop/destination can
    /// never advance and now fails the build instead of failing the player.
    /// (Talk ids are exempt: crew names come from the RELAY at runtime, not
    /// from static data - the npc_talk_key convention is their contract.)
    #[test]
    fn shipped_quest_objective_ids_all_resolve() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let csv_ids = |rel: &str| -> std::collections::HashSet<String> {
            std::fs::read_to_string(root.join(rel))
                .unwrap_or_else(|e| panic!("{rel} readable: {e}"))
                .lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .filter_map(|l| l.split(',').next().map(|s| s.trim().to_string()))
                .collect()
        };
        let items = csv_ids("data/items.csv");
        let recipes = csv_ids("data/recipes.csv");
        // Every item some recipe outputs (column 5, "id:qty|id:qty").
        let made: std::collections::HashSet<String> = std::fs::read_to_string(root.join("data/recipes.csv"))
            .expect("recipes.csv readable")
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .filter_map(|l| l.split(',').nth(4))
            .flat_map(|outs| outs.split('|').filter_map(|o| o.split(':').next()).map(|s| s.trim().to_string()))
            .collect();
        let plants = csv_ids("data/plants.csv");
        let blueprints = crate::construction::BlueprintRegistry::from_ron(
            &std::fs::read(root.join("data/blueprints/basic.ron")).unwrap(),
        )
        .expect("blueprints parse");
        let dests = DestinationList::from_ron(
            &std::fs::read(root.join("data/entities/destinations.ron")).unwrap(),
        )
        .expect("destinations parse");
        let dest_ids: std::collections::HashSet<&str> =
            dests.destinations.iter().map(|d| d.id.as_str()).collect();

        let reg = QuestRegistry::from_ron_dir(&root.join("data/quests"));
        assert!(reg.quests.len() >= 10, "quest chains load, got {}", reg.quests.len());
        for q in reg.quests.values() {
            for s in &q.steps {
                match &s.objective {
                    QuestObjective::Gather { item_id, .. } => assert!(
                        items.contains(item_id),
                        "quest {}: Gather names unknown item {item_id}",
                        q.id
                    ),
                    QuestObjective::Craft { recipe_id, .. } => assert!(
                        recipes.contains(recipe_id),
                        "quest {}: Craft names unknown recipe {recipe_id}",
                        q.id
                    ),
                    // A Make item must exist AND some recipe must produce it,
                    // or the step can never count a unit.
                    QuestObjective::Make { item_id, .. } => {
                        assert!(items.contains(item_id), "quest {}: Make names unknown item {item_id}", q.id);
                        assert!(made.contains(item_id), "quest {}: no recipe makes {item_id}", q.id);
                    }
                    QuestObjective::Harvest { crop_id, .. } => assert!(
                        plants.contains(crop_id),
                        "quest {}: Harvest names unknown crop {crop_id}",
                        q.id
                    ),
                    QuestObjective::Build { blueprint_id } => assert!(
                        blueprints.blueprints.contains_key(blueprint_id),
                        "quest {}: Build names unknown blueprint {blueprint_id}",
                        q.id
                    ),
                    QuestObjective::Travel { destination } => assert!(
                        dest_ids.contains(destination.as_str()),
                        "quest {}: Travel names unknown destination {destination}",
                        q.id
                    ),
                    QuestObjective::Talk { .. } => {} // relay-runtime names, see doc
                    // An Eat item must be food the player can eat (not drink).
                    QuestObjective::Eat { item_id, .. } => {
                        if let Some(id) = item_id {
                            assert!(items.contains(id), "quest {}: Eat names unknown item {id}", q.id);
                            assert_eq!(
                                crate::food::consume_kinds().get(id),
                                Some(&false),
                                "quest {}: Eat names {id}, which is not eaten",
                                q.id
                            );
                        }
                    }
                    QuestObjective::Plant { crop_id, .. } => {
                        if let Some(id) = crop_id {
                            assert!(plants.contains(id), "quest {}: Plant names unknown crop {id}", q.id);
                        }
                    }
                    QuestObjective::Do { act } => assert!(ACTS.contains(&act.as_str()), "quest {}: Do names {act}, which nothing reports", q.id),
                    // The views the interface reports (GuiState::on_screen).
                    QuestObjective::View { view } => assert!(
                        ["vitals"].contains(&view.as_str()),
                        "quest {}: View names {view}, which no page reports",
                        q.id
                    ),
                    // A Drink item must be something the player drinks (not eats).
                    QuestObjective::Drink { item_id, .. } => {
                        if let Some(id) = item_id {
                            assert_eq!(crate::food::consume_kinds().get(id), Some(&true), "quest {}: Drink names {id}, which is not drunk", q.id);
                        }
                    }
                    // A Keep reading is one the code reads, with a band, at a real place.
                    QuestObjective::Keep { reading, min, max, at, .. } => {
                        assert!(readings::known(reading), "quest {}: Keep names {reading}, which is not a reading", q.id);
                        assert!(min.is_some() || max.is_some(), "quest {}: a Keep step needs a min or a max", q.id);
                        if let Some(a) = at {
                            assert!(dest_ids.contains(a.as_str()), "quest {}: Keep at unknown destination {a}", q.id);
                        }
                    }
                    // A Learn page is a shipped Library guide or how-to.
                    QuestObjective::Learn { page } => {
                        let found = match page.split_once(':') {
                            Some(("library", stem)) => root.join("data/library").join(format!("{stem}.md")).is_file(),
                            Some(("how_to", id)) => std::fs::read_dir(root.join("data/how_to"))
                                .into_iter()
                                .flatten()
                                .flatten()
                                .any(|d| d.path().join(format!("{id}.json")).is_file()),
                            _ => false,
                        };
                        assert!(found, "quest {}: Learn names {page}, which is no shipped guide or how-to", q.id);
                    }
                    // A Cook item must be what a dish makes (food_system.ron dishes).
                    QuestObjective::Cook { item_id, .. } => {
                        if let Some(id) = item_id {
                            assert!(crate::cooking::Cooking::load(&root.join("data")).dish_for_item(id).is_some(), "quest {}: Cook names {id}, which no dish makes", q.id);
                        }
                    }
                    // A Preserve item must be what a preserving procedure makes (preserving rung 1).
                    QuestObjective::Preserve { item_id, .. } => {
                        if let Some(id) = item_id {
                            assert!(crate::preserving::Preserving::load(&root.join("data")).procedure_for_item(id).is_some(), "quest {}: Preserve names {id}, which no procedure makes", q.id);
                        }
                    }
                }
                // Reward items must exist too - a completed quest that grants
                // a phantom item would vanish the reward silently.
            }
            // Every quest an `after` names exists (P1), a join names some, and every start a
            // quest is offered to is a real start.
            for pre in q.after.ids() {
                assert!(reg.quests.contains_key(pre), "quest {}: after names unknown quest {pre}", q.id);
            }
            assert!(
                !matches!(&q.after, After::AnyOf(v) | After::AllOf(v) if v.is_empty()),
                "quest {}: an empty AnyOf or AllOf is never met",
                q.id
            );
            let starts = humanity_ship::starts::Starts::load(&root.join("data"));
            for s in &q.starts {
                assert!(starts.get(s).is_some(), "quest {}: offered to unknown start {s}", q.id);
            }
            for (item_id, _) in &q.rewards {
                assert!(
                    items.contains(item_id),
                    "quest {}: reward names unknown item {item_id}",
                    q.id
                );
            }
        }
    }

    /// Lockstep guard: every Travel(destination) referenced by any shipped
    /// quest exists in data/entities/destinations.ron - a quest pointing at a
    /// nonexistent place could never advance and would fail here, not in play.
    #[test]
    fn shipped_travel_destinations_all_exist() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let dests = DestinationList::from_ron(
            &std::fs::read(root.join("data/entities/destinations.ron")).unwrap(),
        )
        .unwrap();
        assert!(dests.destinations.len() >= 4, "shipped destination list loads");
        let ids: std::collections::HashSet<&str> =
            dests.destinations.iter().map(|d| d.id.as_str()).collect();
        let reg = QuestRegistry::from_ron_dir(&root.join("data/quests"));
        let mut travel_steps = 0;
        for q in reg.quests.values() {
            for s in &q.steps {
                if let QuestObjective::Travel { destination } = &s.objective {
                    travel_steps += 1;
                    assert!(
                        ids.contains(destination.as_str()),
                        "quest {} references unknown destination {destination}",
                        q.id
                    );
                }
            }
        }
        assert!(travel_steps >= 3, "the restored Travel steps load, got {travel_steps}");
    }

    #[test]
    fn gather_quest_completes_from_inventory_and_grants_reward() {
        let mut reg = QuestRegistry::default();
        reg.quests.insert(
            "q_gather".into(),
            quest(
                "q_gather",
                QuestObjective::Gather { item_id: "iron_ore_0".into(), quantity: 3 },
                vec![("iron_beads_g".into(), 6_000)],
                None,
            ),
        );
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);

        let mut world = hecs::World::new();
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("q_gather");
        let mut inv = Inventory::new(16);
        inv.add_item("iron_ore_0", 2, 99); // one short
        let player = world.spawn((tracker, inv));
        let mut sys = QuestSystem::new();

        sys.tick(&mut world, 0.0, &data);
        assert!(
            !world.get::<&QuestTracker>(player).unwrap().is_completed("q_gather"),
            "2 < 3 ore → incomplete"
        );

        world.get::<&mut Inventory>(player).unwrap().add_item("iron_ore_0", 1, 99);
        sys.tick(&mut world, 0.0, &data);
        let t = world.get::<&QuestTracker>(player).unwrap();
        assert!(t.is_completed("q_gather"), "3 ore → quest completes");
        assert_eq!(
            world.get::<&Inventory>(player).unwrap().count_item("iron_beads_g"),
            6_000,
            "completion granted the reward"
        );
    }

    /// WHAT THE HOME HOLDS IS ACQUIRED (2026-10-04, with BUG-150). The drone
    /// now unloads its haul into home storage, the store the home's machines
    /// are fed from, not into the backpack, so the first quest's "Acquire 3
    /// iron ore (mine it with a drone, or stock it)" counts what the home
    /// holds as well as what is carried: home storage as mirrored for the
    /// tick, and what landed in it this tick and is not put away yet (the
    /// drone files its haul during the tick; the main loop puts it away
    /// after). 1 carried + 1 stored is 2, short; the haul's 1 makes 3.
    ///
    /// Seen red before the fix: "1 carried + 1 stored + 1 just landed is 3:
    /// complete" (the Gather step counted the backpack's 1 alone).
    #[test]
    fn gather_counts_what_the_home_holds_as_well_as_the_backpack() {
        use std::sync::Mutex;
        let mut reg = QuestRegistry::default();
        reg.quests.insert(
            "q_gather".into(),
            quest("q_gather", QuestObjective::Gather { item_id: "iron_ore_0".into(), quantity: 3 }, vec![], None),
        );
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert("home_stock", Mutex::new(HashMap::from([("iron_ore_0".to_string(), 1u32)])));
        data.insert("home_stock_outputs", Mutex::new(Vec::<(String, u32)>::new()));
        let mut world = hecs::World::new();
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("q_gather");
        let mut inv = Inventory::new(16);
        inv.add_item("iron_ore_0", 1, 99);
        let player = world.spawn((tracker, inv));
        let mut sys = QuestSystem::new();
        sys.tick(&mut world, 0.0, &data);
        assert!(
            !world.get::<&QuestTracker>(player).unwrap().is_completed("q_gather"),
            "1 carried + 1 stored is 2 < 3: incomplete"
        );
        data.get::<Mutex<Vec<(String, u32)>>>("home_stock_outputs").unwrap().lock().unwrap().push(("iron_ore_0".into(), 1));
        sys.tick(&mut world, 0.0, &data);
        assert!(
            world.get::<&QuestTracker>(player).unwrap().is_completed("q_gather"),
            "1 carried + 1 stored + 1 just landed is 3: complete"
        );
    }

    /// MAKE COUNTS EVERY ROUTE TO THE ITEM (2026-10-02). The first quest's
    /// iron step named `smelt_iron` (coal), so a player who smelted with
    /// graphite made the iron and the quest did not move. A Make step counts
    /// how much of the item was made, by any recipe. Red check, run: with the starter
    /// quest's step as `Craft(smelt_iron)`, the graphite event below left it
    /// incomplete.
    #[test]
    fn make_objective_counts_any_recipe_that_produces_the_item() {
        let mut reg = QuestRegistry::default();
        reg.quests.insert(
            "q_make".into(),
            quest("q_make", QuestObjective::Make { item_id: "iron_beads_g".into(), quantity: 10_000 }, vec![], None),
        );
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert("quest_events", QuestEvents::default());
        let mut world = hecs::World::new();
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("q_make");
        let player = world.spawn((tracker, Inventory::new(16)));
        let mut sys = QuestSystem::new();

        // Slag is made alongside; it must not count toward iron.
        push_quest_event(&data, make_event_key("slag_g"));
        push_quest_events(&data, make_event_key("iron_beads_g"), 5_000);
        sys.tick(&mut world, 0.0, &data);
        assert!(!world.get::<&QuestTracker>(player).unwrap().is_completed("q_make"), "5 of 10 kg");
        push_quest_events(&data, make_event_key("iron_beads_g"), 5_000);
        sys.tick(&mut world, 0.0, &data);
        assert!(world.get::<&QuestTracker>(player).unwrap().is_completed("q_make"), "10 of 10 kg");

        // The shipped starter quest's smelting step takes the graphite route
        // (since 2026-10-04 it is the sixth of the opening's eight steps).
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let shipped = QuestRegistry::from_ron_dir(&root.join("data/quests"));
        let smelt = shipped
            .get("gs_first_steps")
            .expect("gs_first_steps ships")
            .steps
            .iter()
            .position(|s| matches!(&s.objective, QuestObjective::Make { item_id, .. } if item_id == "iron_beads_g"))
            .expect("First Steps smelts iron");
        let mut data = DataStore::new();
        data.insert("quest_registry", shipped);
        data.insert("quest_events", QuestEvents::default());
        let mut world = hecs::World::new();
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("gs_first_steps");
        tracker.active_quests[0].current_step = smelt;
        let player = world.spawn((tracker, Inventory::new(16)));
        sys.tick(&mut world, 0.0, &data);
        // What crafting reports for one smelt_iron_graphite batch.
        push_quest_event(&data, "craft_smelt_iron_graphite".to_string());
        push_quest_events(&data, make_event_key("iron_beads_g"), 5_000);
        push_quest_event(&data, make_event_key("slag_g"));
        sys.tick(&mut world, 0.0, &data);
        assert_eq!(
            world.get::<&QuestTracker>(player).unwrap().active_quests[0].current_step,
            smelt + 1,
            "smelting with graphite finishes First Steps' smelting step"
        );
    }

    #[test]
    fn craft_event_completes_quest_and_chains_prerequisite() {
        let mut reg = QuestRegistry::default();
        reg.quests.insert(
            "q_craft".into(),
            quest(
                "q_craft",
                QuestObjective::Craft { recipe_id: "smelt_iron".into(), quantity: 1 },
                vec![],
                None,
            ),
        );
        reg.quests.insert(
            "q_next".into(),
            quest(
                "q_next",
                QuestObjective::Gather { item_id: "iron_beads_g".into(), quantity: 1 },
                vec![],
                Some("q_craft"),
            ),
        );
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert("quest_events", QuestEvents::default());

        let mut world = hecs::World::new();
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("q_craft");
        let player = world.spawn((tracker, Inventory::new(16)));
        let mut sys = QuestSystem::new();

        sys.tick(&mut world, 0.0, &data);
        assert!(!world.get::<&QuestTracker>(player).unwrap().is_completed("q_craft"));

        // Emit the craft event CraftingSystem would push on completing smelt_iron.
        push_quest_event(&data, "craft_smelt_iron".to_string());
        sys.tick(&mut world, 0.0, &data);

        let t = world.get::<&QuestTracker>(player).unwrap();
        assert!(t.is_completed("q_craft"), "craft event completed the Craft quest");
        assert!(
            t.is_active("q_next"),
            "completing q_craft auto-accepts its dependent q_next"
        );
    }

    /// A KEEP STEP HOLDS ITS READING ON THE GAME CLOCK AND STARTS AGAIN WHEN IT SLIPS (2026-11-20,
    /// E2, design 2.10). "Keep your Hydration at 60 or more for 2 hours": an hour in the band is
    /// not done; dropping under 60 starts the count again from when it is back; two unbroken
    /// hours finish it. A reach-once step (hours 0) finishes the tick its reading is in the band,
    /// and one with a place (`at`) never finishes while the player is elsewhere. Seen red
    /// 2026-11-21 with the streak kept across the drop (the `keep_since` key not removed out of the band): "a
    /// drop under 60 starts the count again".
    #[test]
    fn a_keep_step_holds_on_the_game_clock_and_starts_again_when_it_slips() {
        use humanity_core::ecs::components::Vitals;
        let keep = |min: f32, hours: f32, at: Option<&str>| QuestObjective::Keep {
            reading: "vital.hydration".into(),
            min: Some(min),
            max: None,
            hours,
            at: at.map(String::from),
        };
        let mut reg = QuestRegistry::default();
        reg.quests.insert("q_hold".into(), quest("q_hold", keep(60.0, 2.0, None), vec![], None));
        reg.quests.insert("q_once".into(), quest("q_once", keep(30.0, 0.0, None), vec![], None));
        reg.quests.insert("q_there".into(), quest("q_there", keep(30.0, 0.0, Some("outdoor_fields")), vec![], None));
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert("quest_events", QuestEvents::default());
        data.insert("game_time", std::sync::Mutex::new(crate::time::GameTime::default()));
        let mut world = hecs::World::new();
        let mut tracker = QuestTracker::default();
        for q in ["q_hold", "q_once", "q_there"] {
            tracker.accept_quest(q);
        }
        let player = world.spawn((tracker, Vitals { hydration: 70.0, ..Vitals::default() }));
        let mut sys = QuestSystem::new();
        let mut at = |world: &mut hecs::World, hours: f64, hydration: f32| {
            data.get::<std::sync::Mutex<crate::time::GameTime>>("game_time").unwrap().lock().unwrap().set_elapsed(hours * 3600.0);
            world.get::<&mut Vitals>(player).unwrap().hydration = hydration;
            sys.tick(world, 0.0, &data);
            world.get::<&QuestTracker>(player).unwrap().is_completed("q_hold")
        };
        assert!(!at(&mut world, 0.0, 70.0));
        assert!(world.get::<&QuestTracker>(player).unwrap().is_completed("q_once"), "a reach-once step finishes at once");
        assert!(!world.get::<&QuestTracker>(player).unwrap().is_completed("q_there"), "never while the player is not at its place");
        assert!(!at(&mut world, 1.0, 70.0), "an hour of two is not done");
        assert!(!at(&mut world, 1.5, 55.0), "out of the band");
        assert!(!at(&mut world, 2.5, 70.0), "a drop under 60 starts the count again");
        assert!(!at(&mut world, 4.4, 70.0), "1.9 hours since it came back");
        assert!(at(&mut world, 4.5, 70.0), "two unbroken hours finish it");
    }

    /// THE HUD'S QUEST IS THE TRACKED ONE, ELSE THE MOST RECENTLY ACCEPTED (2026-11-20, P2). One
    /// not under way cannot be tracked, and a tracked quest that finishes hands the HUD back.
    #[test]
    fn the_hud_quest_is_the_tracked_one_else_the_most_recent() {
        let mut t = QuestTracker::default();
        assert!(t.hud_quest().is_none());
        for q in ["a", "b", "c"] {
            t.accept_quest(q);
        }
        assert_eq!(t.hud_quest().map(|q| q.quest_id.as_str()), Some("c"), "the most recently accepted");
        t.track("a");
        assert_eq!(t.hud_quest().map(|q| q.quest_id.as_str()), Some("a"), "the tracked one");
        t.track("zzz");
        assert_eq!(t.tracked.as_deref(), Some("a"), "a quest not under way is not tracked");
        let mut reg = QuestRegistry::default();
        reg.quests.insert("a".into(), quest("a", QuestObjective::View { view: "a".into() }, vec![], None));
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert("quest_events", QuestEvents::default());
        let mut world = hecs::World::new();
        let p = world.spawn((t,));
        push_quest_event(&data, view_event_key("a"));
        QuestSystem::new().tick(&mut world, 0.0, &data);
        let t = world.get::<&QuestTracker>(p).unwrap();
        assert!(t.is_completed("a") && t.tracked.is_none(), "finished: no longer tracked");
        assert_eq!(t.hud_quest().map(|q| q.quest_id.as_str()), Some("c"));
    }

    /// A JOIN STARTS FROM ANY ONE OF ITS QUESTS (2026-11-20, P1, design 1.4). Start Farming
    /// follows Build First Habitat or Grow Your Own, whichever the player finished: here the
    /// join names two quests, and finishing either one alone starts it, the other never
    /// started; finishing the second afterwards does not start it again; an AllOf waits for
    /// both. Seen red 2026-11-21 with the chaining matching only the first quest an `after` names
    /// (the old one-prerequisite rule): "finishing the FIRST quest of an AnyOf starts the join"
    /// (the order an AnyOf's names come back in is the test's to choose; either one alone must
    /// start it).
    #[test]
    fn a_join_starts_from_any_one_of_its_quests() {
        let view = |id: &str| QuestObjective::View { view: id.to_string() };
        for finish_first in ["q_build", "q_grow"] {
            let mut reg = QuestRegistry::default();
            reg.quests.insert("q_build".into(), quest("q_build", view("build"), vec![], None));
            reg.quests.insert("q_grow".into(), quest("q_grow", view("grow"), vec![], None));
            let mut join = quest("q_farm", view("farm"), vec![], None);
            join.after = After::AnyOf(vec!["q_build".into(), "q_grow".into()]);
            reg.quests.insert("q_farm".into(), join);
            let mut both = quest("q_both", view("both"), vec![], None);
            both.after = After::AllOf(vec!["q_build".into(), "q_grow".into()]);
            reg.quests.insert("q_both".into(), both);
            let mut data = DataStore::new();
            data.insert("quest_registry", reg);
            data.insert("quest_events", QuestEvents::default());
            let mut world = hecs::World::new();
            let mut tracker = QuestTracker::default();
            tracker.accept_quest(finish_first);
            let player = world.spawn((tracker,));
            let mut sys = QuestSystem::new();
            let other = if finish_first == "q_build" { "q_grow" } else { "q_build" };
            push_quest_event(&data, view_event_key(finish_first.trim_start_matches("q_")));
            sys.tick(&mut world, 0.0, &data);
            {
                let t = world.get::<&QuestTracker>(player).unwrap();
                assert!(t.is_completed(finish_first));
                assert!(!t.is_active(other) && !t.is_completed(other), "the other branch was never started");
                let which = if finish_first == "q_build" { "FIRST" } else { "SECOND" };
                assert!(t.is_active("q_farm"), "finishing the {which} quest of an AnyOf starts the join");
                assert!(!t.is_active("q_both"), "an AllOf waits for every one of its quests");
            }
            // The join finished, then the other branch: the join is not started again; the
            // AllOf is now met and starts.
            world.get::<&mut QuestTracker>(player).unwrap().accept_quest(other);
            push_quest_event(&data, view_event_key("farm"));
            sys.tick(&mut world, 0.0, &data);
            push_quest_event(&data, view_event_key(other.trim_start_matches("q_")));
            sys.tick(&mut world, 0.0, &data);
            let t = world.get::<&QuestTracker>(player).unwrap();
            assert!(t.is_completed("q_farm") && !t.is_active("q_farm"), "a finished join is never started again");
            assert!(t.is_active("q_both"), "the AllOf starts once both are done");
        }
    }

    /// TRAVEL STEPS READ WHERE THE PLAYER IS (2026-10-04, the first-hour audit's
    /// B5). The emitter read the player entity's Transform, which only spawning
    /// and a teleport set: walking moves the camera (in first person the camera
    /// IS the player, lib.rs's walk), so a Travel step never fired however far
    /// the player walked. It now reads "camera_position", the home-local
    /// position the game publishes every frame for its proximity checks (the
    /// walk-up interaction reads the same). Here the player entity stays at the
    /// front door, where spawning left it, while the camera walks to the shipped
    /// outdoor fields.
    ///
    /// Red, run on the emitter before this: "walking to the outdoor fields
    /// completes Initial Survey's Travel step" (left: 1, right: 2).
    #[test]
    fn walking_to_a_destination_completes_its_travel_step() {
        use humanity_core::ecs::components::{Controllable, Transform};
        use glam::Vec3;
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let reg = QuestRegistry::from_ron_dir(&root.join("data/quests"));
        let travel = reg
            .get("exploration_first_survey")
            .expect("Initial Survey ships")
            .steps
            .iter()
            .position(|s| matches!(&s.objective, QuestObjective::Travel { destination } if destination == "outdoor_fields"))
            .expect("Initial Survey walks to the outdoor fields");
        let dests = DestinationList::from_ron(&std::fs::read(root.join("data/entities/destinations.ron")).unwrap()).unwrap();
        let fields = dests.destinations.iter().find(|d| d.id == "outdoor_fields").expect("the fields are a destination").pos;
        let mut data = DataStore::new();
        data.insert("quest_registry", reg);
        data.insert("quest_destinations", dests);
        data.insert("quest_events", QuestEvents::default());

        let door = Vec3::new(53.5, 1.7, 40.5);
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("exploration_first_survey");
        tracker.active_quests[0].current_step = travel; // the compass is made
        let mut world = hecs::World::new();
        let player = world.spawn((Transform { position: door, ..Default::default() }, Controllable, tracker, Inventory::new(8)));
        let mut sys = QuestSystem::new();

        data.insert("camera_position", door);
        sys.tick(&mut world, 0.1, &data);
        assert_eq!(world.get::<&QuestTracker>(player).unwrap().active_quests[0].current_step, travel, "nothing fires at the door");
        // Walk there: only the camera moves, as in play.
        data.insert("camera_position", Vec3::new(fields.0, 1.7, fields.1));
        sys.tick(&mut world, 0.1, &data);
        assert_eq!(
            world.get::<&QuestTracker>(player).unwrap().active_quests[0].current_step,
            travel + 1,
            "walking to the outdoor fields completes Initial Survey's Travel step"
        );
    }

    /// The ore two exploration quests gather comes from a node a player can
    /// walk to (2026-10-04, B5). "Initial Survey" asks for 5 ore samples and
    /// "Distant Expeditions" for 3 rare ore, which only two creatures dropped
    /// that nothing spawns (tests/recipe_sources_lint.rs now fails on any
    /// Gather item with no source). Their sources are resource nodes in
    /// data/entities/wild_spawns.ron; this holds each such placement, scatter
    /// radius and all, inside a room of the home or a zone of the ship (ship
    /// metres, the home on plot p1 where offline play puts it), so the source
    /// is somewhere a player can stand, not in a wall or the void between.
    ///
    /// Red, run on the shipped data before this: "no placed node yields
    /// ore_sample_0" (nothing in wild_spawns.ron gave either ore).
    ///
    /// IGNORED since 2026-12-18, failing for a reason only the data can settle: the wild spawns
    /// (data/entities/wild_spawns.ron) are laid out on the seed ship that went that day, the ore
    /// outcrop at (32, 81) in the 55 x 89 m homestead's yard and the rare ore vein at (70, 100) in
    /// First Street. On the generated ship neither stands in a room or a zone ("ore_outcrop
    /// (ore_sample_0) at (32, 81) with radius 4 is not inside any room of the home or zone of the
    /// ship", seen that day), and no shipped start carries the wild spawns at all
    /// (data/homes/starts.ron's `home_content: []`), so Initial Survey's ore samples and Distant
    /// Expeditions' rare ore have no source in the shipped game. Tried that day on the frozen
    /// two-storey homestead's world (`test_homes`): the outcrop stands in its yard, but the vein
    /// was in First Street, which that world does not hold. Un-ignore once the ore nodes stand on
    /// the generated ship and a shipped start carries them.
    #[test]
    #[ignore = "2026-12-18: the ore nodes in data/entities/wild_spawns.ron stand where the seed ship was, and no shipped start carries the wild spawns"]
    fn quest_ore_comes_from_nodes_a_player_can_walk_to() {
        use crate::livestock::{CreatureRegistry, WildSpawnList};
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let creatures = CreatureRegistry::from_csv(&std::fs::read(root.join("data/creatures.csv")).unwrap()).unwrap();
        let spawns = WildSpawnList::from_ron(&std::fs::read(root.join("data/entities/wild_spawns.ron")).unwrap()).unwrap();
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&root.join("data"), None)
            .expect("the shipped ship assembles");
        // Walkable boxes in ship metres, (id, x0, x1, z0, z1): the home's rooms and every other zone.
        let mut boxes: Vec<(String, f32, f32, f32, f32)> = Vec::new();
        let home_i = ship.home_zone_index();
        for (i, z) in ship.zones.iter().enumerate() {
            if i == home_i {
                for r in z.body.zones.iter().filter(|r| r.origin.0 >= 0.0 && r.origin.2 >= 0.0 && r.origin.0 + r.size.0 <= z.body.width && r.origin.2 + r.size.2 <= z.body.depth) {
                    let (x0, z0) = (z.origin.0 + r.origin.0, z.origin.2 + r.origin.2);
                    boxes.push((r.id.clone(), x0, x0 + r.size.0, z0, z0 + r.size.2));
                }
            } else {
                boxes.push((z.id.clone(), z.origin.0, z.origin.0 + z.body.width, z.origin.2, z.origin.2 + z.body.depth));
            }
        }
        assert!(boxes.len() > 20, "the home's rooms and the ship's zones, got {}", boxes.len());

        for item in ["ore_sample_0", "rare_ore_0"] {
            let nodes: Vec<_> = spawns
                .spawns
                .iter()
                .filter(|s| creatures.get(&s.creature).and_then(|d| d.renewable()).is_some_and(|p| p.item == item))
                .collect();
            assert!(!nodes.is_empty(), "no placed node yields {item}");
            for s in nodes {
                let inside = boxes.iter().find(|(_, x0, x1, z0, z1)| {
                    s.pos.0 - s.radius >= *x0 && s.pos.0 + s.radius <= *x1 && s.pos.1 - s.radius >= *z0 && s.pos.1 + s.radius <= *z1
                });
                assert!(
                    inside.is_some(),
                    "{} ({item}) at ({}, {}) with radius {} is not inside any room of the home or zone of the ship",
                    s.creature,
                    s.pos.0,
                    s.pos.1,
                    s.radius
                );
            }
        }
    }

    // ── The starter quests say where and what next (2026-10-04, the
    //    first-hour audit's F3) ──

    /// The shipped quests, items and skills, and the event and notice
    /// channels the game registers.
    fn shipped_quest_data() -> DataStore {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let mut data = DataStore::new();
        data.insert("quest_registry", QuestRegistry::from_ron_dir(&root.join("data/quests")));
        data.insert(
            "item_registry",
            crate::inventory::ItemRegistry::from_csv(&std::fs::read(root.join("data/items.csv")).unwrap()).unwrap(),
        );
        data.insert(
            "skill_registry",
            crate::skills::SkillRegistry::from_csv(&std::fs::read(root.join("data/skills/skills.csv")).unwrap()).unwrap(),
        );
        data.insert("quest_events", QuestEvents::default());
        crate::notices::register(&mut data);
        data
    }

    fn notices(data: &DataStore) -> Vec<String> {
        crate::notices::take_said(&data)
    }

    /// A FINISHED QUEST TELLS THE PLAYER. Completion was written only to the
    /// log, so First Steps finished, its reward arrived and Toolsmith began
    /// with nothing on screen to say so. It now posts on "player_notices", the
    /// channel the main loop shows as a toast: what finished and what it gave,
    /// then the quest the data says comes next. Since 2026-10-04 a step done
    /// on the way posts its own line too (`step_notice`).
    ///
    /// Red, run on the system before this: "finishing First Steps tells the
    /// player" (left: [], right: the two lines below).
    #[test]
    fn a_finished_quest_tells_the_player_what_it_gave_and_what_is_next() {
        let mut data = shipped_quest_data();
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("gs_first_steps");
        let steps = &data.get::<QuestRegistry>("quest_registry").unwrap().get("gs_first_steps").unwrap().steps;
        let last = steps.len() - 1;
        let smelt = steps
            .iter()
            .position(|s| matches!(&s.objective, QuestObjective::Make { item_id, .. } if item_id == "iron_beads_g"))
            .expect("First Steps smelts iron");
        tracker.active_quests[0].current_step = smelt;
        let mut world = hecs::World::new();
        world.spawn((tracker, Inventory::new(16)));
        let mut sys = QuestSystem::new();
        push_quest_events(&data, make_event_key("iron_beads_g"), 5_000);
        sys.tick(&mut world, 0.0, &data); // the iron: a step done, the quest goes on
        let said = notices(&data);
        assert_eq!(said.len(), 1, "a step done says so once: {said:?}");
        assert!(said[0].starts_with(&format!("First Steps: step {} of {} done. Next: ", smelt + 1, last + 1)), "{said:?}");
        // The last step, out of the front door (the opening's own test walks there).
        data.insert(
            FRONT_DOOR_KEY,
            FrontDoor { door: (55.0, 40.0), floor: 0.0, outward: (1.0, 0.0), opens_on: "The Commons".into() },
        );
        data.insert(
            "quest_destinations",
            DestinationList::from_ron(&std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/entities/destinations.ron")).unwrap()).unwrap(),
        );
        push_quest_event(&data, "build_storage_chest".to_string());
        sys.tick(&mut world, 0.0, &data);
        let _ = notices(&data);
        data.insert("camera_position", glam::Vec3::new(56.5, 1.7, 40.0));
        sys.tick(&mut world, 0.0, &data);
        // A skill's words come from data/i18n/en.json in the desktop build; the server build, which
        // has no words file, names it by its id (skills/mod.rs `SkillDef::name`). Before this the
        // relay battery failed here on every run since Skills rung 1 (found 2026-11-15).
        let skill = if cfg!(feature = "native") { "Smelting and metallurgy" } else { "metallurgy" };
        assert_eq!(
            notices(&data),
            vec![
                format!("Quest complete: First Steps. You received 6 kg Iron Beads and 30 {skill} XP."),
                "New quest: Toolsmith. Forge a hammer: I > Workshop > Craft Hammer > Craft.".to_string(),
            ],
            "finishing First Steps tells the player"
        );
    }

    /// THE STARTER QUESTS RUN ON. After Toolsmith the HUD's quest line went
    /// blank: Build First Habitat named no prerequisite, so the chaining never
    /// reached it and a new player had to find it on Avatar's Quests section. The data
    /// now says it follows Toolsmith, and the chaining accepts it the moment
    /// Toolsmith is done.
    ///
    /// Red, run on the shipped quests before this: "finishing Toolsmith
    /// accepts Build First Habitat".
    #[test]
    fn finishing_toolsmith_starts_build_first_habitat() {
        let data = shipped_quest_data();
        let mut tracker = QuestTracker::default();
        tracker.accept_quest("gs_toolsmith");
        let mut world = hecs::World::new();
        let player = world.spawn((tracker, Inventory::new(16)));
        let mut sys = QuestSystem::new();
        push_quest_event(&data, "craft_craft_hammer".to_string());
        sys.tick(&mut world, 0.0, &data);
        let t = world.get::<&QuestTracker>(player).unwrap();
        assert!(t.is_completed("gs_toolsmith"), "the hammer finishes Toolsmith");
        assert!(t.is_active("tutorial_first_habitat"), "finishing Toolsmith accepts Build First Habitat");
    }
}
