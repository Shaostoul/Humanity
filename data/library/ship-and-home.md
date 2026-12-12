# Changing Your Home and the Ship

**Written 2026-12-11, checked against the code:** this guide replaces the old spaceship guide, which
taught files in `data/ships/` that the game no longer reads. The ship is
`data/blueprints/ship_structure.ron`; each home is a design file in `data/homes/`.

This guide shows you how to change your own home in HumanityOS (move a wall, add a door or a window,
name a room) and explains how the ship around it works. You do not need any programming experience.
The easy way is the build editor inside the game; the text-file way is here too, for people who like
to see every number.

## What is the ship, and what is a home?

Everyone in HumanityOS lives aboard one big ship. The game keeps the two apart:

- **The ship** is the shared part: the streets, the Commons, the corridors, and the **plots**, the
  pieces of floor where homes go. It is one file, `data/blueprints/ship_structure.ron`. Everyone in a
  shared world must have exactly the same ship, so the ship is the part you should leave alone unless
  you play on your own.
- **A home** is yours: the walls, doors, windows, rooms and lights inside your plot. Each kind of home
  has a design file in `data/homes/`, named after its kind: `homestead.ron` (the default, 55 by 89
  metres), `household_homestead.ron`, `one_person_homestead.ron`, `cabin.ron` (one small room) and the
  row houses (`row_house_*.ron`). `data/homes/starts.ron` lists which start uses which design. When
  the world opens, the game puts your home's design on your plot.
- **The machines and furniture** in a home (beds, grow towers, screens) are a separate file per
  household in `data/machines/`. That is covered in [Creating Furniture](/library#furniture) and
  [Adding a 3D Model](/library#3d-model).

The full technical description, for the curious, is
[Home and ship structure](https://github.com/Shaostoul/Humanity/blob/main/docs/design/home-and-ship-structure.md).

## What you need

1. **The game.** For the easy way, nothing else.
2. **For the text-file way: a text editor** such as Notepad, and **your data folder**. To find it,
   open HumanityOS, go to **Settings**, then **Data**, and press **Open** on the line "Game data
   (modding)". (If you unpacked the game's download, it is the `data` folder next to
   `HumanityOS.exe`; some setups keep it in `%APPDATA%\HumanityOS\data` instead.)

## Where your changes are kept: the play mode

What happens to an edit depends on the play mode, chosen in **Settings > Gameplay > Play mode**:

- **Normal and Creative.** The build editor keeps your changes in **your character's save**, never in
  the data files. From your first change on, that character has their own home, and the design file
  in `data/homes/` no longer changes it. A character who has never changed their home lives in the
  default home, and changes to the design file do reach them.
- **Dev.** The build editor writes the **data files** themselves: your edit becomes the default home
  for every character on this computer who has not made their own. Dev always shows the default home.
  Dev is also the only mode that may change the ship, and only while you are not connected to a
  server.

## Step by step

### Part 1: change your home with the build editor (any play mode)

1. Enter the world and stand in your home.
2. Press **B** to open the build editor.
3. **To add a wall**, pick **Wall** in the palette along the bottom, then click corner points on the
   floor, one after another. Right-click to finish.
4. **To change a wall**, click it. The panel on the right shows its corners, height and material,
   and its doors and windows.
5. **To add a door or a window**, select the wall and press **+ Door** or **+ Window**. Each opening
   has an **at** (how far along the wall it starts, in metres) and a **width**; drag the numbers to
   move and size it.
6. **To name a room**, click the room's box in the 3D view and choose its **room type**. The room
   types themselves are a data file: see [Creating a Room Type](/library#room-structure).
7. Press **Save home** at the bottom of the left panel. The note under it says what was kept.

### Part 2: change your home's design file with a text editor

Use this when you want exact numbers, or want to change the default home for everyone on your
computer. The game reads these files when the world opens, so play on your own, in the Dev mode or
with a character who has never changed their home, to see the result.

1. **Close the game.** The game reads the design file when the world opens, and a Dev-mode Save
   would write over your text.
2. In your data folder, open the `homes` folder and make a safety copy of the file you want to
   change (for example `homestead.ron`), somewhere outside the data folder.
3. Open the file in your text editor. Leave the comments at the top alone. Below them the file
   starts like this (the real start of `homestead.ron`):

   ```ron
   (
       kind: "homestead",
       door: (55.0, 40.0),
       body: (
           width: 55.0,
           depth: 89.0,
           height: 6.0,
           shell_material: 1,
           roof_material: 4,
           walls: [
   ```

4. **Leave `kind`, `door`, `width`, `depth` and `height` as they are.** The ship's plots are made
   for these numbers; the game refuses a home that does not fit its plot, or whose door does not meet
   the plot's corridor. Everything inside the box is yours to change.
5. **Find a wall to change.** Each wall in the `walls` list runs from corner `a` to corner `b`,
   measured in metres from the home's north-west corner (x goes east, z goes south). Here is a real
   one from `homestead.ron`, a glass wall with one door:

   ```ron
           (
               a: (34.0, 22.0),
               b: (55.0, 22.0),
               height: 3.0,
               material: 4,
               openings: [
                   (
                       kind: Door,
                       at: 16.5,
                       width: 1.2,
                       sill: 0.0,
                       height: 2.1,
                       style: "swing",
                       open_dist: 2.6,
                       locked: false,
                       auto_open: true,
                       control_panel: false,
                       locks: [],
                   ),
               ],
               thickness: Some(0.1),
               layers: [],
           ),
   ```

6. **Make one small change**, such as moving the door with `at`, making it wider with `width`, or
   adding a window: copy the whole door block, from its `(` to its `),`, paste it after the door, and
   change it to a window like this one (also from `homestead.ron`):

   ```ron
                   (
                       kind: Window,
                       at: 1.5,
                       width: 1.4,
                       sill: 0.9,
                       height: 1.3,
                       style: "fixed",
                       open_dist: 2.6,
                       locked: false,
                       auto_open: true,
                       control_panel: false,
                       locks: [],
                   ),
   ```

   Keep every opening inside its wall: `at` plus `width` should not be more than the wall's length.
7. Save the file and start the game.

### Part 3: the ship (Dev mode, playing on your own)

The ship file, `data/blueprints/ship_structure.ron`, is edited the same two ways: the build editor in
the Dev mode while you are not connected to a server (its zone selector picks which part of the ship
the tools change), or a text editor while the game is closed. Its header comment explains each part:
`zones` (the shared spaces), `corridors`, `plots`, `districts` and the ship's `id`.

Before you change it, know what it costs: **a changed ship cannot join a server.** The game checks
that its ship matches the server's ship, number for number, and refuses to join when it does not
(see "Playing on a server" below). Comments and spacing do not count; any changed value does. So
change the ship only for playing on your own, and keep a copy of the original to put back.

## Seeing it in the game

- **Build editor changes** show at once while you edit, and are kept when you press **Save home**.
- **Text-file changes** to a home design or the ship file are read when the world opens, so save the
  file and then start the game. The game does not watch these files while it runs.

## Playing on a server

A server's ship is the server's. When you play in a shared world:

- **The ship must match.** If your ship file differs from the server's, the game does not join and
  says: "Not joining the shared world: this server has a different ship from yours, and positions
  only agree when everyone has the same ship, so update whichever of the app and the server is older
  and reconnect." If the server runs the app's own ship and yours came from your data folder, the
  message says so instead and names your file: move that file aside (or use **Use the game's copy**,
  below) and reconnect.
- **The ship cannot be edited there.** Even in the Dev mode, the build editor leaves the ship alone
  while you are connected.
- **Your home is still yours to change.** The build editor works in every play mode on a server, and
  keeps your home in your save for that server.
- **Your design files are not used there.** Outside the Dev mode, a server's world builds your home
  from the design built into the app (or from your own home kept in that server's save), never from
  `data/homes/`, so a text edit does not follow you onto a server.
- **Other players see the default.** Homes are not shared yet: everyone else on the server sees your
  plot as the default design of its kind, and you see theirs the same way.
- **For a server's operator:** the server reads its own `data/blueprints/ship_structure.ron` when it
  starts, and builds its rooms from it. A changed ship there refuses every player whose ship is not
  the same.

## If something goes wrong

- **Your home looks like the default again.** A design file the game cannot read is moved aside, in
  the same folder, as `<kind>.invalid-<numbers>.ron` (for example `homestead.invalid-1765400000.ron`),
  and the game uses its own built-in design. Your text is safe in the moved file. The log (`run.log`
  in `%APPDATA%\HumanityOS\logs`, or in the `logs` folder beside the app if you keep everything beside
  it) has a line with `QUARANTINED` saying what was wrong. Fix the file, rename it back, and start the
  game again. The ship file is treated the same way (`ship_structure.invalid-<numbers>.ron`).
- **Your edit did nothing.** In Normal or Creative, a character who has changed their home with the
  build editor keeps their own copy, and the design file does not change it. Look in Dev mode, or with
  a character who has never changed their home. On a server, see the section above.
- **The home is not built at all.** The `kind` line must match the file's name, and the box and door
  must still fit the plot. The log's line starting `load_world:` says why.
- **Your comments disappeared.** A Save from the build editor in the Dev mode writes the file again
  from what the game loaded: the comments at the top stay, comments inside the body are dropped, and
  numbers are written in their short form (`0.70` becomes `0.7`). Keep your notes in the top comment.
- **Back to the game's own files.** When an update arrives, the game brings the files you have not
  edited up to date and keeps the ones you have. **Settings > Data** lists each edited file it kept,
  with **Use the game's copy**, which moves your file aside as `<name>.yours-<version>` (never deleting
  it) so the game's own copy is used.

## Field reference: a home design file

Every number is in metres unless it says otherwise. Fields marked optional can be left out.

**The top**

- `kind`: the kind of home, which plots it fits. Must match the file's name. Do not change.
- `door`: the point (x, z) on the outer wall where the plot's corridor arrives. Do not change.
- `body`: the home itself, described below.

**The body**

- `width`, `depth`, `height`: the outer box (east-west, north-south, floor to ceiling). Do not change.
- `shell_material`, `roof_material`: what the outer walls and the ceiling are made of, a material
  number (below). A glass roof (4) lets you see the stars.
- `walls`: the interior walls (below).
- `floors` (optional): the floors of upper storeys, for a home with more than one level.
- `lights`: the lights the home carries, each with a type, a position and a direction.
- `spawn` (optional): where you stand on entering, `Some((x, z))`.
- `structures`: stairs, ramps, ladders and similar pieces placed in the home.
- `zones`: the rooms, as labelled boxes (below).
- `shell_thickness`, `road_nodes`, `road_edges`, `rail_nodes`, `rail_edges`, `open_shell`: more
  specialised parts; leave them as they are unless you know what they do. The design doc above
  explains each.

**Each wall**

- `a`, `b`: its two corners (x, z). Corners snap to a 5 centimetre grid.
- `height`: how tall it is (3.0 if left out).
- `base` (optional): how high above the ground floor it stands, for a wall upstairs (0 if left out).
- `material`: a material number (below).
- `openings`: its doors and windows (below).
- `thickness` (optional): `Some(0.1)` for 10 centimetres; left out, the material decides.
- `layers`: extra surface coats on the wall; `[]` for none.

**Each door or window**

- `kind`: `Door` or `Window` (no quote marks).
- `at`: where it starts, measured along the wall from corner `a`.
- `width`, `height`: its size.
- `sill`: how high its bottom edge is, 0.0 for a door.
- `style`: how it opens, one of the styles in `data/blueprints/opening_styles.ron`, such as `"swing"`,
  `"slide"`, `"iris"`, `"fold"` or `"fixed"` (a window that does not open).
- `open_dist`: how close you must come for an automatic door to open.
- `auto_open`: `true` opens it as you approach; `false` keeps it shut until you act on it.
- `locked`, `locks`: whether it is locked, and any locks on it (`[]` for none).
- `control_panel`: `true` puts a panel beside the door that you press E at.

**Each room zone**

- `id`: a unique name for the zone, like `"room-kitchen"`.
- `type_id`: the kind of box, like `"room_bedroom"`.
- `origin`, `size`: where the box starts (x, y, z) and how big it is (width, height, depth).
- `label`: the room's name in plain words.
- `room_type` (optional): what the room is for, `Some("kitchen")`, from `data/rooms.ron`
  ([Creating a Room Type](/library#room-structure)).

**Material numbers** (from `data/blueprints/wall_materials.ron`, which is built into the program):
1 steel, 2 concrete, 3 oak, 4 tempered glass, 5 aluminum, 6 pine, 7 granite, 8 HDPE plastic,
9 steel balustrade, 10 oak balustrade.

A field the game does not know is ignored, and a Save from the build editor in the Dev mode drops it.
For the project's rule that content like homes must live in data files rather than code, see
[Infinite of X](/library#infinite-of-x).
