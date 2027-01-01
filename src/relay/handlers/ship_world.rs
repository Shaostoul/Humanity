//! THE RELAY'S WORLD IS THE SHIP (increment 3 of docs/design/ship-homes-and-logistics.md).
//!
//! Until increment 3 the relay simulated the Pioneer, a six-room frigate read from
//! data/ships/starter_fleet.ron, while every game drew the mothership from
//! data/blueprints/ship_structure.ron. Both used the same numbers as positions, so the crew,
//! walking the Pioneer's rooms at x 0..18 and z 0..20, were drawn inside the home on plot r0-32-0
//! (x 0..55, z 0..89), and a player who walked into the Commons was in "no room" as far as the
//! relay knew. Now the relay builds its rooms from the ship file itself:
//!
//!   - every ZONE of the ship file is a room. The ship file holds only the shared spaces (the
//!     Commons, the streets): homes are not zones there, each player's home is put on their plot
//!     by the game (`ShipStructure::assemble`), so "every zone" is exactly "every place outside
//!     the plots";
//!   - every labelled VOLUME inside a zone's body (`HomeStructure::zones`, the same records that
//!     name a home's rooms) is a room of its own, inside its zone: the mess hall in the Commons.
//!     A point in both is in the smaller one (`GameWorld::room_for_position`).
//!
//! The ship's DISTRICTS (the hangar, the Concourse, the reactor, ...) are not rooms: they are
//! labelled areas with no floor and no corridor in (ship_structure.ron's header), so no person
//! can walk into one yet, and a quest step or a chore there could never be reached.
//!
//! THE CREW (data/npc/crew.ron) each have a post, a room, and work through their chores
//! (data/npc/chores.ron), each at a place and a spot in it. No chore site may lie on a plot: a
//! chore there is dropped at load with a warning, and the relay tests check the shipped files
//! put none there. The crew walk in straight lines between sites (no pathfinding yet), so the
//! shipped sites all stand in the Commons, a single box no plot touches: a straight walk
//! between two points in a box never leaves it.
//!
//! THE EXPLORE QUEST visits every room, then asks the player to find their own home: the step
//! reads the plot the relay holds for them (`set_home_plot`), and counts only once every shared
//! place has been visited, because every player arrives at their own door and would otherwise
//! finish the step on the spot.
//!
//! THE STORED WORLD of the Pioneer (`PREVIOUS_PERSIST_KEY`) is upgraded once at startup
//! (`upgrade_previous_world`): what it says about players is kept, the Pioneer-built crew and
//! furniture are not. A stored world of THIS version never puts back the crew, furniture or
//! stores as they were stored: they are built from the files at every start and only what
//! changes about them carries over (`carry_over_ship_state`), so a ship file edited between two
//! starts cannot leave a store in a wall or a crew walk headed onto a plot.

use super::game_state::{DoorDef, GameEntity, GameWorld, QuestProgress, RoomInfo, ShipRoom};
use humanity_ship::ring_plots::{centre_of, STREET_PURPOSE};
use humanity_ship::room_types::whole_room;
use humanity_ship::ship_structure::{PlotArrival, ShipStructure};
use humanity_ship::zone_finder::Near;
use std::collections::HashMap;
use std::sync::Arc;

/// Height over the floor where the relay stands a figure (the crew, the furniture): their
/// centre, a metre up. The game grounds every crew member at the same height over its floor
/// (net/sync.rs `NPC_LOCAL_STANDING_Y`, engine/net_route.rs `CREW_POSITION_OVER_FEET_M`).
pub const STANDING_Y_M: f32 = 1.0;

/// The id of the explore quest's last step, "find your home". `visited` holds it once done, and
/// a `game_quest_progress` names it as its `step_id`.
pub const HOME_STEP: &str = "home";

/// A compass word for a move of (dx, dz) across the ship's floor, by its larger part. The
/// game's compass (gui/pages/hud.rs) puts north at yaw 0, and a camera at yaw 0 looks along -z
/// (renderer/camera.rs `forward_xz`: (sin yaw, 0, -cos yaw)), so north is -z, east +x, south
/// +z and west -x. The Pioneer's doors named their own compass words in its data; the ship's
/// corridors carry none, so they are worked out here.
pub fn compass(dx: f32, dz: f32) -> &'static str {
    if dx.abs() > dz.abs() {
        if dx > 0.0 { "east" } else { "west" }
    } else if dz > 0.0 {
        "south"
    } else {
        "north"
    }
}

/// The deck words for a floor at height `y`. The ship has one deck today (every zone's floor is
/// at y 0); a second deck reads by its height until the ship file names decks.
fn deck_name(y: f32) -> String {
    if y.abs() < 0.01 { "Main deck".to_string() } else { format!("Deck at {y:.1} m") }
}

/// The centre of a room's floor plan, ship metres (x, z).
fn centre_xz(r: &ShipRoom) -> (f32, f32) {
    (r.position[0] + r.size[0] * 0.5, r.position[2] + r.size[2] * 0.5)
}

/// Every room of the ship file (see the top of this file): its zones, then the labelled
/// volumes inside each zone. Each zone's exits are its corridors to other zones (both ways)
/// and to the plots whose doors open on it ("plot:<id>"); a volume inside a zone has one exit,
/// to its zone, and its zone one to it. `equipment` is left empty: the world furnishes rooms
/// (`GameWorld::populate_ship_entities`) by `room_type`.
///
/// A room's `room_type` is its zone's purpose ("commons", "street"), or a volume's zone type
/// ("mess_hall"): the key data/ships/room_equipment.ron furnishes it by.
pub fn shared_rooms(ship: &ShipStructure) -> Vec<ShipRoom> {
    let mut rooms: Vec<ShipRoom> = Vec::new();
    // A home pod is part of its plot's home, not a shared place (`ShipZone::is_home_pod`). `kept`
    // holds each room's zone index (room i is zone kept[i]), so a zone's joins find their rooms.
    let kept: Vec<usize> = (0..ship.zones.len()).filter(|&i| !ship.zones[i].is_home_pod()).collect();
    for z in kept.iter().map(|&i| &ship.zones[i]) {
        let b = &z.body;
        rooms.push(ShipRoom {
            id: z.id.clone(),
            name: if z.label.is_empty() { z.id.clone() } else { z.label.clone() },
            room_type: z.purpose.clone(),
            position: [z.origin.0, z.origin.1, z.origin.2],
            size: [b.width, b.height, b.depth],
            doors: Vec::new(),
            deck_name: deck_name(z.origin.1),
            ship_name: ship.id.clone(),
            equipment: Vec::new(),
        });
    }
    // Corridors between zones, both ways, named by which way they run.
    // With many columns of homes open there are thousands of rooms, so where each is is looked up, never looked for.
    let index = humanity_ship::zone_finder::ZoneIndex::of(ship);
    let finder = index.on(ship);
    let mut room_of = vec![None; ship.zones.len()];
    kept.iter().enumerate().for_each(|(ri, &zi)| room_of[zi] = Some(ri));
    let room = |zone: &str| finder.index_of(zone).and_then(|zi| room_of[zi]);
    for c in &ship.corridors {
        let (Some(a), Some(b)) = (room(&c.from_zone), room(&c.to_zone)) else {
            continue;
        };
        let (ca, cb) = (centre_xz(&rooms[a]), centre_xz(&rooms[b]));
        let there = compass(cb.0 - ca.0, cb.1 - ca.1);
        let back = compass(ca.0 - cb.0, ca.1 - cb.1);
        rooms[a].doors.push(DoorDef { connects_to: c.to_zone.clone(), direction: there.to_string() });
        rooms[b].doors.push(DoorDef { connects_to: c.from_zone.clone(), direction: back.to_string() });
    }
    // Zones open to each other where their shells touch (`open_span_joins`, no corridor: Row Street,
    // its alleys and its green from 2026-11-13 until the draft homes went on 2026-12-11), each way
    // once, as the client's place list joins them.
    for (ri, &zi) in kept.iter().enumerate() {
        for (zj, _) in ship.open_span_joins_by(&finder, zi) {
            let Some(rj) = room_of[zj] else { continue };
            if rooms[ri].doors.iter().any(|d| d.connects_to == ship.zones[zj].id) {
                continue;
            }
            let (ca, cb) = (centre_xz(&rooms[ri]), centre_xz(&rooms[rj]));
            rooms[ri].doors.push(DoorDef { connects_to: ship.zones[zj].id.clone(), direction: compass(cb.0 - ca.0, cb.1 - ca.1).to_string() });
        }
    }
    // The plots' doors: a home's corridor opens on a shared zone.
    for p in &ship.plots {
        let Some(zi) = room(&p.door.zone) else { continue };
        let cz = centre_xz(&rooms[zi]);
        let cp = (p.origin.0 + p.size.0 * 0.5, p.origin.2 + p.size.2 * 0.5);
        rooms[zi].doors.push(DoorDef { connects_to: format!("plot:{}", p.id), direction: compass(cp.0 - cz.0, cp.1 - cz.1).to_string() });
    }
    // The labelled volumes inside each zone's body: rooms of their own, after every zone.
    for z in ship.zones.iter().filter(|z| !z.is_home_pod()) {
        for v in z.body.zones.iter().filter(|v| !v.label.trim().is_empty()) {
            // One in a further town centre is told from Main Street's as its place is.
            let (centre, at) = (centre_of(&z.id).1, z.label.split_once(", ").map(|(_, at)| at).unwrap_or_default());
            let room = ShipRoom {
                id: format!("{}{centre}", v.id),
                name: if centre.is_empty() { v.label.clone() } else { format!("{}, {at}", v.label) },
                room_type: v.type_id.clone(),
                position: [z.origin.0 + v.origin.0, z.origin.1 + v.origin.1, z.origin.2 + v.origin.2],
                size: [v.size.0, v.size.1, v.size.2],
                doors: Vec::new(),
                deck_name: deck_name(z.origin.1),
                ship_name: ship.id.clone(),
                equipment: Vec::new(),
            };
            let Some(zi) = rooms.iter().position(|r| r.id == z.id) else { continue };
            let (cz, cv) = (centre_xz(&rooms[zi]), centre_xz(&room));
            let mut room = room;
            room.doors.push(DoorDef { connects_to: z.id.clone(), direction: compass(cz.0 - cv.0, cz.1 - cv.1).to_string() });
            rooms[zi].doors.push(DoorDef { connects_to: room.id.clone(), direction: compass(cv.0 - cz.0, cv.1 - cz.1).to_string() });
            rooms.push(room);
        }
    }
    rooms
}

/// Where each of the world's rooms is, worked out once when the ship loads (`load_ship_rooms`). Every move asks which room it is
/// in, and with every column of homes open the ship has 9,000 rooms, nearly all of them stretches of street.
#[derive(Default)]
pub struct RoomFinder {
    near: Near,
    by_id: HashMap<String, usize>,
    /// The explore quest's places (`is_quest_place`).
    places: Vec<usize>,
}

impl RoomFinder {
    pub fn of(rooms: &[ShipRoom]) -> Self {
        let mut by_id = HashMap::with_capacity(rooms.len());
        for (i, r) in rooms.iter().enumerate() {
            by_id.entry(r.id.clone()).or_insert(i);
        }
        Self {
            near: Near::of(rooms.iter().map(|r| [r.position[0], r.position[2], r.position[0] + r.size[0], r.position[2] + r.size[2]])),
            by_id,
            places: (0..rooms.len()).filter(|&i| is_quest_place(&rooms[i])).collect(),
        }
    }

    /// Room `id` of `rooms`, which these are.
    pub fn room<'a>(&self, rooms: &'a [ShipRoom], id: &str) -> Option<&'a ShipRoom> {
        self.by_id.get(id).map(|&i| &rooms[i])
    }
}

/// Which of `rooms` a point is in: the SMALLEST whose box holds it, so a point in the mess hall is in the mess hall, not
/// just in the Commons around it.
pub fn room_at(finder: &RoomFinder, rooms: &[ShipRoom], p: [f32; 3]) -> Option<usize> {
    let holds = |i: &usize| room_contains(&rooms[*i], p);
    let size = |i: usize| rooms[i].size.iter().product::<f32>();
    finder.near.around([p[0], p[2], p[0], p[2]]).into_iter().filter(holds).min_by(|a, b| size(*a).total_cmp(&size(*b)))
}

/// Where someone with no plot and no named spawn arrives: the ship's guest spot (the Commons,
/// `ShipStructure::guest_spawn`, at eye height), else the middle of the first room at standing height, else the old [0, 1, 0]
/// for a relay with no ship at all.
pub fn spawn_of(plots: &humanity_ship::ship_structure::ShipPlots, rooms: &[ShipRoom]) -> [f32; 3] {
    if let Some(g) = plots.guest_spawn {
        return [g.x, g.y, g.z];
    }
    rooms.first().map(|r| room_point(r, None)).unwrap_or([0.0, 1.0, 0.0])
}

/// Whether `room` is a way to the places and no place itself: a passage, a street.
pub fn is_way(room: &ShipRoom) -> bool {
    [humanity_ship::ship_structure::PASSAGE_PURPOSE, STREET_PURPOSE].contains(&room.room_type.as_str())
}

/// Whether the explore quest counts `room` as a place: every room of the ship but its passages
/// (2026-11-14: a zone whose purpose is "corridor", as Row Street's alleys were, is a way through and
/// no place, as the characters' map already had it) and its streets, which are the ways to the places
/// (2026-12-23: a street for every pair of the ring's rows is 35 of them, over a kilometre each way).
/// A room in several parts is one place, its first
/// part, and standing in any of them finds it (2026-12-23, `quest_step_at`). And of the ring's town centres it asks for Main
/// Street's alone: the others hold the same places.
pub fn is_quest_place(room: &ShipRoom) -> bool {
    !is_way(room) && whole_room(&room.id) == room.id && beside_main_street(room)
}

/// Whether `room` is none of a further town centre's (`ring_plots::centre_of`).
pub fn beside_main_street(room: &ShipRoom) -> bool {
    centre_of(&room.id).1.is_empty()
}

/// True when `p` lies inside `room`'s box (its faces included).
pub fn room_contains(room: &ShipRoom, p: [f32; 3]) -> bool {
    (0..3).all(|k| p[k] >= room.position[k] && p[k] <= room.position[k] + room.size[k])
}

/// The plot whose box holds `p`, if any: over its floor plan (x and z, edges included) and from a
/// metre under its floor up to its top. A figure over a plot but above its top is not on it (ship
/// homes increment 7); every point inside a plot's box, 3 m or 6 m, keeps the answer it had. The
/// one box rule of the build frames (crates/humanity-ship/src/build_frames.rs `box_holds`).
pub fn plot_at(plots: &[PlotArrival], p: [f32; 3]) -> Option<&PlotArrival> {
    use glam::Vec3;
    plots.iter().find(|pl| humanity_ship::build_frames::box_holds(Vec3::from(pl.origin), Vec3::from(pl.size), Vec3::from(p)))
}

/// A point of a room at standing height, from room-local (x, z) metres (None: its middle).
pub fn room_point(room: &ShipRoom, spot: Option<(f32, f32)>) -> [f32; 3] {
    let (x, z) = spot.unwrap_or((room.size[0] * 0.5, room.size[2] * 0.5));
    [room.position[0] + x, room.position[1] + STANDING_Y_M, room.position[2] + z]
}

impl GameWorld {
    /// Build the world's rooms from the ship file (see the top of this file); the ship file's
    /// id names the world (`ship_name`). The ship the relay loaded its plots from (the same
    /// `ShipStructure::ship_for_relay`), so the rooms and the plots can never disagree.
    pub(crate) fn load_ship_rooms(&mut self, ship: &ShipStructure) {
        self.rooms = Arc::new(shared_rooms(ship));
        self.room_finder = Arc::new(RoomFinder::of(&self.rooms));
        self.ship_name = ship.id.clone();
        let (streets, places): (Vec<&ShipRoom>, Vec<&ShipRoom>) = self.rooms.iter().partition(|r| r.room_type == STREET_PURPOSE);
        tracing::info!(
            "Game: the world is the ship {} with {} room(s): {} stretches of street, and {}",
            self.ship_name,
            self.rooms.len(),
            streets.len(),
            places.iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(", ")
        );
    }

    /// Room `id`.
    pub fn room(&self, id: &str) -> Option<&ShipRoom> {
        self.room_finder.room(&self.rooms, id)
    }

    /// The rooms someone arriving at `at` is told of (the welcome's `rooms`): every place beside Main Street, and the stretches of
    /// street and the further town centre's places in their view. All the streets of a full ring would be two megabytes for every person who joins.
    pub fn rooms_told(&self, at: [f32; 3]) -> Vec<&ShipRoom> {
        let m = self.rules.delivery.in_view_m;
        let near: std::collections::HashSet<usize> =
            humanity_core::round_the_ring::counted_both_ways(at.into(), m, self.round_m).flat_map(|p| self.room_finder.near.around([p.x - m, p.z - m, p.x + m, p.z + m])).collect();
        self.rooms.iter().enumerate().filter(|(i, r)| (r.room_type != STREET_PURPOSE && beside_main_street(r)) || near.contains(i)).map(|(_, r)| r).collect()
    }

    /// The room a point is in (`room_at`).
    pub fn room_for_position(&self, position: [f32; 3]) -> Option<RoomInfo> {
        room_at(&self.room_finder, &self.rooms, position).map(|i| self.room_info(&self.rooms[i]))
    }

    /// Where a guest arrives (`spawn_of`).
    pub(crate) fn default_spawn_position(&self) -> [f32; 3] {
        spawn_of(&self.ship_plots, &self.rooms)
    }

    /// The rooms the explore quest asks a player to visit (`is_quest_place`).
    fn quest_places(&self) -> impl Iterator<Item = &ShipRoom> + '_ {
        self.room_finder.places.iter().map(|&i| &self.rooms[i])
    }

    /// The explore quest a fresh player starts on (`spawn_player`): visit every room of the
    /// ship, then find your home. `start_room` (the room they spawn in, if any) counts as
    /// visited. The home step is added by `set_home_plot`, once the relay knows their plot.
    pub(crate) fn explore_quest(&self, start_room: Option<&str>) -> serde_json::Value {
        let places: Vec<serde_json::Value> = self.quest_places().map(|r| serde_json::json!({ "id": r.id, "name": r.name })).collect();
        let total = places.len();
        // A player who arrives in a passage has visited no place.
        let start = start_room.map(whole_room).filter(|id| self.quest_places().any(|r| r.id == *id));
        serde_json::json!({
            "id": "explore_ship",
            "title": "Find your bearings",
            "description": "Visit every shared place aboard the ship, then find your way back to your own home.",
            "visited": start.map(|r| vec![r.to_string()]).unwrap_or_default(),
            "places": places,
            "home_plot": null,
            "total_rooms": total,
            "complete": false,
            "reward": {
                "xp": 100,
                "reputation": 5,
                "message": "You know your way around the ship now, and your way home.",
            },
        })
    }

    /// Record the plot the relay holds for this player (None for a guest) on their entity
    /// (`home_plot`: id, origin, size) and, while their explore quest is unfinished, give it
    /// its "find your home" step, or take the step away from a guest. Called on every join
    /// (handle_game_join), so a plot handed out afresh or given back is what the quest reads.
    pub fn set_home_plot(&mut self, player_id: u64, plot: Option<&PlotArrival>) {
        if let Some(w) = self.walkers.get(&player_id) {
            let mut now = w.now();
            now.own_plot = plot.map(|p| (p.id.clone(), (glam::Vec3::from(p.origin), glam::Vec3::from(p.origin) + glam::Vec3::from(p.size))));
            // Their quest may ask for where they stand.
            now.somewhere = None;
        }
        let rooms = self.quest_places().count();
        let Some(e) = self.entities.get_mut(&player_id) else { return };
        let Some(obj) = e.components.as_object_mut() else { return };
        let plot_json = plot.map(|p| {
            serde_json::json!({
                "id": p.id,
                "origin": [p.origin.0, p.origin.1, p.origin.2],
                "size": [p.size.0, p.size.1, p.size.2],
            })
        });
        obj.insert("home_plot".to_string(), plot_json.unwrap_or(serde_json::Value::Null));
        let Some(q) = obj.get_mut("current_quest") else { return };
        if q.get("id").and_then(|v| v.as_str()) != Some("explore_ship") || q.get("complete").and_then(|v| v.as_bool()).unwrap_or(false) {
            return;
        }
        q["home_plot"] = plot.map(|p| serde_json::json!(p.id)).unwrap_or(serde_json::Value::Null);
        q["total_rooms"] = serde_json::json!(rooms + usize::from(plot.is_some()));
    }

    /// What a player's move to `position` did to their quest, and the greeting it earns: the
    /// first visit to a room counts (and its crew member says hello); once every room is
    /// visited, stepping onto their own plot finishes "find your home". Called by
    /// the crowd whenever they come into another place (crowd/mod.rs `after_steps`).
    pub fn quest_step_at(&mut self, player_id: u64, position: [f32; 3]) -> (Option<QuestProgress>, Option<(String, String)>) {
        if let Some(room) = self.room_for_position(position) {
            // A way through, or a further town centre's, is no place the quest asks for (`is_quest_place`). Every part of a room is
            // asked whose it is before its id loses its part, for the centre stands after that (`commons-green-part-2-avenue-15`).
            let theirs = centre_of(&room.id).1;
            let id = whole_room(&room.id);
            if !theirs.is_empty() || !self.quest_places().any(|r| r.id == id) {
                return (None, None);
            }
            let progress = self.record_room_visit(player_id, id);
            let greeting = if progress.is_some() { self.pick_room_greeting(id) } else { None };
            return (progress, greeting);
        }
        (self.record_home_found(player_id, position), None)
    }

    /// The "find your home" step: Some(progress) the first time the player stands on the plot
    /// their entity names (`home_plot`) after visiting every room on their explore quest.
    fn record_home_found(&mut self, player_id: u64, position: [f32; 3]) -> Option<QuestProgress> {
        let rooms: Vec<String> = self.quest_places().map(|r| r.id.clone()).collect();
        let e = self.entities.get_mut(&player_id)?;
        let plot = e.components.get("home_plot").filter(|p| !p.is_null())?.clone();
        let num = |v: &serde_json::Value, k: usize| v.get(k).and_then(|x| x.as_f64()).unwrap_or(f64::NAN) as f32;
        let (o, s) = (plot.get("origin")?, plot.get("size")?);
        let on_plot = position[0] >= num(o, 0) && position[0] <= num(o, 0) + num(s, 0) && position[2] >= num(o, 2) && position[2] <= num(o, 2) + num(s, 2);
        if !on_plot {
            return None;
        }
        let quest = e.components.get_mut("current_quest")?;
        if quest.get("id").and_then(|v| v.as_str()) != Some("explore_ship") || quest.get("complete").and_then(|v| v.as_bool()).unwrap_or(false) {
            return None;
        }
        let visited = quest.get_mut("visited")?.as_array_mut()?;
        let seen = |id: &str| visited.iter().any(|v| v.as_str() == Some(id));
        if seen(HOME_STEP) || !rooms.iter().all(|r| seen(r)) {
            return None;
        }
        visited.push(serde_json::json!(HOME_STEP));
        let visited_count = visited.len();
        let total = quest.get("total_rooms").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let complete = total > 0 && visited_count >= total;
        if complete {
            quest["complete"] = serde_json::Value::Bool(true);
        }
        let plot_id = plot.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        Some(QuestProgress {
            quest_id: "explore_ship".to_string(),
            step_id: HOME_STEP.to_string(),
            room_id: format!("plot:{plot_id}"),
            visited_count,
            total,
            complete,
        })
    }

    /// Upgrade the world the PREVIOUS code stored (`GameWorld::PREVIOUS_PERSIST_KEY`, the
    /// Pioneer's), once, at startup: called by `restore_from_db` when no world of this
    /// version is stored. True when there was one to upgrade.
    ///
    /// What carries over: every player in it is a ghost (no socket survives a restart), so
    /// each one's progress is written to `player_progress` exactly as a restore does for its
    /// own ghosts, and they rejoin with it (unless their row there is already AHEAD of it,
    /// see below); the world clock; and the entity-id high-water mark, so no id is handed out
    /// twice. What does not: everything the Pioneer built (its crew walking its rooms, which
    /// the game drew inside plot r0-32-0, and the furniture and windows of its rooms): the freshly
    /// built ship's crew, furniture and stores stay, their meal clocks started again from the
    /// carried clock (`restart_meal_clocks`: started at the fresh world's 0, a clock a day
    /// on had every eater overdue at once, all walking to eat on the first tick and in
    /// lockstep for good). The old row is then deleted and this world written in its place, so
    /// the upgrade runs once.
    ///
    /// A player whose `player_progress` row is already ahead of the old world's copy (more XP
    /// or more finished quests) keeps the row: that happens only when storing the upgraded world
    /// failed, the old row stayed, the player earned more on this code and the upgrade runs
    /// again at the next start.
    ///
    /// The old blob is read entity by entity (stored_world.rs), so one of a shape this code
    /// cannot read is skipped instead of stopping the relay.
    pub(crate) fn upgrade_previous_world(&mut self, db: &crate::relay::storage::Storage) -> bool {
        let old = match db.load_game_world(GameWorld::PREVIOUS_PERSIST_KEY) {
            Ok(Some(s)) => s,
            Ok(None) => return false,
            Err(e) => {
                tracing::warn!("Could not read the previous stored world: {e}");
                return false;
            }
        };
        let old = super::stored_world::StoredWorld::read(&old);
        let mut ghosts = 0usize;
        // What the Pioneer built is left; the ship's own crew and furniture stand instead.
        for e in old.entities.values().filter(|e| e.entity_type == "player") {
            let Some(owner) = e.owner.clone() else { continue };
            let (quest, completed, xp, rep) = progress_of(e);
            if let Ok(Some(row)) = db.load_player_progress(&owner) {
                if row.xp > xp || row.completed_quests.len() > completed.len() {
                    tracing::info!("Previous stored world: a player's saved progress is ahead of it (xp {} > {xp}, or more quests done); kept", row.xp);
                    ghosts += 1;
                    continue;
                }
            }
            if let Err(err) = db.save_player_progress(&owner, quest.as_deref(), &completed, xp, rep) {
                tracing::warn!("Could not keep a player's progress from the previous stored world: {err}");
            }
            ghosts += 1;
        }
        self.game_time = self.game_time.max(old.game_time);
        // The crew's meal clocks were started at the fresh world's clock (0): start them again
        // from the carried one, staggered (the review of increment 3, finding 2).
        self.restart_meal_clocks();
        self.next_entity_id = self.next_entity_id.max(old.next_entity_id);
        match self.save_to_db(db) {
            Ok(()) => {
                if let Err(e) = db.delete_game_world(GameWorld::PREVIOUS_PERSIST_KEY) {
                    tracing::warn!("Could not delete the previous stored world after upgrading it: {e}");
                }
            }
            Err(e) => tracing::warn!("Could not store the upgraded world ({e}); the previous one is kept and upgraded again next start"),
        }
        tracing::info!(
            "Game: upgraded the previous stored world (the Pioneer's) to the ship: kept the progress of {ghosts} player(s), the clock ({:.0} s) and the id mark ({})",
            self.game_time,
            self.next_entity_id
        );
        true
    }
}

/// What a crew member carries from a stored world into the one built from the files: its meal
/// clock, what it has eaten and missed, its home credit, and its place in its chore rotation.
/// Not its position, its walk in progress or its activity: those are where the OLD files put
/// it, and it starts again from its first site (`populate_ship_entities`).
const CREW_CARRIED: [&str; 6] = ["next_meal_at", "meals_eaten", "meals_at_home", "meals_missed", "home_meal_credit", "chores_done"];

impl GameWorld {
    /// Restore a stored world's SHIP-BUILT things (`ship_built`: the crew, furniture and food
    /// stores `populate_ship_entities` stands from the files) onto the ones this start built,
    /// and hand back every other stored entity (players, anything made at runtime) for
    /// `restore_from_db` to put back. Called with the clock already set to the stored one.
    ///
    /// The files can change between a save and the next start (an editor save of the ship, a
    /// refit of the mess hall, a moved chore spot), and a snapshot restored whole kept the
    /// store, the furniture and each crew member's walk where the OLD files put them, possibly
    /// in a wall or on someone's plot, for good: the plot and room checks run only when things
    /// are stood up (the review of increment 3, finding 10). So the freshly built ones stay,
    /// and only what changes about them carries over, matched by what names them: each store's
    /// stock by its `store_id` (kept to the store's capacity now), each crew member's
    /// `CREW_CARRIED` by its name. Furniture changes nothing at runtime. A crew member the
    /// snapshot does not know keeps the meal clock `restart_meal_clocks` gives it from the
    /// stored clock; a store or crew member the files no longer have is dropped.
    pub(crate) fn carry_over_ship_state(&mut self, stored: std::collections::HashMap<u64, GameEntity>) -> Vec<(u64, GameEntity)> {
        self.restart_meal_clocks();
        let mut rest = Vec::new();
        for (id, old) in stored {
            let c = &old.components;
            if !c.get("ship_built").and_then(|v| v.as_bool()).unwrap_or(false) {
                rest.push((id, old));
                continue;
            }
            if old.entity_type == "food_store" {
                let Some(sid) = c.get("store_id").and_then(|v| v.as_str()) else { continue };
                let Some(meals) = c.get("meals").and_then(|v| v.as_f64()).filter(|m| m.is_finite()) else { continue };
                let Some(e) = self.entities.values_mut().find(|e| e.entity_type == "food_store" && e.components.get("store_id").and_then(|v| v.as_str()) == Some(sid)) else { continue };
                let cap = e.components.get("capacity").and_then(|v| v.as_f64()).unwrap_or(f64::INFINITY);
                e.components["meals"] = serde_json::json!(meals.clamp(0.0, cap));
            } else if c.get("chore_agent").is_some() {
                let Some(name) = c.get("name").and_then(|v| v.as_str()) else { continue };
                let Some(e) = self.entities.values_mut().find(|e| e.components.get("chore_agent").is_some() && e.components.get("name").and_then(|v| v.as_str()) == Some(name)) else { continue };
                for k in CREW_CARRIED {
                    if let Some(v) = c.get(k) {
                        e.components[k] = v.clone();
                    }
                }
            }
        }
        rest
    }
}

/// A player entity's progress, as `GameWorld::extract_player_progress` reads it, from an
/// entity that is not in the world (the previous stored world's).
fn progress_of(e: &GameEntity) -> (Option<String>, Vec<String>, u64, u64) {
    let c = &e.components;
    let quest = c.get("current_quest").and_then(|q| q.get("id")).and_then(|v| v.as_str()).map(String::from);
    let completed = c
        .get("completed_quests")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let xp = c.get("xp").and_then(|v| v.as_u64()).unwrap_or(0);
    let rep = c.get("reputation").and_then(|v| v.as_u64()).unwrap_or(0);
    (quest, completed, xp, rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::ship_structure::ShipStructure;

    fn data() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The shipped ship file, as the relay loads it.
    fn ship() -> ShipStructure {
        ShipStructure::ship_for_relay(&data()).expect("the shipped ship file loads")
    }

    /// A fresh database that deletes itself when the storage is dropped (BUG-159). A test
    /// that reopens the file holds a `humanity_core::test_temp::db` guard itself instead.
    fn temp_db(tag: &str) -> crate::relay::storage::Storage {
        crate::relay::storage::Storage::open_temp(&format!("shipworld_{tag}"))
    }

    fn fmt3(p: [f32; 3]) -> String {
        format!("({:.1}, {:.1}, {:.1})", p[0], p[1], p[2])
    }

    /// THE WORLD IS BUILT FROM THE SHIP FILE: one room for every zone of it (its box, its
    /// label, its purpose) and one for every labelled volume in a zone's body, and no other.
    /// No room stands on a plot, and the world is named by the ship file's id.
    ///
    /// Seen red 2026-10-04 with the Pioneer put back through this code (the rooms read from
    /// data/ships/starter_fleet.ron, the previous chores each at its room's centre, the previous
    /// crew posted to the rooms of their old types): "the world's rooms are not the ship file's
    /// places / left: [\"bridge\", \"cargo\", \"engineering\", \"hydroponics\", \"medbay\",
    /// \"quarters\"] / right: [\"commons\", \"mess-hall\", \"street-1\"]".
    #[test]
    fn the_world_is_built_from_the_ship_file() {
        let ship = ship();
        let world = GameWorld::new();
        // Every shared place, and no home pod: each game builds its own under its plot.
        assert!(ship.zones.iter().all(|z| !z.is_home_pod()), "a home pod is a zone of the ship file");
        let mut want: Vec<String> = ship.zones.iter().map(|z| z.id.clone()).collect();
        for z in &ship.zones {
            want.extend(z.body.zones.iter().filter(|v| !v.label.trim().is_empty()).map(|v| v.id.clone()));
        }
        want.sort();
        let mut got: Vec<String> = world.rooms.iter().map(|r| r.id.clone()).collect();
        got.sort();
        assert_eq!(got, want, "the world's rooms are not the ship file's places");
        assert!(want.iter().any(|w| w == "mess-hall"), "the shipped Commons names its mess hall: {want:?}");
        assert_eq!(world.ship_name, ship.id, "the world is named by the ship file's id");
        for z in &ship.zones {
            let r = world.rooms.iter().find(|r| r.id == z.id).unwrap();
            assert_eq!(r.position, [z.origin.0, z.origin.1, z.origin.2], "{} stands where the ship file puts it", z.id);
            assert_eq!(r.size, [z.body.width, z.body.height, z.body.depth], "{} is the size of its zone", z.id);
            assert_eq!(r.room_type, z.purpose, "{} is of its zone's purpose", z.id);
        }
        let plots = &world.ship_plots.plots;
        assert!(plots.len() >= 2, "the shipped ship has plots");
        for r in world.rooms.iter() {
            for pl in plots {
                let apart = r.position[0] + r.size[0] <= pl.origin.0
                    || pl.origin.0 + pl.size.0 <= r.position[0]
                    || r.position[2] + r.size[2] <= pl.origin.2
                    || pl.origin.2 + pl.size.2 <= r.position[2];
                assert!(apart, "room {} overlaps plot {}", r.id, pl.id);
            }
        }
        // Doors. On the seed ship the Commons opened on First Street (south, +z), on plot r0-32-0's
        // corridor (west) and on its own mess hall; since 2026-12-18 (the generated ship) it opens
        // on its own street (west) and on its mess hall, that street joins Main Street (the spine),
        // and r0-32-0's door opens on r0-32-0's own street.
        let commons = world.room_by_id("commons").expect("a Commons");
        let street = ship.corridors.iter().find(|c| c.to_zone == "commons").map(|c| c.from_zone.clone()).expect("a street to the Commons");
        assert!(commons.exits.iter().any(|e| e.connects_to == street && e.direction == "west"), "{:?}", commons.exits);
        assert!(commons.exits.iter().any(|e| e.connects_to == "mess-hall"), "{:?}", commons.exits);
        let its_street = world.room_by_id(&street).expect("the Commons' street is a room");
        assert!(its_street.exits.iter().any(|e| e.connects_to == humanity_ship::ring_plots::SPINE_ID), "{street}: {:?}", its_street.exits);
        let p1 = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0");
        let p1_street = world.room_by_id(&p1.door.zone).expect("r0-32-0's street is a room");
        assert!(p1_street.exits.iter().any(|e| e.connects_to == "plot:r0-32-0"), "{}: {:?}", p1.door.zone, p1_street.exits);
    }

    /// A point is in the SMALLEST room holding it: the mess hall inside the Commons wins, the
    /// rest of the Commons is the Commons, and a home's floor is in no room.
    ///
    /// Seen red 2026-10-04 with the comparison reversed (the LARGEST room holding a point): "left:
    /// Some(\"commons\") / right: Some(\"mess-hall\")"; with the Pioneer put back through this code
    /// (the rooms read from data/ships/starter_fleet.ron, the previous chores each at its room's
    /// centre, the previous crew posted to the rooms of their old types): "left: None".
    #[test]
    fn a_point_is_in_the_smallest_room_holding_it() {
        let world = GameWorld::new();
        // Points read off the rooms since 2026-12-18 (the seed ship's literals before): `x` and `z`
        // in from a room's corner, at eye height.
        let at = |id: &str, x: f32, z: f32| {
            let r = world.rooms.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("the ship has {id}"));
            [r.position[0] + x, r.position[1] + 1.7, r.position[2] + z]
        };
        let ship = ship();
        let p1 = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0");
        assert_eq!(world.room_for_position(at("mess-hall", 15.0, 4.0)).map(|r| r.id).as_deref(), Some("mess-hall"));
        assert_eq!(world.room_for_position(at("commons", 25.0, 30.0)).map(|r| r.id).as_deref(), Some("commons"));
        assert_eq!(world.room_for_position(at(&p1.door.zone, 2.5, 17.0)).map(|r| r.id), Some(p1.door.zone.clone()));
        let door = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data(), Some("r0-32-0")).unwrap().home_spawn_world().unwrap();
        assert_eq!(world.room_for_position(door.to_array()).map(|r| r.id), None, "r0-32-0's door is in no room of the ship");
    }

    /// A zone of the shared ship: `w` x 4 m at (x, 0, 900), 3 m high, open along its edge from `a` to
    /// `b` (zone-local metres).
    fn open_zone(id: &str, purpose: &str, x: f32, w: f32, a: (f32, f32), b: (f32, f32)) -> humanity_ship::ship_structure::ShipZone {
        let text = format!(
            "(id: \"{id}\", purpose: \"{purpose}\", origin: ({x:?}, 0.0, 900.0), body: (width: {w:?}, depth: 4.0, height: 3.0, open_shell: [(a: {a:?}, b: {b:?})]))"
        );
        ron::from_str(&text).unwrap_or_else(|e| panic!("{text}: {e}"))
    }

    /// OPEN JOINS ARE EXITS (the batch critic, 2026-11-14): two zones that touch face to face, each
    /// open over the stretch they share (`open_span_joins`), join with no corridor, so the relay's
    /// room graph must list each as the other's exit, as the client's place list (humanity-systems
    /// quests::ShipPlaces) already does; otherwise game_look there says it has no way out. The ship
    /// had such zones from 2026-11-13 (Row Street, its five alleys and its green) until the draft
    /// homes went on 2026-12-11, so the test adds two of its own past the districts: a street and a
    /// green beside it, open along their shared face.
    ///
    /// Seen red 2026-11-14 on the room graph before the fix (corridors, plot doors and labelled
    /// volumes only): "row-green-1 has no exit to an alley: []" (the Row Street version of this test).
    #[test]
    fn open_joins_are_exits() {
        let mut ship = ship();
        ship.zones.push(open_zone("open-street", "street", 300.0, 4.0, (4.0, 0.0), (4.0, 4.0)));
        ship.zones.push(open_zone("open-green", "commons", 304.0, 6.0, (0.0, 0.0), (0.0, 4.0)));
        let rooms = shared_rooms(&ship);
        let exits = |id: &str| -> Vec<String> {
            rooms.iter().find(|r| r.id == id).map(|r| r.doors.iter().map(|d| d.connects_to.clone()).collect()).unwrap_or_default()
        };
        let green = exits("open-green");
        assert!(green.iter().any(|c| c == "open-street"), "open-green has no exit to the street beside it: {green:?}");
        let street = exits("open-street");
        assert!(street.iter().any(|c| c == "open-green"), "open-street has no exit to the green beside it: {street:?}");
        for r in &rooms {
            let mut seen = std::collections::HashSet::new();
            for d in &r.doors {
                assert!(seen.insert(d.connects_to.clone()), "{} lists its exit to {} twice", r.id, d.connects_to);
            }
        }
    }

    /// A FIGURE ABOVE A PLOT'S TOP IS NOT ON IT (ship homes increment 7): the relay's `plot_at`
    /// takes the plot's box, so a figure 6.5 m over r0-32-0 (a 6 m homestead plot) stands on no plot;
    /// one at its door, on its upper floor at eye height (4.7 m) and jumping there (5.9 m) is on
    /// r0-32-0; over a 3 m plot (the seed ship's cabin plot c1 until 2026-12-18, one made by hand
    /// since), 3.5 m up is on none. The same rule as the build frames
    /// (crates/humanity-ship/src/build_frames.rs `box_holds`). Since 2026-12-18 the points over r0-32-0
    /// fit the generated ship's 21 x 34 m plot.
    ///
    /// Seen red 2026-10-20 with `plot_at` across the floor only: "a figure 6.5 m over p1 is on
    /// Some(\"r0-32-0\")".
    #[test]
    fn a_figure_above_a_plots_top_is_not_on_it() {
        let world = GameWorld::new();
        let mut plots = world.ship_plots.plots.clone();
        // Past the ship's aft end, where no home of any column is.
        plots.push(humanity_ship::ship_structure::PlotArrival { turned: false, id: "low".into(), kind: "homestead".into(), origin: (20_000.0, 0.0, 900.0), size: (6.0, 3.0, 4.0) });
        let on = |p: [f32; 3]| plot_at(&plots, p).map(|pl| pl.id.clone());
        let p1 = plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0").clone();
        assert_eq!(p1.size.1, 6.0, "r0-32-0 is a 6 m homestead plot");
        let over = |y: f32| [p1.origin.0 + 10.0, y, p1.origin.2 + 20.0];
        let door = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data(), Some("r0-32-0")).unwrap().home_spawn_world().unwrap();
        let v = on(over(6.5));
        assert_eq!(v, None, "a figure 6.5 m over r0-32-0 is on {v:?}");
        for (what, p) in [("at its door", door.to_array()), ("on its upper floor", over(4.7)), ("jumping there", over(5.9))] {
            assert_eq!(on(p).as_deref(), Some("r0-32-0"), "{what}");
        }
        assert_eq!(on([20_002.0, 3.5, 902.0]), None, "over a 3 m plot's top");
        assert_eq!(on([20_002.0, 1.7, 902.0]).as_deref(), Some("low"), "on a 3 m plot");
    }

    /// NO CHORE TARGET LIES INSIDE A PLOT BOX (the design's proof for increment 3), read from
    /// the shipped chores file itself, before `load_chores` filters anything (it drops a chore
    /// that stands on a plot, which would hide one here): every chore's site is in its own
    /// place and on no plot, and every chore loaded. The crew's starting spots and the food
    /// stores, and everything else the world stands up, too.
    ///
    /// Seen red 2026-10-04 with the Pioneer put back through this code (the rooms read from
    /// data/ships/starter_fleet.ron, the previous chores each at its room's centre, the previous
    /// crew posted to the rooms of their old types): "chore helm_diagnostics's site (3.0, 5.0, 2.5)
    /// is on plot p1".
    #[test]
    fn no_chore_target_lies_inside_a_plot_box() {
        let world = GameWorld::new();
        let text = std::fs::read_to_string(data().join("npc/chores.ron")).expect("chores.ron");
        let chores: Vec<super::super::game_state::ChoreDef> = ron::from_str(&text).expect("chores.ron parses");
        assert!(!chores.is_empty());
        let plots = &world.ship_plots.plots;
        for c in &chores {
            let room = world.rooms.iter().find(|r| r.id == c.place).unwrap_or_else(|| panic!("chore {} names unknown place {}", c.id, c.place));
            let site = room_point(room, Some(c.spot));
            assert!(room_contains(room, site), "chore {}'s site {} is outside {}", c.id, fmt3(site), c.place);
            if let Some(p) = plot_at(plots, site) {
                panic!("chore {}'s site {} is on plot {}", c.id, fmt3(site), p.id);
            }
        }
        assert_eq!(world.chores.len(), chores.len(), "load_chores dropped a shipped chore");
        for (id, e) in &world.entities {
            if let Some(p) = plot_at(plots, e.position) {
                panic!("entity {id} ({}) stands on plot {} at {}", e.entity_type, p.id, fmt3(e.position));
            }
        }
    }

    /// NO CREW FIGURE IS EVER ON A PLOT, and the crew stay in the Commons: two REAL hours of
    /// ticks at the Simplified 72x, set here (six game days; a new world keeps real time since
    /// 2026-10-04, where a meal every 15 game minutes comes every 15 real minutes) with a meal
    /// due every 15 game minutes, so every eater goes to its seat in the mess hall between
    /// almost every two chores, every crew position after every second and every position the
    /// relay sends the games (`game_npc_update`), on no plot and inside the Commons' box. (The
    /// crew walk and work in real seconds; only the meal clock is game time.)
    ///
    /// Seen red 2026-10-04 with the Pioneer put back through this code (the rooms read from
    /// data/ships/starter_fleet.ron, the previous chores each at its room's centre, the previous
    /// crew posted to the rooms of their old types): "crew Chief Tan at (3.9, 1.0, 17.0) is on plot
    /// p1 (t 0.2 s)".
    #[test]
    fn no_crew_figure_is_ever_on_a_plot() {
        let mut world = GameWorld::new();
        super::super::ship_stores::at_simplified_speed(&mut world);
        super::super::ship_stores::meals_every(&mut world, 0.25);
        // The Commons' box from the ship file itself, not from the world's rooms, so a world built
        // from anything else is judged against the ship the games draw.
        let commons = shared_rooms(&ship()).into_iter().find(|r| r.id == "commons").expect("the ship file has a Commons");
        let plots = world.ship_plots.plots.clone();
        let crew: Vec<u64> = world.entities.iter().filter(|(_, e)| e.components.get("chore_agent").is_some()).map(|(id, _)| *id).collect();
        assert!(crew.len() >= 5, "the shipped crew stand in the world: {}", crew.len());
        for step in 0..(2 * 3600 * 4) {
            for ev in world.tick(0.25) {
                if let Some(p) = plot_at(&plots, ev.position) {
                    panic!("crew {} sent at {} is on plot {} (t {:.1} s)", ev.name, fmt3(ev.position), p.id, world.game_time);
                }
                assert!(room_contains(&commons, ev.position), "crew {} sent at {} is outside the Commons", ev.name, fmt3(ev.position));
            }
            if step % 4 == 0 {
                for id in &crew {
                    let e = &world.entities[id];
                    let name = e.components["name"].as_str().unwrap_or("?");
                    if let Some(p) = plot_at(&plots, e.position) {
                        panic!("crew {name} at {} is on plot {} (t {:.1} s)", fmt3(e.position), p.id, world.game_time);
                    }
                    assert!(room_contains(&commons, e.position), "crew {name} at {} is outside the Commons", fmt3(e.position));
                }
            }
        }
        let meals: u64 = crew.iter().map(|id| world.entities[id].components.get("meals_eaten").and_then(|v| v.as_u64()).unwrap_or(0)).sum();
        assert!(meals >= 10, "the crew walked to their meals and back ({meals} eaten in two hours)");
    }

    /// The walls of the shipped ship as everyone walks against them (the rig's own list,
    /// `wall_collision::everyones_walls`, with the home on its default plot).
    fn walls() -> Vec<humanity_ship::wall_collision::WallSegment> {
        let ship = ShipStructure::load_and_assemble_shipped(&data(), None).expect("the shipped ship assembles");
        humanity_ship::wall_collision::everyones_walls(&ship)
    }

    /// Closest distance between two segments on the floor (x, z); 0 when they cross.
    fn seg_dist(p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
        let cross = |o: (f32, f32), u: (f32, f32), v: (f32, f32)| (u.0 - o.0) * (v.1 - o.1) - (u.1 - o.1) * (v.0 - o.0);
        let (d1, d2, d3, d4) = (cross(a, b, p), cross(a, b, q), cross(p, q, a), cross(p, q, b));
        if ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0)) {
            return 0.0;
        }
        let pt = |x: (f32, f32), s: (f32, f32), e: (f32, f32)| {
            let (dx, dz) = (e.0 - s.0, e.1 - s.1);
            let l2 = dx * dx + dz * dz;
            let t = if l2 < 1e-9 { 0.0 } else { (((x.0 - s.0) * dx + (x.1 - s.1) * dz) / l2).clamp(0.0, 1.0) };
            ((x.0 - s.0 - dx * t).powi(2) + (x.1 - s.1 - dz * t).powi(2)).sqrt()
        };
        pt(p, a, b).min(pt(q, a, b)).min(pt(a, p, q)).min(pt(b, p, q))
    }

    /// EVERY CREW WALK BETWEEN ITS SITES IS CLEAR OF WALLS: the crew walk in straight lines
    /// (no pathfinding yet), so every pair of sites one crew member goes between (its role's
    /// chores, and its meal when it eats) must have no wall across it, with a body's width
    /// (0.3 m) of room either side. Walls are everyone's (the rig's list).
    ///
    /// Seen red 2026-10-04 with Chief Tan's air-handler readings moved to the Commons' middle (17,
    /// 27.5), where the Pioneer-era rule (a room's centre) would stand them: "Chief Tan walks from
    /// air_handler_readings (82.0, 1.0, 47.5) to kitchen_vent_service (89.0, 1.0, 26.0) through the
    /// wall (83.9, 41.0)-(85.0, 41.0)".
    #[test]
    fn every_crew_walk_between_its_sites_is_clear_of_walls() {
        let world = GameWorld::new();
        let walls = walls();
        assert!(walls.len() > 20, "the ship's walls are known: {}", walls.len());
        for e in world.entities.values().filter(|e| e.components.get("chore_agent").is_some()) {
            let name = e.components["name"].as_str().unwrap_or("?");
            let role = e.components["role"].as_str().unwrap_or("");
            let eats = e.components.get("eats").and_then(|v| v.as_bool()).unwrap_or(false);
            let sites: Vec<(&str, [f32; 3])> = world
                .chores
                .iter()
                .filter(|c| (c.roles.is_empty() || c.roles.iter().any(|r| r == role)) && (!c.meal || eats))
                .map(|c| (c.id.as_str(), world.chore_site_of(c).expect("a valid site")))
                .collect();
            assert!(sites.len() >= 2, "{name} has at least two sites: {sites:?}");
            for (i, (ia, a)) in sites.iter().enumerate() {
                for (ib, b) in sites.iter().skip(i + 1) {
                    for w in &walls {
                        let d = seg_dist((a[0], a[2]), (b[0], b[2]), w.a, w.b);
                        assert!(
                            d > w.half_thickness + 0.3,
                            "{name} walks from {ia} {} to {ib} {} through the wall ({:.1}, {:.1})-({:.1}, {:.1})",
                            fmt3(*a),
                            fmt3(*b),
                            w.a.0,
                            w.a.1,
                            w.b.0,
                            w.b.1
                        );
                    }
                }
            }
        }
    }

    /// EVERY CREW WALK IS CLEAR OF THE SHIP'S FURNITURE (ship homes increment 6, lane 1A): the
    /// crew walk in straight lines between their sites (as above), and since increment 6 the
    /// mess hall has tables, chairs and a serving counter and the Commons a recreation room
    /// (data/machines/ship.ron). Machines do not collide, so a table across a walk would be walked
    /// through; every walk keeps 0.5 m from every piece of Furniture there, its footprint turned
    /// with its rotation, in ship metres.
    ///
    /// Seen red 2026-10-12 with the second mess hall table moved onto the maintenance hand's walk
    /// along z 4 (Commons-local (10, 4) for (10, 1.75)): "CB-7 walks from restock_stores (68.0,
    /// 1.0, 24.0) to wipe_tables (76.0, 1.0, 24.0) 0.00 m from mess_table_2, within 0.5 m".
    #[test]
    fn every_crew_walk_is_clear_of_the_ships_furniture() {
        let world = GameWorld::new();
        let ship = ship();
        let rows = humanity_ship::machines::MachineHome::load_file(&data().join("machines/ship.ron")).expect("ship.ron parses");
        // Each Furniture row's footprint, ship metres: (id, min x, min z, max x, max z).
        let furniture: Vec<(String, (f32, f32), (f32, f32))> = rows
            .all_instances()
            .into_iter()
            .filter(|i| rows.catalog.get(&i.machine).is_some_and(|d| d.category == "Furniture"))
            .map(|i| {
                let size = rows.catalog[&i.machine].size;
                let turned = (i.rotation.rem_euclid(180.0) - 90.0).abs() < 1.0;
                let (w, d) = if turned { (size.2, size.0) } else { (size.0, size.2) };
                let z = ship.zones.iter().find(|z| z.id == i.zone).unwrap_or_else(|| panic!("{} stands in zone {}, which is not a zone", i.id, i.zone));
                let (cx, cz) = (z.origin.0 + i.offset.0, z.origin.2 + i.offset.2);
                (i.id, (cx - w * 0.5, cz - d * 0.5), (cx + w * 0.5, cz + d * 0.5))
            })
            .collect();
        assert!(furniture.len() >= 20, "the mess halls' and the recreation room's furniture: {}", furniture.len());
        // Closest distance from a walk to a footprint: 0 when the walk enters it.
        let to_box = |a: (f32, f32), b: (f32, f32), lo: (f32, f32), hi: (f32, f32)| {
            let inside = |p: (f32, f32)| p.0 >= lo.0 && p.0 <= hi.0 && p.1 >= lo.1 && p.1 <= hi.1;
            if inside(a) || inside(b) {
                return 0.0;
            }
            let corners = [(lo.0, lo.1), (hi.0, lo.1), (hi.0, hi.1), (lo.0, hi.1)];
            (0..4).map(|k| seg_dist(a, b, corners[k], corners[(k + 1) % 4])).fold(f32::INFINITY, f32::min)
        };
        let mut walks = 0usize;
        for e in world.entities.values().filter(|e| e.components.get("chore_agent").is_some()) {
            let name = e.components["name"].as_str().unwrap_or("?");
            let role = e.components["role"].as_str().unwrap_or("");
            let eats = e.components.get("eats").and_then(|v| v.as_bool()).unwrap_or(false);
            let sites: Vec<(&str, [f32; 3])> = world
                .chores
                .iter()
                .filter(|c| (c.roles.is_empty() || c.roles.iter().any(|r| r == role)) && (!c.meal || eats))
                .map(|c| (c.id.as_str(), world.chore_site_of(c).expect("a valid site")))
                .collect();
            for (i, (ia, a)) in sites.iter().enumerate() {
                for (ib, b) in sites.iter().skip(i + 1) {
                    walks += 1;
                    for (id, lo, hi) in &furniture {
                        let d = to_box((a[0], a[2]), (b[0], b[2]), *lo, *hi);
                        assert!(d >= 0.5, "{name} walks from {ia} {} to {ib} {} {d:.2} m from {id}, within 0.5 m", fmt3(*a), fmt3(*b));
                    }
                }
            }
        }
        assert!(walks >= 20, "the crew's walks were checked: {walks}");
    }

    /// EVERY ROOM OF THE SHIP HAS A FLOOR OF ITS OWN (ship homes increment 6, lane 1A): the
    /// explore quest asks a player to visit every room (`explore_quest`), and a point is in the
    /// SMALLEST room holding it (`room_for_position`), so a zone wholly divided into labelled
    /// volumes could never be visited and the quest never finished. Every room has somewhere a
    /// person stands in it and in no smaller room. (The plan drew the cabin block's hall as a
    /// volume `cabin-block-1` filling its zone beside the washroom; the hall is the zone's own
    /// floor instead.)
    ///
    /// Seen red 2026-10-12 with the hall volume put back in the ship file (`cabin-block-1`, local
    /// z 0..40 of `cabins-1`, beside the washroom's 40..48): "the room cabins-1 (Cabin Block A) has
    /// no floor of its own: every point of it is in a smaller room, so the explore quest can never
    /// be finished".
    #[test]
    fn every_room_of_the_ship_has_a_floor_of_its_own() {
        let world = GameWorld::new();
        for r in world.rooms.iter() {
            let step = 0.25_f32;
            let (nx, nz) = ((r.size[0] / step) as usize, (r.size[2] / step) as usize);
            let own = (0..=nx).flat_map(|i| (0..=nz).map(move |k| (i, k))).any(|(i, k)| {
                let p = [r.position[0] + i as f32 * step, r.position[1] + STANDING_Y_M, r.position[2] + k as f32 * step];
                world.room_for_position(p).is_some_and(|got| got.id == r.id)
            });
            assert!(own, "the room {} ({}) has no floor of its own: every point of it is in a smaller room, so the explore quest can never be finished", r.id, r.name);
        }
    }

    /// AN OLD STORED WORLD UPGRADES: a database holding the world the PREVIOUS code stored
    /// (the Pioneer's, `game_world_snapshot_v9`) opens on this code without trouble, and its
    /// world becomes the ship's: the players' progress is kept (written to player_progress, as
    /// a restore does for its own ghosts), the clock and the id mark carry over, nothing the
    /// Pioneer built survives (no entity of a Pioneer room, none on a plot), the old row is
    /// deleted and this version's written, and the next start restores that one.
    ///
    /// tests/fixtures/relay/pioneer_world_v9.json is EXACTLY what the previous code wrote,
    /// unedited: produced 2026-10-04 on 1297cde96 (v0.1451.0) by `GameWorld::new()`, a player
    /// "e11e0001" spawned in the Crew Quarters and moved to (4, 5, 12), a visit to the bridge,
    /// 30 s of ticks, then `save_to_db`, and the stored blob copied out.
    ///
    /// Seen red 2026-10-04 with restore_from_db returning false when no world of this version is
    /// stored (no upgrade): "the previous world's player kept no progress"; with the Pioneer put
    /// back through this code (the rooms read from data/ships/starter_fleet.ron, the previous
    /// chores each at its room's centre, the previous crew posted to the rooms of their old types):
    /// "entity 3 (engineer) still names the Pioneer's engineering".
    #[test]
    fn an_old_stored_world_upgrades_to_the_ship() {
        let path = humanity_core::test_temp::db("shipworld_upgrade");
        let db = crate::relay::storage::Storage::open(&path).expect("open test db");
        let blob = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/pioneer_world_v9.json"));
        let old: serde_json::Value = serde_json::from_str(blob).expect("the fixture parses");
        let old_time = old["game_time"].as_f64().unwrap();
        let old_next = old["next_entity_id"].as_u64().unwrap();
        db.save_game_world(GameWorld::PREVIOUS_PERSIST_KEY, blob, old_time, old_next).expect("store the old world");
        drop(db);

        // The relay starts on that database (Storage::open runs every migration on it).
        let db = crate::relay::storage::Storage::open(&path).expect("a database holding the Pioneer's world opens");
        let mut world = GameWorld::new();
        let upgraded = world.restore_from_db(&db);
        let progress = db.load_player_progress("e11e0001").expect("progress query");
        let progress = progress.expect("the previous world's player kept no progress");
        assert!(upgraded, "the old world was found and upgraded");
        assert_eq!(progress.current_quest.as_deref(), Some("explore_ship"), "their quest carried over");
        assert!((world.game_time - old_time).abs() < 1e-6, "the clock carried over: {} vs {old_time}", world.game_time);
        assert!(world.next_entity_id >= old_next, "the id mark carried over: {} < {old_next}", world.next_entity_id);
        let pioneer = ["bridge", "quarters", "medbay", "cargo", "engineering", "hydroponics"];
        for (id, e) in &world.entities {
            let room = e.components.get("room_id").and_then(|v| v.as_str()).unwrap_or("");
            assert!(!pioneer.contains(&room), "entity {id} ({}) still names the Pioneer's {room}", e.entity_type);
            assert!(plot_at(&world.ship_plots.plots, e.position).is_none(), "entity {id} ({}) stands on a plot at {}", e.entity_type, fmt3(e.position));
            assert_ne!(e.entity_type, "player", "a ghost player came back into the world");
        }
        assert!(world.entities.values().any(|e| e.entity_type == "food_store"), "the ship's stores stand in the upgraded world");
        // This fixture's clock is 30 s, under one meal interval, so this cannot fail here; the
        // fixture of `an_old_stored_world_keeps_earned_progress` (a day and a half) is where
        // it can.
        meal_clocks_staggered(&world).unwrap();
        assert!(db.load_game_world(GameWorld::PREVIOUS_PERSIST_KEY).unwrap().is_none(), "the old world was deleted after the upgrade");
        assert!(db.load_game_world(GameWorld::PERSIST_KEY).unwrap().is_some(), "the upgraded world was stored");

        // The next start restores this version's world, crew and all.
        let mut again = GameWorld::new();
        assert!(again.restore_from_db(&db), "the upgraded world restores");
        let crew: Vec<&str> = again.entities.values().filter(|e| e.components.get("chore_agent").is_some()).filter_map(|e| e.components["room_id"].as_str()).collect();
        assert!(!crew.is_empty() && crew.iter().all(|r| !pioneer.contains(r)), "the restored crew are the ship's: {crew:?}");
    }

    /// A stored world of the previous version that is not JSON at all upgrades too: only its
    /// clock and id mark (its row's own columns) carry over, and the relay starts.
    ///
    /// Seen red 2026-10-04 with restore_from_db returning false when no world of this version
    /// is stored: "assertion failed: world.restore_from_db(&db)".
    #[test]
    fn an_unreadable_old_world_still_upgrades() {
        let db = temp_db("upgrade_bad");
        db.save_game_world(GameWorld::PREVIOUS_PERSIST_KEY, "{ not json", 12.5, 400).unwrap();
        let mut world = GameWorld::new();
        assert!(world.restore_from_db(&db));
        assert!((world.game_time - 12.5).abs() < 1e-9, "the row's clock: {}", world.game_time);
        assert!(world.next_entity_id >= 400, "the row's id mark: {}", world.next_entity_id);
        assert!(db.load_game_world(GameWorld::PREVIOUS_PERSIST_KEY).unwrap().is_none());
    }

    /// Every crew member who eats has its next meal still to come, and no two at the same moment
    /// (the stagger `GameWorld::restart_meal_clocks` gives them), else why not.
    fn meal_clocks_staggered(world: &GameWorld) -> Result<(), String> {
        let mut at: Vec<(String, f64)> = world
            .entities
            .values()
            .filter(|e| e.components.get("eats").and_then(|v| v.as_bool()) == Some(true))
            .map(|e| (e.components["name"].as_str().unwrap_or("?").to_string(), e.components["next_meal_at"].as_f64().unwrap_or(f64::NAN)))
            .collect();
        if at.len() < 2 {
            return Err(format!("only {} eater(s) in the world", at.len()));
        }
        at.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let now = world.game_time;
        let overdue: Vec<&(String, f64)> = at.iter().filter(|(_, t)| !(*t > now)).collect();
        if !overdue.is_empty() {
            return Err(format!("{} of {} eaters' meals are already due at {now:.0} s: {overdue:?}", overdue.len(), at.len()));
        }
        for w in at.windows(2) {
            if w[1].1 - w[0].1 < 1.0 {
                return Err(format!("{} and {} are due to eat at the same moment ({:.0} s)", w[0].0, w[1].0, w[0].1));
            }
        }
        Ok(())
    }

    /// AN OLD STORED WORLD KEEPS EARNED PROGRESS (the review of increment 3, finding 3), and its
    /// crew keep their meal stagger (finding 2). The first upgrade fixture's only player had
    /// earned nothing, so a progress_of that dropped XP, reputation or the finished quests passed
    /// it; and its clock was 30 s, so it could not show the crew's meal clocks left at the fresh
    /// world's 0 while the clock jumped to the old world's (every eater overdue, all five
    /// walking to the mess hall on the first tick and eating in lockstep for good).
    ///
    /// tests/fixtures/relay/pioneer_world_v9_progress.json is EXACTLY what the code live on the
    /// server stored (main at 13affbd52, v0.1452.1: the same snapshot shape as 1297cde96 under
    /// the same key, with the 72x clock): `GameWorld::new()`, a player "e11e0007" spawned in
    /// the Crew Quarters who visited every room (explore_ship complete), `apply_quest_reward`
    /// and `chain_next_quest` (xp 100, reputation 5, completed ["explore_ship"], now on
    /// meet_the_crew), 30 real minutes of 20 Hz ticks (the clock at 129,600 s, a day and a
    /// half), then `save_to_db` and the stored blob copied out unedited.
    ///
    /// Seen red 2026-10-04 before the upgrade restarted the meal clocks: "5 of 5 eaters' meals
    /// are already due at 129600 s"; and, with progress_of zeroing xp (a deliberate break, put
    /// back): "the xp they earned carried over / left: 0 / right: 100".
    #[test]
    fn an_old_stored_world_keeps_earned_progress() {
        let path = humanity_core::test_temp::db("shipworld_upgrade_progress");
        let db = crate::relay::storage::Storage::open(&path).expect("open test db");
        let blob = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/pioneer_world_v9_progress.json"));
        let old: serde_json::Value = serde_json::from_str(blob).expect("the fixture parses");
        let old_time = old["game_time"].as_f64().unwrap();
        assert!(old_time > 86_400.0, "the fixture's clock is past a day: {old_time}");
        db.save_game_world(GameWorld::PREVIOUS_PERSIST_KEY, blob, old_time, old["next_entity_id"].as_u64().unwrap()).unwrap();
        drop(db);
        let db = crate::relay::storage::Storage::open(&path).expect("the database opens");
        let mut world = GameWorld::new();
        assert!(world.restore_from_db(&db), "the old world was found and upgraded");

        let p = db.load_player_progress("e11e0007").unwrap().expect("the previous world's player kept no progress");
        assert_eq!(p.xp, 100, "the xp they earned carried over");
        assert_eq!(p.reputation, 5, "the reputation they earned carried over");
        assert_eq!(p.completed_quests, vec!["explore_ship".to_string()], "the quest they finished carried over");
        assert_eq!(p.current_quest.as_deref(), Some("meet_the_crew"), "the quest they were on carried over");
        meal_clocks_staggered(&world).unwrap();

        // Their next join re-seeds them onto meet_the_crew with what they earned (the join's
        // own path, msg_handlers.rs handle_game_join).
        let id = world.spawn_player("e11e0007", [0.0, 1.0, 0.0]);
        world.seed_player_progress(id, p.current_quest.as_deref(), &p.completed_quests, p.xp, p.reputation);
        let c = &world.entities[&id].components;
        assert_eq!(c["current_quest"]["id"], "meet_the_crew", "{}", c["current_quest"]);
        assert_eq!((c["xp"].as_u64(), c["reputation"].as_u64()), (Some(100), Some(5)));
        assert_eq!(c["completed_quests"], serde_json::json!(["explore_ship"]));
    }

    /// AN UPGRADE NEVER WRITES OLDER PROGRESS OVER NEWER (the review of increment 3, finding 3's
    /// related edge). If storing the upgraded world fails, the old world stays and is upgraded
    /// again at the next start, by which time the player may have earned more (saved to
    /// player_progress as they go). Their row is then ahead of the old world's copy and keeps.
    ///
    /// Seen red 2026-10-04 with the upgrade writing every old player's progress whatever the row
    /// held: "a second upgrade put the old world's progress over what they earned since / left:
    /// 100 / right: 300".
    #[test]
    fn an_upgrade_never_writes_older_progress_over_newer() {
        let db = temp_db("upgrade_newer");
        let blob = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/pioneer_world_v9_progress.json"));
        let old: serde_json::Value = serde_json::from_str(blob).unwrap();
        db.save_game_world(GameWorld::PREVIOUS_PERSIST_KEY, blob, old["game_time"].as_f64().unwrap(), old["next_entity_id"].as_u64().unwrap()).unwrap();
        let done = vec!["explore_ship".to_string(), "meet_the_crew".to_string()];
        db.save_player_progress("e11e0007", Some("survey_storage"), &done, 300, 15).unwrap();
        let mut world = GameWorld::new();
        assert!(world.restore_from_db(&db));
        let p = db.load_player_progress("e11e0007").unwrap().unwrap();
        assert_eq!(p.xp, 300, "a second upgrade put the old world's progress over what they earned since");
        assert_eq!(p.current_quest.as_deref(), Some("survey_storage"));
        assert_eq!(p.completed_quests, done);
    }

    /// NO TWO CREW STAND ON ONE SPOT (the review of increment 3, finding 9): every chore site is
    /// at least a metre from every other, and every crew member who eats has a seat of its own
    /// in the mess hall. Two crew at one spot are drawn as one fused figure; the whole crew
    /// once had one meal spot, so any two eating at once fused.
    ///
    /// Seen red 2026-10-04 with the shipped files before this: "notice_board and
    /// garden_pump_check stand 0.00 m apart at (90.0, 1.0, 33.0)"; then, with those two apart
    /// and the one shared meal put back: "Crewmate Nia and Dr. Kel eat at the same seat (94.0,
    /// 1.0, 24.5)".
    #[test]
    fn no_two_crew_stand_on_one_spot() {
        let world = GameWorld::new();
        let sites: Vec<(&str, [f32; 3])> = world.chores.iter().map(|c| (c.id.as_str(), world.chore_site_of(c).unwrap())).collect();
        for (i, (a, pa)) in sites.iter().enumerate() {
            for (b, pb) in sites.iter().skip(i + 1) {
                let d = ((pa[0] - pb[0]).powi(2) + (pa[2] - pb[2]).powi(2)).sqrt();
                assert!(d >= 1.0, "{a} and {b} stand {d:.2} m apart at {}", fmt3(*pa));
            }
        }
        let mut seats: Vec<(String, [f32; 3])> = Vec::new();
        for e in world.entities.values().filter(|e| e.components.get("eats").and_then(|v| v.as_bool()) == Some(true)) {
            let name = e.components["name"].as_str().unwrap_or("?").to_string();
            let role = e.components["role"].as_str().unwrap_or("");
            let meal = world.meal_chore_for(role).unwrap_or_else(|| panic!("{name} eats but has no meal chore"));
            let seat = world.chore_site_of(&world.chores[meal]).unwrap();
            if let Some((other, _)) = seats.iter().find(|(_, s)| ((s[0] - seat[0]).powi(2) + (s[2] - seat[2]).powi(2)).sqrt() < 1.0) {
                let (first, second) = if *other < name { (other.clone(), name.clone()) } else { (name.clone(), other.clone()) };
                panic!("{first} and {second} eat at the same seat {}", fmt3(seat));
            }
            seats.push((name, seat));
        }
        assert!(seats.len() >= 5, "the shipped crew's eaters: {}", seats.len());
    }

    /// A STORED WORLD STANDS THE SHIP-BUILT THINGS WHERE THE FILES PUT THEM (the review of
    /// increment 3, finding 10). After the first save every restart restores the world from its
    /// snapshot, but the ship file, the chores and the stores file can change between (an
    /// editor save, a refit of the mess hall): a snapshot taken whole would keep the store, the
    /// furniture and each crew member's walk where the OLD files put them, possibly in a wall
    /// or on someone's plot, for good. So the crew, furniture and stores are built from the
    /// files at every start and only what CHANGES about them carries over: each store's stock,
    /// each crew member's meal clock, meals and place in its chore rotation.
    ///
    /// A snapshot is saved, then edited the way an old ship file would have left it (the store,
    /// a piece of furniture and a crew member on plot r0-32-0, that crew member's walk headed
    /// there), and restored.
    ///
    /// Seen red 2026-10-04 with the snapshot restored whole: "notice_board stands on plot p1 at
    /// (10.0, 1.0, 10.0)" (the piece of furniture the edit moved).
    #[test]
    fn a_stored_world_stands_the_ship_built_things_where_the_files_put_them() {
        let db = temp_db("restore_rebuild");
        let mut world = GameWorld::new();
        // At 72x, so five real minutes hold meals (at a new world's 1x they would hold none).
        super::super::ship_stores::at_simplified_speed(&mut world);
        super::super::ship_stores::meals_every(&mut world, 1.0);
        for _ in 0..(20 * 60 * 5) {
            world.tick(0.05); // five real minutes: six game hours at 72x, several meals each
        }
        // Every store where the stores file puts it (two since ship homes increment 6), by its id.
        let stores_at: std::collections::HashMap<String, [f32; 3]> = world
            .entities
            .values()
            .filter(|e| e.entity_type == "food_store")
            .map(|e| (e.components["store_id"].as_str().unwrap().to_string(), e.position))
            .collect();
        assert!(stores_at.len() >= 2, "the shipped stores stand in the world: {stores_at:?}");
        world.save_to_db(&db).unwrap();

        // The snapshot as an old ship file would have left it.
        let snap = db.load_game_world(GameWorld::PERSIST_KEY).unwrap().unwrap();
        let mut blob: serde_json::Value = serde_json::from_str(&snap.snapshot_json).unwrap();
        let on_p1 = serde_json::json!([10.0, 1.0, 10.0]);
        let mut saved: std::collections::HashMap<String, serde_json::Value> = Default::default();
        let mut moved_crew = false;
        let mut moved_furniture = false;
        let mut saved_meals = 0.0;
        for (_, e) in blob["entities"].as_object_mut().unwrap().iter_mut() {
            if e["entity_type"] == "food_store" {
                e["components"]["meals"] = serde_json::json!(37.0);
                saved_meals = 37.0;
                e["position"] = on_p1.clone();
            } else if e["components"].get("chore_agent").is_some() {
                let name = e["components"]["name"].as_str().unwrap().to_string();
                e["components"]["meals_eaten"] = serde_json::json!(4);
                e["components"]["chores_done"] = serde_json::json!(9);
                saved.insert(name, e["components"].clone());
                if !moved_crew {
                    e["position"] = on_p1.clone();
                    e["components"]["chore"] = serde_json::json!({ "id": "x", "label": "x", "room_id": "commons", "state": "traveling", "target": [10.0, 1.0, 10.0], "remaining": 10.0, "meal": false });
                    moved_crew = true;
                }
            } else if e["entity_type"] != "player" && !moved_furniture {
                e["position"] = on_p1.clone();
                moved_furniture = true;
            }
        }
        assert!(moved_crew && moved_furniture && saved_meals > 0.0);
        db.save_game_world(GameWorld::PERSIST_KEY, &blob.to_string(), snap.game_time, snap.next_entity_id).unwrap();

        let mut restored = GameWorld::new();
        assert!(restored.restore_from_db(&db));
        assert_eq!(restored.game_time, snap.game_time, "the clock carried over");
        let plots = restored.ship_plots.plots.clone();
        for e in restored.entities.values() {
            if let Some(p) = plot_at(&plots, e.position) {
                panic!("{} stands on plot {} at {}", e.entity_type, p.id, fmt3(e.position));
            }
            if let Some(t) = e.components.get("chore").and_then(|c| c.get("target")).and_then(|t| t.as_array()) {
                let t = [t[0].as_f64().unwrap() as f32, t[1].as_f64().unwrap() as f32, t[2].as_f64().unwrap() as f32];
                assert!(plot_at(&plots, t).is_none(), "a crew member walks toward plot r0-32-0 at {}", fmt3(t));
            }
        }
        let stores: Vec<&GameEntity> = restored.entities.values().filter(|e| e.entity_type == "food_store").collect();
        assert_eq!(stores.len(), stores_at.len(), "every store stands");
        for store in stores {
            let id = store.components["store_id"].as_str().unwrap();
            assert_eq!(Some(&store.position), stores_at.get(id), "the store {id} stands where the stores file puts it");
            assert_eq!(store.components["meals"].as_f64(), Some(saved_meals), "its stock carried over");
        }
        for e in restored.entities.values().filter(|e| e.components.get("chore_agent").is_some()) {
            let name = e.components["name"].as_str().unwrap();
            let was = saved.get(name).unwrap_or_else(|| panic!("{name} was not in the snapshot"));
            for k in ["meals_eaten", "chores_done", "next_meal_at", "meals_missed"] {
                assert_eq!(e.components.get(k), was.get(k), "{name}'s {k} carried over");
            }
        }
    }

    /// A RELAY WITH NO CHORES FILE STILL PUTS THE CREW TO WORK (the review of increment 3,
    /// finding 11). A relay in a folder with no data/ still gets the ship, the crew and the
    /// stores from the copies built into the exe; with no copy of the chores the crew stood in
    /// the middle of the Commons, inside its walled room block, and wandered through its walls.
    /// Now the chores have a built-in copy too, used when the file is missing or does not parse.
    ///
    /// Seen red 2026-10-04 before the built-in copy: "no chores without the file: 0 of 16".
    #[test]
    fn a_relay_with_no_chores_file_still_puts_the_crew_to_work() {
        let shipped = GameWorld::new().chores.len();
        let mut world = GameWorld::new();
        world.chores.clear();
        world.load_chores_at(std::path::Path::new("no-such-folder/npc/chores.ron"));
        assert_eq!(world.chores.len(), shipped, "no chores without the file: {} of {shipped}", world.chores.len());
        let bad = humanity_core::test_temp::file("bad_chores", "ron");
        std::fs::write(&bad, "[ this is not ron").unwrap();
        world.chores.clear();
        world.load_chores_at(&bad);
        assert_eq!(world.chores.len(), shipped, "a chores file that does not parse left {} of {shipped}", world.chores.len());
    }

    /// The plot of the shipped ship with this id, as the relay hands it out.
    fn plot(world: &GameWorld, id: &str) -> PlotArrival {
        world.ship_plots.plot(id).cloned().unwrap_or_else(|| panic!("no plot {id}"))
    }

    /// A point in this room and in no smaller one (the Commons' own floor is outside its mess
    /// hall, which is its north strip).
    fn inside(world: &GameWorld, id: &str) -> [f32; 3] {
        let room = world.rooms.iter().find(|x| x.id == id).cloned().unwrap();
        // A zone whose middle is inside one of its volumes is visited on its own floor: the
        // Commons' open floor, and (2026-12-22) the town centre's passage between its rooms and the
        // mall's way in from Main Street.
        let own_floor = match id {
            "commons" => Some((25.0, 40.0)),
            "commons-2" => Some((29.0, 4.0)),
            "town-centre" => Some((19.2, 22.0)),
            "mall" => Some((34.0, 1.5)),
            _ => None,
        };
        room_point(&room, own_floor)
    }

    /// A ROOM IN SEVERAL PARTS IS ONE PLACE TO FIND (2026-12-23): the Commons' green goes round its
    /// buildings, so it is drawn as four boxes; the quest lists it once, standing in any part finds it,
    /// and the next part is no second place.
    #[test]
    fn a_room_in_parts_is_one_place_to_find() {
        let mut world = GameWorld::new();
        let parts: Vec<String> = world.rooms.iter().filter(|r| whole_room(&r.id) == "commons-green").map(|r| r.id.clone()).collect();
        assert!(parts.len() >= 2, "the green is in parts: {parts:?}");
        assert_eq!(world.quest_places().filter(|r| whole_room(&r.id) == "commons-green").count(), 1, "the quest names it once");
        let id = world.spawn_player("e11e0003", [0.0, 1.7, 0.0]);
        let at: Vec<[f32; 3]> = parts.iter().rev().map(|p| inside(&world, p)).collect();
        let (first, _) = world.quest_step_at(id, at[0]);
        assert_eq!(first.map(|p| p.step_id).as_deref(), Some("commons-green"), "its last part finds it");
        assert!(world.quest_step_at(id, at[1]).0.is_none(), "another part is no second place");
    }

    /// A FURTHER TOWN CENTRE FEEDS PEOPLE AND IS NO QUEST'S (2026-12-24): with the columns past Avenues 15 and 16 open, each of the
    /// two centres there has its own food stores beside its counters, and standing in any part of its Commons finds none of the
    /// explore quest's places, which are Main Street's.
    #[test]
    fn a_further_town_centre_has_its_own_stores_and_no_quest_place() {
        let dir = std::env::temp_dir().join(format!("humanity_centre_stores_{}", std::process::id()));
        humanity_ship::ring_plots::copy_world_ship_files(&data(), &dir).expect("copy the ship's files");
        humanity_ship::ring_plots::open_columns_in(&dir, 66).expect("write homes.ron");
        let ship = ShipStructure::ship_for_relay(&dir);
        std::fs::remove_dir_all(&dir).ok();

        let mut world = GameWorld::new();
        let one = world.provisions.stores.len();
        let stores: Vec<u64> = world.entities.things().iter().filter(|(_, e)| e.entity_type == "food_store").map(|(id, _)| *id).collect();
        stores.iter().for_each(|id| drop(world.entities.remove(id)));
        world.load_ship_rooms(&ship.expect("the ship with 66 columns open"));
        world.spawn_stores();
        let stores: Vec<&GameEntity> = world.entities.values().filter(|e| e.entity_type == "food_store").collect();
        assert_eq!(stores.len(), 3 * one, "each of the three centres has its stores");
        for e in &stores {
            let (place, centre) = (e.components["room_id"].as_str().unwrap(), centre_of(e.components["store_id"].as_str().unwrap()).1);
            assert_eq!(centre_of(place).1, centre, "a store stands in its own centre");
            assert_eq!(world.room_for_position(e.position).map(|r| r.id).as_deref(), Some(place), "and in its own room");
            assert_eq!(e.components["storage"].as_bool(), Some(centre.is_empty()), "the storage quest counts Main Street's");
        }

        let id = world.spawn_player("e11e0006", [0.0, 1.7, 0.0]);
        let green: Vec<String> = world.rooms.iter().filter(|r| r.id.starts_with("commons-green") && centre_of(&r.id).1 == "-avenue-15").map(|r| r.id.clone()).collect();
        assert!(green.len() >= 2, "that centre's green is in parts: {green:?}");
        for part in green {
            let at = inside(&world, &part);
            assert_eq!(world.room_for_position(at).map(|r| r.id), Some(part.clone()));
            assert!(world.quest_step_at(id, at).0.is_none(), "{part} is none of the quest's places");
        }
    }

    /// "FIND YOUR HOME": the explore quest visits every room of the ship, then counts the
    /// player's own plot, and only then. A player who arrives at their own door does not finish
    /// it on the spot; someone else's plot does not count; a guest's quest has no home step.
    ///
    /// Seen red 2026-10-04 with the all-rooms check taken out of record_home_found: "standing on
    /// their own plot before visiting the ship counted: Some(QuestProgress { quest_id:
    /// \"explore_ship\", step_id: \"home\", room_id: \"plot:r0-30-0\", visited_count: 1, total: 4,
    /// complete: false })".
    #[test]
    fn the_explore_quest_ends_by_finding_your_home() {
        let mut world = GameWorld::new();
        let p2 = plot(&world, "r0-30-0");
        let door = p2.arrival(Some((53.5, 40.5)));
        let home = [door.x, door.y, door.z];
        let id = world.spawn_player("e11e0002", home);
        world.set_home_plot(id, Some(&p2));
        let q = &world.entities[&id].components["current_quest"];
        assert_eq!(q["home_plot"], "r0-30-0");
        // Every place (a passage is none, `the_explore_quest_lists_no_passage`) and their home.
        let rooms: Vec<String> = world.quest_places().map(|r| r.id.clone()).collect();
        assert_eq!(q["total_rooms"].as_u64(), Some(rooms.len() as u64 + 1), "every place and their home");
        assert_eq!(q["visited"].as_array().map(|v| v.len()), Some(0), "arriving at their own door visits no room");

        let (none, _) = world.quest_step_at(id, home);
        assert!(none.is_none(), "standing on their own plot before visiting the ship counted: {none:?}");

        for (n, r) in rooms.iter().enumerate() {
            let at = inside(&world, r);
            let (got, _) = world.quest_step_at(id, at);
            let got = got.unwrap_or_else(|| panic!("the first visit to {r} counted nothing"));
            assert_eq!(&got.step_id, r);
            assert_eq!(got.visited_count, n + 1);
            assert!(!got.complete, "the quest finished at {r}, before home");
        }

        let p1 = plot(&world, "r0-32-0");
        let (theirs, _) = world.quest_step_at(id, [p1.origin.0 + 10.0, 1.7, p1.origin.2 + 10.0]);
        assert!(theirs.is_none(), "someone else's plot counted as home: {theirs:?}");

        let (done, _) = world.quest_step_at(id, home);
        let done = done.expect("their own plot, after every room, finds their home");
        assert_eq!(done.step_id, HOME_STEP);
        assert_eq!(done.room_id, "plot:r0-30-0");
        assert!(done.complete, "finding their home finishes the quest: {done:?}");
        assert!(world.quest_step_at(id, home).0.is_none(), "home counts once");

        // A guest has no home step: the last room finishes it.
        let g = world.spawn_player("e11e0003", [0.0, 1.0, 0.0]);
        world.set_home_plot(g, None);
        assert_eq!(world.entities[&g].components["current_quest"]["total_rooms"].as_u64(), Some(rooms.len() as u64));
        let mut finished = false;
        for r in &rooms {
            let at = inside(&world, r);
            if let (Some(p), _) = world.quest_step_at(g, at) {
                finished = p.complete;
            }
        }
        assert!(finished, "a guest's quest finishes with the last room");
    }

    /// A PASSAGE IS NO PLACE TO VISIT (2026-11-14, the Row Street follow-up). A zone whose purpose is
    /// "corridor" is a way through, which the characters' map already names no place (quests/mod.rs
    /// `ShipPlaces`). The explore quest listed Row Street's five alleys as places to visit anyway, so
    /// "visit every shared place" asked a player to walk down five alleys. Now the quest lists and
    /// counts only the places, and stepping into a passage counts no visit; the world still knows a
    /// passage as a room (where a figure stands). The shipped ship has had no passage since Row Street
    /// went with the draft homes (2026-12-11), so the test makes a street one (First Street until
    /// the seed ship went on 2026-12-18; the generated ship's first street since).
    ///
    /// Seen red 2026-11-14 before the change: "the quest lists the passage row-alley-1 as a place
    /// to visit".
    #[test]
    fn the_explore_quest_lists_no_passage() {
        let mut world = GameWorld::new();
        std::sync::Arc::make_mut(&mut world.rooms).iter_mut().find(|r| r.room_type == "street").expect("a street is a room").room_type = humanity_ship::ship_structure::PASSAGE_PURPOSE.to_string();
        let passages: Vec<ShipRoom> = world.rooms.iter().filter(|r| r.room_type == "corridor").cloned().collect();
        assert_eq!(passages.len(), 1, "the street made a passage is the one passage");
        let id = world.spawn_player("e11e0005", [0.0, 1.0, 0.0]);
        let q = world.entities[&id].components["current_quest"].clone();
        let places: Vec<String> = q["places"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap().to_string()).collect();
        for p in &passages {
            assert!(!places.contains(&p.id), "the quest lists the passage {} as a place to visit", p.id);
        }
        assert_eq!(q["total_rooms"].as_u64(), Some(places.len() as u64), "the quest counts the places it lists");
        // Every room but the passages and the streets is a place, a room in several parts once.
        let ways = [humanity_ship::ship_structure::PASSAGE_PURPOSE, STREET_PURPOSE];
        let want: std::collections::BTreeSet<&str> = world.rooms.iter().filter(|r| !ways.contains(&r.room_type.as_str())).map(|r| whole_room(&r.id)).collect();
        assert_eq!(places.len(), places.iter().collect::<std::collections::BTreeSet<_>>().len(), "each once");
        assert_eq!(places.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>(), want, "every room but the ways is a place, once");
        let street = world.rooms.iter().find(|r| r.room_type == STREET_PURPOSE).expect("a street").clone();
        for way in [&passages[0], &street] {
            let (got, greeting) = world.quest_step_at(id, room_point(way, None));
            assert!(got.is_none() && greeting.is_none(), "stepping into {} counted a visit: {got:?}", way.id);
        }
    }

    /// A player with no place named arrives in the Commons (the guest spot), which counts as
    /// visited; one who arrives at their own door is in no room.
    ///
    /// Seen red 2026-10-04 with the Pioneer put back through this code (the rooms read from
    /// data/ships/starter_fleet.ron, the previous chores each at its room's centre, the previous
    /// crew posted to the rooms of their old types): "left: None / right: Some(\"commons\")" (the
    /// guest spot, in the Commons, is in no room of the Pioneer).
    #[test]
    fn a_player_with_no_place_named_arrives_in_the_commons() {
        let mut world = GameWorld::new();
        let id = world.spawn_player("e11e0004", [0.0, 1.0, 0.0]);
        let at = world.entities[&id].position;
        assert_eq!(world.room_for_position(at).map(|r| r.id).as_deref(), Some("commons"));
        assert_eq!(world.entities[&id].components["current_quest"]["visited"], serde_json::json!(["commons"]));
        let p1 = plot(&world, "r0-32-0");
        let door = p1.arrival(Some((53.5, 40.5)));
        let home = world.spawn_player("e11e0005", [door.x, door.y, door.z]);
        assert_eq!(world.entities[&home].components["current_quest"]["visited"], serde_json::json!([]));
    }
}
