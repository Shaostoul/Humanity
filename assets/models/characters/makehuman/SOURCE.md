# MakeHuman bodies: where they come from

Made by `scripts/gen-makehuman-body.js` (HumanityOS, character animation rung 1, 2026-11-09) from
MakeHuman's data files. Do not edit these files by hand: change the converter and run it again.
The face and body detail targets and the clothes, shoes, hats, hair, brows and lashes beside
them (2026-11-09, the look) have their own record: `LOOK-SOURCE.md`, with the CC0 text and every
input's hash.

## Licence

The MakeHuman assets these are made from are dedicated to the public domain under **CC0 1.0
Universal** (https://creativecommons.org/publicdomain/zero/1.0/). MakeHuman's `LICENSE.md`,
section C: "These assets have been released under CC0 1.0 Universal."; `default.mhskel` carries
`"license": "CC0"`. MakeHuman's source code is AGPL and none of it is used here: the converter
reads the data files' formats itself. Finding:
`docs/reference/findings/2026-11-08-character-assets.md` (with its 2026-11-09 addendum).

Not CC0: the files named in MHR-SOURCE.md. Their shape is derived from MHR (Copyright (c) Meta Platforms, Inc.
and affiliates) and they are under the Apache License 2.0 (MHR-LICENSE.txt).

## Source

- Repository: https://github.com/makehumancommunity/makehuman
- Commit: `a8bc2d54ff0ac92e78ff71431b1023eda42bf482` (2024-06-26)
- Fetched: 2026-11-09, approved by the operator, 2026-11-09 ("Yes. We need at least a male and a female.")
- Files read (under `makehuman/data/`), each checked against its git blob SHA-1 before reading:

  - `3dobjs/base.obj` `d26635e9326e3cca30778fd7b9c00062b03cce09`
  - `rigs/default.mhskel` `b02cbecae00143856410d7561adf006d83bf9b3e`
  - `rigs/default_weights.mhw` `66185806afacf87749be8e5cf6dbf66496b2a6b0`
  - `targets/macrodetails/african-female-young.target` `a7d2b130667cc81ecd1ca0598da9be27bec1864a`
  - `targets/macrodetails/african-male-young.target` `dd5743e48700267d76596f575bf17b4b5cc3b3e0`
  - `targets/macrodetails/asian-female-young.target` `f862c96add11c31ab1ca75c69e1c67ae5e0e3d5f`
  - `targets/macrodetails/asian-male-young.target` `8cd3ef3e9ddb06ee2d166f75f9ac10871251f938`
  - `targets/macrodetails/caucasian-female-young.target` `9d1f0cbeedc9a6a51abe33f1ebb5fa7c5a7edbf1`
  - `targets/macrodetails/caucasian-male-young.target` `c3b82f92c5ced85599199cd184b0faf3b3fc6881`
  - `targets/macrodetails/universal-female-young-averagemuscle-maxweight.target` `e0b442f75e36ad0980cd7ccda41b6b8d67b9f200`
  - `targets/macrodetails/universal-female-young-averagemuscle-minweight.target` `7b4dfc290b1228f48f00e7b121ffe8932a7bbb75`
  - `targets/macrodetails/universal-female-young-maxmuscle-averageweight.target` `91ca14d335389e4e4a964132fc6580ada688cb64`
  - `targets/macrodetails/universal-female-young-maxmuscle-maxweight.target` `c3f7a80bfa534dc8723deff98d045c9f99679ccd`
  - `targets/macrodetails/universal-female-young-maxmuscle-minweight.target` `7eb470715d485b9f21733dd7142f0cd0369638ac`
  - `targets/macrodetails/universal-female-young-minmuscle-averageweight.target` `8d3c861b41dda1167fac41eae3dd6458cc28e8c8`
  - `targets/macrodetails/universal-female-young-minmuscle-maxweight.target` `a4317e0dd09303df9034d1fe1906d49d98cdcfa8`
  - `targets/macrodetails/universal-female-young-minmuscle-minweight.target` `da95e85f2ab24a32c2d2ae037254325b2f10fec3`
  - `targets/macrodetails/universal-male-young-averagemuscle-maxweight.target` `15d495149eec197fed9ab8dda745cdfd4878ab2b`
  - `targets/macrodetails/universal-male-young-averagemuscle-minweight.target` `0a53c15a2d6cf23120c786d95b36d7a618c61acf`
  - `targets/macrodetails/universal-male-young-maxmuscle-averageweight.target` `b7c039c7f463fe1f1721b9ab269c7248d9c4f2f7`
  - `targets/macrodetails/universal-male-young-maxmuscle-maxweight.target` `a0f12e4b0c0f84f2a6b90badfaf252a125e9e3d1`
  - `targets/macrodetails/universal-male-young-maxmuscle-minweight.target` `6b21e86b3800e7bd736b8d9aa98cd98040acd334`
  - `targets/macrodetails/universal-male-young-minmuscle-averageweight.target` `2b585bb27c88a0ef63972f0b2d480d61850c5889`
  - `targets/macrodetails/universal-male-young-minmuscle-maxweight.target` `42d9f8ca69fe7bdc40429efc7c515e08e90b7a20`
  - `targets/macrodetails/universal-male-young-minmuscle-minweight.target` `e63021e74918cff0f60b65e2d134ce6f256a3cb2`
  - `targets/macrodetails/height/female-young-averagemuscle-averageweight-maxheight.target` `1db1440ae3d7ad4259d64991047093f450fb38b0`
  - `targets/macrodetails/height/female-young-averagemuscle-averageweight-minheight.target` `864d9eea661dab7e37177957f452d622f20a5c0a`
  - `targets/macrodetails/height/male-young-averagemuscle-averageweight-maxheight.target` `1db1440ae3d7ad4259d64991047093f450fb38b0`
  - `targets/macrodetails/height/male-young-averagemuscle-averageweight-minheight.target` `7208f5dcf183c0cdba3eaa1e2da8cf21e7726b84`
  - `targets/macrodetails/proportions/female-young-averagemuscle-averageweight-idealproportions.target` `145e69247246510dd0a0e5a81a63bed2f6e5090a`
  - `targets/macrodetails/proportions/female-young-averagemuscle-averageweight-uncommonproportions.target` `28d0cd73e8927c828844bafcb6b5c570c27e8c90`
  - `targets/macrodetails/proportions/male-young-averagemuscle-averageweight-idealproportions.target` `c0a95b13bd0d2a78b025da7502f7b5653f917904`
  - `targets/macrodetails/proportions/male-young-averagemuscle-averageweight-uncommonproportions.target` `4adadda4ad9c78086f309a47e2ece30670097a8c`

## The figure

Every point then goes where the figure "mhr" puts it: one movement a point, HumanityOS's own lists, made by
fitting MakeHuman's points to a better figure's surface (`scripts/body/README.md`, with that figure's source and licence).

- `scripts/body/moves/mhr-female.bin` `0ce73f2815653b2a6d46a73223f2151cb537b72ebf6de8659435ab4ec0590b46`
- `scripts/body/moves/mhr-male.bin` `8a0170a7055315a7c25fd3852fad4327e7c5b0c4dd14b9d009b02c90e1744549`

Hands, feet, wrists, ankles, arms, the head and her chest then take a little of these shapes of MakeHuman's (CC0 as well), as much as
`scripts/body/limbs.json` says, so they have the sizes measured people have:

- `targets/armslegs/l-foot-scale-incr.target` `57d2fdd5700589f8743d13f08ae591df428405cf`
- `targets/armslegs/r-foot-scale-incr.target` `8301f90ae7fb219d4d62810da2829a6a4cad65a3`
- `targets/armslegs/l-hand-scale-incr.target` `24782061e8fe3b1ecc46221c766cc0d25b8f1ef3`
- `targets/armslegs/r-hand-scale-incr.target` `c58e5039db523f69b820d3ea38315991dac2bb06`
- `targets/measure/measure-wrist-circ-incr.target` `1a145bf6d5e033736209fc41c9e19a7feb61f46d`
- `targets/measure/measure-calf-circ-incr.target` `02e30bf99cbf7d71ae8a421070f8c6d0599b538c`
- `targets/measure/measure-upperarm-circ-incr.target` `ecebf773cd60582350146b3b6d04efce6d25f383`
- `targets/armslegs/l-lowerarm-muscle-incr.target` `92a959281fd60f90424d30f415f5f71a17194bce`
- `targets/armslegs/r-lowerarm-muscle-incr.target` `444ab994bb2102f26baa867f1588febedea5d1de`
- `targets/armslegs/l-hand-scale-decr.target` `d0818dbd1e4877912629c24d31d459fe31112907`
- `targets/armslegs/r-hand-scale-decr.target` `c561f29b1d3e4ed6c0fcf2bea07f5c7221f6679d`
- `targets/armslegs/l-upperarm-muscle-incr.target` `6d60be62441dddd428523bf1c1f01bb78a237631`
- `targets/armslegs/r-upperarm-muscle-incr.target` `3c312e445189d836bf6413903207542955a15ca5`
- `targets/eyes/l-eye-trans-out.target` `a29b10fb143b38ad67e423beaa92dad2c554c696`
- `targets/eyes/r-eye-trans-out.target` `d472830cb66fa981a5e3effb3c5058615f0bced3`
- `targets/head/head-invertedtriangular.target` `72e2f495ec58eac71a154286b5ccbd9c6111aed5`
- `targets/head/head-scale-horiz-decr.target` `753ceb60c831ec55a01cf986a12aeb18193059c8`
- `targets/cheek/l-cheek-bones-incr.target` `b239a7d2b2e186ac39628d30fa085e407e44894e`
- `targets/cheek/r-cheek-bones-incr.target` `6bfa79028e0a5cae65deb782c733e75c65ae020a`
- `targets/chin/chin-bones-decr.target` `a95b8e6296f3147240bda356875b706c4359dfef`
- `targets/head/head-scale-horiz-incr.target` `9a32e90f7bd4d0a90092052d89137a365e272a67`
- `targets/head/head-square.target` `8d156ed42db13219844e01bf4ab3185d9205befa`
- `targets/head/head-scale-depth-decr.target` `028b75474019ec3bd1783f8e5f56c3e9c277ff9e`
- `targets/chin/chin-bones-incr.target` `c4be5381866fafba57b499e83ba5712da284b592`
- `targets/breast/female-young-averagemuscle-averageweight-maxcup-averagefirmness.target` `2ff890c95741f40211408ea507c15bec00051798`
- `targets/breast/breast-trans-down.target` `af170c58968a4b53beca0c6845767d4fdb672655`

## What was made

- `makehuman_female`: 15479 vertices, 27860 triangles, 56 joints, 15 shape targets, 1.590 m tall
- `makehuman_male`: 15479 vertices, 27860 triangles, 56 joints, 15 shape targets, 1.728 m tall
- `makehuman_<gender>.base.bin` (2026-11-09, the look): each body's 19158 base-mesh vertices (body and helpers) at its own shape, its shape targets over all of them, and the base vertices each glTF vertex follows; `makehuman_base.bin`: the raw base mesh and each joint's vertex list (the header of the converter gives the layouts)

## Output hashes (SHA-256)

`node scripts/gen-makehuman-body.js --check` compares the files with these when the sources are
not on the machine.

- `makehuman_female.gltf` `f30b9771a59f34ee41cf2cc74303fbddce987be53ba9c66f43db64f20574037a`
- `makehuman_female.bin` `4e4a565609af170cbd24a8261862588ae64968f11e150ab8f875820550b92bc1`
- `makehuman_female.base.bin` `672351bbb4ea1497610a4a9caa839e13d0a871d233823ab2b8a089a924779a79`
- `makehuman_male.gltf` `e0b93958d3fbddb286fcb9fc78b7c6c1399cbc602f136c6dc09d0c5603c4e28d`
- `makehuman_male.bin` `ed929e054800aab850c543ed4ff7436f88bbad1f771ea03b217967c50f02f44b`
- `makehuman_male.base.bin` `55eec78af4cb2649267cc595d709532ee8ed46bed736bedb0be7332b9b4cb3f8`
- `makehuman_base.bin` `e54ed678e7d4cc27132aeafe18b9837d05a2820c0f166dca3bb32bf4dd9bd887`
