// One whole batch of rig tests at a time, below normal priority (scripts/rig-tests.js).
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
