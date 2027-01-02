# Changing Your Home and the Ship

**Written 2026-12-11, checked against the code; rewritten 2026-12-19 (version 0.1593.0)** for the
generated colony ship that replaced the hand-built seed ship on 2026-12-18: the ship is made from the
files in `data/ship/`, your home is `data/homes/homestead.ron`, and the home pod under it is
`data/ship/home_pod.ron`. **Again 2026-12-19:** the generated ship's three files (`gen_rules.ron`,
`drums.ron`, `looks.ron`) explained field by field at the end, the glass roof's steel members
included, and Part 4's keys and server check corrected against the code. **And again 2026-12-19:**
the world's ship is now the steel ship (`data/ship/orders/steel_ship.ron`), a home's plot is 34 m
along and 55 m round, a ship's rings are as long as their whole row pairs, and an order's shield can
be `Bare`. **Checked against the code 2026-12-22:** the homesteads' five gardens and the parks across
Main Street, the files behind the ship's air and its yard, and the bead pipe. **2026-12-23:** what to do if
the ship loses its air. **2026-12-26:** the homes on both sides of Main Street, the spine and the bow mast,
`homes.ron`, `street_lamps.ron`, `lamps.ron` and `sunline.ron`, a lamp's `lumens`, and the settings
quoted from `gen_rules.ron`, `drums.ron`, `looks.ron` and `homestead.ron`. **2027-01-01:** the benches along the streets,
`street_things.ron`.

This guide shows you how to change your own home in HumanityOS (move a wall, add a door or a window,
name a room) and explains how the ship around it works. You do not need any programming experience.
The easy way is the build editor inside the game; the text-file way is here too, for people who like
to see every number.

## What is the ship, and what is a home?

Everyone in HumanityOS lives aboard one big ship. The game keeps the two apart:

- **The ship** is the shared part, and it is generated: the steel ship, two steel rings 4.6 km
  across holding 16,005 homes each and a belt of grass for the ring's animals, whose first ring's floor is a grid of **plots** (34 metres
  along the ship by 55 round it) with numbered streets between
  them ("Street N") and **Main Street**, the cross path at the floor's lowest point. Homes stand along
  both sides of every street and face each other across it, and the streets go on to both sides of Main
  Street. [Getting started](/library#getting-started) says how the house numbers
  run. People can live in the 3,003 homes nearest Main Street so far (`data/ship/homes.ron`, Part 4). Some plots
  among them are **parks**, each with an orchard round an open lawn: nobody
  lives in one or can claim it. Which ship stands
  in the world is `world_ship` in `data/ship/drums.ron` (one of the order files in
  `data/ship/orders/`, built by the rules in `data/ship/gen_rules.ron`). The corner of the first plot is
  the world's origin. The ship's shared places (the Commons with its mess hall,
  the town centre with its square, its town hall and General Services' public respawner, the mall,
  and the South Commons) are
  `data/ship/shared_places.ron`: each place's row pair, its door and its rooms, explained in the
  file's header. Everyone in a shared world must have exactly the same ship, so the ship is the part
  you should leave alone unless you play on your own.
- **A home** is yours: the walls, doors, windows, rooms and lights inside your plot. The home is
  `data/homes/homestead.ron`: one plot, 34 metres along the ship and 55 round the floor, a small
  house (living room, kitchen and bed in one room, the studio, beside a wet corner and the command
  center) round its own lift, four greenhouses, a hens' coop, open grass and a 34 by 34 metre garden. Its header draws the plan. `data/homes/starts.ron`
  lists the start and which design it uses. When the world opens, the game puts the design on your
  plot.
- **The home pod** is the room under your plot: an 8 by 8 metre concrete room, 3 metres tall, 18
  metres below the floor, where the home's machines and stores stand. The ship builds one under
  every home's plot, from `data/ship/home_pod.ron` (its header says what each part is and where every size
  comes from; `at` is the pod's corner measured from its plot's corner). Your home's lift rides
  down to it. Beside its roller door stands **the refuge**, a small steel room for a solar storm or
  for the day the ring loses its air. Its walls, its door and its window are in the same file, marked
  `THE REFUGE`; a door with `auto_open: false` and `control_panel: true`, like the refuge's, opens only
  when you press E at it, and a `swing` door like that turns the same way for everyone. What its valve,
  its canisters and its oxygen do is `data/ship/refuge.ron`; the game finds the room by its
  `room_type: Some("refuge")`, and takes the air it holds from its walls and its ceiling.
- **A shaft through the ship's deck** (a lift's, a stair's) needs no hole drawn: put walls round it that
  start under the deck and end over it (the deck is 5 metres deep under your plot's floor), each corner
  meeting the next, and the deck opens inside them within a second. A side left open keeps the deck whole.
- **The machines and furniture** in a home (beds, grow towers, screens, the pod's workbench and
  stores) are a separate file per household, `data/machines/home_cell.ron`. Rows with
  `zone: "home"` stand in the house and its grounds; rows with `zone: "home-pod"` furnish the pod
  under your home, measured from the pod's corner. That is covered in [Creating
  Furniture](/library#furniture) and [Adding a 3D Model](/library#3d-model). The same file's `connections` are
  the lines between machines, one row each: `(from: "pod_refinery", to: "pod_metal_printer",
  kind: "beads", spec: None)` is a pipe that carries metal beads from the refinery to a printer. The
  kinds are `power`, `water` and `beads` among others; copy a row that is there. In the game the
  Construction page draws the same lines.
- **What the ship's air does and what its yard builds** are two files with every number explained in
  notes at the top: `data/ship/air.ron` (the plants, people, animals and machines that change the
  air of the streets, the Commons and your garden) and `data/ship/yard.ron` (the disc that builds the
  ship's next ring). The Colony page shows both. When a change to each shows is in [Tuning
  numbers](/library#tuning-numbers).
- **What a hole in the ship opens into** is `data/ship/parts.ron`: the hangar halls and works strips under
  the homes, and what lets the ring's air down into one that is losing its own. How big each is comes from
  the ship's plan. So far only a server's owner can make a hole, as a drill.

**If the ship loses its air while you play:**

1. **Read the notice.** A hole under your ring is no hurry: the ring is so big that thinning its air
   takes days. A hole where you stand is: leave at once, up to the homes or into your refuge.
2. **Go down your home's lift to the refuge.** It is the small steel room beside the roller door. Press
   the Use key (E) at its door to open it, step in, and press it again to shut the door behind you. Shut, its
   canisters and its oxygen bottle keep the air good for one person for about two weeks, or for two
   people for more than eight days. Their figures show how much is left.
3. **Before you leave, look at the gauge.** While one side has more air than the other the door does not
   open, and the Use key turns the valve beside it instead. Press it once, wait until the gauge says both
   sides are even (about four minutes when there is no air at all on the other side), then press it again.
4. **If the words at the door say there is none to breathe out there, stay in.** Turning the valve then
   lets your own air out.

Your house holds the ring's air, so it thins only as slowly as the ring does. The pod breathes the air of
the strip it stands in, so a hole there empties the pod too, and only the refuge stays good. If the
refuge's door will not open from outside, it is the same thing the other way round: turn the valve and wait.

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
7. **To add water**, choose **Pools and spouts**. **Pool**: click a floor or the inside of a bowl, and the water spreads from there
   until walls, rims or objects stop it. Drag the handle on the water to set how high it stands. Where a floor has no edge, the
   game offers a round pool with a stone rim of its own. **Spout**: press where the water comes out, pull while you hold, and a line
   shows where it will land.
8. Press **Save home** at the bottom of the left panel. The note under it says what was kept.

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
       door: (0.0, 31.0),
       trunk: (30.65, 39.5),
       berth: Some((from: (-1.0, 27.4), to: (-3.5, 15.9), gap: 1.5)),
       body: (
           width: 34.0,
           depth: 55.0,
           height: 5.0,
           shell_material: 1,
           roof_material: 4,
           open_roof: true,
   ```

4. **Leave `kind`, `door`, `trunk`, `width`, `depth` and `height` as they are.** The ship's plots are made
   for these numbers; the game refuses a home that does not fit its plot, or whose door does not meet
   the street. Everything inside the box is yours to change.
5. **Find a wall to change.** Each wall in the `walls` list runs from corner `a` to corner `b`,
   measured in metres from the home's corner on the street side (x runs along the ship, away from
   the street; z runs round the floor). Here is a real one from `homestead.ron`, the house's front
   wall facing the garden, with the front door between two windows:

   ```ron
           (
               a: (34.0, 34.05),
               b: (29.0, 34.05),
               height: 3.0,
               material: 3,
               openings: [
                   (kind: Window, at: 0.6, width: 0.9, sill: 0.9, height: 1.3, style: "fixed", open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: []),
                   (kind: Door, at: 2.0, width: 1.0, sill: 0.0, height: 2.1, style: "swing", open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: []),
                   (kind: Window, at: 3.5, width: 0.9, sill: 0.9, height: 1.3, style: "fixed", open_dist: 2.6, locked: false, auto_open: true, control_panel: false, locks: []),
               ],
               thickness: Some(0.15),
               layers: [],
               part: Walls,
           ),
   ```

6. **Make one small change**, such as moving the door with `at`, making it wider with `width`, or
   adding a window: copy one of the window lines above, from its `(` to its `),`, paste it after
   the last opening, and change its `at` so the new window stands clear of the door and the other
   windows.

   Keep every opening inside its wall: `at` plus `width` should not be more than the wall's length.
7. Save the file. Playing on your own, in the Dev mode or with a character who has never changed
   their home, the game rebuilds your home around you a moment after the save; otherwise start the
   game again.

### Part 2b: the gardens, as garden plans

Every homestead's garden on the ring is planted from a garden plan, and the homesteads do not all
get the same one: the kitchen garden (an orchard of dwarf figs, oranges, lemons and bananas along
the far fence, raspberries along the street, and a block of soil beds with one crop to each
column), the market garden (long beds of one crop each), the orchard (rows of fruit trees with
grass between), the lawn and beds (a lawn between two borders) or the wild garden (a copse, a bramble
and loose trees round two glades). Your own garden shows the planting your plot was dealt until you put down a bed of
your own there. The ring's parks and neighbourhood commons have plans of their own. Each plan is a
text file in `data/homes/gardens/`: `kitchen_garden.ron`, `market_garden.ron`, `orchard.ron`,
`lawn_and_beds.ron` and `wild_garden.ron` (the homesteads), `park_orchard.ron` (a park), `commons_green.ron` (a commons), and
`town_square.ron`, `mall_arcade.ron`, `commons_court.ron`, `south_orchard.ron`, `fore_green.ron` and
`hub_green.ron` (the town centre's square, the mall, the two Commons and the greens at the ring's two ends; their
`place` line names the shared place they belong to). `street_cherries.ron` and `street_maples.ron` are the trees along the streets
with a town centre: one stretch of 74 m, planted over and over, and every such file's trees take the next town's street in turn. Each file's
header says where its garden lies and which walks must stay clear; read it first.

Every homestead nobody gardens has its four greenhouses planted too, each from a plan of its own:
`under_glass_cool.ron`, `under_glass_temperate.ron`, `under_glass_tropical.ron` and
`under_glass_warm.ron`. Your own greenhouses grow what stands in them. The open grass
(`open_grass.ron`) and the hens' run (`hens_run.ron`) have plans too, with nothing planted in them,
and the courtyard house's court has one of its own (`courtyard.ron`).

Which homestead gets which garden is `data/homes/variety/homestead.ron`: its `garden` choice lists
the plans with a `weight` each, how often it is dealt against the others (2 is twice as often as
1, 0 never). They are dealt to `models` different homes (14), and every plot on the ring is one of those,
the same one on every computer. To plant another garden of your
own on the ring, copy a plan file, change it, and add a line with its file name to that list.

- `name`: the name a person reads.
- `default_for`: the kinds of home whose garden this is when no recipe deals one, or the one house
  design it is for (`homestead_courtyard`). A plan for a greenhouse's zone fills that greenhouse on
  every plot of the kind.
- `zone`: the room the garden fills; every bed and plant stands inside it.
- `floor`: what that whole room is laid in, whatever its shape: a row of `data/ship/looks.ron`, such
  as `mown_lawn`, `meadow`, `flower_bed`, or `soil_on_steel_deck` for bare earth and grass. To see the garden in
  another look, name another row. What grows on it is `data/ship/lawns.ron` (below).
- `beds`: blocks of soil beds, one line each: `machine` (a soil bed type, such as `grow_bed`),
  `crops` (bed by bed in turn, along x first), `origin` (the first bed's centre), `rows`,
  `cols`, `spacing` (from one bed's centre to the next) and, if you like, `rotation` in degrees.
- `plants`: trees and bushes in the open ground, one line each: `plant` (a row of
  `data/plants.csv`), `at` (where its stem stands) and, if you like, `growth` (0 to 1, how grown
  it is drawn).
- `rows`: canes trained along two wires between posts, as raspberries are, one line a row: `plant`,
  `from` and `to` (the row's two ends), `every` (metres from one plant to the next) and, if you
  like, `growth`, `posts_every` (6), `post_height` (1.3), `wire_height` (1.1) and `arm` (0.7, how
  far apart the two wires run). The kitchen garden and the market garden have one each to copy.
- `ground`: parts of the room laid in a look of their own over the floor, one line an area: `look`,
  `from` and `to` (two opposite corners) and, for a planter, `height` (metres up). An area may lie
  only in the plan's own room.

Positions are metres from the room's own corner: x along the ship's axis and z round the floor, as
the header of each file explains. So one plan fills the cool greenhouse of every house design,
wherever the design stands it. To plant a tree, copy one `plants` line, change its `plant` and `at`, and
save. If the change does not show, start the game again.

### Part 2c: the houses' walls, roofs and colours

The other homesteads on the ring are five houses: the homestead you start in, a tower house of two
storeys, a long house, a courtyard house and a barn house. The `design` choice of
`data/homes/variety/homestead.ron` says how often each is dealt (the houses themselves are
`data/homes/shipped/homestead_*.ron`, built into the game, so a change to one shows after the game is
built again). Each is finished differently on each plot: the walls, the
roof and its shape, the fences, the paint and the flowers at its windows. Your own home keeps its design's materials until you
pick others: on the Home page, under **How your house looks**. There you can also look at each of the five
houses and move into one; your things come with you. (In the Dev play mode the card only shows the
houses: Dev builds the home everyone on this computer starts with. Pick yours in Creative or Normal.)
Two text files decide the rest, and the
homes around you are drawn again when you save either one:

- `data/homes/variety/homestead.ron` says how often each finish is dealt. It has a `walls`, a
  `roof`, a `fence`, a `tint` and a `flowers` choice beside the garden's, and a `weight` on each option (2 is
  twice as often as 1, 0 never). `unless` names what an option never goes with: a cob house never
  gets a steel roof.
- `data/homes/finishes.ron` says what each finish looks like. `name` is what the Home page calls it.
  `look` is a row of
  `data/ship/looks.ron`, `painted: true` draws it in the plot's paint, `shape` picks a roof's shape, or makes a fence a
  hedge or a dry-stone wall (`fence_shapes` says how thick, how long, how wide and how many a hedge's leaves are, and how a wall's stones are laid; `within` says what the fences inside the plot are then),
  and `tints` are the eighteen paints, each red, green and blue from 0 to 255. `flowers` are what grows in the boxes under
  the windows and the tubs beside the doors: the colours, how wide a flower is and how many a metre of box has. `houses` holds the name and
  the line you read about each house on the Home page.
- `data/homes/example.ron` says what grows in the example home you can walk through from the Home page: which bed or
  tower, which plants, and how far along each is.
- `data/homes/stones.ron` says what a wall's stones are like: how round their edges are, how many breaks and
  how deep the dents, how many different ones there are, and their colours. Set every `deep_mm` to 0 for smooth
  stones, or `round_mm` to 30 for river stones. Save it while the game runs and the walls near you are
  laid again.
- `data/ship/open_house_sign.ron` says what the folding board at the gate of an open house looks like: its size, its colours,
  how far it stands from the gate, and how many of them are drawn. It changes only what you see. Its words are
  `home_door.sign_title` and `home_door.sign_line` in `data/i18n/en.json`. Save it while the game runs and the boards change.

`data/ship/lawns.ron` says what grows on the ground, in the gardens, the parks and the town centre. Save it while the
game runs and the grass near you grows again.

- `lawns` has a row for each ground, by its name in `data/ship/looks.ron`: how tall its blades are, how many there
  are and how wide at each distance from you, and its `flowers`, each with how many to a square metre and how wide
  its drifts are.
- `flowers` says what each flower looks like: how tall, how wide its head, how many petals and in which colours.

To have a lawn of nothing but poppies, leave one line in `mown_lawn`'s `flowers`:
`(flower: "poppy", per_m2: 6, drift_m: 5)`. For a new flower, copy a line at the end of the file, change its `id` and its
numbers, and name it in a lawn. More blades cost more of each frame: twice as many, twice the time.

A design can name its own finish, for the buildings nobody deals one: `finishes: {"roof": "green_roof",
"tint": "bone"}` in its `body`. What it leaves out stays as the design draws it. The neighbourhood halls (`data/homes/shipped/commons.ron`), the town hall
and the mall (`data/ship/shared_places.ron`) have one.

To make every roof shingled, set the other roofs' weights to 0. To add a colour, copy a `tints` line,
change its `id`, `name` and numbers, and add a line with that `id` to the recipe's `tint` choice. You can
pick it for your own house at once.

### Part 3: the ship (Dev mode, playing on your own)

The ship's own layout (its rings, streets and plots) comes from the generator, so it changes through
the generator's files: an order in `data/ship/orders/` (the ship's size, one small file each; a new
file is a new size) and the rules in `data/ship/gen_rules.ron`. The **Compare ships** view on the
**Maps** page shows every order side by side, and its **Change** button edits an order's fields in
place. The shared places are `data/ship/shared_places.ron`, edited the same two ways as a home: the
build editor in the Dev mode while you are not connected to a server, or a text editor. The pod under
every home's plot is `data/ship/home_pod.ron`. The tram is there too: a shared place with
`tram_stop: Some("<id>")` has a stop under it, the tram calls at every one, the `tram` row of `data/ways/kinds.ron`
says how fast it goes, how long it waits and how big its car is, and `data/ship/tram_stop.ron` is what every stop is
built from (its glass head, its hall and its platform; the platform's doors must stand opposite the
car's, and the game says so if they do not).

Before you change it, know what it costs: **a changed ship cannot join a server.** The game checks
that its ship matches the server's ship, number for number, and refuses to join when it does not
(see "Playing on a server" below). Comments and spacing do not count; any changed value does. So
change the ship only for playing on your own, and keep a copy of the original to put back.

### Part 4: the ship generator's files

Every ship the game builds (the sector car, Drum 1 as a three-car train, and the steel ship you
live on, one order file each in `data/ship/orders/`) is made by the generator from these files. Each file's header
comments say what every field does and where each number comes from; read them first. A saved order
or rules file redraws the ships within a second, on the Maps page's **Compare ships** view and in the
world (press **Z** once to stand every size in a row beside your own, again to cut them open; **X**
switches between zone colours and materials; **F9** flies, in the Dev play mode with the cheats
switch on). The three files that decide how your ship is built and drawn, `gen_rules.ron`,
`drums.ron` and `looks.ron`, are explained field by field, for someone who has never edited one, in
**The generated ship's files, field by field** at the end of this guide.

- **An order**, one small file per size in `data/ship/orders/`: `size` (homes per ring, or a
  radius in metres), `rings_per_car`, `cars`, `shape` (a `Drum` with flat end caps, or a `Band`
  with a ribbed glass roof, whose `runs` says which way its vaults run: `Round(streets_per_vault:
  3)`, round the ring over every third street, which the steel ship has, or `Along(blocks_per_vault:
  1)`, along the ring one block wide, and whose `front` says what the wall at the ship's open front is:
  `Glazed`, glass with a promenade along it, which the steel ship has, or `Steel`), `gravity_g`, `shield` (the water riding each ring, a still shell, or
  `Bare`: no water on the rings, which the steel ship has),
  `hull_material`, `head` (`Mast`: a still mast ahead of the glass front, with a mirror and an
  observatory on it, which the steel ship has; a locomotive; or `None`: nothing ahead of the front)
  and `tail` (`Disc`: a still disc past the last ring, which the steel ship has, or
  `None`). A train has one disc, at its back, so its front is always open to the stars, a planet or
  the Sun (decided 2026-12-20). `sector_car.ron` explains every
  field. A new file is a new size: it joins Compare ships and the row in the world by itself.
- **`data/ship/gen_rules.ron`**: the rules every order is built by: the cell grid of the floor and
  its path widths (`grid`), the `shared_cells`, the `hull_materials`, the ribs and stringers and
  the glass roof's ribs, gutters and columns (`structure`), the hubs, the spine and the bow mast, the
  loads, power and air. A change here changes every ship that uses the rule.
- **`data/ship/homes.ron`**: which homes people can live in, and how many stand whole. `columns` is how
  many columns of plots are open, the nearest to Main Street first: 48, as shipped, is 24 on each side of
  it, and 256 is the whole ring. The cross paths they reach have names too
  (Avenue 1, Avenue 2 and on). Each column makes the ship slower to read. `stand` is how many homes (`homes`, 12) and
  how many parks and commons (`shared`, 6) stand whole, with their rooms, lamps, doors and gardens, the nearest to where
  you are; the others are copies you see from outside. More of them cost more each frame.
- **`data/ship/street_things.ron`**: the benches along every street and avenue, and the taps, bins and notice boards. Each row
  is one thing, set out again and again: `machine` (a row of `data/machines/catalog.ron`, so any machine or piece of furniture
  can stand there), `on` (`town_avenue`, `avenue` or `street`), `across_m` (how far its middle is from the street's edge),
  `faces` (degrees), `at_m` (where along, one number for each) and, if it is not to stand everywhere, `every`: `(2, 0)` is every
  second stretch. Save the file while the game runs and the street changes. On the avenues keep them where the planted strips
  are paved (`openings_m` in `data/ways/kinds.ron`), or they stand in the flowers.
- **`data/ways/sets.ron`**: what fills the halls under the homes. A set is everything in one cell of a hall, 55 by 55 m, as rows
  measured from its corner: `Machine("workbench")` is any row of `data/machines/catalog.ron`, `Thing("loader")` is a few blocks
  out of `data/ways/things.ron`, and `Lot([...], 0.8)` fills that share of the places with any of the things it names. `at` is
  where (across, up, along), `faces` which way (degrees; things turn by quarters alone) and `again` repeats a row:
  `(6, 2.8, 0.0, 0.0)` is six in all, each 2.8 m farther across. `stand` says which set stands in which hall (the number on its
  walls). Save the file while the game runs and the hall changes. Keep the painted ways free, so a cart and a person get through.
- **`data/ways/goods.ron`**: the goods lift up into the town: how often a pallet comes, how fast the lift and the mover go, where the
  stands are, and what is on the pallets (`brings`: each kind as it comes, and then as it is unpacked). `stand` says under which
  towns there is one.
- **`data/ship/street_lamps.ron`**: the lamp posts along every street and avenue, Main Street among them, which burn from the
  evening to dawn. `light` has the light's `colour`, its `lumens` (how much light one lamp gives, the number on a
  lamp's box: 4,800) and `reach_m`, past which it gives nothing. `post` has the post's height and sizes, its
  paint (`look`, a row of `looks.ron`) and how far off it is still drawn (`drawn_m`). `streets` and
  `avenues` hold up to two rows of lamps each: how far across the street the row stands
  (`across_m`, and `in_town_m` in the eight wider avenues with a town centre), where its first lamp is (`first_m`) and
  how many there are (`count`). To make the streets
  brighter, raise `lumens`, save while the game runs, and look at them after dark.
- **`data/ship/lamps.ron`**: the lamps under the roof's bars, which make the day while the ship rests between
  two stars. To see them, choose the Dev play mode, and on the **Dev** page set **Where the ship stands** to
  **Between the stars**. `beam_deg` (4) is how far to either side of straight down they shine. The file
  also says which ground goes dim first when there is too little power (lawns and streets, then trees, beds
  last); nothing goes dim yet.
- **`data/ship/sunline.ron`**: the ship's day. The hours when it gets light and dark (`dawn_h`, `dusk_h`,
  `night_h`), how bright the `day`, the `evening` and the `night` are and in what colour, and `roofs`, the
  choices of Settings > Graphics > Light and sky > The ship's roof by day.
- **`data/ship/zone_kinds.ron`**: every kind of part a ship is made of and the colour the zone view
  paints it (a colour set chosen to read for colour-blind eyes too).
- **`data/ship/drums.ron`**: which order stands in the world as your ship (`world_ship`), the row of other ships (`lineup`), how finely the surfaces are drawn
  (`patches`), which parts are drawn as steel members at their real sizes (`members`: the glass
  roof's ribs, gutters and columns, the spokes and more), how the homes past the nearest dozen are shown (`far_plots`)
  and what each part is made of (`materials`, with `skin` and
  `shows` for a material that cannot stand bare, such as the water shield inside its painted tanks).
- **`data/ship/looks.ron`**: how each material is drawn in the materials look: its `pattern`
  (plates, a grid of panes, mottled patches, smooth, or not drawn), its colours, the plate or panel
  size, the seam width, roughness and metallic. The roof's steel is `dark_bronze_steel`, and its
  bars are `roof_bar_steel`. The running game reads it again when you save.
- **`data/ways/`**: the streets, roads, lanes and tram lines of the ship, as one network (`docs/design/ship-network.md`), in three
  files that say at their heads what every field means. `loads.ron` says what may go where, from people to a mech of
  100 t, and the signs at the ways follow it. `kinds.ron` has a row for each kind of way: what lies across it, band by
  band from one edge to the other (`to_m` is where a band ends, in metres, `look` its row of `looks.ron`; leave it out and what
  lies under it shows), who may use each band, how fast they go, and for the tram how it runs and how big its car is.
  `town_avenue` are the eight streets along the ring that have a town centre, Main Street among them, `avenue` the other 56
  along it, and `street` the ones round it: up to nine bands to a street and four looks for all three. `open` is what lies in a
  planted strip where it stands open, and `openings_m` says where that is. `ring.ron` says where each kind lies: a tram under every
  fourth path along the ring, a lane under each of the others, a road in every hall, how often the tram stops, and how thick the
  walls between the halls are. `meets.ron` says what happens where two of them cross. The game checks that all of it fits
  together, and says in words what does not.
- **`data/marks/paths.ron`**: what lies on those streets: the glowing stones, the painted lines, the colored lines that
  show the way, the grass and the chalk drawings. Its places are metres across the same streets, so when you make a
  sidewalk or a road wider, move them with it.
- **`data/marks/living.ron`**: what lives on those lines: every part of the little trains and their track, of the vine, the stream, the
  coils and the houses, how many there are and how fast they go. The railroad is in the meters of a real one, and `scale` makes it
  small; everything else is in centimeters.
- **`data/ship/house_sign.ron`**: the board with the house number by every gate: where it stands, how big it is, what
  its two lines say, and the shapes of its letters, stroke by stroke. Add a letter and the lines can use it.
- **The ship's outside** has six files (2026-12-26), and a change shows as soon as you save: `data/ship/flower.ron`, the 39 big leaves before the disc, how long and wide they are, how far they lean in each
  position, and how they open; `armor_lotus.ron`, the steel petals round the bow; `still_ring.ron`, the one part that every joint is made of, its four
  sizes, and our ship as a list from bow to stern; `outside_look.ron`, what the hull and the petals wear (`wears: Natural`, the bare steel, aluminum and amber film the ship has, or the painted looks
  that are kept in the file), and what glows on the dark side;
  `outside_lamps.ron`, the lamps that show the way in four colors and the edges they hang on, and the ship's own lights, with the arc each shines
  into and the beat of those that flash (a file that would flash more than once a second is refused), and rows of lamps on the disc's back
  (`DiscRows`, placed as `gen_rules.ron` places what stands there); and `letters.ron`, the strokes of the letters that the
  ship's name on the hull is painted with. One with a slip in it will be
  left out and the built-in one used, with a line in the log that says what is wrong.

The world ship's order, `gen_rules.ron`, `world_ship` in `drums.ron` and `columns` in `homes.ron` make the ship
itself, so the warning in Part 3 holds for them: a changed ship cannot join a server whose ship is
different. How the ship is drawn (`looks.ron`, `kinds.ron`, the two lamp files, `sunline.ron`, `house_sign.ron`, `stand` in
`homes.ron`, and `drums.ron`'s `lineup`, `patches`, `far_plots`, `members` and `materials`) is not part of that check.

## Seeing it in the game

- **Build editor changes** show at once while you edit, and are kept when you press **Save home**.
- **Text-file changes** to the home design, `data/ship/shared_places.ron`, `data/ship/homes.ron` or the household's
  machine file rebuild the home around you a moment after you save, where you stand, when you play on
  your own and the home is built from the data files (the Dev mode, or a character who has never
  changed their home), with the build editor closed. A save that does not read, or a design that no
  longer fits its plot, is refused with its reason on screen and the home stays as it was. Anywhere
  else the game says once why the save waits, and it is read when the world next opens.

## Playing on a server

A server's ship is the server's. When you play in a shared world:

- **The ship must match.** If your ship file differs from the server's, the game does not join and
  says: "Not joining the shared world yet: this server's ship is not the one your version of
  HumanityOS has, so look for a newer version in Settings, under Updates, while your own world goes
  on here; if yours is the newest, it is the server that still has to be updated." If the server runs the app's own ship and yours came from your data folder, the
  message says so instead and names your file: move that file aside (or use **Use the game's copy**,
  below) and reconnect.
- **The ship cannot be edited there.** Even in the Dev mode, the build editor leaves the ship alone
  while you are connected.
- **Your home is still yours to change.** The build editor works in every play mode on a server, and
  keeps your home in your save for that server.
- **Your design files are not used there.** Outside the Dev mode, a server's world builds your home
  from the design built into the app (or from your own home kept in that server's save), never from
  `data/homes/`, so a text edit does not follow you onto a server.
- **Other players see the default.** Everyone else on the server sees your plot as the default design of
  its kind, with the pieces you have built on it there, and you see theirs the same way. To let others walk
  through your home as you made it, post a copy of it: on the Home page, **Show your home** (the How-to
  page has the steps, "Show your home to others").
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
- `berth` (optional): where the home's vehicles park, written `Some((from: (x, z), to: (x, z), gap: 1.5))`
  (the `Some(( ))` around it is needed because a home may have none): a rectangle from one corner
  to the other, in metres from the home's corner like everything else, and `gap`, the space between
  two parked one behind the other. They stand in a row along its longer side, starting at `from`,
  centred across it and facing along the row. The homestead's is the near half of the street
  beside the garden (x below 0 is the street). You can move it: a new home's starter car parks
  there, and whatever is parked on it goes with your home if it moves to another plot. Keep it on
  the street and out of the gate's walk (z 29.5 to 32.5), or the car blocks the way in.
- `body`: the home itself, described below.

**The body**

- `width`, `depth`, `height`: the outer box (east-west, north-south, floor to ceiling). Do not change.
- `shell_material`, `roof_material`: what the outer walls and the ceiling are made of, a material
  number (below). A glass roof (4) lets you see out, for a home that draws a roof of its own (see
  `open_roof`).
- `open_roof` (optional): `true` when the home has no roof of its own, because it stands under the
  ring's roof of glass vaults. The homestead is open like this, and so are the streets and the shared
  halls, so only one roof of glass is ever overhead. A room that needs its own lid gets it as a
  floor slab: the homestead's greenhouses have glass ones (below). Leave it out (or `false`) and the
  home draws its own ceiling at its `height`, in `roof_material`.
- `finishes` (optional): how the building is finished, options of `data/homes/finishes.ron` by choice (`walls`,
  `roof`, `fence`, `tint`). Its roof lies on each slab that has `roof_eaves`.
- `walls`: the interior walls (below).
- `floors` (optional): the floors of upper storeys, for a home with more than one level, and lids
  over single rooms: a slab whose `top` is the home's `height` starts no storey, and
  `material: Glass` lets the light through. A glass slab with
  `greenhouse: Some((build: "venlo", ridge: Z))` is a greenhouse's roof instead: its rectangle is the
  greenhouse's floor, its `top` is where the roof starts, and the ridge runs along `X` or `Z`. Give the
  walls round it the material 11, Greenhouse glass. The panes' size, the frame, the glass and the
  slope are in `data/homes/greenhouses.ron`: save it, and every greenhouse around you is drawn again.
  A solid slab with `roof_eaves: Some((0.3, 0.45, 0.3, 0.45))` is a house's ceiling and carries its roof:
  the four numbers are how far the roof runs out past the slab, in metres, at its low x, low z, high x and
  high z sides.
- `lights`: the lights the home carries, each with a type (a row of `data/lighting/light_types.ron`, such as
  `"ceiling_panel"`), a position and a direction. `lumens` is how much light it gives, the number on a lamp's
  box: `Some(800.0)` is an ordinary bulb, and `None` takes the type's own, as `None` does for `color` and
  `range`. (Until 2026-12-23 this was `intensity`, which the game no longer reads.)
- `spawn` (optional): where you stand on entering, `Some((x, z))`.
- `structures`: stairs, ramps, ladders and similar pieces placed in the home.
- `zones`: the rooms, as labelled boxes (below).
- `open_shell`: the stretches of the home's outer edge that have no wall, one line each: `a` and `b`
  (its two ends), `height` (metres of what marks the line) and `material` (2 is concrete, 3 is
  wood). The garden's two street sides are 0.03, a strip in the ground you walk over. For a fence
  there, change those lines' `height` to 0.9 and their `material` to 3. Anything up to 0.6 is
  stepped over; anything taller stops you.
- `shell_thickness`, `road_nodes`, `road_edges`: more specialised parts (the last two are roads
  and rail tracks: points, and what joins them); leave them as they are unless you know what they do. The design doc above
  explains each.

**Each wall**

- `a`, `b`: its two corners (x, z). Corners snap to a 5 centimetre grid.
- `height`: how tall it is (3.0 if left out).
- `base` (optional): how high above the ground floor it stands, for a wall upstairs (0 if left out).
- `material`: a material number (below).
- `openings`: its doors and windows (below).
- `thickness` (optional): `Some(0.1)` for 10 centimetres; left out, the material decides.
- `layers`: extra surface coats on the wall; `[]` for none.
- `part` (optional): `Walls` for a house's outside wall and `Fence` for a fence, which are finished as you pick under
  **How your house looks** (Part 2c). Left out, the wall keeps its `material`.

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
9 steel balustrade, 10 oak balustrade, 11 greenhouse glass.

A field the game does not know is ignored, and a Save from the build editor in the Dev mode drops it.
For the project's rule that content like homes must live in data files rather than code, see
[Infinite of X](/library#infinite-of-x).

## The generated ship's files, field by field

*Checked against the code 2026-12-20: the loaders in `crates/humanity-ship/src/` (`drums.rs`,
`ship_looks.rs`, `ship_gen/mod.rs` and `ship_gen/shell.rs` for the members), the places on the
ring (`ring_plots.rs`) and the world's redraw, `src/engine/zone_view.rs`.*

Three files in `data/ship/` decide how the ship you live in is built and how it looks:
`gen_rules.ron`, `drums.ron` and `looks.ron`. This section is for someone who has never changed
one: what each file decides, the fields you are most likely to change, and what you will see. Each
file also starts with a long comment (the lines that start with `//`) explaining every field and
where each number comes from.

**Before you start**

- Read [Modding basics](/library#modding-basics) first: it says where your data folder is and how to edit
  a RON file without breaking it. Copy a file somewhere safe before you change it, so you can put
  it back.
- Sizes are in metres unless the field's name says otherwise: `_mm` is millimetres, `_px` pixels on
  your screen, `_deg` degrees.
- Change one number at a time, save, and look.

**How to see a change**

- In the world, about a second after you save, the ship is drawn again from the files.
- To see the outside of the ship, use the Dev play mode with the cheats switch on (the Cheats page):
  **F9** flies, **Z** stands every size of ship in a row beside your own (press it again to cut
  them open, in half and then across), and **X** switches between zone colours (each kind of part
  in one flat colour) and the materials look, which is what you see unless you change it (also in
  Settings > Graphics > Ship look).
- Where the plots, homes and streets stand is worked out when the game builds your world, so a
  change that moves them (the floor's `grid`, `world_ship`) shows there the next time the
  world is built: restart the game, or switch to another save.
- If a file has a mistake (a missing bracket, a misspelt field, a number out of range), the ship is
  not drawn until you fix it and save again. The log, `game.log` (where it is: "If something goes
  wrong", above), has a line starting `Zone view:` that says what is wrong. When the game builds
  your world from a file with a mistake, it shows the old default home instead and says so in a red
  message: the file, its line and what is wrong. A field the game does not know is often a file
  from a newer version of the game, and the message says an update will fix it.
- Changing the ship itself stops you joining a server whose ship is different (Part 3). How the
  ship is drawn does not: see the end of Part 4.

**`gen_rules.ron`: the rules every ship is built by**

The generator reads this file and an order (one file per size in `data/ship/orders/`) and works out
every part of the ship. Change a number here and every ship that uses it changes, in the world and
on the Maps page's **Compare ships** view. Its sections:

- `grid`: the floor's cells, where the homes stand: a cell's size (`cell_around_m` 55,
  `cell_along_m` 34: one home's plot, 55 m round the ring and 34 m along it), how many cells make a block between cross paths (`block_cells`), the narrowest
  path (`path_min_m`), the share of cells that are parks, commons, stairs and shafts
  (`shared_fraction`), the house's height (`house_height_m`) and the lift's core (`core_around_m`,
  `core_along_m`).
- `length_over_radius` (1.2): how long a ring may be, in radii, and still spin steadily. A ring is
  as long as the whole row pairs (two plots back to back and a path) that fit in that, and one more
  path, so no floor is left over at its ends.
- `shared_cells`: the kinds of shared cell, how often each comes (`weight`), and the home design a
  cell of the kind is drawn with where it stands across Main Street from the homes (`design`, a
  file in `data/homes/shipped/`, or `None` to leave those cells soil). Its door must be on the side
  that faces Main Street, its far side round (z = its depth). Nobody can claim one: no start in
  `data/homes/starts.ron` offers its kind.
- `stack`: what lies under the grass: `deck_m` (soil and the deck), `girders_m` (how much of that, at
  its foot, is open girders you see from below; keep the ceiling in `data/ways/halls.ron` just under
  the plate they carry), `underside_m` (the open space
  under the homes, 13 m, a proposal), `floor_zone_m` (the tanks over the hull) and `hangar_m` (how
  long each hangar under the homes is along the ship, 55 m: one under each pair of facing homes,
  0 for one open hall).
- The streets, roads, lanes and tram lines are not in this file: they are `data/ways/`, below.
- `hull_materials`: what a hull can be made of, each with the stress it is allowed to take
  (`working_mpa`) and its weight (`density_kg_m3`). An order picks one by its `id`.
- `structure`: the steel that holds the ship together, the glass roof's included (below).
- `discs`: the still disc of a ship whose order says `tail: Disc`. `gap_m` (30 m) is how far
  the disc stands off the last ring's end; `past_floor_m` (55 m) is how far the disc's rim reaches past
  the rings' floor; `water_m` (0) is how deep the clear water is in the discs, their skirts and the
  collars: 0 because no ship of the fleet carries shield water (decided 2026-12-19), so the disc
  is dry and has no skirt or collars, and 10 gives them all back; `frame_t_m2` (1.5) is how
  heavy the disc's steel frame is, in tonnes a square metre, in `frame_material` (one of the
  `hull_materials`); `skirt_m` (120 m) is how far the disc's skirt of water reaches back over the
  last ring; `collar_m` (120 m) is how wide the collar of water over each gap between two rings is;
  `collar_past_floor_m` (45 m) is how far out from the floor the skirts and collars sit.
- `spine`: the still tube down the middle of a ship whose rings are 1 km in radius or wider
  (`from_radius_m`) and whose order says `tail: Disc`: how far its skin is from the middle (`radius_m`, 150:
  the bright tube 300 m across that you see overhead from every street), how thick its wall is (`wall_m`)
  and what it is made of (`material`).
- `mast`: the still mast ahead of the glass front, for an order that says `head: Mast`: how long it is
  (`tip_m`, 785 m) and how thick, its leaning `mirror`, the `pole` round it and the `dome` at its tip, the glass
  ball of the observatory. The mirror sends no light yet, and nobody can go to the observatory yet.
- `hubs`, `loads`, `power`, `air` and `locomotive`: the still hub at the middle, the weights
  the hull carries, the power and heat, the air, and the engine
  car at the front. Their comments say what each number is.

**The glass roof's steel** (in `structure`). The steel ship you live in, and the big colony ships,
have a glass roof of long arched vaults side by side. Which way they run is the order's `runs`
(above): on the steel ship each vault runs round the ring, arching along it from one valley to the
next over every third street (222 m), so its ribs run toward the ship's open ends; set
`Along(blocks_per_vault: 1)` instead and each vault runs along the ring, arching round over one
block of plots, its ribs crossing the view of the ends. Either way the steel is the same:

- `roof_rib_every_m` (2): how far apart the ribs are: along the ship where the vaults run along
  it, round the ring where they run round. A rib is a round steel bar arching over every vault, on
  the outside of the glass, and each pane of glass spans the gap between two ribs, so this is also
  how wide each pane is.
- `roof_rib_diameter_m` (0.38): how thick each rib is. With the air in, the roof pulls on its ribs,
  and a rib too thin for the pull is refused: Compare ships says so, with the thickness it needs.
- `roof_panes_m` (0.06): how far the ribs stand off the glass (the panes hang under them).
- `roof_pressure_panes` (2), `roof_pane_thickness_of_span` (0.06), `roof_other_panes_m` (0.03) and
  `glass_density_kg_m3` (2500): the glass. Each pane is a stack: two pressure panes, either able to
  hold the air alone, each 6% as thick as the gap it spans (12 cm across 2 m), and 3 cm more of
  debris and scratch panes. They set how much the roof weighs, not how it looks.
- `roof_steel` (`"steel_s690ql"`): the ribs' and deep arches' steel, one of `hull_materials`.
- `gutter_width_m` (2) and `gutter_depth_m` (1): the box beam over each valley, where two vaults
  meet. Where the vaults run round the ring, a gutter rings the ship over every third street, and
  the end vaults' gutters are the tops of the ring's end walls.
- `roof_column_every_m` (21) and `roof_column_width_m` (2): how far apart the square columns are,
  standing on the floor under each gutter, and how wide each is: on the cross paths where the
  vaults run along the ring, in every third street where they run round it (a 2 m column in a 6 m
  street).
- `roof_column_clear_m` (`[(15.9, 32.5)]`): where the vaults run round the ring, the stretches of
  every home's street, in metres round from the start of its plot, that no column stands in: its
  car berth (15.9 to 27.4) and its gate's walk (29.5 to 32.5). The columns then stand evenly round,
  as near `roof_column_every_m` apart as keeps every one out of them: on the steel ship every
  28.5 m, eight between two cross paths. Add a stretch and they move to clear it too; empty the
  list and they stand every 21 m, some of them in a home's parking.
- `roof_arch_width_m` (1), `roof_arch_depth_m` (3) and `roof_arch_wall_m` (0.04): the deep arch
  over each pair of columns, a steel box that holds the roof up when the air is out (before a ring
  is filled, or after a breach). A placeholder size until the ship's structure is worked out.
- `front_bow_of_height` (0.15): how far a glass front wall bows out at its middle, as a share of its
  height. The steel ship's is 30 m tall, so it bows out 4.5 m. A flatter wall (a smaller number) needs
  thicker bars, a rounder one thinner; the ship works out how thick each must be (15 cm as shipped)
  and draws them so. A front of `Steel` ignores this number.

The roof's weight in the ship's sums comes from these: the glass, the ribs and the deep arches
(about 1.24 tonnes a square metre of roof as shipped).

What you will see: from your plot, look up. Through the glass the dark ribs run along the ship
every 2 metres, with clear glass between them, a gutter rings the ship over every third street, the
columns stand in those streets under it, and a deep arch runs along the roof over each column. Beyond them the
spine runs down the middle of the ship, with the dark spokes and lifts that reach it. Turn
the vaults to run along the ring (on the Maps page, or `runs` in the order) and the ribs cross the
roof instead, the gutters run along the ship over the cross paths and the columns stand on those. Make
`roof_rib_diameter_m` 0.76 and the ribs are twice as thick; make `roof_column_every_m` 42 and the
columns and deep arches stand about twice as far apart. Make `roof_rib_diameter_m` 0.2 and Compare ships refuses
the steel ship: its ribs would break. If you change `roof_rib_every_m`, change the glass's panel
size in `looks.ron` to match (the second number of `glass_laminated`'s `size_m`, 2.0), or the
dark lines in the glass no longer sit under the ribs.

**`drums.ron`: which ship stands in the world, and how it is drawn**

- `world_ship`: the order whose ship stands in the world, the one you live in (`"steel_ship"`, the
  name of a file in `data/ship/orders/` without `.ron`). Your home stands on its first ring.
- `lineup`: where the row of every size starts (`start`) and the space between two ships (`gap_m`).
- `patches`: how finely the ship's surfaces are drawn, in patches, small near you and large far
  away. `split_px` (1.5) is how far a patch may stray from the true curve, in pixels on your screen,
  before it splits into smaller ones: smaller is smoother and costs more. `max_leaves` is the most
  patches drawn in a frame, and `build_ms` the time a frame may spend making them.
  `member_side_per_width` (256) is for the roof's steel: a patch draws its ribs, gutters, columns and
  deep arches once each of its sides is at most this many times their width (a 0.38 m rib's patches
  are 97 m).
  Most people leave `patches` alone.
- `far_plots`: every home past the nearest dozen, which are drawn as themselves (the dozen change as you walk; how many
  is `stand` in `data/ship/homes.ron`, Part 4). A ring has 18,432
  plots; the ground under every other one shows its home and garden as a picture taken from straight
  above, so looking up at the ring's far side you see a town, and the ones near enough to you stand
  on that picture. A greenhouse's bars are drawn one by one to `bars_m` (120) metres from you, and past
  that as a tint of its glass; homes stand with their doors and windows to `whole_m` (300) and with plain
  walls to `plain_m` (1,500); their gardens' trees stand to `trees_m` (500). Raise one and more of the
  town stands, for more work for the graphics card. **How far ship detail is drawn**, in Settings > Graphics, makes
  `whole_m`, `plain_m` and `trees_m` longer or shorter together, from 0 to 3 times, without changing the file. `px` (512) is how many
  dots wide each picture is, a power of two from 64 to 2048: half of it takes a quarter of the
  graphics memory (1.1 MB a garden instead of 4.2) and looks softer nearer to you. The pictures begin
  to show `from_m` (15) metres from your eye and show fully from `full_m` (45): bring them closer and
  the picture on the ground nearby starts to look like a carpet.
- `members`: the parts drawn as steel members at their real sizes, one line each, by their role: the roof's
  ribs, deep arches, gutters and columns, the glass front's bars, the spokes, the lifts to the axis and the
  observatory's bars. Take a line out and that part is not drawn
  at all. `from_px` is how many pixels wide a member must be on your screen to be drawn: 1.5 draws a 0.38 m rib
  within about 270 m of you. Farther off, the glass's own dark lines stand in for the ribs. A smaller number
  draws a part from farther off. You can add another part the ship lays out as bars or posts; rings of
  members, such as the hoop ribs, cannot be drawn this way yet.
- `materials`: what each part is made of, by its `role` (the app's words name each role, under
  `ship_gen.parts` in `data/i18n/en.json`). `material` is a row of `looks.ron`, or `"hull"` for the
  order's own hull material; `thickness_m`, `skin` and `shows` can be left out (the file's header
  says what each does). The roof's bars are `(role: "roof_ribs", material: "roof_bar_steel")`, and
  `gutters`, `roof_columns` and `roof_arches` are `"dark_bronze_steel"`: point one at another material, such as
  `"steel_panel"`, and it is drawn as that.
- `other_material`: what every part not listed in `materials` is made of.
- `small_model`: the little model of the ship on its spec sheet (Colony page, **Spec sheet**): how round it is
  drawn, which parts are left out, and what its floor is coloured with. The sheet's rows are another file,
  `data/sheets/ship.ron`, which is read again when you save it.

**`looks.ron`: how each material looks**

One row per material, named by its `material` (the names `drums.ron`'s `materials` use, and the
hull materials of `gen_rules.ron`). A material with no row is drawn as `fallback`. This is what the
materials look draws; the zone colours come from `zone_kinds.ron` instead. The fields:

- `pattern`, written without quote marks: `Plates` (rows of plates, each row moved half a plate
  along, with seams between), `Grid` (panels in a straight grid with lines between, like glass in
  frames), `Mottle` (two colours in soft patches, like grass and soil), `Lawn` (a `Mottle` with tufts of grass
  over it, for a ground that `data/ship/lawns.ron` has a row for), `Homes` (a `Mottle` with the
  far homes' pictures over it, for the ring's ground: `drums.ron`'s `far_plots`), `Stripes` (slanted, half in each
  colour, a pair `size_m`'s first number along the edge: the mark of what one could run into), `Smooth` (one
  colour, like water or painted steel) or `Void` (not drawn at all, like air). The `fallback` cannot be `Void`.
- `colour`: red, green and blue, each 0 to 255, for example `(226, 228, 226)`. `second`: the lines'
  colour (or the second colour of a `Mottle`), written `Some((150, 152, 150))`; left out, it is the
  same as `colour`.
- `roughness`: 0 is a mirror, 1 is chalk. `metallic`: 0 painted, 1 bare metal; left out, 0.
  `variation`: 0 to 1, how much the colour wanders from plate to plate. Each must be 0 to 1.
- `glows_cd_m2`, for a `Smooth` look with a `second` colour: paint that glows in the dark in that second colour, so many
  candela a square metre, 0 to 100. Real paint of this kind has about 0.09 left after an hour, the big petals glow at 10. Left out: 0.
- `size_m`: a plate's or panel's size, round the ship and along it, in metres (for `Mottle`, the
  biggest patch and 0), in whole centimetres up to 167.76. Each must divide 3,000 evenly (0.5, 1,
  2, 2.5, 3, 4, 5, 6, 10, 12 and so on), or a seam shows every 3 km (the file's header has the
  whole rule).
- `line_mm`: the seams' or frames' widths, in millimetres (each under 1000), the same two ways as
  `size_m`: first the lines between the plates round the ship, then the lines between them along
  it, for example `(12, 12)`. The roof's glass is `(20, 400)`: thin seams where two panes meet, and
  a wide dark line under each rib.
- `alpha`: 0 to 1, how much light a pane stops looking straight through it; below 1 it is
  see-through (the roof's glass is 0.05). Left out, 1: solid.
- `surfaces` and `coated`: for glass, how many glass faces a look through it crosses, and whether
  they carry a coating that cuts reflections. Real glass passes less light the more slantwise you
  look through it, because each face reflects more; the roof's glass is `surfaces: 4, coated: true`
  (its panes bonded into one block plus a separate outer pane, every face coated), so looking
  toward the ship's open end low over the homes you still see through it. Make it `surfaces: 8,
  coated: false` and low views turn to a mirror-like grey. Left out, 0: the same at every angle.
- `milky`: `true` for the panes that send part of the day's light on in every direction, as greenhouse glass
  does. How much is the choice in Settings > Graphics > Light and sky > The ship's roof by day.
- `lamps`: `true` for the steel with a strip of lamps under it (the roof's bars; `lamps.ron`, Part 4).
- `joint_mm`, `round_mm`, `uneven_mm` and `grain_mm`: how raised the material is up close, in millimetres: how
  deep the lines between its plates lie, how far a plate's edge is rounded, how unevenly the plates lie and how
  high its grain is. All left out, it is flat.

The roof's steel is two rows of the same dark paint: `roof_bar_steel` for its bars, the ribs, and
`dark_bronze_steel` for its gutters, columns and deep arches (`pattern: Smooth`, `colour: (64, 58, 52)`,
`roughness: 0.5`): dark, as the frames of glasshouses are, so the roof never turns into a bright
sheet that hides the view out. To paint it red, change the colour in both rows to
`(180, 40, 30)` and save: about a second later the roof's steel is red, and so is everything else made of
`dark_bronze_steel`, such as the spokes. The glass is
`glass_laminated`: panes 3 m round by 2 m along, `size_m: (3.0, 2.0)`, a thin 20 mm seam where two
meet and a 400 mm dark line under each rib, in the same dark bronze (its `second` colour). Where
the vaults run round the ring the same numbers are read along first, so the dark lines still lie
under the ribs. Two rows
for one material are refused like any other mistake.

The gardens on the ring stand on these looks too. A garden plan's `ground` (Part 2b above) names a
row by its `material`, such as `mown_lawn`, so a row you add here is also a ground you can give
a garden.
