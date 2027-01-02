#!/usr/bin/env node
// Run the workspace's library unit tests: every member's `cargo test --features native --lib`,
// built by one cargo command (and, should the linker hit BUG-174's limit again on Windows, the
// engine's test program linked once more WITHOUT a debug file).
//
// Usage:  node scripts/lib-tests.js [lib-tests options] [test-filter and test-program options]
//         just test-lib [same]
// e.g.    node scripts/lib-tests.js net::webrtc --nocapture
//         node scripts/lib-tests.js --crate humanity-protocol kdf::
// Everything that is not one of lib-tests' own options goes to each test program itself, the
// way the words after `--` do for `cargo test`: a name filter, --nocapture, --exact.
//
// lib-tests' own options (2026-10-23):
//   --force                run the full suite even though this exact tree already passed it
//   --verbose              the test program's full output (one line per test); default is one
//                          mark per test, the way -q prints
//   --run-timeout-min N    fail if the test RUN (not the build) takes longer than N minutes
//   --stall-min N          fail if the test program prints nothing for N minutes (default 15,
//                          0 = never), naming the tests that were in flight (2026-11-01) and
//                          printing the stuck test thread's stack (point 7, 2026-11-14)
//   --gpu-anyway           let the tests that open a GPU device run beside the operator's GPU
//                          game (by default they stand down: point 4 below; beside it they may hang)
//   --crate <name>         build and run only this workspace member's tests (repeatable; 2026-11-01).
//                          A run with --crate is never a full run: never refused, never recorded.
//
// THE WORKSPACE (2026-11-01, the crate split's rung 1, docs/design/crate-split.md). Each member
// of the workspace has a test program of its own: the core's tests are humanity_core-<hash>.exe,
// the protocol's humanity_protocol-<hash>.exe, since rung 2 (2026-11-02) the ship's, the terrain's
// and the simulation's humanity_ship-, humanity_terrain- and humanity_systems-<hash>.exe, the rest
// still the engine's humanity_engine-<hash>.exe.
// Until rung 1 there was one, found as the only test artifact cargo printed; a script that still
// took "the" program would run a third of the suite and report it all green. So every member's
// program is built and run (scripts/lib/lib-test-programs.js), in the order cargo lists the
// members, each with the same arguments, and everything below holds per program: the marks, the
// stall stop, a failure rerun alone in the program it came from, the GPU tests standing down (a
// partial pass's GPU tests are asked of every program by exact name; only the one holding them
// runs any). The summary adds them up, and a member whose program cargo did not build fails the
// run. A test's name is its path inside its own crate: the protocol's tests lost their
// `relay::core::` prefix in the move (`kdf::tests::...`); the core's kept theirs; the ship's lost
// `ship::` (`sight::tests::...`; `machines::` and `station::` kept theirs), the terrain's
// `terrain::`, the simulation's `systems::` (`persistence::`, `surface_walk::` and
// `surface_move::` kept theirs).
//
// WHY (2026-10-09): Microsoft's linker refuses to write the library test
// program's debug file (PDB) with "LNK1318: Unexpected PDB error; LIMIT (12)",
// which stopped `just verify` on Windows (Linux CI has no PDB and was never
// affected; builds of 2026-10-05 still linked). Three things were measured that
// day and did NOT help: `strip = "debuginfo"` (on MSVC rustc passes /DEBUG
// whatever strip says), line-tables-only debug info everywhere (the PDB fell
// from 1.08 GB to 487 MB and the link still failed, so it is not the file's
// size), and the object count (about 2,300 objects, far under any module cap).
// Linking with /DEBUG:NONE works, and `cargo rustc` can pass that to this one
// link without changing the build of any dependency, so nothing else rebuilds.
// The cost: a panicking test's stack trace shows addresses instead of function
// names. A failing assertion still names its file and line (that comes from the
// panic location, not the debug file). Release builds keep their PDB.
// SINCE RUNG 1 (2026-11-01) every member's program is built by ONE `cargo test --no-run`, and the
// engine's links WITH its debug file again: line-tables-only debug info (2026-10-24, builds.md)
// already took the limit out of reach (a 459 MB PDB linked on 2026-11-01). Why not keep
// `cargo rustc`: it takes one package, so the other members needed a second cargo build with a
// feature unification of their own, which on 2026-11-01 compiled about 160 dependencies and the
// core a second time. /DEBUG:NONE is now the fallback: when the link reports LNK1318, the engine's
// program is built again that way, saying so.
//
// THE TEST-RUN POLICY (2026-10-23, the build-speed review; CLAUDE.md: "NEVER re-run a test
// battery that already passed on unchanged code"). A rule only a reader follows, now a
// mechanism:
//   1. A full run (no name filter, nothing that selects tests) that passes is recorded in
//      target/lib-tests/last-full-pass.json against the identity of the whole checkout
//      (scripts/lib/test-pass-ledger.js: the commit's tree, every changed or untracked file's
//      content, rustc -V, the features). A full run asked for on that same identity is
//      REFUSED, exit 0 (it already passed), with the record. --force runs it anyway.
//   2. One character per test on the screen: a full run's log was 460 KB of "test x ... ok"
//      lines and is a few KB now. Failures print in full either way. (Since 2026-11-01 the test
//      program itself prints a line per test and this script turns each into its mark, so that
//      it knows which tests finished: point 5.)
//   3. When one to five tests fail, each is run once more, alone, by its exact name. One that
//      passes alone is a timing flake: a loud FLAKY banner, a line in
//      data/coordination/flaky-tests.jsonl (which test, when, the first failure's message), and
//      the run counts as passed, so a flake does not cost a whole rerun. One that fails again is
//      a real failure, and the run fails. More than five failures are not timing: no reruns.
//      THE PROOF (2026-11-21). On 2026-11-20 a DETERMINISTIC failure (a single-brace placeholder in
//      data/i18n/en.json, i18n::tests::every_placeholder_is_double_braced) was logged FLAKY and the
//      run exited 0: the word was corrected while the suite went on running (the core's program runs
//      first, the engine's for minutes after), and the rerun alone read the corrected file.
//      Reproduced that day against the real core program. So "passed alone" now has to be proven:
//        - the rerun's output names THAT test as ok and counts exactly one pass
//          (scripts/lib/test-pass-ledger.js, passedAlone); until then "exit 0 and `running 1 test`"
//        - the checkout is the same as when the run began (the tree identity of point 1, read for
//          every run now, before the build, and again after the reruns), and so is each test program
//          that failed (its size and modified time: another cargo command can relink it mid-run).
//      A pass alone on changed files or a changed build is NOT PROVEN A FLAKE: the run fails, the
//      banner names what changed, and nothing goes in the ledger. A ledger line written since says
//      `same_inputs: true`; older lines were never checked for it. Points 8 and 9 below are the
//      same day's.
//
// THE OPERATOR'S GPU GAME (2026-11-01). On that day the full run froze at 3,852 of 5,584 for two
// hours while he played helldivers2.exe, burning CPU, without one "has been running for over 60
// seconds" line, and passed in 232 s once the game closed. The tests that open a GPU device were
// running at that point (renderer::scene_target's round trips run in every full run).
//   4. Before the run this script asks scripts/lib/machine-guard.js which of his GPU-heavy
//      programs run (scripts/lib/operator-apps.json, and his own HumanityOS). When one does, the
//      test program gets HUMANITY_TEST_GPU_BUSY, and every test that would open a device asks
//      crates/humanity-core/src/test_gpu.rs first and stands down, writing its name to target/lib-tests/gpu-skipped.txt
//      (tests/gpu_test_gate_lint.rs holds every such test to asking). libtest counts a test that
//      returned early as passed, so this script says loudly which did nothing and why, and
//      records the pass WITHOUT them: asked again on the same tree once the game has closed, it
//      runs just those tests, and only then is the full pass recorded. --gpu-anyway skips this.
//   5. The silence was libtest's: its main loop joins each finished test's thread BEFORE it
//      prints that test's result, and its 60-second warnings come from the same loop, so a test
//      thread that reports and then cannot exit stops every line after it. So a run that prints
//      nothing for --stall-min minutes (15 by default) is stopped and fails, naming the tests in
//      flight: the first unfinished ones in name order, since libtest starts them in that order.
//
// THE GPU DEADLOCK (2026-11-14). The freezes of 2026-11-14 (about 4,140 of 4,440, run after run,
// game or no game) were proven from a thread dump: the GPU tests each made their own wgpu instance
// on every backend, and NVIDIA's OpenGL and Vulkan driver deadlocked against Windows' loader lock
// as one test's driver thread exited while another loaded a DLL. Every GPU test now opens its
// device through src/renderer/test_gpu.rs (the game's DX12 backend, one adapter for the program,
// one test on the GPU at a time; tests/gpu_test_gate_lint.rs holds every test to it).
//   6. This script hands the test program HUMANITY_TEST_GPU_TURN, a file the helper keeps the GPU
//      turn's holder in. A stopped or crashed run says who held it, and repeats the helper's
//      watchdog lines ("GPU TEST STILL RUNNING", "GPU TEST HUNG"), which it writes straight to
//      stderr so they arrive even while libtest prints nothing; past 10 minutes the watchdog stops
//      the program itself, naming the test, before the 15-minute stall stop. It also hands them
//      HUMANITY_DXC_DIR, the game's fast DX12 shader compiler found the way the rigs find it
//      (scripts/lib/dxc-dlls.js), unless it is already set: on FXC a big pipeline takes minutes.
//   7. That thread dump, made a tool (2026-11-14): before a program this script stops (stalled,
//      or past --run-timeout-min) is stopped, every thread's stack is dumped
//      (scripts/lib/stack-dump.js over scripts/stackdump/): target/lib-tests/hang-<time>-<program>
//      .stacks.txt, beside .log, the run's output up to then. libtest names each test's thread
//      after its test, so the report prints the stuck test's frames: which test, and where.
//
// WHAT COUNTS AS A RESULT (2026-11-21, with point 3's proof).
//   8. A run in which no test ran is not a pass (`node scripts/lib-tests.js "a|b"` ran nothing,
//      libtest's filter being a plain piece of a name, and exited 0). NOTHING RAN fails it, saying
//      why: no test matched in any program, or every match is #[ignore]d. --list is not a run.
//   9. A full pass is recorded only if the checkout is still the one it began on: the tests read
//      the tree as they run, so a pass across an edit is a pass of neither version.
//  10. Each of a test program's two streams is read on its own (scripts/lib/test-output.js,
//      2026-11-21). libtest writes a result line to stdout in two writes (the name, then the
//      result) and the GPU watchdog writes to stderr from its own thread, so read as one text a
//      watchdog line could land inside libtest's line: under load the hang report repeated
//      "test ignored_unless_asked ... GPU TEST STILL RUNNING: ..." as one line. libtest's report
//      is read from stdout, the watchdog's lines from stderr, each on a line of its own; both as
//      they arrived are only the saved log. A result line libtest began and never finished names
//      the running test when it runs one at a time (it writes the name as the test starts), and
//      a finished one otherwise (it writes the name once the test has ended): hangReport.

"use strict";
const fs = require("fs");
const path = require("path");
const { spawn, spawnSync } = require("child_process");
const L = require("./lib/test-pass-ledger.js");
const P = require("./lib/lib-test-programs.js");
const SD = require("./lib/stack-dump.js");
const O = require("./lib/test-output.js");

// HOS_LIB_TESTS_ROOT and HOS_LIB_TESTS_EXE are for scripts/tests/lib-tests-policy.test.js: another
// checkout (a throwaway repository), and the test programs to run instead of building ours (one
// path, or several joined by the platform's path delimiter, each run as one member's would be).
const ROOT = process.env.HOS_LIB_TESTS_ROOT ? path.resolve(process.env.HOS_LIB_TESTS_ROOT) : path.join(__dirname, "..");
const GIVEN_EXES = process.env.HOS_LIB_TESTS_EXE ? process.env.HOS_LIB_TESTS_EXE.split(path.delimiter).filter(Boolean) : null;
// The member whose program is linked again without a debug file if LNK1318 comes back (the big one).
const BIG = "humanity-engine";
const PASS_FILE = path.join(ROOT, "target", "lib-tests", "last-full-pass.json");
const FLAKY_LEDGER = path.join(ROOT, "data", "coordination", "flaky-tests.jsonl");
const GPU_SKIPPED_FILE = path.join(ROOT, "target", "lib-tests", "gpu-skipped.txt");
// The tests that found no graphics card they can use, each with its reason (crates/humanity-core/src/test_gpu.rs left_out).
const GPU_LEFT_OUT_FILE = path.join(ROOT, "target", "lib-tests", "gpu-left-out.txt");
// Which test holds the GPU turn (src/renderer/test_gpu.rs writes it; point 6).
const GPU_TURN_FILE = path.join(ROOT, "target", "lib-tests", "gpu-turn.txt");
// The folder holding dxcompiler.dll and dxil.dll for the GPU tests (HUMANITY_DXC_DIR), or null.
const DXC_DIR = (() => {
  try {
    const found = require("./lib/dxc-dlls.js").findDxcDlls({ exe: path.join(ROOT, "target", "debug", "deps", "x.exe"), repo: ROOT });
    return found.found ? found.dir : null;
  } catch {
    return null;
  }
})();
const MAX_RERUNS = 5;
const DEFAULT_STALL_MIN = 15;

// Our options out, the test program's in.
const argv = process.argv.slice(2);
const opts = { force: false, verbose: false, runTimeoutMin: null, stallMin: DEFAULT_STALL_MIN, gpuAnyway: false, crates: [] };
const passthrough = [];
for (let i = 0; i < argv.length; i++) {
  const a = argv[i];
  if (a === "--force") opts.force = true;
  else if (a === "--verbose") opts.verbose = true;
  else if (a === "--gpu-anyway") opts.gpuAnyway = true;
  else if (a === "--crate") {
    const c = argv[++i];
    if (!c) {
      console.error("lib-tests: --crate needs a workspace member's name (the root Cargo.toml's [workspace] members: humanity-core, humanity-systems, humanity-engine, ...)");
      process.exit(2);
    }
    opts.crates.push(c);
  }
  else if (a === "--run-timeout-min") {
    opts.runTimeoutMin = Number(argv[++i]);
    if (!(opts.runTimeoutMin > 0)) {
      console.error("lib-tests: --run-timeout-min needs a number of minutes");
      process.exit(2);
    }
  } else if (a === "--stall-min") {
    opts.stallMin = Number(argv[++i]);
    if (!(opts.stallMin >= 0)) {
      console.error("lib-tests: --stall-min needs a number of minutes (0 = never)");
      process.exit(2);
    }
  } else passthrough.push(a);
}
const full = L.isFullRun(passthrough) && !opts.crates.length;
// The test program's own -q or --format: its output is shown as it is and not read for names.
const ownFormat = passthrough.some((a) => a === "-q" || a === "--quiet" || a.startsWith("--format"));
const compact = !opts.verbose && !ownFormat;

/** The operator's GPU-heavy programs running now (point 4). HOS_LIB_TESTS_GPU_APPS is for
 *  scripts/tests/lib-tests-policy.test.js: a comma-separated list standing in for the machine's
 *  ("" = none), so a test never depends on what the operator happens to be playing. */
function gpuBusy() {
  if (process.env.HOS_LIB_TESTS_GPU_APPS != null)
    return process.env.HOS_LIB_TESTS_GPU_APPS.split(",").map((s) => s.trim()).filter(Boolean);
  try {
    const MG = require("./lib/machine-guard.js");
    return [...new Set(MG.operatorApps().map((p) => p.name || MG.GAME))];
  } catch (e) {
    console.error(`lib-tests: could not list the operator's programs (${e.message}); the GPU tests run`);
    return [];
  }
}
const busy = opts.gpuAnyway ? [] : gpuBusy();

function fmtTime(iso) {
  const d = new Date(iso);
  return isNaN(d) ? String(iso) : d.toLocaleString("en-GB", { hour12: false });
}

// The checkout the tests are built from and read, for every run (point 3's proof, 2026-11-21): a
// failure is called a flake, and a full pass recorded, only if it is the same afterwards.
let identity = null;
try {
  identity = L.treeIdentity(ROOT);
} catch (e) {
  console.error(`lib-tests: could not read the tree's identity (${e.message}); ${full ? "the pass will not be recorded, and " : ""}a failure that passes alone cannot be proven a flake`);
}

// 1. The refusal: this exact tree already passed the full suite.
// A pass on this tree that left out the GPU tests (point 4): only they are left to run.
let partialPass = null;
if (full) {
  const last = L.readJson(PASS_FILE);
  if (identity && last && last.identity && last.identity.hash === identity.hash && !opts.force) {
    const changed = identity.dirty.length ? ` + ${identity.dirty.length} changed file(s)` : "";
    const left = Array.isArray(last.gpu_skipped) ? last.gpu_skipped : [];
    const what = left.length ? `the full suite, except ${left.length} test(s) that open a GPU device,` : "the full suite";
    if (!left.length || busy.length) {
      console.log(`lib-tests: SKIPPED. This exact tree already passed ${what} at ${fmtTime(last.at)}:`);
      console.log(`  ${last.result || "(no summary)"}${last.run_s != null ? `, in ${last.run_s} s` : ""}`);
      console.log(`  tree ${identity.head_tree.slice(0, 12)}${changed}, ${identity.rustc}, features ${identity.features}`);
      if (last.flaky && last.flaky.length) console.log(`  (that pass had ${last.flaky.length} flaky test(s): ${last.flaky.join(", ")})`);
      if (left.length) {
        console.log(`Those ${left.length} stood down for ${last.gpu_busy || "a GPU game"}, and ${busy.join(", ")} is running now, so they would stand down again:`);
        for (const n of left) console.log(`  ${n}`);
        console.log("When it has closed, run this again: it runs just those. (--gpu-anyway runs them beside it; they may hang the run.)");
      } else {
        console.log("Running it again on unchanged code proves nothing new (CLAUDE.md). To run it anyway:");
        console.log("  node scripts/lib-tests.js --force        (just test-lib --force)");
      }
      process.exit(0);
    }
    partialPass = last;
    console.log(`lib-tests: this exact tree passed the full suite at ${fmtTime(last.at)} except ${left.length} test(s) that open a GPU device, which stood down for ${last.gpu_busy || "a GPU game"}; running just those now:`);
    for (const n of left) console.log(`  ${n}`);
  }
}
if (busy.length) {
  console.log(`lib-tests: ${busy.join(", ")} is running: every test that opens a GPU device stands down (crates/humanity-core/src/test_gpu.rs), and is named after the run. --gpu-anyway runs them beside it (they may hang the run).`);
}
// What the test program is asked to run: the GPU tests a partial pass left, or what was asked for.
const runArgs = partialPass ? [...partialPass.gpu_skipped, "--exact", ...L.nonSelecting(passthrough)] : passthrough;

// 2. The build slot's wrapper, when this machine has one, must be current before cargo runs it.
if (!GIVEN_EXES) spawnSync(process.execPath, [path.join(__dirname, "build-slot.js"), "ensure"], { cwd: ROOT, stdio: "inherit" });

// 3. Build the test programs, one per workspace member: [{ name, exe }], in cargo's order.
/** Each member's folder (package name -> folder), from cargo metadata: its test program runs there
 * (programDir), as `cargo test` runs it. */
const MEMBER_DIR = new Map();
/** Test program -> the folder it runs in. */
const PROGRAM_DIR = new Map();
/** Where a test program runs, and the CARGO_MANIFEST_DIR it is given: its member's folder, as
 * `cargo test` (and so `just verify-relay`) does. Until 2026-11-02 every program ran from the repo
 * root, which hid four tests of the crates cut at the crate split's rung 2 that read data/ from
 * where they were started: they passed here and failed under `cargo test`. A program given with
 * --exe, or of a member cargo metadata did not name, runs from the repo root. */
function programDir(exe) {
  return PROGRAM_DIR.get(exe) || ROOT;
}

/** The workspace's members with a library (cargo metadata), the --crate ones if any were named. */
function members() {
  const r = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], { cwd: ROOT, encoding: "utf8", maxBuffer: 1 << 28 });
  if (r.status !== 0) {
    console.error(`lib-tests: cargo metadata failed:\n${r.stderr}`);
    process.exit(1);
  }
  const meta = JSON.parse(r.stdout);
  const all = P.membersOf(meta);
  for (const [name, dir] of P.memberDirs(meta)) MEMBER_DIR.set(name, dir);
  for (const c of opts.crates) {
    if (!all.includes(c)) {
      console.error(`lib-tests: "${c}" is not a member of the workspace (${all.join(", ")})`);
      process.exit(2);
    }
  }
  return opts.crates.length ? all.filter((m) => opts.crates.includes(m)) : all;
}

/** One cargo build (--message-format=json): the test programs its messages name, by package (Map).
 * The compiler's diagnostics are shown as rustc renders them. A failed build exits, unless
 * `soft`: then { exes, status, lnk1318 } comes back, lnk1318 saying the linker hit BUG-174's limit. */
function cargoBuild(args, { soft = false } = {}) {
  const build = spawnSync("cargo", args, { cwd: ROOT, stdio: ["ignore", "pipe", "inherit"], encoding: "utf8", maxBuffer: 1 << 30 });
  if (build.error) {
    console.error("lib-tests:", build.error.message);
    process.exit(1);
  }
  // Cargo's own messages go to stdout as JSON; anything else there (the build slot's lines) is
  // passed on to the reader.
  const lines = (build.stdout || "").split("\n");
  const { exes, other } = P.testPrograms(lines);
  for (const l of other) console.log(l);
  let lnk1318 = false;
  for (const l of lines) {
    if (!l.startsWith('{"reason":"compiler-message"')) continue;
    try {
      const m = JSON.parse(l).message;
      if (m && m.rendered) process.stderr.write(m.rendered);
      if (m && /LNK1318/.test(m.rendered || m.message || "")) lnk1318 = true;
    } catch {
      /* not a cargo message */
    }
  }
  if (build.status !== 0 && !soft) process.exit(build.status === null ? 1 : build.status);
  return soft ? { exes, status: build.status, lnk1318 } : exes;
}

function buildTestPrograms() {
  if (GIVEN_EXES) return GIVEN_EXES.map((exe, i) => ({ name: GIVEN_EXES.length > 1 ? `program ${i + 1}` : "the library", exe }));
  const want = members();
  const json = "--message-format=json";
  // Every member's program in ONE cargo build: one feature unification, so the core is compiled
  // once per edit and the members' programs compile side by side.
  const one = cargoBuild(["test", ...want.flatMap((m) => ["-p", m]), "--features", "native", "--lib", "--no-run", json], { soft: true });
  const exes = new Map(one.exes);
  if (one.status !== 0) {
    if (!(one.lnk1318 && process.platform === "win32" && want.includes(BIG))) process.exit(one.status === null ? 1 : one.status);
    // BUG-174's limit came back: the engine's program again, linked without its debug file.
    console.log(`lib-tests: the linker hit LNK1318 (BUG-174) on ${BIG}'s test program; building it again without a debug file (/DEBUG:NONE)`);
    const small = want.filter((m) => m !== BIG && !exes.has(m));
    if (small.length) for (const [k, v] of cargoBuild(["test", ...small.flatMap((m) => ["-p", m]), "--features", "native", "--lib", "--no-run", json])) exes.set(k, v);
    for (const [k, v] of cargoBuild(["rustc", "-p", BIG, "--features", "native", "--lib", "--profile", "test", json, "--", "-C", "link-arg=/DEBUG:NONE"])) exes.set(k, v);
  }
  const missing = want.filter((m) => !exes.has(m));
  if (missing.length) {
    console.error(`lib-tests: cargo built no test program for ${missing.join(", ")} (its messages named ${[...exes.keys()].join(", ") || "none"})`);
    process.exit(1);
  }
  for (const name of want) if (MEMBER_DIR.has(name)) PROGRAM_DIR.set(exes.get(name), MEMBER_DIR.get(name));
  return want.map((name) => ({ name, exe: exes.get(name) }));
}

// The lines libtest prints per test (its pretty format): a result (scripts/lib/test-pass-ledger.js,
// which the rerun's proof reads too), and the 60-second warning.
const RESULT_RE = L.RESULT_RE;
const WARNED_RE = /test (\S+) has been running for over \d+ seconds/;
const RUNNING_RE = /^running (\d+) tests?$/;

/** The environment the test program gets: its member's folder (programDir), and the GPU note when
 * his game runs. */
function programEnv(dir) {
  const env = { ...process.env, CARGO_MANIFEST_DIR: dir };
  delete env.HUMANITY_TEST_GPU_BUSY;
  delete env.HUMANITY_TEST_GPU_SKIPPED;
  env.HUMANITY_TEST_GPU_TURN = GPU_TURN_FILE;
  env.HUMANITY_TEST_GPU_LEFT_OUT = GPU_LEFT_OUT_FILE;
  // A test that boots the whole game builds its state on the test's own thread, which Rust gives 2 MB; the app's first thread has 8
  // (build.rs, BUG-806). The same here, or such a test ends the whole program and no test after it runs (BUG-844, 2026-12-28).
  if (!env.RUST_MIN_STACK) env.RUST_MIN_STACK = "8388608";
  // The GPU tests run on DX12, as the game does (src/renderer/test_gpu.rs): hand them the fast
  // shader compiler the game uses, found where the rigs find it (beside the exe, the repo root,
  // or a worktree's main checkout), or FXC spends minutes on a big pipeline.
  if (!env.HUMANITY_DXC_DIR && DXC_DIR) env.HUMANITY_DXC_DIR = DXC_DIR;
  if (busy.length) {
    env.HUMANITY_TEST_GPU_BUSY = busy.join(", ");
    env.HUMANITY_TEST_GPU_SKIPPED = GPU_SKIPPED_FILE;
  }
  return env;
}

/**
 * Run the test program, its output shown as it comes AND kept. When `compact`, each "test x ...
 * ok" line is shown as one mark (. i F), the way -q prints; unless the program was given its own
 * format, every result line is read, so the tests that finished are known (`done`). A program that
 * prints nothing for opts.stallMin minutes is stopped (`stalled`), and so is one running past
 * `timeoutMin` (`timedOut`). Resolves { code, out, stdout, stderr, timedOut, stalled, secs, done,
 * warned, parsed, hang }: `out` is both streams as they arrived (the log), each stream alone beside
 * it, and every line-reader reads one stream (point 10).
 */
function runProgram(exe, args, timeoutMin) {
  return new Promise((resolve) => {
    const t0 = Date.now();
    const c = spawn(exe, args, { cwd: programDir(exe), env: programEnv(programDir(exe)), stdio: ["inherit", "pipe", "pipe"] });
    // Whole characters per chunk, so a chunk boundary never splits one into two garbled halves.
    c.stdout.setEncoding("utf8");
    c.stderr.setEncoding("utf8");
    const parsed = !ownFormat;
    const done = new Set();
    const warned = new Set();
    let total = null;
    let marks = 0;
    let midLine = false; // the screen's last line is a row of marks with no newline yet
    const say = (text) => {
      if (midLine) process.stdout.write("\n");
      midLine = false;
      process.stdout.write(text + "\n");
    };
    const mark = (ch) => {
      process.stdout.write(ch);
      midLine = true;
      marks++;
      if (marks % 88 === 0) {
        process.stdout.write(total ? ` ${marks}/${total}\n` : "\n");
        midLine = false;
      }
    };
    const onLine = (line) => {
      if (!parsed) return;
      const r = RESULT_RE.exec(line);
      const w = r ? null : WARNED_RE.exec(line);
      const n = r || w ? null : RUNNING_RE.exec(line.trim());
      if (r) done.add(r[1]);
      if (w) warned.add(w[1]);
      if (n) total = Number(n[1]);
      if (!compact) return; // already shown as it came
      if (r) {
        const before = line.slice(0, r.index);
        if (before.trim()) say(before);
        mark(r[2] === "ok" ? "." : r[2] === "FAILED" ? "F" : "i");
      } else say(line);
    };
    // Each stream split into lines on its own; `out`, both as they arrived, is only the log (point 10).
    const got = O.collector(onLine);
    // Stopping a program that has gone quiet (point 5), or run too long.
    let stalled = false;
    let timedOut = false;
    let stallTimer = null;
    let hang = null;
    const stop = () => {
      // Every thread's stack BEFORE it is stopped (2026-11-14), saved beside the run's log.
      hang = saveHang(exe, c.pid, got.out);
      c.kill();
      // A process that cannot be killed must not hang this script too.
      setTimeout(() => finish(1), 30 * 1000).unref();
    };
    const arm = () => {
      if (!opts.stallMin) return;
      clearTimeout(stallTimer);
      stallTimer = setTimeout(() => {
        stalled = true;
        stop();
      }, opts.stallMin * 60 * 1000);
    };
    arm();
    const timer = timeoutMin
      ? setTimeout(() => {
          timedOut = true;
          stop();
        }, timeoutMin * 60 * 1000)
      : null;
    c.stdout.on("data", (d) => {
      arm();
      if (!compact) process.stdout.write(d);
      got.add("stdout", d);
    });
    c.stderr.on("data", (d) => {
      arm();
      process.stderr.write(d);
      got.add("stderr", d);
    });
    let settled = false;
    const finish = (code, extra = "") => {
      if (settled) return;
      settled = true;
      clearTimeout(stallTimer);
      if (timer) clearTimeout(timer);
      got.end();
      if (extra) got.add("stderr", extra);
      if (compact && midLine) process.stdout.write("\n");
      const { out, stdout, stderr } = got;
      resolve({ code, out, stdout, stderr, timedOut, stalled, secs: Math.round((Date.now() - t0) / 1000), done, warned, parsed, hang });
    };
    c.on("error", (e) => finish(1, String(e)));
    c.on("close", (code) => finish(code === null ? 1 : code));
  });
}

/**
 * A test program that went quiet (or ran past its limit), before it is stopped (2026-11-14): its
 * output so far as a log, and every thread's stack beside it (scripts/lib/stack-dump.js). libtest
 * names each test's thread after its test, so the dump says which test is stuck, and where; the
 * GPU-hang investigation of that day found a freeze is one thread dump away from an answer.
 */
function saveHang(exe, pid, out) {
  const d = new Date();
  const two = (n) => String(n).padStart(2, "0");
  const stamp = `${d.getFullYear()}${two(d.getMonth() + 1)}${two(d.getDate())}-${two(d.getHours())}${two(d.getMinutes())}${two(d.getSeconds())}`;
  const base = path.join(ROOT, "target", "lib-tests", `hang-${stamp}-${path.basename(exe).replace(/\.exe$/i, "")}`);
  fs.mkdirSync(path.dirname(base), { recursive: true });
  fs.writeFileSync(`${base}.log`, out);
  console.error(`\nlib-tests: the test program went quiet; dumping every thread's stack before stopping it...`);
  const dump = SD.dumpStacks(pid, `${base}.stacks.txt`);
  return { log: `${base}.log`, stacks: dump.file, ok: dump.ok, error: dump.error, ms: dump.ms };
}

/** From a stack dump, each thread named after a test (libtest names them so), with its frames. */
function namedThreads(dumpText, names) {
  const out = [];
  let cur = null;
  for (const line of dumpText.split(/\r?\n/)) {
    const m = /^thread \d+ "(.*)":$/.exec(line);
    if (m) {
      cur = names.has(m[1]) ? { name: m[1], frames: [] } : null;
      if (cur) out.push(cur);
    } else if (cur && line.startsWith("    ")) cur.frames.push(line.trim());
  }
  return out;
}

/** The tests a run of `args` selects, in libtest's run order (by name), or null. */
function listTests(exe, args) {
  const keepArgs = [];
  for (let i = 0; i < args.length; i++) {
    const a = args[i];
    const flag = a.split("=")[0];
    if (L.SELECTING.has(flag) && flag !== "--list") {
      keepArgs.push(a);
      if (a === "--skip" && i + 1 < args.length) keepArgs.push(args[++i]);
    } else if (!a.startsWith("-")) keepArgs.push(a); // a name filter
    else if ((a === "--test-threads" || a === "--format" || a === "--color" || a === "-Z" || a === "--logfile") && i + 1 < args.length) i++;
  }
  const r = spawnSync(exe, [...keepArgs, "--list", "--format", "terse"], { cwd: programDir(exe), env: programEnv(programDir(exe)), encoding: "utf8", maxBuffer: 1 << 28 });
  if (r.status !== 0) return null;
  return String(r.stdout)
    .split(/\r?\n/)
    .map((l) => /^(.+): test$/.exec(l))
    .filter(Boolean)
    .map((m) => m[1])
    .sort();
}

/** How many tests libtest runs at once for these arguments. */
function threadCount(args) {
  for (let i = 0; i < args.length; i++) {
    if (args[i] === "--test-threads" && i + 1 < args.length) return Number(args[i + 1]) || 1;
    if (args[i].startsWith("--test-threads=")) return Number(args[i].split("=")[1]) || 1;
  }
  if (Number(process.env.RUST_TEST_THREADS) > 0) return Number(process.env.RUST_TEST_THREADS);
  return typeof require("os").availableParallelism === "function" ? require("os").availableParallelism() : require("os").cpus().length;
}

/** Why a stopped run was stopped, and which tests were in flight (point 5). */
function hangReport(exe, args, res, why) {
  console.error("");
  console.error(`FAILED: ${why}, so it was stopped: a hung test (on 2026-11-01 one hung silently for two hours).`);
  const list = res.parsed ? listTests(exe, args) : null;
  const threads = threadCount(args);
  // A result line libtest began and never finished (point 10): with one thread, the test that was
  // running, said on its own line and first; with more, a finished test cut off mid-print, left out
  // of the suspects (scripts/lib/test-output.js, suspects).
  const { running, inFlight, finished } = O.suspects({ list, done: res.done, threads, half: O.halfLine(res) });
  if (running) console.error(`libtest runs one test at a time here and writes each name as the test starts: it had written "test ${running} ... " and never its result, so ${running} was running when it was stopped.`);
  if (list) {
    console.error(`${finished} of ${list.length} tests had finished. libtest starts tests in name order, at most ${threads} at a time, and prints each result only after its thread has EXITED, so the hung test is one of these ${inFlight.length}:`);
    for (const n of inFlight) console.error(`  ${n}${res.warned.has(n) ? "   (it said it had been running over 60 seconds)" : ""}`);
  } else if (res.warned.size) {
    console.error("Tests that said they had been running over 60 seconds:");
    for (const n of res.warned) console.error(`  ${n}`);
  }
  for (const l of gpuTurnReport(res)) console.error(l);
  if (res.hang) {
    // The stack dump taken before it was stopped (point 7): each test thread's frames, innermost first.
    const h = res.hang;
    if (h.ok) {
      const text = fs.existsSync(h.stacks) ? fs.readFileSync(h.stacks, "utf8") : "";
      const threads = namedThreads(text, new Set(list || [...res.warned]));
      for (const t of threads) {
        console.error(`Thread "${t.name}" when it was stopped (innermost first):`);
        for (const f of t.frames.slice(0, 16)) console.error(`    ${f}`);
        if (t.frames.length > 16) console.error(`    ... ${t.frames.length - 16} more in the dump`);
      }
      if (!threads.length) console.error("No thread was named after a test: the dump has every thread, by id.");
    } else console.error(`The stack dump failed (${h.error}).`);
    console.error(`Every thread's stack when it was stopped: ${h.stacks}`);
    console.error(`The run's output up to then: ${h.log}`);
  }
  console.error("A test thread that reports its result and then cannot exit stops ALL of libtest's output, its 60-second warnings included (scripts/lib-tests.js, point 5).");
  if (busy.length) console.error(`${busy.join(", ")} was running; the GPU tests stood down (crates/humanity-core/src/test_gpu.rs), so look past them.`);
  else console.error("If one of the operator's GPU games was running, this run did not know it (scripts/lib/operator-apps.json lists them).");
  console.error("Run the suspects alone, one at a time: node scripts/lib-tests.js <name> --exact --verbose");
}

/**
 * What the GPU turn says about a stopped or crashed run (point 6): the lines the GPU helper's
 * watchdog wrote straight to stderr (it names a test that has held the GPU too long, even while
 * libtest prints nothing), and who held the turn last, from GPU_TURN_FILE. The watchdog lines come
 * from the run's stderr alone, each on a line of its own (point 10).
 */
function gpuTurnReport(res) {
  const lines = O.watchdogLines(res).map((l) => `  ${l}`);
  let turn = null;
  try {
    turn = fs.readFileSync(GPU_TURN_FILE, "utf8").trim();
  } catch {}
  const m = turn && /^(\d+) (held|free) (.*)$/.exec(turn);
  if (m) {
    const when = new Date(Number(m[1])).toLocaleTimeString("en-GB", { hour12: false });
    if (m[2] === "held") lines.push(`The GPU turn was HELD by ${m[3]} (since ${when}): that test was still running on the GPU (src/renderer/test_gpu.rs).`);
    else lines.push(`No test held the GPU turn; the last one was ${m[3]}, given back at ${when} (src/renderer/test_gpu.rs).`);
  } else if (turn) lines.push(`The GPU turn file says: ${turn}`);
  return lines;
}

/** The tests that stood down for the GPU game in this run (point 4), each once, by name. */
const gpuSkipped = () => linesOf(GPU_SKIPPED_FILE);

/** A file's lines, each once, in order of the alphabet; none when there is no such file. */
function linesOf(file) {
  try {
    return [...new Set(fs.readFileSync(file, "utf8").split(/\r?\n/).map((s) => s.trim()).filter(Boolean))].sort();
  } catch {
    return [];
  }
}

/** Say which tests found no graphics card they can use: libtest counts them as passed. (Where HUMANITY_TEST_GPU_REQUIRED is set,
 *  as on GitHub, they fail instead.) */
function leftOutBanner() {
  const why = new Map();
  for (const [name, reason] of linesOf(GPU_LEFT_OUT_FILE).map((l) => l.split("\t"))) why.set(reason, [...(why.get(reason) || []), name]);
  for (const [reason, names] of why)
    banner([`LEFT OUT: ${names.length} test(s) that need a graphics card tested nothing (${reason}); libtest counts them as passed:`, ...names.map((n) => `  ${n}`)]);
}

/** The "test result:" summary line of a run, or null. */
const summaryOf = (out) => {
  const m = String(out).match(/^test result: .*$/gm);
  return m ? m[m.length - 1].trim() : null;
};

/** The "---- name stdout ----" block of one failure (the first lines), for the ledger. */
function failureExcerpt(out, name) {
  const lines = String(out).split(/\r?\n/);
  const i = lines.findIndex((l) => l === `---- ${name} stdout ----`);
  if (i < 0) return null;
  const block = [];
  for (let k = i + 1; k < lines.length && block.length < 12; k++) {
    if (lines[k].startsWith("---- ") || lines[k] === "failures:") break;
    block.push(lines[k]);
  }
  return block.join("\n").trim();
}

/** The arguments a rerun keeps: everything but name filters, --skip and --exact (it adds its own),
 * and -q / --format (2026-11-21): the rerun's proof reads libtest's own "test <name> ... ok" line,
 * which -q and the other formats do not print. */
function rerunArgs(args) {
  const out = [];
  for (let i = 0; i < args.length; i++) {
    const a = args[i];
    if (a === "--skip" || a === "--format") {
      i++;
      continue;
    }
    if (a.startsWith("--skip=") || a.startsWith("--format=") || a === "--exact" || a === "-q" || a === "--quiet") continue;
    if (!a.startsWith("-")) continue; // a name filter
    out.push(a);
    if ((a === "--test-threads" || a === "--format" || a === "--color" || a === "-Z" || a === "--logfile") && i + 1 < args.length) out.push(args[++i]);
  }
  return out;
}

function banner(lines) {
  const bar = "!".repeat(78);
  console.log("");
  console.log(bar);
  for (const l of lines) console.log(`!! ${l}`);
  console.log(bar);
  console.log("");
}

function recordPass(result, secs, flaky, skipped = []) {
  if (!full || !identity) return;
  // Point 9: only a pass of the checkout as it was throughout (one read after the run).
  const moved = changedSinceStart([]);
  if (moved.length) {
    console.log("lib-tests: the suite passed, but the checkout changed while it ran, so the pass is NOT recorded (it was a pass of neither version):");
    for (const l of moved) console.log(`  ${l}`);
    console.log("The next full run runs.");
    return;
  }
  const rec = { at: new Date().toISOString(), identity, result, run_s: secs, flaky };
  // A pass without the GPU tests (point 4) says which, so the next run on this tree runs just them.
  if (skipped.length) Object.assign(rec, { gpu_skipped: skipped, gpu_busy: busy.join(", ") });
  try {
    L.writeJsonAtomic(PASS_FILE, rec);
  } catch (e) {
    console.error(`lib-tests: could not record the pass (${e.message})`);
  }
}

/** Say loudly which tests stood down for the GPU game, and what happens to them (point 4). */
function gpuBanner(skipped) {
  if (!skipped.length) return;
  banner([
    `GPU TESTS NOT RUN: ${skipped.length} test(s) open a GPU device and stood down, because ${busy.join(", ")} is running`,
    "(beside it a GPU test can hang the whole run, silently: crates/humanity-core/src/test_gpu.rs):",
    ...skipped.map((n) => `  ${n}`),
    "libtest counts them as passed; they did nothing.",
    full
      ? `The pass is recorded WITHOUT them: once it has closed, run this again on the same tree and it runs just these ${skipped.length}.`
      : `Run them once it has closed: node scripts/lib-tests.js ${skipped.join(" ")} --exact`,
  ]);
}

/** The summary to record: every program's run as one line (scripts/lib/lib-test-programs.js), and a
 * partial pass's own completed by the GPU tests it left. `runs`: [{ name, stdout }]. */
function resultLine(runs, extra = "") {
  const own = P.combinedSummary(runs.map((r) => ({ name: r.name, summary: summaryOf(r.stdout) }))) || "(no summary)";
  const line = partialPass ? `${partialPass.result || "(no summary)"}; then its ${partialPass.gpu_skipped.length} GPU test(s): ${own}` : own;
  return line + extra;
}

/** A test program's size and modified time, or null: a relink changes both (point 3's proof). */
function exeStamp(exe) {
  try {
    const st = fs.statSync(exe);
    return `${st.size}:${st.mtimeMs}`;
  } catch {
    return null;
  }
}
/** Each test program's stamp as it was built, before any ran. */
const BUILT_STAMPS = new Map();

/**
 * What changed since the run began, as lines a person reads ([] = nothing): the checkout (its tree
 * identity, read again now) and each of `exes` (test programs that failed, whose rerun used them).
 */
function changedSinceStart(exes) {
  const lines = [];
  for (const exe of exes) {
    if (exeStamp(exe) !== BUILT_STAMPS.get(exe)) lines.push(`${path.basename(exe)} (the test program was rebuilt or replaced after it ran, so the rerun ran another build)`);
  }
  let now = null;
  try {
    now = L.treeIdentity(ROOT);
  } catch {}
  return [...lines, ...L.identityDiff(identity, now)];
}

/** The name filters among the test program's arguments (not flags, nor a flag's value). */
function nameFilters(args) {
  const out = [];
  for (let i = 0; i < args.length; i++) {
    const a = args[i];
    if (a.startsWith("-")) {
      if (/^(--skip|--test-threads|--format|--color|-Z|--logfile)$/.test(a)) i++;
      continue;
    }
    out.push(a);
  }
  return out;
}

/**
 * Point 8: a run in which no test ran is not a pass. null when tests ran (or it cannot be told: a
 * program printed no result line, or --list was asked for); else the lines saying why, in words.
 */
function nothingRan(runs, args) {
  if (args.some((a) => a === "--list")) return null;
  const counts = runs.map((r) => L.resultCounts(r.stdout));
  if (counts.some((c) => !c)) return null;
  if (counts.reduce((n, c) => n + c.passed + c.failed, 0) > 0) return null;
  const ignored = counts.reduce((n, c) => n + c.ignored, 0);
  const filters = nameFilters(args);
  if (!filters.length && !ignored) return [`NOTHING RAN: the test program${runs.length > 1 ? "s ran" : " ran"} no test at all, so this is not a pass.`];
  const what = filters.length ? filters.map((f) => `"${f}"`).join(" or ") : "the run";
  const where = runs.length > 1 ? ` in any of the ${runs.length} test programs (${runs.map((r) => r.name).join(", ")})` : "";
  const again = `node scripts/lib-tests.js ${filters.join(" ")}`;
  if (ignored) {
    return [
      `NOTHING RAN: ${what} matched ${ignored} test(s), every one #[ignore]d, so this is not a pass.`,
      "An ignored test runs only when asked: add --ignored (just those) or --include-ignored (those and the rest):",
      `  ${again} --ignored`,
    ];
  }
  const lines = [`NOTHING RAN: no test matched ${what}${where}, so this is not a pass.`];
  lines.push("A filter is a plain piece of a test's name, not a pattern: each is looked for exactly as written.");
  const odd = filters.filter((f) => /[|*+?()[\]^$\\]/.test(f));
  if (odd.length) lines.push(`(${odd.map((f) => `"${f}"`).join(", ")}: a | * ? ( ) [ ] ^ $ or \\ is looked for as that very character; a filter has no "or" and no wildcard.)`);
  if (args.includes("--exact")) lines.push("With --exact a filter must be a test's WHOLE name: its path inside its own crate, such as i18n::tests::every_placeholder_is_double_braced.");
  lines.push("To run the tests matching any of several pieces, give each as its own word: node scripts/lib-tests.js net::webrtc kdf::");
  lines.push("To see which names a piece matches: node scripts/lib-tests.js <piece> --list");
  return lines;
}

async function main() {
  // What the build and the tests write goes into one folder outside the system's temp folder, deleted at the end.
  require("./lib/scratch.js").strict("lib-tests");
  require("./lib/measuring.js").wait("lib-tests");
  const programs = buildTestPrograms();
  for (const p of programs) BUILT_STAMPS.set(p.exe, exeStamp(p.exe));
  try {
    fs.mkdirSync(path.dirname(GPU_SKIPPED_FILE), { recursive: true });
    fs.writeFileSync(GPU_SKIPPED_FILE, "");
    fs.writeFileSync(GPU_LEFT_OUT_FILE, "");
    fs.rmSync(GPU_TURN_FILE, { force: true });
  } catch (e) {
    console.error(`lib-tests: could not clear ${GPU_SKIPPED_FILE} (${e.message})`);
  }
  // Every program, the same arguments, one after another.
  const runs = [];
  for (const p of programs) {
    if (programs.length > 1) console.log(`lib-tests: ${p.name} (${path.basename(p.exe)})`);
    const res = await runProgram(p.exe, runArgs, opts.runTimeoutMin);
    runs.push({ ...p, ...res });
    if (res.stalled || res.timedOut) {
      const whose = programs.length > 1 ? `${p.name}'s` : "the";
      hangReport(p.exe, runArgs, res, res.stalled ? `${whose} test program printed nothing for ${opts.stallMin} minutes` : `${whose} test RUN (not the build) went past ${opts.runTimeoutMin} minutes`);
      process.exit(1);
    }
  }
  const secs = runs.reduce((a, r) => a + r.secs, 0);
  // The programs' counts added up (not for a run that prints no result line, such as --list).
  if (programs.length > 1 && runs.some((r) => summaryOf(r.stdout))) console.log(`lib-tests: ${resultLine(runs)}`);
  if (runs.every((r) => r.code === 0)) {
    const none = nothingRan(runs, runArgs);
    if (none) {
      console.error("");
      for (const l of none) console.error(l);
      process.exit(1);
    }
    const skipped = gpuSkipped();
    gpuBanner(skipped);
    leftOutBanner();
    recordPass(resultLine(runs), secs, partialPass ? partialPass.flaky || [] : [], skipped);
    process.exit(0);
  }
  // The failures, each with the program it came from. A program that failed without naming a
  // failed test crashed or did not start: nothing to rerun.
  const failed = [];
  for (const r of runs) {
    if (r.code === 0) continue;
    const names = L.parseFailures(r.stdout);
    if (!names.length) {
      if (programs.length > 1) console.error(`lib-tests: ${r.name}'s test program exited ${r.code} without a list of failed tests`);
      // The GPU helper's watchdog stops the program when a test holds the GPU too long: say who.
      for (const l of gpuTurnReport(r)) console.error(l);
      process.exit(r.code);
    }
    for (const name of names) failed.push({ run: r, name });
  }
  const firstCode = runs.find((r) => r.code !== 0).code;
  if (failed.length > MAX_RERUNS) {
    console.log(`lib-tests: ${failed.length} tests failed: more than ${MAX_RERUNS} is not a timing flake, so none is run again.`);
    process.exit(firstCode);
  }
  console.log(`lib-tests: ${failed.length} test(s) failed; running each once more, alone, to tell a timing flake from a real failure:`);
  // Rerun alone and passed (proven to have run it), rerun alone and failed, rerun exited 0 unproven.
  const passed = [];
  const real = [];
  const noProof = [];
  for (const { run, name } of failed) {
    console.log(`lib-tests: again, alone: ${name}${programs.length > 1 ? ` (${run.name})` : ""}`);
    const args = [name, "--exact", ...rerunArgs(runArgs)];
    const again = await runProgram(run.exe, args, opts.runTimeoutMin);
    if (again.stalled || again.timedOut) {
      hangReport(run.exe, args, again, `${name}, run again alone, ${again.stalled ? `printed nothing for ${opts.stallMin} minutes` : `went past ${opts.runTimeoutMin} minutes`}`);
      process.exit(1);
    }
    // Point 3's proof, part one: the rerun ran THAT test and passed it (not merely exit 0).
    const proof = again.code === 0 ? L.passedAlone(again.stdout, name) : null;
    if (proof && proof.ok) passed.push({ run, name });
    else if (proof) noProof.push({ name, why: proof.why });
    else real.push(name);
  }
  // Part two: what they ran on is what the failure ran on (the checkout, and each program that
  // failed). Read once, after every rerun, so a change during the reruns counts too.
  const changed = passed.length ? changedSinceStart([...new Set(passed.map((p) => p.run.exe))]) : [];
  const flaky = changed.length ? [] : passed;
  if (changed.length) {
    banner([
      `NOT PROVEN A FLAKE: ${passed.length} test(s) failed in the run and passed alone, but what they ran on changed between the two:`,
      ...passed.map((f) => `  ${f.name}`),
      "What changed since the run began:",
      ...changed.map((l) => `  ${l}`),
      "A pass on other files or another build says nothing about the failure. Most often it is a REAL",
      "failure, corrected (or broken differently) while the suite was still running. So the run FAILS,",
      `and nothing is written to ${path.relative(ROOT, FLAKY_LEDGER)}.`,
      "Run it again on the files as they are now, the whole of it or just those:",
      `  node scripts/lib-tests.js ${argv.join(" ")}`.trimEnd(),
      `  node scripts/lib-tests.js ${passed.map((f) => f.name).join(" ")} --exact`,
    ]);
  }
  for (const { run, name } of flaky) {
    const entry = {
      at: new Date().toISOString(),
      test: name,
      first_failure: failureExcerpt(run.stdout, name),
      passed_alone: true,
      // Proven since 2026-11-21: the same checkout and the same build, and the rerun named it ok.
      same_inputs: true,
      tree: identity ? identity.head_tree.slice(0, 12) : null,
      rustc: identity ? identity.rustc : null,
      full_run: full,
    };
    if (programs.length > 1) entry.crate = run.name;
    try {
      fs.mkdirSync(path.dirname(FLAKY_LEDGER), { recursive: true });
      fs.appendFileSync(FLAKY_LEDGER, JSON.stringify(entry) + "\n");
    } catch (e) {
      console.error(`lib-tests: could not write ${FLAKY_LEDGER}: ${e.message}`);
    }
  }
  if (flaky.length) {
    banner([
      `FLAKY: ${flaky.length} test(s) failed in this run and PASSED when run again alone:`,
      ...flaky.map((f) => `  ${f.name}`),
      "Same files, same build, and the rerun named each one ok: a test whose result depends on timing",
      "or on its neighbours, not on the code under test.",
      `Recorded in ${path.relative(ROOT, FLAKY_LEDGER)} (one line each, with the first failure's message).`,
      real.length || noProof.length ? "" : "The run counts as PASSED. Fix the flake when you can: the ledger says how often it bites.",
    ].filter((l) => l !== ""));
  }
  if (real.length || noProof.length || changed.length) {
    gpuBanner(gpuSkipped());
    leftOutBanner();
    if (real.length) {
      console.log(`REAL FAILURE: ${real.length} test(s) failed and failed again alone:`);
      for (const n of real) console.log(`  ${n}`);
    }
    if (noProof.length) {
      console.log(`NOT PROVEN: ${noProof.length} test(s) failed, and the rerun alone exited 0 without proving it ran them:`);
      for (const f of noProof) console.log(`  ${f.name}: ${f.why}`);
    }
    process.exit(firstCode || 1);
  }
  const skipped = gpuSkipped();
  gpuBanner(skipped);
  leftOutBanner();
  recordPass(resultLine(runs, `; ${flaky.length} flaky, passed alone`), secs, flaky.map((f) => f.name), skipped);
  process.exit(0);
}

main().catch((e) => {
  console.error("lib-tests:", e.message);
  process.exit(1);
});
