#!/usr/bin/env node
// `just rig-tests`: every scripts/tests/*.test.js under `node --test`, minus the files
// scripts/test-discovery.json excludes with a reason (2026-11-14; scripts/lib/test-discovery.js
// says why this is discovery and not a hand-kept list).
//
// Usage:
//   node scripts/rig-tests.js            run them all (one `node --test` with every file, as before)
//   node scripts/rig-tests.js maps-look-web page-guide-web   only these (a name, or the path of a test file)
//   node scripts/rig-tests.js --list     print the files it would run, one a line, and stop
//   node scripts/rig-tests.js --test-reporter=dot   any other --flag is handed to node --test;
//                                        --test-shard=1/2 runs every other file (GitHub's two halves, verify.yml)
//
// ONE WHOLE BATCH AT A TIME on this computer, below normal priority (2026-12-23: two batches side by
// side took 5 of the 12 threads for 40 minutes while the operator edited a video, and starved a game).
// A second batch waits here for the first and says whose it waits for; GitHub's runner has nobody to wait for.
//
// A FILE THAT HAS NOT ENDED AFTER ITS LIMIT IS NAMED AND STOPPED (scripts/lib/test-file-limit.js): 20 minutes here, where a
// busy PC makes the slowest file (4 minutes on GitHub's machine) several times slower, 10 on GitHub, whose job ends at 25.
// HUMANITY_TEST_FILE_MINUTES sets another.
//
// THE WEBSITE'S PAGES ARE TESTED AS THE SERVERS SEND THEM, without our comments (scripts/bare-web.js, 2027-01-02): the copies are
// made once here, and scripts/phone-web.js serves them. HOS_WEB_DIR, another copy of web/ to see a test red on it, goes before.
//
// Each test file's own header says what it proves; there is no second copy of that here.
"use strict";

const fs = require("fs");
const path = require("path");
const { spawn } = require("child_process");
const LIMIT = require("./lib/test-file-limit.js");
const { discover, excludes } = require("./lib/test-discovery.js");
const LOCK = require("./lib/boot-lock.js");
const PLAT = require("./lib/platform.js");

const ROOT = path.resolve(__dirname, "..");
const DIR = path.join(ROOT, "scripts", "tests");

const argv = process.argv.slice(2).filter((a) => a.startsWith("-"));
const asked = process.argv.slice(2).filter((a) => !a.startsWith("-"));
const { names, problems } = discover({ dir: DIR, suffix: ".test.js", exclude: excludes("rig_tests") });
if (problems.length) {
  for (const p of problems) console.error("rig-tests: " + p);
  process.exit(1);
}
const files = !asked.length ? names.map((n) => "scripts/tests/" + n) : asked.map((a) => {
  const at = [a, `scripts/tests/${a}`, `scripts/tests/${a}.test.js`].find((f) => f.endsWith(".test.js") && fs.existsSync(path.resolve(ROOT, f)));
  if (!at) { console.error(`rig-tests: no test file ${a}`); process.exit(1); }
  return at;
});
if (argv.includes("--list")) {
  console.log(files.join("\n"));
  process.exit(0);
}
// The children start at this process's priority.
PLAT.lowerPriority(process.pid);
const turn = process.env.HUMANITY_TEST_BATCH_LOCK || path.join(path.dirname(LOCK.DEFAULT_PATH), "rig-tests.lock");
for (let said = false; !asked.length; ) { // a few files by name need no turn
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
const minutes = Number(process.env.HUMANITY_TEST_FILE_MINUTES) || (process.env.GITHUB_ACTIONS ? 10 : 20);
const running = fs.mkdtempSync(path.join(require("./lib/scratch.js").dir(), "hum_test_files_"));
const light = fs.mkdtempSync(path.join(require("./lib/scratch.js").dir(), "hum_light_web_"));
const sent = !process.env.HOS_WEB_DIR && require("./bare-web.js").make(light) ? { HOS_WEB_SENT: light } : {};
const child = spawn(process.execPath, ["--require", require.resolve("./lib/test-file-limit.js"), "--test", ...argv, ...files],
  { cwd: ROOT, stdio: "inherit", windowsHide: true, env: { ...process.env, ...sent, [LIMIT.DIR]: running } });
const stopped = [];
const look = setInterval(() => {
  for (const f of LIMIT.late(running, minutes * 60000)) {
    const name = path.relative(ROOT, f.file).replace(/\\/g, "/");
    stopped.push(name);
    console.error(`rig-tests: ${name} has not ended after ${+minutes.toFixed(2)} minutes and is stopped: a wait in it never ends, or something it opened is still open (a browser, a server, a timer).`);
    PLAT.killTree(f.pid);
  }
}, Math.min(5000, minutes * 15000));
child.on("error", (e) => {
  console.error("rig-tests: could not start node --test: " + e.message);
  process.exit(1);
});
child.on("exit", (code) => {
  clearInterval(look);
  for (const d of [running, light]) fs.rmSync(d, { recursive: true, force: true });
  // Once more at the end, where somebody looks first.
  if (stopped.length) console.error(`rig-tests: NEVER ENDED, stopped after ${+minutes.toFixed(2)} minutes: ${stopped.join(", ")}`);
  process.exit(stopped.length ? 1 : code === null ? 1 : code);
});
