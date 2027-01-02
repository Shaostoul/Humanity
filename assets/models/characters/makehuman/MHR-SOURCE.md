# The bodies made from MHR: where they come from

The files named below are derived from MHR (Momentum Human Rig).
Copyright (c) Meta Platforms, Inc. and affiliates.
Licensed under the Apache License, Version 2.0. The full text is in MHR-LICENSE.txt beside this file, and at
https://www.apache.org/licenses/LICENSE-2.0

HumanityOS CHANGED the work. None of MHR's own files is here. From `lod1.npz` we took the base shape, its triangles
and the 20 body shape directions, set them to our bodies' pose and proportions, moved the points of our own body
(MakeHuman's base mesh, CC0) onto the surface that came out, made both sides alike and smoothed in places. Bones and
muscles, and for the man half of his fullness, come from Blender Studio's Human Base Meshes (CC0). The head,
the hands, the feet and the bone lengths are not MHR's. MHR's rig, skin weights, expressions and pose corrections
were not used.

Files made this way, in this folder:

- makehuman_female.gltf, makehuman_female.bin, makehuman_female.base.bin
- makehuman_male.gltf, makehuman_male.bin, makehuman_male.base.bin
- makehuman_details.bin

and in the public repository only: scripts/body/moves/mhr-female.bin and mhr-male.bin

These files are under the Apache License 2.0 as a whole, our changes included. They are not CC0, unlike
everything else in this folder.

Meta has no part in HumanityOS and does not endorse it. Provided as is, without warranties of any kind
(Apache License 2.0, section 7).

- Source: https://github.com/facebookresearch/MHR, release v1.2.2 (26 November 2026)
- Archive: mhr-assets-v1-lod1.zip, SHA-256 2ce8cb91de90873ec80813a0c587344738496819ba3f09fefbc5393c40dc6e2e
- Neither the archive nor the repository has a NOTICE file (looked 1 January 2027)
- Research: docs/reference/findings/2027-01-01-mhr-body-licence.md

If you change these files and pass them on: keep MHR-LICENSE.txt and this file, and say what you changed.
