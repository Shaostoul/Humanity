# Quaternius Universal Animation Library clips: where they come from

Made by `scripts/gen-quaternius-clips.js` (HumanityOS, character animation rung 1, 2026-11-09):
the clips the game plays, trimmed out of Quaternius's file with their keys unchanged. Do not edit
these files by hand: change the converter and run it again.

## Licence

**CC0 1.0 Universal** (https://creativecommons.org/publicdomain/zero/1.0/), by the `License.txt`
inside the download, copied beside this file unchanged. Quaternius's licence page showed a
different licence (QAL v1.0, "Last updated: 8/28/2026") when it was read on 2026-11-08; the
instrument that travels with these exact bytes is CC0. Finding:
`docs/reference/findings/2026-11-08-character-assets.md`, its 2026-11-09 addendum.

## Source

- Page: https://quaternius.itch.io/universal-animation-library (v3.0 (16/6/2026), the free Standard tier)
- File: `Universal Animation Library[Standard].zip`, 15904933 bytes, SHA-256 `cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724`
- Downloaded: 2026-11-09, approved by the operator, 2026-11-09 ("Yes, let's see what it has.")
- Read from it: `Universal Animation Library[Standard]/Unreal-Godot/UAL1_Standard.glb` (SHA-256 `69591853d817488edaa8fd9bf8fc1d821eaeaf789f8627b3cd23b41c4ed67997`, root motion off) and, for the
  travel column below only, `UAL1_Standard_RM.glb`.

## The clips, and each gait's ground speed

Speed: measured from the feet (the converter's header says how), the number
`data/characters/clips.ron` uses. Travel: the root-motion file's own root movement over the clip.

| Clip | Seconds | Channels kept (left at rest) | Speed from the feet, m/s | Root-motion travel, m/s |
|---|---:|---:|---:|---:|
| Idle_Loop | 2.500 | 50 (145) |  |  |
| Walk_Loop | 1.333 | 52 (143) | 0.979 | 0.975 |
| Jog_Fwd_Loop | 0.933 | 52 (143) | 5.898 | 5.357 |
| Sprint_Loop | 0.667 | 52 (143) | 8.905 | 8.250 |
| Crouch_Idle_Loop | 2.933 | 51 (144) |  |  |
| Crouch_Fwd_Loop | 2.000 | 51 (144) | 0.717 | 0.750 |
| Jump_Start | 1.333 | 50 (145) |  |  |
| Jump_Loop | 2.500 | 48 (147) |  |  |
| Jump_Land | 1.267 | 52 (143) |  |  |
| Sitting_Enter | 1.300 | 51 (144) |  |  |
| Sitting_Idle_Loop | 1.667 | 46 (149) |  |  |
| Sitting_Exit | 1.033 | 51 (144) |  |  |
| Punch_Cross | 1.000 | 51 (144) |  |  |
| Punch_Jab | 0.867 | 50 (145) |  |  |
| Sword_Attack | 1.533 | 48 (147) |  | 0.979 |
| Hit_Chest | 0.333 | 50 (145) |  |  |

## When each strike lands

The moment a hand is furthest ahead of the hips (the converter's header), the number
`data/characters/gestures.ron` uses.

| Clip | Hand | Seconds in | Ahead of the hips, m |
|---|---|---:|---:|
| Punch_Cross | hand_r | 0.300 | 0.68 |
| Punch_Jab | hand_l | 0.200 | 0.72 |
| Sword_Attack | hand_r | 0.433 | 0.85 |

## Output hashes (SHA-256)

`node scripts/gen-quaternius-clips.js --check` compares the files with these when the download is
not on the machine.

- `quaternius_ual.gltf` `d04f4cd83a746b93a2b9a43e79a21d2da5a9b3942020629f59b55910d1dd4382`
- `quaternius_ual.bin` `e6afa709abe1ac26aa914e1df4f17e467e2409a20cc46035138e1690785419b3`
- `License.txt` `6d01f55c6e4c49a2c9963e147e561945ae2c83958c8ca667d90a6bffdbfac061`
