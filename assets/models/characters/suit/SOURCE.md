# The space suit: where it comes from

Made by `scripts/gen-suit.js` (HumanityOS, bodies from bones, 2026-12-24). Do not edit these files by
hand: change the converter and run it again.

## Licence

Our own design, under **CC0 1.0 Universal** (https://creativecommons.org/publicdomain/zero/1.0/), like the body it is
cut from: MakeHuman's base mesh, CC0 (`../makehuman/SOURCE.md` has the record and the inputs' hashes).

## What was made

4127 bound vertices (364 of them spanning the body where cloth would), 4817 drawn ones and 8014
triangles; a picture of 2048 texels a half, every level down to 4, BC7 (sRGB) by our own encoder. Level 0 against
its source, peak signal-to-noise ratio in dB (about 40 and over is hard to tell apart): colour 50.88, relief 41.8.

## Output hashes (SHA-256)

`node scripts/gen-suit.js --check` compares the files with these when the sources are not on the machine.

- `assets/models/characters/suit/skinsuit.bin` `752b6fb3a706ad196844523b4f6a7bc98266b046d0620bcc8405ed6e75933c76`
- `assets/models/characters/suit/skinsuit.dds` `465f57da13fe798a3d0b25020ccf6bd5178917f32ed5eada1f8e66a686ba025e`
- `data/characters/suit.ron` `67614ac4f78087bddbae706be33d8e49a6fd53721996e794c06a0c33a885d76d`
