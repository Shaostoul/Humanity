# Adding a Planet to HumanityOS

**Checked against the code 2026-12-11:** saving an existing planet's `.ron` file shows the change
within a frame (it said "restart"); a planet file is read only when its name is a body id in
`sol.json` (so a new world needs its catalog entry first); the catalog holds 70 bodies; the
fields `breathable`, `cloud_base_km`, `cloud_top_km` and `gravity_curve` added, and the three
orbit fields marked as not read; where the data folder is; `just validate-data` is for source
checkouts only.

This guide walks you through creating your own planet, step by step.
You do not need any experience with games or programming. If you can
open a folder and edit a text file, you can do this.

## What is a planet in HumanityOS?

A planet is a world you can see in the sky, on the Maps page, and (for
some worlds) walk on. Each planet is described by small text files that
the game reads when it starts. Change the text, and you change the world.

## What you need

1. **A text editor.** This is a program for writing plain text. Windows
   comes with one called Notepad. Any text editor works.
2. **Your data folder.** This is the folder where the game keeps the files
   you can edit. To find it, open HumanityOS, go to **Settings**, then
   **Data**, and press **Open** on the line "Game data (modding)". (If you
   unpacked the game's download, it is the `data` folder next to
   `HumanityOS.exe`; some setups keep it in `%APPDATA%\HumanityOS\data`
   instead; in a copy of the source code it is `C:\Humanity\data`.) The
   paths below that start with `data/` mean this folder.

A planet lives in two layers:

- **Layer 1, the catalog:** one entry in `data/star_systems/sol.json`.
  This file lists all 70 bodies in the solar system (planets, moons, the
  Sun) and says what orbits what. Every view in the game (the Maps page,
  the sky, the orrery) reads this one file. Each body has an `id`, a short
  lowercase name such as `moon` or `mars`.
- **Layer 2, the surface file:** `data/planets/<id>.ron`, for example
  `data/planets/moon.ron`. This optional file turns a plain dot in the
  sky into a detailed world with terrain, colors, and gravity. Its name
  must be the body's `id` from the catalog: the game looks for exactly
  `planets/<id>.ron` for each body, and never reads a file whose name is
  not a body's id. RON is just a text format, like a form with labeled
  blanks.

There is also a third, optional layer: `data/solar_system/<name>.ron`
holds encyclopedia facts (Earth, Mars, and the Sun have one). And
`schemas/celestial_body.toml` documents the whole pattern, including a
modding guide, if you want to read more later.

## Step by step

We will copy the Moon and turn it into your own world, called `myworld`.
(If you only want to change an existing world, skip step 1 and edit its
file, such as `moon.ron`, directly.)

1. **Add your world to the catalog.** Open `data/star_systems/sol.json` in
   your text editor. Find the Moon's entry (search for `"id": "moon"`); it
   starts at the `{` on the line above that, and ends at the matching `}`
   many lines below, just before the next `{`. Copy that whole block. Paste it right after the Moon's block, put a
   comma between the two blocks, and in your copy change `"id"` to
   `"myworld"` and `"name"` to the name you want. To keep it from sitting
   exactly on top of the Moon, change `"semi_major_axis_km"` (its distance
   from Earth, in kilometers) to another number, such as `600000`. Do not
   touch the `catalog_version` line at the top (see "Seeing it in the game").
2. Open your file browser and go to the `data\planets` folder. Find the
   file `moon.ron`. Copy it, then paste the copy in the same folder.
   Rename the copy to `myworld.ron`: exactly the id you gave your world in
   the catalog, with the `.ron` ending.
3. Open `myworld.ron` in your text editor. Ignoring the comment lines
   (lines that start with `//`), it looks like this:

```
(
    name: "Moon",
    radius: 1737400.0,
    gravity: 1.62,
    terrain_seed: 7,
    ore_seed: 777,
    atmosphere_color: None,
    atmosphere_scale: 0.0,
    has_water: false,
    albedo: Some("planets/moon_albedo.bin"),
    sea_level: 0.45,
    land_color: (0.45, 0.45, 0.45, 1.0),
    water_color: (0.1, 0.1, 0.1, 0.0),
    orbital_radius: 384400000.0,
    orbital_period: 2360592.0,
    rotation_period: 2360592.0,
    axial_tilt: 0.0267,
    surface_relief: 0.025,
    noise_frequency: 3.0,
    noise_octaves: 6,
    ...
    polar_cap_latitude: 2.0,
)
```

   (The `...` stands for a few extra color lines in the real file.)

4. Change one field at a time. Start with `name: "Moon"` and put your
   own name between the quotes.
5. Delete the `albedo:` line. That line points at a real photo map of
   the Moon. Your new world does not have one, so the game will paint it
   from the color fields instead.
6. Try changing `terrain_seed: 7` to any other whole number. A seed is a
   starting number for the random terrain generator. Different seed,
   different mountains.
7. Make it colorful. Each color is four numbers between 0.0 and 1.0:
   red, green, blue, and opacity. For example, `land_color:
   (0.2, 0.6, 0.2, 1.0)` is green land.
8. Save the file. That is the surface layer done.
9. Restart the game. Your world is now in the catalog (the sky, the Maps
   page) with your surface on it. From now on, edits to `myworld.ron` show
   while the game runs (see below).

Want real-world detail instead of generated terrain? Earth uses extra
data files (`data/planets/earth_heightmap.bin`, `earth_albedo.bin`,
`earth_ocean_mask.bin`, and the `earth_tiles` folder) built from NASA
and NOAA sources. The heights come from NOAA's ETOPO 2022, built by
`examples/build_earth_grid.rs` and `examples/build_earth_tiles.rs`; the
ocean mask by `scripts/build-ocean-mask.js`; the colors by
`scripts/build-earth-albedo.js` (other worlds use
`scripts/build-planet-albedo.js`).
That is an advanced topic, but it is the same pattern: point the
`heightmap:` and `albedo:` fields at the built files.

## Seeing it in the game

Two situations, two different rules:

- **You edited the surface file of a body the game already knows** (like
  Mars, the Moon, or your own world after its first restart). Just save
  the file. The game watches the `planets` folder: when you save a `.ron`
  file there, it reads the planet files again and rebuilds their surfaces,
  so a new color, sea level or terrain setting shows in the sky within a
  frame, with no restart. (The code is the planet gate in
  `src/engine/hot_reload_gates.rs`.)
- **You added a brand new body, or changed the catalog.** The catalog,
  `data/star_systems/sol.json`, is read once each time the game starts,
  so restart the game after editing it. No rebuild is needed: the game
  reads that file from your data folder first and only falls back to its
  built-in copy when the file is missing or unreadable.

  One caveat, and it is the only one: the file carries a
  `catalog_version` number, and the built-in copy wins if the one on disk
  is OLDER. So when you hand-edit, leave the version number as you found
  it (or raise it). Lowering or deleting it makes your edits vanish with
  no error. (You may see an older path, `solar_system/bodies.json`,
  mentioned in places; that name is kept only as an alias for the same
  catalog.)

Everything above works
without rebuilding.

## If something goes wrong

- The game is forgiving. If a planet file has a mistake in it, the game
  skips that file and keeps running instead of crashing. Your broken
  planet stays a plain dot in the sky. The game's log says which file and
  where: open `game.log` in `%APPDATA%\HumanityOS\logs` (or in the `logs`
  folder beside the app, if you keep everything beside it) and search for
  "Could not load planet def".
- If your new world does not appear at all, check that its file name is
  exactly its `id` in `sol.json`, and that you restarted after editing
  `sol.json`. If `sol.json` itself has a mistake, the game uses its
  built-in catalog instead and lists `star_systems/sol.json` under
  **Settings > Data**, "Not used this run", with the reason.
- If the planet looks wrong, compare your file against
  `data/planets/moon.ron` or `data/planets/mars.ron`. A missing comma or
  quote is the usual culprit.
- If you work from a copy of the source code (with Rust and Node
  installed), `just validate-data` checks the data files in that copy, not
  your game's data folder. Its first run takes minutes because it builds
  the program.
- Worst case, delete your new file and copy `moon.ron` again. You cannot
  break anything permanently by editing these files.

## Field reference

One line per field, in plain words. Fields marked (optional) can be
left out entirely.

- `name`: the display name of the world.
- `radius`: size of the planet in meters (Earth is 6371000.0).
- `gravity`: pull at the surface in meters per second squared (Earth is 9.81).
- `terrain_seed`: starting number for the terrain generator; any whole number.
- `ore_seed`: starting number for where ores and resources appear.
- `atmosphere_color`: color of the air glow, or `None` for airless worlds.
- `atmosphere_scale`: thickness of the air layer as a fraction of the radius (Earth is about 0.015).
- `has_water`: `true` if the world has liquid water, `false` if not.
- `breathable` (optional): `true` if a person without a suit can breathe the open air. Leave it out for `false` (Earth and the made world Agartha say `true`). Trees and grass grow only on a world where it is `true`.
- `sea_level`: how high the water sits, from 0.0 (none) to 1.0 (highest peaks).
- `land_color`: base color of low land (red, green, blue, opacity, each 0.0 to 1.0). The game also grows trees and grass on low land where this color looks green enough. To keep a desert bare, make red at least 1.4 times green, as in `(0.81, 0.57, 0.37, 1.0)`.
- `water_color`: color of the oceans.
- `orbital_radius`: distance from the Sun (or parent body) in meters. Not read by the game today: where the body sits and how it moves come from its catalog entry in `sol.json`.
- `orbital_period`: how long one trip around the orbit takes, in seconds. Not read today, for the same reason.
- `rotation_period`: how long one day lasts, in seconds (shown as the day length when you stand on the world).
- `axial_tilt`: how far the spin axis leans, in radians (Earth is about 0.41). Not read today: the tilt comes from the catalog.
- `surface_relief`: how tall mountains get, as a fraction of the radius (Earth is about 0.02).
- `noise_frequency`: higher numbers give more, smaller continents.
- `noise_octaves`: 1 to 8; more octaves give rougher, more detailed ground.
- `shore_color`: color of the beach band just above the water.
- `highland_color`: color of mid-height land.
- `mountain_color`: color of high rocky ground.
- `cap_color`: color of polar ice caps and the very highest peaks.
- `basin_color` (optional): color of low basins, or `None` to auto-darken the land color.
- `polar_cap_latitude`: where ice caps start; a value above 1.0 turns caps off.
- `heightmap` (optional): path to a real elevation data file, or leave out for generated terrain.
- `albedo` (optional): path to a real surface color map; when present it replaces the color fields above.
- `scale_height_m` (optional): thickness of the visible atmosphere shell, in meters.
- `cloud_coverage` (optional): how cloudy the sky is, 0.0 (clear) to 1.0 (overcast). Leave it out for no clouds at all.
- `cloud_base_km` and `cloud_top_km` (optional): the lowest and highest the clouds reach, in kilometers above the ground. Leave them out for Earth-like heights scaled to your world.
- `gravity_curve` (optional): gravity that changes with height, as a list of (height in meters, gravity) pairs, such as `Some([(0.0, 9.81), (5000.0, 0.0)])` (heights below the ground are negative). Leave it out for the same `gravity` everywhere, which is right for any natural world; `agartha.ron` has a worked example.

Happy world building.
