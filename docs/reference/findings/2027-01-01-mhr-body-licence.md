# A human body made from MHR (Momentum Human Rig, by Meta)

**Research date: 2027-01-01.** Not written by a lawyer, and not legal advice.

## The question

May HumanityOS (free, open source, moddable, forked by anybody) ship a human body whose shape was made from MHR, the
body model Meta publishes, and what must travel with it?

## The short answer

**Yes, allowed with conditions.** The body shapes themselves are under the Apache License 2.0, not only the code: the
licence file lies inside the very archive we used. Selling, changing and passing on are all allowed.

| Question | Answer |
| --- | --- |
| Does the licence cover the shapes? | **Yes.** Each archive of shapes we listed carries its own `LICENSE.txt`, the Apache text unchanged. |
| A limit on money, on likeness, or on what may be made? | **None found** in the licence, the repository or the paper. |
| What must we do? | Pass on the licence text, say that we changed the work, keep Meta's copyright line, and never suggest that Meta takes part. The words are at the end. |
| Does it fit our own licences, mods and forks? | **Yes.** The body stays under Apache 2.0 inside the project, like other people's work already there. |
| Where did the shapes come from? | **Scans of real people**, thousands of them. What we would ship is one worked-out shape for each sex, nobody's scan. |
| What does Meta say about consent? | **For the bodies: nothing that we found.** One phrase calls the data compliant, without saying with what. |
| Blender's human base meshes? | **Yes, CC0**: nothing is owed at all. Take the body meshes only, no rig. |

**If the answer ever turns to no:** the body we ship today (MakeHuman, CC0) is the way back. The People session
measured it at 5 to 6 mm from MHR's shape on the average. Blender's bodies (CC0) are the second way.

## What we used, and what would ship

Read in the People session's own notes and scripts on the research date, and confirmed by that session the same day
(the finished files did not exist yet):

- One archive, `mhr-assets-v1-lod1.zip`, the same file in releases v1.2.0, v1.2.1 and v1.2.2. Its SHA-256 on our disk
  equals the one GitHub states:
  `2ce8cb91de90873ec80813a0c587344738496819ba3f09fefbc5393c40dc6e2e`.
- From it, three lists of numbers: the base shape, its triangles, and the first 20 shape directions (the body's).
- A script fits 20 values until MHR's figure has our body's pose and bone lengths, then lays our own points
  (MakeHuman's, CC0) onto its surface, makes both sides alike and smooths in places. Head, hands, feet and bone
  lengths stay ours. No picture or scan of a person goes in from our side.
- Left out: MHR's own mesh, its rig and skin weights, its faces and expressions, and its pose corrections. None of MHR's
  code ran, here or in the app.

So what ships is **a shape derived from theirs, and none of their files**.

## Findings: the licence

### 1. The repository is under Apache 2.0

- https://github.com/facebookresearch/MHR, `README.md`, read 2027-01-01 (the last push was the same day): "MHR is
  licensed under the Apache Software License 2.0".
- Its `LICENSE` (commit `0dafd5f68c`, 19 November 2025) is the Apache Software Foundation's text, byte for byte
  (https://www.apache.org/licenses/LICENSE-2.0.txt). The blank line for the owner's name was never filled in.
- The owner's line stands in the source files, for example `mhr/mhr.py`: "Copyright (c) Meta Platforms, Inc. and
  affiliates."

### 2. The shapes carry the same licence, in their own archive

- Release v1.0.1, 19 November 2025, its whole note: "Added LICENSE to assets".
  https://github.com/facebookresearch/MHR/releases/tag/v1.0.1
- Release v1.2.2, 26 November 2026: `mhr-assets-v1-lod1.zip`, `mhr-assets-v1-common.zip` and `assets.zip` each hold a
  `LICENSE.txt`, and all three are the Apache text, byte for byte (SHA-256
  `cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30`).
- Somebody who wanted MHR in a commercial product asked Meta exactly this question. The account that publishes the
  releases answered on 10 June 2026: "Assets are released under Apache as well".
  https://github.com/facebookresearch/MHR/issues/62
- **None of the three archives, nor the repository, has a `NOTICE` file.** That matters for finding 4.

### 3. What the licence gives

Apache License 2.0, January 2004, https://www.apache.org/licenses/LICENSE-2.0.txt

- Section 2: "a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to
  reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work and
  such Derivative Works in Source or Object form."
- Section 3 adds a patent licence of the same breadth, and ends it for whoever sues over the work: "any patent
  licenses granted to You under this License for that Work shall terminate as of the date such litigation is filed."
- Nothing in it speaks of money, of likeness, or of a use that is forbidden.

### 4. What the licence asks

Section 4, for "copies of the Work or Derivative Works thereof in any medium":

- (a) "You must give any other recipients of the Work or Derivative Works a copy of this License"
- (b) "You must cause any modified files to carry prominent notices stating that You changed the files"
- (c) "You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent,
  trademark, and attribution notices from the Source form of the Work"
- (d) asks for the text of a "NOTICE" file "If the Work includes" one. It has none, so (d) asks nothing of us today.
- The end of section 4 lets our changes go under other terms: "You may add Your own copyright statement to Your
  modifications and may provide additional or different license terms and conditions".

Section 6: "This License does not grant permission to use the trade names, trademarks, service marks, or product names
of the Licensor, except as required for reasonable and customary use in describing the origin of the Work".

Section 7: the work comes "WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND", and that includes "TITLE,
NON-INFRINGEMENT". If a third person ever had a claim on the scans, Meta has not promised to answer for it.

### 5. A trap: the same model in another box has another licence

Meta's SAM 3D Body brings a copy of MHR (`mhr_model.pt`) along with its checkpoints, and that project is under the
"SAM License" (last updated 19 November 2025), which is not Apache.
https://github.com/facebookresearch/sam-3d-body
**Take MHR only from its own repository's releases.** We did.

### 6. It fits our licences

- Free Software Foundation, *Various Licenses and Comments about Them*, on Apache 2.0: "This is a free software
  license, compatible with version 3 of the GNU GPL." The same page says that our AGPL's terms are in effect those of
  GPLv3 with one more paragraph. https://www.gnu.org/licenses/license-list.html (read 2027-01-01)
- The Apache Software Foundation says the same, and that it goes one way only: Apache work may go into a GPLv3
  project, not the other way round. https://www.apache.org/licenses/GPL-compatibility.html (undated, read 2027-01-01)
- Our own map already has the place for it: `LICENSING.md`, "Other people's work", "**Their own licence**, never ours".
- This also answers, for Apache 2.0, a point left open by
  [`2026-11-14-licence-change.md`](2026-11-14-licence-change.md).

## Findings: where the shapes came from

### 7. Real people were scanned

Meta's paper, *MHR: Momentum Human Rig*, arXiv 2511.15586, version 3 of 24 November 2025,
https://arxiv.org/html/2511.15586v3, section on the identity space:

| Part | What it was made from |
| --- | --- |
| Body | 13,664 scans, cut to 7,110 by taking out what was unsuitable, such as people under age or noisy scans. One relaxed pose for each person. |
| Hands | Meta's own scans of 3,000 people. |
| Head | Captures of 2,138 people, an extended form of an earlier Meta collection. |
| Expressions | Sculpted by an artist. |

The scans are turned into an average and a list of directions in which bodies differ. The published files hold those,
not the scans. On 10 February 2026 Meta wrote that it has no plan to publish the training data
(https://github.com/facebookresearch/MHR/issues/46).

### 8. What Meta says about consent

- **Bodies: nothing found.** The paper calls it "a fully compliant identity dataset" and does not say with which rule.
  The words consent, ethics and review board do not occur in the paper, nor consent in the README. The paper does not
  name the collection either. Its forerunner ATLAS (arXiv 2508.15767, 21 August 2025) names two bought-in
  collections, CAESAR and SizeUSA, beside Meta's own scans; their counts do not add up to 13,664, so we do not claim
  that these are the same.
- **Heads: more is known.** The earlier collection is described in *Codec Avatar Studio* (NeurIPS 2024). Everybody was
  at least 18, signed an informed consent for the capture and its distribution, could withdraw, and was paid. The form
  speaks of research, and says that "Meta is the licenser and owner of the collected data".
  https://proceedings.neurips.cc/paper_files/paper/2024/hash/9712b78386cebdc3db7f1a48c2d20edb-Abstract.html
  The raw head captures are published under CC BY-NC 4.0, which forbids commercial use; the model made from them is
  under Apache. Nothing of MHR's head is in our body.

## Findings: Blender's human base meshes

### 9. They are CC0

- Blender's guidelines for its asset bundles: "We will only accept CC-0 licensed assets."
  https://developer.blender.org/docs/features/asset_system/asset_bundles/guidelines/ (undated, read 2027-01-01)
- The file itself (`human-base-meshes-bundle-v1.4.1.zip`, 20 January 2026 on https://download.blender.org/demo/asset-bundles/human-base-meshes/,
  SHA-256 `811f43accbb31a88266d932f8f5563b2d13586fca0ba2693aad1f5fe582b3515`) says inside: "All provided assets are
  public domain under the CC0 license."
- **One thing in the file is not CC0 by its own words:** "The Rain Rig is released under the Creative Commons
  Attribution 4.0 license." It is a rig, not a body. Take the two realistic body meshes and no rig.
- CC0 1.0, section 4(a) and (c): patents and trademarks are not given away, and whoever published it "disclaims
  responsibility for clearing rights of other persons". https://creativecommons.org/publicdomain/zero/1.0/legalcode.en
- They are made by Blender's community and Blender Studio. We found no word of a scanned person, and no word that
  there was none.

## Still unknown

| Open | What would settle it |
| --- | --- |
| Which collection the body scans are, and what those people agreed to | A question on MHR's issue page. That is public writing, so the operator's choice. |
| What "fully compliant" refers to | The same question. |
| Whether any law on body or biometric data reaches an average shape | Not researched. We read no privacy statute for this. |
| Whether copyright reaches a measured human shape at all | Not researched. We act as though it does, which costs us three short notices. |

## Sources not reached

- https://www.blender.org/download/demo-files/ and https://projects.blender.org/studio/asset-bundles (both answered
  403, a check for robots, which we did not go around). The guidelines and the file itself were read instead.
- MHR's other archives (`lod0`, `lod2` to `lod6`) were not opened. Only the three named in finding 2 were listed.

## What this means for the project

**Certain**

1. The shapes are under Apache 2.0, and a body made from them may ship, be changed, be sold and be forked.
2. The licence text and the statement of our changes must travel with the body, in the download and in the repository.
3. We may name MHR and Meta to say where the shape came from, and for nothing else.
4. The body is not CC0. No file made from MHR may stand under a label that says so.

**Judgement calls**

1. **The whole body file counts as made from MHR**, though our own points and our fitting are in it. One file with
   one licence is easier to obey than one file with two. The same goes for a slider whose movement starts or ends at
   MHR's shape.
2. **The files may stay in `assets/models/characters/makehuman/`**, where the game reads them, if two files beside them
   (`MHR-LICENSE.txt`, `MHR-SOURCE.md`) name each one. Every sentence that calls them CC0 has to change too (below).
   A folder of their own would be tidier, but the licence does not ask for it.
   - **Counted as made from MHR:** the bodies' files, the sliders worked out anew on them (`makehuman_details.bin`), and
     the two small files that hold the movement of our points, in the repository only.
   - **Counted too, if cut from the new body's own skin:** swimwear. Its `SOURCE.md` says it is CC0 "like the body it is
     cut from", which would no longer be true.
   - **Not counted:** clothes of our own shape that only hang on our points, and the skin pictures. They are
     MakeHuman's pictures (CC0), and take from the body only where the plain part ends.
3. **Mods and forks** keep `MHR-LICENSE.txt` and `MHR-SOURCE.md` with the body and add a line on what they changed. Apache
   asks for no more: a changed body may be passed on under other terms.
4. **Pictures, films and posts** that show the body need no line of their own. The credits are enough.
5. **The website** sends no body to anybody today. If it ever does, the same two files go beside it there too.
6. **Privacy.** What ships is one shape for each sex, fitted to our own proportions, with our own head, hands and
   feet. No scan, no name, no face and no row about a person is in it. We see no person who could be recognised.
7. **Before MHR's head, hands or expressions are ever used, read finding 8 again**: the head's consent form speaks of
   research.
8. **Hold on to the archive** we used, with its hash. Meta cannot take back this licence for what it has published,
   but may publish a later version under other terms.

## The exact words to add

`THIRD-PARTY-NOTICES.txt` is **not** the place: `scripts/gen-third-party-notices.js` writes it from the code packages
and would throw away a line added by hand. Models are credited in the five places below, and every download already
carries all of them (`scripts/lib/release-files.js`). If a file's name changes, change it here as well. If MHR is not
shipped in the end, add none of this.

**1. `assets/models/characters/makehuman/MHR-LICENSE.txt`**: the archive's own `LICENSE.txt`, unchanged.

**2. `assets/models/characters/makehuman/MHR-SOURCE.md`**

```
# The bodies made from MHR: where they come from

The files named below are derived from MHR (Momentum Human Rig).
Copyright (c) Meta Platforms, Inc. and affiliates.
Licensed under the Apache License, Version 2.0. The full text is in MHR-LICENSE.txt beside this file, and at
https://www.apache.org/licenses/LICENSE-2.0

HumanityOS CHANGED the work. None of MHR's own files is here. From `lod1.npz` we took the base shape, its triangles
and the 20 body shape directions, set them to our bodies' pose and proportions, moved the points of our own body
(MakeHuman's base mesh, CC0) onto the surface that came out, made both sides alike and smoothed in places. The head,
the hands, the feet and the bone lengths are not MHR's. MHR's rig, skin weights, expressions and pose corrections
were not used.

Files made this way, in this folder:

- makehuman_female.gltf, makehuman_female.bin, makehuman_female.base.bin
- makehuman_male.gltf, makehuman_male.bin, makehuman_male.base.bin
- makehuman_details.bin

and in the public repository only: <the two movement files under scripts/body/>

These files are under the Apache License 2.0 as a whole, our changes included. They are not CC0, unlike
everything else in this folder.

Meta has no part in HumanityOS and does not endorse it. Provided as is, without warranties of any kind
(Apache License 2.0, section 7).

- Source: https://github.com/facebookresearch/MHR, release v1.2.2 (26 November 2026)
- Archive: mhr-assets-v1-lod1.zip, SHA-256 2ce8cb91de90873ec80813a0c587344738496819ba3f09fefbc5393c40dc6e2e
- Neither the archive nor the repository has a NOTICE file (looked 1 January 2027)
- Research: docs/reference/findings/2027-01-01-mhr-body-licence.md

If you change these files and pass them on: keep MHR-LICENSE.txt and this file, and say what you changed.
```

**The same fact in the places that say CC0 today.** Scripts write most of them, so change the script, or the next run
puts the old words back:

- `scripts/gen-makehuman-body.js`, the `copyright` line that goes into both `.gltf` files: `Body shape derived from MHR,
  Copyright (c) Meta Platforms, Inc. and affiliates, Apache License 2.0; base mesh, skeleton and weights from MakeHuman,
  CC0 1.0; changed by HumanityOS`.
- The "Licence" part of `SOURCE.md` (same script) and of `LOOK-SOURCE.md` (`scripts/gen-makehuman-look.js`), one more
  sentence: `Not CC0: the files named in MHR-SOURCE.md. Their shape is derived from MHR (Copyright (c) Meta Platforms, Inc.
  and affiliates) and they are under the Apache License 2.0 (MHR-LICENSE.txt).`
- The two movement files under `scripts/body/`, in a first line or a `licence` field (else in a `README.md` beside them):
  `Derived from MHR, Copyright (c) Meta Platforms, Inc. and affiliates, Apache License 2.0; changed by HumanityOS. Licence
  text and changes: assets/models/characters/makehuman/MHR-LICENSE.txt and MHR-SOURCE.md.` The maker scripts themselves
  are ours (AGPL).
- Swimwear made again on the new bodies: the same sentence in `assets/models/characters/swim/SOURCE.md`, in the place of
  its CC0 words (`scripts/gen-swimwear.js` writes them).

**3. `LICENSES.md`**, a section after the one on the bodies and their clips

```
## The bodies' shape (MHR, Apache License 2.0)

The bodies and their sliders in `assets/models/characters/makehuman/` (`MHR-SOURCE.md` there names each
file) are derived from **MHR (Momentum Human Rig)**
(<https://github.com/facebookresearch/MHR>, release v1.2.2), "Copyright (c) Meta Platforms, Inc. and
affiliates.", licensed under the **Apache License 2.0** (<https://www.apache.org/licenses/LICENSE-2.0>).
HumanityOS changed it: our own body's points (MakeHuman, CC0) were moved onto MHR's surface, and none of
MHR's own files is shipped. As section 4 of the licence asks, its text travels beside the files
(`MHR-LICENSE.txt`) and the changes are stated in `MHR-SOURCE.md`. MHR publishes no NOTICE file.

These files are NOT public domain, unlike the MakeHuman files beside them. In a fork, a mod, a release
archive or a website, keep `MHR-LICENSE.txt` and `MHR-SOURCE.md` with them and say what you changed. The licence
grants no trademark rights: Meta's name appears only to say where the shape came from, and Meta does not
endorse HumanityOS. The research, quoted and dated:
`docs/reference/findings/2027-01-01-mhr-body-licence.md`.
```

**4. `data/credits.ron`**, a row after `makehuman` (Settings > Credits shows it)

```
        (
            id: "mhr",
            name: "MHR, Momentum Human Rig (Meta)",
            used_for: "The shape of the female and male bodies: our own body's points, moved onto MHR's surface (release v1.2.2, mhr-assets-v1-lod1.zip). Changed by HumanityOS; none of MHR's own files is shipped.",
            licence: "Apache 2.0",
            notice: "Body shape derived from MHR (Momentum Human Rig), Copyright (c) Meta Platforms, Inc. and affiliates, Apache License 2.0; changed by HumanityOS. Meta does not endorse HumanityOS.",
            url: "https://github.com/facebookresearch/MHR",
            attribution_required: true,
            shown_in: ["Credits", "The bodies' folder (MHR-LICENSE.txt and MHR-SOURCE.md)"],
        ),
```

**5. `CREDITS.md`**, under "Asset libraries", after MakeHuman

```
- **MHR, Momentum Human Rig** (https://github.com/facebookresearch/MHR) - the shape of the female and
  male bodies, Copyright (c) Meta Platforms, Inc. and affiliates, Apache License 2.0. Changed by
  HumanityOS: our own body's points were moved onto its surface (release v1.2.2; the changes in
  `assets/models/characters/makehuman/MHR-SOURCE.md`, the licence text beside it). Not public domain. Meta does
  not endorse HumanityOS. Thank you for publishing it openly.
```

The section on MakeHuman in `LICENSES.md` opens by calling that whole folder CC0. Add there: `Not CC0: the files named in
MHR-SOURCE.md (the next section).` MakeHuman's own credit stays: the points, the skeleton, the weights, the head, the hands and the feet are still its.

**If Blender's bodies are used later**, nothing is owed. By the house rule they are credited all the same: `Human Base
Meshes v1.4.1 by Blender Studio and the Blender community (CC0 1.0), https://www.blender.org/download/demo-files/`.

---

Not written by a lawyer, and not legal advice. Research date 2027-01-01.
