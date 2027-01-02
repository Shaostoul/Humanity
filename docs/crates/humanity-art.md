# humanity-art

## What it is for

Pictures worked out from recipes, as plain Rust (docs/design/surface-marks.md, "Chalk"; begun 2026-12-24 with
what a hand draws with chalk or a spray can). A recipe from `data/art/` goes in and the same picture comes out on
every computer, so nothing is downloaded and nothing is sent. `Picture` is a grid of dots, each a
linear color and how much of the surface it covers; `drawing` reads `drawings.ron` and
`letters.ron` and draws strokes the way a hand does. It is a crate of its own because it is pure (no
GPU, no egui, it opens no file itself), so its tests run headless and the engine can draw on another
core, and because the server never draws: the relay build never compiles it.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** all of `crates/humanity-art/`, a crate of its own since the crate split cut it (`scripts/crate-layers.json` gives its `dir`; the rung is in `docs/design/crate-split.md`); the modules its `lib.rs` declares, by the gate each compiles under:
  - no gate (every build): `crates/humanity-art/src/boards.rs`, `crates/humanity-art/src/cloth.rs`, `crates/humanity-art/src/drawing.rs`
- **Size:** 1,823 lines in 7 files, 384 of them in 3 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): none.
- **May use** (the plan): core. **Uses today** (references in non-test code): core 9.
- **May be used by** (the plan): renderer, gui, engine, base, app, big-part. **Used today by:** engine 10, renderer 1.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 16 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-art
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name, inside `humanity_art::`):

| Item | References | From |
|---|---:|---|
| `Picture` | 3 | engine 2, renderer 1 |
| `drawing::letters` | 3 | engine 3 |
| `drawing` | 2 | engine 2 |
| `boards` | 1 | engine 1 |
| `cloth` | 1 | engine 1 |
| `drawing::Drawings` | 1 | engine 1 |

All 6 items shown.
<!-- end generated -->

## Rules

- **The same dots on every computer.** Chance comes from `dice` and `noise` (a hash of whole
  numbers), and curves from `humanity_core::det_math`, never from the platform's own math. Source:
  docs/design/surface-marks.md.
- **A drawing is a row of data**, in metres; only a new way of making a stroke is code. Source:
  CLAUDE.md, Infinite-of-X.
- **No drawing is cut at its edge and words are never mirrored.** Tests hold both.
- **Nothing here knows where a picture hangs or lies.** Streets are `engine::street_art`, the video
  memory is `renderer::surface_art`.

## How to test it

The command in the block above. The shader's side is `surface_art_tests.rs` in the renderer, and
`just snapshot street_chalk` draws every shipped drawing on a road by day and after dark (needs a GPU;
GitHub's pictures.yml has one).

## Open work

Patterns (fractals, mandalas) and painted art on walls.

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
