# The space suit: where it comes from

Made by `scripts/gen-suit.js` (HumanityOS, bodies from bones, 2026-12-24). Do not edit these files by
hand: change the converter and run it again.

## Licence

Our own design, under **CC0 1.0 Universal** (https://creativecommons.org/publicdomain/zero/1.0/), like the body it is
cut from: MakeHuman's base mesh, CC0 (`../makehuman/SOURCE.md` has the record and the inputs' hashes).

## What was made

4413 bound vertices (398 of them spanning the body where cloth would), 5109 drawn ones and 8588
triangles; a picture of 2048 texels a half, every level down to 4, BC7 (sRGB) by our own encoder. Level 0 against
its source, peak signal-to-noise ratio in dB (about 40 and over is hard to tell apart): colour 51.02, relief 41.41.

## Output hashes (SHA-256)

`node scripts/gen-suit.js --check` compares the files with these when the sources are not on the machine.

- `assets/models/characters/suit/skinsuit.bin` `3de371c2ec452b9a2c4e91edcd19ce259989fb36a0a25b3d042489d23d23b9fa`
- `assets/models/characters/suit/skinsuit.dds` `208de5468bb1cb22cec99e7f5c8dbad595af7bccf1326b8d01c22be28928eb4a`
- `data/characters/suit.ron` `fd35608ac3f55dcd6821fcaaba71ccaa8b62ee20eb4f2b9336111b9cf11c456e`
