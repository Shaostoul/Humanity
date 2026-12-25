# Ore to parts: real rock, feedstock, and 3D printing as the way most things are made

**Status (2026-12-22): all seven rungs are built**: true weights in grams, real rock and the refinery, the home's
printers, the recycler and the scales, the bead pipe and the freight door, the tug, the dock's printer and the shared
hauler, and the yard. Section 9 lists the rungs in order, and what each left for later. **Owns:** how rock becomes material, how material moves, what prints it, and the rule that no
recipe makes matter from nothing. **Beside it:** [crafting.md](crafting.md) (recipes, hand tools,
grades, the queue), [drone-mining.md](drone-mining.md) (the trip to the rock), [slag.md](slag.md)
(what is left), [minimum-home.md](minimum-home.md) section 7 and [home-grid.md](home-grid.md) section 3
(the machines and where they stand), [home-machines.md](home-machines.md) (what a machine row holds).
**The facts:** [2026-12-22-real-ore-and-printing.md](../reference/findings/2026-12-22-real-ore-and-printing.md).
**The sums:** [rock-to-things.js and chain-sums.js](../reference/research/2026-12-22-ore-and-printing/README.md);
a number marked "computed" comes from there, and one marked "proposed" is this plan's own.

## 1. What the operator said, and how it is read

2026-12-22, asked whether to change the ores, the recipes and the asteroids together:

> "Yeah, let's do that. We'll have really advanced 3D printers in the future so let's make sure we
> design around that. Like filaments and bearings and other forms of transmitting material filament
> like. We're not really concerned about dollar value. We need sheer volume."

2026-11-24 ([minimum-home.md](minimum-home.md)):

> "We obviously have 3D printers, refineries, etc. But we want to scale all of that tech to be usable
> for a single human up to building stuff like the mothership."

**How this plan reads it** (a reading, not his words; correct it if it is wrong):

- "Bearings" are small balls that roll and pour down a pipe to a printer, beside filament on a spool.
  The game calls them **beads**. A real machine already prints steel from grains like these.
- "Sheer volume" is tons. Rare metals stay rare in the rock, and people get enough by working
  through a great deal of rock, never by finding rich ore.
- Price steers nothing here. Colony's market page stays as it is: facts about Earth.

## 2. The answers in short

- **Rock is just rock.** A drone brings home no gold ore, copper ore or iron ore any more, but stony,
  carbonaceous or metallic rock by weight, and a table says what is in every tonne of each.
- **A refinery takes a tonne apart and throws nothing away.** One tonne of stony rock gives about 272
  kg of iron, 17 kg of nickel, 90 g of copper and 0.22 g of gold; what is left is slag, which is
  hull armour, blocks, glass and soil.
- **One home refinery running all year** works through 88 t of rock (computed): 24 t of iron, 1.5 t of
  nickel, up to 1 t of aluminium, 8 kg of copper, 139 g of platinum, 19 g of gold and 5 g of silver.
  So steel and aluminium are never short, **platinum is easier to come by than silver**, and copper is
  the metal to be careful with. House wiring becomes aluminium.
- **Material is counted in grams**, shown as g, kg or t. A gold ring takes 21 g of gold, not a 5 kg bar.
- **A printer works out a part by itself**: the part's own weight of its own material plus a small
  loss. No recipe to write. Of about 320 simple things of one metal, plastic, glass or ceramic (tools,
  cookware, dishes, helmets, jewelry), only 55 have a recipe today; most of the rest become things a
  person can make (section 6 says which do not, and why).
- **The same chain at every size**, from the pod's printer (5 kg an hour) to the yard that lays a new
  ring (40,000 t an hour, computed from the master plan). Each size prints the parts of the next.
- **Where this is beyond today:** the home printer is fast and fine at once, about 10 times today's fine
  metal printers for a fifth of the electricity of today's coarse ones, and the yard's heads are about
  550 times the fastest real one read. Section 5 has the table, and the game shows it.
- **A test weighs every recipe.** Today 53 of 393 make more than goes in and 212 lose over half.

## 3. Grams come first

Everything else rests on this. Amounts in the game are whole numbers of items, and they stay so.

- **An item id that ends in `_g` is counted in grams** (`steel_beads_g`); every other id ends in `_0` as
  now and is counted each (a hammer is one). The name itself says it, so a save, a trade message, a page
  on the website and a mod all know without looking anything up. Such a row weighs 0.001 kg, and its
  volume comes from its material's density in `data/materials.csv` (steel in a heap: 0.00021 litres a
  gram), never rounded to 0. A test holds every row to that.
- **The ceiling** is 4,295 t of one material in one place (a 32-bit whole number), far past any home.
  The rock in an asteroid and the ship's own stores are tonnes in 64-bit decimals.
- **Less than a gram is kept, not lost.** A refinery holds the fraction of each metal it has not poured
  yet, the way the garden's basket keeps a part of a radish (`farming/basket.rs`).
- **One place turns an amount into words** ("850 g", "12.4 kg", "3.1 t", or "x3" for things counted
  each), and every page uses it. Buttons that step by one step by a useful lump of a material: 100 g,
  1 kg, 100 kg.
- **Prices are per kilogram** for a material, rounded once for the whole amount.
- **Found while surveying, fixed in rung 1:** finishing a craft tells the quests once for every unit made,
  so pouring 3 kg would send 3,000 messages; it sends one with a count.

Why not kilograms with decimals: every count in the save, the network messages, the trades and the
fleet ledger is a whole number today, and whole grams keep them exact. Why not keep the ingot: a 5 kg
bar is the reason a 20 g ring costs 5 kg.

**One item a metal** (changed while building rung 1, 2026-12-22; this said a cast bar would stay). A metal
is its beads, counted by weight, and the ingots, the wire counted by the piece and the plastic and rubber
sheets are gone: a bar beside the beads would be the same iron under two names, and every recipe, shop
and machine would have to say which it takes. The smith's rod and strip come in rung 4, by weight too. A
glass pane stays a thing, since a window takes a pane; glass beads are for lenses and small parts. Any
tool or broken thing goes in the recycler (rung 4) and comes back as its weight in material.

## 4. The chain

```
 asteroid ──hauler──> rock ──refinery──> metals, water, gases, slag
                                            │
                           beads, wire, rod, powder, pellets
                                            │
        worn parts ──recycler──>      printers  ──> parts ──> assembly ──> things
```

### 4.1 Rock

- `data/asteroids/rock.ron` (built 2026-12-22): one row a kind with its density, the grams of each
  element in a tonne and its item, from the finding. Three kinds: **stony, carbonaceous, metallic**. An
  icy one waits until a source for what icy rock holds has been read; a pallasite would be half
  metallic, half stony.
- `data/asteroids/belt.ron` gives each asteroid a kind and a **diameter**; its weight follows. The
  densities are for whole asteroids, gaps and all (stony 2.72 t a cubic metre, carbonaceous 1.33,
  metallic 4.22; Carry 2012, in the finding). M-12 at 100 m across is 2.21 million tonnes (computed),
  where it held 1.3 t of ore before. Nobody mines one out alone; the ship's harvesters can.
- **Precious metal is spread evenly**, as it is in real asteroids: no gold vein, no lucky rock. What makes
  one asteroid better than another is its class and the length of the trip.
- Ore dug by hand on a planet stays richer in the rare metals, because a planet's heat and water gathered
  them into veins. Those ores get real grades too, by weight, from the finding.

### 4.2 The refinery

One machine takes rock and gives everything in it. What it does in what order, from
[slag.md](slag.md) and the ship-sizing research:

1. **Bake.** Water, carbon gases, nitrogen and sulfur come off as the rock heats.
2. **Take the metals.** Hydrogen strips the oxygen from the iron; carbon monoxide then carries nickel and
   iron away as gas and leaves copper, cobalt, platinum metals and gold behind.
   The salts come with the first two: table salt, lye and potassium bicarbonate, out of the rock's chlorine,
   sodium and potassium (built 2026-12-22; computed from the table: 775 g, 6.4 kg and 1.05 kg from a tonne of
   the carbonaceous kind, 143 g, 10.5 kg and 1.95 kg from the stony).
3. **Take the light metals**, when there is power to spare: aluminium, silicon, magnesium, titanium and
   the oxygen they hold, by electricity.
4. **The rest is slag**, poured as blocks, fibre or gravel.

- **At home: steps 1 and 2 always, 10 kg of rock an hour on 10 kW** (proposed; inside
  minimum-home.md's 3 to 10 kW). That is 1 MWh a tonne; the parts of it that can be worked out add to 0.75.
  Step 3 is a second setting, for a home with power to spare: taking all the oxygen out of a tonne costs
  about 34 MWh by today's best measured cell, so a home takes a little aluminium and leaves the rest.
- **On the ship:** a district's plant and the yard's do all four steps at full scale.
- **Leftovers are pooled** (built 2026-12-22; the default waits on question 2): a home keeps 500 kg of slag
  for its ceramic printer and its concrete, and what comes on top goes out of the pod's freight door to the
  district's plant. At the real speed the plant sends back the aluminium, titanium and chromium still in it
  (computed: 11 kg, 0.6 kg and 3.5 kg from the slag of a tonne of stony rock), what the 17-hour setting would
  have taken. There is no copper, silver or tin to credit: the refinery takes those itself. **Settings >
  Gameplay > Leftover slag** sends it on or keeps it all, each person's own choice for their own home; the
  500 kg is a guess of the plan's, one number in `data/gameplay/levels.json`.
- **The oxygen goes to the ship's air** (built 2026-12-22): 23.2 kg from a tonne of stony rock, 35.1 kg with
  the light metals out (computed), added to the ring your home is on. One home's is too little to see there.
- The machine shows a table before it starts: this rock, this many kilograms, these grams of each metal,
  these hours, this much power.
- **What rung 2 built:** the `refinery` machine stands where the smelter did in the pod and in the older
  homes, and does a smelter's recipes as well (`works_as`). It takes whichever rock is in home storage, 5
  kg a batch, water, carbon and sulfur coming off with the metals; what is less than a gram is kept in
  the machine until it makes one, and is in the save. The table is on the asteroid's own window (what a
  hold of its rock makes) and in the recipe book. **Settings > Gameplay > Machine speed** is the two
  modes of section 7: Simplified runs 60 times faster and takes the light metals in the same go,
  Realistic takes half an hour a batch and keeps the light metals as a setting of its own, 17 hours a
  batch.
- **Realistic power:** 10 kW is more than a home's own panels and battery give for long, so with Ship
  life support on Realistic the refinery waits for the ship's power or runs in bursts, and says so.
- **By hand** stays: the smelter on the bench takes hand-dug ore and charcoal and gives a bar, as people
  did long before there were factories. It trains metallurgy and wastes more.

### 4.3 Feedstock: the standard forms

`data/feedstock/forms.ron` has one row a metal with the item each form of it is, what the home's rolling mill
needs to make them, and which things want which form. The mix of an alloy comes from `data/chemistry/alloys.csv`, which exists and nothing
read until the scales did (section 8): brass is copper and zinc, stainless is iron, chromium and nickel.

| Form | What it is | How it travels | Best for | Real today |
|---|---|---|---|---|
| **Beads** | metal balls 0.3 to 3 mm | pours down a pipe, a hopper, a drum | nearly everything; the standard | grains over 0.2 mm, printed at 5.2 kg an hour for three days |
| **Wire** | filament on a spool | by the spool, or straight from the die | big coarse parts, electrical wire, mesh, springs, cable | arc printers, 2 to 12 kg an hour |
| **Rod and strip** | bar 3 to 30 mm, flat strip | on a rack, end to end | the forge, the lathe, blades, sheet | friction stir and ultrasonic printers |
| **Powder** | under 0.1 mm, in a sealed can | by the can; it burns, and is bad to breathe | the finest parts; ceramics | laser powder printers, 0.1 to 0.5 kg an hour |
| **Pellets** | plastic or glass grains 2 to 5 mm | pours like beads | plastic parts, glass | 13.6 to 18 kg an hour |
| **Fibre** | carbon, glass or basalt thread on a spool | by the spool | strong light parts, with a plastic | drawn from melt |
| **Paste** | wet clay or slag cement | pumped | walls, blocks, pots | concrete printers |
| **Melt** | metal straight from the refinery, never cooled | a heated channel, metres only | the yard and the biggest printers | molten aluminium, coarse |

- **Beads are the standard** because they pour. A 50 mm pipe moves about 10 t of steel beads an hour
  (computed), so one pipe serves a home many times over and one main serves a district.
- **At the yard nothing is made into beads only to be melted again**: the refinery's melt goes straight to
  the head. That is where the energy is saved.
- **Changing form** is a small machine: a drawing die turns rod into wire, a mill rolls strip, an atomiser
  makes powder.
- **The rolling mill, as built (rung 4):** one machine rolls rod and strip and draws wire, 20 kg an hour on 3 kW
  (this plan's guess), from beads and from a person's list, or keeps so much wire in stock. In Simplified a
  recipe asks for beads whatever the form (a smithing recipe's card says a bar is welded or cast from them
  first, so the lesson stays true), and the mill makes only the wire that things ask for by name:
  copper for machines, **aluminium for the home's own wiring** (half the weight of copper carries the same
  power, computed from `data/chemistry/elements.csv`). In Realistic the recipes a person works by hand, over
  fifty of them, ask for the form a smith would use: a crowbar from rod, a sword from strip, nails from wire,
  a ring from gold wire. `data/recipes.csv` says beads and stays as it is; the table says who wants what.
  A form nobody wants any more goes in the recycler.
- **The recycler, as built (rung 4):** `data/printing/recycler.ron` says what each material comes back as and
  what the melt loses ([the finding](../reference/findings/2026-12-22-recycling-losses.md)), and everything
  the machine has room for (64 litres) can go in, with no recipe to write. A thing of one material comes back
  as its own weight of it. A thing put together comes apart into what its recipe took: panes, motors and
  boards come off whole, the metals are melted one by one, cloth and glue burn off. Where several recipes make
  a thing, only what all of them took comes back, so nothing is ever gained by taking a thing apart (a test
  tries every one). By itself the machine melts **scrap** and never a whole thing: worn-out tools leave
  theirs in the backpack, and a printer at the real speed leaves the 3% it mills off. A whole thing goes in
  when a person puts it on the machine's list, from the recipe book's Recycling kind. 10 kg an hour on 7 kW,
  sixty times faster in Simplified.

### 4.4 How it moves

- **In the pod:** rock and drums of beads come in at the freight door; a bead pipe runs from the refinery's
  hopper to the printers; spools, rods and cans go by hand to a rack. Finished parts ride the goods lift.
- **Along the ring:** the freight lanes carry rock, slag and drums of beads by cart
  ([home-grid.md](home-grid.md)); a bead main beside the lane serves the workshops.
- **In the game** (built 2026-12-22): the bead pipe is a kind of line beside water and power (`beads`), so the
  build tools, the pipe materials, the marking schemes and the build report treat it like the others. The
  refinery and the recycler pour into it; the printers and the rolling mill draw from it. In the pod and in
  both older homes one line joins them all. At the real speed a machine no pipe reaches starts nothing and
  says so, on its card and on Your home; at the Simplified speed beads come from home storage without one.
- **The freight door** (built 2026-12-22) works at the trading post. What your pack cannot take of a purchase
  goes to your home's storage, and the post buys materials straight out of that storage, by the tonne.
  Away from your ship both are off: you trade what you carry. Finished things still go in the pack, because
  the post pays for how well they are made.

### 4.5 Haulers

`data/mining/drones.ron`: the drone stays, and grows a family. The most each can bring home is worked out
by the rocket sums of [drone-mining.md](drone-mining.md) section 4 (computed, 300 s engine):

| Hauler | Brings home a trip | Whose |
|---|---|---|
| Drone (today's) | 85 kg | yours, with the home |
| Tug: 300 kg, 200 kg of propellant | 9.7 t from 60 km, 5.5 t from 100 km | yours, printed at the dock |
| Hauler: 30 t, 45 t of propellant | 1,000 t (its hold is the limit) | the ship's; a hundred homes share a load |
| Harvester | 100,000 t | the fleet's |

A sector of a mothership is 2.6 million tonnes: 2,600 hauler loads or 26 harvester loads.

**As built (rung 6).** The tug is a row beside the drone in `drones.ron`: a mod adds a third with a text editor.
What it brings is worked out for the trip, from the rocket equation: out empty, back full, a tenth of its
propellant held back. Its propellant is made from the home's own water with the dock's power (Realistic takes
the water; Simplified does not), and it has a service of its own every 100 trips. It is printed at the dock as a thing you
carry home, and one press puts it into service. One craft flies at a time, and each keeps its own charge and wear.

**The hauler is a share, not a craft of yours.** A home's refinery works through 10 kg of rock an hour, so
9 t of rock is already five weeks of its work (computed, at the real speed), and 1,000 t would be eleven years of it.
So a home does not get the rock. It picks a kind of rock on the Mining panel, and 10 t of every load is its own:
the district's plant takes that apart as the refinery does, light metals and all, and what was in it comes by the
freight door, each 200 hours at the real speed, or 3 hours 20 minutes at the simplified one. Ten tonnes of metallic
rock is 9.1 t of iron and 0.8 t of nickel. It costs the home nothing, because nothing here is about price, and it stops
when the home has 1,000 t of what it gets most of, so nobody's storage fills for ever while they are away. Its numbers are in
`data/mining/hauler.ron` and are this plan's guesses.

## 5. The printers

`data/printing/printers.ron`, one row each: the machine, the forms and materials it takes, kilograms an
hour, the largest part, the finest detail, power, the share lost, and **today's real figure with its
source beside the game's**, so the card can show both. All proposed:

| Printer | Where | Takes | An hour | Largest part | Power | Beside today |
|---|---|---|---|---|---|---|
| **Metal printer** | the pod | beads, powder | 5 kg | 0.4 m cube | 5 kW | 10 times a fine printer (0.5 kg), as fine; 1.0 kWh a kg, where coarse arc printing measured 5.4 and fine titanium 17 to 104. Melting alone needs 0.37 |
| **Plastic printer** | the pod | pellets, fibre | 5 kg | 0.4 m cube | 2 kW | today's big pellet machine does 13.6 kg, a filament one 0.9 |
| **Ceramic and glass printer** | the pod | powder, paste, pellets | 1 kg | 0.3 m cube, fired inside | 1 kW | about today's |
| **Dock printer** | the docks and hangars | wire, melt | 5 t | 30 x 12 x 12 m | 5 MW | about 275 times the fastest real head (18 kg), by using many |
| **Yard head** | the disc that builds rings | melt | 10 t a head | no limit: it travels | from the yard's 57 GW | 550 times |

- **The yard:** a new steel ring is 348 Mt in a year's leg, so 0.95 Mt a day, 40,000 t an hour, or 2.7 t an
  hour for each metre of the disc's 14.8 km rim: one 10 t head every 3.7 m, 4,000 of them (computed). The
  master plan's energy for it, 1.44 kWh a kilogram from rock to ring, still holds.
- **As built (rung 7): a sum on the game's clock**, shown on Colony (`data/ship/yard.ron`, `systems::yard`). Three things
  could hold it back, and the least of them sets its pace: five harvesters bring 100,000 t of metal rock each, ten hours
  there and back; 4,000 heads lay 10 t an hour each; and 57 GW melts 39,583 t an hour, which is the least. So a ring is
  366 days, and it eats one metal asteroid 543 m across (computed). It runs at the real speed whatever a home's
  machine speed is set to, because the ring is the whole ship's; players on one server's clock see the same ring, but each home counts only
  its own gifts so far. **A home can give it metal** from home storage, which counts
  toward the ring for good: a hauler share of metallic rock is 9.9 t, about 2 square metres of hull. When a ring is
  whole the next begins. No ring is added to the ship a person walks in yet: that is the ship generator's.
- **People and ship on the same rules:** the 32,010 homes of the steel ship, each with its refinery
  running, work through 2.8 Mt of rock a year, a little more than one sector's 2.6 Mt.
- **No printer between the home's and the dock's.** The plan had a workshop printer in every district. Left out
  2026-12-22: everything of one material that a recipe asks for fits the home's own printers, and what does not is a
  vehicle, which belongs at the dock. One more shared machine would have had nothing to do.
- **A part bigger than the printer** is refused with the reason and the printer that can.
- **As built (rungs 3 and 4):** `printers.ron` holds the metal, the plastic, the glass and ceramic, and the dock printer. The glass and ceramic printer fires its parts in its own oven, so nothing
  goes to a kiln after it; a toilet or a sink is bigger than it and is still shaped from clay by hand. Its
  ceramic powder is ground from the slag the refinery leaves (the oxides of silicon, magnesium, aluminium and
  calcium, which is what ceramics are made of), or milled from clay and sand. Window panes and mirrors are
  not printed, because layers scatter the light. The metal printer smooths its own parts in the same frame, which no real machine this small does:
  the one real printer that mills is 3.2 x 4.65 m ([minimum-home.md](minimum-home.md) section 7). The plan's
  guess is that the ship's day has shrunk it; the frame, 0.61 x 0.61 x 1.3 m, is a real powder printer's.

### What a print costs, and how long

- **Material:** the thing's own weight plus the printer's loss (2 to 5%), and the loss goes back in the
  hopper as scrap for the recycler. A 0.6 kg hammer head: 618 g of steel, 7 minutes, 0.6 kWh.
- **Grade:** a printer makes standard goods, always. A person's hands can do better, so a craft is still
  worth learning ([crafting.md](crafting.md) section 2.4).
- **Assembled things** (a truck, a pump, a computer) keep a recipe: so many kilograms of steel, aluminium,
  rubber and glass, and the parts that are not printed (motor, circuit board, bearings, cable). The
  machine that assembles prints what it needs as it goes.
- **The queue:** a printer works down a list a person puts together from the Workshop page's own list of
  things to make, or keeps so many of something in stock, as machines do today. It runs while they are away on the
  power the home can spare.
- **As built (rung 3):** every machine that works by itself has a list, the refinery and the mill as well as the
  printers. A press asks for how many are still to be made, so a press sent twice never doubles it. The list
  is done first, in order; an entry whose material is short is passed over until there is some; then the
  machine goes back to what it keeps in stock. A print is made by a machine and never by hand
  (`Recipe::by_machine`), and one thing at a time.

- **As built (rung 6): the dock's printer** makes the 21 vehicles that are not kits and the tug, 5 t an hour, taking the same
  bill of materials the vehicle factory did. It is the ship's: it stands at the dock, on nobody's plot, and it is in the list
  of machines on the Workshop page, in the colony's laboratory, its power the ship's. A pickup is 24 minutes at the real speed. What it finishes parks at the
  home's berth; when the berth is full it waits, saved, and takes the next free place. The vehicle factory on the home's plot is gone.

## 6. What is not printed, and why

`data/printing/made_how.ron` sorts every kind of item in `items.csv` into one of these, and the item's
card says it in a line. A test makes sure none is left out.

| How it is made | What | Why it is not simply printed |
|---|---|---|
| **Printed** | one material, no moving parts: tools, cutlery, pots, hinges, brackets, jars, statues, blades, helmets, plate and mail | it is |
| **Printed, then put together at home** | weapons, armor and ammunition of several materials: bows, guns, spears, shields, arrows, padded coats | the printers make the metal, plastic and ceramic parts, the wood, cloth and leather are cut to fit, and the workbench joins them (`data/printing/put_together.ron`) |
| **Printed, then assembled** | machines, vehicles, power tools, lamps, thermometers, instruments | many materials; `put_together.ron` or a recipe lists them |
| **Drawn, rolled or forged** | electrical wire, cable, rope wire, springs, sheet | printing sets metal from a melt; drawing makes it three times as strong (1,960 MPa against 653 to 670) |
| **Grown** | food, wood, cotton, leather, medicine from plants | living cells do the work; the garden, the orchard and the animals |
| **Spun, woven, sewn, cured** | thread, cloth, clothing, bags, blankets, rubber | the strength is in the threads: the sewing machine and the loom make them |
| **The ship's fab** | chips, screens, solar cells, batteries' cells | they need a clean factory; [home-grid.md](home-grid.md) already says so |
| **Mixed** | glue, paint, soap, garden mixes | chemistry, at its own bench |
| **Found** | alien and creature parts, a found stone, crude oil | found, never made |
| **Not made at home** | the twenty things listed below | each card says why, and the trading post sells it |

- **Hand crafts stay as skills people learn.** The forge, the bench, the wheel and the needle keep their
  recipes, corrected by weight. Printing is the quick way, not the only way, and the only way to a
  masterwork is still a person.
- **Weapons, armor and ammunition are all made at home** (question 1, answered 2026-12-22). Of the 354 pieces
  (counted from `items.csv`), 131 are of one material and come off a printer whole. The other 223 are put together at
  the home's workbench: 12 have a recipe of their own there or by hand in `recipes.csv`, and `data/printing/put_together.ron` works out
  the other 211 from what share of the thing's own weight is steel, plastic, wood, cloth and so on. The shares are the plan's guess. In Full
  mode a kit asks for printed parts by weight (`steel_parts_g` and five more), which the printers make half a kilogram at a
  time; in Simplified it asks for the beads and its card says the parts come first. Nothing goes in or comes out
  that the scales do not count: a plank bigger than the haft leaves its rest as sawdust.
- **So is everything else** (the Orchestrator's brief, 2026-12-22: "clothes, power tools, books and the rest all get a
  home recipe, using the same table as the weapons where it fits"). `put_together.ron` now names the machine each kind
  of thing is really made on, and works out a recipe for whatever a line fits that has none: the sewing machine, the
  loom, the electronics bench, the kiln, the anvil or the workbench. Vehicles, food and soap have rows in
  `recipes.csv`. The rolling mill rolls whole sheets and rails. A test refuses an item that has neither a recipe nor a
  reason.
- **What a home cannot make, and why.** From a laboratory, because every dose is measured: antibiotics, antidote,
  antivenom, stimulant, vitamins, rehydration salts. From a person: a blood pack and a blood bag. Alive, so it breeds:
  Bt spray, predatory mites, cucumeris mites, encarsia wasps, a bumblebee colony. And gunpowder: it is an explosive,
  and the game does not say how one is made. Chips, screens and cells are made in the ship's clean factory, as above.
- **Salt, lye, potassium bicarbonate, slug bait, toothpaste and canned food left that list the same day** (the
  operator: "Add them"). The refinery takes the first three out of rock (section 4.2). The chemistry set mixes the
  bait (1% iron phosphate, as a real label says) and the toothpaste, with silica and phosphate out of slag; the
  toothpaste's shares are the plan's guess. Canned food is a pint of chili now, by the USDA guide's tested recipe: no tested
  time for a tin was found, so there is no tin. Another 100 things hung on the list before, mostly leather
  through salt and soap through lye.
- **Thread stands between fiber and cloth.** Spinning gives thread, by hand; the loom weaves thread into cloth. Both
  are counted by weight. What is lost on the way (5% of the fiber as fluff, 2.5% of the thread at the loom, three
  eighths of a fleece as grease and dirt) is the plan's guess.
- **What the game does not say:** these are things in a game, so a gun's recipe is its materials by weight and
  no more, and a round lists only its metal and plastic. How a real one is made or loaded is left out on
  purpose. Lead is as rare in rock as silver, so shot and pellets are cast in iron.

## 7. Two modes

| | Full | Simplified (the default) |
|---|---|---|
| Forms | a printer takes only the forms in its row; wire is not beads | any form of a material counts as that material |
| Refinery | bake, metals and light metals are separate settings with their own power | one button: rock in, everything out |
| Speed | real: 5 kg an hour is 5 kg an hour | 60 times faster, from one number in the data |
| Power | the machine stops without it | as machines do today |
| Losses | scrap collects and must be recycled | scrap goes back in by itself |
| The rock | the same | the same: rare metals are rare in both |

The amounts never differ, only the handling: a ring weighs the same in both.

## 8. The scales: a test that weighs every recipe

`tests/recipe_mass_lint.rs` reads the shipped files and holds all of them:

1. **Nothing makes more than goes in**, with no exceptions: a recipe that takes up water has the water in
   its inputs. (Built in rung 1.)
2. **Nothing loses more than a tenth without saying where it went**: steam, smoke, the peel in the compost,
   chips to the recycler. A loss worth having is an output instead of a note.
3. `data/recipe_mass_notes.ron` holds the reasons for a loss, each with its line for the recipe's card.
4. **Each metal balances on its own**: no gold comes out of a recipe that took none.
5. **Every printable thing** balances by its rule; every kind of item is in `made_how.ron`; every feedstock
   item is made by something and used by something.
6. The refinery's table for each class adds to 1,000 kg or less.

Rules 1 to 4 and the check on every item counted in grams are in the test; rules 5 and 6 are held by the
printers' and the refinery's own tests. **As built (rung 4):** 174 of the 378 recipes lost over a tenth. Half of
them did because cloth, leather and planks were counted in whole pieces, so a T-shirt took 2 kg of cloth: cloth
and leather are weighed now, and woodwork gives its sawdust and stone its chips. The rest say on their cards
where it goes: steam, smoke, gas, peel, or what runs off. Fifteen dishes took a half kilogram of
salt or sugar or a bottle of oil each; they are made in honest batches now (half a kilogram of flour and a
litre of milk is 19 pancakes). The metals balance too:
zinc and tin are smelted, the refinery catches both, and it melts brass, bronze and stainless steel together in the
shares of `data/chemistry/alloys.csv`, so a brass tap takes brass.

## 9. The rungs

Each one works in the game and is checked before the next.

1. **Grams, and the scales.** Ids ending in `_g`, the words for amounts, the sliders and prices per kilogram, one
   quest message a craft; the feedstock items (beads, pellets, powder) made by the smelter from today's
   ores by true weight; **every recipe that takes a whole bar takes grams**, and every recipe that makes
   matter from nothing is corrected. *Done when:* the ring takes 21 g, the truck 2,000 kg, and the
   test's first rule holds for every recipe with no exceptions. **Built 2026-12-22**, for all 373: 21 of
   the 393 were removed because they gave something else than their name (BUG-642), and one was added
   (glass beads, from sand). What it left for later: gold, silver and platinum still pour far too much for
   real ore (rung 2), stainless steel has no chromium until the refinery gives some (rung 2), and 113
   recipes still lose over half without saying where it went (the test's second rule, rung 4).
2. **Real rock.** `rock.ron`, asteroids by class and size, the drone's 85 kg of rock by weight, the
   refinery machine and its table, slag. The old asteroid ores go. *Done when:* a drone trip to M-12 comes
   home as rock and leaves the refinery as iron, nickel, slag and a trace of platinum that adds up.
   **Built 2026-12-22.** A trip to M-12 is 85 kg of rock: 77.0 kg of iron, 6.7 kg of nickel, 1.3 kg of
   slag, 12.8 g of copper, 2.4 g of platinum and 0.05 g of gold (computed, and a test runs the whole way
   through the game's own drone and machine). An asteroid is mined out by weight, a mod adds a kind of
   rock or an asteroid with a text editor, and the hand smelts keep Earth's ores, which the trading post
   sells, at real grades. Its platinum is the rich end of real metallic asteroids (finding, F5); half of
   one family of them hold under a tenth as much platinum metal. Still to come: the refinery's own model (it is a plain
   box), and the nitrogen and oxygen it frees going to the ship's air (with rung 5).
3. **The home's printers.** `printers.ron`, `made_how.ron`, the metal and the plastic printer as machines, the
   list of things to print in Crafting with a search, the queue. *Done when:* a hammer, a pot and a chair
   leg are printed from rock mined that day, in the home and while away. **Built 2026-12-22.** The two
   printers offer 128 things (computed), stand in the pod and in both older homes, and a test takes 85 kg of
   stony rock through the refinery and the printer to those three, both ways. The chair leg goes into a
   chair at the workbench. Plastic can be made from rock now, from its carbon and water. The trading post
   counts a maker's time as well as the material (BUG-643), so hand work still pays beside a printer.
   Still to come: the printers' own models (they are plain boxes).
4. **Forms and the recycler.** Wire, rod and strip, powder, fibre; the drawing die and the rolling mill; the
   recycler takes anything back to its material; Full mode's forms; the test's second rule reaches zero.
   **Built 2026-12-22:** the recycler, the rolling mill, the scales, and the glass and ceramic printer with its
   ceramic powder (sections 4.3, 5 and 8). Their models are still to come (they are plain boxes). Metal
   powder and its atomiser are left out until something needs them:
   the printers take beads for everything metal.
5. **Lines and the freight door.** The bead pipe in the pod, drums and rock through the freight door, the
   district's plant and the pooled leftovers. **Built 2026-12-22** (sections 4.2 and 4.4). The district's plant
   is a rule, not yet a place to walk to: its hall comes with the ring's working decks.
6. **Volume.** The tug and the shared hauler, the dock printer, the largest part, vehicles printed at the dock.
   **Built 2026-12-22** (sections 4.5 and 5). The workshop printer was left out, for want of anything to print.
   Still to come: the tug's and the dock printer's own models, and the hauler as a ship a person can see.
7. **The yard.** The harvesters, melt heads, a sector and then a ring built from real tonnes, shown on
   Colony beside what the ship makes and uses. **Built 2026-12-22** as a count (section 5). Still to come, in the
   ship generator's lane: the yard, its harvesters and the growing ring as things a person can see, and the finished ring joining the ship.

The look and place of every machine belong to Homesteads and
the Mothership lane; this plan gives them the rows.

**The budget:** nothing here draws or ticks per bead. A machine is one timer; the pipe's flow is one
number a second; the printer's glow is the only effect, local and never sent over the network.
Asteroids, hauls and queues are a few numbers each, saved with the home.

## 10. For the operator to decide (both answered)

1. **Should a home printer be able to make weapons?** The recommendation was blades, bows and armour at home, and
   firearms and ammunition only at the ship's Armory. **Answered 2026-12-22, all of them at home:** "They'd offer
   everything since players need to be able to print everything at their home." Built the same day (section 6). Whole
   vehicles still come from the dock's printer, because of their size, ordered from home.
2. **Are leftovers pooled?** A home gets its iron from its own rock, but a kilogram of its silver is in 17,000 t of stony
   rock. **Recommendation:** yes, by default: slag goes to the district's plant, which credits each home
   with what was in it. A home may keep its own. Rung 5 was built this way. **Answered 2026-12-22:** "Sounds
   good." A home keeps 500 kg, the rest goes to the plant, and each person can keep all of it.

## 11. What this changes elsewhere

- [crafting.md](crafting.md) section 3 (the new columns) and section 5 (the scales).
- [drone-mining.md](drone-mining.md): its planned `drones.ron` holds every hauler, and its fields hold
  classes and sizes, not ore counts.
- [slag.md](slag.md) question 6 (realistic slag from stony rock) is answered here: yes, in both modes.
- [minimum-home.md](minimum-home.md) section 7: machines 11 to 14 get their rows here. Its rock bin of 1 m3
  is about nine days of a refinery at full work, so a busy home needs the freight door, not a bigger bin.
- [closed-loop-test.md](closed-loop-test.md): spare parts can now be made aboard by weight.
