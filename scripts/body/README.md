# The figure our people have, and how another is made

Our people stand on MakeHuman's numbered points, because clothes, hair, bones, sliders and skins all hang on those numbers. A better
figure is a list: how far each point goes from MakeHuman's own shape. `moves/<name>-<female|male>.bin` are those lists (`moves.js` has the
format), `PEOPLE` in `scripts/gen-makehuman-body.js` names the one people have, and `fit.js` makes them from a source.
What to do when the figure changes: [docs/design/bodies-from-bones.md](../../docs/design/bodies-from-bones.md), "The body people have, and
how it is swapped".

    node scripts/body/fit.js mhr              make the lists again (about 20 seconds a body)
    node scripts/body/fit.js mhr --check      do the lists match their maker?
    node scripts/gen-makehuman-body.js --body blender --out DIR     another figure's game files, to look at beside ours
    node scripts/body/measure.js              hands, feet, wrists, ankles and arms against measured people

`limbs.json` says how much of MakeHuman's own shapes our figure's limbs take on top of its list, so `measure.js` reads near 0.

## The sources

They stay out of the repository: `HUMANITY_BODY_SRC`, else `E:\HumanityOS\body-src\2026-12-31`. Files are read as numbers; nothing of
theirs is run, and none of their files, points or triangles is in the repository or the game.

| Name | File here | From | SHA-256 |
| --- | --- | --- | --- |
| `mhr` | `mhr/lod1.npz`, from `mhr-assets-v1-lod1.zip` | Momentum Human Rig, Meta, release v1.2.2: https://github.com/facebookresearch/MHR/releases/download/v1.2.2/mhr-assets-v1-lod1.zip, Apache License 2.0 | zip `2ce8cb91de90873ec80813a0c587344738496819ba3f09fefbc5393c40dc6e2e` |
| `blender` | `blender/human_base_meshes_bundle.blend`, from `human-base-meshes-bundle-v1.4.1.zip` | Blender Studio's Human Base Meshes; its own text: "All provided assets are public domain under the CC0 license." | zip `811f43accbb31a88266d932f8f5563b2d13586fca0ba2693aad1f5fe582b3515` |

**Licence of the lists.** `moves/mhr-female.bin` and `moves/mhr-male.bin`: Derived from MHR, Copyright (c) Meta Platforms, Inc. and
affiliates, Apache License 2.0; changed by HumanityOS. Licence text and changes: `assets/models/characters/makehuman/MHR-LICENSE.txt` and
`MHR-SOURCE.md`. `moves/blender-female.bin` and `moves/blender-male.bin`: from CC0 shapes, nothing owed. The scripts here are ours, under the
repository's own licence. The research: `docs/reference/findings/2027-01-01-mhr-body-licence.md`.

Used of MHR: its base shape, its triangles and the first 20 numbers of its build (each body at the 20 values nearest to ours, found by
the fit). Not used: its rig, weights, pose correctives and their network, heads, hands, faces. Used of Blender's: the two realistic
bodies with their sculpted detail. Not used: any rig.

## The steps (`fit.js`)

1. `template.js`: MakeHuman's own shape of our two bodies.
2. `sources.js`: the source as a dense surface. `sculpt.js`, `blend-mesh.js` and `blend-dna.js` read a .blend and work out its sculpted
   detail (three rounds of subdivision and the displacement grids); `source-files.js` reads .npz files and unpacks a .blend.
3. `fit-pose.js`, `pose.js`: our body posed as the source stands: the bones' turns, lengths and thicknesses, and for MHR the 20 numbers.
4. `drape.js`: our points laid on the source's surface, as the game draws it smooth, evenly spread; then brought back to our own pose.
   Head, hands and feet stay ours.
5. `finish.js`: both sides alike, our height, feet on the floor; the chest's tip and the place between the legs smoothed where a source
   has more there than a doll would (the rule: no such detail in any shape); MakeHuman's helper points carried along, so that clothes and
   joints follow. It prints the sizes and how well the triangles stand.
6. `toward.js`, inside that step: part of the way to the sculpted figure's fullness, on our own bones (`toward` in `SOURCES`; the man goes
   halfway, the woman not at all). It reads that figure's list, as the next one does.
7. `relief.js`, inside that step and for MHR alone (`bones` in `SOURCES`): the bones and muscles of the sculpted figure, as far as our points
   carry them (they lie 18 mm apart), at most 5 mm. It reads that figure's list, so after a change to it `fit.js blender` comes first.
