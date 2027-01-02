"use strict";
// A LIMIT FOR EACH TEST FILE, AND ITS NAME WHEN IT HANGS (2027-01-01).
//
// WHY: that day two test files never ended on a busy PC, and the whole run stood still without a word about which.
// Node's `--test-timeout` is for each test, not for the file: a file whose tests are through but that holds something
// open (a browser, a server, a timer) is waited for without end (tried on 24.13: 60 s with a limit of 10, and no word).
//
// So each test file's process writes down here that it runs (this file is loaded into it first, `--require`), and the
// runner looks: one that has run for longer than the limit is named and stopped, whatever it is doing. The rest goes on.
const fs = require("fs");
const path = require("path");

const DIR = "HUMANITY_TEST_FILES_RUNNING"; // the folder where each running file has its entry, named by its process id

// In a test file's own process: here from now until its end. The program that starts them (`--test`) is none, though node names it after the first.
const file = process.argv[1] || "";
if (process.env[DIR] && !process.execArgv.includes("--test") && /\.test\.js$/.test(file) && process.execArgv.includes(__filename)) {
  const entry = path.join(process.env[DIR], String(process.pid));
  fs.writeFileSync(entry, JSON.stringify({ file, since: Date.now() }));
  process.on("exit", () => fs.rmSync(entry, { force: true }));
}

/** The files that have run for longer than `limitMs`: [{ pid, file, ms }]. Each is given once. */
function late(dir, limitMs, now = Date.now()) {
  const out = [];
  for (const name of fs.readdirSync(dir)) {
    const at = path.join(dir, name);
    let e;
    try { e = JSON.parse(fs.readFileSync(at, "utf8")); } catch { continue; } // just ended, or not written yet
    if (now - e.since <= limitMs) continue;
    fs.rmSync(at, { force: true });
    out.push({ pid: Number(name), file: e.file, ms: now - e.since });
  }
  return out;
}

module.exports = { DIR, late };
