# Surface relief: stones, bark, bricks and boards that stand out

Code: `src/renderer/surface_relief.rs`, `assets/shaders/pbr/89-surface-relief.wgsl`; asked by `ground_detail`
(`20-surface-detail.wgsl`), and by the home's patterns, the ship's looks (type 29) and bark (type 22) in
`90-fragment-main.wgsl`. Data: `data/materials/surface_relief.ron` (reloads live), and `joint_mm`, `round_mm`,
`uneven_mm` and `grain_mm` in `data/ship/looks.ron`.
Checked against the code: 2026-12-23.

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
| Plaster, concrete, cob, soil, straw, wood, leather | bumps 25 times as wide as they are high, which lean the surface and do not shift it | `grain_mm` |

Two more things come with it. No two bricks or slabs lie quite level (`uneven_mm`), so each catches the light its
own way. And rain fills what is low first, so stones stand out of a puddle and snow lies between them
([open-sky.md](open-sky.md)).

The relief flattens out from 9 metres to 15, and wherever a pixel is as wide as it is deep, so nothing pops in.
Away from a joint a wall costs one look at how far the joint is.

## Settings and modes

Settings > Graphics > Surface relief: Full (8 to 32 steps down, 8 back out to the Sun), Simplified (4 to 8, no
shade between the stones) and Off (flat pictures, as before). The dev request `{"surface_relief":"off"}` is the red
twin. It needs no memory: the heights were there.

## Checks

`surface_relief_tests.rs` runs the shader's own functions on a graphics card and compares them with shapes worked
out by hand: the bottom of a joint seen at 45 degrees, its far wall facing you, the shade its near wall throws, a
25 mm seam hiding the sheet behind it, a 40 mm step in the ground, and the way a picture's coordinates run over a
surface. Each was seen failing with a fault put in.

**Cost** on the RTX 4070 at 2560 x 1440, on and off in one running game: 0.1 to 0.2 ms on the front promenade, in a room at
night and in a forest.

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
