# The build editor: editing your home, and building pieces in the world

**Status (2026-12-11):** Built. There are two ways to build, and both are live:
- **The B editor** (the construction page): an orbit-camera editor over your home's design. First
  shipped v0.455 (room walls), rebuilt v0.532 to v0.603 as a fixed outer box with freely drawn
  interior walls (STATUS.md, "Construction editor v2 rebuild"), ship zones v0.754, storeys in ship
  homes increment 7 (2026-10-20/21), saving into the character's own save outside the Dev mode
  since 2026-10-04 (`src/engine/own_home.rs`), autosave since v0.791.
- **A blueprint in hand** (from the Workshop page): a see-through ghost that follows the
  crosshair, E builds the piece where the ghost stands (2026-09-27, `src/engine/build_place.rs`),
  aboard or on a planet; in a shared world the server keeps the shell pieces (ship homes
  increment 5, 2026-10-05).

Planned but not built: the framing generator and the structural pass of
[construction-architecture.md](construction-architecture.md) (section 7 below says what of that
plan exists). Dormant: the legacy room-box editor, still in the page for a ship that fails to
assemble.

**Code:** `src/gui/pages/construction.rs` and `construction/` (the panels),
`src/engine/editor.rs` and `editor_storeys.rs` (the viewport), `src/engine/frame_build_ghosts.rs`,
`frame_build_gizmos.rs`, `frame_build_helpers.rs` (what the view draws), `frame_save_editor.rs`
(edits applied and saved), `src/engine/own_home.rs` (where saves go),
`crates/humanity-ship/src/storey_edits.rs`; for a blueprint in hand `src/engine/build_place.rs`,
`planet_build.rs`, `shared_build.rs` and `crates/humanity-systems/src/construction/`.

**Checked against the code 2027-01-01:** roads and rail tracks are one graph with one panel; the separate rail graph is gone.

**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

**Data:** `data/homes/<kind>.ron`, `data/machines/<kind>.ron`, `data/ship/` (the generated ship, read only),
`structure_types.ron`, `wall_materials.ron`, `opening_styles.ron`, `lock_types.ron`,
`data/lighting/light_types.ron`, `data/rooms.ron`, `data/blueprints/basic.ron` (blueprints),
`data/keybinds.toml`.
**Related:** [home-and-ship-structure.md](home-and-ship-structure.md) (what the editor edits: the
data and how it becomes walls), [home-machines.md](home-machines.md) (the machine half),
[structure-pieces.md](structure-pieces.md), [home-grid.md](home-grid.md) (section 17),
[ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md) ("Editor (C2)"),
[shared-building.md](shared-building.md), [ship-homes-increment-5-plan.md](ship-homes-increment-5-plan.md),
[world-interactions.md](world-interactions.md),
[movement-aboard.md](movement-aboard.md).

## 1. What it is for

Your home aboard the ship is a design you can change from inside the game: move a wall, cut a
door, add a floor above, place a solar array, wire it to a battery. The B editor is that tool. It
edits the same data file an AI or a modder edits by hand, so a person, a script and the editor
all change one thing.

The second path, a blueprint in hand, is how a player builds out in the world with materials
they carry: a wall, a roof, a bed, a chest, a campfire, on the deck aboard or on a planet's
ground. Those pieces are entities in the simulation, not part of the home's design file.

| | B editor | Blueprint in hand |
|---|---|---|
| Opens with | B (`build_editor` in `data/keybinds.toml`) | Build in the Workshop page |
| Camera | Free orbit camera over the home | First person, a ghost at the crosshair |
| Edits | The home design (walls, openings, slabs, pieces, lights, machines, lines) | Spawns `Structure` entities from `data/blueprints/basic.ron` |
| Costs | Machines cost their item in Normal; walls and pieces are free | Every blueprint costs its materials and build time |
| Kept in | The design file (Dev) or the character's save (Normal, Creative) | The save (`WorldSave::constructions`) or, shared, the server |
| Seen by others | No: neighbours are drawn as the default design | Shared pieces, yes |

## 2. How the B editor works

### 2.1 Opening and closing

1. B reaches `frame_keys.rs:770`, which calls `editor::toggle_build_editor` (`editor.rs:2066`). The
   dev IPC's `{"build_editor":"1"}` runs the same function (`src/engine/ipc.rs`), so a rig opens
   it the way a player does.
2. A guest whose home is put away (no plot on this server) gets the notice `GUEST_NO_EDITOR`
   (`src/engine/home_plot.rs:209`) and the editor stays shut.
3. On open it drops anything held, forces one rebuild so the machine pick volumes are in the
   editor's space (`construction_structure_dirty`), marks that rebuild as not an edit
   (`construction_entry_rebuild`, so it never arms the autosave: `arms_autosave`), and loads the
   room types from `data/rooms.ron` for the zone panel.
4. Next frame `frame_save_editor.rs:124` lifts the camera into a free orbit around where the
   player stood (drag to orbit, middle-drag to pan, wheel to dolly, WASD to fly, Space and Shift
   for up and down) and places the build avatar (`seed_build_avatar`) on the player's storey.
5. On close the player stands where the avatar was left, or where they stood
   (`home_plot.rs` `editor_close_spot`).

### 2.2 The page

`construction.rs:37` `draw` picks the editor. When the ship assembled (`state.ship_structure` is
`Some`, the normal case) it is `draw_wall_editor` (`:688`); otherwise the legacy room-box editor
over `humanity_ship::fibonacci` runs (dormant: only the fallback layout uses it).

- **Left panel:** the ship zone being edited (`ship_tools.rs`), corridors, plots and districts
  (Dev mode only), the storey selector and floor-slab tools (`storeys.rs`), a status hint for the
  active tool, an object search, an "Options / Dev" fold (grid snap at 0.25 m, the dimension
  overlay, helper gizmos, the sun switch, a sun-angle override, undo depth 1 to 4096), the unified
  object browser, the utility-line editor, lights, conduit nodes, roads, zones, rail, and the
  console. Save home and Close are pinned at the bottom.
- **Right panel:** whatever is held (a building's details and connection points before you drop
  it) or whatever is selected: a wall with its corners, openings, styles and locks; a light; a
  machine; a structural piece; a zone; a connection; a floor slab.
- **Footer palette** (`draw_palette`, `:3579`): one bar, three data sources. "Structure" from
  `structure_types.ron` (`structure::palette_categories`), "Lights" from `light_types.ron`, then
  the machine catalog's categories (`MachineHome::palette_categories`). Click an item to hold
  it; click it again to put it down.

### 2.3 What a player can place

Everything the editor makes lives in the edited zone's body, a `HomeStructure`
(`crates/humanity-ship/src/home_structure.rs`): a fixed outer box (`width`, `depth`, `height`)
with:

| Thing | Field | How it is made |
|---|---|---|
| Interior walls and guards | `walls: Vec<InteriorWall>` (`a`, `b`, `base`, `height`, `material`, `openings`, `thickness`) | The Wall or Guard palette item: click corners, right-click to finish |
| Doors and windows | `InteriorWall::openings` | The wall's detail panel; style from `opening_styles.ron`, lock from `lock_types.ron` |
| Floor slabs (storeys) | `floors: Vec<FloorSlab>` | The slab tool in the storey section |
| Stairs, ramps, ladders, elevators, teleporters, train platforms, roads, decks, handrails | `structures: Vec<PlacedStructure>` | The Structure palette; `[` and `]` turn 15 degrees; "Place at height" lifts it |
| Lights | `lights: Vec<PlacedLight>` | The Lights palette |
| Pools and spouts | `water: HomeWater` | The "Pools and spouts" palette: click a floor or a bowl; press and pull a spout (2026-12-24, [water-effects.md](water-effects.md) section 5) |
| Spawn point | `spawn` | Drag the build avatar |
| Roads and rail tracks (one graph since 2027-01-01), zones | `road_nodes`, `road_edges`, `zones` | Their panels |

Machines live in the other half of the home, a `MachineHome` (`crates/humanity-ship/src/machines.rs`):
instances, utility connections and the conduit graph. Drag from a machine's port onto another
machine with the same utility to wire them, or onto a conduit node to branch onto a main line
(`frame_mouse.rs`, the release branch). Wiring a line counts as practice for that trade
(`skills::practice`, `connect.<utility>`).

**Paying for machines** (`editor.rs` `pay_for_machine`): in Normal a machine takes one of its
item, the `<type>_0` row of items.csv, from the backpack, else from the home's storage when it is
in reach. Creative and Dev place for free (`Capability::FreeResources`). Removing a paid machine by
any path gives the item back (`own_home::refund_removed_machines`, every frame before the undo
tick); an undo that brings one back takes the item again, or is refused
(`own_home::settle_restore`). The ship's own machines are read-only unless ship editing is allowed
(`sync_ship_machine_lock`, `config::ship_editing_allowed`: Dev mode and not in a shared world).

### 2.4 Clicks, picks and snapping

A left click in the view (`frame_mouse.rs:46`) goes to the first of these that takes it: the held
conduit-node tool, the wall tool, a held machine, a held light, a held structure, the Pool or Spout tool, then the gizmos
in order (opening resize handles, opening move cubes, wall corner orbs, the build avatar, road and
conduit nodes, pools and spouts, strip-light points, light rotation rings, corridor door mouths, lights, structures,
in-world screens, machine ports, machines, pipes, floor slabs, wall faces, zones), and last the
legacy room grab. A type marked locked or hidden in the browser is skipped. A press on a corner
or opening gizmo that never moves 6 pixels (`DRAG_THRESHOLD_PX`) is a tap: it selects that wall
instead of moving it.

Snapping (`src/engine/geom.rs`):
- `snap_node_position`: a corner snaps to another corner within 0.6 m (and is quantized so the two
  become one corner), else to the box edge within 0.5 m, else to the 0.25 m grid when grid snap is
  on, always inside the box.
- `snap_to_alignment`: a dragged object lines up with another's X or Z within 0.3 m, and a guide
  line shows which.
- A new wall is drawn on the chosen storey's floor and rises to the next floor
  (`storey_edits::new_wall_on_storey`); a guard is a 1.0 m balustrade wall (`new_guard_on_storey`).

### 2.5 Storeys

A home's storeys are not stored: they come from its floor slabs (`HomeStructure::storeys`). The
editor works on one at a time (`StoreyEditor::chosen`, `construction/storeys.rs`):
- **The cut-away** (`editor_storeys.rs` `cut_away_body`, `follow_storey_view`): while you work on a
  storey with others above, the home is drawn without them. Only the drawing is cut: rooms,
  lights and what a player walks on stay whole.
- **The floor pick** (`storey_floor_hit`): clicks land on the chosen storey's floor; above the
  ground, on its plane even where no room is yet.
- **The slab tool** (`SlabDraw::Above` draws the floor of the storey above, a new storey 3.0 m up
  if there is none; `SlabDraw::Here` adds more of the chosen storey's floor). A new slab is
  0.25 m thick (`NEW_SLAB_THICKNESS_M`); a side under 0.25 m is ignored (`MIN_SLAB_SIDE_M`). Corners
  drag (`move_slab_corner`); removing a storey's last slab removes the storey.

The editing rules themselves (which storey, the names, what a removal leaves standing) are pure
functions in `crates/humanity-ship/src/storey_edits.rs`, shared by the view, the panel and the
console.

### 2.6 What the view draws

Three frame stages draw the editor's overlays, each skipping until the world's renderer exists:
- `frame_build_ghosts.rs`: the placement ghost of the held palette item on the floor under the
  cursor, the wall tool's corner marker and preview wall, and which gizmo the cursor hovers
  (`editor::compute_construction_hover`, so hover and grab use one test).
- `frame_build_gizmos.rs`: the light fixtures (drawn in play too), each light's centre diamond and
  range rings, the pools' and spouts' handles and lines (`water_tools.rs` `draw`), and the corridor door-mouth handles.
- `frame_build_helpers.rs`: bounds boxes on structures and machines, road and conduit node markers
  (behind the "Helper gizmos" switch), the build avatar and its drag pyramid, and the cyan opening
  cubes.

### 2.7 Undo, redo, duplicate

`editor.rs:94` `construction_history_tick` snapshots the structure and the machines
(`EditorSnapshot`, never the selection). It checkpoints only while the left button is up, so one
drag, of a gizmo or a slider, is one step. Opening the editor starts a fresh history. Ctrl+Z,
Ctrl+Shift+Z or Ctrl+Y, and Ctrl+D (duplicate the selection) are the `undo`, `redo` and
`duplicate` actions in `data/keybinds.toml`.

### 2.8 Saving

1. Any edit sets `construction_structure_dirty` or `construction_machines_dirty` (a pool's or a spout's only
   `water.edited`: nothing is rebuilt for it);
   `frame_save_editor.rs` rebuilds the home (`home_meshes::rebuild_homestead`) or just the machines
   the same frame, so the change shows at once, and arms `construction_unsaved`.
2. **Save home** sets both save flags. `frame_save_editor.rs:383` stamps the avatar's spot as the
   spawn (ground floor only, `spawn_from_avatar`), drops corridor rows that no longer resolve, and
   calls `own_home::keep_edits_now`.
3. **Where it goes depends on the play mode** (`own_home::keep_editor_edits`):
   - Dev (`Capability::DefaultHomeAuthoring`): `write_data_files` writes the home design to
     `data/homes/<kind>.ron` (`ShipStructure::save_assembled`; the ship itself is generated from
     `data/ship/` and never written, since 2026-12-18), only with ship editing allowed (offline) the
     ship's machines, then
     the household's machines to `data/machines/<kind>.ron`. These files are the default home
     every new player starts from.
   - Normal and Creative: `keep_own_home` captures the home design and the machines into the
     character's save (`WorldSave::home`, `persistence::SavedHome`); no data file is written. At
     world load that design replaces the file's on the player's plot, if it fits
     (`ShipStructure::assemble_from_own`). The first edit outside Dev makes the home the
     character's own (`own_home_live`).
   - Dev with the character's own home picked on the Home page (`SettingsState::dev_own_home`,
     2026-12-23) keeps it in the save the same way. In Dev the panel says above **Save home** which of
     the two homes it is changing.
4. **Autosave** (`editor.rs:318` `autosave_ship_structure`): once a minute while something is
   unsaved, and at once when the window closes. It skips the spawn stamp and the corridor pruning.

A home's two halves are saved together on purpose: machines stand at zone-local metres inside the
design's walls (`own_home.rs`, "STRUCTURAL EDITS GO INTO THE SAVE TOO").

### 2.9 The console and the read surface

The left panel's console (`exec_construction_command`, verbs in `CONSOLE_VERBS`,
`construction.rs:1762`) edits the same body the gizmos do: `add_wall`, `add_door`, `add_window`,
`set_style`, `add_lock`, `add_light`, `add_structure`, `add_layer`, roads, `storey`, `add_slab`,
`rm_slab`, `slab_glass` and their removals; `help` lists them. Every rebuild writes the edited
zone's body to `debug/home_snapshot.json` (`home_meshes.rs`, `to_introspection_json`) so an AI can
read what is being built.

## 3. How a blueprint in hand works

1. Build in the Workshop page puts the blueprint in hand (`GuiState.build.build_placing`).
   `build_place.rs:298` `frame` runs each frame: it asks for the ghost's pose and writes the hint.
2. **Where:** aboard, in the home frame on the deck; on a planet, in the build site the player
   stands in (`planet_build.rs:341` `ghost`, `construction::site::PlanetSite`). Open space, a
   vehicle, flight and the sea are refused, and the hint says so.
3. **The pose** is `construction::placement::placement_pose` (`placement.rs:230`): x and z on the
   1 m grid (`GRID_M`), quarter turns, y on the floor or, for `mount: OnTop`, on top of the
   `snap_to` pieces under it on the player's own storey (a roof on walls).
4. **Keys** (`build_place::key_action`): Interact (E) builds where the ghost stands and keeps the
   piece in hand; the Toggle roof key (R) turns it a quarter; the Swing key (F) takes down the
   finished piece in view within 8 m (`take_down_plan`: every material back, a fire's burnt logs
   excepted, a store that still holds anything refused); Esc puts it down. Held-key repeats do
   nothing, so holding E cannot stack walls.
5. **Building:** E sends a `BuildRequest` with that pose. The `ConstructionSystem` (registered in
   `src/engine/sim_boot.rs:384`) checks the spot, takes the materials and builds over the
   blueprint's `build_time`. What a finished piece does when used is
   [world-interactions.md](world-interactions.md).
6. **In a shared world** `shared_build::gate` (`shared_build.rs:175`) decides first: on your own
   plot, the Dev mode exempt offline. A blueprint marked `shared: true` in `basic.ron` (the shell
   pieces) is sent to the relay and drawn only once the relay says it is kept, per frame (`plot:p3`,
   `zone:commons`). The contract is `crates/humanity-systems/src/construction/shared.rs`; the design
   as built is [ship-homes-increment-5-plan.md](ship-homes-increment-5-plan.md), its reasoning
   [shared-building.md](shared-building.md).

The rules for blueprints themselves (materials, build time, `provides`, `stations`, doorways,
fires) are the construction system's, in `crates/humanity-systems/src/construction/mod.rs`.

## 4. Data and modding

| File | Format | What it holds | Reload |
|---|---|---|---|
| `data/homes/<kind>.ron` | RON, `HomeDesign` | A home's body: the box, walls, openings, slabs, pieces, lights, spawn | Read at world load; the editor writes it in Dev |
| `data/homes/shipped/<id>.ron` | RON | What the exe embeds: the designs the neighbours' plots are drawn as, and each kind's default | Compiled in; a test checks it matches |
| `data/machines/<kind>.ron`, `ship.ron` | RON, `MachineHome` | Machines, connections, conduit graph | World load; the editor writes it in Dev |
| `data/ship/` | RON, TOML | The generated ship: the drums, the generator's rules and zone kinds, the space program, the orders, the shared places and the home pod, from which its zones, streets and plots are made at every load (`ring_plots::world_ship`) | World load and the relay's start; never written by the game (2026-12-18) |
| `data/blueprints/structure_types.ron` | RON list | The Structure palette: `id`, `label`, `category`, `kind`, `shape`, `size` (m), `steps`, `anchors`, `note` | **Compiled in** (`include_str!`): a change needs a rebuild |
| `data/lighting/light_types.ron` | RON list | The Lights palette | **Compiled in** |
| `data/blueprints/wall_materials.ron` | RON list | Wall materials by numeric `id`, `default_thickness_m`, `form` (guard) | **Compiled in** (`home_structure.rs:962`) |
| `data/blueprints/opening_styles.ron`, `lock_types.ron` | RON lists | Door styles and anchors; lock kinds | **Compiled in** (`door_anim.rs:207`, `lock_types.rs:77`) |
| `data/blueprints/basic.ron` | RON | Blueprints for building in hand | `BlueprintRegistry`, loaded in `src/engine/registries.rs` |
| `data/keybinds.toml` | TOML | `build_editor`, `undo`, `redo`, `duplicate`, `rotate_piece_left/right` | Live (the file says so) |

A modder can safely add a structure type (one entry, no code, though today it needs a rebuild),
a wall material, a light type, or edit a home design in a text editor. Two rules: a home design
must still fit every plot of its kind (`save_assembled` checks this before writing the ship file),
and a change to a shipped design moves the pinned hashes in
`crates/humanity-ship/src/ship_structure.rs` (the storey-fields test near line 4250), which must be
re-pinned on purpose with a reason in the commit.

## 5. Interfaces

- **Calls in:** the B key and the dev IPC verb `build_editor` (`ipc.rs`, also reported in the state
  JSON as `build_editor`); Save home and Close on the page; the console.
- **GuiState fields** (`src/gui/mod.rs`): `construction_active`, `construction_zone`,
  `construction_storeys`, `construction_place_type`, `construction_structure_type`,
  `construction_place_light`, `construction_wall_mode`, `construction_*_selected`,
  `construction_*_dirty`, `construction_save`, `home_machines_save`, `construction_unsaved`,
  `ship_structure`, `home_machines`, `own_home`.
- **EngineState** (`src/engine/state.rs`): `construction_history`, `construction_grab`,
  `construction_node_grab`, `construction_port_drag`, `construction_cam_active`.
- **Calls out:** `home_meshes::rebuild_homestead` and `rebuild_machine_objects`;
  `own_home::keep_edits_now`; `ShipStructure::save_assembled`; `MachineHome::save`;
  `skills::practice` (`lay_out`, `connect.<utility>`).
- **Play mode** (`src/config.rs`): `Capability::FreeResources`, `DefaultHomeAuthoring`,
  `ShipStructureEditing`.

## 6. Rules that must stay true

- **Opening the editor is not an edit.** `arms_autosave` keeps the entry rebuild from arming the
  autosave (`editor.rs` `autosave_tests::opening_the_editor_is_not_an_edit`).
- **Outside Dev no data file is written** (`own_home.rs`; tests in its `mod tests`). Breaking this
  lets a Normal player put a free machine into every character's default home.
- **Normal pays for machines; removal refunds.** `editor.rs` `machine_cost_tests`.
- **A drag is one undo step**, and undo never restores the selection.
- **Snapping keeps seals airtight:** shared corners are made byte-identical by
  `quantize_corner` (`geom.rs` tests).
- **A saved ship file always re-loads:** broken corridors are pruned and `validate()` runs before
  the ship file is written.
- **Storey edits stay pure** in `storey_edits.rs`, with the engine half tested in
  `src/engine/editor_storeys_tests.rs`.
- **Shipped designs do not move by accident:** the pinned hashes in `ship_structure.rs`.
- Proven in the real game: `just verify-storeys` (walks the homestead's storeys) and
  `just verify-shared-build` (shared pieces through a relay).

## 7. Limits, known gaps, and what exists of the plan

**What exists of [construction-architecture.md](construction-architecture.md)** (the v0.456 plan,
2026-06-15):
- Step 1, the room-placement editor, shipped v0.459, and its section (g) canvas (v0.463), 3D grab
  (v0.466) and openings as placed objects (v0.469). That room-box model is now only the fallback
  editor: the boundary layer became the fixed box with interior wall segments at any angle
  (`InteriorWall`, v0.534), close to the plan's "NEXT" step (oriented wall segments).
- Multistory took the plan's "multi-level room" shape, floor slabs inside one body (increment 7),
  rather than stacked rooms; vertical circulation is a placeable piece type (v0.583).
- Step 2, the framing generator and `framing_rules.ron`: **not built** (no code, no file).
- Step 3, the structural solver: **a tested spike only** (`construction/solver.rs`, v0.471, wrapped
  by `structural.rs`'s `StructuralAnalyzer`). Nothing outside those two files calls it.
- Steps 4 to 6 (destruction, a planar wall graph, SDF hulls): **not built**. The plan's file paths
  (old `src/ship/fibonacci.rs`, `csg.rs`) predate the crate split; `csg.rs` no longer exists.

**Gaps today:**
- **Your edited home is yours alone.** Other players see the default design on your plot
  (`crates/humanity-ship/src/neighbours.rs`, "until homes are shared").
- **Five palettes are compiled into the exe** (structure types, light types, wall materials,
  opening styles, lock types, each `include_str!` into a `OnceLock`): a Notepad edit needs a
  rebuild, against the 2026-12-08 rule that values a person might change live in reloadable data.
- **Only machines cost anything in the editor.** Walls, slabs, pieces and lights are free in every
  mode (`try_place_structure`, `try_place_held_light` take nothing); building in hand is the path
  that spends materials.
- **The console's `set_material` help lists materials 1 to 8**; `wall_materials.ron` has 10 (9 and
  10 are balustrades).
- **`debug/home_snapshot.json` is written relative to the working directory** on every rebuild,
  not under the data folder.
- **The page's words are mostly not from `data/i18n/en.json` yet:** its literal budgets are 221
  (`construction.rs`), 43 (`ship_tools.rs`) and 24 (`storeys.rs`) in
  `tests/i18n_literal_budget.txt`, and 280 controls without a hint in `tests/hint_budget.txt`.
- The legacy room-box editor (the body of `draw` after its first branch, and
  `draw_floorplan_canvas`) still compiles for the fallback layout.

## 8. What is next

Written plans:
- [construction-architecture.md](construction-architecture.md) steps 2 to 6 (framing, structure,
  destruction, organic walls). No date.
- Shared homes (neighbours drawn as the player's own design) is named as future in
  `neighbours.rs`; see [ship-homes-and-logistics.md](ship-homes-and-logistics.md).
- [room-finishes.md](room-finishes.md) rung 3 and [spline-routing.md](spline-routing.md) later
  rungs extend what the editor places (the humanity-ship crate card lists both as open work).

Suggestions (this writer's, not plans): load the five compiled-in palettes through the data
store with hot reload; build the console's verb list and material help from the data it names.

## 9. Where to look

- `src/gui/pages/construction.rs`: the page; `draw_wall_editor` (`:688`), `draw_palette` (`:3579`),
  `CONSOLE_VERBS` (`:1762`).
- `src/gui/pages/construction/storeys.rs`, `ship_tools.rs`, `finishes.rs`: storeys; zones,
  corridors, plots; room and wall finishes.
- `src/engine/editor.rs`: picks, placement, drags, undo, autosave, `toggle_build_editor` (`:2066`).
- `src/engine/editor_storeys.rs`: the cut-away, floor pick and slabs.
- `src/engine/water_tools.rs`, `src/gui/pages/construction/water.rs`: the Pool and Spout tools.
- `src/engine/geom.rs`: snapping and gizmo ray tests.
- `src/engine/frame_mouse.rs`: the click order. `src/engine/frame_keys.rs`: B, undo, rotate.
- `src/engine/frame_build_ghosts.rs`, `frame_build_gizmos.rs`, `frame_build_helpers.rs`: overlays.
- `src/engine/frame_save_editor.rs`: the editor's camera, edits applied, Save.
- `src/engine/own_home.rs`: Dev writes files, Normal and Creative keep a save; payments.
- `crates/humanity-ship/src/storey_edits.rs`, `home_structure.rs`, `ship_structure.rs`
  (`save_assembled`, `:2119`), `structure.rs`, `machines.rs`.
- `src/engine/build_place.rs`, `planet_build.rs`, `shared_build.rs`: a blueprint in hand.
- `crates/humanity-systems/src/construction/placement.rs`, `shared.rs`, `site.rs`, `mod.rs`.
- Tests: `editor.rs` (`autosave_tests`, `machine_cost_tests`), `src/engine/editor_storeys_tests.rs`,
  `own_home.rs` `mod tests`, `geom.rs` tests, `build_place.rs` tests, `src/engine/shared_build_tests.rs`;
  rigs `just verify-storeys`, `just verify-shared-build`.
