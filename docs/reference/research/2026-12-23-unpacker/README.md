# What packs and unpacks the big part of the Windows program (scanned 2026-12-23)

Why: on Windows the program is a small one that starts first with all the rest of HumanityOS packed behind it
in one file ([updater.md](../../../design/updater.md)). Every update downloads that file, so how small it packs
is what each person waits for, and the small program carries the code that unpacks it, once for each version.

What it must do: unpack 175 MB in a few seconds, in one pass, with little memory; be plain Rust, so that a
damaged file cannot reach memory it should not and nothing else has to be built; and be packed by what the
release's machine already has.

**Measured on 2026-12-23** on the program of that day, 174.9 MB, on the operator's PC (one core, other work
running, so the times are rough):

| Format | Packed | Packing |
|---|---|---|
| xz | 38.8 MB | not timed |
| **Zstandard, level 19, 64 MB window** | **44.9 MB** | 95 s; unpacked in 2.5 to 2.8 s by `ruzstd` 0.8.3 |
| Brotli, level 9 | 46.5 MB | not timed |
| Zstandard, level 12, long window | 48.5 MB | not timed |
| Deflate, level 9 (as in a zip) | 61.5 MB | not timed |

**The unpackers**, each licence as its publisher states it on crates.io, read 2026-12-23:

| Crate | Licence, quoted | Publisher | Fit |
|---|---|---|---|
| **ruzstd** 0.9.1 (2026-10-11) | `MIT` | KillingSpark | Zstandard in Rust alone; no other crate comes with it once its own checksums are left out; 28.9 million downloads in the last three months |
| zstd 0.14.6 | `BSD-3-Clause` | gyscos | the original C library behind a Rust door: faster, but C code, and a C compiler for each target |
| brotli-decompressor 6.4.2 | `BSD-3-Clause/MIT` | Dropbox's repository | Rust; packs a little worse than Zstandard at 19 |
| lzma-rust2 0.27.0 | `Apache-2.0` | hasenbanck | Rust; the smallest file, but Node, which packs, has no xz, and xz is known to unpack slowly (not measured) |
| lzma-rs 0.3.0 | `MIT` | gendx | Rust; no release since January 2023 |
| miniz_oxide 0.9.1 | `MIT OR Zlib OR Apache-2.0` | oyvindln | Rust and already in the program; its file is 37% larger than Zstandard's |
| lz4_flex 0.14.2 | `MIT` | PSeitz | Rust; made for speed, not for a small file (not measured) |

**Chosen: Zstandard, packed by Node's own `zlib` at level 19, unpacked by `ruzstd`** (`default-features = false`,
`features = ["std"]`). MIT fits the project's AGPL-3.0 code licence, and its notice is in
`THIRD-PARTY-NOTICES.txt`. xz would save six more megabytes; that was given up so that
the release needs no other tool.

**What it is trusted with:** nothing. The packed bytes' SHA-256 is checked before they are unpacked, and the
unpacked file's after (`crates/humanity-first/src/pack.rs`), so the unpacker only ever sees what the release
packed. The crate has `unsafe` code in its ring buffer, and its change log names a memory fault there up to 0.7.2.

**Its limit:** by default it refuses a window above 128 MB; the release uses 64 (`scripts/join-program.js`).

Sources: crates.io's own record of each crate (`https://crates.io/api/v1/crates/<name>`); `ruzstd`'s change log
(`https://github.com/KillingSpark/zstd-rs`, `Changelog.md`); all read 2026-12-23.
