# May the desktop app ship Noto Sans CJK, so it draws Chinese, Japanese and Korean itself?

**Researched: 2026-12-13.** Not legal advice: this was written by developers reading primary
sources, not by lawyers. The file was downloaded on this date after the operator, told that the app
drew Chinese, Japanese and Korean from the computer's own fonts and shipped none, wrote: "I thought
we downloaded all the fonts we had to earlier. Let's make sure we get that done."

**The question.** May HumanityOS bundle the static Regular collection of Noto Sans CJK
(`Sans/OTC/NotoSansCJK-Regular.ttc` from the `googlefonts/noto-cjk` repository) in
`data/fonts/noto-cjk/`, so the native app draws Chinese, Japanese and Korean on every computer
without relying on the computer's own fonts, and on what conditions?

## The short answer

- **Yes.** The collection is licensed under the SIL Open Font License 1.1, the same licence as the
  203 Noto files the app has shipped since 2026-12-07
  (`docs/reference/findings/2026-12-07-noto-fonts-every-script.md`). The licence file in the
  repository's `Sans/` folder, and every face's own licence field, say so.
- **The conditions that apply to us:** each copy must carry "the above copyright notice and this
  license" (we ship the repository's `Sans/LICENSE` unchanged as `data/fonts/noto-cjk/OFL.txt`;
  the copyright notice, "© 2014-2021 Adobe (http://www.adobe.com/).", is inside every face, and we
  also print it in `LICENSES.md` and the app's credits); the font may not be "sold by itself"; and
  it stays under the OFL.
- **No Reserved Font Name** is declared after the copyright statement, so the RFN condition does
  not bind us. The collection itself is not modified; since 2027-01-01 a small part of it ships too
  (next point).
- **A small part, 1.2 MB (added 2027-01-01):** `data/fonts/noto-cjk-first/NotoSansCJK-First.otf` holds
  4,827 letters of the simplified Chinese face, copied stroke for stroke by `scripts/first-letters.js`.
  The licence calls that a Modified Version ("in part or in whole"): it may be made and shipped under the
  same licence, which stands beside it as `OFL.txt`, and not sold by itself. With no reserved name it may
  keep the font's name.
- **What we ship:** one file, 19,484,784 bytes, holding ten faces: Noto Sans CJK JP, KR, SC, TC and
  HK, and Noto Sans Mono CJK in the same five regions, version 2.004.

## Findings

### 1. The licence file

- **Source:** <https://github.com/googlefonts/noto-cjk/blob/main/Sans/LICENSE>, read 2026-12-13 at
  the repository's `main`, commit `f8d157532fbfaeda587e826d4cd5b21a49186f7c`. The file was last
  changed by commit `a99a4354c68964f6bfac488d01010b1fb6d9178a`, dated 2022-03-20, titled "Fix
  addition of LICENSE to zip files by moving it to both Sans and Serif since they should both be
  self-contained projects eventually"; 4,301 bytes, git blob
  `d952d62c065f3f35fb83a173496e90b21525aef3` (the downloaded copy's own hash matched). Copied
  unchanged to `data/fonts/noto-cjk/OFL.txt`.
- **Its opening:** "This Font Software is licensed under the SIL Open Font License, Version 1.1."
  Unlike the Noto project's other licence file, it carries no copyright line of its own: the
  notice is in the fonts (finding 2).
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
  distributed entirely under this license, and must not be distributed under any other license. The
  requirement for fonts to remain under this license does not apply to any document created using
  the Font Software."
- **Reserved Font Name:** "\"Reserved Font Name\" refers to any names specified as such after the
  copyright statement(s)." The copyright statement (finding 2) names none.

### 2. The file's own notices (measured on the downloaded file)

- **Source:** the collection itself, each face's `name` table (Windows, English), read with a small
  reader written for this question on 2026-12-13.
- **Every face's licence field (ID 13):** "This Font Software is licensed under the SIL Open Font
  License, Version 1.1. This Font Software is distributed on an \"AS IS\" BASIS, WITHOUT
  WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the SIL Open Font License
  for the specific language, permissions and limitations governing your use of this Font
  Software." Licence URL (ID 14): "http://scripts.sil.org/OFL".
- **Copyright notice (ID 0):** "© 2014-2021 Adobe (http://www.adobe.com/)." No Reserved Font Name
  follows it.
- **Trademark (ID 7):** "Noto is a trademark of Google Inc." We name the font by its own name to
  credit it, and do not rename or modify it.
- **Faces, in order (ID 1), all "Version 2.004;hotconv 1.0.118;makeotfexe 2.5.65603" (ID 5):**
  0 Noto Sans CJK JP, 1 KR, 2 SC, 3 TC, 4 HK, 5 Noto Sans Mono CJK JP, 6 KR, 7 SC, 8 TC, 9 HK.
- **Each face has its own character map:** 直 (U+76F4) maps to glyph 27873 in the JP face, 27874
  in SC and TC, 27875 in HK; 骨 (U+9AA8) to 45132 in JP, 45133 in SC, 45134 in TC. So choosing a
  face chooses the region's design, with no language tagging needed.

### 3. The release and the file's integrity

- **Source:** the repository's `Sans/NEWS.md`, read 2026-12-13: "## Noto Sans CJK Release Notes",
  "## 2.004", "Release Date: April 28, 2021." and "Both Noto Sans CJK and Noto Serif CJK are
  licensed under the SIL Open Font License, Version 1.1."
- **The file:** GitHub's contents API for `Sans/OTC/`, read 2026-12-13, listed
  `NotoSansCJK-Regular.ttc` at 19,484,784 bytes, git blob
  `a2033d0e4e53f568c3f418a7d5d8c951af3f76c1`. Its last change is commit
  `165c01b46ea533872e002e0785ff17e44f6d97d8`, dated 2021-04-30, "Remove mapping for U+2252 and
  U+25C8"; the file was downloaded from that commit.
- **Checks made before anything was copied into the repository:** the downloaded file's git object
  id and size matched the API's, and its first four bytes are the collection signature `ttcf`.
  Nothing downloaded was run.

### 4. Which file, of the repository's formats

- **Source:** the repository's `Sans/README.md`, read 2026-12-13. Of the static collections:
  "Select this deployment format if you want all five languages and particular weights, or if your
  environment does not support the Super OTC."
- **The other formats, measured or listed on 2026-12-06** (`docs/reference/research/2026-12-06-all-scripts/README.md`,
  section 4.2): per-region subset files (4.5 to 8.3 MB each, each with only its region's
  characters), the variable collection (32.7 MB), and one full file per language (about 16 MB
  each). The one Regular collection is the smallest file that holds every character in every
  region's design.

## What is still unknown, and what would settle it

- **Characters past the collection.** One font holds at most 65,535 glyphs, so the rarest Han
  characters (most of CJK Extension B and later) are not in it. Those still come from the
  computer's own fonts, or show as boxes with the line that says so. A font that covers them
  (several exist under open licences) would be a separate question and a separate finding.
- **A later release.** Noto Sans CJK 2.004 has been the current release since 2021. A newer one
  would be read again, licence included, before it replaces this file.

## Sources you could not reach

None: every page above answered.

## What it means for this project

Not legal advice, again: developers reading the licence and the file.

**Certain:**

- The collection may ship in `data/fonts/noto-cjk/` with the app, on every platform, as long as
  `data/fonts/noto-cjk/OFL.txt` ships beside it and nobody sells the font on its own.
- It stays under the OFL inside our AGPL-3.0 app; documents made with it are not bound by it.
- It is credited in `data/credits.ron` (the `noto_cjk` row), `CREDITS.md` and `LICENSES.md`, with
  its copyright notice.

**Judgement calls (ours, not the licence's):**

- One weight (Regular), the same as every other bundled Noto file; the app draws no other weight.
- Sans only: Noto Serif CJK is not shipped. The app's interface is a sans design throughout, and
  the operator's aim, no boxes, is met by the sans collection.
- The app reads this file before the computer's own fonts, so Chinese, Japanese and Korean look the
  same on every computer and phone, as the other writing systems do since 2026-12-07.
