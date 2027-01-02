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

  - `skin_young_female_light`: colour 49.36, relief 51.35, slope 0.0199
  - `skin_young_female_dark`: colour 51.95, relief 51.26, slope 0.0234
  - `skin_young_male_light`: colour 50.39, relief 51.43, slope 0.0151
  - `skin_young_male_dark`: colour 51.19, relief 51.32, slope 0.0232
  - `skin_middle_female_light`: colour 50.24, relief 51.16, slope 0.0209
  - `skin_middle_female_dark`: colour 50.67, relief 51.32, slope 0.022
  - `skin_middle_male_light`: colour 49.9, relief 51.23, slope 0.0198
  - `skin_middle_male_dark`: colour 51.96, relief 51.37, slope 0.0242
  - `skin_old_female_light`: colour 49.81, relief 50.72, slope 0.0299
  - `skin_old_female_dark`: colour 51.28, relief 51.24, slope 0.0225
  - `skin_old_male_light`: colour 48.71, relief 50.38, slope 0.0346
  - `skin_old_male_dark`: colour 50.99, relief 51.27, slope 0.0258

## Output hashes (SHA-256)

`node scripts/gen-makehuman-skins.js --check` compares the files with these when the sources are not on
the machine.

- `assets/models/characters/makehuman/skins/skin_young_female_light.dds` `a9ce9d02cee80a677ab0900005ae0549de41e5bcda18944c3d91c7bd6e13b730`
- `assets/models/characters/makehuman/skins/skin_young_female_dark.dds` `3aebee922f7bd086275140f27e1d1a7a7a594be628fb41ac77101de798990ab7`
- `assets/models/characters/makehuman/skins/skin_young_male_light.dds` `74b729d9f6be1591d2c7fe253517010ec089438c4cc8620da8f54c720bbf1be3`
- `assets/models/characters/makehuman/skins/skin_young_male_dark.dds` `84a1b9b2122707a495b40c36f3959faafb17d9482e2740bf6ce2951dc5a60b2f`
- `assets/models/characters/makehuman/skins/skin_middle_female_light.dds` `e323f85132c54f09bceb497ee56ab6aff121d91648ba7d5487437f49aaf02929`
- `assets/models/characters/makehuman/skins/skin_middle_female_dark.dds` `fd2bf036761ef389dd3a26a60c98ac976a7f46ef1271c46887a640549e874bce`
- `assets/models/characters/makehuman/skins/skin_middle_male_light.dds` `f3b7a8aa8841b7a01eaa56fe8953dad3ef8f213d62782155bb1bf1b700862611`
- `assets/models/characters/makehuman/skins/skin_middle_male_dark.dds` `c86c8a43d9490a1379b0f758d17b2bdb07dc1378e02a8a2ad7400f4e14ce5ca8`
- `assets/models/characters/makehuman/skins/skin_old_female_light.dds` `a9d93bb493568d14a29f0af8df0118b21dd66ba9c35625bb9f94dfeceb636afb`
- `assets/models/characters/makehuman/skins/skin_old_female_dark.dds` `ffe0b1fc75aab89729ddb7aee08637e739101d2161c9a89ba6a7bf81ae1ef025`
- `assets/models/characters/makehuman/skins/skin_old_male_light.dds` `9f04ce8a5f6209867afc0847eb30018efd105bcc26e665d65afc609b26d8d59e`
- `assets/models/characters/makehuman/skins/skin_old_male_dark.dds` `8962089fd1926e3d0248e5f722151865681a48bd53379a9d568994b8233e5280`
- `data/characters/skins.ron` `7c32802b2a1e984025a98b129de5c28d02caf475942ad8b61106db766dc7c8c3`
