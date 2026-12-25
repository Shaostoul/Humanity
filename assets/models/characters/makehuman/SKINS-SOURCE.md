# People's skins: where they come from

Made by `scripts/gen-makehuman-skins.js` (HumanityOS, bodies from bones, 2026-12-24) from MakeHuman's
photographic skins. Do not edit these files by hand: change the converter and run it again. The bodies:
`SOURCE.md`; the clothes, hair and face details: `LOOK-SOURCE.md`.

## Licence

Dedicated to the public domain under **CC0 1.0 Universal**
(https://creativecommons.org/publicdomain/zero/1.0/). Each skin's material file opens with: "This asset
was explicitly released as CC0 in september 2020." The full record, with CC0's operative words:
`LOOK-SOURCE.md`; the finding: `docs/reference/findings/2026-11-08-character-assets.md`.

## Sources

From the asset pack `makehuman_system_assets_cc0.zip` (SHA-256 `b542127a8e25547c7c29c19f2d1d2adb9a664c80396ecd694095dbc8028a0107`), each file checked against the
CRC-32 the zip records:

  - `skins/middleage_african_female/middleage_darkskinned_female_diffuse.png` `c3c9ab972ad46fbda64cedfd1d0a626c2a8e739fd345c4c349102eaacc947699`
  - `skins/middleage_african_male/middleage_darkskinned_male_diffuse.png` `ced478cfdd2b86391f0f92a4408b287ad70adb0dd0e9271ba606d0b028b47c6b`
  - `skins/middleage_caucasian_female/middleage_lightskinned_female_diffuse.png` `bcb9c2c8ace23880bc4407602a249abbcf4608b6ba0894e423b031913012a363`
  - `skins/middleage_caucasian_male/middleage_lightskinned_male_diffuse.png` `3f94f3f6a5cab92dedf5cce392a87332312fc435f1cb44c6e7b897daef9a5fbb`
  - `skins/old_african_female/old_darkskinned_female_diffuse.png` `816103ffe714803ca577e39eeceaadb9e9c67595dc12ee6df0b602d9cf59d158`
  - `skins/old_african_male/old_darkskinned_male_diffuse.png` `4bcc74baf88f28a0ac4887f22d3cf395bbcb60810121697dafbf0bf3293d0e72`
  - `skins/old_caucasian_female/old_lightskinned_female_diffuse.png` `00c45246c145562b917371e92de44a1fe394bc5f4bd91418addf24b6adff5e9d`
  - `skins/old_caucasian_male/old_lightskinned_male_diffuse.png` `dfb2310ed3e0ad024ea7a3ad321215e2e9e2994cca64043d9f3d07c6543ec847`
  - `skins/young_african_female/young_darkskinned_female_diffuse.png` `96aa4a96b247fc90d371587bb88e6ae3bfc77e83f5126f17e6bbb713aa200470`
  - `skins/young_african_male/young_darkskinned_male_diffuse.png` `e3f0dbb634e4c68561338f0087f7a122444e84ec56df102212f1222aa12e4d50`
  - `skins/young_caucasian_female/young_lightskinned_female_diffuse.png` `b2a6ac8cd4f9febdb447368e29c76cd68410bb66e46d9dcfa2d5f75126eea8fc`
  - `skins/young_caucasian_male/young_lightskinned_male_diffuse.png` `862a26e335e958b70534cb5f0d7c47ef30ab148a56c42b3e9da969cf76f12963`

## What was made

12 skins (`data/characters/skins.ron`), 128.0 MB: each the picture beside the relief worked out
from it (`scripts/lib/skin-texture.js`), every level down to 4 texels a half, BC7 (sRGB) by our own
encoder. From the collarbones to the knees each is plain, the picture's own mean colour: everyone in the
game is dressed, and nothing under the clothes is shipped. Level 0 against its source, peak
signal-to-noise ratio in dB (about 40 and over is hard to tell apart), and how steep the relief is on
the average:

  - `skin_young_female_light`: colour 48.97, relief 51.37, slope 0.0198
  - `skin_young_female_dark`: colour 51.71, relief 51.31, slope 0.0235
  - `skin_young_male_light`: colour 50.37, relief 51.44, slope 0.0151
  - `skin_young_male_dark`: colour 51.33, relief 51.41, slope 0.0238
  - `skin_middle_female_light`: colour 50.49, relief 51.18, slope 0.021
  - `skin_middle_female_dark`: colour 50.82, relief 51.35, slope 0.0222
  - `skin_middle_male_light`: colour 50.25, relief 51.26, slope 0.0199
  - `skin_middle_male_dark`: colour 51.83, relief 51.42, slope 0.0248
  - `skin_old_female_light`: colour 49.16, relief 50.75, slope 0.0301
  - `skin_old_female_dark`: colour 51.27, relief 51.27, slope 0.0229
  - `skin_old_male_light`: colour 48.72, relief 50.42, slope 0.0348
  - `skin_old_male_dark`: colour 51.01, relief 51.32, slope 0.0264

## Output hashes (SHA-256)

`node scripts/gen-makehuman-skins.js --check` compares the files with these when the sources are not on
the machine.

- `assets/models/characters/makehuman/skins/skin_young_female_light.dds` `60caadbfdc2efed9b911c22d77e684dbcb651cd798cc768da5fce94837cbcb71`
- `assets/models/characters/makehuman/skins/skin_young_female_dark.dds` `77c63d008fd56cc8c64e024da1f9654317a48479cbdbea676f643a2b7dde9146`
- `assets/models/characters/makehuman/skins/skin_young_male_light.dds` `40f06ae89745129a5f59371dd6ffa27ff6af4613d77116c0642046ca9d7243da`
- `assets/models/characters/makehuman/skins/skin_young_male_dark.dds` `f882f15b54fc17fd823bff89e3c9a24d1a3cd0e1fc7f2a123195b7cdeed56c6b`
- `assets/models/characters/makehuman/skins/skin_middle_female_light.dds` `ac5028fa006474548fc7d6ee963f409e7cb10a50024d034398516fc5b6f3869b`
- `assets/models/characters/makehuman/skins/skin_middle_female_dark.dds` `960925205e5eb7ae72c46f171b0ca6c6681d09fd69c6f6fff9ff53229772e88e`
- `assets/models/characters/makehuman/skins/skin_middle_male_light.dds` `8d19933af35c19eb42a9e907614edf7ed3be19eab7ba1fb676cf0dd421160011`
- `assets/models/characters/makehuman/skins/skin_middle_male_dark.dds` `91ef0222256a0c0a1b40f6fa237985b819032a76f4c1cce4ca72785dbc934f64`
- `assets/models/characters/makehuman/skins/skin_old_female_light.dds` `0e04268dff83c656fe612917f13d7c5b571f7970c84f2982cfe43119fdc36a9a`
- `assets/models/characters/makehuman/skins/skin_old_female_dark.dds` `9c65456a2433e1581cdc6ee29da508fec44ad73793ddd88ae5495559c9120bc2`
- `assets/models/characters/makehuman/skins/skin_old_male_light.dds` `411370638d94405977127e8fd7277b6f7171e0b8ecf984a9c0133dfaf3edbcd7`
- `assets/models/characters/makehuman/skins/skin_old_male_dark.dds` `8fc2482922f85df32a11cc421a435f47883a8be3a888aad56d30a305188a72f5`
- `data/characters/skins.ron` `37d8da7b860f37fce2490198f0bb8fcc2e1bf71f5ee5157b664f205e3581bee8`
