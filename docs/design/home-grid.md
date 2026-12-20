# The home grid: one person, one plot, one lift

Status: **direction from the operator, 2026-12-15; the sizes are a proposal.** **Built 2026-12-18**
(the ship generator's goal 3, [ship-generator.md](ship-generator.md) section 9 rung 2): one cell
with its home. The plots are cells of the generated 1,000,000-home ring's grid
(`crates/humanity-ship/src/ring_plots.rs`), and the homestead (`data/homes/homestead.ron`) stands
round its pillar: the trunk's shaft and the stair's well in the house's command center, the lift's
shaft just outside its back wall, in the warm greenhouse's corner; the ship's water main and power
feed come up the trunk as two machines (`trunk_water`, `trunk_power`, section 5's figures), and the warm
greenhouse's wall carries the garden array's irrigation (`irrigation_1`). **The home pod and the
lift, built 2026-12-18** (section 3, the end of goal 3): the ship builds a pod under every plot,
18 m down on the underside's floor (`data/ship/home_pod.ron`, zone `pod-<plot>`), and the
household furnishes the one under its home (zone `home-pod` in `data/machines/home_cell.ron`):
the workbench, the smelter, the electronics bench, the mushroom cabinet, the battery, the CO2
scrubber, the cistern, the greywater recycler, the composter and the stores. The lift
(`home_lift`, section 4's 1.0 m/s) stands in the pod and stops at its floor and the house's,
in a concrete shaft the whole 18 m. Not built yet: the underside's floor, lanes and columns as
places to walk (the pod's roller door stays shut), the spiral stair, the deck's own opening for
the shaft (the shaft's walls pass through it), the trunk's lines as pipe rows, the electrolyser,
printers, mill, kiln and shredder (no catalog rows, or no floor left), the cells further round
and the odd rows.
It builds on [minimum-home.md](minimum-home.md) (the one-person homestead, two levels, the trunk),
[ship-geometry.md](ship-geometry.md) (level 0 on top, real structure) and the
[master plan](mothership-master-plan.md) (Drum 1). The research behind it is three dated scans:

- [2026-12-15-one-person-needs](../reference/research/2026-12-15-one-person-needs/README.md):
  everything one person needs, with its size (and `needs.csv`, one row per item)
- [2026-12-15-home-lift-and-lines](../reference/research/2026-12-15-home-lift-and-lines/README.md):
  the lift, the stair, every line in the trunk, the home's computer
- [2026-12-15-underside-height-and-deck](../reference/research/2026-12-15-underside-height-and-deck/README.md):
  how tall the underside is, and how the floor above it is carried

**Derived** marks this page's own arithmetic; every other figure names its source in those scans.

**Decided 2026-12-19: the plot is 34 x 55 m, with a 55 x 55 m hangar on the deck below**
([master plan 1.12](mothership-master-plan.md#112-decided-2026-12-19-a-34-x-55-home-with-a-55-x-55-hangar-on-the-deck-below)).
His words: "Let's do on the deck below and the house size 55x55 hangar on the deck below. That's big
enough to fit fighter jets like the F22. Unless you think a 89x89 hangar would be better for
gameplay." Asked which house goes with it, he chose "34 x 55 house (Recommended)". The plot is 34 m
along the axis and 55 m round the ring; the 21 x 34 m cell below, turned a quarter, fills its 21 m
strip, and the 34 x 34 m square beside it is new room for the garden. One 55 x 55 m hangar stands on
the deck below under each pair of facing homes (a row pair is 74 m along the axis), with a 9.5 m
strip under each home's outer side for its lift, its pod and the lanes. A standard ring holds 40,420
homes instead of 100,595. The sections below were written for the 21 x 34 m cell and are redrawn for
the bigger plot in the generator's lane. **Built 2026-12-19:** the generator's grid is the 34 x 55 m
plot (`data/ship/gen_rules.ron`'s `cell_along_m` 34, `cell_around_m` 55), a ring is as long as its
whole row pairs, and the world ship is master plan 1.14's steel ship: 252 plots round its first
ring, 36 row pairs, 17,055 homes a ring. The homestead is turned onto the plot
(`data/homes/homestead.ron`): its 21 x 34 m layout fills the strip round the floor from 34 to 55 m,
the house and its lift at the plot's back (29 to 34 m along), over the strip beside the hangar where
the lift comes down into its pod, and the 34 x 34 m square from the street is the garden, its gate
on the street at 31 m round. The hangar deck is built in the generator: a 55 m hangar under each
pair of facing homes, round the ring (`gen_rules.ron`'s `stack.hangar_m`), and between two
hangars the 19 m strip under the backs of a row pair's homes, where their lifts and pods stand and
the freight lanes run. Its height is still section 7's proposed 13 m.

## 0. In short

- **Everything one person needs is small beside the drum** (section 2). The house's furniture with
  its use space is 33 m2; the garden 145 to 181 m2 under glass; three hens 32 m2; the machines and
  stores below 46 m2 with room to work at them. Every machine but the refinery is sized from a real
  product.
- **The house stays one storey, 5 x 8 m (40 m2)** (section 3). It passes England's space standard for
  one person and holds the furniture with 7 m2 to spare.
- **The core is one column** (section 4): a 1,600 kg lift (a car 1.4 x 2.4 m that takes a
  wheelchair, a stretcher or a pallet), a spiral stair as its backup and the trunk of lines, each in
  its own shaft, 4.2 x 3.1 m together. It also holds up the deck.
- **The lines are sized for one cell** (section 5): a 1 1/4 in water pipe that also feeds the
  sprinklers, a 3 in drain, two 1 1/4 in coolant pipes, 100 A at 400 V on a 28 mm cable, 12 fibres on
  a 6 mm cable. The ship's big mains run in the deck.
- **A home computer**: a 9-unit wall cabinet with a small server, storage and battery backup, holding
  the person's own data at home (section 6).
- **The underside is 13 m clear** (section 7), the tallest a store can be with sprinklers at the
  ceiling alone. It takes towed craft of the C-130 class, haul trucks and containers three high;
  taller things get high bays. Its floor is at 1.07 g; the hull moves out to 270 m.
- **The grid** (section 8): Drum 1 unrolls to a flat sheet, so cells tile it exactly. On the decided
  21 x 34 m one-person plot, its two home bands hold about 2,816 homes, each a person, a lift and a
  column.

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
- **One person, one plot, one lift.** Each home has its own lift between the house and the level
  below; claiming a home claims its lift.
- **The level below is tall and shared**: the ship's industry and freight, walkers, craft and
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
| level 0, the house | 33 m2 of use | 40 m2 |
| level 0, under glass | 145 to 181 m2 | 361 m2 of glass in minimum-home.md 5.1, so room for the tropical and temperate houses as the garden grows |
| level 0, open grass | 32 m2 of hens and up to 90 m2 of their grain | 313 m2 |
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

**The cell, level 0** (a proposal, laid out as minimum-home.md 5.1 with the lift added; 34 m around
the drum by 21 m along it):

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
smelter, electronics bench, mushroom cabinet), on its west wall the battery and the CO2 scrubber,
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
- **What the spin does:** at 1 m/s the car is pushed sideways at 0.40 m/s2, 4% of its weight
  (Coriolis), and the passenger is about 7% heavier at the bottom than at the top (section 7). Full
  realism shows both; simplified mode shows neither.
- **Why not a home lift:** home lifts are held to 0.15 to 0.20 m/s (87 to 160 s for this rise) and
  are too small for a pallet. New York's rule for a lift serving one home stops at 15 m (50 ft) of
  rise, so this is a small lift of the commercial class, serving one home.

**The backup stair: a spiral 1.52 m across**, in its own 1.6 x 1.6 m shaft beside the lift: about
75 steps and six turns over the 18 m (derived from the scan's 88 steps for 21 m). It is the way down
when the lift is stopped, not a daily route, and it is the home's own exit only. The building code
counts a spiral as an exit only inside a dwelling or a small room, so **the underside has exits of
its own**: protected stairs up to level 0 within 76 m of any point (the US code's limit for a
sprinklered factory or store), which take cells of the grid (section 8).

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

**Six units in a nine-unit wall cabinet, 0.6 x 0.4 x 0.49 m**, on the command center's wall beside the
trunk: the fibre arrives through the trunk, the person can reach it, and **their own data stays in
their own home**. It gives off at most about 0.28 kW, two people's worth of heat, which the coolant
carries. It runs the home's machines and holds the person's files, the same way a HumanityOS node
runs on any computer today.

## 7. The underside: 13 m clear, under the whole grid

From the underside scan, which holds every figure's source and the arithmetic.

*Since 2026-12-20* the hangars on this deck share their way out: each pair of facing homes' 55 x 55 m
hangar opens onto a hall round the ring, with a few locks in the deck's floor that every craft of
the hall uses (decided: "I think a shared hall makes sense."; [the master plan's 3.22.16](mothership-master-plan.md#32216-hangars-one-ship-or-many-spinning-or-still-2026-12-20)
has the hangar's four kinds, the locks and their numbers).

**Proposed: 13 m clear.** The reasons, in order:

1. **The fire line.** The sprinkler standard's ceiling-only protection for stored goods (NFPA 13's
   ESFR tables, confirmed by makers' datasheets) stops at a 13.7 m ceiling with goods up to 12.2 m.
   Above that, every rack needs sprinkler pipes of its own. A 13 m underside uses the whole
   ceiling-only envelope: goods stack to about 11.7 m. A taller one buys height for vehicles but not
   for storage.
2. **It is what real warehouses are built to.** New UK warehouses averaged 11.5 m clear in 2025.
3. **It takes nearly everything real.** A C-130-class craft towed (11.84 m tall, 1.16 m to spare),
   the largest haul truck with its body down (7.8 m), containers three high, racking to 11.7 m, and
   walkers to about 25 t standing upright.
4. **Cost.** Against 21 m it saves about 0.8 million tonnes of hull steel, 1.3 million tonnes of
   shield water and 33,000 t of air a drum (derived in the scan).

**The few things taller than 13 m go up, not out.** The tallest walkers, a container crane's boom,
a haul truck tipping, high-bay automated stores: where they work, the deck opens and a top-side
special building stands over the hole (the operator's allowance of 2026-12-14). A walker hangar is
then 13 m below plus 5 m of deck plus 8 m above level 0, 26 m in all. The rest of the hull stays at
270 m instead of 278.

**The stack, outward from the grass** (derived; the 5 m deck and 2 m floor zone are judgement):

```
 radius   what                                                gravity
 250.0    level 0: grass, homes, greenhouses                   1.000 g
 250-255  the deck, 5 m: 1.2 m of soil and drainage, the deck
          plate, 3.5 m of trusses with every main line in them
 255.0    the underside's ceiling                              1.020 g
 255-268  the underside, 13 m clear
 268.0    the underside's floor                                1.072 g
 268-270  the floor zone, 2 m: an inner bottom over the hull's
          frames, like a ship's double bottom; tanks
 270.0    the hull                                             1.080 g
```

**What it costs the drum** (derived at the sizes research's 200 MPa): the hull wall goes from
17.5 cm to 22.7 cm and the hull's steel from 4.33 to 6.06 million tonnes; the drum holds 65 million
m3 more air (79,000 t, 17% more); the water shield grows by 3.2 million tonnes; the deck and inner
bottom add about 3.3 million tonnes. The 17.5 cm of the sizes research assumed the floor sat on the
hull at 250 m, which an underside changes.

**Gravity: the underside floor is at 1.07 g.** NASA's 1977 settlement study wanted people who live
in space permanently "between 0.9 g and 1 g". People live on level 0 at 1.00 g and work below, so
the proposal keeps 1 g where people live. The other way is to spin at 1.83 rpm instead of 1.89: the
underside at 1.00 g, the grass at 0.93 g. Open question 3.

**The deck rides on the grid** (section 8). The deck carries about 31 kN/m2: the decided 2.6 t/m2
of soil, buildings and water, plus its own steel. Steel trusses span economically at 10 to 15 times
their depth. **Every home's core is a column**: about 22 MN on a 34 x 21 m cell (derived). With one
plain column more per cell, the bays are 21 x 17 m, the trusses about 1.7 m deep, and the deck uses
about 70 kg/m2 less steel; that is the proposal. Every main line (power, water, coolant, air, data)
runs in the deck's 3.5 m of trusses, so it meets each home's trunk without crossing the grass or
eating the underside's height.

**Lanes and boulevards.** A home's core stands every 21 or 34 m, so the underside under the homes is
a hall of columns with freight lanes between them, wide enough for haul trucks and walkers to pass
(about 20 m). The wide clear spans, about 45 m for a towed craft of the C-130 class, run under the
bands that have no homes: the farm bands, the greenbelt and the landings. If craft of that class fly
inside the drum's air instead of being towed below, boulevards can be about 20 m too. A
neighbourhood is about 262 m square, so boulevards on its edges put every home within about 130 m of
one.

**Getting things between the levels.** People go by their home's lift (section 4). Carts, vehicles
and animals take the shared ramps (section 8). Walkers, craft and the biggest loads use the high
bays and the large freight lifts at the landings, which must take the heavy class's 16 x 10 x 7.8 m,
250 t cargo.

**Spin can carry the deck.** A ring spinning with the drum carries an even outward load in pure
tension, as the hull does. The deck is such a ring: about 4.3 cm of steel plate could carry its
whole load that way (derived in the scan), leaving the trusses only the uneven loads. Whether it
does depends on how stiff each part is, which is the structural solver's question
([construction-architecture.md](construction-architecture.md)), not hand arithmetic.

## 8. The grid over the drum

**A drum unrolls flat.** A cylinder is the one curved surface that lays out on a flat sheet without
stretching. Drum 1's floor is a sheet 1,570.8 m around by 2,000 m along (master plan 3.2), so a
square grid of plots covers it with every cell the same size and every corner a right angle. A
sphere cannot do that, which is why the planet is an icosahedron of triangles; the drum needs none.
The end caps are discs, not part of the grid: they hold the spoke lifts and the craft airlocks
(ship-geometry.md section 4).

**The circle must close.** Going round the drum, the cells and paths must add up to exactly
1,570.8 m. Whatever is left over after whole blocks is shared among the paths around the drum, so
they come out a little wider than the rule's minimum (the "path around" column below).

**The curve is small at a home's size** (derived, the sag of a chord on a 250 m radius):

| Across | The floor sags below a straight line by |
|---|---|
| the 8 m house | 32 mm |
| a 21 m plot | 221 mm |
| a 34 m plot | 578 mm |
| a 55 m acre | 1.51 m |

So the house is built flat and sits on the curve like any building on gentle ground; the plot's
ground follows the curve; the deck below is rolled like the hull (master plan 3.2: designs are
authored flat and rolled with the drum).

**How many homes Drum 1 holds** (derived). The master plan's two home bands are each 789 m along
(rings 1 to 3 and 4 to 6, section 3.4); the landings, the greenbelt and the spare ring stay shared
places. Cells stand back to back in pairs with a path between each pair, and in blocks of four
along the path with a cross path between blocks; every path 6 m at least:

| Cell (around x along) | Cells around | Path around | Rows per band | Homes on Drum 1 | Drum floor a person |
|---|---|---|---|---|---|
| 13 x 21 m (the studio) | 108 | 6.18 m | 32 | 6,912 | 455 m2 |
| 21 x 21 m | 68 | 8.40 m | 32 | 4,352 | 722 m2 |
| **34 x 21 m (the one-person plot)** | **44** | **6.80 m** | **32** | **2,816** | **1,116 m2** |
| 34 x 34 m | 44 | 6.80 m | 20 | 1,760 | 1,785 m2 |

The last column is the whole drum floor, shared places included, divided by the homes. The counts
come down a few per cent once shared cells (commons, stairs to the underside, ramps) take theirs
from the bands. For
comparison, the master plan's mixed drum (cabins, apartments and 8% homesteaders) holds 6,000 to
7,800, and "about 1,200 if everyone homesteads" on the old 55 x 89 m acre.

**The proposal: the decided 21 x 34 m cell, 34 m around the drum and 21 m along it.** Section 2
shows it holds everything one person needs with 313 m2 of open grass, and it puts 44 cells round
the drum in 11 blocks of four. A 21 x 21 m cell would hold 4,352 people on Drum 1 with almost no
grass; that trade is open question 2.

**Which way the paths run.** Cells stand in pairs back to back along the drum, so every cell's
34 m front faces a path that runs round the drum; those paths curve up ahead of the walker and meet
themselves after 1,571 m. Cross paths between blocks run straight along the drum. The columns of
the deck stand on lines out from the axis at each core (section 7), so they close round the drum
with the cells.

**Paths, not streets.** With freight below (section 7), the surface carries people, bicycles,
small carts and an emergency vehicle, never a lorry: the 6 m path is a judgement, wide enough for
two carts to pass and for a small emergency vehicle. The old planning rule that "freight lanes run
behind homes and never share passenger paths" (master plan 3.5, from ship-homes-and-logistics.md
section 2.9) is met by putting freight on another level altogether.

**Shared places take whole cells.** A cell has a kind: a home, a commons (mess hall, clinic,
Library room), a park, a stair to the underside, a vehicle ramp, a ventilation shaft. So the grid
stays one grid and a neighbourhood's node is a block of cells. Which cells hold what is data, the
way the master plan's bands are (infinite-of-x).

**The ramp, honestly.** The operator wrote "elevator/ramp". A ramp of his own for each home cannot
fit. The US accessibility standard allows a ramp no steeper than 1 in 12 and no more than 760 mm
(30 in) of rise in one run before a landing (ADA 2010 Standards, sections 405.2 and 405.6, as the
US Access Board's guide gives them). The 18 m from the grass down to the underside's floor
(section 7) is then 216 m of slope and 23 landings (derived), six times the cell's length. Ramps
are shared instead: a helix like a car park's, one in a block of cells every so often, for carts,
vehicles and animals. Each home keeps its own lift.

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

## 10. What this changes elsewhere

- **[minimum-home.md](minimum-home.md):** its section 5's spiral stair and "small goods lift" become
  the core of section 4; its per-home basement becomes the home pod in the shared underside, at
  1.07 g rather than 1.016; its section 12's rule "size every line for the largest home the plot
  can become" becomes section 5's per-cell lines with the big mains in the deck; and the needs
  scan's corrections (the hens, the printer-mill as two machines, the composter's size, the
  garden's floor, the makers' power, rock as a volume) are carried into it, dated 2026-12-15.
- **[mothership-master-plan.md](mothership-master-plan.md):** section 1.7 records the decision;
  the atrium block of 3.6 is marked set aside.
- **[ship-geometry.md](ship-geometry.md) section 4:** the atrium question is closed; the band below
  level 0 is proposed at 20 m for Drum 1.
- **The master plan's 3.2 and 3.5** carry dated notes: the hull at 270 m and its 22.7 cm wall with
  the underside, and about 2,816 homes if everyone homesteads on the grid (the old figure, "about
  1,200", was for the 55 x 89 m acre).
- **When the grid becomes data (rung 3):** `data/ship/space_program.toml`'s homestead row (still the
  55 x 89 m acre) and its drum and shield figures follow it, so the planning sheet and the ship file
  read one grid.

## 11. The build, in rungs

Game work, so it waits behind the communication focus of PRIORITIES TIER 0 unless the operator
asks for it sooner. Each rung leaves the game working, and one cell works before the grid repeats it
(CLAUDE.md, "one working before many"):

1. **One cell and its core.** The one-person homestead of minimum-home.md rung 2, with the core of
   section 4: the lift as a machine (car, shaft, doors, two stops, the Coriolis push in full
   realism), the spiral stair in its shaft, the trunk shaft with section 5's lines as rows of
   `data/piping/pipe_materials.ron` and the cable registry, and the home pod below. The house and
   the pod rebuild live from their files ([live-building.md](live-building.md)). **Built
   2026-12-18:** the cell, the house round its trunk and the lift's shaft, the home pod with its
   machines and stores, and the lift as a car with its shaft and landing doors, two stops 18 m
   apart at 1.0 m/s (`home_lift` in `data/blueprints/structure_types.ron`; a stop in every zone
   its shaft rises into, `lifts::stops_through`). Not yet: the Coriolis push, the spiral stair, the
   lines as pipe rows.
2. **The deck and the underside under that cell.** The deck as a recipe with real trusses
   (ship-geometry.md rungs 1 to 3), the underside's floor and ceiling, the core as the column, one
   freight lane.
3. **The grid as data.** One row in the ship file (cell size, path widths, block length, the bands,
   each cell's kind) from which the plots are generated, instead of plots listed one by one;
   `validate()` checks that the circle closes. `space_program.toml` reads the same row.
4. **Claims.** Claiming a cell claims its core; the lift answers to the holder and the people they
   let in; a household joins neighbouring cells.
5. **A neighbourhood of cells**, with its shared cells (commons, protected stairs to the underside,
   a ramp), then the whole drum, unclaimed cells lived in by NPC households.

## 12. Open questions for the operator

Each has a recommendation; the work goes ahead on the recommendation until he says otherwise.

1. **How tall is the underside?** 8, 13 or 21 m clear. *Recommended: 13 m* (section 7).
2. **How big is a cell?** The decided 21 x 34 m (about 2,816 homes on Drum 1, 313 m2 of grass
   each) or 21 x 21 m (about 4,352, almost no grass). *Recommended: 21 x 34 m.* **Decided
   2026-12-19: 34 x 55 m, with a 55 x 55 m hangar on the deck below** (the note at the top).
3. **Where is 1 g?** On the grass (the underside at 1.07 g) or in the underside (spin at 1.83 rpm:
   the grass at 0.93 g). *Recommended: on the grass, where people live.*
4. **How are walkers built?** Stocky (a 100 t walker about 12.6 m tall walks the 13 m underside
   upright) or tall (16 to 21 m, moving below only kneeling, carried, or through high bays). No real
   walking machine heavier than about 7 t exists, so both are judgement. *Recommended: stocky for
   the classes that work below; tall ones as showpieces in high bays.*
5. **Lines per cell, or every trunk sized for the acre?** *Recommended: per cell* (section 5);
   oversizing every one of 2,816 trunks buys nothing a household's joined cells do not already have.
6. **How wide are the boulevards?** 45 m if craft of the C-130 class are towed below, about 20 m if
   they fly inside the drum's air. *Recommended: 45 m under the farm bands and the greenbelt.*
7. **Where does the home pod go?** On the underside's floor at the core's foot, or hung from the
   deck. *Recommended: on the floor*, where freight rolls in and the lift lands.

## Sources

The three scans hold every source with its date, publisher and the exact words quoted:
[one-person needs](../reference/research/2026-12-15-one-person-needs/README.md),
[the lift and the lines](../reference/research/2026-12-15-home-lift-and-lines/README.md) and
[the underside](../reference/research/2026-12-15-underside-height-and-deck/README.md). Read on this
page directly:

- US Access Board, "Chapter 4: Ramps and Curb Ramps", guide to the ADA 2010 Standards (sections
  405.2 and 405.6). https://www.access-board.gov/ada/guides/chapter-4-ramps-and-curb-ramps/
