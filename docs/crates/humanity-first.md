# humanity-first

## What it is for

The small program that starts first. On Windows `HumanityOS.exe` is this program with all the rest of
HumanityOS packed behind it: it takes that big part out once, checks it, loads it and hands over, and when the
big part is missing, damaged or keeps stopping, this is what still runs, asks, and goes back to the version
before. The library half holds what both sides share: where the program's files are, the record of the last
update, and the way back, which on Linux, macOS and in a developer's build works on the one plain program.

It is a crate of its own so that it stays small in what can go wrong: no window but the system's own plain ones,
no graphics card, no network. The design: [updater.md](../design/updater.md), "Two parts on Windows".

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** all of `crates/humanity-first/`, a crate of its own since the crate split cut it (`scripts/crate-layers.json` gives its `dir`; the rung is in `docs/design/crate-split.md`); the modules its `lib.rs` declares, by the gate each compiles under:
  - no gate (every build): `crates/humanity-first/src/ask.rs`, `crates/humanity-first/src/pack.rs`, `crates/humanity-first/src/place.rs`, `crates/humanity-first/src/way_back.rs`, `crates/humanity-first/src/whole.rs`, `crates/humanity-first/src/words.rs`
  - `windows`: `crates/humanity-first/src/first.rs`
  - `all(windows, feature = "stand-in")`: `crates/humanity-first/src/stand_in.rs`
- **Size:** 2,392 lines in 15 files, 771 of them in 5 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `stand-in` 1, `test-support` 1.
- **May use** (the plan): core. **Uses today** (references in non-test code): core 7.
- **May be used by** (the plan): gui, engine, base, app, big-part. **Used today by:** gui 15, base 5, app 4.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 38 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-first
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name, inside `humanity_first::`):

| Item | References | From |
|---|---:|---|
| `Place` | 6 | app 2, base 2, gui 2 |
| `pack::of` | 2 | gui 2 |
| `way_back` | 2 | app 1, gui 1 |
| `AFTER_ENV` | 1 | gui 1 |
| `Part` | 1 | gui 1 |
| `RUNS_HERE` | 1 | gui 1 |
| `Record` | 1 | gui 1 |
| `pack::take_out` | 1 | gui 1 |
| `place::loaded_by_the_small_program` | 1 | app 1 |
| `way_back::FLAG` | 1 | base 1 |
| `way_back::NO_HANDOFF_ENV` | 1 | gui 1 |
| `way_back::PUT_BACK_NAME` | 1 | gui 1 |
| `way_back::can_go_back` | 1 | base 1 |
| `way_back::files_go_in` | 1 | gui 1 |
| `way_back::handed_over` | 1 | base 1 |

And 2 more items, 2 references (`node scripts/crate-cards.js --interface humanity-first` lists them all).
<!-- end generated -->

## Rules

Each is from [updater.md](../design/updater.md), section 5, unless another source is named.

- **It must start where the big part does not.** Nothing here may need the graphics card, a window library, the
  sound, the network or the data folder. Its words come compiled in, by key like all words
  (`way_back.*` in `data/i18n/en.json`; [ui-system.md](../design/ui-system.md)).
- **Nothing goes back without a press, nor without a copy of the person's things first.** Enter is No.
- **It never writes over a big part or renames one in use**: each version is a file of its own, named by what it
  holds, and `program.json` alone says which one runs. An update never touches the exe.
- **A start nobody looks at never opens a window**: the base service at sign-in, a rig, `just launch-bg`. It says
  what is wrong on its error output and ends with 1.
- **Every small program must load every later big part.** All they share is one function's name
  (`hos_program`), the record and the flags in `lib.rs`. A new field in the record gets a default; none changes
  its meaning.
- **Its exe is on people's computers for years.** An update brings a new big part and leaves the small program as
  it was downloaded, so a fault here is not mended by the next update.

## How to test it

- Its lib tests (above): `pack_tests.rs`, `place_tests.rs` and `way_back_tests.rs` on every system,
  `first_tests.rs` on Windows only.
- `node scripts/first-program-check.js`: the real small program with a small stand-in for the big part
  (`src/stand_in.rs`), every way a start can go, each question found, photographed and answered. It opens
  windows, so it runs on GitHub's Windows machine, in every release before anything is published
  (`.github/workflows/build-desktop.yml`).
- `node --test scripts/tests/join-program.test.js`: the one file made of the two parts.
- The engine's side: `src/updater/desktop_tests.rs` (the tests named `in_two_parts_*`), `trial_tests.rs`.

## Open work

From [updater.md](../design/updater.md), section 7:

- Linux and macOS as two parts, once the 3D world, sound and the icon beside the clock have been seen to work
  through a library there.
- Replacing the small program itself on a person's computer.
- Fetching a missing version again.

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
