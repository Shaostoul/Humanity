# The lamps at a stop: daylight between the stars

**Status: a plan, 2026-12-23. Section 7 says which rungs are built.** Written for the ship generator's lane to build from.

**Decided 2026-12-23** (question 41): an ordinary day everywhere on the ship between the stars, in the rings and the disc alike. The
light fails only when reactors or cooling panels are damaged or switched off, and then the lawns and streets dim first, the trees next and
the garden beds last. The operator: "Sounds good to me. The fleet should probably be healthy and safe majority of the time. We could add
drills as like a test but, make it lore appropriate. Nothing actually damaged but, it's simulated. Like drills on a real
submarine." The order is in [data/ship/lamps.ron](../../data/ship/lamps.ron).

**Related:** [mothership-master-plan.md](mothership-master-plan.md) 1.23 (the stops), 1.25 (the reactors that carry
the light, and their heat) and question 41; [ship-generator.md](ship-generator.md) rung 3 (how a ring is lit today);
[lighting.md](lighting.md). The sums are the fleet-train research's
[lamps.js](../reference/research/2026-12-18-fleet-train/lamps.js) (its README, section 20). (J) marks a judgement.

## 1. What it costs a frame

Main Street runs at about 50 frames a second at the operator's screen size, 20 ms a frame. (Other spots were measured at 24 to
30 on 2026-12-22, so measure again before and after.) The lamps may cost next to nothing.

| When | What is added | Graphics card | Processor | Memory | Sent to others |
|---|---|---|---|---|---|
| **An ordinary day at a stop** | a glow on the roof's bars right overhead | **under 0.05 ms** (estimate) | nothing | nothing | one word, when the ship arrives or leaves |
| **Power lost, some ground dim** | each surface looks up how bright its ground is | **about 0.1 ms** (estimate); 0.2 is the budget | nothing worth counting: three numbers change with the power | one picture of the floor, 26 MB of video memory, only while a ring is dim | one number a ring, when a reactor stops or starts |
| Simplified graphics, power lost | the whole floor takes its average light | nothing | nothing | nothing | the same |

**Why an ordinary day is nearly free.** Inside a ring the game already lights everything from straight overhead by its own clock,
whatever is outside (`data/ship/sunline.ron`). Lamps that make the same day from the same direction need no new
light, shadow, picture or pass. **So never build them as lights:** there are 9.6 million a ring, and none of them may
enter the light list, the shadow atlas or the room probes.

**Where the 0.1 ms comes from.** Four looks fewer a pixel into the view from above saved about 0.2 ms on level ground
(ship-generator.md, 3f). The dim ground takes one look into a picture, and the sum that finds where on the floor it is. It is
an estimate until rung 2 measures it.

**The trap to avoid.** A shader's registers are set by its longest path, taken or not: 16 more once cost 0.15 ms
with the feature switched off (`shadow_atlas_view`, 00-bindings-vertex.wgsl). So the dim ground's lookup
sits behind an `override` constant, as `HAS_SHADOW_ATLAS` does, and an ordinary day never carries it. Switching to it is
a compile in the background: the light may take a moment to dim, and the game must not stop for it.

## 2. What you see

- **By day, the same street as by a star.** Same hours, same colour, same brightness, same shadows.
- **Outside, the stars, and nothing else.** No sun, no planet, no Moon.
- **Straight overhead, a bright patch** about 8 degrees across, 15 times as wide as the Sun looks, made of short bright
  strips. It follows you, because it is always the lamps right above you.
- **Everywhere else the roof is dark and clear,** as the operator asked of the railings: "While they're bright they make
  it almost impossible to see outside the roofs."
- **The evening and the night** are the same as always.
- **When power is lost,** the streets and lawns fall toward 400 lux, a bright room, while the gardens stay in daylight, with
  a soft edge 4 to 9 m wide between them. So a dim street means something is broken and somebody can mend it.

## 3. The lamps themselves

- **Where they hang:** a strip under every bar of the glass roof, on the air side, no wider than the bar's 38 cm, so
  from below it hides nothing the bar did not already hide.
- **How many:** 19,000 km of strip a ring, 423 W a metre. In lengths of 2 m that is 847 W each, 578 for every home.
- **They shine straight down in a narrow beam,** 4 degrees either side (J; `beam_deg`).

| Beam, either side | The strips look, in their beam | One lamp lights a patch of | Its shadow's soft edge behind your head |
|---|---|---|---|
| **4 degrees** | 11 million cd/m2, 145 times dimmer than the Sun's disc | 4 to 9 m across | 24 cm |
| 10 degrees | 1.8 million | 11 to 23 m | 60 cm |
| 30 degrees | 0.2 million | 35 to 76 m | 2 m |

**Why so narrow.** A wide beam would show every bar for 38 m around you as a bright line, the sheet of light he
asked to be rid of. And its patch would be wider than a garden, so no bed could stay lit beside a dark lawn. Narrow
beams also keep today's shadows true: one direction, with an edge a hand or two wide.

**Why not from the spine:** the light would cross the glass roof and lose 28% of itself there, which takes 38 reactors
where a ring has 34.

## 4. What goes dim, and when

`data/ship/lamps.ron` lists the kinds of ground, the first to go dim first. `humanity_ship::ship_lamps` reads it:
`levels` turns the power there is into the light each kind gets, and `light_at` into what to draw.

| Reactors running, of a ring's 34 | Lawns and streets | Trees | Beds |
|---|---|---|---|
| 28 or more | daylight, 32,000 lux | daylight | daylight |
| 21 | 18,500 | daylight | daylight |
| 14 | 3,600 | daylight | daylight |
| 12 | 400, a bright room | 28,300 | daylight |
| 8 | 400 | 400 | 31,000 |
| 3 | 400 | 400 | 9,700 |

- **The lit ground is wider than a bed.** The roof is 30 to 66 m up, so a lamp cannot light one bed alone. Lamps over
  the beds light 646 m2 a home, for 269 m2 of beds; the trees take 371 m2 more.
- **"Daylight" in the table is what the lamps over a place give,** and some of it lands on the dark ground beside. With
  everything else dim, the beds alone keep about four fifths of the day's light, and the beds, trees and bushes
  together six sevenths. Lighting 2 m more all round them gives 99%, for 17 reactors instead of 13.
- **A dim street is not quite as dark as its lamps.** The lit gardens overhead, on the ring's far side, add about as much again:
  800 to 1,000 lux in all, 30 to 40 times darker than daylight.
- **The herds' pasture goes dim with the lawns** ([ship-animals.md](ship-animals.md)). They eat 93% of what may be eaten of
  its growth, so about six dim days in each lap of 94.5 cost them nothing. After that they need hay.
- **An evening or a night never shows it:** 10 lux takes almost no power.

## 5. How to draw the dim ground

**One picture of the ring's whole floor,** seen from above, a square every 2 m. Everything reads it, near and far.

1. **What it holds.** For each square two numbers: how much of its light comes from lamps over beds, and how much from lamps over trees;
   the rest is from lamps over the lawns and streets. Three numbers beside it say how bright each kind of ground is drawn, and
   only those change with the power.
2. **How it is made,** once, off the main thread, when a ring first goes dim. Lay every plot's garden on the floor: the far plots' as the
   floor's own table deals them (`plot_floor.rs`), the drawn homes' as they stand, your own garden's as you planted it, with each
   greenhouse's own beds. A lamp counts as over a bed if any of the bed is in its 2 x 2 m (lamps.js's rule). Then
   blur it by the beam's patch. When a garden changes, only the squares round it are written again.
3. **Its size:** the floor is 14,363 m round and 2,670 m long, so 7,182 x 1,335 squares, inside the 8,192 every card must take. Two
   bytes a square and its smaller copies come to 26 MB. It joins up with itself round the ring, so sample it with repeat that way.
4. **Every surface looks up where it stands,** one look, evened out by the card between squares. A person walks out of a lit garden into
   a dim street, and light spills over a fence into the road as it should. Far gardens take the smaller copies, so nothing shimmers.
   Work from where the eye stands on the floor, so the sums stay small numbers near the camera.
5. **Two lights are multiplied by it:** the light from overhead, and the light that the ground beside you sends back up
   (`ring_env`'s from-below part). The light from the ring's far side takes the whole floor's average. With the average for
   both, a house front on a dim street would shine brighter than the street.
6. **Both shaders need it:** the world's and `plant_impostor.wgsl`, which draws plants as far as 600 m. They share the camera's group
   (group 0), so it goes there, and the test in plant_impostors.rs that binds that group by hand needs it too. **It takes the
   15th of the 16 pictures the world's shader may read.** Ask Light and surfaces before taking it.

**If that place cannot be spared:** one small map for each garden, in the `shadow_table` both shaders already read, found by the plot
a surface stands on. It needs no picture and about 100 KB, but nine reads instead of one, a margin of three squares with the neighbours'
light added so nothing is cut off at a plot's edge, and special cases for the mall (two cells) and your own garden. That buffer
is also made anew, empty, whenever it grows (`write_shadow_table`), so the maps would have to be written again each time.

Not by material: lettuce would then glow beside black soil, and a person in a lit garden would be dark.

## 6. How the game knows

- **Where the ship stands:** one saved word, `by_a_star` or `between_the_stars`. Until the jump is built, only the Dev
  page and the rigs change it.
- **How many reactors run,** a number for each ring. Until reactors can fail, only the Dev page changes it.
- **A drill never touches that number.** If a drill dims the lamps, it gives the picture a pretended number of its own, for as
  long as it lasts. The gardens' growth, the ring's air and the ship's heat (rung 3) read the real one, so nothing is lost by a
  drill. It dims the ground only by day and between the stars: by a star the day does not come from the lamps, and an evening
  takes almost no power. It can show nothing before rung 2, because until then no ground can be drawn dim.
- Everything else each computer works out for itself, alike.

## 7. The rungs

| Rung | What | Whose | Built |
|---|---|---|---|
| 0 | The order as data, its reader and its tests | fleet design | 2026-12-23 |
| 1 | An ordinary day at a stop | the ship generator's lane | no |
| 2 | What goes dim | the ship generator's lane, after Light and surfaces has light in real units: until then a dim street is drawn only two fifths darker than the bed beside it, when it is really 30 to 40 times darker | no |
| 3 | The gardens' growth, the ring's air and the ship's heat follow the light | fleet design | no |
| 4 | Reactors and panels that can be damaged and mended | with the alien invasions | no |

**Rung 1 is done when:**
- A card on the Dev page moves the ship between a star and a stop, and a showcase key `ship_stands` does it for the rigs
  (released with the other pins, `scripts/lib/showcase-pins.js`).
- At a stop no sun, planet or moon is drawn or lights anything, from inside the ship or outside; the distant stars stay. What
  still takes the Sun today, even inside a ring: the light shafts, the glare, the bodies in the sky, Earth's clouds and the
  orbit lines.
- **Outside the rings it gets dark, and that needs a look.** In the hubs, the discs and on the hull the key light is the Sun. Walk
  them at a stop: wherever a person can stand, lamps must light the way, or the place goes on the list in this document. The disc's
  own rooms have an ordinary day too (decided 2026-12-23); they wait for the disc's design.
- The strips glow only within the beam of whoever looks: on the roof bars' own look, by the angle between the line of sight and
  straight down. No new meshes, and none of them drawn past the bars' own distance.
- At noon the street's ground is the same at a stop as by a star, within one step of 255.
- Looking 20 degrees up along Main Street, the bars are as dark at a stop as by a star.
- In one start of the game, Main Street at a stop costs no more than by a star, beyond the run's own noise, and never over 0.1 ms.
- It has been seen to fail: with the beam set to 90 degrees the dark-bars check goes red.

**Rung 2 is done when:**
- The Dev card has "Reactors running", 0 to 34, and at 28, 21, 14, 12 and 8 each kind of ground is as light as section 4 says.
- On Main Street the drawn homes, their plants and the far gardens all dim alike, no step shows between them, and no line
  shows where one plot ends and the street begins.
- Dim costs no more than 0.2 ms on Main Street, and an ordinary day costs what it did before this rung.
- Changing a line of `data/ship/lamps.ron` while the game runs changes the street.

## 8. What is not settled

- **The disc's floor:** how much there is to light. Its three reactors carry 4.2 km2 at most (master plan 1.25).
- **Looking straight up.** The strips are bright enough that nobody should stare. Whether a long look is harmful has not
  been worked out.
- **What a narrow lens loses.** The lamps' 2.8 umol a joule makes no allowance for it.
- **The strips' weight, wiring and cooling.** Their heat is in 1.25's sums; how it leaves the strip is not designed.
- **Two modes.** In the simplified game the power never falls short, so nothing goes dim (J).
