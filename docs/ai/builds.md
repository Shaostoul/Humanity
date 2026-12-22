# Building and testing on the shared PC

**Who reads this:** every agent that compiles the crate, runs its tests or runs `just lints`
and `just verify` on the operator's PC. It says what the build tooling does on its own, so you
do not write a waiter of your own, rerun a suite for nothing, or fight another session for
memory. Written 2026-10-23 from the build-speed review (operator: "Less waste = more
productivity").

## The machine

One PC: 32 GB of physical memory, 6 cores, a 100 GB page file since 2026-10-23 (commit limit
about 132 GB; it was 8 GB before, and out-of-memory kills were seen 13, 11 and 21 times on
2026-10-20, 21 and 22). Several sessions build on it at once, each in its own worktree. One
compile of our crate (`humanity_engine`, about 600k lines in one crate) peaks near 10 GB of
private memory. Memory, not CPU, is what runs out: with the bigger page file a crowd of compiles
no longer dies, it pages, and then every one of them crawls and so does the operator's PC. On
2026-10-23 at 11:58 there were 80 cargo and rustc processes and 690 MB of free physical memory.

## Before a push: `just verify-changed` (2026-12-20)

The operator's decision of 2026-12-20 ("Yeah, let's try it and see how things go"): before a push,
run only what the change can break. Six or seven sessions each ran `just verify` before every push,
up to 40 minutes, most of it waiting in the build slot for memory, re-running tests of code the
change never touched; GitHub's Verify (`.github/workflows/verify.yml`) already runs every member's
lib tests on every push (about 13 minutes, on Linux) besides check and lints, and a release runs
`just verify` whole.

`just verify-changed` (`scripts/verify-changed.js`) measures the change against the merge base
with `origin/main` (commits not on main, staged, unstaged, deleted and untracked files; a stale
`origin/main` only makes the list longer; in the shared checkout it includes other sessions'
uncommitted files, as cargo compiles them too), prints in one block what it will run and which
changed paths triggered each, then runs it:

| Runs | When | Why that trigger |
|---|---|---|
| unreferenced-pub ratchet, doc paths, doc links, the page list, the website's example of the game, the BIP39 lists, the headless walk's route, `just lints` | always | seconds of node; CI's check + lints job runs them |
| warnings ratchet `native` and `relay` | a `.rs` file, a manifest, `Cargo.lock`, the toolchain, `.cargo/`, `vendor/` or the ratchet changed, or any path is gone | CI deploys the relay build. Nothing else can add a warning, and a deleted file may be one a source embeds. Until 2026-12-21 they ran on every push, and a docs push stood 50 minutes in the build slot for them |
| `scripts/lib-tests.js --crate <m>...` | a member's files changed: that member and every member depending on it (normal, build or dev), from `cargo metadata` | `src/` alone runs the engine's; `crates/humanity-ship/` runs the ship's, the simulation's and the engine's |
| `scripts/lib-tests.js --crate <m>...` | a `data/` file changed (not `data/library/`) that a member's source names, or whose folder it reads whole: that member and its dependents, as above | a data file is code for every test that reads it (below) |
| `scripts/lib-tests.js` (a full run) | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `vendor/`, `crates/repo_root.rs`, or anything that reaches every member | refused on a tree that already passed, recorded when it passes |
| `just validate-data` | `data/` | the loaders and the shipped-data tests |
| `just rig-tests` | `web/` or `scripts/`, or a `data/` file a script under `scripts/` names or whose folder it reads whole (the same search, below) | the website's checks and the scripts' own tests; GitHub's Verify runs them on every push |
| `vote-kat`, `mod-kat`, `pq-kat` | a file one KAT reads | each KAT script's `join(REPO, ...)` paths and the Rust goldens its text cites, followed through relative imports, so a new input needs no edit here |
| `check-library-fresh` | a document `data/library/catalog.json` lists, `data/library/`, or the build script | a stale shipped copy turns CI red |

The node steps run first, all of them; the cargo steps after, and once one fails the rest are
skipped with a line saying so (the same compile error again would only cost another wait in the
slot). Exit 1 when anything failed. `--plan` prints the plan and runs nothing; `--paths <p>...` plans
for given paths ("what would a change to X run?"); `--base <ref>` measures against another ref.

**A data file is code for every test that reads it (2026-12-20).** On 2026-12-20 06c75e6b4 gave
`data/machines/home_cell.ron` a Food loop, and the engine's `where_you_live_in_words`, which loads
that file and asserted it had none, went red on GitHub's Verify; the plan for a `data/` path had
been validate-data and no lib tests. Now each changed `data/` file (except `data/library/`, which
has the Library check) brings in the members whose sources name it, searched in what their lib
tests compile (each member's `src/`, its `*_tests.rs` files included, and its `build.rs`; never the
root's `tests/`, whose std-only lints `just lints` runs on every change), and their dependents:

- **By its file name**, anywhere: a string, a comment (tests here cite their data in comments), an
  `include_str!`. `"home_cell.ron"`, `machines/home_cell.ron` and `/data/machines/home_cell.ron` name
  it; `my_home_cell.ron` and `home_cell.ron.orig` do not. Case counts (CI runs on Linux).
- **By its folder**, for loaders that read a folder whole or a file in it by a computed name. In any
  source file: `data/<folder>/{...}`, `"<folder>/{...}"`, or `.join("<folder>").join(<not a
  string>)`. In a source file that scans folders (`read_dir`, `WalkDir`, `glob`): `data/<folder>`
  anywhere, a path string naming the folder or its tail (`"music/genres"`, `"ship/orders"`), or the
  folder as one word used as a path piece: `.join("genres")`, a `const ..: &str = "homes"`, or an
  element of a list it walks (`for d in ["moods", "genres"]`).
- **Not**: a parent folder (`"music"` named in a scanning file does not reach every sample under
  `data/music/samples/`), or a folder word elsewhere. Measured that day, one-word strings in
  scanning files were mostly JSON keys, role names and page ids (`"server"`, `"items"`, `"admin"`),
  and a folder word in a file that scans nothing (`"wallet"`, `"site"`) was a page name.

The node rig tests read data too, and GitHub's Verify runs them on every push (its tooling job runs
`just rig-tests`; its check job runs `help-topics.test.js` and `game-example.test.js` over
`data/help/topics.json` and `data/game_example.json`). So the same search runs over every
`.js`, `.mjs` and `.cjs` file under `scripts/` (not `node_modules`, and not
`verify-changed.js` itself, whose comments cite data paths as examples and which reads none of
them), with `path.join(ROOT, 'data', '<folder>')` counting as `data/<folder>` in a file that calls
`readdir`; a hit runs `just rig-tests`. All of `scripts/`, not only what a test loads: a test
that spawns a script by its path is no import to follow, and a script too many costs one rig-tests
run where a script too few costs a red Verify. Measured that day: 648 of the 1,373 data files run
the rig tests (189 of them fonts, which `scripts/fonts-script-table.js` reads whole), and only 17
of those run no lib tests.

The plan prints why, one member a line: `humanity-engine <- data/machines/home_cell.ron (named in
src/engine/crossing_tests/farming_life_support.rs and 10 more files)`, or `(its folder, read whole,
named in ...)`. The search is one plain read of the members' sources and the scripts in node, only
when a `data/` path changed: a data-only plan took 0.7 to 1.2 s against 0.2 s before. What it means in practice,
measured over the 1,373 shipped data files outside `data/library/` and the workspace's 10 members:
468 bring in no lib tests (most are music samples nothing names; the rest data nothing reads), 382
the engine's alone, 240 the engine's and one crate's, 46 three or four members', and 237 eight or
more (a file the core embeds or names reaches the core and its seven dependents).
`data/i18n/en.json` reaches 9 members and `data/gui/theme.ron` 8, because their tests read them.

Its own test, `scripts/tests/verify-changed.test.js` (in `just rig-tests`), feeds it path lists, a
workspace in `cargo metadata`'s shape, and for the data rule a small workspace on disk whose sources
name data the way the real loaders do; seen red with the dependents' closure taken out, with
`Cargo.lock` dropped from the every-member list, with the KAT scripts' paths unread, against the
plan before the data rule (and the "brings in nobody" cases with the rule broken four ways on
purpose: `data/library/` not excluded, names matched as substrings, folder words counted in a file
that scans nothing, a parent folder's read counted), and with a step naming a script that is not
there (the website's example script was renamed the day the recipe landed, and every run failed
that step until this check).

What it does not cover: a `data/` file a lib test reaches without its source naming the file or its
folder (through another data file that names it, such as a sample an instrument file lists, or a
folder-scan helper called from a source file that does not scan), a `data/` file only `web/` code
names that a rig test loads (`web/` is not searched), the boot (`just verify-runtime` for
renderer, shader or startup work), the relay battery (`just verify-relay` after `src/relay/` work).
So after the push watch the commit's Verify (`just ci`) and fix a red one at once. `just verify` is
unchanged: the whole battery, which the release runs.

### When the build line is long: the same checks on GitHub (2026-12-22)

The engine's lib-test compile needs about 20 GB, so only one runs on this PC at a time, and on
2026-12-22 four sessions stood in line for it. GitHub's Verify runs the full suite on any branch, in
about 22 minutes, without the line:

1. Merge `origin/main` into your branch and commit.
2. `git push origin HEAD:refs/heads/claude/<your lane>-check`
3. `gh workflow run verify.yml --ref claude/<your lane>-check`, then `gh run watch <id>` in the
   background.
4. Green on that exact commit stands in for the local compiled tests and the lints. Push the same
   commit to main, then delete the check branch (`git push origin --delete claude/<your lane>-check`).

If main moved meanwhile in code or data you also touch, merge and check again; if not, merge, run the
quick node checks and push. Two limits:

- **It runs on Linux.** Run here whatever only Windows can show: Windows-only code, pictures that need
  the GPU, game boots.
- **The repo is public, branches included.** Never push a branch that spells out a security hole still
  open on the live servers; test that one here.

## BUG numbers are given at the push, not at the start (2026-12-20)

<!-- bug-numbers:off (this passage explains the placeholder; scripts/bug-numbers.js leaves it alone) -->
Seven parallel sessions each took "the next free BUG number" from main when they started a fix and
landed hours later: in one afternoon BUG-570 was claimed twice, 571 three times and 578 twice, and
the orchestrator handed numbers out by message. Now nobody takes a number while working:

- **While you work**, a new bug is `BUG-NEW` (a second in the same change `BUG-NEW-2`, then
  `BUG-NEW-3`) everywhere the number goes: its entry's heading `## BUG-NEW: <what broke>` in
  `docs/BUGS.md` (required: exactly one entry per placeholder), comments, test doc strings, other
  docs and the commit message. In names, `BUG_NEW` and `bug_new`. The rules are at the top of
  `docs/BUGS.md`.
- **At the push**, `scripts/bug-numbers.js` fetches main, reads its highest `## BUG-N`, and gives the
  placeholders the next numbers in the commits about to be pushed (`origin/main..HEAD`), in the files
  they change and in their messages, printing `BUG-NEW -> BUG-582`. `just ship` runs it between its
  commit and its push. **Before any `git push` by hand, run `just bug-numbers`** (`--dry-run` shows
  what it would assign).
- **In this shared checkout** it never rewrites the working tree or the index from the new commit:
  it applies the change to them as a patch, so another session's uncommitted edits, its own
  placeholder entry beside yours included, stay as they were. If another session's edit sits on a
  line to be numbered, it changes nothing and names the file.
- **A push refused because main moved**: bring your commit onto main, then `just bug-numbers`
  again. A heading you added whose number main took meanwhile moves to the next free one, on your
  own lines only; main's entry and every line main had stay.
- **Merges**: an agent's branch and a cloud pull request keep their placeholders until the merge;
  the orchestrator numbers each merge before merging the next (two changes that each wrote
  `BUG-NEW` are two bugs; the script refuses two merged changes that bring placeholders in one run).
- **A `git push` by hand from a Claude session** gets a warning first (`scripts/hook-push-guard.js`,
  the PreToolUse hook on `git push`) when the commits it sends to main still hold a placeholder.
- **The guard**: `node scripts/bug-numbers.js --check` (in `just lints`, so in every
  `just verify-changed`, and in GitHub's Verify) fails when main holds a placeholder (on this PC
  `origin/main` as last fetched; on GitHub the pushed commit; a pull request may carry them) or
  when `docs/BUGS.md` heads two entries with one number. Your own unpushed placeholders never
  fail it.

Tested by `scripts/tests/bug-numbers.test.js` (in `just rig-tests`) on throwaway repositories with
a fake origin, each guard seen red by breaking it in a copy (its header lists them).
<!-- bug-numbers:on -->

## The build slot: compiles of our crate take turns for memory

`just build-slot` (in the main checkout, once per machine, and again after its source changes)
builds `scripts/build-slot/hos-build-slot.rs` into `C:\Humanity\.cargo\hos-build-slot.exe` and
writes the machine-local `C:\Humanity\.cargo\config.toml` that makes cargo run every compile of
the workspace's own units through it (`[build] rustc-workspace-wrapper`). Cargo finds that file
from the main checkout and from every worktree under it. Both files are gitignored on purpose: a
checked-in relative path would point each worktree at a wrapper of its own, and Linux CI and the
servers have none.

For each compile of our crate (the 700 dependency crates are not gated) it:

- **waits** until free physical memory (and, second, free commit memory) has room for the
  compile's expected peak plus 2 GB, counting what compiles already running may still grow by
  and what compiles waiting longer need. First come, first served; a small compile passes a big
  one when both fit, or while a big one runs (below). It says so on the build's output, with the numbers and what is
  running, and gives up waiting after 60 minutes (compiling anyway, loudly).
- **never waits on room only the head of the line could free** (2026-11-14). With NONE of our
  compiles running, the first compile in line that fits on its own with half the margin starts.
  Usually that is the head: nothing of ours can grow beside it, since everyone behind waits for
  it. When even that leaves no room for the head (the rest of the machine holds the memory), the
  first compile behind it that fits goes instead, one at a time, and the head is first again the
  moment it finishes. Before this, a 14.4 GB lib-test needing 16.4 GB with 16.3 GB free and
  nothing compiling held 14 compiles behind it for 17 minutes, and then peaked at 10.7 GB. The
  rule is `decide()` in the wrapper's source; its tests simulate the line, red on the old rule.
  `just build-slot-status` lists the line in order with what the rule says to each.
- **lets a small compile pass while a big one runs** (2026-12-21). A compile that needs at most 3 GB
  (`HOS_BUILD_SLOT_SMALL_MB`) starts when it fits, with the full margin, beside what the running one
  may still grow by, ahead of bigger ones that wait for that one to end. It never goes ahead of one
  that could start that moment. Once the big one ends no small one passes, so the next big one waits
  at most for the small ones already compiling. Before this, one 9 GB release compile ran with 11 GB
  free while 17 compiles of 1.5 GB (10 to 60 s each) stood behind a 9.5 GB one that could not start
  before it ended, and nothing landed for two hours.
- **stops waiting for room the machine never has** (2026-12-08). A head that cannot fit even
  with none of ours running starts once it has waited 10 minutes (`HOS_BUILD_SLOT_IDLE_WAIT_MIN`),
  at the next moment none of ours runs, and nobody behind it is passed ahead of it after that.
  Before this, the engine's lib-test expected 18.1 GB (its largest of ten, 16.9 GB, plus 10%)
  while this PC never had more than 17.2 GB free, so every lib-test waited the full 60-minute
  ceiling, and agents switched the slot off to get past it. Waiting longer frees nothing of
  ours; the out-of-memory retry stays the net.
- **retries** a compile that died of memory (exit 0xC0000409, "memory allocation of N bytes
  failed", "LLVM ERROR: out of memory", Win32 error 1455, E0786), up to three attempts, asking
  for more room each time. The dead attempt's error lines are not passed to cargo, so a compile
  that succeeded on its second try shows no errors. Every retry is a line in
  `%LOCALAPPDATA%\HumanityOS\build-slot\oom-retries.txt`.
- **learns** each kind of compile's peaks (the whole process tree, the linker included) and its
  CPU seconds, in `peaks.txt` beside it: the commit peak (from a Windows job object), checked
  against free commit memory, and since 2026-11-14 the working-set peak (each process of the
  tree's own peak, summed), checked against free physical memory. Before, the commit peak was
  the physical need too, and a compile commits about a fifth more than it ever holds in RAM: the
  deadlocked lib-test's 14.4 GB was 13.4 GB of commit plus 10%, where its working set had peaked
  at 11.4 GB (12.2 GB with the 10%). Each need is the largest of the kind's last ten plus 10%,
  so one full compile among incremental ones sets it (a lib-test is 13.3 GB full, 10.7 GB
  incremental); the physical need is never below 3/4 of the commit need.

What you do with it:

```bash
just build-slot-status            # who is compiling, who waits, the memory, the learned peaks
HUMANITY_BUILD_SLOT=off cargo ... # skip the wait for one command (you then compete for memory)
just build-slot-check             # exit 1, naming the fix, if the wrapper is missing or stale
```

Never delete the config to get around it: cargo hashes the wrapper into our crate's artifacts,
so every checkout would rebuild the crate whole. If cargo ever says it "could not execute
process ...hos-build-slot.exe", the wrapper is missing: `just build-slot` in `C:\Humanity`.
`scripts/lib-tests.js` and `just verify` rebuild a missing or stale wrapper on their own.

**A compile "running" for hours at 0 MB is a dead entry (seen 2026-12-14).** The slot takes a
process it may not open for alive, so when Windows hands a dead compile's process number to a
service (pid 17792 became `RzChromaStreamServer.exe`), its `held-<pid>.txt` holds the line: for
30 hours the engine's lib-test never saw "none of ours running" and every compile behind it
waited the 60-minute ceiling, about an hour per cargo step for three agents. Check with
`tasklist //FI "PID eq <pid>"`: if that number now names another program, delete that one file
in `%LOCALAPPDATA%\HumanityOS\build-slot\`, which is what the slot does itself for a process it
can see is gone. The lasting fix (a process we may not open is not one of our compiles) is open
work.

**A compile waiting in the slot holds one of its cargo's four jobs (seen 2026-12-20).** Cargo
counts the wrapper as a running compile, so while our compiles wait, that build's dependency
compiles stop too. A cold build of the workspace's lib tests compiled 453 dependencies in 4.7
minutes, then sat 26 minutes and more with nothing compiling: its four jobs were four small compiles
of ours (three of the crates' shared build script and one of `humanity_core`, 1.5 GB each) waiting
with 10.7 GB free, behind three other sessions' lib tests that each needed 20.1 GB, which a small
compile could then pass only when both fit. Since 2026-12-21 it also passes while a big one runs
(above). Still open: with none of ours running and a head that never fits, the small ones go one at a
time until the head is overdue.

**Off Windows (2026-11-20).** On Linux the same rule runs from /proc: free physical memory is
`MemAvailable`; free commit is `CommitLimit - Committed_AS` only when the kernel enforces commit
(`vm.overcommit_memory` = 2), otherwise `MemAvailable` plus free swap, because under the default
heuristic `Committed_AS` routinely passes the limit and would hold every compile; start times come
from `/proc/<pid>/stat` and a compile's tree is walked every 200 ms. macOS has no gate yet and every
compile there says so. The wrapper's header has the detail; docs/design/cross-platform-dev.md the plan.

## Filtering cargo's output: by the message, never by a path (2026-12-10)

On Windows cargo and rustc print paths with BACKSLASHES (`src\gui\pages\stuff.rs:289:5: error[E0308]`),
so a filter like `grep -E "^(src|crates)/.*error"` matches nothing and a build with errors looks
clean (2026-12-10: six type errors hidden, a second ten-minute compile to find them; it had happened
before). Filter on the message: `grep -E "error|warning|Finished|could not compile"`, so the last line
also proves the filter saw the end; to match a path, accept both separators (`src[/\\]`). Never take
an empty filtered result as a pass without that final line or the exit code. The tool guard
(`scripts/hooks/tool-guard.js`, rule 5) refuses, on Windows, a grep or rg of cargo's or a just
recipe's output for a forward-slash source path that does not also take a backslash. Only a
filter in the same pipeline counts: a grep after `;`, `&&`, `||` or a new line reads its own file
and is allowed (a false refusal of the same day, fixed with its test cases).

## Tests: never rerun a pass, and a flake costs one test, not the suite

`just test-lib` (scripts/lib-tests.js) and `just verify` apply the policy CLAUDE.md asks for.
Since 2026-12-12 CI runs the same script on every push, on Linux (`.github/workflows/verify.yml`,
job `native-tests-linux`, with `--force`): the build peaks at 11.8 GB of the runner's 16 GB, and
the tests take about 13 minutes. The runner has no CJK font, on purpose: the app ships its own
(`data/fonts/noto-cjk/`, since 2026-12-13), so the tests that draw Chinese, Japanese and Korean
prove the bundled one. Its first run found 16 tests that failed
only on Linux: a path joined as one piece where Windows writes `\`, a program named with `.exe`,
an error Linux names differently (NotADirectory where Windows says NotFound). Write a test so it
passes on both.

The policy:

- A FULL run that passes is recorded against the identity of the whole checkout (the commit's
  tree, every changed or untracked file's content, `rustc -V`, the features). A full run asked
  for on the same identity is refused, exit 0, naming when it passed. `--force` runs it anyway.
  A run with a filter is never refused.
- One character per test on the screen (the script turns the test program's line per test into
  its mark, so it knows which tests finished); `--verbose` gives every line.
- One to five failures are each run again, alone, by exact name. One that passes alone is
  reported FLAKY (a banner), written to `data/coordination/flaky-tests.jsonl` with its first
  failure's message, and does not fail the run. One that fails again is a REAL FAILURE. More
  than five failures are not timing, and none is rerun.
- **"Passed alone" is proven, not assumed (2026-11-21).** On 2026-11-20 a deterministic failure (a
  `{name}` placeholder in `data/i18n/en.json`, `every_placeholder_is_double_braced`) was logged
  FLAKY and the run exited 0: the word was corrected while the suite was still running, and the
  rerun read the corrected file. Now a FLAKY verdict needs the rerun's output to name that test ok
  with exactly one pass, AND the checkout (the same identity as the pass record) and the failed
  test program (size and time: another cargo command can relink it) unchanged since the run began.
  Otherwise it is **NOT PROVEN A FLAKE**: the run fails, the banner lists what changed, and no
  ledger line is written. Ledger lines written since carry `same_inputs: true`; older lines were
  never checked, so an old line is weaker evidence. So: do not edit files a running suite reads
  (`data/`, `tests/`, `scripts/`, `web/`, `docs/`) and expect its flake verdicts to hold; if you
  fixed something mid-run, the run will say so and fail, and that is correct.
- **A run where no test ran is not a pass (2026-11-21).** `just test-lib "a|b"` used to run nothing
  and exit 0. A filter is a plain piece of a name (no `|`, no wildcard; several filters are several
  words: `just test-lib net::webrtc kdf::`), and a run in which no test ran fails with NOTHING RAN,
  saying whether nothing matched or every match is `#[ignore]`d (add `--ignored`). `--list` is not
  a run. A full pass is also recorded only if the checkout did not change while it ran.
- A FLAKY line is a lead, not a verdict: "passes alone" is also how a bug that shows only under
  load looks. Of the four tests that failed under load on 2026-10-21, three waited on the clock
  and one was BUG-201, the file link losing datagrams on a loaded machine. A test that comes
  back to the ledger gets its cause found (run it many times beside a busy machine, before and
  after); the fix is a test that waits for the event it means, never a longer timeout.
- **The causes the 2026-11-15 sweep found, so the next timing test is written right:**
  - A wait ends by TIME, never by a count of turns or frames: the web tests' `settle()` gave up
    after 5000 idle turns, about 27 ms, less than one WebCrypto call takes on a busy machine
    (`choice-web.test.js`).
  - A budget against a baseline measures the two through the same moments, TAKING TURNS (since
    2026-11-21 the baseline is timed among the subject's own blocks), and takes each block's fastest
    of several renders where the work is deterministic
    (`crates/humanity-music/src/tests_cost.rs`); a baseline read before or after judges the load.
    Where two paths respond to load differently (reading freshly written rings against reading
    straight through), even that moves the ratio: the suite keeps a loose bound and the fine one
    runs on a quiet machine (`just music-quiet-budgets`, `#[ignore]`d `quiet_*` tests).
  - A count read the moment a reply arrives races the thread that adds to it: wait for the count
    (`net_live.rs`). A clock the code owns is frozen for the test (`DmRateLimits::freeze`).
  - A watcher that POLLS misses whatever lives shorter than its interval: the build slot's tree
    watch listed the job's processes every 200 ms and a tiny bin's link fell between two listings
    (its ledger line read rustc's own working set). It now waits on the job's notices and opens each
    process as it joins (`TreeWatch` in `scripts/build-slot/hos-build-slot.rs`), and its test
    stretches the listing to 10 minutes so only the event can pass it.
  - A fixed budget with no baseline is a load test: the per-voice and bass toolkit budgets measure
    beside a baseline the same way (`tests_cost::voice_blocks`).
  - A slowdown that lasts the whole run is neither an interruption nor a slower program (2026-11-21):
    another program on the core's other hyperthread, its cache and its memory made the music's
    calm score 1.5 to 1.85 times slower while its thread ran the whole time, so the thread's own CPU
    time read the same as the wall clock and a minimum of several renders kept it. A time budget
    divides by a YARDSTICK timed among the subject's own blocks: fixed arithmetic that shares no code
    with what is judged (a baseline made of the judged code slows with it and hides a regression),
    whose slowdown under every load measured is at least the subject's, never divided by less than 1
    so a quiet machine holds the figure exactly (`tests_cost::Timed::cost`). Prove it both ways: busy
    threads on every logical processor beside the gate must not fail it, and a spin of known cost
    planted in the measured path must.
  - A hang guard is sized for a machine whose every core is busy: Windows lets a starved
    below-normal thread wait about four seconds before it boosts it.
  - A value held for the whole process (a static) that one test switches is never read by a test
    running beside it (2026-12-19): the thread-preview test compared two reads of the phone preview
    its neighbour turned on and off (BUG-560), and a voice message's recorder was refused while the
    voice session's test held a session (BUG-562). The reader keeps a value of its own thread
    (`device::set_phone_preview_here`), or the two take a turn (`net::voice::TEST_SESSION_TURN`).
    Prove it with a stand-in neighbour that switches the value without pause: the old test failed
    1,499 times in 2,000.
  - The app's own limits are not shortened "for tests" (2026-12-19, BUG-561): the updater's read
    limit was 400 ms under test so one silent-server test ended quickly, and every updater test's
    local server, itself a below-normal thread, then had 400 ms to answer on a busy machine. The
    tests keep the app's limit; the one test about silence gives its own agent a short one.
  - A test that only fails under load can be a real defect only load shows: "pictures from ffmpeg:
    0" was the player's clock running while a starved ffmpeg started, so a short clip wrapped
    before its first picture forever; the player now waits for a stream's first picture
    (`VideoPlayer::hold_for_first_picture`), pinned without load by a test that slows ffmpeg's
    start on purpose (`a_slow_ffmpeg_start_skips_no_picture`).
- `--run-timeout-min N` limits the test RUN, not the build before it or a wait in the slot.
- **A run that prints nothing for 15 minutes is stopped and fails** (`--stall-min N`, 0 = never),
  naming the tests that were in flight. On 2026-11-01 the full run froze at 3,852 of 5,584 for two
  hours, burning CPU, without one "has been running for over 60 seconds" line. The silence is
  libtest's own: its main loop joins each finished test's thread BEFORE printing that test's
  result, and its 60-second warnings come from the same loop, so a thread that reports and then
  cannot exit stops every line after it (scripts/tests/fixtures/lib-tests/tiny_suite.rs makes
  that hang on purpose; plain libtest stays silent past 60 s). libtest starts tests in name order,
  so the suspects are the first unfinished ones, at most one per test thread. Run with
  `--test-threads 1`, libtest writes each name as its test STARTS, so a run that stops on a
  half-written `test x ... ` names the test that was running, said first on its own line; with
  more threads it writes a name only once its test has ended, so a half line there is a finished
  test cut off mid-print and is never named a suspect.
- **The report reads each of the program's two streams on its own (2026-11-21).** libtest writes a
  result line to stdout in two writes (the name, then the result) and the GPU watchdog writes to
  stderr from its own thread, so read as one text a watchdog line could land inside libtest's
  line: under load the report repeated `test ignored_unless_asked ... GPU TEST STILL RUNNING: ...`
  as one line, and the policy test that wants the watchdog line on a line of its own failed only
  when the machine was busy. libtest's report (results, failures, the summary, a rerun's proof) is
  read from stdout, the watchdog's lines from stderr, each repeated on a line of its own; the saved
  `.log` keeps both as they arrived, which is what the screen showed (`scripts/lib/test-output.js`).
- **Before a stalled (or timed-out) program is stopped, every thread's stack is dumped**
  (2026-11-14): `target/lib-tests/hang-<time>-<program>.stacks.txt`, beside `.log`, the run's
  output up to then, and the report prints the frames of each thread named after a test (libtest
  names them so): which test is stuck, and where. The dumper is
  `scripts/stackdump/hos-stackdump.rs` (std-only Rust, dbghelp's StackWalk64 over each thread,
  each suspended only for its walk), built by `scripts/lib/stack-dump.js` into
  `target/test-cache` like the lints. It runs itself below normal priority and takes symbols only
  from the program's own folder (never a symbol server). Use it by hand on any frozen program:
  `node -e "console.log(require('./scripts/lib/stack-dump.js').dumpStacks(<pid>, 'stacks.txt'))"`.
- **Beside the operator's GPU game, the tests that open a GPU device stand down.** That freeze
  was beside helldivers2.exe, at the tests that open a real device (renderer::scene_target's
  round trips run in every full run), and the same run passed in 232 s once the game closed.
  Before a run, scripts/lib-tests.js asks scripts/lib/machine-guard.js which of his GPU-heavy
  programs run (scripts/lib/operator-apps.json, or his own HumanityOS); when one does, every test
  that would open a device asks `humanity_core::test_gpu::may_use()` (crates/humanity-core/src/test_gpu.rs) first and returns
  early, and the script names them in a GPU TESTS NOT RUN banner (libtest counts them as passed).
  The pass is recorded without them: the next full run on the same tree, once the game has
  closed, runs just those and then records the full pass. `--gpu-anyway` runs them beside it
  (they may hang the run). A renderer change verified beside his game is not verified on the GPU
  until that follow-up run: say so.
- **A test reaches the GPU only through `src/renderer/test_gpu.rs` (2026-11-14).** Write
  `let Some(gpu) = crate::renderer::test_gpu::open(Ask::new("my test")) else { return };` and use
  `&gpu.device` and `&gpu.queue` (`Ask::features` for features it needs, `Ask::adapter_resolution`
  for big textures); hold `gpu` to the end of the test. Never make a `wgpu::Instance` or call
  `request_adapter` / `request_device` in a test: `tests/gpu_test_gate_lint.rs` (in `just lints`
  and CI) fails on one. Why: on 2026-11-14 the full run froze at about 4,140 of 4,440 in run
  after run, game or no game. A thread dump of the frozen program proved a deadlock in NVIDIA's
  OpenGL and Vulkan driver (nvoglv64.dll) against Windows' loader lock: each GPU test made its own
  `Instance::default()` (in a debug build every backend, OpenGL and Vulkan included) and dropped
  it, one test's driver thread exited (holding the loader lock, waiting for a driver lock) while
  another test held that driver lock and loaded a DLL, and every finished test thread then
  waited to exit, libtest's `join` included. Before the helper: 4 of 13 runs of the GPU tests
  froze. The helper opens the game's own backend (DX12 on Windows, as `Renderer::native_pages_gpu`),
  ONE instance and adapter for the whole program, never dropped, and gives each test its device
  in turn (CPU tests stay parallel). A device or adapter that does not come within 60 s fails the
  test, naming it, and every later GPU test fails at once; a test that holds the GPU past 60 s is
  named on stderr (around libtest's capture), and past 10 minutes the watchdog stops the program
  with that name, before lib-tests' 15-minute stall stop. lib-tests.js passes
  `HUMANITY_TEST_GPU_TURN` and, on a stop or a crash, says who held the turn, and passes
  `HUMANITY_DXC_DIR` (the game's DXC, found as the rigs find it) so the tests' DX12 shaders do
  not compile on the slow FXC.

### Seeing a test red: restore with a fresh timestamp

A break-and-restore red run (edit the source, see the test fail, put the file back) must restore
the file with a NEW modification time: `fs.writeFileSync(path, keptText)`, `cp`, or `touch` the
file afterwards. Node's `fs.copyFileSync` on Windows keeps the kept copy's old timestamp, so cargo
sees the source as unchanged and links the deliberately broken build: the next "green" run is
either a false failure on correct code or, worse, a stale binary. Two agents hit this on
2026-11-29 (the DM key schedule's red checks; a federation test failing on correct code in the
profile-links branch) though it had been recorded once before (2026-11-24).

### Test builds use a scratch data folder (BUG-443, 2026-12-01)

A test build never reaches the person's own folders: `humanity_core::storage::test_stand_in_root()`
answers `<temp>/hum_testdata_<pid>` in any build with `cfg(test)` or the core's `test-support`
feature (every workspace test build), and `AppConfig::config_path()` (after `HUMANITY_DATA_DIR`),
`storage::os_root()` and everything derived from them (the stores beside config.json, the saves, the
direct messages, the exports, the weather map) land there, and the storage mode is Installed (no
first-boot chooser); `just clean-test-temp` sweeps old ones.
Never point a test at the real folder (`%APPDATA%\HumanityOS`, `~/.config/HumanityOS` and the
like), and give a new store its folder from one of those resolvers, never from `APPDATA` or `HOME`
directly: on 2026-12-01 lib tests that switched chat servers saved their settings over the
operator's real config.json and emptied his desktop identity. `config/stand_in_tests.rs` pins
each resolver.

### Lib tests reach this machine only (BUG-526, 2026-12-15)

A lib test opens no connection to any host but 127.0.0.1, ::1 and localhost. In a `cfg(test)` build
every ureq agent the app makes starts from `net::http::config()`, which adds a middleware
(`loopback_only`) that refuses any other host at once, before a name is looked up, with an error
that names the address and this rule (`a_lib_test_reaches_this_machine_only` holds it). The relay
side holds the same rule at its name lookups: its outbound resolver never asks the system in a test
(`outbound::system_addresses`; a test gives fixed answers with `OutboundGuard::with_names`), and
its plain client (`outbound::plain_client`, the relay's `http_client`) resolves only localhost
(`a_lib_test_looks_up_no_name`). Why: a
fresh `GuiState` points at the official server (`OFFICIAL_SERVER`, united-humanity.us), and the
phone sweep draws every page as a tester connected there, so a page that asked the server for
something on open loaded production from every test run, on CI and on every developer's PC, and
was measured by whether the live answer came back inside the frames (BUG-520's Files page). So a
test that needs an answer runs a server on 127.0.0.1 (as the relay tests, the updater's
`test_server` and the http tests do), or seeds the state the answer would fill, as the sweep's
`server_answers` and `seed_files` do; a page in the sweep that asks anything measures the same on
every computer only if its answer is seeded. A refused request fails fast, so it costs nothing to find: look for
"refused: a lib test reaches" in a test's output.

## Lints

`just lints` (scripts/run-lints.js) compiles each lint once per content (its source, `rustc -V`,
the checkout's path) into `target\lint-cache\`, runs four at a time, and runs EVERY lint: a red
one no longer hides the ones behind it. 32.7 s before, 7.4 s cold and 3.9 s warm after
(2026-10-23). Since 2026-11-14 there is no hand-kept list: `--all` discovers every `tests/*.rs`, minus
the excludes in `scripts/test-discovery.json` (each with its reason); `node scripts/run-lints.js --all
--list` prints the set. Each lint, one line apiece: `docs/contributor/checks-and-lints.md`.

## The check against a real browser (`just verify-browser-webrtc`, 2026-11-07)

Every other WebRTC test is the app against the app (str0m against str0m). This one is the desktop
app against a real browser's WebRTC (Chromium: BoringSSL's DTLS, its SRTP, its SCTP), which is what
a person on the website calling, or sending a file to, a person on the desktop app meets. It was
built when the str0m 0.20 -> 0.25 move (commit 78072c92c) put a different DTLS stack (dimpl 0.9 on
RustCrypto) under the calls and the device-to-device files.

- **What runs.** `src/gui/crossing_tests/webrtc_browser.rs`, an `#[ignore]`d lib test, is the judge and the
  desktop side: the app's own `WebrtcManager` and `FileLink`, driven the way the engine drives them,
  the app's Opus encoder and decoder. `scripts/browser-webrtc.js` starts a headless Chromium (Chrome,
  else Edge, `HOS_BROWSER` for another) on a throwaway profile, on a pipe, and points it at
  `scripts/browser-webrtc/harness.html`, which loads the WEBSITE'S own call and file scripts from
  `web/`, unchanged and in `web/chat/index.html`'s order, over stand-ins for the sign-in, the sealed
  DMs and the rows on screen (`stand-ins.js` says why each is fair). Between them, the relay's own
  forwarder (`call_forwarder::serve`) on 127.0.0.1 with credentials from the relay's own `CallKeys`;
  the test plays the relay's chat socket (routing, the file-pass check, `file` on a dial).
- **What it judges.** Two calls (the browser dials, then the desktop dials): the browser's own
  `getStats` says the DTLS transport is connected on a relay-to-relay path with inbound audio
  packets arriving and their energy rising, and the desktop decodes sound from the browser that is
  not silence. Two files, one each way and back to back (the order found BUG-274): the far end's
  file has exactly the bytes sent; the browser's is the file it saved (its download), after its own
  piece and whole-file checks. Whichever side offers, the browser is the DTLS client and the app the
  server (str0m answers `passive`, Chromium `active`), as with every browser the product meets.
- **What it does not cover** (the test file's header lists it): the real relay process (its chat
  socket, sign-in and reach rules; the forwarder's protocol and serving loop ARE the real ones),
  the sealed DMs, voice rooms, the Direct call modes, Firefox and Safari, a real network. Everything
  is on 127.0.0.1, which needs Chromium's `--allow-loopback-in-peer-connection`: without it Chromium
  asks the forwarder only from the computer's network addresses, which Windows does not let reach
  127.0.0.1, and no relayed address comes. The browser still opens its usual WebRTC sockets on the
  network addresses (as on any web page that makes a call); no firewall prompt came of it in the
  runs of 2026-11-07, and the driver prints the UDP sockets the browser held at the end of each run.
- **The machine rules it keeps.** Every listener on 127.0.0.1 (the page's server and socket, the
  forwarder, both apps' sockets); the DevTools protocol on a pipe, not a port; headless and started
  hidden, never a window or focus; the browser's fake microphone and camera, sound out muted; a fresh
  profile in the temp folder (`hum_browser_webrtc_*`), deleted after; every process of the browser
  gone at the end (closed, then its PID's tree, then anything still holding the profile, by PID).
- **Red on purpose.** `HOS_BROWSER_WEBRTC_BREAK=fingerprint` (the browser's SDP reaches the desktop
  with its DTLS fingerprint changed), `forwarder` (the browser's credentials are for another call
  or transfer, so the forwarder passes nothing), `hash` (each offer's whole-file BLAKE3 is another
  file's), `silence` (the desktop sends silence and the page mutes its microphone). Each must fail;
  the red runs are recorded at the end of the test file.
- **When.** Before a release whose batch changed str0m or anything under it, or the call or file
  WebRTC code (the release skill's checklist names the files). Not in `just verify`: CI has no
  browser. A FLAKY line from it (lib-tests reruns a failure once) is a lead about the interop, not
  noise: look at the first run's output.

## The warnings ratchet (2026-11-01)

Our crates have **zero** rustc warnings, natively and in the relay build, and a change that adds one
fails `just verify` and CI. `scripts/warnings-ratchet.js native` (the first line of `just verify`)
and `scripts/warnings-ratchet.js relay` (`just verify-relay-compiles`, and CI's relay step) run
`cargo check --workspace --lib --bins --tests` for that feature set with `--message-format=json` added (not
part of cargo's fingerprint, so nothing rebuilds), count the warnings in OUR crates only, every workspace member's (each one
once: the library and its test build repeat them; vendor/ and other path packages are printed but
not counted), and compare with `scripts/warnings-budget.json` (0 and 0). Over the budget fails and
lists the kinds; under it asks for the budget to come down. A warning is fixed, never budgeted.

**It refuses to count through hidden warnings.** Before cargo runs it reads every place cargo takes
rustc flags from (RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS, CARGO_BUILD_RUSTFLAGS, any
CARGO_TARGET_<triple>_RUSTFLAGS, `rustflags` in every `.cargo/config(.toml)` from the checkout up and
in CARGO_HOME) and the crate roots and Cargo.toml for a crate-wide allow; a lint allow (`-A...`,
`--allow`) or `--cap-lints` in any of them fails the run, saying the count cannot be read and how to
fix it. Why: until 2026-11-01 this PC's Windows user environment set `RUSTFLAGS=-Awarnings` (User
scope; nobody recorded who set it or why), so every cargo command printed no warnings, every
"0 warnings" report proved nothing, and 1,071 native and 258 relay warnings piled up (counted
2026-11-01 on 817b0396d). The operator removed it on 2026-11-01. If it, or anything like it, comes
back, `just verify` says so instead of passing. For one command: `RUSTFLAGS= just verify` in bash.

Its own checks: `scripts/tests/warnings-ratchet.test.js` (in `just rig-tests` and in CI). Seen red on
purpose when it landed: an unused import in a relay file failed both `just verify`'s native count
and CI's relay command, run locally.

What it costs: `just verify`'s first line used to check the library and the binary only; it now
checks the test targets too, which is where most of the thrown-away results were. After a one-file
touch, measured 2026-11-01 on a busy machine (the operator's game and another agent's builds
running): 55 s for the old `cargo check --features native`, 85 s for the new line. The release
build is not counted (it is not part of `just verify`); it printed one warning, in the vendored
rav1d, fixed the same day with upstream's own line.

## The workspace (2026-11-01, the crate split's rungs 1 and 2)

The repo is a Cargo workspace since rung 1 of the crate split (`docs/design/crate-split.md`): the
root package `humanity-engine` (`src/`: the app, the server mode and the binary) and the crates cut
out of it so far, `crates/humanity-core/` and `crates/humanity-protocol/` (rung 1, 2026-11-01), and
`crates/humanity-ship/`, `crates/humanity-terrain/` and `crates/humanity-systems/` (rung 2,
2026-11-02: about 138,000 lines, the simulation and what it runs on). The root `Cargo.toml`'s
`[workspace] members` is the list. What that changed for builds and tests:

- **One version, one dependency list.** `[workspace.package]` holds the version every member
  carries (the app's: the core's own code reports it), as the file's first `version = ` line, which
  is where the release's bump (`scripts/bump-version.js`, run only by a release) reads and writes
  it. `[workspace.dependencies]` holds the version and features of every dependency more than one
  member uses, so no member can turn on
  a feature the root left off (the image crate's AVIF encoder, say).
- **Every member's lib tests.** Each member has a test program of its own (`humanity_core-<hash>`,
  `humanity_protocol-<hash>`, `humanity_ship-`, `humanity_terrain-`, `humanity_systems-<hash>`,
  `humanity_engine-<hash>`). `scripts/lib-tests.js` builds them all in
  ONE `cargo test --no-run` (one feature unification: the core is compiled once per edit, and the
  programs compile side by side), runs each with the same arguments, adds up the counts, reruns a
  failure in the program it came from, keeps the pass ledger, the stall stop and the GPU stand-down
  per program, and fails when a member's program was not built (a script that took "the" program
  would run a third of the suite and call it green). `--crate <name>` builds and runs one member's.
  A test's name is its path in its own crate: the protocol's lost their `relay::core::` prefix,
  the ship's `ship::`, the terrain's `terrain::` and the simulation's `systems::` (`machines::`,
  `station::`, `persistence::`, `surface_walk::` and `surface_move::` kept theirs).
  lib-tests and plain `cargo test` (`just verify-relay`) both start a member's program in that
  member's folder, with `CARGO_MANIFEST_DIR` naming it. (Until 2026-11-02 lib-tests started every
  program from the repo root. That hid four of rung 2's simulation tests, which read data/ from
  wherever they started: they passed in the full lib-test run and failed in verify-relay.) So a
  test that writes a path relative to the working directory lands in `crates/<name>/` (the core's
  boot-timing test made an untracked `crates/humanity-core/debug/` (gone now) until its timer stopped writing
  under test), and one that reads `"data"` finds nothing there. Tests name files from
  `env!("HUMANITY_REPO_ROOT")`, `humanity_core::storage::data_dir()` (a test build resolves it to
  the repo's data/ from any folder) or a `test_temp` folder, never from the cwd.
- **BUG-174 since then:** the engine's test program links WITH its debug file again (459 MB, it
  linked on 2026-11-01: line-tables-only debug info took the limit out of reach on 2026-10-24).
  Building the engine's program separately with `cargo rustc ... /DEBUG:NONE` meant a second cargo
  build for the other members with a feature unification of its own, which compiled about 160
  dependencies and the core a second time. That `cargo rustc` form is now the fallback, taken (and
  said) only when the link reports LNK1318.
- **The test helpers cross the boundary through `test-support`.** A crate's `#[cfg(test)]` items
  are never compiled into another crate's tests, so the core's `test_temp`, `test_clock`,
  `test_log`, `test_gpu`, the frame-cost store's reset and lock, and the `fixtures` modules (one
  beside each test module other crates' tests share: `storage::fixtures`, `dev_travel::fixtures`,
  `pq_crypto::fixtures`, `profile_copy::fixtures`, and the protocol's `strip_heif_metadata::build`;
  since rung 2 the ship's, the terrain's and the simulation's, such as `farming::fixtures` and
  `food::fixtures`, and a few test-only items such as `ShipStructure::load_and_assemble_shipped`)
  sit behind each crate's `test-support` feature, which a dependent turns on in its
  `[dev-dependencies]` only. Resolver 2 never unifies those into a product build.
- **The repo root has one name in the source: `env!("HUMANITY_REPO_ROOT")`,** set by each member's
  build script (the root's `build.rs`; `crates/repo_root.rs`, which every crate under `crates/`
  shares). In a workspace `CARGO_MANIFEST_DIR` is each member's own folder, and a `../` include
  path is relative to its file; `tests/repo_root_lint.rs` (in `just lints` and CI) fails on either.
  Not an `[env]` entry in `.cargo/config.toml`: that file is machine-local and lives in the main
  checkout only, so every worktree would have read the MAIN checkout's `data/` (silently, and
  green), and CI has none. tests/ and examples/ keep `CARGO_MANIFEST_DIR` (the root package's own
  targets; the std-only lints are compiled by rustc alone).
- **The checks cover every member.** `scripts/warnings-ratchet.js` checks `--workspace` and counts
  the warnings of every member's manifest (vendor/ is still printed, not counted); `just
  verify-relay` is `cargo test --workspace --features relay --no-default-features --lib`, so the
  battery runs every crate's tests too, each without its `native` feature; `just clippy` lints the
  workspace. A command that names no package (`cargo check --features native`, the release builds)
  builds the root package, which compiles the crates as dependencies but not their tests.
- **The build slot wraps every member** (cargo's `rustc-workspace-wrapper` applies to each one; the
  slot's log shows `humanity_core` and `humanity_protocol` compiles admitted and timed since the
  first build). Since rung 1 its source names a member's compiles by the crate (`core-check-native`,
  `protocol-test-native`; rung 2's `ship-`, `terrain-` and `systems-...` with no change to it), so
  the ledger learns each one's peak apart from the engine's (`lib-...`)
  once `just build-slot` installs it from the main checkout; until then they are "other-...", whose
  learned peak (about 1.5 GB) is far above a core compile's (0.6 GB check).
- **The source stamp includes `crates/`** (build.rs `FINGERPRINT_INPUTS`), so the freshness gate
  every rig runs sees an edit to any crate; `scripts/lib/compiled-in.js` reads every crate's
  includes.
- **A source scan reads every crate** (rung 2's lesson): a lint or a lib test that walks `src/`
  alone goes blind to each crate the split cuts, silently and green. The lints walk
  `crates/*/src` too since rung 1; rung 2 found three lib tests that did not (the terrain's
  density-reader count, the simulation's bare-`MachineHome::load` scan, the net's age-API scan)
  and one that searched another crate's source for a `crate::` path, which the path rewrite had
  turned into the wrong needle.

### The Architecture section of CLAUDE.md as it stood until 2026-12-18

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.)

A Cargo workspace compiles into `HumanityOS.exe`: the root package `humanity-engine` (`src/`: the
app, the server mode, the binary) and the crates cut out of it (`crates/`; the root `Cargo.toml`'s
`[workspace] members` is the list, each has a card in `docs/crates/`, the plan is
`docs/design/crate-split.md`). Code names a moved module by its crate
(`humanity_core::storage::data_dir()`), and the repo root only as `env!("HUMANITY_REPO_ROOT")`.
**An agent that reports edits under `native/src/`, `server/src/`, or a `crates/` folder the
workspace does not list worked in a stale worktree: never trust that report; redo the work against
the current layout.** Features: `native` (the desktop app, the default), `relay` (the headless
server, `--features relay --no-default-features`, which the VPS runs as `HumanityOS --headless`;
the deploy builds it on GitHub) and `wasm`. The web frontend (`web/`) is plain HTML/JS served by
nginx. `src/lib.rs` is engine init and the frame's dispatcher: new frame work goes in its stage's
`src/engine/frame_<stage>.rs` (`docs/design/frame-loop.md`), never back into lib.rs. `data/` is the
game data shipped beside the exe (mods are edits there; `docs/design/hot-reload.md`), `schemas/`
its schemas, `assets/` the media; every recipe: `just --list`. Identity: no home servers, no
sign-up, no passwords stored on any server; signed profiles replicate across federated servers; a
24-word recovery phrase backs it up.

## Rigs wait for memory, not for "no builds"

A rig used to wait for every cargo, rustc and link on the machine to leave, which in a shared
checkout meant most of an hour. Since 2026-10-23 a rig waits for other games and rigs, the
operator's programs, the boot lock and free physical memory (6 GB, `HUMANITY_RIG_MIN_FREE_MB`),
not for builds; builds are held at below-normal priority by the share guard and, during a
capture, by `holdBuilds`. A run that measures timings waits for builds too: `probe-sweep
--wait-builds` (what `just perf-sweep` runs) and `boot-timing`. Every capture beside a build is
still marked contaminated, so perf-report never grades one.

## Disk

The hourly disk guard (`just disk-guard`, `--dry-run` to only report; `scripts/pc-disk-guard.js`,
whose header has the detail) deletes build output only, and every step runs beside running builds:

- **Every run: old builds of our crates in every target folder.** Cargo puts the version into
  every build's hash and never deletes an old one. Since cargo 1.100 each build of a unit is one
  folder, `target/<profile>/build/<package>/<16 hex>/` (`out/` with the rlib, the 300+ MB test
  program and its 650 MB PDB; `fingerprint/` beside it), and `deps/` is no longer written (its old
  files are still handled). Per unit (the library, its test program, each integration test, the
  game's program, a build script), the newest six stay whatever their age and the rest that
  nothing wrote for 12 hours go (`PC_DISK_GUARD_STALE_HOURS`); incremental caches the same way.
  Dependencies are never touched. Why 12 hours and not the 3 days of 2026-10-23:
  `scripts/lib/stale-artifacts.js`.
- **Every run: the old layout beside the new one (BUG-582).** In a profile folder that holds
  cargo 1.100's `build/<package>/<16 hex>/` folders, everything of the layout before it goes once
  nothing wrote it for 7 days (`PC_DISK_GUARD_OLD_LAYOUT_DAYS`): every file and folder in `deps/`,
  every old build-script folder `build/<name>-<16 hex>/`, everything in `.fingerprint/`, every
  crate's, dependencies' included, and the emptied `deps/` and `.fingerprint/` folders. Cargo 1.100
  reads none of it: no cargo 1.100 build wrote `deps/` in the 30 days since the switch, its rustc
  command lines name only `build/<package>/<hash>/out/`, and on a scratch project built by 1.99.1
  and then 1.100.1, and on a scratch copy of the main checkout's `target\debug`, deleting it left every
  unit "Fresh" (`scripts/lib/stale-artifacts.js`, "THE OLD LAYOUT'S LEFTOVERS"). The profile
  folder's own files (`HumanityOS.exe`, its `.pdb`, `libhumanity_engine.rlib`) are never touched:
  `scripts/archive-build.js` and `scripts/check-delivery.js` read `target\release\HumanityOS.exe`.
  A profile holding only the old layout is one an older cargo builds in, and is left alone. On
  2026-12-20 this was about 108 GB (the main checkout's debug 49.8, its release 15.7, a lane's
  worktree 42.5), none written for 30 days, which step 0 would have kept forever: it never touches a
  dependency and keeps our crates' newest six.
- **Every run: a worktree's whole `target/`** once nothing in that folder was written for 48 hours,
  judged by its own files (the new layout's fingerprints included), so another worktree's build
  never holds it back.
- **At 75% full:** incremental caches nothing wrote for 12 hours, in every target folder. **At 85%:**
  the whole main `target/`.

Nothing a build is using goes. A target folder is left while cargo holds a build lock in it (on
Windows a held lock makes reading the lock file fail) or while a running program names a path
inside it (rustc names its output folder, every library it links and its incremental folder, on
its command line or, for our big crate, in the argument file cargo hands it; a test program or
the game runs from inside it); a single build folder a running program names is left too. The old
layout stays whole in a profile whose cargo lock is held, all of `deps/` stays while a running
program names any file in it, and a build-script folder a running program names stays. The
log line ends "in use, left for the next run: ..." when that happens.

Until 2026-12-20 none of that worked: the guard read only `deps/`, which cargo 1.100 no longer
writes, and the other steps waited until no cargo, rustc or HumanityOS ran anywhere, which with
seven lanes building never happened. C: went from 55% to 84% in two days (608 GB of old builds,
pruned by hand). Their idle measure would also have rated a lane compiling at that moment 28 hours
idle. `scripts/tests/stale-artifacts.test.js` and `scripts/tests/pc-disk-guard.test.js` hold both
shut, each case seen red against the old code; the same two files hold the old layout's step
(dead leftovers go, recent ones, in-use ones and the profile's own outputs stay, a profile without
the new layout is left alone), each case seen red before it existed.

## Cargo's parallelism

The slot's config also sets `jobs = 4`: four compiles at a time per cargo instead of one per
logical processor (twelve here). The dependency crates are not gated by the slot, and on
2026-10-23 eighty cargo and rustc processes left 690 MB of 32 GB free. `CARGO_BUILD_JOBS`
overrides it for one command.

## Spawning cargo from a test or a script: the proxy, from the repo root (2026-11-09)

Run `cargo` through rustup's proxy with the repo root as the working folder, never the toolchain's
own `cargo.exe` (`option_env!("CARGO")`, `rustup which cargo`). The proxy reads
`rust-toolchain.toml` and passes the pinned toolchain to every compile; the bare `cargo.exe` does
not, and cargo compiles a registry crate from that crate's own folder outside the repo, where rustup
falls back to the machine's default toolchain (1.88 here). The dependencies then come out of one
compiler and our crates out of another: `E0514: found crate serde compiled by an incompatible
version of rustc`. Seen when the AI client tests built the fake engine that way (src/ai/client_tests.rs).

## Measured 2026-10-24 (quiet machine, Rust 1.99.1, about 23 GB of RAM free throughout)

- **Debug info (adopted, 41e1e8b3f):** line tables only for our crate, none for the dependencies.
  The lib test build after a one-line edit: 81 s, 13.3 GB peak, 136 CPU s before; 56 s, 10.1 GB,
  68 CPU s after. Cold: 522 s and 14.7 GB before, 431 s and 11.5 GB after. Deps on disk: 3.8 to
  2.4 GB. The image crate lost its unused AVIF encoder in the same commit.
- **rust-lld (rejected):** the link step is 2.97 s against link.exe's 4.91 s (4.54 against 5.80
  with a debug file), about 2% of a build: under the operator's 5% bar for a change that would
  also mean trusting another linker for the release exe.
- **BUG-174 after the debug-info change:** link.exe linked the test program WITH its debug file
  (a 446 MB PDB) without LNK1318. The /DEBUG:NONE workaround in scripts/lib-tests.js stays (it is
  harmless and faster), but the limit is no longer reached.
- **The relay gate (adopted, relay-gate.js):** one `cargo check --features relay --no-default-features
  --lib --bins --tests` catches both failures the old pair caught (a relay test module reaching for
  native-only code, E0433; a relay-only error in the binary, E0308) and costs 21 s against the pair's
  50 s after a touch, 82 s against 372 s warm. `just verify` runs it once as
  `just verify-relay-compiles` in place of the pair.
- **Where one cold compile of our crate goes (time-passes, 241 s):** type checking 46 s and borrow
  checking 50 s (single-threaded inside one crate), code generation 105 s (37 s to LLVM IR, 54 s
  of LLVM passes, already spread across the CPUs), linking 5 s. So about 40% of every compile is
  analysis that one crate cannot run in parallel, and a one-line edit still re-checks the whole
  crate (56 s). Splitting the crate is what would cut that; it reverses the 2026-06-30 one-crate
  decision, so it is the operator's call (PRIORITIES).

## Measured 2026-11-01: the crate split's rung 1 (quiet machine, about 23 GB of RAM free)

`node scripts/build-ab/split-measure.js <label> <core file> <engine file>` times `cargo check`
and the lib test build, cold and after a one-line edit in the core and in the engine, from the
build slot's own lines; run it on main and on the branch, the same evening. Rung 1 changed
nothing worth the name: a one-line edit is 18 s of `cargo check` before and after, the test build
53 s before and 55 s after (the engine's test program is now linked with its debug file, 2 s),
cold 237 s and 242 s. The table and why: [crate-split.md](../design/crate-split.md), rung 1.

## Measured 2026-11-02: the crate split's rung 2 (17 to 22 GB of RAM free, the load beside each row)

The same `node scripts/build-ab/split-measure.js` on main (36f20b942) and on the rung 2 branch,
the same day: with the ship, the terrain and the simulation out of the engine (138,000 lines, the
engine now 74.9% of the code), a one-line edit is 14 s of `cargo check` in place of 18 s and
42 s of the test build in place of 55 s; the cold test build 227 s in place of 264 s, the cold
check unchanged at about 82 s (the three crates compile in front of the engine on its critical
path). An edit in the simulation adds its own crate's 2 to 9 s. The table, the load beside each
row and why: [crate-split.md](../design/crate-split.md), rung 2.

## Still to measure (scripted in scripts/build-ab/)

`relay-gate.js` below is still unmeasured (`seed-ab.js`'s question was measured another way on
2026-12-20: "Seeding a fresh worktree", below). On 2026-10-23 the machine never had room to measure: at 12:45 fourteen compiles of our crate
from twelve worktrees held about 102 GB of commit (each 3 to 12 GB of private memory, each with
under 1 GB of it in physical memory), free physical memory was 0.6 GB and free commit 10.5 GB.
A timing then measures the paging. Run these once the slot is installed and the machine is quiet,
and report the load beside every number (the scripts log it):

```bash
node scripts/build-ab/ab-debug.js a     # debug info as Cargo.toml has it: cold + incremental
node scripts/build-ab/ab-debug.js b     # line-tables-only for our crate, none for dependencies
node scripts/build-ab/linker-ab.js b    # rust-lld against link.exe; BUG-174's PDB question
node scripts/build-ab/time-passes.js b  # analysis against code generation, one cold compile
node scripts/build-ab/relay-gate.js     # can one `cargo check --tests` replace verify's relay pair
node scripts/build-ab/seed-ab.js        # a fresh checkout seeded from a warm target, first build
```

What each decides: the dev-profile debug info (Cargo.toml, with the image crate's unused `avif`
feature, in one commit, so every target folder rebuilds once); the linker (adopted only if faster
and the release exe passes `just verify-runtime`); whether splitting the crate is worth its cost;
the relay gate of `just verify`; and whether `just seed-target` (scripts/seed-target.js, tested,
not yet a recipe) earns a recipe.

## Seeding a fresh worktree (`scripts/seed-target.js`, measured 2026-12-20, BUG-582)

`node scripts/seed-target.js` in a new worktree, before its first build, copies the dependency
builds cargo 1.100 will reuse. Until 2026-12-20 it copied the old layout (`deps\`, `build\`,
`.fingerprint\`), which cargo 1.100 never reads: 58 GB from the main checkout in 58 s, and no
speed-up. Now it copies only new-layout dependency builds `build/<package>/<16 hex>/` that the
source's newest six builds of each of our units used (followed through cargo's own fingerprint
records), never our crates, never a path package (the `vendor\` crates) or anything built on one,
whose hashes are each checkout's own. Its source is the target folder, of the main checkout's and the
worktrees', that most recently finished a build of our crates with no cargo building in it
(`--from` picks another). A dependency's hash is the same in every checkout: every one of the
738 reusable dependency builds a scratch worktree's first build used was in the main checkout's
folder and in two lanes' folders.

Measured in a scratch worktree, `CARGO_BUILD_JOBS=4 cargo check --workspace --features native --lib
--bins --timings`, through the build slot, with the lanes building beside it (about 19 compiles
waiting in the slot throughout, 7 to 17 GB of memory free):

| Run | Seed | Dependency units compiled | Dependency phase ended | Our 39 units, summed (slot waits included) | Wall |
|---|---|---|---|---|---|
| A | none | 738 | at 1,180 s | 6,408 s | 2,479 s |
| B | the main checkout's folder, last built five days before (the old default): 1,071 builds, 2.97 GB, 21 s | 321 | at 2,852 s | 14,205 s | 6,366 s |
| C | the most recently built folder no cargo was building in (ship-gen's; five lanes' passed over): 1,689 builds, 4.96 GB, 42 s | 0 | (none) | 6,759 s | 1,823 s |

A against C is the fair comparison: our crates waited about as long in the slot in both (6,408 s
and 6,759 s summed), and C finished 656 s sooner (26%) for 42 s of copying and 5 GB of disk. The
only units C compiled beyond our crates and the `vendor\` crates were egui-winit and egui-wgpu,
registry crates built on the vendored egui, so never reusable. B is not comparable on time: the
same 321 dependency units took 4.4 times as long as in A, the lanes' load. B's 321 is the point:
the main checkout's folder held all 738 builds, but every build of our crates left there named only
417 of them (the builds of ours that had used the rest were gone: the disk guard deletes our older
builds after 12 hours), which is why the source is the most recently built folder.

Why the seed saves less than the whole dependency phase: in every run our first compiles (the
crates' build scripts, 1.5 GB each) waited 10 minutes and more in the slot behind other sessions'
lib tests, and while they wait they hold cargo's four jobs, so the dependency compiles stop too
(the open work under "The build slot"); on a quiet machine the dependency phase is the first
build's whole first part, and the seed removes it. So seeding pays when its source was built
recently: run `node scripts/seed-target.js` in a new worktree before its first build (`--dry-run`
says what it would copy). It is not a recipe yet, and nothing runs it for a dispatched agent's new
worktree; the disk guard deletes none of a seed's dependency builds, so they cost their 5 GB until
the worktree goes.

## sccache

sccache was 0.17.0 and wrapped nothing (no `RUSTC_WRAPPER` anywhere; its server had answered 0
requests, its cache held 47 MB from one try on 2026-10-22). On 2026-10-23 it was updated to
0.18.0 (`cargo +1.99.1 install sccache --locked`: 0.18 needs Rust 1.91 or newer, and the PC's
default `stable` toolchain outside the repo is still 1.88.0) and its cache raised to 30 GiB in its
own config file, `%APPDATA%\Mozilla\sccache\config\config` (`[cache.disk] size = 32212254720`;
`sccache --show-stats` reads back "Max cache size 30 GiB").

Measured on a two-crate test the same day: a dependency compiled in one checkout is a cache HIT
in a copy of that checkout at another path (a fresh worktree's case: 2 of 2 hits), but a MISS
when only `CARGO_TARGET_DIR` differs, because sccache hashes every `CARGO_*` variable. So wiring
it would turn a fresh worktree's 700 dependency compiles into cache reads, for every feature set,
without copying anything (scripts/seed-target.js's job, done better). This section thought wiring
it was one line, `rustc-wrapper = "sccache"`; checked on 2026-12-20 that line breaks builds beside
the slot, so it is wired through a wrapper of our own instead: the next section.

## sccache, measured 2026-12-20

The operator, 2026-12-20: "Yeah, let's try it and see how things go. We'll need to be mindful of
caching as that's why we added the no caching setting when I couldn't test things properly." So
sccache is ready behind an off switch and NOT on for the machine. Measured (below), it does not pay
yet: a fresh worktree's cold build was no faster with a warm cache, and the first build was slower.
Turn it on after one of the two changes under "What would make it pay", measured again with
`just sccache-measure`.

**How it is wired.** `node scripts/build-slot.js install --sccache` (`just build-slot --sccache`)
builds `scripts/build-slot/hos-sccache.rs` (std only, like the slot) into
`C:\Humanity\.cargo\hos-sccache.exe` and adds `rustc-wrapper = ".cargo/hos-sccache.exe"` to the
slot's config, keeping the choice in `hos-build-slot.json` so `ensure` and a plain install keep it.
Cargo then runs `hos-sccache rustc ...` for a dependency and `hos-sccache hos-build-slot.exe rustc ...`
for our crates, and the wrapper decides:

- `HUMANITY_NO_REUSE=1` (the app's "turn off all reuse" switch) or `HUMANITY_NO_SCCACHE=1`: no
  sccache, for that command. Neither is in cargo's fingerprint, so switching rebuilds nothing.
- `CARGO_INCREMENTAL=1`: no sccache (0.18 refuses to run beside it and the build would fail).
- The first program is not rustc (the build slot): straight on. **Our crates are never cached**, in
  any profile: their compiles are incremental anyway, and the no-caches rule keeps every byte of
  HumanityOS compiled from its source.
- Otherwise `sccache rustc ...` in client-side mode (`SCCACHE_CLIENT_SIDE=1`: the compile runs in
  the sccache process under cargo, so the share guard's priority and a build's job object still
  hold it) with `SCCACHE_IGNORE_SERVER_IO_ERROR=1` (a server that dies mid-compile means a local
  compile). No sccache on PATH: the compile runs without it.

The wrapper's name also keeps sccache out of C and C++ compiles: the cc crate reuses
`RUSTC_WRAPPER` for C only when the program is named `sccache`.

**The nesting, checked.** With `rustc-wrapper = "sccache"` itself beside the slot, cargo 1.88 (the
machine's default toolchain, used outside the repo) fails before compiling anything when its probe
is the first thing a fresh sccache server sees: `sccache hos-build-slot.exe rustc.exe -vV` carries
no `CARGO` variable, so sccache takes the slot for a C compiler, runs it with `-E`, and stops
(`Compiler not supported: "hos-build-slot: could not start -E"`). Once a newer cargo has reached the
same server first, the same 1.88 build passes: the result depends on the cargo version and on what
the server saw first. Cargo 1.99.1 and 1.100.1 get through, but only by an accident of sccache's
parsing: it reads `rustc.exe` as a second input file and refuses our crates as "multiple input
files". Through `hos-sccache` the slot's compiles never reach sccache (0 not-cached requests), and
a dependency compiled in one target is a hit in the next. Turning it on rebuilds nothing: a target
built without the wrapper stays Fresh with it, and with the switch set (checked on a test crate).

**Commands.**

```bash
just build-slot --sccache                        # on for the machine (in C:\Humanity)
node scripts/build-slot.js install --no-sccache  # off for the machine
HUMANITY_NO_SCCACHE=1 cargo ...                  # off for one command (or HUMANITY_NO_REUSE=1)
just sccache-status                              # on or off, the switches, cache size vs cap, the counts (and whether a server runs)
sccache --zero-stats                             # zero the counts (sccache --show-stats reads them)
just sccache-clear                               # stop the server (waits for its port to close), empty the cache folder
just sccache-measure                             # the three builds below, again (about 30 minutes)
```

**No server reads as zero counts (2026-12-21, BUG-592).** With no sccache server running,
`sccache --show-stats` prints all-zero counts and exits 0, exactly what a server that saw nothing
prints (its commands.rs: "If there is no server, spawning a new server would start with zero stats
anyways"). A server stops by itself after `SCCACHE_IDLE_TIMEOUT` seconds with no request (600 by
default), and in client-side mode a build sends it requests only around each dependency compile:
none while rustc runs, none while our crates wait in the slot and compile. So zeros after a build
can mean the server stopped, not that sccache did nothing. `just sccache-status` says when no server
is running (a bare connect to its port, `sccacheServerUp()` in `scripts/build-slot.js`, which is no
request and restarts nothing). The rig test's own server is kept busy with one stats request every
10 s while each build runs, and every read checks it is still the test's own: on 2026-12-21 its 60 s
idle clock ran out mid-build while about seven sessions compiled, and the last read came back all
zeros (scripts/tests/build-slot.test.js, the comment above the real-sccache test).

**Open before sccache is turned on: a server that starts slowly fails the compile.** A dependency
compile that finds no server starts one and waits 10 s for it; past that sccache exits 2 ("Timed out
waiting for server startup", [#739](https://github.com/mozilla/sccache/issues/739)) and the build
fails, so on a busy machine a cache could fail a build. The wait is set only in sccache's config file
(`server_startup_timeout_ms`, in `%APPDATA%\Mozilla\sccache\config\config`; the rig test gives its
server 120000 in a config of its own). Closing it: that line in the machine's file when sccache is
turned on, or hos-sccache running rustc itself, and saying so, when sccache stops on a server error
before the compile has started.

**The numbers** (2026-12-20, sccache 0.18.0, cargo 1.100.1, one run each). **The machine was
busy**: other sessions' builds ran beside every run (1 to 6 rustc processes machine-wide, 4.7 to
13 GB physical memory free), so a difference under about 20% is noise. A first try in this
worktree itself measured only the build slot's queue (the 26 minutes in "A compile waiting in the
slot" above), so the runs used a shadow of the workspace: the real root `Cargo.toml`,
`Cargo.lock`, toolchain, `vendor/` and every member's `Cargo.toml`, each member's source an empty
stub. The same 724 units a fresh worktree compiles for `cargo test --workspace --features native
--lib --no-run`, less the root build script's small build-dependencies (winres and the host's
sha2), which that shadow lacked and the rig now includes; our crates take a second and sccache
never sees them anyway. 4 jobs, a fresh target each, a private sccache server;
`scripts/sccache-measure.js` does it again.

| Run | Wall | CPU (whole tree) | sccache hits / misses (Rust) |
|---|---|---|---|
| A: no sccache | 446 s | 1384 s | |
| B: sccache, empty cache | 809 s | 1828 s | 0 / 560 |
| C: sccache, warm, a second shadow at another path (a fresh worktree's case) | 491 s | 1464 s | 445 / 115 (79%) |

Not cacheable in every sccache run: 92 build scripts and proc macros, the 4 patched `vendor/`
crates (incremental), 6 probes. The cache held 551 MB after B and C, and a hit took 2 ms.

**Why it does not pay yet**, read from cargo's `--timings`:

- **The longest step is C, not Rust.** aws-lc-sys's build script compiles AWS-LC for 202 to 207 s
  in every run (from about 66 s to 273 s), and rustls and everything after it wait for it. sccache
  never sees it (the wrapper keeps C out, item 1 below), so it is the floor of every cold build:
  about 270 of the 446 s.
- **The misses fall on the path after it.** A proc macro is never cached, and its DLL comes out with
  different bytes in each target folder (serde_derive, windows-implement, windows-interface and
  thiserror-impl compared between B and C: all differ). sccache hashes the contents of every
  `--extern` file (its rust.rs, "Hash the contents of the externs"), so every crate built on a proc
  macro misses, and so does every crate built on that one when its bytes differ too: serde's did,
  and str0m, on the critical path, compiled for 107 s in run C. The units that hit saved 306 s of
  compile time summed, about 75 s across 4 jobs, mostly off the critical path.

**What would make it pay**, each measured again with `just sccache-measure` before turning it on:

1. **A newer sccache**: 0.22's `SCCACHE_CACHE_PROC_MACROS=1` caches proc macros (the same DLL
   bytes in every target, so the crates built on them can hit) and 0.21's `SCCACHE_BASEDIRS` takes
   the target folder out of `OUT_DIR` (item 5). An update is a download, so it is asked first.
   The ceiling, estimated from the timings: with every Rust compile a hit, run C would end soon
   after aws-lc-sys, near 300 s instead of 446 s.
2. **The aws-lc-sys C build cached or avoided**, the bigger lever (it runs for 46% of a cold
   build's wall, on the critical path). Caching it means sccache in C compiles, with item 1's stale-object risk,
   so it is its own decision; aws-lc-rs itself stays (the hybrid post-quantum key exchange,
   docs/reference/cryptography.md).

**What can go wrong, and what we do about it** (sccache 0.18.0's own docs, its Rust.md and
Configuration.md, read from the crate's source, and its issue tracker):

1. **Stale or wrong output.** A hit replays the old compile's messages: stale check-cfg warnings
   survive a fixed `Cargo.toml` until the cache is deleted
   ([#2619](https://github.com/mozilla/sccache/issues/2619), open). Proc macros that read files
   "may not be cached properly" (its Rust.md). Stale C objects:
   [#3110](https://github.com/mozilla/sccache/issues/3110),
   [#3121](https://github.com/mozilla/sccache/issues/3121). Ours: only registry crates (fixed by
   their version) are cached, our crates and their data never; the warnings ratchet counts only our
   crates; C is kept out by the wrapper's name; `HUMANITY_NO_SCCACHE=1` rules sccache in or out in
   one build and `just sccache-clear` empties it.
2. **Incremental compiles are never cached** ("rustc's incremental compilation needs to be
   disabled", its Rust.md; `cannot_cache!("incremental")` in its rust.rs). Our crates and the
   patched `vendor/` crates are incremental, so they compile as before; `CARGO_INCREMENTAL=1` makes
   sccache exit, so the wrapper goes around it.
3. **Disk.** The cap is 30 GiB in `%APPDATA%\Mozilla\sccache\config\config`; C: had 329 GB free of
   1.9 TB (83% used) on 2026-12-20, so the full cap is about 9% of it. sccache evicts the least used
   past the cap. `just sccache-status` shows the size against the cap; `just sccache-clear` frees it.
4. **A hung or crashed server.** A server that shut down and left a build hanging for 30 minutes
   ([#2069](https://github.com/mozilla/sccache/issues/2069)); a shared local server, 0.18.0, two
   checkouts with separate targets (our exact setup), that left compiles pending without starting
   rustc ([#2887](https://github.com/mozilla/sccache/issues/2887)); Windows "connection forcibly
   closed" ([#1186](https://github.com/mozilla/sccache/issues/1186)) and "Timed out waiting for
   server startup", cured by deleting the cache folder
   ([#739](https://github.com/mozilla/sccache/issues/739)). Ours: client-side mode runs the compile
   in the client (the server only reads and writes the cache), a server IO error compiles locally,
   and a stuck one is `sccache --stop-server` or `just sccache-clear`, with `HUMANITY_NO_SCCACHE=1`
   to go around it at once.
5. **Absolute paths and `CARGO_*` variables cause misses.** sccache hashes every `CARGO_*` variable
   it sees ([#2494](https://github.com/mozilla/sccache/issues/2494)), the compile's folder, and
   env-dep values such as `OUT_DIR` verbatim: serde and serde_core `include!` their build script's
   output, so they miss in every new target folder and every crate built on them misses behind them
   ([#2870](https://github.com/mozilla/sccache/issues/2870), fixed in 0.21 with `SCCACHE_BASEDIRS`;
   we have 0.18.0). Ours: name a target with `--target-dir`, never `CARGO_TARGET_DIR`; the numbers
   above are with these misses.
6. **Build scripts and proc macros** are never cached: "Crates that invoke the system linker cannot
   be cached. Examples are `bin`, `dylib`, `cdylib`, and `proc-macro` crates" (its Rust.md); a build
   script is a bin. They compile as before, and on Windows a proc macro's DLL differs in every target
   folder, which makes the crates built on it miss too (the numbers above; 0.22 adds
   `SCCACHE_CACHE_PROC_MACROS=1`).
7. **Linker steps** are never cached: every test program and the exe link as before, and those are
   our biggest single steps.
8. **LNK1318** (BUG-174, the engine's test program's debug file) is not touched: that link is our
   crate's, which never goes through sccache, the dependencies are compiled without debug info, so
   a cached one adds nothing to the PDB, and the MSVC C compiles where sccache's PDB bugs live
   ([#1012](https://github.com/mozilla/sccache/issues/1012), `/FS` dropped) are kept out. If it ever
   came back, one build with `HUMANITY_NO_SCCACHE=1` says whether sccache is involved.

A checkout whose `build-slot.js` predates this, rebuilding a stale slot, rewrites the config
without the line: sccache goes off (the safe way), and `just sccache-status` says so.
