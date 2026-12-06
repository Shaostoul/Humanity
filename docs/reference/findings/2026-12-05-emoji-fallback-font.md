# Which one-colour emoji font should fill the gaps the pack's pictures leave?

**Researched: 2026-12-05.** Not legal advice: this was written by developers reading primary
sources, not by lawyers. Nothing was downloaded for the research: each font's size, licence and coverage was read
from its publisher's repository pages and from files already on this machine.

**The question.** When an emoji has no picture (the pack lacks it, or a person typed a character
whose standard look is text), egui draws it from a font in one colour; which open font should be
that fallback so no person, above all on Android, sees an empty box?

## The short answer

- **Recommended: OpenMoji Black 17.0.0, `OpenMoji-black-glyf.ttf`, 1,475,052 bytes (1.48 MB),
  from <https://github.com/hfg-gmuend/openmoji/tree/17.0.0/font/OpenMoji-black-glyf>, licensed
  CC BY-SA 4.0** like the pack's pictures, by the same publisher (HfG Schwäbisch Gmünd). It is the
  same drawings as the pictures in one colour, it covers all of Unicode 17.0's emoji, and the
  credit it needs is already shown wherever the pack's pictures are (finding
  `2026-11-20-openmoji.md`). **Approved and downloaded 2026-12-05** (the operator: "Let's download
  the pack. I'd rather have a full set instead of seeing boxes everywhere."); what the file proved
  once here is in "After the download" below.
- **Full Noto Emoji** (Google, SIL OFL 1.1, `NotoEmoji[wght].ttf`, 1,982,596 bytes) is the
  runner-up: a freer licence, but larger, a variable font (egui draws only its default weight), and
  its last release in Google Fonts (2024-06-05) predates Unicode 16 and 17, so without the pack
  the newest emoji would still be boxes, and its drawings differ from the pictures beside them.
- **Doing nothing** leaves 74 emoji characters as empty boxes on Android even with the pack
  installed (characters whose standard look is text, typed without U+FE0F), and 504 without it.

## Findings

### 1. What the app has today (measured on this machine)

- **Source:** the font files egui 0.31.1 compiles in (`epaint_default_fonts-0.31.1/fonts/` in the
  cargo registry) and `data/fonts/NotoSans-Regular.ttf`, read with a cmap reader written for this
  question (formats 4 and 12), against Node 24.13.1's Unicode 17.0 `\p{Emoji}` and
  `\p{Emoji_Presentation}`.
- **egui's `NotoEmoji-Regular.ttf`:** 418,804 bytes, 888 glyphs, 887 code points, of which 848 are
  among the 1,426 non-ASCII `Emoji` code points. Its licence file beside it opens: "This Font
  Software is licensed under the SIL Open Font License, Version 1.1."
- **Unicode 17.0** has 1,426 non-ASCII `Emoji` code points: 1,219 whose standard look is a picture
  (`Emoji_Presentation`) and 207 whose standard look is text.
- **With the pack installed**, every picture-by-default code point has a picture. **74 text-by-default
  code points have no glyph in any bundled face**, so typed bare they draw egui's replacement box on
  Android (whose own emoji font, Noto Color Emoji, is a colour-bitmap font egui cannot read). Among
  them U+23EF, U+23F2, U+2697, U+26B1, U+26C8, U+26D1, U+26F0, U+26F4, U+26F9, U+270D, U+2763,
  U+1F321 and U+1F324.
- **Without the pack**, 504 `Emoji` code points have no bundled glyph (430 of them picture by default).
- **The selectors:** no bundled face maps U+FE0E, U+FE0F or the tag characters (U+E0020 to U+E007F),
  and epaint's list of invisible characters does not include them, so one left over outside a
  picture draws a box. Windows' Segoe UI Emoji maps U+FE0E and U+FE0F, which is why the desktop does
  not show this.

### 2. OpenMoji Black (the recommendation)

- **Source:** <https://github.com/hfg-gmuend/openmoji/tree/17.0.0/font/OpenMoji-black-glyf>, read
  2026-12-05 through GitHub's API. The file `OpenMoji-black-glyf.ttf` is 1,475,052 bytes (git blob
  `cbc207c13c71709ba704a29da9c8288783e30932`), last changed by commit `f1538f16b6`, dated
  2026-04-23, titled "Exported production font files". The release "OpenMoji 17.0" was published
  2026-04-23T07:29:44Z. Its all-formats zip (`openmoji-font.zip`, 56,844,019 bytes) is not needed:
  the one TTF is.
- **The licence** (the README at tag 17.0.0): the folder list says "`font/` Contains the exported
  OpenMoji fonts ¹", and footnote 1 reads "OpenMoji graphics are licensed under the Creative Commons
  Share Alike License 4.0 (CC BY-SA 4.0)".
- **The publisher** (the same README): "OpenMoji is an open-source project of the HfG Schwäbisch
  Gmünd by Benedikt Groß, Daniel Utz, 70+ students and external contributors."
- **Coverage:** the release's generated `openmoji.css` gives the font a `unicode-range` of 1,897
  code points. It covers all 1,426 Unicode 17.0 `Emoji` code points, plus U+FE0F, U+200D, U+20E3 and
  the flag tags (U+E0061 to U+E0067, U+E0069, U+E006C to U+E0079, U+E007F). It does **not** list
  U+FE0E.

### 3. Full Noto Emoji (the runner-up)

- **Source:** <https://github.com/google/fonts/tree/main/ofl/notoemoji>, read 2026-12-05. The file
  `NotoEmoji[wght].ttf` is 1,982,596 bytes, version 3.002; the folder's last change, dated
  2024-06-05, is titled "Update Noto Emoji to the 3.002 release". `METADATA.pb` names the designer
  "Google", the licence "OFL", and the copyright "Copyright 2013, 2022 Google Inc. All Rights
  Reserved."
- **The licence** (`OFL.txt` in that folder) opens: "Copyright 2013 Google LLC" and "This Font
  Software is licensed under the SIL Open Font License, Version 1.1."
- **A variable font** with one axis, weight from 300 to 700. epaint never sets a variation, so egui
  draws its default instance only (the reason `src/gui/fonts.rs` chose a static Noto Sans).
- **Coverage, inferred:** its sample text in `METADATA.pb` uses Unicode 15.1 sequences and its last
  release predates Unicode 16.0 (September 2024), so the Unicode 16 and 17 emoji are very likely
  missing. Not measured: that needs the file.

## After the download (2026-12-05)

- **The file is the one the publisher lists:** 1,475,052 bytes, and `git hash-object` gives
  `cbc207c13c71709ba704a29da9c8288783e30932`, the blob GitHub names for it at the tag (SHA-256
  `bfa18b01a9038fe06f0fe72c72bb6ad38e9de4d6ec99951e170f8e5cb776159a`).
- **Coverage, measured from its cmap:** 14,956 glyphs, 1,898 code points. With it, every one of
  Unicode 17.0's 1,426 non-ASCII `Emoji` code points has a bundled glyph (0 left, against 504
  without it), and so does every character that starts one of the pack's 4,495 pictures (1,872,
  OpenMoji's private-use extras included; 894 of them had none before).
- **U+FE0F, U+200D and the flag tags map to empty glyphs** (glyph 25 for U+FE0F, 0 bytes of
  outline), so a leftover one draws nothing. U+FE0E and U+E0020 are still unmapped, as the CSS
  said; our own layout draws them as nothing (`docs/design/emoji.md`).
- **It adds 61 non-emoji, non-private code points** no bundled face had: U+FE0F and the 23 flag
  tags above, and 37 visible symbols (the power symbols U+23FB to U+23FE, 15 geometric shapes in
  U+2B20 to U+2BEB, the Creative Commons symbols U+1F10D to U+1F10F, U+1F12F and U+1F16D to
  U+1F16F, U+1F260 to U+1F265, U+1FBC5 to U+1FBC9). None of the 37 appears in the app's interface
  text (`src/`, `crates/`, `data/i18n/`, `data/gui/`).

## What is still unknown, and what would settle it

- **Full Noto Emoji's exact coverage.** Reading its cmap after a download (2 MB) would settle it;
  only worth doing if OpenMoji Black is declined.
- **U+FE0E** (asks for the text look) stays a box after a text-look character on Android with
  either font. Settled by a later rung: drawing it as nothing in our own layout (it carries no
  meaning once the matcher has read it).

## Sources you could not reach

- <https://openmoji.org/>: its robots.txt bars ClaudeBot, so nothing there was read; GitHub was used
  instead.
- <https://github.com/googlefonts/emoji-bw> (named in Noto Emoji's `METADATA.pb` as the source
  archive, v3.000): 404 on 2026-12-05. It might have said which Unicode version 3.002 covers.

## What it means for this project

**Certain:**
- Both fonts may be shipped inside the app: OpenMoji Black under CC BY-SA 4.0 (credit, and share
  alike for changes to the font itself), full Noto Emoji under OFL 1.1.
- OpenMoji Black needs no new credit: the line already shown for the pack's pictures names
  OpenMoji and CC BY-SA 4.0; the font joins that row of `data/credits.ron` and gets a licence file
  beside it, as `assets/emoji/openmoji/LICENSE.md` does for the pictures.
- Neither was downloaded until the operator said yes (CLAUDE.md, every download is asked first);
  OpenMoji Black was, on 2026-12-05.

**Judgement calls:**
- OpenMoji Black over full Noto Emoji: the same drawings as the pictures, the same Unicode version
  as the pack, the same credit, and smaller. Noto's freer licence does not outweigh boxes for the
  newest emoji whenever the pack is missing, and a second style beside the pictures.
- **Where in the chain:** after egui's own faces and before the system fonts (CJK, emoji), in both
  the Proportional and Monospace families. Every glyph drawn today from egui's faces stays the same
  (the interface's symbols do not change), and the phone and the desktop draw the same glyph for
  every gap instead of the desktop using Segoe UI Emoji.
- **Where the file lives:** `data/fonts/OpenMoji-black-glyf.ttf`, compiled in with `include_bytes!`
  the way `NotoSans-Regular.ttf` is (about 1.5 MB more in the exe), so the phone app has it without a
  separate file.
