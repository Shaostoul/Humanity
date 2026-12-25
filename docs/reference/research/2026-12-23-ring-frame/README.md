# What holds a ring's hull against its own air, and how wide the roof's vaults should be (2026-12-23)

Colony spaceship asked for the size, the place and the weight of the frame that carries the air's push on the hull to the
roof's columns. Every figure is derived by `frame.js` beside this file (`node frame.js`, a few seconds) from the
generator's rules, unless marked J (judgement). An independent check solved it its own way twice. It agreed on the girders to a part
in a thousand and on the recommendation, and found the mistakes listed at the end, corrected here.

## The answer

1. **Put a glass vault over every street** (74 m wide, rising 18.5 m) in place of one over every third (222 m wide,
   rising 36 m). *Proposal, the operator's to judge by eye.*
2. **Stand the columns along the back fences,** two to a plot, 1.6 m across. Then no street, hangar hall or taxiway has a
   column in it.
3. **Carry the push on girders 5 m deep under the hangar halls' floor.** Nothing crosses a hall. The floor zone grows from 2 to 5 m.
4. **It makes a ring 7% heavier** than the generator counts today. Keeping the roof as drawn makes it 32% heavier.

## The job

The air pushes the hull out with 10.3 t on every square metre, and lifts the roof as hard. The columns tie the two
together. The hull's steel is sized for the weight in the ring only, so between the columns something else must carry
the air's push along to them, like the girders under a bridge. Today's rules have no such thing, and the columns stop at the street.

The hull could do it with its own hoop only by growing a tonne for every tonne it holds.

## Why the vaults' width decides it

A girder's bending grows with the square of the distance between its columns. Whole rings, in tonnes a square metre of floor,
everything counted (11.08 is what the generator counts today, with no gutters, columns, frame or ribs on the edge walls):

| Roof | Girders | Roof | Frame | Hull | Edge walls | All |
|---|---|---|---|---|---|---|
| 222 m wide, 36 m high (as drawn) | 2 m deep | 1.55 | 2.74 | 11.09 | 0.14 | 19.56, +77% |
| the same | 8 m | 1.55 | 1.36 | 8.09 | 0.18 | 15.22, +37% |
| the same | 15 m | 1.55 | 1.06 | 7.77 | 0.22 | **14.64, +32%** |
| the same | a web across every hall | 1.55 | 1.01 | 7.51 | 0.14 | 14.25, +29% |
| 222 m wide, 60 m high | 20 m | 1.54 | 0.90 | 7.45 | 0.10 | 14.05, +27% |
| 148 m wide, 40 m high | 12 m | 1.38 | 0.68 | 6.77 | 0.04 | 12.92, +17% |
| 74 m wide, 18.5 m high, over the streets | 5 m | 1.20 | 0.50 | 6.12 | 0.01 | 11.86, +7% |
| **74 m wide, 18.5 m high, over the back fences** | **5 m** | 1.20 | 0.49 | 6.11 | 0.01 | **11.83, +7%** |

The check also let the hull be thinner where the girders relieve it, which this page does not: 11.71 for the recommended roof and
14.26 for the one drawn. So the gap is 2.6 to 2.9 t a square metre, 100 to 110 million t a ring, whichever way it is built.

- **Making the hull and the deck work together** with the halls left open saves little: 15.34 with 8 m under the floor. **Stopping the
  columns at the deck** and standing them on the halls' walls is heavier: 16.06 with 15 m.
- **Deeper than 5 m gains little** at 74 m: 11.79 at 6 m and 11.74 at 8. At 2 m it is 12.33.
- **The rise matters at the ring's ends.** The last vault pulls the edge wall's top along the ring, and the air pushes the wall out.
  As drawn the pull wins by far: it would bend the last girders 2.5 times as hard as a column does. A vault that rises a
  quarter of its width, as master plan 3.21.3 first had it, nearly balances the two.
- **With valleys on the fences the last vault is only 40 m wide,** from the last fence to the edge wall. It must rise 6.5 m, not 10, so that
  it pulls as hard as its neighbour. Rising 10 m it would bend the last girders more than a column does and drag the last columns sideways.

## What else the narrower vaults change

- **The view changes both ways** (`view.js`, coated, with the gutters and columns as thick as they are). The share that gets through:

  | Degrees up | 5 | 10 | 20 | 30 | 45 | 60 |
  |---|---|---|---|---|---|---|
  | Toward the open end, a vault over each street | 16% | 50% | 66% | 73% | 80% | 83% |
  | Toward the open end, over every third | 41% | 58% | 69% | 77% | 78% | 79% |
  | Round the ring to its far side, over each street | - | - | 30% | 56% | 71% | 76% |
  | Round the ring to its far side, over every third | - | - | 5% | 31% | 50% | 59% |

  Low toward the open end more gutters stand in the way, so the wide roof is clearer there. Overhead and round the ring the thinner bars
  hide much less. *This page first said the view gets a little better toward the open end. That came from `open-view.js`, which takes a
  gutter as a line with no depth.*
- **A garden feels different.** Two columns stand on its back fence and a gutter runs over it, where today two gardens in three have
  neither near. `draw.js` draws both roofs to scale from a street, a garden, near the open end and over the homes.
- **The bars are half as thick:** 18 cm across, not 38.
- **The roof is lower:** its crown 48.5 m over the grass, not 66. The gutters stay at 30.
- **There are more gutters and columns:** 36 rows a ring in place of 11, 18,144 columns in place of 5,544, each 1.6 m across in place of 2.
- **Gutters need to be about 3 m deep** either way. The 1 m drawn today cannot span from column to column under any of these roofs.
- **A ring holds a fifth less air,** 53 kg over a square metre of floor in place of 67, so a hole empties it that much sooner.

## Why the back fences and not the streets

- **Streets:** the emergency vehicle takes the middle of a street (home-grid.md 12.2), where a column would stand.
- **Hangar halls:** a column line down a hall leaves 27 m each side, too narrow for a C-130J's 40.4 m wings. On the
  fences the columns come down between the halls, where the pods are.
- **Shared places get columns, and can be built round them.** Each fills a pair of rows standing back to back, so the fence line runs down
  its middle, two columns to every 55 m. Checked against `data/ship/shared_places.ron`:
  - *Town hall and square:* on the wall line between them, so the square itself stays open.
  - *The mall:* in the middle of its 8 m covered walk, with 3.2 m left on each side.
  - *The Commons:* at the back edge of a one-row Commons, inside one that fills both rows.
  - *The pasture:* a line of columns down the middle of the grass.

  With the valleys over the streets these places would be clear, but every 6 m street and every hangar hall would have columns
  down its middle. *This page first said all four stay clear. Colony spaceship found the mistake.*
- **The plots have room.** The house and the warm greenhouse fill the back edge from 34 to 55 m round. The garden's 34 m is
  free: columns at 3 and 30.5 m stand on its fence in every home design, and miss the pod below (38 to 48.8 m). They
  take 0.8 m of each garden. They are 27.5 m apart, and 35.5 over a cross path.

## The members

| Member | Where | Size |
|---|---|---|
| Columns | on the back fences, two to a plot (3 and 30.5 m from the plot's start), from the gutter through the deck and the works strip to the girder | a tube 1.6 m across (J), walls 13 cm (14 beside a cross path); each pulls 21,400 t |
| Girders | along the ring under each line of columns, the ring's whole length, from the hull to the halls' floor | 5 m deep; inner chord 0.86 m2 at a column, 0.35 on average; web 96 mm at a column, 51 on average |
| Ribs | round the ring from girder to girder, every 9.25 m | trusses 5 m deep |
| The halls' floor | on the girders and ribs | 15 mm of plate and its beams (J), in pieces |
| Last vault | from the last fence to the edge wall, 40 m wide | rises 6.5 m |
| Sliding joints | wherever a floor, a wall, a rib or a gutter runs round the ring; the glass seals take 3.4 mm a pane | the hoop stretches 0.17% when the ring is spun up and filled: 4.8 cm from one girder to the next, and 3.9 m more radius |
| Hull | radius 2,309 m, not 2,306 | 766 mm for its load, 770 on average with the girders' squeeze, not 722 |

**The weight:** the frame is 0.49 t a square metre of floor (girders 0.21, ribs 0.09, the halls' floor 0.20), gutters 0.11 and columns
0.13. A ring gains 29 million t and the ship goes from 0.89 to 0.95 billion t. A light year's hop takes about 336 GWh in place of 315,
and a charge on all 20 GW 17 hours in place of 16.

**The frame is sized for a ring full of air that is not spinning,** when the roof has no weight to help hold it down. That is the worst case.

**With the air gone the columns carry the roof instead,** 25 MN each. At 1.6 m across one standing free would buckle at 94 MN; at 1.2 m, with the same
steel, at 46. That is why they are wide and thin-walled.

## The gene vault on this frame

With the columns on the fences, none stands over the vault. It stands mid-hall on the girders:

- **Homes still stay over it,** and so do the hangars. Its middle goes under a girder, 34.5 m round from Main Street's middle and
  3.35 m aft of Street 19's.
- **The ring goes oval by about a metre** in its 4.6 km under the two vaults. It can be built that much the other way.
- **It adds up to 28 MPa to the hoop.** So the hull there is up to 16% thicker, falling away within 80 m along the ring and 200
  round. The girders and ribs near it are about four times as strong.
- **The steel round one vault:** about 38,000 t, nearly all of it hull.
- **Its twin** stands under the girder nearest half-way round, 4 m off exact opposite, which does not matter. It fits inside one plot's 55 m.

## Not settled

- **What the deck weighs.** The rules' 1.374 t a square metre is Drum 1's old 17.5 cm hull carried over. A count to this page's
  standard gives about 0.8 for a deck spanning a hall, its plate, the fire walls and the services. The rest, 0.6, is left for what stands
  on the underside (pods, craft, stores), which nothing else counts.
- **Craft locks** cut the hoop and at least one girder each. Rough guess of the check: 0.05 to 0.15 t a square metre. Not in the weights above.
- **Webs and chords against buckling:** a quarter is added for stiffeners (J). Not worked out piece by piece.
- **One vault failing alone.** If a vault loses its bars, its neighbour pulls the gutter between them sideways with about 80 MN at each
  column, and nothing resists it, so the next could follow. The roof as drawn is worse, about 440 MN. Unsolved in both.
- **The last row of columns without air** is pushed sideways by arches of unequal width. The tops there want bracing.
- **The edge walls' ribs** are taken 5 m deep (J).
- **The roof's arches** that hold it up without its air are scaled with the span (J).

## What the checks corrected

The first version kept the 222 m roof and put girders 15 m deep under the halls, 9% heavier. The first check found that it had:
1. never weighed closer columns against deeper girders, though its own table showed they win;
2. left out the end vaults' pull along the ring, which bends the last girders harder than anything else;
3. counted the halls' floor plate as part of the girders, though the hoop stretches it;
4. taken the girders' squeeze on the hull with the wrong sign, and added a tonne of hull for each tonne where it takes two.

The second check found that the sign was still wrong after the first correction, that the last vault is 40 m wide and not 74, that the
columns and gutters were sized for a spinning ring only, and that columns 1.2 m across are too slender without the air.
