# vendor/

Third-party crates this repo builds from a patched copy instead of from
crates.io. Each one is wired in through `[patch.crates-io]` in the root
`Cargo.toml`, keeps its own licence file, and is listed here with what was
changed, why, and how to go back to the published crate.

## rav1d 1.1.0 (`vendor/rav1d/`)

**What it is.** rav1d, the memory-safe Rust port of the dav1d AV1 decoder
(<https://github.com/memorysafety/rav1d>), BSD-2-Clause (`rav1d/COPYING`). The
game decodes video on in-world screens with it (`src/media/`). Copied from the
crates.io 1.1.0 package on 2026-09-27.

**What was left out.** Only what our build never compiles: the hand-written
assembly under `src/arm/`, `src/x86/` and `src/ext/` (we build with
`default-features = false`, so the `asm` feature and its `build.rs` path are
off), and the upstream CI files. Everything that builds is byte-for-byte the
published crate except the patch below and upstream's own warning fixes after
it. About 2.1 MB instead of 11 MB.

**The patch (one function, `src/cdef.rs` `padding`, marked "HumanityOS
patch").** When CDEF pads a block, it copied the two rows above and below the
block from the CDEF line buffer by borrowing columns `0..x_end` of each row,
starting two pixels left of the block. At the frame's left edge (no
`HAVE_LEFT`) it only reads columns `2..x_end`, but it still borrowed the two
before, and in the line buffer those two belong to the end of the previous
superblock row's region. With rav1d's worker threads on, another thread can be
writing that region at the same moment (`backup2lines` in `src/cdef_apply.rs`),
so a shared borrow overlapped a live mutable one. The debug build's
`DisjointMut` checker caught it and panicked a rav1d worker inside a function
that cannot unwind, which aborted the whole test process
(`STATUS_STACK_BUFFER_OVERRUN`); a release build compiles the checker out and
keeps the overlapping borrow. No pixel was read while it was written (the two
columns are borrowed, never read), but a shared reference over memory another
thread holds mutably is undefined behaviour in Rust whether or not it is read.
The patch borrows exactly the columns it reads, `x_start..x_end`, for the top
rows and the bottom rows. Full account and the measurements: docs/BUGS.md,
BUG-093.

**Measured, 2026-09-27 (Windows, 12 logical processors, debug test build).**
`media::tests::rav1d_threaded_decode_stress` (six decoders at once, rav1d's
automatic threads, 40 decodes each): the published crate aborted in 8 of 20
runs, every time with the same two-column overlap; this copy, 0 of 20. The
fixture decodes to the same bytes with and without the patch, and threaded to
the same bytes as single-threaded (`threaded_decode_is_bit_identical_to_single_threaded`,
hash `bc2eee527943655c` in both builds).

**Upstream.** rav1d's `main` still had the same code on 2026-09-27 (checked
`src/cdef.rs` at `main`, and the repository's issues: no report of it). Not yet
reported; a report is a public post, which is the operator's call.

**Upstream's own warning fixes, taken 2026-11-01.** The five warnings this copy
printed in every build of ours (cargo shows a path dependency's warnings) were
already fixed on rav1d's `main` (commit `2e7216c`, 2026-10-27, checked file by
file), so this copy takes upstream's exact lines rather than an allow of ours:
the elided lifetime written `'_` in `cdf_write` (`src/cdf.rs`), `with_offset`
and `lf_offsets` (`include/dav1d/picture.rs`); `PartialEq, Eq` gone from the
`Fn` newtype in `wrap_fn_ptr!` (`src/wrap_fn_ptr.rs`: comparing function
pointers means nothing, since one function can have several addresses and two
can share one, and nothing here compared them); the never-built struct
`Rav1dFrameContextTaskThreadPendingTasks` deleted (`src/internal.rs`; upstream
has no such struct); and `Bounds::overlaps` compiled only where its one caller
is, `#[cfg(any(debug_assertions, test))]` (`src/disjoint_mut.rs`: the overlap
checker is a debug-build check, so a release build warned that it was never
used). None changes what the decoder does.

**Going back to crates.io.** When a rav1d release borrows only `x_start..x_end`
in `padding` (or fixes the overlap another way): delete `vendor/rav1d/`, delete
the `rav1d` line under `[patch.crates-io]` in `Cargo.toml`, bump the `rav1d`
version pin, and run `media::tests::rav1d_threaded_decode_stress` (ignored;
run it with `--ignored` in a debug build) twenty times: zero aborts before the
vendored copy goes.

## ndk 0.9.0 (`vendor/ndk/`)

**What it is.** The Rust bindings to Android's native APIs
(<https://github.com/rust-mobile/ndk>), MIT OR Apache-2.0 (the published crate
ships no licence file; the licence is its `Cargo.toml`'s `license` field). cpal,
our audio library, opens Android's AAudio streams through it. Copied from the
crates.io 0.9.0 release, unchanged except below.

**What changed (2026-12-02).** `AudioStreamBuilder::direction` sets the input
preset VOICE_COMMUNICATION on every microphone stream
(`set_voice_communication_preset`, at the end of `src/audio.rs`), so Android
applies its echo canceller, noise suppressor and gain control. cpal 0.18.2 sets
no preset, so the mic opened as VOICE_RECOGNITION with no echo cancelling: on a
phone call the loudspeaker went straight back into the microphone (the chirp the
operator heard on the phone and then on his PC). The call is looked up at run
time because it exists only from Android 9 (API 28) while the app supports
Android 8 (API 26); there the stream keeps the default preset.

**Going back.** When cpal (or ndk) offers an input preset itself, set it there,
delete `vendor/ndk/` and its line in `[patch.crates-io]`.

## unsafe-libopus 0.2.0 (`vendor/unsafe-libopus/`)

**What it is.** libopus 1.3.1 translated from C to Rust by c2rust
(<https://github.com/DCNick3/unsafe-libopus>), BSD-3-Clause
(`unsafe-libopus/LICENSE`). Every voice call encodes and decodes Opus with it
(`src/net/voice.rs`). Copied from the crates.io 0.2.0 package on 2026-12-04.

**What was left out.** The package's top-level `tests/` folder and its three
test-only dependencies (`insta`, `libc`, `libc-stdhandle`), the
`[profile.release]` section of its manifest (cargo ignores a dependency's
profiles and says so in every build), and upstream's CI files. `src/` is the
published crate's except for the patch and one added line at the top of
`src/lib.rs` that allows the crate's own warnings: from crates.io cargo never
shows them, as a path dependency it would print 56 into every build of ours.

**The patch (six literals: three in `src/silk/PLC.rs`, three in
`src/silk/CNG.rs`, each file marked "HumanityOS patch" at its top).** SILK's
packet-loss concealment and its comfort noise write each output sample through
`silk_SAT16(silk_SAT16(x))`, a clamp to 16 bits. C's lower bound is
`((opus_int16)0x8000)`, which is -32768. The translation kept the outer clamp's
bound as the named constant but wrote the inner one as the bare literal
`0x8000`, which in Rust is +32768. So the inner clamp read "if x < 32768 then
32768", true for every sample, and the outer clamp turned that into +32767:
**every concealed SILK or hybrid frame came out as constant full scale**, and
because SILK keeps its own output as history, the real frames after it were
wrong too. CELT's concealment is separate code and was fine. The patch writes
`-0x8000` in both places of each of the six sites.

Nothing of ours called concealment before call audio rung 2 (2026-12-04), which
is how it went unseen; libopus itself calls it for a 5 ms cross-fade whenever a
stream switches from SILK or hybrid to CELT, so that switch has carried a short
full-scale burst all along.

**Measured, 2026-12-04** (a scratch program outside the repo: one second of
speech-like sound, 20 ms packets, one packet replaced by concealment; root mean
square of the 16-bit output, full scale 32767). Published crate: the concealed
frame 32,034 where the lost frame was about 5,400, and the next real frame
12,553 where it should be about 5,400, in every SILK and hybrid configuration
tried (wideband SILK, super-wideband and fullband hybrid), debug and release.
This copy: 4,661 then 3,335. On a held vowel with six packets lost in a row,
this copy holds 3,596, 3,157, 2,604, 2,577, 2,665, 2,863 against a clean level
near 3,180. CELT-only streams measured the same with both. In the repo,
`net::voice::tests::three_lost_packets_are_concealed_not_silent` fails on the
published crate (it bounds the concealed frames' energy from above as well as
from below).

**Upstream.** Not checked and not reported: reading upstream's repository for a
later fix needs the network, and a report is a public post, which is the
operator's call. A newer release may already have it.

**Going back to crates.io.** When a release has `-0x8000` (or the named
constant) at those six sites: delete `vendor/unsafe-libopus/`, delete its line
under `[patch.crates-io]` in `Cargo.toml`, and run `just test-lib net::voice`.

## egui and epaint 0.38.0 (`vendor/egui/`, `vendor/epaint/`)

**What they are.** egui, the immediate-mode GUI library the desktop app draws
every page with, and epaint, its text layout and painting
(<https://github.com/emilk/egui>), MIT OR Apache-2.0. The published packages ship
no licence files, so `LICENSE-MIT` and `LICENSE-APACHE` here are the
repository's own, taken at the release's tag. Copied from the crates.io
releases, unchanged except below (and the package's `Cargo.lock`, which a
dependency never reads). egui-wgpu and egui-winit stay the published crates and
build against these copies. Copied 2026-12-06 (0.35.0) and 2026-12-07 (0.36.2,
0.37.0, 0.38.0) during the egui 0.31 to 0.38 upgrade, by a script that applies the
patch to each release in turn.

**The patches: egui PRs #8577 and #8698, both open upstream, and four of our own on top of them,
every change marked "HumanityOS patch" with its PR's number or its name.**

*PR #8698 (carried since 2026-12-06).* Since 0.35 epaint shapes text with harfrust, and harfrust
hands a right-to-left run (Arabic, Hebrew) back in visual order. The published code gives each
character one glyph, as every caret and selection routine assumes, but it counted a run's
characters assuming its glyphs come in reading order, so a right-to-left run of `n` characters
came out with `2n - 1` glyphs (egui issue #8576). A text box's caret could then stand past the end
of its text, and Ctrl+Left from there subtracted past zero: a panic in our debug and test builds,
which check arithmetic. In `egui/src/text_selection/text_cursor_state.rs` the previous-word step
clamps a caret past the end first; that half and the PR's test of it are still carried. The PR's
other half, in `epaint/src/text/text_layout.rs`, is replaced by #8577's logical clusters (below),
which fix the same count another way; the PR's test of it (`test_right_to_left_run_glyph_count`)
is kept and passes with #8577.

*PR #8577 (carried since 2026-12-07, ported).* Lines mixing directions laid out in reading order:
`layout` resolves the Unicode bidirectional algorithm's levels (UAX #9) per paragraph with the
`unicode-bidi` crate (0.3.18, MIT OR Apache-2.0, a new dependency in `epaint/Cargo.toml`), runs
split where the level changes and are shaped right to left where it is odd, glyphs are emitted in
logical order (so a glyph's index is still its character's), and each row is then placed in visual
order (rule L2). The caret and the selection follow: `Row::char_at` and `Row::x_offset` in
`text_layout_types.rs` put the caret on the right side of a right-to-left glyph, and
`egui/src/text_selection/visuals.rs` draws a selection from its left edge to its right whichever
end is its start. A cluster the font draws as more glyphs than characters (Hack's ǻ, a base and
its marks; Noto Naskh's ب; the split vowels of Bengali, Tamil and Malayalam) is drawn as one bitmap
carried by its first character (`emit_cluster_bitmap`, `GlyphAtlas::allocate_cluster` and
`FontFace::rasterize_cluster`, in `text_layout.rs`, `glyph_atlas.rs`, `fonts.rs` and
`font_face.rs`). Taken from the PR's head of 2026-12-05, written against egui's `main` after 0.38,
it did not apply to 0.38.0 cleanly: five hunks of `text_layout.rs` and one of `font_face.rs` were
PORTED by hand (0.38 hands `layout_section` its section by reference, keeps `prev_cluster` in the
shaping context, and checks the hinting instance's location with `same_location`, which the port
keeps), and the rest applied with small offsets. The PR's tests come with it:
`bidi_text_keeps_one_glyph_per_char_in_logical_order`, `rtl_rows_are_placed_in_visual_order`,
`rtl_cursor_sits_on_the_right_side_of_its_glyph` and
`a_letter_the_font_composes_from_several_glyphs_is_one_glyph`.
A consequence for any code of ours: since #8577 a glyph's `chr` holds only the FIRST character of
its cluster, so text can never be rebuilt from a galley's glyphs; read it from the galley's job
text instead.

*Caret never inside a cluster (our own, since 2026-12-07).* With #8577, the rest of a cluster (a
vowel sign the font draws around its letter, the joined parts of an emoji) is a zero-width glyph at
the cluster's edge, so a tap there found the cursor BEFORE it: drawn in the right place, but between
a letter and its sign, where typing splits the letter; and a cursor before a mark the font offsets
under its letter (Bengali য়'s nukta) was drawn in the middle of the letter. `Row::char_at` in
`text_layout_types.rs` now steps past zero-width glyphs to the end of the cluster, and
`Row::x_offset` draws a cursor inside a cluster at its end. The keyboard still moves the caret one
character at a time, as egui always has. Pinned by
`gui::fonts::tests::a_caret_never_drifts_in_split_vowels`, which failed without each half (a tap
between কো and থ put the caret at index 1, between ক and its vowel sign; the caret before য়'s
nukta was drawn inside য). It goes with the copies: an egui release that passes that test without
it.

*Word ends (our own, since 2026-12-07).* Thai, Lao, Khmer and Burmese are written without spaces
between words, and epaint breaks a row only at spaces, dashes, punctuation and CJK characters, so
a long line of them wrapped inside a word, wherever its row ran out; and with nothing better, a row
could end between a letter and its vowel sign. `line_break` in `text_layout.rs` now asks
`BreakPoints` where a row may end: never inside a grapheme cluster (`unicode-segmentation`, already
a dependency), and, in a paragraph holding one of those four scripts, at the word ends Unicode's
line breaker finds (ICU4X's `icu_segmenter` 2.4, Unicode-3.0, a new dependency in
`epaint/Cargo.toml`, with its word lists only: its learned LSTM model is left off, no learned model
ships in the app). A word end counts as much as a space. Only a paragraph too wide for its row is
looked at, and a paragraph of plain ASCII pays nothing. The licences and the comparison with PR
#8836's word lists: `docs/reference/findings/2026-12-07-word-ends-thai-lao-khmer-burmese.md`.
Pinned by `gui::fonts::tests::spaceless_scripts_wrap_at_word_ends` and
`a_row_never_starts_inside_a_cluster`, both failing without it. Not offered upstream yet. It goes
with the copies: an egui release that passes those two tests without it.

*Chinese row ends (our own, since 2026-12-22).* epaint may end a row beside any Chinese character,
and it already kept closing marks from starting a row, but not opening ones from ending it: 请先打开“设置”
could wrap as 请先打开“ and 设置”, and a foreign name's dot (约翰·史密斯) or a slash could start a row. W3C's
Requirements for Chinese Text Layout forbid both. `is_cjk_break_allowed` in `unicode.rs` now also names
the dot and the slash, and `RowBreakCandidates::add` never offers the place after an opening mark
(`is_opening_mark`), which stays possible only where nothing else fits. Text with no Chinese or Japanese
wraps as before. Pinned by `gui::fonts::tests::a_row_of_chinese_keeps_its_marks_with_their_words`,
which fails without it. Not offered upstream yet. It goes with the copies: an egui release that passes
that test without it.

*Text spacing (our own, since 2026-12-23).* The Theme page's Text sets the space between letters, words and lines for the
whole app, and egui has `extra_letter_spacing` and `line_height` only for one piece of text at a time: some two
thousand places would each have to ask. `TextOptions` (in `epaint/src/text/mod.rs`, already on `Visuals` and handed to every
layout) has one more field, `spacing: TextSpacing { letters, words, lines }`, shares of the text's own size, all zero as it
comes. `text_layout.rs` adds the letters' share after each character of the proportional face, the words' after a space, and
the lines' to each row; monospace keeps its columns, so only its letters open, and scripts whose letters join (`is_cursive` in
`unicode.rs`) keep theirs closed. Letters set apart are not drawn as one (fi, ffl). `galley_cache.rs` lays the text out again when it changes. With all zero every layout is
as it was. Pinned by `gui::fonts::tests::the_readers_room_sets_letters_words_and_lines_apart`. Not offered upstream. It goes
with the copies: an egui release with a setting of its own for all three.

**Upstream fixes the earlier copies took ahead of their release.** The 0.35 to 0.37 copies also
dropped `use core::f32;` from `egui/src/containers/scene.rs` (a deprecation warning in every
build), and the 0.35 and 0.36 copies took 0.37.0's `has_glyph`. 0.38.0 has both, so this copy is
the published code everywhere but the patches above.

**Not carried, and why.** PR #8990 (split vowels: one glyph per character when a cluster shapes
into more glyphs) is a second fix of the invariant #8577's cluster bitmap already keeps, in the same
lines of `layout_shaped_run`: the two do not stack, and with #8577 the Bengali, Tamil and Malayalam
carets it was written for do not drift (`gui::fonts::tests::a_caret_never_drifts_in_split_vowels`).
PR #8919 keeps a right-to-left phrase in one run by a list of letters and neutrals, the word-order
part of what #8577 does with the full algorithm: not needed beside it. PR #8836 ("Full RTL
support", with dictionary word breaking for Thai, Lao, Khmer and Burmese) is weighed for word ends
in `docs/reference/research/2026-12-06-all-scripts/README.md`, section 5, rung 4: its word lists are
the same ICU lists the "word ends" patch above reads through `icu_segmenter` (the finding compares them).

**Measured.** 2026-12-06:
`gui::widgets::emoji::text_box_tests::mixed_direction_text_moves_the_caret_without_a_crash` (every
kind of text box, "Aurora بب", "שלום 42 עולם" and "a אבג b", End, Ctrl+Left, Ctrl+Backspace): on
the published 0.35.0 "Aurora بب" lays out 10 glyphs for its 9 characters and the test fails; with
these copies it passes. 2026-12-07: `gui::fonts::tests::right_to_left_lines_read_from_the_right`
(real Hebrew and Arabic faces from data/fonts/noto/) fails on the copy with #8698 alone, the first
word of "שלום עולם" drawn on the left, and passes with #8577; so does
`gui::fonts::tests::a_caret_never_drifts_in_split_vowels` (with the caret patch too), whose "কোথায়" lays out 7 glyphs for its
6 characters with #8698 alone and one glyph per character with #8577.
epaint's own 108 library tests (the PRs' tests among them) pass on these copies with every patch
above, run 2026-12-07 from a scratch copy outside the workspace (epaint is not a workspace member,
so `cargo test -p epaint` refuses): its benchmarks and dev-dependencies dropped and
`similar_asserts::assert_eq!` read as the standard `assert_eq!`.

**Going back to crates.io.** The copies stay until an egui release carries BOTH #8577's bidi (look
for `reorder_row_visually` and `bidi_levels` in `epaint/src/text/text_layout.rs` at its tag) and
#8698's clamp (`ccursor_previous_word` in `egui/src/text_selection/text_cursor_state.rs`), or fixes
of the same failures that pass the tests named above. Then delete `vendor/egui/` and
`vendor/epaint/`, delete their two lines under `[patch.crates-io]` in `Cargo.toml`, and run
`just test-lib mixed_direction` and `just test-lib gui::fonts`. Check at every egui release; the
upstream PRs were last read on 2026-12-07.
