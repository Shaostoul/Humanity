# The fleet as a train: the standard ring, the disc locomotive, still homes, the jump, build pace and food by sunlight (2026-12-18)

Why this exists: the operator's six messages of 2026-12-18. He starts from the band roof's research
([2026-12-18-band-roof-forms](../2026-12-18-band-roof-forms/README.md)) and moves on to discs that
are spaceships, build the rings and pull them like a train. Their ends are still homes, a hub and
the jump module, and the fleet builds one ring a leg and grows food by sunlight. His words are
quoted in full in
[the master plan, section 3.22](../../../design/mothership-master-plan.md#322-the-fleet-as-a-train-standard-rings-disc-locomotives-still-homes-and-the-jump-2026-12-18),
which is the design. This note is its arithmetic.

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
  fibre's own precursor was not costed while the resin was. Ring D is 22,600 TWh, not 14,700.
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
| `ends.js` | how much shield every line out of a floor crosses, with and without the closures at the ends |
| `sunlight.js` | the star's light for crops, the collector, the beam down the axis, heat, the sunline, collector or lamps |
| `build-pace.js` | materials and energy per ring, the fibre's precursor, the throughput one ring a leg needs, the leg, the jump's charge, combat's share |
| `still-homes.js` | the dose behind still homes' windows, the window kinds, the trip from a ring, weightlessness |
| `max-radius.js` | the largest ring each material allows, the hull materials under a permanent load, stronger fibres, and what a bigger ring costs |
| `shield-depth.js` | how strong space radiation is near a star and between stars, what each depth of shield costs a ring, and the dose on a floor for three designs (section 12) |

Marks: **(S)** a source, listed at the end; **(D)** derived by these scripts or the scripts they
reuse; **(J)** a judgement, to be replaced by a source when one is found. Everything not marked
comes from the master plan or the generator's data (`data/ship/gen_rules.ron`).

Shared assumptions: the 1,000,000-home band's cross-section, unchanged from 3.20 and 3.21. That is
a 5 m deck, 13 m underside, a 2 m floor zone and the hull, with 10 t/m2 of water outside it, under
a clear roof holding only air. Gravity is 1 g. Homes sit on the grid of
`colony-any-size.js`: `floor(floor(2 pi R / 142) * 4 * floor((L - 6) / 48) * 2 * 0.94)`.

## 1. The standard ring

Walls are pressure walls only (0.3 t/m2): in a train, the collars and the end discs' faces shield
them (section 2). The hull is sized by t = qR / (sigma - rho g R) at the hull load of 140 kPa (the
floor, the shield and the roof, the roof's ties holding the air), at the working stresses in
`gen_rules.ron`. (D)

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
  itself at 7,765 m. Other materials can, at a price (section 11): maraging T-250 needs 25.79 t/m2
  there, aramid 3.72 and basalt 29 to 172 at the stresses they may carry for life. Carbon composite
  needs 1.47.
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
of the big radius: the carbon hull is 9% of the ring's mass but about 98% of its energy
(section 8), and per home it is 3.3 times B's. The cheaper alternative is B (2,465 m), at about a
third of the energy a home (71 GWh against 225), with a faster spin and a disc a third the size.

## 2. The train and its discs

Rings sit on a still spine through hub stations: an 80 m gap between rings (a 60 m hub and two 10 m
bearing gaps, as `colony-module.js`). A still collar of 10 t/m2 water, 200 m wide, covers each gap
15 m outside the shield, reaching 60 m over each ring. At each end a still disc of clear water
stands 30 m off the end ring; its face reaches past its rim to a skirt over the end ring. (D,
`train.js`)

**The disc** (D): its own rim is 7,650 m in radius, 49 m inside the roof's crown, so the yard can
build a ring round it (below). Its face reaches on to 7,820 m: a still annulus of clear water from
the rim to the skirt, 82.6 Mt (the closure, below). A solid centre 1,500 m in radius (J) holds
machinery; the other 96% of its face is clear water. The disc weighs 2.21 Gt: 1.92 Gt of water plus
a 15% frame (J). A collar weighs 98.2 Mt, a skirt (120 m along the axis) 58.9 Mt.

**The ends, closed** (D, `ends.js`). As first written, the disc's rim (7,650 m) and its skirt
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
  under 10 t/m2. So collars are 200 m wide, 39 Mt more each.

| Train | Homes | Length | Mass | Shield, m2 a m2 of floor | Discs' share of the mass |
|---|---|---|---|---|---|
| 2 rings | 201,190 | 4.0 km | 7.5 Gt | 3.22 | 58.6% |
| 10 rings | 1,005,950 | 19.7 km | 20.0 Gt | 1.53 | 22.1% |
| 20 rings | 2,011,900 | 39.3 km | 35.5 Gt | 1.32 | 12.4% |
| For comparison: today's two 9,318 m rings with the same discs | 1,000,790 | | 19.1 Gt | 1.45 | |
| A lone drum (3.20.4) / a lone band (3.21.7) | | | | 1.84 / 2.18 | |

So ten narrow rings shield about as well as two wide ones (1.53 against 1.45, 5% more skin and
mass), and better than any lone ring. A train of two is shield-heavy: a small train is mostly disc.

**Spin balance** (D): a ring's angular momentum is 3.07e18 kg m2/s. Rings spin in counter-turning
pairs, and the spine carries the torque between them, so the two of a pair need not be neighbours.
Spinning a ring up in 30 days puts 1.19e12 N m through the spine. A spine tube 150 m in radius
needs an 84 mm carbon wall for that (123 t a metre), 28 mm if the spin-up takes 90 days. **A new
ring must spin up against a partner that is also new**, or it would brake a spinning ring. So the
yard's unit is a pair: the first ring of a pair is fitted out still and weightless, and the two spin
up together.

**The yard, like a tunnel-boring machine** (D): a tunnel-boring machine builds the tunnel's lining
ring by ring inside its tail skin and pushes off it. The disc builds its ring the same way, slice
by slice round its own rim, behind its face and inside its skirt, each slice a 48 m bay matching the
hull's hoop ribs (39 slices a ring). Then it jacks itself forward along the spine. It moves 1,958 m
a ring; jacked at 1e-5 g that takes 2.5 hours, the jacks peaking near 95 MW, and the train recoils
217 m. No propellant is spent: the push is against the train.

## 3. Thrust: a finding about 3.14

Master plan 3.14 allows a routine push of 0.02 g and a cap of 0.05 g. At these masses no drive can
give that (D; jet power, before the drive's losses):

| Push | 10-ring train, 20.0 Gt: electric drive at 30 km/s | Chemical, 4.4 km/s | Each ring's bearing carries |
|---|---|---|---|
| 0.02 g (3.14's routine) | 58,800 TW, 131,000 t/s of propellant | 8,620 TW, 891,000 t/s | 29 million t-force |
| 0.001 g | 2,940 TW | 431 TW | 1.46 million t-force |
| 1e-5 g | 29.4 TW, 65.3 t/s | 4.31 TW, 445 t/s | 14,600 t-force |
| 1e-6 g | 2.94 TW, 6.53 t/s | 0.43 TW, 44.5 t/s | 1,460 t-force |

Even Drum 1 alone (about 109 Mt) at 0.02 g needs 321 TW of electric drive (714 t/s) or 47.1 TW
chemical (4,870 t/s). For scale, the world used 30,856 TWh of electricity in 2024, 3.5 TW on
average (S). A 10 m/s change of the 10-ring train costs 6.66 Mt of propellant and 832 TWh of jet
energy at 30 km/s, or 45.4 Mt and 122 TWh at 4.4 km/s.

**What the fleet can power** (D). The fleet's largest plant is the yard: 2.58 TW on average to
build ring D in a one-year leg (section 8). Borrowed while the yard idles, at 30 km/s with 60% of
the power reaching the jet (J):
- **the 10-ring train:** 5.3e-7 g, 3.44 t/s of propellant (about 297,000 t a day); each ring's
  bearing carries 767 t-force; a 10 m/s change takes 22 days;
- **a colony module of two rings:** 1.4e-6 g; a 10 m/s change takes 8.5 days;
- **1e-5 g** would need 29.4 TW of jet power, 49 TW from the bus: 19 times the yard;
- **chemical at 1e-6 g** burns 44.5 t/s, 3.8 Mt of water a day, and splitting it takes 0.98 TW.

**So:** the drive's data row is its power (at most the yard's) and its exhaust speed, and the push
follows from the train's mass. The train travels by jumping and otherwise sits in natural orbits.
The lean at 5e-7 g is 0.00003 degrees, nothing anyone could notice. 3.14's 0.02 g and 0.05 g stay as
the caps the floors are built to, never as pushes. Turning the whole train once a year as a body
(to keep its axis on the star) needs 2.90e14 N m s, 1,235 t of propellant at the disc rims (the
rings as a shell with their radius counted, the discs at the ends; the first version took a thin
rod and gave 534 t). Each ring's 6.12e11 N m of gyroscopic torque while tracking goes through the
spine to its counter-turning partner. (D)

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

**The heat must be carried across the shield.** Heated from the floor's side, which is "up" in the
spin's gravity, still water layers stably and only conducts. 111 W/m2 across 10 m of it would need
1,855 K of difference. So the shield water is pumped, or a coolant loop runs through it: with a
10 K rise, about 246 t of water a second a ring. (D) The reactors keep their own hot radiators on
the discs and hubs.

## 6. Still homes and the hub

The open sky gives 77 uSv an hour from the whole sky, 38 from half: 0.67 Sv a year (S, MSL's RAD,
1.84 mSv a day). A home may add 1 mSv a year, the public limit (S, ICRP 103), on top of its walls'.
(D below; a window's solid angle exact, from its centre's normal)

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
| 1 ly for the 10-ring train (20.0 Gt) in 7 days at 20 GW | 0.168 | 0.08 Wh |
| in 3 days at 50 GW | 0.180 | 0.09 Wh |
| in 1 day at 100 GW | 0.120 | 0.06 Wh |

With c alone, short drone jumps are nearly free; the opening term is the drone lane's lever. An
aborted 3.4 TWh charge dumped into both discs' water warms it 0.8 K.

**The leg** (D, from S): Reylé and others count 339 star systems within 10 parsecs. Taken as a
random scatter, neighbours are on average about 4.2 light-years apart, so at the starting reach of
1 light-year a leg is about 5 jumps.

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

The precursor also passes 0.53 kg of nitrogen a kg of fibre: 49 Mt a ring, eight times the
nitrogen in the ring's air. Most leaves the furnaces as gases that could be captured and returned
(J, not costed); question 22 asks where the fleet's nitrogen comes from.

**One ring D** (D, energy per kg below):

| Part | Mass | Energy | Share |
|---|---|---|---|
| shield water, from ice (0.2 kWh/kg, D) | 919 Mt | 184 TWh | 0.8% |
| soil, homes and the rest (0.05, J) | 238 Mt | 12 TWh | 0.1% |
| steel deck plate (2.0, J; the carbonyl reaction's own heat 0.87, S) | 126 Mt | 252 TWh | 1.1% |
| hull fibre, 69.2% of the hull (148 kWh/kg on site, S) | 93 Mt | 13,832 TWh | 61.1% |
| the fibre's precursor (70.7 kWh a kg of fibre, D) | (in the fibre) | 6,612 TWh | 29.2% |
| hull resin, 30.8% (40, J; olefins from CO2 and water 30 to 33, D from S) | 42 Mt | 1,662 TWh | 7.3% |
| roof and edge walls (2.0, J) | 30 Mt | 60 TWh | 0.3% |
| oxygen for the air (6.0, J) | 2 Mt | 11 TWh | 0.05% |
| **in all** | **1,450 Mt** | **22,624 TWh, 225 GWh a home** | |

Without the precursor (E F29's figure alone): 16,012 TWh, 159 GWh a home. The first version took
the fibre as 60% of the hull by mass and left the precursor out: 14,666 TWh. With the water baked
out of clay-bearing rock (2.0 to 3.8 kWh/kg, derived in B's table) instead of melted from ice:
25,106 TWh. The same arithmetic gives ring C 112,262 TWh (the same per home), B 3,535 TWh (71 GWh a
home) and A, steel, 106 TWh (13 GWh a home). **The carbon hull is the ring's cost**: a cheaper
fibre route or a smaller radius are the levers. An end disc with its closure is 1.92 Gt of water
and a 288 Mt steel frame: about 961 TWh, a 24th of a ring (D; the first version, leaving out the
frame's steel, said a fortieth).

**One ring D a leg, against Earth** (D; the world's steel 1,882.6 Mt in 2024, S; the world's
material use 106 Gt a year, S):

| Leg | Material a day | Against the world | Power on average (without the precursor) | Collector at 1 AU, a quarter of the light turned to work (J) |
|---|---|---|---|---|
| 90 days | 16.1 Mt | 3.1 times its steel; 5.6% of all it uses | 10.5 TW (7.4) | 30,784 km2 (99.0 km radius) |
| 365 days | 4.0 Mt | 0.8 times its steel; 1.4% | 2.58 TW (1.83), about three quarters of the world's electricity | 7,591 km2 (49.2 km) |
| 5 years | 0.8 Mt | 0.2 times; 0.3% | 0.52 TW (0.37) | 1,517 km2 (22.0 km) |
| 10 years | 0.4 Mt | 0.1 times; 0.1% | 0.26 TW (0.18) | 759 km2 (15.5 km) |

A home of ring D is 14,413 t of material. The industrial countries keep 335 t of built stock a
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

By mass combat is tiny: a million one-tonne missiles a leg is 0.07% of a ring. It competes for the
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
the hull outweighs the 10 t/m2 shield it carries, doubling the shell (D, under a permanent load):

| Material | Band in a train (140 kPa) | Drum (238 kPa, 3.20.3's load) |
|---|---|---|
| basalt | 3.5 to 4.8 km | 2.5 to 3.4 km |
| aramid | 15.5 km | 11.0 km |
| carbon T700S | 34.3 km | 24.3 km |
| carbon T1100G | 46.8 km | 33.1 km |
| carbon T1200, estimate | 53.4 km | 37.8 km |
| nanotube what-if | 65.5 km | 46.3 km |

**Which hull at 7,765 m** (D; the hull 20 m under the floor, 91.9 km2 of it, at 140 kPa; energy
with each fibre's own making):

| Hull | Working stress for life | Hull | Mass a ring | Energy a ring | Nitrogen |
|---|---|---|---|---|---|
| carbon T1100G | 1,730 MPa | 1.05 t/m2 | 97 Mt | 15,800 TWh (J: T700S's energy a kg) | through the precursor |
| carbon T700S | 1,275 | 1.47 | 135 Mt | 22,100 TWh | 49 Mt through the precursor |
| aramid | 497 | 3.72 | 341 Mt | 20,000 to 26,200 TWh (fibre 69 to 97 kWh/kg, J) | 26 Mt locked in the fibre |
| basalt | 170 to 236 | 172 to 29 | 15.8 to 2.6 Gt | 197,000 to 32,600 TWh (fibre 4 to 5 kWh/kg, J) | none |
| maraging T-250 | 952 | 25.8 | 2.37 Gt | about 4,700 TWh (J, as steel) | none |
| Ti-6Al-4V | 448 | 45.6 | 4.19 Gt | 71,000 to 138,000 TWh (FFC, S via E F27) | none |

The rest of ring D (floor, shield, roof, air) is 1,321 Mt.
- **Aramid:** under its 30% limit the hull weighs 2.5 times carbon's, its energy is no lower on
  the evidence found (one database estimate, 250 to 350 MJ/kg, scaled from a maker's carbon figure,
  J), and 12% of the fibre itself is nitrogen. No gain.
- **Basalt:** melted from rock at about 1,500 C (S, Fořt and others) with no nitrogen, which is its
  appeal. But at the only stress-rupture figures found, its hull at this radius weighs 2 to 12 times
  the rest of the ring. Out for a permanent hoop; its energy a kg (4 to 5 kWh, J; one figure seen
  only in search summaries) cannot make up for that mass.
- **Maraging steel:** the cheapest energy here, but its hull would weigh 1.8 times the rest of the
  ring, its molybdenum would need about 10,000 Gt of asteroid metal mined a ring (E F24: about
  4,200 t of metal a tonne of alloy), and every 18Ni grade cracks under stress in humid air (E F6).
- **Recommended: carbon.** T700S today; T1100G as the 2030 hull. Basalt and aramid stay in the
  generator's table for parts that carry no permanent load.

**A note on the loads.** The orchestrator's two carbon curves re-derive to within rounding:
2.5, 5.3, 10.4, 22.5 and 62.6 t/m2 of hull at 7.8, 15, 25, 40 and 60 km for a drum, and 1.5, 3.1,
6.1, 13.2 and 36.9 for the lighter case. The lighter curve is the right one for the train's band,
but for another reason than "shield on discs". The band keeps its shield on the hull, while its air
leaves the hull's hoop through the roof's ties: 140 kPa is the floor, the shield and the roof. A
drum with its shield moved off the ring happens to carry the same 140 kPa, from the air and the
floor.

**What a bigger ring costs.** Rings 1,878 m wide with a T700S hull (D):

| Radius | Homes | Hull | Mass | Energy | A home | Ring D's energy times | A turn | A 10 m/s lift to the axis | Each disc's water |
|---|---|---|---|---|---|---|---|---|---|
| 2.5 km | 31,967 | 0.44 t/m2 | 0.43 Gt | 2,270 TWh | 71 GWh | 0.1 | 1.7 min | 4 min | 0.2 Gt |
| 7.8 km | 100,595 | 1.47 | 1.46 | 22,629 | 225 | 1.0 | 2.9 | 13 | 1.8 |
| 15 km | 194,444 | 3.14 | 3.10 | 92,021 | 473 | 4.1 | 4.1 | 25 | 7.0 |
| 25 km | 324,367 | 6.12 | 6.05 | 297,540 | 917 | 13.1 | 5.3 | 42 | 19.5 |
| 40 km | 518,812 | 13.19 | 13.0 | 1,021,747 | 1,969 | 45 | 6.7 | 67 | 50.0 |
| 60 km | 778,365 | 36.73 | 36.2 | 4,261,820 | 5,475 | 188 | 8.2 | 100 | 112.7 |

The 7.8 km row matches section 8's ring D to 0.02%; the difference is the hull's radius, taken
20 m out here. The rim moves at 276 m/s at 7.8 km, 495 m/s at 25 km and 767 m/s at 60 km.

**The radius is a trade.** The energy a home climbs with the radius, because the hull does: 225 GWh
at 7.8 km, 473 at 15, 917 at 25. So whatever size the yard is, a bigger radius gives fewer homes for
the same work. For ring D's energy a 15 km ring could be 462 m wide (9 row pairs, 44,871 homes), and
a 25 km ring 143 m (2 row pairs, 16,634 homes). A bigger radius buys a slower spin and a grander sky
and costs homes for the work. The reasons for 7,765 m are 1.10's (the ring the player's home stands
on, "so it looks as grand as possible") and the gentle spin, not a limit. (The first version said
7.8 km is the largest radius at which a ring a leg is still a city. That was circular, since the
yard had been sized to build ring D in a leg, and it scaled the homes linearly, about 48,000 and
25,000. Both are withdrawn.)

**The 2030 fibre.** T1100G is a production fibre (S, Toray). At 7.8 km it thins the hull from 1.47
to 1.05 t/m2 and cuts ring D's energy about 28%, to 16,318 TWh (162 GWh a home). That assumes a
kilogram of it takes the same energy to make as T700S (J: its energy was not found). Ring D's energy
would then build a ring 2,605 m wide, 54 row pairs, 139,285 homes. It is recommended as a new hull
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
dose is on a floor near a star, at the solar minimum. Lines through floors (about 4.7 t/m2 of soil,
deck, roof and hull) are counted first as water, then at three times, because soil and steel
shield less per tonne than water does.

| Design | Ring D | 10-ring train | Push on the yard's 2.58 TW | A year on a floor near a star |
|---|---|---|---|---|
| A. as decided: 10 t/m2 of water on rings, discs and collars | 1,456 Mt, 22,600 TWh | 19.9 Gt | 5.3e-7 g | 1 to 2 mSv |
| B. bare rings; discs and collars keep 10 t/m2 | 442 Mt, 6,960 TWh | 9.7 Gt | 1.1e-6 g | 27 to 107 mSv |
| C. storm-proof only: bare rings; discs and collars with 20 cm of water | 442 Mt, 6,960 TWh | 5.1 Gt | 2.1e-6 g | 154 to 280 mSv |

- Between the stars every figure in the last column rises, by up to about twice or more. C rises
  most, because most of its dose comes in through the train's ends.
- **A bare ring costs 31% of a shielded one** (6,960 TWh against 22,600), because the fibre for the
  thick hull, not the water, is what the energy buys. A year's leg would ask the yard for 0.79 TW
  instead of 2.58. The discs are built once a train, not once a leg, so keeping their water (B)
  costs the build pace nothing.
- **The floors stop solar storms in every design.** Every line through a floor crosses about 4.7
  t/m2, against a shelter's 0.1 to 0.2. Only the lines out of the train's ends need the discs, and
  C's 20 cm is enough for a storm.
- **The shield water has other jobs.** It is the heat buffer (master plan 3.18.4), the water reserve
  and the fire mains (3.18), and where an aborted jump's charge is dumped (section 7). In B the
  discs still hold 3.8 Gt of it; in C a tank would have to take those jobs.
- **Crops do not care:** a grape vine's lethal dose for half the plants is 30 Gy (S, Scientific
  Reports 2023) and durum wheat seed's about 290 Gy (S, Open Agriculture 2020), hundreds of years of
  even the worst case. Livestock do not respawn, and that is a question for the operator.

## 13. Not settled here

- The disc's frame and machinery at 15% of its water, and its solid centre's 1,500 m radius, are
  judgements; the disc needs its own structural pass, and so does the closure's annulus (82.6 Mt of
  water hung off the disc's rim).
- The collars and skirts stand 15 m outside spinning shields, a small version of the failure mode
  Kalpana One warns of (a still shield passing a spinning hull). Their clearance and stiffness need
  a pass; a smaller standoff would let the collars be narrower.
- The precursor's 70.7 kWh a kg of fibre rests on two judgements (PAN's yield, ammoxidation's
  selectivity) and B F25's figures. The fibre and its precursor are 90% of a ring's energy, so a
  cheaper fibre route would change the verdicts most.
- The stress-rupture limits for aramid (read only in a search summary) and basalt (bars for concrete,
  not a dry hull), and the fibre energies of both, are the comparison's weak points.
- The drive's 60% efficiency, the lifts' number and the knife-edge covers are judgements.
- The leg's length in the game is the operator's (realistic and simplified modes); the table in
  section 8 is what each length asks of the yard.
- The dose behind floors of soil and steel (section 12 brackets it between water and three times
  water) and the dose between the stars (Mewaldt 2005 used the lowest interstellar spectrum of its
  day; Voyager 1 has measured it since, Cummings and others 2016) both need a transport-code pass.

## Sources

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
  its recipes against asteroid metal, F27 titanium, F29 carbon fibre at 148 kWh/kg, F30 basalt).
- The drum-limits finding, [2026-11-07-drum-limits.md](../../findings/2026-11-07-drum-limits.md)
  (F4 aramid, F5 T700S, its fibre at 1.80 g/cm3).
- The band-roof research, [2026-12-18-band-roof-forms](../2026-12-18-band-roof-forms/README.md):
  the view, the disc leaks, the glass and water transmission, the observation-deck dose.
