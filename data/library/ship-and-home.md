# Changing Your Home and the Ship

**Written 2026-12-11, checked against the code; rewritten 2026-12-19 (version 0.1593.0)** for the
generated colony ship that replaced the hand-built seed ship on 2026-12-18: the ship is made from the
files in `data/ship/`, your home is `data/homes/homestead.ron`, and the home pod under it is
`data/ship/home_pod.ron`.

This guide shows you how to change your own home in HumanityOS (move a wall, add a door or a window,
name a room) and explains how the ship around it works. You do not need any programming experience.
The easy way is the build editor inside the game; the text-file way is here too, for people who like
to see every number.

## What is the ship, and what is a home?

Everyone in HumanityOS lives aboard one big ship. The game keeps the two apart:

- **The ship** is the shared part, and it is generated: a colony ship of 1,000,000 homes, whose
  first ring's floor is a grid of **plots** (cells of 21 by 34 metres) with numbered streets between
  them ("Street N") and **Main Street**, the cross path at the floor's lowest point. Which ship stands
  in the world is `world_ship` in `data/ship/drums.ron` (one of the order files in
  `data/ship/orders/`, built by the rules in `data/ship/gen_rules.ron`), and `home_at` there puts
  your home's corner at the world's origin. The ship's shared places (the Commons with its mess hall,
  General Services with the public respawner, and the South Commons) are
  `data/ship/shared_places.ron`: each place's row pair, its door and its rooms, explained in the
  file's header. Everyone in a shared world must have exactly the same ship, so the ship is the part
  you should leave alone unless you play on your own.
- **A home** is yours: the walls, doors, windows, rooms and lights inside your plot. The home is
  `data/homes/homestead.ron`: one cell, 21 by 34 metres, a small house (living room, kitchen and
  bed in one room, the studio, beside a wet corner and the command center) round its own lift, four
  greenhouses, a hens' coop and open grass. Its header draws the plan. `data/homes/starts.ron`
  lists the start and which design it uses. When the world opens, the game puts the design on your
  plot.
- **The home pod** is the room under your plot: an 8 by 8 metre concrete room, 3 metres tall, 18
  metres below the floor, where the home's machines and stores stand. The ship builds one under
  every plot, from `data/ship/home_pod.ron` (its header says what each part is and where every size
  comes from; `at` is the pod's corner measured from its plot's corner). Your home's lift rides
  down to it.
- **The machines and furniture** in a home (beds, grow towers, screens, the pod's workbench and
  stores) are a separate file per household, `data/machines/home_cell.ron`. Rows with
  `zone: "home"` stand in the house and its grounds; rows with `zone: "home-pod"` furnish the pod
  under your home, measured from the pod's corner. That is covered in [Creating
  Furniture](/library#furniture) and [Adding a 3D Model](/library#3d-model).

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
   would write over your text. (If you play on your own with the build editor closed, you can keep
   the game open instead and watch each save rebuild the home around you.)
2. In your data folder, open the `homes` folder and make a safety copy of the file you want to
   change (for example `homestead.ron`), somewhere outside the data folder.
3. Open the file in your text editor. Leave the comments at the top alone. Below them the file
   starts like this (the real start of `homestead.ron`):

   ```ron
   (
       kind: "homestead",
       door: (0.0, 23.5),
       trunk: (5.5, 24.35),
       body: (
           width: 21.0,
           depth: 34.0,
           height: 5.0,
           shell_material: 1,
           roof_material: 4,
   ```

4. **Leave `kind`, `door`, `trunk`, `width`, `depth` and `height` as they are.** The ship's plots are made
   for these numbers; the game refuses a home that does not fit its plot, or whose door does not meet
   the street. Everything inside the box is yours to change.
5. **Find a wall to change.** Each wall in the `walls` list runs from corner `a` to corner `b`,
   measured in metres from the home's corner on the street side (x runs along the ship, away from
   the street; z runs round the floor). Here is a real one from `homestead.ron`, the house's wall
   toward the coop, with a door out to the hens:

   ```ron
           (
               a: (0.0, 21.0),
               b: (8.0, 21.0),
               height: 3.0,
               material: 3,
               openings: [
                   (kind: Door, at: 3.6, width: 0.9, sill: 0.0, height: 2.1, style: "swing", open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: []),
               ],
               thickness: Some(0.15),
               layers: [],
           ),
   ```

6. **Make one small change**, such as moving the door with `at`, making it wider with `width`, or
   adding a window: copy the whole door line, from its `(` to its `),`, paste it after the door, and
   change it to a window like this one (also from `homestead.ron`):

   ```ron
                   (kind: Window, at: 0.6, width: 0.9, sill: 0.9, height: 1.3, style: "fixed", open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: []),
   ```

   Keep every opening inside its wall: `at` plus `width` should not be more than the wall's length.
7. Save the file. Playing on your own, in the Dev mode or with a character who has never changed
   their home, the game rebuilds your home around you a moment after the save; otherwise start the
   game again.

### Part 3: the ship (Dev mode, playing on your own)

The ship's own layout (its rings, streets and plots) comes from the generator, so it changes through
the generator's files: an order in `data/ship/orders/` (the ship's size, one small file each; a new
file is a new size) and the rules in `data/ship/gen_rules.ron`. The **Compare ships** view on the
**Maps** page shows every order side by side, and its **Change** button edits an order's fields in
place. The shared places are `data/ship/shared_places.ron`, edited the same two ways as a home: the
build editor in the Dev mode while you are not connected to a server, or a text editor. The pod under
every plot is `data/ship/home_pod.ron`.

Before you change it, know what it costs: **a changed ship cannot join a server.** The game checks
that its ship matches the server's ship, number for number, and refuses to join when it does not
(see "Playing on a server" below). Comments and spacing do not count; any changed value does. So
change the ship only for playing on your own, and keep a copy of the original to put back.

### Part 4: the ship generator's files

Every size of colony ship (the sector car, Drum 1 as a three-car train, and the colony modules of
10,000, 100,000 and 1,000,000 homes) is made by the generator from these files. Each file's header
comments say what every field does and where each number comes from; read them first. A saved order
or rules file redraws the ships within a second, on the Maps page's **Compare ships** view and in the
world (fly out to the row of ships past your own with **F9**; **Z** cuts them open, **X** switches
between zone colours and materials).

- **An order**, one small file per size in `data/ship/orders/`: `size` (homes per ring, or a
  radius in metres), `rings_per_car`, `cars`, `shape` (a `Drum` with flat end caps, or a `Band`
  with a ribbed glass roof), `gravity_g`, `shield` (the water riding each ring, or a still shell),
  `hull_material` and `head` (a locomotive at the front, or none). `sector_car.ron` explains every
  field. A new file is a new size: it joins Compare ships and the row in the world by itself.
- **`data/ship/gen_rules.ron`**: the rules every order is built by: the cell grid of the floor and
  its path widths (`grid`), the `shared_cells`, the `hull_materials`, the ribs and stringers
  (`structure`, which also sizes a band roof: its ribs every 2 m with `roof_rib_width_m` and
  `roof_rib_depth_m`, how far the glass hangs under them `roof_panes_m`, the gutters
  `gutter_width_m` and `gutter_depth_m`, and the columns `roof_column_every_m` and
  `roof_column_width_m`), the hubs, the loads, power and air. A change
  here changes every ship that uses the rule.
- **`data/ship/zone_kinds.ron`**: every kind of part a ship is made of and the colour the zone view
  paints it (a colour set chosen to read for colour-blind eyes too).
- **`data/ship/drums.ron`**: which order stands in the world as your ship (`world_ship`), where your
  home stands (`home_at`), the row of other ships (`lineup`), how finely the surfaces are drawn
  (`patches`, with `member_side_per_width` for the roof's members), which parts of the plan are drawn
  as real-sized members (`members`: the roof's ribs, gutters and columns) and what each part is made of (`materials`, with `skin` and `shows` for a material
  that cannot stand bare, such as the water shield inside its painted tanks).
- **`data/ship/looks.ron`**: how each material is drawn in the materials look: its `pattern`
  (plates, a grid of panes, mottled patches, smooth, or not drawn), its colours (the roof's members are `white_painted_steel`), the plate or panel
  size, the seam width, roughness and metallic. The running game reads it again when you save.

These files change the ship itself, so the warning in Part 3 holds: a changed ship cannot join a
server whose ship is different.

## Seeing it in the game

- **Build editor changes** show at once while you edit, and are kept when you press **Save home**.
- **Text-file changes** to the home design, `data/ship/shared_places.ron` or the household's
  machine file rebuild the home around you a moment after you save, where you stand, when you play on
  your own and the home is built from the data files (the Dev mode, or a character who has never
  changed their home), with the build editor closed. A save that does not read, or a design that no
  longer fits its plot, is refused with its reason on screen and the home stays as it was. Anywhere
  else the game says once why the save waits, and it is read when the world next opens.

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
- **For a server's operator:** the server reads its own `data/ship/` files when it starts, and
  builds its rooms from the ship they make. A changed ship there refuses every player whose ship is not
  the same.

## If something goes wrong

- **Your home looks like the default again.** A design file the game cannot read is moved aside, in
  the same folder, as `<kind>.invalid-<numbers>.ron` (for example `homestead.invalid-1765400000.ron`),
  and the game uses its own built-in design. Your text is safe in the moved file. The log (`game.log`
  in `%APPDATA%\HumanityOS\logs`, or in the `logs` folder beside the app if you keep everything beside
  it) has a line with `QUARANTINED` saying what was wrong. Fix the file, rename it back, and start the
  game again. The shared places file is treated the same way (`shared_places.invalid-<numbers>.ron`).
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
- `door`: the point (x, z) on the outer wall where the street arrives. Do not change.
- `trunk` (the homestead): the middle of the trunk's shaft, where the ship's water, power and other
  lines come up into the home. The machines in `data/machines/home_cell.ron` are measured from it.
  Do not change.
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
