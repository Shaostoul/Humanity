# Every human writing system in the native app: what it takes, and the best route

**Research date: 2026-12-06.** Every source below was read on that date. egui's code was read at the
`0.38.0` tag (commit `41b4e10d14ab9f0ca6cf19c0074a9c1f13813f9e`, tagged 2026-12-01) through the GitHub
API; our own code at `ce3fc30ac`. Each quotation carries its source's own date where it has one. egui
releases about every six weeks and the work this report depends on is moving, so compare these dates
with today's before acting on them.

This is a comparison scan, not a legal finding. The font licence is quoted from the source repository
below; adopting a font family still gets its own dated finding in
[`docs/reference/findings/`](../../findings/README.md). It builds on, and does not redo,
[`docs/design/typography.md`](../../../design/typography.md) (why Noto Sans; the 0.31 engine limits are in
[its record](../../../history/2026-09-typography.md)) and
[`src/gui/fonts.rs`](../../../../src/gui/fonts/mod.rs) (today's fallback chains; since 2026-12-07 the folder `src/gui/fonts/`).

**How claims are marked.** **[source]**: I read it in the code or on the primary page and quote it.
**[reported]**: a third party reported it on egui's GitHub with a reproduction; I did not run it.
**[inferred]**: my reasoning from the code, not run. **[measured]**: a count or size I took myself on
2026-12-06 (regexes and method given). Nothing here was compiled or booted; no font file was downloaded
(sizes come from repository metadata).

---

## The plain answer

**What works today (egui 0.31).** Latin, Cyrillic and Greek are drawn properly, Armenian mostly, Georgian
a quarter of the way. Chinese and Japanese work on Windows because the app borrows the computer's own
font (Korean is being added the same way today). Emoji are drawn as the OpenMoji pictures. Every other
writing system (Arabic, Hebrew, Hindi and the other Indian scripts, Thai, Khmer, Burmese, Amharic,
Tibetan and more) shows empty boxes.

**Why more fonts alone cannot fix it.** Many scripts are not "one letter, one picture". Arabic letters
change shape depending on their neighbours and join into words; Arabic and Hebrew run right to left
while numbers inside them run left to right; Hindi, Bengali and Tamil stack and reorder letters and
place vowel marks around them; Thai and Burmese put marks above and below. Software that does this is
called a *shaper* (rearranging letters into the right pictures) plus a *bidi* step (putting
right-to-left and left-to-right pieces in the order they are read). egui 0.31, the version we use, has
neither: it places one picture per letter, left to right. So even with the right font, Arabic would
come out as disconnected letters in the wrong order.

**What upgrading egui to 0.38 (released 2026-12-01) fixes.**
- It has a real shaper now (harfrust, a Rust copy of HarfBuzz, the shaper Chrome and Android use).
  Arabic words join, Hindi letters combine, marks sit where they belong.
- It can find the computer's own font for any script on Windows and on Android phones, so no script
  needs to be a box.
- It can draw colour emoji from the system, use variable fonts (so real bold), and sharpen small text.

**What 0.38 still gets wrong.**
- **Right-to-left text** (Arabic, Persian, Urdu, Hebrew and others): one word comes out right, but a
  sentence comes out with its words in reverse order, numbers land in the wrong place, and in a text
  box the cursor gets lost. In a developer build one key combination can even crash the app.
- **Bengali, Tamil, Malayalam** vowel signs that wrap around a letter make the text cursor drift by
  one position after each such letter.
- **Thai, Lao, Khmer, Burmese** are written without spaces between words, and egui does not know
  where words end, so a long line wraps in the middle of a word.
- **Chinese versus Japanese**: the same character is drawn slightly differently in each language.
  egui picks one style for the whole computer (from its language setting), not per message.

Volunteers have written fixes for the first two and they are waiting in egui's review queue (nine open
pull requests as of today, none merged). Nothing upstream addresses Chinese versus Japanese per
message yet, and a dictionary-based word wrap for Thai and its neighbours exists only inside one very
large pull request.

**Recommended route** (each step is a rung of the real thing, nothing thrown away):
1. Move our 3D renderer to the graphics library version egui 0.38 needs (wgpu 24 to 30). Each egui
   release is tied to one version of it, so this lands together with step 2, in one change or in four
   paired steps.
2. Upgrade egui to 0.38. Let it find system fonts, and ship about 6 MB of Noto fonts (the same family
   as our main typeface) covering about fifty living scripts so every computer and phone shows them
   the same way. Delete the hand-written font path lists this replaces.
3. Bring in the right-to-left and cursor fixes: help get them merged upstream, and if they are not
   merged by the time step 2 lands, carry them as a patched copy under `vendor/` the way we already
   carry three patched crates. Steps 2 and 3 should ship together, so Arabic and Hebrew never reach a
   person half fixed.
4. Teach the line wrapper where Thai, Lao, Khmer and Burmese words end (Unicode's own word-break
   data), and offer it upstream.
5. Draw Chinese, Japanese and Korean text in each language's own style when we know the language.
6. Later and separately: mirror the whole interface for a right-to-left interface language, and
   vertical writing (traditional Mongolian), which egui has no notion of at all.

**Not switching text engines.** Two other Rust text engines (Parley and cosmic-text) already do
right-to-left text, but both would mean replacing how every label and text box in the app is drawn,
and egui's own attempt to adopt Parley stalled because the two fit badly. egui now uses the same
building blocks as Parley, so fixing egui's last gaps is the smaller, shared fix.

**What it costs.** This is the largest dependency move the native app has made: the renderer moves six
wgpu versions (4,506 `wgpu::` mentions in 85 files, 57 shader files), and the interface moves seven egui
versions (about 470 GUI files use egui; every page's `draw` function changes shape). Both need the
world boot check and a full snapshot review. Counts are in section 5. The website needs none of this:
browsers already do all of it, so this is the native app catching up to its own mirror.

---

## 1. egui 0.38's text layout, read from the source

### 1.1 egui 0.31 today: one glyph per character, no shaping

**[source]** epaint 0.31.1, `src/text/text_layout.rs` lines 157 to 167 (our registry copy): the layout
loop walks `for chr in job.text[byte_range.clone()].chars()`, looks up one glyph per character with
`font.font_impl_and_glyph_info(chr)`, and adds only `font_impl.pair_kerning(last_glyph_id,
glyph_info.id)` between neighbours. `src/text/font.rs` line 504: `// TODO(emilk): heed bidi characters`.
This matches the main session's measurement and `docs/design/typography.md` (that part is in its record
since 2026-12-22, `docs/history/2026-09-typography.md`).

### 1.2 In 0.38, whole runs are shaped with harfrust

**[source]** epaint 0.38's `Cargo.toml` depends on `harfrust`, `skrifa`, `vello_cpu`,
`unicode-segmentation`, `unicode-general-category` and `unicode-properties`. It has no bidi crate.
egui's workspace pins `harfrust = "0.15.0"` with the comment "Can't update to 0.16+: it needs read-fonts
0.47, but fontique 0.13, skrifa 0.49, and usvg 0.50 pin read-fonts 0.46".

`crates/epaint/src/text/text_layout.rs` splits each paragraph into runs, one font face per run, never
splitting a grapheme cluster (`segment_into_runs`), then shapes each run as one harfrust buffer
(`shape_text`):

```rust
    buffer.set_flags(flags);
    buffer.push_str(text);
    buffer.guess_segment_properties();

    let shaper_font = harfrust::ShaperFont::new(font);
    if let Err(err) = harfrust::shape(&shaper_font, buffer, harfrust::ShapeOptions::new()) {
```

So it is full OpenType shaping of a run (GSUB substitutions such as Arabic joining forms and Indic
conjuncts, GPOS positioning such as mark attachment and kerning), not kern pairs only. The PR that
added it, #8031 (merged 2026-04-06, released in 0.35.0 on 2026-06-25), lists "GPOS kerning", "GSUB
substitutions: ligatures (fi, fl), contextual alternates, and other OpenType features" and "Combining
marks: diacritics (e.g. ɔ̃) are positioned via anchor tables".

**[inferred, high confidence]** A run in one face therefore renders correctly for left-to-right complex
scripts (Devanagari and the other Indic scripts, Sinhala, Thai, Lao, Khmer, Myanmar, Tibetan, Javanese)
when the face supports the script: harfrust is "A complete HarfBuzz shaping algorithm port to Rust"
(its `Cargo.toml` description) and carries HarfBuzz's script shapers. I did not render these.

### 1.3 Script, direction and language are guessed per run, never passed in

**[source]** The only call that sets them is `buffer.guess_segment_properties()`. harfrust 0.15.0's docs
(docs.rs, read 2026-12-06): it "Guesses the direction, script and language of the buffer contents" and
"Only properties that are still unset are filled in." `LayoutJob` and `TextFormat` in 0.38 have no
direction or language field, so nothing the app knows (the message's language, the paragraph's
direction) reaches the shaper. Language matters for a few localized letterforms (OpenType `locl`: for
example Serbian and Bulgarian Cyrillic, Marathi, Urdu digit forms), which 0.38 therefore cannot select.

### 1.4 No bidi: right-to-left runs are placed left to right

**[source]** The run segmenter's own comment, 0.38 `text_layout.rs`:

> NOTE: Segmentation is by font face, not by Unicode script. A run may mix scripts (e.g. Latin +
> Cyrillic) when they share the same font. This is acceptable for scripts with similar shaping rules,
> but would need script-aware splitting once RTL/bidi support is added.

and 0.38 `crates/epaint/src/text/unicode.rs`, where the bidi control characters are simply made
invisible: `// TODO(emilk): heed bidi characters`. There is no UAX #9 (Unicode bidirectional algorithm)
code anywhere in epaint; `unicode-bidi` appears in egui's `Cargo.lock` only as another crate's
dependency.

**[reported]** Issue #8576 (opened 2026-09-17, open), measured on 0.36.2 with Noto Naskh Arabic installed:

> The same rows also render with the words mirrored (`مرحبا 123 عدد` for `عدد 123 مرحبا`), because each
> RTL run comes back visually ordered but the runs are still placed left to right.

A tester on PR #8577 (2026-12-05), with Arial and Heebo behind egui's fonts: "On `main` (daf857d) none
of the 22 lines comes out in the right order." The maintainer's long-standing position, issue #1016
(2023-09-22): "There's no plans to implement this in egui right now (it is _a lot_ of work). I rather
switch out the text layout and rendering in egui than work on it further." Issue #1016 is still open
(last comment 2026-10-29).

### 1.5 The fallback chain splits a right-to-left sentence at every space

**[source]** 0.38 `crates/epaint/src/text/family.rs`: each character goes to "The first face in the
whole chain whose charmap supports `c`", cached per character ("Cache: `char → which face in the
fallback chain owns this char`"). Our first face is Noto Sans, which has a space and digits but no
Arabic or Hebrew. **[inferred, then confirmed by a report]** So in an Arabic sentence each word comes
from the Arabic face and each space from Noto Sans: every word becomes its own run, is shaped right to
left on its own (correct), and the runs are laid left to right (wrong). PR #8919 (2026-11-21, draft)
describes exactly this: "A phrase is then split into one run per word. Every run is shaped right to
left on its own, but the runs are laid out left to right, so the words of a sentence come out in
reverse order."

### 1.6 Text boxes: the one-glyph-per-character rule, and how 0.38 breaks it

**[source]** 0.38 `layout_shaped_run` keeps one glyph per character "so that `glyphs.len() ==
char_count` — an invariant that all cursor and selection code relies on." It emits zero-width
continuation glyphs for clusters with more characters than glyphs, assuming cluster offsets increase.

**[reported]** Two ways 0.38 breaks that invariant, both unfixed at the 0.38.0 tag (I checked the code
the fixes change is unchanged there):
- Right-to-left runs come back from harfrust in visual order, so cluster offsets decrease and the
  padding goes wrong: "`n` characters became `2n - 1` glyphs" (PR #8698, 2026-10-11). Its consequence:
  "In a `TextEdit` holding `Aurora بب`: End, then Ctrl+ArrowLeft panics with overflow checks. Without
  them the cursor jumps to the start of the text, and Ctrl+Backspace deletes all of it." Our debug and
  test builds run with overflow checks, so this is a crash path for any Arabic or Hebrew a person types.
- Split vowels: "Bengali "কো" (U+0995 U+09CB) shapes into three glyphs, with the vowel sign's two halves
  either side of the consonant; so do "কৌ" and the split vowels of Tamil and Malayalam ... so each such
  cluster shifted every later caret by one" (PR #8990, 2026-11-30).

Our own code also reads galley internals in 32 places in about ten files (`.glyphs`, `galley.rows`;
mostly the emoji inline and label layers) **[measured]**; those assume the same invariant.

### 1.7 Line breaking: no dictionary, so Thai, Lao, Khmer and Burmese wrap mid-word

**[source]** 0.38 `RowBreakCandidates` knows these break kinds only: whitespace, CJK ideographs and kana
("Logograms ... or kana ... are good candidates for line break"), before a CJK character, a dash, ASCII
punctuation, and "Breaking after just random character is some times necessary." `line_break` offers a
candidate after every glyph (`row_break_candidates.add(i, &paragraph.glyphs[i..])` for each `i`).
Thai, Lao, Khmer and Burmese put no spaces between words, so a long line of them breaks at the "any"
candidate. **[inferred]** Since a candidate exists after every character, the break can fall between a
consonant and its combining vowel or tone mark, putting the mark at the start of the next row. Korean
uses spaces between words, so it wraps acceptably even though `is_cjk` leaves Hangul out ("TODO(bigfarts):
Add support for Korean Hangul.").

### 1.8 Script by script

| Writing systems (examples of languages) | egui 0.31 today | egui 0.38 with system or bundled fonts | Still needed |
|---|---|---|---|
| Latin, Cyrillic, Greek | Right (Noto Sans) | Right, plus GPOS kerning and ligatures | Nothing |
| Armenian, Georgian | 90% and 25% of glyphs | Right **[inferred]** (no contextual shaping needed) | Nothing |
| Hebrew, Yiddish | Boxes | One word right; sentences in reverse word order; numbers misplaced; caret lost | Bidi, glyph count (rung 3) |
| Arabic, Persian, Urdu, Pashto, Sorani Kurdish, Uyghur; also Syriac, Thaana, N'Ko, Adlam, Hanifi Rohingya | Boxes | Words join correctly; same sentence and caret faults; a typed-text crash path in debug builds | Bidi, glyph count (rung 3) |
| Devanagari (Hindi, Marathi, Nepali), Gurmukhi, Gujarati, Kannada, Telugu, Odia, Ol Chiki | Boxes | Right **[inferred]** | Nothing beyond per-language forms |
| Bengali, Tamil, Malayalam, Sinhala (split vowels) | Boxes | Drawn right **[inferred]**; caret drifts after split vowels **[reported]** | Glyph count (rung 3) |
| Thai, Lao, Khmer, Myanmar (also Tai Tham, New Tai Lue) | Boxes | Drawn right **[inferred]**; wraps mid-word | Word-break data (rung 4) |
| Tibetan, Javanese, Balinese | Boxes | Drawn right **[inferred]** | Nothing known |
| Hangul (Korean) | Boxes (system font being added today) | Right | Per-language style for shared Han (rung 5) |
| Han (Chinese), kana (Japanese) | System font, one style for both | Right glyphs; style follows the computer's language, and Chinese text on a non-Chinese Windows mixes two fonts **[source, section 2.4]** | Per-language style (rung 5) |
| Ethiopic (Amharic, Tigrinya), Cherokee, Canadian syllabics, Yi, Vai, Tifinagh, Bamum | Boxes | Right with a font **[inferred]** | Nothing |
| Traditional Mongolian | Boxes | Joined horizontally at best; no vertical text | Vertical layout (rung 6) |
| Emoji | OpenMoji pictures and OpenMoji Black | Same, plus optional system colour emoji | Nothing |
| Historic and notation scripts (cuneiform, hieroglyphs, SignWriting) | Boxes | Glyphs if a font is present; SignWriting's two-dimensional layout untested | Optional font pack |

### 1.9 Parley: planned in 2025, stalled since

**[source]** egui's CHANGELOG for 0.33.0 (2025-10-09): "As a step towards using
[parley](https://github.com/linebender/parley) for font rendering, @valadaptive has refactored the font
loading and rendering code." The Parley pull request, #5784 "[WIP] Render text with Parley", is still a
draft, last updated 2026-03-03. Its author wrote on 2025-11-10:

> To an outside observer, it probably looks like this PR is 90% of the way there and just needs that
> last 10%, but unfortunately that last 10% is basically impossible considering how Parley's API is
> structured. It *really* wants to be given a full rectangle that it can arrange text inside, however
> it wants, and egui really doesn't work with that model.

and that he was "more likely to just go directly to the underlying APIs (skrifa, HarfRust, and whatever
rasterizer I end up going with) and wire those into egui." That is what egui then did: 0.34.0
(2026-03-26) "The font rendering backend was switched from `ab_glyph` to `skrifa` + `vello_cpu`", 0.35.0
added harfrust, 0.37.0 added fontique-based system fonts. **[inferred]** Parley adoption is not active;
egui is assembling its own pipeline from Parley's building blocks (skrifa, harfrust, fontique).

### 1.10 The bidi work waiting in egui's queue

**[source]** Open pull requests on emilk/egui, read 2026-12-06. None has an approving review. The
maintainer left review comments on #8698 on 2026-10-12 (asking whether a run can mix directions);
the others have no maintainer comments.

| PR | What it does | Author, opened, last update | Size | State |
|---|---|---|---|---|
| #8698 | Fixes the `2n - 1` glyphs in right-to-left runs and the Ctrl+ArrowLeft overflow | Odessa-Draekavik, 2026-10-11, 2026-10-22 | +80/-7 | Open, reviewed by emilk |
| #8990 | One glyph per character when a cluster shapes into more glyphs (split vowels) | crmne, 2026-11-30, 2026-12-05 | +504/-51 | Open |
| #8577 | UAX #9 levels per paragraph with `unicode-bidi`, right-to-left runs shaped as such, rows reordered visually, direction-aware caret and selection | abdu-benayad, 2026-09-17, 2026-12-05 | +796/-129 | Draft; two independent testers report it right on Arabic and on 20 of 22 Hebrew lines |
| #8919 | Keeps a right-to-left phrase from a fallback font in one run (word-order fix only) | Ninso112, 2026-11-21, 2026-11-23 | +40/-2 | Draft |
| #8818, #8822, #8825, #8828, #8815 | A narrower series: bidi runs, paragraph direction and L1/L2, grapheme-cluster editing, caret affinity, `Style::right_to_left` | ahmedhosnypro, 2026-11-01 to 2026-11-14 | +1,156 to +3,500 each | Open |
| #8836 | "Full RTL support": everything above plus interface mirroring and dictionary word breaking for Thai, Lao, Khmer and Myanmar | ahmedhosnypro, 2026-11-04, 2026-11-13 | +225,905/-2,066 (mostly word lists and snapshots) | Open |

#8577's own description of its approach: "`layout` resolves UAX #9 embedding levels per paragraph with
`unicode-bidi` (first-strong direction, like `dir="auto"`; ASCII text takes no new path). Runs split on
level as well as face, RTL runs are shaped with `Direction::RightToLeft`, and `Row::glyphs` stays in
logical order with one `Glyph` per char". It touches 9 files (epaint's text layout, font face, atlas, and
egui's selection painter). It leaves out "L1 (trailing whitespace at paragraph level), an explicit
paragraph-direction override on `LayoutJob`".

---

## 2. System fonts: `egui_system_font_provider` and fontique

### 2.1 How it finds a font

**[source]** `crates/egui_system_font_provider/src/lib.rs` at 0.38.0:

> [`SystemFontProvider`] is an [`epaint::text::FontProvider`] backed by [`fontique`], which uses the
> operating system's own font fallback (CoreText, DirectWrite, fontconfig, or Android's `fonts.xml`) to
> find an installed font for a script and locale.

> The font files are memory-mapped, not copied.

It needs no eframe: it is installed with `egui::Context::add_font_provider` (0.38 `context.rs`), which
our own egui-winit plus egui-wgpu setup can call from `install_fonts`. egui asks a provider only when no
configured font has a character, "at most once per (family, character)", and appends the font it gets
to that family's chain after the configured fonts (0.38 `font_provider.rs`).

### 2.2 Windows

**[source]** fontique's Windows backend is DirectWrite (`fontique/src/backend/dwrite.rs`; `Cargo.toml`
target dependency `windows` with `Win32_Graphics_DirectWrite`). egui fixed a Windows Chinese gap in
0.37 (PR #8688, merged 2026-10-13): "On Windows with a non-Chinese locale, fontique's Han fallback is a
single Japanese font (Yu Gothic UI), which lacks many Simplified Chinese characters like 这 and 还.
These rendered as tofu even with Microsoft YaHei installed." The provider now retries the other Han
locales.

### 2.3 Android with NativeActivity

**[source]** fontique 0.13's Android backend (`fontique/src/backend/android.rs`, the version egui 0.38
uses) reads plain files, no Java and no JNI:

```rust
let android_root: String = std::env::var("ANDROID_ROOT").unwrap_or("/system".to_string());
```

then scans `<root>/fonts` and parses `<root>/etc/fonts.xml` for per-script and per-language fallback,
with roxmltree as its only Android dependency. **[inferred]** So it works the same under NativeActivity
as under any other activity: app processes may read `/system/fonts` (our 0.31 code already reads
`/system/fonts/NotoSansCJK-Regular.ttc`). Two cautions: Android 15 added `font_fallback.xml`, and
Android's documentation says `fonts.xml` "is being deprecated" while still requiring that changes to the
new file "must be made to fonts.xml" (source.android.com "Implement custom fonts", read 2026-12-06 with
a page-reading tool; re-check the wording before citing it as exact). And emoji font updates delivered
through Google Play services live outside `/system/fonts`, so fontique sees the system copy only. Not
tested on a phone.

### 2.4 Script, yes; language, only one per computer

**[source]** The provider picks by script (`unicode_script`, so "日本語 gets a Japanese font and
العربية an Arabic font") and by one locale for the whole provider:

> The locale used to pick between fonts for the same script, e.g. between a Japanese and a Simplified
> Chinese font for CJK ideographs. ... Default: the system locale.

(`SystemFontProvider::with_locale`). For Han it tries that locale, then `["zh-SG", "zh-TW", "ja",
"ko"]` until a font has the character. The request a provider receives carries only the cluster and
the family (`FallbackRequest { cluster, family }`), and the family's face cache is per character, so
egui 0.38 cannot give one message Japanese forms and the next Chinese forms. **[inferred]** Combined
with section 1.5: on an English or Japanese Windows, a Chinese sentence draws the characters Yu Gothic
has in Japanese style and the rest from Microsoft YaHei.

**[inferred, a design to verify]** This can be solved at the app level with 0.38's API: one named
family per CJK language (`FontFamily::Name("lang-ja")` and so on), and a small provider of our own that
reads the language from the family name (the request does carry the family) and asks fontique, or our
bundled fonts, for that language's face. The interface language picks the family for interface text;
a message's language, when known, picks it for the message.

### 2.5 Colour emoji with egui-wgpu on native

**[source]** Yes, on native, renderer-independent. epaint 0.38's `color_fonts` feature: "Support bitmap
(`sbix`, `CBDT`) and `COLR` glyphs, i.e. color emoji fonts like Apple Color Emoji and Segoe UI Emoji.
Adds a PNG decoder to the binary, so it is off by default. `eframe` enables it on native via
`egui_system_font_provider`." `font_face.rs` rasterizes such a glyph on the CPU with `vello_cpu` into
the RGBA font atlas (the atlas has been a colour image since 0.32.0, PR #7298); egui-wgpu only samples
that texture. `egui_system_font_provider` turns the feature on through its epaint dependency
(`features = ["color_fonts"]`). Android's Noto Color Emoji is CBDT, Windows' Segoe UI Emoji is COLR:
both are covered.

For us this overlaps the OpenMoji pictures (`src/gui/widgets/emoji/`, 3,772 lines **[measured]**).
Since OpenMoji Black is a configured font covering every emoji, the system provider would never be
asked for emoji. A related gain: 0.37's `GlyphRasterizer` with `FontPriority::Highest` "is asked about
every cluster, before any font", so the pack's pictures could be drawn inside every egui galley
directly. **[inferred]** That could retire much of the inline, label and text-box layering; decide when
upgrading.

### 2.6 Costs and cautions

**[source]** "Enumerating the system fonts can take hundreds of milliseconds, so [`Self::new`] starts
doing that on a background thread. A lookup before it is done blocks until it is." So create it once at
startup, share the one `Arc` across the main context and every in-world screen context, and measure the
first-lookup block on the phone. The enumerated collection is kept in memory for the run and never
written to disk, so it fits the no-caches rule; per that rule it must still obey the Dev page's "turn
off all reuse" switch (with the switch off, build one per context).

---

## 3. The alternatives, compared

Licences are quoted from each project's `Cargo.toml` `license` field (or README where noted), read
2026-12-06.

| | egui 0.38's own pipeline | Parley | cosmic-text | Our own layer |
|---|---|---|---|---|
| Publisher | emilk (Rerun) and contributors | Linebender | System76 (pop-os) | us, on harfrust + unicode-bidi + icu_segmenter |
| Licence | `"MIT OR Apache-2.0"` | `"Apache-2.0 OR MIT"` | `"MIT OR Apache-2.0"` | harfrust `"MIT"`; unicode-bidi `"MIT OR Apache-2.0"`; ICU4X `"Unicode-3.0"` |
| Latest release | 0.38.0, 2026-12-01 | 0.14.0, 2026-12-02 | 0.19.0, 2026-04-22 | n/a |
| Shaping | harfrust 0.15, per same-face run | harfrust 0.16 | harfrust 0.12 | harfrust |
| Bidi | No (PRs open) | Yes (ICU4X) | Yes (`unicode-bidi`) | Would write it |
| Thai, Lao, Khmer, Myanmar word breaks | No | Yes (`icu_segmenter`) | No: unicode-linebreak resolves those letters "to Ordinary Alphabetic ... (AL)" | Would add `icu_segmenter` |
| System font fallback | fontique (script plus one locale) | fontique | fontdb: no Android branch | fontique |
| Android | fontique reads `fonts.xml` | same | fontdb's Linux path is `not(... target_os = "android")`; dirs must be added by hand | fontique |
| Fit with egui | It is egui: every label and text box benefits unchanged | Poor: egui's own port stalled (section 1.9) | Poor: the #5784 author tried it first and listed its gaps (font fallback "untested", "allocation-heavy", no inline boxes) | Forks epaint's layout; the same work as #8577, alone |
| Other | MSRV 1.95; one release per ~6 weeks | "can even happen with small patch releases" (MSRV bumps); MSRV 1.96 | | |

rustybuzz, the older Rust HarfBuzz port, is out: its README says "This project is not developed
further, unmaintained, and archived. We recommend that all users witch to
[HarfRust](https://github.com/harfbuzz/harfrust) instead." (repository archived; last push
2026-07-26).

**Best: egui 0.38's own pipeline, with the bidi fixes landed upstream (carried as a vendored patch
until they are).** Why:
- It keeps one text stack. Hundreds of `ui.label`, `TextEdit` and painter text call sites keep working;
  Parley or cosmic-text would only help text drawn through a new widget of our own, and would bring a
  second font atlas, a second fallback chain and our own editor and IME handling.
- egui already does most of it with the same parts Parley uses (harfrust, skrifa, fontique). The gap
  is bidi, cluster bookkeeping and word-break data, all inside epaint's text layout and egui's caret
  code, which the maintainers' own comment anticipates ("would need script-aware splitting once
  RTL/bidi support is added").
- The fix exists, tested by others on Arabic and Hebrew (#8577 with #8698 and #8990). Helping it land
  benefits every egui user, which is the project's open-source spirit, and "build what does not exist"
  here means finishing the shared fix rather than writing a parallel one.
- Parley is the better engine in isolation (it does everything listed), so it is the fallback if egui
  stalls for good: its first-class editor (`PlainEditor`) and ICU4X segmentation would then be worth a
  dedicated text widget for chat and documents.

---

## 4. Fonts: bundle Noto, or read what the computer has

### 4.1 The licence

**[source]** `notofonts/notofonts.github.io`, `fonts/LICENSE` (last changed 2022-08-22) begins
"Copyright 2022 The Noto Project Authors (https://github.com/notofonts/)" and "This Font Software is
licensed under the SIL Open Font License, Version 1.1." The copyright line names no Reserved Font Name.
From the licence's preamble:

> The fonts, including any derivative works, can be bundled, embedded, redistributed and/or sold with
> any software provided that any reserved names are not used by derivative works. The fonts and
> derivatives, however, cannot be released under any other type of license.

`googlefonts/noto-cjk`, `Sans/LICENSE` (last changed 2022-03-20) is the same OFL 1.1 text. Our repo
already ships `data/fonts/OFL.txt` for Noto Sans.

### 4.2 Sizes

**[measured]** From the GitHub contents API (file metadata only), `notofonts/notofonts.github.io`,
`fonts/<Family>/unhinted/ttf/<Family>-Regular.ttf`. Every family's numbers are in
[`noto-sizes.tsv`](noto-sizes.tsv) in this folder (206 families, static Regular and variable sizes).

| Set | Size |
|---|---|
| One static Regular for each of 53 living-script families (Arabic, Naskh, Nastaliq Urdu, Hebrew, Armenian, Georgian, the ten Indic scripts, Sinhala, Thai, Lao, Khmer, Myanmar, Tibetan, Mongolian, Ethiopic, Thaana, Syriac, N'Ko, Adlam, Tifinagh, Cherokee, Canadian syllabics, Yi, Javanese, Balinese, Sundanese, Ol Chiki, Meetei Mayek, Chakma, Vai, Bamum, Tai Tham, Tai Viet, New Tai Lue, Buginese, Lisu, Osage, Hanifi Rohingya, the four Philippine scripts (Tagalog/Baybayin, Hanunoo, Buhid, Tagbanwa), Symbols, Symbols 2, Math) | about 5.9 MB |
| One static Regular for all 206 non-CJK families (historic scripts included; the largest are SignWriting 5.2 MB and Tangut 3.1 MB) | 28.1 MB |
| Noto Sans CJK, all regions in one collection (`Sans/OTC/NotoSansCJK-Regular.ttc`) | 19.5 MB |
| Per-region subsets (`Sans/SubsetOTF/`): SC 8.3, TC 5.7, HK 5.7, JP 4.5, KR 4.6 MB | 4.5 to 8.3 MB each |
| Noto Sans CJK variable, all regions (`Sans/Variable/OTC/NotoSansCJK-VF.otf.ttc`) | 32.7 MB |

The noto-cjk Sans release is `Sans2.004` (2022-01-27). All of this is MB-scale, which the project's
2026-11-09 rule allows in the repo ("Space is not scarce for real assets"). The typography document's
2026 objection to bundling CJK ("about 16.5 MB per weight per language ... the 8 MB variable file is
useless because epaint exposes no way to select a variation axis") predates both that rule and 0.34's
variation support.

### 4.3 What Windows ships per script

**[source]** Microsoft, "Font List Windows 10" (ms.date 2020-09-04, updated 2024-03-18). It says some
fonts "have been moved into optional, on-demand packages. These packages are designed around the
different scripts that fonts are primarily intended to support, and most are added automatically by
Windows Update when the associated languages are enabled in language settings". The default desktop
set includes, with each family page's script tags (pages updated 2022 to 2025, each listing Windows 11
as well):

| Font (file) | Scripts (from Microsoft's family page or the list) |
|---|---|
| Segoe UI (`Segoeui.ttf`) | `'Latn', 'Grek', 'Cyrl', 'Armn', 'Geor', 'Geok', 'Arab', 'Hebr', 'Lisu'` |
| Nirmala UI (`Nirmala.ttf`) | `'Beng', 'Cakm', 'Deva', 'Gujr', 'Guru', 'Knda', 'Mlym', 'Mtei', 'Olck', 'Orya', 'Sinh', 'Sora', 'Taml', 'Telu'` |
| Leelawadee UI (`Leelawui.ttf`) | `'Thai', 'Laoo', 'Bugi', 'Khmr'` |
| Ebrima (`Ebrima.ttf`) | `'Adlm', 'Bamu', 'Ethi', 'Nkoo', 'Osma', 'Tfng', 'Vaii'` |
| Myanmar Text, Gadugi (Cherokee, Canadian syllabics), Mongolian Baiti, Microsoft Himalaya (Tibetan), Microsoft Yi Baiti, Javanese Text, MV Boli (Thaana), Sylfaen, Segoe UI Historic, Segoe UI Symbol, Segoe UI Emoji | in the default list (script coverage from the font names; family pages not re-read) |
| Yu Gothic, MS Gothic (Japanese); Microsoft YaHei, SimSun (Simplified Chinese); Microsoft JhengHei, MingLiU-ExtB (Traditional); Malgun Gothic (Korean) | in the default list |

Syriac (Estrangelo Edessa) appears only as an on-demand package. So a stock Windows 10 desktop has a
face for every major living script; the gaps are minority scripts.

### 4.4 What Android ships

**[source]** AOSP's `frameworks/base/data/fonts/fonts.xml` (read through the GitHub mirror
`aosp-mirror/platform_frameworks_base`, which is archived; the file's last change there is 2024-10-20)
declares fallback families for 131 language and script tags: `ja`, `ko`, `zh-Hans`, `zh-Hant,zh-Bopo`,
and `und-<Script>` for scripts from `Adlm` to `Zsym`, historic ones included, nearly all Noto (for
example `NotoNaskhArabic-Regular.ttf`, `NotoSansHebrew-Regular.ttf`). Phone makers may add or remove
fonts; not checked on the operator's OnePlus 9 Pro.

### 4.5 Recommendation

Use both, in this order, through egui 0.38's provider API:
1. **Bundle the ~5.9 MB living-script Noto set** under `data/fonts/` (only `data/` ships with the exe,
   typography.md bug 5), listed in a data file mapping each script to its file (the infinite-of-x rule:
   a new script is a row, not code), and serve it with a small `FontProvider` of our own that loads a
   file the first time a character of its script appears. Why bundle when the systems cover the major
   scripts: one design family on every platform, matching the Noto Sans we already read in; minority
   scripts Windows lacks; and above all **tests**. Our lib tests and the snapshot rig run where no
   system fonts exist (GitHub's Linux runners), and a script test with no font proves nothing. 0.38's
   `MissingGlyphPolicy::Panic` ("For tests: a missing glyph is usually a bug, and tofu in a snapshot is
   easy to miss") can then make a box fail a test.
2. **Then the system provider**, with its locale set to the interface language, for CJK and anything
   the bundle lacks. Windows and Android both ship all four CJK regional styles, so CJK needs no bundle
   on either.
3. **An optional CJK pack later** (the 19.5 MB collection) for platforms without CJK fonts, offered
   in-app, asked first, never silent.

Adopting the Noto families still needs the dated finding the project requires (the OFL quote above is
the core of it).

---

## 5. The upgrade from egui 0.31 to 0.38

**[measured]** Counts are regex matches over every `.rs` file under `src/` and `crates/` (1,880 files)
at `ce3fc30ac`, tests included; a regex can over-count (comments, our own identifiers), so treat them as
the size of the job, not an exact list. Only one crate besides the root uses egui (one file).

### 5.1 First, wgpu 24 to 30 under our own renderer

egui-wgpu takes the `wgpu::Device` it draws with, so our renderer and egui must share one wgpu version.
**[source]** egui-wgpu's CHANGELOG: 0.32.0 "Update to wgpu 25", 0.33.0 "Update wgpu to 26" and "Update
wgpu to 27.0.0", 0.34.0 "Update wgpu to 28.0.0" and "Update to wgpu 29", 0.36.0 "Upgrade wgpu to v30".
egui 0.38's workspace holds `wgpu = { version = "30.0" ...}`; wgpu 31.0.0 came out 2026-12-04.

**[source]** The pairing, read from the crates.io dependency lists of each egui-wgpu release: 0.31.1
needs `wgpu ^24.0.0`, 0.32.3 `^25.0.0`, 0.33.3 `^27.0.1`, 0.34.0 and 0.35.0 `^29`, 0.36.0, 0.37.0 and 0.38.0
`^30.0`. Two wgpu majors in one build are two unrelated sets of types, and both our renderer and
egui-wgpu are handed the same `wgpu::Device` (`egui_wgpu::Renderer::new(device, ...)` in
`src/gui/screen_surface.rs` and `src/gui/ui_snapshots.rs`), so **the renderer cannot move ahead of egui:
each wgpu step lands together with its egui step** **[inferred]**. If one big change is too much to verify,
the smaller steps are (egui 0.32, wgpu 25), (0.33, 27), (0.35, 29), (0.38, 30), each booted.

wgpu's CHANGELOG "Major changes" headings that touch us, with our counts:

| wgpu change | Release | Our code |
|---|---|---|
| "`device.poll` Api Reworked" | 25.0.0 (2025-04-10) | `.poll(` 193 matches (includes non-wgpu polls) |
| "Buffer mapping apis no longer have lifetimes" | 27.0.0 (2025-10-01) | `map_async`/`get_mapped_range` 40 |
| "Push constants renamed immediates, API brought in line with spec."; "`MipmapFilterMode` is split from `FilterMode`" | 28.0.0 (2025-12-17) | push constants 33; `mipmap_filter` 9 |
| "`Surface::get_current_texture` now returns `CurrentSurfaceTexture` enum"; "Depth/stencil state changes"; "Bind group layouts now optional in `PipelineLayoutDescriptor`" | 29.0.0 (2026-03-18) | `get_current_texture` 4; `depth_stencil:` 32; `PipelineLayoutDescriptor` 33 |
| "Integer shader I/O no longer defaults to `@interpolate(flat)`" | 30.0.0 (2026-07-01) | 57 `.wgsl` files to check |

`wgpu::` appears 4,506 times in 85 files (most in `src/renderer/pipeline.rs` 488, `src/renderer/mod.rs`
294, `film_blur.rs` 200, `stars.rs` 188, `src/gui/model_view/gpu.rs` 181), with 41
`create_render_pipeline` calls in 20 files. Every step needs `just verify-runtime` (CLAUDE.md: renderer
and pipeline changes are proven by booting and entering the world).

A way to decouple the two moves exists: copy egui-wgpu's renderer (`renderer.rs` 54 KB and `egui.wgsl`
7.5 KB at 0.38) into our tree and port it back to wgpu 24. It is not recommended: it is a fork to
maintain, the kind of compatibility layer the pre-v1.0 rule rejects, and the "keep components current"
rule (2026-10-23) wants the wgpu move anyway.

### 5.2 egui API changes that hit our code

| Change (release, PR) | Our call sites |
|---|---|
| `Context::run` replaced by `run_ui` / `run_pass` (0.34 #7736; deprecated items removed in 0.35 #8105) | 264 in 152 files, nearly all page tests; the frame itself at `src/engine/frame_ui_run.rs:48` |
| Panels work on a `Ui`, not a `Context`: `CentralPanel::show(self, ui: &mut Ui, ...)`; `SidePanel` and `TopBottomPanel` replaced by `Panel` (0.34 #5659, #7781, #7783) | `fn draw*(ctx: &egui::Context` 168 in 112 files; `CentralPanel` 229 mentions in 132 files; `SidePanel` 30 in 16; `TopBottomPanel` 24 in 16 |
| `Id::new` deprecated (0.37 #8534). With our zero-warnings ratchet a deprecation is a hard break | 412 in 132 files |
| `screen_rect` removed in favour of `content_rect` (0.33 migration guide) | `.screen_rect()` 64 in 47 files |
| `Context::style`/`set_style` renamed `global_style`/`set_global_style` (0.34 #7772) | 55 in 37 files |
| `ctx.fonts(\|f\| ...)` gives a read-only view; `layout`, `has_glyph` and friends now take `&mut self` (use `fonts_mut`) | 51 in 37 files |
| `Ui::id` renamed `scope_id` (0.37 #8542) | 13 in 8 |
| `WidgetType` deprecated: now an alias of `egui::Role` (`accesskit::Role`), some variants renamed, e.g. `TextEdit` to `TextInput` (0.37 #8555; the alias read at the 0.38.0 tag). A deprecation is a warning, so under our zero-warnings ratchet it is a hard break | 36 in 24 |
| Menus close on click by default; `is_popup_open` needs `keep_popup_open` (0.32 migration guide: "silently breaking changes (code compiles fine but behavior changed)") | `close_menu` 29 in 9; popup calls 37 in 12 |
| `ComboBox` and `CollapsingHeader` built from atoms (0.37 #8618, 0.38 #8780) | 115 in 39; 36 in 15 |
| `ColorImage` internals private (0.38 #8714) | 39 in 17 |
| `default_fonts` no longer a default feature (0.37 #8583) | turn it on, or `FontDefinitions::default()` in `fonts.rs` has no egui faces |
| egui-wgpu `RendererOptions` (0.33 #7601) and egui-winit setup | `egui_wgpu::` 15 in 7 files; `egui_winit::` 2 in 2 |

Rust: egui 0.38 needs 1.95 (`rust-version`); our toolchain is 1.100.1. winit stays 0.30
(egui 0.38 pins 0.30.13, which we already use).

### 5.3 Changes we will see without touching code

From the CHANGELOG: default text size 12.5 to 13 (0.33; our theme sets its own sizes), "roomier buttons
and a larger corner radius" (0.37), window margins reworked (0.35), slower 0.2 s animations (0.35),
`Grid` striped by default (0.38), singleline `TextEdit` text centred vertically (0.38), hinting and new
kerning (0.34, 0.35). Every page snapshot will change, so `just snapshots` and a look at each page are
part of the upgrade, and the theme editor's coverage test will meet the new style fields
(`TableStyle`, `GridStyle`).

### 5.4 What else we gain

- **Every script's glyphs and shaping** (sections 1 and 2), and colour emoji as an option.
- **Variable fonts and hinting** (0.34): a variable Noto Sans gives real bold and weights; the 0.31
  limit recorded in `fonts.rs` ("nothing in epaint or egui ever calls ab_glyph's set_variation") is gone.
- **IME composition drawn properly** (0.35: "IME visuals received an overhaul, they are now indicated
  by an underline and properly show the cursor during composition"). Our phone keyboard already feeds
  egui `ImeEvent::Preedit` through `src/gui/text_input.rs`, so composed words on the phone get the
  underline. Note that 0.36's "Improved mobile keyboard support" is "on eframe web" only.
- **AccessKit** improvements (0.37), `egui_kittest` (the 0.31 note in `Cargo.toml` says its accesskit
  requirement did not compile against egui-winit 0.31.1), the inspection protocol (0.35),
  `CompletionPopup` (0.37) for an emoji or mention picker.

### 5.5 What becomes removable (Keep It Stupid Simple)

- `share_font_bytes` in `fonts.rs`: 0.38's `FontData::font` is a `Blob` (`Arc<dyn AsRef<[u8]> + Send +
  Sync>`), so contexts share font bytes by cloning an `Arc`.
- The hand-written `platform_cjk_paths` and `platform_emoji_paths` lists: the provider replaces them.
- Possibly much of the emoji picture layering, through a `GlyphRasterizer` (section 2.5).

---

## 6. The recommended route, in rungs

Each rung is part of the final design; none is thrown away.

1. **wgpu 24 to 30, together with egui.** egui-wgpu pins one wgpu major per release (section 5.1), so the
   renderer cannot move alone: either one change, or the paired steps (egui 0.32, wgpu 25), (0.33, 27),
   (0.35, 29), (0.38, 30). Each step is done when `just verify` is clean and `just verify-runtime` boots
   and enters the world.
2. **egui 0.31 to 0.38**, plus fonts:
   - the API migration of section 5.2, the snapshot review of 5.3;
   - `install_fonts` adds our bundled-script provider, then `SystemFontProvider::new().with_locale(<interface language>)`,
     created once and shared by every context (section 2.6), and drops the CJK and emoji path lists;
   - the bundled Noto set and its script table under `data/fonts/` (section 4.5), with its finding;
   - tests with `MissingGlyphPolicy::Panic` that render a sentence in each bundled script, each proven
     red first by removing its font.
3. **Bidi and cluster fixes, shipped with rung 2.** Test #8698, #8990 and #8577 against our own Arabic,
   Persian (with its zero-width non-joiner), Urdu, Hebrew, Bengali and Tamil cases; report results on
   the PRs. If they are not in an egui release when rung 2 is ready, carry them as `vendor/epaint` (and
   `vendor/egui` for the selection painter) through `[patch.crates-io]`, documented in
   [`vendor/README.md`](../../../../vendor/README.md) with how to go back, and drop the copy the release
   they land. Our 32 galley-reading sites (section 1.6) move to whatever caret API they settle on.
4. **Word breaks for Thai, Lao, Khmer, Myanmar.** Unicode's segmenter (`icu_segmenter`, licence
   `"Unicode-3.0"`) or the word lists in #8836 (licence of those lists not checked), as a new break
   candidate in epaint's `RowBreakCandidates`, offered upstream. Also stop offering a break between a
   base and its combining mark (section 1.7).
5. **Per-language CJK style**: the named-family design of section 2.4; later, a `language` field on
   `LayoutJob` upstream (#8836 adds `LayoutJob::direction`/`language`), which would also reach the
   shaper for localized forms (section 1.3).
6. **Later, separately**: whole-interface mirroring for a right-to-left interface language
   (`Style::right_to_left`, #8815, when we add Arabic, Hebrew, Persian or Urdu to `data/i18n/`, which
   today holds en, es, fr, ja, zh); vertical text for traditional Mongolian and vertical CJK, which no
   egui version models.

**Where the rungs stand (2026-12-08).** Rung 1 and the egui half of rung 2 landed on 2026-12-07
(70ef10ee6). The rest of rung 2 and rungs 3 to 5 are built: 203 bundled Noto files and their table,
fontique for the computer's fonts, PR #8577 ported and carried beside #8698 (#8990 and #8919 not
carried, why in `vendor/README.md`), word ends from `icu_segmenter`'s word lists (its LSTM model left
off), and CJK in a message's own language style where kana or Hangul say which language it is. What
was built, how it was tested and what still cannot be shown: [`docs/design/typography.md`](../../../design/typography.md),
"Every writing system". Rung 6 is still later.

---

## 7. Not checked, and open questions

- Nothing here was rendered. The script verdicts marked [inferred] need the rung 2 tests to become facts.
- Windows 11's default list was not read in full; four family pages list Windows 11 as a product.
- The first-lookup block of the system provider on a phone (section 2.6) is unmeasured.
- Licence of the word lists in #8836, and the size of `icu_segmenter`'s Thai, Lao, Khmer and Myanmar
  data, were not checked.
- How SignWriting's two-dimensional layout behaves under harfrust was not checked.

## 8. Sources (read 2026-12-06)

- egui at tag `0.38.0` (commit `41b4e10d`, tagged 2026-12-01): `crates/epaint/Cargo.toml`,
  `crates/epaint/src/text/{text_layout.rs, family.rs, font_face.rs, font_provider.rs, fonts.rs,
  font_data.rs, unicode.rs, glyph_rasterizer.rs}`, `crates/egui_system_font_provider/{Cargo.toml,
  src/lib.rs}`, `crates/egui/src/{context.rs, ui.rs, containers/panel.rs, id.rs}`, `Cargo.toml`,
  `CHANGELOG.md`, `crates/egui-wgpu/CHANGELOG.md`, `crates/egui_demo_lib/src/demo/misc_demo_window.rs`:
  <https://github.com/emilk/egui/tree/0.38.0>
- egui releases and dates: <https://github.com/emilk/egui/releases>
- egui issues #1016 (bidi, opened 2021), #56 (text tracking), #8576 (2026-09-17); PRs #5784, #8031,
  #8512, #8688, #8577, #8698, #8818, #8822, #8825, #8828, #8836, #8815, #8919, #8990:
  `https://github.com/emilk/egui/pull/<n>`
- epaint 0.31.1 source, our cargo registry copy: `src/text/text_layout.rs`, `src/text/font.rs`
- harfrust 0.15.0 docs: <https://docs.rs/harfrust/0.15.0/harfrust/struct.Buffer.html>; repository
  `Cargo.toml` (0.16.2, `license = "MIT"`): <https://github.com/harfbuzz/harfrust>
- rustybuzz README (archived): <https://github.com/harfbuzz/rustybuzz>
- Parley `v0.14.0` README and `Cargo.toml`; fontique `v0.13.0` `Cargo.toml` and
  `src/backend/android.rs`: <https://github.com/linebender/parley>
- cosmic-text `Cargo.toml` and `src/shape.rs`: <https://github.com/pop-os/cosmic-text>
- fontdb `src/lib.rs`: <https://github.com/RazrFalcon/fontdb>
- unicode-linebreak `src/lib.rs`, `Cargo.toml`: <https://github.com/axelf4/unicode-linebreak>
- unicode-bidi `Cargo.toml`: <https://github.com/servo/unicode-bidi>; ICU4X `Cargo.toml`:
  <https://github.com/unicode-org/icu4x>
- wgpu `CHANGELOG.md` (trunk): <https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md>
- egui-wgpu dependency lists for 0.31.1, 0.32.3, 0.33.3, 0.34.0, 0.35.0, 0.36.0, 0.37.0, 0.38.0:
  `https://crates.io/api/v1/crates/egui-wgpu/<version>/dependencies`
- Noto: `fonts/LICENSE` and file metadata, <https://github.com/notofonts/notofonts.github.io>;
  `Sans/LICENSE`, file metadata and releases, <https://github.com/googlefonts/noto-cjk>
- Microsoft: <https://learn.microsoft.com/en-us/typography/fonts/windows_10_font_list> and the family
  pages for Segoe UI, Nirmala UI, Leelawadee UI, Ebrima under
  <https://learn.microsoft.com/en-us/typography/font-list/>
- Android: <https://source.android.com/docs/core/fonts/custom-font-fallback>; AOSP `fonts.xml` via
  <https://github.com/aosp-mirror/platform_frameworks_base/blob/main/data/fonts/fonts.xml>
