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

**The patch: egui PR #8698, open upstream, every change marked "HumanityOS
patch".** Since 0.35 epaint shapes text with harfrust, and harfrust hands a
right-to-left run (Arabic, Hebrew) back in visual order. The published code
gives each character one glyph, as every caret and selection routine assumes,
but it counted a run's characters assuming its glyphs come in reading order,
so a right-to-left run of `n` characters came out with `2n - 1` glyphs (egui
issue #8576). A text box's caret could then stand past the end of its text,
and Ctrl+Left from there subtracted past zero: a panic in our debug and test
builds, which check arithmetic (the PR reports that without the check the caret
jumps to the start and Ctrl+Backspace deletes the whole text). In `epaint/src/text/text_layout.rs`
the shaper's direction is handed to the glyph loop, which ends a right-to-left
cluster where the one before it began. In
`egui/src/text_selection/text_cursor_state.rs` the previous-word step clamps a
caret past the end first, which also covers the other way a row gets more
glyphs than characters (the split vowels of Bengali, Tamil and Malayalam,
egui PR #8990, not carried). Both files also get the PR's own tests.

**Upstream fixes the earlier copies took ahead of their release.** The 0.35 to
0.37 copies also dropped `use core::f32;` from `egui/src/containers/scene.rs`
(it made `f32::EPSILON` the deprecated module constant, a warning in every
build), and the 0.35 and 0.36 copies took 0.37.0's `has_glyph`, which asks the
face a character falls to whether it has it (before, every character the
replacement character's face really has counted as missing: the arrows and
squares our font checks look for). 0.38.0 has both, so the script leaves them
alone and this copy is the published code everywhere but the patch above.

**Measured, 2026-12-06.** `gui::widgets::emoji::text_box_tests::mixed_direction_text_moves_the_caret_without_a_crash`
(every kind of text box, "Aurora بب", "שלום 42 עולם" and "a אבג b", End,
Ctrl+Left, Ctrl+Backspace): on the published 0.35.0 "Aurora بب" lays out 10
glyphs for its 9 characters and the test fails; with these copies it passes.

**Not carried.** The rest of the bidi work waiting upstream (PR #8577: lines
mixing directions laid out in reading order; PR #8990: split vowels) is the
next pass of the all-scripts research,
`docs/reference/research/2026-12-06-all-scripts/README.md`, section 5.

**Going back to crates.io.** When an egui release carries #8698 (check
`ccursor_previous_word` and `layout_shaped_run` at its tag): delete
`vendor/egui/` and `vendor/epaint/`, delete their two lines under
`[patch.crates-io]` in `Cargo.toml`, and run `just test-lib mixed_direction`.
