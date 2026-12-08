# May the desktop app ship the Noto fonts for every non-CJK writing system?

**Researched: 2026-12-07.** Not legal advice: this was written by developers reading primary
sources, not by lawyers. The files were downloaded on this date, after the operator approved the
download in chat for exactly this ("one static Regular file for each of the 206 non-CJK Noto
families", about 28.1 MB).

**The question.** May HumanityOS bundle one static Regular file of each of the 206 non-CJK Noto
font families from the Noto project's own repository in `data/fonts/noto/`, so the native app draws
every writing system those fonts cover without boxes, and on what conditions?

## The short answer

- **Yes.** Every one of the files is licensed under the SIL Open Font License 1.1, which says in
  so many words that the fonts "can be bundled, embedded, redistributed and/or sold with any
  software". The repository's licence file and each font's own licence field say so.
- **The conditions that apply to us:** each copy must carry "the above copyright notice and this
  license" (we ship the repository's licence file as `data/fonts/noto/OFL.txt`, and every font keeps
  its own copyright notice inside it); a font may not be "sold by itself" (we do not sell anything);
  and the fonts must stay under the OFL (we do not relicense them; our code is AGPL-3.0 and our
  Library CC BY-SA, which is a separate matter the licence allows: "The requirement for fonts to
  remain under this license does not apply to any document created using the fonts").
- **No Reserved Font Name** is declared in the repository's licence or in any of the 203 shipped
  files' copyright notices, so even a modified copy could keep its name. We do not modify them.
- **What we ship:** 203 files, 27,688,476 bytes. Three of the 206 were not copied: Noto Sans
  Regular, which the app already ships as `data/fonts/NotoSans-Regular.ttf` (the downloaded file is
  byte for byte the same), and the two test fonts `NotoSansTest-Regular.ttf` and
  `NotoSerifTest-Regular.ttf` (2,588 and 2,724 bytes, three and two characters: placeholders, not a
  writing system).

## Findings

### 1. The repository's licence file

- **Source:** <https://github.com/notofonts/notofonts.github.io/blob/main/fonts/LICENSE>, read
  2026-12-07. Last changed by commit `d7f1364683a278e4a7c3d23f1292487aaa488a3f`, dated
  2022-08-22, titled "Add OFL for fonts"; 4,374 bytes (git blob
  `9651ea7d51c39a7778cc327a423fb200350aa948`). Copied unchanged to `data/fonts/noto/OFL.txt`.
- **Its opening:** "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/)" and
  "This Font Software is licensed under the SIL Open Font License, Version 1.1."
- **The preamble:** "The fonts, including any derivative works, can be bundled, embedded,
  redistributed and/or sold with any software provided that any reserved names are not used by
  derivative works."
- **Condition 1:** "Neither the Font Software nor any of its individual components, in Original or
  Modified Versions, may be sold by itself."
- **Condition 2:** "Original or Modified Versions of the Font Software may be bundled, redistributed
  and/or sold with any software, provided that each copy contains the above copyright notice and
  this license. These can be included either as stand-alone text files, human-readable headers or in
  the appropriate machine-readable metadata fields within text or binary files as long as those
  fields can be easily viewed by the user."
- **Condition 5:** "The Font Software, modified or unmodified, in part or in whole, must be
  distributed entirely under this license, and must not be distributed under any other license."
- **Reserved Font Name:** the definition reads "\"Reserved Font Name\" refers to any names specified
  as such after the copyright statement(s)." The copyright statement above names none.

### 2. Each file's own notice (measured on the downloaded files)

- **Source:** the 203 shipped files themselves, their `name` table (copyright, ID 0; licence, ID 13),
  read with a small reader written for this question on 2026-12-07.
- **Every file's licence field** begins "This Font Software is licensed under the SIL Open Font
  License, Version 1.1." (none differs).
- **Copyright notices:** 195 read "Copyright 20xx The Noto Project Authors" with the family's own
  repository (2022 for 185 of them, 2023, 2024 or 2025 for the rest), one "Copyright 2021 The Noto
  Sunuwar Project Authors", six "Copyright 2022 Google LLC. All Rights Reserved." or "Copyright
  2019-2022 Google LLC. All Rights Reserved." (Fangsong KSS Rotated and Vertical, Kufi Arabic, Math,
  Khitan Small Script, Ottoman Siyaq), and Duployan "Copyright 2018-2019, 2022-2023 David Corbett.
  Copyright 2019-2022 Google LLC. All Rights Reserved." "All Rights Reserved" there is the usual
  copyright phrase; the same files' licence field grants the OFL. None mentions a Reserved Font Name.

### 3. The files and their integrity

- **Source:** GitHub's contents API for each
  `fonts/<Family>/unhinted/ttf/<Family>-Regular.ttf` in `notofonts/notofonts.github.io`, read
  2026-12-07 (the repository's `main` was at commit `265bd13935d6ceead9fd47043e435612dccb7efa`,
  dated 2026-12-07T01:28:38Z). Every file's size matched the research table of 2026-12-06
  (`docs/reference/research/2026-12-06-all-scripts/noto-sizes.tsv`), 28,125,152 bytes for the 206.
- **Checks made before anything was copied into the repository:** each downloaded file's git object
  id matched the one the API reported, its size matched, and its first four bytes were the TrueType
  signature `00 01 00 00`. Nothing downloaded was run.

### 4. Who publishes it

- **Source:** the repository's home, <https://github.com/notofonts>, and the copyright notices
  above: the Noto project, begun by Google, whose fonts are developed in the open by the "Noto
  Project Authors". The same family as the Noto Sans the app has shipped since 2026 (finding of the
  typography choice: `docs/design/typography.md`).

## What is still unknown, and what would settle it

- **Whether a font file could someday change licence upstream.** The OFL does not allow
  relicensing a released file, and these copies are the versions read on 2026-12-07; a later
  update would be read again before it replaces them.
- **Nothing else is open** for shipping these files. Whether to also offer a CJK pack (the
  `googlefonts/noto-cjk` collection, the same OFL 1.1 per the 2026-12-06 research) is a separate
  download the operator has not been asked for; its finding would be written when it is.

## Sources you could not reach

None: every page above answered.

## What it means for this project

**Certain:**

- The 203 files may ship in `data/fonts/noto/` with the app, on every platform, as long as
  `data/fonts/noto/OFL.txt` ships beside them and nobody sells a font on its own.
- They stay under the OFL inside our AGPL-3.0 app; the OFL says documents made with them are not
  bound by it.
- They are credited in `data/credits.ron` (the `noto_scripts` row) and listed in the app's notices.

**Judgement calls (ours, not the licence's):**

- Leaving out the two Test fonts and the duplicate Noto Sans. The licence does not require shipping
  every file of the repository.
- Shipping the serif, looped, unjoined and other alternative designs (the "style" rows of
  `data/fonts/scripts.json`) although only one design per script is used today: the operator
  approved one file for each of the 206 families, historic scripts included, in the spirit of his
  words about the emoji pack on 2026-12-05 ("I'd rather have a full set instead of seeing boxes
  everywhere"), and the 2026-11-09 rule says space is not scarce for real assets.

Not legal advice: written by developers reading primary sources, not by lawyers.
