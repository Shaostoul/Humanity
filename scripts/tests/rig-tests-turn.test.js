// One whole batch of rig tests at a time, below normal priority, and no file that hangs without a word (scripts/rig-tests.js).
//
// Run: node --test scripts/tests/rig-tests-turn.test.js
//
// Seen red 2026-12-23 with rig-tests.js as it was: "it said whose turn it waits for" (it started at once).
"use strict";
const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawn } = require("node:child_process");
const LOCK = require("../lib/boot-lock.js");

const RUN = path.join(__dirname, "..", "rig-tests.js");

test("a second whole batch waits for the first, and runs below normal priority", async () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_rig_turn_"));
  const lock = path.join(dir, "turn.lock");
  assert.ok(LOCK.tryAcquire(lock, { rig: "the first batch" }).ok);
  // A name no test has, so once it has its turn it runs the files and no test in them.
  const child = spawn(process.execPath, [RUN, "--test-only", "--test-name-pattern=no test has this name", "--test-concurrency=1"], {
    env: { ...process.env, HUMANITY_TEST_BATCH_LOCK: lock, NODE_TEST_CONTEXT: "" },
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
  try {
    let said = "";
    const line = new Promise((resolve) => {
      const take = (b) => { said += b; if (/\n/.test(said)) resolve(); };
      child.stdout.on("data", take);
      child.stderr.on("data", take);
      child.on("exit", resolve);
      setTimeout(resolve, 90000).unref();
    });
    await line;
    assert.match(said, /waiting for another whole batch to end: the first batch pid \d+/, "it said whose turn it waits for");
    assert.ok(os.getPriority(child.pid) >= os.constants.priority.PRIORITY_BELOW_NORMAL, "and it runs below normal priority");
    assert.strictEqual(child.exitCode, null, "and it is still waiting");
  } finally {
    child.kill();
    LOCK.release(lock);
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// Seen red 2027-01-01 with rig-tests.js as it was: "the run ended" (it waits for such a file without end, as it did that day for two). And
// 2027-01-02 with the program that runs the files counted as the first of them ("the run itself goes on to its end"): node gives it that
// file's name, so after ten minutes the whole run was stopped, and nobody read which tests had failed.
test("a file that never ends is named and stopped, and the others are run", async () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_rig_limit_"));
  const file = (name, text) => { const at = path.join(dir, name + ".test.js"); fs.writeFileSync(at, 'const { test } = require("node:test");\n' + text); return at; };
  const files = [
    file("first", 'test("first passes", () => {});'),
    file("held-open", 'setInterval(() => {}, 1000); test("held open passes", () => {});'),
    file("stuck", 'test("stuck", () => { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0); });'),
    file("well", 'test("well passes", () => {});'),
  ];
  const env = { ...process.env, HUMANITY_TEST_FILE_MINUTES: "0.15" };
  delete env.NODE_TEST_CONTEXT; // set, even to nothing, node runs no file from within a test
  const child = spawn(process.execPath, [RUN, "--test-reporter=tap", ...files], {
    env,
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
  let said = "";
  child.stdout.on("data", (b) => { said += b; });
  child.stderr.on("data", (b) => { said += b; });
  const code = await new Promise((r) => { const end = setTimeout(() => r("still running"), 90000); child.on("close", (c) => { clearTimeout(end); r(c); }); });
  if (code === "still running") require("../lib/platform.js").killTree(child.pid);
  try {
    assert.strictEqual(code, 1, "the run ended, and failed: " + said);
    for (const f of ["held-open", "stuck"]) assert.match(said, new RegExp(`${f}\\.test\\.js has not ended after 0\\.15 minutes and is stopped`), f + " is named");
    assert.doesNotMatch(said, /(well|first)\.test\.js has not ended/);
    assert.match(said, /^# pass \d+/m, "the run itself goes on to its end");
    assert.match(said, /ok \d+ - well passes/, "the others are run");
    assert.match(said.trim().split("\n").pop(), /NEVER ENDED.*(held-open|stuck).*(held-open|stuck)/, "both stand in the last line");
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
