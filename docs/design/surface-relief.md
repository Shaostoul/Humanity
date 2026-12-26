# Surface relief: stones, bark, bricks and boards that stand out

Code: `src/renderer/surface_relief.rs`, `src/renderer/soft_edges.rs`, `assets/shaders/pbr/89-surface-relief.wgsl`; asked by `ground_detail`
(`20-surface-detail.wgsl`), and by the home's patterns, the ship's looks (type 29) and bark (type 22) in
`90-fragment-main.wgsl`. Data: `data/materials/surface_relief.ron` (reloads live), and `joint_mm`, `round_mm`,
`uneven_mm`, `grain_mm`, `edge_mm` and `detail` in `data/ship/looks.ron`.
Checked against the code: 2026-12-24.

A photograph of gravel laid on flat ground looks right from above and wrong from everywhere else: the stones do
not hide what is behind them, and no sunlight catches their sides. The same goes for the joints of a brick wall.
Within 15 metres of you, both now have their depth.

## How it works

The line of sight is followed past the flat surface, down into its heights, in small steps until it goes under
them. The place it meets is what is drawn there: its colour, its lean, its gloss (parallax occlusion mapping,
Tatarchuk 2006, "Dynamic Parallax Occlusion Mapping with Approximate Soft Shadows", I3D). From that place the way
to the Sun is followed the same way, so a stone shades the hollow beside it.

Where the heights come from:

| Surface | Its heights | How deep |
|---|---|---|
| A planet's ground | the alpha of its photographs (`derive_height`, [ground-materials.md](ground-materials.md)), the two commonest materials of a place weighed together | `ground_mm`: 8 mm of sand to 60 mm of broken rock |
| Bark | the picture grown for each kind of tree | `kinds`, "bark": 14 mm |
| Bricks, boards, slabs, shingles, fences, a roof's standing seams | the pattern itself, worked out exactly: which plate, how far to the nearest line | each look's own, in `data/ship/looks.ron` |
| The home's painted panels | the same, on their one-metre grid | `kinds`, "panels" |
| Turf, wood, leather, a planted roof | bumps 25 times as wide as they are high, which lean the surface and do not shift it | `grain_mm` |
| Field stone, render, cob, brick, concrete, paving, bare soil, rust, painted walls | bumps on bumps (below), which lean it too | `detail` |

Two more things come with it. No two bricks or slabs lie quite level (`uneven_mm`), so each catches the light its
own way. And rain fills what is low first, so stones stand out of a puddle and snow lies between them
([open-sky.md](open-sky.md)).

The relief flattens out from 9 metres to 15, and wherever a pixel is as wide as it is deep, so nothing pops in.
Away from a joint a wall costs one look at how far the joint is.

## Soft edges

Nothing made or broken has an edge as sharp as paper: a sawn board is rounded by a millimetre or two, a field stone by a
centimetre, and that thin round is what catches the light and tells an eye how large and how solid a thing is. A game's box has
none, so it looks like folded card.

When a mesh of flat faces goes to the graphics card, each corner of a face is told how far it lies from that face's hard
edges (`soft_edges.rs` `mark`). A distance runs evenly over a flat face, so every pixel has its own, exactly, and within
`edge_mm` of an edge its direction leans round by half the edge's angle (`edge_lean`). No more triangles, and no more memory: the
direction and the distances share the direction's own three numbers. An edge thinner than a pixel keeps its share of that pixel's
light, so it neither shimmers nor goes out. An inner edge, a shelf on its wall, stays sharp. The outline stays straight. One box stretched to many sizes (doors, lift
cars, crates) has them too: all its edges are right angles, so how fast a distance grows says how far it was stretched.

## Detail at every size

Stone, plaster and rust have bumps, smaller bumps on them, and so on down. A surface with a `detail` has as many
sizes, each 2.17 times narrower than the last, as the pixels can show (`detail_at`: simplex noise, Perlin 2001). It is worked
out at the pixel from the place on the thing itself, so it never repeats, needs no picture, and stays put when the thing moves; of two
copies of one stone each has its own. A size fades out before it is as small as a pixel. The one height leans the light, lightens the
tops and polishes them, since a real top is worn where its hollow is not.

## Lived in, by rule

What years leave on a thing has reasons, so the shader looks for the reasons instead of having marks placed by hand
(`91-lived-in.wgsl`, 2026-12-24):

| What | Where it comes | It reads |
|---|---|---|
| moss | tops, over their edges, joints, the foot | which way the surface faces, its edges' distances, the map from above |
| lichen | round colonies on bare stone in the open | whether the sky is open over it |
| splashed soil | the lowest 20 cm of what stands out of doors | how high it is over the ground 45 cm beside it |
| streaks | down from an upper edge the rain reaches | the edges' distances |
| worn paint | outer edges | the edges' distances |
| dust | tops and inner corners, indoors | the same, and that something is overhead |

The view from above that the sky's light and the rain already have (`stands_over`, 82-from-above.wgsl) tells both how
high a spot is over the ground beside it and whether anything covers it, on a ring and on a planet alike. Two sizes of
noise break every border up, so no rule shows as a line; where the surface has bumps of its own that wide, they are the smaller
one, so moss lies in the very hollows the light shows, and nothing is worked out twice. How much of each a material has is `lived` in its row, 0 to 1.
Not there yet: one number for a whole home, from new to lived in; hands and feet (a door's handle side, the middle of a step).

## Settings and modes

Settings > Graphics > Surface relief: Full (8 to 32 steps down, 8 back out to the Sun), Simplified (4 to 8, no
shade between the stones) and Off (flat pictures, as before). Soft edges and detail come with Full. What time leaves is off until its
pictures are approved (2026-12-25): `lived: true` in the level "full" of `data/materials/surface_relief.ron` turns it on, and its words in
Settings then say so again. The dev request `{"surface_relief":"off"}` is the red
twin; `{"soft_edges":"0"}` and `{"fine_detail":"0"}` leave out one of them, `{"lived_in":"1"}` puts what time leaves in, "0" takes it out. It needs no memory: the heights were there.

## Checks

`surface_relief_tests.rs` runs the shader's own functions on a graphics card and compares them with shapes worked
out by hand: the bottom of a joint seen at 45 degrees, its far wall facing you, the shade its near wall throws, a
25 mm seam hiding the sheet behind it, a 40 mm step in the ground, and the way a picture's coordinates run over a
surface; and what time leaves, at seven places where something belongs and ten where nothing does (moss on a top and not indoors,
soil at the foot and not a metre up). Each was seen failing with a fault put in.

**Cost** on the RTX 4070 at 2560 x 1440, on and off in one running game: 0.1 to 0.2 ms on the front promenade, in a room at
night and in a forest.

Soft edges and detail, measured 2026-12-25 on the RTX 4070 at 2560 x 1440 with the operator's own graphics settings, on, off and on
again in one running game: 0.6 to 2.2 ms a frame over nine views (the paving 0.6, the mess hall 0.7, Main Street 1.0, a lamp at midnight 1.0,
the town hall's front 1.3, its wall 1.4, lit windows at midnight 1.7, the stone wall 1.9, the town hall close by 2.2). The limit agreed
was 2 to 3 ms.

Lived in, the same day over the same views, on top of soft edges: 0 to 0.9 ms, and 4.6 ms close to the stone wall, which is too much and has to
come down before it is switched on.

## Limits


- The surface's shape does not change, so its outline is flat: a brick wall's corner is a straight edge, and a
  cobble at the crest of a hill does not break the skyline. Stones big enough for that are to be real shapes
  (the last step of [renderer-roadmap.md](renderer-roadmap.md) section 8).
- Only the Sun, the Moon or the ship's sunline is followed back out. A lamp catches the sides of the bricks but
  their joints throw no shade under it.
- What stands on the ground stands on the flat surface, up to 6 cm over the lowest of the rock.
- Shadows of other things fall on the flat surface, not down into the relief.
- Furniture and machines from a model file have a relief of their own, which only leans the light.
- The depths are judged by eye, not measured.
