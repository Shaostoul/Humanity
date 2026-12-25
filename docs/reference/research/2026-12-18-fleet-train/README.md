# The fleet as a train: the standard ring, the disc locomotive, still homes, the jump, build pace and food by sunlight (2026-12-18)

Why this exists: the operator's six messages of 2026-12-18. He starts from the band roof's research
([2026-12-18-band-roof-forms](../2026-12-18-band-roof-forms/README.md)) and moves on to discs that
are spaceships, build the rings and pull them like a train. Their ends are still homes, a hub and
the jump module, and the fleet builds one ring a leg and grows food by sunlight. His words are
quoted in full in
[the master plan, section 3.22](../../../design/mothership-master-plan.md#322-the-fleet-as-a-train-standard-rings-disc-locomotives-still-homes-and-the-jump-2026-12-18),
which is the design. This note is its arithmetic.

**Decided 2026-12-19: bare rings** (section 12; master plan question 31). The operator, asked whether
to drop the shield from the rings and keep it in the discs: "Yes, bare rings". A ring carries no
water shield on its hull; the discs, skirts and collars keep their 10 t/m2, the closures stay, and
the collars go back to 120 m (section 2). **Every figure below is for the bare ring** unless it says
"the first version". A ring D is 442 Mt and 6,960 TWh (the first version 1,456 Mt and 22,600), a
10-ring train 9.5 Gt (20.0), and a home near a star takes about 35 to 125 mSv a year from cosmic
rays (1 to 2; first written 30 to 110, section 12), which the realistic mode counts and a new body
clears.

**And since 2026-12-19, no shield water anywhere** (master plan 1.16): "Let's go ahead and get rid of
it. Since we got rid of the main shields." The discs, skirts and collars hold none either; the
skirts, collars and closures go, and each home sits out solar storms in a refuge on the deck below
its floor. A 10-ring train is then 5.0 Gt and the steel ship 0.75 Gt, and a floor near a star takes
about 115 to 240 mSv a year in the train and 85 to 150 on the steel ship (section 12, where the dose
model was corrected the same day). Where sections 2 to 11 count the discs' water, they are the
record of design B. The discs stay, as dry structures for the locomotive, the still homes and the
docks. They never held a ring's air (each ring's own edge walls do), so a disc can undock and fly
off while its rings keep their air and their people.

**Since 2026-12-19 a home is 34 x 55 m** (master plan 1.12), with a 55 x 55 m hangar on the deck
below. A ring D then holds 40,420 homes instead of the 100,595 used below, on 2,267 m2 of floor a
home. **The figures in sections 1 to 12 and 14 were worked for the 21 x 34 m cell:** per home,
multiply them by 2.49; per ring and per train they stand. **And there is no homes target** (master
plan question 34): a ship is measured by its material's widest ring and what it holds (section 13,
on the new plot). The ten-ring train below stays as a worked example.

**Since 2026-12-19 ring D is removed** (master plan 1.14): "Let's just remove the odd one. We want to
stick with the latest calculations/designs for max size. Let's start with just the steel ship, to
save us time getting the other bits to work." The standard ring is the widest steel ring of section
13: 2,286 m in radius, 2,670 m long, 17,055 homes, a turn every 96 s. The steel ship (two of them
between two discs 4.7 km across) holds 34,110 homes, weighs 0.75 Gt and takes 1,103 TWh, 32 GWh a
home, since its discs hold no water (1.14 Gt, 1,182 TWh and 35 GWh with it); one more steel ring is 348 Mt and 500 TWh, so the yard builds one in a 365-day leg on 57 GW.
(Corrected the same day: section 13 first left the air off the hull, below.)
The ring D figures in sections 1 to 12 and 14 stay as the record and as worked examples.

**Corrected the same day** after an independent check re-derived every figure. Most held: the homes,
spin, hull thicknesses, self-supporting limits, masses, spin-up, the thrust table, the light figures,
the doses and the jump. The ones that did not, and what changed:
- **A radiation gap at the train's ends.** The disc's rim stands inside the roof's crown so the yard
  can build round it, which left an open annulus at each end: about 81 mSv a year on the first row
  of homes in an end ring. Each disc's face now reaches past its rim to its skirt (section 2,
  `ends.js`), and the check found a second, smaller leak past the collars, closed by widening them.
- **The hull materials.** "Only carbon composite holds a hull that size" (master plan 3.22.3) was wrong: aramid, basalt,
  maraging steel and titanium can hold a hull that size. Section 11 now compares them honestly,
  including how far below their strength fibres must work under a load that never lets up.
- **The energy of a ring** was low. The fibre is 60% of the composite by volume, 69% by mass, and the
  fibre's own precursor was not costed while the resin was. Ring D, still shielded, was 22,600 TWh,
  not 14,700 (bare since 2026-12-19: 6,960).
- **The radius argument** was circular (the yard was sized to build ring D in a leg). Withdrawn;
  home counts are now on the grid, not scaled.
- **The sunline** is now aimed at its own ring's floor; the first version's model sent most of a
  ring's light to other rings. **Lamps past 2.5 AU** is replaced by a computed comparison.
- **The drive** is sized by the power the fleet has, not by an acceleration.
- Smaller items: the heat counts the light lost inside the ring, the disc's frame energy, the
  train's turning inertia, the windows' exact solid angle, the beam's width against the labyrinth,
  and four sources.

The scripts sit beside this note; each runs with `node <file>.js` and prints every figure below:

| Script | What it works out |
|---|---|
| `standard-ring.js` | candidate standard rings: spin, walking, hull, masses, homes, rings per million |
| `train.js` | a train of rings between two still discs: shield, mass, thrust and the drive's power, turning, the view from each ring |
| `ends.js` | how much shield every line out of a floor crosses, with and without the closures at the ends, for shielded and bare rings |
| `sunlight.js` | the star's light for crops, the collector, the beam down the axis, heat, the sunline, collector or lamps |
| `build-pace.js` | materials and energy per ring, the fibre's precursor, the throughput one ring a leg needs, the leg, the jump's charge, combat's share |
| `still-homes.js` | the dose behind still homes' windows, the window kinds, the trip from a ring, weightlessness |
| `max-radius.js` | the largest ring each material allows, the hull materials under a permanent load, stronger fibres, and what a bigger ring costs |
| `material-rings.js` | one mothership per material: how big each can reasonably make a ring, the rings and caps for a set number of homes, the largest pair of each |
| `mass-per-home.js` | what a home's share of the train weighs, part by part; a rule of thirds by mass and by output; an allotment by where a thing sits (section 14) |
| `shield-depth.js` | how strong space radiation is near a star and between stars, what each depth of shield costs a ring, and the dose on a floor for three designs (section 12) |
| `open-end.js` | one disc a train: what the open end shows from a floor, the collector beside the bow and its beam, how close a ship can watch a planet (section 16) |
| `stops.js` | the stops between two stars: how many, how long a recharge takes, what drifts within reach (section 17) |
| `power.js` | the steel ship's reactors: how many, whether they fit, lamps instead of a star, the jump's recharge, the yard (section 18) |
| `ship-data.js` | what `power.js`, `cooling.js` and `lamps.js` read from the game's own files: houses, garden plans, areas (section 20.2) |

Marks: **(S)** a source, listed at the end; **(D)** derived by these scripts or the scripts they
reuse; **(J)** a judgement, to be replaced by a source when one is found. Everything not marked
comes from the master plan or the generator's data (`data/ship/gen_rules.ron`).

Shared assumptions: the 1,000,000-home band's cross-section, unchanged from 3.20 and 3.21. That is
a 5 m deck, 13 m underside, a 2 m floor zone and the hull, bare since 2026-12-19 (the first version
had 10 t/m2 of water outside it), under a clear roof holding only air. Gravity is 1 g. Homes sit on the grid of
`colony-any-size.js`: `floor(floor(2 pi R / 142) * 4 * floor((L - 6) / 48) * 2 * 0.94)`.

## 1. The standard ring

Walls are pressure walls only (0.3 t/m2): in a train, the collars and the end discs' faces shield
them (section 2). The hull is sized by t = qR / (sigma - rho g R) at the bare ring's hull load of
41.9 kPa (the floor and the roof, the roof's ties holding the air; the first version's shield made
it 140), at the working stresses in `gen_rules.ron`. (D)

| Ring | Radius x width | Homes | Spin | Walking Coriolis | Hull | Total | A home | Rings per million homes |
|---|---|---|---|---|---|---|---|---|
| A, the 10,000 module's | 1,000 x 1,200 m | 7,941 | 0.95 rpm | 2.8% of g | S690QL steel, 1.21 t/m2 | 0.04 Gt | 5,355 t | 126 |
| B, the 100,000 module's | 2,465 x 2,958 m | 50,000 | 0.60 rpm | 1.8% | carbon, 0.13 t/m2 | 0.21 Gt | 4,130 t | 20 |
| B', the same in maraging steel | 2,465 x 2,958 m | 50,000 | 0.60 rpm | 1.8% | 1.11 t/m2 | 0.25 Gt | 5,030 t | 20 |
| C, the 1,000,000 module's (built) | 7,765 x 9,318 m | 500,395 | 0.34 rpm | 1.0% | carbon, 0.44 t/m2 | 2.18 Gt | 4,365 t | 2 |
| **D, recommended** | **7,765 x 1,878 m (39 row pairs)** | **100,595** | **0.34 rpm** | **1.0%** | **carbon, 0.44 t/m2** | **0.44 Gt** | **4,396 t** | **10** |
| E | 7,765 x 4,662 m (97 row pairs) | 250,197 | 0.34 rpm | 1.0% | carbon, 0.44 t/m2 | 1.09 Gt | 4,373 t | 4 |

Ring D's masses: floor 364 Mt, hull 40, roof 30, air 8 (the first version added 919 Mt of shield,
and its hull was 135). Floor 91.6 km2 (911 m2 a home). Spinning it up takes 4.7 TWh. A 10 m/s spoke lift takes 13 minutes, at 7.2% of g
sideways. Gravity at head height is 0.023% less than at the feet. (D)

**What changes with the radius** (D):
- **Spin and comfort** improve with size: 0.95 rpm at 1 km, 0.34 at 7.765 km. Walking Coriolis
  falls from 2.8% of g to 1.0%.
- **The hull costs more per home** as the radius grows, since its wall thickens with R. The carbon
  hull a home: 49 t at 1 km, 120 at 2.465, 199 at 4, 250 at 5, 401 at 7.765.
- **Steel stops working** past about 2.5 km: S690QL needs 4.99 t/m2 at 2,465 m and cannot hold
  itself at 7,765 m. Other materials can, at a price (section 11): maraging T-250 needs 7.72 t/m2
  there, aramid 1.11 and basalt 8.6 to 52 at the stresses they may carry for life. Carbon composite
  needs 0.44.
- **Total mass a home** is nearly flat (4,100 to 5,400 t), because the floor dominates and scales
  with the floor.

**What changes with the width** (D): almost nothing per home, once the ends are shielded by discs
and collars. 3.20.4's argument for rings 1.2 radii long was the cost of end caps; in a train the
caps are shared discs, so the width becomes a free choice, the build-pace knob. A ring D a fifth
the width of C costs 4,396 t a home against C's 4,365.

**Verdict.** Fix the radius at 7,765 m: it is the ring the player's home already stands on (1.10,
"so it looks as grand as possible"), the generator's ring, the gentlest spin, and one disc size for
the whole fleet. Fix the width at 39 row pairs (1,878 m, about 100,000 homes, "a city a ring") so
one ring is one leg's work (section 8). The fixed thickness is the cross-section above. The cost
of the big radius: the carbon hull is 9% of the ring's mass but about 95% of its energy
(section 8), and per home it is 3.3 times B's. The cheaper alternative is B (2,465 m), at about a
third of the energy a home (23 GWh against 69), with a faster spin and a disc a third the size.

## 2. The train and its discs

Rings sit on a still spine through hub stations: an 80 m gap between rings (a 60 m hub and two 10 m
bearing gaps, as `colony-module.js`). A still collar of 10 t/m2 water, 120 m wide, covers each gap
25 m outside the bare hull (where the first version's shield stood), reaching 20 m over each ring.
At each end a still disc of clear water
stands 30 m off the end ring; its face reaches past its rim to a skirt over the end ring. (D,
`train.js`)

*Since 2026-12-19* (master plan 1.16) there are no collars or skirts and the discs hold no water, so
this section is the record of design B. With no water the trains are 1.46, 5.0 and 9.4 Gt for 2, 10
and 20 rings (`shield-depth.js`), the discs' frames kept at the size they had for their water.

**The disc** (D): its own rim is 7,650 m in radius, 49 m inside the roof's crown, so the yard can
build a ring round it (below). Its face reaches on to 7,820 m: a still annulus of clear water from
the rim to the skirt, 82.6 Mt (the closure, below). A solid centre 1,500 m in radius (J) holds
machinery; the other 96% of its face is clear water. The disc weighs 2.21 Gt: 1.92 Gt of water plus
a 15% frame (J). A collar weighs 58.9 Mt, and so does a skirt (120 m along the axis).

**The ends, closed** (D, `ends.js`). This part was worked for the first version's shielded
rings; the bare rings' results follow it. As first written, the disc's rim (7,650 m) and its skirt
(from 7,810 m, outside the shield) left an annulus open at each end, and the end ring's edge walls
are pressure walls only. The band-roof research's leak of 0.01 to 0.3% had assumed a disc wider
than the floor; the yard's smaller disc opened the slot. `ends.js` traces lines from a person's
chest, 1.5 m above the floor, over the whole sphere, summing the water each crosses (the floor as
3.974 t/m2, the shields, collars, skirts and discs as 10 t/m2 each; open sky 0.672 Sv a year,
16 hours a day at home):

| Where | As written: open sky, dose | With the closure only | With the closure and 200 m collars |
|---|---|---|---|
| ring 1, first row pair, 24 m from the bow edge | 18.1% of the sphere, 81 mSv a year | 0.010%, under 0.1 mSv | every line at least 10 t/m2 |
| ring 1, 100 m in | 11.2%, 50 mSv | 0.011% | the same |
| ring 1, 300 m in | 5.4%, 24 mSv | 0.011% | the same |
| ring 1, mid-floor | 2.1%, 9.2 mSv | 0.009% | the same |
| ring 1, 24 m from its gap to ring 2 | 1.2%, 5.2 mSv | 0.008% | the same |
| ring 5, mid-floor | 0.44%, 2.0 mSv | 0.013% | the same |

The public limit is 1 mSv a year (S, ICRP 103), and solar storms would come through the same slot.
(An independent Monte Carlo found 85, 24 and 9 mSv on ring 1's floor; these agree.)
- **The closure:** the still annulus on the disc's own plane, from its rim to the skirt. Disc,
  annulus and skirt are one still cup, like a tunnel-boring machine's shield: the face and the tail
  skin the lining is built inside. The yard builds each slice behind the face, inside the skirt, so
  the annulus is never in its way, and it is clear water, so the view through the disc reaches to
  its edge.
- **The second leak:** a line that crosses the far side's floor radius in a gap at a slant can rise
  through the gap, run along the 15 m standoff over the next ring's shield and pass a collar that
  overlaps each ring by only 20 m: about 0.01% of the sky open and 0.03% under 10 t/m2, everywhere
  along the train, under 0.1 mSv a year but still a gap in the shield. Overlaps of 60 m leave no line
  under 10 t/m2. So the first version's collars were 200 m wide, 39 Mt more each.

**With bare rings** (D, `ends.js`, 2026-12-19) a line through a floor crosses its 3.974 t/m2 and the
hull's 0.44, and lines through floors give most of a home's dose (section 12). What is still open:

| Where | Bare, closures, 120 m collars (the design) | With 200 m collars | Without the closures |
|---|---|---|---|
| ring 1, first row pair, 24 m from the bow edge | 0.095% of the sphere open, 0.4 mSv a year | 0.007%, under 0.1 mSv | 18.2%, 82 mSv |
| ring 1, mid-floor | 0.106%, 0.5 mSv | 0.012%, 0.1 mSv | 2.1%, 9.6 mSv |
| ring 5, mid-floor | 0.109%, 0.5 mSv | 0.011%, 0.1 mSv | 0.55%, 2.5 mSv |

- **The second leak returns** by a new path: a slanting line slips through a gap, under the
  collar, along a ring's underside and out through its bare hull. With 120 m collars that is about
  0.1% of the sky, 0.5 mSv a year. 200 m collars cut it to 0.01%, but for 39 Mt more water each,
  against the floors' 30 to 110 mSv. So the collars go back to 120 m.
- **The closures still earn their 82.6 Mt an end:** without them the end ring's first homes take
  82 mSv a year more, and every ring a few.
- About 0.1% of lines cross 1 to 4 t/m2, less than a whole floor, by grazing a floor's edge.

| Train | Homes | Length | Mass | Shield, m2 a m2 of floor | Discs' share of the mass |
|---|---|---|---|---|---|
| 2 rings | 201,190 | 4.0 km | 5.5 Gt | 2.19 | 80.6% |
| 10 rings | 1,005,950 | 19.7 km | 9.5 Gt | 0.49 | 46.6% |
| 20 rings | 2,011,900 | 39.3 km | 14.5 Gt | 0.28 | 30.5% |
| For comparison: today's two 9,318 m rings with the same discs | 1,000,790 | | 9.0 Gt | 0.44 | |

With bare rings the shield is only the discs, collars and skirts, so its share falls as the train
grows, and the discs are much of the mass: 47% of a 10-ring train, 81% of a colony module of two.
(The first version: 7.5, 20.0 and 35.5 Gt, its shield 3.22, 1.53 and 1.32 m2 a m2 of floor against
a lone drum's 1.84 and a lone band's 2.18.)

**Spin balance** (D): a ring's angular momentum is 9.33e17 kg m2/s. Rings spin in counter-turning
pairs, and the spine carries the torque between them, so the two of a pair need not be neighbours.
Spinning a ring up in 30 days puts 3.60e11 N m through the spine. A spine tube 150 m in radius
needs a 25 mm carbon wall for that (37 t a metre), 8 mm if the spin-up takes 90 days. **A new
ring must spin up against a partner that is also new**, or it would brake a spinning ring. So the
yard's unit is a pair: the first ring of a pair is fitted out still and weightless, and the two spin
up together.

**The yard, like a tunnel-boring machine** (D): a tunnel-boring machine builds the tunnel's lining
ring by ring inside its tail skin and pushes off it. The disc builds its ring the same way, slice
by slice round its own rim, behind its face and inside its skirt, each slice a 48 m bay matching the
hull's hoop ribs (39 slices a ring). Then it jacks itself forward along the spine. It moves 1,958 m
a ring; jacked at 1e-5 g that takes 2.5 hours, the jacks peaking near 95 MW, and the train recoils
456 m (the disc is now nearly half the train). No propellant is spent: the push is against the train.

## 3. Thrust: a finding about 3.14

*Since 2026-12-19* (master plan 1.16) the 10-ring train is 5.0 Gt: every push below needs about half
the power, and on the same power every push nearly doubles.

Master plan 3.14 allows a routine push of 0.02 g and a cap of 0.05 g. At these masses no drive can
give that (D; jet power, before the drive's losses):

| Push | 10-ring train, 9.5 Gt: electric drive at 30 km/s | Chemical, 4.4 km/s | Each ring's bearing carries |
|---|---|---|---|
| 0.02 g (3.14's routine) | 27,900 TW, 62,000 t/s of propellant | 4,090 TW, 423,000 t/s | 8.8 million t-force |
| 0.001 g | 1,400 TW | 205 TW | 442,000 t-force |
| 1e-5 g | 14.0 TW, 31.0 t/s | 2.05 TW, 211 t/s | 4,420 t-force |
| 1e-6 g | 1.40 TW, 3.10 t/s | 0.21 TW, 21.1 t/s | 442 t-force |

Even Drum 1 alone (about 109 Mt) at 0.02 g needs 321 TW of electric drive (714 t/s) or 47.1 TW
chemical (4,870 t/s). For scale, the world used 30,856 TWh of electricity in 2024, 3.5 TW on
average (S). A 10 m/s change of the 10-ring train costs 3.16 Mt of propellant and 395 TWh of jet
energy at 30 km/s, or 21.5 Mt and 58 TWh at 4.4 km/s.

**What the fleet can power** (D). The fleet's largest plant is the yard: 0.79 TW on average to
build a bare ring D in a one-year leg (section 8; the first version's shielded ring asked 2.58).
Borrowed while the yard idles, at 30 km/s with 60% of the power reaching the jet (J):
- **the 10-ring train:** 3.4e-7 g, 1.05 t/s of propellant (about 91,000 t a day); each ring's
  bearing carries 150 t-force; a 10 m/s change takes 35 days;
- **a colony module of two rings:** 5.9e-7 g; a 10 m/s change takes 20 days;
- **1e-5 g** would need 14.0 TW of jet power, 23 TW from the bus: 30 times the yard;
- **chemical at 1e-6 g** burns 21.1 t/s, 1.8 Mt of water a day, and splitting it takes 0.47 TW.

The bare train is half the first version's mass, but the yard a year's leg needs is under a third
as big, so on the yard's own power it pushes a little less (3.4e-7 g against 5.3e-7). On the old
2.58 TW it would push 1.1e-6 g (`shield-depth.js`).

**So:** the drive's data row is its power (at most the yard's) and its exhaust speed, and the push
follows from the train's mass. The train travels by jumping and otherwise sits in natural orbits.
The lean at 3.4e-7 g is 0.00002 degrees, nothing anyone could notice. 3.14's 0.02 g and 0.05 g stay
as the caps the floors are built to, never as pushes. Turning the whole train once a year as a body
(to keep its axis on the star) needs 1.60e14 N m s, 683 t of propellant at the disc rims (the rings
as a shell with their radius counted, the discs at the ends; a thin rod would give 37% of that).
Each ring's 1.86e11 N m of gyroscopic torque while tracking goes through the spine to its
counter-turning partner. (D)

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
  mirrors that "rotate with the cylinders", "cylinder axes always point toward the Sun" (Figure 3's
  caption), and "agriculture is carried on elsewhere". On ring D, window strips of half the floor
  lose 50,298 homes, and each window needs its own shield. (D)
- **Bernal sphere and Island One** (S, SP-413 chapter 4): agriculture "placed in thin toruses
  outside the shielded sphere". In a train that is farm rings beside home rings, each ring's light
  set apart.
- **Lamps only:** crop light (28 mol a day) on the whole floor takes 10.60 GW of electricity a
  ring, 93 TWh a year, about 31.8 GW at the reactors (D). Between the stars, the only choice.

**The recommendation, O'Neill's axis with SP-413's mirror and a light pipe.** Point the train's
axis at the star. A still thin-film collector stands ahead of the bow and shades it. It sends the
light through a cold mirror: 400 to 700 nm goes on, the infrared goes to space or to cells, as
Nakamura's splitter did (S). The light passes a mirror labyrinth in the bow disc's solid centre,
which turns light but not cosmic rays. It then runs down the axis as an annular beam. Each ring's
extractors turn their share out of the beam, and diffusers aim it at that ring's own floor: the
**sunline**. At night a ring's extractors turn out of the beam and the light passes on. The chain
(J for each step, S for the total's check):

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

Rings that stagger their days need two thirds of that (26.2 km2 at 1 AU), since each ring's
extractors pass the light on in its night. A 16 h day at 28 mol is 486 umol/m2/s; at 15 mol, 260;
full summer sun on Earth is about 2,000 (D). Ten rings at 1 AU need a collector 11.2 km in radius,
393 km2, which shades the whole train.

**The beam** (D) carries 153 GW of light. It enters through the labyrinth in the bow disc's solid
centre, 1,500 m in radius, so it must start narrower than that. Etendue sets the trade between its
width and its spread: starting 1,442 m in radius, it grows by half to 2,164 m over the train's
20 km, at 17.4 suns where it starts. (The first version also gave a 2,040 m beam at 8.6 suns, which
would not pass the labyrinth.)

**The rings' spokes and lifts cross the beam** (D), since they stand in each ring's edge planes
from the floor to the spine. The spokes only centre the ring and pass torques (it holds itself in
hoop tension): a 30-day spin-up needs 0.12 m2 of carbon cable a ring, whose shadow is negligible.
The lift shafts are the problem: 16 a ring, 6 m wide (J), shade 1.9% of the beam a ring, so the
light for ring 10 would lose 16% to nine rings' lifts. Each lift wears a mirror knife-edge cover
facing the bow, its faces 2 degrees off the beam (J): the light glances off, turned 4 degrees, and
only 0.06% of the beam a ring is absorbed, 25 W/m2 on a cover's face.

**The sunline: aimed, not spread every way** (D). Two models of the diffusers:
- **Every way (Lambertian), the first version's model.** A line that shines equally every way puts
  its light along the train as cos^2 of the angle off square. In a train of 10, 24.2% leaves through
  the ends and 2.9% falls into the gaps; the end rings get 54% of a ring's share and the middle rings
  84%; and only 15% of a ring's own light lands on its own floor. No ring could have its own day,
  and staggered days would not work.
- **Aimed at its own floor, recommended.** Each point's diffuser spreads light all round the axis
  but only over its own ring's 13.8 degrees along it. No light leaves the ends or falls in the gaps,
  and each ring's day is its own. The same light from a smaller fan makes a brighter line: 6.56
  times the Lambertian line's luminance.

| Sunline width | Seen across from the floor | Aimed | The Sun's disc is brighter by | (Every way) |
|---|---|---|---|---|
| 300 m | 2.2 degrees | about 2.8 million cd/m2 | 638 times | 433,000 cd/m2, 4,185 times |
| 600 m | 4.4 degrees | about 1.4 million | 1,276 times | 217,000, 8,370 times |
| 1,200 m | 8.9 degrees | about 710,000 | 2,553 times | 108,000, 16,740 times |

From a ring's floor, its own sunline glows along the ring, and the neighbours' sunlines are dark,
since their light is aimed elsewhere. It is far too bright to stare at, but it is no sun.

**Collector or lamps** (D). The collector is film, built once and furled for each jump; lamps cost
their electricity every day. With film at 10 to 100 g/m2 and 40 kWh/kg (J, a polymer made from CO2
like the resin), the collector grows as the square of the distance but the beam does not (the
star's disc shrinks as fast, so etendue stays the same):

| Distance | Collector a ring (radius for 10 rings) | Film's energy, once | Pays back against the lamps' 93 TWh a year in |
|---|---|---|---|
| 1 AU | 39 km2 (11 km) | 0.016 to 0.16 TWh | under a day |
| 5.2 AU | 1,063 km2 (58 km) | 0.43 to 4.3 TWh | 2 to 17 days |
| 10 AU | 3,931 km2 (112 km) | 1.6 to 16 TWh | 6 to 62 days |
| 30 AU | 35,376 km2 (336 km) | 14 to 142 TWh | 56 to 556 days |

For a 90-day stay the film costs as much as the lamps at 12 to 38 AU; for a year's stay, at 24 to
77 AU. So on energy sunlight wins across a star's planets; lamps are for the jumps between stars.
The collector's size, which grows to hundreds of kilometres past the gas giants, is the practical
limit, a data row. (The first version's "lamps take over past about 2.5 AU" was a judgement no
script computed, and the figures do not support it.)

## 5. Heat

Edge-on to the star and shaded by the collector, the rings see cold space all round. **The hull's
outer skin is each ring's radiator**, and its emissivity (louvres or a variable coating) is the
thermostat. All the light that enters a ring ends as heat in it, including what the roof turns back
and the extractors lose: the bore is closed by water, which is opaque to heat, so it stays in the
rings. Per ring, holding the skin at 280 K (D):

| Case | Heat | Emissivity needed |
|---|---|---|
| sunlit 28 mol, homes at 1.0 kW average, the roof's loss counted | 8.77 GW (96 W/m2 of floor) | 0.27 |
| the same, the extractors' loss counted too | 10.30 GW (112 W/m2) | 0.32 |
| sunlit 15 mol, both losses | 5.56 GW | 0.17 |
| lamps on the whole floor, 28 mol at 2.8 umol/J | 10.71 GW | 0.33 |
| lamps on the gardens only (19% of the floor), daylight LEDs elsewhere (3.18.1) | 2.30 GW | 0.07 |
| every home all-on at 21.9 kW, sunlit 28 mol, both losses | 12.40 GW | 0.39 |

At emissivity 0.85 the skin would freeze (151 to 230 K). The old rule of 6.2 m2 of fin a kW
(3.18.4) asks for 63 km2 of fins; the hull's own skin is 91.9 km2. (The first version counted only
the light reaching the floor, 6.6 GW.)

**The heat goes straight to the skin.** With bare rings no water shield stands outside the hull, so
a coolant loop under the floor carries the heat to the hull's skin and its fins: with a 10 K rise,
about 246 t of water a second a ring. (D) (The first version had to pump its shield: still water
heated from the side that is "up" in the spin's gravity layers stably, and 111 W/m2 across 10 m of
it would need 1,855 K of difference.) The reactors keep their own hot radiators on the discs and
hubs.

## 6. Still homes and the hub

The open sky gives 77 uSv an hour from the whole sky, 38 from half: 0.67 Sv a year (S, MSL's RAD,
1.84 mSv a day). A home may add 1 mSv a year, the public limit (S, ICRP 103), on top of its walls'.
(D below; a window's solid angle exact, from its centre's normal)

*Since 2026-12-19* (master plan 1.16) the discs hold no water, so a still home's walls are its whole
shield: about 200 mSv a year near a star behind 1 t/m2 and 147 behind 2 (Globus and Strout's column
in `shield-depth.js`), and it needs a storm refuge of its own.

| Window | Dose |
|---|---|
| bare, seen from 3 m, 16 h a day | at most 0.25 m2 for 1 mSv a year |
| bare, seen from 5 m, 16 h a day | at most 0.71 m2 |
| a 3 x 2 m picture window seen from 3 m | 20.2 mSv a year |
| a 1 x 1 m window seen from 3 m | 3.9 mSv a year |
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
| 1 ly for the 10-ring train (9.5 Gt) in 7 days at 20 GW | 0.354 | 0.17 Wh |
| in 3 days at 50 GW | 0.379 | 0.18 Wh |
| in 1 day at 100 GW | 0.253 | 0.12 Wh |

With c alone, short drone jumps are nearly free; the opening term is the drone lane's lever. An
aborted 3.4 TWh charge dumped into both discs' water warms it 0.8 K; since master plan 1.16 the discs
hold no shield water, so a tank takes it, about 97 Mt warmed by 30 K. At c = 0.354 the 5.0 Gt train
charges 1.8 TWh a light-year. (The first version's 20 Gt train
gave c = 0.168, 0.180 and 0.120: the same charge on half the mass.)

**The leg** (D, from S): Reylé and others count 339 star systems within 10 parsecs. Taken as a
random scatter, neighbours are on average about 4.2 light-years apart, so at the starting reach of
1 light-year a leg is about 5 jumps, with 4 stops between them (section 17).

## 8. Build pace

**The fibre and its precursor** (D). The composite is 60% fibre by volume, which is 69.2% by mass
(T700S fibre at 1.80 g/cm3, S; resin at 1.2, J). E F29's 148 kWh/kg (S, DOE) starts at
polymerising acrylonitrile. The resin is costed from CO2 and water, so the acrylonitrile is costed
the same way:
- about 2 kg of acrylonitrile a kg of fibre (J: PAN is 68% carbon and the fibre about 95%, with
  losses on the way);
- acrylonitrile by ammoxidation, propylene plus ammonia and oxygen, at 80% selectivity (J): 0.99 kg
  of propylene and 0.39 kg of ammonia a kg;
- propylene by methanol-to-olefins, 30 to 33 kWh/kg (D, B F25); ammonia from nitrogen and
  electrolytic hydrogen, 10.8 kWh/kg (D from B F25's hydrogen figure, plus 1.0 for the synthesis,
  J);
- so 35.4 kWh a kg of acrylonitrile, 70.7 a kg of fibre: **219 kWh/kg of fibre from scratch**.

The precursor also passes 0.53 kg of nitrogen a kg of fibre: 15 Mt a ring, two and a half times the
nitrogen in the ring's air. Most leaves the furnaces as gases that could be captured and returned
(J, not costed); question 22 asks where the fleet's nitrogen comes from.

**One ring D** (D, energy per kg below):

| Part | Mass | Energy | Share |
|---|---|---|---|
| soil, homes and the rest (0.05, J) | 238 Mt | 12 TWh | 0.2% |
| steel deck plate (2.0, J; the carbonyl reaction's own heat 0.87, S) | 126 Mt | 252 TWh | 3.6% |
| hull fibre, 69.2% of the hull (148 kWh/kg on site, S) | 28 Mt | 4,145 TWh | 59.6% |
| the fibre's precursor (70.7 kWh a kg of fibre, D) | (in the fibre) | 1,981 TWh | 28.5% |
| hull resin, 30.8% (40, J; olefins from CO2 and water 30 to 33, D from S) | 12 Mt | 498 TWh | 7.2% |
| roof and edge walls (2.0, J) | 30 Mt | 60 TWh | 0.9% |
| oxygen for the air (6.0, J) | 2 Mt | 11 TWh | 0.2% |
| **in all** | **436 Mt** | **6,958 TWh, 69 GWh a home** | |

Without the precursor (E F29's figure alone): 4,977 TWh, 49 GWh a home. The first version's
shielded ring was 1,450 Mt and 22,624 TWh (225 GWh a home): its shield's water cost only 184 TWh,
but the hull that carried it was 3.3 times as thick, and the hull is what the energy buys. The same
arithmetic gives ring C 34,503 TWh (the same per home), B 1,166 TWh (23 GWh a home) and A, steel,
48 TWh (6 GWh a home). **The carbon hull is the ring's cost**: a cheaper fibre route or a smaller
radius are the levers. An end disc with its closure is 1.92 Gt of water and a 288 Mt steel frame:
about 961 TWh, a seventh of a bare ring, built once a train (D).

**One ring D a leg, against Earth** (D; the world's steel 1,882.6 Mt in 2024, S; the world's
material use 106 Gt a year, S):

| Leg | Material a day | Against the world | Power on average (without the precursor) | Collector at 1 AU, a quarter of the light turned to work (J) |
|---|---|---|---|---|
| 90 days | 4.8 Mt | 0.9 times its steel; 1.7% of all it uses | 3.22 TW (2.30) | 9,467 km2 (54.9 km radius) |
| 365 days | 1.2 Mt | 0.2 times its steel; 0.4% | 0.79 TW (0.57), about a fifth of the world's electricity | 2,334 km2 (27.3 km) |
| 5 years | 0.24 Mt | 0.05 times; 0.08% | 0.16 TW (0.11) | 467 km2 (12.2 km) |
| 10 years | 0.12 Mt | 0.02 times; 0.04% | 0.08 TW (0.06) | 233 km2 (8.6 km) |

(The first version's shielded ring asked 10.5 TW for a 90-day leg and 2.58 for a year's.) A home of
ring D is 4,336 t of material. The industrial countries keep 335 t of built stock a
person (S, Krausmann and others, B F32), and the world uses 39 kg of materials a person a day
(S, UNEP's resource panel, B F28), 14.2 t a year (D). The yard works during the dwell at each
star, on sunlight. Its collector is the same film as the lights' collector, grown past it, and the
lights' surplus feeds the yard's furnaces while the rings sleep.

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

By mass combat is tiny: a million one-tonne missiles a leg is 0.23% of a bare ring. It competes for the
refined lines, the fibre plant, energy and fabricator hours, not bulk tonnage. So the budget counts
value and fabricator time, not tonnes.

## 10. The view down the train

From the middle of each ring's floor in a train of 10 (share of the sky, D). Every line ends on
something, so each row adds to 100%; the discs' columns count their annulus as clear water and give
their solid centres separately:

| Ring | Own far side | Other rings | Collars and skirts | The bow disc: clear, solid | The stern disc: clear, solid | Bow disc's centre | Stern disc's centre |
|---|---|---|---|---|---|---|---|
| 1 (at the bow) | 11.6% | 38.1% | 2.0% | 43.6%, 0.5% | 4.0%, 0.2% | 83 degrees up | 23 degrees up |
| 3 | 11.6% | 53.4% | 2.7% | 24.5%, 1.2% | 6.4%, 0.3% | 58 | 28 |
| 5 | 11.6% | 59.4% | 2.9% | 14.0%, 0.8% | 10.7%, 0.6% | 41 | 36 |
| 10 (at the stern) | 11.5% | 38.1% | 2.0% | 4.0%, 0.2% | 43.6%, 0.5% | 23 | 83 |

The first version's rows summed to about 98.6%: it left out the solid centres and the open slot at
the rim (0.5 to 1.0% of the sky), which the closure now fills with clear water. Near a star, the bow
disc shows the collector's shaded back. The stern disc shows the night sky, with the planets lit
from behind the viewer, so they are full.

## 11. The largest ring, and which hull

The operator asked, relayed by the orchestrator the same day: "What's the maximum radius ring we
can build?" (`max-radius.js`)

**The theoretical ceiling.** A spinning wall at 1 g pulls on itself with stress rho g R. The widest
ring whose wall can hold only itself, with nothing on it, is R_max = s_w / (rho g). A hull's load
never lets up, so a fibre composite must also stay under its **stress-rupture** limit, the stress it
can carry for the ring's life (D, the limits sourced below):

| Material | Working stress (gen_rules.ron) | Density | Widest ring | Under a permanent load |
|---|---|---|---|---|
| S690QL steel | 355 MPa | 7,850 kg/m3 | 4.6 km | the same |
| aluminium 2219-T87 | 213 | 2,840 | 7.6 km | the same |
| Ti-6Al-4V | 448 | 4,470 | 10.2 km | the same |
| maraging T-250 | 952 | 8,027 | 12.1 km | the same (but it cracks under stress in humid air, E F6) |
| basalt fibre composite | 655 | 2,060 | 32.4 km | 170 to 236 MPa (13 to 18% of its strength, S): 8.4 to 11.7 km |
| aramid fibre composite | 828 | 1,344 | 62.8 km | 497 MPa (30%, J): 37.7 km |
| carbon T700S composite | 1,275 | 1,560 | 83.3 km | the same (55% allowed, S) |
| **carbon T1100G composite**, in production (S: Toray's composite strength, 3,460 MPa at 60% fibre, halved) | 1,730 | 1,554 (J) | 113.5 km | the same |
| carbon T1200 composite, announced 2023 (S: fibre 8.0 GPa; composite D, at T1100G's ratio) | 1,977 | 1,554 (J) | about 130 km | the same |
| nanotube fibre composite, a what-if (S: fibre 8.2 GPa; composite and density J) | 2,027 | 1,300 | about 159 km | not known |

The stress-rupture limits: carbon 55% of its strength (S, ACI 440.1R as Phoeuk and others quote it),
so half its strength, the generator's figure, is safe; glass 20% (S, ACI 440.1R-15, from FDOT's
workshop slides); aramid 30% (ACI 440.1R as a search summary of its 2003 edition gives it; the table
itself was not read, so J); basalt 18% for 50 years and 13% for a million hours (S, Banibayat and
Patnaik, basalt bars made for concrete; a dry hull may do better, but no data were found). The
orchestrator's figures from master plan 3.20.3 (83, 63, 32, about 12, 10 and 7.6 km) agree with the
fourth column.

**The practical ceiling is lower.** Every metre of radius thickens the wall, and past some radius
the hull outweighs everything it carries (the floor and roof, and the first version's shield),
doubling the shell (D, under a permanent load). For the bare band that comes at half the radius a
wall holding only itself could reach:

| Material | Bare band in a train (41.9 kPa) | Drum (140 kPa: its floor and its air) |
|---|---|---|
| basalt | 4.2 to 5.8 km | 1.8 to 2.5 km |
| aramid | 18.8 km | 8.2 km |
| carbon T700S | 41.7 km | 18.1 km |
| carbon T1100G | 56.8 km | 24.7 km |
| carbon T1200, estimate | 64.9 km | 28.2 km |
| nanotube what-if | 79.5 km | 34.6 km |

(The first version measured it against the 10 t/m2 shield: 34.3 km for T700S in a band.)

**Which hull at 7,765 m** (D; the hull 20 m under the floor, 91.9 km2 of it, at the bare band's
41.9 kPa; energy with each fibre's own making):

| Hull | Working stress for life | Hull | Mass a ring | Energy a ring | Nitrogen |
|---|---|---|---|---|---|
| carbon T1100G | 1,730 MPa | 0.31 t/m2 | 29 Mt | 4,730 TWh (J: T700S's energy a kg) | through the precursor |
| carbon T700S | 1,275 | 0.44 | 40 Mt | 6,620 TWh | 15 Mt through the precursor |
| aramid | 497 | 1.11 | 102 Mt | 6,000 to 7,800 TWh (fibre 69 to 97 kWh/kg, J) | 8 Mt locked in the fibre |
| basalt | 170 to 236 | 51.6 to 8.6 | 4.7 to 0.79 Gt | 58,900 to 9,800 TWh (fibre 4 to 5 kWh/kg, J) | none |
| maraging T-250 | 952 | 7.72 | 709 Mt | about 1,400 TWh (J, as steel) | none |
| Ti-6Al-4V | 448 | 13.7 | 1.26 Gt | 21,300 to 41,400 TWh (FFC, S via E F27) | none |

The rest of ring D (floor, roof, air) is 402 Mt. Every hull here is about 30% of what it was with
the shield, so the comparisons below hold as they were.
- **Aramid:** under its 30% limit the hull weighs 2.5 times carbon's, its energy is no lower on
  the evidence found (one database estimate, 250 to 350 MJ/kg, scaled from a maker's carbon figure,
  J), and 12% of the fibre itself is nitrogen. No gain.
- **Basalt:** melted from rock at about 1,500 C (S, Fořt and others) with no nitrogen, which is its
  appeal. But at the only stress-rupture figures found, its hull at this radius weighs 2 to 12 times
  the rest of the ring. Out for a permanent hoop; its energy a kg (4 to 5 kWh, J; one figure seen
  only in search summaries) cannot make up for that mass.
- **Maraging steel:** the cheapest energy here, but its hull would weigh 1.8 times the rest of the
  ring, its molybdenum would need about 3,000 Gt of asteroid metal mined a ring (E F24: about
  4,200 t of metal a tonne of alloy), and every 18Ni grade cracks under stress in humid air (E F6).
- **Recommended: carbon.** T700S today; T1100G as the 2030 hull. Basalt and aramid stay in the
  generator's table for parts that carry no permanent load.

**A note on the loads.** The orchestrator's two carbon curves re-derive to within rounding:
2.5, 5.3, 10.4, 22.5 and 62.6 t/m2 of hull at 7.8, 15, 25, 40 and 60 km for a drum, and 1.5, 3.1,
6.1, 13.2 and 36.9 for the lighter case. Both were curves for a shielded hull. The bare band's hull
carries only the floor and the roof, 41.9 kPa, because its air leaves the hull's hoop through the
roof's ties; a drum's hull carries its floor and its air, 140 kPa.

**What a bigger ring costs.** Bare rings 1,878 m wide with a T700S hull (D):

| Radius | Homes | Hull | Mass | Energy | A home | Ring D's energy times | A turn | A 10 m/s lift to the axis | Each disc's water |
|---|---|---|---|---|---|---|---|---|---|
| 2.5 km | 31,967 | 0.13 t/m2 | 0.13 Gt | 736 TWh | 23 GWh | 0.1 | 1.7 min | 4 min | 0.2 Gt |
| 7.8 km | 100,595 | 0.44 | 0.44 | 6,955 | 69 | 1.0 | 2.9 | 13 | 1.8 |
| 15 km | 194,444 | 0.94 | 0.94 | 27,900 | 143 | 4.0 | 4.1 | 25 | 7.0 |
| 25 km | 324,367 | 1.83 | 1.83 | 89,668 | 276 | 12.9 | 5.3 | 42 | 19.5 |
| 40 km | 518,812 | 3.95 | 3.93 | 306,861 | 591 | 44 | 6.7 | 67 | 50.0 |
| 60 km | 778,365 | 11.00 | 10.9 | 1,277,483 | 1,641 | 184 | 8.2 | 100 | 112.7 |

The 7.8 km row matches section 8's ring D to 0.05%; the difference is the hull's radius, taken
20 m out here. The rim moves at 276 m/s at 7.8 km, 495 m/s at 25 km and 767 m/s at 60 km.

**The radius is a trade.** The energy a home climbs with the radius, because the hull does: 69 GWh
at 7.8 km, 143 at 15, 276 at 25. So whatever size the yard is, a bigger radius gives fewer homes for
the same work. For ring D's energy a 15 km ring could be 468 m wide (9 row pairs, 44,871 homes), and
a 25 km ring 145 m (2 row pairs, 16,634 homes), the same homes as with the shield. A bigger radius
buys a slower spin and a grander sky and costs homes for the work. The reasons for 7,765 m are
1.10's (the ring the player's home stands on, "so it looks as grand as possible") and the gentle
spin, not a limit. (The first version said
7.8 km is the largest radius at which a ring a leg is still a city. That was circular, since the
yard had been sized to build ring D in a leg, and it scaled the homes linearly, about 48,000 and
25,000. Both are withdrawn.)

**The 2030 fibre.** T1100G is a production fibre (S, Toray). At 7.8 km it thins the bare hull from
0.44 to 0.31 t/m2 and cuts ring D's energy about 27%, to 5,065 TWh (50 GWh a home). That assumes a
kilogram of it takes the same energy to make as T700S (J: its energy was not found). Ring D's energy
would then build a ring 2,579 m wide, 53 row pairs, 136,706 homes. It is recommended as a new hull
material row for the generator (working 1,730 MPa, 1,554 kg/m3), the standard ring's 2030 hull.

**A Bishop ring** (S, as Wikipedia describes it; Bishop's 1997 page was not opened): about
1,000 km in radius and 500 km wide, open-topped, its air held in by walls, of nanotube materials.
- **What it needs:** holding only itself at 1 g takes 9.8 MJ/kg of working specific strength, or
  19.6 at failure at the factor of 2 (D).
- **What exists:** T700S composite works at 0.82, 12 times short; T1100G at 1.11, 9 times short.
  The best nanotube fibre found breaks at about 6.3 MJ/kg, at an assumed density (J).
- **The gap:** single nanotubes exceed 100 GPa (S, as Zhang and others put it), so the strength
  exists at the scale of one molecule but no one has made it in bulk. A Bishop ring belongs to a
  far future, not a 2030 fleet.

## 12. How much radiation matters, now that bodies come back (2026-12-19)

The operator, 2026-12-19, after restating that a player who dies wakes in a new body at home: "What
if we stopped caring about the radiation other than like high dose local radiation or is
interstellar radiation insanely strong?" (his whole message: master plan, question 31).

**Decided the same day, in two steps.** First design B, bare rings: asked "Drop the shield from the
rings and keep it in the discs?", he answered "Yes, bare rings", and the collars went back to 120 m
(section 2). Then design D, no shield water anywhere: asked about the discs' and collars' water, he
answered "Let's go ahead and get rid of it. Since we got rid of the main shields." (master plan 1.16).

**Between the stars it is not insanely strong. It is slow.**
- Near the Sun, with no shield at all, galactic cosmic rays give 39 cSv a year at solar maximum and
  88 at solar minimum (S, Mewaldt 2005, Table 1); MSL measured 1.8 mSv a day inside its capsule on
  the way to Mars (S). The Sun's wind holds part of the cosmic rays back, and outside the heliosphere
  nothing does: the dose is above that paper's 147 cSv a year for its weakest-Sun case (modulation
  100 MV), and could be up to about twice that if the interstellar spectrum sits at the high end of
  the models (S, the same paper). Call it 1.5 to 3 Sv a year between stars with no shield, 4 to 8 mSv
  a day (D, `shield-depth.js`).
- **It never makes anyone sick quickly.** Radiation sickness needs more than about 0.7 Gy to the
  whole body in a short time, usually minutes (S, CDC), and half of the people given 2.5 to 5 Gy die
  within 60 days without treatment (S, CDC). Cosmic rays deliver 6 to 30 cGy a year near the Sun
  (absorbed dose, S, Mewaldt 2005), so 0.7 Gy takes years, never minutes.
- **What it does, it does over years:** cancer, about 5.5% more lifetime risk per sievert (S, ICRP
  103); cataracts and possibly heart disease from about 0.5 Gy (S, ICRP's 2011 statement, though
  later studies of long, low exposures find cataracts below it). NASA holds an astronaut's whole
  career to 600 mSv (S), which open space between the stars delivers in 2.5 to 5 months (D).
- **A new body resets it.** The respawner grows the new body from the genes the person was born with
  ([game-setting-and-intro.md](../../../design/game-setting-and-intro.md), section 2.1), so none of a
  dead body's radiation damage carries over. For a player, cosmic rays can only ever be a health
  figure that builds over years of play and clears with a new body.

**What is strong is local, and that is where the play is:**

| Source | How strong | What it does |
|---|---|---|
| A big solar storm near a star (4 August 1972) | to the blood-forming organs in deep space, 1.6 Gy in a space suit, 1.3 Gy in an aluminum pressure vessel, 0.5 Gy in an equipment room (S, Wilson and others 2004) | sickness within hours to days, and death is possible: they compare it "to an X-ray mortality threshold of 1.5 Gy". Hours of warning; a storm shelter needs 10 to 20 cm of water (the sizes research, section 7, F30) |
| A giant planet's radiation belts (Europa's surface) | about 5.4 Sv a day, a figure repeated from a 1999 book that was not read here (J); the dose is highest at Europa's equator (S, JPL 2018) | sickness within hours and death within days, if the figure holds |
| A reactor, the drive's exhaust, a weapon | the master plan's catastrophe case (its section 1.4) | anything up to death in minutes |

**What the shield costs** (D, `shield-depth.js`). The hull carries the shield spinning, so a thinner
shield thins the hull as well: ring D's hull is 1.47 t/m2 with the shield and 0.44 without it. The
dose is on a floor near a star, at the solar minimum, from rays spread evenly over the whole sphere,
since cosmic rays come from every direction alike: the half below a person crosses their own floor,
and each line of the other half crosses another floor or leaves through a gap or the train's ends.
Lines through floors (about 4.7 t/m2 of soil, deck, roof and hull on ring D) are counted first as
water, then at three times, because soil and steel shield less per tonne than water does. The rings'
edge walls are counted as nothing, so a first row's figure is an upper bound.

| Design | Ring D | 10-ring train | Push on the yard's 2.58 TW | A year near a star: ring 1's first row, ring 1's middle, ring 5's middle (mSv) |
|---|---|---|---|---|
| A. the first version: 10 t/m2 of water on rings, discs and collars | 1,456 Mt, 22,600 TWh | 20.0 Gt | 5.3e-7 g | 1 to 2 |
| B. bare rings; discs and collars keep 10 t/m2 (decided first) | 442 Mt, 6,960 TWh | 9.5 Gt | 1.1e-6 g | 36 to 106, 38 to 113, 43 to 126 |
| C. storm-proof only: bare rings; discs and collars with 20 cm of water | 442 Mt, 6,960 TWh | 5.1 Gt | 2.1e-6 g | 156 to 226, 140 to 215, 107 to 191 |
| **D. no shield water anywhere; storms in a refuge under each floor (decided)** | 442 Mt, 6,960 TWh | 5.0 Gt | 2.1e-6 g | 171 to 242, 153 to 228, 115 to 199 |

**The steel ship** (master plan 1.14), whose 4.65 t/m2 steel hull makes a floor about 8.9 t/m2, and
whose rings are long enough for their width that a floor sees less of the open ends:

| | Its first row, by an open end | Mid-floor | Its last row, by the gap |
|---|---|---|---|
| The share of the sphere that meets a floor | 71% | 82% | 83% |
| With 10 t/m2 of water in its caps (before 1.16) | 5 to 14 mSv | 6 to 16 | 6 to 16 |
| **No shield water (decided)** | 138 to 147 | 89 to 100 | 85 to 96 |

**Corrected 2026-12-19:** the dose column first took `train.js`'s view shares, which are a floor's
cosine-weighted sky (the half above it, weighted as light falls on it), as shares of the whole
sphere. That left out the floor under a person and gave the train's ends twice their weight: B was
printed as 27 to 107 mSv a year, C as 154 to 280, and D, when it was put to the operator, as 169
to 307.

- Between the stars every dose rises: by 1.7 times at Mewaldt's weakest-Sun case, and up to about
  twice that (3.3) at the high end of the interstellar models. C and D rise most, because more of
  their dose comes in through the train's ends.
- **A bare ring costs 31% of a shielded one** (6,960 TWh against 22,600), because the fibre for the
  thick hull, not the water, is what the energy buys. A year's leg would ask the yard for 0.79 TW
  instead of 2.58. The discs are built once a train, not once a leg, so keeping their water (B)
  costs the build pace nothing. D saves 4.5 Gt of water a train, worth little energy (about 900 TWh
  at 0.2 kWh a kg), but it halves the mass every jump charges and every push moves. The drive
  borrows the yard, so on the smaller yard's own power the bare train pushes 3.4e-7 g in B and
  6.5e-7 g in D (section 3); the push column above is on the first version's 2.58 TW.
- **The floors stop solar storms in every design.** Every line through a floor crosses about 4.7
  t/m2, against a shelter's 0.1 to 0.2. Only the lines out of the train's ends need the discs, and
  C's 20 cm is enough for a storm. In D those lines are open, so people sit a storm out under their
  floor (master plan 1.16), where the floor overhead (4.27 t/m2) and the hull beneath (4.65 on the
  steel ship, 0.44 on carbon) each stop it. On an open floor of the steel ship 17 to 29% of the
  sphere is open, so a storm like 1972's would give about 0.3 to 0.5 Gy there (a rough scaling of
  the 1.6 Gy in a space suit).
- **The shield water has other jobs.** It is the heat buffer (master plan 3.18.4), the water reserve
  and the fire mains (3.18), and where an aborted jump's charge is dumped (section 7). In B the
  discs still hold 3.8 Gt of it; in C and D tanks take those jobs, sized in their own pass (an
  aborted 3.4 TWh charge warms about 97 Mt of water by 30 K).
- **Crops do not care:** a grape vine's lethal dose for half the plants is 30 Gy (S, Scientific
  Reports 2023) and durum wheat seed's about 290 Gy (S, Open Agriculture 2020), hundreds of years of
  even the worst case. Livestock do not respawn, and that is a question for the operator.

## 13. One mothership per material (2026-12-19)

The operator: "What if we design a mothership cap and ring our of the different materials. Like this
one is steel. This one is titanium. This one is carbon fiber. Etc. Just aim for the reasonably
largest they should be in diameter. Maybe the thickness could be variable to fit capacity numbers.
That way everyone gets to learn the science behind it all." (`material-rings.js`)

Later the same day he set the measure: "I'm not concerned about hitting a specific number of homes
per ring any more. I think the better way to measure it is, a max steel ring and the amount it can
hold. A max carbon fiber. Etc. The various materials." (master plan question 34). So each ship below
is its material's widest ring at its reasonably largest radius, and the homes are what it holds.

**The science, in four steps** (D):
1. **The rope rule.** A ring spinning at 1 g pulls on its own wall with a stress of density x
   gravity x radius. So a wall holding only itself reaches its working stress at R = s / (rho g),
   which is also how long a rope of the same material could hang in Earth's gravity before reaching
   that stress. A ring's radius and a hanging rope's length are the same number. Strength over
   density (specific strength) is all that matters.
2. **The load does not move the limit.** A wall carrying a load needs t = qR / (s - rho g R). Its
   weight over the weight it carries is rho g R / (s - rho g R), whatever the load, so more storeys
   thicken the hull without changing these radii. That is the second reading of "the thickness":
   storeys stacked deeper, or rings made wider, both fit more homes.
3. **The reasonably largest** is half the rope, where the wall spends half its strength holding
   itself and half holding its load, so the hull weighs as much as everything it carries (the air's
   push counted as a weight, below). Past it the hull grows fast: twice the load at two thirds of the
   rope, four times at four fifths. So the reasonably largest ring is as wide across as the rope is
   long.
4. **The widest:** each ring 1.2 radii long along its axis, the most that spins steadily (master
   plan 3.17.1), in counter-turning pairs (3.22.4), so every mothership here is two rings between
   two caps. The rings are bare (question 31). The homes are the 34 x 55 m plots of master plan
   1.12: four to a block round the ring with a 6 m lane, row pairs of 74 m along the axis, 94% of
   the plots homes.

**The load on the hull** (corrected 2026-12-19, master plan 1.14's Checked line): the floor and the
roof, 4.27 t/m2, and the air, in two ways this section first left out. The generator counted them
(glass-roof.js case 10) and its steel hull came out at 592 mm against the 544 mm here; it was right.
The air's weight: it spins with the ring and presses on the floor like any other mass, 1.225 kg/m3
over the 30 m to the roof's gutters and the vaults' mean height, 0.65 kPa. The air's push: the roof
is tied down to the hull by its columns, so the air pressing the floor out and the roof in does not
cancel. Cut the ring in half along its axis: the air in the cut, 101.3 kPa over the 68 m from the
hull to the roof's ties, pushes the halves apart, and only the hull's hoop holds them, a load of
101.3 x 68 / R on the hull, 3.0 kPa on the steel ring and 0.12 on carbon T1100G's. (standard-ring.js
had the air netting out of the hull's hoop, which holds only for a flat band.) The steel hull's
load is 45.6 kPa, as the generator has it.

**How big each can reasonably be** (D; the materials' sources are section 11's and the script's):

| Material | Working stress for life | Density | A rope of it could hang, and the ring is that wide across | A turn | Rim speed | Hull, thick | Caps across |
|---|---|---|---|---|---|---|---|
| S690QL steel | 355 MPa | 7,850 kg/m3 | 4.6 km | 96 s | 151 m/s | 592 mm | 4.7 km |
| aluminium 2219-T87 | 213 | 2,840 | 7.6 km | 124 s | 194 | 1.59 m | 7.7 km |
| basalt fibre composite | 170 (13% of its strength, S) | 2,060 | 8.4 km | 130 s | 204 | 2.19 m | 8.5 km |
| Ti-6Al-4V titanium | 448 | 4,470 | 10.2 km | 143 s | 224 | 1.00 m | 10.3 km |
| maraging T-250 steel | 952 | 8,027 | 12.1 km | 156 s | 244 | 555 mm | 12.2 km |
| aramid fibre composite | 497 (30%, J) | 1,344 | 37.7 km | 275 s | 430 | 3.26 m | 37.8 km |
| carbon fibre composite, T700S | 1,275 | 1,560 | 83.3 km | 409 s | 639 | 2.79 m | 83.4 km |
| carbon fibre composite, T1100G | 1,730 | 1,554 | 113.5 km | 478 s | 746 | 2.80 m | 113.6 km |
| carbon fibre composite, T1200, announced | 1,977 | 1,554 | 129.7 km | 511 s | 798 | 2.80 m | 129.8 km |
| nanotube fibre composite, a what-if | 2,027 | 1,300 | 159 km | 566 s | 883 | 3.35 m | 159 km |

Every hull at its own ceiling weighs as much as its load, 4.65 t/m2 on the steel ring and 4.35 on
the carbon ones, against 4.27 for the floor and roof alone: the light materials are simply thicker. Walking at 1.4 m/s feels a sideways pull of 1.9% of g on the steel
ring and 0.4% on the T700S one.

**The caps** are the still discs of 3.22.5. Since 2026-12-19 (master plan 1.16) they hold no water:
a cap is its frame, kept at the size it had for the 10 t/m2 of clear water over each ring's whole
end that it held until then, 15% of that water by mass in steel (a judgement, as train.js), an upper
bound until the discs' own pass. A still cap does not spin, so it carries almost no load, and any
material can make it as big as its ring. Built in another material for the same stiffness
it scales by density over the cube root of stiffness (a plate twice as thick is eight times as
stiff, so a light material used thicker wins; Ashby's index for a stiff panel, applied here as a
judgement): 0.51 of steel's mass in aluminium, 0.71 in titanium, 0.32 in carbon. Lighter, but not
cheaper: a T700S cap's carbon frame takes about 430,000 TWh, its steel one 16,000 (and the water it no
longer holds was 11,000).

**The largest of each, and what it holds:** one pair, each ring 1.2 radii wide, on the 34 x 55 m
plot (D; energy with each material's own making, the caps' frames in the same material, no shield
water since master plan 1.16; the non-hull parts as ring D's):

| Material | Each ring | Homes a ring | The pair holds | Length | Mass: rings, caps | Energy | A home |
|---|---|---|---|---|---|---|---|
| S690QL steel | 4.6 km across, 2,670 m wide | 17,055 | 34,110 | 5.5 km | 0.70 Gt, 0.05 | 1,100 TWh | 32 GWh |
| aluminium 2219-T87 | 7.6 km, 4,520 m | 48,166 | 96,331 | 9.2 km | 1.93, 0.07 | 16,700 to 20,200 | 174 to 210 |
| basalt fibre composite | 8.4 km, 4,964 m | 58,445 | 116,890 | 10.1 km | 2.33, 0.09 | 16,800 to 17,800 | 144 to 152 |
| Ti-6Al-4V titanium | 10.2 km, 6,074 m | 86,946 | 173,892 | 12.3 km | 3.45, 0.18 | 34,100 to 64,900 | 196 to 373 |
| maraging T-250 steel | 12.1 km, 7,184 m | 121,816 | 243,632 | 14.5 km | 4.82, 0.37 | 7,600, its molybdenum not counted | 31 |
| aramid fibre composite | 37.7 km, 22,576 m | 1,199,553 | 2,399,105 | 45.3 km | 46.8, 1.10 | 1.46 to 1.90 million | 607 to 791 |
| carbon T700S | 83.3 km, 49,956 m | 5,872,932 | 11,745,864 | 100 km | 229, 5.3 | 19.6 million | 1,670 |
| carbon T1100G | 113.5 km, 68,086 m | 10,910,317 | 21,820,633 | 136 km | 424, 9.1 | 36.3 million | 1,662 |

(Before 2026-12-19 this section also fitted each material to 100,000 and 1,000,000 homes on the
21 x 34 m cell; question 34 dropped the homes target, and 1.12 the cell.) For scale: ring D is
about 7,200 TWh with the air on its hull too (6,960 without), 178 GWh a home on the 34 x 55 m plot, and the world made about 30,000 TWh of electricity
in 2024 (3.5 TW, section 3).

What the set teaches:
- **Strength for its weight sets the size.** Maraging steel is 2.7 times as strong as S690QL at
  nearly the same density, so its ring is 2.6 times as wide. Aramid is half as strong as maraging
  but six times lighter, so its ring is three times as wide.
- **At its own ceiling every hull weighs about the same a home,** 9,700 t on the 34 x 55 m plot for
  carbon to 10,500 for steel (the air's push is a larger share of a smaller ring's load), so a
  home's cost follows what a kilogram takes to make: the hull is about 21 GWh a home in steel and
  about 1,590 in carbon. Carbon makes the grandest ring; steel makes the cheapest.
- **The caps are a small share since master plan 1.16:** with no water a cap is its frame, 2% of a
  carbon ship's mass to 7% of a steel one's. While they held water the caps and the collar were
  about a third of every ship (33% for carbon to 39% for steel), and a narrow giant ring was mostly
  cap (carbon fitted to 100,000 homes was 99% cap).
- **Strong, light material where the spin pulls; cheap material where nothing does.** At the widest
  the rings take most of the energy, so steel cap frames save the carbon ship only 4%; on a narrow
  ring they saved it sevenfold.
- **Against ring D** (question 23): ring D's carbon hull at 7,765 m is far under carbon's ceiling,
  and steel at its own ceiling is a fifth of D's energy a home (32 GWh against 178) with smaller caps. That rests on
  steel's 2 kWh/kg (a judgement) and on finding its alloying elements in asteroid metal (below), and
  it gives up 1.10's grand ring for one 4.6 km across, spinning at 0.63 rpm.

## 14. The mass a home, and how to share it out (2026-12-19)

His question, 2026-12-19: "I guess at this point we can also calculate the weight/mass allotment per
home? Should it be like the rule of thirds? 1/3 is mother structure. 1/3 is static stuff like
reactors, machines, homes. The 1/3 is mobile stuff like spaceships, tanks, mechs, gear, power armor,
etc. Unless there's a better way to calculate that allotment?"

**Decided 2026-12-19** (master plan question 33): asked "Adopt the allotment by where a thing
sits?", he answered "Yes, adopt it". The allotment below is the design.

**What a home's share weighs today** (D, `mass-per-home.js`; the 10-ring train of section 2 with no
shield water since master plan 1.16, 1,005,950 homes, 911 m2 of floor a home; the discs' frames kept
at the size they had for their water):

| Part | A home's share | Of the train |
|---|---|---|
| Soil, 1 m deep | 1,457 t | 29.3% |
| Steel deck | 1,251 t | 25.2% |
| Buildings, water and everything in them (1 t/m2) | 911 t | 18.3% |
| The discs' frames and machinery: reactors, yard, docks, the jump's core | 573 t | 11.5% |
| Carbon hull | 402 t | 8.1% |
| Roof and edge walls | 298 t | 6.0% |
| Air | 76 t | 1.5% |
| **All** | **4,969 t** | 5.0 Gt |

Until 1.16 the discs, collars and skirts also held 4,464 t a home of shield water, 47% of a train of
9.5 Gt and 9,433 t a home.

**Thirds by mass do not fit, for three reasons:**
1. **Much of the train is none of the three.** Structure (hull, roof, deck, the discs' frames) is
   51%, what stands on the floor 18%; soil and air are 31% (with the water, before 1.16: 27%, 10%
   and 64%).
2. **The structure is not a choice.** The hull follows what the floor carries and the discs follow
   the ring's radius, so the structure's share falls out of everything else.
3. **A mobile third is enormous.** Kept whole, today's train becomes the other two thirds, so the
   mobile third weighs half of it: 2,485 t a home, about 41 main battle tanks of 60 t (J), 2.5 Gt for
   the train. All the cars and trucks on Earth are about 2 Gt (D: 1.32 billion vehicles at the end of
   2016, S WardsAuto, at the EU's 1.4 t average of 2015, S ITF), about 0.25 t a person. Making the
   third takes 5,000 TWh in steel, nearly three quarters of a bare ring D's 6,960, or 409,000 TWh in
   carbon; every jump charges 50% more, and the push is a third weaker. (With the water, before 1.16:
   4,717 t, 4.7 Gt, 9,500 TWh in steel.)

**A better way: allot by where a thing sits, because that sets what it costs** (decided 2026-12-19):

| Where | What it costs | The allotment |
|---|---|---|
| The ship's own share | set by physics from what the homes carry | 4,058 t a home (8,522 with the water before 1.16), never allotted |
| On the floor, spinning | hull: each tonne on ring D's floor needs 0.10 t more hull | 1 t/m2 above the soil, 911 t a home's share of the floor, for whatever is built and kept there |
| A heavy zone (hangar, workshop, armoury) | its strip of hull thicker | rated higher where it stands: heavy storage's 1.22 t/m2 more needs 29% more hull there |
| The still bays (the discs, the hub) | no hull; only the jump's charge and the push | 100 t a home (J): 101 Mt for the train, 2.0% more charge for every jump (1.1% with the water) |
| Everything made | energy and fabricator hours | a share of the fleet's output, the server's setting (section 9) |

- **The floor's rating is how buildings work already.** Building codes rate a floor for a load per
  square metre: a home's for 1.92 kPa, about 0.20 t/m2 of people, furniture and goods, heavy storage
  for 11.97 kPa, about 1.22 t/m2 (S, ASCE 7, as excerpted). The 1 t/m2 here is the sizes research's
  judgement for the buildings and everything in them together.
- **Mobile things that fly live still.** A spacecraft, a tank or a mech kept in a still bay costs
  no hull. 100 t a home holds a tank or a small spacecraft; making it takes 200 MWh in steel or 16 GWh
  in carbon, against a home's 69 GWh share of ring D. Gear and power armour weigh far less and live
  at home.
- **His thirds fit the fleet's output better than its mass**, as section 9 found for combat. A
  third of the output on mobile things is about what the United States spent on arms at the peak of
  the Second World War (35.8% of its GDP in 1945, S CRS RS22926); the world spent 2.5% in 2024 (S,
  SIPRI). With a third of 0.79 TW for the yard, a ring takes 1,095 days instead of 365.

## 15. Not settled here

- The disc's frame and machinery, kept since master plan 1.16 at 15% of the water it no longer
  holds, and its solid centre's 1,500 m radius, are judgements. The disc needs its own structural
  pass, sizing a dry frame from what it carries (the yard, the docks, the drive, the jump core, the
  hub and the still homes), never as a share of the water, the still homes' storm refuge, and the
  tanks that take the water's other jobs (the heat buffer, the reserve, the fire mains, an aborted
  jump's charge). Since a disc can undock (master plan 1.16), the same pass sizes how long a pair
  of rings lives on its own plants with a disc away, and how the disc couples to the spine.
- Design B's collars and skirts stood 25 m outside the spinning bare hulls, a small version of the
  failure mode Kalpana One warns of (a still shield passing a spinning hull). Since master plan 1.16
  there are none, so the only still parts beside a spinning ring are the hub stations and the discs'
  rims, whose clearances need a pass.
- The precursor's 70.7 kWh a kg of fibre rests on two judgements (PAN's yield, ammoxidation's
  selectivity) and B F25's figures. The fibre and its precursor are 90% of a ring's energy, so a
  cheaper fibre route would change the verdicts most.
- The stress-rupture limits for aramid (read only in a search summary) and basalt (bars for concrete,
  not a dry hull), and the fibre energies of both, are the comparison's weak points.
- The drive's 60% efficiency, the lifts' number and the knife-edge covers are judgements.
- The leg's length in the game is the operator's (realistic and simplified modes); the table in
  section 8 is what each length asks of the yard.
- Section 13's energies leave out maraging steel's molybdenum (about 4,200 t of asteroid metal
  mined a tonne of T-250, E F24, section 11) and S690QL's own alloying elements (its
  chemistry was not read; asteroid metal is iron with about 8% nickel, E F21). Asteroids hold only
  about 1% aluminium by mass (E F28), so it would come mostly from the Moon or other bodies.
  S690QL is sold as plate 100 to 200 mm thick (gen_rules.ron's source), so a 592 mm hull is three
  plates laid up, and a composite wall 2 to 3 m thick has to be wound in layers. The stiffness of each composite
  plate (for the caps) is a judgement; only basalt's comes from a test (E F30).
- The dose behind floors of soil and steel (section 12 brackets it between water and three times
  water) and the dose between the stars (Mewaldt 2005 used the lowest interstellar spectrum of its
  day; Voyager 1 has measured it since, Cummings and others 2016) both need a transport-code pass,
  and so do the edge walls (counted as nothing there) and the storm dose on an open floor (a rough
  scaling of one storm).

## 16. One disc, and the open end (2026-12-20)

The operator: "Also, let's only have one disc. That way one side of the ship is always open with a
place to see stars or the planet. Like Earth orbit it'd be cool to have the open side facing the
planet. Or the sun." The design is [the master plan's 1.18 and 1.19](../../../design/mothership-master-plan.md#119-decided-2026-12-20-the-open-end-a-view-of-the-stars-a-planet-or-the-star);
`open-end.js` works the figures for the steel ship (1.14) with one disc.

- **The view** (D): from a ring's floor the open end shows the sky from just over the ring's 66 m
  end wall up to 74 degrees (the middle of the bow ring), 60 (its far end) or 48 (the middle of the
  stern ring). Anything on the axis sits at 0 degrees, under the end wall.
- **The collector** (D): 78 km2, 5.0 km in radius, for the steel ship's two rings at 1 AU (39 km2 a
  ring, `sunlight.js`). On the axis 20 km ahead of the bow it would fill the view from the end wall
  to 19 degrees up. Beside the bow, it sends its light to a turning mirror on the mast: a beam
  300 m in radius round the 150 m spine is 368 suns (S: the 3D limit for sunlight, 1/sin^2 of the
  Sun's 0.2666 degree radius, is about 46,000), and the mirror shows 58 degrees up and 13 across
  from the middle of the bow ring. Sunlight pushes on the film with about 354 N at 45 degrees.
- **Facing a planet** (D): turning once an orbit, each ring's couple is its angular momentum,
  1.21e17 kg m2/s, times the turn rate. The spine's 25 mm wall works to 102 MPa in the 30-day
  spin-up (3.60e11 N m of torsion); taken at the same stress in bending (J) it carries 1.80e11 N m,
  enough for an orbit of 49 days, 564,000 km from Earth (Earth 1.3 degrees across). A one-day orbit
  (42,164 km, Earth 17.4 degrees) needs a 1.2 m wall, about 9.8 Mt more carbon over the 5,420 m
  where the couple runs, and each bearing takes about 336,000 t-force if the couple leaves at the
  ring's two ends (J); the rim feels 0.22% g sideways. A 92.7-minute low orbit needs 19 m (155 Mt)
  and leans "down" 2.0 degrees each 95 s turn.
- **Decided the same day: the one-day orbit** ("Yes, one-day orbit"), and its spine corrected
  (`open-end.js`, part 4). The 1.2 m wall above was carbon at the 102 MPa the spin-up sizing works
  it to, given by mass alone; carbon composite takes 163.7 kWh a kg with its precursor
  (`material-rings.js`), so it would cost 1,637 TWh, 156% of the steel ship's 1,051. Each material
  at its own working stress for a load that never lets up: T700S carbon composite at 1,275 MPa,
  a 98 mm wall, 0.8 Mt and 127 TWh (12.1%); S690QL steel at 355 MPa, a 351 mm wall, 14.1 Mt (2.0%)
  and 28 TWh (2.7%). Steel carries it. (A low orbit in steel: 5.4 m, about 218 Mt and 436 TWh.)
- **The view, corrected the same day:** the open end's low part is hidden from the floor by the
  roof's ribs and the glass's grazing loss (the band roof research's follow-up of 2026-12-20), so a
  planet on the axis is seen through the bow ring's glazed front wall (master plan 1.19).
- **Not settled:** the mast's own structure (section 21 since 2026-12-23), the collector's tether and how it swings round the mast,
  and the spokes and hub bearings under the one-day orbit's couple, for the structural pass.

## 17. The stops between two stars (2026-12-22)

The operator, 2026-12-22: "They wouldn't make the full jump in one go. It'd be some arbitrary distance so
that we have stops between stars for gathering material and a recharge time for the jump." `stops.js`
works out what that gives (master plan 1.23). All (D) from the inputs it names:

- **Hops:** at the starting reach of 1 light-year, 5 hops to a neighbouring star with 4 stops between; at
  half a light-year 9 and 8; at 2 light-years 3 and 2.
- **Recharge**, on section 7's 20 GW and its 0.354 kWh a tonne a light-year (J), with no opening term: 315
  GWh for the steel ship as the generator makes it (0.89 Gt), 16 hours; 1,770 GWh for the 5.0 Gt train,
  89 hours, or 7.4 days on half the power.
- **The lamps compete for that power.** Section 4's 10.6 GW for crop light on all of ring D's floor is 8.9
  GW on the steel ship's two floors, which leaves 11.1 of the 20 GW: 28 hours to recharge.
- **Bodies in reach:** at 0.1 to 0.2 a cubic AU (S, Do, Tucker and Tonry 2018, read for
  [game-setting-and-intro.md](../../../design/game-setting-and-intro.md) 3.2) the nearest is 1.19 to 0.95 AU
  away and 11 to 23 lie within 3 AU. Taking each as 200 m across and as heavy as water ice (J), one is 4.2
  Mt and a stop's bodies come to 47 to 95 Mt. A leg's four stops hold 189 to 379 Mt, against 348 Mt for one
  more steel ring. That compares weight only: how much of such a body is metal is not known here, so a ring
  is still built from a star's asteroids.

*Corrected the same day by section 18:* the 20 GW was section 7's round number for scale. The ship's reactors
give 2.1 GW, so the recharge is about two weeks, not 16 hours, and lamps at crop light on both floors are not
possible at all.

## 18. The steel ship's reactors (2026-12-22)

The operator's rule of 2026-12-15 is one reactor for every 500 homes, enough for every home to run everything
at once (master plan 1.8). `power.js` works out what that gives and whether it fits (master plan 1.24). All (D)
from the inputs it names:

- **The count:** 35 reactors a ring, 70 on the ship, 2,100 MW (KLT-40S class, 30 MW net each). Everything on
  takes 704 MW a ring: 33.3 kW a homestead (as the game adds up its machines) and 8 kW a home for the ship's own
  machines, 7.3 of it drying the air by day.
- **They fit:** 131,000 t without their turbines (0.015% of the ship), and 27.9 km2 of skin a ring with every reactor
  flat out under a star, where a ring has 38.7.
- **Lamps for the whole floor do not fit:** 8.1 GW a ring by day, 4.4 on average, whose heat needs 55.9 km2 of
  skin. Gardens and greenhouses alone at full light, with the rest at 2.5 W/m2, take 1,044 MW and 7.6 km2.
- **The jump's recharge** (315 GWh a light-year, J) takes 14 days on the rings' spare power at night, 7 with 30
  reactors on the disc, 5 with 60. The operator chose about a week the same day. For a longer ship that is 15
  reactors a ring: a ring adds 153 GWh to a hop and gives 79 GWh of it in a week's nights. The disc's face cools
  59, enough for three rings, and 15 in a ring take 4.4 km2 of its skin, where 31 are free at a stop.
- **The yard's 57 GW** matches its 348 Mt a year. By reactors it is 1,900 of them and 553 km2 of radiator, so
  it runs on sunlight, as section 7's collector does: 7.3 km in radius at 1 AU, a quarter of the light used (J).

**How sure the reactor's weight is:** medium. 3,743 t for two KLT-40S reactors in their containment, 12 x 17.2 x
12 m, is OKBM Afrikantov's comparison table as a web search quoted it on 2026-12-22, from a copy on Scribd. The
IAEA poster with the same comparison refuses automated reading, so the table itself was not opened. A
neighbouring figure agrees with its scale: the maker's 2024 slides give the newer RITM-200 pair as 2,200 t
([the mothership-sizes research](../2026-11-13-mothership-sizes/G-power.md), G9). At ten times the weight the
reactors would still be 0.15% of the ship, so nothing here turns on it. The heat rule (one side of a skin at 290 K
for what the ring uses and 300 K for the reactors' own, emissivity 0.9) is closed-loop-test.md 6.4's.

*Corrected 2026-12-23:* the beds under a home's four glass houses are 124 m2 (62 beds of 2 x 1 m, by the garden plans), not
air.ron's 77.4, which is an equal catch of carbon and no floor area. Dark lawns also need no drying. So the gardens alone
take 1,098 MW with everything else, not 1,044, two reactors more than the ring had. Section 19 replaces this
section's reactor.

## 19. The best reactors, the orchards, and daylight between the stars (2026-12-23)

The operator, the same day: "So, cooling is the issue? What could we do to the hull to improve cooling?", "What about
the orchards that aren't in the gardens by throughout the habitat area?" and "Let's make sure we go for the best reactors
possible." `cooling.js` works them out, with `steam.js` for the steam plants (the IAPWS-IF97 steam tables). Master plan 1.25
has the answer in words. All (D) from the inputs the scripts name.

**The reactors compared.** (S) unless marked:

| Plant | Heat, net electricity | Net | Hottest working point | Status |
|---|---|---|---|---|
| KLT-40S | 150 MW, 30 | 20% | steam 285 C | running at Pevek |
| BN-800 | 2,100, 820 | 39.0% (D) | steam 490 C | running since 2015; about break-even on fuel |
| HTR-PM | 500 in two reactors, 200 by design | 40% (D) | helium 750 C, steam 567 C | commercial since 6 December 2023; the database lists 150 MW net now |
| AGR, Torness 1 | 1,623, 595 now, 645 by design | 36.7%, 39.7% (D) | steam 538 C | running since 1988 |
| BREST-OD-300 | 700, 300 | 42 to 43% | steam 505 C, 18 MPa | under construction since 2021, start put back to 2028 or 2029; makes the fuel it burns |
| GTHTR300 at 850 C | 600, 274 | 45.6% | helium turbine 850 C | design |
| GTHTR300 at 950 C | 600, 302 | 50.4% | helium turbine 950 C | design |
| STEP Demo, a carbon dioxide turbine | 10 MW aimed at, 3.9 reached | aims above 50% | 500 C reached, 715 aimed at | being rebuilt in 2026; lets its heat go coolest of the gas cycles (78 to 35 C) |
| Molten salt (TMSR-LF1) | 2 MW of heat, no electricity | | about 650 C | running since 2023, a test reactor |
| Fusion | | | | no net electricity from any machine |

**How the sums were checked:**
- The gas turbine sum gives 46.4% at 850 C with waste from 163 C, where the design says 45.6% and about 168 C, and 49.5% at
  950 C where the design says 50.4%.
- The steam tables give 101.4 kPa for water boiling at 100 C and 2,256 kJ to boil a kilogram.
- The panel rule gives 2,591 m2 for NASA's MARVL, which has about 3,000. Every hull figure is also given with that 16% more.
- An independent check found five faults in the first draft, all mended: a steam plant with a hot condenser loses more
  than its share of the Carnot limit; heat stored in the hull cannot feed panels hotter than the hull; the
  greenhouses' beds; the drying; the fruit bushes. It also found that the ring's own reactors at night were not counted.

**The trees:** 258,261 in the homes' gardens in the open (15.1 a home), 9,821 in the shared places and 51,165 under glass;
bushes 197,351, 1,308 and 34,110. Counted from `data/homes/gardens/` by the weights of `data/homes/variety/homestead.ron`.
Lit with 9 m2 a tree and 1.5 a bush (J; the crowns drawn are 1.4 to 2.0 m across), with the beds and greenhouses: 1,785 MW by
day, six of the new reactors, or 25 more of the old ones. *Section 20 corrects the six:* that is with lamps close over each
plant. From under the roof it takes thirteen, and gives them about six sevenths of the day's light.

**If the helium turbine falls short** as Oberhausen's did in efficiency (23% run, 31.3% designed): 37%, 38 reactors and 35.3
km2 with NASA's margin. If it falls as short in power (30.7 MW of 50, Weisbrodt): 185 MW each, 45 reactors, and a ring's 35
light 78% of the floor. BREST with panels at 127 C is the fallback, 38 reactors and 30.5 km2. A 2023 recalculation gives Oberhausen 31.27% instead, which was not reconciled with the 23%.

**The panels' finish:** the sums put the panels 10 K under the gas, which takes about 3.8 times the surface of the design's own
precooler (its mean difference is 38 K). At 20 K the hull used is 28.0 km2, and with the design's own about 29.9 (the
independent check's figure).

**Dim weeks,** which the best reactors make unnecessary: carbon dioxide by the laws of `ship_air.rs`, from 385 ppm over the day
to 905, 1,195, 1,440 and 1,676 after one to four weeks end to end, with the trees lit.

**Not settled:** the weight and room of a GTHTR300 in a ship (5,000 t and 4,000 m2 are guesses; the reactor vessel of a like
design is 838 t), the lamps' place, the panels' own design, light escaping through the glass and heat leaving
through the roof (which helps by 1 to 2 GW a ring, by the independent check's own estimate, not worked out here).

## 20. The lamps at a stop (2026-12-23)

Asked by the orchestrator for a plan the ship generator can build from, frame cost first: [ship-lamps.md](../../../design/ship-lamps.md).
`lamps.js` works out the lamps (all (D) from the inputs it names):
- **The lamps:** 211.6 W a m2 of floor, 8,116 MW a ring; a strip under each roof bar, every 2 m: 19,175 km a ring, 423 W a metre,
  or 9.6 million lengths of 2 m at 847 W, 562 a home. The roof is 30 to 66 m over the floor, 54 on average.
- **How bright they look:** light E on the floor from strips that fill a share f of the roof and shine evenly t degrees
  either side of straight down takes a brightness of E / (pi f sin2 t). With f = 0.38 / 2 that is 11 million cd/m2 at 4 degrees, 1.8 at 10 and
  0.21 at 30. The Sun's disc is about 1,600 million (from memory).
- **What one lamp lights:** 2.1 to 4.6 m either side at 4 degrees, 5.3 to 11.6 at 10.
- **What stays lit:** the beds, trees and bushes of the five garden plans and the four greenhouses, a lamp every 2 m on when any
  of what must stay lit is in its 2 x 2 m, on average over 16 places the lamps' squares can fall. Beds: lamps over 643 m2 a home, 8.1 reactors,
  82% of the day's light on average and 34% at the worst spot. Beds, trees and bushes: 1,014 m2, 12.6 reactors, 86% and 33%. With 2 m more
  all round: 1,391 m2, 17.1 reactors, 99% and 72%. The whole floor: 27.4.
- **The disc** (added the same day, when he decided on an ordinary day in the rings and the disc alike): 38.35 km2 of floor over 27.4
  reactors is 1.40 km2 for each, the homes and the drying included, so its three light 4.2 km2, 1,817 homes' share of a ring.
- **A dim street:** 400 lux of its own and 4% of the far side's average (ship-generator.md 3f), 780 lux with the beds lit and 990 with
  the trees too: 41 and 32 times darker than daylight.
- **An independent check** found the first version counting the air's drying twice, the beds' lamps by rounded squares, and a dim street
  80 times darker instead of 30 to 40. These are the corrected sums.
- **Not counted:** the trees of the parks and shared places (one in 27 of the trees in the open), what a narrow lens loses,
  and the drying of the ring's air falling as the lawns go dim in the table of steps (so the steps err a little dark).

### 20.1 After the pasture belt (2026-12-23)

The herds' pasture took 478 homes of each ring the same day ([ship-animals.md](../../../design/ship-animals.md), rung 3). `power.js`,
`cooling.js` and `lamps.js` now count 16,577 homes a ring and 92.8 ha of pasture, whose water has to be dried from the air like a
lawn's. Sections 14 to 20 above keep the figures of the day they were written. What changed:

| A ring | With 17,055 homes | With 16,577 and the pasture |
|---|---|---|
| Reactors, one for every 500 homes | 35 | 34 |
| Everything on in every home | 704 MW | 689 MW |
| The ship's own machines, a home by day | 8.0 kW | 8.2 kW |
| An ordinary day | 93 MW | 92 MW |
| Daylight by lamps on the whole floor | 28 reactors | 28 reactors |
| Beds, trees and bushes lit | 12.6 reactors | 12.2 reactors |
| Fruit trees and bushes in the open | 268,000 and 199,000 | 261,000 and 193,000 |
| Every reactor's panels | 15.5 km2 | 15.1 km2 |
| If the turbine falls as short as Oberhausen's | 78% of the floor lit | 76% |
| Reactors a further ring adds for a week's stop | 14.7 | 15.2 |

### 20.2 After the five houses (2026-12-23)

The homesteads became five different houses the same day ([home-grid.md](../../../design/home-grid.md) section 13.3), with 1,320 m2 of grass and
trees a home where there were 1,348. `ship-data.js` now reads the houses, the garden plans, how often each is dealt and the areas of
`data/ship/air.ron` from the game's own files, so the three scripts follow the next change by themselves. It also mends one slip:
`lamps.js` planted one bush too many in each trained row. What changed, all of it by less than 3%:

| A ring | Before the five houses | With them |
|---|---|---|
| Drying the ring's air by day | 125 MW | 123 MW |
| The ship's own machines, a home by day | 8.2 kW | 8.1 kW |
| Everything on in every home | 689 MW | 686 MW |
| An ordinary day | 92 MW | 91 MW |
| Lamps over the beds, and over the trees and bushes, m2 a home | 643 and 370 | 646 and 371 |
| Beds, trees and bushes lit | 12.2 reactors | 12.3 reactors |
| Fruit trees and bushes in the open | 261,000 and 193,000 | 263,000 and 193,000 (the courtyard house has a fig tree) |
| Carbon dioxide after one and four dim weeks end to end | 905 and 1,676 ppm | 892 and 1,636 ppm |

Daylight by lamps on the whole floor still takes 28 of a ring's 34 reactors.

## 21. The bow mast, its mirror and the observatory (2026-12-23)

Asked by the ship generator's lane, to build them. The design is [the master plan's 1.26](../../../design/mothership-master-plan.md);
`bow-mast.js` works the figures, all (D) from the inputs it names.

- **How narrow a beam can be:** squeezing light widens it. From a film of 78 km2 lit by a Sun 0.2666 degrees in half width, into the 212,058 m2 between
  150 and 300 m, sin t = sqrt(368) x sin 0.2666, so t = 5.1 degrees at best. The beam is 363 m in radius at the bow end and 848 at
  the stern ring's far end. A single curved film would do worse, since the Sun's image is 9.3 m wide for every km it stands off: the
  film must be in pieces, each lighting its own part of the ring of mirror, and the mirror in facets that straighten each piece's light. With
  one flat mirror the film has to stand 56 km off; at 20 km the beam is 1,750 m in radius at the stern, and at 10 km 3,200, past the roof.
- **What the beam meets:** the generator's spokes (111 of 4 m and 18 lifts of 6 m where each ring joins the hub) would stop 23% of an even beam there and 41%
  before the stern ring if they were bare. The beam carries 39 GW, 135 suns' worth of power in 368 suns' worth of plants' light.
- **The mirror:** 600 x 849 m with a 300 x 424 m hole, 300,000 m2. Of the light plants use (36.6%, the plan's 3.22.9) it takes
  130 kW a m2, and runs at 18 C if it loses 0.5% of it, 182 C if 3%. Scattering 0.1 to 1% of it, it looks 9,000 to 89,000 cd/m2;
  sunlit white paper is about 25,000 (from memory).
- **The mast,** as a tube fixed at the spine's end with the mirror and the observatory on it, sways in 55 s at 20 m across, 30 at 30, 20 at 40 and 15 at 50, the cone
  counted and the spine's end held still. The independent check found that the bow ring's 2,670 m of spine, if only its hub end holds it, sways in about 23 s
  itself, which would make the mast's 24, a quarter of a ring's turn. So the 40 m waits on the structural pass.
- **The glass:** an even triangle of height h, held at its edges, is stressed by 0.1554 p h2 / t2, and the roof's 2 x 3 m pane by 0.4872 p b2 / t2 (Timoshenko's
  and Roark's flat plates, from memory), so the same glass carries triangles 4.09 m a side. An icosahedron's edges cut in 10 give sides of 2.36 to 3.30 m,
  1,591 panes in the glass part, and bars of up to 2.41 MN, 93 mm of the roof's steel at 355 MPa. That is for bars that follow the ball (5.4 cm over the
  longest); a straight one also carries a third of each pane beside it in bending, and needs about 18 cm. Cut in 8 the longest side is 4.12 m, just too long. A number
  that 3 does not divide puts a pane, and not a joint, dead ahead.
- **Judgements:** the 100 m between the mirror and the ring, the 100 m between the mirror's front edge and the ball's middle, the mast's 40 m, 25 kg a m2 of
  mirror (the James Webb telescope's is about 28, from memory), a fifth added to the glass for bars, deck and shutters.
- **An independent check** the same day confirmed the sizes, the 5.1 degrees, the triangles and the view back, and found: the ball beyond the jump field's pole, the
  spokes in the beam, the film's distance, the straight bars, the spine's own sway, and that a film off the orbit's pole needs no daily swing. All are corrected here and
  in the plan. (It got 31% and 50% for the spokes, taking the beam as brighter near the spine.)
- **Not worked out:** the collar and its struts, the petals, the mast's joint with the spine, and the strip of the mast
  the beam strikes on its way to the mirror's near half (it must be a mirror itself).

## 22. How many people the observatory holds (2026-12-24)

The operator asked. The answer is in [the master plan's 1.26](../../../design/mothership-master-plan.md): 300 at once, 500 for an event.
`observatory.js` works the figures, all (D) from the inputs it names.

- **The estimate it started from holds:** 65,450 m3 in the ball and 6,283 m2 of glass. Carbon dioxide for 300 people rises 95 ppm an hour on a day's
  average and 108 while awake (NASA's 7.2e-4 kg a minute for someone awake and still), against the 90 first said.
- **But the fans may not be off.** That figure is for mixed air, and nothing mixes it without weight. NASA asks for ventilation "sufficient to provide
  circulation that prevents CO2 and thermal pockets from forming" [V2 6107], at 4.57 to 36.58 m a minute.
- **What sets the limit is getting out.** The International Building Code asks for a second way out of an assembly room above 49 people, a third from 501, at least half the
  room's longest diagonal between two of them (a third with sprinklers), and 0.2 inches of width a person on the level, 2.5 m for 500.
- **A lost pane:** 4.7 m2 is the largest of the 1,590, and 562 to 787 m3 a second leave through it. The ball alone reaches 37.6 kPa in 1 to 2 minutes. With the
  mast's 904,000 m3 open behind it, in 16 to 29. The longer time is `sealing.js`'s sum, the air staying at 20 C and the hole passing 0.6 of the ideal. The shorter
  one lets the air cool as it spreads and gives a sharp hole into a vacuum 0.84 (from memory; a source for it was looked for and not found).
- **Doors that shut by themselves were rejected here.** They would shut people in with the hole. NASA's own reason for its rule on hatch forces is that in 1997 "a Progress collided
  with Mir and caused a cabin depressurization; the crew were unable to close the hatch due to the force of the rushing air" [V2 8025]. So each lid here closes the way the wind blows, and the air itself presses it home,
  slowed by buffers. A sliding door would jam: over the last few centimeters about 330 t would press it on its track.
- **Judgements:** 0.5 m a second hand over hand; 8 lines of people through an opening and one person every 4 s in each; 50 people a car; 2 minutes to fill or empty one, both cars waiting when the first people come; 300 as the usual number; the mast full of air;
  the openings' 9 m; a drag of 1 over 0.7 m2 for a floating person of 75 kg.
- **A hazard found on the way:** the bars stand outside the glass, so inside there was nothing to hold. On the space station's Kibo module, 4.3 m wide, Mark Kelly said "you can get out in
  the middle of it and you can't reach a handrail". This ball is 50 m wide.
- **An independent check** the same day confirmed the volumes, the outflow, the winds, the rail trips and the quotes, and refuted this section's first wall and doors: it had each tunnel holding
  its own air behind a wall of 30 kg a m2, which cannot carry the difference, and sliding doors. It also gave the longer ways along the rails (62 and 77 m, not 50 straight across) and the shorter times above.
- **Not worked out:** the lids' weight and their buffers (the air pushes on one, shut, with 657 t), what the light wall is made of, and the glass ball's heat with no sun on it.

## Sources

*Section 22, all read 2026-12-24.*
- NASA-STD-3001 Volume 2, Revision F ([PDF](https://standards.nasa.gov/system/files/tmp/NASA-STD-3001%20Vol%202%20Rev%20F.pdf)): [V2 6004] carbon dioxide "no more than 3 mmHg",
  [V2 6107] ventilation, [V2 8014] escape routes, [V2 8024] a hatch worked by one person in 60 seconds, [V2 8025] the forces on it, [V2 8038] and [V2 8042] things to hold.
- NASA, [technical brief on carbon dioxide, OCHMO-TB-004](https://www.nasa.gov/wp-content/uploads/2023/12/ochmo-tb-004-carbon-dioxide.pdf): 7.2e-4 kg a minute breathed out awake, 0.91 kg a day without exercise.
- International Code Council, [2021 IBC Means of Egress, course slides](https://www.iccsafe.org/wp-content/uploads/Session-62-and-63-2021-IBC-Means-of-Egress.pdf): sections 1005.3.2, 1006.2.1.1, 1007.1.1. The 49 for an assembly
  room is from a search excerpt of Table 1006.2.1, whose picture the slides do not give as text.
- Universe Today, 2008, [stuck in Kibo](https://www.universetoday.com/14967/space-station-astronauts-could-get-stranded-in-kibo/).

*Section 20 takes no new source.*

*Section 19, all read 2026-12-23. "Read" is the page or the document's text; "abstract" and "excerpt" say what was not opened.*
- Sato, Yan, Tachibana and Kunitomi 2014, "GTHTR300: a nuclear power plant design with 50% generating efficiency",
  Nuclear Engineering and Design 275, 190 to 196 ([abstract](https://www.osti.gov/etdeweb/biblio/22394919)).
- Yan and others, "Design and Development of GTHTR300", HTR2002, Petten ([text](https://www.osti.gov/etdeweb/servlets/purl/20265945)),
  read: 45.60% net, 587 to 850 C, compressor inlet 28 C, 323 MW recuperator.
- JAEA, [HTTR](https://www.jaea.go.jp/04/o-arai/nhc/en/research/httr/index.html), read: 950 C at 30 MW on 19 April 2004.
- World Nuclear Association's reactor database, read: [HTR-PM](https://world-nuclear.org/nuclear-reactor-database/details/SHIDAO%20BAY-1),
  [BN-800](https://world-nuclear.org/nuclear-reactor-database/details/BELOYARSK-4),
  [Torness 1](https://world-nuclear.org/nuclear-reactor-database/details/Torness-1),
  [BREST-OD-300](https://world-nuclear.org/nuclear-reactor-database/details/Seversk-BREST-OD-300).
- POWER Magazine, 7 December 2023, [HTR-PM's helium and steam](https://www.powermag.com/impressive-milestones-achieved-on-chinese-advanced-nuclear-power-projects/), read.
- Generation IV Forum, [lead-cooled reactors, 2020 report](https://www.gen-4.org/gif/upload/docs/application/pdf/2021-05/lfr_gif_2020_annual_report.pdf), read: BREST's 42%.
- Weisbrodt, [helium turbines run at Oberhausen and Jülich](https://www.osti.gov/etdeweb/servlets/purl/411378), read; McDonald,
  [GA-A15184](https://www.osti.gov/servlets/purl/6495603), read: Oberhausen's 31.3% design; the 23% from
  [ASME's turbine newsletter, April 2026](https://event.asme.org/Events/media/library/resources/turbo/GGTN-April2026-May2026.pdf), read.
- General Atomics, [H2-MHR reports](https://www.osti.gov/servlets/purl/883323), read: an 838 t vessel "nearly identical" to the GT-MHR's.
- [STEP Demo, keynote of March 2026](https://sco2symposium.com/proceedings2026/sCO2-KeyNote-Daniel-Dodd-2026.pdf), read.
- World Nuclear Association on [fusion](https://world-nuclear.org/information-library/current-and-future-generation/nuclear-fusion-power)
  and [molten salt](https://world-nuclear.org/information-library/current-and-future-generation/molten-salt-reactors), read.
- Stark and others 2026, [NASA's MARVL radiator, ICES-2026-389](https://ntrs.nasa.gov/citations/20260002836), read: 4 MW on about
  3,000 m2, 550 K down to 330 K. Mason 2001, [NASA/TM-2001-210593](https://ntrs.nasa.gov/citations/20010016863), read.
- White 1987, [droplet radiators, NASA TM-89852](https://ntrs.nasa.gov/citations/19870010920), read. The space station test of 2014:
  [RIA Novosti, 4 July 2021](https://ria.ru/20210704/zevs-1739783833.html), read, in Russian.
- NASA, [the space station's cooling](https://www.nasa.gov/wp-content/uploads/2021/02/473486main_iss_atcs_overview.pdf), read. The
  Space Shuttle's boiled water: a search excerpt.
- Polomski 1986, Virginia Tech thesis, [apple trees under 92% shade](https://vtechworks.lib.vt.edu/handle/10919/104595), abstract.
- Virginia Tech, [tarping, SPES-616](https://pubs.ext.vt.edu/SPES/spes-616/spes-616.html), Table 1, read: tall fescue alive in 3 of 3
  plots after 2 weeks covered, 2 of 3 after 4, 0 of 2 after 6.

*The earlier sections:*

- Kopp and Lean 2011, "A new, lower value of total solar irradiance", Geophysical Research
  Letters 38, L01706: 1360.8 W/m2.
- McCree 1972 and Thimijan and Heins 1983 (HortScience 18), photon and lux conversions: 4.57 umol/J
  for sunlight, about 54 lux per umol/m2/s.
- [NASA SP-413, chapter 5](https://settlement.nss.org/75SummerStudy/Chapt5.html) (the torus's
  mirrors, chevrons, farms, radiators) and
  [chapter 4](https://settlement.nss.org/75SummerStudy/Chapt4.html) (the Bernal sphere's farm
  toruses, Table 4-1).
- [O'Neill 1974, The Colonization of Space, Physics Today](https://nss.org/the-colonization-of-space-gerard-k-o-neill-physics-today-1974/);
  Figure 3's caption as the ship-sizing research C, F15, quotes it.
- [Bernal sphere and Island One](https://en.wikipedia.org/wiki/Bernal_sphere), citing O'Neill's
  The High Frontier.
- Nakamura and others: [NTRS 20040087633](https://ntrs.nasa.gov/citations/20040087633), the optical
  waveguide system at 40.5%, lettuce equal to sodium lamps; SAE 1999-01-2105, the splitter sending
  400 to 700 nm to plants and the infrared to cells.
- Reylé and others 2021, "The 10 parsec sample in the Gaia era", Astronomy and Astrophysics 650,
  A201: 540 objects in 339 systems.
- Mewaldt and others 2005, ["The Cosmic Ray Radiation Dose in Interplanetary Space: Present Day and
  Worst-Case Evaluations"](https://izw1.caltech.edu/ACE/ASC/DATA/bibliography/ICRC2005/usa-mewaldt-RA-abs1-sh35-oral.pdf),
  29th ICRC, Pune, Table 1 (read in full on 2026-12-19).
- Wilson, Cucinotta and others 2004, ["Biological Response to SPE Exposures"](https://ntrs.nasa.gov/citations/20040100724),
  NASA Langley: the 4 August 1972 event (abstract read).
- CDC, [Acute Radiation Syndrome: Information for Clinicians](https://www.cdc.gov/radiation-emergencies/hcp/clinical-guidance/ars.html):
  more than about 0.7 Gy, usually within minutes; LD50/60 2.5 to 5 Gy.
- ICRP, [Statement on Tissue Reactions (Seoul, 2011)](https://icrp.org/docs/2011%20Seoul.pdf), 0.5 Gy
  for the lens; a [2023 review](https://doi.org/10.1667/RADE-23-00030.1) of cataracts below it.
- NASA-STD-3001's career limit, 600 mSv, as the [OCHMO radiation brief](https://www.nasa.gov/wp-content/uploads/2023/03/radiation-protection-technical-brief-ochmo.pdf)
  states it.
- [JPL 2018, radiation maps of Europa](https://www.jpl.nasa.gov/news/radiation-maps-of-jupiters-moon-europa-key-to-future-missions/)
  (Nordheim and others, Nature Astronomy).
- Plants: [Ahumada-Flores and others 2020](https://doaj.org/article/a59166edf62745cd979c836e58fa05d7)
  (durum wheat, Open Agriculture) and [a 2023 grape study](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9932097/)
  (Scientific Reports).
- [Cummings and others 2016](https://iopscience.iop.org/article/10.3847/0004-637X/831/1/18), Voyager 1's
  cosmic rays in the local interstellar medium.
- [JPL, MSL's cruise dose](https://www.jpl.nasa.gov/news/data-from-nasa-rovers-voyage-to-mars-aids-planning/),
  1.8 mSv a day; [ICRP 103](https://icrp.org/docs/icrp_publication_103-annals_of_the_icrp_37(2-4)-free_extract.pdf),
  1 mSv a year for the public.
- [Pope and Fry 1997](https://omlc.org/spectra/water/abs/pope97.html), pure water's absorption.
- [NASA, bone and muscle loss in microgravity](https://www.nasa.gov/missions/station/iss-research/counteracting-bone-and-muscle-loss-in-microgravity/).
- [worldsteel, 2024 crude steel](https://worldsteel.org/media/press-releases/2025/december-2024-crude-steel-production-and-2024-global-totals/):
  1,882.6 Mt.
- UNEP International Resource Panel, Global Resources Outlook 2024 press release, as the ship-sizing
  research B, F28, quotes it: 106 billion tonnes a year, 39 kg a person a day.
- Krausmann and others 2017, PNAS 114(8), as B, F32, quotes it: 335 t of material stocks a person in
  industrial countries.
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
- Banibayat and Patnaik 2015, "Creep Rupture Performance of Basalt Fiber-Reinforced Polymer Bars",
  Journal of Aerospace Engineering 28(3), 04014074, doi 10.1061/(ASCE)AS.1943-5525.0000391
  ([abstract](https://ideaexchange.uakron.edu/civil_ideas/34)): "approximately 18% for 50 year
  service life", and a one million hour coefficient of 13%.
- Phoeuk, Choi and Kwon 2025, "Long-Term Creep Rupture of Carbon Fiber Reinforced Polymer Grids Under
  High Stress Levels", Materials 18(1), 35 ([page](https://www.mdpi.com/1996-1944/18/1/35)): ACI
  440.1R's 55% limit for CFRP bars.
- FDOT, 2018 FRP-RC Winter Workshop, "Infrastructure Endurance Limits"
  ([slides](https://www.fdot.gov/docs/default-source/content-docs/structures/innovation/fdot-2018-winter-frp-rc-workshop/6-Infrastructure-Endurance-Limits.pdf)):
  ACI 440.1R-15's creep knock-down of 0.20 for GFRP.
- Fořt, Kočí and Černý 2021, "Environmental Efficiency Aspects of Basalt Fibers Reinforcement in
  Concrete Mixtures", Energies 14(22), 7736 ([page](https://www.mdpi.com/1996-1073/14/22/7736)):
  basalt melted at around 1,500 C. Its per-tonne energy table is an image and was not read.
- [Spot Material, high-modulus aramid](https://spotmaterial.com/material/aramid-fibre-af/twaron-high-modulus/):
  250 to 350 MJ/kg, an estimate the page says it worked out from a maker's carbon figure (used as a
  judgement only).
- The ship-sizing research, [B, industry](../2026-12-15-ship-sizing/B-industry.md) (F6 the water
  release, F24 and F25 plastics from CO2, F28 material use, F32 stocks, the derived water-from-rock
  table), [C, spin and joints](../2026-12-15-ship-sizing/C-spin-and-joints.md) (F15, O'Neill) and
  [E, hull materials](../2026-12-15-ship-sizing/E-hull-materials.md) (F6 maraging's cracking, F24
  its recipes against asteroid metal, F27 titanium, F28 aluminium, F29 carbon fibre at 148 kWh/kg,
  F30 basalt, with its stiffness along and across the fibres; F4, F9 and F10 the metals' stiffness).
- [ASCE 7-02, Minimum Design Loads for Buildings and Other Structures](https://law.resource.org/pub/us/cfr/ibr/003/asce.7.2002.pdf),
  Table 4-1: one- and two-family dwellings 40 psf (1.92 kPa), heavy storage warehouses 250 psf
  (11.97 kPa). Read from search excerpts of the 7-05 and 7-10 tables; the PDF not opened, and the
  7-22 table not checked.
- [WardsAuto, world vehicle population rose 4.6% in 2016](https://www.wardsauto.com/analysis/world-vehicle-population-rose-46-2016):
  1.32 billion cars and trucks at the end of 2016. Read from a search excerpt.
- [ITF, less heavy vehicles cut CO2 emissions](https://www.itf-oecd.org/sites/default/files/docs/less-heavy-vehicles-cut-co2-emissions.pdf):
  the EU's average vehicle weighed 1,400 kg in 2015. Read from a search excerpt.
- Ashby, *Materials Selection in Mechanical Design*: the material index for a light, stiff panel,
  E^(1/3) / rho. Not opened for this note; used for section 13's caps as a judgement.
- The drum-limits finding, [2026-11-07-drum-limits.md](../../findings/2026-11-07-drum-limits.md)
  (F4 aramid, F5 T700S, its fibre at 1.80 g/cm3).
- The band-roof research, [2026-12-18-band-roof-forms](../2026-12-18-band-roof-forms/README.md):
  the view, the disc leaks, the glass and water transmission, the observation-deck dose.
