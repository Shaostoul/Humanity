# The colonies: Earth and the mothership, Earth's real market, and what drones mine

<!-- planned files: data/market/earth.json scripts/market-data.js docs/reference/research/2026-12-21-real-market-data/ -->

Code: `src/gui/pages/colony.rs` (the Colony page), `src/gui/kept_json.rs` (the files it reads, read
again when saved), `web/pages/colony.html` and `colony-app.js` (the website's example),
`scripts/gen-game-example.js` (writes the example's colonies). Data: `data/colonies/*.json` (one file
per colony), `data/gui/colony.json` (the page's widgets), `data/planets/earth.ron` (the in-game
Earth), `data/ship_power.ron` (the mothership's plant). Planned: `data/market/earth.json` (Earth's
real market, rung 2), `scripts/market-data.js` (its refresh, rung 2).

## 1. What the operator asked (2026-12-21)

His words, as the orchestrator passed them on: "Oh, let's start with 2 colonies. The first one is
Earth and the other is the mothership. Then we want to figure out how to provide real market data on
things like steel and milk and automobiles and everything. Then we want to present all of that info
in a nice clean fashion. We're just concerned about filling in data with whatever we can actually
find. That might help us understand how much resources we might generate in game via players mining
with drones? I'm not sure."

## 2. The end point

The whole feature, planned once so each rung is a piece of it (CLAUDE.md, "Plan the whole feature,
build it in rungs").

1. **Colonies are data.** Each colony is one file in `data/colonies/`: what it is called and what it
   is (words by key), its kind (a ship, a planet, later a station or an outpost), whether new homes
   start there, the planet file a planet colony is, and (rung 2) the market file it keeps. A new
   colony (the launch's desert outpost on Agartha, a station, a Mars base) is a new file and its
   words, no code. Which of the page's widgets fit it follows from its kind, a rule in code
   (`colony::fits`): what a widget can draw depends on what it reads (the power card reads the
   mothership's plant), so a file could not honestly give Earth a power card.
2. **One Colony page shows any colony.** A switch at the top names every colony, yours first and
   marked as yours, then the rest A to Z; the widgets below are the chosen colony's, in the order
   `data/gui/colony.json` gives them. Your colony is the one new homes start in until a home can
   move (then the save says which).
3. **Earth's market is the real world's.** Prices, and yearly production where a source gives it, for
   steel, milk, automobiles and a broad starter set: staple foods, metals and ores, energy, building
   materials, vehicles. Every number was read at its source; each row keeps its value, unit, year,
   the source's id in `data/sources/registry.json` and the URL of the table it came from, and the day
   it was read. `data/` ships as CC0, so public-domain US federal sources come first (USGS Mineral
   Commodity Summaries, USDA, EIA, BLS, BEA); a CC BY source needs a dated finding in
   `docs/reference/findings/` first and its own licence notice in place of the CC0 folder. A good a
   source does not cover stays out rather than being guessed. Rows that match a game item name it
   (`data/items.csv`), so the game can compare.
4. **The numbers are refreshed by a script now and from the app later.** `scripts/market-data.js`
   reads each source's machine-readable release, writes `data/market/earth.json` and prints what
   changed; the in-app control (a button on the market widget, or the Dev page) comes after, logged
   in [in-app-ops.md](in-app-ops.md) until then.
5. **Presented cleanly, the app first.** A market widget for a colony that has one: goods grouped by
   kind, each with its price in words a person reads ("$4.07 a gallon"), what the world makes in a
   year ("1.9 billion tonnes"), the year, and where the number came from in its hint. The website's
   example mirrors it.
6. **The mothership's market is the game's** (a later rung): the trading post's base values
   (`data/trade_goods.ron`, credits) and what its homes make (drone mining, gardens), beside Earth's
   real prices for the same goods.
7. **The drone question stays his.** Rung 4 puts the real world's yearly production next to what the
   game's drones mine today, as numbers in a short note (section 5); whether drone yields, or the
   game's prices, should follow real ones is his call.

## 3. The data

### 3.1 A colony's file (`data/colonies/<id>.json`)

The colony's id is the file's name (`earth`, `mothership`).

| Field | What it is |
|---|---|
| `name`, `about` | Keys of its name and its one line in `data/i18n/en.json`; the line is also its button's hint. |
| `kind` | `ship` or `planet` (more as they come). A ship shows the power, captain, crew and hangars cards; a planet the planet card; both show where your home is and the way to the Map, in `data/gui/colony.json`'s order with its pictures. |
| `first_home` | True for the colony new homes start in (one colony): shown first and marked "(your home)". |
| `planet` | A planet colony's planet file under `data/` (`planets/earth.ron`): the page reads its radius, gravity and day there (`PlanetDef`), never a copy. |
| `market` | (Rung 2.) The market file under `data/` it keeps (Earth: `market/earth.json`). |

The page reads the folder with `KeptJsonDir` (`src/gui/kept_json.rs`): every `.json` file, read
again when one is added, removed or saved, and all of them every frame with the "turn off all reuse"
switch off. A file that does not read is named in a warning and the rest are shown. The planet file
is read with `KeptRon`, the one asked for last.

### 3.2 Earth's market (`data/market/earth.json`, rung 2)

One row per good: `id`, `name` (a key), `kind` (food, metals, energy, building, vehicles), `item` (the
`data/items.csv` row it matches, if any), `price` (`value`, `unit`, `year`, `what`: which price,
such as a US average retail price or a world average), `production` (`value`, `unit`, `year`, `scope`:
world or United States), and `sources` (each `source`, an id in the registry, with `url`, `table` and
`read`, the day it was read). The units are a short list the page turns into words.

## 4. The rungs

Each is checked working before the next.

1. **The two colonies as data, both apps.** `data/colonies/mothership.json` (the page as it stood:
   where, power, ways, captain, crew, hangars) and `data/colonies/earth.json` (where, the planet from
   `planets/earth.ron`: 12,742 km across, gravity 1.00 times Earth's, a 24-hour day; and the way to
   the Map); the switch; on a phone, the page now shows what reads only data files and says which
   lines need the 3D world. The website's example (`/colony`) has the same switch, from
   `data/game_example.json`'s `colonies`, and an engine test holds its widget lists to the app's
   `fits`. **Built 2026-12-21.** Checked against the code 2026-12-21.
2. **Earth's real market data**: the source scan in
   `docs/reference/research/2026-12-21-real-market-data/`, then `data/market/earth.json` and
   `scripts/market-data.js`, the sources in the registry.
3. **The market widget**, egui first, the website mirroring it.
4. **The drone note**: section 5 filled with the numbers.
5. Later, each its own rung: the mothership's market (item 6 above); the in-app refresh; more
   colonies; and, if he chooses, game prices or yields that follow real ones.

## 5. The drone question (rung 4)

To be filled: one drone's year at the game's numbers (`data/mining/drone.ron`, `DRONE_CAPACITY`,
the trip's phases, the charge between trips), and the real world's yearly mine production of the
same ores.

## 6. Rules that must stay true

- A number in a market file was read at the source it names, on the day it says; never remembered,
  never invented, never an estimate of ours.
- Nothing here draws or reads on a frame that does not show the Colony page; the files are kept by
  their modified time and obey the "turn off all reuse" switch (`kept_json.rs`).
- Every word is a key in `data/i18n/en.json`; every control has a hint.
