# The colonies: Earth and the mothership, Earth's real market, and what drones mine

Code: `src/gui/pages/colony.rs` (the Colony page), `src/gui/pages/colony/market.rs` (its market card),
`src/gui/kept_json.rs` (the files it reads, read again when saved), `web/pages/colony.html`,
`colony-app.js` and `colony-market.js` (the website's example),
`scripts/gen-game-example.js` (writes the example's colonies). Data: `data/colonies/*.json` (one file
per colony), `data/gui/colony.json` (the page's widgets), `data/planets/earth.ron` (the in-game
Earth), `data/ship_power.ron` (the mothership's plant), `data/market/earth.json` (Earth's real
market). Its refresh: `scripts/market-data.js` (fetches and writes), `scripts/market-recipes.json`
(which number, from which table), `scripts/lib/market-read.js` (the readers).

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
   it was read. `data/` ships as CC0, so public-domain US federal sources come first (the USGS's
   Mineral Commodity Summaries, the USDA, the EIA, the Census Bureau, the Federal Reserve); what may and may not
   be taken is [the dated finding](../reference/findings/2026-12-21-real-market-data.md), and a new
   source needs its own. A good a source does not cover stays out rather than being guessed.
4. **The numbers are refreshed by a script now and from the app later.** `scripts/market-data.js`
   downloads each source's release, writes `data/market/earth.json` and prints what changed; the in-app control (a button on the market widget, or the Dev page) comes after, logged
   in [in-app-ops.md](in-app-ops.md) until then.
5. **Presented cleanly, the app first.** A market widget for a colony that has one: goods grouped by
   kind, each with its price in words a person reads ("$1.07 a liter"), what the world makes in a
   year ("1.9 billion tonnes"), the year, and where the number came from in its hint. The website's
   example mirrors it.
6. **The mothership has no market:** nothing aboard is bought or sold (2026-12-24, [ship-stores.md](ship-stores.md)).
   What its homes make (drone mining, gardens) can stand here one day as amounts, never as prices.
7. **The drone question stays his.** Rung 4 puts the real world's yearly production next to what the
   game's drones mine today, as numbers in a short note (section 5); whether drone yields should follow real ones is his call.

## 3. The data

### 3.1 A colony's file (`data/colonies/<id>.json`)

The colony's id is the file's name (`earth`, `mothership`).

| Field | What it is |
|---|---|
| `name`, `about` | Keys of its name and its one line in `data/i18n/en.json`; the line is also its button's hint. |
| `kind` | `ship` or `planet` (more as they come). A ship shows the power, air, captain, crew and hangars cards (the last three hidden until they have something to show); a planet the planet card; both show where your home is and the way to the Map, in `data/gui/colony.json`'s order with its pictures. |
| `first_home` | True for the colony new homes start in (one colony): shown first and marked "(your home)". |
| `planet` | A planet colony's planet file under `data/` (`planets/earth.ron`): the page reads its radius, gravity and day there (`PlanetDef`), never a copy. |
| `market` | The market file under `data/` it keeps, if it has one (Earth: `market/earth.json`): the market card shows it. |

The page reads the folder with `KeptJsonDir` (`src/gui/kept_json.rs`): every `.json` file, read
again when one is added, removed or saved, and all of them every frame with the "turn off all reuse"
switch off. A file that does not read is named in a warning and the rest are shown. The planet file
is read with `KeptRon`, the one asked for last.

### 3.2 Earth's market (`data/market/earth.json`)

`kinds` names the groups (food, metals, energy, building, vehicles; the page puts them A to Z);
`sources` gives the name of each source the numbers name, from the registry; `goods` has one row per
good: `id`, `name` (a key), `kind`, and up to three numbers, each left out where no free source has it:

| Number | What it is |
|---|---|
| `price` | `usd`, US dollars per the measure in `per` (`kg`, `t`, `g`, `l`, `m3`, `bbl`, `dozen`, `kwh`, `each`). |
| `world` | `amount` in `unit` (`t`, `bbl`, `m3`, `kwh`, `each`): what the world produced in the year. |
| `usa` | The same for the United States. |

Each number carries `year`; `what`, the key of the sentence saying which price or which count it is ("What
shops in the United States charge for whole milk."); `printed`, the number and unit exactly as the
source prints it, where it prints one (a sum of countries or an average of months is worked out);
`estimate` where the source calls it one; `months` where a year's average has a month missing;
`source` (an id in `data/sources/registry.json`), `url`, `table` (where in it) and `read` (the day).
Its words are `earth_market.*` in `data/i18n/en.json`.

**To refresh it:** `node scripts/market-data.js` (about 350 MB of downloads, read and deleted). It needs
curl and pdftotext. Once a year each source brings out a new edition at a new address (the USGS in
February): change the address in `scripts/market-recipes.json` first. A number it cannot read keeps the
value it had, and the script says which and why and ends with an error. **To add a good:** a row in the
recipes, its words, and the script with `--only <id>`. **To check it without the network:** `--check`,
which `scripts/tests/market-data.test.js` also runs.

What it refuses, so a wrong number is not written: a table whose heading, unit or column has changed;
a USGS number with a footnote's mark glued to it (the PDFs print footnote 8 before 222,000 as
"8222,000"), caught by its commas or by a jump of more than double or less than half in a year; two
rows where one was expected; and a year that is not over, for which the sources print projections.
Checked against the code 2026-12-21.

## 4. The rungs

Each is checked working before the next.

1. **The two colonies as data, both apps.** `data/colonies/mothership.json` (the page as it stood:
   where, power, ways, captain, crew, hangars) and `data/colonies/earth.json` (where, the planet from
   `planets/earth.ron`: 12,742 km across, gravity 1.00 times Earth's, a 24-hour day; and the way to
   the Map); the switch; on a phone, the page now shows what reads only data files and says which
   lines need the 3D world. The website's example (`/colony`) has the same switch, from
   `data/game_example.json`'s `colonies`, and an engine test holds its widget lists to the app's
   `fits`. **Built 2026-12-21.** Checked against the code 2026-12-21.
2. **Earth's real market data**: 101 numbers for 38 goods in `data/market/earth.json` (section 3.2),
   read by `scripts/market-data.js` from the releases of six US federal agencies and one national
   laboratory's book, almost all for 2025. The sources compared:
   [the scan](../reference/research/2026-12-21-real-market-data/README.md); what may be taken:
   [the finding](../reference/findings/2026-12-21-real-market-data.md). **No free source found for:**
   lumber, glass, potatoes, a price for coffee, and the world's eggs, uranium, vehicles, sand and
   gravel, and crushed stone.
   **Built 2026-12-21.**
3. **The market card, "What things really cost"**, in the app and on the website, from the same file.
   A table for each kind of good, goods and kinds A to Z, as many tables side by side as fit, each next
   one under the shortest column. A row: the good, its price ("$1.07 a liter"), what the world and what
   the United States produce in a year ("686 million tonnes"). Three figures, in words from a million up;
   "about" before a number its source calls an estimate; the year beside a number only when it is not
   the file's newest, which the card names once; "not found" where no free source prints it. Pressing a
   row opens its details right under it, one at a time: for each number, what it counts, how the source
   prints it, the source, its table, the day it was read, and a button that opens it. Nothing is
   cut short, on a computer or a phone, where a row's words take two lines and the tables leave the
   United States to the details. The card takes the page's whole width (`wide` in
   `data/gui/colony.json`). New shared parts: `data_table::show_with_details` (a table whose rows open;
   the website's `.data-table tr.row-opens`) and `KeptJsonAt`. One list of cases
   (`scripts/tests/fixtures/market/shown.json`) holds the app and the website to the same words for a
   number. **Built 2026-12-21.** Checked against the code 2026-12-21.
4. **The drone note**: section 5, a drone's year beside the real world's. **Written 2026-12-21**; he chose real
   amounts on 2026-12-22, and it was worked out again.
5. Later, each its own rung: the mothership's market (item 6 above); the in-app refresh; more
   colonies.

## 5. The drone question (rung 4): the numbers

The operator, of the real market data: "That might help us understand how much resources we might
generate in game via players mining with drones? I'm not sure." These are the numbers side by side.
Nothing in the game was changed, and whether anything should be is his call.

**His answer, 2026-12-22**, asked whether to make the ores as poor as real ones: "Yeah, let's do that. [...]
We're not really concerned about dollar value. We need sheer volume." So the ores, the recipes and the
asteroids changed together ([ore-to-parts.md](ore-to-parts.md)), and this section was worked out again.

**One drone today.** It brings home 85 kg of rock a trip, and a trip takes a full
charge: 4,264 watt-hours at 3,000 watts, 1 hour 25 minutes (`data/mining/drones.ron`); the flight itself
takes about 16 seconds. A game day is a real day by default, so a drone sent out again the moment it is
charged makes about 17 trips a day, some 6,100 a year: 520 t of rock. In the table it flies all year to
the kind of asteroid that holds the most of that metal, and everything it brings goes through the
refinery (`data/asteroids/rock.ron`). The prices and the world's year are Earth's, from
`data/market/earth.json`; the iron is priced as imported steel, the nearest it has.

| Metal | From | A trip brings | Worth on Earth | A drone's year | The world's year | Drones to match the world |
|---|---|---|---|---|---|---|
| Iron | metallic | 77 kg | $84 | 473 t | 1.9 billion t of steel | 4.0 million |
| Nickel | metallic | 6.7 kg | $101 | 41 t | 3.9 million t | 95,000 |
| Aluminum | carbonaceous | 970 g | $4 | 6.0 t | 74 million t | 12 million |
| Copper | metallic | 13 g | $0.14 | 78 kg | 23 million t | 290 million |
| Silver | carbonaceous | 0.011 g | $0.01 | 68 g | 26,000 t | 380 million |
| Gold | metallic | 0.05 g | $5 | 310 g | 3,300 t | 11 million |
| Platinum | metallic | 2.4 g | $94 | 15 kg | 170 t | 11,000 |

**What they say.**

- **Volume is iron and nickel.** One drone brings home 473 t of iron in a year, and a trip to a metallic
  asteroid is worth about $285 on Earth, about a third each of iron, nickel and platinum.
- **No rare metal is easy riches any more.** Before this, one drone hauling platinum ore beat all of Earth's
  mines. Now it takes 11,000 of them, and gold and silver come by the gram. Platinum is still the easiest
  precious metal to come by, because a metallic asteroid here holds what rich real ones do.
- **Copper is the one to be careful with**, which is why the plan makes house wiring of aluminum.
- **The refinery is slower than the drone.** At its real speed it gets through 10 kg an hour, 88 t a year, a
  sixth of what one drone can carry; at the Simplified speed, 60 times that, it is never the one waited for.
- **The asteroids do not run out.** M-12 alone is 2.2 million tonnes, 26 million trips.

Checked against the code 2026-12-22.

## 6. Rules that must stay true

- A number in a market file was read at the source it names, on the day it says; never remembered,
  never invented, never an estimate of ours.
- Nothing here draws or reads on a frame that does not show the Colony page; the files are kept by
  their modified time and obey the "turn off all reuse" switch (`kept_json.rs`).
- Every word is a key in `data/i18n/en.json`; every control has a hint.
