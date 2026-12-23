# The lamps at a stop: daylight between the stars

**Status: a plan, 2026-12-23. Section 7 says which rungs are built.** Written for the ship generator's lane to build from.

**Whether there is daylight at a stop is question 41, which the operator has not answered.** The working assumption
is a yes: an ordinary day everywhere, and when power is lost the lawns and streets go dim first and the beds last. His
answer changes [data/ship/lamps.ron](../../data/ship/lamps.ron) and no code.

**Related:** [mothership-master-plan.md](mothership-master-plan.md) 1.23 (the stops), 1.25 (the reactors that carry
the light, and their heat) and question 41; [ship-generator.md](ship-generator.md) rung 3 (how a ring is lit today);
[lighting.md](lighting.md). The sums are the fleet-train research's
[lamps.js](../reference/research/2026-12-18-fleet-train/lamps.js) (its README, section 20). (J) marks a judgement.

## 1. What it costs a frame

Main Street runs at about 50 frames a second at the operator's screen size, 20 ms a frame, so the lamps may cost
next to nothing.

| When | What is added | Graphics card | Processor | Memory | Sent to others |
|---|---|---|---|---|---|
| **An ordinary day at a stop** | a glow on the roof's bars right overhead | **under 0.05 ms** (estimate) | nothing | nothing | one word, when the ship arrives or leaves |
| **Power lost, some ground dim** | each surface looks up how bright its ground is | **about 0.1 ms** (estimate), 0.2 at the most | under 0.2 ms, only when you have walked 16 m or the power changes | 16 KB | one number a ring, when a reactor stops or starts |
| Simplified graphics, power lost | the whole floor takes its average light | nothing | nothing | nothing | the same |

**Why an ordinary day is nearly free.** The game already lights a ring from straight overhead by its own clock,
whatever is outside (`data/ship/sunline.ron`). Lamps that make the same day from the same direction need no new
light, shadow, picture or pass. **So never build them as lights:** there are 9.6 million a ring, and none of them may
enter the light list, the shadow atlas or the room probes.

**Where the 0.1 ms comes from.** The shade on the deck looks 16 times a pixel into the view from above; taking away
eight saved about 0.2 ms (ship-generator.md, 3f). Four reads of a small table should cost about half of that. It is
an estimate until rung 2 measures it.

**The trap to avoid.** A shader's registers are set by its longest path, taken or not: 16 more once cost 0.15 ms
with the feature switched off (`shadow_atlas_view`, 00-bindings-vertex.wgsl). So the dim ground's lookup
sits behind an `override` constant, as `HAS_SHADOW_ATLAS` does, and an ordinary day never carries it.

## 2. What you see

- **By day, the same street as by a star.** Same hours, same colour, same brightness, same shadows.
- **Outside, only black sky.** No star, no planet, no Moon.
- **Straight overhead, a bright patch** about 8 degrees across, 15 times as wide as the Sun looks, made of short bright
  strips. It follows you, because it is always the lamps right above you.
- **Everywhere else the roof is dark and clear,** as the operator asked of the railings: "While they're bright they make
  it almost impossible to see outside the roofs."
- **The evening and the night** are the same as always.
- **When power is lost,** the streets and lawns fall toward 400 lux, a bright room, while the gardens stay in daylight with
  soft edges about 4 m wide. So a dim street means something is broken and somebody can mend it.

## 3. The lamps themselves

- **Where they hang:** a strip under every bar of the glass roof, on the air side, no wider than the bar's 38 cm, so
  from below it hides nothing the bar did not already hide.
- **How many:** 19,000 km of strip a ring, 423 W a metre. In lengths of 2 m that is 847 W each, 562 for every home.
- **They shine straight down in a narrow beam,** 4 degrees either side (J; `beam_deg`).

| Beam, either side | The strips look, in their beam | One lamp lights a patch of | Its shadow's soft edge behind your head |
|---|---|---|---|
| **4 degrees** | 11 million cd/m2, 145 times dimmer than the Sun's disc | 4 to 9 m across | 24 cm |
| 10 degrees | 1.8 million | 11 to 23 m | 60 cm |
| 30 degrees | 0.2 million | 35 to 76 m | 2 m |

**Why so narrow.** A wide beam would show every bar for 38 m around you as a bright line, the sheet of light he
asked to be rid of. And its patch would be wider than a garden, so no bed could stay lit beside a dark lawn. Narrow
beams also keep today's shadows true: one direction, with an edge a hand or two wide.

**Why not from the spine:** the light would cross the glass roof and lose 28% of itself there, which takes 39 reactors
where a ring has 35.

## 4. What goes dim, and when

`data/ship/lamps.ron` lists the kinds of ground, the first to go dim first. `humanity_ship::ship_lamps` reads it:
`levels` turns the power there is into the light each kind gets, and `light_at` into what to draw.

| Reactors running, of a ring's 35 | Lawns and streets | Trees | Beds |
|---|---|---|---|
| 28 or more | daylight, 32,000 lux | daylight | daylight |
| 21 | 18,300 | daylight | daylight |
| 14 | 4,300 | daylight | daylight |
| 12 | 400, a bright room | 31,400 | daylight |
| 8 | 400 | 400 | daylight |
| 3 | 400 | 400 | 8,600 |

- **The dim ground is wider than a bed.** The roof is 30 to 66 m up, so a lamp cannot light one bed alone. Lamps over
  the beds light 573 m2 a home, for 267 m2 of beds; the trees take 345 m2 more.
- **"Daylight" in the table is what the lamps over a place give,** and some of it lands on the dark ground beside. With
  everything else dim, the beds alone keep about three quarters of the day's light, and the beds, trees and bushes
  together four fifths. Lighting 2 m more all round them gives 98%, for 17 reactors instead of 12.
- **An evening or a night never shows it:** 10 lux takes almost no power.

## 5. How to draw the dim ground

1. **A small map round you:** 128 x 128 squares of 2 m, one byte each: how bright that ground is drawn. Filled from the
   garden plans the plots are dealt, by lamps.js's rule: a lamp counts as over a bed if any of the bed is in its
   square. Blurred by the beam's patch. Written again when you have walked 16 m or the power changes. It should fit in a
   storage buffer that is already bound; ask Light and surfaces which, since they keep the count.
2. **Every surface multiplies the light from overhead** by the map where it stands, read smoothly between squares: ground, people,
   houses, and plants in both shaders (`frag_tail`, plant_impostor.wgsl), so a person walks out of a lit garden into
   a dim street.
3. **The far gardens' pictures** carry it past 60 m: how much of a spot is under the beds' lamps, and how much under the
   trees'. The `surface` and `light` pictures each have an alpha channel nothing uses (`plot_bake` writes 255 there).
4. **The light in the shade** (`ring_shade::lit_by`) is taken times the floor's average light.

Not by material: lettuce would then glow beside black soil, and a person in a lit garden would be dark.

## 6. How the game knows

- **Where the ship stands:** one saved word, `by_a_star` or `between_the_stars`. Until the jump is built, only the Dev
  page and the rigs change it.
- **How many reactors run,** a number for each ring. Until reactors can fail, only the Dev page changes it.
- Everything else each computer works out for itself, alike.

## 7. The rungs

| Rung | What | Whose | Built |
|---|---|---|---|
| 0 | The order as data, its reader and its tests | fleet design | 2026-12-23 |
| 1 | An ordinary day at a stop | the ship generator's lane | no |
| 2 | What goes dim | the ship generator's lane, after Light and surfaces has light in real units: until then a dim street is drawn only two fifths darker than the bed beside it, when it is really 80 times darker | no |
| 3 | The gardens' growth, the ring's air and the ship's heat follow the light | fleet design | no |
| 4 | Reactors and panels that can be damaged and mended | with the alien invasions | no |

**Rung 1 is done when:**
- A card on the Dev page moves the ship between a star and a stop, and a showcase key `ship_place` does it for the rigs
  (released with the other pins, `scripts/lib/showcase-pins.js`).
- At a stop no star, planet or moon is drawn or lights anything, from inside the ship or outside.
- The strips glow only within the beam of whoever looks: on the roof bars' own look, by the angle between the line of sight and
  straight down. No new meshes, and none of them drawn past the bars' own distance.
- At noon the street's ground is the same at a stop as by a star, within one step of 255.
- Looking 20 degrees up along Main Street, the bars are as dark at a stop as by a star.
- In one start of the game, Main Street at a stop costs no more than by a star, beyond the run's own noise, and never over 0.1 ms.
- It has been seen to fail: with the beam set to 90 degrees the dark-bars check goes red.

**Rung 2 is done when:**
- The Dev card has "Reactors running", 0 to 35, and at 28, 21, 14, 12 and 8 each kind of ground is as light as section 4 says.
- No step shows between the map round you and the far pictures.
- Dim costs 0.2 ms at the most on Main Street, and an ordinary day costs what it did before this rung.
- Changing a line of `data/ship/lamps.ron` while the game runs changes the street.

## 8. What is not settled

- **His answer** to question 41.
- **Looking straight up.** The strips are bright enough that nobody should stare. Whether a long look is harmful has not
  been worked out.
- **What a narrow lens loses.** The lamps' 2.8 umol a joule makes no allowance for it.
- **The strips' weight, wiring and cooling.** Their heat is in 1.25's sums; how it leaves the strip is not designed.
- **Two modes.** In the simplified game the power never falls short, so nothing goes dim (J).
