# Live building: an AI builds the home around you by editing its files

**Status (2026-12-12):** rung 1 and rung 2 built, rung 3 partly. Saving the home's design, the ship
file or the household's machine file rebuilds the home in the running game where the player stands,
about a third of a second after the save, or refuses it with its reason and keeps the home as it was.
The Dev page's **AI watch** switch lets an AI session on the same computer look at the game (the
world, never the person's pages) while it builds. The offline check (`just validate-data`) reads
every home file the way the game does when no game is running.
**Code:** `src/engine/home_reload.rs` (the live rebuild), `src/engine/home_reload_tests.rs`,
`crates/humanity-ship/src/ship_structure.rs` (`HomeDesign::parse`, `ShipStructure::parse_ship_file`,
the readers that never move a file aside), `src/engine/home_meshes.rs` (`rebuild_homestead`, the
rebuild the build editor also uses), `src/engine/mcp/mod.rs` and `tools.rs` (watch mode,
`WATCH_TOOLS`), `src/gui/pages/dev.rs` (the AI watch card), `scripts/mcp-server.js` (the bridge,
which never closes a watched game). **Data:** `data/homes/<kind>.ron`,
`data/ship/shared_places.ron`, `data/machines/<file>.ron`, `data/machines/catalog.ron`. **Related:**
[hot-reload.md](hot-reload.md) (rung 3 is this), [minimum-home.md](minimum-home.md) (the home being
built), [ship-homes-and-logistics.md](ship-homes-and-logistics.md) (designs, plots, assembly),
[../ai/mcp.md](../ai/mcp.md) (the dev MCP and its safety rules).

**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

## 1. What it is for

The operator, 2026-12-12: "Can we make it so I can hang out in offline singleplayer and watch you
build the homestead around me by editing the game files. We'll want to build all the tools that'll
help you build as easy as possible." And on the geometry: "we're wanting to avoid Space Engineers /
Minecraft like voxel building. There are definite limitations to the scale and shape. That's why we
went with the different planet design using triangles instead of squares, Like the 20 sided dice."

So the home is built the way a mod is made: in human-readable files a text editor can change (the
moddable-with-a-text-editor rule, CLAUDE.md), with the running game showing every save at once. The
same loop serves a person in Notepad, the build editor (which writes the same files) and an AI.

## 2. The loop

1. The player plays offline. The data files are the home in the **Dev** play mode, and for a
   character with no home of its own in its save; a character's own home (made in the build editor
   and kept in the save) is theirs, and the files do not change it (section 4).
2. Whoever builds edits `data/homes/<kind>.ron` (the structure: the box, walls, openings, stairs,
   decks), `data/machines/<file>.ron` (the household's machines and furniture, placed by type),
   `data/machines/catalog.ron` (every machine and furniture type, defined once) or
   `data/ship/shared_places.ron` (the shared places of the generated ship the home stands in).
3. About 300 ms after the last save (`registry_reload::SETTLE`, so an editor that writes in pieces
   is read once, whole), the game reads the changed files and rebuilds what differs: the meshes,
   the walls you walk into, the lights, the rooms, the machines and their live entities, the doors,
   the hull and the pipes. The player stays where they stand. A toast says which files it read.
4. A file that does not read, or a design that no longer fits its plot, is refused: nothing
   changes, the home stays as it was, and the toast and game.log name the file and why (the parse
   error carries its line and column).
5. An AI checks its work three ways: the game's own answer (`game_reload_data` returns the home's
   sentence beside the registries'), the home as built (`game_home_state`: `debug/home_snapshot.json`,
   every room, wall, opening and machine in numbers), and a picture (`game_screenshot` with a width
   and height: the world from the player's eye, no interface). With no game running, `just
   validate-data` reads every home file as the game would and names each it would refuse.

## 3. How the rebuild works (`src/engine/home_reload.rs`)

- **Which files.** The ones the home in the world was built from (`HomeFiles::of`): the design of
  its kind, the ship file, the household's machine file (`live_save::active_home_machines_path`),
  the ship machine file that one names (`ship_machines`), and the machine catalog beside them
  (`catalog`, since minimum-home rung 1 landed on 2026-12-14: every type a household places is
  defined there). A save to any other file is not the home's.
- **Read without harm.** Through `HomeDesign::parse`, `ShipStructure::parse_ship_file`, a plain
  parse of a machine file and `MachineCatalog::parse` for the catalog. The catalog's own loader
  turns a catalog that does not parse into an empty one, so a half-saved catalog would empty the home
  of its machines; the strict parse refuses it first. The start-up loaders move a file that does not parse aside
  (`quarantine`; not in a git checkout, BUG-615), right at boot, where it would stop the game; mid-edit a half-saved file must never
  be renamed away, so the live readers only read.
- **Decide** (`read_saved`, pure but for reading the files). The design and the ship file are put
  together again on the plot the home stands on (`ShipStructure::assemble`), which checks the kind,
  the fit and the door. The machines load as every world load loads them
  (`grow_machines::load_home`: the ship machines merged, the grow machines' food computed). A part
  whose content is what the game already holds (compared as RON) is not rebuilt, so the build
  editor's own Save rebuilds nothing.
- **Rebuild.** The new ship and machines go into the GUI's live copies, the ones the build editor
  edits (`gui_state.ship_structure`, `gui_state.home_machines`), then `home_meshes::rebuild_homestead`
  runs, the same rebuild every editor change runs (the pipes included).
- **When it waits.** In a shared world (the home and the ship are the server's), for a character's
  own home outside the Dev mode, and while the build editor (B) is open, so a file never changes the
  home under an edit in progress. It says why once, and reads the saves when the reason ends.
- **By hand.** Settings > Data's "Reload data files now", the dev verb `reload_data` and the MCP
  tool `game_reload_data` read every home file on disk now, changed or not.

## 4. Watch mode (the Dev page's AI watch card)

An AI session needs to see the result in the person's own game, which is not a rig's sandbox, so the
dev MCP endpoint (docs/ai/mcp.md) has a watch mode, started by the switch, off at every start and
never saved. It serves only the look tools (`tools::WATCH_TOOLS`): the world captured offscreen with
no interface (never the window, which shows the person's pages), the player, the home, the logs, the
frame costs, and reading the data files again. Every call is refused in a shared world and at once
when the switch is turned off. The bridge never closes a watched game and boots no rig beside it.

## 5. The rungs

1. **The home live (built 2026-12-12).** Above.
2. **Watch mode (built 2026-12-12).** Section 4.
3. **The AI's build tools.** Built: the offline check (`the_repo_home_files_read_and_fit`, in
   `just validate-data`), the home's sentence in `game_reload_data`. Next, in order:
   - a capture from a chosen viewpoint (a plan from above, a room from its door) that never moves
     the player's camera: today's offscreen capture renders the live camera's draw lists, which are
     culled to the player's view, so a view from elsewhere needs its own culling first;
   - (done 2026-12-14) the machine catalog joined the home's files when minimum-home rung 1
     landed; it is compared on its own, since the resolved catalog is never written into the
     household's file.
4. **Ship-scale geometry.** Multi-kilometre ships at full detail, built in the same file-and-reload
   loop. Section 6.

## 6. Ship-scale geometry: shapes, not voxels

The design is [ship-geometry.md](ship-geometry.md) (2026-12-14): the files hold recipes, never
triangles or blocks (surfaces revolved, lofted or swept, each with its material and thickness;
openings as cuts; members repeated by rules; designs placed by id), turned into triangles the way the
planet's patch tree makes them. It records the operator's decisions: no voxels (2026-12-12); level 0
is the top side where the pastures and forests are, homes 1 to 3 storeys, special buildings taller;
and physically accurate structure and damage, with a breach's hole sized to the load against the
plate and steel that tears and bends (2026-12-14). Damage and repairs are records in the same files,
so they go through this loop too. The technique comparison is
[../reference/research/2026-12-12-ship-geometry/README.md](../reference/research/2026-12-12-ship-geometry/README.md).

## 7. Costs

- **Idle:** nothing. With no save, the poll is a few comparisons a frame (the watcher already names
  every saved file).
- **A save:** reading and parsing the changed files (the homestead's design is about 2,000 lines)
  and one `rebuild_homestead`, the same work a build editor click does, on the frame thread.
  Measured 2026-12-13 in a rig (the release exe, Dev mode, the 51-room homestead): a wall saved into
  `homes/homestead.ron` rebuilt in 39 ms and 46 ms (`Homestead rebuilt: 51 rooms in 36.5 ms` and
  `42.6 ms`, of which meshes 16 to 23 ms and applying them 10 to 11 ms); a machine moved in
  `machines/home.ron` rebuilt in 69 ms (`48.9 ms`, machines 10 ms). One hitch per save, five to eight
  frames long at 120 fps; the whole-home rebuild is what a dirty-region rebuild
  (construction-architecture.md, standing risks) would shrink.
- **Network:** none. The live rebuild is offline only.
