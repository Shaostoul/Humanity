# Typography: one typeface, and why the dyslexia font is not it

**Status (2026-12-23).** Settled and built: one typeface, Noto Sans, in the app and on the website
since 2026-09-07; Hack for everything read character by character; no "dyslexia font", but spacing
and size a person can turn up; and, since 2026-12-07, every writing system there is a free font for,
Chinese, Japanese and Korean shipped with the app since 2026-12-13. Since 2026-12-23 both apps have one spacing
control, Theme > Text, with a choice of font, a border and a shadow ([theme-page.md](theme-page.md)). Not built:
the shorter items under "What is still open".

**Code:** the app's fonts are `src/gui/fonts/` (`mod.rs` the chains, `bundled.rs` the fonts that
ship, `system.rs` the computer's own), with the text layout in `vendor/epaint/` and `vendor/egui/`
(`vendor/README.md`); text size is `src/gui/font_size.rs`; a person's own
font, weight and spacing are `src/gui/theme/text_look.rs`; the recovery phrase is drawn by
`src/gui/widgets/phrase_cover.rs`. The website's face, line spacing and Reading Comfort are in
`web/shared/theme.css` and `web/shared/settings.js`, set on `web/pages/theme.html` and `settings.html`. **Data:**
`data/fonts/` (`NotoSans-Regular.ttf`, `noto/`, `noto-cjk/`, `noto-cjk-first/`, `scripts.json`, `samples.json`, and the
licences beside them) and the four text sizes in `data/gui/theme.ron`; the website's copies are
`web/shared/fonts/`. **Tests:** at the end, and `tests/icon_glyph_lint.rs`.

**Its neighbours:** [ui-system.md](ui-system.md) ("Every writing system on the web"),
[web-native-parity.md](web-native-parity.md) (rung 3, where the two apps' text still differs),
[emoji.md](emoji.md) (emoji are pictures; fonts only fill the gaps) and [words-i18n.md](words-i18n.md).

**The record:** the two evaluations behind the choice (2026-09-06: 18 agents, then 15 more), the
evidence with every study and source, the four proposed stacks, the three judges who disagreed, the
bugs as they were found and the startup measurements are word for word in [the
record](../history/2026-09-typography.md), under the names used here.

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected: the
recovery phrase is drawn at the body size, numbered, since 2026-10-16, not at the small one; the
website ships the typeface itself (eight files) and its spacing toggle is Reading Comfort, with no
font change in it; each of the "Bugs this evaluation found in passing" says how it was settled; what
ships beside the exe is one list, `scripts/lib/release-files.js`, not lines of `build-desktop.yml`; since
egui 0.37 a variable font's weight can be set, which the evaluations found impossible in 0.31; and the
open list is what the code still lacks today, with three things this check found (strings on both apps
that are not in monospace, Reading Comfort's line spacing, and the glyph lint's old list).

**Checked again 2026-12-23**, when the spacing control was built: the rows of the table below on lines, letters and
words, and "What is still open".

## The decision, as it now stands

The operator asked for one typeface across the website and the app, and on 2026-09-07 chose the
long-term answer on three criteria: user safety, ease of use and global access. The rules that follow
from it:

1. **Noto Sans is the face people read, in the app and on the website.** It covers 2,965 characters
   where the face it replaced, Ubuntu-Light, covers 1,194: all of Cyrillic and Vietnamese, and most of
   Greek with its extended accents. Its mission is the project's own: no box for any human language.
   Its digits are all the same width without any font feature, so a live number does not shimmer. It is
   a regular weight, where Ubuntu-Light is a light one, which is harder to read for everybody (nobody
   ever chose it; it came with egui). And its licence, the SIL Open Font License with no Reserved Font
   Name, lets us change the file and keep the name. The app compiles in one static Regular file; the
   website serves its own copies of the variable font, weights 100 to 900, in eight subsets, and a
   browser downloads only those a page uses (about 35 KB for a reader of English). The website never
   links to a font service, which would hand every visitor's address to a third party, and the
   server's content policy allows only its own fonts.
2. **Behind it, a chain, never a single file.** egui takes each character from the first face in the
   chain that has it. Ubuntu-Light stays second for a few symbols (U+221E), and Hack third for arrows
   and box drawing: Noto Sans has none of the 112 arrows and Hack has 109. Hack's place is worked out
   from Ubuntu-Light's, so a face added above it can never put a monospace letter in front of a text
   one. The whole chain is under "Every writing system" below.
3. **Hack is the monospace face.** It came with egui, and every replacement measured drew fewer
   symbols in a taller row. It has a dotted zero, a serifed I and a tailed l, so 0 and O, I and l cannot
   be confused.
4. **A string a person reads, copies or compares character by character is drawn in monospace.** The
   recovery phrase, public keys, fingerprints, recovery codes, wallet addresses and invite tickets. The
   ticket needs it most: it is base64, the only kind of string here that can hold 0, O, I and l
   together (public keys are lowercase hex, the wallet address and DIDs are base58, and the phrase is
   lowercase words).
5. **No "dyslexia font", as a default or as a mode.** They have been tested and do not work ("Why not a
   dyslexia font", below). What helps is spacing and size, so the product is one legible face
   everywhere, with spacing and size a person can turn up.
6. **Word spacing always rises with letter spacing.** Letters spaced out while words are not make
   reading slower for everyone, because the words stop standing apart. So a spacing control is one
   control that moves both, never two a person or a later edit can set apart.
7. **Never call it a treatment.** The control is described as spacing and size that many readers find
   easier. It is a small, real help for all readers, and somewhat more for those who struggle.
8. **Same-width digits come before a slashed zero** when a text face is judged. Live numbers are
   everywhere in this app, and the confusion a slashed zero prevents is handled by rule 4.
9. **A font and its licence text live under `data/fonts/`**, never under `assets/`, where a new folder
   does not ship (bug 5 below).
10. **Coverage is measured, never quoted.** A face's characters are read from the file we ship, and a
    glyph is called broken or working from a picture the app's own fonts drew. The first
    recommendation, IBM Plex Sans, rested on a quoted list and turned out to lose scripts.

**Looked at and not chosen**, so nobody has to again: IBM Plex Sans covers fewer characters than the
face it would have replaced (895 against 1,194, less Cyrillic, no extended Greek) and reserves its name;
Atkinson Hyperlegible has 362 characters, Latin only, and digits of unequal width; IBM Plex Mono has 22
of the 112 arrows. The measurements, and the other faces weighed, are in the record.

### The numbers to hold to

From the British Dyslexia Association's Style Guide 2023 (BDA) and WCAG 2.2's 1.4.8 and 1.4.12, checked
against both apps on 2026-12-22.

| What | The target | The app | The website |
|---|---|---|---|
| Body text | 16 to 19 px (BDA) | 16.5 px (`font_size_body`) | the same, from the same file |
| Making it larger | to 200% with nothing lost (WCAG 1.4.4) | Size of everything, 100% to 200%, and Ctrl with + or - (since 2026-11-03) | its own size of everything, and the browser's zoom |
| Line spacing | at least 1.5 | 1.362 as it comes, the font's own: **short of it**; up to twice that by choice | 1.6 (`--line-height`), up to 3.2 by choice; never under 1.7 once a person opens lines at all, and 1.76 with Reading Comfort on (BUG-623) |
| Space after a paragraph | at least 2 times the font size | no control | 2 em with Reading Comfort on |
| Letter spacing a person can reach | 0.12 em | up to 0.2 em (Theme > Text) | the same; 0.12 em with Reading Comfort on |
| Word spacing with it | at least 3.5 times the letter increase (BDA); 0.16 em (WCAG 1.4.12) | 4/3 of the letter increase, so 0.16 em at 0.12: WCAG's figure, short of the BDA's | the same |
| Line length | at most 80 characters, 40 for Chinese, Japanese and Korean; 60 to 70 is best (BDA) | no limit | Content Width, set to Full unless chosen |
| Alignment | left, never justified | held | held |
| Emphasis | bold, not italics or underlining | colour only: there is no bold face | bold |
| Headings | at least 20% larger than body | 47% larger (24.3 px) | the same |

WCAG's 1.4.12 numbers are what a page must survive when a reader applies them, not a recommended dose;
they are used here as the top of the control. Avoid all capitals for running text (BDA).

### What is still open

- **The app's line spacing** is the font's own 1.362 as it comes, under the 1.5 floor (a person can open it on
  Theme > Text since 2026-12-23). The app is the one to change
  ([web-native-parity.md](web-native-parity.md), rung 3).
- **`font_size_small` is still 11.902083** in `data/gui/theme.ron`, well under the 16 px floor, though
  this decision asked for it to be raised. The recovery phrase no longer uses it (the body size, in
  numbered columns, since 2026-10-16), but public keys, invite tickets and the box in Settings where the
  phrase is typed back do.
- **Letter spacing on the keys and the recovery phrase.** The phrase had it from 2026-09-07 until the
  numbered, covered grid replaced the line on 2026-10-16; the keys never did.
- **Bold in the app, and the weight of its own font.** The shipped Noto Sans is one static weight, so Theme > Text
  offers a weight only for a font of the computer that has some. egui's `strong()` changes a word's colour, not its weight, so emphasis in the app
  is colour alone, which a person who sees colours differently may miss. It needs a second family and one
  helper every page uses. The static Bold was downloaded and left out on 2026-09-07 (432 KB nobody could
  see); since egui 0.37 a variable file's weight can be set instead (`FontTweak::coords`). Italics are
  still used for quiet notes in about 40 places in the app and 27 on the website, against the table's
  row on emphasis.
- **Line length.** The website's Content Width starts at Full and does not reach the Library, the page
  with the longest text (`#page-app` in `web/pages/library.html`).
- **Nine places on the website still name Segoe UI** instead of taking the page's face: dialogs in
  `web/chat/chat-profile.js` (six), `web/chat/chat-onboarding.js`, `web/chat/crypto.js` and
  `web/pages/profile-app.js`.
- **The glyph lint's list is older than the fonts.** Seven of the eight characters
  `tests/icon_glyph_lint.rs` calls broken are in files the app has shipped since 2026-12-07 (all but
  the variation selector U+FE0F). Draw each one before taking it off the list (rule 10).
- **The font a person chose is `text.font` in `data/gui/theme.ron`** (since 2026-12-23), in front of the shipped chain,
  which stays named in `src/gui/fonts/mod.rs` and in `web/shared/theme.css` (`--font-own`). Monospace is never
  changed by it: rule 4.

## Why not a dyslexia font

The idea has been tested many times and has failed. A 2026 study pooled 15 others (91 effect sizes, 688
readers; Azzarello, Paek, Hodge, Jameson and Lewis, *Annals of Dyslexia*) and found that special
typefaces make no difference: a pooled effect of -0.04, with a 95% interval from -0.15 to 0.07. OpenDyslexic
did worse than Arial and Times New Roman in one trial, and no one in it preferred it.

Marinus and others (2016) showed why the belief lasts. Weaker readers did read 7 percent more words a
minute in the typeface Dyslexie than in Arial. Then the researchers gave plain Arial the same spacing as
Dyslexie, and the advantage vanished. The help was never in the letters. It was in the spacing, and
spacing is a setting, not a font file.

The spacing help is real but modest, and it depends on the dose. Stagg and Kiss (2021) found extra
spacing sped up dyslexic children by 13 percent and other children by 5 percent; some trials at smaller
doses found nothing. That is an argument for a control everyone can use, not for a mode with a
diagnosis in its name. Galliussi and others (2020) found the one way to do harm: spacing out letters
without spacing out words slowed both dyslexic and typical readers (rule 6).

There is no best font for everyone either. Wallace and others (2022) found a person's fastest font 35
percent faster than their slowest, different for different people, and that what people prefer does not
predict what they read fastest. So a poll never decides the face.

### What the letterform evidence does and does not support

Two claims get mixed up, and only the first is supported. **Clear letter shapes are easier to recognise
at the edge of what someone can see**: small, far away, blurred or at a glance. Open shapes, a two-storey
a, wider letters and a regular rather than a light weight all help there, and they are fair reasons to
choose a face. **Clear letter shapes do not make dyslexic readers faster or more accurate.** A letterform
built to stop b, d, p and q mirroring each other showed no effect at all. Never let the first claim stand
in for the second in anything we publish.

One result points the other way: an eye-tracking study found that OpenDyslexic improved comprehension
though not speed, without controlling for its larger size and wider spacing. The full evidence, the
sources and what could not be read first-hand are in the record.

## Bugs this evaluation found in passing

All six are settled; the numbers are cited elsewhere, so they stay. How each was found is in the record.

1. **Arrows were blank on Linux and macOS** (111 places used U+2192 alone). Fixed 2026-09-07: Hack is in
   the text chain, not only the monospace one.
2. **The page snapshots drew with fonts nobody runs.** Fixed 2026-09-07: every snapshot context installs
   the app's own chains (`snapshot_ctx` in `src/gui/ui_snapshots.rs`), and since 2026-12-07 a character
   nothing can draw fails the test.
3. **Chinese and Japanese were boxes.** Fixed 2026-09-07 from the computer's own fonts, and shipped with
   the app since 2026-12-13 (below).
4. **On a computer with no emoji font, no font was installed at all.** Fixed 2026-09-07: the chains are
   always installed, and depend on no file of the computer's.
5. **A font under `assets/` would not ship.** Still so, by design: `scripts/lib/release-files.js` lists
   what goes beside the exe, which is `data/` and named folders of `assets/` with no fonts among them. So
   fonts and their licence texts go under `data/fonts/`.
6. **egui could not draw colour emoji.** Planned around since 2026-11-20: emoji are drawn as the pack's
   pictures, and OpenMoji Black, the same drawings in one colour, fills every gap
   ([emoji.md](emoji.md)).

## Every writing system (2026-12-07)

The operator asked whether the app supports every language, Chinese and Russian among them: "Can
we safely include all?" Since 2026-12-07 the native app draws every writing system
Unicode has a free font for, the same way on every computer and phone, and says so in words where
one cannot be shown. It rests on egui 0.38 (real shaping since 0.35, font providers since 0.38) and
follows the plan in `docs/reference/research/2026-12-06-all-scripts/README.md`, steps 2 to 5. Since
2026-12-13 the app ships Chinese, Japanese and Korean too (Noto Sans CJK, below), after the operator,
told they came from the computer's own fonts, wrote: "I thought we downloaded all the fonts we had to
earlier. Let's make sure we get that done." (The evaluations of September refused to bundle them, at 16
MB per language, before the 2026-11-09 rule that space is not scarce for real assets.)

### Where a character's picture comes from, in order

1. **The configured faces**, compiled in (`build_font_definitions`): Noto Sans, the face people
   read (Latin, Cyrillic, Greek, Vietnamese); egui's Ubuntu-Light and Hack behind it for symbols
   and arrows; egui's one-colour emoji faces, and OpenMoji Black last, for every emoji not drawn as
   a picture.
2. **The bundled Noto fonts**, `data/fonts/noto/`: 203 files, one Regular file for each non-CJK
   Noto family, 27.7 MB, the SIL Open Font License beside them (`OFL.txt`; the finding is
   `docs/reference/findings/2026-12-07-noto-fonts-every-script.md`). Which file draws which script
   is data, `data/fonts/scripts.json` (written by `node scripts/fonts-script-table.js` from the
   files' own character maps; a new script is a row): the interface design first where the script's
   own family is not it (Arabic: Noto Naskh Arabic UI), then every other file that adds characters
   the rows before it lack. `gui::fonts::BundledFonts`, an egui font provider, reads a file from
   disk the first time a character of its script is drawn, never at startup, and logs it
   (`[Fonts] read NotoSansThai-Regular.ttf (...)`). **Chinese, Japanese and Korean** come from the
   same provider, out of one collection, `data/fonts/noto-cjk/NotoSansCJK-Regular.ttc` (Noto Sans
   CJK 2.004, 19.5 MB, the SIL Open Font License beside it as `OFL.txt`; the finding is
   `docs/reference/findings/2026-12-13-noto-sans-cjk.md`): ten faces sharing one set of glyphs,
   simplified Chinese, traditional Chinese, Hong Kong, Japanese and Korean, each also in a
   monospace design. It is asked for the CJK scripts (Han, kana, Hangul, Bopomofo), for the
   characters those scripts share (、。「」), and for the characters of no one script in its blocks
   (full-width forms, CJK symbols), all named in the table's `cjk` part; read the first time one of
   them is drawn, never at startup, and never for a stray symbol in an interface that shows no CJK.
   **Until the collection is there** (2027-01-01: a computer's small first download leaves it for later, and
   it comes before everything else that is left): the computer's own letters are used, which every Windows
   and Mac has. On a Linux without any, a small file that is always there draws them,
   `data/fonts/noto-cjk-first/NotoSansCJK-First.otf` (1.2 MB, `scripts/first-letters.js`): every letter of
   our own Chinese and Japanese texts, all kana and the 3,755 most used Chinese characters, in the
   simplified Chinese design. It is asked last of all (`gui::fonts::FirstLetters`), so nobody who has better
   letters sees it. With no internet either, the whole app stays readable in both languages; what other
   people write with a rarer letter, or in Korean, shows a box and the line under the message that says so.
3. **The computer's own fonts**, `gui::fonts::SystemFonts` on fontique (the font library Parley
   uses; egui's own `egui_system_font_provider` shows the pattern, credited in `system.rs`): the
   operating system's list of installed fonts, read once on a background thread at startup, and
   asked only for what the bundle does not answer: the rarest Han characters (one font holds at
   most 65,535 glyphs, so most of CJK Extension B and later is not in the collection), the
   writing systems no Noto font draws yet, and any other character the layers above lack. Its
   language is the family's, so a Han character comes from the font of that language's
   tradition. The hand-written lists of font paths per operating system that this replaces are
   deleted.
4. **Nothing.** The character is a box, and the app says so (below).

A file that is missing or broken is logged and its characters go to the next layer, so a damaged
install shows fewer writing systems, never a crash.

### Right to left

Arabic, Hebrew, Persian, Urdu, Syriac, Thaana, N'Ko and the other right-to-left scripts are laid
out in reading order: words of a sentence from the right, numbers left to right inside them, a
caret and a selection where the letters are. egui 0.38 does not do this yet; the copy of egui and
epaint in `vendor/` carries egui PR #8577 (the Unicode bidirectional algorithm per paragraph, rows
placed in visual order, a cluster of several glyphs drawn as one picture) and the caret clamp of
PR #8698, until a release has both (`vendor/README.md`, with the condition for dropping them). Mirroring
the whole interface for a right-to-left interface language is a later, separate rung.

### Word ends for Thai, Lao, Khmer and Burmese

These four are written without spaces between words, so a line may only wrap where a word ends.
The vendored text layout asks Unicode's line breaker (ICU4X's `icu_segmenter`, with its word lists)
where the words end, for paragraphs that hold those scripts and are too wide for their row, and
never ends a row inside a grapheme cluster in any script (a vowel sign never starts the next row
away from its letter). ICU4X's learned (LSTM) model is not used: no learned model ships in the app.
The licences and the comparison with egui PR #8836's word lists:
`docs/reference/findings/2026-12-07-word-ends-thai-lao-khmer-burmese.md`.

### Chinese, Japanese and Korean in each language's own style

A Han character is drawn differently in Simplified Chinese, Traditional Chinese, Japanese and
Korean. Four font families (`cjk-ja`, `cjk-zh-Hans`, `cjk-zh-Hant`, `cjk-ko`, copies of the
proportional chain) are drawn in their own language (`gui::fonts::family_language`): the bundled
collection's face for that language, and for a character it lacks, the computer's font for it. The
Proportional and Monospace families take the interface language's face (`zh`, `zh-CN`, `zh-Hans`:
simplified; `zh-TW`, `zh-Hant`: traditional; `zh-HK`, `zh-MO`: Hong Kong's), and an interface
language that is none of them takes the first face the table lists, simplified Chinese (as the
computer's font lookup does: the research's section 2.4). Each family keeps the one face it was
given, so a page never mixes two designs of the same script. A chat message that holds kana
is Japanese and one that holds Hangul is Korean (`gui::fonts::cjk_family_for`); any other message
takes the interface language's style. A message written only in Han characters says nothing about
which language it is, so it takes the interface language: the limit until messages carry their
writer's language.

### Saying when a script cannot be shown

Under a chat message holding characters nothing on this computer can draw, one muted line names the
writing systems in words (`chat.script_unshown`: "Some letters here cannot be shown on this
computer (...): none of its fonts has them, so they appear as boxes."), from
`gui::fonts::unshown_scripts`. A box is never silent where people read other people's words.

**What still cannot be shown, and why (2026-12-07).** Twelve scripts have no Noto font yet, all
encoded in Unicode 16 (2024) or 17 (2025): Beria Erfe, Garay, Gurung Khema, Jurchen, Kirat Rai, Ol
Onal, Proto-Cuneiform, Seal, Sidetic, Tai Yo, Tolong Siki and Tulu-Tigalari. They show when the
computer has a font for them, and as boxes (with the line above) when it does not; when Noto
publishes fonts for them, they are new rows. Chinese, Japanese and Korean ship with the app since
2026-12-13; only the rarest Han characters, past what one font can hold, depend on the computer's
fonts (Windows has most of them; a computer without them shows boxes and says so).

### Reuse, and the switch

Three things are shared across the app's egui contexts (the main window and every in-world screen)
and obey the Dev page's "turn off all reuse" switch (`HUMANITY_NO_REUSE=1`): the configured
definitions (built once), each bundled file, the CJK collection among them (read once, shared by
every context), and the system's font list (read once). With reuse off each context builds its own
definitions, reads the files afresh and lists the system's fonts again. Nothing is kept across runs.

### Startup

**Letters that come later** (2027-01-01). A computer's small first download has no Chinese, Japanese and
Korean collection, and no sign writing, Tangut or Duployan; the app fetches them before all other files
([downloadable-packs.md](downloadable-packs.md) section 7). Until they are here such a character goes to the
computer's own fonts, and when they came `gui::fonts::letters_came` looks at the files again.

No font file is read at startup: a bundled file is read when a character first needs it, and the list of
the computer's fonts is made on a background thread. Keep it so. Setting the fonts up took 3 to 8 ms on
the operator's PC (2026-12-08), where reading four of the computer's fonts first had taken 20 to 22 ms;
the measurements are in the record.

### Tests

- **No box in any test.** The test build sets `MissingGlyphPolicy::Panic`: every test that lays out
  app text with the app's fonts fails, naming the character, instead of drawing a box a snapshot
  would hide.
- `gui::fonts::tests::every_bundled_writing_system_draws_without_a_box`: every character of every
  script a bundled row is asked for (over 150 scripts, over 30,000 characters), both families, with
  the bundle and no computer fonts.
- `every_sample_line_draws_without_a_box`: a line in each living writing system,
  `data/fonts/samples.json` (each language's name for itself), Chinese, Japanese and Korean
  included, with the app's own fonts alone, on any machine.
- `every_cjk_character_draws_from_the_bundle`: every character the collection is asked for (over
  40,000) in the proportional, monospace and four language families, with no computer fonts; and
  `every_translation_draws_with_the_apps_own_fonts`, every character of every `data/i18n/` file.
  CI's Linux runner, which has no CJK font, runs both.
- `bundled_cjk_draws_each_language_in_its_own_face` and `bundled_cjk_face_for_each_language`: the
  face a family's language gets, and that the faces really draw an ideograph differently.
- `right_to_left_lines_read_from_the_right` and `a_caret_never_drifts_in_split_vowels` (Bengali,
  Tamil, Malayalam), both red on the vendor copy with PR #8698 alone and green with #8577; and in
  the text box tests
  `a_caret_in_a_right_to_left_word_stands_between_its_letters`.
- `spaceless_scripts_wrap_at_word_ends` (Thai, Lao, Khmer) and `a_row_never_starts_inside_a_cluster`,
  both red without the word-ends patch.
- `cjk_family_for_*` and, on Windows, `system_fonts_draw_cjk_by_language_on_this_windows_pc` (the
  last layer still finds each language's design for what the bundle lacks).
- The snapshot `chat_scripts` (`just snapshot chat_scripts`): a chat in many scripts, looked at.

### The website

Browsers already shape, lay out right to left, wrap Thai at word ends and fall back to the
computer's fonts, so the website shows every script the visitor's device has a font for. What the
web does about devices without one is decided in `docs/design/ui-system.md`, "Every writing system
on the web".
