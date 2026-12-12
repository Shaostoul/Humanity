# The minimum home: one studio on a spiral, growing to cattle and trees

Status: **direction approved by the operator, 2026-12-11; the details are a proposal.** Nothing here
is built yet. Section 14 lists what is decided and what is still open.

The operator, 2026-12-11, in order:

1. "I feel like we've over complicated our current design. Like adding the full row of homes before
   we even have 1 home working properly. There's a lot of scattered furniture and machines. I feel
   like our homestead design is poor structured at the moment. We need to make sure we figure out
   what the proper bare minimum is for living forever in deep space with the bare minimum in
   resources added from asteroids."
2. "We obviously have 3D printers, refineries, etc. But we want to scale all of that tech to be
   usable for a single human up to building stuff like the mothership. Let's not focus on different
   rooms. Let's just have a single studio and place everything logically within there as to maximize
   efficiency. Like following the fibonacci sequence/spiral for laying things and sizing. What's the
   minimum amount of machines and everything we'd need? In the most perfect scenario. If there were
   to be a fixed point for the spiral I feel like it should be the water/power/internet/whatever main
   lines that go from floor to ceiling. This'll act as the single strong center post for the entire
   house theoretically up to huge sizes. This center point could also be where the single player
   command center is"
3. "Okay, I'm liking the sound of just going for the minimalist space habitat. Let's work up from
   there. We want to be able to have livestock, such as cows, so let's figure it out from there.
   People will want a beef burger. So we have to be able to have cows in space. Let's make sure we
   scale everything to accommodate this. Like no dinky tiny water line to the home from the
   mothership."
4. "We also want to support trees if possible."

**Where the numbers come from.** The life-support numbers are from work already in the repository:

- [closed-loop-test.md](closed-loop-test.md)
- [survival-garden.md](survival-garden.md)
- [ship-life-support.md](ship-life-support.md)
- [home-room-program.md](home-room-program.md)
- `data/closed_loop/`

Asteroids, cattle, trees and pipe sizing were researched on 2026-12-11. Every one of those figures
names its source in the text and in the source list at the end. **Derived** marks this page's own
arithmetic.

## 1. The short answer

**The studio**

- **One studio, 13 by 21 m (273 m2), with no interior walls but one sheet of glass around the
  garden.** It is tiled by Fibonacci squares of 1, 1, 2, 3, 5, 8 and 13 m.
- **The utility trunk stands at the spiral's eye, floor to ceiling.** It carries power, water,
  drains, coolant, air and data. The command center wraps it.
- **It holds 15 machines and 6 pieces of furniture.** Five of the machines are a complete industry:
  refinery, metal printer-mill, polymer and ceramic printer, recycler and electronics bench.
- **It grows by adding the next square, and the trunk never moves.**
  - The 21 m square makes 21 by 34 m, the one-person plot already decided.
  - The 34 m square makes 34 by 55 m, the household plot already decided.
  - The 55 m square makes 55 by 89 m, today's acre. That is where a household's own cattle fit.
- **Heights follow Fibonacci too:**
  - 3 m to live and make things
  - 5 m for dwarf fruit trees and the barn
  - 8 m for nut trees
  - 13 m for coppice timber and bamboo
  - the drum's open sky for forest trees
- **Trees from day one.** The garden square is 5 m tall and holds dwarf fig, citrus and banana.
  These set fruit with no bees and need no winter. Apples come later, with their own square, a hive
  and a cold spell.

**Cattle**

- **One breeding unit is the minimum: a cow, her calf and last year's steer.** That is three
  animals, never fewer than two, because welfare standards say cattle "should not be isolated". It
  gives one steer a year.
  - A standard beef unit: 227 to 281 kg of boneless beef a year, enough for 9 to 11 people at the
    US average.
  - A Dexter unit: 80 to 145 kg, enough for 3 to 6 people.
- **Beef is the most expensive food aboard.** If every gram of feed is grown under lamps, a
  quarter-pound patty costs **535 to 936 kWh of lighting** (derived). That is 2.4 to 4.1 days of a
  person's whole plant diet.
  - At the US average, beef adds 14 to 24 kW per person to the 10.8 kW the rest of life takes.
  - At one burger a week, it adds 3 to 6 kW.
- **The cheapest beef grazes the drum floor the sunline lights anyway.** It also meets the welfare
  rule of "permanent access to pasture".

**The lines from the ship**

- **Size every line for the acre the home can become, not the studio.** The design load is 500 kW.
  - Power: medium voltage to the trunk, about 28 A at 11 kV, stepped down to 760 A at 400 V.
  - Coolant: two DN100 lines carrying 12 L/s.
  - Water: a DN150 fire main.

  Today's home main is a 3/4-inch copper pipe. It carries about 46 L a minute, 1/46th of the
  2,082 L a minute the sprinkler standard asks for a barn or workshop.

## 2. What is wrong today, measured from the data

Counted on 2026-12-11 from the files themselves:

- **Eight home designs, and none of them is a working homestead.** `data/homes/starts.ron` offers
  the Cabin and the default Homestead. It also lists six developer drafts (two homesteads, four row
  houses on Row Street) and an Apartment that is not offered. (The operator deleted the six drafts
  and Row Street the same day: "Let's go through and delete the old stuff. Since the design is just
  placeholder.")
- **The default home is an Earth homestead inside a spaceship.** `data/machines/home.ron` places 10
  solar panels, sized from "NREL PVWatts 8.5.0 for Silverdale" (a town on Earth), a small wind
  turbine, a well pump, a septic tank, a portable generator, four grain fields and a barn. It also
  places a defense turret and a trading post.
- **230 objects of 101 kinds in 26 rooms.**
  - Hand items are placed as if they were machines: a mug, a bowl, a kettle, a hammer, a screwdriver,
    pliers, a multimeter.
  - There are 10 wall screens. The workshop alone has 27 objects.
- **Each home copies the whole machine catalog.** All ten files in `data/machines/` carry their own
  `catalog:`. home.ron's is 125 machine definitions in about 3,600 lines.
- **A home is two files that do not know about each other.** The structure is
  `data/homes/homestead.ron`, 2,410 lines. The machines are `data/machines/home.ron`, 6,104 lines,
  at absolute positions. Move a room and its machines stay where they were.
- **The main water line is a 3/4-inch pipe.** In `data/piping/pipe_materials.ron` it is "Rigid
  3/4-inch main/trunk -- supplies a whole home branch."
- **The loops do not close** ([ship-life-support.md](ship-life-support.md) section 5):
  - energy falls short, by a lot
  - oxygen falls short, slightly
  - 0.35 kg of nitrogen a day leaks out with the air
  - the garden's humid air leaks into the drier house
- **The editor is one 4,127-line page for the whole ship.** `src/gui/pages/construction.rs`
  carries ship tools (zones, corridors, plots, districts, roads, rail) beside home tools (walls,
  openings, storeys, lights, machines). The old room-box editor is still in the file.
- **About 880 KB of home design writing** across sixteen documents.

Each piece answered a real request. The result is the pattern the operator named: variants
multiplied before one home worked.

## 3. The minimum, loop by loop (one person)

| Loop | What closes it | Machines (section 5) | What still leaks |
|---|---|---|---|
| **Food** | The decided start garden: 13 crops, 94 m2 of canopy, 122.2 m2 with paths (survival-garden.md, decided 2026-11-07). A UV-flashed mushroom shelf for vitamin D. B12 as a tablet from the ship's stores | garden array, mushroom cabinet | nothing, while the nutrient loop holds |
| **Air** | The crops, sized for food, make all the oxygen and take up all the CO2 (closed-loop-test.md 6.3). The electrolyser makes up the small shortfall, about 0.2 kg a day at 6.5 kWh a kg (ship-life-support.md), and is the backup with the scrubber | air and water processor, electrolyser | **nitrogen, through the hull's leak** |
| **Water** | The crops breathe out about 200 L a day and the condenser returns it. The purifier treats greywater and condensate. Brine and solids go to the bioreactor | air and water processor | at 98% recovery, 1.7 L a day; with the residue loop, only what leaks |
| **Nutrients** | Urine (4.13 kg N, 0.40 kg P a year), faeces (0.52 kg N, 0.21 kg P) and inedible plants go back to the garden (person.ron). **This loop decides "forever"** | diverting toilet, bioreactor | phosphorus and nitrogen, at the loop's retention |
| **Power** | The ship's reactor: about 10.8 kW a person delivered, 9.4 kW of it lighting the crops (closed-loop-test.md 6.3) | the trunk | none at home |
| **Heat** | All of it ends as heat: about 15 m2 of habitat radiator a person, plus 52 m2 for the reactor's own heat, on the ship (closed-loop-test.md 6.4) | the trunk's coolant riser | none, but the game does not model it yet |
| **Parts** | Everything that wears out is made again from rock and scrap (section 6) | refinery, printer-mill, polymer and ceramic printer, recycler, electronics bench | chips (section 6) |

## 4. The studio on the spiral

Lay the squares 1, 1, 2, 3, 5, 8 and 13 m in turn, each against the long side of the rectangle so
far. They make a 13 by 21 m golden rectangle. The quarter-circle arcs through them make the spiral.

The spiral's eye is the one point that stays put however many squares are added. It is inside the
first 1 m square: 0.59 m in and 0.81 m up from that square's corner (derived, by cutting the golden
rectangle to its limit). **The trunk stands there.**

```
 x=0       3  4  5                        13
 y=21 +-----------------------------------+
      |                                   |
      |  G  GARDEN, 13 x 13 (169 m2)      |
      |  5 m tall: crops, dwarf fig,      |
      |  citrus and banana, mushroom      |
      |  cabinet, bioreactor by D         |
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
| **A** | 1 x 1 | **The trunk** (section 10). The command center's screens hang on its faces | the eye: everything branches from here, and it never moves |
| **B + C** | 1 x 1 and 2 x 2 | **The command center**: one swivel seat facing the trunk's screens, every page of the game on them at once, looking out over the garden | the busiest place. Its design is the in-world screens work's ([in-world-screens.md](in-world-screens.md)); this page only gives it the place |
| **D** | 3 x 3 | **The wet corner**: diverting toilet, shower and basin, washer, behind a frosted screen | the most plumbing, the shortest drains. It touches the garden, where the bioreactor is |
| **E** | 5 x 5 | **Living**: kitchen block, table and chair, bed, wardrobe | the sink on the trunk's edge, the bed furthest from the makers |
| **F** | 8 x 8 | **Life support and industry** | power, coolant and air extraction |
| **G** | 13 x 13 | **The garden** and the first trees | the largest need, so the largest square |

**Machine footprints are Fibonacci rectangles too:** 1 x 1, 1 x 2, 2 x 3 or 3 x 5 m.

**The one wall.** The garden runs at about 75% humidity under 12 hours of lamps. Condensing a litre
out of its own air costs 27 Wh. Let that water leak into 50% studio air and it costs about 105 Wh
(ship-life-support.md section 5), about 16 kWh a day more at 200 L (derived). Damp air also harms
metal powder and electronics. So the garden has one glass wall, with a door. It stays one room to
the eye, with two air spaces.

**Noise, dust and fumes.** Each maker is an enclosed machine with its own extraction into the
trunk's air return.

**The post, honestly.** The eye is not the rectangle's middle: it stands 3.6 m from the nearest wall
and 15 m from the furthest. The trunk is the fixed point for utilities and growth, because the
middle moves with every new square and the eye does not. The ship's deck carries the floor and
ceiling. At district and ship scale, the trunk becomes the spine the mothership plan already has.

## 5. The minimum machines and everything else

**15 machines** (they have ports and run in a simulation):

| # | Machine | Square | What it does | In the catalog today? |
|---|---|---|---|---|
| 1 | Trunk | A | power, water, drains, coolant, air, data; command screens | no (the feed panel, battery and lines, gathered) |
| 2 | Garden array | G | beds and towers, lamps, irrigation with nutrient dosing | in parts |
| 3 | Mushroom cabinet | G | dark, damp shelf, UV flash for vitamin D | in parts |
| 4 | Air and water processor | F | the garden's condenser, CO2 scrubber, water purifier | in parts (air_handler, air_recycler, water_purifier) |
| 5 | Electrolyser | F | oxygen for the air; hydrogen for the refinery | **no** |
| 6 | Bioreactor | G | urine, faeces and inedible plants into nutrient solution | in part (composter) |
| 7 | Kitchen block | E | stove and oven, sink, cold store | in parts |
| 8 | Diverting toilet | D | sends urine and faeces to the bioreactor | toilet, not diverting |
| 9 | Shower and basin | D | | yes |
| 10 | Washer | D | | yes |
| 11 | Refinery | F | asteroid rock into water, gases, metal powder, polymer resin, ceramic powder, phosphate and nitrogen salts | in part (smelter, fuel_refinery) |
| 12 | Metal printer-mill | F | prints metal parts from powder and mills them true | **no** |
| 13 | Polymer and ceramic printer | F | seals, gaskets, containers, insulation, glass, ceramic | **no** |
| 14 | Recycler | F | worn parts and scrap back into feedstock | **no** |
| 15 | Electronics bench | F | assembles and repairs boards | yes |

**6 pieces of furniture** (no ports): the command seat, the bed, a table and chair, a wardrobe, the
workbench, the stock racks.

**Items live in storage, not on the floor:** the mug, the kettle, the hammer, feedstock, spare parts.
The places tree (the Inventory page) already holds items in containers. Splitting machines,
furniture and items is most of the cure for "scattered furniture and machines".

## 6. The industry, and how it scales from one person to the mothership

**The chain:**

1. Rock arrives through the trunk's hatch.
2. The refinery bakes out its water, carbon gases and nitrogen. The electrolyser's hydrogen reduces
   the iron and nickel to metal powder. The refinery keeps the phosphate and the silicate.
3. The printers make parts.
4. The recycler returns worn parts to feedstock.
5. The electronics bench builds boards.

**What one person cannot make: chips.** They come from the ship's fab or stores. The game says so
where a player meets it.

**The same five makers at every size.** Only build volume and throughput change, and those are data
rows (infinite-of-x). Each size prints the parts of the next size up.

**The spiral grows the same way. The trunk stays put through every step:**

| Squares | Rectangle | What it is |
|---|---|---|
| up to 13 | 13 x 21 m, 273 m2 | the minimum studio, one person, the first fruit trees |
| + 21 | 21 x 34 m, 714 m2 | the one-person plot already decided: a second garden, bigger makers or a second person, hens or rabbits on garden residues |
| + 34 | 34 x 55 m, 1,870 m2 | the household plot already decided: five people's gardens, the warm orchard, a temperate orchard with its hive |
| + 55 | **55 x 89 m, 4,895 m2** | **the acre: the household's own cattle (section 8)** |
| + 89, 144 ... | | a neighbourhood's herd and park, a district |
| 19 squares past the studio | about 121 x 196 km | a square wider than the mothership's 100 km |

**The acre comes back.** Today's 55 by 89 m homestead is exactly the rectangle the spiral reaches
when the 55 m square is added. It comes back as a grown spiral with a reason for every square, not a
box filled with scattered machines.

## 7. Heights: Fibonacci upward too

A square's clear height is the next Fibonacci number above what grows or works there:

| Height | What it holds | Why that height |
|---|---|---|
| **3 m** | living, the wet corner, the command center, the makers | a home's ceiling |
| **5 m** | the garden with dwarf fig, citrus and banana; a temperate orchard on M9 or M26; the barn | dwarf banana grows "2.5-4 metres" (RHS); M26 apple "2.4-3m"; MM106 "3-4m" (RHS). The barn's height is judgement, not sourced |
| **8 m** | nut trees, semi-dwarf fruit | hazelnut: "Expect plant size to be 15 feet high" (4.6 m, USU) |
| **13 m** | coppice timber, bamboo | willow stems "can reach 7-8 m in height at harvest" (Forest Research); moso bamboo culms 8.6 to 12.8 m (Yen 2016) |
| **open** | forest trees: oak, redwood, full-size fruit | on Drum 1's floor, about 250 m of air stand above the plots (the drum's 250 m radius) |

**Inside a drum, the tall squares need no roof.** The orchards, timber and pasture stand on the
drum floor under the sunline, which lights them. Only a studio sealed on its own (in the spine, or
anywhere outside a drum) needs these heights as real ceilings. The design keeps the heights, so it
works in both places.

## 8. Cattle

### 8.1 The unit: a cow, her calf and last year's steer

**Welfare sets the minimum at two animals.**

- RSPCA (beef standards, August 2026): "Cattle have a strong instinct to herd, so they should not be
  isolated."
- Certified Humane (2019): "They are herd animals and, if possible, should not be left in
  isolation."
- Neither gives a number.

A cow calves once a year: "Gestation length in cattle is approximately 283 days" (Missouri G2029),
with a "Calving interval ... 365 days or less" (UNL). Calves wean at about "205 days (7 months)"
(MSU). Finishing takes time:

- grain-fed cattle reach slaughter weight at "12 to 18 months old"
- grass-finished cattle "can take 22-30+ months" (UMaine)

So the smallest unit that gives beef every year is **a cow, this year's calf and last year's steer:
three animals.** It is never fewer than two, and it yields **one steer a year.**

**Two breeds**, because the household and the neighbourhood want different amounts of beef:

| Per unit per year | Standard beef cow | Dexter |
|---|---|---|
| Cow | 500 to 600 kg | "300 – 350 Kg's", "92cm – 107cm at the shoulder" (Dexter Cattle Society) |
| Boneless beef from the steer | 227 to 281 kg (UNL: "approximately 570 pounds of product" from a 1,400 lb steer; derived at 57 to 65% cut-out of a 399 to 433 kg carcass: UNL's 880 lb, and USDA NASS's 2025 average steer, 955 lb) | 80 to 145 kg (derived: "carcase weights of between 145 – 220 Kg's", at the same cut-out, not verified for this breed) |
| People fed at the US average (25.65 kg a year, USDA ERS 2025) | 9 to 11 | 3 to 6 |
| People fed at one quarter-pound burger a week (5.9 kg a year) | 38 to 47 | 14 to 25 |
| Feed, dry matter | 8.9 to 9.7 t (derived: 22.3 kg per kg of carcass, the US whole-herd figure, Rotz et al. 2019) | 6.2 to 7.3 t (derived from body-weight intake rules; no Dexter source) |

**The recommendation:**

- **a Dexter unit for one household:** beef for a household of five at about the US average
- **standard cattle in a neighbourhood herd:** they turn feed into beef more efficiently, about 33 kg
  of feed per kg of boneless beef against 43 to 91 for the Dexter (derived)

### 8.2 What one standard unit needs, every day

| Need | Amount | Source |
|---|---|---|
| Feed | 24 to 26 kg dry matter | derived from the whole-herd figure; the per-head sum of the intake rules agrees (cow "2.3% to 2.5%" of body weight lactating, UNL BeefWatch; steer "3% ... (21 lbs)" at 700 lb, UNL G2095) |
| Drinking water | 98 to 137 L | NRC table via NDSU AS1763 and Alabama ANR-2436: lactating cow 64 to 76 L, steer 30 to 48 L, calf 5 to 13 L at 21 C |
| Heat given off | 1.6 to 2.2 kW | CIGR 1984: lactating cow 903 to 1,078 W at 600 kg; fattening cattle 554 to 860 W; calves 228 to 336 W |
| CO2 out | 14 to 19 kg | derived: "185 litres per hour per heat production unit" (Pedersen 2008), 0.200 m3 an hour at house level |
| Enteric methane | 410 to 450 g (150 to 164 kg a year) | EPA inventory model: beef cow 95 kg a year, feedlot cattle 44, calves 11 |
| Manure and urine | 97 kg wet, 10.5 kg dry; 413 g N, 76 g P (151 kg N and 28 kg P a year) | USDA NRCS handbook Table 4-8 (from ASAE D384.2) |
| Housing floor | about 32 m2 bedded and loafing, inside a 64 m2 barn (an 8 x 8 square) | RSPCA E 4.2: 8.5 m2 at 500 to 599 kg, 7.0 at 300 to 399, 3.3 under 100 kg; calving boxes "must be at least 12m²" |
| Pasture | "From no later than five months of age, cattle must have permanent access to pasture during the entire grass growing season" | RSPCA E 8.1 |

### 8.3 What the feed costs in light, and in space

Under lamps, crops turn light into dry matter at "0.4 to 0.7 g biomass per mol of incident photons"
(Bugbee 1995, NASA). On the sunline's 28 mol a day from 2.8 umol/J lamps, that works out as follows
(derived):

- 2.78 kWh of lamp light per m2 a day
- 4.1 to 7.2 kg of dry matter per m2 a year, one to two times the best desert alfalfa ("14.6 t/A",
  UC Davis 2019, 3.3 kg per m2)
- **142 to 248 kWh of lighting per kg of feed**

**One standard unit's feed therefore needs:**

- 1,240 to 2,360 m2 of lit pasture or fodder
- **144 to 273 kW of lighting, day and night**, the lighting of 15 to 29 people's whole plant diets

**One kg of boneless beef costs 4,720 to 8,250 kWh**, and a 113.4 g quarter-pound patty 535 to 936
kWh. All-forage beef needs about twice the feed (Capper 2012: grass-fed takes 1.95 times the feed),
so 1,043 to 1,825 kWh a patty.

**What this does to the ship:**

- At the US average, beef adds 14 to 24 kW to a person's 10.8 kW.
- At one burger a week, it adds 3 to 6 kW.

Reactor and radiator scale with it (closed-loop-test.md 6.4: about 67 m2 of radiator per 10.8 kW).
**Beef is the single most expensive thing a person can choose to eat aboard, and the game should show
that cost in words where the choice is made.**

**What makes it cheaper:**

1. **Graze the drum floor the sunline lights anyway.** Parks, orchard understorey and the farm band
   are lit for people already, and grazing meets RSPCA's pasture rule. The master plan already proposes
   livestock "as pasture in the farm band (rotational paddocks ...)", not yet decided. This is the recommended home
   for cattle.
2. **Feed the gardens' residues first.** Straw and stover are roughage: wheat straw's organic matter is 48.4%
   digestible, soybean straw's 52.8% (Feedipedia). Cattle eat "~1.25% of body weight in
   straw" with energy and protein added (Manitoba). Five people's residues are 10 to 15% of a
   standard unit's feed (derived). Ordinary potato haulm carries glycoalkaloids, so only
   low-glycoalkaloid haulm is safe (Kilama 2024).
3. **Do not build "fodder machines".** Sprouted barley loses feed: "there is most commonly a DM loss
   ranging from 7% to 47%" and "there were no substantiated examples of DM gains above the original
   grain DM input" (MLA 2003). The game models sprouting as a loss.
4. **Cultivated beef, for comparison:** about 22 kWh of factory electricity per kg of meat cells
   ("22.3 kWh/kg meat cells", Sinke 2023). That is 200 to 370 times less than lamp-fed cattle. The
   game can offer both and show each cost.

### 8.4 The cattle's loop

1. The gardens' residues and the pasture feed the herd.
2. The herd's manure goes to an **anaerobic digester** beside the barn. "The microorganisms in the
   digester do not consume P and K", and "total nitrogen into the digester will equal the total
   nitrogen leaving" (Penn State). So the digestate carries the nutrients back to the pasture and the
   fodder.
3. The digester makes about 1.2 to 1.3 m3 of methane a day per unit (derived: EPA's B0 of 0.17 m3 per
   kg of volatile solids, at 90%). That is about half a kilowatt of heat. **The digester is there to
   close the nutrient loop and kill pathogens, not to make power.**
4. **Enteric methane must leave the air.**
   - The barn is its own air zone. Its extract goes through a methane oxidiser or into the
     digester's gas line.
   - Feed additives cut it. With 3-NOP: "−22.2 ± 3.33%" in beef cattle (Dijkstra 2018). With
     Asparagopsis seaweed: "reduced enteric CH4 yield 45 and 68%" (Roque 2021), though "DMI decreased
     14%" at the high dose.
5. The pasture's crops fix 36 to 39 kg of CO2 a day for a standard unit (derived). That is the
   carbon the herd, its manure and its digester give back. **The herd's air closes the way a
   person's does: grow its food and the air comes with it.**

### 8.5 Breeding without a bull

**Artificial insemination with frozen semen:**

- Straws are kept in liquid nitrogen. "The temperature of liquid nitrogen is -320 degrees F", and
  "Damage to sperm occurs at temperatures as low as -110 degrees F" (Missouri G2018).
- Tanks hold 120 to 4,500 straws, with a "static holding time ... can range from 13 days to 24 weeks"
  (Arizona AZ2153).
- Semen "stored for 40, 50 and 60 years" showed no effect "on sperm characteristics after thawing"
  (Bryła 2024).

So **the ship keeps the cattle gene bank and the liquid nitrogen.** A home keeps a small tank,
refilled from the ship. Sires for Dexters must be chosen with the breed's dwarfism gene in mind (not
researched yet).

## 9. Trees

**The warm orchard comes first: in the studio's 5 m garden square.**

| Tree | Mature height | Pollination | Chill |
|---|---|---|---|
| Dwarf fig ('Petite Negri') | "grows to 4-6 ft." (UMD) | "parthenocarpic, meaning the fruit develop without pollination" (UF/IFAS) | "do not require more than 100 hours" below 45 F |
| Dwarf citrus (on 'Flying Dragon') | "under 6 feet" (UC) | "self-pollination takes place regardless of pollinators" (UF/IFAS); some mandarins need a partner | none, but flowers best after a cool spell of 15 to 20 C or 60 days of drought (UF/IFAS HS1399) |
| Dwarf Cavendish banana | "1-3 m" (NParks), "2.5-4 metres" (RHS) | "develop parthenocarpically (without pollination)" | none. Growth "stops at 50°F (10°C)" and is best at 26 to 28 C |

None of them needs a bee or a winter. Two figs, two citrus and a banana take about 23 m2 of the
garden square's spare 47 m2 and about 2.7 kW of light at the sunline's 28 mol (derived). Citrus
leaves saturate at about that light (Jifon and Syvertsen 2003: "500 to 700 micromol m-2 s-1 ... was
sufficient"), and banana is "moderately shade tolerant".

**The temperate orchard comes with the household plot (the 34 m square), 5 m tall.** Apples on M9 or
M26 are among the most productive things a square can hold:

- a mature tall-spindle orchard yields 66 to 94 t/ha a year (derived from Robinson's "1,400-2,000
  bu/ac", at 42 lb a bushel)
- about 3.1 m2 per tree
- 27 to 38 m2 grows 250 kg of fruit, 50 kg each for five people (derived)

**Apples bring three requirements:**

1. **Bees.** "Apples are self-unfruitful crops" (Iowa State) and are "strongly cross pollinated"
   (Texas A&M). The household's hive (the operator's 2026-11-13 decision "Each homestead gets its own
   hive") belongs in this square.
2. **A winter.** Commercial apples need "1,000 to 2,200 hours" below 45 F; low-chill 'Dorsett Golden'
   needs 350 and 'Anna' 400 (Texas A&M). Warm spells undo chill, which is "reversible by high
   temperatures (16-24°C)" (González Noguer 2023). So the temperate orchard has its own climate and
   one unbroken cold spell a year: about 15 days for 'Dorsett Golden' (derived). It cannot share air
   with the bananas.
3. **More light.** Fruit sizes well above "50%" of full sun and colours above "70%" (UVM). Against a
   60 mol summer day, that is 30 to 42 mol at the fruit. So the temperate orchard gets a brighter
   sunline: 4.17 kWh per m2 a day at 42 mol (derived).

**Roots.** Fruit trees need "a depth of at least 3 feet" of soil (OSU, 0.91 m). Pots of "45-50cm"
work for dwarf apples with root pruning (RHS). But potted citrus "became root-bound" after about five
years, and the advice is "only be planted in the ground" (UF/IFAS CUPS). So orchard squares carry
beds of soil about 1 m deep. On the drum floor that is the ground. In a sealed studio, the floor must
carry it.

**Timber is a luxury, and the doc says so.**

- Coppice willow gives "7 to 12 oven dried tonnes per hectare per annum" on a three-year cycle
  (Forest Research).
- Bamboo can "reach 30 to 40 tonnes of dry matter per hectare" (FAO).

Under lamps, a kilogram of dry wood costs 140 to 250 kWh if trees used light as well as crops do.
At the coppice's field yield it is closer to 1,000 kWh (derived). The refinery's metal and resin are
the building materials. Trees earn their place by fruit, shade and the drum's own planning rules (3
trees in view, 30% canopy: mothership master plan 3.13), with coppice prunings as a slow source of
wood.

**The game's tree data needs a pass.** Every tree row in `data/plants.csv` lacks `area_per_plant_m2`
and its light targets. The apple's yield (4 to 16 kg a tree) and the banana's (4.5 to 9 kg a bunch)
sit well below the sources (a dwarf apple 22.7 to 68 kg, OSU; a banana bunch 11.3 to 22.1 kg, UF/IFAS
and Langdon 2008). There is one apple row, with no rootstock.

## 10. The trunk and the lines from the ship: no dinky lines

**The rule: size every line for the largest home the plot can become, not for the studio.** The
studio's trunk is built once and never moves, so it is sized for the acre.

**The acre's design load (sealed, every gram lamp-grown):**

| Load | Amount |
|---|---|
| five people, their gardens included | 54 kW |
| one standard cattle unit's feed lighting | 144 to 273 kW |
| the orchards | about 10 kW |
| the makers at full tilt | about 30 kW (judgement; no source yet) |
| **total, with margin** | **238 to 367 kW: design for 500 kW** |

On a drum, the pasture's light is the sunline's and the line carries much less. The trunk is still
sized for the sealed case, so the same design works anywhere.

| Line | Size for the acre | How it was sized |
|---|---|---|
| **Power** | medium voltage to the trunk (27.6 A at 11 kV), a transformer at the trunk, 760 A at 400 V three-phase inside (440 A at 690 V) | 500 kW at power factor 0.95 (derived). For scale, 760 A is a commercial building's service, not a house's |
| **Coolant, supply and return** | **two DN100 lines**, 12 L/s each way | every watt ends as heat: 500 kW at a 10 K rise is 11.9 L/s (derived); DN80 at copper's limit of "8 feet per second" (2.44 m/s, Copper Tube Handbook), DN100 at a quieter 1.5 m/s. **The biggest pipes in the trunk are coolant, not water** |
| **Water and fire main** | **DN150** (DN80 if the barn and workshop use water mist) | fire sizes it. The sprinkler standard (NFPA 13 via its 2021 errata and NFSA TechNote 432) gives Ordinary Hazard Group 2 "0.2/1500" plus a 250 gpm hose allowance for 60 to 90 minutes: at least 2,082 L/min, which is DN150 at 2.44 m/s (derived). A home alone ("Light 0.1/1500", 100 gpm hose) needs 946 L/min, DN100. Water mist used "30% of the amount of water" in one study (Farrell 2023). Daily water is tiny beside this: about 0.4 m3 for five people and 0.1 for the cattle |
| **Soil stack and drains** | to the plumbing code's fixture units | not sized here; the residues stay home (bioreactor and digester), so nothing solid goes to the ship |
| **Gases** | nitrogen and oxygen make-up, liquid nitrogen for the semen tank | small flows; nitrogen is the asteroid's biggest yearly delivery (section 11) |
| **Data** | a single-mode fibre bundle with spare strands | the command center and every machine; size is never the limit |
| **Freight** | a hatch for rock, feed and parts | a household with a refinery takes 5 to 20 t of rock a year (section 11); a cattle unit fed from the ship's farms takes 9 t of feed |

**Against today's 3/4-inch main:** at 2.44 m/s that pipe carries about 46 L a minute (derived), 1/46th
of a barn's fire demand. In the game, a line's size should show it can do the job: thick lines at the
trunk, thinning at each branch, from data, the way real buildings are built.

## 11. What the asteroids must supply, per person per year

A carbonaceous (CI-type) asteroid holds every element that leaks. Lodders, Palme and Gail (2009),
Table 3, "Abundances in CI-chondrites based on the Orgueil meteorite":

| Element | ppm by mass |
|---|---|
| hydrogen | 19,700 |
| carbon | 34,800 |
| nitrogen | 2,950 |
| phosphorus | 967 ("The average P abundance in Orgueil from 9 analyses is 967 ± 90 ppm.") |
| iron | 185,000 |
| nickel | 10,800 |

Lodders (2019): CI chondrites have "high water content (around 15-20%) in the form of crystal water
(in epsomite) and in hydrated silicates".

| Loss | Today's recovery | Rock | Tight hull, residue loop at 99% | Rock |
|---|---|---|---|---|
| Water | 98% of 85 L a day: 621 kg | **3.1 to 4.1 t** | only what leaks with the air | small |
| Nitrogen, air leak | NASA's per-module leak, 0.02 kg air a day (0.01 measured): 5.5 kg N | **1.9 t** (0.9) | the same, unless the hull is tighter | 0.9 to 1.9 t |
| Nitrogen, biological | BIOS-3 kept about 40%: 2.8 kg of 4.65 lost | 0.95 t | 47 g | 16 kg |
| Phosphorus | 20% kept (assumed): 0.88 kg | 0.91 t | 11 g (1.1 g at 99.9%) | 11 kg (1.1 kg) |

How each row was worked out (derived):

- **Water:** 621 kg ÷ 0.15 to 0.20 water in the rock.
- **Air leak:** 0.02 kg a day × 365.25 × 0.755 nitrogen by mass = 5.5 kg, and ÷ 0.00295 = 1.9 t.
- **Biological nitrogen:** 4.65 kg × the share lost, ÷ 0.00295.
- **Phosphorus:** 1.10 kg a year taken up × the share lost, ÷ 0.000967.

**The need is the largest row, not the sum,** because one tonne gives all of them at once:

- 3 to 4 t of rock a person a year with today's recovery, and water runs out first
- 1 to 2 t with a tight hull and a 99% residue loop, and nitrogen runs out first

**Cattle add their own losses.** A standard unit cycles 151 kg of nitrogen and 28 kg of phosphorus a
year through its manure (section 8.2). At 99% retention that is 1.5 kg N and 0.28 kg P to replace,
about 0.5 t of rock (derived), within the person's figure. The game's homes today leak 0.35 kg of
nitrogen a day, **43 t of rock a person a year**, because each of 26 rooms counts as a module
(`data/life_support.ron`). A studio with a glass wall and a barn counts as three. The leak of a
studio-sized hull is the number nobody has a source for yet, and it decides the tonnage more than
anything else.

## 12. What the ship provides, and what the home does itself

**The ship provides:**

- power at medium voltage
- heat rejection
- a fire main
- the rock, mined and delivered to the trunk's hatch
- chips
- the cattle gene bank and liquid nitrogen
- radiation shielding (211 t of water a person: closed-loop-test.md 6.7)
- the farm band's shared pasture
- the hangar and the market

**The home closes for itself:** food, air, water and nutrients, its own parts, and, once it has grown
to them, its orchard and its herd.

## 13. The build, in rungs

Each rung leaves the game working.

1. **The data model.**
   - Split machines, furniture and items.
   - Keep one machine catalog, `data/machines/catalog.ron`, that every home names.
   - Store positions relative to the trunk.
   - Give lines sizes from `data/piping/pipe_materials.ron`, with the trunk's lines added as rows that
     carry their sources.
2. **The minimum studio** (`data/homes/studio.ron`) as the default start, checked by the closed-loop
   test (closed-loop-test.md section 8).
   - Build the missing machines.
   - Make the garden square 5 m tall, with the warm orchard.
   - Delete the Earth-only machines from ship homes.
3. **The studio editor.**
   - Squares and heights, the trunk, and machines that snap to Fibonacci footprints.
   - A loop panel: food, air, water, nutrients, power, parts.
   - The ship-scale tools go to a separate Dev ship editor, and the old room-box editor is deleted.
4. **Grow by squares:**
   - the 21 m square: small livestock, a second person
   - the 34 m square: the household, the temperate orchard and its hive
   - the 55 m square: the barn, the digester, the pasture and a Dexter unit

   Along the way, the tree rows in `data/plants.csv` get their areas, light targets and sourced
   yields, and cattle get their per-head needs from section 8.2 in `data/livestock/care.ron`.
5. **Only then, variants:** row houses, the apartment and the household homestead, as studios grown
   to their size.

## 14. Decided, and open

**Decided by the operator, 2026-12-11:**

- the minimalist habitat as the base to work up from
- cattle aboard, with everything scaled for them, lines included
- trees "if possible": this page finds they are

**Still open:**

1. **Park or delete** the six developer drafts and today's acre homestead? The direction above
   implies it, but he has not said which.
2. **The one glass wall around the garden** (section 4), or one air space at about 16 kWh a day more?
3. **Cattle per household or per neighbourhood.** A Dexter unit on the acre, or standard cattle in
   the farm band's shared pasture? The recommendation is both: the acre for a household that wants
   its own, the farm band as the default, because it shares light the drum pays for anyway.
4. **The temperate orchard's winter.** Is a cold spell a year acceptable in the game (an unbroken 15
   to 90 days, depending on the variety), or are low-chill apples and the warm orchard enough?

## Sources

Every figure below was read on 2026-12-11. The date after each title is the source's own.

**Asteroids**

- Lodders, Palme and Gail, "Abundances of the elements in the solar system" (2009), Table 3. https://www.arxiv.org/pdf/0901.1149
- Lodders, "Solar Elemental Abundances" (2019). https://arxiv.org/pdf/1912.00844

**Cattle**

- Rasby, "Determining how much forage a beef cow needs per day", UNL BeefWatch (31 Jan 2024). https://beef.unl.edu/beefwatch/2024/determining-how-much-forage-beef-cow-needs-day
- Reiling, "Market Beef Performance Measures and Values", UNL G2095 (rev. Jan 2023). https://extensionpubs.unl.edu/publication/g2095/na/html/view
- Meehan et al., "Livestock Water Requirements", NDSU AS1763 (rev. Feb 2026). https://www.ndsu.edu/agriculture/sites/default/files/2026-02/as1783.pdf
- Mullenix and Brantley, "Water Requirements of Beef Cattle", Alabama Extension ANR-2436 (rev. June 2024). https://www.aces.edu/blog/topics/beef/water-requirements-of-beef-cattle/
- CIGR, "Report of Working Group on Climatization of Animal Houses" (1984). https://www.cigr.org/sites/default/files/documets/CIGR-Workinggroupreport1984.pdf
- Pedersen et al., "Carbon Dioxide Production in Animal Houses", CIGR Ejournal (Dec 2008). https://edepot.wur.nl/22415
- US EPA, GHG Inventory 1990-2022, Annex 3 Part B (Apr 2024). https://www.epa.gov/system/files/documents/2024-04/us-ghg-inventory-2024-annex-3-additional-source-or-sink-categories-part-b.pdf
- Dijkstra et al., J. Dairy Sci. 101(10) (2018). doi:10.3168/jds.2018-14456
- Roque et al., PLOS ONE 16(3): e0247820 (17 Mar 2021). https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0247820
- USDA NRCS, Agricultural Waste Management Field Handbook, Ch. 4 (Mar 2008). https://directives.nrcs.usda.gov/sites/default/files2/1712930943/17165.pdf
- RSPCA welfare standards for beef cattle (Aug 2026). https://science.rspca.org.uk/documents/d/science/beef_cattle_welfare_standards_2026_web
- Humane Farm Animal Care, beef cattle standards (June 2019). https://certifiedhumane.org/wp-content/uploads/Std20.BeefCattle.5H.pdf
- Thomas, Missouri Extension G2029 (Mar 2021). https://extension.missouri.edu/publications/g2029
- Rasby and Meyer, UNL BeefWatch (1 Dec 2023). https://beef.unl.edu/beefwatch/2023/cow-herd-report-card-ii-measures-performance
- Karisch, MSU Extension P2555. https://extension.msstate.edu/publications/early-weaning-beef-calves
- Knight, UMaine Bulletin #1072 (2020). https://extension.umaine.edu/publications/1072e/
- Saner and Buseman, UNL BeefWatch (2024). https://beef.unl.edu/beefwatch/2020/how-many-pounds-meat-can-we-expect-beef-animal
- Dexter Cattle Society, "Why Dexters?". https://www.dextercattle.co.uk/the-breed/why-dexters/
- Spanyers and Hall, "Semen Handling 101", Arizona AZ2153 (Aug 2025). https://www.extension.arizona.edu/sites/default/files/2025-09/az2153-semen-handling-101.pdf
- Thomas and Andersen, Missouri Extension G2018 (Mar 2021). https://extension.missouri.edu/g2018
- Bryła et al., Animal Science Papers and Reports 42(3) (2024). https://reference-global.com/article/10.2478/aspr-2023-0034
- USDA NASS, Livestock Slaughter 2025 Summary (Apr 2026). https://esmis.nal.usda.gov/sites/default/release-files/795870/lsan0426.pdf
- USDA ERS, Meat supply and disappearance tables, beef (run 30 Nov 2026). https://www.ers.usda.gov/media/5531/meat-supply-and-disappearance-tables.xlsx

**Feed**

- Bugbee, "The components of crop productivity", ASGSB Bulletin 8(2) (1995). https://ntrs.nasa.gov/citations/20040090014
- DeBen and Putnam, 2019 California Alfalfa Variety Trials, UC Davis (Dec 2019). https://alfalfa.ucdavis.edu/sites/g/files/dgvnsk12586/files/media/documents/APR-2019_0.pdf
- Rotz et al. 2019, as reproduced by S. Place, UC Davis presentation. https://nasfc.ucdavis.edu/sites/g/files/dgvnsk6461/files/inline-files/Sara%20Place.pdf
- USDA ERS, Livestock and Meat Domestic Data documentation (29 Sep 2026). https://ers.usda.gov/data-products/livestock-and-meat-domestic-data/documentation
- Capper, "Is the Grass Always Greener?", Animals 2(2) (2012). https://www.mdpi.com/2076-2615/2/2/127/htm
- Meat & Livestock Australia, NBP.332 (Oct 2003). https://www.mla.com.au/contentassets/fe41462b573d4125a823e01a56572dad/nbp.332_final_report.pdf
- Feedipedia: wheat straw https://feedipedia.org/node/12758 and soybean straw https://feedipedia.org/node/19916
- Manitoba Agriculture, straw for wintering beef cows. https://gov.mb.ca/agriculture/livestock/beef/straw-as-an-alternative-roughage-source-for-wintering-beef-cows.html
- Kilama et al., Frontiers in Animal Science 4 (4 Jan 2024). https://www.frontiersin.org/articles/10.3389/fanim.2023.1242989/full
- Penn State Extension, digestion of dairy manure (3 Mar 2026). https://extension.psu.edu/fate-of-nutrients-and-pathogens-during-anaerobic-digestion-of-dairy-manure
- Sinke et al., Int J Life Cycle Assess 28 (12 Jan 2023). https://doi.org/10.1007/s11367-022-02128-8

**Trees**

- RHS, "Rootstocks for fruit". https://www.rhs.org.uk/fruit/fruit-trees/rootstocks
- RHS, Musa 'Dwarf Cavendish'. https://www.rhs.org.uk/plants/56394/musa-acuminata-dwarf-cavendish-aaa-group-f/details
- NParks, Musa 'Dwarf Cavendish'. https://nparks.gov.sg/florafaunaweb/flora/8/0/8036
- Oregon State EC 819 (rev. Jan 2025). https://extension.oregonstate.edu/sites/default/files/catalog/auto/EC819.pdf
- Iowa State, "Growing Apples in the Home Garden" (May 2026). https://yardandgarden.extension.iastate.edu/how-to/growing-apples-home-garden
- Texas A&M EHT-017, "Apples". https://agrilifeextension.tamu.edu/wp-content/uploads/2025/05/Apples.pdf
- UC Ventura, citrus FAQ. https://ucanr.edu/county/cooperative-extension-ventura-county/answers-frequently-asked-questions-about-citrus
- UF/IFAS RFAA092, "Pollination of Citrus by Honey Bees". https://extensionentomology.tamu.edu/wp-content/uploads/sites/5/2015/04/Pollination-of-Citrus-by-Honey-Bees.pdf
- UF/IFAS HS27, "The Fig" (rev. Oct 2019). https://ask.ifas.ufl.edu/publication/MG214/pdf
- UMD Extension, "Growing Figs in Maryland" (20 Jan 2026). https://extension.umd.edu/resource/growing-figs-maryland
- UF/IFAS HS10, bananas (rev. Nov 2016). https://ask.ifas.ufl.edu/publication/MG040/pdf
- Langdon et al., Scientia Horticulturae 115 (2008). https://era.dpi.qld.gov.au/id/eprint/932/1/1-s2.0-S0304423807003366-main.pdf
- UF/IFAS HS1399, citrus flowering (Dec 2020). https://ask.ifas.ufl.edu/publication/HS1399/pdf
- UF/IFAS CMG19, CUPS (rev. Aug 2026). https://ask.ifas.ufl.edu/publication/HS1304/pdf
- Jifon and Syvertsen, Tree Physiology 23 (2003). doi:10.1093/treephys/23.2.119
- UVM, "Light interception into canopies". https://www.uvm.edu/d10-files/documents/2024-06/Lightinterceptionbyappletreecanopies.pdf
- Robinson, "A Vision for Future Apple Orchards" (2019). https://extension.usu.edu/productionhort/files/Vision_for_Future_Apple_Orchards.pdf
- González Noguer et al., Frontiers in Horticulture (20 July 2023). doi:10.3389/fhort.2023.1217689
- USU, "Hazelnuts in the Home Orchard" (Jan 2011). https://extension.usu.edu/yardandgarden/research/hazelnuts-in-the-home-orchard.php
- Forest Research, short rotation coppice. https://www.forestresearch.gov.uk/tools-and-resources/fthr/biomass-energy-resources/fuel/energy-crops/short-rotation-coppice
- Christersson and Verma, FAO Unasylva 223 (2006). https://www.fao.org/4/a0532e/a0532e07.htm
- Yen, Botanical Studies 57:10 (2016). doi:10.1186/s40529-016-0126-x
- RHS, "Fruit in containers". https://www.rhs.org.uk/fruit/fruit-trees/containers

**Lines**

- Copper Development Association, Copper Tube Handbook (2019), p. 14 (via a third-party copy). https://www.inspectapedia.com/plumbing/Copper-Tube-Handbook-CDA.pdf
- NFPA Errata 13-22-1, NFPA 13 2022 Table 19.2.3.1.1 (31 Aug 2021). https://docinfofiles.nfpa.org/files/AboutTheCodes/13/Errata_13_22_1.pdf
- NFSA TechNotes #432 (28 Jan 2020). https://nfsa-files.s3.us-west-1.amazonaws.com/files/67440741e0650-2020.01.28%20TechNotes%20432OCR.pdf
- Farrell et al., Fire 6(2):40 (2023). https://www.mdpi.com/2571-6255/6/2/40

Every other figure is quoted from the repository documents named beside it.
