# The space suit: where it comes from

Made by `scripts/gen-suit.js` (HumanityOS, bodies from bones, 2026-12-24). Do not edit these files by
hand: change the converter and run it again.

## Licence

Our own design, under **CC0 1.0 Universal** (https://creativecommons.org/publicdomain/zero/1.0/), like the body it is
cut from: MakeHuman's base mesh, CC0 (`../makehuman/SOURCE.md` has the record and the inputs' hashes).

## What was made

4133 bound vertices (398 of them spanning the body where cloth would), 4820 drawn ones and 8028
triangles; a picture of 2048 texels a half, every level down to 4, BC7 (sRGB) by our own encoder. Level 0 against
its source, peak signal-to-noise ratio in dB (about 40 and over is hard to tell apart): colour 51.04, relief 41.79.

## Output hashes (SHA-256)

`node scripts/gen-suit.js --check` compares the files with these when the sources are not on the machine.

- `assets/models/characters/suit/skinsuit.bin` `b7a5ecd6f27871c98890ca8a56b7922c945440d69af2469dc76a4ff0700d0b9e`
- `assets/models/characters/suit/skinsuit.dds` `9e11a6d86de6332bb033698ca85c3d0f7a4fbdc1795cc8db96f97c70198fcc53`
- `data/characters/suit.ron` `55b37b822dd628a1b93dd96a113c60977db00bdfabd72b5d46341d9fd7ab8fb9`
