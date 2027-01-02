# Building and testing on the shared PC

**Who reads this:** every agent that compiles the code, runs its tests, or runs `just lints` or
`just verify` on the operator's PC. The tooling already makes compiles take turns for memory,
compiles again when one ran out of it, and refuses to repeat a test run that passed. So never write a
waiter of your own, rerun a suite for nothing, or fight another session for memory. (Written
2026-10-23 from the build-speed review; operator: "Less waste = more productivity".)

This page says what to do and why, in short. Everyone needs the sections down to "The warnings
ratchet"; read a later one when its heading names what you are doing. The incidents and the full
measurements behind the rules are kept word for word in `docs/history/gotcha-incidents.md`, "Building
and testing: the passages behind docs/ai/builds.md".

## What to do first

| You want to | Run |
|---|---|
| Check a change before a push | `just verify-changed` (`--plan` only prints what it would run) |
| Run lib tests | `just test-lib`, `just test-lib <part of a name>`, `just test-lib --crate <member>` |
| Count our warnings | `node scripts/warnings-ratchet.js relay`; the app's (`native`) is counted by GitHub on every push, and here only before a release |
| Run the lints | `just lints` |
| Check the data files after an edit | `just validate-data` |
| See why a build is waiting | `just build-slot-status` |
| Measure the game undisturbed | `just measuring 10 [who]` |
| Get past a long line of builds | the same checks on GitHub ("When the build line is long", below) |
| Shorten a new worktree's first build | `node scripts/seed-target.js`, before that build |
| Write down a new bug | a placeholder, never a number ("BUG numbers are given at the push", below) |

For every build and test run:

- Run one cargo command of yours at a time, and let it wait its turn.
- Never delete `.cargo\config.toml` to get around the build slot.
- Judge a build by its exit code or its last line, and filter its output by the message, never by a
  path ("Filtering cargo's output", below).
- If you edit files a running suite reads, a flake in it can no longer be proven one, and the run fails.
- A renderer change is not verified on the GPU while the run says GPU TESTS NOT RUN. Say so in your
  report.

## The machine

One PC: 32 GB of physical memory, 6 cores (12 logical processors) and a 100 GB page file (commit
limit about 132 GB). Several sessions build on it at once, each in its own worktree. Memory, not CPU,
is what runs out. One compile of the engine crate (`humanity_engine`) peaks near 10 GB, and its
lib-test build needs about 20 GB (2026-12-22), so only one of those fits at a time. With the big page
file a crowd of compiles no longer dies, it pages: every one of them crawls, and so does the
operator's PC. That is what the build slot prevents.

## Before a push: `just verify-changed` (2026-12-20)

Before a push, run only what the change can break (operator, 2026-12-20: "Yeah, let's try it and see
how things go"). The rest still runs: GitHub's Verify (`.github/workflows/verify.yml`) runs every
member's lib tests on every push (about 40 minutes, on Linux) besides check and lints, and a release
runs `just verify`, the whole battery.

`just verify-changed` (`scripts/verify-changed.js`) compares your tree with the merge base with
`origin/main`: commits not on main, and staged, unstaged, deleted and untracked files. A stale
`origin/main` only makes the list longer. In the shared checkout it includes other sessions'
uncommitted files, as cargo compiles them too. It prints in one block what it will run and which
changed paths triggered each check, then runs it:

| Runs | When | Why that trigger |
|---|---|---|
| unreferenced-pub ratchet, doc paths, doc links, the page list, the website's example of the game, the BIP39 lists, the headless walk's route, `just lints` | always | seconds of node; GitHub's check + lints job runs them too |
| warnings ratchet `relay` | a `.rs` file, a manifest, `Cargo.lock`, the toolchain, `.cargo/`, `vendor/` or the ratchet changed, or any path is gone | nothing else can add a warning, and a deleted file may be one a source embeds; CI deploys the relay build. The `native` count is GitHub's (below) |
| `scripts/lib-tests.js --crate <m>...` | a member's files changed: that member and every member depending on it (normal, build or dev), from `cargo metadata` | `src/` alone runs the engine's; `crates/humanity-ship/` runs the ship's, the simulation's and the engine's |
| `scripts/lib-tests.js --crate <m>...` | a `data/` file changed (not `data/library/`) that a member's source names, or whose folder it reads whole: that member and its dependents, as above | a data file is code for every test that reads it (below) |
| `scripts/lib-tests.js` (a full run) | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `vendor/`, `crates/repo_root.rs`, or anything that reaches every member | refused on a tree that already passed, recorded when it passes |
| `just validate-data` | `data/` | the loaders and the shipped-data tests |
| `just rig-tests` | `web/` or `scripts/`, or a `data/` file a script under `scripts/` names or whose folder it reads whole (the same search, below) | the website's checks and the scripts' own tests; GitHub's Verify runs them on every push. `just rig-tests <name> <name>` runs only those. A file that has not ended after 20 minutes (10 on GitHub) is named and stopped; `--test-timeout` cannot do that, it is for each test. A new test that opens a page waits for the STATE it asks about (`PW.until` in `scripts/phone-web.js`), never for a number of milliseconds: run it once as `HOS_SLOW=1500 node --test <file>`, where files come late and the page runs slowly, as on GitHub's machines and on a busy PC |
| `vote-kat`, `mod-kat`, `pq-kat` | a file one KAT reads | each KAT script's `join(REPO, ...)` paths and the Rust goldens its text cites, followed through relative imports, so a new input needs no edit here |
| `check-library-fresh` | a document `data/library/catalog.json` lists, `data/library/`, or the build script | a stale shipped copy turns CI red |

The node steps run first, all of them. The cargo steps run after, and once one fails the rest are
skipped with a line saying so. Exit 1 when anything failed. `--plan` prints the plan and runs
nothing; `--paths <p>...` plans for given paths ("what would a change to X run?"); `--base <ref>`
measures against another ref.

**What it does not cover:**

- the boot (`just verify-runtime` for renderer, shader or startup work);
- the relay battery (`just verify-relay` after `src/relay/` work);
- a `data/` file a lib test reaches without its source naming the file or its folder (through another
  data file that names it, such as a sample an instrument file lists, or a folder-scan helper called
  from a source file that does not scan);
- a `data/` file only `web/` code names that a rig test loads (`web/` is not searched).

**So after the push, watch the commit's Verify and fix a red one at once:** `just ci` lists
main's latest test runs and deploys, and `gh run watch <id> -i 120` follows one. **Always give the `-i 120`:** without it
`gh run watch` asks GitHub every 3 seconds, and every session here shares one limit of 5,000 requests an
hour. On 2026-12-22 it ran out in the middle of a release and no session could read a result until it
cleared. (`gh api rate_limit` costs nothing and says when that is.) On main a newer push takes
the place of one still waiting for the lib tests, so your commit may be tested by a later commit's
run.

### A data file is code for every test that reads it

A changed `data/` file (except `data/library/`, which has the Library check) brings in every member
whose source names it, and that member's dependents. The search covers what the members' lib tests
compile: each member's `src/`, its `*_tests.rs` files included, and its `build.rs`. It leaves out the
root's `tests/`, whose std-only lints `just lints` runs on every change. A source names a file:

- **By its file name**, anywhere: a string, a comment (tests here cite their data in comments), an
  `include_str!`. `"home_cell.ron"`, `machines/home_cell.ron` and `/data/machines/home_cell.ron` name
  it; `my_home_cell.ron` and `home_cell.ron.orig` do not. Case counts (CI runs on Linux).
- **By its folder**, for loaders that read a folder whole or a file in it by a computed name. In any
  source file: `data/<folder>/{...}`, `"<folder>/{...}"`, or `.join("<folder>").join(<not a
  string>)`. In a source file that scans folders (`read_dir`, `WalkDir`, `glob`): `data/<folder>`
  anywhere, a path string naming the folder or its tail (`"music/genres"`, `"ship/orders"`), or the
  folder as one word used as a path piece: `.join("genres")`, a `const ..: &str = "homes"`, or an
  element of a list it walks (`for d in ["moods", "genres"]`).
- **Not by** a parent folder (`"music"` named in a scanning file does not reach every sample under
  `data/music/samples/`), or a folder word anywhere else, which is mostly a JSON key or a page name.

The same search runs over every `.js`, `.mjs` and `.cjs` file under `scripts/` (not `node_modules`,
and not `verify-changed.js` itself), with `path.join(ROOT, 'data', '<folder>')` counting as
`data/<folder>` in a file that calls `readdir`. A hit runs `just rig-tests`, because GitHub's Verify
runs those on every push.

The plan prints why, one member a line: `humanity-engine <- data/machines/home_cell.ron (named in
src/engine/crossing_tests/farming_life_support.rs and 10 more files)`, or `(its folder, read whole,
named in ...)`. Expect a widely read file to reach many members: `data/i18n/en.json` reaches 9 and
`data/gui/theme.ron` 8. The tool's own test is `scripts/tests/verify-changed.test.js` (in `just
rig-tests`).

### When the build line is long: the same checks on GitHub (2026-12-22)

Only one of the engine's lib-test compiles fits on this PC at a time, and on 2026-12-22 four sessions
stood in line for it. GitHub's Verify runs the full suite on any branch, in about 40 minutes (96 until 2026-12-31, when the tests began to run a little optimised there), without
the line:

1. Merge `origin/main` into your branch and commit.
2. `git push origin HEAD:refs/heads/claude/<your lane>-check`
3. `gh workflow run verify.yml --ref claude/<your lane>-check`, then
   `gh run watch <id> -i 120` in the background.
4. Green on that exact commit stands in for the local compiled tests. Push the same commit to main, then delete the check branch (`git push origin --delete claude/<your lane>-check`).

If main moved meanwhile in code or data you also touch, merge and check again; if not, merge, run the
quick node checks and push. Docs never count here, the ones every landing edits least of all
(`docs/BUGS.md`, `docs/FEATURES.md`, `docs/ai/docs-to-update.md`): a large landing that waits a full run
for each of those never lands (2026-12-22). When the overlap in code or data is a line or two and your
own full run was green, the three quick jobs on the merge are enough (check + lints, the native build,
dev tooling), and main's own Verify runs the lib tests. Three limits:

- **It runs on Linux.** Run here whatever only Windows can show: Windows-only code, pictures that need
  the GPU, game boots.
- **The repo is public, branches included.** Never push a branch that spells out a security hole still
  open on the live servers; test that one here.
- **One full run per lane at a time.** GitHub gives the whole account about 20 machines at once, and the
  servers' deploys wait in the same line: on 2026-12-22 fifteen test jobs held up a security fix's
  deploy. Cancel a run your newer one replaces (`gh run cancel <id>`).

**A few tests instead of all of them (2026-12-23):** to prove a test red, or a repaired test green:
`gh workflow run verify.yml --ref claude/<your lane>-red -f tests="cut_away labels_follow"` runs only
the tests whose names hold one of those pieces, in one job instead of five (the build and those tests,
about 10 minutes); `-f tests="--crate humanity-ship recipe"` builds one member only. Break every guarded
thing at once in ONE throwaway commit and expect every named test red: never a run a test. Use a branch
of its own, since a newer run on a branch cancels the older one's tests. It is no landing check.

**A file only the app can write, written on GitHub (2027-01-01):** the web ship plan and its finds, the rigs' door points
(`-f tests="the_rigs_fixture"`), the spec sheets, the sounds' loudness and the lookalike names go stale when what they are made of changes. Push the branch, then `gh workflow run verify.yml
--ref <branch> -f tests="the_web_ship_plan" -f write=true`; `gh run download <run> -n written -D .` puts the new files in their
places. The run is red for as long as the branch does not hold them.

**`just verify-changed` there, in three parts side by side (2026-12-25):** push your branch joined to main, then
`gh workflow run changed.yml --ref <branch>`; three green parts are one green check, in about half an hour, and nothing
runs on the PC.

**Pictures of the app's pages, the same way (2026-12-23).** When the line here is long and you need to
see a page: `gh workflow run pictures.yml --ref <your branch> -f names="corners menu_page"` draws what
`just snapshot` would, on GitHub, in about 10 minutes, then `gh run download <id> -n pictures -D <a new
folder>`. A software driver draws them, so they show where things stand and what they say, never exact
colours on a real GPU or frame time.

To see pages of the website: `gh workflow run pictures.yml --ref <your branch> -f web="widgets"` draws each page named, whole,
as a computer and as a phone show it, in Chrome on Linux in under a minute (`scripts/page-pictures.js`; the artifact is
`web-pictures`). No server on this PC is needed for it.

**A test that needs a graphics card has one there (2027-01-01).** Until then Verify's machines had none:
every test that opens a device through `src/renderer/test_gpu.rs` opened nothing and passed, and eleven of
them were red on main without anybody seeing it. Verify now installs Mesa's software card, and its
`HUMANITY_TEST_GPU_REQUIRED=1` makes such a test FAIL when it finds no card, or one without a feature it asks
for. At home it still passes then, and the end of the run says how many were left out. So a green Verify
covers what these tests draw. It does not cover speed, one maker's faults, or a real card's exact colours.
- A few by name, in minutes: `gh workflow run verify.yml --ref <your branch> -f tests="near_shade strands"`
  (`pictures.yml -f tests=` does the same beside pictures).
- A test that fails only by the software card's own rounding may leave it more room, by
  `gpu.info.device_type == wgpu::DeviceType::Cpu`, and for nothing else: a real card keeps the old limit, and
  the numbers stand beside it (`scene_target_tests.rs`, the dither).

## BUG numbers are given at the push, not at the start (2026-12-20)

<!-- bug-numbers:off (this passage explains the placeholder; scripts/bug-numbers.js leaves it alone) -->
Nobody takes a BUG number while working: parallel sessions that each took "the next free one" claimed
the same numbers two and three times in one afternoon. The full rules are at the top of
`docs/BUGS.md`; in short:

- **While you work**, a new bug is `BUG-NEW` (a second in the same change `BUG-NEW-2`, then
  `BUG-NEW-3`) everywhere the number goes: comments, test doc strings, other docs, the commit message,
  and its one entry in `docs/BUGS.md`, headed `## BUG-NEW: <what broke>`. In names, `BUG_NEW` and
  `bug_new`.
- **At the push**, `scripts/bug-numbers.js` fetches main and gives the placeholders the next free
  numbers, in the commits about to be pushed (`origin/main..HEAD`), the files they change and their
  messages, printing `BUG-NEW -> BUG-582`. `just ship` runs it between its commit and its push.
  **Before any `git push` by hand, run `just bug-numbers`** (`--dry-run` shows what it would assign).
- **A push refused because main moved**: bring your commit onto main, then `just bug-numbers` again. A
  heading you added whose number main took meanwhile moves to the next free one, on your own lines
  only.
- **An agent's branch and a cloud pull request** keep their placeholders until the merge. The
  orchestrator numbers each merge before merging the next: two changes that each wrote `BUG-NEW` are
  two bugs, and the script refuses to number them in one run.
- **In the shared checkout** it changes only your lines, as a patch: another session's uncommitted
  edits stay as they were. If one sits on a line to be numbered, it changes nothing and names the file.
- **The guards**: a `git push` by hand from a Claude session gets a warning first when its commits
  still hold a placeholder (`scripts/hook-push-guard.js`). `node scripts/bug-numbers.js --check` (in
  `just lints` and GitHub's Verify) fails when main holds a placeholder or when `docs/BUGS.md` heads
  two entries with one number; your own unpushed placeholders never fail it, and a pull request, or a
  branch whose Verify you start by hand before it lands, may carry them. Tests: `scripts/tests/bug-numbers.test.js`.
<!-- bug-numbers:on -->

## The build slot: compiles of our crate take turns for memory

Every compile of the workspace's own crates goes through the build slot, which holds it until the
machine has memory for it. The 700 or so dependency crates are not gated. It needs nothing from you: a
waiting compile says so on the build's output, with the numbers and what is running.

```bash
just build-slot-status            # who is compiling, who waits and why, the memory, the learned peaks
HUMANITY_BUILD_SLOT=off cargo ... # skip the wait for memory for one command (you then compete for it)
just build-slot-check             # exit 1, naming the fix, if the wrapper is missing or stale
just build-slot                   # install or rebuild it: in the main checkout, once per machine and
                                  # again after its source changes
```

**Never delete the config to get around it:** cargo hashes the wrapper into our crates' artifacts, so
every checkout would rebuild them whole. If cargo says it "could not execute process
...hos-build-slot.exe", the wrapper is missing: run `just build-slot` in `C:\Humanity`.
`scripts/lib-tests.js` and `just verify` rebuild a missing or stale wrapper on their own.

**How it decides** (`decide()` in `scripts/build-slot/hos-build-slot.rs`, whose header lists the
other settings):

1. **First come, first served.** A compile starts when free physical memory, and free commit memory,
   have room for its expected peak plus 2 GB, counting what running compiles may still grow by and
   what those ahead of it in line need. One passes another only when both fit, or by rule 2 or 3.
2. **A small one passes while a big one runs** (2026-12-21). A compile that needs at most 3 GB
   (`HOS_BUILD_SLOT_SMALL_MB`) starts when it fits with the full margin, ahead of bigger ones waiting
   for the running one to end, but never ahead of one that could start that moment. Once the big one
   ends no small one passes, so the next big one waits at most for the small ones already compiling.
3. **With none of ours running** (2026-11-14), the first in line that fits on its own with half the
   margin starts, one at a time. Usually that is the head of the line; when even that leaves no room
   for the head, the first one behind it that fits goes, and the head is first again when it ends.
4. **A head that never fits** (2026-12-08) starts once it has waited 10 minutes
   (`HOS_BUILD_SLOT_IDLE_WAIT_MIN`), at the next moment none of ours runs, and nobody passes it after
   that.
5. **After 60 minutes** a compile gives up waiting and compiles anyway, saying so loudly.

**The operator's games keep their room (2026-12-25).** While a game is open, a compile starts only
when its expected peak fits in the free physical memory with 6 GB left over for the game. A 3 GB
compile passes beside almost anything; a 19 GB one says "waiting: Fortnite is open, 9 GB free, this
build needs 19 and leaves 6 for it" and starts by itself. Leave it: `HUMANITY_BUILD_SLOT=off`
counts for nothing while a game is open.

- **A game** is a program in `scripts/lib/operator-apps.json` (the rigs' list), or the one whose window
  in front fills its screen, unless it is in that file's `not_games` (browsers, players, Windows'
  own). Finding it by its window works on Windows only.
- **A recording or a film being cut** (that file's `also_make_way`: OBS, DaVinci Resolve) has the same
  claim while it is open. That list is for the builds alone; the rigs go by `apps`.
- **It counts as closed 2 minutes after it was last seen,** and until then the free memory counts as
  what it was beside the game, so a restart between two matches starts nothing big.
- **Beside a game all compiles share 2 processors** (the last two below the operator's own core) with
  the lowest disk priority, also one that ran before the game opened (Windows only). It is not
  stopped: a release build would lose up to its whole 16 minutes and need them again. It keeps its
  memory, about 9 GB.
- The 10 and 60 minutes above do not count the time a game is open. A compile that could not start
  beside the game even with none of ours running holds nobody up, and keeps its place for later.
- **The numbers** (`builds` in that file) are first guesses. Every decision is a line in
  `%LOCALAPPDATA%\HumanityOS\build-slot\beside-games.txt`, with the free memory before (`free_mb`) and
  the least of it during (`free_low_mb`), to set them by. The slot reads the file in the main checkout
  (`C:\Humanity`), again every 10 seconds; one that is missing or broken makes nothing wait.
- **The switch is the operator's alone, never an agent's:** `"make_way": false` there, and builds look
  for no game, those already waiting included.
- `just build-slot-status` says which game is open and what each compile may use;
  `hos-build-slot.exe --games` says what the slot sees now.

**Nor does anything start while the operator plays HumanityOS itself (2027-01-01),** their own copy, `HumanityOS.exe` in the main checkout: that evening compiles of three sessions took
their game down to 10 pictures a second. The slot looks for it by itself, so nobody has to remember it; the build says "HumanityOS is open, and its player comes first" and begins when the
game is closed. Rigs' games and the base service hold nothing up, and what runs already goes on: stop your own.

**Nothing starts while somebody measures the game (2027-01-01).** `just measuring 10` (minutes, 30 at most, and renewed by asking again) holds every new compile of our crates on this PC, also with `HUMANITY_BUILD_SLOT=off`, and whole lint, lib and rig test runs; each says who measures and until when, and begins by itself after that.
What runs already goes on. The dependency crates are not held, as ever: the command names those compiling, so start measuring once it names nothing. Nobody ends another's measuring to get on with a build.

**It compiles again when memory ran out.** A compile that died of memory (exit 0xC0000409, "memory
allocation of N bytes failed", "LLVM ERROR: out of memory", "only metadata stub found", Win32 error
1455, E0786) gets up to three attempts, asking for more room each time. The dead attempt's error lines are not passed to cargo, so
a compile that succeeded on its second try shows no errors; each retry is a line in
`%LOCALAPPDATA%\HumanityOS\build-slot\oom-retries.txt`.

**It learns** each kind of compile's peaks, the linker included, in `peaks.txt` beside that file: the
commit peak, checked against free commit memory, and the working-set peak, checked against free
physical memory. Each need is the largest of the kind's last ten plus 10%, and the physical need is
never below 3/4 of the commit need.

**Where it lives.** `just build-slot` builds the wrapper into `C:\Humanity\.cargo\hos-build-slot.exe`
and writes `C:\Humanity\.cargo\config.toml` (`[build] rustc-workspace-wrapper`), which cargo finds
from the main checkout and every worktree under it. Both are gitignored on purpose: a checked-in
relative path would point each worktree at a wrapper of its own, and Linux CI and the servers have
none.

**A worktree anywhere else builds outside the slot (2026-12-22).** Two lanes had landing worktrees in
their scratchpads; one's `cargo check` held 10 GB with 3.8 GB of the PC free, while 21 compiles
waited. So worktrees go under `C:\Humanity\.claude\worktrees\`, and the tool guard refuses `git
worktree add` elsewhere (rule 8). One that is already elsewhere joins the slot with these two set for
each cargo command: `RUSTC_WORKSPACE_WRAPPER=C:/Humanity/.cargo/hos-build-slot.exe` and
`CARGO_BUILD_JOBS=4`. The disk guard clears only the target folders under `C:\Humanity` too.

### Two known troubles

**A compile "running" for hours at 0 MB is a dead entry (seen 2026-12-14).** The slot takes a process
it may not open for alive. So when Windows gives a dead compile's process number to a service, its
`held-<pid>.txt` holds the line, and every compile behind it can wait the full 60 minutes. Check with
`tasklist //FI "PID eq <pid>"`: if that number now names another program, delete that one file in
`%LOCALAPPDATA%\HumanityOS\build-slot\`, which is what the slot does itself for a process it can see
is gone. The lasting fix (a process we may not open is not one of our compiles) is open work.

**A compile waiting in the slot holds one of its cargo's four jobs (seen 2026-12-20).** Cargo counts
the wrapper as a running compile, so while our compiles wait, that build's dependency compiles stop
too, and a cold build can sit with nothing compiling. Since 2026-12-21 rule 2 lets the small ones
through while a big one runs. Still open: with none of ours running and a head that never fits, the
small ones go one at a time until the head is overdue.

### Cargo's parallelism

The slot's config also sets `jobs = 4`: four compiles at a time per cargo instead of one per logical
processor (twelve here), because the dependency crates are not gated. `CARGO_BUILD_JOBS` overrides it
for one command.

### Off Windows (2026-11-20)

On Linux the same rule runs from /proc. Free physical memory is `MemAvailable`. Free commit is
`CommitLimit - Committed_AS` only when the kernel enforces commit (`vm.overcommit_memory` = 2),
otherwise `MemAvailable` plus free swap, because under the default heuristic `Committed_AS` routinely
passes the limit and would hold every compile. Start times come from `/proc/<pid>/stat`, and a
compile's tree is walked every 200 ms. macOS has no gate yet and every compile there says so. The
wrapper's header has the detail, `docs/design/cross-platform-dev.md` the plan.

## Filtering cargo's output: by the message, never by a path (2026-12-10)

On Windows cargo and rustc print paths with BACKSLASHES (`src\gui\pages\stuff.rs:289:5: error[E0308]`),
so a filter like `grep -E "^(src|crates)/.*error"` matches nothing and a build with errors looks clean.

- Filter on the message: `grep -E "error|warning|Finished|could not compile"`, so the last line also
  proves the filter saw the end.
- To match a path, accept both separators (`src[/\\]`).
- Never take an empty filtered result as a pass without that final line or the exit code.

The tool guard (`scripts/hooks/tool-guard.js`, rule 5) refuses, on Windows, a grep or rg of cargo's or
a just recipe's output for a forward-slash source path that does not also take a backslash. Only a
filter in the same pipeline counts: a grep after `;`, `&&`, `||` or a new line reads its own file and
is allowed.

## Tests: never rerun a pass, and a flake costs one test, not the suite

`just test-lib` (`scripts/lib-tests.js`) builds every workspace member's test program in one cargo
command, runs them one after another (a full run has passed in 232 s once built), and applies the policy
below. `just verify` and CI run the same script. Never use a bare `cargo test --features native --lib`:
it skips all of this.

```bash
just test-lib                             # every member: a FULL run
just test-lib net::webrtc kdf::           # plain pieces of names, several allowed; no | and no wildcard
just test-lib --crate humanity-protocol   # one member's tests (repeatable; never counts as a full run)
```

| Option | What it does |
|---|---|
| `--force` | run in full even though this tree already passed |
| `--verbose` | one line per test instead of one character |
| `--run-timeout-min N` | limit the test RUN, not the build before it or a wait in the slot |
| `--stall-min N` | stop a run that prints nothing for N minutes (default 15, 0 = never) |
| `--gpu-anyway` | run the GPU tests beside the operator's game (they may hang the run) |
| `--ignored`, `--nocapture`, `--exact`, `--test-threads 1`, `--list` | passed to the test programs |

CI runs it on every push, on Linux (`.github/workflows/verify.yml`, job `native-tests-linux`, with
`--force`), so **write a test that passes on both systems**: a path joined as one piece where Windows
writes `\`, a program named with `.exe`, and an error Linux names differently (NotADirectory where
Windows says NotFound) each failed there first. That runner has no CJK font, on purpose: the app
ships its own (`data/fonts/noto-cjk/`), so the tests that draw Chinese, Japanese and Korean prove the
bundled one.

### What a result means

- **A speed failure never blocks a push (operator, 2026-12-22).** "At this point I'd ignore speed failures.
  We're doing too much at once. The only thing that matters is it works by not crashing." A test whose only
  complaint is that something took too long on this busy PC is named in the commit and passed over: not
  rerun, not chased. A crash, a panic or a wrong result still blocks.
- **A full run that passed is not run again.** The pass is recorded against the identity of the whole
  checkout (the commit's tree, every changed or untracked file's content, `rustc -V`, the features). A
  full run on the same identity is refused, exit 0, naming when it passed. A run with a filter is
  never refused. A full pass is recorded only if the checkout did not change while it ran.
- **One to five failures are each run again, alone.** One that passes alone is FLAKY: a banner, a line
  in `data/coordination/flaky-tests.jsonl` with its first failure's message, and the run does not
  fail. One that fails again is a REAL FAILURE. More than five failures are not timing, and none is
  rerun.
- **"Passed alone" has to be proven.** The rerun must name that test ok with exactly one pass, and
  neither the checkout nor the failed test program may have changed since the run began. Otherwise it
  is **NOT PROVEN A FLAKE**: the run fails, and the banner lists what changed. So do not edit files a
  running suite reads (`data/`, `tests/`, `scripts/`, `web/`, `docs/`) and expect its flake verdicts
  to hold. If you fixed something mid-run, the run fails and says so, and that is correct. (Ledger
  lines with `same_inputs: true` were checked this way; older ones are weaker evidence.)
- **A FLAKY line is a lead, not a verdict.** "Passes alone" is also how a bug that shows only under
  load looks (BUG-201, the file link losing datagrams, was one). A test that comes back to the ledger
  gets its cause found: run it many times beside a busy machine, before and after. The fix is a test
  that waits for the event it means, never a longer timeout.
- **A run where no test ran is not a pass.** It fails with NOTHING RAN, saying whether nothing matched
  or every match is `#[ignore]`d (add `--ignored`). `--list` is not a run.

### A run that stops printing

A run that prints nothing for 15 minutes is stopped and fails, naming the tests that were in flight.
libtest itself goes silent when a finished test's thread cannot exit (it joins the thread before it
prints the result, and its 60-second warnings come from the same loop), so its silence says nothing
about which test is stuck. The suspects are the first unfinished tests in name order, at most one per
test thread. With `--test-threads 1` a half-written `test x ... ` line names the test that was
running; with more threads it is only a finished test cut off mid-print.

Before a stalled or timed-out program is stopped, every thread's stack is dumped to
`target/lib-tests/hang-<time>-<program>.stacks.txt`, beside a `.log` of the output up to then, and the
report prints the frames of each thread named after a test: which test is stuck, and where. The
dumper is `scripts/stackdump/hos-stackdump.rs`, built by `scripts/lib/stack-dump.js` into
`target/test-cache`. Use it by hand on any frozen program:
`node -e "console.log(require('./scripts/lib/stack-dump.js').dumpStacks(<pid>, 'stacks.txt'))"`.

### Tests that open the GPU

- **They stand down beside the operator's GPU game,** because beside one they can freeze the whole
  run. `scripts/lib-tests.js` asks `scripts/lib/machine-guard.js` which of his GPU-heavy programs run
  (`scripts/lib/operator-apps.json`, or his own HumanityOS). When one does, every test that would open
  a device asks `humanity_core::test_gpu::may_use()` (`crates/humanity-core/src/test_gpu.rs`) and
  returns early, and a GPU TESTS NOT RUN banner names them; libtest counts them as passed. The pass is
  recorded without them, and the next full run on the same tree, once the game has closed, runs just
  those. **A renderer change verified beside his game is not verified on the GPU until that follow-up
  run: say so.**
- **A test reaches the GPU only through `src/renderer/test_gpu.rs`.** Write
  `let Some(gpu) = crate::renderer::test_gpu::open(Ask::new("my test")) else { return };`, use
  `&gpu.device` and `&gpu.queue` (`Ask::features` for features it needs, `Ask::adapter_resolution` for
  big textures), and hold `gpu` to the end of the test. Never make a `wgpu::Instance` or call
  `request_adapter` / `request_device` in a test: tests that each made their own deadlocked NVIDIA's
  driver and froze 4 of 13 runs. `tests/gpu_test_gate_lint.rs` (in `just lints` and CI) fails on one.
- **What the helper does.** It opens the game's own backend (DX12 on Windows, as
  `Renderer::native_pages_gpu`), one instance and adapter for the whole program, and gives each test
  its device in turn; CPU tests stay parallel. A device that does not come within 60 s fails the test,
  naming it, and every later GPU test fails at once. A test that holds the GPU past 60 s is named on
  stderr, and past 10 minutes the watchdog stops the program with that name.
- `scripts/lib-tests.js` passes `HUMANITY_TEST_GPU_TURN`, so a stopped or crashed run says who held the
  turn, and `HUMANITY_DXC_DIR` (the game's DXC), so the tests' DX12 shaders do not compile on the slow
  FXC.

### Writing a test that does not fail under load

The causes found so far (the 2026-11-15 sweep and since), so the next timing test is written right:

- **A wait ends by time, never by a count of turns or frames.** On a busy machine 5000 idle turns
  passed before one WebCrypto call ended (`choice-web.test.js`).
- **Wait for the thing you count.** A count read the moment a reply arrives races the thread that adds
  to it (`net_live.rs`). A clock the code owns is frozen for the test (`DmRateLimits::freeze`).
- **A watcher that polls misses whatever lives shorter than its interval.** Wait on the event
  (`TreeWatch` in `scripts/build-slot/hos-build-slot.rs`).
- **A time budget needs a baseline timed among the subject's own blocks,** taking turns, each block
  keeping its fastest of several renders where the work is deterministic
  (`crates/humanity-music/src/tests_cost.rs`, `tests_cost::voice_blocks`). A baseline read before or
  after judges the load, and a fixed budget with no baseline is a load test. Where two paths respond
  to load differently, the suite keeps a loose bound and the fine one runs on a quiet machine
  (`just music-quiet-budgets`, `#[ignore]`d `quiet_*` tests).
- **Make that baseline a yardstick:** fixed arithmetic that shares no code with what is judged (one
  made of the judged code slows with it and hides a regression), slowed by load at least as much as
  the subject, and never divided by less than 1 (`tests_cost::Timed::cost`). The thread's own CPU time
  is no help: a load that lasts the whole run slows it too. Prove it both ways: busy threads on every
  logical processor must not fail it, and a spin of known cost planted in the measured path must.
- **A page's or a widget's drawing has its yardstick ready:** `gui::headless::Yardstick`
  (`src/gui/headless.rs`, 2026-12-22). Call `turn(ms)` after each timed frame, 100 or more of them,
  and hold `times()` under a limit. It draws forty plain buttons, egui's own work rather than
  arithmetic, because the drawing judged is mostly egui too: a slower egui or an unoptimised build
  then slows both. It compares ten turns at a time. Never write a limit in milliseconds for one: the
  top menu's failed on GitHub's slower machines with the menu unchanged (BUG-680). Set the limit at
  about twice what it reads, and see it red with the real mistake planted.
- **Size a hang guard for a machine whose every core is busy:** Windows lets a starved below-normal
  thread wait about four seconds before it boosts it.
- **A value held for the whole process (a static) that one test switches is never read by a test
  running beside it.** Keep a value per thread (`device::set_phone_preview_here`), or have the two take
  a turn (`net::voice::TEST_SESSION_TURN`). Prove it with a stand-in neighbour that switches the value
  without pause. (BUG-560, BUG-562.)
- **Never shorten the app's own limits "for tests".** Give the one test about silence an agent with a
  short limit of its own (BUG-561).
- **A test that fails only under load can be a real defect only load shows.** Find the cause, then pin
  it without load, as `a_slow_ffmpeg_start_skips_no_picture` does by slowing ffmpeg's start on purpose
  (`VideoPlayer::hold_for_first_picture`).

### Seeing a test red: restore with a fresh timestamp

After a break-and-restore run (edit the source, see the test fail, put the file back), restore the
file with a NEW modification time: `fs.writeFileSync(path, keptText)`, `cp`, or `touch` it afterwards.
Node's `fs.copyFileSync` on Windows keeps the kept copy's old timestamp, so cargo sees the source as
unchanged and links the deliberately broken build. The next "green" run is then a false failure on
correct code or, worse, a stale binary. (Hit three times by 2026-11-29.)

### Test builds use a scratch data folder (BUG-443, 2026-12-01)

A test build never reaches the person's own folders. `humanity_core::storage::test_stand_in_root()`
answers `<temp>/hum_testdata_<pid>` in any build with `cfg(test)` or the core's `test-support` feature
(every workspace test build). `AppConfig::config_path()` (after `HUMANITY_DATA_DIR`),
`storage::os_root()` and everything derived from them (the stores beside config.json, the saves, the
direct messages, the exports, the weather map) land there, and the storage mode is Installed (no
first-boot chooser). `just clean-test-temp` sweeps old ones.

Never point a test at the real folder (`%APPDATA%\HumanityOS`, `~/.config/HumanityOS` and the like),
and give a new store its folder from one of those resolvers, never from `APPDATA` or `HOME` directly:
lib tests once saved over the operator's real config.json and emptied his desktop identity.
`config/stand_in_tests.rs` pins each resolver.

### Nothing stays in the temp folder (BUG-899, 2026-12-31)

Windows reads the temp folder when it loads a profile. On 2026-12-31 it held 1.25 million files of ours, and the operator's PC took
274 seconds to let them in; with most of them gone, 53.

- **A run writes into one folder of its own**, `C:\HumanityScratch\run-<pid>-<time>` (`~/.cache/humanity-scratch` off Windows, or
  where HUMANITY_SCRATCH says), deleted when it ends, also when it fails; one that was killed is deleted by the next run.
  `scripts/lib/scratch.js` makes it and sets `TMP`, `TEMP` and `TMPDIR` to it, so node, Rust's `std::env::temp_dir()`, cargo, a
  browser and the game a rig starts (`spawnGame`) all write there without knowing of it.
- **In a script: `require("./lib/scratch.js").dir()`, never `os.tmpdir()`.** What is kept between runs (a cache) goes into `root()`, beside
  the runs' folders. `scripts/tests/scratch.test.js` refuses a script that asks for the system's own.
- **A command of your own that runs tests**: `node scripts/lib/scratch.js cargo test ...`. `just test-lib`, `just rig-tests`, `just lints` and
  `just verify-relay` do it themselves.
- **The check:** each of those looks at the system's temp folder before and after. On GitHub, where nobody else works, anything new there
  fails the run and is named. On a person's computer it is only said, since older checkouts and other programs write there at the same time.
- **A session's own copies of the repository, pictures and logs** go into a folder with a name of its own beside the runs', and are
  deleted by whoever made them. Never into the temp folder or a scratchpad inside it.

### Lib tests reach this machine only (BUG-526, 2026-12-15)

A lib test opens no connection to any host but 127.0.0.1, ::1 and localhost. Any other is refused at
once, before a name is looked up, with an error that names the address and this rule; look for
"refused: a lib test reaches" in a test's output. Why: a fresh `GuiState` points at the official
server (`OFFICIAL_SERVER`, united-humanity.us), so every test run used to load production.

- **A test that needs an answer** runs a server on 127.0.0.1 (as the relay tests, the updater's
  `test_server` and the http tests do), or seeds the state the answer would fill, as the phone sweep's
  `server_answers` and `seed_files` do. A page in the sweep that asks anything measures the same on
  every computer only if its answer is seeded.
- **Where it is held.** In a `cfg(test)` build every ureq agent the app makes starts from
  `net::http::config()`, whose middleware (`loopback_only`) refuses
  (`a_lib_test_reaches_this_machine_only`). The relay's outbound resolver never asks the system in a
  test (`outbound::system_addresses`; a test gives fixed answers with `OutboundGuard::with_names`), and
  its plain client (`outbound::plain_client`, the relay's `http_client`) resolves only localhost
  (`a_lib_test_looks_up_no_name`).

## Lints

`just lints` (`scripts/run-lints.js`) runs EVERY lint, four at a time, and reports every failure: a red
one no longer hides the ones behind it. Each is compiled once per content (its source, `rustc -V`, the
checkout's path) into `target\lint-cache\`; `--no-cache` compiles them fresh. A warm run is a few
seconds (3.9 s, against 7.4 s cold, on 2026-10-23).

There is no hand-kept list: `--all` discovers every `tests/*.rs`, minus the excludes in
`scripts/test-discovery.json` (each with its reason), and `node scripts/run-lints.js --all --list`
prints the set. Each lint, one line apiece: `docs/contributor/checks-and-lints.md`.

**GitHub runs them all too** (since 2026-12-24): the job "check + lints" of `.github/workflows/verify.yml`
runs the same `node scripts/run-lints.js --all` and every node check of the `lints` recipe, so a red lint on
main turns the check red and a branch checked on GitHub needs no lint run here. Until then a list in the
workflow named 11 of the 52: two landings of 2026-12-22 went by GitHub's green alone, and main's file size
check was red from the first. `scripts/tests/verify-workflow.test.js` fails when a check is added to the recipe
and not to the workflow.

## The warnings ratchet (2026-11-01)

Our crates have **zero** rustc warnings, natively and in the relay build, and a change that adds one
fails. A warning is fixed, never budgeted.

- **The app's own count runs on GitHub (since 2026-12-22).** `scripts/warnings-ratchet.js native` runs
  on a Windows machine on every push (`verify.yml`, job `native-warnings-windows`) and on this PC only
  in `just verify`, before a release; never run it here before a push. Its two compiles of about
  9.5 GB kept every session waiting for memory (operator: "Yeah, let's give that a shot. Might speed
  up dev without problems."). Watch your commit's Verify and fix a red one at once. Windows, not Linux:
  the Linux build warns about code only Windows calls, so a count there would differ from this PC's.
- `scripts/warnings-ratchet.js relay` runs in `just verify` (as `just verify-relay-compiles`), in CI,
  and in `just verify-changed` when the change can alter what rustc says.
- Each runs `cargo check --workspace --lib --bins --tests` for its feature set, with
  `--message-format=json` (not part of cargo's fingerprint, so nothing rebuilds), counts every
  workspace member's warnings once, and compares with `scripts/warnings-budget.json` (0 and 0).
  Warnings in vendor/ and other path packages are printed but not counted. Over the budget fails and
  lists the kinds.
- **It refuses to count through hidden warnings.** Before cargo runs it reads every place cargo takes
  rustc flags from (RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS, CARGO_BUILD_RUSTFLAGS, any
  CARGO_TARGET_<triple>_RUSTFLAGS, `rustflags` in every `.cargo/config(.toml)` from the checkout up and
  in CARGO_HOME), and the crate roots and Cargo.toml for a crate-wide allow. A lint allow (`-A...`,
  `--allow`) or `--cap-lints` in any of them fails the run and says how to fix it. For one command:
  `RUSTFLAGS= just verify` in bash. Why: this PC's user environment had `RUSTFLAGS=-Awarnings` until
  2026-11-01, so every "0 warnings" report proved nothing while 1,071 native and 258 relay warnings
  piled up.

Its own checks: `scripts/tests/warnings-ratchet.test.js` (in `just rig-tests` and in CI).

## The workspace (2026-11-01, the crate split's rungs 1 and 2)

The repo is a Cargo workspace: the root package `humanity-engine` (`src/`: the app, the server mode
and the binary) and the crates cut out of it. The root `Cargo.toml`'s `[workspace] members` is the
list (nine crates beside the root package on 2026-12-22), each has a card in `docs/crates/`, and the
plan is `docs/design/crate-split.md`. What that means for builds and tests:

- **One version, one dependency list.** `[workspace.package]` holds the version every member carries,
  as the file's first `version = ` line; only a release's bump (`scripts/bump-version.js`) writes it.
  `[workspace.dependencies]` holds the version and features of every dependency more than one member
  uses, so no member can turn on a feature the root left off.
- **Every member has a test program of its own** (`humanity_core-<hash>`, `humanity_engine-<hash>` and
  so on). `scripts/lib-tests.js` builds them all in ONE `cargo test --no-run`, runs each with the same
  arguments, adds up the counts, reruns a failure in the program it came from, and fails when a
  member's program was not built.
- **A test's name is its path in its own crate:** the protocol's have no `relay::core::` prefix, the
  ship's no `ship::`, the terrain's no `terrain::`, the simulation's no `systems::` (`machines::`,
  `station::`, `persistence::`, `surface_walk::` and `surface_move::` kept theirs).
- **A member's program starts in that member's folder,** under lib-tests and plain `cargo test` alike,
  with `CARGO_MANIFEST_DIR` naming it. A path relative to the working directory lands in
  `crates/<name>/`, and `"data"` finds nothing there. Name files from `env!("HUMANITY_REPO_ROOT")`,
  `humanity_core::storage::data_dir()` (a test build resolves it to the repo's data/ from any folder)
  or a `test_temp` folder, never from the working directory.
- **The repo root has one name in the source: `env!("HUMANITY_REPO_ROOT")`,** set by each member's
  build script (the root's `build.rs`; `crates/repo_root.rs`, which every crate under `crates/`
  shares). `CARGO_MANIFEST_DIR` is each member's own folder, and a `../` include path is relative to
  its file; `tests/repo_root_lint.rs` (in `just lints` and CI) fails on either. It is not an `[env]`
  entry in `.cargo/config.toml` because every worktree would then read the MAIN checkout's `data/`,
  silently and green. tests/ and examples/ keep `CARGO_MANIFEST_DIR`: they are the root package's own.
- **Test helpers cross a crate's boundary through its `test-support` feature,** which a dependent turns
  on in its `[dev-dependencies]` only (resolver 2 never unifies those into a product build). A crate's
  `#[cfg(test)]` items are never compiled into another crate's tests, so the shared ones sit behind
  that feature: the core's `test_temp`, `test_clock`, `test_log` and `test_gpu`, the `fixtures` module
  beside each shared test module (such as `storage::fixtures` or `farming::fixtures`), and a few
  test-only items such as `ShipStructure::load_and_assemble_shipped`.
- **A command that names no package builds the root package only** (`cargo check --features native`,
  the release builds): it compiles the crates as dependencies but not their tests. The checks name the
  whole workspace: the warnings ratchet, `just clippy`, and `just verify-relay` (`cargo test
  --workspace --features relay --no-default-features --lib`, so each crate's tests without its
  `native` feature).
- **A source scan reads every crate.** A lint or a lib test that walks `src/` alone goes blind to each
  crate the split cuts, silently and green: walk `crates/*/src` too. The source stamp the rigs check
  covers `crates/` already (build.rs `FINGERPRINT_INPUTS`; `scripts/lib/compiled-in.js`).
- **LNK1318 (BUG-174), the linker's limit on a debug file.** Since debug info became line-tables-only
  (2026-10-24) the engine's test program links with its debug file again. Should the link report
  LNK1318, `scripts/lib-tests.js` links that one program without a debug file (`cargo rustc ...
  /DEBUG:NONE`) and says so.

## Rigs wait for memory, not for "no builds"

A rig (a scripted boot of the game) waits for other games and rigs, the operator's programs, the boot
lock and free physical memory (6 GB, `HUMANITY_RIG_MIN_FREE_MB`), not for builds, which on a shared
machine never all leave. Builds are held at below-normal priority by the share guard and, during a
capture, by `holdBuilds`. A run that measures timings waits for builds too: `probe-sweep
--wait-builds` (what `just perf-sweep` runs) and `boot-timing`. Every capture beside a build is still
marked contaminated, so perf-report never grades one.

## Disk

Cargo never deletes an old build, so the "HumanityOS Dev Disk Guard" task does, every hour and
silently. It deletes build output only, never what a running build is using. `just disk-guard` runs it
by hand (`--dry-run` only reports), `just install-disk-guard` installs it, and `just brief`'s DISK row
says when it last ran. `scripts/pc-disk-guard.js` has the detail in its header.

| When | What goes |
|---|---|
| every run | old builds of our crates in every target folder: per unit the newest six stay, and the rest go once nothing wrote them for 12 hours (`PC_DISK_GUARD_STALE_HOURS`). Dependencies are never touched |
| every run | cargo's old layout beside the new one (BUG-582): everything in `deps/`, `.fingerprint/` and the `build/<name>-<16 hex>/` folders that nothing wrote for 7 days (`PC_DISK_GUARD_OLD_LAYOUT_DAYS`), dependencies' files included, which cargo 1.100 never reads |
| every run | a worktree's whole `target/` once nothing in it was written for 48 hours |
| at 75% full | incremental caches nothing wrote for 12 hours, in every target folder |
| at 85% full | the whole main `target/` |

Since cargo 1.100 each build of a unit is one folder, `target/<profile>/build/<package>/<16 hex>/`
(`out/` with the library or program, `fingerprint/` beside it). The profile folder's own files
(`HumanityOS.exe`, its `.pdb`, `libhumanity_engine.rlib`, `humanity_big_part.dll`) are never touched: `scripts/archive-build.js`
and `scripts/check-delivery.js` read `target\release\HumanityOS.exe`. A profile holding only the old
layout is one an older cargo builds in, and is left alone.

**What counts as in use:** a target folder in which cargo holds a build lock, and any folder a running
program names (rustc names its output folder, every library it links and its incremental folder). Those
stay, and the log line ends "in use, left for the next run: ...". Tests:
`scripts/tests/stale-artifacts.test.js` and `scripts/tests/pc-disk-guard.test.js`. What you still clean
up yourself: `docs/ai/orchestrator.md`, section 5.

## Spawning cargo from a test or a script: the proxy, from the repo root (2026-11-09)

Run `cargo` through rustup's proxy with the repo root as the working folder, never the toolchain's own
`cargo.exe` (`option_env!("CARGO")`, `rustup which cargo`). The proxy reads `rust-toolchain.toml` and
passes the pinned toolchain to every compile. The bare `cargo.exe` does not, and cargo compiles a
registry crate from that crate's own folder outside the repo, where rustup falls back to the machine's
default toolchain (1.88 here). The dependencies then come out of one compiler and our crates out of
another: `E0514: found crate serde compiled by an incompatible version of rustc`. Seen when the AI
client tests built the fake engine that way (`src/ai/client_tests.rs`).

## Seeding a fresh worktree (`scripts/seed-target.js`, measured 2026-12-20, BUG-582)

`node scripts/seed-target.js`, in a new worktree before its first build, copies in the dependency
builds cargo will reuse (`--dry-run` says what it would copy). Measured on a busy machine, it saved 656
s of a 2,479 s first build (26%) for 42 s of copying and 5 GB of disk.

- It takes them from the target folder, of the main checkout's and the worktrees', that most recently
  finished a build of our crates with no cargo building in it (`--from` picks another). Recent matters:
  a source last built five days before left 321 of the 738 dependency units to compile.
- It copies only new-layout dependency builds (`build/<package>/<16 hex>/`) that the source's newest
  six builds of each of our units used. It never copies our crates, or the `vendor\` crates and
  anything built on them, whose hashes are each checkout's own.
- It is not a recipe yet, and nothing runs it for a dispatched agent's new worktree. The disk guard
  deletes none of a seed's builds, so they cost their 5 GB until the worktree goes.

## The check against a real browser (`just verify-browser-webrtc`, 2026-11-07)

Every other WebRTC test is the app against the app (str0m against str0m). This one is the desktop app
against a real browser's WebRTC (Chromium), which is what a person on the website meets when they call,
or send a file to, a person on the desktop app.

- **When.** Before a release whose batch changed str0m or anything under it, or the call or file WebRTC
  code (the release skill's checklist names the files). It is not in `just verify`: CI has no browser.
  A FLAKY line from it is a lead about the interop, not noise: look at the first run's output.
- **What runs.** `src/gui/crossing_tests/webrtc_browser.rs`, an `#[ignore]`d lib test, is the judge and
  the desktop side: the app's own `WebrtcManager`, `FileLink`, and Opus encoder and decoder.
  `scripts/browser-webrtc.js` starts a headless Chromium (Chrome, else Edge, `HOS_BROWSER` for another)
  on `scripts/browser-webrtc/harness.html`, which loads the WEBSITE'S own call and file scripts from
  `web/`, unchanged, over stand-ins for the sign-in, the sealed DMs and the rows on screen
  (`stand-ins.js` says why each is fair). Between them runs the relay's own forwarder
  (`call_forwarder::serve`, credentials from its own `CallKeys`), and the test plays the relay's chat
  socket.
- **What it judges.** Two calls, one dialled from each side: the browser's own `getStats` says DTLS is
  connected on a relay-to-relay path with sound arriving, and the desktop decodes sound that is not
  silence. Two files, one each way and back to back: the far end's file has exactly the bytes sent.
- **What it does not cover:** the real relay process (its chat socket, sign-in and reach rules), the
  sealed DMs, voice rooms, the Direct call modes, Firefox and Safari, a real network.
- **The machine rules it keeps.** Every listener is on 127.0.0.1; the browser is headless and hidden,
  with a fake microphone and camera, no sound out and a fresh profile in the run's scratch folder
  (`hum_browser_webrtc_*`), deleted after; every process of it is gone at the end.
- **Red on purpose.** `HOS_BROWSER_WEBRTC_BREAK=fingerprint`, `forwarder`, `hash` or `silence` each
  breaks one thing, and each must fail. The red runs are recorded at the end of the test file.

## sccache, measured 2026-12-20

sccache keeps compiled dependency crates and gives them to the next worktree. **It is off for this
machine, on purpose: measured, it does not pay yet.** The operator, 2026-12-20: "Yeah, let's try it and
see how things go. We'll need to be mindful of caching as that's why we added the no caching setting
when I couldn't test things properly." So it is ready behind an off switch. Turn it on only after one
of the changes under "What would make it pay", measured again. The full measurements, sccache's known
problems with their issue numbers, and what we do about each are in
`docs/history/gotcha-incidents.md`, "sccache, as measured on 2026-12-20".

```bash
just build-slot --sccache                        # on for the machine (in C:\Humanity)
node scripts/build-slot.js install --no-sccache  # off for the machine
HUMANITY_NO_SCCACHE=1 cargo ...                  # off for one command (or HUMANITY_NO_REUSE=1)
just sccache-status                              # on or off, the switches, cache size vs cap, the counts (and whether a server runs)
sccache --zero-stats                             # zero the counts (sccache --show-stats reads them)
just sccache-clear                               # stop the server (waits for its port to close), empty the cache folder
just sccache-measure                             # the three builds below, again (about 30 minutes)
```

**How it is wired.** Never as `rustc-wrapper = "sccache"`: beside the slot, cargo 1.88 then fails
before compiling anything, and newer cargo gets through only by an accident of sccache's parsing.
`just build-slot --sccache` builds a wrapper of our own, `scripts/build-slot/hos-sccache.rs`, into
`C:\Humanity\.cargo\hos-sccache.exe`, names it in the slot's config, and keeps the choice in
`hos-build-slot.json`. The wrapper decides for each compile:

- **Our crates are never cached**, in any profile: the no-caches rule keeps every byte of HumanityOS
  compiled from its source.
- `HUMANITY_NO_REUSE=1` (the app's "turn off all reuse" switch), `HUMANITY_NO_SCCACHE=1` or
  `CARGO_INCREMENTAL=1`: no sccache for that command. Setting either of the first two rebuilds nothing.
- Otherwise `sccache rustc ...` in client-side mode (`SCCACHE_CLIENT_SIDE=1`,
  `SCCACHE_IGNORE_SERVER_IO_ERROR=1`), so the share guard still holds the compile and a server that
  dies mid-compile means a local compile. No sccache on PATH: the compile runs without it.
- C and C++ compiles stay out, because the cc crate reuses the wrapper only when it is named `sccache`.

**The numbers** for a fresh worktree's cold build (one run each on a busy machine, so a difference
under about 20% is noise): 446 s without sccache, 809 s with an empty cache, 491 s with a warm one
(445 hits, 115 misses). The longest step is aws-lc-sys's C build, 202 to 207 s in every run, which
sccache never sees and rustls and all after it wait for. The misses fall on the path after it: a proc
macro is never cached and its DLL differs in every target folder, so every crate built on one misses.

**What would make it pay**, each measured again with `just sccache-measure` before turning it on:

1. **A newer sccache.** 0.22's `SCCACHE_CACHE_PROC_MACROS=1` caches proc macros, and 0.21's
   `SCCACHE_BASEDIRS` takes the target folder out of `OUT_DIR`. An update is a download, so it is asked
   first. The ceiling is near 300 s instead of 446 s.
2. **The aws-lc-sys C build cached or avoided**, the bigger lever (46% of a cold build's wall). Caching
   it brings sccache's stale-object bugs into C compiles, so it is its own decision; aws-lc-rs itself
   stays (the hybrid post-quantum key exchange, `docs/reference/cryptography.md`).

**Open before sccache is turned on: a server that starts slowly fails the compile.** A dependency
compile that finds no server starts one and waits 10 s for it; past that sccache exits 2 ("Timed out
waiting for server startup") and the build fails. Closing it takes `server_startup_timeout_ms` in
`%APPDATA%\Mozilla\sccache\config\config` (the rig test gives its server 120000), or hos-sccache
running rustc itself, and saying so, when sccache stops on a server error before the compile started.

Three things to know when you use it:

- **Zero counts can mean no server (BUG-592).** With no server running, `sccache --show-stats` prints
  all zeros and exits 0, and a server stops by itself after 600 s with no request
  (`SCCACHE_IDLE_TIMEOUT`), which happens mid-build while our crates compile. `just sccache-status` says
  when none runs.
- **Name a target with `--target-dir`, never `CARGO_TARGET_DIR`:** sccache hashes every `CARGO_*`
  variable, so two builds that name different folders that way never share a hit.
- **The versions here:** sccache 0.18.0 (`cargo +1.99.1 install sccache --locked`; it needs Rust 1.91 or
  newer), with a 30 GiB cap in the config file above. A checkout whose `build-slot.js` predates sccache,
  rebuilding a stale slot, rewrites the config without the line: sccache goes off, the safe way.

## Measured 2026-10-24, and since: where the build time goes

All on a quiet machine with about 23 GB of RAM free, unless said. The tables and the reasons are in the
history file, and for the crate split in [crate-split.md](../design/crate-split.md).

| Question | Answer | Decision |
|---|---|---|
| Lean debug info (line tables for our crates, none for dependencies) | a one-line edit's lib-test build: 81 s and 13.3 GB before, 56 s and 10.1 GB after; cold 522 s, then 431 s | adopted (41e1e8b3f) |
| rust-lld in place of link.exe | the link takes 2.97 s against 4.91 s, about 2% of a build | rejected: under the 5% bar, and it would mean trusting another linker for the release exe |
| One relay check in place of two | 21 s against 50 s after a touch, 82 s against 372 s warm, and it catches both failures the pair caught | adopted: `just verify-relay-compiles` |
| Where one cold compile of our crate goes (241 s) | type checking 46 s and borrow checking 50 s, single-threaded; code generation 105 s; linking 5 s | led to the crate split |
| The crate split's rung 1 (2026-11-01) | no change worth the name: a one-line edit is 18 s of `cargo check` before and after | |
| Its rung 2 (2026-11-02; 17 to 22 GB of RAM free) | a one-line edit: 14 s of `cargo check` in place of 18 s, 42 s of the test build in place of 55 s | |

**To measure again,** on a quiet machine, reporting the load beside every number (the scripts log it;
beside other builds a timing measures the paging):

```bash
node scripts/build-ab/ab-debug.js a     # debug info as Cargo.toml has it: cold + incremental
node scripts/build-ab/ab-debug.js b     # line-tables-only, none for dependencies (Cargo.toml has had this since 2026-10-24)
node scripts/build-ab/linker-ab.js b    # rust-lld against link.exe; BUG-174's PDB question
node scripts/build-ab/time-passes.js b  # analysis against code generation, one cold compile
node scripts/build-ab/relay-gate.js     # one `cargo check --tests` against verify's old relay pair
node scripts/build-ab/seed-ab.js        # a fresh checkout seeded from a warm target, first build
node scripts/build-ab/split-measure.js <label> <core file> <engine file>   # a crate-split rung, on main and on the branch
```
