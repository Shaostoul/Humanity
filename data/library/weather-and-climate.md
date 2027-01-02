# Changing the weather and climate

**Checked against the code 2026-12-11:** the weather system
(`crates/humanity-systems/src/weather.rs`), the extreme-weather events
(`crates/humanity-systems/src/weather_events.rs`), each world's climate
(`crates/humanity-systems/src/env_layer1.rs`), the weather regions
(`src/renderer/env_regions.rs`), where each file is loaded (`src/engine/registries.rs`), and
which files no code reads at all. **Again 2026-12-11 (hot reload):** the three files the game reads
are now read again a moment after you save them, with no restart (`src/engine/registry_reload.rs`).
**Again 2026-12-26:** lightning and thunder (`src/engine/lightning.rs`), and what rain and snow leave on the
ground (`crates/humanity-systems/src/ground_cover.rs`).

This guide shows which parts of the game's weather and climate live in files you can edit, what
changes in the world when you edit each one, and which parts are still in the program. You do not
need any programming experience.

If you have never changed one of the app's files before, read
[Modding basics](/library#modding-basics) first: it explains where your data folder is and how to edit
a file safely.

## What is in a file, and what is not

The weather in the game has three layers:

1. **The climate**: how warm the air is, how thick, and which way the wind usually blows, at any
   place on a world and any time of year. **This is a file**, one row per world.
2. **The everyday weather**: clear, cloudy, rain, storm, snow, fog or sandstorm, changing every 6
   to 18 hours of game time, with odds that depend on the season. **This is in the program, not a
   file.** You cannot change the odds or add an everyday condition without a developer.
3. **Extreme events**: a thunderstorm, a blizzard, a tornado, a meteor shower, now and then on
   top of the everyday weather. **This is a file**, and a new event is a new entry.

Three more files shape what the weather looks like: how big a stretch of sky each kind covers, the lightning,
and the water and snow that lie on the ground afterwards.

| File (in your data folder) | What it changes | Read by the game? |
|---|---|---|
| `weather/events.ron` | The extreme events: when each can happen, how long it lasts, its wind, its particles, its clouds. | Yes |
| `environment/climate.ron` | Each world's temperature, air pressure and prevailing wind at the place you stand. | Yes |
| `environment/region_kinds.ron` | How large and how soft-edged a storm, rain, snow, cloud, fog or sandstorm area is, and the aurora. | Yes |
| `weather/lightning.ron` | Lightning and thunder: which weather has them, how often, how far off, how bright, how loud. | Yes |
| `weather/ground_cover.ron` | How fast rain wets the ground and leaves puddles, how fast it dries, and how snow settles and melts. | Yes |
| `biomes.ron` | Nothing. | **No.** No code reads it. |
| `clouds/archetypes.ron` | Nothing yet (the shapes of cloud types). | **No.** Only the project's tests read it. |
| `locales/silverdale_wa/climate.json` | Nothing in the game (real climate figures for the town the simulation is set in). | **No.** Only a script that writes documents reads it. |

There is no `sky` folder.

In the source code, two schema files describe weather data that does not exist:
`schemas/weather.toml` describes a `data/weather.csv` (planned) that was never made, and
`schemas/biome.toml` describes biome fields that do not match `biomes.ron`, which nothing reads.
Do not follow them.

## When the game picks up your change

The first three files are loaded when the game starts, and **read again about a third of
a second after you save one** while the game runs: they are among the game's lists
([Modding basics](/library#modding-basics), section 3). A message on the screen says "Data
files read again:" and names the file. No restart is needed:

- **Climate and weather areas** change at once: the game looks them up all the time.
- **Lightning and the ground** (`weather/lightning.ron` and `weather/ground_cover.ron`) are read again a moment
  after you save too, though they are not among the game's lists, so no message says so.
- **Events:** the game picks from your new list at its next roll. An event already running keeps
  the name, length and gust it started with until it ends (its clouds follow your edit at once).

If one of the first three cannot be read (a typing mistake, or a value the game refuses):

- **while the game runs**, it refuses your save and keeps what it had, and the message names the
  file and the reason. **Settings**, then **Data**, under "Live data files", says the same.
- **when the game starts**, it uses the copy built into it instead. **Settings**, then **Data**
  lists the file under "Not used this run", with the reason.

For the lightning and the ground, the game uses its own copy of the file at once, whenever that happens, and the
message and the list say the same.

## Extreme events: `weather/events.ron`

Each event is one entry in the `events` list:

```ron
(
    id: "thunderstorm",
    name: "Thunderstorm",
    seasons: ["Spring", "Summer", "Autumn"],
    temp_c: (min: 5.0, max: 40.0),
    wind_mps: (min: 6.0, max: 40.0),
    rarity_weight: 1.0,
    duration_s: (min: 300.0, max: 1500.0),
    wind_profile: Front(gust_mps: 18.0, direction_jitter_deg: 40.0),
    emitters: ["rain"],
    cloud: (coverage_boost: 0.35, tint: (0.55, 0.55, 0.62)),
    hazard: (damage_per_s: 0.0, radius_m: 0.0),
),
```

| Field | Meaning |
|---|---|
| `id` | The event's name for the computer: unique, small letters. |
| `name` | What the weather line on screen shows while the event runs. |
| `seasons` | When it may happen: any of `"Spring"`, `"Summer"`, `"Autumn"`, `"Winter"`, spelled exactly so. At least one. |
| `temp_c` | The air temperature range, in degrees Celsius, in which it may start. |
| `wind_mps` | The wind speed range, in metres a second, in which it may start. |
| `rarity_weight` | How likely it is next to the other events that could start. Above 0; bigger is more common. |
| `duration_s` | How long one lasts, in **game** seconds: a random time between `min` and `max`. |
| `wind_profile` | `None`, `Front(gust_mps: ..., direction_jitter_deg: ...)` or `Vortex(core_radius_m: ..., peak_mps: ...)`. |
| `emitters` | The particles it plays around you, by the names in `particles.ron` (such as `rain`, `snow`, `dust`, `sparks`, `smoke`, `fire`). At least one. |
| `cloud` | `coverage_boost` adds to how much of the sky is cloud; `tint` colours the clouds (red, green, blue, each 0 to 1). |
| `hazard` | Damage a second within a radius of the event. An event with damage needs a radius above 0. |

Every field must be there. In each range, `min` may not be above `max`.

### What an event does in the world today

- The weather line on the in-world display shows the event's `name` instead of the everyday
  condition.
- Its particles play around you, and the clouds ease towards its coverage and colour over about
  ten seconds.
- An event with a line in `weather/lightning.ron` (as shipped, the thunderstorm and the tornado) has lightning and
  thunder (below).
- A `Front` adds part of its gust (six tenths of `gust_mps`) to the wind, which also raises the
  sea's waves: glass with an old swell under it in a calm, six metres high and more in a gale
  (`water/sea_waves.ron`, in [Tuning numbers](/library#tuning-numbers), says how the wind raises them).

Not built yet: a `Vortex`'s wind does nothing, and **`hazard` deals no damage**. Both are planned
for a later step; the numbers in the shipped file are placeholders.

### When an event starts

Every 18 hours of game time the game rolls: about one roll in three (35 in 100) starts an event,
chosen by `rarity_weight` among the events whose season, temperature and wind fit the weather at
that moment. Events happen only on a world with air and water, and never while the weather panel
(below) is in control. You cannot start an event by hand.

Because both the 18 hours and `duration_s` are game time, how often you see an event depends on
the game's speed (**Settings**, **Gameplay**, the time speed). At the Realistic speed a game hour
is a real hour, so a roll comes once every 18 real hours. At faster speeds rolls come quickly but
an event also ends quickly: at "Garden testing" (720 times faster) a 300 to 1500 second
thunderstorm lasts about half a second to two seconds of real time.

### Worked example: a dust storm

Add this entry inside the `events` list, after the last `),` of another entry:

```ron
(
    id: "dust_storm",
    name: "Dust Storm",
    seasons: ["Summer"],
    temp_c: (min: 20.0, max: 50.0),
    wind_mps: (min: 8.0, max: 60.0),
    rarity_weight: 0.5,
    duration_s: (min: 600.0, max: 2400.0),
    wind_profile: Front(gust_mps: 20.0, direction_jitter_deg: 30.0),
    emitters: ["dust"],
    cloud: (coverage_boost: 0.2, tint: (0.75, 0.6, 0.45)),
    hazard: (damage_per_s: 0.0, radius_m: 0.0),
),
```

Save. It joins the list of events the game may roll in summer when it is warm and windy, from the
next roll on. Look for "Dust Storm" on the weather line.

## Lightning and thunder: `weather/lightning.ron`

In a storm the clouds light up from inside, a bolt strikes now and then, and the thunder follows three seconds later
for every kilometre, as it does in life. The list `storms` says which weather has it:

```ron
storms: {
    "storm": (a_minute: 4.0, strikes: 0.25),
    "thunderstorm": (a_minute: 8.0, strikes: 0.30),
    "tornado": (a_minute: 12.0, strikes: 0.20),
},
```

The name is an event's `id`, or an everyday condition in small letters (`storm`, `rain`, `snow`). `a_minute` is how many
flashes a minute can be seen or heard from one place, and `strikes` how large a part of them comes down to the ground
(0.25 is one in four). So a line `"dust_storm": (a_minute: 2.0, strikes: 0.1),` gives the dust storm above a little
lightning of its own.

The other lines say how far off the flashes are (`away_m`), how bright they are (`lumen_seconds`), how many arms a
bolt has (`arms`), and how deep and how far the thunder is heard (`thunder`). The notes in the file explain each.

Whatever the file says, there are never more than three flashes in a second on the whole screen, because faster flashing
can cause seizures, and with **Reduce motion** on (Settings > Look and language) the clouds only glow and fade slowly. Lightning
harms nobody. **Settings > Graphics > Lightning in storms** turns it off, the thunder too.

## Rain and snow on the ground: `weather/ground_cover.ron`

On a planet, rain darkens the ground that is open to the sky and leaves puddles, which dry in sun and wind. Snow settles,
and melts when the air is above freezing. Under a roof the ground stays dry. This is only how it looks: fields, lakes
and what grows have water of their own.

| Field | Meaning |
|---|---|
| `rain_mm_h`, `snow_mm_h` | What falls in an hour in the hardest rain and the hardest snowfall, in millimetres of water. |
| `film_mm`, `hollows_mm` | How much water makes a surface wet all over, and the most that stays in its hollows. |
| `snow_kg_m3` | How heavy settled snow is. Lower lies deeper. |
| `melt_mm_per_c_day` | How much snow melts in a day for each degree above freezing. |
| `sun_share` | How much of the Sun's heat goes into drying, 0 to 1. |

To see snow lie deep soon, raise `snow_mm_h` from 4 to 40 and make it snow with the weather panel (below).

## Climate: `environment/climate.ron`

One row per world, matched by `body`, the world's id (`earth`, `mars`). The Moon has no row on
purpose; a world without a row uses a simpler built-in model.

The fields that are easiest to understand:

| Field | Meaning |
|---|---|
| `sea_level_mean_c` | The world's average air temperature at sea level, in degrees Celsius (Earth: 15.59). |
| `p2_c` | How much colder the poles are than the equator (Earth: -26.43; more negative is a bigger difference). |
| `season_north_sea`, `season_north_land`, `season_south_sea`, `season_south_land` | How strong the seasons are, over sea and over land, in each half of the world. Two numbers each. |
| `north_winter_solstice_year_fraction` | Where in the game year the northern midwinter falls (0.75 is the start of Winter). |
| `surface_pressure_kpa` | Air pressure at sea level (Earth: 101.325). |
| `lapse_k_per_km` | How many degrees colder the air gets for each kilometre you climb (Earth: 6.5). |
| `wind_u_mean` ... `wind_v_sin` | The prevailing winds, as up to 16 numbers each. Leave these alone unless you know the model; the comments at the top of the file explain it. |

The game refuses a file with two rows for one world, a row with no `body`, more than 16 wind
numbers in a list, a negative pressure, a gravity or molar mass that is not above 0, or a number
that is not a number. The file's own comments explain every field and the formula behind it.

### What climate changes in the world

The climate decides the air **where you stand**:

- the temperature on the weather line, and how warm or cold your body gets out in it;
- the prevailing wind on the weather line, and with it the sea's waves.

It does **not** change the everyday weather's odds, which events may start, or how plants grow:
those read one overall temperature for the world, which is in the program.

### Worked example: a warmer Earth

In the `earth` row, change

```ron
sea_level_mean_c: 15.59,
```

to

```ron
sea_level_mean_c: 25.59,
```

Save, and be in the world on Earth. Within a moment the temperature on the weather line is about
10 degrees higher than before at the same place and time. Put the number back when you are done.

## Weather areas: `environment/region_kinds.ron`

When the weather is a storm, rain, snow, cloudy, fog or sandstorm, the game places an area of
that weather around you, and the cloud deck follows it; the aurora is placed the same way. This
file says how big and how soft-edged each kind of area is:

| Field | Meaning |
|---|---|
| `id` | Which kind: `storm`, `rain`, `snow`, `cloudy`, `fog`, `sandstorm`, `aurora`. (A `wildfire` kind is in the file, but nothing places one yet.) |
| `kind` | A number the graphics card uses to tell kinds apart. **Do not change it.** |
| `default_radius_km` | How far the area reaches, in kilometres from its middle. |
| `softness` | How much of that distance its edge fades over (0 to 1). |
| `band` | Which height it sits at: 0 the clouds, 1 the ground, 2 above the weather. |
| `params` | Four numbers whose meaning depends on the kind; the comments above each group explain them. |

For example, raising `default_radius_km` of `storm` from 600 to 1200 makes a storm's cloud mass
twice as wide, which you see best from high up or from orbit. It changes a moment after you save.

At the head of the file, `aurora` says how the auroras of every planet with air look: how strong they are when all is quiet and
in the greatest storm (`calm`, `storm`), how many `minutes` pass from one storm to the next, how folded and how rayed the
curtains are (`folds`, `rays`), and how far from the pole they stand (`ring_deg`). It holds two sets of numbers: `uses: Show` is
bigger and livelier than life, and `Real` is as it would be, fainter, nearer the poles and with a storm far less often.

## If something goes wrong

**First, look at "Live data files" in Settings, Data.** It says whether the game read your save
again, or names the file it did not read and why (the game then keeps what it had). Fix the
mistake and save again. **Reload data files now** makes it check.

**The file is listed under "Not used this run" in Settings, Data.**
The game could not read it and used its built-in copy. The reason names the problem. In a `.ron`
file the usual mistakes are a missing comma between entries, a missing bracket, a season spelled
differently (`"Fall"` instead of `"Autumn"`), or a field left out.

**Your event never appears.**
Check that its season, temperature and wind can happen together, that you are on a world with
air and water, and that the weather panel is not in control. Then remember the roll comes only
every 18 game hours. An `emitters` name that is not in `particles.ron` plays nothing; the game
does not check your names.

**Nothing changed after you saved.**
Look at "Live data files" (above): the game may have refused the file. An event already running
keeps its numbers until it ends, and a new event waits for the next roll.

## Trying weather by hand: the weather panel

Press **F11** in the world for the weather panel. It sets the everyday condition, the wind and the
intensity at once, has ready-made presets, and shows the name of an event while one runs. While
its "Take control (pause random weather)" box is ticked (pressing a condition or a preset ticks
it), no random weather or events happen; untick it to let the weather run again. It cannot start
an extreme event. The key is set in `keybinds.toml` (`weather_panel`).

## More

The design behind the climate and the weather areas: [Environment fields](https://github.com/Shaostoul/Humanity/blob/main/docs/design/environment-fields.md).
The plan for weather and water: [Weather and water roadmap](https://github.com/Shaostoul/Humanity/blob/main/docs/design/weather-water-roadmap.md).
