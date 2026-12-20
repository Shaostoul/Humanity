# The development loop: edit, check, run, hand in

**Who reads this:** anyone changing HumanityOS code, data, the website or the docs, from a first
contribution to an AI agent's hundredth. It says which command to run for which change, roughly how
long each takes, what a pass looks like, and when a change shows in the running app without a
restart. **Checked against the code 2026-12-11** (the Justfile, `scripts/lib-tests.js`,
`scripts/run-lints.js`, `src/engine/hot_reload_gates.rs`, `.github/workflows/verify.yml`).

Before this page: set up ([setup-windows.md](/library#setup-windows) or [setup-linux.md](/library#setup-linux)) and build
and run the app once ([first-build-and-run.md](/library#first-build-and-run)).

Replaces `development_loop.md` (deleted; see the end of this page). What every check
looks at in detail: [checks-and-lints.md](/library#checks-and-lints). Getting a change merged:
[first-pull-request.md](/library#first-pull-request). The words and docs rules:
[words-and-docs.md](/library#words-and-docs).

A **recipe** below is a named command in the repo's `Justfile`, run as `just <name>`. `just --list`
prints every recipe with its one-line description; it changes nothing, so it is always safe to run.

## The loop in seven steps

1. **Check it does not exist already.** Search, do not read whole: `docs/FEATURES.md` (the feature
   inventory, hundreds of KB), `docs/BUGS.md` (every bug, fixed ones included) and `docs/STATUS.md`
   (built against planned). If the feature is listed, improve it; if the bug is fixed, do not fix it
   again.

   ```bash
   grep -n -i "garden" docs/FEATURES.md | head
   grep -n "BUG-163" docs/BUGS.md
   ```

2. **Find the code.** `docs/ai/code-map.md` has one line per source file: `grep -i <word>
   docs/ai/code-map.md`. Each crate (a Rust package in the workspace) has a card in
   [../crates/README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/README.md) saying what it owns and how to test it. Open the file
   before relying on what the map says.

3. **Edit.** Match the surrounding style by hand. **Never run `cargo fmt`** in any form: the repo is
   not rustfmt-clean, a whole-crate format rewrites about 240 files and breaks the theme lint. `just
   fmt` exists only to refuse.

4. **Check fast, while you work** (the table in the next section): `just check`, `just test-lib
   <filter>`, `just lints`, `just validate-data`, depending on what you touched.

5. **Run it** (section "Running what you changed"): the desktop app, a local relay, the website, a
   page snapshot.

6. **Before you hand it in, run the full gate:** `just verify`, plus the runtime checks your change
   needs (section "Before you hand it in").

7. **Stage your own files by name and submit:** [first-pull-request.md](/library#first-pull-request).

## Which check for which change

Times are measured on the operator's PC (6 cores, 32 GB) on the dates given, with other work running
beside them at times; yours will differ. "Once built" means the test programs are already compiled;
the first run after a Rust change compiles first.

| You changed | Run | Roughly | A pass looks like |
|---|---|---|---|
| Any Rust, while editing | `just check` (`cargo check --features native`) | 14 s after a one-line edit, about 82 s cold (2026-11-02) | cargo's `Finished` line, no `error` |
| Any Rust, the server's feature set | `node scripts/warnings-ratchet.js relay` (also `just verify-relay-compiles`) | about 21 s after a touch (2026-10-24) | `Finished`, no `error` |
| One area's tests | `just test-lib <filter>`, or `just test-lib --crate humanity-core` | test build 42 s after a one-line edit, cold 227 s (2026-11-02); the run itself seconds | one mark per test, then a summary with no failures |
| GUI strings, colours, pages, anything a lint guards | `just lints` | 3.9 s warm, 7.4 s cold (2026-10-23, when there were 19 lints; 45 now) | `>> lint ok: <name>` for every lint, no `LINT FAILED` |
| Anything under `data/` | `just validate-data` | about 0.2 s once built (the Justfile's figure) | the how-to and menu checks print `ok` and `current`, then the filtered tests pass |
| `src/relay/` or `crates/` (code the server compiles) | `just verify-relay` | about 200 s | every workspace member's relay tests pass |
| Renderer, shader, pipeline, bind group, startup | release build, then `just verify-runtime` | about 3 minutes plus the build | `PASS`; it fails on any panic or a vantage it could not reach |
| A page's look | `just snapshot <name>` | one page | `tests/snapshots/<name>.png` written. **Needs a GPU:** without one it skips and still exits 0, so read the output |
| `scripts/` or website JavaScript | `just rig-tests`, or `node --test scripts/tests/<name>.test.js` | seconds to a minute | node's `# fail 0` |
| Words a person reads | `node scripts/i18n-add.js`, then `just lints` and `just rig-tests` | seconds | see [words-and-docs.md](/library#words-and-docs) |
| Docs | `node scripts/check-doc-links.js` | under a second | `Broken: 0` (or no more than before your change) |
| Before handing in any Rust | `just verify` | many minutes: see below | `OK: verify passed` |

Why `just test-lib` and not a bare `cargo test --lib`: the recipe (`scripts/lib-tests.js`) builds and
runs **every** workspace member's tests (the engine, the core, the protocol, the ship, the terrain,
the systems and the rest), where `cargo test --lib` at the root runs only the root package's. On
Windows it also works around the linker's `LNK1318` debug-file limit (BUG-174), which a bare cargo
test can still hit.

How `just test-lib` behaves, so it does not surprise you (all in `scripts/lib-tests.js`):

- A filter is a plain piece of a test's name; several filters are several words (`just test-lib
  net::webrtc kdf::`). A run in which no test ran **fails** with `NOTHING RAN`, rather than passing.
- A full run (no filter) on a checkout that already passed one is refused with exit 0 and says when
  it passed. `--force` runs it anyway.
- One to five failures are each run again alone. One that passes alone is reported FLAKY and logged
  in `data/coordination/flaky-tests.jsonl`; one that fails again fails the run. Do not edit files a
  running suite reads (`data/`, `tests/`, `scripts/`, `web/`, `docs/`): the run notices and refuses to
  call a failure a flake.
- Tests that open a GPU stand down while one of the operator's GPU-heavy programs runs, and a banner
  says which did not run.

More on all of this, and on the shared PC's build slot: [../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md).

## What `just verify` runs

`just verify` is the static gate: nothing is booted. In order (Justfile, recipe `verify`):

1. `node scripts/check-unreferenced.js`: no new `pub` item that nothing names (the Keep It Stupid
   Simple ratchet, about a second).
2. `node scripts/warnings-ratchet.js native`: `cargo check` of the library, binaries and tests with
   rustc's warnings counted. The budget is **zero** (`scripts/warnings-budget.json`); one new warning
   fails. It also fails when anything hides warnings (`RUSTFLAGS=-Awarnings` and the like).
3. The library tests (`scripts/lib-tests.js`), with a 40-minute limit so a hung test fails instead of
   waiting forever. A full run is several thousand tests (about 4,400 in mid-November 2026) and takes
   a few minutes once built (`docs/ai/builds.md` records one passing in 232 s).
4. `just verify-relay-compiles`: the relay feature set's library, binary and tests, warnings counted
   the same way. This is the check CI deploys with.
5. `just lints`: every std-only lint plus its node checks ([checks-and-lints.md](/library#checks-and-lints)).
6. `just rig-tests`: every pure-node test in `scripts/tests/`.
7. The cross-language known-answer tests (`just vote-kat`, `just mod-kat`, `just pq-kat`): the browser
   and the relay must encode signed objects byte for byte alike.

It ends with `OK: verify passed` and a reminder that nothing booted the app.

**The relay check on its own.** `node scripts/warnings-ratchet.js relay` is the one to
remember: it runs `cargo check --workspace --features relay --no-default-features --lib --bins --tests`
with warnings counted against a budget of zero. The plain `cargo check --features relay
--no-default-features` skips the crates' tests, and on 2026-12-15 it passed an error that then
failed CI (checked against `scripts/warnings-ratchet.js` on 2026-12-16). CI builds and deploys the server with that feature set, and a new module that touches the
GUI, the renderer or save state without a `#[cfg(feature = "native")]` gate breaks it while the
desktop build stays green (it kept the server's deploy red for 25 releases, v0.381 to v0.414). `just
verify` covers it; run it by hand when you only ran `just check`. A new source file must also be
staged: CI builds a fresh checkout, so an untracked `.rs`, `.ron` or `.csv` that compiles for you
fails there.

## Before you hand it in

| If your change touches | Also run |
|---|---|
| Any Rust | `just verify` (it includes the relay check) |
| `src/relay/`, or a crate the server compiles (`crates/humanity-core`, `-protocol`, `-ship`, `-terrain`, `-systems`) | `just verify-relay` |
| The renderer, a shader, a pipeline or bind group, startup, config or identity loading, the main loop | `cargo build --features native --release`, then `just verify-runtime` |
| The in-world wall screens, the web view on them or the screen IPC | `just verify-screens` |
| Data under `data/` | `just validate-data` |
| Website pages or scripts | `just rig-tests` |
| The calls' or file transfers' WebRTC, or a crate under it | `just verify-browser-webrtc` |

Why the runtime half matters: `just verify` passed while the app could not start (a device-limit
rejection, v0.782 to v0.784) and while every world entry panicked (a bind group one binding short,
v0.1029 to v0.1038, ten releases). Both show only when the game boots and enters the world.
`just verify-runtime` boots the release build in a sandbox (a "probe rig"), enters the world, visits
three viewpoints and fails on any panic. It refuses an exe that was not built from your current
sources. Detail: [../ai/renderer.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/renderer.md); which runtime check fits which change: the
`game-checks` skill, [../../.claude/skills/game-checks/SKILL.md](https://github.com/Shaostoul/Humanity/blob/main/.claude/skills/game-checks/SKILL.md).

`just verify-changed` runs the checks your change touches before a push, measured against
`origin/main`, and says first which changed paths triggered each ([../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md)).
`just preflight` runs a longer list of node checks (doc links, the Library's freshness, the schemas'
paths and more) and then `just verify`, the whole battery a release runs.

## Running what you changed

- **The desktop app, behind your work:** `just launch-bg` starts the release build from
  `target/release/` with its data in `target/dev-data/` (never your real profile), in the background,
  without taking focus. It refuses a stale build first. Build with `cargo build --features native
  --release`.
- **A local server (relay):** `just run-relay` builds and starts the headless server bound to
  127.0.0.1 only. Anything you start by hand needs `BIND_ADDRESS=127.0.0.1` too: a listener on all
  addresses makes Windows ask a firewall question for every new build path.
- **The website:** `web/` is plain HTML and JavaScript with no build step; edit and reload. Never edit
  `app/web/`: it is a copy that `just ship` regenerates and nobody is served (`app/web/README.md`).
- **One page as a picture:** `just snapshot <name>` renders a native page to
  `tests/snapshots/<name>.png` (a wrong name prints the list); `just snapshots` renders all.
- **The 3D game, driven by scripts or an AI:** the probe rigs (`node scripts/probe-sweep.js --only
  <vantage> --exe target/release/HumanityOS.exe`) build a sandbox, enter the world and capture
  screenshots. The **dev MCP** (`scripts/mcp-server.js`, registered in the project's `.mcp.json`) gives
  an AI session the running game and the dev tools as tools: boot, screenshot, player state, rigs,
  lib tests, lints. Guide: [../ai/mcp.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/mcp.md); booting rules and their reasons:
  [../ai/game-boots.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/game-boots.md).

If you work on the operator's PC (an AI session usually does): at most one HumanityOS instance
runs at a time, a script never sets `HUMANITY_TAKE_FOCUS` (`tests/focus_optin_lint.rs` pins where it
may appear), and `just play` and `just launch` are his, not yours. The reasons are in
[../ai/game-boots.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/game-boots.md).

## Does my change show without a restart?

Rust code always needs a rebuild and a restart. Data mostly needs a restart too: only a short list of
files is watched and read again while the app runs. The full table, with the code behind each row, is
[../design/hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md), section 3. In short:

| Kind of file | When the change shows |
|---|---|
| `data/keybinds.toml` (and your own key file), `data/planets/*.ron`, `data/plants_visual.ron`, `data/gui/navigation.json`, `data/social/sites.json`, anything under `data/characters/`, and `data/game.csv`'s gravity and walking-speed rows | live, usually within a frame (the gates in `src/engine/hot_reload_gates.rs`) |
| The PBR shader's parts, `assets/shaders/pbr/*.wgsl` | live, rebuilt about once a second; every other shader is compiled into the exe |
| `assets/emoji/`, `assets/icons/brands/` | live, each through a watcher of its own |
| The game's registries (`items.csv`, `recipes.csv`, `plants.csv`, skills, creatures, kits and the rest) | read at start and at the first entry into the world only: restart |
| Words (`data/i18n/*.json`), the theme file, the F1 key list | at the next start (the theme also changes live through Settings > Appearance) |

When an edit seems not to take, the next suspect is something kept in memory. The project's rule
(CLAUDE.md, "No caches kept across runs"): nothing is kept across runs during development, and data
kept in memory across frames is allowed only when it is rebuilt on a schedule or tagged with a version
its source bumps, and **every** such reuse obeys one switch. That switch is the Dev page's Performance
section, "Turn off all reuse" (this run only), or `HUMANITY_NO_REUSE=1` for a rig or a scripted run
(`crates/humanity-core/src/reuse.rs`). If a bug goes away with reuse off, kept data is the cause. A
new reuse that does not ask the switch fails `tests/reuse_switch_lint.rs`.

## When something goes red

- **Check where the error points first.** In the shared checkout other sessions are mid-edit; an
  error in a file you did not touch is probably theirs. Do your other work and look again rather than
  "fixing" their file, and never revert, stash or check out a file that is not yours.
- **Borrow-check errors (`E05xx`)** mean type checking already passed, so your types are probably
  fine.
- **On Windows, filter cargo's output by the message, never by a forward-slash path:** cargo prints
  `src\gui\x.rs`, so `grep "^src/.*error"` hides real errors. Use `grep -E "error|warning|Finished"`.
- **A stale-looking bug:** turn reuse off (above) before suspecting the code.
- **Every `just` recipe fails on Windows with a missing bash:** the Justfile runs recipes with Git for
  Windows' bash at `C:/Apps/Git/usr/bin/bash.exe` (Justfile line 21). If your Git is elsewhere, the
  fix that changes no repo file is a junction from `C:\Apps\Git` to your Git folder:
  [setup-windows.md](/library#setup-windows) shows it. (Or change that line in your copy, set
  `HOS_GIT_USR_BIN` to your Git's `usr\bin` folder, and keep the edit out of every commit.)

## Related

- [checks-and-lints.md](/library#checks-and-lints): every check family, how to run one alone, what CI runs.
- [../ai/builds.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/builds.md): the build slot, the test-run policy, the warnings ratchet, measured
  build times.
- [../design/hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md): what reloads live, in full.
- [../ai/mcp.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/mcp.md) and [../ai/game-boots.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/game-boots.md): the dev MCP and the rigs.
- [../../CLAUDE.md](https://github.com/Shaostoul/Humanity/blob/main/CLAUDE.md): the project's working rules, which win where this page and they
  differ.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 047b80fa1:docs/contributor/development_loop.md`.

- `contributor/development_loop.md` (at 047b80fa1): the older continuous-development cycle (edit, check, commit), replaced by this page's edit, check and run loop.
