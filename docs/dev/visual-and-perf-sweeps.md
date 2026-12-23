# 3D visual-regression + perf sweeps

**Checked against the code 2026-12-16:** `tests/visual/vantages.json`, `scripts/probe-sweep.js`,
`scripts/perf-report.js`, the Justfile's `probe-sweep`, `perf-sweep` and `perf-diff` recipes.

The egui page snapshots (`just snapshots`, `tests/snapshots/*.png`) cover the 2D
UI. This tooling covers the **running 3D scene** - atmosphere, ocean, terrain,
lighting, vegetation - by driving the real game through a fixed set of vantages
and capturing a screenshot plus the live fps at each.

## Pieces

- `tests/visual/vantages.json` - the **golden spec**. Each vantage is a camera +
  time/sea, an `expect` (what a correct frame looks like), `regressions` (the
  specific failures it exists to catch, each has bitten a real release), and an
  advisory `perf_floor_fps`. Data-driven: add a vantage, both sweeps pick it up.
- `scripts/probe-sweep.js` - the **capture driver**. Sets up a portable rig
  (`.probe-rig/`, junctions to the repo's `data/` + `assets/` so it always
  exercises the current tree), boots `target/release/HumanityOS.exe`, enters the
  world, does a warm-up teleport (so the v0.930 async sky-sphere + terrain
  builds finish before capture), drives the tour, writes `manifest.json` +
  one PNG per vantage, and kills the game by the pid it spawned.
- `scripts/perf-report.js` - reads a manifest and prints the fps/frame-time
  table, flagging anything below its floor. Exit 2 if any is below floor or a
  panic occurred, so it can gate.
- `.claude/workflows/visual-sweep.js` - the **visual-regression workflow**: it
  runs the capture, then one AI judge per screenshot rules pass/fail/warn
  against that vantage's `expect` + `regressions`, then synthesizes a report.

## Running

    just perf-sweep                 # capture + fps table (deterministic, no AI)
    just probe-sweep                # capture only -> .probe-rig/sweeps/<ts>/
    just probe-sweep --only moon-surface-200m,limb-400km   # a subset
    just perf-diff <old>/manifest.json     # fps delta vs a baseline sweep

    # visual regression (needs an AI runner):
    Workflow({ scriptPath: ".claude/workflows/visual-sweep.js" })

Without `--only`, a sweep tours **every** vantage in the file: 611 on 2026-12-16, up from the 8
this page first described, when a sweep took 3 to 4 minutes. Most vantages were added to chase one
problem (the `prof-*`, `cloudlum-*` and `covladder-*` families, for example), so pick the ones for
your change with `--only` rather than running them all. `--ladder` runs the descent ladder in the
same file's `ladder` entry instead of the vantage loop. Output lands in
`.probe-rig/sweeps/<timestamp>/` (gitignored); `.probe-rig/latest-sweep.txt`
points at the newest, which the perf report and workflow read by default.

## When to run

- After any renderer / shader / terrain / lighting change, before shipping - the
  visual sweep catches the black-shell / zebra-ocean / bare-forest class of
  regression the loop kept finding by hand.
- `just perf-sweep` after a perf change to confirm the fix and check nothing
  else regressed across the flight envelope (it would have caught the v0.930
  departure hang systematically).

## Adding a vantage

Add an entry to `tests/visual/vantages.json`. `showcase.time` is the game clock
(`12 - lon/15` is roughly local noon at that longitude, with east longitude positive: the
clock is Greenwich-referenced, so the Fuji vantages at lon 138.8 use about 2.9; see the file's
`_clock_note`); `sea` is 0 glassy .. 1 storm. A view of the ground on another world (a `body` other
than `earth`, with a `lat` and a `lon`) also names its day in `showcase.sky_date`, one when the Sun is
up there: the other bodies turn by the real date, so without one it is dark for half of each month
(`_sky_date_note`; a lib test refuses a view without it). `camera` takes the same
fields `debug/camera_request.json` accepts (`body`, `lat`, `lon`,
`altitude_km`, `look_offset_deg`, or `aim: "sun"`). Write an honest `expect`
and list the `regressions` the vantage guards against.

## Gotchas

**A uniform, exactly-identical fps across ALL vantages (e.g. every stop reads
30.0 / 33.3 ms) is an ENVIRONMENTAL cap, not a code regression** - real
regressions vary per scene. Windows throttles occluded/unfocused windows, and
a busy compositor (browser pane, OBS) can halve presentation. Discriminate in
one command: sweep the previous archived exe
(`just probe-sweep --exe vX.Y.Z_HumanityOS.exe --only blue-marble-12000km
--allow-other-build "env control: does the old build read the same cap?"`) -
if it reads the same capped number, the environment is the cause and the new
build is exonerated (proven 2026-07-24: v0.931.1 and v0.932.1 both read
exactly 30 with the browser pane open, vs 74-120 on a free desktop). The
flag is required since BUG-133: probe-sweep runs the freshness gate first, and
an archive is another tree's build; the manifest records it as `other_build`.
An archive from before HUMANITY_NO_HANDOFF can still hand itself off to a newer
signed archive in C:\Humanity; the sweep then fails with "handed itself off to
..." and stops the handed-off process (scripts/lib/game-launch.js), rather than
measuring a binary it never checked.

**BUILT-IN DATA** fails a sweep (and every other rig) whose game.log says a
loader served the copy of a data file built into the exe, because the tree's
file was missing or did not parse. The line names the file and why; fix the
file (`just validate-data`) and run again. Such a run is not about this tree: a
rebuild embeds the tree's file and behaves differently.

## Gotcha (rig)

The capture drives one shared game instance, so the fan-out is "one driver
captures, N judges analyze" - not N game instances. If the exe copy fails with
EBUSY, a previous probe still holds the file; kill stray `HumanityOS` processes
and retry. The sweep only kills the pid it spawned.
