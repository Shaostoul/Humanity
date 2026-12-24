# Surface marks: stains, scorches, prints and wear

Code: `src/renderer/surface_marks.rs`, `assets/shaders/pbr/87-marks.wgsl`, `src/engine/marks.rs`,
`src/engine/tread.rs` (grass), `grass_leans` in `assets/shaders/pbr/00-bindings-vertex.wgsl`.
Data: `data/marks/` (`kinds.ron`, `feet.ron`, `placed.ron`, `levels.ron`).
Checked against the code: 2026-12-23.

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

## Settings and modes

Settings > Graphics > Surface marks: Full (512 marks to 60 m), Simplified (128 to 20 m), Off (nothing is worked
out, and grass stands still). The dev request `{"marks":"off"}` is the red twin.

## What it costs

On the RTX 4070 at 2560 x 1440, off, on and off again in one running game with a few dozen marks in view: 0.0 to 0.2 ms, which
is no more than the readings differ by themselves. (Measured 2026-12-23; not yet with all 512.)

## Rules

- A mark is the picture only. Prints are neither saved nor sent: each player's game leaves its own.
- A new kind is a row in `kinds.ron`; only a new SHAPE is code (`mark_shape`, and `Shape`).
- Marks lie on things that stay put. People, screens, the sea and what is seen through take none.

## Not built yet

- Marks people make on purpose (paint, chalk, a poster or a sign): the kinds have no picture.
- Blood, bullet marks and blade cuts: combat says where it hit, nothing asks for a mark there yet.
- Prints of animals and tyres made as they move, and grass that parts for them; other players' prints when their feet are not solved.
- Marks on things that move (a vehicle's mud).
