# The fleet as a train: the standard ring, the disc locomotive, still homes, the jump, build pace and food by sunlight (2026-12-18)

Why this exists: the operator's six messages of 2026-12-18. He starts from the band roof's research
([2026-12-18-band-roof-forms](../2026-12-18-band-roof-forms/README.md)) and moves on to discs that
are spaceships, build the rings and pull them like a train. Their ends are still homes, a hub and
the jump module, and the fleet builds one ring a leg and grows food by sunlight. His words are
quoted in full in
[the master plan, section 3.22](../../../design/mothership-master-plan.md#322-the-fleet-as-a-train-standard-rings-disc-locomotives-still-homes-and-the-jump-2026-12-18),
which is the design. This note is its arithmetic.

The scripts sit beside this note; each runs with `node <file>.js` and prints every figure below:

| Script | What it works out |
|---|---|
| `standard-ring.js` | candidate standard rings: spin, walking, hull, masses, homes, rings per million |
| `train.js` | a train of rings between two still discs: shield, mass, thrust, turning, the view from each ring |
| `sunlight.js` | the star's light for crops, the collector, the beam down the axis, heat, the sunline's brightness |
| `build-pace.js` | materials and energy per ring, the throughput one ring a leg needs, the leg, the jump's charge, combat's share |
| `still-homes.js` | the dose behind still homes' windows, the window kinds, the trip from a ring, weightlessness |
| `max-radius.js` | the largest ring each material allows, the practical ceiling, stronger fibres, and what a bigger ring costs in build time |

Marks: **(S)** a source, listed at the end; **(D)** derived by these scripts or the scripts they
reuse; **(J)** a judgement, to be replaced by a source when one is found. Everything not marked
comes from the master plan or the generator's data (`data/ship/gen_rules.ron`).

Shared assumptions: the 1,000,000-home band's cross-section, unchanged from 3.20 and 3.21. That is
a 5 m deck, 13 m underside, a 2 m floor zone and the hull, with 10 t/m2 of water outside it, under
a clear roof holding only air. Gravity is 1 g. Homes sit on the grid of
`colony-any-size.js`: `floor(floor(2 pi R / 142) * 4 * floor((L - 6) / 48) * 2 * 0.94)`.

## 1. The standard ring

Walls are pressure walls only (0.3 t/m2): in a train, collars and end skirts shield them. The hull
is sized by t = qR / (sigma - rho g R) at the hull load of 140 kPa (the air plus the floor, the
roof's ties holding the air), at the working stresses in `gen_rules.ron`. (D)

| Ring | Radius x width | Homes | Spin | Walking Coriolis | Hull | Total | A home | Rings per million homes |
|---|---|---|---|---|---|---|---|---|
| A, the 10,000 module's | 1,000 x 1,200 m | 7,941 | 0.95 rpm | 2.8% of g | S690QL steel, 4.05 t/m2 | 0.14 Gt | 17,790 t | 126 |
| B, the 100,000 module's | 2,465 x 2,958 m | 50,000 | 0.60 rpm | 1.8% | carbon, 0.44 t/m2 | 0.68 Gt | 13,651 t | 20 |
| B', the same in maraging steel | 2,465 x 2,958 m | 50,000 | 0.60 rpm | 1.8% | 3.69 t/m2 | 0.83 Gt | 16,656 t | 20 |
| C, the 1,000,000 module's (built) | 7,765 x 9,318 m | 500,395 | 0.34 rpm | 1.0% | carbon, 1.47 t/m2 | 7.21 Gt | 14,412 t | 2 |
| **D, recommended** | **7,765 x 1,878 m (39 row pairs)** | **100,595** | **0.34 rpm** | **1.0%** | **carbon, 1.47 t/m2** | **1.46 Gt** | **14,469 t** | **10** |
| E | 7,765 x 4,662 m (97 row pairs) | 250,197 | 0.34 rpm | 1.0% | carbon, 1.47 t/m2 | 3.61 Gt | 14,426 t | 4 |

Ring D's masses: floor 364 Mt, shield 919, hull 135, roof 30, air 8. Floor 91.6 km2 (911 m2 a
home). Spinning it up takes 15.5 TWh. A 10 m/s spoke lift takes 13 minutes, at 7.2% of g
sideways. Gravity at head height is 0.023% less than at the feet. (D)

**What changes with the radius** (D):
- **Spin and comfort** improve with size: 0.95 rpm at 1 km, 0.34 at 7.765 km. Walking Coriolis
  falls from 2.8% of g to 1.0%.
- **The hull costs more per home** as the radius grows, since its wall thickens with R. The carbon
  hull a home: 165 t at 1 km, 401 at 2.465, 663 at 4, 834 at 5, 1,340 at 7.765.
- **Steel stops working** past about 2.5 km: S690QL needs 16.68 t/m2 at 2,465 m and cannot hold
  itself at 7,765 m. Maraging T-250 needs 25.79 t/m2 there. Only carbon composite reaches 7.765 km.
- **Total mass a home** is nearly flat (13,700 to 17,800 t), because the shield and floor dominate
  and scale with the floor.

**What changes with the width** (D): almost nothing per home, once the ends are shielded by discs
and collars. 3.20.4's argument for rings 1.2 radii long was the cost of end caps; in a train the
caps are shared discs, so the width becomes a free choice, the build-pace knob. A ring D a fifth
the width of C costs 14,469 t a home against C's 14,412.

**Verdict.** Fix the radius at 7,765 m: it is the ring the player's home already stands on (1.10,
"so it looks as grand as possible"), the generator's ring, the gentlest spin, and one disc size for
the whole fleet. Fix the width at 39 row pairs (1,878 m, about 100,000 homes, "a city a ring") so
one ring is one leg's work (section 8). The fixed thickness is the cross-section above. The cost
of the big radius: the carbon hull is 9% of the ring's mass but about 96% of its energy
(section 8), and per home it is 3.3 times B's. The cheaper alternative is B (2,465 m), at about a
third of the energy a home, with a faster spin and a disc a third the size.

## 2. The train and its discs

Rings sit on a still spine through hub stations: an 80 m gap between rings (a 60 m hub and two 10 m
bearing gaps, as `colony-module.js`). A still collar of 10 t/m2 water, 120 m wide, covers each gap
15 m outside the shield. At each end a still disc of clear water stands 30 m off the end ring, with
a skirt like a collar over the end ring's edge wall. (D, `train.js`)

**The disc** (D): radius 7,650 m, 49 m inside the roof's crown so it can pass through a ring (the
yard, below). A solid centre 1,500 m in radius (J) holds machinery; the other 96% of its face is
clear water. The disc weighs 2.11 Gt: 1.84 Gt of water plus a 15% frame (J). A collar or skirt
weighs 58.9 Mt.

| Train | Homes | Length | Mass | Shield, m2 a m2 of floor | Discs' share of the mass |
|---|---|---|---|---|---|
| 2 rings | 201,190 | 4.0 km | 7.3 Gt | 3.11 | 57.8% |
| 10 rings | 1,005,950 | 19.7 km | 19.4 Gt | 1.47 | 21.8% |
| 20 rings | 2,011,900 | 39.3 km | 34.6 Gt | 1.27 | 12.2% |
| For comparison: today's two 9,318 m rings with the same discs | 1,000,790 | | 18.8 Gt | 1.43 | |
| A lone drum (3.20.4) / a lone band (3.21.7) | | | | 1.84 / 2.18 | |

So ten narrow rings shield about as well as two wide ones (1.47 against 1.43, 3% more skin, 3% more
mass), and better than any lone ring. A train of two is shield-heavy: a small train is mostly disc.

**Spin balance** (D): a ring's angular momentum is 3.07e18 kg m2/s. Rings spin in counter-turning
pairs, and the spine carries the torque between them, so the two of a pair need not be neighbours.
Spinning a ring up in 30 days puts 1.19e12 N m through the spine. A spine tube 150 m in radius
needs an 84 mm carbon wall for that (123 t a metre), 28 mm if the spin-up takes 90 days. **A new
ring must spin up against a partner that is also new**, or it would brake a spinning ring. So the
yard's unit is a pair: the first ring of a pair is fitted out still and weightless, and the two spin
up together.

**The yard, like a tunnel-boring machine** (D): a tunnel-boring machine builds the tunnel's lining
ring by ring around itself and pushes off it. The disc builds its ring the same way, slice by slice
around its own rim, each slice a 48 m bay matching the hull's hoop ribs (39 slices a ring). Then it
jacks itself forward along the spine. It moves 1,958 m a ring; jacked at 1e-5 g that takes
2.5 hours, and the train recoils 213 m. No propellant is spent: the push is against the train.

## 3. Thrust: a finding about 3.14

Master plan 3.14 allows a routine push of 0.02 g and a cap of 0.05 g. At these masses no drive can
give that (D):

| Push | 10-ring train, 19.4 Gt: electric drive at 30 km/s | Chemical, 4.4 km/s | Each ring's bearing carries |
|---|---|---|---|
| 0.02 g (3.14's routine) | 57,200 TW, 127,000 t/s of propellant | 8,390 TW, 866,000 t/s | 29 million t-force |
| 0.001 g | 2,860 TW | 419 TW | 1.46 million t-force |
| 1e-5 g | 28.6 TW, 63.5 t/s | 4.19 TW, 433 t/s | 14,600 t-force |
| 1e-6 g | 2.86 TW, 6.35 t/s | 0.42 TW, 43.3 t/s | 1,460 t-force |

Even Drum 1 alone (about 109 Mt) at 0.02 g needs 321 TW of electric drive (714 t/s) or 47.1 TW
chemical (4,870 t/s). For scale, the world used 30,856 TWh of electricity in 2024, 3.5 TW on
average (S). A 10 m/s change of the 10-ring train costs 6.48 Mt of propellant and 810 TWh at
30 km/s, or 44.1 Mt and 119 TWh at 4.4 km/s.

**So:** routine pushes of about 1e-6 g, at most 1e-5 g, from drives on both discs. The train
travels by jumping and otherwise sits in natural orbits. The lean at 1e-5 g is 0.0006 degrees,
nothing anyone could notice. 3.14's 0.02 g and 0.05 g stay as the caps the floors are built to,
never as pushes. Turning the whole train once a year as a body (to keep its axis on the star)
needs 1.23e14 N m s, 534 t of propellant at the disc rims; each ring's 6.12e11 N m of gyroscopic
torque while tracking goes through the spine to its counter-turning partner. (D)

## 4. Food by sunlight

**The star's light** as a blackbody at the flux Earth gets, 1361 W/m2 (S, Kopp and Lean), counting
photons in 400 to 700 nm (D):

| Star | PAR share | umol/J | Unbroken light | A day of it |
|---|---|---|---|---|
| M dwarf, 3200 K | 10.5% | 4.93 | 702 umol/m2/s | 61 mol/m2 |
| K star, 4400 K | 25.7% | 4.72 | 1,648 | 142 |
| the Sun, 5772 K | 36.6% | 4.57 (the standard conversion, S) | 2,277 | 197 |
| F star, 6500 K | 38.9% | 4.51 | 2,386 | 206 |

**The classic schemes, applied to one ring D:**
- **Stanford torus** (S, SP-413 chapter 5): a still mirror over the hub sends sunlight "parallel to
  the axis of rotation" onto a ring of secondary mirrors. Windows cover a third of the surface,
  behind chevrons that "pass light by a succession of reflections but block cosmic rays". Farms got
  1000 W/m2, homes 200. On a band the chevrons are the roof, so the roof passes light but no view.
- **O'Neill cylinder** (S, O'Neill 1974): "alternating strips of land area" and window, planar foil
  mirrors that "rotate with the cylinders", "the cylinder axes are always pointed toward the Sun",
  and "agriculture is carried on elsewhere". On ring D, window strips of half the floor lose 50,298
  homes, and each window needs its own shield. (D)
- **Bernal sphere and Island One** (S, SP-413 chapter 4): agriculture "placed in thin toruses
  outside the shielded sphere". In a train that is farm rings beside home rings, each ring's light
  set apart.
- **Lamps only:** crop light (28 mol a day) on the whole floor takes 10.60 GW of electricity a
  ring, about 31.8 GW at the reactors (D). Between the stars, the only choice.

**The recommendation, O'Neill's axis with SP-413's mirror and a light pipe.** Point the train's
axis at the star. A still thin-film collector stands ahead of the bow and shades it. It sends the
light through a cold mirror: 400 to 700 nm goes on, the infrared goes to space or to cells, as
Nakamura's splitter did (S). The light passes a mirror labyrinth in the bow disc's solid centre,
which turns light but not cosmic rays. It then runs down the axis as an annular beam, and each
ring's diffusers send it out as a line of light along the axis, the **sunline**, with shutters for
the day. The chain (J for each step, S for the total's check):

| Step | Efficiency |
|---|---|
| collector, aluminised film, aged | 0.90 |
| cold mirror | 0.95 |
| labyrinth, 3 dielectric reflections | 0.941 |
| relay mirrors down the axis | 0.97 |
| the sunline's extractors and diffusers | 0.85 |
| the clear roof, four panes straight on (band-roof research) | 0.75 |
| **in all** | **0.50** (Nakamura and others measured 0.405 for a whole fibre system, S) |

**Collector for one ring, at a Sun-like star** (D), on a 16 h day:

| Distance | Crop light, 28 mol, whole floor | Daylight, 15 mol |
|---|---|---|
| 1 AU | 39.3 km2 (0.43 of the floor) | 21.1 km2 |
| 1.52 AU (Mars) | 90.8 km2 | 48.7 km2 |
| 2.5 AU | 245.7 km2 (2.7 floors) | 131.6 km2 |
| 5.2 AU (Jupiter) | 1,063 km2 (11.6 floors) | 569.4 km2 |

Rings that stagger their days need two thirds of that (26.2 km2 at 1 AU). A 16 h day at 28 mol is
486 umol/m2/s; at 15 mol, 260; full summer sun on Earth is about 2,000 (D). Ten rings at 1 AU need
a collector 11.2 km in radius, 393 km2, which shades the whole train. The beam carries 153 GW of
light, 1,442 to 2,040 m in radius at 8.6 to 17.4 suns. (D)

**The sunline's brightness** (D): 300 m wide, about 433,000 cd/m2 (2.2 degrees across from the
floor). 600 m wide, about 217,000; 1,200 m wide, about 108,000. The Sun's disc is 4,185 to 16,740
times brighter. It is far too bright to stare at, but it is no sun.

**Where sunlight stops paying** (D): the collector reaches a whole floor's area near 1.5 AU for crop
light. By 2.5 to 5 AU it is 3 to 12 floors, so lamps take over there, and between the stars.

## 5. Heat

Edge-on to the star and shaded by the collector, the rings see cold space all round. **The hull's
outer skin is each ring's radiator**, and its emissivity (louvres or a variable coating) is the
thermostat. Per ring, holding the skin at 280 K (D):

| Case | Heat | Emissivity needed |
|---|---|---|
| sunlit 28 mol, homes at 1.0 kW average | 6.60 GW (72 W/m2 of floor) | 0.21 |
| sunlit 15 mol | 3.58 GW | 0.11 |
| lamps on the whole floor, 28 mol at 2.8 umol/J | 10.71 GW | 0.33 |
| lamps on the gardens only (19% of the floor), daylight LEDs elsewhere (3.18.1) | 2.30 GW | 0.07 |
| every home all-on at 21.9 kW, sunlit 28 mol | 8.71 GW | 0.27 |

At emissivity 0.85 the skin would freeze (151 to 222 K). The old rule of 6.2 m2 of fin a kW
(3.18.4) asks for 40 km2 of fins; the hull's own skin is 91.9 km2.

**The heat must be carried across the shield.** Heated from the floor's side, which is "up" in the
spin's gravity, still water layers stably and only conducts. 71 W/m2 across 10 m of it would need
1,183 K of difference. So the shield water is pumped, or a coolant loop runs through it: with a
10 K rise, about 155 t of water a second a ring. (D) The reactors keep their own hot radiators on
the discs and hubs.

## 6. Still homes and the hub

The open sky gives 77 uSv an hour from the whole sky, 38 from half: 0.67 Sv a year (S, MSL's RAD,
1.84 mSv a day). A home may add 1 mSv a year, the public limit (S, ICRP 103), on top of its walls'.
(D below)

| Window | Dose |
|---|---|
| bare, seen from 3 m, 16 h a day | at most 0.25 m2 for 1 mSv a year |
| bare, seen from 5 m, 16 h a day | at most 0.70 m2 |
| a 3 x 2 m picture window seen from 3 m | 23.8 mSv a year |
| a 1 x 1 m window seen from 3 m | 4.0 mSv a year |
| **mirror relay** (a periscope: two front-surface mirrors at 0.95 each, J) | 90% of the light in true colour; no straight path for a cosmic ray |
| clear water, 10 m | 91% blue, 57% green, 3% red (S, Pope and Fry) |
| the hub's bare dome, half the sky | 2 mSv a year at an hour a week; the year's limit in 26 hours |

**So still homes look out through mirror relays**, the light turned twice through the wall: true
colour, no dose. Bare glass is for a small shuttered dome in the hub, where the stay is short.

**Getting there** from ring 1, 5 or 10 to the stern disc (D):
- a spoke lift to the axis: 13 minutes at 10 m/s, 7.2% of g sideways;
- a transfer car at the hub, spinning its riders down from 0.34 rpm in 30 s (0.00118 rad/s2);
- the spine's rail at 0.1 g to 100 m/s: 1.1 to 4.8 minutes.

Door to door that is 17 to 21 minutes.

**Weightlessness:** with no countermeasures, about 1% of weight-bearing bone is lost a month
(S, NASA), and station crews exercise about 2 hours a day. A year still and idle costs about 12%.

## 7. The jump

A game fiction (the master plan's 3.14), fitted to the physics around it. Proposed law, data:
energy = mass x (an opening term + c x distance). For scale (D):

| Charge | c, kWh a tonne a light-year | A 10 t drone hold jumping 3 AU |
|---|---|---|
| 1 ly for the 10-ring train (19.4 Gt) in 7 days at 20 GW | 0.173 | 0.08 Wh |
| in 3 days at 50 GW | 0.186 | 0.09 Wh |
| in 1 day at 100 GW | 0.124 | 0.06 Wh |

With c alone, short drone jumps are nearly free; the opening term is the drone lane's lever. An
aborted 3.4 TWh charge dumped into both discs' water warms it 0.8 K.

**The leg** (D, from S): Reylé and others count 339 star systems within 10 parsecs. Taken as a
random scatter, neighbours are on average about 4.2 light-years apart, so at the starting reach of
1 light-year a leg is about 5 jumps.

## 8. Build pace

**One ring D** (D, energy per kg below):

| Part | Mass | Energy | Share |
|---|---|---|---|
| shield water, from ice (0.2 kWh/kg, D) | 919 Mt | 184 TWh | 1.3% |
| soil, homes and the rest (0.05, J) | 238 Mt | 12 TWh | 0.1% |
| steel deck plate (2.0, J; the carbonyl reaction's own heat 0.87, S) | 126 Mt | 252 TWh | 1.7% |
| hull fibre, 60% (148 kWh/kg on site, S) | 81 Mt | 11,988 TWh | 81.7% |
| hull resin, 40% (40, J; olefins from CO2 and water 30 to 33, S) | 54 Mt | 2,160 TWh | 14.7% |
| roof and edge walls (2.0, J) | 30 Mt | 60 TWh | 0.4% |
| oxygen for the air (6.0, J) | 2 Mt | 11 TWh | 0.1% |
| **in all** | **1,450 Mt** | **14,666 TWh, 146 GWh a home** | |

With the water baked out of clay-bearing rock (2.0 to 3.8 kWh/kg, S) instead of melted from ice:
17,148 TWh. The same arithmetic gives ring C 72,766 TWh (the same per home), B 2,356 TWh (47 GWh a
home) and A, steel, 106 TWh (13 GWh a home). **The carbon hull is the ring's cost**: a cheaper
fibre route or a smaller radius are the levers. An end disc is mostly its 1.84 Gt of water: about
370 TWh at 0.2 kWh/kg plus its frame, a fortieth of a ring's energy (D).

**One ring D a leg, against Earth** (D; the world's steel 1,882.6 Mt in 2024, S; the world's
extraction about 100 Gt a year, S):

| Leg | Material a day | Against the world | Power on average | Collector at 1 AU, a quarter of the light turned to work (J) |
|---|---|---|---|---|
| 90 days | 16.1 Mt | 3.1 times its steel; 5.9% of all it extracts | 6.79 TW | 19,956 km2 (79.7 km radius) |
| 365 days | 4.0 Mt | 0.8 times its steel; 1.5% | 1.67 TW, about half the world's electricity | 4,921 km2 (39.6 km) |
| 5 years | 0.8 Mt | 0.2 times; 0.3% | 0.33 TW | 984 km2 (17.7 km) |
| 10 years | 0.4 Mt | 0.1 times; 0.1% | 0.17 TW | 492 km2 (12.5 km) |

A home of ring D is 14,413 t of material. The industrial countries keep 335 t of built stock a
person, and the world extracts about 12.5 t a person a year (S). The yard works during the dwell at
each star, on sunlight. Its collector is the same film as the lights' collector, grown past it, and
the lights' surplus feeds the yard's furnaces while the rings sleep.

**Where the materials come from** (the master plan's 3.18.7 and drone-mining.md; sources in the
ship-sizing research B and E): water and nitrogen from icy bodies and comets; carbon, organics and
soil from carbonaceous asteroids; iron and nickel by carbonyl from metal asteroids; silicates for
glass from any rock. The fleet's harvesters bring the bulk, and players' drones add to it.

## 9. Combat as a sink

The world spent 2.5% of its GDP on arms in 2024 (S, SIPRI). The United States spent 35.8% at the
peak of the Second World War, 1945 (S, CRS RS22926). (D below)

| Combat's share of the fleet's output | A 365-day ring stretches to | or the yard grows |
|---|---|---|
| 2.5% | 374 days | 1.03 times |
| 10% | 406 days | 1.11 times |
| 35.8% | 569 days | 1.56 times |

By mass combat is tiny: a million one-tonne missiles a leg is 0.07% of a ring. It competes for the
refined lines, the fibre plant, energy and fabricator hours, not bulk tonnage. So the budget counts
value and fabricator time, not tonnes.

## 10. The view down the train

From the middle of each ring's floor in a train of 10 (share of the sky, D):

| Ring | Own far side | Other rings | Collars over the gaps | Through the bow disc | Through the stern disc | Bow disc's centre | Stern disc's centre |
|---|---|---|---|---|---|---|---|
| 1 (at the bow) | 11.6% | 38.3% | 2.0% | 42.8% | 3.9% | 83 degrees up | 23 degrees up |
| 3 | 11.6% | 53.3% | 2.7% | 24.2% | 6.3% | 58 | 28 |
| 5 | 11.6% | 59.4% | 2.9% | 13.7% | 10.5% | 41 | 36 |
| 10 (at the stern) | 11.5% | 38.1% | 1.9% | 3.9% | 42.9% | 23 | 83 |

Near a star, the bow disc shows the collector's shaded back. The stern disc shows the night sky,
with the planets lit from behind the viewer, so they are full.

## 11. The largest ring

The operator asked, relayed by the orchestrator the same day: "What's the maximum radius ring we
can build?" (`max-radius.js`)

**The theoretical ceiling.** A spinning wall at 1 g pulls on itself with stress rho g R. The widest
ring whose wall can hold only itself, with nothing on it, is R_max = s_w / (rho g), at the working
stresses of `gen_rules.ron` (D):

| Material | Working stress | Density | Widest ring |
|---|---|---|---|
| S690QL steel | 355 MPa | 7,850 kg/m3 | 4.6 km |
| aluminium 2219-T87 | 213 | 2,840 | 7.6 km |
| Ti-6Al-4V | 448 | 4,470 | 10.2 km |
| maraging T-250 | 952 | 8,027 | 12.1 km |
| basalt fibre composite | 655 | 2,060 | 32.4 km |
| aramid fibre composite | 828 | 1,344 | 62.8 km |
| carbon T700S composite | 1,275 | 1,560 | 83.3 km |
| **carbon T1100G composite**, in production (S: Toray's composite strength, 3,460 MPa at 60% fibre, halved) | 1,730 | 1,554 (J) | 113.5 km |
| carbon T1200 composite, announced 2023 (S: fibre 8.0 GPa; composite D, at T1100G's ratio) | 1,977 | 1,554 (J) | about 130 km |
| nanotube fibre composite, a what-if (S: fibre 8.2 GPa; composite and density J) | 2,027 | 1,300 | about 159 km |

The orchestrator's figures from master plan 3.20.3 (83, 63, 32, about 12, 10 and 7.6 km) agree.

**The practical ceiling is lower.** Every metre of radius thickens the wall, and past some radius
the hull outweighs the 10 t/m2 shield it carries, doubling the shell (D):

| Material | Band in a train (140 kPa) | Drum (238 kPa, 3.20.3's load) |
|---|---|---|
| aramid | 26 km | 18 km |
| carbon T700S | 34 km | 24 km |
| carbon T1100G | 47 km | 33 km |
| carbon T1200, estimate | 53 km | 38 km |
| nanotube what-if | 66 km | 46 km |

**A note on the loads.** The orchestrator's two carbon curves re-derive to within rounding:
2.5, 5.3, 10.4, 22.5 and 62.6 t/m2 of hull at 7.8, 15, 25, 40 and 60 km for a drum, and 1.5, 3.1,
6.1, 13.2 and 36.9 for the lighter case. The lighter curve is the right one for the train's band,
but for another reason than "shield on discs". The band keeps its shield on the hull, while its air
leaves the hull's hoop through the roof's ties: 140 kPa is the floor, the shield and the roof. A
drum with its shield moved off the ring happens to carry the same 140 kPa, from the air and the
floor.

**What a bigger ring costs.** Rings 1,878 m wide with a T700S hull, built by ring D's yard (sized to
build ring D in a year, 1.67 TW) (D):

| Radius | Homes | Hull | Mass | Energy | A home | At ring D's yard | A turn | A 10 m/s lift to the axis | Each disc's water |
|---|---|---|---|---|---|---|---|---|---|
| 2.5 km | 31,967 | 0.44 t/m2 | 0.43 Gt | 1,513 TWh | 47 GWh | 0.1 years | 1.7 min | 4 min | 0.2 Gt |
| 7.8 km | 100,595 | 1.47 | 1.46 | 14,677 | 146 | 1.0 | 2.9 | 13 | 1.8 |
| 15 km | 194,444 | 3.14 | 3.10 | 59,286 | 305 | 4.0 | 4.1 | 25 | 7.0 |
| 25 km | 324,367 | 6.12 | 6.05 | 191,129 | 589 | 13 | 5.3 | 42 | 19.5 |
| 40 km | 518,812 | 13.19 | 13.0 | 655,235 | 1,263 | 45 | 6.7 | 67 | 50.0 |
| 60 km | 778,365 | 36.73 | 36.2 | 2,730,497 | 3,508 | 186 | 8.2 | 100 | 112.7 |

The 7.8 km row matches section 8's ring D to 0.1%; the difference is the hull's radius, taken
20 m out here. The rim moves at 276 m/s at 7.8 km, 495 m/s at 25 km and 767 m/s at 60 km.

**Against one ring a leg.** The energy a home climbs with the radius, because the hull does. So
at a fixed yard a bigger ring takes longer per home, not just per ring. Holding a ring a leg at
ring D's energy, a 15 km ring could be only 465 m wide (about 48,000 homes), and a 25 km ring 144 m
(about 25,000). **About 7.8 km is the largest radius at which one ring a leg is still a city.**
Past it the radius buys a slower spin and a grander sky, and costs build pace.

**The 2030 fibre.** T1100G is a production fibre (S, Toray). At 7.8 km it thins the hull from 1.47
to 1.05 t/m2 and cuts ring D's energy about 28%, to 10,636 TWh (106 GWh a home). That assumes a
kilogram of it takes the same energy to make as T700S (J: its energy was not found). One ring a leg
at ring D's energy could then be 2,590 m wide, about 139,000 homes. It is recommended as a new
hull material row for the generator (working 1,730 MPa, 1,554 kg/m3), the standard ring's 2030
hull.

**A Bishop ring** (S, as Wikipedia describes it; Bishop's 1997 page was not opened): about
1,000 km in radius and 500 km wide, open-topped, its air held in by walls, of nanotube materials.
- **What it needs:** holding only itself at 1 g takes 9.8 MJ/kg of working specific strength, or
  19.6 at failure at the factor of 2 (D).
- **What exists:** T700S composite works at 0.82, 12 times short; T1100G at 1.11, 9 times short.
  The best nanotube fibre found breaks at about 6.3 MJ/kg, at an assumed density (J).
- **The gap:** single nanotubes exceed 100 GPa (S, as Zhang and others put it), so the strength
  exists at the scale of one molecule but no one has made it in bulk. A Bishop ring belongs to a
  far future, not a 2030 fleet.

## 12. Not settled here

- The disc's frame and machinery at 15% of its water, and its solid centre's 1,500 m radius, are
  judgements; the disc needs its own structural pass.
- The collars stand 15 m outside spinning shields, a small version of the failure mode Kalpana One
  warns of (a still shield passing a spinning hull). Their clearance and stiffness need a pass.
- The energies marked J (steel plant, resin, glass, oxygen, soil) are small next to the fibre's
  148 kWh/kg, which is sourced. A cheaper fibre route would change the verdicts most.
- The leg's length in the game is the operator's (realistic and simplified modes); the table in
  section 8 is what each length asks of the yard.

## Sources

- Kopp and Lean 2011, "A new, lower value of total solar irradiance", Geophysical Research
  Letters 38, L01706: 1360.8 W/m2.
- McCree 1972 and Thimijan and Heins 1983 (HortScience 18), photon and lux conversions: 4.57 umol/J
  for sunlight, about 54 lux per umol/m2/s.
- [NASA SP-413, chapter 5](https://settlement.nss.org/75SummerStudy/Chapt5.html) (the torus's
  mirrors, chevrons, farms, radiators) and
  [chapter 4](https://settlement.nss.org/75SummerStudy/Chapt4.html) (the Bernal sphere's farm
  toruses, Table 4-1).
- [O'Neill 1974, The Colonization of Space, Physics Today](https://nss.org/the-colonization-of-space-gerard-k-o-neill-physics-today-1974/).
- [Bernal sphere and Island One](https://en.wikipedia.org/wiki/Bernal_sphere), citing O'Neill's
  The High Frontier.
- Nakamura and others: [NTRS 20040087633](https://ntrs.nasa.gov/citations/20040087633), the optical
  waveguide system at 40.5%, lettuce equal to sodium lamps; SAE 1999-01-2105, the splitter sending
  400 to 700 nm to plants and the infrared to cells.
- Reylé and others 2021, "The 10 parsec sample in the Gaia era", Astronomy and Astrophysics 650,
  A201: 540 objects in 339 systems.
- [JPL, MSL's cruise dose](https://www.jpl.nasa.gov/news/data-from-nasa-rovers-voyage-to-mars-aids-planning/),
  1.8 mSv a day; [ICRP 103](https://icrp.org/docs/icrp_publication_103-annals_of_the_icrp_37(2-4)-free_extract.pdf),
  1 mSv a year for the public.
- [Pope and Fry 1997](https://omlc.org/spectra/water/abs/pope97.html), pure water's absorption.
- [NASA, bone and muscle loss in microgravity](https://www.nasa.gov/missions/station/iss-research/counteracting-bone-and-muscle-loss-in-microgravity/).
- [worldsteel, 2024 crude steel](https://worldsteel.org/media/press-releases/2025/december-2024-crude-steel-production-and-2024-global-totals/):
  1,882.6 Mt.
- [UNEP Global Resource Outlook 2024](https://www.unep.org/resources/global-resource-outlook-2024):
  about 100 Gt extracted a year.
- [Ember, Global Electricity Review 2025](https://ember-energy.org/latest-insights/global-electricity-review-2025/):
  30,856 TWh of demand in 2024.
- [SIPRI, trends in world military expenditure 2024](https://www.sipri.org/publications/2025/sipri-fact-sheets/trends-world-military-expenditure-2024):
  $2,718 billion, 2.5% of world GDP.
- [CRS RS22926, Costs of Major U.S. Wars](https://www.everycrsreport.com/reports/RS22926.html):
  World War II at 35.8% of GDP in 1945.
- [Toray T1100G data sheet](https://www.toraycma.com/wp-content/uploads/T1100G-Data-Sheet.pdf): fibre
  7,000 MPa at 1.79 g/cm3; composite 3,460 MPa at 60% fibre.
- [Toray, T1200 (2023)](https://www.toraycma.com/?p=3524):
  fibre 8.0 GPa.
- Zhang and others 2024, Science 384, 1318 to 1323, doi 10.1126/science.adj1082: nanotube fibre at
  8.2 GPa quasi-static (14 GPa dynamic), against more than 100 GPa for single nanotubes.
- [Bishop Ring (habitat), Wikipedia](https://en.wikipedia.org/wiki/Bishop_Ring_(habitat)), citing
  Bishop's 1997 "Open Air Space Habitats" (not opened).
- The ship-sizing research, [B, industry](../2026-12-15-ship-sizing/B-industry.md) (F6 the water
  release, F24 and F25 plastics from CO2, F28 material use, the derived water-from-rock table) and
  [E, hull materials](../2026-12-15-ship-sizing/E-hull-materials.md) (F29 carbon fibre at
  148 kWh/kg).
- The band-roof research, [2026-12-18-band-roof-forms](../2026-12-18-band-roof-forms/README.md):
  the view, the disc leaks, the glass and water transmission, the observation-deck dose.
