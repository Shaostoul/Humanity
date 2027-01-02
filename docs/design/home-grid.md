# The home grid: one person, one plot, one lift, and the ring round them

Status: **direction from the operator, 2026-12-15 (the home and its lift), 2026-12-19 (the 34 x 55 m
plot) and 2026-12-20 (topside and underside, the gathering zone, the ways round the ship, homes
that differ); the sizes and layouts past what is built are this lane's proposal.** This page is
the home's design on the steel ship (master plan 1.14), the first mothership: the plot and its
house, the core of lift, stair and lines, the two levels and what goes on each, the gathering
places, the ways round the ship, and how the homes come to differ. The homestead and decks lane
owns it (made 2026-12-20).

**Built:**

- **The cell and its house, 2026-12-18; turned onto the 34 x 55 m plot, 2026-12-19** (the ship
  generator's goal 3, [ship-generator.md](ship-generator.md) section 9 rung 2). The plots are cells
  of the generated ring's grid (`crates/humanity-ship/src/ring_plots.rs`), and the homestead
  (`data/homes/homestead.ron`) stands round its pillar: the trunk's shaft and the stair's well in
  the house's command center, the lift's shaft just outside its back wall in the warm greenhouse's
  corner. The ship's water main and power feed come up the trunk as two machines (`trunk_water`,
  `trunk_power`, section 5's figures), and the warm greenhouse's wall carries the garden array's
  irrigation (`irrigation_1`). The 21 x 34 m layout fills the plot's strip round the floor from 34
  to 55 m, the house and its lift at the plot's back (29 to 34 m along), and the 34 x 34 m square
  from the street is the garden, its gate on the street at 31 m round.
- **The home pod and the lift, 2026-12-18** (section 3): a pod under every plot, 18 m down on the
  underside's floor (`data/ship/home_pod.ron`, zone `pod-<plot>`); the household furnishes the one
  under its home (zone `home-pod` in `data/machines/home_cell.ron`). The lift (`home_lift`,
  section 4's 1.0 m/s) stops at the pod's floor and the house's.
- **The hangars, 2026-12-19:** a 55 m hangar under each pair of facing homes, round the ring
  (`gen_rules.ron`'s `stack.hangar_m`), and between two hangars the 19 m strip under a row pair's
  backs where their lifts and pods stand.
- **One roof overhead, 2026-12-19:** the plot stands open under the ring's band roof (BUG-566);
  each greenhouse has a pitched glass roof of its own, its gutters at 4 m (3 m on the cool one) and
  its ridges at most 5.9 m up (section 13.1).
- **Gardens and parks, 2026-12-20 and 21** (section 15's rung 9): every plot nobody gardens is
  drawn planted, on grass and soil. Each homestead is dealt one of five gardens (section 13.1), and
  a park or commons cell across Main Street from the drawn homes stands as a plot of its own kind:
  on the steel ship, four parks.
- **The car at the kerb, 2026-12-20** (section 12.10): a new home's car parks on its street.
- **The refuge, 2026-12-22** ([ship-life-support.md](ship-life-support.md) section 13.4): a steel room
  of 25 m3 beside every pod's roller door, its own box outside the pod's 8 x 8 m, with one door that
  opens inward by hand, a window beside it, and a valve and gauge on each side.
- **What a new home already grows, 2026-12-22.** A new person's greenhouses were 25 empty beds and 16
  empty towers. About a third of them are sown now: `data/homes/starts.ron`'s `growing` names the
  machines, the crops and how far along each plant is, from just sown to ripe. Some lettuce, tomatoes
  and strawberries can be picked on the first day. Every greenhouse keeps empty beds, and the first
  tower stays empty for the opening's Plant step. A home already lived in is never sown.
- **The grow towers, 2026-12-22**, are drawn as what they are and not as bare cylinders: a column of
  stacked sections on its reservoir, under a cap, with a net cup for every plant and clay pebbles in
  the cup (`src/engine/grow_tower.rs`). `data/towers/aeroponic_configs.ron` gives the height, the
  column's width, the cups' number, size and spiral, and the reservoir's litres.

- **The lowest floor to walk, 2027-01-01** ([ship-network.md](ship-network.md), rung 1): the pod's roller
  door opens onto the yard, and the halls, their roads, one lane and a cart on its round lead to the town.

**Not built yet:** the spiral stair, the house floor's own opening over the shaft (the ship's deck
under it is open since 2026-12-22: ship-geometry.md section 9, rung 1), the trunk's lines as pipe
rows, the electrolyser, printers, mill, kiln and shredder, the odd rows and the cells further round
(the generator's rung 3), and everything else in sections 10 to 13.

Checked against the code 2026-12-20: `data/ship/gen_rules.ron` (the grid, the stack, the shared
cells), `crates/humanity-ship/src/ship_gen/sizing.rs` and `parts.rs`, `ring_plots.rs`,
`data/ship/shared_places.ron`, `data/homes/homestead.ron`, `data/ship/home_pod.ron`,
`data/machines/home_cell.ron` and `data/blueprints/structure_types.ron`. Sections 2 and 4 to 6 were
written for the 21 x 34 m cell; what they size (the needs, the core, the lines, the computer) did
not change when the plot grew. Checked against the code 2026-12-21: the gardens and the parks
(`crates/humanity-ship/src/gardens.rs`, `home_variety.rs`, `ring_plots.rs`,
`src/engine/plot_gardens.rs`, `data/homes/gardens/`, `data/homes/shipped/`).

It builds on [minimum-home.md](minimum-home.md) (the one-person homestead and its loops),
[ship-geometry.md](ship-geometry.md) (real structure) and the
[master plan](mothership-master-plan.md) (the steel ship, 1.14), which carries this page's
proposal as [1.20](mothership-master-plan.md#120-proposed-2026-12-20-topside-and-underside-a-town-centre-a-ring-the-trams-and-the-way-to-the-other-ring-open).
The research behind it is five dated scans:

- [2026-12-15-one-person-needs](../reference/research/2026-12-15-one-person-needs/README.md):
  everything one person needs, with its size (and `needs.csv`, one row per item)
- [2026-12-15-home-lift-and-lines](../reference/research/2026-12-15-home-lift-and-lines/README.md):
  the lift, the stair, every line in the trunk, the home's computer
- [2026-12-15-underside-height-and-deck](../reference/research/2026-12-15-underside-height-and-deck/README.md):
  how tall the underside is, and how the floor above it is carried
- [2026-12-20-ways-around-the-ring](../reference/research/2026-12-20-ways-around-the-ring/README.md):
  public stairs, ramps, ladders, lifts, escalators, fire walls and exits, walkways, trams, and
  moving on a spinning floor
- [2026-12-20-town-centre-sizing](../reference/research/2026-12-20-town-centre-sizing/README.md):
  what a town of 17,000 gathers in, room by room

**Derived** marks this page's own arithmetic; every other figure names its source in those scans.

**Decided 2026-12-19: the plot is 34 x 55 m, with a 55 x 55 m hangar under each pair of facing
homes** ([master plan 1.12](mothership-master-plan.md#112-decided-2026-12-19-a-34-x-55-home-with-a-55-x-55-hangar-on-the-underside)).
His words: "Let's do on the deck below and the house size 55x55 hangar on the deck below. That's big
enough to fit fighter jets like the F22. Unless you think a 89x89 hangar would be better for
gameplay." Asked which house goes with it, he chose "34 x 55 house (Recommended)". The plot is 34 m
along the axis and 55 m round the ring; the 21 x 34 m cell below, turned a quarter, fills its 21 m
strip, and the 34 x 34 m square beside it is the garden. A row pair is 74 m along the axis (two
34 m rows back to back and a 6 m street), and under it the hangar is 55 m and the strip under the
backs 19 m. The steel ship has 256 plots round each ring (252 until 2026-12-23) and 36 row pairs: 17,326 plots for homes a
ring. The herds' pasture has 485 of them ([ship-animals.md](ship-animals.md)), the eight town centres 92, and three rows kept free for
a race track, a sea and a stream 744 (2026-12-24), so 16,005 homes a ring and 32,010 on the ship (section 8).

## 0. In short

- **Two levels, two words** (the words, below): **topside** is where people live, on the ring's floor
  under the band roof; **underside** is where the work is, 13 m tall under the 5 m deck.
- **Everything one person needs is small beside the ring** (section 2). The house's furniture with
  its use space is 33 m2; the garden 145 to 181 m2 under glass; three hens 32 m2; the machines and
  stores below 46 m2 with room to work at them. Every machine but the refinery is sized from a real
  product.
- **The house stays one storey, 5 x 8 m (40 m2)** (section 3), at the back of a 34 x 55 m plot whose
  front 34 x 34 m is a garden. It passes England's space standard for one person and holds the
  furniture with 7 m2 to spare.
- **The core is one column** (section 4): a 1,600 kg lift (a car 1.4 x 2.4 m that takes a
  wheelchair, a stretcher or a pallet), a spiral stair as its backup and the trunk of lines, each in
  its own shaft, 4.2 x 3.1 m together. It also holds up the deck.
- **The lines are sized for one plot** (section 5): a 1 1/4 in water pipe that also feeds the
  sprinklers, a 3 in drain, two 1 1/4 in coolant pipes, 100 A at 400 V on a 28 mm cable, 12 fibres on
  a 6 mm cable. The ship's big mains run in the deck.
- **A home computer**: a 9-unit wall cabinet with a small server, storage and battery backup, holding
  the person's own data at home (section 6).
- **The underside is 13 m clear** (section 7), the tallest a store can be with sprinklers at the
  ceiling alone; its floor is 18 m below topside, at 1.008 g on the steel ship.
- **The grid** (section 8): a ring unrolls to a flat sheet, 14,592 m round by 2,670 m along, so plots
  tile it exactly: 17,326 plots for homes a ring and 1,106 shared cells, 504 of the two now the herds' pasture.
- **What goes where** (section 10): homes, gardens, parks and commons topside; pods, yards, hangars,
  freight and trams underneath.
- **Eight towns a ring** (section 11), each with a centre on the middle street: a square, a town hall,
  shops, a food hall and General Services. Two of the eight also hold what a ring needs once: the ring's
  hall, the clinic, the library, the sports hall. A neighbourhood commons lies within 5 minutes of every home.
- **The ways round the ship** (section 12): on foot and by bicycle topside; the home's lift, public
  stairs and lifts, and helix ramps between the levels; trams underneath, fast along the axis and
  slow round it, because the spin makes a rider heavier or lighter going round.
- **Copies now, every home its own later** (section 13): one design copied to every plot today; a
  recipe of seeded choices, the owner's own picks and more designs make every home differ.

## The words: topside and underside

The operator, 2026-12-20: "We have an aboveground and below ground or top deck below deck, i don't
know what the right terms are. Top side is residential, gardens, etc. Bottom side is industrial."
Settled the same day by this lane (one concept, one word):

| Word | What it is | Radius on the steel ship | Gravity |
|---|---|---|---|
| **topside** | the ring's floor and everything standing on it under the band roof: homes, gardens, paths, parks, commons, the town centre | the floor at 2,322 m | 1.000 g |
| **the deck** | the 5 m structure under topside: 1.2 m of soil and drainage, the deck plate, 3.5 m of trusses carrying every main line | 2,322 to 2,327 m | |
| **underside** | the 13 m clear level under the deck: home pods, yards, hangars and their halls, freight lanes, the trams' lines and stations, the ring's air and water plants | its floor at 2,340 m, 18 m below topside | 1.002 g at its ceiling, 1.008 g at its floor (derived: radius over 2,286) |
| **the floor zone** | the 2 m double bottom over the hull, with tanks (5 m if master plan question 43 is a yes) | 2,340 to 2,342 m | |

**Why these two.** They are the operator's own "top side" and "bottom side", each made one word, and
a matched pair. "Underside" was already the word most used for the bottom side (61 documents, 44
code files and the app's "Underside: lifts, pods and stores"), so it renames least. "Topside" is the
plain sailor's word for the open deck above a ship's insides.

**Retired as names of a level** (the names rule): "level 0", "the deck below", "the hangar deck",
"the level below" and "negative levels". "The deck" means only the 5 m structure between the two.
A building's own floors keep their storey names ("Storey 1 (ground)", "Basement 1": the Maps page's
levels, `crates/humanity-ship/src/levels.rs`). The hall a row of hangars opens onto stays "the hangar
hall", a place on the underside.

## 1. What was decided (the operator's words, 2026-12-15)

Answering the open question of the atrium block, and the levels of 2026-12-14:

> "Let's avoid the apartment block for now. Let's focus on the 1 story house for 1 person. Each
> homestead gets its own small elevator/ramp between the top and bottom floors. So each point on the
> drum would be a person and elevator. The bottom layer could be fairly tall to accomodate the
> industrial stuff like shipping battlemechs, spaceships, people, and literal tons of resources
> around. We need a clear list of everything a person needs and its dimensions. What about all of
> the machines, crops, etc? From there we can really start sizing the house and the industrial
> underside. The home elevator is however big, then we have the central computer and server. How
> about the water/air/power/net lines? How big will each pipe/tube/cable be? People claiming a home
> claim an elevator. So, I'm guessing everything will be line a nice neat grid over the whole
> surface of the drum of elevators dotted about."

Taken as decided:

- **The atrium apartment block is set aside**, not deleted (master plan 3.6 keeps it as a later
  variant). Its 4-storey question is moot for now.
- **The one-storey house for one person comes first.**
- **One person, one plot, one lift.** Each home has its own lift between the house and the
  underside; claiming a home claims its lift.
- **The underside is tall and shared**: the ship's industry and freight, walkers, craft and
  people, and tonnes of goods.
- **A grid of homes over the drum** is his guess, and this page finds it is the right shape
  (section 8).

## 2. Everything one person needs, with its size

From the needs scan; one row per item in its `needs.csv`, each with its source. Sizes are the floor
an item takes with the space a person needs to use it (England's accessible-home zones, a 0.9 m
working zone in front of a machine).

| Group | What | Floor | Height | Where |
|---|---|---|---|---|
| **The body, a day** | 2,600 kcal and 75 g of protein; 0.76 kg of oxygen in, 0.92 kg of CO2 out; 126 W of heat; 71 L of household water with a dry toilet (85 L with a flush) | | | |
| **Living** | bed, wardrobe, kitchen with its cold store, table and chair, the command seat, the wet corner (urine-diverting toilet, shower, basin, washer) | **33.0 m2** with use space (26.0 at the bare minimum) | 3 m room (the shower, 2.1 m, is the tallest thing) | the house |
| **Garden** | the start garden's 13 crops, 94 m2 of canopy at NASA's hydroponic yields | 122 to 158 m2 with paths | 3 m for the cool house; 5 m for tomato (3.05 m unpruned) | under glass |
| **Trees** | two dwarf figs, two dwarf citrus, a dwarf banana | 15 to 23 m2 | 5 m (the banana reaches 4 m) | under glass |
| **Hens** | three, the fewest a flock should be (1.1 to 1.4 would lay one person's eggs): a 1 m2 coop and a 30 m2 range | 32 m2 | | the grass |
| **Hens' feed** | 105 to 164 kg of grain a year | 36 to 90 m2 of grain | | the grass, or delivered |
| **Machines** | electrolyser, metal powder printer and a small CNC mill (the one real printer-mill weighs 4.5 t), ceramic printer and kiln, polymer printer, shredder and filament maker, greywater recycler, CO2 scrubber, condensers, composter, mushroom cabinets, electronics bench, workbench, battery, and the refinery (no real product at home scale: a judged 3 x 2 m) | **32.8 m2** with working zones | all under 2.5 m | below |
| **Stores** | a year of dry food on one rack, spare parts, feedstock, a freezer, a 1 m3 rock bin (3 to 13 months of rock), 1,000 L of reserve water, nutrient solution | **12.5 m2** with zones | 2.44 m racks | below |
| **Computer** | the home's server cabinet (section 6) | 0.6 m of wall | | the command center |

**What it adds up to:**

| Level | Needs | The cell gives |
|---|---|---|
| topside, the house | 33 m2 of use | 40 m2 |
| topside, under glass | 145 to 181 m2 | 361 m2 of glass in minimum-home.md 5.1, so room for the tropical and temperate houses as the garden grows |
| topside, open grass | 32 m2 of hens and up to 90 m2 of their grain | 313 m2 |
| below | 46 m2 | the home pod at the core's foot, 8 x 8 m (section 3) |
| power | household 0.35 to 0.43 kW average; makers 8.7 kW at their peak, 11.7 to 18.7 kW with the refinery; the garden's light comes from the sunline on a drum | 69 kVA (section 5) |

The garden and the grass set the cell's size; the machines hardly matter to it. The 21 x 34 m cell
already decided (master plan 1.5) holds every row with its grass to spare; a 21 x 21 m cell would
hold the house, the hydroponic garden and the hens with almost no open grass (open question 2).

## 3. The house and the cell

**The house: one storey, 5 x 8 m, 3 m tall**, minimum-home.md's squares A to E: the trunk, the
command center round it, the spiral stair, the wet corner, and living with kitchen and bed. Its
40 m2 passes England's Nationally Described Space Standard for one person, "39 (37)" m2 with a 2.3 m
ceiling, and the furniture with its use space takes 33 m2 (the needs scan). The bedroom loft of
minimum-home.md's open question 1 is not needed: one storey, as the operator asked.

**The cell, topside** (a proposal, laid out as minimum-home.md 5.1 with the lift added; 34 m around
the drum by 21 m along it, the shape it had before it was turned onto the 34 x 55 m plot):

```
 y=21 +---------------+---------+-----------------+
      |               | TROPICAL|                 |
      |  OPEN GRASS   |  and    |  WARM GLASS     |
      |  13 x 21      |TEMPERATE|  13 x 13, 5 m   |
      |  hens' range, |  glass  |                 |
      |  their grain, |  8 x 21 +--[L]+-----------+   [L] the lift's small tower, against
      |  lawn, a seat |  with   |D WET|A B C|COOL |       the house's back wall by A and C,
      |  in the sun   |  the    |E LIVING   |GLASS|       in the warm glass's corner
      |               |  coop   |  + bed    |8 x 8|
 y=0  +---------------+---------+-----------+-----+
                path round the drum; the front door opens into E
```

- **The lift's tower stands outside the house**, against its back wall by squares A (the trunk) and
  C (the spiral), so the three shafts make one column (section 4). It takes about 8 m2 from the warm
  glass's corner, which has room: the warm crops and trees need about 126 m2 of its 169 (the needs
  scan's correction 8). Its top door opens onto the path between the house and the glass, so
  harvests, pallets and stretchers go to the greenhouses and down without crossing the living room.
- **The hens' grain** goes in the open grass: up to 90 m2 of the 313.

**The home pod, below** (judgement): the cell's machines and stores (46 m2 with working zones) fit
an 8 x 8 m room, 3 m tall, standing on the underside's floor at the foot of the core, with a roller
door onto the freight lane. Rock, feed and parts arrive at that door; the lift lands inside it.
Waste still falls: the drain and the urine line run down the trunk to the pod's greywater recycler,
urine store and composter. The rest of the cell's 714 m2 of underside is the ship's: lanes, storage
and industry. Hanging the pod from the deck instead, to keep the floor clear, is open question 7.

**Built 2026-12-18** (`data/ship/home_pod.ron`, `crates/humanity-ship/src/ring_plots.rs`
`HomePod`): the 8 x 8 x 3 m concrete pod, its corner 4 m along and 20 m round from its plot's, so
its lift stands straight under the lift's tower. Along its fore wall the workshop (workbench,
refinery, which took the smelter's place on 2026-12-22, electronics bench, mushroom cabinet), on its west wall the battery and the CO2 scrubber,
beside the shaft the greywater recycler and the composter, and along its far wall the cistern's
corner and the stores (the Barn, where the household's stock is filed); the roller door, 2.5 x
2.6 m, shut and locked. The ship builds one under every plot whoever lives there; only the one
under the viewer's home is furnished (`HOME_POD_ZONE_ID`, `ShipStructure::zone_rects`). Not yet:
the urine store (no catalog row), the pipes between the pod's machines and the house's.
The pod's ceiling is a 0.25 m slab at its 3 m top, open over the shaft. The Barn's shelves are the
storage filler's `narrow` unit (`data/blueprints/zone_filler.ron`: the ship's pallet racks need a
5 x 7 m zone, and the Barn is a 5.8 x 1.8 m strip), three units 1.45 x 1.05 m against the aft wall,
two crates across and two deep on four decks, so 48 of the household's crates stand on them and
the rest are filed but not drawn. The car runs in the middle of its shaft's depth, 0.27 m from
the wall at each end, narrower than a body, so nobody stands in the shaft off the car (it has no
walls of its own; the frame's posts close its sides); a door in the shaft's wall within 0.45 m of
the car is its landing's (`lifts::LANDING_DOOR_REACH_M`), so both landing doors stay shut while
the car is on the other floor.
Checked against the code 2026-12-18.

## 4. The core: the lift, the stair and the trunk in one column

From the lift scan, which holds every figure's source.

**The lift: a 1,600 kg lift with no machine room**, car 1.4 x 2.4 m inside, door 1.3 m, 1.0 m/s.
It is the one car checked that takes all four things a home must move:

| Load | How it fits |
|---|---|
| a wheelchair, turning inside | larger than every car type of the European accessibility standard (EN 81-70) |
| a stretcher, for medical evacuation | the US building code's 610 x 2,134 mm stretcher, with 790 mm beside it |
| a 1.2 x 1.0 m pallet on a pallet truck | with 835 mm left for the person pushing |
| furniture, crates of harvest, a sick animal on a trolley | a 2.4 m car |

1,600 kg is also the size the US building code gives a fire-service lift. A 1,275 kg car takes the
same loads, but a wheelchair cannot turn in it.

- **The shaft:** 2.26 x 2.785 m inside (about 2.56 x 3.09 m with its walls), from KONE's planning
  guide for this car; a pit of 1.3 to 2.0 m; the shaft's head stands about 3.65 m above the yard.
- **The ride:** 18 m from the yard down to the underside's floor in about 20 seconds.
- **The motor:** about 11 kW, at most 0.04 to 0.07 kWh a trip.
- **What the spin does:** on the steel ship, at 1 m/s the car is pushed sideways at 0.13 m/s2, 1.3%
  of its weight (Coriolis, derived: 2 x 0.0654 rad/s x 1 m/s; 0.40 m/s2 on Drum 1), and the passenger
  is 0.8% heavier at the bottom than at the top (section 7). Full realism shows both; simplified
  mode shows neither.
- **Why not a home lift:** home lifts are held to 0.15 to 0.20 m/s (87 to 160 s for this rise) and
  are too small for a pallet. New York's rule for a lift serving one home stops at 15 m (50 ft) of
  rise, so this is a small lift of the commercial class, serving one home.

**The backup stair: a spiral 1.52 m across**, in its own 1.6 x 1.6 m shaft beside the lift: about
75 steps and six turns over the 18 m (derived from the scan's 88 steps for 21 m). It is the way down
when the lift is stopped, not a daily route, and it is the home's own exit only. The building code
counts a spiral as an exit only inside a dwelling or a small room, so **the underside has exits of
its own**: protected stairs up to topside within 76 m of any point (the US code's limit for a
sprinklered factory or store), which take cells of the grid (section 12.5).

**The trunk: its own shaft, 1.0 x 0.7 m.** The lift code allows only the lift's own wiring in the
lift shaft, so the lines get a shaft of their own, with a full-height access door. Every line of
section 5 fits in it with room to work.

**The three shafts make one column**, about 4.2 x 3.1 m (12.8 m2), each shaft fire-rated (an hour,
as the US code asks of a shaft joining fewer than four storeys). It runs from the house down
through the deck to the underside's floor, and it is the structural column that carries the deck at
this cell (section 7). It is what the operator called "the single strong center post", made real:
the lines, the way down and the deck's support in one place.

**Where it stands.** 12.8 m2 would take a third of a 40 m2 house, and the lift carries pallets and
stretchers to the yard and the greenhouses, not just to the house. So:

- **the lift shaft stands just outside the house's back wall**, a small tower whose top door opens
  onto the path between the house and the glass (section 3): freight never crosses the living room;
- **the trunk and the spiral stand inside**, in squares A and C, where minimum-home.md 5.1 already
  draws them;
- the command center (square B) wraps the trunk, as before.

Every home on the grid has this small tower beside it: the operator's "elevators dotted about".

## 5. The lines: every pipe, duct and cable to one home

From the lift scan's section 3. Outside diameters include insulation or jacket, because the game
draws real sizes. Each line is sized for one cell's real demand from the codes, with its source in
the scan:

| Line | Carries | Sized for | Size | Outside |
|---|---|---|---|---|
| Cold water, one pipe for taps and sprinklers | drinking water and the house's sprinklers | two residential sprinkler heads, 98 L/min (the plumbing code lets a shared pipe be sized for the larger of the two, not their sum) | 1 1/4 in copper | 53 mm |
| Hot water | none: heated in the house | | | |
| Drain stack | toilet, shower, basin, sink, washer | a toilet needs 3 in; 9 fixture units against the stack's 48 | 3 in (DN80) | 89 mm |
| Vent | air to the drain | | 2 in | 60 mm |
| Urine | the diverting toilet's urine, to the bioreactor | "50 mm is sufficient for steep slopes" | 2 in | 60 mm |
| Air supply and return | the house's fresh air from life support | ASHRAE 62.2, 47 m3 an hour | 100 mm ducts, two | about 100 mm each |
| Oxygen, nitrogen | make-up gas | tiny flows; the medical-gas code's smallest pipe | 1/2 in copper, two | 16 mm each |
| Coolant supply and return | every watt the home uses ends as heat | 40 kW at a 10 K rise, 0.96 L/s | 1 1/4 in copper, two | 61 mm each |
| Power | 400 V three-phase | 58 to 66 kVA: the house by the US electrical code's dwelling method, the makers and the lift | 100 A, a 25 mm2 four-core armoured cable | 28 mm |
| Data | the ship's network | 12 single-mode fibres, 2 in use | a riser fibre cable | 6.1 mm |

**No dinky lines, revisited.** The operator asked on 2026-12-11 for "no dinky tiny water line to
the home from the mothership", and minimum-home.md section 12 sized every trunk for the 55 x 89 m
acre: 500 kW, a DN150 fire main, two DN100 coolant lines. On the grid that changes shape, not size:

- **The big lines are the ship's mains, in the deck**: power at medium voltage, the fire main, the
  coolant mains, the air and water mains, along each row of cells. The underside's own sprinklers,
  the biggest water users aboard, hang from them.
- **Each cell's trunk is sized for that cell**, because a cell never grows past itself (section 9).
  A household that joins cells has a trunk per cell: seven cells, about the old acre, have 7 x 69 kVA
  = 485 kVA of service (derived), the acre's 500 kW design load again, without one oversized line.
- **The water a home really uses is small beside its fire demand.** Five people and a cattle unit
  drink about 0.5 m3 a day (minimum-home.md section 12); the 1 1/4 in line carries that in about
  five minutes (derived). Fire, not thirst, sizes it.

If the operator wants every cell's trunk oversized anyway (so any cell could take a lamp-lit barn),
that is open question 5.

## 6. The home's computer and server

The operator's "central computer and server" (the lift scan's section 4, real products throughout):

| Unit | Size | Power |
|---|---|---|
| A small server: 8 cores, two 10 Gb/s ports | 1U | at most 200 W |
| A 10 Gb/s network switch | 1U | 23 W |
| A four-disk storage box | 1U | 38 W |
| A lithium battery backup, 1,000 VA | 2U | about 50 minutes of ride-through (derived, rough) |
| A fibre patch panel | 1U | none |

**Six units in a nine-unit wall cabinet, 0.6 x 0.4 x 0.49 m**, in the command center's back corner,
under its screens (on the wall beside the trunk until 2027-01-01, where it stood in the way in): the fibre arrives through the trunk, the person can reach it, and **their own data stays in
their own home**. It gives off at most about 0.28 kW, two people's worth of heat, which the coolant
carries. It runs the home's machines and holds the person's files, the same way a HumanityOS node
runs on any computer today.

## 7. The underside: 13 m clear, under the whole grid

From the underside scan, which holds every figure's source and the arithmetic. Written 2026-12-15
for Drum 1 (a 250 m floor); **rewritten 2026-12-20 for the steel ship**, whose rings are nine times
as wide, so its gravity and its deck's spans changed and its height did not.

*Since 2026-12-20* the hangars here share their way out: each pair of facing homes' 55 x 55 m
hangar opens onto a hall round the ring, with a few locks in the hull that every craft of the hall
uses (decided: "I think a shared hall makes sense."; [the master plan's 3.22.16](mothership-master-plan.md#32216-hangars-one-ship-or-many-spinning-or-still-2026-12-20)
has the hangar's four kinds, the locks and their numbers).

**Proposed: 13 m clear** (`gen_rules.ron`'s `stack.underside_m`). The reasons, in order:

1. **The fire line.** The sprinkler standard's ceiling-only protection for stored goods (NFPA 13's
   ESFR tables, confirmed by makers' datasheets) stops at a 13.7 m ceiling with goods up to 12.2 m.
   Above that, every rack needs sprinkler pipes of its own. A 13 m underside uses the whole
   ceiling-only envelope: goods stack to about 11.7 m. A taller one buys height for vehicles but not
   for storage.
2. **It is what real warehouses are built to.** New UK warehouses averaged 11.5 m clear in 2025.
3. **It takes nearly everything real.** A C-130-class craft towed (11.84 m tall, 1.16 m to spare),
   an F-22 (5.1 m tall) in every hangar, the largest haul truck with its body down (7.8 m),
   containers three high, racking to 11.7 m, and walkers to about 25 t standing upright.
4. **Cost.** Every metre of underside is a metre more of hull radius and of air; the steel ship's
   figures (master plan 1.14) already count the 13 m.

**The few things taller than 13 m go up, not out.** The tallest walkers, a container crane's boom,
a haul truck tipping, high-bay automated stores: where they work, the deck opens and a topside
building stands over the hole (the operator's allowance of 2026-12-14). A walker hangar is then
13 m below plus 5 m of deck plus 8 m above topside, 26 m in all.

**The stack on the steel ship, outward from the grass** (derived: gravity grows with the radius;
the 5 m deck and the 2 m floor zone are judgement, `gen_rules.ron`'s `stack`):

```
 radius    what                                                gravity
 2,322     topside: grass, homes, greenhouses, paths           1.000 g
 2,322-27  the deck, 5 m: 1.2 m of soil and drainage, the deck
           plate, 3.5 m of trusses with every main line in them;
           the last 1.2 m is open girders, seen from below
 2,291     the underside's ceiling                             1.002 g
 2,291-304 the underside, 13 m clear
 2,304     the underside's floor                               1.008 g
 2,304-06  the floor zone, 2 m: an inner bottom over the hull's
           frames, like a ship's double bottom; tanks
 2,306     the hull                                            1.009 g
```

**Gravity: the same on both levels.** On Drum 1 the underside's floor was 7% heavier than the
grass, and where to put 1 g was open question 3. On the steel ship it is 0.8% heavier, less than
the 1.9% sideways pull of walking round the floor (master plan 1.14), so the question is closed:
1 g on topside, where people live.

**Under one row pair, along the axis** (master plan 1.12; `stack.hangar_m`): a row pair is 74 m,
and under it stand two things:

- **the hangar**, 55 m along, centred under the street, one for each pair of facing homes, 55 m
  round under them: 24.5 m under each home's front and the 6 m street between them;
- **the works strip**, the 19 m left, under the two homes' backs: their cores, their pods back to
  back (8 m each, so the two take 16 m of the 19), and between the pods round the ring a yard 47 m
  round (section 10.2).

**The deck rides on the cores.** The deck carries about 31 kN/m2: the decided 2.6 t/m2 of soil,
buildings and water, plus its own steel. **Every home's core is a column** in the works strip, and
over the hangar the deck spans its 55 m clear, 15.7 times the trusses' 3.5 m, at the long end of the
10 to 15 times at which steel trusses span economically: either the trusses over a hangar deepen
into the hangar's top metre or the span takes heavier chords (the structural solver's question,
[construction-architecture.md](construction-architecture.md)). Every main line (power, water,
coolant, air, data) runs in the deck's trusses, so it meets each home's trunk without crossing the
grass or eating the underside's height.

**Spin does not carry the steel ship's deck by itself.** On Drum 1 a deck spinning with the drum
could carry its load in pure tension with about 4.3 cm of steel plate (derived in the scan). Tension
grows with the radius: at 2,322 m it would take about 36 cm (derived: 31 kN/m2 x 2,322 m at 200
MPa), so the deck stands on its columns and the hull carries it, as master plan 1.14's hull does
(the floor and the roof, 4.27 t/m2).

**Getting things between the levels**: section 12.3.

## 8. The grid over the ring

**A ring unrolls flat.** A cylinder is the one curved surface that lays out on a flat sheet without
stretching. A steel ship ring's floor is a sheet 14,592.1 m round by 2,670 m along (master plan
1.14), so a square grid of plots covers it with every cell the same size and every corner a right
angle. A sphere cannot do that, which is why the planet is an icosahedron of triangles; the ring
needs none. The ring's ends are its edge walls, not part of the grid; the spoke lifts stand on the
hub end's (section 12.7).

**The circle must close.** Going round the ring, the cells and paths must add up to exactly
14,592.1 m. 256 cells of 55 m take 14,080 m; the 512.1 m left is shared among the 64 cross paths,
8.00 m each, wider than the 6 m minimum (`RingGrid`, derived).

**The ring gets 64 cross paths, so it divides by eight** (decided 2026-12-23, built 2026-12-24).
The operator, choosing eight town centres a ring (11.5): "Let's do 8. That way the drum divides evenly easily." 63 divides by 3, 7 and 9;
64 divides by 2, 4, 8, 16 and 32, so whatever stands on one side of a ring can have its twin exactly opposite.

| | Before | Now |
|---|---|---|
| Cross paths, and plots round | 63, 252 | 64, 256 |
| Round the ring | 14,363 m | 14,592 m |
| The floor's radius | 2,286 m | 2,322.4 m, 1.6% more |
| A block, a cross path, a plot | 228 m, 8 m, 34 x 55 m | the same |
| Along the ship | 2,670 m, 36 row pairs | the same |
| Homes a ring | 16,577 | 16,005, with the eight centres and the three rows kept for the race track, the sea and the stream taken out |

A sum on this page or its neighbours that names 252 plots, 14,363 m or 16,577 homes is for the 63 it had before; it changes by about 1.6%.

**The curve is small at a home's size** (derived, the sag of a chord on a 2,322 m radius):

| Across | The floor sags below a straight line by |
|---|---|
| the 8 m house | 3.4 mm |
| a plot's 34 m along | none: along the axis the floor is straight |
| a plot's 55 m round | 163 mm |
| a block, 228 m round | 2.80 m |

So the house is built flat and sits on the curve like any building on gentle ground; the plot's
ground follows the curve; the deck under it is rolled like the hull. Each plot stands level at the
highest point under it (`ring_plots.rs`: 75 cm over the lowest point at column 0's far edge).

**How many homes a ring holds** (derived, `gen_rules.ron`'s grid). Plots stand back to back in
pairs with a 6 m street between each pair, and in blocks of four round the ring with a cross path
between blocks:

| | Round | Along | Cells |
|---|---|---|---|
| A ring | 256 (64 blocks of 4) | 72 rows (36 pairs) | 18,432 |
| Shared, 6% (`shared_fraction`) | | | 1,106 |
| Plots for homes | | | 17,326 |
| The herds' pasture, the last row pair (2026-12-23) | 256 | 2 rows | 504: 485 homes' plots, 19 parks and commons (484 and 20 once the three rows below are kept free, whose shared cells go to the other rows) |
| Eight town centres (2026-12-24, section 11.2) | every 32nd column | 12 rows each | 96: 92 homes' plots, 4 shared cells |
| Three rows kept free (2026-12-24): a race track, a sea, a stream (`kept_rows` in `data/ship/gen_rules.ron`) | 256 | 3 rows | 747: 744 homes' plots, 3 parks and commons |
| **Homes** | | | **16,005 a ring, 32,010 the ship** |

That is 2,434 m2 of floor a home, shared places and the pasture included. The shared cells take turns by the
generator's weights (commons 2, park 4, stair 2, ramp 1, shaft 1), about 218 commons, 436 parks,
218 stairs, 109 ramps and 109 shafts a ring, spread evenly over the grid (`RingGrid::cell_kind`;
section 10.1). Today the Maps page draws them all. In the world, the homes stand in column 0 only
(ship-generator.md section 9, rung 3), and a park or commons cell across Main Street from them, in
the last column round, stands as a plot of its own (section 15's rung 9).

**Which way the paths run.** Plots stand in pairs back to back along the ring, so every plot's 34 m
front faces a **street** that runs round the ring; streets curve up ahead of the walker and meet
themselves after 14.4 km. A pair's street runs along its fore side, numbered from the ring's fore
end like house numbers, Street 1 first (`street_number`); the middle street, centred on the ring's
middle, is Street 19. **Cross paths** between blocks run straight along the ring; the first, at the
floor's lowest point, is **Main Street**, the ring's whole length (`ring_plots.rs`'s spine). The
deck's columns stand at each core (section 7), so they close round the ring with the cells.

**Paths, not streets for lorries.** With freight below (section 7), topside carries people,
bicycles, small carts and an emergency vehicle, never a lorry: the 6 m street is a judgement, wide
enough for two carts to pass and for a small emergency vehicle (section 12.2 checks it against the
standards). The old planning rule that "freight lanes run behind homes and never share passenger
paths" (ship-homes-and-logistics.md section 2.9) is met by putting freight on another level
altogether.

**Shared places take whole cells.** A cell has a kind: a home, a commons, a park, a stair to the
underside, a ramp, a ventilation shaft. So the grid stays one grid and a neighbourhood's centre is a
cell or a block of cells. Which cells hold what is data (`gen_rules.ron`'s `shared_cells`,
`data/ship/shared_places.ron`), the way the master plan's bands are (infinite-of-x). The larger
places (the commons halls and the town centre of section 11) take a whole row pair, up to four cells
round (`ring_plots.rs`).

**The ramp, honestly.** The operator wrote "elevator/ramp". A ramp of his own for each home cannot
fit. The US accessibility standard allows a ramp no steeper than 1 in 12 and no more than 760 mm
(30 in) of rise in one run before a landing (ADA 2010 Standards, sections 405.2 and 405.6, as the
US Access Board's guide gives them). The 18 m from the grass down to the underside's floor
(section 7) is then 216 m of slope and 23 landings (derived), six times the plot's length along the
axis. Ramps are shared instead: a helix like a car park's in a ramp cell (section 12.3). Each home
keeps its own lift.

## 9. Claiming a home claims its lift

- **The unit is the cell**: one plot, one core (lift and trunk), one person. A claim is a signed
  record naming the cell; the lift answers only to the cell's holder and the people they let in.
- **A household joins cells**: two people take two neighbouring cells and may join them into one
  plot; each cell keeps its own core, so a household of four has four lifts and four trunks. Lines
  are sized for one cell (section 5), never for the acre, because no cell ever grows past itself.
  This replaces minimum-home.md section 12's "size every line for the largest home the plot can
  become": on the grid, the largest a cell becomes is itself.
- **Unclaimed cells are lived in**, as the master plan has it (3.6): an NPC household's home, lit at
  night.

## 10. What goes where: zoning

The operator: "Top side is residential, gardens, etc. Bottom side is industrial."

### 10.1 Topside: where people live

Quiet, green and on foot. Topside carries people, bicycles, small carts and one emergency vehicle,
never a lorry or a craft (section 8's "paths, not streets for lorries"); everything heavy moves underneath.

| What | Share of a ring | Each | Where |
|---|---|---|---|
| Homes | 16,005 plots, 87% of cells | 34 x 55 m (1,870 m2): the house, its lift, four glass houses, the coop and grass, the 34 x 34 m garden | every row but the last pair and the three kept free, in pairs back to back |
| The herds' pasture | the last pair of rows, 504 cells | 68 m deep and right round the ring, fenced, the stairs, ramps and shafts in it kept | at the disc's end ([ship-animals.md](ship-animals.md)) |
| Parks | about 442 cells (weight 4 of the 6% shared) | one plot: lawn, trees, a pond, play; designed 2026-12-20 as `data/homes/shipped/park.ron` (a community orchard round an open lawn, two blocks of allotment beds, low walls; the pond and play equipment wait for a water surface and a play machine). Three stand in the world today, across Main Street from the homes | spread evenly, about one per 38 homes |
| Neighbourhood commons | about 221 cells (weight 2) | one plot: the mess hall, laundry, parcel lockers, a first-aid room, a tool shed, the notice board; designed 2026-12-20 as `data/homes/shipped/commons.ron` (a 23 x 12 m hall facing Main Street, its mess hall 156 m2 for 78 seated at the IBC's 1.39 m2 a person, on a green of fruit trees and kitchen beds). None stands in the world yet: no commons cell falls beside the drawn homes on the steel ship | spread evenly, about one per 76 homes, each within 420 m (5 minutes) of every home it serves (section 11.2) |
| Stair cells | about 221 cells (weight 2) | one plot: a protected public stair and two lifts down to the underside (section 12.3) | 160 of them over the tram stops (section 12.6), the rest spread evenly |
| Ramp cells | about 111 cells (weight 1) | one plot: a helix ramp 33 m across to the underside, for carts, small vehicles and animals (section 12.3) | spread evenly |
| Shaft cells | about 111 cells (weight 1) | one plot: the ring's air intakes and returns, a small park over them | spread evenly |
| The eight town centres | 96 cells, 12 each, and the middle street between them | the plan needs 4 plots at six of them and 8 at two: what each holds is in section 11.5 | the ring's middle, on Main Street and every 1,824 m round from there |
| Paths | the rest | streets 6 m round the ring between pairs; cross paths along it between blocks, 11.5 m at the eight town centres and 7.5 m elsewhere (`data/ways/kinds.ron`); Main Street, the cross path at column 0 | section 9 |

The shared cells' counts are the generator's (`gen_rules.ron`'s `shared_fraction` 0.06 and the
`shared_cells` weights 2:4:2:1:1, spread evenly by `RingGrid::cell_kind`), worked for the steel ship
(derived: 18,432 cells, 6% shared).

### 10.2 Underside: where the work is

Everything that is loud, heavy or dangerous, under 5 m of deck and soil (section 12.5 has the
sound).

| What | Where | Size |
|---|---|---|
| Home pods | under each plot's back, the lift landing inside | 8 x 8 x 3 m (data/ship/home_pod.ron) |
| Yards | in the works strip under each pair's backs, between one pair of pods and the next round the floor | 47 m round by 19 m along, the two back-to-back homes' loading yard (9.5 m along under each), opening onto the hangar halls on both sides |
| Hangars and hangar halls | under every street, 55 m along the axis | each pair of facing homes' 55 x 55 m hangar, open to the hall round the ring (master plan 3.22.16) |
| Freight lanes along | under the 48 cross paths that carry no tram | 7.5 m, the ring's length, crossing each hangar band on the level |
| Freight round the ring | in the hangar halls, with the taxiing craft, on signals | two pods back to back take 16 m of the works strip's 19, so no lane runs round the ring in a strip |
| The trams | the round line in a 14 m strip of the middle hangar band; 16 along lines under every fourth cross path, their stops in the works strips | section 12.6 |
| The ring's air and water plants, batteries | under the shaft cells and the town centre (this page's proposal; where exactly is the generator's) | master plan 3.18.8 sizes them for a ring of 496 homes (about 2,000 m2 of water plant, 500 of air plant); a steel ship ring has 34 times the homes, about 69,000 and 17,000 m2 (derived), together less than half the 204,000 m2 under its 109 shaft cells |
| Refuges, for a storm or lost air | under every home, in the yard against its pod's aft wall, one door from the lift's landing | 3.5 x 2.6 m, 2.75 m tall inside, 25 m3, steel (built 2026-12-22, data/ship/home_pod.ron) |
| Feet of the stairs, lifts and ramps | under their cells | section 12 |

### 10.3 Along and round the ring

- **Along the axis**, each ring is the same from its disc end to its hub end, mirrored about its
  middle: 36 row pairs, and the middle street, Street 19, centred on the ring's middle between the
  town centre's two pairs (0 and +1, counted from halfway the generator's way).
- **The hub end** is the ring's door to the rest of the ship: its 37 spoke lifts rise from the top
  of its edge wall to the hub (section 12.7). **The disc end** faces the dry disc 30 m off.
- **Round the floor** a ring has no ends and no favoured side: every block is like every other, so
  the shared cells are spread evenly round it, and only the town centre's block, at Main Street,
  differs.

## 11. The gathering places: eight town centres a ring, and a commons in every neighbourhood

The operator, 2026-12-20: "We also need to come up with a centralized gathering zone like a mall and
town hall." Sized by the [town centre scan](../reference/research/2026-12-20-town-centre-sizing/README.md)
(its source ids, S1 to S30, are kept below so each figure can be traced).

### 11.1 Two tiers, because nobody walks to one centre

(Written for one centre a ring; section 11.2 has the eight decided since.) A ring of 16,005 people over 39.0 km2 is a small town spread thin: 2,434 m2 of floor a person. From
one centre at its middle the farthest home is 7,296 m round and 1,335 m along, 8.6 km by the paths
and 102 minutes on foot, and only about 8% of homes lie within the planning rules' 15-minute walk
(the scan, section 7, derived). So the ring has two tiers:

| Tier | Serves | Where | Holds | How far |
|---|---|---|---|---|
| **The neighbourhood commons** | about 78 homes | a commons cell, about 218 a ring (section 10.1) | the mess hall, a laundry, parcel lockers, a first-aid room, a tool shed and the notice board; a park cell or two beside it | within 420 m by the paths, 5 minutes' walk, of every home |
| **The town centre**, eight a ring since 2026-12-23 (11.5), two of them full size | its town, about 2,100 homes; the two full-size ones the whole ring too | the ring's middle, on Main Street, and every 1,824 m round from there | the square, the town hall, shops, a food hall, a medbay and a tram stop; in the full-size ones also the ring's hall, the clinic, the library, the sports hall and the rest of the mall | a weekly trip by tram from most homes (section 12.8) |

**The commons meet the 5-minute rule, and two mess halls a ring could not.** The rule (ship-homes-
and-logistics.md section 2.9) asks a mess hall within 5 minutes of every home. With only the
generator's two Commons a ring, the farthest home is 59 minutes from one; meeting the rule takes at
least about 109 halls a ring, one for every 157 people (the scan's correction 8, derived). The
generator's commons cells give twice that: about 218 over 38.4 km2 is one in every 176,000 m2, a
square about 420 m a side, so no home is more than about 420 m by the paths from its commons
(derived). The master plan's 167-person neighbourhood node (3.5) comes back as these cells, with no
new kind of place. The Commons and the South Commons stay as two of them, the larger (section 11.6).

### 11.2 Where the town centres stand, and why

**Eight round a ring, evenly spaced (decided 2026-12-23, built 2026-12-24).** The operator: "If it's a real problem we could
put 8 on one ring, 16 for a two ring ship. Spaced evenly.", then "Let's do 8. That way the drum divides evenly easily." So a
centre stands past every eighth cross path, 1,824 m from the next, in the first column past it: Main Street's, then the ones past
Avenues 15, 31, 47, 63, 48, 32 and 16. Every home is then within 912 m of a centre's path round the ring, where one centre left
the far side 7,296 m. Each is a village of about 2,100 homes ("copies now and variety later").

- **How many is data:** `centres` in `data/ship/shared_places.ron` (`round_a_ring: 8`). A ring whose cross paths 8 does not
  divide has the largest number under it that does, and a ring under 2,302 m in radius has none.
- **The ring keeps their cells** (`CellKind::Centre`), 12 a centre and 96 a ring, whether they stand yet or not, so no home is ever given an
  address a centre will want. They took 92 homes' plots, a stair, a ramp, an air shaft and a park.
- **All eight hold the same places for now**, the file's: the two Commons, the town square and hall, the mall, the two greens with
  their stops, their gardens and their machines. A place in a further centre is named by its avenue ("The mall, Avenue 15"), and
  its id ends in it (`mall-avenue-15`, `ring_plots::centre_of`). What points at something of its own centre points there in each:
  a screen shows its own square's camera, on a cable of its own, and a tram calls at its own stops.
- **A place can name the centres that have it** (`centres: [1, 5]` in its row: Main Street's and the one opposite). In the others its
  cells are the ring's again, homes and all, no machine of it stands there and no tram calls. Main Street's has every place.
- **One stands once its column can be lived in** (`columns` in `data/ship/homes.ron`), so with 48 columns
  open there is one: the next stand 32 columns round. Until then its cells are a picture seen from across the ring and bare ground from beside them.
- **Each feeds its own people:** its counters have food stores of their own on the server (`mess-hall-stores-avenue-15`), with
  its own farms filling them.
- **Main Street's is the first:** a guest arrives there, the crew work there, the attackers come in there, and the first quest
  asks for its places alone.

What the page said of the one centre holds for each:

- **At the ring's middle along the axis**, on the middle street, Street 19: the farthest home is then
  1,335 m along from it instead of 2,670 m.
- **On Main Street**, the cross path at the floor's lowest point and the ring's one named way along
  it (`ring_plots.rs`), where the generator already stands the shared places and the first homes.
  Round the ring no place is better than another, so the centre takes the one the ring already
  treats as its front.
- **Two cells round, not four, since 2026-12-23:** the programme is shared with a second full-size centre across the ring (11.5), so each
  centre's two blocks are two cells round. The next two points are the plan as it stood for one centre.
- **Two blocks facing each other across the middle street**, each one row pair deep (68 m along the
  axis) and four cells round (220 m) from Main Street: the town hall's block on pair 0 and the
  mall's block on pair +1. Together with the street between them it is 142 x 220 m, 31,240 m2
  (derived).
- **Built one cell round at a time** (corrected 2026-12-22; this page first called each block one
  place four cells round). A shared place has one flat floor, and the ring's curves up under it. A
  cell's floor stands at the path's height at its far edge, so the four cells round stand 0.75,
  2.80, 6.15 and 10.80 m over the ring's lowest point (the generator's own rule, from the 2,322 m
  radius): 2.05 m from the first to the second. So each cell round is a place of its own at its
  own level, joined to the next by steps and a ramp, and column 0, the cell on Main Street, comes
  first. A pair holds one place today (`ring_plots.rs`); the ship generator's lane takes on several
  to a pair, each at its own column and height, with the stretch of street between them.
- **General Services folds in**: its public respawner and barracks stand in the town hall's block,
  and its medbay grows into the clinic. (*Since 2026-12-23* the barracks is planned as a place of its own, 11.7.)
- **Under it**, in the middle hangar band given to the round tram line (section 12.6), the central
  station, where the round line meets the along line under Main Street; its stair and lifts
  rise into the square. The visitors' hangar and the barracks are on the same level (11.8).

### 11.3 What it holds

The scan's programme for 17,000 adults, every figure from its sources (A to Z):

| Place | Floor | Holds | Source |
|---|---|---|---|
| **The clinic** (family doctors) | about 1,850 m2: 13 consulting rooms of 16 m2, 4 treatment rooms, waiting for about 70 | 8 family doctors at 2,130 patients each | HBN 11-01's method and its 14-room scheme in 1,851 m2 (S14); the BMA (S15) |
| **The food court** | about 1,000 m2: 500 seats at 1.4 m2 and about 10 stalls | about 1,650 diners in a meal period | UFC 4-722-01 (S27); the IBC (S6) |
| **The hall** (the ring's assembly room) | 1,000 m2 of clear floor, about 1,500 m2 with its stage, foyer and stores; 10 m tall | 1,000 seated with comfortable aisles; 2,152 standing, with four exits and 10.9 m of exit width (8.2 m with sprinklers and a voice alarm) | the IBC's floor allowances and exits (S6); Hong Kong's community hall, 1,260 m2 (S18); SP-413's height (S30) |
| **The hearing room** (the ring's court) | 190 m2: a 167 m2 room and a 23 m2 deliberation room | about 45 | the US Courts Design Guide (S20); Hong Kong plans one courtroom for 82,500 people (S18) |
| **The library** | 1,260 m2, 85 seats | | North Carolina's exemplary tier (S13) |
| **The mall** | 12,000 m2 to let on two storeys, about half in two or three large stores (the provisions market among them, so no separate market hall) and about 60 shops averaging 100 m2, 6 m wide and 18 m deep; an 8 m walkway; about 3,600 m2 more of walkways, toilets and service | 2,153 people by the code's formula | the bottom of ICSC's community-centre range, 11,600 to 37,200 m2 (S1); the IBC's mall rules (S6 402.8); Singapore (S7); Toronto (S8) |
| **The multi-faith rooms** | about 250 m2: a 24 m2 quiet room and two rooms of about 100 m2 | about 150 in each larger room | HBN 11-01 (S14) |
| **The sports hall** | 1,532 m2: four courts in a hall 34.5 x 20.0 x 7.5 m, changing, an 80 m2 gym, a 107 m2 studio | | Sport England (S16, S17) |
| **The square** | one plot, 34 x 55 m (1,870 m2), with the middle street's 6 m beside it | 1,870 at 1 a m2; 3,740 at 2 a m2, the planners' ceiling | vfdb (S21) |
| **The town hall** | about 2,000 m2: offices for about 70 people, a 130 m2 council chamber, a 56 m2 meeting room, the public counter | the chamber about 100 | Ashland's and Dover's halls, 0.104 to 0.126 m2 a resident (S9 to S11) |

**About 25,200 m2 of floor and the square**, 1.48 m2 a resident (the scan, derived), on 29,920 m2
of ground. That is a community centre, not a mall in the American sense: the US has one regional
mall for every 267,000 people (derived from S1 and S2). The shop floor, 2.17 m2 a person in the US
and 1.63 in England and Wales, brackets the 2.3 m2 the space program already takes from NASA SP-413
(`space_program.toml`), so that row stands.

**Laid out (this page's proposal):**

- **The town hall's block** (pair 0): the square on Main Street in its aft row, facing the middle
  street, so the square sits where Main Street meets the middle street, over the central station;
  round the square, the town hall with its chamber on the square, the hall beside it (its four
  exits onto the square, Main Street and the street behind), the clinic, the library, the hearing
  room and the multi-faith rooms; the sports hall at the block's far end round the ring, and
  General Services' respawner and barracks behind the town hall. About 10,000 m2 of rooms on one
  storey, with paths and trees between them under the band roof.
- **The mall's block** (pair +1): one covered walkway 8 m wide running round the ring through the
  block's middle, 220 m long and open at both ends (the code limits a dead end to twice the
  walkway's width), shops 6 x 18 m on both sides on two storeys (4.5 m storeys for the shops, 6 m
  for the large stores), the large stores at the walkway's ends, and the food court at its middle,
  opening onto the middle street and across it to the square. A service yard on the block's back. (*Corrected 2026-12-23:* it
  lies over the hangar, not the works strip, so goods come up inside the large shop, over the goods yard: 11.8.)
- **For the whole ring at once**, the square, the hall and the mall's walkway together hold about
  8,500 standing at 2 a m2, half the ring; a ship-wide event is held in each ring's centre and
  joined by screen.

### 11.4 The ship's own gathering

The rings turn opposite ways with the 80 m between them open, so a shared centre could be reached
only through the still hub (section 12.7), so each ring has its own (the scan's point 9). The ring's hall in
the first centre seats its own ring's meetings; the ship's council meets in one of them with the other joined by
screen ([in-world-screens.md](in-world-screens.md)), taking turns. For both rings together the
programme roughly doubles and is still one community centre.

### 11.5 Eight centres a ring, and schools later

- **Schools.** The ship starts with one adult a home. Families and children come with joined plots
  (section 13.4); the scan notes Building Bulletin 103's school areas (S29) for then.
- **Eight centres a ring, 16 on the ship, evenly spaced** (decided 2026-12-23). The operator first asked for two "on opposite sides of the rings
  for balancing", and the same night: "Let's do 8. That way the drum divides evenly easily." One works before the next is built. The sums: [2026-12-23-town-centres](../reference/research/2026-12-23-town-centres/README.md).
  - **Where:** on the middle street at cross paths 0 (Main Street), 8, 16, 24, 32, 40, 48 and 56, 1,824 m apart. Each stands on a tram line
    (12.6) and has another exactly opposite. This needs the ring of 64 cross paths (section 8).
  - **Each is a town of about 2,100 homes, and every town has its own town hall** (corrected 2026-12-24; this page had one town hall a ring). The operator that day: "Each town
    can vote on a different style", and a home is best shown beside "the viewing user's town hall". So all eight start as a copy of what stands on Main Street today:
    four plots, one cell round on both pairs, with a square and the floor map, a town hall with its council chamber and offices, General Services, six shops, a
    provisions market, a food hall and a café, a family doctor, a tram stop, and the cabs' stand below. Its people vote on its name and look. Until people fill
    one, its place is a park. In numbers: [the town's spec sheet](town-spec-sheet.md).
  - **Two of the eight are full size,** at 0 and 32, opposite each other, and take 8 plots each. Behind the copy they share what a ring needs once: each has the other
    half of a mall, half the clinic, a visitors' hangar and a barracks. The first has the ring's hall and the ring's offices. The second has the library, the sports hall, the
    hearing room and the faith rooms.
  - **What it gives:** nobody lives more than 881 m round from a centre. The longest trip is 8 minutes by electric bicycle and 19 by tram (12.12).
  - **What it costs:** 40 plots a ring, 24 more than the 16 set aside for one centre. The commons, parks and mess halls stay as they are, within five minutes of every home.
  - **For balance, opposite pairs cancel out.** One alone hardly matters either: a crowded square moves the ring's balance point 0.9 mm, and a full visitors' hangar 1 mm.
    What could matter is the homes' own craft: if every one left from one half of a ring, its balance tanks would have to move 53,000 t
    of water (master plan 3.22.2).

### 11.6 The two Commons, rebuilt (2026-12-23)

The operator, 2026-12-20: "Might as well make the greenery area actually have plants." The Commons and the
South Commons came over from the seed ship as they were: ten empty rooms with no ceiling in a steel box 8 m
high, an eight-sided room of six materials, six lamps left hanging over the street, and, at the other end of the
ring, three tables on bare deck. Each stood on half its cell or less (34 x 55 m and 24 x 40 m of 68 x 55), and nothing
else can stand on what a shared place leaves of its cell. Both are whole places now, and not alike:

| | The Commons | The South Commons |
|---|---|---|
| Built of | timber under shingles, ochre frames | brick under solar tiles, bone frames |
| Along Main Street | the mess hall, 31 x 8 m, open to its court over 6.8 m | the mess hall, 24 x 8 m, a wide door on its court |
| Rooms | first aid, a mending room, a potting shed and a mushroom room in one row with a glasshouse at its end (8 x 8 m, the nine nutrition towers); the recreation room | lockers, a mending room, first aid and a tool shed in a wing 28 m long |
| Its own thing | a market, 38 x 6 m, a roof on posts between the court and the green | allotments: 45 beds and two rows of raspberries |
| Planted | 52 trees and 12 beds: the court, a small orchard, a playing field with trees round it, an orchard | 53 trees: a court of figs, and an orchard of 48, a kind to each row |

What the crew do stayed where it was: every chore, seat and food store is where it stood, and the mess hall's
open side is there because the crew walk in straight lines from its tables to the court. **No laundry yet**: a washer
is plumbed to a household's water, and the checks of a home's water count the ship's with its own, for the ship's is
not metered apart from it. Three checks hold every shared place from here on
(`crates/humanity-ship/src/shared_places_tests.rs`): it fills the cells it takes, every lamp of it
hangs in it, and no stall names the open ground round it. A garden's plan may now fill every part of its room (`commons-green-part-2`), so one plan plants
a whole place.

### 11.7 The barracks (designed 2026-12-23, not built)

The operator, 2026-12-23: "Let's also design a barracks like location." And: "Like we could have a barracks. Then we could have
the emergency transport list of people that need a new server for a mothership so they can have a home, even a barracks." So it is
where someone lives when every home is taken. Earlier he called barracks "the most extreme version of shared housing. Everyone has
excess to everything in giant studio like rooms. Everyone tends to the garden". The sums, the plans to scale and the sources:
[2026-12-23-how-many-people](../reference/research/2026-12-23-how-many-people/README.md).

**One place for three kinds of people:** those who arrive with no home, those who like living together, and those taken in
when something goes wrong.

- **Where: below the street, beside the visitors' hangar**, one under each of a ring's two full-size town centres (11.8). The operator, the same evening:
  "We could also make that area a visitor hangar area underneath. Including the barracks which could be underground with \"fake windows\" that let people see space from
  within the ship."
  - In the hangar under the street between the mall and pair +2, 13 m high, beside the hall's road.
    The windows in its outside walls are screens that show space (11.10). It takes no plot, no roof column stands in it, and the refuges are on
    its own floor, in the works strip under the mall. Its lifts come up in the mall's service yard. Its garden is 161 m2, under
    lamps (19 kW), and it has no daylight. One home parks its craft in the next hangar, and craft go round the hall the other way.
  - *Also drawn, and not taken:* on the street, row pair +2, column 0, on Main Street, with the mall across its street. It has the sunline's daylight and
    the larger garden, and takes two plots.
- **Two bunk numbers, in `data/ship/barracks.ron`:** 144 for good, and 676 more in an emergency. `standing` there says how
  many barracks stand; it is 0 until one is built, so nobody is offered a bunk that is not there. The ship's crops feed 7,268 people
  beyond its homes today, which is 50 barracks. **One under each centre makes four on the ship: 576 for good, 2,704 more in an emergency.**
- **Four studios of 36**, one big room each: double bunks along both walls, every pair of people with a curtain, lockers, a
  desk and a window, and tables, sofas and a kitchen down the middle. 10 m2 a person. A studio is a household. One is kept for
  newcomers.
- **Two wings of two storeys**, 16 m deep, with the garden between them. Below the studios stand a kitchen and a mess hall that
  seats all 144, a workshop, a lounge, a quiet room and a sick room with three beds. A washing room to every studio: 4 toilets, 5
  showers and 5 basins, one of each fit for a wheelchair, and a lift in each wing.
- **The garden:** 161 m2 of beds under lamps, for about 18 kg of vegetables a day. The rest of the food is
  what 657 homes grow over their own needs.
- **It uses** about 62 kW, 12 t of water a day (nearly all of it returned), and 72 m3 of store for a year's dry food.
- **In the works strip:** four steel refuges for 36 people each, four days' oxygen, and the stores. A stair and two
  lifts join it to the street.
- **An emergency:** 320 people sleep in the building, by its toilets at one for 20, and 500 in the hangar beside it (below) or under it
  (on the street).

**Any hangar as a shelter.** 500 beds in 25 screened bays on lanes 1.5 m wide, 25 toilets, 12 showers, 250 seats for two sittings,
a first aid room with ten beds, and the hall's road kept clear. The craft move out first. 34 such kits a ring let either ring take in
everyone from the other. Each needs about 4 m3 of fresh air a second; the hangars' ventilation has no figure yet.

**No duplicate:** General Services' bunk room (`gs-barracks`, 20 bunks) goes to the clinic when the barracks stands.

**Rungs, each checked before the next:**

1. The building and its garden as a shared place, where he chose, walked through every door, by wheelchair too. `standing` becomes 1.
2. Bunks someone can live in: the claim offers one when no home is free, with a locker, a share of the garden and a place in the
   queue for a home.
3. The refuges and the stores.
4. The shelter hangar standing ready for 500, and a drill that fills it (section 1.25 of the master plan: nothing
   damaged, only simulated).
5. The second full-size centre's barracks, then the second ring's two, and more when people wait for a home.

### 11.8 The level under a town centre: the visitors' hangar and the lock (designed 2026-12-23, not built)

The plans to scale, the sums and the sources: [2026-12-23-town-centres](../reference/research/2026-12-23-town-centres/README.md). 18 m down, from the bow
toward the stern:

| | Where, along the ship from the town hall's fore edge | Round the ring from Main Street |
|---|---|---|
| **The central station**, as built | 34.4 to 43 m | 2 to 23.5 m |
| **The round tram's strip** | 43.5 to 57.5 | all of it |
| **The visitors' hangar:** four berths of 15.5 x 19.8 m | 58 to 73.5 | 8 to 87 |
| **The lane** beside them, 17 m wide | 74 to 91.2 | 8 to 88 |
| **The lock** at the lane's end, 12 m high inside, its floor a hatch onto space | 72.6 to 91.2 | 88 to 110 |
| **The hall's own road**, open as before | 91.2 to 98.5 | all of it |
| **Arrivals**, then the refuges, the stores and the mall's goods yard | 98.5 to 117.5 | 7.5 to 110 |
| **The barracks**, and beside it the hall that shelters 500 | 117.5 to 165.2 | 0 to 110 |
| **The walk**, 7 m wide, that joins them all on one level | 43.5 to 117.5 | 0.5 to 7.5 |

- **Three shafts come up:** the station's two lifts and stair, on the square today; the barracks' two lifts and stair, in the
  mall's service yard between the market's two goods doors (x 136.1 to 139.3, z 29.6 to 42.9); and a goods lift from the goods yard
  into the large shop of the mall's second half (x 113 to 117, z 60 to 67). The square's floor stays whole for the floor map. The
  escalators once planned there are dropped: the lifts carry this traffic.
- **A craft never turns in here.** A flat mover carries it sideways out of its berth and straight along the lane into the lock.
- **The walk is at the station's floor height.** The hangars' floor lies up to 0.8 m lower at Main Street, so ramps lead down to it.
- **A small visiting craft** (up to about 19 x 13.6 m) matches the rim's speed and is caught by an arm under the lock (master plan
  3.22.16). Everything larger docks at the still disc, and its people come down by spoke lift and tram.
- **Four berths a centre, eight a ring, sixteen a ship.** One lock passes about six craft an hour each way.
- **Homes that lose their hangar to it** park in the next one round the hall. The halls under Street 19 and Street 20 become two arcs
  each for large craft, and each arc needs locks of its own.
- **The lock's opening cuts 15.6 m of the hull's hoops**, which about 4,100 t of extra steel has to lead round it. The ring frame's sums
  do not count any lock's opening yet.

**Rungs, each checked before the next:** the walk and the arrivals hall, open to walk through; the hangar with craft standing in it; the
lock as a timed machine; a craft that arrives, flown by the ship; the second full-size centre.

### 11.9 The fountain (2026-12-23; its basin is placed, its water is being made)

The operator, 2026-12-23: "What if we put a water fountain in the shot to showcase the gravity affecting the
water. With simulated water."

**What it shows.** The ring's floor pushes everything round with it. A drop thrown straight up leaves the floor
and keeps that speed, and nearer the axis there is less way round, so it gets ahead of the floor under it. It
comes down to spinward of where it left. At the steel ship's 2,286 m and 1 g, one turn in 95.9 s:

| Jet | Leaves at | In the air | Aside at the top | Aside where it lands |
|---|---|---|---|---|
| 4 m | 8.9 m/s | 1.8 s | 0.32 m | 0.63 m |
| **5 m** | 9.9 m/s | 2.0 s | 0.44 m | **0.88 m** |
| 6 m | 10.9 m/s | 2.2 s | 0.58 m | 1.16 m |
| 8 m | 12.6 m/s | 2.5 s | 0.89 m | 1.78 m |

(Worked out in the still frame, where each drop flies a straight line; no air drag.) On Earth it would land on
the nozzle. **5 m** is the pick: the lean is plain at a glance, and an 8 m jet's basin, about 8 by 10 m, would
close the way between the tram's stop and the town hall's main door.

**Where.** On the town square between the town hall's two doors, the nozzle at (41.1, 32.1) of the town
centre: 2.9 m clear of the floor map, 4.6 m from the hall's wall, 7.8 m past the tram's stop. The basin's
rim is concrete, 0.45 m high and 0.4 m wide, a seat for about 30. It is 4.9 m along the ship by 5.8 m round it: 2.5 m from the
nozzle on three sides (half the jet's height: judgement, since no wind blows here; the drawn splash will say whether it is enough) and
3.4 m to spinward, since the water lands there. It holds about 7.4 m3, 0.36 t on a square metre of deck, less than
a planter's soil.

**The rod.** Six bands of a metre, red and white, stand up straight behind the jet as `camera_fountain` sees it. It
gives the eye the plumb line and the height in one.

**What it takes.** A pump of about 280 W for 3.1 litres a second, on the ship's power and among the first things
shed. The same water goes round; what evaporates comes back with the ring's condensate.

**Who makes what.** The basin, the water standing in it, the nozzle and the rod are rows here (`data/ship/shared_places.ron`,
`data/machines/ship.ron`, "THE FOUNTAIN"). The water is an effect that the nozzle's type starts
(`data/effects_when.ron`), so its cost for a frame and its still picture for Reduce motion are said with it.
A drawn drop is never networked: each computer throws its own.

**Which way is spinward.** Toward higher z on the first ring, and the other way on the second, whose basin is
then turned round (agreed with the ship's lane, 2026-12-24). The sign goes beside the pair in the ship's data, with
the rate worked out from the floor's radius, and everything that falls or turns reads it there. The table above is
for 95.9 s a turn; with 64 cross paths it is 96.7 s, and the leans change by at most 2 cm.

### 11.10 The windows onto space (designed 2026-12-23, not built)

The operator: ""fake windows" that let people see space from within the ship."

- **A real window in the hull** would show the stars go by once every 96 seconds. So a window here is a screen, and its sky stands
  still. Earth is in it, 17.4 degrees across, as from the ship's one-day orbit.
- **Only windows in outside walls are screens.** Those onto the garden are real glass: in a study of 90 people a real view calmed
  them faster than a wall, and a screen of the same view did not. Daylight and the gardens are one lift ride up.
- **One sky for every window.** Each pane shows what lies along your line of sight, so it looks like a hole in the hull from
  anywhere in the room. The game draws the sky alone, once, and Earth as one small picture; its cost is still to be measured.
- **Every pair of bunks has a window**, 1.2 x 1.4 m, over the desk. Half look out on space. The other half look onto the garden through glass
  whose shutter is a screen, so everyone can have space. Earth fills two thirds of its width from the pillow. It is the first thing
  a newcomer sees. Its owner can have the sky turn with the ship, see the square above, or make it dark. Shared windows never
  turn, and "reduce motion" keeps a bed's own still.

### 11.11 The town hall's planted roof (built 2026-12-25)

The operator, 2026-12-23: "I feel like we should just have dense vegetation throughout. With walkways/driveways for
repair crews of course." The town hall's two roofs, 1,744 m2 in one L 3.5 m up, are the first to get it. From the edge on the
square's side one looks down on the [floor map](ship-homes-and-logistics.md#104-the-floor-map). All eight town centres have the same.

**What lies where** (x along the ship, z round the floor, from the hall's corner; the soil and the plants are
`data/homes/gardens/town_roof.ron`, the boards, rails, posts and beams walls of the hall in `data/ship/shared_places.ron`):

| Part | Size | What grows or lies there |
|---|---|---|
| The beds | about 1,360 m2, 36 cm of soil behind low boards | herbs and grasses to the knee with drifts of allium, cornflower, marigold, oxeye daisy, poppy and violet all over (`roof_garden` in `data/ship/lawns.ron`) |
| Bushes | 145, in lines of one or two kinds along the paths, and two rings round the middle | lavender, rosemary, sage, coffee, raspberry, rose |
| Small trees | 18, farther in, over a post, a beam or a wall | lemon, fig, olive |
| The round place | 8.8 m across, where the paths cross in the middle of the west roof | beds on a curve all round it, a round bed of 2.4 m with a lemon tree in it, four benches that look at it |
| The paths | 1.8 m wide, for a gardener's cart: up the west roof, across at both ends and the middle, back along the square's side | the streets' slabs; no plant stands more than ten metres from one |
| The terrace | 26 x 2.5 m on the square's side, z 14 to 40 | slabs, four benches, a rail 1.1 m high |
| The edge | a low wall 0.45 m high, painted as the hall is | the hall's own flowers hang over it, up to 0.8 m down and clear of the windows, in stretches with gaps between |

**What is picked and what is not.** Every tree and bush keeps its leaves in a place without winter, and whoever passes may pick from it.
Tea, jasmine and pomegranate were on the first list and are left out until they have a shape of their own; so are the strips of round pebbles
round lamps and along the edge, and the stepping slabs into the beds.

**The people up there** (2026-12-25). By day there are two to five: two of the crew tending the roses and the raspberries, hands in the
leaves, somebody on a bench in the round place, somebody on one over the square, somebody walking all round. They come out of the medbay, up the
stair and go down it again. The square's walking map does not reach the roof, so their rounds are written out in `data/crowd/town_day.ron`
([crowd-simulation.md](crowd-simulation.md#one-towns-day-2026-12-24), "Rounds written out").

**What carries it.** Wet soil weighs about 13.5 kg/m2 for each centimetre (Iowa's rule of 7 lb/ft2 an inch), so the beds weigh 0.49 t/m2
and all their soil about 660 t (derived). The ship's deck has that to spare: it is sized for 2.6 t/m2 of soil and buildings
everywhere (section 7), and under the hall lies no soil. The roof's own slab has not: it spanned 18 m over the medbay, the barracks and
General Services with nothing between. So a row of steel posts stands down the middle of each wide room, nine posts in all, under a
beam from wall to wall, with cross beams every 2.3 to 3.5 m from it to the walls, and the small rooms have beams only. They are 0.34 m deep and leave 2.9 m
under them. The sizes are rough sums, not an engineer's: two spans of 9 m or one of 10 m, carrying 11 kN/m2 with a crowd on it.

**The way up** is on the green behind General Services, which now has a way in from its street: a public stair of 20 steps, and beside it an open
lift, 1.4 x 2.0 m, for the cart and for whoever takes no stairs. A ramp would need 42 m at 1 in 12. Both come out on the long path, the lift behind a
gate that opens when the car is there. The way is open to everybody, day and night; twelve low lamps stand by the paths.

**Nobody walks off it.** Where people stand at the edge there is a rail of 1.1 m; everywhere else a bed more than a metre deep, its boards and the
low wall lie between a path and the edge, which stop a walker and not somebody who means to jump. A test walks every path and presses against the edges.

**What is drawn when.** The bushes and trees go by how far you are from the roof itself, not from the town centre. From
the square you have the light making of them, as only their tops show over the edge; in the rooms right under them none is drawn; on the way up the stair the
near ones come in (`Site::garden_away` in `src/engine/plot_gardens.rs`). The herbs are drawn as every lawn is, and not at all from under their
floor. What hangs over the edge is part of the hall's walls, about 100,000 triangles, most of them leaves on the part that hangs. The budget, stated before it was built and not measured yet: 0.3 ms a frame
from the square, 1.5 ms standing among it. Nothing of it is sent over the network.

**The measures' sources.** Shrubs want 30 to 50 cm of soil and trees 80 to 130 cm
([Oregon State University Extension, EM 9202](https://extension.oregonstate.edu/sites/default/files/documents/em9202.pdf)); others
let small trees stand in 30 to 90 cm ([University of British Columbia](https://blogs.ubc.ca/livingroofs/types-of-living-roofs/)): these trees are 1.4 to 2.6 m tall, bushes in
size. The weight an inch: [Iowa DNR](https://www.iowadnr.gov/media/7403). Paths of 1.5 m at least, and 1.8 m where two wheelchairs
meet: [Helsinki's SuRaKu cards](https://www.hel.fi/static/hki4all/ohjeet/2022/en/suraku-card-8.pdf). A
barrier of 1.1 m wherever people can walk to a drop of 0.6 m or more, with no gap a 100 mm ball passes:
[Scotland's technical handbook 4.4](https://www.gov.scot/publications/building-standards-technical-handbook-2022-non-domestic/4-safety/4-4-pedestrian-protective-barriers/), read
2026-12-23; the others were read as search extracts.

**The other shared roofs, next.** The tram stairs' glass heads keep their covering of sedum (a roof with a room on it has none:
`HomeStructure::walked_on`), and may get real thyme and stonecrop on 10 cm of soil, 0.14 t/m2, which their slabs carry. The
mall's flat parts (30 x 18 and 24 x 55 m) would take the same beds, with posts under them and a stair of their
own, and wait for its second storey. The commons' halls are 8 to 11 m wide under shingles and solar tiles, which is what
tells the two apart; they stay. Homes keep the roof each was dealt: the flat green one is one of five. The roof's plants also still
wait to be counted in the ring's air and water.

## 12. The ways around the ship

The operator, 2026-12-20: "We need to figure out the ramps, walls, ladders, elevators, train rails
around the ship. All that stuff." Sized by the
[ways scan](../reference/research/2026-12-20-ways-around-the-ring/README.md) (its source ids, S1 to
S38, kept below).

**Since 2026-12-31 the plan is [one network](ship-network.md)** of streets, trams, roads, lifts and freight. It hangs the trams under the
deck instead of on the lowest floor (12.6) and takes over the roads (12.9) and the shorter trips (12.12), a rung at a time. Until a rung
is built, this section says how it is.

### 12.1 The spin decides which way is fast

A ring at 1 g turns its floor at 150.9 m/s (derived: the square root of 9.81 m/s2 x 2,322 m; 149.6 on the
2,286 m floor this section was worked out for, before 2026-12-23). Anything moving round the floor adds to that speed or takes from it, and
its weight goes as the square, (149.6 + v)^2 / 149.6^2 (the scan, 1.2). Moving along the axis
changes nothing: it feels no Coriolis force at all (the scan, 1.3).

| Speed round the floor | Moving with the spin | Against it | Who |
|---|---|---|---|
| 1.4 m/s | +1.9% | -1.9% | a walker |
| 5 m/s | +6.8% | -6.6% | a cyclist |
| 7 m/s | +9.6% | -9.1% | **the round tram's cruise** |
| 10 m/s | +13.8% | -12.9% | the most the round tram ever runs |
| 20 m/s | +28.5% | -24.9% | a city tram's speed: a standing rider at 1.28 g the whole ride |

So **the fast lines run along the axis**, where a tram feels no change, and the one line round the
ring cruises at 7 m/s, within about 10% of its riders' weight, and never passes 10 m/s (the scan,
9.3; no source sets a comfort limit for a weight change held for minutes, so the 10% is judgement).
Speeding up round the ring changes the weight gently: at the tram's 1.2 m/s2 the weight changes by
0.157 m/s2 each second, an eighth of a lift's comfortable jerk (the scan, 9.3). Full realism shows
the change on every rider; simplified mode shows none (the dual-mode rule).

### 12.2 On foot and by bicycle, topside

- **Streets** round the ring between row pairs, 6 m (the generator's `path_min_m`); **cross paths**
  along it between blocks, 64 of them, 11.5 m at a town centre and 7.5 m elsewhere. A 6 m street carries 14,400 people an hour two ways at the
  station planners' comfortable density, and the narrowest cross path more: even a whole ring walking at once
  would not fill them (Network Rail, S26).
- **Who shares a street.** A 6 m street holds one car-width lane and a 1.8 m footway, or two narrow
  cart lanes and no footway (the scan, section 2, from S18 and S19). So topside's carts are narrow,
  about 1.2 m (judgement), and the one emergency vehicle takes the middle; anything car-sized moves on
  the underside. Section 8's "two carts pass and a small emergency vehicle" holds only with carts that
  narrow.
- **What lies across a street** (built 2026-12-24, not seen in the game yet; the bands are
  `data/ways/kinds.ron`, a text file anybody can change). The operator: "the sidewalks would look one
  way and then the roads that vehicles can travel on look another with clear markings like the side
  lines and center line."

  | Street | Its bands, from edge to edge |
  |---|---|
  | The eight with a town centre, Main Street among them, 11.5 m | sidewalk 2 m, planted strip 0.85 m, curb 0.15 m, road 5.5 m (two lanes), curb, planted strip, sidewalk 2 m |
  | The other 56 along the ring, 7.5 m | sidewalk 1.5 m, planted strip 0.35 m, curb 0.15 m, road 3.5 m (two narrow lanes), curb, planted strip, sidewalk 1.5 m |
  | A street round the ring, 6 m | grass 1 m, one shared lane 4 m, grass 1 m |

  - **A sidewalk on both sides**, because the parks' and commons' gates open onto a path from the homes'
    side and the town centres' doors from the other. A sidewalk on one side alone would leave the gates of
    56 of the 64 paths opening onto the road.
  - **Two widths of path.** The ring's 64 paths along it had 8.00 m each, 512 m of its round. The eight with a town
    centre take 11.5 m, where the most people walk (`path_m` of the `centres` in `data/ship/shared_places.ron`), and the
    other 56 share what is left, 7.5 m each. No home is lost by it.
  - **The planted strips** hold flowers, the glowing plants and the lamps (`openings_m` in the same file): they stand open for at
    least 4.5 m at every crossing, before every gate of a park or commons and before the town centres' doors, so that two
    wheelchairs can pass one another there and nobody walks round a bed.
  - **Everything is flush**, with no kerb to trip on or to lift a wheelchair over; the look alone tells a
    sidewalk (warm sand slabs) from a road (middle gray). The curbs are pale stone. The
    lines and arrows on a road are painted on it and are no band (the Orchestrator, 2026-12-24): Visual effects draws them.
  - **A round street's lane is shared**, walkers and carts, so nothing divides it. Where it meets a path
    along the ring the path goes on over it, its sidewalks with it.
  - **The lamps stand in the planted strips**, 18.5 m apart, and in the grass of a round street.
  - **Trees along the eight wide streets** (written 2026-12-25, not seen in the game yet): cherries in blossom on both sides of
    Main Street and maples along the next town's, the towns taking the two in turn. A garden plan is one stretch of 74 m, planted over and
    over (`place: Some("town-street")` in `data/homes/gardens/street_cherries.ron` and `street_maples.ron`; crates/humanity-ship/src/street_trees.rs), eight trees to
    a stretch, each across from another, between the lamps and clear of the strips' openings. They are drawn as a garden's trees: themselves within
    30 m, one mesh a stretch to 72 m and pictures to 600 m, so the budget is the gardens' own, under 0.3 ms a frame (estimate). Their lower
    branches are taken off (`pruned` in `data/plants_visual.ron`: how much of a tree's height is bare trunk, half of a cherry's and 52 % of a maple's). A test holds
    them 2.9 m up over the road, 2.2 m over a sidewalk, half a metre off every lamp and inside the street. The 7.5 m streets have
    none: their strips are 0.35 m wide.
- **Level everywhere.** Gravity on a ring points straight out from the axis, square to the floor, so
  a street round the ring is as level as a path along it; only the flat-built houses and plots sit
  on the curve (section 8). The ADA's 915 mm clear width and its passing spaces every 61 m are far
  exceeded (S1).
- **How far on foot.** Planning walks at 1.2 m/s for mixed groups (the scan's judgement on S26's
  0.6 to 2.0 m/s): a ring's length along the axis is 37 minutes, halfway round 101, a whole lap 3 h
  23 min. Nobody walks round the ring; the trams do that (12.6).
- **Main Street**, the cross path at the floor's lowest point, the ring's whole length, is its one
  named way along: the town centre stands on it (section 11) and an along line runs under it (12.6).
- **Fences and walls topside**: no home keeps a fence (the operator, 2026-12-31, section 17.6). A garden and its grass
  are open to their streets and to the homes beside and behind, the plot's line a mowing strip set in the
  ground, with low flowers along it, and everybody walks through; the house is the household's own. The hens' run
  keeps its 2 m fence and its gate (`data/homes/homestead.ron`), and the pastures theirs; a park's or a
  commons' low wall, never a wall across a path. The
  ring's edge walls close its two ends (the generator's).

### 12.3 Between topside and underside: a way for every kind of load

The levels are 18 m apart, floor to floor (section 7).

| Way | For | Where | Size and speed |
|---|---|---|---|
| **The home's lift** | the household, its pallets, a stretcher | every home's core | 1,600 kg, car 1.4 x 2.4 m, 1.0 m/s, 18 m in about 20 s (section 4) |
| **The home's spiral stair** | the household when the lift is stopped | every home's core | 1.52 m across, about 75 steps; an exit only from inside the home (section 4) |
| **Public stair and lifts** | everyone: tram riders, workers, visitors | a stair cell over every tram stop (12.6) | a protected stair of 1,422 mm flights, 102 risers in six flights of 17, a switchback 2.94 x 6.90 m, in a 2-hour pressurized enclosure; two 1,600 kg lifts at 1.6 m/s, 18 m in 14.6 s, so one stopped never strands anyone (the scan, 4 and 6.3, from S3 and S13) |
| **Escalators** (dropped at the square 2026-12-23, 11.8) | crowds | where a crowd ever needs one | one escalator does the 18 m at 30 degrees, 31.2 m long in plan, and carries 6,000 people an hour on 1,000 mm steps at 0.5 m/s; no trolleys (EN 115-1 and KONE, S16 and S17) |
| **Helix ramps** | carts, bicycles, small vehicles, animals | every ramp cell (about 109 a ring) | 10% at most (car parks allow 12%), one-way lanes 4.57 m on the curve, an inside radius of 12 m, a helix 33 m across that fits the cell's 34 m, headroom 2.5 m (S18; the scan, 8.1) |
| **Goods and vehicle lifts** | pallet trucks, carts, small vehicles | the town centre's service yards, the hub ends | 1,000 to 5,000 kg at up to 1.6 m/s; a vehicle car 2.5 x 5.5 m with a 2.2 m door (KONE TranSys, S12). Pallet trucks (8%), forklifts and tow tractors (5%) cannot climb a helix laden: goods go by lift (the scan, 8.2) |

**A ramp of one's own cannot fit, and neither can a public one for people.** UK guidance asks for a
lift wherever a rise passes 2 m, and the 18 m at the ADA's 1 in 12 with its landings is 251 m of
ramp (S1, S2): the public lift is the step-free way, and the helix is for wheels that are not a
wheelchair.

### 12.4 Ladders

Ladders are for work, never a public way: inside the deck's 3.5 m of trusses (the lines' access
hatches), up the band roof's columns to the gutters' maintenance rail, and into the home pod's and
the lift pit's access. Rungs 254 to 356 mm apart and 406 mm clear between the rails (OSHA, S5);
above 7.3 m a ladder safety system or a personal fall arrest system, since a cage stops counting on
18 November 2036 (S6). A way steeper than 75 degrees is a ladder, 45 to 75 a stepladder, 20 to 45 a
stair, under 20 a ramp (ISO 14122-1, S7).

### 12.5 The underside's exits, its fire walls and its sound

**It is an underground building.** Its floor is 18 m (59.06 ft) below topside, past the building
code's 30 ft, so it is built Type I, sprinklered throughout (the ceiling-only sprinklers of section
7), with smoke control, standby power, at least two exits from every part, and smokeproof or
pressurized stairs (IBC 405, S3). Its 13 m ceiling and its one storey allow 122 m of travel to an
exit (IBC 2021 1017.2.2, S4), not the usual 76 m.

**Fire walls run round the ring, along the edges of every hangar band** (this page's proposal). The
scan proposed walls along the axis every 200 m round (its 11.4), but each would cross 37 hangar
halls, and a fire wall's openings may total only a quarter of its length (IBC 706.8, S3): the craft's
taxiways, at about 45 m a hall, would be 1,665 m of a 2,670 m wall (derived). Walls round the ring
cross only the ways that run along the axis, so:

- every hangar band (55 m along) and every works strip (19 m along) is its own compartment, the
  whole way round, behind 3-hour fire walls from the underside's floor to the deck;
- a horizontal-exit door every 40 m along each wall, so no point of a hangar band is more than
  27.5 m from a wall and 20 m along it from a door (derived), well inside 122 m; a horizontal exit
  counts as an exit, never the only one (IBC 1025, S3);
- the openings in each 14,592 m wall: 365 doors, 16 tram crossings and 48 freight lanes, about 920 m
  in all against the 3,648 m allowed (derived), each crossing closed by a fire shutter;
- **inside a hangar band**, smoke and fire curtains across it every block (228 m), dropping round
  the taxiway when the alarm sounds: the aircraft-hangar standard (NFPA 409) governs a hall of
  craft and was not read (a later scan).

**Stairs and firefighters.** Every compartment has protected stairs: the stair cells' (12.3) in the
works strips, where the tram stops are. The UK's guidance asks for firefighting lifts in a basement
more than 10 m down, and every part of it within 60 m of a fire main by the way hose is laid
(Approved Document B 17.3 and 17.8, S11): about 5,300 shafts a ring if each stood alone on the
scan's 85 m grid (derived). **The homes' cores can be most of them**: each home's lift car already
exceeds EN 81-72's evacuation size (1,100 x 2,100 mm and 1,000 kg, S9), so built to that standard,
with a fire main in its trunk and a lobby door into the works strip, every point of the underside is
within about 55 m of one by the way hose is laid (derived; judgement that it may serve, open
question 11).

**Sound.** No code sets a figure for industry beside homes (a negative finding, the scan's 12). The
deck between the works and the bedrooms is held to the codes' minimum for a floor between a home and
a public or service area, STC and IIC 50 (IBC 1207, S3), or 45 dB DnT,w + Ctr and 62 dB L'nT,w (the
UK's Approved Document E, S38), as a floor of record; a 5 m deck with 1.2 m of soil should beat it
by a wide margin, and the heavy machines and their vibration get their own study before they are
built. The bedrooms keep the planning rules' 30 dB inside at night (ship-homes-and-logistics.md 2.9).

### 12.6 The trams

**Why under the floor.** Topside stays the quiet, step-free side the operator asked for, and the
trams join the freight and craft that already move underneath. The other way was tried on paper:
trams in widened topside avenues every three blocks. The circle does not close (21 avenues of 16 m
and 42 paths of 6 m are 588 m against the 503 m the 252 plots leave round the ring, derived), and a
double track needs 5.9 m before the cars' sway (the scan, 9.6, from S30), more than a street with
walkers on it.

**Two kinds of line.** Along the axis the lines can be fast and short; round the ring one line
crosses the whole 14.4 km at 7 m/s:

| | The along lines | The round line |
|---|---|---|
| How many | 16 a ring (21, 684 m apart, until 2026-12-23) | 1 a ring |
| Route | along the axis the ring's whole 2,670 m, under every fourth cross path (912 m apart round the ring), Main Street's first; every second line runs under a town centre | round the ring, 14,592 m a loop, in a 14 m strip of the middle hangar band (under Street 19) given over to it |
| Stops | in the works strips, at pairs 0 and +1 and every fourth pair outward: 10 a line, 160 a ring, a stair cell over each | at each along line, 16, 912 m apart, one under each of the eight town centres |
| The car | a short low-floor car of two modules, about 18 m, so a stop fits the works strip's 19 m (judgement: the Avenio is four modules of about 9 m, each on its own bogie, S28), about 116 riders at 4 a m2 (derived); driverless, every 3 minutes | a four-module low-floor tram like the Avenio: 35 m, 2.55 m wide, 232 riders with 64 seats, a 350 mm floor (S28), every 5 minutes, express cars stopping at every second station, the eight town centres |
| Speed | 12 m/s between stops, the car's 1.2 m/s2 to start and stop (S28): the ring's length in about 9 minutes with stops (derived) | cruise 7 m/s, never above 10: halfway round, 7.3 km, in 22 minutes stopping everywhere, 20 by express (derived) |

- **Gauge** 1,435 mm, the standard (S27). The track round the ring is a vertical curve of 2,340 m
  radius, far gentler than mainline rail's 900 m minimum hollow (S27); the junctions between the
  round line and an along line need curves of 25 m or more (S28). Power by battery or from the
  ground, with no wire under the deck (the scan, 9.6, judgement), in a 4.5 m clear tram way.
- **The central station's way up: built 2026-12-22.** `town-station`, the hall of the stop the
  town centre names (`tram_stop` in `data/ship/shared_places.ron`; every stop is built from
  `data/ship/tram_stop.ron` since 2026-12-23), is 8.6 by 21.5 m under the
  square, in the strip between two hangar halls, with section 12.3's two public lifts and its public
  stair up to a glass head on the square. It serves Main Street's stop at pair 0, so the grid's own
  stair cell there, across Main Street, needs no design. It starts 2 m from Main Street's edge and
  ends at x 43.0, clear of the platform (z -1 to 2 of the square) and of the fire wall inside the
  strip's edge (x 43.2). Its floor is 18 m down as the pods' is, about 1 m over the lower deck's own;
  the platform is level with it and the track raised to the platform, so nobody meets a step. Where a lift or a stair of the lower zone comes up, the floor over it is
  open by the piece itself (`lifts::floor_openings`), drawn and walked from the same footprint, so no
  file says it twice; the home's floor over its own lift opened the same way.
- **The line hangs under the deck since 2026-12-31** ([ship-network.md](ship-network.md), rung 1, step 1e): its floor and its platforms are 9 m down, half way down
  the stop's stair, and the stair goes on to the stop's foot on the lowest floor, which has a door to the yards and halls. There is no closed tunnel
  any more: under the line the halls' road is open. Where the lines below speak of a tunnel on the lowest floor, this is what stands now.
- **The first tram: built 2026-12-23** (rung 7a; how it runs is the `tram` row of `data/ways/kinds.ron` since 2026-12-31). One car
  goes there and back under Main Street between three stops: the glass front (pair -16), the town
  centre (pair 0) and the hub end (pair +17), 1,184 and 1,258 m apart. Each end has its stop under a
  new green, the Fore Green and the Hub Green, a cell of lawns and 42 fruit trees with the glass head
  in its middle. It is a car of one body, 18 by 2.65 m, with two doors on the platform's side.
  - **By a timetable, not by calls.** Every game works out the same car at the same place from the
    shared clock (`crates/humanity-ship/src/tram.rs`), so it costs no messages and nobody drives it.
    The clock is real time, the relay's in a shared world, and never the game's, which a night's sleep
    runs thousands of times faster.
  - **20 m/s between stops** this far apart (12 is for the ten stops of the full line), easing in and
    out with a push of 1.2 m/s2 at its most; 25 s at a stop, its doors 2 s to open and to shut. A round
    is about seven minutes.
  - **Glass along the platform's edge**, as on every driverless line (platform screen doors), its doors
    opening only onto a standing car, so nobody can be on the track and the tunnel needs no floor to
    walk. A body found there all the same (a connection lost aboard a car that has since gone on) is
    stood on the nearest platform, and the relay checks that by its own copy of the track.
  - **Nothing you do aboard throws you off.** A rider is carried with a page open and in the orbit camera
    too, and the others see them ride on. The relay reads the same timetable: a move along the track to
    where a car has been in the last 30 s is a ride (`Track::rode`), so a connection that stood still for
    seconds costs nobody their seat, and nobody leaps along the line. A late word on the time moves no car.
  - **Directions and Guide me go on aboard:** "Stay on this tram to The hub end platform, about 2 min",
    then the way from there; out here when it is this stop.
  - **Cost.** Nothing is drawn or lit but near the track's own depth. There, the tunnel is 14 blocks
    end to end, its ribs, sleepers and lamps drawn 240 m each way, and about 14 lamps give light.
  - **In a closed room only what reaches into it is drawn** (`src/engine/closed_rooms.rs`): the stations,
    their platforms and the tunnel are shut in by concrete, yet the ring over them was drawn behind
    their ceilings, 12.2 of the 19.7 ms of a frame in the first station's hall. Since 2027-01-01 the lamps over the deck
    and what stands there count for no light and no shadow down here either. The pin `closed_rooms` "0" draws it all, to hold a
    picture against. The clouds over the planet, 4.8 ms of the rest, are still worked out there.
  - Still to do: the second track with its far platforms (a bridge at the stair's landing 6 m up), all
    ten stops with a car every three minutes, a stair cell's design for the stops between; other
    riders are seen a few metres back in a moving car, by the time their place takes to arrive;
    the generator's fire walls need a gap where the line passes.
- **Platforms** at the car's floor, a step of 35 mm and a gap of 75 mm at most, 3.0 m wide, 1.5 m
  clear of any structure, 2.3 m headroom (Ireland's tramway guidelines, S30).
- **Every home is within about 540 m of a stop by the paths** (`trips.js`, home by home), about 7 minutes' walk, then the stair cell's lift
  down. One home in 17 is past the 500 m bus planners allow for a core corridor (CIHT, the town centre scan's S24). A line under every second
  path instead, 32 a ring, would bring all within 310 m and save a minute on the longest trip, so 16 it is: bicycles and cabs do more (12.12).
- **Crossings.** An along line crosses each hangar band on the level in the 8 m under its cross
  path, between two halls' berths, with gates and signals as a service road crosses a taxiway; it
  meets the round line in the middle band at a junction. Craft and freight cross the lines and
  never run on them (the planning rule: freight never shares a passenger corridor).
- **The middle hangar band** gives the round line 14 m of its 55 m (a double track and two side
  platforms), so its berths are 41 m along instead of 55: two F-22s nose to tail still fit (18.9 m
  each, master plan 1.12).
- **Freight** moves by truck, tow tractor and automated cart round the ring in the hangar halls and
  along the axis in the lanes under the other 48 cross paths. A haul truck as wide as a Liebherr T
  284 (9.68 m) needs 19.4 m for one lane by MSHA's rule (S24 and S25): the biggest trucks run one
  way at a time, on the lanes' signals.
- **Capacity is not the limit.** An along line at 3 minutes carries about 2,300 an hour each way,
  the round line at 5 minutes 2,784 (derived); a whole ring travelling in one hour is about 17,000
  trips spread over 22 lines.

### 12.7 To the other ring, and off the ship

*Since 2027-01-01 nothing stands on the ship's axis (mothership-master-plan.md 1.32): the lifts up the edge wall, the spoke lifts and the hub of this section are gone. The way to the other ring is the rim car in the still ring, five minutes (1.29).*

The rings are 80 m apart, a 60 m hub between two 10 m bearing gaps open to space, turning opposite
ways (master plan 3.22.4). The only way between them is through the still hub at the axis:

1. an along line to its hub-end stop, beside the ring's edge wall;
2. a lift up the edge wall's 66 m to the spoke lifts' station (at a goods lift's 1.6 m/s, 41 s; in
   the generator since 2026-12-22);
3. a spoke lift up the 2,220 m to the hub (18 at each ring's hub end, so up to 400 m along the edge
   wall to the nearest): at 5 m/s 7.4 minutes, the car pushed sideways at 6.7% of g; at 10 m/s 3.7
   minutes and 13% (derived: 2 omega v);
4. a transfer car that matches the other ring's spin, about 30 seconds (master plan 3.22.6);
5. down the other ring's spoke lift, edge wall lift and along line.

Off the ship: the docks on the discs and the hub, and each hangar hall's shared locks in the hull
(master plan 3.22.16).

### 12.8 Four trips, worked through

At 1.2 m/s on foot, each wait half the headway, all derived:

| Trip | Nearest home | Farthest home |
|---|---|---|
| **Home to the ring's hall** | a home on Main Street near the middle: 2 to 5 minutes on foot | halfway round the ring at its far end: 7 minutes' walk to a stop, a minute down, 2 minutes' wait and 4 riding the along line to the middle, 3 to change, 19 on the round line's express, a minute up the escalators: **about 39 minutes**, 24 from the average home. This is for what stands only once; the nearest of the eight centres, with its own town hall, is 19 minutes at most (12.12) |
| **Home to the underside** | the home's lift: 18 m in about 20 s, into its own pod | the same: every home has its own |
| **Home to its hangar** | the lift to the pod, through its roller door, across the yard and into the hangar band beside it: 1 to 2 minutes | the same |
| **Home to the other ring** | from beside the hub-end stop to its twin on the other ring: about 32 minutes (two spoke lifts at 5 m/s, the edge wall lifts and the transfer car take 23 of them) | from one ring's disc end, far round, to the other's: about 70 minutes |

**The far side is a long trip from its town centre.** The town centre scan accepted 20 to 25
minutes for a weekly trip; the far side's 39 is longer because the round line cannot go faster than
the spin allows. **Answered 2026-12-23: eight town centres a ring** (11.5), which bring the
longest trip to a centre to 19 minutes, and faster ways than the tram, which bring it to 8 (12.12). The
daily needs stay within 5 minutes' walk at the commons either way (section 11.1). Between the rings,
spoke lifts at 10 m/s would save about 7 minutes a trip at 13% of g sideways.

### 12.9 Roads: driving, and walking a mech

The operator, 2026-12-20: "What about like dedicated roads too? So people can drive around if they
want instead of just walking. Could walk around the hangar/garage area with a mech they're
building/transporting. Like someone builds a mech at their home, sells it, then it gets shipped to
the other player. Either a bot drives it or the player comes and picks it up to take it to their
home either on the same ring or on a different ship entirely."

**What drives, from the data.** `data/vehicles/kits.ron` sizes three: the pickup truck (4.9 x 1.9 m,
8 m/s), the rover (3.2 x 1.9 m, 6 m/s) and the 1975 Nova (4.85 x 1.83 m, 12 m/s). `data/items.csv`
lists more with a mass and no size: the sedan (1,400 kg), the cargo truck (5,000 kg), the bus (8,000
kg), the tractor (3,000 kg), the excavator (6,000 kg), and five mechs, scout 2,000 kg, light 3,000,
construction 6,000, mining 7,000 and heavy 8,000, each built at a workbench (`data/recipes.csv`).
Real machines of that mass set their sizes ([the
scan](../reference/research/2026-12-20-ways-around-the-ring/README.md), section 13): Mononofu stands
8.5 m and weighs over 7 t; the Menzi Muck M220 walking excavator weighs 7.1 t, and the larger M5x
spreads its legs to 6 m wide; Prosthesis, 4 t, is 5.5 m wide and 5.1 m long. So a home-built mech of
up to 8 t is taken as at most **6.0 m wide, 9.0 m tall and 6.0 m long** (judgement). Makers' sheets
size three the data lists without a size: the Kubota M7060 tractor, 3.51 x 1.86 m; the Kubota U17-3
mini excavator, 3.55 x 1.24 m; an Isuzu NPR-HD box truck's chassis, 6.01 x 2.07 m. **The design
vehicle on wheels is the single-unit truck** (AASHTO's SU-30, turning on a 12.74 m outside radius),
not a semitrailer: freight moves by rail and lift (12.6), and the 22.4 m WB-67 that TxDOT makes the
design vehicle of industrial streets needs a 27.3 m circle to turn round in (judgement, from the
scan's figures).

**The spin sets the speed limits, as for the trams** (12.1). Along the axis a vehicle's weight never
changes, so a road along the ring is limited only by its design; round the ring 7 m/s keeps the
change within about 10%, and a car at 20 m/s would press its riders 28.5% heavier one way and its
tyres with them. The scan works it through: the change reaches 10% at 7.30 m/s (26.3 km/h) spinward
and 7.68 m/s antispinward, so **25 km/h is the limit round the ring** (+9.5% one way, -9.1% the
other). A car braking antispinward at 30 km/h takes 3% farther to stop, and tyres press 12% harder
spinward at 32 km/h. The spin's push is always straight down through the floor, never sideways, so
nothing is pushed off its lane.

**Where the roads go.** Topside stays the quiet, step-free side (12.2): its 6 m streets are shared
surfaces at walking speed, where a person may drive a cart or a small car at the pace of the people
around them, never a road. The roads are on the underside, where the freight already moves:

| Road | Where | Lanes | Speed | Carries |
|---|---|---|---|---|
| **Hall roads**, round the ring | along the edge of every hangar hall, beside the craft's taxiway, 37 a ring | two of 3.66 m (TxDOT's industrial street), 7.3 m in all: the 7.0 m a walking mech takes fits, closing the road to others while it passes | 25 km/h (7 m/s), the spin's limit (12.1) | cars, trucks, carts, mechs walking, craft under tow |
| **Lanes along the axis** | under the 48 cross paths without a tram, the ring's whole 2,670 m (12.6) | one lane one way, 3.66 m, beside a 3.8 m footway, in the 7.5 m under the cross path; the direction alternates lane by lane | 40 km/h (TxDOT designs urban local streets for 25 to 30 mph; stopping takes 47 m at 25 mph) | everything; a mech takes the whole 7.5 m, footway included, one at a time (judgement) |
| **Works-strip yards** | the 47 x 19 m yards between pods (10.2) | none: a yard | walking pace | a pod's deliveries, a parked car |

**Grades and clearances.** The underside's floor is level, so its roads have no grade. Where a
vehicle climbs, the ramp cells' helixes (12.3) take cars at 10% at most, and nothing heavier climbs:
a 5% truck ramp up the 18 m from the underside's floor to the topside would be 360 m long (TxDOT
allows 5 to 6% where heavy trucks are many). Every road has the underside's 13 m overhead, more than
the UK's 6.45 m high-load routes and the 9.5 m a mech needs; a footbridge or a pipe bridge over a
hall road keeps that 9.5 m (judgement, from the mech's envelope). Corners where a lane along the
axis meets a hall road are rounded for the single-unit truck's 12.74 m. Where a lane along the axis
crosses a hall's taxiway, vehicles stop at a line and give way to craft (judgement). Each road's
surface is a class of `data/blueprints/road_types.ron`, a stack of layers; the classes there are
laid on ground, so the roads add one laid on the deck's steel plate when they are built (rung 7).

**Topside driving is the operator's call** (open question 13). Recommended: no through roads
topside; carts and small cars may use the streets at walking pace, never above 25 km/h, as a shared
surface allows (the Manual for Streets), no mech walks there, and anyone who wants to drive takes a
ramp cell's helix (12.3) down to the hall roads.

### 12.10 Garages and the hangar berth

**A home's garage is its hangar berth.** Each home's 55 x 55 m berth on the underside (section 7),
13 m clear, opens onto its hall, so the berth is where a home keeps and builds what it drives and
flies: a car, a truck, a mech or a craft. A workbench there builds the mechs the recipes list. The
home's lift (1,600 kg, sized for a wheelchair, a stretcher or a pallet) carries the household
and its pallets down to the pod, never a vehicle: nothing on wheels or legs goes up to the house.

**Its doors.** The berth needs none of its own: it is a bay of the shared hall (master plan
3.22.16), open to its hall road. The doors are where a road leaves its hall, through the fire walls
along the band's edges (12.5), at every lane along the axis. They are sized for the mech's envelope,
**7.0 m wide and 9.5 m high**, within the range of a fast vertical-lift industrial door: ASSA
ABLOY's Megadoor VL3116 comes 5.76 to 14 m wide and up to 16 m high and opens at 0.2 to 0.3 m/s, so
in 32 to 48 seconds. The pod's roller door onto the works strip stays the size of a pallet.

**Up to the topside.** A car or a pickup reaches the topside by a ramp cell's helix (10% at most,
one-way lanes 4.57 m, 2.5 m headroom, 12.3) or a vehicle lift (a car 2.5 x 5.5 m, 12.3). A mech
never does: the topside's homes and gardens are not built for an 8 t walker, and its streets are for
people (open question 13).

**Until then, the street's kerb (built 2026-12-20, BUG-578).** Until the underside's lanes can be
walked, the hangar berth cannot be reached: the pod's roller door onto the works strip is locked
(section 15, rung 2), so a car kept there could not be driven out. A home design therefore names where
its vehicles park, its `berth` (`HomeBerth` in `crates/humanity-ship/src/ship_structure.rs`), a
rectangle in home-local metres, and the homestead's is the near half of its street: x -1.0 to -3.5 (the
street runs from -6 to -1, past the 1 m verge), z 15.9 to 27.4, room for two cars nose to tail (the
1975 Nova is 4.85 x 1.83 m), short of the garden gate's 3 m walk and of the plot's middle, so the home across the
street, turned half round, parks past it. The open grass is no
place for it: it is fenced, the hens' forage. A new home's starter vehicles park there once the home
stands on its plot (`sim_boot::park_arrivals`), and a car on the berth goes with the home when it
moves plots or is put away (`home_plot::carry_berth_vehicles`, `carry_saved_berth`). This follows
open question 13's recommendation, small cars on the streets at walking pace. When vehicles reach the
hangar by the ramp cells (12.3), the berth moves there: one line of the design file. A home in an odd
row stands turned half round, its berth with it (`crates/humanity-ship/src/half_turn.rs`).

### 12.11 A vehicle's route from one home's berth to another's

**Nothing is sold in the game (the operator, 2026-12-24; [ship-stores.md](ship-stores.md)).** This was written as the route of a
sale. It stands as the route of a vehicle one person gives another by hand, or has made at the Workshop for a home elsewhere:
no price, no fee and no collateral.

The market and its goods are planned in [ship-homes-and-logistics.md](ship-homes-and-logistics.md)
section 5 (goods travel without you, a shipment with a carrier, four kinds of carrier: you, the
ship's freight, your own robot, another player on a courier contract) and
[market-directory.md](market-directory.md) (a listing's fulfilment: pickup, ship, remote or in
person). A vehicle or a mech is one more size class there, beyond the container: **driven**, or
**packed as a kit** on pallets, as `data/vehicles/kits.ron` already deploys a pickup or a rover from
a kit.

| Where it goes | The route |
|---|---|
| **The same ring** | driven from the giver's berth along its hall road, down a lane along the axis if the receiver's hall is another, along the receiver's hall to their berth: at most about half a lap at 7 m/s round and the lanes' speed along. Half the ring round is 7.2 km, about 17 minutes at 7 m/s, and the ring's whole 2,670 m along at 40 km/h is 4 minutes, so a car crosses the ring in at most about 21. A mech walks at its own pace: at 5 km/h (judgement; Mononofu manages under 1 km/h, and the Menzi M5x drives at 15 km/h on its wheels) half a lap takes 86 minutes, which is why a driver from the crew, or a kit, often makes more sense |
| **The other ring** | through the still hub only (12.7): a vehicle that fits the hub's freight lift rides it, assembled; a mech too big for it goes packed as a kit on pallets, and the receiver's berth assembles it again |
| **Another ship** | packed or assembled, by craft: from the giver's hall lock in the outer hull, dropping out at the rim's speed, to the other ship's hangar ([crowd-simulation.md](crowd-simulation.md), "The busy hangar feed"; master plan 3.22.16) |

**Who drives it.** Whoever it is for comes and takes it home, or someone drives it for them:
- **a crew member**, doing a player's job with a player's actions: walking to the giver's berth,
  entering the mech with the same enter action, driving the same roads at the same limits
  (crowd-simulation.md, "One set of actions": no action exists only for crew);
- **another player** who offers to, with the goods sealed (ship-homes-and-logistics.md 5.5);
- **the ship's freight**, packed as a kit.

The time it takes is shown before it leaves, as for every shipment (5.6).

### 12.12 Shorter trips: bicycles and cabs (designed 2026-12-23, not built)

The operator, 2026-12-23: "We need to find out other ways we could shrink this timing. If it's a real problem we could put 8 on one ring, 16 for a two
ring ship. Spaced evenly." And, after the sums: "Let's do 8. That way the drum divides evenly easily." For every plot of a ring: `trips.js` in
[2026-12-23-town-centres](../reference/research/2026-12-23-town-centres/README.md).

| The longest trip to a town centre, and the average, in minutes | Two centres | **Eight, decided** |
|---|---|---|
| The trams of 12.6 | 28, average 18 | 19, average 12 |
| **An electric bicycle** | 16, average 8 | **8, average 4** |
| **A cab** | 15, average 9 | **8, average 6** |

- **A bicycle at every home,** with a motor or without. It uses the streets and cross paths of 12.2, keeps to 25 km/h (12.1) and gives way to
  people on foot. The streets stand today, so this comes first. `bicycle_0`, `bike_electric_0` and `scooter_electric_0` are in
  `data/items.csv` with their recipes, and none can be ridden yet.
- **A cab from your own pod:** a driverless car for up to four, on the roads of 12.9. No step from your lift to the square's lift, so it is also the way for
  somebody in a wheelchair or with things to carry. It asks four things of the underside:
  - an opening 3.66 m wide from each yard onto its hall's road. With 12.5's others that is 1,860 m of the 3,648 m a fire wall may have;
  - the doors of 12.10 where a lane goes through a fire wall stand open, and shut on an alarm;
  - the ship tells cabs and trams where craft are taxiing, so a cab slows at a hall and stops only when something is coming. A driver by hand still stops at the
    line (12.9);
  - a stand of 34 bays under the town hall, beside the station's lifts, with two gates onto the road of the next hall (drawn in 11.8's plan).
- **The trams stay, for crowds:** a full square going home needs them.
- **Eight centres need the ring of 64 cross paths** (section 8). On the ring of 63 no eight places on its 21 tram lines are evenly spaced, and the longest trip was no
  better than with seven. With 64 they stand 1,824 m apart, each on a tram line.
- **What stands once stays far:** the ring's hall and the library are 27 minutes from the farthest home by electric bicycle and 24 by cab, however many
  centres there are. Every town has a town hall of its own (11.5).
- **A newcomer is offered the free home nearest a centre first.** 1,108 plots lie within 15 minutes on foot of the first centre.
- **In the simplified walking pace a person runs at 9.5 m/s,** faster than any of this, so there the bicycle needs a speed of its own.

#### Small rides besides the bicycle (proposed 2026-12-25, not decided)

The operator, 2026-12-25: "Let's consider what other stuff we could consider other than a bike. We'll want to add a few fast travel options. Bike can be
default but, what about those one/two wheel hover boards, e-skateboards, etc. What makes sense in a colony spaceship ring?"

A ring suits them better than any town on Earth: every street is level and smooth, no car is on it, and no trip is long. The longest to a town centre is 2.2 km.
`trips.js` works the times out; its README holds the sources.

| Ride | Speed on the street | Longest trip to a town centre, and the average | Where it goes when you arrive | Why have it |
|---|---|---|---|---|
| **Bicycle, with a motor or without** (the default) | 20 or 15 km/h | 8 or 10 minutes, 4 or 5 | a stand | sits, carries shopping and a child, rides on soft ground |
| **Electric skateboard** | 19 | **7, 3.5** | under your arm | the quickest from door to door: nothing to park |
| **Electric scooter** | 19 | 7, 3.5 | folds | the easiest to stand on |
| **One-wheel board** | 19, held to 25 | 7, 3.5 | carried, 15 kg | grass, park paths and the farm; the most fun |
| **Balance board** (two wheels side by side, sold as a "hoverboard") | 14 | 10, 5 | carried, 13 kg | indoors: the mall, the halls below, the long corridors |
| **Skates** | 16 | 8, 4 | on your feet, or a bag | no battery, and good for you |
| **Three wheels, a powered chair, a cargo bicycle** | 15 to 20 | as the bicycle | a stand | for whoever cannot balance, and for loads. They come with the first rides, not after them |
| **A board that really floats** | slow | none | stays at its park | play: see below |

- **Boards and trams together.** For what there is only one of on a ring, the farthest home is 39 minutes away by tram on foot and 29 with a board under your arm
  (average 24 and 14). A bicycle does not go on a tram.
- **The limit is the spin's, not the motor's.** At 25 km/h round the ring you weigh 9% more or less, so no ride goes faster on the streets (12.1). A one-wheel board
  can do 40 km/h: that is for the race track, where 40 means 15% more weight one way and 14% less the other. Along the ship nothing changes at all.
- **On a town square and in a mall: at walking pace.** A person on foot always goes first. Helmets hang with the rides.
- **They cost the ship nothing.** About 6 to 8 Wh a kilometre, since nothing goes uphill. If everybody on a ring rode 10 km a day that would be 80 kW, against 176 MW
  for an ordinary day.
- **A real hover board is a toy for a park.** Magnets over sheet metal do float: the Hendo of 2014 floated about 2.5 cm over copper for some 15 minutes, weighed 41 kg and
  screamed. Metal under a street would be no trouble (a lane 2 m wide round the ring is 950 t of aluminum), the drag is: over 12 mm of aluminum at 25 km/h it holds the board
  back with about half its weight, 5 kW where a skateboard needs a tenth of one in the wheels (our own estimate, for magnets that stand still in the board). So one hover park,
  a bowl lined with metal, in a commons near a town.
- **Left out:** motorcycles, cars on the streets above, and anything that flies people about under the glass. The noise, the speed and the fall are the reasons.
- **In the game** a ride is a vehicle that exists already in kind: a row in `data/vehicles/kits.ron` with its speed, and you take it with the use key. New are four ways of
  standing or sitting on one: seated with pedals, facing forward (scooter, balance board), sideways (skateboard, one-wheel) and skating. With those four, each further ride is a
  row in a file. A ride you can carry goes into the backpack and is under your feet at one press. The simplified pace, where a person runs at 10 m/s, gets a second speed in the
  same row, about 15 m/s; the weight does not change there.
- **Order, if he agrees:** the bicycle, then the electric skateboard (its pose serves the one-wheel board too), then the scooter and the balance board, then skates, then the hover park.

**Rungs, each checked before the next:** (1) a bicycle you can ride, standing at your house; (2) homes offered nearest first; (3) one cab, from one pod to
the stand and back, once the roads below can be walked; (4) cabs for a ring; (5) the other seven centres, one at a time, as people fill them. The generator's ring of 64 cross paths comes before any of them stands.

## 13. Homes: copies now, every home its own later

The operator, 2026-12-20: "For now we can just copy the first homestead design to others but, we
eventually want to have them all look different instead of the same cookie cutter."

**Now: copies, but for their gardens.** Every homestead plot holds the one homestead design, and
each draws the garden it was dealt (13.1). Copying the design to every plot of the ring,
the odd rows' mirrored copy included, is the ship generator's rung 3 (its 3b bakes each plot's
design top-down, its 3d gives the odd rows the mirrored design and each plot a tone of its own);
this lane builds none of that. The player's own home is already their own: a home built in the
editor is kept in their save and stands on their plot instead of the design file's
(`ShipStructure::assemble_from_own`).

**The end state: no two homes alike, all of them data.** Real streets differ house by house
because three things differ: the plan (which room goes where), the finish (cladding, roof, colour,
fence) and the life lived in it (what the garden grows, what stands in the yard). The variety rung
gives every plot all three from data, with no home code per variant (infinite-of-x), and the same
answer on every computer and on the relay, so a plot looks the same to everyone who sees it.

### 13.1 The recipe: one file of choices, dealt over the plots by a seed

`data/homes/variety/homestead.ron` (this lane's), one file a home kind. It lists **choices**, each
a list of **options** with a weight. For each choice, every plot of the kind is given a number from
a fixed hash of the ship's id (its order, for now its only seed), the plot's id and the choice; the
plots are put in that number's order and the options dealt along it, each taking its weight's
share of the plots, so every computer deals the same, a ship shows each option as often as its
weight says, and which plot gets which is the hash's. A pick from each plot's own number alone, the
first way tried, left the steel ship's twelve homesteads with no orchard at all: their twelve
numbers all fell under 0.65 by chance. As the ring gains plots the deal moves and a plot may pick
again; nothing is saved from it.

**Built 2026-12-21 for the garden choice** (rungs 1 and 3 of 13.6): the recipe file,
`crates/humanity-ship/src/home_variety.rs` (`Recipe`, `plot_looks`, `shares`, `seed_of`), and
three gardens dealt 2 : 1 : 1, the kitchen garden, the market garden (fourteen long beds of one crop
each) and the orchard (five rows of the minimum home's trees with grass between), so the twelve
homesteads show six, three and three.
**Two more on 2026-12-22**: the lawn and beds (a mown lawn, looks.ron's `mown_lawn`, 24 m by 21 m between two borders two beds
deep, the trees along the far fence and two on the grass) and the wild garden (a copse of palms and
bananas with coffee under it, a bramble, loose fruit trees round two glades, two short rows of
kitchen beds). The deal is 2 : 2 : 1 : 1 : 1, the market garden as often as the kitchen garden, so
the homes keep the 144 m2 of beds each that the ring's air balance counts on.

| Choice | Options (first set; each is data) | What changes |
|---|---|---|
| Row side | none to pick: the odd rows face the street on their aft side, so their design is flipped along the axis (the generator's 3d) | the house stays at the plot's back, over the pair's middle where the pods are |
| Hand | plain, flipped round the floor | the house, its lift and the glass move to the plot's other side round the floor; the pod under it moves with the lift (a request to the generator: the pod's place a plot) |
| Glass | which climate goes in which of the three 8 x 8 m glass houses (cool, temperate, tropical: 6 orders); the warm crops keep the 13 x 13 m house their 126 m2 need | the greenhouses' crops, colours and fittings |
| Garden | kitchen garden, orchard, meadow and pond, lawn and beds, market garden, wild (each a plan file in `data/homes/gardens/`) | what fills the 34 x 34 m garden: beds, trees, paths, a pond, a seat |
| Cladding (`walls`) | timber boards, painted boards, painted render (2026-12-25), lime render, brick slips, standing-seam steel, cob | the house's walls (a look and, painted, the plot's tint) |
| Roof (`roof`) | flat green roof, solar tiles on a gable or a shed, timber shingles, a steel barrel | the house's roof: its shape and its covering |
| Fence (`fence`) | boards, painted boards, weathered boards, wattle; a clipped hedge and a dry-stone wall, half a metre thick, on the plot's edges only (2026-12-23), and never where the next home's house stands on the line (2026-12-25) | the hens' run, and the edges of a garden whose person puts a fence round it (2026-12-31: none is dealt one; `HomeStructure::put_fence`, the card "How your house looks") |
| Tint (`tint`) | a palette of 18: 12 earth and garden colours and six bright ones (coral, lavender, mint, raspberry, sky blue, sunflower; 2026-12-25), dealt twice as often; charcoal only on frames and roof edges, never a whole wall or fence (2026-12-23) | the door and window frames, the roof's edges, painted boards and render, steel and fences |
| Flowers (`flowers`) | daisies, geraniums, lobelias, marigolds, petunias, all kinds together, or none (2026-12-25) | what grows in the boxes under the windows and the tubs beside the doors (13.7) |
| Trees | none of its own: each garden plan names its trees, so a plot's come with its garden | - |

The garden, walls, roof, fence, tint and flowers have 5, 7, 5, 6, 18 and 7 options: 132,300 combinations (derived), so
there is plenty to deal from. An option can say what it never goes with (`unless`), so a cob house
never takes a steel roof: the home dealt both trades one with another, and every option keeps
its share.

**Fourteen model homes** (2026-12-23, ship generator rung F3). The recipe is dealt to a number of model homes (`models` in
the file), not to the plots, and every plot is one of them by its own number from the hash
(`home_variety::model_of`), never the same one as the plot beside it, behind it or across the street. Until then a home near you
was dealt from all the combinations and the same home far off was one of thirteen pictures, so it changed
its house, its walls and its garden as you walked up to it. Now it is one home at every distance. What it costs: 14 different
homes on the ring, not thousands. One more model is 4.2 MB of the graphics card's memory, for its picture.

**No wall reads as black** (2026-12-23, after the operator asked why some houses were painted
charcoal). A house stands half in the shade of the ring's frames, and there a charcoal wall came out
as 3 of 255 on the screen while brick still showed as brick. So a paint dealt to a neighbour's
wall or fence throws back at least the light brick does, 12% (a test holds it): barn red, moss, plum,
slate blue and teal were darker and are lighter now, and charcoal is left to frames, to the edges of
steel walls and to whoever picks it for their own house.

**What each finish is** (built 2026-12-22): `data/homes/finishes.ron` gives every wall, roof, fence
and tint its look (a row of `data/ship/looks.ron`), whether the plot's tint paints it, and a roof its
shape (flat, gable, shed or barrel, and how high it rises). Save either file and the homes around
you are drawn again. Your own home wears its design's own materials until you change them.

**The greenhouses' beds** (built 2026-12-22): seen from outside the ring, the "cement slabs" were
mostly the four greenhouses, 361 m2 of bare concrete a plot under clear glass, not the house's 40 m2
of roof. So every plot nobody gardens now has its greenhouses planted and floored, one plan a
greenhouse in `data/homes/gardens/under_glass_*.ron` beside its garden's (`GardenPlan::for_plot`). A
plan with `default_for` fills its zone on every plot of that kind, wherever the house design on the
plot stands that room: a plan's positions are measured from its own room's corner
(`GardenPlan::stood`), and its plants are built once and drawn at that corner on each plot. Your own
greenhouses hold your own beds.

**The greenhouses themselves** (built 2026-12-22). The operator: "It actually looks like most of the
house is glass. Are those supposed to be the green houses? Should we have real green houses instead of
cubes?" Each stands on a low solid wall 0.6 m high, has walls of 1 m panes between bars and posts,
a glazed door sliding on a rail, and a glass roof at 6 in 12 between gutters, with vents along the
ridge. How one is built is a row of `data/homes/greenhouses.ron`, with where each number comes from;
which one a home has is its design's (`greenhouse` on a glass slab, and walls of "Greenhouse glass"),
or the Build Mode panel's Roof choice on a glass slab.
- The 13 x 13 m house carries two roofs side by side, so no ridge stands over 5.9 m. The girders under
  its middle gutter span it: no post stands among the beds.
- **Heights.** 4 m to the gutter clears tomato (3.05 m) and the banana (4 m, and it stands under a
  ridge); the cool house keeps the 3 m it was planned at. Each house is one air zone, and its air is
  what is under its roof (`HomeStructure`, `ship_space::home_air_volume_m3`): 1,820 m3 with the
  house's, where the flat glass at 5 m held 1,915.
- **Glass.** The build names its glass, a wall material: clear, hiding a tenth of what is behind it,
  where the flat lids hid a fifth and read as pale slabs from across the ring. Your own home, the
  neighbours' (walls and roofs both) and the far pictures draw the same row.
- **Water.** What condenses on a roof this steep runs down the pane to the gutter, and the gutter is
  the home's tank's; the simulation's condensers already give it back (ship-life-support.md).
- **Not here:** the vents are drawn shut. They open when the "Air the house" button runs them.

### 13.2 What a person changes

- **Their own home** stays as its design is until its person picks: the Home page's card "How your
  house looks" lists the roof, the walls, the fence and the paint, and a pick there is the person's
  own (`HomeStructure::finishes`, kept in their save with their own design, as the editor's work
  is). One choice can be picked and the rest left as built. Building in the editor replaces the plan
  itself.
- **Moving in keeps the house.** Claiming a plot takes the house the seed made, as moving into a
  real house does; the person changes it from there.
- **NPC households** (unclaimed plots are lived in, section 9) keep the seed's picks and dress the
  house for the household's work and traits (a smith's yard holds an anvil, a beekeeper's garden
  hives): `data/npc/` rows name the garden plan and yard pieces a role brings.

### 13.3 Plans that differ, not only finishes

Finishes alone make a street of the same house in different coats. So a kind has **more designs than
one** (built 2026-12-22): `data/homes/shipped/homestead_*.ron`, built into the exe beside the first.
Each fits the 34 x 55 m plot, keeps the lift over the pod (the pod and the lift's column are the
ship's: data/ship/home_pod.ron), the trunk, the front walk at (0, 31), the berth and the 34 x 34 m
garden where the first has them, and meets the one-person needs of section 3 with the first's own
rooms and glass: 5 x 8 m of house, four greenhouses of 8 x 8, 8 x 8, 8 x 8 and 13 x 13 m, the hens'
40 m2. What differs is how they stand:

| Design | How it stands | Open grass |
|---|---|---|
| `homestead` | the house and the cool glass on the garden, the warm glass behind | 273 m2 |
| `homestead_tower` | the same, the house two storeys: a bedroom, a landing, a store and a balcony upstairs, 6 m to its roof | 273 m2 |
| `homestead_long` | the house and three greenhouses in one row of 29 m along the garden, the hens at its street end | 273 m2 |
| `homestead_courtyard` | a paved court of 8 x 13 m with a fig in a planter, glass on two sides of it and a wall in the house's finish on two | 169 m2 |
| `homestead_barn` | the house and an 8 x 8 m barn under one roof 13 m long, its wide door on the garden, its floor open and its shelves along the back wall | 209 m2 |

The recipe's `design` choice (`data/homes/variety/homestead.ron`) deals them 2 : 1 : 1 : 1 : 1, and
`home_variety::design_of` is the one place a plot's house is looked up: the neighbours near the camera
(their shells, rooms, doors, light, walls you walk into, map and gardens) and the far pictures, whose
eight pictures are each dealt a house as they are dealt a roof (`far_plots::house`), with the same house
standing on every far plot that shows the picture. `home_program_tests.rs`
`every_house_of_a_kind_fits_the_same_plot` holds each to every rule the first is held to, and to the
shared ground above. The relay needs only the front walk, which they share. Your own home starts as the
first design, and you can move into any of them. The house you move into is yours in every play mode, kept in
your save. In the Dev mode two homes can stand on your plot, and the card picks which: the one everyone starts
with, which the build editor there writes and whose houses the card only shows, or your own
(2026-12-23, `SettingsState::dev_own_home`, `src/config.rs` `authors_data_files`).

**Moving into another house** (built 2026-12-22; `crates/humanity-ship/src/house_move.rs`, done by
`src/engine/moving_house.rs`). The plot stays, and with it the garden, the pod and the lift. A household's
file (`data/machines/home_cell.ron`) is laid out once, for the first house, and every other house takes it
by one rule, so no house needs a list of its own:

- a piece still standing where its household's file set it out goes where the file sets it out in the new
  house: the same place in the same room, wherever that room stands there. A design names the few that
  stand elsewhere (`spots`: the tower's bed, nightstand and wardrobe are upstairs, where its stair takes
  their old place);
- what the person placed keeps its place in its room: as far from the nearer walls as it was, when the room
  has another shape there. What stands on a table goes with the table;
- what would stand in the stair or in another piece goes to the nearest free floor of its room, and what
  has no room in the new house stands out on the open grass, which the notice says and counts;
- pieces built with the hammer, parked vehicles and a pack left lying go by the same rule.

Walls, doors and lamps the person changed belong to the old house and stay behind with it, which the page
says before they move. Which house a home is, is kept with its finishes (`HomeStructure::finishes`,
"design"), so it is saved with the home. `house_move_tests.rs` holds that the household fits every house,
and that moving there and back leaves a home laid out exactly as it was.

Checked against the code 2026-12-22.

### 13.4 Families

A household joins neighbouring plots (section 9): each plot keeps its house, its garden, its lift and its lines, and
what is shared is built between them: one large room where two homes back to back face each other, further homes along a
glass street, one long garage below. The plan, with three layouts of a home for ten:
[joined-homes.md](joined-homes.md) (2026-12-25). Children come with families; the town centre's school is sized then
(section 11.5).

### 13.5 How the ship draws it

The ship generator's far-floor bake (its rung 3b) looks a plot up by "its design, mirrored or not,
a variation seed, a version". This lane gives it that lookup: one function in a new code file of
this lane's, `crates/humanity-ship/src/home_variety.rs`, `plot_looks(recipe, ship id, plots of the
kind) -> plot id -> PlotLook { picks }` (the design among them since rung 6; the mirroring joins at
rung 2), read by the bake, by the neighbours' shells near the camera, and by the plot's assembly when
the player walks in. One function, so the far bake, the near shell and the walked home always
agree. The engine's gardens read it (`plot_gardens::plot_plans`), and so do the neighbours' shells:
`home_variety::Finishing` loads the picks, the finishes and the looks once, `plot_finish` says what a
plot's walls, roof, fences and frames wear, and `neighbours.rs` draws each part of a design marked
`part: Walls` or `part: Fence` in it, with the roof (`HomeStructure::bake_roof`, over a slab with
`roof_eaves`) and frames round the house's openings (crates/humanity-ship/src/home_exterior.rs).
The finished pieces of all the neighbours are one mesh a look.
Checked against the code 2026-12-22.

### 13.6 Rungs

1. The recipe file and `plot_looks`, with a test that every computer deals the same and that each
   option is dealt its weight's share (built 2026-12-21, `home_variety::tests`); the near
   neighbours' shells take the tint and the fence (built 2026-12-22 with rung 4).
2. Row side and hand: the flipped layouts as data. The odd rows' flip along the axis is the one the
   generator's 3d needs; the hand flip round the floor moves the lift, so the pod follows it (a
   request to the generator). Checked by walking a flipped plot of each kind.
3. Gardens: the garden plans as data, the near plots planted from them. **Built 2026-12-21**: each
   plot draws the garden it was dealt (`plot_gardens::plot_plans`), one bake a garden whatever the
   plot count. **The lawn and beds and the wild garden: written 2026-12-22.** The meadow and pond is still to
   write (a pond waits for water a garden can hold).
4. Cladding, roof and trees: materials and pieces per pick. **Built 2026-12-22 near the player**: the
   walls, the roof, the fences and the tints of 13.1 on every neighbour's home, and the greenhouses
   planted, then built as greenhouses. The far pictures wear
   them too, a finish a garden, and so do the homes standing on them past the near plots (ship
   generator rung 3c, built the same day). **The shared buildings' roofs, the same day**: a
   design can name a finish of its own (`HomeStructure::finishes`), and the neighbourhood commons' hall wears
   solar tiles on a gable, the town hall sedum (planted for real since 2026-12-25: 11.11), the mall steel vaults. The same field is where rung 5's
   own picks go. The two big Commons got theirs on 2026-12-23 (section 11.6).
   *Cost*, on the graphics card, measured 2026-12-22 at six spots in the release build (2560 x 1387, RTX
   4070), against the same homes in their designs' plain materials: 0 to 0.4 ms of the scene pass. The
   processor's times in that run were too uneven to compare.
   *The greenhouses' cost*, the same way, against the flat glass lids they replace: 0.1 to 0.45 ms more
   for the lamps' shadows; in the scene pass from 4 ms less (over the home) to 2.5 ms more (from its
   garden), two readings of one spot differing by up to 3 ms; and inside a greenhouse 10.4 ms of glass
   where the lids cost 23.6. Ten is still dear, and worth a pass of its own.
   *The shared roofs, the refuge and the station* were measured together the same evening: from outside
   the ring and over the home the whole frame took no longer on the graphics card than before them (10.7
   and 16.5 ms, against 11.4 and 22.0). Over the town square and over the mall it takes 20.3 ms, and in
   the station's hall 19.7, 12.2 of them drawing the scene: the ring above the hall's ceiling is still
   drawn behind its walls, which is worth a pass of its own.
5. The person's own picks. **Built 2026-12-22**: the card "How your house looks" on the Home page
   (`src/gui/pages/home_outside.rs`) offers the roof, walls, fence and paint of
   `data/homes/finishes.ron` by name, each with its colour beside it, and "As it was built" to take one
   back. A click changes the home in the world at once. Beside the choices stands a drawing of the
   person's own house as picked, turned by dragging, made from the geometry the world draws
   (`HomeStructure::house_facets`). A home without a house (a cabin aboard) has no card. **The website
   has none, on purpose**: it has no world to show the home in, and the home is saved by the app.
6. More designs (13.3). **Built 2026-12-22**: the tower, long, courtyard and barn houses, dealt to the
   neighbours beside the first; and on the same card of the Home page you look at each of them and move
   into one, your things with you.
   *Cost*, on the graphics card, measured 2026-12-23 in the release build (RTX 4070), looking over your own
   plot: each of the five takes about 17 ms a frame in all (13.2 to 13.6 of them the scene pass, 1.6 the
   glass), against 16.5 before them. The tower is the dearest, 0.4 ms over the first house.
   **Hedges and dry-stone walls, 2026-12-23** (`crates/humanity-ship/src/home_fence.rs`): a fence in
   `finishes.ron` can have a `shape`, a `Hedge` or a `DryStone`, so thick, and it then stands on the plot's
   edges in place of the design's boards, on the line two neighbours share: leaf by leaf and stone by stone near you,
   its outline alone on the far homes. The fences inside the plot (the hens' run, a screen, a
   balcony's rail) are the row its `within` names, because half a metre has no room there. The walk is stopped
   at the line, as by any fence. *Cost, reckoned and not yet measured*: a hedge about 25,000 triangles and 2 MB
   a home within the near homes, either under 200 triangles on a far one. A hedge's leaves are not in the
   ring's air count yet (data/ship/air.ron counts the beds and the grass).
   **A hedge close by, 2026-12-24** (`crates/humanity-ship/src/hedge_leaves.rs`, `src/engine/hedges.rs`).
   From a step away that body was a smooth green bolster with a few flat leaves on it and a straight edge on
   top. Within 5 m of you it now has its leaves: 1,600 to a square metre, each folded along its middle, over a
   dark skin that shows between them, so they hide about three quarters of it seen straight on, and the
   top is uneven by a few centimetres. From 5 to 14 m there are fewer and larger ones, and past that the
   body alone. All of one home's leaves would be over a million triangles, so none belong to a home: three
   pieces 2 m long, and an end, are laid again and again along whichever hedges are near you.
   What the leaves are like is the hedge's `leaves` in `finishes.ron`. *Cost*: the goal is 0.5 ms a
   frame beside a hedge and nothing away from one, not measured yet (the showcase switch `hedge_leaves` "0"
   leaves them out, to compare). The pieces take about 11 MB of video memory for a hedge 0.9 m tall and 14 MB
   for one of 1.2 m.
   **Stones that are stones, 2026-12-24** (`crates/humanity-ship/src/stones.rs`, `stone_wall.rs`,
   `src/engine/stones.rs`). The operator, on a wall whose stones had five flat faces and one shade each: "I
   really like this but, can we apply like a shader or dynamically soften the edges to make the rocks look
   more real instead of so low polygon? Kinda like the fractal idea we've been playing with forever? I
   wanna make things look lived in and not so bland." This is the shape's half; the surface (soft edges
   for every box, grain, moss, dirt and wear) is the light and surfaces lane's.
   - **A stone is a recipe** (`data/homes/stones.ron`): a block with its edges worn round, a few flat breaks
     across it, a corner off every other one, and dents in three sizes, one inside the other: 10 cm
     apart, 3 cm, and chips of 1 cm. The game makes 24 of them at start. Each stone laid is one
     of the 24, turned, stretched to its place and given one of nine colours, and no two that touch are the same one. Kerbs,
     garden edges, steps and boulders can be made of the same file.
   - **A wall is laid as a waller lays one**: two faces leaning in on each other, in rough courses from 16
     cm at the foot to 9 at the top; some places two thinner stones high, now and then a big one up through two
     courses, small ones wedged beside others, each stone's end off the joints below it, a long stone through the
     wall about every metre, and a row on edge along the top. Filling the wall from its lowest place up, tried
     first, left 3.6 upright joints a metre longer than 32 cm; the courses leave 0.2. What it is laid
     of, and how, is the wall's `stones` in `finishes.ron`.
   - **Where it is drawn.** One home's walls are some ten thousand stones, so none belong to a home. Near the
     eye each is a copy of its kind (`renderer/copies.rs`, which can now stretch a copy): its 8 mm chips within 1.5 m of you, its
     dents to 4 m, its breaks to 12 m, a block with cut edges to 40 m, each dissolving into the next. Past that,
     and in mirrors and camera screens, which show no copies, there is the wall's core, a plain body just inside
     its faces, which also casts its shadow. Two neighbours' walls on one line are one wall.
   - **What it costs, stated before it was built** and not measured yet: at 2.3 ns a triangle
     (frame-cost-arc.md), 0.7 ms a frame looking along a wall from beside it (293,000 triangles), 0.5 ms from 2.5
     m off (209,000), 0.4 ms from 6 m off (150,000), twice that between two walls, nothing away from
     one; 2 MB of meshes for all 24 stones, one draw for each stone and level (about 90). A home's own mesh
     loses the 2 MB its walls' boxes took. The showcase switch `stones` "0" leaves them out, to
     compare, and the log says how many were drawn.
   - **Cheaper far off (planned 2026-12-25, not built; first the measurement).** The orchestrator: "the shape only near the
     viewer, the picture of it beyond, with no visible switch." A made-up stone pattern would give the switch away, since no
     stone in it would stand where the real one does. So the picture is taken of the wall itself: as a wall is laid, the
     processor also draws its stones flat, once, one dot a centimetre, each dot the stone's colour and how far it stands out
     of the wall. The wall's core wears it, slope and dark joints from the heights, and from 12 to 14 m off the stones
     dissolve into the same stones on the picture, a screen's dot or two to each of its own. Only the row on edge along
     the top stays stones to 40 m, because it is the wall's outline against the garden. A picture is 2 MB for a wall of 55
     m with both its faces, compressed as the models' pictures are, and eight walls keep one. It takes away the blocks from
     14 to 40 m and their dark, by a sum over the stones about a fifth of what is drawn beside a wall and a third from 6 m
     off. What is left is the shape close by, so if the walls prove dear next to one, the reach of the dents (4 m) is the
     number to turn down, and this is not the cure.
7. Families (13.4).

### 13.7 What grows on the ground (2026-12-24)

The lawns were a flat sheet in browns and greens, on the Commons at noon a brown field without a blade. The
operator: "We're living our entire lives on here so we want it to be fun lively beautiful and morale boosting.
Hence all the plants and art and animals."

- **The strips along the streets are planted (2026-12-25)**: `street_strip` in the same file, low leaves with alliums, tulips,
  marigolds, violets, daisies and cornflowers in drifts of 5 to 9 m, so the colours change as you walk. Leaves to 60 m, flowers to
  30 m; a street costs at most a third of a lawn's triangles (a test counts them; the time is not measured yet). Farther off the
  strip's own ground has their green.
- **Three grounds that things grow on**, rows of `data/ship/looks.ron` a garden plan names: `mown_lawn`, to sit and
  play on; `meadow`, long grass and wild flowers, under the fruit trees; `flower_bed`, in the planters of the
  town square, the mall and the courtyards. Every homestead's own ground is mown near the
  house, along the walk and between its kitchen beds, and tall with flowers at its edges: under the far trees, along
  the street and by the fences (2026-12-25; two of its four gardens were all soil, so many a home had no blade of
  grass). A market garden's long beds stand on `soil_on_steel_deck`.
- **What grows on each is `data/ship/lawns.ron`**: how tall the blades are, how many to a square metre at each
  distance, which flowers and how thick, and what is planted in rows of its own. It is read again when it is saved.
- **It is the Earth's grass (2026-12-25).** The operator, of these lawns: "The Earth has grass". Settings > Graphics' four
  grass settings are the ship's too: how far (22 m as shipped, 80 m at Ultra, 250 m at most), how thick (up to three
  times), how fine, and the most there may be. A meadow is as high as the planet's (24 to 52 cm), has as much leaf to a
  square metre and as many dry blades, and stands in the planet's own clumps, thin places and high stands
  (`grass_fields.rs`); a mown lawn is the same grass cut to 4.5 to 8 cm, as thick everywhere.
- **Blades, not the planet's tufts** (`crates/humanity-ship/src/lawns.rs`, `src/engine/lawns.rs`). One of the planet's tufts is
  ninety triangles whatever its height, and a lawn cut to 6 cm would want eight hundred of them to a square metre.
  So a ground is cut into squares, half a metre wide near you and up to four metres far off, and each is a copy of one of
  a few patches of blades, turned, stretched to its height and coloured as the ground is there: on a lawn 3,800 blades to a
  square metre within 3 m of you, 1,700 wider ones to 9 m, 300 to 24 m, 32 to 60 m and 9 beyond, each row dissolving
  into the next. The wind bends them. A lawn ends where its ground does.
- **Light blades over the dark (2026-12-25).** The first mown lawn looked painted: the ground between its blades was lighter than
  their feet, so it was a flat green with dark ticks. A real lawn is the other way round. The ground between them is now
  half as light as the lawn near you and gets lighter with the distance (`between`), the blades are made lighter to match (`light`), and
  a mown blade is cut off, as wide at the top as below (`cut`), where it was a point. The numbers were worked out together on a drawing
  of the same blades, so that the lawn gets evenly lighter from your feet out, 0.75 to 0.9 of its ground's own colour, with no ring
  where one row gives way to the next. The thin places of a meadow are short turf with as many blades as the rest, where they
  were bare ground with a few long hairs.
- **Farther off, the ground** (`Pattern::Lawn`): the same two greens in patches of metres, and over them tufts from
  32 cm down to 4, each size left out where it would be smaller than a pixel.
- **Flowers grow in drifts**, a few metres of one kind and then of another, and thicker along the edges. Where each
  stands is worked out from its place on the ship, so it is the same for everyone and nothing is saved.
- **What it costs, measured 2026-12-25** at Ultra's grass on an RTX 4070 at 2560 by 1387: **3.2 ms a frame in the Commons'
  meadow** at noon, and 2.0 ms at most on the Fore Green's mown lawn of 68 m (measured before the change that follows).
  The meadow took 10.2 ms that morning, because of tall blades one before another each was lit before the next was drawn
  over it. Now all of them are drawn for their depth first, with a fragment entry of their own (`fs_grass`), and only the
  nearest is lit: the same picture. What is left is that light. The budget, stated before it was built: at 2.3 ns a triangle (frame-cost-arc.md), in the
  middle of a lawn with no end, with the settings as shipped 0.8 ms a frame at most (about 270,000 triangles in view on a
  mown lawn, 0.6 ms); at Ultra 1.5 ms (580,000, 1.3 ms); at Ultra with three times the ground cover 4 ms (1,680,000,
  3.9 ms). With the closer blades of that afternoon and its daisies and clover 1.2, 2.1 and 6 ms at most (530,000, 900,000 and 2,600,000 triangles). Each is a sum over the file's numbers, held by a test that counts the triangles, and not a time from the
  game. Ground cover or blade detail at 0 leaves it
  out. The showcase switch `lawns` "0" does too, to compare.
- **Flowers with real petals (2026-12-25).** They were flat dots on a thread, four kinds, all as tall as the grass. A flower is now
  a row of `crops` in `data/plants_visual.ron`, as a vegetable is: petals with a shape, a curl and another colour at their tip, a
  middle with depth, buds and half open ones, leaves on its stem, each kind as tall as it grows. Whole to 3.5 m, plain to 11 m, a dot
  of its colour to 30 m (`flowers_to_m`).
- **A tree's leaves are leaves too (2026-12-25).** Each crown in `data/plants_visual.ron` names the shape of its leaves (`shape`, a row of `leaf_shapes`): an
  apple's is a toothed oval, a fig's cut into lobes. Until then every tree and bush had the same six-cornered leaf. With your eye within 3.2 m of
  its foot they have up to eight pieces and a middle rib that bows, no two alike. Cherries, maples and birches have theirs since 2026-12-27 (`planet_leaf`: a
  shape, a width, and for a maple the seven lobes its leaf is cut into), and a cherry's blossom near you is flowers of five notched petals, where all of
  it was flat triangles 9 cm long. A lavender, a rose or a sage that stands alone is as fine within
  2.4 m (`Finely` in `src/engine/plot_gardens.rs`).
- **What you brush past gives way (2026-12-25).** The flowers of a lawn and the plants of a border lean away from your legs, swing back once
  you are past and stand still again within about a second (`src/engine/brushed.rs`; `brush` in `data/ship/lawns.ron`); a tall one gives less.
  Only yours, and only in your own picture. The blades of the lawns stay as they are: a patch of them is one copy, which only the shader could
  part; and a lavender, a rose or a sage that stands alone does not lean yet.
- **Grass that bows (2026-12-25).** A blade is of as many pieces as its row in `data/ship/lawns.ron` says (`pieces`, where it bent once or not at all
  before): the meadow's within 2.6 m of your eye have four, along one curve that falls over more and more. Reckoned, not measured: 25,000
  triangles more in view in the middle of a meadow, 0.06 ms.
- **A round bed under a tree (2026-12-25).** A ground area on a garden's floor may be a round, `shape: Round((x, z), r)`, in the plan's file: then it is
  a bed heaped on the lawn by a hand's breadth (`Mound` in `crates/humanity-ship/src/gardens.rs`). The lawn goes on under it and its own blades
  close over the edge; what is planted stands on its soil, tall in the middle and low all round. The first is under home 1's apple tree.
- **A bed's plants keep to it (2026-12-25).** `over_cm` in `data/ship/lawns.ron` is how far leaves may hang over a bed's open edge: 10 cm in a border, so
  that a path stays free, 22 under a tree. A plant a little too wide for its place stands a step farther in; one much too wide leaves the place to
  what covers the soil (`under`).
- **Leaves and petals from numbers (2026-12-25).** The operator: "How can we do leaf and flower/petal and plant shapes using simple math?
  ... Then leafs have veins and stuff in them. They're not all perfectly opaque, many are translucent." and "Then instead of blocky leaves, as we get
  close their subsurface division goes up so they look more real." A row of `leaf_shapes` in `data/plants_visual.ron` is about eight numbers:
  where a leaf is widest, how sharp its tip and its foot are, the heart at its foot, the bay in a petal's tip, lobes, teeth, how many ribs leave the
  middle one and how they climb. From them come its outline, along which the blade is built, and one small picture of how thick it is and how its
  face rises between the ribs, for the light through it (`crates/humanity-terrain/src/leaf_shape.rs`). Teeth are only in the picture. Nearer than
  `close_to_m` in `data/ship/lawns.ron`, 2.4 m from your eye to its foot and so two steps ahead of you, a blade has a piece for every 16 mm of its length and width together, 12 at most.
  Farther off it has as many as it takes that no corner of it stands out by a thousandth of the way to your eyes, a dot of a 1,440 line screen (2026-12-27,
  `smooth` in `crates/humanity-terrain/src/crop_mesh.rs`): a hosta's leaf six pieces from 2.4 m on, where it had four.
- **Nothing grows through a raised bed (2026-12-25).** A garden's lawn or meadow is laid under its beds, and a meadow's blades and flowers are
  higher than a bed, so they stood in its soil. The beds near the eye, the neighbours' and those you place, are told to the lawns each frame
  (`lawns::Block`), and where one stands nothing of a lawn is drawn.
- **Borders, planted as a gardener plants them (2026-12-25).** No soil lies bare: one of the kinds, `under`, covers it where a group leaves a place
  open. A border seen from both sides is two halves, back to back. A plant keeps off the wall behind it by all it reaches, so that no flower comes
  out on the other side (2026-12-27). `planted` in a lawn's row names the kinds, how deep in the bed each stands
  (0 its front, 1 its back) and how many: groups of a kind, low in front and tall at the back. A garden plan's area says which side its
  `back` is. Home 1's garden (`lawn_and_beds.ron`) has them along its wall, its walk and the street, sixteen kinds from thyme to hollyhocks,
  a brick walk with an edging from the gate to the door, and an apple tree over ferns, hostas and violets.
  Hollyhocks and not foxgloves, whose deadly leaves are mistaken for comfrey.
- **The strip along every way (2026-12-25).** The metre between a street or a cross path and what stands along it belonged to nobody: the
  ship's own floor showed there a few centimetres lower, bare, and as a black line under every fence and at the foot of the town hall. It is
  laid at the homes' height now, before homes, parks and shared places and round their corners (`plot_gardens::verges`), and planted low
  (`home_verge`). Only what stands near you has it: the far homes' floor is painted.
- **A lawn's edge is clean**: the squares along it have blades that lean over no edge (`AT_THE_EDGE`), so none comes through a wall or lies
  on a path. A mown lawn has a mower's faint `stripes`, and a meadow grass in ear (`ears`).
- **Butterflies and bees by day (2026-12-25)**: `visitors` in the same file says which kinds, how large, between which hours and
  to how many of the flowers near you. Each sits on its flower, flies a round and comes back, over the ground its flower stands
  on (`src/engine/small_life.rs`). Forty at most, by its triangles 0.02 ms; where one is follows from the clock and the flower, so
  nothing is simulated or sent.
- **Petals under a tree in flower (2026-12-25)**: they lie in the grass round its trunk, in its own flowers' colour, and now and then one
  comes down (`src/engine/petals.rs`). Not yet on the paving beside it, whose height the lawns do not know.
- **Left**: a tree's fallen leaves in it, blades that bend under feet, the grass in mirrors
  and camera screens (they show the ground, as no copies are drawn there).
- **A bed is boards round soil (2026-12-25).** Every raised bed was one plain block, olive in the light of the lawns. Near you it is now
  two courses of rough larch 20 cm high nailed to a post in each corner, standing 3 cm over the soil, splashed and a little mossy at
  the foot (`bed_boards` in `data/ship/looks.ron`; `bed_frame` and `boards_mesh` in `src/engine/plot_gardens.rs`). A garden's trained rows
  hang on posts of the same wood, and the beds, trays and fields you place yourself are built so too. From far off a bed is still a box, in the
  boards' colour. 96 triangles a bed, so 4,000 a garden, one draw as before.
- **The crops in the beds have real leaves** (`crates/humanity-terrain/src/crop_mesh.rs`, `crops` in `data/plants_visual.ron`).
  The kitchen garden's beds were drawn with low-polygon models, a lettuce a metre across. Each of the 23 crops that the
  gardens are planned with is now built out of its parts, at a garden plant's own size: stems, vines over the soil,
  leaves that are curved blades or leaflets along a stalk, flowers, fruit. So are 26 more vegetables and herbs people
  plant (onions, cabbages, aubergines, rosemary and so on). Each plant of a bed is its own, turned and
  grown a little otherwise than the next, and what lies on the ground stays on the soil of its bed.
  - *What it may cost*: the same budget as before, 65,536 corners a plot. A lettuce is about 1,400 corners where its
    model had 2,900, and stands fourteen to the square metre; a tomato 5,200, two to the square metre. A garden farther
    off is built plain, with fewer and broader leaves and a quarter of the plants. The time a frame takes is not
    measured yet.
  - *Left*: about a hundred of the 189 plants still have one of three general forms (no garden is planned with any of
    them), and the cereals their models; both could be entries of the same list. Peanut, chard, bok choy, rocket, mint and rosemary have no
    `area_per_plant_m2` in `data/plants.csv`, so a whole plot of them is a single plant.

**The trees have full crowns (2026-12-25).** They were five sticks with a dozen leaves, or a low-polygon apple;
the orchestrator's note on the Commons at noon: "thin small trees". Now:

- **They grow branch by branch** (`src/renderer/tree_garden.rs`),
  two to three metres tall, with leaves of their own size instead of a forest tree's pictures of twigs, flowers while
  they flower and fruit once they bear. Which trees, and how many leaves and fruits, is `crown` in
  `data/plants_visual.ron`: apple, orange, lemon, fig and olive (which had no look at all and was drawn as a herb).
  Banana and palm keep theirs: neither has such a crown.
- **The cherry in blossom is the planet's own tree** (`planet_tree` in the same file, a species of
  `data/vegetation/trees.ron`): the one that stands in the Earth's woods, with its bark and the pictures of its twigs in
  flower, a young one of 6.5 m so that people walk under it. The orchestrator: "ask first what Earth already does well, then connect
  it". Past 14 m it is the same branches without the single leaves and the thin wood, and with fewer and larger pictures of
  twigs, so that a street of them costs no more than a street of fruit trees; its far picture is taken of the same tree. A
  thirsty one sheds its leaves and flowers. **The birch** is the second, a
  slim young one of 8 m: every other tree along the walk across the Fore Green, where the Hub Green has cherries. **The maple** is the
  third: two on every park's lawn, to sit under. An oak is a line in the same file away, and only for soil deeper than the
  deck's 1.2 m. **None of their branches is in the way** of a street, a lamp or a window: a test holds every plan to it.
- **Lavenders, roses, sages and what else is built from its parts** and stands alone is drawn by itself near by, as the trees are: whole within
  6 m, plain past it, three plants of a kind for all of them, each turned its own way. For an afternoon they were part of their garden's one
  mesh, all of them whole. The planted roof of the town hall was 450,000 triangles then, every lamp whose light reached it drew them all for
  its shadows, and the lamps' shadows at home 1's gate went from 4.6 to 6.0 ms. Now 120,000 to 136,000 (counted), each in the shadows of the
  lamps that reach it.
- **Near you each tree is drawn by itself**, whole within 14 m and plain beyond, a leaf in four twice as large;
  farther off it is part of its garden's one mesh, and then a picture, as before. Every one is turned its own way
  and up to 7% taller or shorter, the same at each distance.
- **The town square's planters**: in the middle of each row a cherry in blossom, between the oranges and the apples. On the
  Commons one stands on each side of the walk to the mess hall and in the middle of each long side of the playing field, and
  on a neighbourhood's commons one on each side of its door to Main Street.
- **A leaf has a leaf's shape (2026-12-25).** The operator's picture of that day had "low polygon trees behind a photographed face".
  It was of an older version, with the old crowns; but in the newer ones each leaf was still a triangle, a splinter at eye height. Now it has
  a foot, a widest part and a tip, its halves folded up from the midrib, and its light goes round the crown as well as over the leaf, so
  that a crown is round and not a heap of bright and dark flakes (`shaped`, `OUTLINE`, `ROUND` in `src/renderer/tree_garden.rs`).
- **Their wood grows by a few numbers (2026-12-25; not seen in the game yet).** The operator: "we need to think about the roots,
  stems, trunks, how the branches come off in predictable pattern, things like suckers, and trimming." An apple was a thin straight stem with
  three bare arms and its fruit in the air beside them. Now `wood` in a crown's line says how its kind grows
  (`crates/humanity-terrain/src/tree_wood.rs` reckons the lines, `src/renderer/tree_limbs.rs` draws the bark). Branches come from where
  leaves sat, one after the other round the stem (apple, orange, lemon, fig) or two facing each other (olive); a stem is as thick, across, as
  all together that it carries, so only the trunk's foot is given; apple, olive and fig are pruned to an open middle, orange and lemon keep
  their leader, with the longer limbs below; the foot runs out into its roots, a branch has a collar where it leaves the bark, and the bare
  trunk shows its healed cuts. Leaves sit on this year's shoots and fruit hangs from the shoots' feet on a stalk. An apple flowers as its leaves unfold.
  **For the pruning game** (later): `suckers` and `sprouts` are what a gardener cuts away each winter. No tree aboard has any; with 5 and 8
  the same apple is a neglected one. The planet's own trees grow as before.
- **What it costs, stated before it was built** and not measured yet: 0.7 million triangles at most in an orchard
  set five metres apart, 1.6 ms a frame and their shadows; 3 MB a kind of tree. One of the planet's has 8,600
  triangles at most within 14 m and 3,000 beyond; its leaves are cut out of pictures a pixel at a time, which only a
  measured frame can tell.
- **A banana is a banana (2026-12-25).** It was five sticks with small leaves, and nine gardens are planted with it, the Commons' and the
  parks' among them. Now it is a false stem under twelve great leaves, split along their veins by the wind, with a bunch of green
  fruit on its bent stalk and a purple bud below (`torn` and `Bunch` in `crates/humanity-terrain/src/crop_mesh.rs`, its numbers
  in `crops` of `data/plants_visual.ron`, the dwarf's size from the sources there). The wild garden's palms and dandelions are
  built from their parts too; its four prickly pears still have a model whose joints are round where theirs are flat.

**The bushes are round (2026-12-25).** A raspberry, a gooseberry and a coffee bush were one low-polygon lump with
red berries. Now each has a look of its own, and there are two more to plant for their flowers:

- **A bush is the same tree with little trunk or none** (`bare` in its `wood`), each kind as it is grown: a gooseberry's nine
  branches leave a short leg, a coffee bush keeps its leader with pairs of level branches facing each other, and a raspberry's
  canes come out of the soil side by side. They bear their own fruit; a rose and a lavender flower whenever they are grown.
- **A garden plan may have `borders`**: a line of small plants from one point to another, its kinds in turn. Every
  home's walk from the gate to the door has one on each side, roses with lavender between them.
- **Flower beds along the lawns**, with roses and lavender in them: beside the walks of the Commons' court and round its
  playing field, open in the middle of each side so that people can walk on; and along the street before every
  neighbourhood's commons and park. A plan's `floor` now lies round the areas on it, so no grass grows through them.
- **What it costs, stated before it was built** and not measured yet: 17,000 to 23,000 triangles a bush within 14 m since its leaves have
  a leaf's shape, about 2,500 beyond.

**Flowers at the windows (2026-12-25).** By day a home was a bare wall over its garden. The operator: "fun lively
beautiful and morale boosting". Now a box of flowers hangs under every window that looks out, a tub stands on each side
of every outside door, and the shared places' lamp posts carry a ring of them, 2.5 m up under the lamp:

- **Which flowers is a pick like the roof's** (13.1): one home in fourteen has none, and a person picks their own on the
  Home page, where the drawing of their house shows them. The colours, sizes and numbers are `flowers` in
  `data/homes/finishes.ron`. The box is painted with the house's frames.
- **Where they stand follows from the house's own walls** (`crates/humanity-ship/src/window_flowers.rs`), so a new house has
  them too: never under a roof, among the hens or over the line into the next plot. The town hall, the mall, the commons' halls
  and every neighbourhood's commons have them along their fronts, 40 to 70 m each.
- **Over the edge of a planted roof** (11.11) the same flowers hang, from the low wall round it.
- **They are only seen**: nobody bumps into them, and they need no care. Growing your own in a box is a later thing.
- **What it costs, stated before it was built** and not measured yet: about 1,700 triangles a metre of box, so 5,000 to
  8,000 a home near you and a third of that on the homes that stand as copies, none once their frames are left out; the town
  square's halls, all in view, 0.6 ms. A lamp post's ring is 1,800 to 2,800; there are 48 posts, seven to nine a place.

**Painted walls (2026-12-25).** Six in ten homes are dealt a painted wall, where it was three in seven, half of those in a
bright paint: render painted in coral, lavender, mint, raspberry, sky blue or sunflower. The shared halls were bare wood all
round and have an outside of their own now: their outer walls are marked `part: Walls` in `data/ship/shared_places.ron`, as a
house's are, so the side that looks out wears the place's own finish with painted frames round its doors and windows, and
the rooms stay wood. The town hall is sunflower yellow, the mall coral, the Commons sky blue, the South Commons brick, and
the neighbourhoods' commons barn red. Every one is a word in a text file.

**Somewhere to sit (2026-12-25).** The square was bare paving round a fountain, and the greens had steel benches made for a
refuge. The operator: "fun lively beautiful and morale boosting". Seven new kinds, made here in the way of blender-models.md
and rows of `data/machines/catalog.ron`, so a home can have them too:

| Kind | Where |
|---|---|
| Bench | three round the fountain and one at the reading room's wall; four in the mall's arcade, each with its back to a planter; four along the Commons' green, the flower beds behind them; three before the South Commons' lawn |
| Café table, parasol, café chair | three tables and seven chairs where the square meets Main Street |
| Picnic table | four on the Commons' terrace, in place of the mess hall's tables and the refuge benches; four on the playing field, between its trees |
| Book box | one, by the reading room: take a book, leave a book |
| Market stall | two on the square; six in the Commons' market, in turn with its tables |

- **You sit on them** as on a chair or a couch: three on a bench, four on a picnic table, one on a café chair
  (`data/characters/interactions.ron`). At a picnic table people sit facing out: sitting with your legs under the top takes a
  step over the bench, and there is no movement for that yet.
- **You walk under a parasol**: it is a piece of its own over the table's pole, its lowest edge 1.98 m up.
- **Kept clear**: the way from Main Street to the station's doors and from there to the town hall, the camera's view of the
  fountain, and the floor map's place from x 46.5 on (11.5).
- **A stall is for giving**: nothing has a price. What is on it is only seen for now; the stores hatches between the stalls are where
  food is really handed out.
- **What it costs, stated before it was built** and not measured yet: 2,300 triangles for a chair, about 4,000 for a bench, a table
  or the book box, 12,900 for a stall. On the square 86,000 in all, 0.2 ms a frame; on the Commons 124,000, 0.3 ms with every
  one in view.
- **Left**: the same in the other seven town centres, which stand as copies; the neighbourhoods' commons and parks; people of the
  crew sitting on them through their day (crew with lives); a stall you can really put things on.

**Murals (planned 2026-12-25, built and seen in the game 2026-12-26).** The big bare pieces of wall have paintings. What
draws them is what draws the chalk and the paint on the streets (`crates/humanity-art`), from a file of their own,
`data/art/murals.ron`: one kind of drawing, one way to add your own.

- **Which walls are free** follows from the buildings, as the flowers do (`HomeStructure::bare_walls`,
  `crates/humanity-ship/src/wall_paintings.rs`): a stretch of outside wall 1.8 m wide or more with no opening in it, no wall across it,
  a roof behind it and open ground before it. A home's is its back wall, on its plot's edge, which the garden behind looks at. They
  begin 0.8 m up, so a bench or a tub may stand before one.
- **What is on them**: eight to begin with. Koi among lotus flowers, a sunrise over the hills, whales among the stars, a tree full of
  birds, what grows under the ground, cranes over the mountains, a hummingbird at its flower, a wheel of leaves and suns. Nature, the
  ship's life and patterns that need no language; nobody's likeness, nobody's brand.
- **Who hangs where** is dealt (`hang`): a town's halls choose together, and the same painting hangs as far from its like as there are
  others to hang between; a wall of 24 m takes a row. None hangs behind a flower border (`no_painting_hangs_behind_a_flower_border`). Not quite every second home has one. After four weeks others take their places,
  the halls' all on one day and each home's on its own. Everybody sees the same ones, and nothing is sent.
- **On the wall** each is a sheet cut along its own painted edge, 2 cm before the wall, with a surface: the plaster under the paint and
  where one paint lies over another (`src/engine/wall_art.rs`, material type 30). No shader was added.
- **A home's own wall is its person's**: a pick on the Home page beside the flowers, "no painting" among them. What there is to choose from
  is `wall_art::ids`, the file's own names; `WallArt::pick(plot, id or none)` is the one place that is told (built 2026-12-26), and the
  painting hangs in the middle of the wall where it is the largest (`hang_picked`, which says none where no wall takes it). The page's own
  row is not built yet: your own home has none until then.
- **The budget, before it was built**: a dot every 6 mm, 25 MB of video memory for the eight with their surfaces and smaller copies,
  shared by every wall they hang on; at most 60 in view in 8 draws of 240 triangles each, 0.05 ms of processor time and 0.1 ms of
  graphics time. In the game a frame before the town hall's tree painting took 51.3 ms where Main Street took 51.2 (2026-12-26): too little to
  see in the whole. **Alone** (2026-12-27, the same place with the paintings and without): 31.2 to 31.6 ms of the scene with them and 31.4
  without, so 0.1 to 0.2 ms at most of the graphics card, less than one run differs from the next; and nothing to be seen on the processor.

### 13.8 The ground round you where nothing stands (2027-01-01)

<!-- code: crates/humanity-ship/src/near_ground.rs, src/engine/near_ground.rs, src/engine/surroundings.rs, data/ship/lawns.ron -->

A walk through every place aboard found one cause behind four of its ten worst: the towns still to be built, the homes nobody can have
yet (some 13,000), the herds' pasture and the rows kept free behind the glass front were one flat green underfoot. Two dozen homes
and parks stand as themselves, the nearest to you, and only their gardens had ground and grass. Every other home is a copy on a picture of it
from above, and that picture shows from 15 m off: nearer than that the floor is the ring's own.

- **What is laid now**: the ground of every cell within 92 m of you that does not stand. A home's or a park's as its own garden plan lays it,
  so that its paths, beds and lawns lie where its picture has them. A town's place the same: its square is laid out before its
  halls come. Whatever is left is `pasture`, short grass with daisies, clover and buttercups, in the colours of the ring's own
  floor, so that no edge shows where it ends. And the metre between each of them and its street.
- **As you walk**: each 12 m the thread that makes the next homes ready lays the ground again. Where the same homes stand as before it lays
  the ground alone, which is far less work (game.log, "The ground round you").
- **The budget, before it was built**: some thirty cells of a dozen areas, four vertices each; well under a millisecond to tell, no new
  draw but one for the `pasture` look. The blades count within the lawns' budget (13.7), which is that of a lawn all round you.
- **Not in it**: the trees and crops of a town's place to come, and a board that says what comes there.

**The parks** have a path, benches, a table and things to play on since the same day: pieces of timber (data/homes/woodwork.ron), which a garden's
plan places (`woodwork`). To come: that they stop who walks into them, and that one sits on the benches.

## 14. What this changes elsewhere

Each in its own lane's files, sent through the orchestrator (2026-12-20):

- **The ship generator** (`gen_rules.ron`, `ring_plots.rs`, `ship_gen`, ship-generator.md):
  - the words: "level 0", "the deck below" and "hangar deck" in its comments and doc become
    topside, the underside and the hangar hall;
  - the town centre (section 11.2): General Services' row in `shared_places.ron` became the town
    centre's first cell on 2026-12-22 (rung 6; one place on pair 0, so the generator changed
    nothing). The mall's first cell took pair +1 the same day (p1 stayed, the other homes moved out by
    the generator's own rule). Still asked: a second cell round on a pair that has one;
  - tram stops (section 12.6): a stair cell over each of the 160 stops (in the works strips beside
    every fourth cross path, at pairs 0 and +1 and every fourth pair outward) instead of evenly spread
    (built 2026-12-22, `RingGrid::stop_cells`: the last plot before the path, on the pair's fore
    row);
    a 14 m strip of the middle hangar band (under Street 19) for the round line, its berths 41 m
    (built 2026-12-22, in `data/ways/` since 2026-12-31);
    `rail` respaced to run under every third cross path, 21 lines, Main Street's first (built
    2026-12-22, renamed `trams`);
  - fire walls round the ring along the edges of every hangar band (section 12.5; built 2026-12-22 as
    plain walls, without their doors yet);
  - the hall roads and the lanes along the axis (section 12.9; built 2026-12-22 as parts of the plan:
    their widths, limits and which way each lane runs);
  - freight round the ring in the hangar halls: two pods back to back take 16 m of the works
    strip's 19, so `underside_lane_m`'s lane cannot pass them (dropped 2026-12-22);
  - the pod's place a plot, so the hand flip of section 13 can move it with the lift;
  - a lift up each edge wall at the hub end, from the underside to the spoke lifts' station
    (section 12.7; built 2026-12-22, one beside each spoke lift's foot; gone 2027-01-01 with the lifts to the axis they led to);
  - `plot_look` read by its far-floor bake (rung 3b, section 13.5).
- **[mothership-master-plan.md](mothership-master-plan.md)** (the fleet-design lane): the words in
  1.12, 1.14 and 1.16 ("the deck below"); a dated note in 3.18.8's zone table that the ring's air
  and water plants stand under the town centre and the shaft cells; and the town centre, the trams
  and the hub crossing as this page's proposal.
- **[minimum-home.md](minimum-home.md):** its section 5's spiral stair and "small goods lift" became
  the core of section 4; its per-home basement the home pod in the shared underside; its section
  12's rule "size every line for the largest home the plot can become" became section 5's per-cell
  lines with the big mains in the deck; and the needs scan's corrections are carried into it,
  dated 2026-12-15.
- **[ship-homes-and-logistics.md](ship-homes-and-logistics.md) section 2.9:** the planning rules
  are met as section 11.1 and 12.6 show; its corridor widths give way to section 12.2's.

## 15. The build, in rungs

Each rung leaves the game working, and one works before the grid repeats it (CLAUDE.md, "one
working before many"):

1. **One cell and its core.** The one-person homestead of minimum-home.md rung 2, with the core of
   section 4: the lift as a machine (car, shaft, doors, two stops, the Coriolis push in full
   realism), the spiral stair in its shaft, the trunk shaft with section 5's lines as rows of
   `data/piping/pipe_materials.ron` and the cable registry, and the home pod below. The house and
   the pod rebuild live from their files ([live-building.md](live-building.md)). **Built
   2026-12-18:** the cell, the house round its trunk and the lift's shaft, the home pod with its
   machines and stores, and the lift as a car with its shaft and landing doors, two stops 18 m
   apart at 1.0 m/s (`home_lift` in `data/blueprints/structure_types.ron`; a stop in every zone
   its shaft rises into, `lifts::stops_through`). Not yet: the home's air
   handlers (BUG-549, the bug lane's), the Coriolis push, the spiral stair, the lines as pipe rows.
2. **The deck and the underside under that cell.** The deck as a recipe with real trusses
   (ship-geometry.md rungs 1 to 3), the underside's floor and ceiling, the core as the column, the
   works strip and its yard, the pod's roller door opening onto it.
3. **The grid as data.** **Built 2026-12-18 by the ship generator:** `gen_rules.ron`'s `grid` and
   `shared_cells`, `RingGrid` (the circle closes by construction), the plots placed on its cells
   (`ring_plots.rs`). Not yet: `space_program.toml`'s homestead row (still the 55 x 89 m acre).
4. **Claims.** Claiming a cell claims its core; the lift answers to the holder and the people they
   let in; a household joins neighbouring cells.
5. **A neighbourhood of cells**, with its shared cells (a commons, a stair cell, a ramp cell, a
   park), then the whole ring, unclaimed cells lived in by NPC households.
6. **The town centre** (section 11): its two blocks' plans as data, the square, the town hall and
   the market hall furnished and walked; their rows in `shared_places.ron` by the generator.
   **The first cell: built 2026-12-22** (`town-centre` in `data/ship/shared_places.ron`, 68 x 55 m
   on pair 0, on Main Street). Its fore half is the town hall, one storey of rooms under a roof: the
   foyer with the public counter, the council chamber (130 m2, 60 public seats and the council's
   table), a meeting room (56 m2), a quiet room, the offices, a reading room (192 m2) with its own
   door on Main Street, and General Services as its fore end, its hall, barracks and medbay where
   they stood before, so the public respawner has not moved. Its aft half is the square, 34 x 55 m,
   open its whole length on Main Street and on the next street, with nine lamps and six fruit trees,
   each in a planter whose wall is a seat. Its rooms, like the mall's, are lit by large panels about
   6 m apart (`hall_panel`), on the ship's power. The furniture is rows of `data/machines/ship.ron`; the
   trees are a garden plan like a plot's (`data/homes/gardens/town_square.ron`, whose `place` names
   the town centre), drawn near, far and as pictures by the same path, its soil raised to the
   planters' rims (a ground area's `height`). The same plan lays its paving: pale slabs, and since 2026-12-25 bands
   of a browner stone a slab wide between the planters and round each, so that the square shows its measure from
   across it, where the joints are too fine to see.
   **The mall's first cell: built 2026-12-22** (`mall` in the same file, 68 x 55 m on pair +1, across
   the middle street from the square; the homes that stood there moved out by the generator's rule).
   A walk 8 m wide runs round the ring between two blocks, open at both ends, with five lemon trees
   down its middle in planters whose walls are seats. On the square's side: a cafe on the corner of
   Main Street, three shops 6 x 18 m, and the food hall (1,110 m2, 120 seats of section 11.3's 500,
   open to the band roof). On the other: three shops, the provisions market (888 m2) and the service
   yard behind them. One storey for now; the shops' second is section 11.3's.
   Still to do: the clinic, the sports hall, the hall for 1,000, the hearing room and the full
   library, in the cells farther round; the mall's second storey and its next cells.
7. **The ways** (section 12), each built and walked before the next: a stair cell with its public
   stair and two lifts; a ramp cell's helix; one along line with one tram and its stops; the round
   line; the hub crossing to the other ring; one hall road and one lane along the axis, driven,
   with their doors through the fire walls; a mech built in a berth and walked to another, then a
   route from one home's berth to another's with a crew driver (sections 12.9 to 12.11).
   **The first public stair and lifts: built 2026-12-22**, from the town centre's square down to the
   central station (section 12.6): six flights of 17 risers with a landing every 3 m, and two lifts
   at 1.6 m/s, 18 m in all, under a glass head on the square. Not yet: the stair's
   pressurized fire enclosure (its walls stand, no fan or fire door does).
   **The first tram: built 2026-12-23** (section 12.6), one car under Main Street between the glass
   front, the town centre and the hub end.
8. **Homes that differ** (section 13.6's seven rungs).
9. **Real plants on the topside: built next, ahead of rungs 2 to 8** (the operator, 2026-12-20:
   "I'm most interested in the homestead design and getting the drum populated with all of the stuff
   so it's more visually interesting. We could also get orchards planted so it's not just glass.
   Might as well make the greenery area actually have plants."). Section 13.6's third rung, the
   garden plans, comes first: the start garden as a plan in `data/homes/gardens/` (minimum-home.md's
   dwarf fig, citrus and banana, with kitchen beds), drawn on every plot from that plan, the near
   plots in full and the farther ones at the far level, through the plots' garden drawing
   (`src/engine/plot_gardens.rs`, the neighbours' garden drawing renamed 2026-12-20). Then the parks and verges planted (a request to the
   generator). Then the trees drawn as the forest's procedural trees, as cards far away
   ([procedural-trees.md](procedural-trees.md)). The proof is a rig picture of a planted plot and
   street at noon.
   **The garden plans: built 2026-12-20.** `data/homes/gardens/` holds the garden plans
   (`crates/humanity-ship/src/gardens.rs`): blocks of catalog beds sown in turn and trees and bushes
   standing alone, one line each. The homestead's kitchen garden and orchard plants 56 grow beds, 15
   trees (dwarf figs, oranges, lemons, bananas) and six raspberries along the street; the park's
   (`data/homes/shipped/park.ron`, a community orchard round an open lawn with two blocks of
   allotments) and the commons' (`data/homes/shipped/commons.ron`, a green of fruit trees and kitchen
   beds before its hall) stand where the generator places their cells (below), their doors on Main
   Street.
   Every plot nobody gardens draws its plan, the player's own until they place a soil bed in its
   garden, one merged mesh a garden and a level, two draws a plot (since the variety rung a plot
   draws the garden it was dealt, 13.1). The fig and the banana got
   recipes in `data/plants_visual.ron`. Proof: the `home-garden-noon` vantage (rig picture
   2026-12-20). Its frame costs were taken while other lanes compiled, so they are no reading: the
   scene pass 21.1 ms looking across the planted garden against 18.3 ms at `home-overview-noon` in
   the same boot; a clean measure waits for a quiet machine.
   **The ground: built 2026-12-20.** The plants stood on the design's own floor, white-grey steel,
   so a garden read as a pavement (the orchestrator, from the rig picture). A plan's `ground` names
   areas of the design's floor, each in a look of `data/ship/looks.ron` (`soil_on_steel_deck` then, lawns, meadows and flower beds since 13.7; grass
   and soil), allowed only over the design's open gardens (room type `garden`). Every planted plot's
   ground, the player's own included, is drawn at every distance as one mesh a look, a centimetre
   over the floor, its texture in ship metres so the patches do not repeat plot by plot
   (`plot_gardens::ground_meshes`). Looks of its own for a garden (a bed's tilled soil, a mown lawn,
   a gravel walk) are rows to add to looks.ron, the ship generator's file.
   **The hens' run: 2026-12-22.** It still stood on that bare floor. An area may now lie in an
   animals' run too (room type `ranch`), and the five homestead gardens lay straw over scratched
   earth there (`straw_and_earth`, patches of 1.5 m).
   **The hand-offs dissolve: built 2026-12-21.** The near level swapped for the far at 30 m and
   the far vanished at 72 m in one frame (the fidelity review of 2026-12-20). Over the last 12% of
   each reach the outgoing level dissolves out and the incoming one in, the two splitting the screen
   pixel by pixel through the Bayer threshold (`plot_gardens::levels_at`, `humanity_ship::gardens::FADE_SHARE`), so a plot
   is never drawn twice over nor thinned; the beds fade with the far level only.
   **The parks and commons on the ring: built 2026-12-20.** A shared cell whose kind names a design
   (`gen_rules.ron`'s `shared_cells`, `design`) and that falls across Main Street from the drawn
   homes, in the last column round on their rows, stands as a plot of that design's kind
   (`ring_plots.rs`). Its id says its kind and row (`park-r23`). It has no pod and nobody can claim
   it: no start offers its kind. Its front walk crosses a 1 m verge on Main Street's far side, and
   since 2026-12-22 anyone walks into it from Main Street along its whole 34 m (it was shut as a
   neighbour's home is until then: `ShipStructure::plots_walked_onto`). On the
   steel ship those are four parks, on rows 23, 31, 39 and 47; no commons falls there. They are
   drawn and planted as the neighbours' homes are, through the same garden drawing.
   **The far gardens' trees: built 2026-12-21.** Past 72 m every garden stood bare, so from any
   home ten of the other eleven homes' gardens were ground and nothing on it. Now each garden's trees and
   bushes go on past the far level as pictures of themselves out to 600 m, the impostors
   ([plant-impostors.md](plant-impostors.md) rung 1): one picture a plant and growth, taken from 64
   directions, drawn one quad a tree in one draw and lit live, the far mesh dissolving into them
   over its last 12% (`plot_gardens::levels_at`, `Level::Picture`); the beds' boxes go on to 600 m
   with them. Settings > Graphics > Far gardens turns them off, and the `impostors` pin is the red
   twin.
   Still to do: the verges planted, the beds' tall crops past 72 m
   ([plant-impostors.md](plant-impostors.md) rung 2), the gardens past 600 m (rung 3b), and the
   trees as procedural trees (done near you 2026-12-25, a real banana form among them: 13.7).

## 16. Open questions for the operator

Each has a recommendation; the work goes ahead on the recommendation until he says otherwise.

1. **How tall is the underside?** 8, 13 or 21 m clear. *Recommended: 13 m* (section 7).
2. **How big is a cell?** **Decided 2026-12-19: 34 x 55 m, with a 55 x 55 m hangar on the
   underside** (the note at the top).
3. **Where is 1 g?** **Closed on the steel ship** (section 7): the underside is 0.8% heavier than
   topside, so 1 g is where people live.
4. **How are walkers built?** Stocky (a 100 t walker about 12.6 m tall walks the 13 m underside
   upright) or tall (16 to 21 m, moving below only kneeling, carried, or through high bays). No real
   walking machine heavier than about 7 t exists, so both are judgement. *Recommended: stocky for
   the classes that work below; tall ones as showpieces in high bays.*
5. **Lines per cell, or every trunk sized for the acre?** *Recommended: per cell* (section 5).
6. **How wide are the boulevards?** **Overtaken 2026-12-19:** the hangar halls round the ring take
   the craft, and the freight lanes along the axis run under the cross paths (section 10.2).
7. **Where does the home pod go?** *Recommended: on the floor*, where freight rolls in and the lift
   lands. Built that way 2026-12-18.
8. **Trams under the floor or on it?** *Recommended: under* (section 12.6): topside stays quiet and
   step-free, and an avenue of tram lines topside does not close round the ring.
9. **One town centre a ring, at its middle on Main Street?** **Answered 2026-12-23: the first stands there, and seven more round the ring** (11.5). A neighbourhood commons stays within 5 minutes of every home.
10. **Does a new owner keep the house the seed made?** *Recommended: yes*, as moving into a real
    house does; they change it from there (section 13.2).
11. **May the homes' cores be the underside's firefighting shafts?** Built to the firefighting-lift
    standard with a fire main in each trunk, they put every point of the underside within about
    55 m of one; standing alone, the shafts would number about 5,300 a ring. *Recommended: yes*,
    checked in a fire engineering pass (section 12.5).
12. **How short must the far side's trip to the town centre be?** **Answered 2026-12-23: eight centres a ring** (11.5), which
    bring the longest to 19 minutes by tram, and bicycles and cabs, which bring it to 8 (12.12). As it was asked: about 37 minutes from the
    farthest home, 22 on average. A second centre half a ring round makes it about 29; the round
    line at its 10 m/s ceiling saves about 5. *Recommended: neither yet*; one centre, then
    measure in play (section 12.8).
13. **Driving on the topside, and mechs there?** The roads are on the underside (section 12.9),
    where the freight already moves and the 13 m overhead takes a walking mech. *Recommended:* no
    through roads topside; carts and small cars on the streets at walking pace, never above
    25 km/h (the spin's limit round the ring), and no mech topside, since its homes, gardens and
    6 m streets are not built for an 8 t walker. Anyone who wants to drive takes a ramp cell's
    helix down to the hall roads.
14. **Open green along the streets, with no street fence?** **Decided and built 2026-12-22: yes**
    (his "Agreed." to the recommendation below). On 2026-11-13, for the row houses'
    shared green (deleted 2026-12-11), he chose no fences by default: "I kinda prefer the open green
    area and then players that want a wall/fence can add one?" (section 17.6). The homestead stood
    behind a 0.9 m street fence until then, and 13.1 picks a fence per plot with "none" as
    one option. *Recommended: open green, as he chose then*: the garden's street side open, its line
    marked on the ground, and a street fence only as the owner's own pick (13.2). The garden's 2 m
    fence to the grass and the run's 2 m fence stay for the hens, and the grass keeps a fence where
    it meets the street while hens forage it. Built so on both sides that can meet a street, the
    second being Main Street's end; the 0.9 m fence toward the plot behind stays. The metre of
    verge between a garden and its own street is open ground with it (`ship_structure::OpenGround`):
    walked over anywhere along the garden, the front walk a path on it with no gate. Until an owner's
    pick is a choice of the recipe (13.2), a fence on the line is one they build: the 1 m and 1.8 m
    fences of `data/blueprints/basic.ron`, which snap onto it. **Since 2026-12-31 no side has a fence** (section 17.6): the grass's,
    the one toward the plot behind and the one between garden and grass are gone, and a fence is a choice of the owner's. Between garden
    and grass the same strip lies in the ground, a wall 3 cm high that parts them as rooms (`divides` in `home_structure.rs`) and stops nobody.
15. **Does the barracks stand on the street or below it?** **Answered 2026-12-23: below**, under each full-size town centre, beside the
    visitors' hangar (11.7, 11.8). It takes no plot, so every plot stays a home. The price is daylight and half the garden.
16. **How many town centres a ring?** **Decided 2026-12-23: eight** (11.5). Offered two or seven, he said: "Let's do 8. That way the drum divides evenly easily." So the ring
    gets 64 cross paths (section 8).

## 17. Decisions carried over from the earlier home docs (folded 2026-12-20)

On 2026-12-20 six earlier home design docs were folded into this page and deleted. Below they go by
these names: the homestead plan (`homestead.md`, the acre's house, drafted 2026-07-25), the player
home plan (`player-home.md`, the acre partitioned into rooms, 2026-09-19), the upper floor plan
(`homestead-upper-floor.md`, the acre's upper floor, 2026-10-20), the home design plan
(`home-design.md`, one home, one surface, 2026-06-23), the room program (`home-room-program.md`,
which rooms a home needs, and the row houses, 2026-11-13) and the one-person design
(`homestead-solo-design.md`, one person's closed loop, 2026-07-01). Code comments and other docs
name them the same way and point here. Every quote of the operator in them is below, word for word, with its date, what it decided and whether
it still holds for the one-person homestead on the steel ship (this page and
[minimum-home.md](minimum-home.md)) or what overtook it. Two stand elsewhere, with a pointer here:
the music budget (17.8) and where the character-select avatar stands (17.4). Each of the six can
still be read from git at aed38bf02 (main, 2026-12-20), for example
`git show aed38bf02:docs/design/homestead.md`.

What they built and still runs is documented beside its code:

| Built | Documented in |
|---|---|
| Rooms named by the zone over their centre, a zone's `room_type` joining `data/rooms.ron` (the homestead plan's room identity) | [home-and-ship-structure.md](home-and-ship-structure.md) section 2.5 |
| Storeys made from floor slabs, a guard that does not split a room, the space over a lid that is no room, a glass lid nobody stands on (the upper floor plan) | home-and-ship-structure.md section 2.4; the [stairs and guards finding](../reference/findings/2026-10-20-stairs-guards-and-headroom.md) |
| World entry at the home's authored `spawn`; the character-select avatar in the room that changes clothes (the player home plan) | home-and-ship-structure.md sections 2.3 and 2.5 |
| A fixture's daily water as the household's use of its kind (`household_use`); one heater warming the air it stands in (BUG-155) | [home-machines.md](home-machines.md) |
| The bedroom's mirror as a real mirror, the Profile screen beside it (2026-11-21) | [mirrors.md](mirrors.md), [in-world-screens.md](in-world-screens.md) section 6 |
| A machine's model drawn at its declared height (v0.1324) | [model-inspector.md](model-inspector.md) |
| Open shell spans, and fences that snap to your own plot line | home-and-ship-structure.md sections 2.3 and 2.6 |
| Neighbours' rooms lit and gardens planted in the open view (2026-11-14) | [room-gi.md](room-gi.md); 17.6 |
| The layout checks (`a_draft_passes_every_check`) and the drawings (`scripts/draw-homes.js`) | minimum-home.md section 15, rung 2 |

### 17.1 What the home is for

- **Recorded 2026-07-25** (the homestead plan, the request it was drafted from): "We need to get walls
  properly placed, plumbing, electrical, decorations, furniture, etc. for all the different rooms of
  the house... a fully fledged homestead with walls, doors, windows, rooms, lighting, rugs, chairs,
  tables, desks, tools, machines, etc." It decided the acre's house as data: walls and openings,
  plumbing fixtures, circuits, lights and furniture (built v0.1023 to v0.1028). **Still holds** as
  the aim for the one-person house: everything it needs is listed with its size and placed
  (section 2; minimum-home.md sections 5.1 and 7). The acre it was built in was deleted on
  2026-12-18.
- **2026-07-01** (the one-person design): "designing a fully fledged self-sustaining homestead
  including all the machines, furniture, walls, etc... People need to see the bare minimum for 100%
  self-sufficiency so they understand the importance of all supporting civilizational
  infrastructure" It decided the one-person closed-loop home (`data/machines/home_solo.ron`, the
  acre's) and the Home page's "What one home cannot close" panel (17.7). **Still holds**:
  minimum-home.md is that bare minimum on the ship, loop by loop (sections 3 and 7), and the panel
  ships.
- **2026-09-19** (the player home plan, his brief): "feel free to redesign the whole initial player home
  to better utilize the full space we have. You can base it on the fibonacci sequence or you can
  figure out something better. When we make a great player home then we can mirror that to all the
  NPC homes so they're aesthetically pleasing should the player enter one for whatever reason." It
  decided the acre's partition into 23 rooms, and the reuse. **The reuse still holds**, in its
  2026-12-20 form: one homestead design copied to every plot, then variety (section 13). The acre
  went on 2026-12-18.
- **2026-09-19** (the player home plan, his verdict on the home before): "we have a kinda crappy player
  home that's poorly designed arranged as we've just been using the giant empty room as a tech demo
  area." It retired the open hall used as a demo floor. **Closed**; its lesson is minimum-home.md
  section 2's (variants multiplied before one home worked).
- **2026-06-23, probably his words** (the home design plan quotes them without a name; the arc they
  began was operator-directed): "fully enclosed homestead in a steel spaceship". It decided the
  ship as the home's wrapper: an Earth homestead's systems, the ship only a sealed envelope and a
  hull to anchor to. **Overtaken** by minimum-home.md section 2 (an Earth homestead inside a
  spaceship is what was wrong) and section 14 (what the ship provides): the home is built for the
  ship, its power, water and coolant coming up the trunk (section 5). The steel ship is still the
  enclosure (master plan 1.14).

### 17.2 The plot, the proportions, and the old homes deleted

- **2026-09-19** (the player home plan): "1 acre or whatever it is for that specific ship design". It
  decided that the home's size follows the ship's design: the 55 x 89 m acre. **Overtaken**
  2026-12-19 by the 34 x 55 m plot on the steel ship (the note at the top); the acre comes back only
  as a spiral grown to it (minimum-home.md section 8).
- **2026-09-19** (the player home plan, on his earlier Fibonacci work): "mostly just me trying to figure
  out how to lay things out and scale things. Not like a fixed all players or ships follow this
  rule." It decided that Fibonacci is a tool, not a rule. **Still holds**: minimum-home.md lays the
  studio on the spiral at his 2026-12-11 asking, and this page sizes the plot and its rows from the
  needs (sections 2 and 8).
- **2026-11-13** (the room program, redirecting the Fibonacci-square homestead): "What if we
  instead go the route of figuring out which rooms we actually need. Like they're unique enough to
  justify their own room. Like the kitchen or bedroom." It decided that a room earns its walls by a
  function its neighbours cannot share (services, separation or a threshold). **Overtaken**
  2026-12-11 by "Let's not focus on different rooms. Let's just have a single studio"
  (minimum-home.md, his quote 2): the house is one studio of squares A to E (section 3).
- **2026-12-11** (the room program): "Let's go through and delete the old stuff. Since the
  design is just placeholder." It decided that the six draft homes and Row Street go. **Done**
  2026-12-12 (minimum-home.md section 15, rung 0).
- **2026-12-18** (the player home plan, the ship generator's goal 3): "Yes, delete them" It decided that
  the 55 x 89 m acre and its starts go. **Done** the same day
  ([ship-generator.md](ship-generator.md) section 9).

### 17.3 Rooms and the household

- **2026-11-13** (the room program, his answer 1, the household a homestead is drawn for): "Let's
  do 5 people with four bedrooms. That's akin the household I grew up with 2 parents and 3 kids (one
  being me)." It decided the household homestead's draft: a double and three singles.
  **Overtaken**: the draft went on 2026-12-12; a plot is one person's, and a family joins plots,
  each keeping its own lift (sections 9 and 13.4).
- **2026-11-13** (his answer 3, one person's living room, kitchen and dining): "Make them one room."
  **Still holds**, merged further: living, kitchen and bed are square E, one room (section 3;
  minimum-home.md section 5.1).
- **2026-11-13** (the row house's bedrooms, left open): "For my real home I've had 1 master bedroom
  for my parents and 1 bedroom per kid with 3 kids. I'm not really sure what to pick."
  **Overtaken** with the row houses (deleted 2026-12-11).
- **2026-11-13** (many designs for many kinds of household, decided): "Makes sense to include
  multiple designs. Not everyone is a family of 5. Maybe there's a group of couples living in one
  house. Could be just a bunch of single people. Like maybe a group of friends pick a house to
  share." It decided houses in several layouts: for four, for five, for couples sharing (several
  double bedrooms, each with its own washroom, one shared kitchen and living room) and for friends
  sharing (several single bedrooms round a shared kitchen and living room). **Still holds** in
  direction: more designs (13.3) and families (13.4) come after one homestead works
  (minimum-home.md section 15, rung 5). On the grid a shared house spans joined plots, each plot
  keeping its own lift and lines (section 9).
- **2026-11-06** (the room program, from his answer to the master plan's question 4, 1.1): "we
  still want to allow multiple stories so that we can get multiple floors working" It kept an upper
  floor in the household homestead. **Holds for the engine** (storeys from floor slabs,
  home-and-ship-structure.md section 2.4); the house itself is one storey (decided 2026-12-15,
  section 1), and the tower house of 13.3 (built 2026-12-22) is the first design to use a second storey
  again.
- **2026-11-13** (his answer 2, where the upstairs goes): "Plumbing in one stack makes sense. Let's
  do it over the quiet wing." **The quiet wing is overtaken** (one storey). **The one stack carries
  over** to any design of two storeys, the tower house first: its wet rooms stand one over the
  other on one drain stack, since the core brings each home one 3 in stack (section 5).

### 17.4 Screens, the mirror and the wardrobe

- **2026-09-19** (the player home plan, the brief's words): "corridor of identical monitors" It decided
  that a screen goes where a person would already be standing when they want that thing, and a room
  that needs none gets none. **Still holds**: [the-mothership.md](the-mothership.md) ("Every page
  wants a place") and in-world-screens.md; the command center is the one deliberate exception
  (next).
- **2026-11-21** (the player home plan): "We can treat the bedroom as the battlestation/command center for
  one player. So, we can setup multiple TVs to cover all the game menu pages." It put every game page
  on one room's walls (built in the acre's bedroom on 2026-11-27). **Still holds, moved**: the
  command center wraps the trunk, squares B and C, with every page on ten 36-inch screens
  (minimum-home.md's status; in-world-screens.md section 6).
- **2026-09-19** (the player home plan, his standard for screens): "the player bedroom could have like a
  standing mirror like display that also doubles as a touchscreen for changing character
  appearance." It decided the walk-up look editor, read from the room's actions: a room offering
  `customize_appearance` is a mirror, one offering `change_outfit` a wardrobe. **Still holds**: since
  2026-11-21 the mirror is a real one with the Profile screen beside it (mirrors.md); in the
  homestead the look editor is the wet corner's mirror and the wardrobe is the studio's
  (`data/rooms.ron`'s "wetroom" and "studio"). The character-select avatar stands in the room
  offering `change_outfit`: home-and-ship-structure.md section 2.5.
- **2026-09-19** (the player home plan, looking at the study): "Can we make the TVs larger? The one in the
  library is tiny and kinda on the floor. It's hard to read and access." It decided larger screens
  at the same pixel size, so the page reads bigger (v0.1324: a wall screen 1.8 x 1.05 m, a desk
  monitor 0.9 x 0.54 m). **Still holds** as data: a screen's size is its catalog row
  (in-world-screens.md section 6), the command center's 36 inches among them.
- **2026-09-19** (the player home plan, walking into his own bedroom): "Seems like either all the
  furniture is small or I'm just really big." It decided that a model is drawn at the height its
  data declares, scaled uniformly (v0.1324). **Still holds**, held by
  `every_modelled_machine_in_the_home_is_drawn_at_its_declared_height` (`src/assets/mod.rs`;
  model-inspector.md).

### 17.5 The garden, the animals and the vehicles

- **2026-11-13** (the room program, his answer 4, bees on every homestead): "Each homestead gets
  its own hive." **Still holds**: the hive stands with the temperate orchard (minimum-home.md
  section 11; section 15, rung 4).
- **2026-11-13** (his answer 5, the vehicle bay: two vehicles for a household, one for one person,
  bigger craft in the hangar): "Works for me." **Overtaken** 2026-12-19 by the 55 x 55 m hangar under
  each pair of facing homes (sections 7 and 12.10): no vehicle bay stands on the plot.
- **2026-11-13** (his answer 6, the lit greenhouse for the staple diet, soil beds in the orchard for
  variety and fodder): "Agreed." **Still holds, in the ship's shape**: the staples grow in the lit
  greenhouses, one per climate (minimum-home.md section 6); variety comes from the garden square's
  plan, an orchard or a kitchen garden among them (13.1; section 15's rung 9 plants orchards
  first); the fodder is the hens' grain in the open grass, or a delivery (sections 2 and 3).

### 17.6 Neighbours, streets and fences

- **2026-11-13** (the room program, his answer 7, the denser homes next): "Let's start with row
  house." It made the row house the next design (four layouts on Row Street, built that day).
  **Overtaken**: deleted 2026-12-11 with the draft homes; row houses come later as designs grown
  from the homestead (minimum-home.md section 15, rung 5).
- **2026-11-13** (the row house's frontage, 5.5 m): "Sounds reasonable. Let's go with your rec."
  **Overtaken** with the row houses.
- **2026-11-13** (where the terraces go): "Let's go with a street of their own for now."
  **Overtaken**: on the grid every row pair has its own street (section 8), and a row house would be
  a design on plots (13.3).
- **2026-11-13** (the yard fence, left open): "I'm mixed. Is the fence mostly just to keep the area
  looking more open instead of just a steel box?" Answered then: yes, for light, openness and
  neighbours who can talk over it. Settled by his next answer.
- **2026-11-13** (no fences by default, decided): "What about the option for shorter fences? ... A
  short fence that shows the boundary but, doesn't really obstruct view. There could even be people
  that don't want a fence separating them." and "I kinda prefer the open green area and then players
  that want a wall/fence can add one?" It decided the row houses' yards as one open green, each
  plot's line marked on the ground, and a fence or wall of the height they choose on a resident's
  own line (built: the 1 m and 1.8 m fences of `data/blueprints/basic.ron`, a wall that snaps onto
  your plot line). **Decided for the row houses**, deleted 2026-12-11. The homestead has
  2 m fences for the hens (section 12.2; `data/homes/homestead.ron`'s
  header: the run's fence keeps them in, and the garden's fence to the grass keeps them off the
  seedbeds), and 13.1 picks a street fence per plot with "none" among the options. **The
  grid's streets are open green too since 2026-12-22** (open question 14): the garden's line is a strip
  in the ground on the street and on Main Street, only the grass the hens forage is still fenced
  there, and the raspberries that grew along the fence stand on posts and wires of their own
  (`TrainedRow` in `crates/humanity-ship/src/gardens.rs`).
- **2026-12-31** (no fences between homes at all): "I can't hop fences. At this point they mostly just seem like a waste on
  a ship where everyone is united in peaceful harmony." So a garden is for everybody to walk through and the house alone is
  shut to those who were not let in: `crates/humanity-ship/src/indoors.rs` says where a home's house stands (its rooms, its
  greenhouses, the hens' run), for the server's rule and the game's. The line between two places is open to the walk wherever neither side
  marks it with more than a step (`NeighbourView::garden_lines`), and so is the metre of ground along the gardens from home to home (`garden_edge.rs`).
  The homes that stand round you have solid walls, and outside doors that open to you once you were let in
  (`NeighbourView::house_doors`). Taking, harvesting and building stay the household's. What keeps animals in stays, with its gates,
  and so does every rail where somebody could fall. Whoever wants a fence has one put up on the page Home
  (`src/gui/pages/home_outside.rs`); it is part of their own home, so those they let in see it and a stranger, who is
  shown the plain house of that plot, does not. The berries stand in short rows with a way through between them.
  A cell with nothing built on it yet (the rows kept free, and where a stair, a ramp or an air shaft will come up) is an open meadow
  since 2027-01-01 (`bare_design` in `data/ship/gen_rules.ron`, `data/homes/shipped/meadow.ron`), so nobody is stopped by a line they cannot
  see; the stream takes its row over when it is built.
- **His performance note, the same day** (no quote; the room program gave it in its own words):
  an open view shows every neighbour's garden, so gardens past the near range draw through the
  instanced, levelled vegetation path, never one draw per plant. **Still holds**, built 2026-11-14
  (`src/engine/plot_gardens.rs`, then `neighbour_gardens.rs`: a design's yard baked once a level and drawn at every plot of
  that design near the eye, a draw a mesh a plot whatever the plant count); section 15's rung 9
  plants every plot through it.

### 17.7 Building and checking a home

No quote of the operator; each kept with its source:

- **The test for done** (the home design plan, 2026-06-23, the doc's words): "an AI-authored home opens in
  the construction editor, a player can move a room / add a tank / reroute a pipe, hit Save, and it
  round-trips losslessly." **Still holds**, the test of the studio editor (minimum-home.md section
  15, rung 3). Built so far: machines placed in the editor (v0.519), positions measured from the
  trunk (rung 1), and a home built in the editor kept in the player's save (section 13).
- **The AI designs through the player's surface** (the home design plan): the home-design actions
  `place_room`, `place_machine`, `connect`, `place_opening` and `set_material` join the in-app action
  registry ([in-app-ops.md](in-app-ops.md)), so the AI does only what a player's buttons do and no
  path is the AI's alone. **Still holds** (CLAUDE.md's GUI-first rule); not built: the studio
  editor's work (rung 3).
- **The buildability check** (the home design plan): a design passes when its power balances over a day,
  its water closes, its structure holds, its materials are accounted for and its atmosphere seals.
  **Still holds** as the target. Built: the power half, `MachineHome::buildability_report`'s power
  source, energy balance, wiring, conduits, data links and power circuit; water and air are the
  closed-loop test's ([closed-loop-test.md](closed-loop-test.md)) and rung 3's loop panel; the
  structure is the structural solver's ([construction-architecture.md](construction-architecture.md));
  the materials check is not built.
- **A fixture for each use, and the house's own hot water** (the homestead plan's section 5.2, v0.1027).
  **Still holds**: `data/machines/home_cell.ron` places the kitchen sink, the basin, the shower, the
  urine-diverting toilet and the washer, each drawing the household's use of its kind. The water
  heater, the house's one source of hot water (section 5: "heated in the house"), is defined there
  but not placed yet. The septic tank went with the Earth-only machines (minimum-home.md section
  15, rung 2).
- **What one home cannot close** (the one-person design's section 8, 2026-07-01), the lesson of his
  words in 17.1: one person can close energy, water, air, nutrients and nearly all food, but not
  electronics, metal from ore at scale, medicine, the renewal of equipment or the raw chemistry the
  loops assume; those are what community and trade are for. **Still holds**: the Home page's panel,
  from `data/self_sufficiency/cannot_close.ron`, which holds the categories. On the steel ship two
  read differently: chips come from the ship's fab or stores, and the home's refinery and printers
  make metal parts from rock at home scale (minimum-home.md section 8), so what one home cannot do
  is mine and smelt at scale. The panel's metal entry should be checked against that.

### 17.8 The music budget

- **2026-11-13** (the room program, on the full-length instrument packs, estimated at 3 to
  6 GB): "That's plenty small. I'd be willing to put 20GB to procedural music instruments." A music
  decision, not a home one: it stands in [music.md](music.md), "The operator on electro swing
  (2026-11-13, after v0.1558.0)".

### 17.9 Decisions whose standing was unsure, settled here

Each from the current docs and code:

1. **No fences by default** (17.6): decided for the row houses, and for the grid's streets by open
   question 14 (2026-12-22).
2. **The words "command deck" and "battlestation"** (the homestead plan): "command deck" is the ship's
   bridge (`docs/game/humanity_one.md`) and never the home, which **still holds**. "Battlestation"
   was kept for a device role, the operator's PC ([device-mesh.md](device-mesh.md)); his own words
   of 2026-11-21 (17.4) call the command center that too, so the rule that it names no room is
   **overtaken**. The home's place is the command center, the word this page, minimum-home.md and
   in-world-screens.md use.
3. **One rule for every door** (the player home plan: up to 1.2 m a hinged leaf, wider a pocket door
   2.4 m tall): **not carried**. No code enforces it, and the homestead chooses each door for its
   place: 1.2 m sliding doors in the greenhouses' glass, a 0.8 m slider at the wet corner, hinged
   doors of 0.9 to 1.0 m elsewhere (`data/homes/homestead.ron`).
4. **Equal wall thickness at every shared corner** (the homestead plan, to sidestep the corner seam):
   **not carried**. The homestead's walls take their material's thickness, 0.05 to 0.15 m; the seam
   is [wall-corners.md](wall-corners.md)'s, still deferred (checked 2026-12-16).
5. **Steel first, wood where it earns it** (the home design plan, his framing of 2026-06-23 as the arc
   records it): **holds for the ship's structure**, the hull, the deck and its columns in steel
   (master plan 1.14; [ship-geometry.md](ship-geometry.md)). The house's cladding is a per-plot
   choice (13.1): timber, lime render, brick slips, steel or cob.
6. **A dated finding of room minimums and fire rules per country before any design is called "to
   code"** (the room program's section 6): **still holds**, not written yet. The house is checked
   against England's space standard alone (section 3), and the underside's exits against the US
   building code (section 12.5).
7. **A roof nobody walks on** (the upper floor plan, for the acre's lids): **holds by default**.
   Nothing leads onto the house's roof (the core's stair goes down, not up) and no roof terrace is
   planned; a design that adds one takes the 2026-10-20 finding's guard wherever a walkable edge
   drops more than 600 mm.
8. **Plumbing in one stack** (his answer 2, 17.3): **carried** to designs of two storeys.
9. **A WC on the entrance storey** (the upper floor plan, England's Approved Document M,
   1.17(a)): **carried** to designs of two storeys, the tower house first: its wet corner stays on
   the storey with the front door.
10. **A label on an opening, and a door-aware room graph** (the player home plan's proposals): **kept as
    proposals**, not needed by the homestead. `Opening` has no label yet (`home_structure.rs`); the
    walk through doors exists as the layout checks' reach check (`reach_problems`,
    `home_program_tests.rs`).
11. **The eight-material walls as a teaching exhibit** (the homestead plan; decided again in the master
    plan's 1.1, question 7, "Let's try it.", 2026-11-06): **still decided, not built on the
    generated ship**. The walls went with the hand-made ship on 2026-12-18; the exhibit room belongs
    in a neighbourhood commons (section 11) when the commons are built (section 15, rung 5).

### 17.10 Overtaken, and not carried

The rest of the six docs planned the acre (deleted 2026-12-18) or the draft homes (deleted
2026-12-12), and went with them:

- **The homestead plan**: the house in a corner of the 55 x 89 m glass bay, its twelve rooms, the screens
  den, its circuits (`cu_awg14` to `cu_awg10`; the trunk's 100 A feed now, section 5), furniture as
  machines of category "Furniture" (one catalog with separate machine and furniture kinds since
  2026-12-12, minimum-home.md section 15, rung 1), the furnishing and lighting plans.
- **The player home plan**: the 23 rooms in bands, the two storeys, the room tables and the walkthrough,
  the screen placements, a material chosen per wall, and the neighbours' furniture by category
  (overtaken by 13.2: an NPC household dresses the house for its work).
- **The upper floor plan**: the lid rule (a slab at 3.0 m over every ground room but the
  greenhouse), the eight rooms upstairs, its stair, the lift lobby and the ladder. The house is one
  storey, its spiral stair beside the lift (section 4).
- **The home design plan**: the three files a home was (rooms, machines, a blueprint), now a structure
  file and a machine file measured from its trunk, with one catalog (minimum-home.md section 15,
  rung 1); its open questions (a material on machines, a model of losses) wait for the studio
  editor's loop panel.
- **The room program**: the rooms that earn walls and their sizes, the two drafts (34 x 55 m for
  five, 21 x 34 m for one; every home's plot is 34 x 55 m since 2026-12-19), "no lift" (each home
  has its own, section 4), Fibonacci only in the plots.
- **The one-person design**: one person's needs (2,200 kcal and 80 L a day; section 2's figures
  now), the solar, wind and cistern sizing (the ship's power and water up the trunk, section 5),
  the food towers and fields (the decided start garden, minimum-home.md section 3), the air
  recycler and composters (the bioreactor and the diverting toilet, minimum-home.md section 7).

## Sources

The five scans hold every source with its date, publisher and the exact words quoted:
[one-person needs](../reference/research/2026-12-15-one-person-needs/README.md),
[the lift and the lines](../reference/research/2026-12-15-home-lift-and-lines/README.md),
[the underside](../reference/research/2026-12-15-underside-height-and-deck/README.md),
[the ways around the ring](../reference/research/2026-12-20-ways-around-the-ring/README.md) and
[the town centre](../reference/research/2026-12-20-town-centre-sizing/README.md). Read on this page
directly:

- US Access Board, "Chapter 4: Ramps and Curb Ramps", guide to the ADA 2010 Standards (sections
  405.2 and 405.6). https://www.access-board.gov/ada/guides/chapter-4-ramps-and-curb-ramps/
