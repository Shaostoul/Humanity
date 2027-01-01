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

  - `skin_young_female_light`: colour 49.45, relief 51.36, slope 0.0199
  - `skin_young_female_dark`: colour 51.94, relief 51.29, slope 0.0234
  - `skin_young_male_light`: colour 50.19, relief 51.44, slope 0.0152
  - `skin_young_male_dark`: colour 51.24, relief 51.34, slope 0.0233
  - `skin_middle_female_light`: colour 50.27, relief 51.17, slope 0.021
  - `skin_middle_female_dark`: colour 50.61, relief 51.34, slope 0.022
  - `skin_middle_male_light`: colour 49.71, relief 51.24, slope 0.0199
  - `skin_middle_male_dark`: colour 52.04, relief 51.38, slope 0.0243
  - `skin_old_female_light`: colour 49.76, relief 50.74, slope 0.03
  - `skin_old_female_dark`: colour 51.2, relief 51.25, slope 0.0225
  - `skin_old_male_light`: colour 48.7, relief 50.4, slope 0.0346
  - `skin_old_male_dark`: colour 50.86, relief 51.29, slope 0.0259

## Output hashes (SHA-256)

`node scripts/gen-makehuman-skins.js --check` compares the files with these when the sources are not on
the machine.

- `assets/models/characters/makehuman/skins/skin_young_female_light.dds` `89d99be05126f16e882d0f809fd1479ba432e6c1e680aa37dba54a076a134cd9`
- `assets/models/characters/makehuman/skins/skin_young_female_dark.dds` `b8ea61ba98c53059d405b20ae9ac93a53cdb364b4780684b688dec0cd2a49718`
- `assets/models/characters/makehuman/skins/skin_young_male_light.dds` `5d8b4493a8ba9d1b75fbf44eb4608799f0f847f0f930be30feec6f5f4e2966fb`
- `assets/models/characters/makehuman/skins/skin_young_male_dark.dds` `4169e5e8d6091414d5eeef11a12f69b713dac7fa656abd83db1da630f2f585ea`
- `assets/models/characters/makehuman/skins/skin_middle_female_light.dds` `98e1058b14eba3ae1b8c7579bfa8b0a7daa2dea2e1503d3e8192240d54ef5482`
- `assets/models/characters/makehuman/skins/skin_middle_female_dark.dds` `0425f578b14308e8ef282a280b6399a05299d17a37a27a4a8b2d6481e4087d6f`
- `assets/models/characters/makehuman/skins/skin_middle_male_light.dds` `2611596b9f49edca223ed4c8d40f5e173fef032460fba8b97cb222939347fbe8`
- `assets/models/characters/makehuman/skins/skin_middle_male_dark.dds` `dd9a3061d6e0b7044d828fb931d4650a3792dde30c23ddb586ea7aa5304f4e0e`
- `assets/models/characters/makehuman/skins/skin_old_female_light.dds` `5be53f1bb3d551899dd59b344ebe9b59a46471be684fe0a0af3ff030a3f4ac32`
- `assets/models/characters/makehuman/skins/skin_old_female_dark.dds` `81b0713d28bd8b941dc664ac0ee62c382eb6a478a90ef051e35e413d2ec6aff3`
- `assets/models/characters/makehuman/skins/skin_old_male_light.dds` `eb09411b2c9c0f2e667bfbb6c05a830d72cd0dcbabe6c4c46b6c83a3636b6fba`
- `assets/models/characters/makehuman/skins/skin_old_male_dark.dds` `d2e591b0643daf25a7bbdae746fdf04e63d2f1a710fd7dde2b3f0a7a5b290105`
- `data/characters/skins.ron` `28e09905add31ab853c8f7befb7541fa6e0ad1d30d05765f7653ebb356b61cfb`
