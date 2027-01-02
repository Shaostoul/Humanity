#!/usr/bin/env node
// `just rig-tests`: every scripts/tests/*.test.js under `node --test`, minus the files
// scripts/test-discovery.json excludes with a reason (2026-11-14; scripts/lib/test-discovery.js
// says why this is discovery and not a hand-kept list).
//
// Usage:
//   node scripts/rig-tests.js            run them all (one `node --test` with every file, as before)
//   node scripts/rig-tests.js --list     print the files it would run, one a line, and stop
//   node scripts/rig-tests.js --test-reporter=dot   any other --flag is handed to node --test
//
// ONE WHOLE BATCH AT A TIME on this computer, below normal priority (2026-12-23: two batches side by
// side took 5 of the 12 threads for 40 minutes while the operator edited a video, and starved a game).
// A second batch waits here for the first and says whose it waits for; GitHub's runner has nobody to wait for.
//
// Each test file's own header says what it proves; there is no second copy of that here.
"use strict";

const path = require("path");
const { spawnSync } = require("child_process");
const { discover, excludes } = require("./lib/test-discovery.js");
const LOCK = require("./lib/boot-lock.js");
const PLAT = require("./lib/platform.js");

const ROOT = path.resolve(__dirname, "..");
const DIR = path.join(ROOT, "scripts", "tests");

const argv = process.argv.slice(2);
const { names, problems } = discover({ dir: DIR, suffix: ".test.js", exclude: excludes("rig_tests") });
if (problems.length) {
  for (const p of problems) console.error("rig-tests: " + p);
  process.exit(1);
}
const files = names.map((n) => "scripts/tests/" + n);
if (argv.includes("--list")) {
  console.log(files.join("\n"));
  process.exit(0);
}
// The children start at this process's priority.
PLAT.lowerPriority(process.pid);
const turn = process.env.HUMANITY_TEST_BATCH_LOCK || path.join(path.dirname(LOCK.DEFAULT_PATH), "rig-tests.lock");
for (let said = false; ; ) {
  const got = LOCK.tryAcquire(turn, { rig: "rig-tests" });
  if (got.ok) break;
  // A lock file that cannot be written must not stop anybody from testing.
  if (!got.holder) {
    console.error("rig-tests: running without its turn: " + got.error);
    break;
  }
  if (!said) console.log("rig-tests: waiting for another whole batch to end: " + LOCK.describeHolder(got.holder));
  said = true;
  // Each look asks the system when the holder started (a PowerShell on Windows): not more often than this.
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 10000);
}
require("./lib/measuring.js").wait("rig-tests");
// What they write goes into one folder outside the system's temp folder, deleted at the end.
require("./lib/scratch.js").strict("rig-tests");
const r = spawnSync(process.execPath, ["--test", ...argv, ...files], { cwd: ROOT, stdio: "inherit", windowsHide: true });
if (r.error) {
  console.error("rig-tests: could not start node --test: " + r.error.message);
  process.exit(1);
}
process.exit(r.status === null ? 1 : r.status);
