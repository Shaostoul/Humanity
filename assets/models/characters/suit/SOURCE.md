# The space suit: where it comes from

Made by `scripts/gen-suit.js` (HumanityOS, bodies from bones, 2026-12-24). Do not edit these files by
hand: change the converter and run it again.

## Licence

Our own design, under **CC0 1.0 Universal** (https://creativecommons.org/publicdomain/zero/1.0/), like the body it is
cut from: MakeHuman's base mesh, CC0 (`../makehuman/SOURCE.md` has the record and the inputs' hashes).

## What was made

4413 bound vertices (366 of them spanning the body where cloth would), 5109 drawn ones and 8588
triangles; a picture of 2048 texels a half, every level down to 4, BC7 (sRGB) by our own encoder. Level 0 against
its source, peak signal-to-noise ratio in dB (about 40 and over is hard to tell apart): colour 50.86, relief 41.41.

## Output hashes (SHA-256)

`node scripts/gen-suit.js --check` compares the files with these when the sources are not on the machine.

- `assets/models/characters/suit/skinsuit.bin` `092f33ae77076d05ad416a3feb25c423ce7b78c1ab1a5094c17e2dcac97b9532`
- `assets/models/characters/suit/skinsuit.dds` `8fd6983d751f482c26a6d8fd733359c8c969a9c5e9ba116a62681ce235c8cd25`
- `data/characters/suit.ron` `4501fa4e61223bb50cd9c8f5157241e9c4ceab935c58b2cddfb587b6964edd03`
