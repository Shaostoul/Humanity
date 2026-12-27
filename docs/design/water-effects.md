# Fountains, splashes and floods: moving water

**A plan, 2026-12-24. Built so far: the solver that makes the splashes** (`scripts/water/solver.js`), the script that stores them
(`scripts/bake-water.js`, into `data/water/pieces/`), and the fountain itself (`src/renderer/moving_water/`, its shaders in
`assets/shaders/moving_water/`, its numbers in `data/water/fountains.ron`), the Pool and Spout tools (section 5), and the flood hall (section 6). The sea and lakes are [water-rendering.md](water-rendering.md); litres in
tanks are `crates/humanity-systems/src/fluids.rs`; which published methods we may use is
[the finding of 2026-12-24](../reference/findings/2026-12-24-water-methods.md).

What the operator asked for, 2026-12-24: "My main focus is making the visual splash effects look absolutely fucking amazing for
as little wasteful computation power possible." A fountain on the town square "to showcase the gravity affecting the water",
water that is allowed to leak ("We can just say it's reclaimed 100%"), and later a flood that goes "from zero G to the ring
spinning at 1g". And two words: a **pool**, which finds its own outline and holds a level you drag up and down, and a **spout**,
a line with two points: where the hose is, and how hard it shoots which way.

## 1. The idea: work it out once, then let it fly

A splash is hard for a twentieth of a second, while the water hits. After that every bit of it only flies. So:

1. **The hard part is worked out once**, by our own script, far finer than a game could: cells of 3 mm, seven million
   particles, about an hour for each splash on one core. The game never runs it.
2. **What is stored is the flight, not a film.** For each bit of water that leaves the pool: when, where, how fast, how big,
   when it is back, and a small correction for how its neighbours pulled at it: 28 bytes for its whole life.
3. **The game lets it fly by formula**, on the graphics card, along the true path in the turning ring. Nothing is simulated,
   and nothing is remembered from frame to frame.

A splash can be turned, made larger with the water that lands (its time grows with the square root of its size), and leaned
as the water came in. With sixteen of them, no two follow each other alike.

### Played back or live? The comparison

| | Played back (chosen for fountains, taps, rain, wakes) | Live particles (chosen for the flood) |
|---|---|---|
| Finest thing it shows | 3 mm: thin sheets that tear, threads, drops | about 15 mm in the same time, and that only over 1 m2 of pool |
| Cost for one fountain, expected | about 0.3 ms, drawing only | about 2 ms before anything is drawn |
| Far away | fewer, larger bits; almost free | the same as near |
| Meets something new | no: a hand in the crown does not part it | yes |
| Pull that changes | no | yes: that is the flood |

The picture of both, the same water hitting the same pool: `2026-12-24-water/` in the shared notes.

### What we leave out, and why: patents

Four well-known methods are somebody's in the United States (the finding has the numbers and dates). We say so because people
will ask why we do not use them:

- a splash stored as a **run of changing meshes** (Warner Bros., until 2041): ours is stored as flying bits;
- **position based fluids** (NVIDIA, until 2033) and the **affine step** of MLS-MPM (Disney, until 2037), which the open demos
  on the web use: the flood is the older particles-and-grid method (PIC/FLIP, 1986 and 2005);
- adding ripples finer than the simulated pool's own grid, or starting splashes where the depth jumps (NVIDIA, until 2032):
  our pool's grid holds every ripple it shows, and a splash starts from what hits the water;
- adding up drops as half-spheres to get the water's thickness (NVIDIA, until 2032): ours adds up how much water each bit is.

## 2. The parts

**The path.** Water in the ring flies straight, and the ring turns under it. The place of a drop after `t` seconds is worked
out from that straight line, exactly, in terms that stay small (no two lengths of 2,286 m taken from each other). A jet 5 m
high lands 0.88 m to spinward, 8 m high 1.78 m, 10 m high 2.49 m; a drop that falls from 5 m lands 0.22 m the other way. On a
planet it is the usual parabola. The rate and which way is spinward are read from the ship's data.

**The jet.** Smooth at the nozzle, then it breaks: the same solver makes stretches of a jet that tears into ropes, lumps and
drops while it falls freely, stored the same way. Each stretch leaves the nozzle a little aside, and thins or thickens as the
real one does with its speed.

**The fall** (2026-12-26). What goes over the top as a lump does not come down as threads. The air blows the lump out into a thin
skin, a bag with its mouth down or a curtain; holes open in it and grow until only strands are left; the strands gather into
drops (Villermaux and Bossa, 2009, followed one drop through these stages). Each stretch of the jet is one such lump. Each of its
bits is moved a little further by every stage, by its own numbers alone (`assets/shaders/moving_water/21-apart.wgsl`), so nothing
is simulated and nothing remembered. A fifth of the water leaves the lump at the top and falls behind it as single drops.

**Two sets of numbers** (`show` and `real` under `look` in `data/water/fountains.ron`; `uses` says which is drawn). Show: most of
the water falls as wide skins, a splash is a third higher than a true one, and it is seen as a photograph would stop it. Real: half of it,
narrower skins, the true height, and drops drawn out as long as an eye sees them.

**The splash.** Where a lump meets the pool the game starts a piece that suits its size, speed and slant. Its larger drops
make small splashes of their own when they come down.

**The pool.** A grid with cells of 2 to 3 cm that holds how deep the water is and where it goes, over a floor of any shape:
the shallow water equations (the staggered scheme of Stelling and Duinmeijer, 2003), whose cells may fall dry. So it sloshes, runs, and can be pressed
aside until the bottom lies bare. Those equations let every ripple run at one speed, which is wrong for small ones, and the eye
knows it: a ring from a drop moves at 0.4 m/s, not 1.9. So on the same grid a second part moves the ripples as deep water does
(each length at its own speed, the plain wave theory of 1841, as Tessendorf's sum over the neighbours of 2004).
Three kinds of push, and every later effect is made of them:

| Push | What does it | Later |
|---|---|---|
| `drop` | something small and fast lands: a dent, then a ring | rain, a thrown stone, a rooster tail (a line of them) |
| `body` | something moves through it and weighs on it | a wading person, a boat's wake |
| `blast` | air blows down on it | a hovering ship that lays the bottom bare |

A push can start splashes too. It says so itself; the pool never guesses it from its waves.

**The look.** The thrown water is drawn into a picture of its own: how near it is, and how much of it lies behind
each dot. That is smoothed so that bits flow together into sheets with a rim. The pool is drawn first, and the thrown water over
it: what lies behind each is bent, what stands before it is mirrored (the clear sea's own steps, from the same copy of the
scene; the pool looks the jet up as well), sun and lamps glint on it and shine through its thin places. Drops are drawn as long as they move while a camera's shutter is open.
Mist comes from the particle pool at half the size and catches the light. Foam lies where air was beaten in, and fades. Stone
that is hit darkens and dries.

**The sound.** One quiet voice for the fall and one for the drops, louder with the water that lands, made by us.

## 3. What it may cost

Worked out here on each person's own computer; nothing is sent, and nothing runs while nobody looks. Budget at 2560 x 1440 on
the RTX 4070, the fountain filling a third of the picture, to be measured with everything else on:

| Part | Full | Simplified |
|---|---|---|
| Jet and splashes, drawn | 0.3 ms | 0.1 ms, a quarter of the bits |
| Smoothing | 0.5 ms | 0.15 ms, half the size |
| Light | 0.7 ms | 0.2 ms, no mirrored steps |
| Mist | 0.2 ms | none |
| The pool's surface | 0.2 ms | 0.1 ms |
| Together | **1.9 ms** | **0.6 ms** |
| On the processor, beside the frame | 0.6 ms | 0.3 ms |

**Measured** in the game (2026-12-27, RTX 4070, 2560 x 1440, standing at the basin, noon and evening the same): the water's look 0.44 ms, the
pool 0.50, the skin 0.19, the thrown bits 0.35, the copy of what is behind 0.05: **1.5 ms together**.

Fewer bits are drawn the smaller a splash is in the picture, by a rule in the data. The stored pieces: about 100 KB for a drop's splash,
400 to 750 KB for a stretch of the jet, about 1 MB for a crown, and 12 MB for the ten parts of the splash under a landing jet, in `data/water/pieces/`.

## 4. In what order

1. **The fountain on the town square** (Homesteads makes the basin, the nozzle's pipe and the camera): the pieces, the path, the
   jet, the pool, the look, the sound. Numbers in `data/water/fountains.ron`, read again while the game runs.
2. **Pools and spouts you place yourself**, with the build tools' own handles, on the square and at home: a garden fountain, a
   tap over a sink, a bath.
   - A **pool** starts from one click. It spreads over the floor until walls, rims and things stop it, and its top is cut the
     same way at its own height. Drag the top: the depth and the litres show. With no edge to find it says so and offers a round
     one.
   - A **spout** has one point on a surface and one in the air. The direction is the angle, the length is how hard, the ring at
     its end is how wide. The curve it will fly and where it lands show while you drag. Many spouts may share one setting.
   - A full bowl **runs over at the lowest part of its rim**, as a sheet that falls into whatever is below. A fountain in tiers
     is bowls, a spout and a pool.
3. **The flood**: a hall with glass walls on the effects street, a dial from 0 to 1 g, and a spin that starts from rest. Live
   particles on the graphics card. Weightless water hangs in lumps and clings; as the hall spins up it settles, runs up the wall
   that comes toward it, and calms. Buttons: burst a pipe, open the drain, stop the spin.
4. **The same water in drills**: a holed pipe at home, a flooded room.

## 5. Pools and spouts in your own home

The Pool and Spout tools of the build editor (B, "Pools and spouts" in the row of things to place), 2026-12-24.

**In the home's file** (`crates/humanity-ship/src/home_water.rs`) it is a few numbers, in the home's own metres, so a text editor
puts a fountain in just as well:

    water: (
        pools: [(at: (12.0, 0.1, 8.0), level: 0.4)],
        spouts: [(at: (12.0, 0.45, 8.0), tip: (12.0, 1.65, 8.0), wide_m: 0.012)],
    ),

`at` is where it was put down, `level` how high the water stands. `tip` is the spout's other end: the direction is the way the water
goes, and the length is how high it would go straight up. `round_m` gives a pool a stone rim of its own, that wide inside.
Spouts with the same `set` share one strength, tilt and width.

**Where a pool ends is not in the file.** It is whatever holds the water now, so a rim that is moved takes the pool with it:

1. The home is looked at from straight above (`src/renderer/ground_look.rs`), cut a little over the point that was clicked: 512 by 512
   heights, over 4 metres first and from farther up, to 64, while no edge is found. This is done once when the home has changed, read
   back a few frames later, and nothing waits for it.
2. Panes and thin walls are nothing from straight above, so the walls that people bump into are added.
3. Water is let rise from the point until it finds a way out (`src/renderer/moving_water/basin.rs`; priority-flood, Soille and Gratin
   1994). The height where it does is the brim, and the cells under water are the pool. What hangs over it, a tap's arm, is left out;
   a bowl's side that curves over the table is not.

**What the water does** (`src/engine/home_water.rs`): each spout's flight is worked out along the ring's true path, and it belongs to the
first pool it comes down in, else it wets the floor. A pool asked to stand higher than its brim stands at the brim. One that is
full and gets more runs over at the lowest part of its rim, as one stream or up to five side by side, all that it gets, into
what is below. A chain of bowls is worked out from the highest down.

**The handles** (`src/engine/water_tools.rs`, the panel `src/gui/pages/construction/water.rs`): the water's own height, up and down,
which holds for a moment at the rim; a spout's end on the surface, which sticks to what the cursor meets; and its end in the
air. The curve is drawn to where the water lands, and the depth, litres and speed stand beside the handle. Every number is also a
field on the panel, so nothing here needs a mouse. The game reads no game controller yet; when it does, the fields are what
one moves through.

## 6. The flood hall

A room of glass, 5 by 2.7 m and 2.4 m high, at the end of the effects row on the first street (Developer mode), 2026-12-24. Its water
is worked out as it happens, because here the pull itself changes and nothing could be stored for that. Two lumps the size of a
person's reach hang in it. The ring begins to turn: they fall, pile up against the wall that comes toward them, run back, slosh,
and in the end lie level.

**What a person can do there** (the use key, `src/gui/flood_hall.rs`): set how much things weigh, from 0 to 1 of what they do on Earth;
start and stop the spin; burst a pipe; open the drain; start over. Left alone the ring stops and starts by itself, over and over.
Everything else is in `data/water/flood.ron`, which the running game reads again when it is saved. With Reduce motion the water lies still
until somebody moves it.

**The method** (`src/renderer/moving_water/room.rs`, shaders 50 to 54 in `assets/shaders/moving_water/`), all on the graphics card, 60 times a second:

1. Some 150,000 bits of water carry their own speed. Each step they give it to a grid with cells of 6 cm.
2. The grid's pressure takes out what would squeeze or tear the water (24 rounds, red and black cells in turn, over the wet
   cells only), and its skin pulls it together.
3. The bits take over what changed, and move. This is PIC/FLIP (Harlow 1964, Brackbill and Ruppel 1986, Zhu and Bridson 2005). The newer
   step that also carries spin over is Disney's until 2037 and is not here.
4. The pull is the ring's own arithmetic, for each bit where it is: outward by the turning, aside while the turning grows or
   ends, and aside again for what moves (`Now` in `room.rs`).

**The look.** The surface is looked for in the picture of how full the cells are, smoothed so that no cell shows. Each line of sight
is bent into the water, followed through the cells to where it comes out, mirrored back inside where it meets the surface at a
shallow angle, and bent again. So a hanging ball turns the street upside down and a sheet along the glass turns nothing. How much
water lies on the way is added up through the cells: no half-spheres (NVIDIA until 2032) and no drops left out (Samsung until 2036).
Bits that come loose are shown as the handful of drops they would have come apart into. Water is white where it runs into water
that goes another way near the air, and clears in a second or two.

**What it may cost**, to be measured on the RTX 4070 with everything else on: working it out 1.5 to 2.5 ms, drawing it 1 to 1.5 ms,
about 22 MB of video memory. **Measured** in the game (2026-12-27): working it out takes 6 to 10 ms while the row is shown, four times what was
meant, and as much from 30 m away as from beside it. Since that day water at rest takes no work: 45 seconds after the last change (`rests_after_s` in the file) it
stays as it is until the ring turns otherwise or a pipe opens. During a drill it costs what it did. Only while the hall is within 40 m and in sight; else nothing. The simplified level (Settings, Graphics,
Effects) has wider cells: twice as wide is an eighth of the work.

**What is simplified there**, and the panel says it too:

- A bit is about 4 cm across; the finer drops are only drawn.
- The water's skin pulls forty times as hard as real water's. A real lump this large takes about a minute to wobble once.
- The ring gets up to speed in 30 seconds, where a real one takes days. So the wall pushes the water half as hard as the
  floor will in the end, and the wave is far steeper than in a real ring.
- Air is not worked out: no gulping pipe, no large bubbles rising. White water is only drawn.
- Water sticks to glass a little in the real world and wets it. Here it does neither.
- A person cannot wade in it yet, and it wets nothing outside the glass.

## 7. How it is checked

- The path against the straight line in 64 bits: within a millimetre after three seconds.
- The solver: water at rest stays at rest, a falling lump keeps its speed, none is lost.
- The pool: a still pool over a rough floor stays still to the last digit, water is neither made nor lost, a wall of water runs
  out over a dry floor as fast as the known answer says, and a ring from a drop travels at the speed its length has.
- The flood hall: none of its water is lost, it settles level and as deep as that much water lies, a lump without weight stays
  where it is and grows round, it stands against the wall that comes toward it and against the other when the ring slows, and the
  pipe gives as many litres as it should. These need a graphics card, so on GitHub they run in the Pictures workflow (`-f tests=`).
- **Flashes**: water glints. The flash limit counts bright things that come and go together, and a fountain's glints are far
  below a quarter of the picture; the wide test of the effects takes the fountain in.
- **Reduce motion**: the jet is shut and the pool lies still.
- **That the game takes it**: a shader may read sixteen pictures, and the surface shader's own two groups hold fifteen. The look brings
  its own small group in place of the second (`light_layout`), and a test makes it with the game's real groups. (2026-12-26: with
  stand-in groups in every test nobody saw that the game refused it, and the fountains stood dry.)
- By eye: beside slow-motion films of real fountains, picture by picture.

## 8. What is simplified, said plainly

- A splash does not know what stands in its way: a hand or a wall does not part it. Drops that leave the pool vanish.
- Real drops are slowed by the air, small ones more. Here the lumps of a jet fall behind as they do and come apart, but where they
  land is worked out without the air. Wind moves only the mist.
- Water that runs over a rim is a few round streams, not one broad sheet, and what runs down the outside of a bowl is not shown.
- A pool never runs dry from its own spouts, and a spout needs no pipe: the water comes from the ship's round and goes back to it.
- The pool's water has one height at each place, so its surface cannot turn over. What turns over is a splash.
- The water in the pipe is not simulated. It is there when it is wanted.
