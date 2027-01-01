//! Homes, gardens, farming, mining and vehicles: one area of `GuiState`, the game's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.homes.<field>`. The area's fields, as the design's sort names them: Homes, gardens, farming, mining, vehicles.

#[allow(unused_imports)]
use crate::gui::*;

pub struct HomesArea {
    pub home_answer: Option<humanity_ship::starts::HomeAnswer>,
    /// The map of the ship's homes on the Home page (pages/home_map.rs): empty until the ship has said
    /// where its homes are.
    pub home_map: crate::gui::pages::home_map::HomeMap,
    /// Garden selection in the inventory left tree: "crop:<entity_bits>" or
    /// "tower:<id>". Drives the right detail panel for garden objects; mutually
    /// exclusive with selected_slot (selecting one clears the other).
    pub garden_selection: Option<String>,
    /// Start the inventory + garden trees COLLAPSED (operator 2026-06-08: "so when
    /// I first load the lists will start collapsed instead of expanded"). Default
    /// true; toggled by the "Start collapsed" checkbox. The Collapse/Expand-all
    /// buttons force every branch for the current frame.
    pub trees_start_collapsed: bool,
    /// My own tasks, for the identity unlocked now (engine/mine_tasks.rs `ensure`).
    pub mine_tasks: Option<crate::gui::mine_tasks::MineTasks>,
    /// Index into machine_labels of the machine the player is currently looking at
    /// within interact range (walk-up interaction, v0.431). Recomputed each frame.
    pub targeted_machine: Option<usize>,
    /// The crosshair prompt for a seat in somebody else's open home (engine/shown_home.rs). Empty: none is looked at.
    pub seat_prompt: String,
    /// Crosshair prompt for the vehicle the player faces ("[E] drive Rover") or
    /// "[E] exit vehicle" while driving. Precomputed in lib.rs like the door prompt.
    pub vehicle_prompt: String,
    /// The home's view for Your home and the Play hub's card (engine/home_view.rs; None until built).
    pub home_view: Option<humanity_systems::home_view::HomeView>,
    /// Each grow area's planted places, for Your home's tiles (engine/home_view.rs builds them with
    /// the view; empty until then).
    pub home_tiles: Vec<humanity_systems::home_view::tiles::AreaTiles>,
    /// The home's readings over time, for Your home's graphs (engine/frame_cards.rs records a
    /// sample every ten game seconds; home_view/history.rs).
    pub home_history: humanity_systems::home_view::history::History,
    /// Index into `door_panels` of the door CONTROL PANEL the player is looking at within
    /// arm's reach (v0.567). Drives the "[E] open/close door" prompt; E toggles the door.
    /// Recomputed each frame in first person. Mirrors `targeted_machine`.
    pub targeted_control_panel: Option<usize>,
    /// The crosshair prompt for the targeted control panel (v0.567), precomputed each frame
    /// (the HUD can't see the door's open/locked state, which lives in EngineState). Empty = none.
    pub control_panel_prompt: String,
    /// The open door of a room the player looks at and E shuts, and the words that say so (engine/room_doors.rs).
    pub door_to_shut: Option<usize>,
    pub door_to_shut_prompt: String,
    /// The home's automated machines, what each is doing and what is on its list, each step
    /// (engine/home_acts.rs): what Crafting, the walk-up card and Your home put things on a list by.
    pub makers: Vec<humanity_systems::home_view::AutoMachine>,
    /// What the walk-up card, the Mining panel and Your home set, on its way to the one judge, and its answers (gui/home_acts.rs).
    pub home_acts: crate::gui::home_acts::HomeActs,
    /// Seeded entities (You, your home, a vehicle, …) — each a container with its
    /// own contents + optional location. Loaded at startup; the inventory view
    /// renders them as top-level nodes, injecting live items at kind:"backpack".
    /// Empty until loaded. See [`Place`].
    pub places: Vec<Place>,
    /// The loaded Fibonacci homestead blueprint (the first offline "Design"),
    /// browsed on the Home page. None if the blueprint file is absent.
    pub homestead_design: Option<HomesteadDesign>,
    /// The house the person asked on the Home page to move into, by its design's id, until the engine
    /// takes it (engine/moving_house.rs).
    pub move_into: Option<String>,
    /// The person asked on the Home page for the room shared with the home behind to be built (true) or taken down, until
    /// the engine takes it (engine/shared_room.rs).
    pub shared_room: Option<bool>,
    /// The plot the person asked to move their home to, by its id, until the engine takes it
    /// (engine/home_address.rs).
    pub move_house: Option<String>,
    /// The ship's rings as this world last said which homes on them are free, the person's own plot there, and until when
    /// they may not move again: what the town square's floor map shows (engine/home_address.rs keeps them).
    pub rings: Vec<humanity_ship::home_cells::RingMap>,
    pub rings_mine: Option<humanity_ship::home_cells::PlotKey>,
    pub move_wait_until: Option<std::time::Instant>,
    /// Its homes are not open yet (data/server/homes.ron `open`): the map can be seen, and none of them chosen.
    pub homes_not_open: bool,
    /// `rings` is the ship's own, and nobody has said which homes on it are free: the server has not answered yet, or it
    /// keeps its map of homes to itself.
    pub rings_unsaid: bool,
    /// What somebody at that map reads (engine/floor_map.rs).
    pub floor_map: crate::gui::floor_map::FloorMapHud,
    /// When a server was asked to move it, until it answers.
    pub move_house_asked: Option<std::time::Instant>,
    /// The world the map of Your home (`home_map`) is of, and the plot it shows as theirs.
    pub home_map_of: Option<(humanity_systems::persistence::SaveSlot, Option<String>)>,
    /// When a server was last asked for that map.
    pub home_map_asked: Option<std::time::Instant>,
    /// The home the person asked for on their plot in the Dev mode, on the Home page: their own (true)
    /// or the one everyone starts with, until the engine stands it there (engine/own_home.rs
    /// `stand_asked_home`).
    pub dev_home: Option<bool>,
    /// The home everyone starts with stood on the plot in the Dev mode last frame (engine/own_home.rs
    /// `follow_the_mode`).
    pub default_home_stood: bool,
    /// The homestead's self-sufficiency loops (energy/water/food/nutrients) from
    /// data/machines/home.ron, rendered as the closure summary on the Home page (v0.432).
    pub homestead_loops: Vec<humanity_ship::machines::HomeLoop>,
    /// Garden grow-areas (towers/beds/racks/tanks/fields) from home.ron, loaded via
    /// the resolved data_dir, for the Inventory Garden overview + per-medium edit modal.
    pub garden_areas: Vec<GardenArea>,
    /// Grow-media registry (data/garden/grow_media.ron) — the per-medium edit form is
    /// rendered from this, so adding a plot-type is a data edit (infinite-of-X).
    pub grow_media: Vec<humanity_systems::grow_machines::GrowMedium>,
    /// Per-area irrigation targets the garden edit modal publishes to the sim, keyed by
    /// tower_id (e.g. "nutrition" -> 0.0..=1.0 water level). lib.rs bridges this into the
    /// DataStore's "garden_irrigation" channel each frame; FarmingSystem tops matching
    /// crops up to the target. Empty = no automated irrigation. Snapshotted by the
    /// Avatar page each frame from the garden edit configs.
    pub garden_irrigation: std::collections::HashMap<String, f32>,
    /// Per-area nutrient strength the garden edit modal publishes (tower_id -> 0..1).
    /// Bridged to the DataStore's "garden_nutrient" channel; FarmingSystem scales
    /// matching crops' growth speed by it. Sibling of `garden_irrigation`.
    pub garden_nutrient: std::collections::HashMap<String, f32>,
    /// The home's storage by item (engine/stock_piles.rs publish_home_stock)
    /// and whether a hand craft here can draw on it (BUG-147, built_uses.rs):
    /// the Workshop page splits each input between backpack and storage.
    pub home_stock: std::collections::HashMap<String, u32>,
    pub home_storage_here: bool,
    /// Growing crops, synced from the ECS each frame for the Garden panel.
    pub crops: Vec<GuiCrop>,
    pub garden_pests: crate::gui::GardenPests, // pests per grow area + a chosen control (farming::pests)
    /// "Keep mining" (economy automation, v0.663): while true, a launched drone
    /// order becomes a STANDING order that auto-relaunches the same trip each
    /// time a haul is delivered, until the asteroid depletes or this goes false.
    pub auto_mine_enabled: bool,
    /// reuse: the person's intent, not a kept result: the asteroid the drone was last sent to, so
    /// RE-CHECKING "Keep mining" mid-flight (after unchecking it) can re-arm the standing order --
    /// the checkbox otherwise only took effect at launch time (review fix).
    pub last_drone_order: Option<String>,
    /// Previous frame's `auto_mine_enabled`, for rising-edge detection in the
    /// lib.rs bridge.
    pub prev_auto_mine_enabled: bool,
    /// True while a drone is in flight (synced) — one drone per player, so the panel
    /// shows the active drone instead of the builder + disables Launch.
    pub drone_active: bool,
    /// Asteroids and their rock, synced from the ECS for the Mining panel.
    pub asteroids: Vec<GuiAsteroid>,
    /// Active mining drones (phase / cargo), synced from the ECS.
    pub drones: Vec<GuiDrone>,
    /// The drone's running costs as the drone system last showed them (first-hour audit
    /// S5, 2026-10-12): its battery, its wear and what its service takes. None with no
    /// drone data, when it flies free. Synced by engine::drone::bridge.
    pub drone_readout: Option<humanity_systems::mining::DroneReadout>,
    /// World vehicles (Stage 3, v0.680), synced from the ECS each frame for the
    /// Avatar page's Vehicles section.
    pub vehicles: Vec<GuiVehicle>,
    /// The home's MACHINE layout (data/machines/home.ron), loaded at startup + EDITABLE in
    /// the construction editor (v0.519: machine placement -- the #1 home-design parity gap).
    /// The AI edits the same file by hand, so an AI-placed machine is player-editable and
    /// vice versa. Saved by `home_machines_save` alongside the room layout. See
    /// docs/design/home-machines.md. None if home.ron is absent.
    pub home_machines: Option<humanity_ship::machines::MachineHome>,
    /// The editor's Add-Machine picker selection (a catalog type id). (v0.519)
    pub home_machine_add_type: String,
    /// The editor's Add-Connection pickers: from-machine id, to-machine id, and kind. (v0.523,
    /// Stage 2: players wire machines -- power/water/etc. -- the same connections the AI authors.)
    pub home_conn_from: String,
    pub home_conn_to: String,
    pub home_conn_kind: String,
    /// Set by the editor's Save to write home_machines back to home.ron (mirrors
    /// `construction_save` for rooms). The engine clears it after writing.
    pub home_machines_save: bool,
    /// The walking pace's speeds as data/game.csv gives them, one (level id, walk, run) in metres a
    /// second per level of data/gameplay/levels.json (published by engine::walk_pace for Settings'
    /// words about each level).
    pub walk_pace_speeds: Vec<(String, f32, f32)>,
    /// The fleet ledger (2026-10-04, pages/fleet_ledger.rs, engine/fleet.rs): this player's
    /// ledger, the fleet's stores, gives in flight, and the admin's Fleet supply control.
    pub fleet: pages::fleet_ledger::FleetView,
    /// Household permits this session (ship homes 5b, net/household.rs): my plot, the server's
    /// word on each permit I hold, the plots open to me, permits on their way. Never saved.
    pub household: crate::net::household::Household,
    /// Who is at my door, and the gate I stand at (gui/home_door.rs). Never saved.
    pub door: crate::gui::home_door::HomeDoor,
    /// The server stood me outside a home that is shut to me: why, and when it last did (gui/home_shut.rs). Never saved.
    pub shut: Option<(crate::gui::home_shut::Shut, std::time::Instant)>,
    /// Where the dead player may wake and which they chose (gui/wake_view.rs, engine/wake.rs).
    pub wake: crate::gui::wake_view::WakeView,
    /// The rooms you closed or opened to visitors, by id (`WorldSave.closed_to_visitors`; `home_look::closed` for all of them).
    pub closed_to_visitors: std::collections::BTreeMap<String, bool>,
    /// The kinds of room closed to visitors until you open one (data/rooms.ron, `access`).
    pub private_kinds: std::collections::BTreeSet<String>,
    /// The copy of a home looked round, and the way back (gui/home_look.rs, engine/home_look.rs). Never saved.
    pub look: crate::gui::home_look::HomeLook,
    /// The sending of my home's copy while it is open to everybody (engine/open_rooms.rs). Never saved.
    pub open_rooms: crate::net::open_rooms::OpenRooms,
}

impl HomesArea {
    /// The plot of my home on this server, when that home is the one standing in the world I am in.
    pub fn my_home_stands(&self) -> Option<&str> {
        let held = self.home_answer.as_ref()?.plot.as_ref()?;
        (self.household.my_plot.as_ref() == Some(&held.id) && self.look.now.is_none()).then_some(held.id.as_str())
    }
}

impl Default for HomesArea {
    fn default() -> Self {
        Self {
            home_answer: None,
            home_map: Default::default(),
            garden_selection: None,
            trees_start_collapsed: true,
            mine_tasks: None,
            targeted_machine: None,
            seat_prompt: String::new(),
            vehicle_prompt: String::new(),
            home_view: None,
            home_tiles: Vec::new(),
            home_history: Default::default(),
            targeted_control_panel: None,
            control_panel_prompt: String::new(),
            door_to_shut: None,
            door_to_shut_prompt: String::new(),
            makers: Vec::new(),
            home_acts: Default::default(),
            places: Vec::new(),
            homestead_design: None,
            homestead_loops: Vec::new(),
            move_into: None,
            shared_room: None,
            move_house: None,
            rings: Vec::new(),
            rings_mine: None,
            move_wait_until: None,
            homes_not_open: false,
            rings_unsaid: false,
            floor_map: Default::default(),
            move_house_asked: None,
            home_map_of: None,
            home_map_asked: None,
            dev_home: None,
            default_home_stood: false,
            garden_areas: Vec::new(),
            grow_media: Vec::new(),
            garden_irrigation: std::collections::HashMap::new(),
            garden_nutrient: std::collections::HashMap::new(),
            home_stock: std::collections::HashMap::new(),
            home_storage_here: true,
            crops: Vec::new(),
            garden_pests: Default::default(),
            auto_mine_enabled: false,
            last_drone_order: None,
            prev_auto_mine_enabled: false,
            drone_active: false,
            asteroids: Vec::new(),
            drones: Vec::new(),
            drone_readout: None,
            vehicles: Vec::new(),
            home_machines: None,
            home_machine_add_type: String::new(),
            home_conn_from: String::new(),
            home_conn_to: String::new(),
            home_conn_kind: "power".to_string(),
            home_machines_save: false,
            walk_pace_speeds: vec![("realistic".into(), 1.4, 4.0), ("brisk".into(), 2.0, 6.0), ("simplified".into(), 5.0, 9.5)],
            fleet: Default::default(),
            household: Default::default(),
            door: Default::default(),
            shut: None,
            wake: Default::default(),
            closed_to_visitors: Default::default(),
            private_kinds: Default::default(),
            look: Default::default(),
            open_rooms: Default::default(),
        }
    }
}
