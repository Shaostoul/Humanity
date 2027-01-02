# Home and ship structure: how the mothership and a home are written as data and become walls, floors, doors and collision

**Status (2026-12-11):** Built. The zone model (`ShipStructure`, v0.754, increment A of
[ship-superstructure.md](ship-superstructure.md)), generated corridors (increment B), the hull wrap
(increment D), the ship and the home split into two files (ship homes increment 1a, 2026-10-03,
[ship-homes-and-logistics.md](ship-homes-and-logistics.md)), neighbours drawn on every other plot
(increment 2), storeys made from floor slabs (increment 7, 2026-10-20,
[ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md)) and open shell spans (Row Street,
2026-11-13, [home-grid.md](home-grid.md) section 17; no shipped zone or design used one from the
deletion of the draft homes and Row Street on 2026-12-11 until the homestead's `open_shell` round
its whole edge, 2026-12-18). Dormant: `crates/humanity-ship/src/assembly.rs` (a wall
expanded from `data/assemblies/*.ron` into members and fasteners; only its own tests call it) and the
road graph with the cars on its rail tracks. Planned work is in section 7.
**Code:** `crates/humanity-ship/src/ship_structure.rs`, `home_structure.rs`, `wall_collision.rs`,
`sight.rs`, `standing.rs`, `door_panels.rs`, `ship_space.rs`, `levels.rs`, `neighbours.rs`,
`room_types.rs`, `starts.rs`, `storey_edits.rs`, `hull.rs`; the engine's `src/engine/home_meshes.rs`,
`world_sim.rs`, `home_plot.rs`, `save_slot.rs`, `own_home.rs`, `frame_save_editor.rs`.

**Checked against the code 2027-01-01:** roads and rail tracks are one graph (`road_nodes`, `road_edges`); `rail_nodes` and `rail_edges` are gone.
**Checked against the code 2026-12-21:** the design's fields, the parks and commons on the ring (section 2.1: `ship_structure.rs`, `ring_plots.rs`, `data/homes/shipped/`) and what moves with a home (section 2.2: `src/engine/home_plot.rs`).
**Checked against the code 2026-12-20:** section 2.1's shipped kinds (`data/homes/shipped/homestead.ron`, `data/homes/starts.ron`, `ring_plots.rs`); section 2.5's character-select avatar (`src/engine/world_load.rs`, `data/rooms.ron`).
**Checked against the code 2026-12-19:** the world ship is the steel ship on the 34 x 55 m plot.
**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

**Data:** `data/ship/` (the generated ship), `data/homes/<kind>.ron`, `data/homes/shipped/<kind>.ron`,
`data/homes/starts.ron`, `data/rooms.ron`, `data/rooms/room_actions.ron`, and the catalogs in
`data/blueprints/` (section 3). **Related:** [the crate card](../crates/humanity-ship.md),
[world-load-sequence.md](world-load-sequence.md), [world-frames-and-coordinates.md](world-frames-and-coordinates.md),
[hot-reload.md](hot-reload.md), [structure-pieces.md](structure-pieces.md), [home-grid.md](home-grid.md),
[minimum-home.md](minimum-home.md), [the-mothership.md](the-mothership.md).

## 1. What it is for

Every pressurized space aboard is one primitive: a fixed outer box (its **shell**, a floor, four
walls and a roof) with freely drawn interior walls, doors and windows cut into them, floor slabs that
make upper storeys, placed pieces (stairs, lifts, ladders), lights and labelled volumes. A player's
home is one such box; so is the Commons, a street, a cabin hall. The ship is a list of these boxes,
called **zones**, in one coordinate frame, joined by straight corridors, with **plots** marking where
homes go.

From a few thousand lines of readable RON the game derives everything a person meets aboard: the drawn
walls and floors, what they walk into, which floor they stand on, what the eye can see past, the door
panels and how they open, the rooms and what each is for, whose air each place breathes, the Maps
page's levels and the relay's rooms and plots. One model, edited the same way by a person in the build
editor and by an AI or a modder in a text editor.

## 2. How it works

### 2.1 Two files in one frame

- **The ship**, generated at every load from `data/ship/` (the generated ship: `drums.ron`, `gen_rules.ron`, `zone_kinds.ron`, `space_program.toml`, `orders/`, `shared_places.ron`, `home_pod.ron`) by `ring_plots::world_ship` into
  `ShipStructure { zones, corridors, plots, default_plot, districts, id }` (since 2026-12-18; the
  hand-made seed ship's file is removed). One frame for the whole ship: metres, y up, the origin at
  plot p1's corner, and the ring's floor laid flat ([ship-generator.md](ship-generator.md) section 11). It holds the shared places (the Commons, General
  Services, the South Commons), each row pair's street and Main Street, 12 homestead plots (p1 to
  p12, one plot each, 34 m along and 55 m round since 2026-12-19), a home pod under each of them, the
  parks and commons across Main Street as plots of their own kind (four parks on the steel ship,
  `park-r23` to `park-r47`: no pod, and nobody can claim one; `shared_cell_plot`), no districts,
  `default_plot: Some("p1")` and `id: "steel_ship"` (drums.ron's `world_ship`). Homes are not zones
  of it: each player's home is a design file (data/homes/<kind>.ron) that the loader places at that
  player's plot as zone "home".
- **A home design**, `data/homes/<kind>.ron`, read into
  `HomeDesign { kind, door, trunk, berth, spots, body }`. It carries no position: `door` is the (x, z) point
  on its shell where a plot's corridor arrives, `trunk` the shaft its machines are measured from,
  `berth` (optional) the rectangle outside its box where its vehicles park, at the homestead's kerb
  ([home-grid.md](home-grid.md) section 12.10), `spots` (optional) where the few pieces of a household
  stand that cannot have their usual place in this house ([home-grid.md](home-grid.md) section 13.3,
  "Moving into another house"), and `body` the box in home-local metres from its min corner.
- **The shipped designs**, `data/homes/shipped/<id>.ron`, compiled into the exe
  (`crates/humanity-core/src/embedded_data.rs`, `HOME_*_RON`) and never written by the game. A kind's
  default design is named after the kind; its others have the kind first (`homestead_tower`). A
  neighbour's plot is drawn as the one its kind's recipe deals it
  ([home-grid.md](home-grid.md) section 13.3, `home_variety::design_of`), a server's save builds its home from the default, and a game with no
  `data/homes/<kind>.ron` of its own starts from the default. In a repo checkout `data/homes/<kind>.ron` is the
  developer's own home, which the Dev mode's editor Save rewrites.

The shipped kinds (body width x depth x height, metres, read from each file's `body`):

| Kind | Body | Door point | Plots |
|---|---|---|---|
| `homestead` | 34 x 55 x 5.0 | (0, 31), the street wall (x = 0): the garden's gate | p1..p12 |
| `park` | 34 x 55 x 5.0 | (17, 55), the wall on Main Street | park-r23, park-r31, park-r39, park-r47 |
| `commons` | 34 x 55 x 5.0 | (17, 55), the wall on Main Street | none on the steel ship: no commons cell falls beside the drawn homes |

(Updated 2026-12-21: the cabin and the two-storey homestead of 1.21 acres are gone. The homestead is
the only home and the only start; the park and the commons are the grid's shared cells, drawn with a
design as a home is and nobody's to live in.) The homestead is the one-person homestead of
[minimum-home.md](minimum-home.md) section 5.1 turned onto the 34 x 55 m plot
([home-grid.md](home-grid.md) section 3): one storey, open to the ring's band roof (`open_roof`),
its trunk at (30.65, 39.5). It has 25 walls, 5 floor slabs (the house's roof and the cool
greenhouse's glass at 3 m, the other three greenhouses' glass at 4 m), 14 lights and 12 zones (the living room, the wet corner, the trunk, the
command center, the lift, the four greenhouses, the coop, the garden and the grass), with its spawn
at (31.675, 35.3) in the living room (counts from `data/homes/shipped/homestead.ron`, read again
2026-12-23). Since 2026-12-22 the kind has four more designs on the same plot, `homestead_tower`,
`homestead_long`, `homestead_courtyard` and `homestead_barn` ([home-grid.md](home-grid.md) section 13.3
says how each stands): the front walk, the trunk, the lift and the spawn are where the first has them. Its plots are
the generated ring's twelve nearest its middle (`ring_plots.rs`'s `PLOTS`), each
`size: (34.0, 6.0, 55.0)`, p1 the nearest.

### 2.2 Putting a home on a plot

`ShipStructure::assemble(design, plot_id)` (`ship_structure.rs`) builds the ship every other module
reads: the ship file, plus the design's body as zone `home` (label "Player Home", first in the zone
list) at the plot's origin, plus the plot's door as the first corridor. `home` is therefore a local
alias for "this viewer's own home". It refuses, with a sentence saying why: a ship file that already
has a zone or corridor named `home`, an unknown plot, a design of another kind than the plot takes, a
body bigger than the plot (`design_fits_plot`), a plot door whose `lat` does not meet the design's door
point (`HomeDesign::door_lat`: for an east or west wall, lat = plot origin z + door z), and a corridor
that would leave the home through some other wall. The result is validated (2.6) and remembers where
it came from in `HomeAssembly` (never saved).

Which design and which plot the engine asks for (`src/engine/save_slot.rs`, `home_for`,
`assemble_start`, `design_of`):

1. The plot is the live save's remembered one (`WorldSave::ship_place`), trusted only when its
   `ship_hash` matches this ship file and the plot takes the start's kind; else the ship's default
   plot of that kind (`default_plot_of_kind`). The kind comes from the save's start in
   `data/homes/starts.ron` (`plot_kind`).
2. The design is the character's own (kept in the save, `src/engine/own_home.rs`; in the Dev mode only
   when it is the home picked there, `config::stands_the_default_home`)
   when it is of that kind and fits; else, in the Dev mode or offline, `data/homes/<kind>.ron`
   (`HomeDesign::load`: disk first, else the built-in copy); else, for a server's save, the shipped
   design (`HomeDesign::built_in`), so every neighbour on a server draws the same home.

A guest (no plot on a server) has the home **put away** (`put_home_away`) at `HOME_AWAY_ORIGIN`,
(-1500, -200, 0) ship metres (x -1000 until 2026-12-23, when the homes came to fill the ring), off the plan and out of view, with everything it holds carried along.
Whatever moves the home (put away, brought back, another plot), the vehicles parked on its berth go
with it, though the berth is on the street outside the plot's box (`home_plot.rs`
`carry_berth_vehicles`, and `carry_saved_berth` for a loaded save; BUG-578).
Saving splits the assembled ship again (`save_assembled`, `ship_file`): the home design is written to
`data/homes/<kind>.ron`, the ship file only with ship editing on, and the home's origin never.

### 2.3 A body

`HomeStructure` (`home_structure.rs`) is the body of every zone and every home. Units are metres; x
and z are measured from the box's min corner (the files label x "east" and z "south" as a drawing
convention; aboard, real north is worked out by `station::compass_north_yaw`).

| Field | What it is | Default |
|---|---|---|
| `width`, `depth`, `height` | the shell box (X, Z, Y) | required |
| `shell_material`, `roof_material` | `wall_materials.ron` ids | 1 steel, 4 glass |
| `walls` | `InteriorWall { a, b, base, height, material, openings, thickness, layers, finish }`: a straight wall from corner `a` to `b`, rising from `base` (the floor it stands on) | `height` 3.0, `base` 0, thickness from the material |
| `openings` (on a wall) | `Opening { kind: Door or Window, at, width, sill, height, style, open_dist, locked, auto_open, control_panel, locks }`; `at` is metres from corner `a`, `sill` from the wall's base | style "swing", `open_dist` 2.6, `auto_open` true |
| `floors` | `FloorSlab { a, b, top, thickness, material, label }`: a level box under the walking surface `top`; Solid or Glass | thickness 0.25, Solid |
| `open_shell` | `OpenSpan`s: stretches of the perimeter with no shell (a garden edge open to a green), marked by a kerb or low wall of `height` | none |
| `lights` | `PlacedLight { type_id, pos, dir, on, color, lumens, range, path, subdivision }`, types from `data/lighting/light_types.ron` (built into the program); none means one automatic light per room | none |
| `spawn` | (x, z) where a person arrives | none: the largest room |
| `structures` | `PlacedStructure { id, type_id, pos, rot_deg, pair }`, types from `structure_types.ron`; ids are stable strings, never list positions | none |
| `zones` | `Zone { id, type_id, origin, size, label, room_type, finish }`: labelled volumes; `room_type` is a `data/rooms.ron` key | none |
| `road_nodes`/`road_edges` | the graph of roads and rail tracks: a track is a road of the class `rail` in `data/blueprints/road_types.ron` | none |

Corners are snapped to a 5 cm grid (`CORNER_GRID` = 20 per metre, `quantize_corner`) on every
rebuild, so two corners meant to meet are byte-identical.

### 2.4 Storeys

Storeys are never declared: `HomeStructure::storeys` derives them from the slabs' tops. A body with no
slabs has one storey from 0 to its height; each distinct slab top (within `STOREY_EPS`, 1 cm) starts
another, which ends at the next one up or the roof. A stairwell or lift shaft is simply where no slab
is. A wall belongs to the storey its `base` is on and parts a storey into rooms only if it stands at
least `ROOM_DIVIDER_MIN_M` (2.0 m) through it, so a 1.0 m guard round a stairwell does not cut a hall
in two. A glass slab is a floor and a lid like a solid one but lets sunlight and lamp light through;
nobody may stand on a glass lid (`standing.rs`). A zone's storey is the one its `origin` y is on.

### 2.5 Rooms

`HomeStructure::detect_rooms` floods each storey between the walls that divide it. The ground storey
floods everywhere; an upper storey only where it has a slab and a zone of that storey says a room is
there. A zone with `room_type: Some("kitchen")` gives the room it covers its id and its function;
`RoomTypeRegistry` (`room_types.rs`) joins that key to `data/rooms.ron` (name, purpose, actions,
access, colour) and `data/rooms/room_actions.ron` (what each walk-up action opens), and
`RoomTypeRegistry::room_bounds` turns each room into the `RoomBounds` the HUD, the farm and the air read.
A room no zone covers is named `room_N` and has no function; in the homestead every room is covered,
so a `room_N` reappearing means a wall stopped short and two rooms merged (its header says so). In the
whole ship the home's rooms keep their raw ids and every other zone's are prefixed `<zone id>:`.

**Where the character-select avatar stands** (2026-09-19, `src/engine/world_load.rs`). The Characters
screen hides the home and draws the avatar on its podium at a place in it, where clothes are changed:
in a room named `respawner` if the home has one, else the room whose type offers `change_outfit` (the action that opens the "wardrobe" page), else
the one offering the look editor ("appearance"), else the spawn room. The room's actions decide,
never a room id, so any home puts it in the right place by naming its room types; in the homestead
it is the studio, whose wardrobe stands in it (`data/rooms.ron`'s "studio"). The walk-up reads the
same actions: a room offering `customize_appearance` is a mirror, one offering `change_outfit` a
wardrobe ([home-grid.md](home-grid.md) section 17.4).

### 2.6 Corridors, plot doors and the shell

A `ShipCorridor { from_zone, to_zone, lat, width, door_width, door_height, glass_top }` is a straight,
axis-aligned tube between two zones (defaults 3.0 m wide, 2.0 x 2.2 m mouths). Its run axis is not
stored: it comes from the clear gap between the two boxes. The corridor owns its door mouths and cuts
an aperture (`ShellCut`) through each zone's shell where it meets it (`shell_cuts_for_zone`), in the
mesh and in the collision. A plot's `door` record makes the corridor from its home. `OpenSpan`s facing
a shared zone that is open there too are cut for walking the same way (`open_span_cuts`), so a
household walks from its yard onto the green and never onto a neighbour's lawn.

`ShipStructure::validate` runs on every load and refuses: no zones, an empty or repeated zone or plot
id, a corridor that does not resolve (unknown zone, no clear axis gap, a run under 0.25 m, a mouth
outside either zone's span), a plot whose parent does not hold it, a plot door on the home zone, and
overlapping plots, zones or corridor tubes (touching is fine). `ShipStructure::load` first drops
corridors that do not resolve and keeps every zone; anything worse moves the file aside (2.9).

### 2.7 From the body to everything else

| What | Where it is made | What reads it |
|---|---|---|
| Meshes | `ShipStructure::generate_meshes` runs `HomeStructure::generate_meshes_with_shell_cuts` per zone, offsets by its origin and merges into one `HomesteadMeshes` (the type in `fibonacci.rs`); glass roofs and opaque roofs go to separate passes | `home_meshes::apply_homestead_meshes` uploads it, reusing GPU slots |
| Walk collision | `wall_collision::ship_wall_segments`: each wall, shell edge and shut door a thin 2D segment with a half-thickness and a height band (`WallSegment::stops_body`) | `EngineState::wall_colliders`, the footing and the collide stage |
| Sight | `ship_sight_segments`, `sight.rs` (`SightBlockers`, `PieceSolid`): 3-D eye-to-target tests by wall height and slab | the HUD's labels, the walk-up target |
| Where to stand | `standing.rs` (`stands_at`, `nearest_standing`): 2.0 m of room over the spot, not a glass lid, clear of walls | placements, the editor's close, spawns |
| Door panels | `door_panels::ship_panel_placements`; motion by style in `humanity_systems::door_anim::panel_motion` | `home_meshes::rebuild_door_panels`, `engine/doors.rs` |
| Air and "aboard" | `ship_space::AirSpaces`, `aboard_at`, `home_air_volume_m3`: the ship's own box grown by a margin, and whose air each place breathes; a home that stands `open_roof` has air of its own only under its own lids (2026-12-22) | `survival_env::ship_spaces`, `frame_station` |
| Levels | `levels::ship_levels`: every distinct storey floor of every body, in ship metres | the Maps page |
| Neighbours | `neighbours.rs`: every plot but your own drawn as its kind's shipped design, with its corridor | the home's meshes |
| Shell | `ship_gen::shell`: the generated ship's surfaces in its zone kinds' colours or materials (`data/ship/zone_kinds.ron`); visual only, no collision (the hull wrap and `hull_profile.ron` were removed on 2026-12-18) | the zone view (`src/engine/zone_view.rs`) |
| Build frames | `build_frames.rs`: `plot:<id>` and `zone:<id>` boxes a built piece is kept in | the game and the relay |
| Door points | `door_points.rs`: every place and corridor mouth, for rigs | the dev IPC |
| Introspection | `HomeStructure::to_introspection_json`, written to `debug/home_snapshot.json` on every rebuild | an AI reading what is being built |

### 2.8 When it is rebuilt

- **World entry**: `world_sim::build` assembles the ship (`home_plot::assemble_for_boot`) and makes the
  meshes, rooms and colliders as data; `world_load::load_world` uploads them
  ([world-load-sequence.md](world-load-sequence.md)).
- **Any build-editor edit**: the editor sets `construction_structure_dirty`; the next frame's
  `frame_save_editor` calls `home_meshes::rebuild_homestead`, which snaps corners, writes the
  introspection file, regenerates the whole ship's meshes (or the storey cut-away), the colliders, the
  room light probes, the hull, the lights and air spaces, re-reads `data/rooms.ron` for the room
  bounds, then the machines, the door panels and the plot carry, timing each part (`cpu.home_rebuild.*`,
  and one log line "Homestead rebuilt: N rooms in ... ms").
- **A relay's welcome that moves the home**, a save switch (`save_slot::build_home`), and, with the
  reuse switch off, every 5 s aboard (`HomeDraw::reuse_off_at`, `engine::home_reuse`).

### 2.9 What happens to a file that will not load

A ship file or home design that does not parse (or a ship file invalid beyond dropping corridors) is
**moved aside, never overwritten**: renamed to `<name>.invalid-<unix seconds>.ron` with a log line
"QUARANTINED to ..." (`quarantine`, `ship_structure.rs`). The built-in copy loads on the next read.
Inside a git checkout it is left where it is, with a log line "LEFT IN PLACE" (BUG-615, 2026-12-21:
a test run renamed the repository's own home design mid-edit), so nothing of it is used until it
loads. Everywhere, a Save of the home refuses to write over a design file that does not load
(`save_assembled`), and says which file and line. If
the ship cannot be assembled at all, the world loads the old Fibonacci layout instead and says so in
an error toast that stays up 12 s, the same words kept on the build editor's page: the file, its line
and the parser's words, then "the old default home is showing instead", and for a field or variant
this version does not know, that an update will fix a newer file (`world_sim.rs` calls
`home_reload::tell_ship_not_assembled`; since 2026-12-19, when it was said in game.log and the build
editor only).

## 3. Data and modding

| File | What it holds | Read | After an edit |
|---|---|---|---|
| `data/ship/` | the generated ship: its zones, streets, plots, home pods and ship id | world entry; the relay at start (`ship_for_relay`) | restart the game (and the relay); offline, a save to `shared_places.ron` rebuilds the home live (`home_reload.rs`) |
| `data/homes/<kind>.ron` | your home of that kind | world entry, a save switch | restart; no file watch |
| `data/homes/shipped/<kind>.ron` | the default every newcomer, neighbour and server gets | compiled in | rebuild the exe (it is in `build.rs` `FINGERPRINT_INPUTS`, so a rig refuses an older exe) |
| `data/homes/starts.ron` | the starts: design, plot kind, households, kit, opening, `own_air`, `home_content`, what already `growing` there | world entry, the relay | restart |
| `data/rooms.ron`, `data/rooms/room_actions.ron` | room types and their walk-up actions | the first world entry and every home rebuild | the next home rebuild picks it up (a build-editor edit, switching character or server); its header says "Hot-reloadable", but no file watch reads it |
| `data/blueprints/wall_materials.ron`, `structure_types.ron`, `zone_types.ron`, `zone_filler.ron`, `extrusion_profiles.ron`, `road_types.ron`, `lock_types.ron`, `room_finishes.ron`, `opening_styles.ron`, `data/lighting/light_types.ron` | the catalogs a body's ids point into | compiled in with `include_str!` | rebuild the exe |

The live-reload picture across the whole game is in [hot-reload.md](hot-reload.md).

**What a modder changes, and where** (all in home-local metres in `data/homes/<kind>.ron`):

- **Move a wall:** change its `a` and `b`. Keep corners on the 5 cm grid. A wall standing upstairs has
  `base: 3.0`.
- **Which kind of door where** (the operator's plan, 2026-12-29: "Awesome!"; the kinds are rows of `data/blueprints/opening_styles.ron`, whose
  head has the same table). A home's front door and a side door are `swing`: a hand opens them and they fall shut behind you, and so does a garden gate (`gate`, of boards with gaps between them: the hens' runs'),
  gently, with the sound of the latch. A room's door is `room`: it stays as you leave it until somebody looks at it and presses E
  (`src/engine/room_doors.rs`). A shop, a cafe, a hall and a workshop have a `shutter`: up from 6 to 22, silent, and at night it
  rises for whoever comes near. A washroom, a clinic and a quiet room `slide`, and so does a greenhouse's door, which is of its glass, in the
  house's wall too (`HomeStructure::greenhouse_beside`). A doorway that stands `open` has its frame and no door in it: the command center, a court's
  gateways (`Opening::has_leaf`); `fixed` is a window's pane, never a door. A door that waits for a hand (`auto_open: false`) and has no panel and
  no lock is opened at its leaf with E (`PanelPlacement::opened_at`): the trunk's access door. What a leaf is made of is in the same rows (`leaf`: colour, sunk fields, slats, handle;
  `humanity_systems::door_leaf`), drawn of its boxes within 20 m and as one slab farther off. A room that has to hold
  its air has a `pressure` door, steel with a wheel on both sides ([ship-life-support.md](ship-life-support.md) 13.9): so far the refuge at the foot of
  the lift. Airlocks are still to come. Each
  computer moves the doors it sees, so a door you shut may still stand open for somebody else in the room.
- **Add or move a door or window:** an `Opening` on the wall; `at` is from corner `a`. The style must be
  an id in `opening_styles.ron`; `home_walk_tests.rs` walks into every room of every shipped home from its front door, so a room nobody can get into, or a
  door nobody can open, is named there; a new kind of
  motion needs a new arm in `door_anim::panel_motion`.
- **Make a room do something:** close it with walls, then add a `Zone` covering it with
  `room_type: Some("<rooms.ron key>")`. Without one it is a nameless `room_N`.
- **Add an upper floor:** add `floors` slabs with the same `top`, walls on them with that `base`, and a
  zone whose origin y is that top; leave a gap in the slabs for the stairs or lift.
- **Change the shell size:** `width`, `depth`, `height`. It must still fit every plot of that kind
  (`design_fits_plot`), or assembly refuses and the game falls back to another design with a log line.
- **Move the front door:** `door` must sit on the shell, and every plot of that kind must have a door
  `lat` that meets it; the plots are in the ship file.
- **The ship:** add a zone, corridor or plot in `ship_structure.ron`. Any change to what one stands on or
  rides changes its hash (`ship_hash`, `same_ship.rs`), so a game and a relay that differ there refuse
  each other as "a different ship". Where only walls and doors differ (`built_hash`) people come in and are
  told; names, looks and lamps may differ without a word (ship-homes-and-logistics.md, "The same ship"). Never author a wall flush with a corridor mouth (two coplanar walls
  z-fight and one has no collision).

Safe practice: after an edit run `just validate-data` and `just test-lib --crate humanity-ship`. An
editor Save rewrites everything below a file's header comment, drops comments in the body and drops
fields the running build does not know, so keep durable notes in the header or a design doc.

**In the app:** the build editor (B, `src/gui/pages/construction.rs`) edits the active zone's walls,
openings, slabs, pieces and lights live, one storey at a time (`storeys.rs`, `storey_edits.rs`), and
its console takes typed verbs (`add_wall`, `add_door`, `storey`, `add_slab`, `slab_glass` and more:
`help` lists them) so an AI and a person share one edit path. The ship tools (`construction/ship_tools.rs`)
edit zones, corridors, plots and districts; the ship itself is editable only in the Dev mode and only
offline (`config::ship_editing_for`). Where an edit is kept (`own_home.rs`): the Dev mode writes the data
files while the home everyone starts with stands on the plot; Normal and Creative, and the Dev mode with the
character's own home picked on the Home page, keep it in the character's save and write no data file.

## 4. Interfaces

- **Types other crates use most:** `ship_structure::ShipStructure` (the crate's most referenced item),
  `home_structure::HomeStructure`, `HomeDesign`, `Plot`, `wall_collision::WallSegment`,
  `door_panels::PanelPlacement`, `ship_space::AirSpaces`, `room_types::RoomBounds`.
- **Constants:** `HOME_ZONE_ID` ("home"), `SHIP_FILE` ("blueprints/ship_structure.ron"),
  `HOME_DESIGNS_DIR` ("homes"), `HOME_AWAY_ORIGIN`.
- **Engine entry points:** `world_sim::build`, `home_plot::assemble_for_boot`, `save_slot::home_for` and
  `build_home`, `home_meshes::rebuild_homestead`, `rebuild_hull`, `rebuild_door_panels`,
  `own_home::keep_editor_edits`, `home_plot::apply_welcome_home` (moves the home to the plot a relay
  names).
- **State:** `GuiState.build.ship_structure` (the assembled ship), `construction_zone`,
  `construction_structure_dirty`, `room_bounds`; `EngineState::wall_colliders`, `sight_colliders`,
  `door_panels`, `homestead_bounds`, `ship_air`, `aboard_bounds`, `room_lights`.
- **The relay:** builds its world from the ship file (`src/relay/handlers/ship_world.rs`: every zone and
  labelled volume is a room), keeps who holds which plot (`src/relay/storage/plots.rs`,
  `src/relay/handlers/home_plots.rs`), and sends the ship hash in `game_welcome`.
- **Dev IPC:** the door points request (`debug/door_points_request.json`, `door_points.rs`).

## 5. Rules that must stay true

- No home in the ship file; homes are designs on plots (`assemble` refuses otherwise).
- Plots are named by id, never by list position; p1 and p2 never move, because relays store claims by
  plot id (ship file header).
- A plot's door meets its design's door point, and the corridor leaves through that door
  (`assembly_refuses_what_does_not_fit_and_splits_back_into_its_files`).
- No overlapping plots, zones or tubes (`overlapping_plots_zones_and_tubes_are_refused`); no wall flush
  with a corridor mouth (`the_shipped_ron_has_no_wall_coplanar_with_a_corridor_mouth`).
- The editor never writes the shipped default (`save_assembled_never_writes_the_shipped_home_default`).
- The ship hash names the ship file and nothing else (`the_ship_hash_names_the_ship_file_and_nothing_else`).
- A home without a kitchen is within five minutes' walk of a mess hall, and one that cooks within 13 (`every_home_reaches_a_mess_hall_in_time`).
- A body with no slabs gives exactly the rooms it gave before storeys (`no_slab_rooms_are_what_they_were`,
  `home_structure.rs`), and the storey fields move no shipped file (`the_storey_fields_move_no_shipped_file`).
- Machine placement is computed twice, in `world_sim::build` and `MachineHome::placements`; the code says
  the two "MUST stay in sync".
- The crate's own rules (deterministic maths through `det_math`, only `core` below it, the server compiles
  it) are on [the crate card](../crates/humanity-ship.md).

## 6. Limits and known gaps

- **No live reload of the ship file or a home design.** An edit in a text editor needs a restart; only
  in-app edits are live. Most catalogs a body points into are compiled into the exe, so changing them
  needs a rebuild, which falls short of the operator's 2026-12-08 rule that what a person might change
  "lives in a human-readable data file ... that Notepad can edit and the running app reloads" (CLAUDE.md,
  "Moddable with a text editor").
- **The relay holds no slabs:** `moves::on_my_storey` and `stands_in_storey_of` assume 3 m storeys
  ([PRIORITIES.md](../PRIORITIES.md), "Increment 7 follow-ups"; pieces built with the construction system
  are also unknown to `standing`).
- **Neighbours look like the default design** until homes are shared (`neighbours.rs`).
- **Plots cannot turn:** a homestead's door is in its east wall, so homestead plots stand only on the west
  side of a street (ship file header).
- **Corridors are straight:** L-bends are a follow-up named in `ship_structure.rs`.
- **The apartment start has no home yet:** `starts.ron` lists it, not offered ("Apartments come with
  the first apartment block, in a later update."), with no `data/homes/apartment.ron` and no plots.
- **Wall assemblies are dormant:** `assembly.rs` is not called by the live walls, which are boxes from
  `generate_meshes_with_shell_cuts`.
- **Comment drift found while writing this:** `home_structure.rs` line 4 still says the box is
  "default 55 x 89 x 3 m"; `ship_structure.rs` lines 35-36 say the home design "is written in every play
  mode", which stopped on 2026-10-04 (`own_home.rs`: only the Dev mode writes data files).

## 7. What is next

Written plans:

- The increment 7 follow-ups still open ([PRIORITIES.md](../PRIORITIES.md), "Increment 7 follow-ups").
- Room finishes rung 3: wall finishes as shader patterns ([room-finishes.md](room-finishes.md), section 9).
- Spline routing rung 1: the `Run` model replaces machine connections ([spline-routing.md](spline-routing.md),
  section 18).
- The whole-ship layout with drums and sectors ([mothership-master-plan.md](mothership-master-plan.md);
  [habitat-generation.md](habitat-generation.md) says no tier above Zone is built).

Suggestions (this writer's, not plans): watch `ship_structure.ron` and `data/homes/` in
`hot_reload_gates.rs` and reassemble the ship on a change; load the compiled-in catalogs disk first, as
the home designs already are.

## 8. Where to look

- `crates/humanity-ship/src/ship_structure.rs`: `ShipStructure`, zones, corridors, plots, `assemble`,
  `validate`, `save_assembled`, `ship_hash`, quarantine.
- `crates/humanity-ship/src/home_structure.rs`: `HomeStructure`, walls, openings, slabs, storeys,
  `detect_rooms`, `generate_meshes_with_shell_cuts`, `cut_away`.
- `crates/humanity-ship/src/wall_collision.rs`, `sight.rs`, `standing.rs`: walking, seeing, standing.
- `crates/humanity-ship/src/door_panels.rs`, `crates/humanity-systems/src/door_anim.rs`: door panels and
  their motion.
- `crates/humanity-ship/src/ship_space.rs`, `levels.rs`, `neighbours.rs`, `build_frames.rs`,
  `door_points.rs`, `hull.rs`, `room_types.rs`, `starts.rs`, `storey_edits.rs`.
- `src/engine/home_meshes.rs`: upload and `rebuild_homestead`; `src/engine/world_sim.rs`: the world
  entry's build; `src/engine/save_slot.rs` and `home_plot.rs`: which design on which plot;
  `src/engine/own_home.rs`: where edits are kept; `src/engine/frame_save_editor.rs`: the editor's frame.
- Tests: the crate's lib tests (`just test-lib --crate humanity-ship`), including
  `homestead_layout_tests.rs`, `home_structure_mesh_tests.rs`, `levels_tests.rs`, `open_shell_tests.rs`,
  `doorway_tests.rs`; the engine's crossing tests `wall_collision_homestead_walk.rs`, `ship_sight.rs`,
  `ship_structure.rs` (under `src/engine/crossing_tests/`); in a booted game `just verify-storeys`,
  `just verify-starts`, `just verify-shared-build`.
