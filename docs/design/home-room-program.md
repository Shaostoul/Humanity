# The home room program: which rooms a home needs, and why

**Status (2026-12-11): the drafts are deleted.** The operator's decision that day: "Let's go through
and delete the old stuff. Since the design is just placeholder." The six draft homes this document
made into data (the household homestead and the homestead for one on plots h1 and o1, the four row
houses on Row Street with its alleys, green and plots r1 to r20) are gone from the data, the ship file
and the code. The one-person home is replanned from scratch in [minimum-home.md](minimum-home.md).
What stays: the room reasoning below as background, the layout checks
(`crates/humanity-ship/src/home_program_tests.rs`, `a_draft_passes_every_check` for a draft file),
the drawings (`scripts/draw-homes.js`), open shell spans, passages and the fences on your plot line.
The rest of this document is the record as written.

Status: **approved by the operator, 2026-11-13** (his answers at the end of section 7). Phase 2 the
same day made the two drafts home-design data, offered as starts beside the default (section 8),
and drafted the row house for his review (section 9); after his answers, the row houses became four
layouts on Row Street with an open green (section 10, as built).

The operator, 2026-11-13, redirecting the Fibonacci-square homestead: "What if we instead go the
route of figuring out which rooms we actually need. Like they're unique enough to justify their own
room. Like the kitchen or bedroom." So every room below earns its walls with a function its
neighbours cannot share, and the layouts follow the program rather than a ladder of squares. The
plots stay as decided ([mothership master plan](mothership-master-plan.md), section 1.5): **34 x 55
m for a household, 21 x 34 m for one person.**

Sizes come from [the sizes research](../reference/research/2026-11-13-mothership-sizes/README.md)
and the sources it cites (detail in its
[housing-tiers notes](../reference/research/2026-11-13-mothership-sizes/C-housing-tiers.md)), from
two dated findings ([noise and sleep](../reference/findings/2026-11-06-noise-and-sleep.md),
[stairs](../reference/findings/2026-10-20-stairs-guards-and-headroom.md)) and from the
[survival garden](survival-garden.md). Where no source gives a size, the number is marked
**judgement** and listed in section 6 for the next research pass.

## 1. The test for a room

A function gets walls of its own when at least one of these holds:

- **Services**: it needs water, drains, extraction or power its neighbours do not (cooking, bathing,
  laundry, the ship's life-support hookups).
- **Separation**: it must be kept apart for quiet, dark or privacy (sleeping), for noise, dust and
  fumes (a workshop), for hygiene (animals, food storage), or for a climate a house must not have
  (a greenhouse's heat and humidity, a mushroom room's damp dark).
- **A threshold**: it is where dirt, weather or noise stops (an entry, a mudroom).

Everything else shares a room with something it suits, and section 3 says which and why.

## 2. The rooms that earn their walls

| Room | Why it gets walls | Minimum | Comfortable (as drawn) | Basis |
|---|---|---|---|---|
| Bedroom, double | Sleep needs privacy, quiet and dark: 30 dB LAeq inside a bedroom at night and at most 1 lux in the sleeping room (noise finding) | 11.5 m2 | 16 m2 with a walk-in wardrobe beside it (homestead), 12.25 m2 with a desk (one person) | UK space standard: "a double (or twin bedroom) has a floor area of at least 11.5m2" |
| Bedroom, single | The same | 7.5 m2, 2.15 m wide | 10 m2 (4 x 2.5 m) | "a single bedroom has a floor area of at least 7.5m2 and is at least 2.15m wide" |
| Bathroom or shower room | Water, drains, steam extraction, privacy | about 4 m2 (judgement: shower, WC, basin) | 8 to 10 m2 | judgement |
| Kitchen (with dining) | Plumbing, extraction, heat, food hygiene; its smells and clatter | for one person the living room, kitchen and dining together about 24 m2 after a small hall (computed below) | 27.5 m2 kitchen and dining for five; 30 m2 living, kitchen and dining for one | UK space standard arithmetic, judgement |
| Living room (households only) | Screens, guests and a quiet evening while someone cooks: two activities at once | about 18 m2 for five (computed below) | 22.5 m2 | arithmetic, judgement |
| Entry | Where the street's dirt and noise stop; coats and shoes | about 3 m2 (judgement) | 4 m2 | judgement |
| Utility: mudroom, laundry, life support | The ship's air, water and power hookups need a room a technician can reach; laundry needs water and drains; boots from the garden and workshop need a bench and a sink; all of it is noisy or dirty and wants the back door | about 6 m2 (judgement) | 12 to 15 m2 | judgement |
| Harvest store | Food keeps in a cool, dark, pest-tight place; a homestead stores a season's roots, grain and preserves, more than cupboards hold | 4 m2 for one | 12 m2 for five | judgement |
| Mushroom room | Mushrooms want dark, damp, still air, apart from the greenhouse's lamps; it carries the vitamin D shelf (decided, survival garden) | 4 m2 for one | 12 m2 for five | judgement |
| Greenhouse | Crops need light, warmth, humidity and water a house must not have | **122.2 m2 a person** (the comfortable garden with paths, decided 2026-11-07) | 616 m2 for five, 144 m2 for one | survival-garden.md; soil instead would take 372 m2 a person (Ecology Action) |
| Workshop | Noise, dust, fumes and tools: the home keeps to 35 dB by day (noise finding) | about 20 m2 of benches (judgement) | 5 x 10 m (homestead), 4 x 8 m (one person) | judgement |
| Vehicle bay | A big door, charging and room to work round a vehicle; shares the workshop's dirt and tools, so it is the same room | 4 x 8 m for one vehicle (judgement) | 7 x 10 m for two | judgement |
| Hen house | Hygiene (droppings, ammonia, salmonella) keeps birds out of the house; they need perches, nest boxes and shelter | 0.14 m2 a hen inside: "a minimum of 1.5 sq. ft. (0.14 sq. m) per hen" (Certified Humane) | 0.9 m2 a hen (3 x 3 m for ten) | Certified Humane; 0.28 to 0.37 m2 extension advice |
| Hen range | Room to scratch and forage, under the orchard's trees | **10 m2 a hen** (Certified Humane Pasture Raised: "2.5 acres (1 hectare)/1000 birds") | 123 m2 for ten, 62 m2 for six | Certified Humane |
| Rabbit hutch and run | Hygiene and shelter, apart from the hens | 3 m2 a breeding doe (0.6 inside, 2.5 outside; EU 2020/464) | 12 m2 for a buck and three does, 6 m2 for a pair | EU 2020/464 |
| Hives | Bees pollinate the garden and the orchard; their flight path is kept off the paths | a hive and its clearance | 2 hives in 12 m2 (homestead), 1 in 6 m2 | Oregon State: 4 colonies a hectare of fruit trees |
| Stair (two-storey homes) | The way up | 1.0 m wide, 3.81 m of flight for a 3.0 m floor: 16 risers of 187.5 mm, 15 goings of 254 mm, landings at least 0.914 m deep, 2.032 m headroom | as minimum | stairs finding (riser at most 196 mm, going at least 254 mm) |

**The arithmetic behind the kitchen and living rows.** The UK space standard sets whole-home floor
areas, not room areas. A one-bedroom home for one person is 39 m2 (37 with a shower room); less a
7.5 m2 bedroom, 1.0 m2 of built-in storage and about 4 m2 of shower room leaves about 26 m2 for the
living room, kitchen, dining and hall together. A three-bedroom home for five on two storeys is 93
m2; less 30.5 m2 of bedrooms (two doubles and a single), 2.5 m2 of storage and about 6.5 m2 of
bathroom and WC leaves about 53 m2 for living, kitchen, dining, halls and the stair. The rows
above split those remainders; the drafts are larger, as the comfortable column says.

## 3. What shares a room, and why

- **Dining with the kitchen**: the table is served and cleared from the kitchen, and one set of
  services does both.
- **Living with the kitchen, for one person**: one person is never cooking while someone else wants
  quiet, so the separate living room's reason is gone. Households keep it separate, with a wide
  sliding door so the two rooms open into one for gatherings.
- **Study with the bedroom**: a desk needs the quiet a bedroom already has. (The co-housing common
  house adds a quiet room for those who want one.)
- **Dressing room with the bedroom**: a wardrobe, walk-in for the main bedroom.
- **Mudroom, laundry and the life-support plant in one utility room**: all three need water and
  drains, all are noisy or dirty, and all belong at the back door.
- **Storage as cupboards, not rooms**: the standard's built-in storage (1.0 m2 for one person, 2.5
  to 3.0 m2 for five or six) is the main bedroom's wardrobe and an upstairs linen cupboard.
- **Pantry**: a larder cupboard in the kitchen, and the harvest in the harvest store by the
  greenhouse, where the food comes in.
- **The screens den (today's console room) with the living room.**
- **Guest room** with the spare bedroom (homestead), or the common house's guest rooms (co-housing).
- **Seedling room, potting bench and the aquaponic tank in the greenhouse.**
- **Forge** in the workshop under a hood, or the neighbourhood's workshop hall.
- **Barn**: the hen house and rabbit hutch. Goats are not homestead animals: a goat needs 809 to
  1,214 m2 of pasture and is a herd animal, so the herd lives in the farm band (master plan 1.5,
  item 7).
- **Fields** become the orchard's beds; **power** comes from the ship's reactors, its panel in the
  utility; **exercise** is the living room or the sector's gym.
- **No lift**: the main bedroom and a shower room are on the ground floor, so the whole home works
  step-free for someone who cannot climb.

## 4. The program per tier

P = private to the home, S = shared, with whom in brackets. Areas per person are the research's
gross figures.

| Function | Barracks | Dormitory | Co-housing cluster | Row house | Homestead (up to 5) | One-person homestead |
|---|---|---|---|---|---|---|
| Sleeping | S: a bed space and locker in a bay of about 50 (6.7 m2, 9 recommended) | P: a single room (7.5 m2) | P: bedrooms | P: bedrooms | P: a double and three singles | P: a double |
| Bathing | S: washrooms | S: per floor | P | P | P: a shower room and a bathroom | P: a shower room |
| Cooking and eating | S: the sector's mess hall | S: a kitchen-lounge per floor | P, plus S: the common house's kitchen and dining for shared meals | P | P | P, with living |
| Living | S: a day room | S: lounges | P, plus S: the common house | P | P | P, with the kitchen |
| Entry and utility | S | S: laundry | P entry; S: laundry in the common house | P | P: entry and a utility room | P: one entry and utility |
| Workshop and vehicle | S: the neighbourhood's hall | S: the hall | S: the cluster's workshop | S: the hall | P | P |
| Growing | S: the shared garden, tended by all | S: the ship's farms | S: the cluster's garden, tended by whoever wants to | P: a yard of at least 25 m2; the ship's farms | P: greenhouse, orchard, beds | P: the same, for one |
| Animals | S: the farm band's herd | S | S | S | P: hens, rabbits, bees | P: the same, fewer |
| Guests and play | S | S | S: guest rooms and a playroom in the common house | P | P | P |
| Floor a person (research) | 13 to 20 m2 | 31 m2 | 33.7 m2, site 88 m2 | 19.8 m2, plot 25 m2 | house 33 m2 at five, plot 374 m2 at five | house 66 m2, plot 714 m2 |

### The two plots, totalled

| Use | Homestead, 34 x 55 m | One-person, 21 x 34 m |
|---|---|---|
| House, ground floor | 110 m2 | 66 m2 |
| House, upper floor | 60 m2 (56 of rooms and halls, 4 of stairwell) | none |
| Workshop and vehicle bay | 120 m2 | 64 m2 |
| Greenhouse with its harvest store and mushroom room | 640 m2 (616 growing, needed 611) | 152 m2 (144 growing, needed 122.2) |
| Orchard, hen range, hen house, rabbits, compost, hives | 646 m2 | 336 m2 |
| Yard | 110 m2 | none (the terrace) |
| Paths, terraces, front garden | 244 m2 | 96 m2 |
| **Plot** | **1,870 m2** | **714 m2** |

The homestead's house is 166 m2 of rooms and halls for five people in four bedrooms, against the
space standard's 93 m2 for three bedrooms and five people and 106 m2 for four bedrooms and six. The
one-person house is 66 m2 against the standard's 39 m2.

## 5. The two drafts

Both plots put the home at the street, the workshop beside it with its big door on the street, the
greenhouse behind, and the orchard and animals at the back, so the hens are at least 15 m from the
house (31 m on the homestead) and the greenhouse is visited without passing through the hens. A side path reaches the
orchard without crossing the greenhouse. Two fan lines carry air: one over the orchard (trees need
"a steady breeze plus gusts", master plan 1.5, item 12) and one along the greenhouse.

**Homestead, ground floor (house 11 x 10 m):** living room 5 x 4.5 m (22.5 m2), kitchen and dining
5 x 5.5 m (27.5 m2), entry 2 x 2 m (4 m2), hall and stair 2 x 8 m (16 m2), utility 4 x 3 m (12
m2), shower room 4 x 2 m (8 m2), main bedroom 4 x 4 m (16 m2), wardrobe 4 x 1 m (4 m2). Beside it a
yard of 11 x 10 m and the workshop and vehicle bay of 12 x 10 m; behind, a 3 m terrace, the
greenhouse (616 m2 of growing floor, a 4 x 3 m harvest store and a 4 x 3 m mushroom room), then the
orchard (478 m2), the hen range for ten (123 m2) with a 3 x 3 m hen house, rabbits (12 m2), compost
(12 m2) and two hives (12 m2).

**Homestead, upper floor (over the 6 x 10 m east wing, floor at 3.0 m):** bathroom 4 x 2.5 m (10
m2), bedrooms 2, 3 and 4 each 4 x 2.5 m (10 m2), upper hall 1 x 7 m, landing 2 x 3 m, linen
cupboard 1 x 3 m, and the 1 x 4 m stairwell behind a 1.0 m guard.

**Why the upstairs is three single bedrooms over the quiet wing.** The planning sheet counts 2.5
people a homestead (`people_per_home`, data/ship/space_program.toml), an average, so many homes
hold four or five: the house is drawn for five, a double and three singles, one room for each child
of a couple with three. The main bedroom and a shower room stay downstairs so the home works
step-free. The other bedrooms go up rather than spreading the house, because 56 m2 more footprint is
56 m2 less garden. They sit over the main bedroom and shower room rather than over the living room
and kitchen (the first brief's idea), for three reasons: quiet sits over quiet at night (the
bedroom limit is 30 dB), the upstairs bathroom sits over the utility and shower room so the water
and drains run in one stack, and the living room and kitchen keep a single storey that can take a
high ceiling. It still exercises a real upper floor, as the operator asked on 2026-11-06 ("we
still want to allow multiple stories so that we can get multiple floors working").

**One-person homestead (house 11 x 6 m, one storey):** shower room 3.5 x 2.5 m (8.75 m2), bedroom
and desk 3.5 x 3.5 m (12.25 m2), living, kitchen and dining 5 x 6 m (30 m2), entry and utility 2.5
x 6 m (15 m2), a through-room from the front door to the garden door. Beside it the workshop and
vehicle bay of 8 x 8 m; behind, the greenhouse (144 m2 growing, 2 x 2 m harvest store and mushroom
room), then the orchard (252 m2), six hens on 62 m2 with a 2 x 2 m hen house, a pair of rabbits, a
hive and compost.

**Where Fibonacci is used:** only in the two plots, 34 x 55 m and 21 x 34 m, which were decided and
fit their needs (the research sized them from the food each household grows). No room, band or
building inside follows the ladder: every size above comes from the program.

The drafts were drawn by a small script from a layout file, so their numbers are the layout's own.
The same script checks that each plot is tiled with no gap or overlap, every door sits on a wall
between two rooms, every room is reachable from the street (the upper floor by the stair), and
every bedroom meets the space standard; each check was made to fail on purpose first.

## 6. Sizes no source here gives yet

Kitchen, bathroom, entry, utility, workshop, vehicle bay, harvest store, mushroom room and the hen
house's footprint beyond the per-hen minimum are judgement. Before any design is called "to code"
(master plan 1.3), a dated finding should collect room minimums and fire rules per country (the UK
space standard and Building Regulations, the US International Residential Code, Japan's Building
Standards Act). One rule to check there: whether a bedroom may open off a kitchen-living room (the
one-person house does; its bedroom has a window to the garden).

## 7. Open questions, and what follows approval

1. **The household the homestead is drawn for**: five people, four bedrooms (recommended), against
   the sheet's average of 2.5.
2. **The upstairs**: over the quiet wing (recommended) or over the living room and kitchen.
3. **One person's living room and kitchen as one room** (recommended).
4. **Bees**: a hive or two on every homestead (recommended for the self-sufficient tier) or one
   apiary per neighbourhood.
5. **The vehicle bay**: two vehicles for a household, one for one person (recommended); anything
   larger belongs in the hangar.
6. **The garden**: the decided lit greenhouse for the staple diet, with soil beds in the orchard for
   variety and fodder (recommended, as drawn).
7. **The denser tiers' drafts next**: the row house first (recommended; the operator liked row
   houses), then the co-housing cluster.

After approval: the two designs become home-design files in `data/homes/` (the existing shape:
walls with their openings, floor slabs for the upper floor, zones carrying each room's
`room_type`, lights, the stair), selectable as new kinds in `data/homes/starts.ron` without
replacing the default; today's homestead stays loadable until the wipe decides. Its console room
zone (`console-room`) is referenced across code, scripts and fixtures, so merging it into the
living room is part of that build. The drafts should then be drawn from those files, so the
drawings and the game can never disagree.

## His answers (operator, 2026-11-13)

1. **Five people, four bedrooms.** "Let's do 5 people with four bedrooms. That's akin the household I grew up with 2 parents and 3 kids (one being me)."
2. **The upstairs over the quiet wing.** "Plumbing in one stack makes sense. Let's do it over the quiet wing."
3. **One room for one person's living, kitchen and dining.** "Make them one room."
4. **Bees on every homestead.** "Each homestead gets its own hive."
5. **The vehicle bay: two vehicles for a household, one for one person, bigger craft in the hangar.** "Works for me."
6. **The lit greenhouse for the staples, soil beds in the orchard for variety and fodder.** "Agreed."
7. **The row house next.** "Let's start with row house."

So the two drafts are approved as drawn; phase 2 turns them into home-design data (section 7, "After approval") and drafts the row house.

## 8. Phase 2: the two homesteads as data (2026-11-13)

The approved drafts are now home-design files in the existing shape, each a start beside the
default (data/homes/starts.ron: "Homestead for a household (draft)" and "Homestead for one
(draft)"), with one plot of each on the east side of First Street (h1 and o1,
data/blueprints/ship_structure.ron). They are drafts for developers (`dev: true`): a game in the
Dev play mode lists them on Characters' new-home row and builds the home on its plot; a server
never offers them and a player outside Dev never sees them (a fourth and fifth card would also
overflow the Characters column at the operator's size). Today's homestead stays the default and
loads as before.

- **The files.** data/homes/shipped/household_homestead.ron and one_person_homestead.ron (the
  players' copies beside them in data/homes/), their households' machines in
  data/machines/household_homestead.ron and one_person_homestead.ron. The street is west of each
  plot and the door in its west wall, a quarter turn of the drafts (the plan is not mirrored).
- **Drawn from the data.** `node scripts/draw-homes.js <folder> [kind ...]` writes an SVG and a PNG
  per floor, street at the top, and the room table, all read from the files the game builds, so a
  drawing and the game cannot disagree. A draft in the same shape is drawn with `--file`.
- **Checked as data.** crates/humanity-ship/src/home_program_tests.rs holds the drafts' checks over
  the files: each plot tiled with no gap or overlap; every door on a wall between two rooms; every
  room reached from the street, the upper floor by the stair; every bedroom to the space standard
  measured inside its walls (a double bed's room 11.5 m2, every bedroom 7.5 m2 and 2.15 m wide);
  every room lit and every light inside a room under its ceiling; no wall through a door; the game
  finding every room its zones name; every machine in its room; the stair to the stairs finding.
  Each runs once on a copy broken on purpose, so each is seen failing.
- **The stair** is a new structure type, `stairs_house` (data/blueprints/structure_types.ron):
  16 risers of 187.5 mm on 254 mm goings, 1.0 m wide, its last tread level with the landing.
- **A look in the game.** `HUMANITY_DEV_START=<start id>` (a rig knob, Dev play mode only) makes a game with no home of its own start in that start, so `node scripts/probe-sweep.js --vantages <file>` boots into either homestead on its plot. Station poses are in the ship's frame: h1's origin is (77, 0, 140), o1's (77, 0, 180).
- **The console room** joined the old homestead's great room, and its name is gone from code,
  data, scripts and tests (section 3).

**Changed from the drafts, and why.** Each change is the engine's, not a change of plan:

- The garden's parts (front garden, yard, terrace, side and garden paths, orchard, hen range,
  compost, hives) are divided by 2.0 m pine fences, and the drafts' open passages are sliding
  gates in them. The game finds rooms by flood fill between walls at least 2.0 m tall
  (`ROOM_DIVIDER_MIN_M`): with no wall, the garden ran into one room, which a single zone then named
  (and the greenhouse's zone, holding the middle of the plot, would have named the whole garden).
- The upstairs hall, landing, linen cupboard and stairwell are one zone, "Upper hall, landing and
  linen cupboard", with the linen cupboard as a cupboard (a wardrobe) at its north end and 1.0 m
  steel balustrades on the stairwell's two open sides. The flood fill's 0.5 m grid loses any room
  under about 1.1 m wide between walls on the metre grid, and the draft's hall and cupboard were
  1.0 m.
- The walk-in wardrobe keeps its walls and zone but carries no room type, for the same reason
  (1.0 m deep): it is a cupboard the game does not count as a room.
- A gate drawn the full width of its bay (the compost bays) keeps a 0.2 m jamb at each end.
- Lids at 3.0 m: solid over the house rooms, the stores and the animal houses (a dark bedroom),
  glass over the workshop; the greenhouse and the garden rise to the 6 m glass roof.

**What the shape cannot hold yet, and the rung that adds each.**

| Not yet | Why | The rung that adds it |
|---|---|---|
| The living room's two side windows (household), the bedroom's side window (one person), the vehicle gate on the street (both) | They are in the plot's shell, and a shell opens only where the plot's one door corridor meets it | Authored openings in a home's shell, cut by the same path as a corridor's (mesh and collision) |
| Open garden boundaries (no fence) | Rooms are found only between walls of 2.0 m or more | Zones that part the flood fill where no wall stands; then the fences drop to garden height and the open passages lose their gates |
| One room for living, cooking and eating, with both functions | A zone has one room type; the one person's room is a living room | A zone with several room types, or a rooms.ron entry for a living kitchen |
| The hens, rabbits and their care | The farm animals are placed for today's homestead's barn (`home_content: [Herd]`) | Animals placed by ranch zone, from data/entities/livestock.ron |
| Honeybee hives | The only hive machine is the greenhouse's bumblebee box | A honeybee hive machine and its colony |
| The orchard's trees and soil beds | The zones say where they go; nothing is planted | Orchard planting as world content (data/plants.csv) and raised beds as machines |
| An orchard fan | The fan lines use the clip-on grow fan | A fan sized for an orchard's breeze |
| The kitchen, the bathrooms' fixtures, the life-support hookups, most furniture | The machine files carry only beds, wardrobes, a screen, the fans and the composter | The two households' machine files, room by room |
| An opening quest and a storage seed | First Steps needs a smelter and a workbench these homes do not have | Each start's own opening and seed |
| A roof over the upper floor (its rooms look up through the plot's glass roof, seen in the dev-start look) | A plot has one roof, its body's, glass on these plots; a slab at the body's top is not a storey | A roof per area of the plot (a roof material by zone, or a roof slab at the top) |
| The utility room's own air and water machines | The homes breathe the ship's air (`own_air: false`) | The utility's machines, then `own_air: true` |

## 9. The row house draft (2026-11-13, for review)

The operator chose the row house next ("Let's start with row house."). Drafted in the home-design
shape, so after approval it is copied into data/homes/shipped/ unchanged, and held to every check of
section 8 (`a_draft_passes_every_check`, run on the draft file). Not game data yet.

**The program** (section 4's row house column): private bedrooms, bathing, cooking and living; a
yard of at least 25 m2; the workshop is the neighbourhood's hall and the growing the ship's farms.

**Sized from the sources.** Two bedrooms for four people on two storeys: the space standard's 79 m2
(C11 of the sizes research), two doubles or twins of 11.5 m2. A plot of about 100 m2, 25 m2 a
person (C12, C13). A yard of at least 25 m2, 40 recommended (C13). Frontage: 4.9 m is the narrowest
US zoning the research found (C12); the draft takes 5.5 m, the least that fits a 1.0 m stair beside a
1.0 m hall and a 3.5 m room.

**The plan** (plot 5.5 x 18 m = 99 m2; house 5.5 x 8 m, 44 m2 a floor, 88 m2 gross): a front
garden and path 5.5 x 2 m; downstairs the living room 3.5 x 4.5 m at the front, the hall with the
stair and coats 2 x 4.5 m beside it, and the kitchen, dining and utility (laundry, the ship's
hookups) 5.5 x 3.5 m across the back, a wide sliding door to the living room and a glass door to the
yard; upstairs the front bedroom 3.5 x 4.5 m, the back bedroom 3.5 x 3.5 m (11.54 m2 inside its
walls), the bathroom 2 x 2.5 m over the kitchen so the water runs in one stack, and the landing round
the stairwell; the yard 5.5 x 8 m, 44 m2, for raised beds, a washing line and the bins. The side
walls are the party walls. Drawn as a terrace of six on a street. It passes every check of section 8;
the first version did not: its stairwell ran 0.44 m past the foot of the stair, a hole in the
landing floor the tiling check named ("4.5 m2 with no floor under it, and a stair climbs through
4.064 m2 of it"), so the stair now starts at the front wall.

**Questions, each with a recommendation:**

1. **The household**: two bedrooms for four (recommended, the research's row house) or three
   bedrooms for five (93 m2: a 6.5 m frontage, or a third storey)?
2. **The frontage**: 5.5 m (recommended; a 99 m2 plot) or the 4.9 m minimum, which leaves no room for
   a hall beside the stair?
3. **The yards between neighbours**: a plot's shell is a full-height wall on every side today, so a
   terrace's yards and front gardens would be walled off from each other by 6 m of steel.
   Recommended: a lower shell on a plot's garden edges (a 1.8 m fence between yards) as the rung
   before the row house becomes data.
4. **Where the terraces go**: a residential street of their own, each terrace of 6 to 12 homes 33
   to 66 m long on it (recommended), or the east side of First Street.

## His answers on the row house (operator, 2026-11-13)

- **Frontage 5.5 m:** "Sounds reasonable. Let's go with your rec."
- **A residential street of their own:** "Let's go with a street of their own for now."
- **Bedrooms, open:** "For my real home I've had 1 master bedroom for my parents and 1 bedroom per kid with 3 kids. I'm not really sure what to pick." The coordinator recommended row houses in sizes as data (a two-bedroom for four and a three-bedroom for five, as real terraces come), the homestead already holding the four-bedroom family.
- **The yard fence, open:** "I'm mixed. Is the fence mostly just to keep the area looking more open instead of just a steel box?" Answered: yes, light, openness and neighbours who can talk over it; the 6 m plot wall around a 5.5 m yard makes a dark shaft.
- **Many designs, for many kinds of household (decided):** "Makes sense to include multiple designs. Not everyone is a family of 5. Maybe there's a group of couples living in one house. Could be just a bunch of single people. Like maybe a group of friends pick a house to share." So row houses come as data in several layouts: the two-bedroom for four first, a three-bedroom for five, a house for couples sharing (several double bedrooms, each with its own washroom, one shared kitchen and living room) and a house for friends sharing (several single bedrooms around a shared kitchen and living room).
- **No fences by default (decided):** "What about the option for shorter fences? ... A short fence that shows the boundary but, doesn't really obstruct view. There could even be people that don't want a fence separating them." and "I kinda prefer the open green area and then players that want a wall/fence can add one?" So the yards behind a terrace are one open green, each plot's boundary marked on the ground, and a resident may build a fence or wall of the height they choose (a low boundary fence, a 1.8 m privacy fence, a wall) on their own boundary. The engine rung: a plot shell that can be open on its garden edges. His performance note stands: an open view shows every neighbour's garden, so gardens past the near range draw through the instanced, levelled vegetation path, never one draw per plant.
- **Instruments, for scale:** "That's plenty small. I'd be willing to put 20GB to procedural music instruments." (on the full-length packs, estimated at 3 to 6 GB).

## 10. Row Street, as built (2026-11-13)

His answers above made the row houses data the same day: four layouts, each a start for developers
(`dev: true`, data/homes/starts.ron), on a street of their own with an open green behind the
terraces. Room sizes come from the space standard, read again that day with England's shared-house
rules for the two shared houses ([the finding](../reference/findings/2026-11-13-shared-house-room-sizes.md));
the checks of section 8 hold all four, and they gained the standard's rule for doubles' widths: "1
double (or twin bedroom) is at least 2.75m wide and every other double (or twin) bedroom is at least
2.55m wide".

**The four layouts** (data/homes/shipped/, their machines in data/machines/; inside sizes are
measured inside the walls, as the standard measures; every plot is 18 m deep, the street west):

| Layout | Plot | House | Rooms (gross; bedrooms inside their walls) | Yard |
|---|---|---|---|---|
| Two bedrooms for four (`row_house_two_bedroom`) | 5.5 x 18 m | 5.5 x 8 m, 88 m2 (standard 79) | Ground: living room 3.5 x 4.5, hall and stair 2 x 4.5, kitchen, dining and utility 5.5 x 3.5. Upper: front double 14.8 m2, back double 11.5 m2, bathroom 2 x 2.5, landing | 44 m2 |
| Three bedrooms for five (`row_house_three_bedroom`) | 6.5 x 18 m | 6.5 x 9.5 m, 123.5 m2 (standard 93) | Ground: hall and stair 4.5 x 2, living room 4.5 x 4.5, WC 2 x 2, utility 3 x 2 (laundry, the ship's hookups, the back door), kitchen and dining 5 x 4.5. Upper: single 10.5 m2, front double 12.6 m2, back double 13.1 m2, bathroom 3.5 x 2.5, landing across the middle | 42 m2 |
| Couples sharing (`row_house_couples`) | 7 x 18 m | 7 x 12 m, 150.5 m2 (standard 102 for 3b6p) | Ground: hall and stair, the step-free couple's room 12.8 m2 with its lobby 2.5 x 2 and shower room 2 x 2, utility 2.5 x 2, kitchen and dining 4 x 5, living room 3.5 x 7 under a lid. Upper: front couple's room 17 m2 with a dressing nook 2 x 2 and shower room 2.5 x 2, back couple's room 16.5 m2 and shower room 3.5 x 2, landing | 28 m2 |
| Friends sharing (`row_house_friends`) | 6.5 x 18 m | 6.5 x 12 m, 156 m2 (nearest rows 97 and 110) | Ground: hall and stair, step-free single 19 m2, WC 2 x 2 with a basin, utility 2 x 2, kitchen and dining 4.5 x 4.5, living room 3 x 4.5 with a 2 x 2 bay. Upper: singles of 10.5 and 12.6 m2 at the front, a corridor across the back to the bathroom 2.5 x 2.5, a shower room 2.5 x 2.5 and two singles of 8 m2, each window on the yard | 26 m2 |

Why each choice:

- **The three-bedroom is wider, not taller.** A third storey on 5.5 m would need a second flight beside
  the first (a 2 m stair, leaving 3.5 m for rooms), the standard asks 99 m2 for three storeys against
  93, and a 9 m plot would stand over its 6 m neighbours. 6.5 m of frontage holds a double and a
  single side by side over the living room.
- **The couples' house is 7 m wide.** The step-free couple downstairs needs a shower room the game
  finds (its room finder loses a room under four of its 0.5 m cells clear of walls, so 2 x 2 m at
  least) beside a double at least 2.75 m wide; 6.5 m held one or the other.
- **The friends' house has a bathroom and a separate WC**, as England asks of five people sharing (SI
  2006/373, Schedule 3), and a second shower room upstairs; every single has a window (the back two
  are reached by a corridor so neither is an inside room).
- **Small rooms are 2 x 2 m or more** for the room finder (above); the stair of the 6.5 and 7 m plans
  climbs from the hall's front (x 2.69) to a landing across the house (x 6.5 to 8), the stairwell a
  part of the landing with a 0.69 m ledge of floor over the stair's foot.
- **The yards of 26 and 28 m2** meet the 25 m2 the sizes research takes (C13) and hold two raised
  beds; the deeper houses take the room.

**Row Street** (data/blueprints/ship_structure.ron): east of First Street, a lane at z 336 to the street
`row-street-1` (x 85 to 93, z 300 to 436, 6 m under glass like the plots), four terraces on its east
side (r1 to r6 two-bedroom, r7 to r12 three-bedroom, r13 to r16 couples, r17 to r20 friends), an alley
(Row Alley 1 to 5, purpose "corridor": a way through that the characters' map names no place, joining
the street to the green)
2 m wide at each end of each terrace, and one green, `row-green-1` (x 111.25 to 123.25), behind all the
yards. Each plot's gate is a 1.0 m door in a 0.25 m tube from the street (the shortest run a corridor
may have). The street stays more than 250 m from p1's door, so the relay's in-view sets there did not
change.

**The open green: the yards are seen as one, each household walks only its own, and the green is a
shared zone.** The engine rung section 8 named (`OpenSpan` in crates/humanity-ship/src/home_structure.rs):
a body's shell can be open over stretches of its edge, with what marks the line instead. A row house's
street edge is a 0.9 m front garden wall with the gate through it; each garden's north line is a
mowing strip 0.2 m wide set 3 cm proud of the lawn (the realistic open-plan boundary: a line a
mower runs on, not a kerb that trips or a hedge that is a fence by another name), and its south line
marks nothing, because the next plot's north line marks it, so no boundary is drawn twice; the back
line is a strip on the green. Open to the EYE (the mesh and the sight blockers), not to the WALK: a
neighbour's home is drawn for you and is not yours to walk into, its doors are not drawn shut for you,
so its lawn is seen across the line and never stepped on. Where two ZONES touch and are open over the
same stretch they are joined for the walk with no corridor (`ShipStructure::open_span_cuts`): the
street, the alleys and the green, and your own home (the zone "home" when you are on your plot) with
the green behind it and, at a terrace's end, the alley beside it. The rooms question settles itself:
the room finder floods each body on its own, so every yard stays its household's own room inside its
plot line, and the green is one deliberate shared room of the ship, as the street is. The homesteads
still divide their gardens with 2.0 m fences, because those divide rooms INSIDE one plot, which open
spans do not touch; that rung is still "zones that part the flood fill where no wall stands".

**A fence or a wall of your own.** The construction system already let a wall stand ON its plot line
(the plot rule's slack, half the thickest wall: `build_frames::EDGE_SLACK_M`), but placement keeps
pieces on the ship's metre grid and half of a terrace's lines are not on it. So a wall-kind piece laid
along your own plot line, within half a metre of it, now lands on it (`onto_plot_line`,
src/engine/planet_build.rs), and two fences join the walls in data/blueprints/basic.ron: a low fence
(1 m) and a privacy fence (1.8 m). A neighbour can fence the same line from their side; the two are
two pieces, each its builder's.

**Gardens in the open view.** The yards' grow beds are planted by the showcase garden in Creative and
Dev. Your own yard's plants are drawn the way the homestead's garden is, each grow machine's plants
built off the main thread into one mesh a machine (engine/plant_pass.rs), never one draw a plant. A
neighbour is drawn without machines (crates/humanity-ship/src/neighbours.rs), so the neighbours'
yards draw no plants yet: their gardens through the instanced, levelled vegetation path (one baked
garden a design, moved to each plot, a cheaper level past the near range) is the rung that plants
them (built 2026-11-14: "The follow-up", below).

**The frame cost at the terrace, gardens planted** (2026-11-13, the release build, a probe sweep from
the two-bedroom dev start on r1 with its three beds of potatoes planted, `HUMANITY_FRAME_COSTS=1`, at
2560 x 1387; vantages in the scratchpad's rh-vantages.json). The GPU is the reading that holds: 15.2 ms
in all looking down the yards with the planted beds in view (the scene pass 8.7 ms), against 14.3 ms
from the green, 15.6 ms on the street and 14.5 ms over the whole terrace, so the planted yard costs
nothing measurable above the street or the green; the garden's own CPU spans add to about 0.5 ms. The
CPU and whole-frame times (35 to 80 ms) are NOT readings: other agents' compiles shared the machine
throughout (the sweep marked every capture contaminated, and a run that waited for a quiet machine was
refused after 10 minutes). Today's neighbours' gardens cost nothing because they are not drawn.

**Seen in the game, and what it showed.** The street opens on the front gardens over their low walls,
each gate a short vestibule; your own yard opens on the green and on the yards beside it with nothing
between them but the strips. But a neighbour is drawn without rooms, so it has no room light (the
room GI, src/renderer/room_probes.rs, lights a fragment from its own room's probes, and a
neighbour has none) and its lamps are off: in the open view the neighbours' house backs and yards are
near black beside your own lit yard. Inside a closed shell that never showed. The rung: a neighbour's
rooms given light, at a cost that scales with how many are in view (its design's rooms, culled by
distance), before the open green looks like one green (built 2026-11-14: "The follow-up", below).

**What it cannot hold yet, and the rung that adds each.**

| Not yet | The rung that adds it |
|---|---|
| Stepping onto a neighbour's lawn or the green from any yard but your own | A neighbour's walls in your walk with its doors drawn shut for you (the open plots' walking path, for every plot open toward you) |
| A near neighbour's lamps lighting its rooms directly (pools under each lamp), and its rooms holding probes | Its lamps in the fragment loop once each one's party-wall shadow is assured (the shadow atlas budget), then its rooms resident in the probe streaming |
| The neighbours' towers, fields and racks planted (only their soil beds are) | Each medium's bake per design under a vertex budget (a homestead's fields would bake millions of vertices) |
| A plot that opens straight onto its street, with no gate corridor | A corridor of no run (the door through two touching shells), which every door, the walk, the crowd and the relay's arrivals resolve through |
| The kitchens, bathrooms, basins (one in each friends' bedroom), most furniture | The four machine files, room by room |
| Lawns and paving (the gardens' floor is the deck's) | A floor material by zone |
| A plot that faces the other way, so two terraces share one green back to back | A plot that can turn (or a mirrored design) |
| An opening quest and storage seed of their own | Each start's opening and seed |

### The follow-up: the neighbours lit and planted, the gate strip closed (2026-11-14)

Four things section 10 left open, done the same week.

**The neighbours lit** (src/engine/neighbour_rooms.rs). Every neighbour whose plot is within 72 m of
the eye (a lit one stays lit until 80 m, so a walk at the boundary does not lay the room table out
again every step) hands the room GI its design's rooms, found once per design in its own metres and
moved to its plot, and its switched-on lamps (`Renderer::set_room_gi_neighbours`). They are
AMBIENT-ONLY rooms: each shows the room's ambient colour, one colour a room worked out on the GPU
every frame (`cs_ambient`) from the sky through its glass lid and its lamps, and never holds probes,
so the probe budget stays with the rooms around the player. A neighbour's lamps light only their
rooms' ambient colour and never the fragment loop, so no screen tile gains a light (the tiles hold
64), no party wall leaks one into your house (a lamp 1 m from the wall reaches 7 m) and no shadow
slot is spent. Because the fragment does not light those lamps, the ambient colour carries their
first arrival as well as their bounce (`room_probes::room_ambient_with_unlit`: the lamp's direct
flux over every face but a glass lid, per unit of that area, as E / pi; the room's run ends with
them and their count rides in the room's flags, `ROOM_UNLIT_SHIFT`); counted as bounce only, a
neighbour's room read about half as bright as it is. The technique is the room GI's own lowest
level, the integrating-sphere relation in progressive radiosity's ambient-term form (Cohen, Chen,
Wallace and Greenberg, SIGGRAPH 1988), which is what any room shows while its probes are not
resident: a rung of the real architecture, not a stand-in. Interior mapping (van Dongen 2008), the
usual way games show lit rooms behind many windows, paints a room that is not there; these rooms
are real geometry and need light, not a picture. The budget, stated before it was built: at most
256 neighbour rooms, whole plots nearest first; one 64-thread workgroup of `cs_ambient` a room a
frame (about 1.5 us each, 0.073 ms for the home's 48 rooms on 2026-10-21), a 160-byte table row and
one ambient texel each, so under 0.4 ms and 40 KB; each lit plot is one row of the room table that
a fragment's room pick tests before walking its rooms (`room_probes::table_order`, below, "The
frame cost"). Showcase `{"neighbour_rooms":"0"}` turns the neighbours' light and gardens off, the
same-boot A/B.

**The neighbours planted** (src/engine/neighbour_gardens.rs). Each neighbour design's soil beds (its
machines file's grow machines whose medium has plots on the ground) are planted with the crop the
showcase sows in that machine (data/world/showcase.ron), and the whole yard is baked as ONE job of
the garden's own worker per design and level (`plant_pass`, through the main plant pass, so stage
models and materials are shared), its beds one box mesh more, and drawn at every neighbour plot of
that design near the eye: a draw a mesh a plot, whatever the plant count. Within 30 m the near
level, every clump the bed draws for you; out to 72 m the far level, a quarter of the clumps each
widened to cover the same ground (`GroupJob::cap_share`); beyond, nothing. Cosmetic only: nothing of
a neighbour's garden is simulated, saved or sent, and no garden state that syncs is read or written.

**The gate strip** (the operator's question was judged, not taken). Each gate is a door in a corridor
of the shortest run a corridor may have, 0.25 m, so the street's edge and each plot's front line
stand 0.25 m apart with no floor between them; beside each gate the street's kerb and the front
wall, each 0.2 m thick on its own line, left a 5 cm slot down to the deck along every frontage. The
row houses agent suggested a plot that opens straight onto its street with no gate corridor. That
is a corridor of no run, and every door, the walk, the crowd, the relay's arrivals and the door
points resolve through the corridor's geometry, which reads which way a tube runs from its two
ends: a week's change across the ship crate for a 5 cm slot. Closed instead in the data: an open
span may say how thick what marks its line is (`OpenSpan::thickness`), and each row house's front
garden wall is a brick and a half, 0.33 m (215 + 10 + 102.5 mm), so it meets the kerb. The
no-corridor door stays in the table above as the rung for when a plot needs it.

**The explore quest** (src/relay/handlers/ship_world.rs `quest_places`). A passage (a zone whose
purpose is "corridor", `PASSAGE_PURPOSE`: the five Row Alleys) is a way through and no place, as
the characters' map already had it: the quest no longer lists or counts one, and stepping into an
alley counts no visit and earns no greeting.

**The frame cost** (2026-11-14, the release build, `HUMANITY_FRAME_COSTS=1` at 2560 x 1387, the
two-bedroom dev start on r1, each vantage taken with `neighbour_rooms` 0 and then 1 in the same
boot; noon and night each on its own boot, at the station's global hours 20.15 and 8.15 as
home-clock-noon and home-clock-night have them). The GPU is the reading that holds. The FIRST boot
measured what the room pick cost as built: `gpu.scene` +1.2 to +2.4 ms at the five vantages with
`cs_ambient` (`gpu.room_probes`) unchanged, and `cpu.room_probes` +0.6 to +2.6 ms. Every fragment
outside every room (the green, the street, the yards, the houses' outside walls: most of the open
view) walked every row of the room table for the nearest room within the pick margin, and the
neighbours put 175 to 201 rooms there; the CPU sorted the whole table through `pick_order`, whose
containment step is quadratic, every frame. So each lit plot became one row of the table (its rooms'
union box, after the rooms) that the pick tests before walking its rooms, exactly the old answer
(docs/design/room-gi.md, "Each plot is one row of the table"), and `pick_order` runs over the own
rooms only. Measured again, GPU in all, off then on:

| Vantage | Noon | Night |
|---|---|---|
| The green, looking at terrace A's backs | 13.69 -> 14.21 ms (+0.52) | 13.75 -> 14.24 ms (+0.49) |
| r1's yard, along the yards | 13.93 -> 14.26 ms (+0.33) | 13.96 -> 14.31 ms (+0.35) |
| Row Street, along the fronts | 13.98 -> 14.16 ms (+0.18) | 14.05 -> 14.23 ms (+0.18) |
| The green's middle, looking south (the 72 m edge) | 13.03 -> 13.27 ms (+0.24) | 13.06 -> 13.35 ms (+0.29) |
| r2's gate, close up | 16.00 -> 16.25 ms (+0.25) | 16.10 -> 16.31 ms (+0.21) |

`cs_ambient` adds 0.01 to 0.02 ms for up to 201 rooms (0.23 -> 0.24 ms), so what is left (+0.2 to
+0.5 ms, nearly all `gpu.scene`) is the neighbours' gardens drawn and their rooms' fragments taking
the ambient colour, largest where the most beds are in view. `cpu.room_probes` now adds 0.0 to
0.2 ms. The noon boot's captures were clean; at night 4 of 10 were marked contaminated by other
agents' compiles (only the gpu figures hold there).

**Seen in the game.** At noon the terrace from the green reads as one street: every neighbour's
house back and yard is lit (a house back went from 3 to 82 of 255 in sRGB, your own reads 64), its
windows show lit rooms and its beds are planted the length of the terrace; at night every window
glows and the backs and yards stay dark, as a street does with no lamps outside. No light crosses a
party wall: each window shows only its own room's colour. One gap remains at noon, and it is not
the room light: a neighbour's yard floor reads about 80 of 255 where your own yard and the green
read 199. Same-boot switches at r1's yard pinned it: with room GI off your yard still reads 195
(it is the sun itself) and a neighbour's 9, and with the near sun view off (`{"near_levels":"0"}`)
or the sun's shadows off a neighbour's yard reads 201, as sunlit as yours; the floor slabs change
nothing. So the near sun view (the shadow atlas, which draws the homes near you) puts a neighbour's
yard in shade that your own yard does not get, most likely from what it draws of the neighbour over
the yard (its ceilings: crates/humanity-ship/src/neighbours.rs bakes two ceiling buffers), not yet
traced. It reads as shade along the houses rather than a hole; the fix is the next step, not a rung.

**The yards in the sun** (2026-11-14, BUG-307, docs/design/sun-cascades.md "a neighbour's roof is
glass"). Traced the same day, and it was two covers, not one: every neighbour's GLASS roof was
baked as the opaque concrete ceiling (`HomeStructure::bake_shell_groups`, an up-facing quad over the
whole plot, house and yard, that nobody sees from below), and the hull's top plating, cut open over
every glass zone roof (your own home's among them), was shut over every neighbour's plot. Both are
in the scene list the near sun view draws. Making the roof glass alone left the yard at the same
82.6 codes; with the plating opened too, a neighbour's yard reads 202.0 at noon against your own
199.8 and the near-sun-off reference 202.2 (a release build, the r1 yard, the same boot through the
red twin `{"neighbour_glass":"0"}`: 82.6). From the green, three neighbours' yards read 201.7 to 201.9
beside the green's 199.6 (77.2 before). An hour after dawn they read about 115 beside the green's
111 (36 before, and your own yard 123 against 32 before: the shut plating over the plots east of it
took your morning sun as well); an hour before dusk every yard lies in its own house's shadow in both
arms (36), the real shade the fix keeps. Cost: `gpu.transparent` +0.21 to +0.25 ms (the neighbours'
glass roofs drawn in the transparent ceiling pass, as yours is), `gpu.shadow_near` unchanged, the
scene pass within its noise (-0.42 and +0.24 ms). Held by
`neighbours::sky_tests::a_neighbours_open_yard_sees_the_sky_as_your_own_does` and the yards gate over
tests/visual/row-yards-vantages.json (`node scripts/home-shadow-metrics.mjs --yards`).
