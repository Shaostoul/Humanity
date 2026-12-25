# Adding a Room Structure to HumanityOS

**Checked against the code 2026-12-11:** the building pieces in `structure_types.ron` (and
`wall_materials.ron`, `lock_types.ron`) are built into the program, so editing them in your data
folder changes nothing until the program is rebuilt from source; the guide now walks through
adding a room type, which does work from a text editor; room layouts are the ship file and your
home's design (not `data/ships/layout_medium.ron`, which nothing reads); the code path is
`crates/humanity-ship/src/room_types.rs` (not `src/ship/`); there is no file watch on `rooms.ron`;
`just validate-data` is for source checkouts only. Again 2026-12-19 (version 0.1593.0): the ship's rooms are
`data/ship/shared_places.ron` and the home pod's `data/ship/home_pod.ron` since the seed ship
went; an Elevator's optional `speed_m_s`. Again 2026-12-23: a `rooms.ron` the game cannot read
no longer leaves the rooms without names; the game uses its own copy and says so on the screen.

This guide shows you how to add your own room type to the game, and how a
new building piece is added. No programming knowledge is needed for the
first. If you can open a folder and edit a text file, you can do this.

## What is a room-structure in HumanityOS?

Two kinds of thing make up the rooms you walk through:

- **A room type** says what a room IS FOR: a kitchen, a bedroom, a wet
  room. It gives the room its name, its purpose, and the actions you can
  do there. Room types live in a plain text file in your data folder, and
  you can add your own.
- **A building piece** is something you place in the world: stairs,
  ramps, ladders, elevators, railings. These are described in a text file
  too, but that file is built into the program, so a new piece needs the
  program rebuilt from its source code (Part 2 below).

## What you need

1. **A text editor.** This is a program for editing plain text files.
   Windows comes with Notepad, which works fine. (Notepad++ or VS Code
   are nicer, but optional.)
2. **Your data folder.** This is the folder where the game keeps the files
   you can edit. To find it, open HumanityOS, go to **Settings**, then
   **Data**, and press **Open** on the line "Game data (modding)". (If you
   unpacked the game's download, it is the `data` folder next to
   `HumanityOS.exe`; some setups keep it in `%APPDATA%\HumanityOS\data`
   instead.) Paths below that start with `data/` mean this folder.
3. That is all. No special tools, no internet connection.

### A quick word about the file format

The files you will edit end in `.ron`. RON stands for "Rusty Object
Notation". It is just a way of writing structured information as plain
text, with parentheses and `name: value` pairs. You do not need to
learn it in advance. You will copy an existing entry and change a few
values, and the pattern will be obvious.

### Where room and structure content lives

Room and structure content is split across three groups of files.
`schemas/room.toml` and `schemas/structure.toml` (in the source code) are
reference sheets about them: you read them, you do not edit them.

1. **Room types** (what a room IS, like "kitchen" or "bedroom"):
   `data/rooms.ron`. Each entry has a name and a purpose, and may have
   actions, an access level, a default color and material, equipment
   (item ids from `data/items.csv`), power use, a life support flag, an
   ambient sound, a minimum size, and tags. The labels for in-room actions
   live in `data/rooms/room_actions.ron`. **Both are read from your data
   folder**, so your edits count.
2. **Where rooms are** (the walls, and which room type each room gets):
   the ship's shared places, `data/ship/shared_places.ron`, the home pod
   under every plot, `data/ship/home_pod.ron`, and your home's design,
   `data/homes/homestead.ron`. A room gets its type from a labelled
   zone covering it. [Changing your ship or home](ship-and-home.md)
   explains these files.
3. **Building pieces** (walls, stairs, ramps, ladders, elevators, decks,
   roads, guards and handrails): one entry each in
   `data/blueprints/structure_types.ron`. Wall surface materials are
   one-line entries in `data/blueprints/wall_materials.ron`, and door
   locks are in `data/blueprints/lock_types.ron`. **These three are built
   into the program** (`crates/humanity-ship/src/structure.rs` reads its
   own copy, made when the program was built): the copies in your data
   folder are for reading, and editing them changes nothing in the game
   you have installed.

## Part 1: add a room type (works with a text editor)

1. **Make a safety copy.** Open your data folder in your file browser.
   Copy the file `rooms.ron` and paste the copy somewhere OUTSIDE the data
   folder, for example your Documents folder. If anything goes wrong, you
   can put the original back from this copy. (One mistake in `rooms.ron`
   makes the game set the whole file aside and use its own copy, so none
   of your changes show until you fix it.)
2. **Open the real file.** In your text editor, open `data/rooms.ron`.
3. **Look at an existing entry.** The whole file is one list of named
   entries, wrapped in curly brackets `{` and `}`. Each entry starts with
   the room type's id in quotes, then a colon, then its details in
   parentheses. Here is the real "kitchen" entry, exactly as it appears in
   the file:

   ```ron
       "kitchen": (
           name: "Kitchen",
           purpose: "Food preparation, cooking, and nutrition management",
           actions: ["cook", "store_food", "eat"],
           access: "shared",
           default_color: (0.6, 0.5, 0.25, 1.0),
           default_material: "stainless_steel",
           equipment: ["stove", "refrigerator", "food_processor", "sink", "counter", "storage_cabinet"],
           power_draw_watts: 1200,
           requires_life_support: true,
           ambient_sound: "ambient.space_station",
           min_size_m: (3.0, 2.5, 3.0),
           tags: ["food", "utility"],
       ),
   ```

4. **Copy that entry.** Select the whole block, from `"kitchen": (` to
   the closing `),` and copy it. Paste the copy directly below the
   original, still inside the curly brackets. The comma after the closing
   parenthesis matters: it separates entries.
5. **Change the id first.** Every entry needs a unique id. Change
   `"kitchen"` in your copy to something new, all lowercase, with
   underscores instead of spaces. For example `"pantry"`.
6. **Change the `name` and `purpose`.** These are what players see, so
   normal words are fine: `name: "Pantry"`, `purpose: "Cool, dark storage
   for food"`. Both are required; every other field may be left out.
7. **Change the actions.** `actions` lists what a person can do in the
   room, by ids from `data/rooms/room_actions.ron`. For a pantry,
   `actions: ["store_food"],` reuses the kitchen's "Store Food". To make a
   new action, add a line to `room_actions.ron` the same way, such as
   `"check_shelves": (label: "Check Shelves", page: "inventory"),`.
8. **Keep the quotes and commas.** Text values sit inside double
   quotes. Numbers do not. Every `name: value` pair ends with a comma.
   If you match the shape of the original entry, you are safe.
9. **Save the file.**

### Give a room your new type

A room type does nothing until a room uses it:

1. Start the game and enter your home.
2. Press **B** to open the build editor. It reads `rooms.ron` again each
   time it opens.
3. Select the zone that covers the room you want by clicking its box in
   the 3D view (the editor's **Zones** list names every zone of your
   home). The zone's panel has a **room type** list, which now includes
   your "Pantry". Pick it.

The room now shows its new name and purpose when you stand in it, with
its actions listed. (Pressing E in a room does something today only for
actions that open the appearance, wardrobe or medbay pages; the others are
shown as labels.) Where the change is kept depends on your play mode: in
Normal and Creative it is kept in your character's save, and in the Dev
mode it is written into your home's design file. You can also set a
zone's `room_type` by hand in that file: see
[Changing your ship or home](ship-and-home.md).

## Part 2: a new building piece (needs the source code)

New stairs, ramps, railings and other pieces are entries in
`data/blueprints/structure_types.ron`, but, as above, that file is built
into the program. To add one you need a copy of the source code and the
tools to build it (the [contributor guides](../../contributor/00-START-HERE.md)
explain the setup). The steps:

1. In the source code, open `data/blueprints/structure_types.ron`. The
   whole file is one list, wrapped in square brackets `[` and `]`. Here is
   the real "Stairs" entry, exactly as it appears in the file:

   ```ron
       (
           id: "stairs", label: "Stairs", category: "Structure",
           kind: Stairs, shape: Steps, size: (1.2, 3.0, 4.5), color: (0.55, 0.55, 0.58), steps: 16,
           note: "A staircase climbing one 3.0 m storey: 16 risers of 187.5 mm on 281 mm treads, 33.7 degrees, 1.2 m wide, inside the 2021 IRC and England's Approved Document K (docs/reference/findings/2026-10-20-stairs-guards-and-headroom.md). Both codes ask for handrails, and it carries them on both sides (the handrail row below). Walk up it (the ground-height sampler lifts you step to step).",
       ),
   ```

   The numbers in it are a real stair's: 3.0 m climbed in 16 steps is
   a 187.5 mm rise per step, and 4.5 m of floor is a 281 mm tread, both
   inside the building rules the note names. If you make a steeper or
   shallower stair of your own, keep each step's rise and tread inside
   those rules too, or people trip on it in real life.
2. Copy the entry, paste it below the original inside the brackets, and
   give the copy a new `id` (such as `"spiral_stairs"`) and `label`.
3. Change one field at a time (the field reference is below).
4. Rebuild the program and start it. Your piece appears in the build
   editor's Structure palette under the label you gave it.

## Seeing it in the game

- **Room types and actions** (`data/rooms.ron` and
  `data/rooms/room_actions.ron`) are read from your data folder when the
  3D world first opens, each time you open the build editor, and each time
  the editor rebuilds your home after an edit. The code that reads them is
  `RoomTypeRegistry::load` in `crates/humanity-ship/src/room_types.rs`.
  The game does not watch these files while it runs, so after saving an
  edit, open the build editor (B) to have them read again. (The comment at the
  top of `rooms.ron` says "Hot-reloadable"; in practice that means these
  moments, not the instant you save.)
- **Building pieces, wall materials and locks** are part of the program:
  they change only when the program is rebuilt.

The simple habit that always works: **save your edit, then restart the
game.**

## If something goes wrong

1. **Read the message at the corner of the screen,** or look at
   **Settings > Data**: a file the game cannot read is listed there under
   "Not used this run", with the line and what is wrong on it. The game's
   log says the same: open `game.log` in `%APPDATA%\HumanityOS\logs` (or in
   the `logs` folder beside the app, if you keep everything beside it) and
   search for `[built-in data copy] data/rooms.ron`.
2. **The game will not crash from a broken file.** If it cannot read
   `rooms.ron`, it uses the copy built into the program, so the rooms keep
   their names and only your changes are missing. The file most likely has
   a typo: a missing comma, a missing quote, or an unmatched parenthesis.
3. **Worst case, restore your backup.** Copy your safety copy from step 1
   back over `rooms.ron` and you are back where you started.
4. **If you work from the source code** (with Rust and Node installed),
   `just validate-data` checks the data files in that copy, not your
   game's data folder. Its first run takes minutes because it builds the
   program.

## Field reference

### A room type in `rooms.ron`

- The id in quotes before the colon: the unique internal name, lowercase
  with underscores.
- `name`: the name players see. Required.
- `purpose`: a sentence saying what the room is for. Required.
- `actions`: ids from `data/rooms/room_actions.ron`, in square brackets.
- `access`: `"private"` for a room visitors find closed until its owner opens
  it, such as a bathroom; `"shared"` or `"public"` for any other (`"shared"` if
  left out).
- `default_color`: four numbers, red, green, blue and opacity, each from
  0.0 to 1.0, such as `(0.6, 0.5, 0.25, 1.0)`.
- `equipment`, `tags`: lists of words in square brackets.
- `default_material`, `power_draw_watts`, `requires_life_support`,
  `ambient_sound`, `min_size_m`: written down for each room today, but not
  yet used by the game's room code; you can leave them out.

### An action in `room_actions.ron`

- The id in quotes before the colon: what a room's `actions` list names.
- `label`: the words players see.
- `page`: which page of the app the action belongs to, such as
  `"inventory"` or `"crafting"`.
- `filter` (optional): narrows that page, such as `"cooking"`.

### A building piece in `structure_types.ron` (needs a rebuild)

- `id`: the unique internal name, lowercase with underscores, in quotes.
- `label`: the name players see in the build menu, in quotes.
- `category`: which build-menu group it appears in; use `"Structure"`.
- `kind`: what the piece DOES in the game (Wall, Stairs, Ladder,
  Elevator, Teleporter, Train, Road, Deck, Guard, or Handrail), no
  quotes.
- `shape`: which 3D shape is drawn (Box, Steps, Ramp, Ladder, Frame,
  Slab, Balustrade, or Handrail), no quotes.
- `size`: three numbers in parentheses: width, height, depth, in meters.
- `color`: three numbers in parentheses: red, green, blue, each from
  0.0 (none) to 1.0 (full).
- `steps`: how many steps or rungs it has; use 0 for pieces without any.
- `note`: a short sentence shown to players explaining the piece, in
  quotes.
- `guard` and `handrail`: only on the Guard and Handrail entries, the
  measurements of their parts (posts, balusters, the rail). Leave them
  out of any other piece.
- `speed_m_s` (optional, Elevator only): how fast the lift's car moves,
  in metres a second, as `Some(1.0)`. Left out, a lift moves at the
  game's default, 1.5. The home's lift (`home_lift`) carries `Some(1.0)`,
  18 m from the home pod to the house in 18 seconds.

Want to go deeper? The design rule behind all of this ("anything that
can exist more than once is a data file, not code") is explained in
[the infinite-of-x design note](../../design/infinite-of-x.md).
