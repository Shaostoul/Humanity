# OpenMoji Black: this font is not HumanityOS's own work

All emojis designed by [OpenMoji](https://openmoji.org/) – the open-source emoji and icon project.
License: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/#)

That is the attribution OpenMoji's README asks for, word for word (its "Attribution Requirements"
section, read 2026-11-20). `OpenMoji-black-glyf.ttf` in this folder is OpenMoji's one-colour emoji
font, the same drawings as the colour pictures in `assets/emoji/openmoji/`, licensed under the
Creative Commons Attribution-ShareAlike 4.0 International licence
(<https://creativecommons.org/licenses/by-sa/4.0/legalcode>). It is NOT covered by the project's own
licences in `LICENSING.md` (AGPL-3.0 code, CC BY-SA 4.0 docs, CC0 data), although it sits in
`data/`: it stays OpenMoji's, under OpenMoji's licence.

## Where it came from

- **Source:** OpenMoji release 17.0.0 (published 2026-04-23), the one file
  `font/OpenMoji-black-glyf/OpenMoji-black-glyf.ttf` from
  <https://github.com/hfg-gmuend/openmoji/tree/17.0.0/font/OpenMoji-black-glyf>, fetched from
  `https://raw.githubusercontent.com/hfg-gmuend/openmoji/17.0.0/font/OpenMoji-black-glyf/OpenMoji-black-glyf.ttf`.
- **Downloaded:** 2026-12-05, this file and nothing else, with the operator's yes ("Let's download
  the pack. I'd rather have a full set instead of seeing boxes everywhere.").
- **Checked:** 1,475,052 bytes; git blob `cbc207c13c71709ba704a29da9c8288783e30932`, the blob GitHub
  lists for the file at the tag; SHA-256
  `bfa18b01a9038fe06f0fe72c72bb6ad38e9de4d6ec99951e170f8e5cb776159a`.
- **Changed:** nothing. The file is the release's file byte for byte.

## What it does here

The desktop and phone app compile it in (`src/gui/fonts/mod.rs`) as the face that fills every gap after
egui's own fonts: an emoji typed in its text look, or any emoji while the colour pictures are
missing, draws as this font's one-colour drawing instead of an empty box. Why this font and not
another: `docs/reference/findings/2026-12-05-emoji-fallback-font.md`.

## If you pass it on, or change it

- **Passing it on** (a fork, a copy of the app, a download) means keeping this file with it: the
  credit above and the licence link. The licence comes with no warranty (its section 5).
- **Changing the font** makes an adaptation, which must be shared under CC BY-SA 4.0 (or a licence
  Creative Commons lists as compatible), credited to OpenMoji, saying what you changed.

Where this summary and the licence text disagree, the licence governs. Written by developers, not
lawyers.
