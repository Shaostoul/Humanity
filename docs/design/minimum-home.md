# The minimum home: one studio on a spiral, one person, living forever in deep space

Status: **proposal for the operator, 2026-12-11.** Nothing here is built or decided yet. Section 10
lists the decisions it needs.

The operator, 2026-12-11, first: "I feel like we've over complicated our current design. Like
adding the full row of homes before we even have 1 home working properly. There's a lot of
scattered furniture and machines. I feel like our homestead design is poor structured at the
moment. We need to make sure we figure out what the proper bare minimum is for living forever in
deep space with the bare minimum in resources added from asteroids."

Then, the same day, the shape: "We obviously have 3D printers, refineries, etc. But we want to scale
all of that tech to be usable for a single human up to building stuff like the mothership. Let's not
focus on different rooms. Let's just have a single studio and place everything logically within
there as to maximize efficiency. Like following the fibonacci sequence/spiral for laying things and
sizing. What's the minimum amount of machines and everything we'd need? In the most perfect
scenario. If there were to be a fixed point for the spiral I feel like it should be the
water/power/internet/whatever main lines that go from floor to ceiling. This'll act as the single
strong center post for the entire house theoretically up to huge sizes. This center point could
also be where the single player command center is"

The life-support numbers are not new research. They come from work already in the repository:

- [closed-loop-test.md](closed-loop-test.md)
- [survival-garden.md](survival-garden.md)
- [ship-life-support.md](ship-life-support.md)
- [home-room-program.md](home-room-program.md)
- `data/closed_loop/`

Section 7 adds one new source, for what an asteroid holds. What is new here is the question asked of
every machine: **which loop does this close, or which part does this make, and what fails if it is
not there?** Anything with no answer leaves the minimum.

## 1. The short answer

- **One studio, 13 by 21 m (273 m2, 2,940 sq ft), with no interior walls but one sheet of glass.**
  It is tiled by Fibonacci squares of 1, 1, 2, 3, 5, 8 and 13 m. The 13 by 21 m rectangle they make
  is the golden rectangle the sequence builds.
- **The utility trunk stands at the eye of the spiral:** power, water in and out, drains, coolant,
  air, data, floor to ceiling. **The command center wraps it**, its screens on the trunk's faces.
- **15 machines and 6 pieces of furniture** (section 5). Five of the machines are a complete
  industry: refinery, metal printer-mill, polymer and ceramic printer, recycler and electronics
  bench. The default home today places 230 objects of 101 kinds on 4,895 m2 (section 2).
- **It grows by adding the next square, and the trunk never moves.**
  - The 21 m square makes 21 by 34 m, the one-person plot already decided.
  - The 34 m square makes 34 by 55 m, the household plot already decided.
  - Nineteen more squares reach one wider than the mothership (section 6).
- **Power comes from the ship: about 10.8 kW a person, lighting the crops 87% of it.** No solar
  panels, wind turbine, well, septic tank or generator.
- **"Forever" rests on a tight hull and a residue loop, not on more machines.** Carbonaceous asteroid
  rock replaces what still leaks. One tonne of it carries water, nitrogen, phosphorus, carbon and
  iron at once.
  - With today's recovery: about 3 to 4 t of rock per person per year, and water runs out first.
  - With a tight hull and a 99% residue loop: about 1 to 2 t, and nitrogen for leaked air runs out
    first (section 7).

## 2. What is wrong today, measured from the data

Counted on 2026-12-11 from the files themselves:

- **Eight home designs, and none of them is a working homestead.** `data/homes/starts.ron` offers
  the Cabin and the default Homestead. It also lists six developer drafts (two homesteads, four row
  houses on Row Street) and an Apartment that is not offered. The Cabin has no homestead. The
  default Homestead does not close its loops (below).
- **The default home is an Earth homestead inside a spaceship.** `data/machines/home.ron` places
  10 solar panels, sized from "NREL PVWatts 8.5.0 for Silverdale" (a town on Earth), a small wind
  turbine, a well pump, a septic tank, a portable generator, four grain fields and a barn, all inside
  a sealed hull. It also places a defense turret and a trading post.
- **230 objects of 101 kinds in 26 rooms.**
  - Hand items are placed as if they were machines: a mug, a bowl, a kettle, a frying pan, a hammer,
    a screwdriver, pliers, a utility knife, a multimeter.
  - There are 10 wall screens.
  - Rooms are scattered with rugs, shelves, side tables and chairs. The workshop alone has 27
    objects.
- **Each home copies the whole machine catalog.** All ten files in `data/machines/` carry their own
  `catalog:`. home.ron's catalog is 125 machine definitions in about 3,600 lines, and home_solo.ron
  re-states the same solar panel "whose comment quotes them". If you fix a machine in one home, the
  other nine keep the old copy.
- **A home is two files that do not know about each other.**
  - The structure: `data/homes/homestead.ron`, 2,410 lines of walls, lights and zones.
  - The machines: `data/machines/home.ron`, 6,104 lines, at absolute world positions.

  Move a room and its machines stay where they were. [home-design.md](home-design.md)'s stage 4,
  "Unify the model", was never built.
- **The loops do not close.** These are [ship-life-support.md](ship-life-support.md) section 5's
  own findings:
  - Energy falls short by a lot in both homes and both modes.
  - Oxygen falls short slightly, and the home carries no electrolyser.
  - 0.35 kg of nitrogen a day leaks out with the air.
  - The garden's humid air leaks into the drier house at "0.5 air changes an hour (an Earth
    greenhouse's)".
- **The editor is one 4,127-line page for the whole ship.** `src/gui/pages/construction.rs` puts
  ship-scale tools in one panel with home-scale tools:
  - ship scale: zones, corridors, plots, districts, roads, rail, conduit nodes
  - home scale: walls, openings, finishes, storeys, slabs, lights, machines, utility lines
  - a console

  The old room-box editor is still in the file "for other structures".
- **About 880 KB of home design writing** across sixteen documents. Each pass added to the home and
  nothing ever took anything away.

Each piece answered a real request. The result is the pattern the operator named: variants
multiplied before one home worked.

## 3. The minimum, loop by loop (one person)

| Loop | What closes it | Machines (section 5) | What still leaks |
|---|---|---|---|
| **Food** | The decided start garden: 13 crops, 94 m2 of canopy, 122.2 m2 with paths (survival-garden.md, decided 2026-11-07). A UV-flashed mushroom shelf for vitamin D. B12 as a tablet from the ship's stores (decided 2026-11-07) | garden array, mushroom cabinet | nothing, while the nutrient loop holds |
| **Air** | The crops, sized for food, make all the oxygen and take up all the carbon dioxide (closed-loop-test.md 6.3). The electrolyser makes up the small shortfall: about 0.2 kg a day once settled, at 6.5 kWh a kg (ship-life-support.md). The scrubber and electrolyser are the backup if the crops fail (7 to 9 kWh a day while they run) | air and water processor, electrolyser | **nitrogen, through the hull's leak** |
| **Water** | The crops breathe out about 200 L a day and the condenser returns it. The purifier treats greywater and condensate. Brine and solids go to the bioreactor, not overboard | air and water processor | at ISS-grade 98%, 1.7 L a day (mothership.ron). With the residue loop, only what leaks |
| **Nutrients** | Urine (4.13 kg N, 0.40 kg P a year), faeces (0.52 kg N, 0.21 kg P) and the inedible half of the crops all go back to the garden (person.ron). **This loop decides "forever"** (closed-loop-test.md 6.6) | diverting toilet, bioreactor | phosphorus and nitrogen, at whatever retention the loop reaches |
| **Power** | The ship's reactor (data/ship_power.ron): about 10.8 kW a person delivered, 9.4 kW of it for the crops' lamps (closed-loop-test.md 6.3). A battery in the trunk as a buffer only | the trunk | none at home |
| **Heat** | All 10.8 kW ends as heat. The habitat's share needs about 15 m2 of radiator at room temperature. The reactor's own heat needs 52 m2 more, on the ship (closed-loop-test.md 6.4) | the trunk's coolant riser | none, but the game does not model it yet |
| **Parts** | Everything that wears out is made again from rock and scrap (section 6) | refinery, metal printer-mill, polymer and ceramic printer, recycler, electronics bench | chips, which no one-person machine can make (section 6) |

## 4. The studio on the spiral

**The squares.** Lay the squares 1, 1, 2, 3, 5, 8 and 13 m in turn, each against the long side of
the rectangle so far. They make a 13 by 21 m golden rectangle. The quarter-circle arcs drawn
through them make the spiral.

The spiral's eye is the one point that stays put however many squares are added. It is inside the
first 1 m square: 0.59 m in and 0.81 m up from that square's corner, computed by cutting the golden
rectangle down to its limit.

**The trunk stands there.** Each square's job is set by how much it connects to the trunk and how
often a person uses it. The squares nearest the eye are the busiest, wettest and most connected:

```
 x=0       3  4  5                        13
 y=21 +-----------------------------------+
      |                                   |
      |  G  GARDEN, 13 x 13 (169 m2)      |
      |  lit beds and towers, mushroom    |
      |  cabinet, bioreactor in the       |
      |  corner by D, harvest shelves     |
      |                                   |
 y=8  +=========+=====+===================+  one glass wall
      |  D      |  C  |                   |
      |  WET    | CMD |  F  LIFE SUPPORT  |
 y=6  |  3 x 3  +--+--+   AND INDUSTRY    |
      |         |A |B |   8 x 8 (64 m2)   |
 y=5  +---------+--+--+                   |
      |               |  air and water,   |
      |  E  LIVING    |  electrolyser by  |
      |  5 x 5        |  the trunk; the   |
      |  (25 m2)      |  makers further   |
 y=0  +---------------+-------------------+
      A = the trunk (1 m2), at the spiral's eye
      B + C = the command center around it (5 m2)
```

| Square | Size | What goes there | Why there |
|---|---|---|---|
| **A** | 1 x 1 | **The trunk**: risers for the power bus and its battery buffer, water supply and return, drains, coolant, air supply and return, data. The command center's screens hang on its faces | the eye: everything branches from here, and it never moves as the home grows |
| **B + C** | 1 x 1 and 2 x 2 | **The command center**: one swivel seat facing the trunk's screens, every page of the game on them at once, looking out over the garden through the glass | the busiest place, so it is nearest the eye. Its design is the in-world screens work's ([in-world-screens.md](in-world-screens.md)); this proposal only gives it the place |
| **D** | 3 x 3 | **The wet corner**: diverting toilet, shower and basin, washer, behind a frosted screen | the most plumbing, so the shortest drain runs to the trunk. It also touches the garden, where the bioreactor takes what the toilet diverts |
| **E** | 5 x 5 | **Living**: kitchen block, table and chair, bed, wardrobe | the sink and the cold store sit on the trunk's edge. The bed is in the corner furthest from the makers |
| **F** | 8 x 8 | **Life support and industry**: the air and water processor and the electrolyser along the trunk side; the refinery, printers, recycler, electronics bench, workbench and stock racks further out | the next most connected, and the machines that need power, coolant and air extraction |
| **G** | 13 x 13 | **The garden**: 94 m2 of canopy with paths, the mushroom cabinet, the bioreactor in the corner by D, harvest shelves | the largest need, so the largest square. Its lamps are most of the trunk's power |

**Footprints are Fibonacci rectangles too:** 1 x 1, 1 x 2, 2 x 3 or 3 x 5 m. So machines tile their
square cleanly, and a machine's size class can be read from its footprint.

**The one wall.** The garden runs at about 75% humidity under 12 hours of lamps, and that air must
not fill the studio. Condensing a litre out of the garden's own air costs 27 Wh. Let the same water
leak into 50% studio air and condensing it costs about 105 Wh (ship-life-support.md section 5). At
200 L a day the difference is about 16 kWh a day. Damp air is also bad for metal powder and
electronics. So the studio has one glass wall along the garden's edge, with a door. It stays one
room to the eye, but has two air spaces.

**Noise, dust and fumes.** Each maker is an enclosed machine with its own extraction into the
trunk's air return. That is how a refinery and a bed share one room. It is the same reason a real
studio flat keeps its cooker hood.

**The post, honestly.** The eye is not the rectangle's middle: it stands 3.6 m from one wall and
15 m from the far one. The trunk is the fixed point for utilities and for growth, because the
middle moves every time a square is added and the eye never does. Inside the ship, the floor and
ceiling are the ship's deck, so the trunk carries pipes and wires and the loads of a home this size.
At district and ship scale, the trunk becomes the spine the mothership plan already has, and the
decks carry their own spans.

## 5. The minimum machines and everything else

**15 machines** (they have ports and run in a simulation):

| # | Machine | Square | What it does | In the catalog today? |
|---|---|---|---|---|
| 1 | Trunk | A | power bus and battery buffer, water, drains, coolant, air, data; command screens | no (today's ship feed panel, battery bank and utility lines, gathered into one) |
| 2 | Garden array | G | 94 m2 of beds and towers, lamps, irrigation with nutrient dosing | in parts (grow beds, towers, irrigation_system) |
| 3 | Mushroom cabinet | G | dark, damp shelf, UV flash after harvest for vitamin D | in parts (the mushroom room, room_co2_fan) |
| 4 | Air and water processor | F | the garden's condenser, CO2 scrubber, water purifier | in parts (air_handler, air_recycler, water_purifier) |
| 5 | Electrolyser | F | oxygen for the air; hydrogen for the refinery | **no** |
| 6 | Bioreactor | G | urine, faeces and inedible plants into nutrient solution; its CO2 feeds the crops | in part (composter); urine processing **no** |
| 7 | Kitchen block | E | stove and oven, sink, cold store | in parts (stove, oven, kitchen_sink, freezer) |
| 8 | Diverting toilet | D | sends urine and faeces to the bioreactor | toilet, not diverting |
| 9 | Shower and basin | D | | yes |
| 10 | Washer | D | | yes |
| 11 | Refinery | F | asteroid rock into water, gases, metal powder, polymer resin, ceramic powder, phosphate and nitrogen salts | in part (smelter, fuel_refinery) |
| 12 | Metal printer-mill | F | prints metal parts from powder and mills them true (threads, sealing faces, bearings) | **no** |
| 13 | Polymer and ceramic printer | F | seals, gaskets, containers, insulation, glass and ceramic | **no** |
| 14 | Recycler | F | worn parts and scrap back into powder and resin | **no** |
| 15 | Electronics bench | F | assembles and repairs boards | yes (electronics_bench) |

**6 pieces of furniture** (no ports, no simulation): the command seat, the bed, a table and chair,
a wardrobe, the workbench, the stock racks.

**Items live in storage, not on the floor:** the mug, the kettle, the hammer, the first-aid kit,
feedstock, spare parts. The places tree (the Inventory page) already holds items in containers.
Today's hand tools placed as machines belong there. Splitting machines, furniture and items is most
of the cure for "scattered furniture and machines".

**The electrolyser is shared on purpose.** The same machine makes the air's oxygen and the
refinery's hydrogen, which reduces metal oxides to metal. In the most perfect scenario, one machine
serves two loops instead of two machines serving one each.

## 6. The industry, and how it scales from one person to the mothership

**The chain in one studio:**

1. **Rock in.** Rock arrives through the trunk's hatch from the ship's stores.
2. **Refinery.** It crushes the rock and bakes out its water, carbon gases and nitrogen. The
   electrolyser's hydrogen reduces the iron and nickel oxides to metal powder. It leaches the
   phosphate, keeps the silicate as ceramic feedstock, and turns carbon and hydrogen into polymer
   resin.
3. **Printers.** The metal printer-mill and the polymer and ceramic printer turn the feedstock into
   parts.
4. **Recycler.** It turns every worn part back into feedstock.
5. **Electronics bench.** It builds and repairs the boards.

Water, nitrogen and phosphate from the same rock go to the garden and the air (section 7). One rock,
one refinery, every loop.

**What one person cannot make: chips.** No machine at studio scale makes integrated circuits, today
or in any source this pass read. They come from the ship's fab or its stores. That is the one part
of the industry that does not scale down, and the game should say so where a player meets it (the
rule on saying plainly what a person's setup cannot do).

**The same five makers at every size.** A refinery, a printer, a recycler and a bench are the same
kinds of machine at one person's scale and at the shipyard's. Only their build volume and throughput
change, and those are data rows, not new machines (infinite-of-x). Each size prints the parts of the
next size up. The studio's printer-mill prints the frame of a printer the size of the 21 m square,
and that one prints the next. The seed-factory idea needs nothing more than that.

**The spiral grows the same way:**

| Squares | Rectangle | What it is |
|---|---|---|
| up to 13 | 13 x 21 m, 273 m2 | the minimum studio, one person |
| + 21 | 21 x 34 m, 714 m2 | the one-person plot already decided (mothership master plan 1.5): a second garden, bigger makers, or a second person |
| + 34 | 34 x 55 m, 1,870 m2 | the household plot already decided |
| + 55, 89, 144 ... | | a block, a district |
| + 75,025 | about 75 x 121 km | 18 squares on |
| + 121,393 | about 121 x 196 km | 19 squares on: a square wider than the mothership's 100 km |

The trunk at the eye stays where it was through every step.

## 7. What the asteroids must supply, per person per year

**The rock.** A carbonaceous (CI-type) asteroid holds every element that leaks. Lodders, Palme and
Gail (2009), Table 3, "Abundances in CI-chondrites based on the Orgueil meteorite":

| Element | ppm by mass |
|---|---|
| hydrogen | 19,700 |
| carbon | 34,800 |
| nitrogen | 2,950 |
| phosphorus | 967 ("The average P abundance in Orgueil from 9 analyses is 967 ± 90 ppm.") |
| iron | 185,000 |
| nickel | 10,800 |

Lodders (2019) gives the water: CI chondrites have "high water content (around 15-20%) in the form
of crystal water (in epsomite) and in hydrated silicates". `data/asteroids/types.csv` already has
this body.

**The losses, and the rock each needs.** This assumes all of an element is recovered, so the rock
figures are a lower bound:

| Loss | Today's recovery | Rock | Tight hull, residue loop at 99% | Rock |
|---|---|---|---|---|
| Water | 98% of 85 L a day: 621 kg | **3.1 to 4.1 t** | only what leaks with the air: small | small |
| Nitrogen, air leak | NASA's per-module leak, 0.02 kg of air a day nominal (0.01 measured): 5.5 kg N | **1.9 t** (0.9) | the same, unless the hull is tighter | 0.9 to 1.9 t |
| Nitrogen, biological | BIOS-3 kept about 40%: 2.8 kg of 4.65 lost | 0.95 t | 47 g | 16 kg |
| Phosphorus | 20% kept (BIOS-3's all-mineral average, assumed): 0.88 kg | 0.91 t | 11 g (1.1 g at 99.9%) | 11 kg (1.1 kg) |

How each number was worked out:

- **Water:** 621 kg ÷ 0.15 to 0.20 water in the rock.
- **Air leak:** air is 75.5% nitrogen by mass, so 0.02 kg a day × 365.25 days × 0.755 = 5.5 kg of N,
  and 5.5 ÷ 0.00295 = 1.9 t of rock.
- **Biological nitrogen:** 4.65 kg × the share lost, ÷ 0.00295.
- **Phosphorus:** the 1.10 kg the farm takes up each year × the share lost, ÷ 0.000967
  (mothership.ron `pp.nutrients.p_makeup`).

**The need is the largest row, not the sum,** because one tonne gives all of them at once:

- **With today's recovery:** 3 to 4 t of rock a year, and water runs out first.
- **With a tight hull and a 99% residue loop:** 1 to 2 t a year, and nitrogen for leaked air runs out
  first.

closed-loop-test.md calls phosphorus decisive for the ship. Once the residue loop holds 99 to 99.9%,
it costs only 1 to 11 kg of rock a year: building the loop matters, not mining. The same rock is
18.5% iron, which covers the printers' metal until a repair rate is sourced.

**The game's homes today leak far more.** 0.35 kg of nitrogen a day (ship-life-support.md) is 128
kg a year, **43 t of rock a person a year**. The game counts each room as a module
(`data/life_support.ron`), so a 26-room home leaks 26 modules' worth. **A one-room studio counts as
one module, or two with the garden's glass.** The leak of a studio-sized hull is the open number
nobody has a source for yet (mothership.ron says the same of the ship). It decides the asteroid
tonnage more than anything else.

## 8. What the ship provides, and what the studio does itself

These come from the decided mothership ([the-mothership.md](the-mothership.md): "self-sufficient
without the player because the entire crew is taking care of it").

**The ship provides:**

- power and the reactor's heat rejection
- the rock, mined, delivered to the trunk's hatch
- chips
- radiation shielding (211 t of water a person over the whole hull: closed-loop-test.md 6.7)
- the hangar and the market

**The studio closes for itself:** food, air, water and nutrients. It also makes its own parts. A
sealed studio that does all that on ship power, and draws a tonne or two of rock a year, is the
"living forever" unit. N people means N gardens' worth of canopy, power and heat.

## 9. The restructure, in rungs

Each rung leaves the game working.

1. **The data model.**
   - Split machines, furniture and items (section 5).
   - Use one machine catalog, `data/machines/catalog.ron`, that every home names instead of copying.
   - Store positions relative to the trunk, so the whole home moves, grows and mirrors as one piece.
     That builds home-design.md's stage 4.
2. **The minimum studio.** One design, `data/homes/studio.ron`, built from sections 4 and 5. It is
   the default start, and its loops are checked by the closed-loop test (closed-loop-test.md section
   8), not by hand.
   - Build the missing machines: electrolyser, urine processing in the bioreactor, metal
     printer-mill, polymer and ceramic printer, recycler. Gather the trunk.
   - Delete the Earth-only machines from ship homes.
3. **The editor becomes a studio editor.** It opens on the spiral: squares, the trunk, and machines
   from the fifteen, which snap to Fibonacci footprints. A panel beside it says, for food, air,
   water, nutrients, power and parts, whether each closes and what is missing ("no electrolyser:
   oxygen falls 0.2 kg a day short").
   - Ship-scale tools (zones, corridors, plots, districts, roads, rail) move to a separate Dev ship
     editor.
   - The old room-box editor is deleted (KISS).
   - The editor stays permanent dev tooling, in its new place.
4. **Grow by squares.** The 21 m square: a second garden, bigger makers, a second person. Comfort
   additions (hens, a hive, an orchard, a vehicle bay) go into the new squares of a studio that
   already works.
5. **Only then, variants.** The row houses, the household homestead and the apartment come back as
   studios grown to their size, each checked by the same test.

## 10. Decisions for the operator

1. **Make the studio the default start**, and park the six developer drafts (two homesteads, four
   row houses) and today's acre homestead until rung 5? The recommendation is yes: they stay in git
   history.
2. **The one glass wall around the garden** (section 4), or one air space for everything at about
   16 kWh a day more, with damp air reaching the printers?
3. **Bees.** The 2026-11-13 answer was "Each homestead gets its own hive". No loop needs one, so the
   minimum leaves it for the 21 m square. Keep it in the minimum anyway?

## Sources

- Lodders, K., Palme, H. and Gail, H.-P. (2009). "Abundances of the elements in the solar system".
  Landolt-Börnstein, New Series VI/4B, chapter 4.4, Springer, p. 560-630. Table 3 and the
  phosphorus sentence quoted in section 7. https://www.arxiv.org/pdf/0901.1149 (read 2026-12-11).
- Lodders, K. (2019). "Solar Elemental Abundances". The water sentence quoted in section 7.
  https://arxiv.org/pdf/1912.00844 (read 2026-12-11).
- Every other figure is quoted from the repository documents named beside it. Their own sources are
  listed there (closed-loop-test.md section 14, survival-garden.md section 14,
  `data/closed_loop/sources.ron`).
