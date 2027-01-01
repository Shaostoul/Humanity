# Tuning numbers: gravity, walking speed and the other knobs

**Checked against the code 2026-12-11 (version 0.1589.7); again 2026-12-11 (hot reload):
`manufacturing.ron`, `garden/nutrients.ron`, `environment/climate.ron` and the cooking and preserving
parts of `food_system.ron` are now read again a moment after you save them; again 2026-12-19 (version
0.1593.0): `gui/your_home.ron` added; again 2026-12-19: its graph spans
(`src/gui/pages/your_home/layout.rs`); again 2026-12-22: the ship's air, the yard, mining, the
printers, the recycler and what is put together from printed parts; again 2026-12-23: where a
`game.csv` that does not read is said; again 2026-12-26: the files of the picture's light, water and marks
(`src/engine/hot_reload_gates.rs` and the file that reads each), the street lamps, the people on the town square and the server's homes; again
2026-12-31: surface reflections, leaves in the light, the streets' art, fountains, the flood hall and the seas.** Read
[modding-basics.md](/library#modding-basics) first: it says where the data folder is and how to edit a file
safely.

A *tuning number* is a number that changes how the game plays without adding anything new: how
fast you walk, how strong gravity is aboard your home, how much a masterwork tool is worth. Most of
them live in a handful of data files. This guide lists the ones that really do something today, says
which file looks like a tuning file but is read by nothing, and says when each change shows.

## game.csv: gravity and walking speed (live)

`data/game.csv` is a table of settings, one per line: the setting's name, its value, a description
and some notes. Change the number in the `value` column (the second one), save, and the game uses it
**within a moment, even while you play**.

Only ten of its rows are read by the game today:

| Setting | Shipped value | Unit | What it changes |
|---|---|---|---|
| `gravity_m_s2` | 9.81 | metres per second squared | Gravity aboard your home. 9.81 is Earth's. On a planet's surface each planet uses its own gravity, from its file in `data/planets/`. |
| `walk_speed_realistic_mps` | 1.4 | metres per second | Walking, in the Realistic walking pace |
| `run_speed_realistic_mps` | 4.0 | metres per second | Running (Shift), Realistic pace |
| `crouch_speed_realistic_mps` | 0.8 | metres per second | Crouched walking (hold C), Realistic pace |
| `walk_speed_brisk_mps` | 2.0 | metres per second | Walking, Brisk pace |
| `run_speed_brisk_mps` | 6.0 | metres per second | Running, Brisk pace |
| `crouch_speed_brisk_mps` | 1.0 | metres per second | Crouched walking, Brisk pace |
| `walk_gathers_s` | 0.45 | seconds | How long you take to reach full speed after pressing a key; 0 is at once |
| `walk_stops_s` | 0.25 | seconds | How long you take to come to a stop after letting go; 0 is at once |
| `walk_speed_simplified_mps` | 5.0 | metres per second | Walking, Simplified pace |
| `run_speed_simplified_mps` | 9.5 | metres per second | Sprinting, Simplified pace |
| `crouch_speed_simplified_mps` | 1.6 | metres per second | Crouched walking, Simplified pace |

**Which pace you are using** is chosen in **Settings > Gameplay > Walking pace**: Realistic, Brisk or
Simplified (Simplified for a new player). Only the three rows of the chosen pace move you.

### Step by step: make walking faster

1. Check your pace: **Settings > Gameplay > Walking pace**. Say it is Simplified.
2. Open `game.csv` in the data folder with your text editor.
3. Find the line that starts `walk_speed_simplified_mps,5.0,`.
4. Change `5.0` to `6.0`. Change nothing else on the line: keep every comma where it is.
5. Save.

What you should see: walking in the game is faster straight away. The words under **Walking pace** in
Settings > Gameplay show the new numbers ("Simplified: 6.0 metres a second walking and 9.5
sprinting...").

### The rules the game applies

- **A value that is not a number, or is zero or less,** is ignored, and that row falls back to the
  speed built into the program.
- **Running is never slower than walking**, and **crouching is never faster than walking**: the
  game raises or lowers them to the walking speed if you write otherwise.
- **The `min_value` and `max_value` columns are notes.** The game does not check your value against
  them.
- **On a shared server, the server has the last word on speed.** It checks every move against its own
  limit, 25 metres per second on foot as shipped (`on_foot_mps` in the server's
  `data/ship/shared_world.ron`), and stands you back where it last saw you if you go faster. Your
  `game.csv` changes how fast your own game moves you; it cannot make you faster than a server
  allows.

### The rows that do nothing (yet)

These thirteen rows are in the file but **no code reads them** (each name was searched for in the
code on 2026-12-11), so changing them does nothing at all:

`hold_to_build_time`, `grid_snap_size`, `show_build_grid`, `max_build_distance`,
`enable_hot_reload`, `day_length_minutes`, `time_scale`, `crop_growth_multiplier`,
`water_evaporation_rate`, `hunger_rate`, `thirst_rate`, `stamina_regen`,
`terminal_velocity`.

The file's header also says changes are noticed and reloaded, and `enable_hot_reload` mentions an
"F5 hot-reload". Only the ten rows above are reloaded, and there is no F5 reload.

### Adding a walking pace of your own

A pace's name is what ties it to its rows: a pace called `stroll` would read `walk_speed_stroll_mps`,
`run_speed_stroll_mps` and `crouch_speed_stroll_mps`. The list of paces Settings offers is in
`data/gameplay/levels.json` (the entry with `"id": "walk_pace"`), and each level's name and sentence
are word keys in `data/i18n/en.json` (see [translations.md](/library#translations)). So a new pace is three
rows in `game.csv`, one level in `levels.json` and its words. `levels.json` is read only when the game
starts, so restart afterwards.

## The choices in Settings > Gameplay (restart)

`data/gameplay/levels.json` lists every gameplay setting that has levels (body heat, illness, death,
hostile wildlife, garden pests and more), each level in the order Settings shows it, and the level a
new player gets (`default`). Some levels carry a `value`, a number the setting uses as it is:

- `hostile_wildlife`: the share of each wild pack that spawns (`few` is 0.34, `normal` is 1);
- `garden_pests`, `pollination`, `soil_ph`: how strongly each acts, from 0 (off) to 1 (realistic);
  a value outside 0 to 1 is held to that range.

The file is read once, when the game starts. A level you add must be one its system understands
(each system turns the level's `id` into its own mode), so adding levels is mostly for paces and
these numbered settings.

## Other files with numbers in them

Each of these explains its own numbers in notes at its top. Open it and read those first.

| File | What its numbers change | When a change shows |
|---|---|---|
| `manufacturing.ron`, the `quality_levels` list | the grades of goods you make by hand: each grade's score band (`threshold_min`, `threshold_max`) and `durability_multiplier` (how long a tool lasts) | a moment after you save |
| `garden/nutrients.ron` | how much nitrogen, phosphate and potash crops take, in grams | a moment after you save |
| `food_system.ron` | nutrition per 100 g, spoilage, preserving and cooking methods | the cooking and preserving parts a moment after you save; nutrition, spoilage and what eating a meal does only at start (restart) |
| `environment/climate.ron` | each world's temperature, air pressure and wind | a moment after you save ([weather-and-climate.md](/library#weather-and-climate)) |
| `world/death.ron` | what dying costs in the Realistic death mode: how long your pack stays, how close you must be to take it back | restart |
| `gui/your_home.ron` | the Home page: `tile_size` (a crop place's tile), `card_width` and `stat_width` (the least widths of a widget card and a status tile), in points, and `air`, each reading's scale and the band where it is good (oxygen and carbon dioxide from OSHA, pressure and temperature from the International Space Station's cabin range, each source named in the file), `graph_minutes` (the spans the power, water and air graphs offer, in game minutes, 1 to 1440, in the order their toggle lists them) and `graph_start` (the one they show first; it must be one of `graph_minutes`) | on the next frame (the page's Arrange control writes the same file) |
| `ship/air.ron` | the air of the ship's rings: how much the plants take in, how many people and animals breathe, the machines that dry and clean it. The Commons, the streets and your garden have this air, and Colony's card "The ship's air" shows it (its `lines` say when the card warns). `spare_air` is how much air a ring keeps for a hole, how fast it goes in and how much new air is made a day | a moment after you save |
| `medical/bad_air.ron` | what bad air does to a person: the lines for headache, tiredness, short breath and a light head, and `no_oxygen`, how fast you pass out where there is too little oxygen to breathe (`clear_s` is seconds of clear thinking at each oxygen pressure, from real pilots' tables) and how much slower that is in the Station-supplied level (`simplified_times`) | a moment after you save |
| `ship/parts.ron` | the parts under the homes and what lets air through between them: the area of each opening, and the difference in pressure that pushes a flap open | a moment after you save; a hole that is open stays open |
| `ship/refuge.ron` | the refuge's own air: how big its hand valve is, how near even the two sides must be before its door opens, how much carbon dioxide its canisters take up and how much oxygen its bottle holds, how good they keep the air, and how soon the crew bring new ones | a moment after you save |
| `livestock/sharing.ron` | which farm animals may live together, a row a pair: in one pen (`building`), on one field (`together`), one after the other (`in_turn`), and the reason the game gives. A pair with no row is kept apart, so give an animal you add its rows | the next time you enter your world |
| `ship/animal_sections.ron` | the ring's own sheep, goats and cows: how many, how long they stand on each piece of ground, how fast the grass grows, and how many rows of plots at the ring's end are grass and not homes (`row_pairs`; that one, read when the game starts, also moves how many homes, reactors and plants a ring has). The animals are counts so far, and nobody can see them. A file with a herd that breaks the rules above, or that comes back before the ground has rested, is refused: the game says why and keeps the herds it had | a moment after you save |
| `ship/gene_vault.ron` | the gene vault: how each plant and animal is kept asleep, and what it needs to live again. A plant or animal you add has a place there by itself; add its id under a way to say more. No page shows it yet | a moment after you save |
| `ship/street_lamps.ron` | the lamp posts along the ship's streets: `lumens` is how much light each gives (raise it for brighter streets), `reach_m` how far it reaches, and the rows how many there are and where they stand | about a second after you save ([ship-and-home.md](/library#ship-and-home), Part 4) |
| `crowd/town_day.ron` | the people on the town square: what brings them there (`errands`), how many of each are there at every hour of the day (`here`, 24 numbers from midnight on), how long they stay (`takes_min`) and how many of them each level of Settings > Graphics > Townspeople shows (`levels`). Nothing about them is sent, so on a server everybody needs the same file to see the same people. Their names are the lists in `crowd/townspeople.ron` | a few seconds after you save |
| `ship_power.ron` | the ship's reactors, on Colony's card "The colony's power": how many homes share one (`homes_a_reactor`), so how many the ship has, and how much power each gives | restart |
| `ship/yard.ron` | the yard that builds the ship's next ring, on Colony's card "The yard": how heavy the ring is, how many ships bring rock and what each carries, and what a home can give | restart |
| `mining/drones.ron` | the craft that mine for a home (the drone and the mining tug): what each brings back, the power a trip takes, how many trips before a service | restart |
| `mining/hauler.ron` | your share of the ship's hauler: how much rock it brings, how many homes share it, how long a load takes | restart |
| `asteroids/rock.ron` | what each kind of asteroid is made of, in grams a tonne, and so what the refinery makes of it | a moment after you save |
| `printing/printers.ron` | the home's 3D printers: what each melts, how many kilograms it lays an hour, how big a part it takes, how much is lost | a moment after you save |
| `printing/put_together.ron` | everything made by hand of several materials, from guns and coats to toasters: what share of each one's weight is steel, plastic, wood, cloth and so on, which machine it is made at, and how many are made at a time | a moment after you save |
| `printing/recycler.ron` | the recycler: what comes back from each material and how much the melt loses | a moment after you save |
| `feedstock/forms.ron` | rod, strip and wire: what the rolling mill makes, and which things a smith makes from each on Realistic | a moment after you save |
| `ship/shared_world.ron` | a server's rules for moving aboard: the fastest walk it allows, who counts as in view, how long between two moves of one home | when the server starts (for people who run a server) |
| `server/homes.ron` | whether people may pick a home on your server's ship yet (`open`), whether the map they pick it on is shown (`map`), and how many days a home is kept for somebody who does not sign in, once the ship is full (`away_days`; 0 is for good). What you change in Server Settings > Homes on the ship wins over this file | the next time somebody asks for a home, no restart (for people who run a server) |

"A moment after you save" means these files are among the game's lists, which the running game
reads again about a third of a second after you save one, with a message on the screen
("Data files read again:" and the file names). A save it cannot read is refused, and the game keeps
what it had (modding-basics.md, section 3).

### How the picture looks: light, water and marks

These change what you see, not what happens in the game (only the waves also carry whoever swims in them). Each explains
its numbers in notes, and a change shows a moment after you save unless the table says otherwise. If the game cannot read
what you saved, it uses its own copy of that file until you fix it, and a message at the corner of the screen names the
file and what is wrong. The controls named here are in Settings > Graphics.

| File | What its numbers change |
|---|---|
| `gui/graphics_presets.json` | the **Presets**: each is a list of settings by their names in `config.json`. Copy one and give it an `id`, a `name` and a `note` of its own, and it is one more button: a faster one, say, or yours. In the one marked `"kept"`, **Everything at its best**, `"highest"` in place of a value means the highest level there is of that setting. Read when you press a preset; the kept one also at each start |
| `gui/new_packs.ron` | **Download new packs as they come**: how much room stays free on the disk, how soon it looks and tries again (restart) |
| `gui/photo_mode.ron` | photo mode: how far and how fast the camera goes, its lenses, how many people a picture holds. Read each time photo mode opens |
| `gui/reflection_levels.json` | **Surface reflections**: how many rooms near you show in glossy things with their furniture, and how sharp, on each level (restart) |
| `lighting/bloom.ron` | the glow round bright lights: how much, how far, and the brightest one point may be |
| `lighting/camera_blur.ron` | **Depth of field** and **Motion blur**: the lens while you play, the widest blur, how long the shutter stays open |
| `lighting/exposure.ron` | how eyes get used to the light: how bright starlight, a lit room, noon and snow are each shown, and how fast the eye follows |
| `lighting/hdr_display.ron` | what the **HDR display** sliders go between, and what is used when Windows does not say how bright the display is |
| `lighting/held_lights.ron` | the lights you can carry: how much light each gives, in `lumens` (the number on a lamp's box), its colour, its beam and how far it reaches |
| `lighting/leaves.ron` | **Leaves and grass in the light**: what each level draws, how much light a leaf or a petal lets through, and how it shines |
| `lighting/near_shade.ron` | **Near shade**: how far a thing shades what is beside it, and how finely each level works that out |
| `lighting/picture_looks.ron` | the looks of **Colour look**. Copy a line, give it an `id` and a `name: "..."` of its own, and it is in the list |
| `lighting/render_scale.ron` | **Render scale**: how much of the window's width and height each level draws |
| `lighting/room_things.ron` | how furniture and people darken and colour the light a room throws back |
| `lighting/screen_light.ron` | **Screens light the room**: how many screens, how near and how far |
| `marks/kinds.ron`, `marks/placed.ron`, `marks/feet.ron` | **Surface marks**: the kinds of stain, print and scorch mark, those that belong to a place, and what feet leave behind, in grass too |
| `marks/levels.ron` | how many marks each level of **Surface marks** draws, and how far off; `art` names the layers the ship's streets have on it (restart) |
| `marks/paths.ron`, `marks/living.ron` | the glowing stones, lines, grass and chalk of the ship's streets, and what lives on the lines: [ship-and-home.md](/library#ship-and-home) |
| `air/kinds.ron` | **Light in the air**: how thick the dust of a room is, and how dust, fog and smoke take the light |
| `air/levels.ron` | how finely each level of **Light in the air** works it out, and how far off (restart) |
| `materials/surface_finishes.ron` | **Skin, cloth and paint**: how skin, each cloth, polished leather, a car's paint and an eye take the light, and which of them people's clothes are made of |
| `materials/surface_relief.ron` | **Surface relief**: how far stones, bark, bricks and boards stand out, and how near you must be to see it |
| `water/clear_water.ron` | **Water surface**: what each level draws |
| `water/flood.ron` | the flood hall, a glass room of water at the far end of the effects row (Dev mode): how large it is, how finely its water is worked out, and what it does by itself |
| `water/fountains.ron` | fountains and spouts: how they sound, and how their water tears, falls and splashes, in two sets of numbers (`uses: Show` or `Real`) |
| `water/lakes.ron` | how far you can see into lakes and rivers, and their colour. A lake that somebody measured has a line of its own, by its name on the map |
| `water/sea_waves.ron` | **Real waves**: how far the wind has blown over the sea before it reaches you, and the swell from storms far away |
| `water/seas.ron` | how far you can see into the open ocean, and the seas and bays that are murkier, each by its place on the map |

Lightning, and what rain and snow leave on the ground, are in [weather-and-climate.md](/library#weather-and-climate). Fire,
smoke and every other effect are in [effects.md](/library#effects).

### Used only in part

In `manufacturing.ron`, one thing is used today: `quality_levels`, of which each grade uses only the fields named above: the other lists in the file (`production_stages`, `assembly_configs`, `waste_products`,
`pipelines`) and the grades' `description`, `appearance_modifier` and `recyclable` are read by
nothing yet.

## Files that look like tuning files but are read by nothing

- `data/config.toml` (graphics, paths, accessibility), `data/player.toml` (new player defaults) and
  `data/calendar.toml`. They are carried with the game, but no code reads them (searched
  2026-12-11). The real settings are in **Settings**, saved in your `config.json`.
- The fourteen `game.csv` rows above.
- `materials/procedural_materials.ron` (searched 2026-12-26).
- `lighting/light_types.ron`, the kinds of lamp the construction page offers, is built into the program: changing it in
  your data folder does nothing. To make one lamp of a home brighter, give that lamp its own `lumens` in the home's
  design, such as `lumens: Some(3000.0)` ([ship-and-home.md](/library#ship-and-home)).

## Troubleshooting

**I changed a number and nothing happened.**

1. For the files the table says are read "a moment after you save", look at **Settings > Data**,
   "Live data files": did the game read your save again, or did it refuse the file, and why?
   **Reload data files now** makes it check.
2. Is it one of the ten `game.csv` rows that are read? The other fourteen do nothing.
3. Is it the row of the pace you are using (Settings > Gameplay > Walking pace)?
4. For the files in the table above marked "restart", did you restart?
5. Did you edit the right data folder? Compare with **Settings > Data > Game data (modding)**.

**All my speeds went back to the old ones.** If `game.csv` as a whole cannot be read (a broken line,
say), the game uses its own built-in copy of the file. A message on the screen says so,
with the line, and **Settings > Data** lists the file until it reads again. Look for a missing or
extra comma.

**I am faster in my own home than on a server.** Expected: the server checks speed against its own
limit (above).

**I want the original numbers back.** Copy your saved copy back (modding-basics.md, section 6), or
type the shipped values from the tables above.

## For the curious

- `game.csv` is read by `game_setting_f64` in `src/assets/mod.rs`; the live reload is the `game.csv`
  block of `src/engine/hot_reload_gates.rs`; gravity is also set at start in
  `src/engine/engine_boot.rs`.
- The walking pace: `src/engine/walk_pace.rs` (`pace_for`, `apply`).
- The gameplay levels: `src/gui/gameplay_levels.rs`.
- The quality grades: `crates/humanity-systems/src/crafting/quality.rs`; how the game's lists are
  read again after a save: `src/engine/registry_reload.rs`.
- A server's speed check: `src/relay/handlers/move_check.rs`, with its rules in
  `crates/humanity-ship/src/moves.rs`.
- What reloads when: [hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md).
