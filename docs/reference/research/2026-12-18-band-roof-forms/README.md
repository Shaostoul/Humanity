# The band's roof: vaults, domes, one tube, opaque, or vaults with the shield at the ends (2026-12-18)

Why this exists: the operator, 2026-12-18, looking at the 1,000,000-home band's glass roof in the
game: "Why the arched roofs at all? Is that how we'd probably do it?" A challenger agent compared
the roof forms against the plan in
[the master plan, section 3.21](../../../design/mothership-master-plan.md) and its research in
[the ship sizing scan](../2026-12-15-ship-sizing/README.md). Read only; nothing in the plan or the
generator was changed by this note. The scripts beside it are the agent's own arithmetic (run with
`node <file>.js`).

Checked by the orchestrator the same day: the vault radius (88.8 m) and pull (9.0 MN/m), the dome
radius over a 142.8 m block at the same rise (159.6 m, 1.80 times the vault's), the spinning disc's
centre tension from a 10 t/m2 shield (314 MN/m), the floor (455 km2), the roof's water (5.27 Gt)
against the discs' (3.79 Gt), and the drum's shielded area (833 km2) all came out the same.

## The verdict: keep the vaults, move the shield

- **The ribbed glass vault is the right way to hold the air.** A circular arch is the exact shape
  for a uniform pressure, so the ribs work in pure tension, as NASA SP-413's glass on ribs did.
- **The mistake is loading the vault with the 10 t/m2 water shield.** Put the shield on two
  unpressurised discs, one over each open end of the band. The roof then becomes clear glass, is
  always in tension, and weighs far less.

Why the roof need not be shielded, by the plan's own reasoning (3.21.4): the roof needs a shield
only against rays that come through the open ends. A ray that crosses the far side of the ring has
already met that side's hull shield. Discs over the ends stop every ray that would escape that way,
so the roof needs no shield at all. With the plan's ray model plus a disc plane (derived): discs
spinning with the ring leak nothing; still discs 50 m off the band's edge let through 0.3% of the
radiation reaching the floor, 10 m off 0.01 to 0.06%; a 500 m hole for the hub 0.1 to 0.3%.

## What the plan has wrong or understates

- **"Water nearly cancels the air" holds only on average across the span.** In normal service the
  net load per m2 of floor runs from 3.8 kPa toward the axis at the crown to 62.5 kPa toward the
  floor at the gutters (derived from the plan's 97.5 kPa and 53.5 degrees), so a circular rib bends
  all the time. After an air leak each rib becomes a compression arch carrying the water: pinned
  arch buckling, q = (pi^2/alpha^2 - 1) EI/R^3 (Timoshenko and Gere 1961, Art. 7.5, not opened:
  check it), needs EI of about 41 GN m2 per rib at a safety factor of 3, about 0.1 to 0.2 t of
  carbon per m2 of floor against 13 kg for ribs sized for tension only.
- **The roof's mass is understated.** `data/ship/gen_rules.ron` judges it at 0.3 t per m2 of floor,
  leaving out the buckling-sized ribs and the gutter beams (14.5 MN/m over 21 m spans, a bending
  moment of about 530 MN m). With water on the roof, 0.4 to 0.6 t is likelier.
- **One sentence in 3.21.3 says the opposite of what is built.** "The vaults run along the ring,
  9.3 km each": the 9.3 km vaults run along the axis, across the band, and span around the ring,
  which is what `crates/humanity-ship/src/ship_gen/parts.rs` builds.
- **The sizing script's random numbers lose precision** (seed times 1103515245 passes 2^53). Rerun
  with `Math.random` it gives 53/56/64% and 51/54/65%, within 2 points of the plan: harmless.
- Everything else tested checks out: 9.0 MN/m, 18.1 MN, 200/11 kg, 31,000/3,646/34,621 t-force,
  1.16, 55 m, 43.3/78.4 kPa, 255/43 kPa.

## The comparison (per ring, derived unless marked)

| Option | Rib pull | Supports | Shield, and the hull's hoop load | Load flips if the air is lost | View | Roof mass, t per m2 of floor |
|---|---|---|---|---|---|---|
| (a) 142.8 m vaults with water (the plan) | 9.0 MN/m | 152,000 columns at 31,000 t-force | 5.3 Gt on the roof; 255 kPa | yes, arch buckling | blue, cell walls limit it | about 12 |
| (b) cushions 142.8 by 48 m, ties where paths cross | 16.2 MN/m in total at the same 36 m rise | 66,000 ties at 70,800 t plus 870 MN valley cables | the same | yes | the same | about 12 |
| (c) one tube | 472 MN/m (the plan's row) | the edges | 1.57 m2 of skin per m2 of floor | no | about 3 km of air | about 16 |
| (d) opaque roof, lamps | any | any | on the roof or in discs | only if on the roof | none | about 0.05 plus the shield |
| (e) (a) in clear glass, the shield in end discs | 9.0 MN/m | 152,000 columns, always in tension | 3.8 Gt in the discs; about 142 kPa | no (the roof weighs about 3 kPa) | clear, true colour; the ends dark | about 0.3 (plus 8.3 in the discs) |

- **(b) is a trade, not an improvement.** With glass between ribs, the total rib material is pR
  either way (pR/2 in each of two directions; Roylance): halving the stress helps only a uniform
  skin, and panes between ribs are not one. At the same rise, a sphere through the corners of a
  142.8 m square has a 160 m radius, so 1.8 times the rib material. (a) already keeps columns off
  homes. ETFE cannot be the skin: 1 atm is 340 to 400 times its 250 to 300 Pa (Architen). The pane
  grid, and so the seal length, is unchanged.
- **(c) is ruled out.** A full tube 9.3 km across cannot fit inside a 7.77 km radius, and a half
  tube holds about 3 km of air on average, throwing away the roof's 57-fold air saving.
- **(d) is what habitat studies do once light comes from lamps.** Kalpana One: "an opaque strong
  material ... should be used for most of the hull"; Lewis One abandoned natural light; SP-413's
  chevrons pass light but give no view. The plan already grows crops under lamps and says the glass
  is for the view. It wins on seals: one bonded skin instead of 1.32 million km of pane joints per
  layer. It beats (e) only if the view of the far side is given up.
- **(e) is the drum's shielding without the drum's air.** It shields 833 km2, as the drum does,
  instead of the band's 989 km2. Spinning discs carry their own spin load in tension, 314 MN/m at
  the centre (the standard rotating disc solution), about 0.25 m of carbon tapering toward the rim,
  roughly 73 Mt for the pair. The ring stays stable in spin (1.32, the plan's own flat-cap case).
  The cost: the discs hide cold space from the roof, so the roof can no longer be the radiator
  (3.21.6); the discs' outer faces can take that job.

**Seals, failures and upkeep.** Every glazed option uses the same 0.5 by 2 m panes: 2.9 m of joint
per m2 of floor per pressure layer, 1.32 million km per ring. On top of that (a) has a skin facing
vacuum over the water, where a leak boils shield water away; cells 10 m deep whose walls narrow the
view to 11 degrees either side of straight up at a 2 m cell spacing; and a roof that, with the air
gone, still carries 10 t/m2 of water in compression. In (e) a broken pane falls back on its twin,
and a hole in a disc loses no air.

## What to build, and the operator's choice

Build (e): keep the vault geometry, ribs, mullions and gutter rails exactly as planned, so the
generator's vault code does not change; make the glass clear; add an end-disc shield beside
`Shield::OnRing`. The one choice that is the operator's: dark discs at the ends instead of open
space. The plan already describes "the dark through the open ends", so the look barely changes.
If the water must stay on the roof, shorten the span to 48 m over the ring paths (a row already in
the plan's own table): 3.0 MN/m, 1/27 of the buckling stiffness and 38 m of air on average, at the
cost of columns in the streets the homes face.

## Follow-up: keeping the view of space and planets (2026-12-18)

The operator on (e): "I like the clear true color roof for the view of space and planets and what
not. However the discs would block the view of the planets and space with the thin clear roof." The
same agent then worked out what the floor sees and how to keep a view through the ends (scripts
`view.js`, `pair.js`, `gap.js`, `hole2.js`). The orchestrator re-derived the angles (59 and 73
degrees), the 2.9 minute turn at 0.34 rpm and the water's transmission through 10 m (91% blue, 57%
green, 3% red), and confirmed from the master plan that rings come in counter-spinning pairs about
a still hub.

**What the floor sees** (derived, the sizing script's geometry with a proper random generator):
- Middle of the band: 51% of the sky is space through the ends, 49% the far side. The space lies
  along the axis each way, from 0.8 degrees (the edge wall) up to 73; looking round the ring there
  is only far side. 100 m from an edge: 65% space, the near end from 33 to 89.6 degrees, the far end
  from 0.4 to 59.
- **The 1,000,000 module is two bands end to end about a still hub,** so each band's inner end
  looks into its twin, turning the other way. Only the two outer ends need discs, plus a collar over
  the gap between the rings (without it the gap leaks 0.15 to 0.5% of the floor's dose). That halves
  the disc mass of the first report, to about 1.9 Gt a ring.
- The plan's (a) fixes no water-cell size. Walls on the 2 m ribs stand across the spin direction,
  so every line of sight toward the ends crosses them: opaque, they hide space from mid-band
  entirely; clear, the light crosses 10/sin(elevation) of water, 29 m at 20 degrees up.
- **The vaults' direction matters for the view, in (a) and (e) alike.** Running along the axis, a
  view toward the ends meets the glass at a grazing angle: four uncoated panes pass 75% straight
  on, 50% at 30 degrees up, 24% at 20 and 2% at 10 (derived). Vaults running round the ring would
  turn a flank to each end, at no more than 37 degrees off straight on, about 74%. So the
  operator's earlier sense that the glass is turned the wrong way is right for the view; the cost
  is columns in the streets the homes face.

**A see-through shield disc.**
- Held still (the winner): no spin load; the water needs only a skin against its vapour (about
  2.3 kPa at 20 C) and gentle manoeuvres; it mounts on the hub or the locomotive. A 10 to 50 m gap
  leaks 0.01 to 0.3%. Left alone it settles near 210 to 235 K and freezes (it sees the band 68%,
  the far disc 32%); a low-emissivity outer face keeps it near 0 to 10 C, the two discs radiating
  about 28 GW, the lamps' whole heat (the emissivity of 0.2 is the agent's estimate, unsourced).
  Near a star it soaks up sunlight's infrared, so it needs cooling or a shade.
- Spinning with the ring: the water's 38 MPa at the rim needs cells about 10 m deep (concentric
  walls, reflecting 0.7% each at 45 degrees, 8% at 70), and the disc's spin load (314 MN/m at the
  centre) needs carbon threaded across the view, glass being about 48 times too weak: lines across
  the sky.
- Tint: 10 m of water passes 91% of blue, 57% of green, 3% of red (Pope and Fry). Ice is very
  similar but cracks and bubbles scatter, so keep it liquid. The path is 10/cos(elevation): 10.6 m
  at 20 degrees, 20 m at 60, so the low views are clearer than through the plan's water roof. Roof
  and disc together at 30 degrees up pass about 40% of blue, 23% of green, 1% of red: red stars and
  Mars-like planets look dim.

**A hole in the disc** (share of the floor's sky dose at mid-band, derived): 250 m radius 0.04%,
500 m 0.16%, 1 km 0.64%, 2 km 2.6%. The open upper sky is worth about 0.33 Sv a year (half of MSL's
1.8 mSv a day), so a 500 m hole adds about 0.5 mSv a year and a 1 km hole about 2 mSv, against the
public limit of 1 mSv. A 500 m hole shows a true-colour circle 6.4 degrees across at the axis point.

**Observation decks:** behind a bare window about 75 uSv an hour with the whole sky open, 38 with
half (from MSL); a year's public limit is 26 hours at a half-sky window, an hour a week about
2 mSv. On the discs' outer faces, the hub and the locomotive, all still, so weightless, with any
view including the planet below; shutters for solar storms, as the Cupola has.

**Screens** are honest as labelled camera or telescope feeds and a fudge as windows: one flat image
cannot be right for a floor 9.3 km wide (the disc's centre is 59 degrees up from mid-band, about 89
from 100 m off the edge), so a starfield on it would be off by up to about 30 degrees and would not
shift as you walk. NASA's X-59 flies a camera-fed monitor in place of its forward window.

**The recommendation:** the clear roof holding only air; still discs of liquid water at the two
outer ends, clear, unspun and with no cell walls; observation decks with bare windows for true
colour; screens only as labelled feeds. From mid-floor: the far side's homes overhead in true
colour; toward the twin ring, that ring turning the other way; the other way, a deep-blue starfield
from the horizon up to 73 degrees, wheeling once every 2.9 minutes round a still point 59 degrees
up, with a planet there if the spin axis points at it.

Follow-up sources: [Pope and Fry 1997](https://omlc.org/spectra/water/abs/pope97.html);
[Warren 2019, ice optics](https://doi.org/10.1098/rsta.2018.0161);
[JPL, 1.8 mSv a day](https://www.jpl.nasa.gov/news/data-from-nasa-rovers-voyage-to-mars-aids-planning/);
[ICRP 103](https://icrp.org/docs/icrp_publication_103-annals_of_the_icrp_37(2-4)-free_extract.pdf);
[ESA Cupola](https://www.esa.int/Science_Exploration/Human_and_Robotic_Exploration/Node-3_Cupola/Cupola);
[NASA X-59 virtual window](https://www.nasa.gov/aeronautics/testing-of-x-59-virtual-forward-window-successful/).

Status: put to the operator 2026-12-18; his answer goes here and into 3.21.

## Follow-up: the ribs, larger panes and the view toward the ends (2026-12-20)

The operator, under the band roof at night: "Can we make the railings dark or something? While
they're bright they make it almost impossible to see outside the roofs." Then: "Do they have to be
2m spacing or is there a way to have larger windows?" The script is `rib-view.js`, for the steel
ship's vaults (225 m span, 36 m rise, 194 m radius, 39 MN a rib every 2 m, data/ship/gen_rules.ron).
The design is the master plan's 3.21.3 note of 2026-12-20 and 1.19.

- **What the ribs hide** (D). A line of sight leaving the glass at an angle a clears the next member
  only if tan(a) exceeds the member's height (plus the 6 cm stand-off) over the clear gap; looking
  toward an end, a line crosses a vault that runs along the axis at no more than its elevation.
  - The I section drawn (0.4 m wide, 0.9 m deep): 20% hidden straight through, 65% at 45 degrees,
    and nothing toward the ends below 31 degrees.
  - A round S690QL bar carrying the same 39 MN at 355 MPa, 37 cm: 19% straight through, and for a
    line crossing the bars 26% at 45 degrees and 37% at 30; the ends show from 11 degrees. A
    maraging T-250 bar at 952 MPa, 23 cm: 11% straight through, from 7 degrees. S690QL bars every
    4 m, 53 cm: 13%, from 8 degrees. (Corrected 2026-12-20: these lines said 19% at any angle and
    the ends from 15, 9 and 10 degrees, because `rib-view.js` sized a round bar as a square. A
    round bar hides only its own share along the bars' way; across them it hides
    d / (pitch sin a), and none passes below asin(d / pitch). See the next follow-up.)
  - The glass itself, four uncoated panes (Fresnel, n 1.46, as `view.js`): 75% straight on, 69% at
    45 degrees up, 50% at 30, 24% at 20, 11% at 15, 2% at 10. So below about 15 to 20 degrees the
    glass, not the ribs, ends the view.
- **Why a bar can be slim** (D): with the air in, the panes' 100 to 180 kg/m2 weigh 1 to 2 kPa under
  1 g against the air's 101.3 kPa, so every rib is in tension. With the air out the roof stands as
  arches: the panes push each 2 m strip of arch with 0.38 to 0.68 MN, and a 37 cm bar as a 240 m
  arch buckles near 0.55 MN (Euler, a quarter of the arc as its length, J). Hence a deep arch every
  21 m over the columns (J).
- **Larger panes** (D): two pressure panes, each 4 to 8% as thick as its span (master plan 3.21.3,
  F16), glass 2,500 kg/m3 at 2.0 kWh/kg, the roof 1.16 m2 a m2 of floor, a home's share 2,249 m2 of
  floor, 21,108 t and 30.8 GWh (the steel ship with one disc), and the hull adding a tonne for each
  tonne on the rim (1.14). Panes 1 m: +522 to 1,043 t a home (+2.5 to 4.9%), +1.0 to 2.1 GWh (+3.4
  to 6.8%). 2 m: +1,565 to 3,130 t (+7.4 to 14.8%), +3.1 to 6.3 GWh (+10.2 to 20.3%). 4 m: +17 to
  35% and +24 to 47%. Mullions (J: about 5 cm showing) hide about 10% every 0.5 m and 5% every 1 m.
- **The front wall** (D): a clear end wall looked through straight on passes 75% through four
  uncoated panes, the open end's only view of what lies dead on the axis.
- **Decided the same day: the bigger panes** (master plan question 39): "I think we should go with
  the bigger panes. ... The better view might be worth it despite the extra cost." Then: "Let's
  proceed with the 2m ones." 2 m panes between slim bars every 2 m, no mullions. The panes then weigh 400 to 800 kg/m2 of roof,
  3.9 to 7.8 kPa under 1 g, which the deep arches carry when the air is out. With the one-day
  orbit's steel spine the steel ship comes to 0.79 to 0.84 Gt and 34.7 to 37.9 GWh a home (D).

## Follow-up: opening the view toward the open end, cost no object (2026-12-20)

The operator, told that the roof hides the low part of the open end (master plan 1.19): "Is there
any way we could increase visibility in a scientifically accurate way? Let's assume we have
unlimited resources for this ship so cost isn't really a problem unless it's like exotic matter
that doesn't make sense." The script is `open-view.js`: lines of sight traced through each roof in
the plane of the axis, looking toward the bow, for the steel ship's band roof as decided in
question 39 (2 m panes between round S690QL bars 37 cm across every 2 m, four panes: a debris pane,
two pressure panes and a scratch pane, as the ISS's windows have). The design is the master plan's
1.21.

**What limits the view now** (D). Across the bars a line at an angle a to the glass loses
d / (pitch sin a): 19% straight up, 26% at 45 degrees, 37% at 30, 54% at 20, all of it below
11. The glass at a grazing angle loses the rest: four uncoated panes pass 24% at 20 degrees and 2%
at 10. Averaged across a vault's width, the decided roof passes 0% toward the ends at 10 degrees,
2% at 15, 9% at 20, 28% at 30, 48% at 45 and 57% at 60.

**Toward the open end, the share of the view that passes** (D, by elevation; "coated" is a 2 um
graded coating on every surface, "laminated" the scratch pane and both pressure panes bonded into
one block, the debris pane apart):

| Roof | 5 deg | 10 | 15 | 20 | 30 | 45 | 60 |
|---|---|---|---|---|---|---|---|
| Today's vaults, four uncoated panes | 0% | 0% | 2% | 9% | 28% | 48% | 57% |
| Today's vaults, coated and laminated | 0% | 0% | 19% | 39% | 59% | 72% | 78% |
| Vaults turned, 222 m spans, uncoated | 3% | 24% | 36% | 42% | 48% | 53% | 58% |
| Vaults turned, 222 m spans, coated and laminated | 55% | 68% | 73% | 74% | 79% | 80% | 81% |
| Vaults turned, 74 m spans (22 cm bars), coated and laminated | 55% | 72% | 76% | 80% | 83% | 86% | 87% |
| Sawtooth, faces at 75 and 15 degrees, coated and laminated | 0% | 43% | 81% | 61% | 52% | 67% | 73% |
| Sawtooth, faces at 60 and 30 degrees, coated and laminated | 2% | 14% | 25% | 44% | 81% | 62% | 70% |

*Added 2026-12-23:* these take a gutter as a line with no depth. With gutters 2.85 m deep and the columns counted, 74 m vaults pass
less than 222 m ones below about 40 degrees ([the ring's frame](../2026-12-23-ring-frame/README.md)).

- **Wide-angle coatings** (D, on sourced materials). A graded coating whose index rises from 1.05
  at the air side to the glass's 1.46 along Southwell's quintic profile (1.05 is the lowest index
  made in a real film, Xi and others' oblique-deposited silica nanorods), solved layer by layer.
  One surface at 20 degrees up reflects 16.3% bare and 1.7% coated 2 um thick; at 10 degrees 38%
  and 9.5%; at 5 degrees 61% and 29%. A 0.5 um coating does nearly as well above 20 degrees. The
  four panes then pass 87% at 20 degrees (24% bare), 74% at 15 (11%) and 45% at 10 (2%).
  Laminating to four surfaces: 93%, 86% and 67%. Cost: about 18 g a m2 of roof for the coatings
  (J: porous silica about half solid) and 3.3 kg for the laminate's two PVB interlayers (1.52 mm),
  against the panes' 400 to 800 kg. Nanorod films are delicate (J): the faces inside the sealed
  gaps are protected, while the debris pane's outer face meets dust and the room's face meets
  hands, where a thinner, tougher coating serves. Coated, the glass stops mattering above about
  15 degrees, and what is left is the bars.
- **A tension roof** is what question 39 decided: with the air in every bar is in pure tension, so
  its depth is its own diameter, 37 cm in S690QL (23 cm in maraging steel). Its bars still cross a
  view toward the ends, which is what hides the low part once the glass is coated.
- **The vaults turned** (the 2026-12-18 follow-up's "vaults running round the ring"): each arch
  spans along the axis between valleys over every third street (222 m) or every street (74 m), and
  runs round the ring. The bars then run the view's way and hide only their 19% (11% for 74 m
  spans' 22 cm bars), and each vault's flank facing the open end meets a low line up to 35 degrees
  nearer straight on. At 222 m the bars stay 37 cm, the columns number about 8,200 a ring against
  8,000 today, each holding the same 48,000 t-force or so, and the gutters run 172 km against
  168 (D). At 74 m the bars take a third of the steel (143 kg a m2 of roof against 434) and there
  are three times the gutters and columns, each with a third of the load. What it costs is the
  view round the ring between about 14 and 30 degrees, where a line toward the far side now
  crosses the bars and meets the smooth roof at a graze (passing, uncoated and coated: at 20
  degrees 17% and 66% today, 1% and 29% turned; at 30 degrees 26% and 76%, 10% and 54%; from 45
  degrees alike), and the columns stand in the 6 m streets instead of on the cross paths. The deep
  arches every 21 m are left out of both: across the view today they hide more at low angles,
  turned they run the view's way.
- **A sawtooth** (a north-light roof facing the bow) works near the angle it is cut for and loses
  elsewhere: faces at 75 and 15 degrees pass 81% at 15 degrees but 52% at 30. It costs 22 to 37%
  more glass and bars, and dims the view straight up (56% against 61%, uncoated) and toward the
  stern. Turning the vaults gives the same flank toward the open end without the back faces.
- **The front wall** (as proposed in 1.19): upright bars bowed out 10 m over its 66 m (J), 21 cm,
  hide 10%; it passes 67% straight ahead uncoated and 89% coated. It spans 81 degrees up from 10 m
  back, 33 from 100 m, 7.5 from 500 m and 2.8 from the ring's middle. Its glass is 0.95 km2, 0.38
  to 0.76 Mt and 0.76 to 1.5 TWh (D, before the steel wall it replaces).
- **A mirror round the spine** (O'Neill's mirrors turned round): a cone at 45 degrees at the bow end
  sends a line looking straight up along the axis. Its curve round the axis squashes the image to
  8% of its width 300 m from the axis and 22% at 700 m (a convex mirror of radius r seen from D:
  about r / 2D), so Earth from a one-day orbit would show 1.3 to 3.8 degrees wide and 17.4 tall,
  and only to people within about 240 to 300 m of it along the axis. As flat facets it shows true
  windows 13 degrees wide that change every 12 s, since the floor turns under the still spine. A
  cone from 700 to 300 m is 1.8 km2 of mirror hanging over the bow end.
- **Periscope mirrors above the roof**, turning with the ring: a flat mirror at 45 degrees 10 m over
  the crowns sends a line looking straight up along the axis over the crowns and the end wall. A
  20 m mirror shows a true, steady window 15 degrees across straight overhead, passing 58% uncoated
  and 77% coated (J: a mirror of 95%).
- **An observatory** (J: a dome 25 m in radius): 2.4 to 4.7 kt and 5 to 9 GWh (D); every line from
  its middle meets the glass straight on, 61% uncoated, 81% coated. Not on the spine's end, where
  the mast and its turning mirror (an annulus 150 to 300 m round the axis, 80 m out, `open-end.js`
  in the fleet-train research) stand in front of it, but on the mast's tip ahead of the mirror. It
  is still, so weightless, and about 75 uSv an hour with the whole sky open (the 2026-12-18
  follow-up), so it has storm shutters as the Cupola does.

Follow-up sources: Southwell, "Gradient-index antireflection coatings", *Optics Letters* 8, 584
(1983), [doi:10.1364/OL.8.000584](https://doi.org/10.1364/OL.8.000584), and
[US patent 4,583,822](https://patents.google.com/patent/US4583822) (the quintic profile); Xi and
others, "Optical thin-film materials with low refractive index for broadband elimination of
Fresnel reflection", *Nature Photonics* 1, 176 (2007),
[doi:10.1038/nphoton.2007.26](https://doi.org/10.1038/nphoton.2007.26) (silica at n 1.05).

Status: decided 2026-12-20 (master plan 1.21, question 40): the coatings and bonded panes, the
front wall and the observatory; the turned vaults to be generated beside today's and judged by
eye.

## Sources

- [NASA SP-413, chapter 5](https://nss.org/settlement/nasa/75SummerStudy/Chapt5.html) and
  [appendix K, chevron shields](https://nss.org/settlement/nasa/75SummerStudy/5appendK.html)
- [Globus et al., Kalpana One Revised (2007)](https://settlement.nss.org/alglobus/_alglobus.net/NASAwork/papers/2007KalpanaOne.pdf)
- [Roylance, Pressure Vessels, MIT](https://web.mit.edu/course/3/3.11/www/modules/pv.pdf)
- [Dempster, Biosphere 2 engineering](https://ecotechnics.edu/?p=174)
- [Eden Project architecture](https://www.edenproject.com/about-us/architecture)
- [Architen ETFE guide](https://www.architen.com/wp-content/uploads/2022/01/Architen-ETFE-System-Guide-to-Design-3.pdf)
- Timoshenko and Gere, Theory of Elastic Stability (1961), not opened.
