//! Building and the construction editor: one area of `GuiState`, the game's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.build.<field>`. The area's fields, as the design's sort names them: Building and the construction editor.

#[allow(unused_imports)]
use crate::gui::*;

pub struct BuildArea {
    /// Floating machine labels in the 3D home (v0.428), populated by load_world.
    pub machine_labels: Vec<MachineLabel>,
    /// Crosshair prompt for the built bed or chest the player looks at
    /// ("[E] sleep in the Bed"), from engine/built_uses.rs. Empty = none.
    pub structure_prompt: String,
    /// Index of the machine whose card is pinned open (toggled with E). Stays until E
    /// again or it is cleared. Survives walking away (it is the "opened station").
    pub selected_machine: Option<usize>,
    /// Pinned machine's current auto-recipe id (None when the selected machine
    /// has no AutoRefine). Published per frame by lib.rs. (v0.725)
    pub machine_card_recipe: Option<String>,
    /// Selectable same-station recipes for the pinned machine: (id, display
    /// name), sorted by name. Infinite-of-X: rows come from recipes.csv via
    /// the registry, never hardcoded. Empty when no selector applies. (v0.725)
    pub machine_card_recipe_options: Vec<(String, String)>,
    /// Pinned machine's container contents (item id, display name, qty) when
    /// it holds something — drives the card panel's "Take" action. (v0.731)
    pub machine_card_container: Option<(String, String, u32)>,
    /// Set by the card panel's Take button; lib.rs moves as much as fits
    /// (volume-gated) from the machine's Container into the backpack. (v0.731)
    pub machine_card_take_pending: bool,
    /// Pack items the pinned machine's container ACCEPTS (class-compatible +
    /// no-mixing respected): (item id, display name, qty carried). Drives the
    /// per-item "Store" buttons — the deposit path that completes the
    /// refinery -> pack -> genset-drum fuel handoff. (v0.733)
    pub machine_card_storable: Vec<(String, String, u32)>,
    /// Item id the player chose to Store; lib.rs moves as much as fits from
    /// the backpack into the machine's Container next frame. (v0.733)
    pub machine_card_store_pending: Option<String>,
    /// What the pinned container remembers (2026-09-26): residue that needs
    /// cleaning, or a toxic history that bars food for good. None = nothing.
    pub machine_card_container_note: Option<String>,
    /// Empty and carrying residue: the card offers Clean.
    pub machine_card_can_clean: bool,
    /// Set by the card's Clean button; lib.rs washes the container next frame.
    pub machine_card_clean_pending: bool,
    /// Fill and pour at a water tank (2026-09-26): (key, label, tooltip).
    pub machine_card_fluid_actions: Vec<(String, String, String)>,
    /// Set by a fill or pour button: (the tank's machine id, the action's key). The frame's bridges
    /// carry it out next frame (engine/frame_sim_requests.rs), as they do a soak routine's Fill.
    pub machine_card_fluid_pending: Option<(String, String)>,
    /// True when the pinned machine is the ship's stores' hatch: its card opens the stores.
    pub machine_card_stores: bool,
    /// True when the pinned machine is a mess hall's serving counter (increment 6): the card offers a meal.
    pub machine_card_meal: bool,
    /// The curated aeroponic tower configs (nutrition + apothecary), browsed on the
    /// Home page. Empty if data/towers/aeroponic_configs.ron is absent.
    pub tower_configs: Vec<TowerConfig>,
    /// Organize-layer inventory pool: every seeded item tagged with its container path,
    /// so the nested-container inventory can move items between containers. Seeded from
    /// `places` at startup via `flatten_placed_items`. The live backpack is separate.
    pub placed_items: Vec<humanity_systems::inventory::placed::PlacedItem>,
    /// Per-tower shared-reservoir compatibility (parallel to `tower_configs`),
    /// computed once from the plant registry in the crop sync. The "make sure
    /// they grow together" check shown on the Home page.
    pub tower_compat: Vec<TowerCompat>,
    /// Buildable blueprints (data/blueprints/basic.ron), bridged from the
    /// blueprint_registry for the Workshop page's Structures section
    /// (v0.746, closure ladder rung 2).
    pub blueprints: Vec<GuiBlueprint>,
    /// The blueprint in hand while placing (2026-09-27), None otherwise.
    pub build_placing: Option<BuildPlacing>,
    /// ConstructionSystem's honest status line ("need 4x wood_plank to build
    /// Wooden Wall", "Building...", "... complete"), synced each frame.
    pub build_status: String,
    /// What each placed machine drew over its last game day (2026-10-22, machines::day_energy),
    /// copied from the DataStore when an hour completes: the meters and machine cards read it.
    pub machine_day_energy: humanity_ship::machines::day_energy::DayEnergy,
    /// Character-select showroom (v0.441): when active, the home is hidden and the avatar is
    /// previewed against a backdrop with an orbit camera + the customization panel.
    pub showroom_active: bool,
    /// When "Turn round" was last pressed there (`engine::showroom_stage::facing`).
    pub showroom_turned: Option<std::time::Instant>,
    /// Construction EDITOR (v0.455): when active, a panel lets the player set each room's
    /// per-wall kind + the uniform height and rebuild the home live. Toggled with B in-world.
    pub construction_active: bool,
    /// Conduit node-graph branch picker (v0.581): the from/to endpoints ("m:id" machine or "n:id" node)
    /// + the kind for the Branch button that adds a conduit edge.
    pub conduit_from: String,
    pub conduit_to: String,
    pub conduit_kind: String,
    /// Construction text-command console (v0.578): the input line + the last result/output. An
    /// AI-enumerable ACT surface -- the same struct mutations the gizmos make, driven by typed verbs.
    pub construction_console_input: String,
    pub construction_console_output: String,
    /// Transient "Saved …" confirmation under the editor's Save button —
    /// set by the engine after the write lands so saving is never silent
    /// (v0.735, operator: "the save home button doesn't do anything").
    pub construction_save_note: String,
    /// Editable mirror of the layout's rooms (walls + position + size). The engine fills this
    /// when the editor opens and reads it back when `construction_dirty`. (v0.459)
    pub construction_rooms: Vec<ConstructionRoom>,
    /// Room-type ids from the registry, for the Add-Room picker (sorted, stable). (v0.459)
    pub construction_room_types: Vec<String>,
    /// The rooms.ron + room_actions.ron registry itself, loaded alongside `construction_room_types`
    /// when the editor opens, so the zone detail panel can show what a zone's `room_type` resolves
    /// to (purpose + action labels via `HomeStructure::room_actions_for`) without touching disk
    /// every frame. Empty until the editor first opens. (room-identity increment)
    pub room_type_registry: humanity_ship::room_types::RoomTypeRegistry,
    /// Current Add-Room picker selection. (v0.459)
    pub construction_add_type: String,
    /// A room index the panel requested to delete; applied after the scroll loop. (v0.459)
    pub construction_remove: Option<usize>,
    /// Show the top-down floor-plan overlay (v0.464). Default OFF: construction uses the free
    /// orbit "astral" camera (drag/pan/dolly/fly); toggle on for the 2D plan when wanted.
    pub construction_plan_view: bool,
    /// Index into construction_rooms of the room selected/grabbed in the 3D astral editor, for
    /// the highlight tint. None = no selection. (v0.466)
    pub construction_selected_room: Option<usize>,
    /// Editable uniform ceiling height (mirrors layout.default_wall_height).
    pub construction_height: f32,
    /// The active storey the editor is focused on (v0.471). The room tree filters to this level
    /// and new rooms are created on it; the level stepper per room moves a room between storeys.
    pub construction_level: i32,
    /// reuse: a request: set by the panel when a wall/position/size/add/remove changed -> rebuild.
    pub construction_dirty: bool,
    /// reuse: a request: set by the panel on a MACHINE edit (offset / add / remove / connect) -> the
    /// engine refreshes just the machine meshes live, no full room rebuild. (v0.525)
    pub construction_machines_dirty: bool,
    /// Armed whenever a structure or machine edit lands (the dirty consumers set it); the engine's
    /// 60 s autosave + the window-close flush keep the edits and clear it: in the Dev mode the
    /// home design, the ship file and home.ron are written; in Normal and Creative the
    /// character's own home goes into their save (engine/own_home.rs `keep_edits_now`).
    /// Before v0.791 the ship persisted ONLY through the explicit Save button -- quit without
    /// clicking and every wall/light/strip edit was silently lost (inventory autosaves; the ship
    /// didn't), which the operator read as "my saves aren't saving".
    pub construction_unsaved: bool,
    /// Footer placement-palette state (v0.527): the selected category tab, whether the grid is
    /// expanded (1 row -> multi-row).
    pub construction_palette_category: String,
    pub construction_palette_expanded: bool,
    /// The machine type currently "held" for placement (v0.529): the palette puts a type here, the
    /// editor renders it as a ghost following the cursor + drops it where you click the floor (click
    /// the same item again, or Escape/right-click, to cancel). None = not placing.
    pub construction_place_type: Option<String>,
    /// Light type HELD for viewport placement from the palette's Lights
    /// category (v0.784, operator: "add the lights to the bottom build menu").
    /// Click the floor to drop one; stays held for a row of lights; right-click
    /// or re-clicking the palette tile cancels.
    pub construction_place_light: Option<String>,
    /// The STRUCTURAL piece type currently "held" for placement (v0.583): set by the "Structure"
    /// palette category, dropped where you click the floor. Mutually exclusive with
    /// construction_place_type (a machine) + wall_mode. None = not placing a structure.
    pub construction_structure_type: Option<String>,
    /// Place-a-CONDUIT-NODE mode (v0.629): when true, clicking the floor in the 3D view drops a pipe-graph
    /// junction node there (a "main line" point you then drag machine ports onto). Toggled from the Conduit
    /// nodes panel; right-click cancels. Mutually exclusive with the other place modes.
    pub construction_place_conduit_node: bool,
    /// Zone-type id selected in the "Add zone" picker (v0.631, superstructure M1).
    pub zone_add_type: String,
    /// Selected ZONE id (v0.634): picked in the 3D view -> its detail shows on the right + it highlights;
    /// draggable on the floor. Not serialized (a pure selection). None when no zone is selected.
    pub construction_zone_selected: Option<String>,
    /// Rail-graph add-edge picker endpoints (v0.635, superstructure M2).
    pub rail_edge_from: u32,
    pub rail_edge_to: u32,
    /// Index of the placed structure selected in the editor (its detail shows on the right). (v0.583)
    pub construction_structure_selected: Option<usize>,
    /// Camera FOCUS request (v0.593): set to a world (x,y,z) when a left-list row is double-clicked;
    /// the engine snaps the orbit camera to it next frame (so you can see what you clicked) + clears it.
    pub construction_focus_request: Option<(f32, f32, f32)>,
    /// Objects-browser filter text (v0.598): rows whose name contains it (case-insensitive) show;
    /// empty = all. With a non-empty filter, matching type-groups auto-expand.
    pub construction_object_filter: String,
    /// Multi-select set for the object browser (v0.612): Ctrl+click a row to add/remove it; the set is
    /// keyed by a stable "tag:id" string (e.g. "Machine:tower_0", "Wall:3"). Drives group delete +
    /// group nudge. Empty = normal single-selection.
    pub construction_multi: std::collections::HashSet<String>,
    /// LOCKED object-type tags (v0.614): a type in this set ("Wall"/"Struct"/"Machine"/"Light"/"Road"/
    /// "Pipe") can't be selected or grabbed in the viewport -- so you can lock your walls while arranging
    /// machines and never fat-finger them. Toggled per type-group in the object browser.
    pub construction_locked_types: std::collections::HashSet<String>,
    /// Per-type HIDE set (v0.636): object types ("Machine"/"Wall"/"Pipe"/"Zone"/...) whose meshes +
    /// gizmos are skipped in the 3D view (and can't be picked), to declutter a busy build. Mirrors the
    /// lock set; not serialized (a pure view toggle).
    pub construction_hidden_types: std::collections::HashSet<String>,
    /// Selected ROAD-graph node id (v0.597): its detail shows on the right; draggable in the viewport.
    pub construction_road_node_selected: Option<u32>,
    /// Selected CONDUIT-graph node id (v0.597): its detail shows on the right; draggable in the viewport.
    pub construction_conduit_node_selected: Option<String>,
    /// Selected machine-machine CONNECTION (v0.626): (from id, to id) of the pipe/wire picked in the 3D
    /// view, so a connection is a first-class clickable object (detail + Remove on the right panel) like
    /// walls/doors. None when no pipe is selected.
    pub construction_connection_selected: Option<(String, String)>,
    /// Yaw (degrees) applied to the next placed structure -- rotate the held piece with [ and ].
    pub construction_structure_yaw: f32,
    /// Height above the room floor (metres) the next placed structure drops at (v0.588): 0 = on the
    /// floor; set it to a staircase's top so a deck lands as an upper-level landing.
    pub construction_structure_place_y: f32,
    /// Road-graph editor form state (v0.586): the from/to nodes, class, and width for the next edge.
    pub construction_road_from: u32,
    pub construction_road_to: u32,
    pub construction_road_class: String,
    pub construction_road_width: f32,
    /// Dimension overlay toggle (v0.595): the floating measurement text (wall lengths, corner angles,
    /// feature gaps). Default on; turn off from the Options/Dev section to de-clutter the view.
    pub construction_dimension_overlay: bool,
    /// Master toggle for the build-mode HELPER overlays (v0.587): the non-interactive bounds gizmos on
    /// machines + structures, the road graph (node rings + edge lines), and conduit-node markers.
    /// Default on. The interactive editing handles (corner orbs, resize cubes) + the light gizmos (the
    /// diamond is clickable) are always shown -- this only quiets the passive helpers.
    pub construction_show_helpers: bool,
    /// The SHIP: many pressurized zones, each a fixed outer box + freely-designed interior walls
    /// (v0.754, ship-superstructure increment A; the single-home model was v0.534). The editor
    /// edits the zone selected by `construction_zone` (via `ship::ship_structure::zone_body[_mut]`,
    /// free functions on this field so sibling GuiState fields stay borrowable); the engine renders
    /// ALL zones (load_world + rebuild_homestead via `ShipStructure::generate_meshes`) instead of
    /// the old room-AABB layout when present. Loaded in load_world (with one-time adoption of a
    /// legacy home_structure.ron).
    pub ship_structure: Option<humanity_ship::ship_structure::ShipStructure>,
    /// Goes up by one each time the ship aboard or a home on it changes (`home_meshes::set_walls`, with
    /// the walls a body meets), so what is kept from it (Find's list and ways) knows it is stale. The
    /// ship's hash would not do: it is the shared ship file's, and a wall built at home leaves it as it was.
    pub ship_rev: u64,
    /// Where the ship's zones and rooms are (`ship_zones`), with the `ship_rev` it was made at.
    pub ship_index: Option<(u64, humanity_ship::zone_finder::ZoneIndex)>,
    /// Index into `ship_structure.zones` of the zone the construction editor is EDITING (the zone
    /// selector at the top of the Home structure panel, v0.754). All viewport tools + panel edits
    /// operate on this zone; gizmos and ray picks convert between world and zone-local space
    /// through its origin.
    pub construction_zone: usize,
    /// The storey the editor works on in that zone, the floor-slab tools and the selected slab
    /// (ship homes increment 7, pages/construction/storeys.rs).
    pub construction_storeys: pages::construction::StoreyEditor,
    /// The Pool and Spout tools (pages/construction/water.rs).
    pub water: pages::construction::water::WaterEditor,
    /// Two-click delete confirm for the zone selector's "Delete zone" (v0.754): armed by the first
    /// click, executed by "Confirm delete", cleared on cancel / zone switch.
    pub construction_zone_delete_arm: bool,
    /// Corridor add-flow state (ship-superstructure increment B, the "Corridors" section under the
    /// zone selector): pending from/to zone indices, the world `lat` centreline, the door-mouth
    /// width/height the corridor cuts through each zone's shell, tube width, glass-top flag, and
    /// the last validation error ("" = none) shown under Create. (The corridor rework replaced the
    /// old per-zone door pickers: corridors own their mouths instead of indexing authored doors.)
    pub construction_corridor_from_zone: usize,
    pub construction_corridor_to_zone: usize,
    pub construction_corridor_lat: f32,
    pub construction_corridor_door_w: f32,
    pub construction_corridor_door_h: f32,
    pub construction_corridor_width: f32,
    pub construction_corridor_glass: bool,
    pub construction_corridor_error: String,
    /// reuse: a request, set by the panel on an interior-wall edit (add / remove / move corner /
    /// opening) -> the engine rebuilds the home mesh and writes it on Save (data/homes/<kind>.ron;
    /// the ship file only in the Dev mode, increment 1a). (v0.534)
    pub construction_structure_dirty: bool,
    /// Wall-drawing mode (v0.534): true while the "Add wall" tool is active. Click the floor to
    /// drop corner nodes; the first click sets `construction_wall_start`, the second adds the wall
    /// segment and chains (start = the new corner). Escape / right-click exits.
    pub construction_wall_mode: bool,
    /// The drawing tool draws GUARDS (balustrade walls: the palette's Guard entry, ship homes
    /// increment 7) instead of walls, while `construction_wall_mode` is on.
    pub construction_wall_guard: bool,
    /// The pending first corner (x, z metres from the box min corner) while drawing a wall. (v0.534)
    pub construction_wall_start: Option<(f32, f32)>,
    /// The cursor's current floor position (box-local x, z) in build mode (v0.545), set by the engine
    /// each frame so the dimension overlay can show the live segment length + cursor readout.
    pub construction_cursor_world: Option<(f32, f32)>,
    /// Index of the interior wall currently selected in the editor (for remove / opening edits), or
    /// None. (v0.534)
    pub construction_wall_selected: Option<usize>,
    /// Id of the machine currently selected in the editor (clicked in the viewport or the list), or
    /// None. Mutually exclusive with construction_wall_selected -- the right panel shows whichever is
    /// set. (v0.553)
    pub construction_machine_selected: Option<String>,
    /// Index into home_structure.lights of the light selected in the editor (clicked its diamond gizmo),
    /// or None. The right panel shows its detail. Mutually exclusive with wall/machine selection. (v0.576)
    pub construction_light_selected: Option<usize>,
    /// Which of the SELECTED light's rotation rings the build-mode cursor ray is hovering
    /// (0 = X/red, 1 = Y/green, 2 = Z/blue), or None. Recomputed every frame from the SAME
    /// pick test a click uses, so the ring that brightens is exactly the ring a press would
    /// grab (idle -> hover -> active, like the other gizmos). (v0.792)
    pub construction_light_ring_hover: Option<u8>,
    /// Where the player avatar stands in BUILD mode (x, z in box coords), draggable by its pyramid
    /// gizmo. Leaving build mode drops you into first person right here. (v0.557)
    pub build_char_pos: Option<(f32, f32)>,
    /// Snap wall corners to a 0.25 m grid while drawing + dragging (v0.541). Endpoint snapping (to
    /// the box edges + other corners) is always on for airtight seals; this toggles the grid.
    pub construction_grid_snap: bool,
    /// Dev overlay (v0.547): when on, the build widgets (dimension overlay + door interaction rings)
    /// stay visible in NORMAL PLAY, not just in the construction editor. Toggled in the wall editor.
    pub construction_dev_overlay: bool,
    /// Sun-position override for the construction editor (operator: the real
    /// astronomical sun direction is tied to Earth's slow orbital drift + a
    /// FIXED ship position that never rotates, so there is no way to get a
    /// better lighting angle while editing -- "the sun is low on the horizon
    /// and I can't roll the ship to change that"). When true (and only while
    /// `construction_active`), the celestial-pass sun direction/color use
    /// `construction_sun_override_hour` via `TimeSystem::sun_direction`/
    /// `sun_color` instead of the real astronomical vector, so a bad real-world
    /// sun angle never blocks seeing your own build. Does not affect normal
    /// gameplay lighting. Default false.
    pub construction_sun_override: bool,
    /// Hour of day (0.0..24.0) used when `construction_sun_override` is on.
    /// Default noon (12.0) -- the best overhead angle for construction work.
    pub construction_sun_override_hour: f32,
    /// Max construction-editor undo steps (v0.575), Blender-style configurable depth. Set in the wall
    /// editor. Default 64; clamped 1..=4096.
    pub construction_undo_depth: usize,
    /// Set by the panel's Save button -> the engine writes the layout back to the RON.
    pub construction_save: bool,
    /// Index into the backdrop list (the names mirror is `showroom_backdrop_names`).
    pub showroom_backdrop: usize,
    /// Backdrop display names, mirrored from the loaded registry for the panel.
    pub showroom_backdrop_names: Vec<String>,
    /// Set true by the "Enter your home" button; the main loop consumes it to leave the
    /// showroom (write appearance/outfit to the player, save, switch to first-person).
    pub showroom_confirm: bool,
    /// Which showroom panel is shown: 0 = the Play picker, 1 = Edit look
    /// (wetroom mirror), 2 = the same open on its clothes (bedroom wardrobe).
    pub showroom_mode: u8,
    /// Edit look's open corners and what Undo takes back (pages/showroom/edit.rs).
    pub edit_look: crate::gui::pages::showroom::EditLook,
    /// True while the appearance editor was opened by the picker's "Edit look",
    /// so Done (and Esc) return to the picker instead of entering the world.
    /// Launching must never walk through editing (play-characters.md, section 3).
    pub showroom_return_to_picker: bool,
    /// Set by the picker's "Back" button to cancel the showroom and return to
    /// the menu without entering the world (lib.rs handles it, same as Esc).
    pub showroom_cancel: bool,
}

impl BuildArea {
    /// The ship aboard, for whoever asks all through a frame where its zones are (the floor under every foot, the lifts, what a
    /// wall hides): with every home of the ring open, thousands of them. Through what `index_ship` made, while that is of this
    /// ship: not between a change of the ship and the next frame, not in the build editor, which moves zones between two
    /// changes, and never with the reuse switch off. Then each answer goes through the list, and is the same.
    /// reuse: site: where the ship's zones are.
    pub fn ship_zones(&self) -> Option<humanity_ship::zone_finder::Zones<'_>> {
        let ship = self.ship_structure.as_ref()?;
        let made = self.ship_index.as_ref().filter(|(rev, _)| {
            humanity_core::reuse::keeps(Some(*rev), self.ship_rev, humanity_core::reuse::enabled()) && !self.construction_active
        });
        Some(made.map_or_else(|| ship.into(), |(_, index)| index.on(ship)))
    }

    /// Once a frame, before anything asks: look the ship over again if it has changed. `rooms` are its rooms (`WorldArea::room_bounds`).
    pub fn index_ship(&mut self, rooms: &[humanity_ship::room_types::RoomBounds]) {
        let Some(ship) = self.ship_structure.as_ref().filter(|_| humanity_core::reuse::enabled()) else {
            self.ship_index = None;
            return;
        };
        if self.ship_index.as_ref().is_none_or(|(rev, _)| *rev != self.ship_rev) {
            self.ship_index = Some((self.ship_rev, humanity_ship::zone_finder::ZoneIndex::of(ship).with_rooms(rooms)));
        }
    }
}

impl Default for BuildArea {
    fn default() -> Self {
        Self {
            machine_labels: Vec::new(),
            structure_prompt: String::new(),
            selected_machine: None,
            machine_card_recipe: None,
            machine_card_recipe_options: Vec::new(),
            machine_card_container: None,
            machine_card_take_pending: false,
            machine_card_storable: Vec::new(),
            machine_card_store_pending: None,
            machine_card_container_note: None,
            machine_card_can_clean: false,
            machine_card_clean_pending: false,
            machine_card_fluid_actions: Vec::new(),
            machine_card_fluid_pending: None,
            machine_card_stores: false,
            machine_card_meal: false,
            tower_configs: Vec::new(),
            placed_items: Vec::new(),
            tower_compat: Vec::new(),
            blueprints: Vec::new(),
            build_placing: None,
            build_status: String::new(),
            machine_day_energy: Default::default(),
            showroom_active: false,
            showroom_turned: None,
            construction_active: false,
            conduit_from: String::new(),
            conduit_to: String::new(),
            conduit_kind: "water".to_string(),
            construction_console_input: String::new(),
            construction_console_output: String::new(),
            construction_save_note: String::new(),
            construction_rooms: Vec::new(),
            construction_room_types: Vec::new(),
            room_type_registry: Default::default(),
            construction_add_type: String::new(),
            construction_remove: None,
            construction_plan_view: false,
            construction_selected_room: None,
            construction_height: 3.0,
            construction_level: 0,
            construction_dirty: false,
            construction_machines_dirty: false,
            construction_unsaved: false,
            ship_structure: None,
            ship_rev: 0,
            ship_index: None,
            construction_zone: 0,
            construction_storeys: Default::default(),
            water: Default::default(),
            construction_zone_delete_arm: false,
            construction_corridor_from_zone: 0,
            construction_corridor_to_zone: 0,
            construction_corridor_lat: 0.0,
            construction_corridor_door_w: 2.0,
            construction_corridor_door_h: 2.2,
            construction_corridor_width: 3.0,
            construction_corridor_glass: false,
            construction_corridor_error: String::new(),
            construction_structure_dirty: false,
            construction_wall_mode: false,
            construction_wall_guard: false,
            construction_wall_start: None,
            construction_cursor_world: None,
            construction_wall_selected: None,
            construction_machine_selected: None,
            construction_light_selected: None,
            construction_light_ring_hover: None,
            build_char_pos: None,
            construction_grid_snap: true,
            construction_dev_overlay: false,
            construction_sun_override: false,
            construction_sun_override_hour: 12.0,
            construction_undo_depth: 64,
            construction_palette_category: String::new(),
            construction_palette_expanded: false,
            construction_place_type: None,
            construction_place_light: None,
            construction_structure_type: None,
            construction_place_conduit_node: false,
            zone_add_type: String::new(),
            construction_zone_selected: None,
            rail_edge_from: 0,
            rail_edge_to: 0,
            construction_structure_selected: None,
            construction_focus_request: None,
            construction_object_filter: String::new(),
            construction_multi: std::collections::HashSet::new(),
            construction_locked_types: std::collections::HashSet::new(),
            construction_hidden_types: std::collections::HashSet::new(),
            construction_road_node_selected: None,
            construction_conduit_node_selected: None,
            construction_connection_selected: None,
            construction_structure_yaw: 0.0,
            construction_structure_place_y: 0.0,
            construction_road_from: 0,
            construction_road_to: 0,
            construction_road_class: String::new(),
            construction_road_width: 4.0,
            construction_dimension_overlay: true,
            construction_show_helpers: true,
            construction_save: false,
            showroom_backdrop: 0,
            showroom_backdrop_names: Vec::new(),
            showroom_confirm: false,
            showroom_mode: 0,
            edit_look: Default::default(),
            showroom_return_to_picker: false,
            showroom_cancel: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BuildArea;

    /// A CHANGED SHIP IS NEVER ASKED THROUGH THE OLD INDEX: with two of its rooms changed about, both answer by where they
    /// are now, before the next frame looks the ship over and after it; and in the build editor, which moves rooms while the
    /// ship's number stays.
    #[test]
    fn a_changed_ship_is_not_answered_by_what_was_kept() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, None).expect("the shipped ship");
        let mut build = BuildArea { ship_structure: Some(ship), ..Default::default() };
        build.index_ship(&[]);
        let (first, second) = (build.ship_structure.as_ref().unwrap().zones[1].id.clone(), build.ship_structure.as_ref().unwrap().zones[2].id.clone());
        let answers = |b: &BuildArea| [&first, &second].map(|id| b.ship_zones().and_then(|z| z.index_of(id)));
        assert_eq!(answers(&build), [Some(1), Some(2)]);

        build.ship_structure.as_mut().unwrap().zones.swap(1, 2);
        build.ship_rev += 1;
        assert_eq!(answers(&build), [Some(2), Some(1)], "before the next frame");
        build.index_ship(&[]);
        assert_eq!(answers(&build), [Some(2), Some(1)], "after it");

        build.ship_structure.as_mut().unwrap().zones.swap(1, 2);
        build.construction_active = true;
        assert_eq!(answers(&build), [Some(1), Some(2)], "in the build editor");
    }
}
