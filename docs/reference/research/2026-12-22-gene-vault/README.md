# The gene vault: what it must hold, how big it is, and what keeps it alive

Read and worked out 2026-12-22, for the design of a vault in every ring and disc. The operator, that
day: "We should add a genetic vault to ever mothership ring and disc containing the DNA of all the
creatures of Earth. Heavily shielded from radiation and damage. Top tier materials"

**How to read it.** Each figure is marked **S** (sourced, with its number in the Sources list), **D**
(derived; the sums are in `vault.js` beside this file, `node vault.js`, and in `cradle.js` for section 5.4) or **J** (judgement, mine, with no
authority behind it). Where only a paper's abstract could be read, the Sources list says so.

**The dose basis** is the fleet train's (`../2026-12-18-fleet-train/shield-depth.js`): Globus and Strout's
2017 table, deep space at the solar minimum, times 1.67 to 3.3 between the stars. One difference, on
purpose. That script counts steel and soil as if they were water and warns the answer may be three times
higher. This one reads the same table's **regolith** column for steel, rock and metals, so the three times
is already in it.

**The ship** is the steel one of master plan 1.14 to 1.18: two rings and one disc. The hull is taken at
592 mm, 4.65 t/m2. The plan's newer count, with the roof counted whole, is 722 mm and 5.67 t/m2, which
would let the vault's own floor be a little thinner. No water is used anywhere (1.16).

## The short answer

1. **DNA alone brings back nothing.** A genome needs a living cell to run it, and for most animals an egg
   and a mother. The vault must hold **living, dormant samples**: seeds, spores, frozen cells, sperm,
   embryos and shoot tips. The sequences come along as data, because they weigh almost nothing.
2. **All 2.46 million described species, 50 individuals each, fit in one room** 24 x 24 x 6.5 m
   (79 x 79 x 21 ft): 54 million frozen vials and 1.4 million dry packets, 407 t with their racks.
3. **Two stores, not one**: liquid nitrogen at -196 C (-321 F) for anything with live cells, and a dry
   store at -18 C (0 F) for seeds.
4. **Steel is the shield, 2.36 m (7 ft 9 in) of it, with 1 m (3 ft 3 in) of polyethylene inside.** Lead and
   tungsten are worse for their weight. About 50,000 t a vault, 0.01% of a ring.
5. **Behind it frozen embryos last about 1,000 years near a star**, and 300 to 600 between the stars.
   Seeds are limited by age, not by radiation.
6. **With no power** the nitrogen store lasts about 10 months and the seed store about 2 years before it
   thaws, if the whole shield is kept cold and insulated on the outside.
7. **Many species cannot be stored today at all**: the eggs of birds and of most fish, most uncultured
   microbes, and nearly all reptiles' offspring. The vault has to say so on its own wall.

## 1. How many species

| Group | Described (S1) | Estimated |
|---|---|---|
| Animals | 1,801,150 | about 7.77 million (S2) |
| of which with a backbone | 76,289 (S3) | |
| Plants | 408,627 | about 298,000 (S2, 2011; already passed by the count) |
| Fungi | 174,643 | 611,000 (S2) to "between 2 to 11 million" (S4) |
| Everything else (protists, bacteria, archaea, viruses) | 75,709 | see below |
| **All** | **2,460,129** (D) | about 8.74 million with a cell nucleus (S2) |

- The count is the Catalogue of Life's release of 2026-11-20. It was the extended release, and its page
  would not say how many of the names are extinct species.
- The 2011 estimate says "some 86% of existing species on Earth and 91% of species in the ocean still
  await description" (S2).
- **Microbes** are counted by genome instead: 136,646 bacterial and 6,968 archaeal clusters, with ">95% of
  bacterial and archaeal species" still to be read (S5).
- **Backboned animals**: 6,736 mammals, 11,195 birds, 12,386 reptiles, 8,863 amphibians, 37,109 fishes (S3).

**Genomes so far.** By 14 September 2024 the Earth BioGenome Project's partners had made 1,667 high-quality
genomes and others 1,798 more (S6): 3,465, or **0.14% of described species** (D). By the end of 2024 its
own count was 2,000 (S6). The project's newer dashboard showed 6,975 species when read (S7), but its labels
are unclear, so treat that as a hint. The plan is 150,000 species over four years, and samples of 300,000
kept (S6). So "the DNA of all the creatures of Earth" is a goal nobody has reached, in the real 2026 or by
any plan with a date.

## 2. What DNA alone can and cannot do

The furthest anyone has gone from data to life is a bacterium. In 2010 a team built a 1.08 million letter
genome from its digital sequence, and it worked only by "transplantation into a M. capricolum recipient
cell" (S8). The living cell came from life, not from the file. For plants and animals nobody has done even
that. So a file of sequences is a **repair manual and a check**, not a seed.

| Group | What must be stored | What it needs to live again | Can it be done today? |
|---|---|---|---|
| Most plants | Dry seed at -18 C | Soil and water | Yes, routine |
| Plants with undryable seed (8%) | Embryos or shoot tips at -196 C | Tissue culture | Yes for many, species by species (S10, S59) |
| Fungi | Spores or living threads, freeze-dried or at -196 C | Growth medium | Yes, for those that grow in culture |
| Microbes | Freeze-dried or at -196 C | Growth medium, or their host | Only those that have been cultured |
| Insects | Embryos or sperm at -196 C | Food; sperm also needs a female | Proven for a few |
| Fishes | Sperm, and frozen germ cells | Eggs from a living female | Sperm yes; eggs and embryos barely |
| Amphibians | Sperm, living skin cells | Eggs from a living female | Sperm yes; eggs no |
| Reptiles | Living cells, sperm | An egg, and a female | No young yet from frozen sperm (S47) |
| Birds | Germ cells from the embryo, sperm | A host hen of a near relative | Yes in chickens (S44) |
| Mammals | Sperm, eggs, embryos, living cells | An egg and a surrogate mother | Yes for some, with a close relative as mother |

**The points behind the table:**

- **Seeds that die if dried.** The best estimate is "approximately 8%" of plant species, but about 18.5% in
  wet tropical forest (S9), and a study by Kew's scientists put it at 33% of tree species and 36% of
  critically endangered ones (S10). That is about 32,700 described plants (D). They need -196 C.
- **Bird eggs.** "Embryo cryopreservation is not feasible for egg-laying animals" (S44). The way round is
  the embryo's germ cells, frozen and put into a host hen, which then lays the lost breed.
- **Fish eggs and embryos.** Large, yolky and slow to take up antifreeze. The first frozen zebrafish
  embryos to grow up and breed needed gold rods and a laser: 9% hatched and 3% swam at day 5 (S45).
- **Reptiles.** Sperm has been frozen in a few species "but no offspring from cryopreserved spermatozoa
  have been reported" (S47, 2016). Marsupial sperm had the same problem in 2022 (S46).
- **Insects.** Fruit fly embryos: over 50% hatch and over 25% of those become adults for most strains (S48).
- **Mammals by cloning.** The black-footed ferret Elizabeth Ann, born 10 December 2020, came from cells
  frozen in 1988, using eggs of the domestic ferret (S49). A later clone had young of her own (S49). It
  worked because a close living relative supplied the eggs. **A species with no living relative cannot be
  brought back this way**, so the vault should hold eggs, ovary tissue and embryos too, and the ship should
  keep living hosts: cattle, sheep, pigs, cats, dogs, ferrets, chickens, mice and common fishes (J).
- **Microbes.** Genera never grown in a laboratory may be 81% of Earth's microbial cells (S53). They can
  only be stored as frozen soil, water and gut samples, whole.
- **Partners.** Many plants need their root fungus, corals their algae, animals their gut microbes. Store
  them together, by host (J).

## 3. How real vaults do it

| | Holds | Cold | Notes |
|---|---|---|---|
| **Svalbard Global Seed Vault** | 1,417,799 samples of 6,587 species (S11); room for 4.5 million (S12) | "minus 18°C" | "an average of 500 seeds" a packet (S13), foil packets in boxes, 40 to 60 m of rock (S12) |
| **Millennium Seed Bank, Kew** | "more than 2.5 billion" seeds, "around 40,000 species" (S15), "over 6.6 tonnes" (S16) | -20 C, dried at 15 C and 15% humidity (S15) | also keeps cryo-tanks at -196 C (S16) |
| **Frozen Zoo, San Diego** | "over 11,500 cell lines, representing more than 1,300 species and subspecies"; over 2,300 gametes (S17) | -196 C ("-320°F") | begun 1975 |
| **DSMZ, Germany** | about 42,900 bacterial and archaeal strains, 10,600 fungal, 1,000 cell lines (S18) | freeze-dried "at 10°C in the dark" (S18) | sets no expiry date |

- **What cools Svalbard:** machines, down from permafrost at -3 to -4 C, with generators behind them (S12).
  Without power it "will remain frozen for a long time" (S12). A secondary source says several weeks to rise
  to the rock's -3 C, and two centuries to reach 0 C (S57). The rock is the real back-up.
- **How long things last.** Seeds at -20 C: over 25 years only 3.3% of about 40,000 tests fell below the
  limit (S51). Lettuce seed in nitrogen has a projected half-life of about 500 years in the vapour and 3,400
  in the liquid (S21), so cold slows ageing and does not stop it. Ram semen frozen in 1968 gave 61%
  pregnancies 50 years later against 59% for fresh-frozen (S50). Dry *Bacillus* spores are in the first years
  of a 500-year test (S33).
- **Testing and renewing.** The seed standard asks for germination above 85%, tests at "one-third of the time
  predicted for viability to fall" and never more than 40 years apart, and regrowing "when viability drops
  below 85 percent" (S14).

## 4. How big it is

**A genetic base is about 50 individuals.** One animal carries half its species' variety, 50 carry 99%, and
50 have a 99.4% chance of holding any gene version that 5% of the wild copies carry (D). FAO sets the same
floor: a rebuilt breed "should be at least 50" (S20), and a seed duplicate "at least 500 viable seeds" (S14).

**Per species (J, on those standards):** a backboned animal 50 individuals x 4 vials; other animals 20 vials
pooled from many; a plant 3 packets of 500 seeds, one of them kept in the nitrogen; an undryable plant 50
vials; a fungus or microbe 5 strains x 2 vials, with a freeze-dried duplicate.

| | Small | **Middle** | Full |
|---|---|---|---|
| What it is | what today's banks have shown can be done | **every described species, once over** | every species thought to exist, five populations of each |
| Kinds | 99,950 | **2,460,129** | 10.4 million |
| Frozen vials | 0.6 million | **53.9 million** | 965 million |
| Dry packets | 164,000 | **1.38 million** | 7.9 million |
| If in shop freezers (S22) | 7 | **584** (1,273 t) | 10,459 |
| Purpose-built: nitrogen store | 19 m3 | **1,626 m3** | 29,100 m3 |
| Purpose-built: -18 C store | 169 m3 | **1,414 m3** | 8,063 m3 |
| Samples with racks | 20 t | **407 t** | 5,610 t |
| Power for the cold, purpose-built | 3 kW | **35 kW** | 391 kW |
| Power for the cold, in shop freezers | 4 kW | **362 kW** | 6,489 kW |

All of that is D from the inputs above. Insects and other small animals take 64% of the middle version's
vials. The best real comparison for its seed side is Svalbard itself, which holds as many packets today.

**The hard part is collecting, not storing.** At one species an hour, day and night, 2.46 million species
take 281 years (D). A vault that is honest about 2026 is nearly empty, and filling it is the work.

**The sequences.** 200 terabases for 150,000 species (S6) is 1.33 billion letters a species, so all described
species are 3.3 million billion letters: **0.82 PB** (D). That is 46 tape cartridges of 18 TB (S27), about
9 kg (J), or 3.8 thousandths of a gram of DNA at the 215 PB a gram shown in 2017 (S24). Fifty whole genomes
a species is 41 PB, 456 kg of tape or 0.19 g of DNA. Every vault should carry all of it, several times over.
DNA sealed dry without air loses about "1 cut/century/100 000 nucleotides" at 25 C by extrapolation (S52).

## 5. Radiation

**Nothing repairs itself while frozen.** Cells irradiated at -196 C in split doses showed "No evidence of
recovery from sub-lethal damage", and slow dose killed as many as fast dose (S43). So the yearly dose adds up
for as long as the sample is kept. Cold and antifreeze do protect a little (S29, S54), which is not counted.

| Sample | What was measured | Yearly dose for 100 / 1,000 / 10,000 years (D, mSv) |
|---|---|---|
| Frozen 8-cell mouse embryos | "no detrimental effect of up to 200 cGy" (2 Gy) (S28) | **20 / 2 / 0.2** |
| The same, half killed | 3.88 to 4.73 Gy, X-rays, embryos **not** frozen (S29) | 43 / 4.3 / 0.43 |
| Freeze-dried mouse sperm | young born after 30 Gy (S30). Fresh sperm suffers below 5 Gy (S31) | 300 / 30 / 3 |
| Dry seeds | half killed at 127 to 156 Gy (citrus), 150 (chickpea), 971 (brown mustard); the most sensitive in the review 19 to 100 (S32) | 330 / 33 / 3.3, taking a third of 100 Gy (J) |
| Dry *Bacillus* spores | 90% killed at 780 Gy (S33) | 7,800 / 780 / 78 |
| Dry DNA | no significant loss after neutrons equal to 4.4 million years at sea level (S34) | not the limit |

The laboratory doses are X-rays and gamma rays, in grays. They are set here against sieverts, which counts
cosmic rays behind a thick shield as about three times as harmful as X-rays of the same energy (S35). Nobody
has checked that factor on dry seeds or frozen embryos (J).

**Animal cells and embryos set the shield.** Seeds kept for 1,000 years would do with 1.5 m of steel, and for a
century with almost none (D). Real flights agree that a few tenths of a gray do no harm: freeze-dried sperm took
0.87 Gy in nearly six years on the space station with normal births after (S30), and frozen mouse stem cells
0.56 Gy with no added chromosome damage (S60). A solar storm adds nothing worth counting behind this much (J).

### 5.1 The published curves

Yearly dose in deep space at the solar minimum behind a closed shell, mSv, from NASA's OLTARIS tool (S35):

| t/m2 | 0 | 1 | 2 | 3 | 5 | 7 | 9 | 11 |
|---|---|---|---|---|---|---|---|---|
| Polyethylene | 462 | 194 | 137 | 91 | 35 | 12.3 | | |
| Moon soil | 462 | 281 | 275 | 240 | 149 | 77 | 34.9 | 14.5 |

- **Thin shields of heavy stuff do almost nothing.** Doubling moon soil from 1 to 2 t/m2 gains 2%. In a
  separate study of a shield on the Moon the dose fell from 310 to 220 mSv at 0.2 t/m2, **rose** to 240 at
  0.9 and was 200 at 1.8, with neutrons half of it (S39). In aluminium the dose rises past 0.2 t/m2,
  "primarily as a result of neutron build-up", and polyethylene has "no local minimum" (S41).
- **Nobody has measured the thick end.** NASA, July 2025: "Sizing of thick shield concepts (>100 g/cm2) not
  currently possible due to large uncertainty in radiation physics/transport" (S37). 100 g/cm2 is 1 t/m2,
  and this vault needs twenty.
- **Boron and lithium-6 are not worth it here**: they "do not have a significant effect" on the whole-body
  dose (S40). Plain polyethylene is enough.

### 5.2 The solids compared

No published table for steel, lead or tungsten could be read (section 9), so those rows are **D**: the
moon soil curve stretched by each material's nuclear interaction length (S36), and the polyethylene curve for
lithium hydride. For lead and tungsten this **flatters** them, because heavy nuclei throw off more neutrons.

| One material alone | mSv behind 5 t/m2 | behind 10 | behind 20 | Thickness for 20 mSv | **for 2 mSv** | mass for 2 mSv, round a 15 m cube |
|---|---|---|---|---|---|---|
| Polyethylene | 35 | 2.5 | 0.01 | 6.8 m | 11.7 m, 10.4 t/m2 | 47,200 t |
| Lithium hydride | 24 | 1.1 | under 0.01 | 6.4 m | 11.0 m, 9.0 t/m2 | 38,800 t |
| Graphite | 112 | 10 | 0.05 | 3.9 m | 5.9 m, 13.0 t/m2 | 35,000 t |
| Rock or moon soil | 149 | 23 | 0.25 | 3.9 m | 5.8 m, 15.4 t/m2 | 41,000 t |
| **Steel** | 201 | 59 | 2.0 | 1.7 m | **2.55 m, 20.1 t/m2** | **37,300 t** |
| Tungsten | 252 | 137 | 18 | 1.0 m | 1.5 m, 29.1 t/m2 | 47,800 t |
| Lead | 256 | 146 | 21 | 1.8 m | 2.7 m, 30.3 t/m2 | 57,200 t |

**Steel wins** because it is dense enough to keep the vault small and light enough to beat the heavy metals,
and it is also the armour, the pressure wall and the fire wall. Lead is thicker **and** heavier than steel.
Tungsten saves 1 m and costs 10,000 t more of a scarce metal. Lithium hydride weighs about the same but is
11 m thick, and it reacts with water. "Top tier materials" here means very good, clean, thick steel.

### 5.3 The shield to build

**Steel outside, 1 m of polyethylene inside**, next to the samples, to slow and catch the neutrons the steel
makes. Two abstracts back the order: a two-layer shield is proposed to cut the neutrons, and polyethylene does
best on the inner side of a metal one (S42). The gain from that order is not counted, so it is margin.

| Vault | Yearly dose | Steel walls | Room inside | Block outside | Mass (D) |
|---|---|---|---|---|---|
| **Middle, in a ring** | **2 mSv** | **2.36 m**; top 1.78, bottom 1.77 | 23.6 x 23.6 x 6.5 m | 31.4 x 31.4 x 13 m | **50,200 t** |
| Middle, in a ring | 20 mSv | 1.51 m; top 0.93, bottom 0.92 | 21.1 x 21.1 x 8.1 m | 27.1 x 27.1 x 13 m | 26,600 t |
| Middle, in the disc | 2 mSv | 2.36 m all round | 15.3 m cube | 23.1 m cube | 50,000 t |
| Small, in the disc | 2 mSv | 2.36 m all round | 6.1 m cube | 13.8 m cube | 15,200 t |
| Full, in a ring | 2 mSv | 2.36 m; top 1.78, bottom 1.77 | 82.4 x 82.4 x 6.5 m | 90 x 90 x 13 m | 310,000 t |

- In a ring it stands on the underside, mid-width. The floor overhead (4.27 t/m2) and the hull beneath
  (4.65 t/m2) take 0.6 m off its top and bottom. A disc is a dry frame, so there it needs the full wall.
- **Its weight needs holding.** On the underside it presses 51 t/m2 on a hull sized for a tenth of that. Section 5.4 says what
  holds it. One alone also pulls a ring's balance point 26 cm off the axle, so put **two on opposite sides**.
- **Where to stop.** 2 mSv a year is about what everyone on Earth lives with: 2.4 worldwide, of which radon
  is 1.2, the ground 0.5 and what is inside the body 0.3 (S38). The samples' own radioactivity is part of
  that last 0.3, so below about 0.5 mSv more steel buys nothing (J). Getting from 2 to 0.5 would take another
  half metre of steel. Keep rock and ordinary concrete out of the inner layers, since they are slightly
  radioactive themselves (J).
- **How far to trust it.** Behind the mass of Earth's own air (10.3 t/m2) this basis gives 3.1 mSv from all
  round, or about 1.6 from above, while sea level measures about 0.30 (S38). Earth's magnetic field is part of
  that gap, but the basis looks high, not low, by up to five times.

**How long samples last behind 2 mSv a year (D):** embryos and animal cells 1,000 years near a star, and at
least 300 between the stars at the worst (2 becomes 3.3 to 6.6 mSv). Freeze-dried sperm 15,000 years. Seeds
16,500 by radiation, but they age in centuries first.

### 5.4 What holds it up in a ring (2026-12-23, `cradle.js`)

Colony spaceship asked whether homes may stay over the vault, or whether a patch of hull must be kept empty round it, as this
research's first version said. **They may stay.** All figures (D) from the generator's rules; an independent check worked them out
again its own way, agreed within a few per cent, and corrected several (below).

- **An empty patch would not work as it was written.** The load the hull is sized for is the floor above: 1.6 t of soil, 1.0 of
  homes and 1.37 of deck on each square metre. Hangars and the craft in them are not in it, so emptying them lightens nothing.
  To make room for the block, the homes, soil and deck over about 12,600 m2 would have to go, nearly 7 plots' worth.
- **A roof column already pulls the other way.** The air lifts the roof, and the columns hold it down to the hull. Each of a ring's 5,544
  pulls the hull inward with about 55,000 t (64,000 of air, less 8,900 of roof and column). The block presses out with 50,500 t. Stood
  under a column, it leaves the hull there with 4,700 t inward.
- **That does not make the weight free.** The column was holding the air's push on its own 28.5 x 222 m of hull. With the block
  on its foot, that push goes into the hull's hoop, spread evenly. The plate there feels 14 MPa more pull and up to 25 of bending over its 355.
- **The steel:** up to about 18% more thickness, 72 to 85 cm at the worst place, back to nothing 110 m along the ring each way and
  tapering for 100 to 200 m round it. About 44,000 t a vault, counting all ground more than 5 MPa over: nearly the weight of
  the vault again, because a tonne carried by this hull always takes about a tonne of hull.
- **With the ring holed and its air gone,** the column stops pulling and the hull carries 59,300 t outward there, 7% more than any column
  pulls. The check puts the unthickened plate at 400 to 455 MPa then, over its working stress and under the steel's yield (650 to 690).
- **The column needs legs.** On the middle of the vault's 1.8 m roof it would strain that slab to 260 to 315 MPa (the check). Split in the
  deck's 5 m into legs that land on the walls (J), it takes about 560 t of steel and the slab carries nothing.
- **The ring goes oval by about a metre** in its 4.6 km under the two vaults. It can be built that much the other way.

**What it depends on, and nobody has designed:**
1. **The columns must go down to the hull.** The generator ends them at the street.
2. **The frame between the columns.** The hull's steel is sized for its hoop alone. The air's push on it, 10.3 t/m2, has to reach the
   columns, 222 m apart along the ring. A first size: 0.6 t a square metre of hull if the frame may be 18 m deep, which would cut every
   hangar hall, and 3.8 if it must fit the 2 m floor zone, two thirds of the hull again. The hull needs this with or
   without a vault, and it is in no weight we give.

**What the check corrected:** the airless case, the frame's room, the slab under the column, ends that nothing holds round, a buckling plate, and an
old patch counted without what it would have taken away.

## 6. Staying cold with no power

**Real equipment:**

- A freezer for 92,250 vials holds nitrogen in its base and stays below -135 C for **25 days** after its supply
  stops (S22). That is at most 12 litres a day (D).
- NASA's 3,200 m3 hydrogen sphere, insulated with perlite in a vacuum, loses 800 litres a day (S26): 0.025%.
- A 20 ft container of meat at -18 C reaches -10 C at its corners in 22 hours at 25 C (S55). A large cold
  store holds safe temperatures "up to a week during a complete power outage" (S55, the operator's claim).

**The vault can do far better by using its own shield as the cold store (J).** Keep all the steel at -18 C and
put the insulation outside it. Then 48,000 t of steel has to warm up before the seeds do, which is Svalbard's
rock made on purpose. The nitrogen store stands inside that.

| Middle vault, no power (D) | |
|---|---|
| Heat leaking into the nitrogen store | about 1.1 kW, 584 litres a day |
| 100 m3 of spare nitrogen lasts | about 170 days |
| then warming to -135 C, where ice crystals begin to matter (J) | about 150 days more |
| Seed store reaches -10 C / -3 C / 0 C | 0.8 / 1.8 / 2.3 years |

Each extra 100 m3 of nitrogen (81 t) buys about six more months. Making it takes 1.26 kWh a litre (S25, D), and
a ring's air holds more nitrogen than it could ever need. Unlike Svalbard, a ring is warm all round, so in the
end everything thaws. The lasting answer is **radiators facing the dark**: 240 W from each square metre at
-18 C, 2 W at -196 C (D), so the seed store can be held for ever by about 40 m2 of shaded radiator and a heat
pipe. The nitrogen store would want over 500 m2 in deep shade, which is a study of its own. The same idea is
proposed for a store in the Moon's shadowed craters, "near -196" C with no power (S56).

## 7. What it must survive, and how copies refill each other

| Trouble | What saves it (J unless marked) |
|---|---|
| **The ring loses its air** | The vault is its own sealed tank. Vacuum does not warm it; it insulates it. Packets and vials must be sealed. Seeds have survived 558 and 682 days outside the space station when shaded from the Sun (S58). |
| **Fire** | Steel outside, and the store filled with the nitrogen that boils off, so nothing burns inside. Polyethylene burns, so it is sealed between steel skins. People enter with breathing gear: nitrogen gives no warning. |
| **Power loss** | Section 6: months to years, with no machine running. |
| **A blow** | 2.4 m of steel. Racks on springs, because shaking a store is likelier than piercing it. |
| **Losing a ring** | The other ring's two vaults and the disc's. The disc can fly off (1.16), and its copy goes with it. |
| **Slow failure nobody notices** | The likeliest of all. Test a fixed share every year and publish the result. |
| **A disease in the samples** | Quarantine on the way in and out. Sealed vials: nitrogen tanks have been found carrying 32 kinds of bacteria (S61). |

**How the real ones do it.** Every seed sample should have a duplicate "stored at a distant location" (S14).
Svalbard is only a second copy, and its boxes stay the depositor's property (S13). It has been needed once: the
Aleppo genebank in Syria, cut off by war, drew back **116,476 samples** (38,071 in 2015, 54,356 in 2017, 24,049
in 2019), regrew them in Lebanon and Morocco, and had returned 71,229 by October 2019 (S19). So a full refill
takes **years, because every sample has to be grown, not copied**.

**For the ship (J):** five full copies, two on opposite sides of each ring and one in the disc: about
251,000 t, 0.03% of the ship (D). Each is complete, never a share. The three seed packets come from different
mother plants, so copies are compared by germination and by sequence, and a failing lot is regrown from the
best copy. No two vaults are opened in the same season, and none shares a power line, a crew or a supply of
nitrogen with another. Unrelated accidents then almost never take all five; a shared mistake still can.

**The work, for one middle vault (D):** 1.13 million seed lots tested every 40 years is **77 germination tests a
day**. If a lot lasts 200 years before it must be regrown, that is 5,600 plots of plants a year. Colder storage
buys labour: that is the best reason to keep one packet in three in the nitrogen.

## 8. Good facts for the game and the screens

- "DNA alone brings back nothing" is the lesson most people do not know.
- A ram's sperm can be stored; a hen's egg cannot. Most seeds sleep dry for centuries; one plant in twelve has
  seeds that die if they dry.
- The vault's worst enemy is not a meteor. It is a sample nobody has tested for a hundred years.
- One vault's sequences would fit in a backpack of tapes, or a speck of DNA.

## 9. What was looked for and not found

- **A published dose table for thick steel, lead or tungsten.** It exists: Bond and others ran 59 materials to
  10 t/m2 (S40), but the numbers are in a data set, which was not downloaded. **That file, or one OLTARIS run
  with the real stack (`../2026-11-16-oltaris-runs/`), would settle the shield.** It is the first thing to do.
- **A survival curve for mammalian cells irradiated while frozen.** Only abstracts could be read (S43, S54);
  they say frozen cells do better, with no numbers. The embryo figure of 2 Gy is the highest tested, not a limit.
- **Half-lethal doses for frozen fish, bird, insect or plant shoot-tip samples.** Nothing readable.
- **Svalbard's cooling power in kW**, and a primary source for its warming times.
- **Kew's own pages** refuse automated reading, so its figures come from the press.
- **How the Frozen Zoo duplicates its samples.** Its pages do not say.
- **How long a cell line or frozen embryo lasts at -196 C with no radiation.** Nobody knows; the longest real
  example read is 50 years, for ram semen.
- **How many living species the Catalogue of Life's count holds**, extinct ones taken out.

## 10. Least sure of

1. The dose behind 20 t/m2 of steel: scaled, not computed, in a range NASA calls unsizeable today. The steel
   could be half a metre wrong either way.
2. The vials for each species. Doubling them doubles the nitrogen store but adds only
   about a third to the vault's weight (D).
3. The warming times, which rest on 0.5 m of insulation with a guessed allowance for feet, doors and racks.

## Sources

All read 2026-12-22. "Abstract" means only the abstract could be read.

- **S1** Catalogue of Life, home page, release COL26.11 XR, issued 2026-11-20. https://www.catalogueoflife.org/
- **S2** Mora and others, "How Many Species Are There on Earth and in the Ocean?", PLoS Biology, 2011. https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001127 "our results suggest that some 86% of existing species on Earth and 91% of species in the ocean still await description."
- **S3** IUCN Red List version 2025-1, Table 1a, updated 27 March 2025. https://nc.iucnredlist.org/redlist/content/attachment_files/2025-1_RL_Table_1a.pdf
- **S4** Bhunjun and others, Studies in Mycology, 2024, doi 10.3114/sim.2024.108.01 (abstract). "The global diversity of fungi has been estimated between 2 to 11 million species, of which only about 155 000 have been named."
- **S5** Parks and others, GTDB release 10, Nucleic Acids Research, 2026, doi 10.1093/nar/gkaf1040 (abstract). "715 230 bacterial and 17 245 archaeal genomes organized into 136 646 bacterial and 6968 archaeal species clusters"; ">95% of bacterial and archaeal species remain to be genomically elucidated based on conservative projections".
- **S6** Earth BioGenome Project, "Phase II" paper, Frontiers in Science, 2025. https://www.frontiersin.org/journals/science/articles/10.3389/fsci.2025.1514835/full "As of September 14, 2024, EBP-affiliated projects had generated 1,667 high-quality genome sequences"; "By the end of 2024, EBP-affiliated projects had publicly released 2,000 high-quality genome assemblies"; "we propose generating reference genomes for 150,000 species over 4 years"; "Phase II alone will generate in excess of 200 terabases of assembled genomes".
- **S7** China National GeneBank, EBP phase 2 dashboard, undated. https://db.genomics.cn/genomics/ebp2 (labels ambiguous).
- **S8** Gibson and others, Science, 2010, doi 10.1126/science.1190719 (abstract). "the design, synthesis, and assembly of the 1.08-mega-base pair Mycoplasma mycoides JCVI-syn1.0 genome starting from digitized genome sequence information and its transplantation into a M. capricolum recipient cell".
- **S9** Wyse and Dickie, Journal of Ecology, 2017, doi 10.1111/1365-2745.12725 (abstract). "the best estimate of the proportion of species with desiccation‐sensitive seeds is likely to be approximately 8%"; moist tropical forests "an estimated 18·5%".
- **S10** Royal Botanic Gardens Kew, news release for Wyse, Dickie and Willis, Nature Plants, 2018. https://www.eurekalert.org/news-releases/790812 "36 per cent of 'critically endangered' species produce recalcitrant seeds".
- **S11** Svalbard Global Seed Vault, home page, undated. https://www.seedvault.no/ "1 417 799 seed samples"; "6 587 species".
- **S12** Svalbard Global Seed Vault, "The Facility". https://www.seedvault.no/about/the-facility/ "a stable temperature of between minus 3 and 4°C"; "a total capacity to store 4.5 million seed accessions"; "between 40 and 60 meters thick"; "will remain frozen for a long time, even in the event of no artificial cooling". Halls "about 9.5 x 27 meters", 1.5 million samples each; the 6 m height used is judgement.
- **S13** Crop Trust, "Svalbard Global Seed Vault". https://www.croptrust.org/work/svalbard-global-seed-vault "Each packet of seeds consists of an average of 500 seeds."; "Like a safety deposit box, depositors retain ownership of their seed boxes".
- **S14** FAO, "Practical guide for the application of the Genebank Standards: orthodox seeds", 2022. https://www.fao.org/4/cc0021en/cc0021en.pdf "ideally setting viability monitoring test intervals at one-third of the time predicted for viability to fall to the determined regeneration threshold, but not exceeding 40 years"; "regenerating when viability drops below 85 percent"; "A safety duplicate sample for every original accession is stored at a distant location"; "a safety duplicate of an accession in a seed genebank should contain at least 500 viable seeds for cross-pollinating species and a minimum of 300 seeds for genetically uniform accessions".
- **S15** PBS NewsHour (Associated Press), on the Millennium Seed Bank's 25 years, 2025. https://www.pbs.org/newshour/science/seed-bank-in-england-marks-25-years-of-preserving-plant-diversity "holds more than 2.5 billion wild plant seeds"; "from around 40,000 species".
- **S16** BBC Science Focus, on the Millennium Seed Bank. https://www.sciencefocus.com/planet-earth/worlds-largest-doomsday-vault-seeds "over 6.6 tonnes of seeds"; "40,150 different plant species".
- **S17** San Diego Zoo Wildlife Alliance, "Frozen Zoo". https://sandiegozoowildlifealliance.org/frozen-zoo and https://sandiegozoowildlifealliance.org/frozen-zoo-50th "The Frozen Zoo contains over 11,500 cell lines, representing more than 1,300 species and subspecies"; "over 2,300 gametes, representing over 470 species and subspecies".
- **S18** Leibniz Institute DSMZ. https://www.dsmz.de/dsmz "about 42,900 different bacterial and archaeal strains"; "10,600 fungal strains". https://www.dsmz.de/collection/catalogue/microorganisms/faq "At the DSMZ, freeze-dried ampoules are stored at 10°C in the dark."; "The DSMZ does not set an expiry date on freeze-dried cultures."
- **S19** ICARDA, "ICARDA and Svalbard Global Seed Vault", 2019. https://www.icarda.org/node/13744 "a total of 116,476 accessions"; "a total of 71,229 accessions were sent to SGSV since 2017". Yearly figures from its table.
- **S20** FAO, "Cryoconservation of animal genetic resources", 2012, section on developing collections. http://www.fao.org/4/i3017e/i3017e03.pdf "The Ne of a reconstituted population should be at least 50, which corresponds to a rate of inbreeding of 1 percent per generation." Ne is the effective number of breeding animals.
- **S21** Walters, Wheeler and Stanwood, Cryobiology, 2004, doi 10.1016/j.cryobiol.2004.01.007 (abstract). "half-lives projected as approximately 500 and approximately 3400 years for fresh lettuce seeds stored in the vapor and liquid phases of liquid nitrogen, respectively"; "cryogenic temperatures were not sufficient to stop deterioration".
- **S22** MVE (Chart), 1800 Series freezer data sheets. https://www.bsilab.com/wp-content/uploads/2021/02/Chart-MVE-1800-Series-LN2-Freezers-Spec-Sheet.pdf and https://labrepco.com/wp-content/uploads/2018/12/MVE-HEco-1800-Series-Liquid-Nitrogen-Freezer-Spec-Sheet.pdf Model 1892P-190: 92,250 vials, 296 L under the platform, 2,179 kg full; "Temperature Crosses -135°C 25 days after liquid supply removed".
- **S23** The Engineering ToolBox, "Nitrogen". https://www.engineeringtoolbox.com/nitrogen-d_1421.html 199,000 J/kg; 808.4 kg/m3.
- **S24** Erlich and Zielinski, "DNA Fountain", Science, 2017, doi 10.1126/science.aaj2038 (abstract). "a perfect retrieval from a density of 215 petabytes per gram of DNA".
- **S25** Stirling Cryogenics, StirLIN data sheet, 2026. https://stirlingcryogenics.com/wp-content/uploads/2026/06/DS-StirLIN-family_Stirling-Cryogenics_LR.pdf StirLIN-8: 97 L an hour, 122 kW (columns read from the sheet's extracted text).
- **S26** Swanger and others (NASA Kennedy), on pumping down large hydrogen tanks, 2024. https://ntrs.nasa.gov/citations/20240000073 "resulting in a decrease in boiloff from roughly 3,800 L/day to 800 L/day". Augustynowicz, Fesmire and Wikstrom (NASA), "Cryogenic Insulation Systems", 1999. https://ntrs.nasa.gov/citations/19990053342 perlite powder in vacuum 1.5 mW/m-K, polyurethane foam 21.
- **S27** LTO Program, "LTO-9". https://www.lto.org/lto-9/ 18 TB native.
- **S28** Glenister, Whittingham and Lyon, Journal of Reproduction and Fertility, 1984, doi 10.1530/jrf.0.0700229 (abstract). "there appeared to be no detrimental effect of up to 200 cGy on frozen 8-cell mouse embryos".
- **S29** Whittingham, Lyon and Glenister, Genetical Research 29:171, 1977 (full text, Cambridge University Press), doi 10.1017/S0016672300017237. "no DNA repair will occur during storage at -196 °C"; half-lethal dose 388 to 473 rad for unfrozen 8-cell embryos; "glass, DMSO and low temperature itself afford some radiation protection".
- **S30** Wakayama and others, Science Advances, 2021. https://pmc.ncbi.nlm.nih.gov/articles/PMC8195474/ "even after the FD sperm samples were exposed to 30-Gy x-rays"; 869.8 mGy over 5 years 10 months.
- **S31** Wakayama and Wakayama, Journal of Reproduction and Development, 2026, PMC13286714. "fresh sperm exposed to doses below five Gy exhibit impaired fertility".
- **S32** Riviello-Flores and others, Plants, 2022 (review), PMC9102721: citrus "LD 50 at 127 Gy in 'Alemow', and 156 Gy in sour orange", chickpea 150 Gy, others 19 to 225. Huang and others, BMC Genomics, 2026, PMC13471681: *Brassica juncea* 971 Gy.
- **S33** Ulrich and others, "Experimental studies addressing the longevity of Bacillus subtilis spores - The first data from a 500-year experiment", PLoS ONE, 2018. https://pmc.ncbi.nlm.nih.gov/articles/PMC6279046/ 90% killed at 780.5 ± 62.4 Gy, air-dried, X-rays.
- **S34** Takahashi and others, Nature Communications, 2024. https://pmc.ncbi.nlm.nih.gov/articles/PMC11401870/ "irradiation of the longest exposed samples equivalent to 4.4 million years of exposure at sea level in New York City". Neutrons only, dried DNA.
- **S35** Globus and Strout, "Orbital Space Settlement Radiation Shielding", NSS Space Settlement Journal, 2017, Table 2. https://NSS.org/wp-content/uploads/2018/01/NSS-JOURNAL-Orbital-Space-Settlement-Radiation-Shielding.pdf "Lunar regolith, which has little hydrogen, is a poor radiation shielding material."
- **S36** Particle Data Group, "Atomic and Nuclear Properties of Materials", 2024. https://pdg.lbl.gov/2024/AtomicNuclearProperties/ nuclear interaction lengths in g/cm2: iron 132.1, lead 199.6, tungsten 191.9, polyethylene 78.5, lithium hydride 68.1, graphite 85.8, rock 101.3, aluminium 107.2.
- **S37** Simonsen and Slaba (NASA), "Galactic Cosmic Radiation Shielding: Science on the Lunar Surface", July 2025. https://ntrs.nasa.gov/citations/20250006713
- **S38** Canadian Nuclear Safety Commission, "Natural background radiation". https://www.cnsc-ccsn.gc.ca/eng/resources/fact-sheets/natural-background-radiation/ worldwide about 2.4 mSv a year; Vancouver, at sea level, "about 0.30 mSv" from cosmic rays.
- **S39** Matthiä and Berger (DLR), Space Weather, 2024, doi 10.1029/2024SW004095. https://elib.dlr.de/210448 "substantial differences between the models exist".
- **S40** Bond and others, Acta Astronautica, 2019, doi 10.1016/j.actaastro.2019.07.022 (abstract); data described in Data in Brief, PMC6920470. "polymers and composites should be used instead of metals, if they can serve their primary purpose."
- **S41** Slaba and others, Life Sciences in Space Research, 2017, doi 10.1016/j.lssr.2016.12.003 (abstract). "dose equivalent values actually increase beyond ∼20g/cm2 of aluminum shielding, primarily as a result of neutron build-up".
- **S42** Horst and others, Life Sciences in Space Research, 2022, doi 10.1016/j.lssr.2022.03.003 (abstract). "A method to reduce the neutron contributions to ambient dose equivalent by means of a two-layer shielding combination is proposed." Dribi and Ounoughi, 2025, doi 10.2298/ntrp2503192d (abstract). "placing the polyethylene layer on the inner side of the shielding structure significantly improves the overall performance of aluminum."
- **S43** Nias and Ebert, International Journal of Radiation Biology, 1969, doi 10.1080/09553006914551021 (abstract; human HeLa cells).
- **S44** Nandi and others, Poultry Science, 2016, PMC4988548. "Embryo cryopreservation is not feasible for egg-laying animals, and chicken semen conservation has variable success for different chicken breeds."
- **S45** Khosla and others, Advanced Biosystems, 2020, PMC8627598 (abstract).
- **S46** Bolton and others, Reproduction and Fertility, 2022, PMC9346332 (review). "So far, it has not been possible to cryopreserve any marsupial spermatozoa successfully".
- **S47** Clulow and Clulow, Reproduction, Fertility and Development, 2016, doi 10.1071/rd15466 (abstract).
- **S48** Zhan and others, Nature Communications, 2021, PMC8065140 (abstract).
- **S49** Revive and Restore, "Black-footed ferret". https://reviverestore.org/projects/black-footed-ferret/ US Fish and Wildlife Service, 2024 and 2025. https://fws.gov/press-release/2024-04/innovative-cloning-advancements-black-footed-ferret-conservation and https://www.fws.gov/story/cloned-black-footed-ferret-kits-offer-hope-species
- **S50** University of Sydney news release, 2019. https://www.eurekalert.org/news-releases/540633 "This gives a pregnancy rate of 61 percent for the 50-year-old semen against 59 percent for recently frozen sperm".
- **S51** van Treuren, de Groot and van Hintum, Genetic Resources and Crop Evolution, 2013, doi 10.1007/s10722-012-9929-0 (abstract). "only 3.3 % of the monitoring tests revealed below-threshold germination values".
- **S52** Coudy and others, PLoS ONE, 2021. https://pmc.ncbi.nlm.nih.gov/articles/PMC8585539/
- **S53** Lloyd and others, mSystems, 2018, PMC6156271 (abstract).
- **S54** Cugia and others, Radiation Protection Dosimetry, 2011, doi 10.1093/rpd/ncq541 (abstract). Dead cells "were significantly lower for cells irradiated at -196°C than those irradiated at room temperature."
- **S55** Food Science Australia (CSIRO), "Refrigeration containers off power in ambient temperatures", 2007, Table 1. https://meatupdate.csiro.au/infosheets/Refrigeration%20Containers%20off%20power%20in%20ambient%20temperatures%20-%202007.pdf FreightWaves, "Americold's Secret to Surviving Power Outages". https://www.freightwaves.com/news/americolds-secret-to-surviving-power-outages
- **S56** Hagedorn and others, BioScience, 2024, doi 10.1093/biosci/biae058 (abstract): "a passive lunar biorepository for long-term storage". Their 2026 plan (Journal of Heredity, PMC13539440) puts it under "8 to 10 m of lunar regolith", with polyethylene boxes, in line with the 5.8 m of rock found here for a warmer target.
- **S57** Wikipedia, "Svalbard Global Seed Vault", citing Science 2006 and The Economist 2012, neither reached. A secondary source.
- **S58** Tepfer and Leach, Astrobiology, 2017, PMC5369387.
- **S59** Philpott, Pence and Coffey, Applications in Plant Sciences, 2022, PMC9575134. "Cryopreservation is one of the most effective and reliable methods of long‐term storage for many exceptional species".
- **S60** Yoshida and others, Heliyon, 2022, PMC9433677.
- **S61** Bielanski and others, Cryobiology, 2003, doi 10.1016/s0011-2240(03)00020-8 (abstract).
- **S62** Wikipedia, "Recalcitrant seed", read 2026-12-22 (a secondary source). https://en.wikipedia.org/wiki/Recalcitrant_seed Its list has avocado, mango, cocoa, rubber tree, sweet chestnut and the acorns of many oaks. Used for which plants `data/ship/gene_vault.ron` keeps as shoot tips.
- **S63** Panis, Nagel and Van den houwe, "Challenges and Prospects for the Conservation of Crop Genetic Resources in Field Genebanks, in In Vitro Collections and/or in Liquid Nitrogen", Plants, 2020, 9(12), 1634, read 2026-12-22. https://www.mdpi.com/2223-7747/9/12/1634/htm Coconut, citrus, coffee and cacao seed is recalcitrant or intermediate; garlic and banana make none; potato, cassava, taro and yam are kept as clones. Not found, so taken as dry seed: tea, breadfruit, cinnamon, vanilla, orchid, willow, saffron, ginger and turmeric.
