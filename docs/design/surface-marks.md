# Surface marks: stains, scorches, prints and wear

Code: `src/renderer/surface_marks.rs`, `assets/shaders/pbr/87-marks.wgsl`, `src/engine/marks.rs`,
`src/engine/tread.rs` (grass), `grass_leans` in `assets/shaders/pbr/00-bindings-vertex.wgsl`;
`src/renderer/path_stones.rs`, `assets/shaders/pbr/87-path-stones.wgsl` (glowing stones).
Data: `data/marks/` (`kinds.ron`, `feet.ron`, `placed.ron`, `paths.ron`, `levels.ron`).
Checked against the code: 2026-12-24.

A place people live in is marked by them: mud by the door, a ring where a cup stood, prints across fresh
snow, black ground where a fire burned. Before this every floor was as clean as the day it was made.

## How it works

1. **Gathering** (`engine/marks.rs`, once a frame). Three sources: the marks a place has by its data
   (`placed.ron`), the scorched ground under every campfire, and the prints feet leave. Each is kept in a frame
   that does not move under it (the home's, or the planet's in f64) and turned into the render frame.
2. **Finding** (`surface_marks.rs`). The nearest marks go into one storage buffer (group 0 binding 14) with a
   hashed table of 1 m cells, made again every frame. A pixel reads one cell of it.
3. **Drawing** (`87-marks.wgsl`). The surface shader works each mark's shape out where it lies and lays it on
   the surface BEFORE any light is added up. So a wet mark shines, soot swallows the light, a print has a lit
   side and a shaded one, and rain and snow (84-ground-cover.wgsl) then lie over it all.

There are no pictures: a kind is a shape (a pool, a splash, soot, a shoe's sole, a bare foot, a scuff) and what
it does to the surface. So a mark is sharp at any distance, takes no video memory, and no two are alike.

## Prints

The feet's solver (`humanity-animation`, `feet.rs`) says when a foot comes down and where its sole is. What it
leaves is `leaves` in `engine/marks.rs`, by the numbers in `feet.ron`: snow deep enough takes a print, wet ground
takes a softer one and dirties the soles, and dirty or wet soles then mark the next floor, fainter each step.
Prints fade over the second half of their life and the oldest go first past `keep`. Only people near enough to
have their feet solved leave them.

## Grass

On a planet the same steps push the grass over (`engine/tread.rs`, the numbers `grass` in `feet.ron`). Every tuft
within 32 cm of a sole leans away from it and the way the foot goes, about its own foot, and stays down while
the foot stands there. When it lifts, most of the lean springs back within seconds; the rest was broken down and
rises over four minutes, so a walk through a meadow leaves a path that closes behind you.

The lean is worked out for each tuft that is drawn, where its place is worked out anyway, from a grid of the
steps near it: with no steps near, nothing is asked. It goes to the graphics card in two numbers a tuft already had to
spare. Only the strands near the eye are tufts (22 m); the grass past them is part of the ground.

## Glowing stones

Pebbles of glass and glaze set in warm sand, which drink the day's light and glow after dark: on every street of every ring of the ship.
The operator, 2026-12-24, on a photo of such a path: "like this is an option for a simple sparkle effect." And the same
night: "For the sake of visual beauty let's just do the whole ship, not just the town. That way when we fly around
everything looks stunning."

- **No picture and no list.** The streets lie on a regular lattice, so the shader works out from a spot which sidewalk it
  is on, as it does for the street lamps ([ship-generator.md](ship-generator.md), section 9), and then which stone: a net
  of 3.8 cm squares, a stone in some of them, its size, outline, color and brightness from the square's own number. So
  everybody sees the same stones, nothing is sent, and the sidewalk overhead costs what the one underfoot does.
- **The pattern and the stones are two things.** The pattern says how thick they lie at a spot (`Drifts`, `Swirls`,
  `Waves`), the kind what they are. Kinds, sidewalks (which side of which street, how wide) and what a town may be dealt
  are rows of `data/marks/paths.ron`; only a new pattern is code (`path_pattern`).
- **Towns differ.** Each ring has eight towns, and each is dealt a pattern and a tint by its number, never its
  neighbor's.
- **Three distances, one light.** Near, each stone is drawn, never narrower than a pixel and as much dimmer. Further,
  where a square is smaller than a pixel, the pixel takes the average of its stones and a chance of being brighter or
  dimmer, less of it the more stones it holds, and none past about 100 m. Far, where a sidewalk is thinner than a pixel, the
  pixel takes as much of it as it covers, fading to its sides. So a path glimmers as you walk, the land overhead is a fine
  net, and neither flickers. Tests run the shader and add the light up at each distance.
- **The glow** is full by day, brightest to the eye at dusk, falls to about a third (`held`), half of the way every two
  hours (`halves_h`), and stays there until morning. It is far brighter than real glow stones are: a street lamp would
  drown those. The light they would throw on people and walls is left out, for it is weak beside the lamps.
- **By day** they are what the street is bright with: each of a kind's four colors has one for the day and one for the
  night, and one stone in twenty is polished and glints as you pass. The sand has grains and is darker right beside a
  stone, so that the stones sit in it.
- **No strong stripes.** Swirls and waves are light and dark bands, and more than five clear pairs over more than 40% of
  the view can harm some people ([the finding](../reference/findings/2026-12-23-flash-and-pattern-limits.md), B5). So
  whorls stand apart with loose stones between them, and the waves are 80 cm wide. On a sidewalk 2 m wide they then stay
  under the limit from every height, also on a wide screen (30% and 34% at the worst); over a whole street they would
  not. A test looks at the widest sidewalk of the file, and nothing flashes or moves.
- **Kept off the road.** Roads get lines and reflectors, not art, so that they are read at once.

The idea of counting how many small lights share a pixel is from Zirr and Kaplanyan 2016, "Real-time Rendering of
Procedural Multiscale Materials". `just snapshot glow_stones` draws a ring's streets with the shader itself, without the
game.

## Road lines

What is painted on the streets of the ship, beside the glowing sidewalks: a dark road, white lines at its sides, yellow
dashes down the middle of Main Street (a lane each way), bars where people cross, and reflectors between the dashes. The
streets round the ring are one shared lane, so they have no line in their middle.

- **Rows of the same file**, `roads` in `data/marks/paths.ron`: a color from here to there across a street and along it,
  whole or cut into bars and dashes. The kinds of street are `Main`, `Round` and `Crossing`, the squares where they cross.
- **Worked out from the spot**, as the stones are (`87-road-paint.wgsl`): how much of a pixel a line covers is a sum, so
  a line is as much of the road from far off as from near. Paint wears thin in patches.
- **Reflectors** send a lamp's light back the way it came: the road lights up ahead of whoever carries the lamp, a third
  as much one degree beside it, and next to nothing from five degrees on. They glow for nobody else and cost nothing where
  no lamp shines. They stand for the glass studs of real roads.
- **No crossing has more than five bars**, for the same limit on strong stripes as above; a test counts them.

## Glowing grass

Real blades stand on the strips beside every street of the ship. After dark their tips glow, and where a foot comes down
they swell brighter and fade again over a few seconds.

- **Where they stand**: `grass` in `data/marks/paths.ron` (which strips, how many tufts, how tall, what color). Each tuft's
  place comes from its own square of ground, so everybody sees the same ones and nothing is sent
  (`src/engine/street_grass.rs`). The blades are the planet's (one shared tuft drawn many times,
  `src/renderer/grass_draw.rs`) and follow the same settings for grass: cover, detail and distance.
- **How they glow**: a row of `glows` in `data/plants_visual.ron`: color, brightness, how long after dusk they are awake,
  how much brighter a step makes them, how far from the sole, how fast it rises and fades. The dawn puts them out.
  Garden plants that glow get a row of their own there later.
- **It is brighter than life, on purpose.** Some mushrooms glow, and since 2024 a petunia on sale in the United States
  shines a faint green with a mushroom's genes. These colors and this brightness are the ship's own breeding.
- **Feet** are the ones that bend the grass (above), now remembered aboard too, by where they are in the ship.
- **It never flashes.** A step may not rise faster than 0.3 s nor fade by half in less than 0.8 s, whatever the file says, and
  steps together never light a tuft more than one can. A test walks, runs and marches on the spot and counts.
- **Far off** no tufts are drawn, and the ground shines as much as they would, so the strips stay part of the fine net the
  land overhead makes. A test adds up the drawn tuft's glowing leaf and compares.
- **Settings > Graphics > Glowing plants**: from 0 (none, the grass stays) to 2.

## Settings and modes

Settings > Graphics > Surface marks: Full (512 marks to 60 m), Simplified (128 to 20 m), Off (nothing is worked
out, and grass on a planet stands still). Glowing stones and the grass beside the streets are the same in Full and
Simplified, and gone in Off. The dev request `{"marks":"off"}` is the red twin.

## What it costs

On the RTX 4070 at 2560 x 1440, off, on and off again in one running game with a few dozen marks in view: 0.0 to 0.2 ms, which
is no more than the readings differ by themselves. (Measured 2026-12-23; not yet with all 512.)

## Rules

- A mark is the picture only. Prints are neither saved nor sent: each player's game leaves its own.
- A new kind is a row in `kinds.ron`; only a new SHAPE is code (`mark_shape`, and `Shape`).
- Marks lie on things that stay put. People, screens, the sea and what is seen through take none.

## Not built yet

- Marks people make on purpose (paint, chalk, a poster or a sign): the kinds have no picture.
- Colored lines that show the way, and signs laid in glowing stones.
- Ferns, mushrooms and trees that glow, and a night garden with fireflies.
- Blood, bullet marks and blade cuts: combat says where it hit, nothing asks for a mark there yet.
- Prints of animals and tyres made as they move, and grass that parts for them; other players' prints when their feet are not solved.
- Marks on things that move (a vehicle's mud).
