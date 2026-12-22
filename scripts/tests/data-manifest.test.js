// THE DATA MANIFEST THE APP SYNCS FROM (scripts/gen-data-manifest.js, 2026-11-28; src/updater/data_sync.rs):
// every file with its size and SHA-256, the 3D world's files marked `world` (the phone skips them), the
// data files compiled into the program marked `compiled_in` (its refresh writes them, keeping a
// person's edits), and no per-file address (the app knows where files are; the addresses were 1.2 MB of
// every phone's download, and nothing read them).
//
// Run:  node --test scripts/tests/data-manifest.test.js
//
// Seen red 2026-11-28 against the gen-data-manifest.js before the change: "data/items.csv is not marked
// compiled_in".

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const crypto = require("crypto");
const { execFileSync } = require("child_process");

const ROOT = path.resolve(__dirname, "..", "..");

test("the data manifest marks the world's and the program's files and carries no addresses", () => {
  const out = path.join(fs.mkdtempSync(path.join(os.tmpdir(), "hos-data-manifest-")), "dm.json");
  execFileSync(process.execPath, [path.join(ROOT, "scripts", "gen-data-manifest.js"), "v0.0.0-test", `--out=${out}`], { cwd: ROOT, stdio: "pipe" });
  const m = JSON.parse(fs.readFileSync(out, "utf8"));
  const byPath = new Map(m.files.map((f) => [f.path, f]));
  const items = byPath.get("data/items.csv");
  assert.ok(items, "data/items.csv is not listed");
  assert.strictEqual(items.compiled_in, true, "data/items.csv is not marked compiled_in");
  const model = m.files.find((f) => f.path.startsWith("assets/models/"));
  assert.ok(model && model.world === true, "a model is not marked world");
  const library = m.files.find((f) => f.path.startsWith("data/library/"));
  assert.ok(library && !library.world && !library.compiled_in, "a Library page is marked world or compiled in");
  // The map packs (2026-12-09, S8): optional, so an update never fetches one a device does not hold,
  // and not `world` (a phone holding one keeps it up to date). Seen red before gen-data-manifest.js
  // marked them: "a map pack is not marked optional".
  const pack = m.files.find((f) => f.path.startsWith("data/maps/packs/") && f.path.endsWith(".hmpack"));
  assert.ok(pack && pack.optional === true && !pack.world, "a map pack is not marked optional");
  assert.ok(!library.optional && !items.optional, "a file that is not optional is marked so");
  assert.ok(m.files.every((f) => !("url" in f)) && !("base_url" in m), "the manifest still carries addresses");
  const sample = byPath.get("LICENSE");
  assert.strictEqual(sample.sha256, crypto.createHash("sha256").update(fs.readFileSync(path.join(ROOT, "LICENSE"))).digest("hex"));
  // The commit's own date, never the clock (BUG-656, 2026-12-22): a retried release run makes this file
  // again, and with the clock in it the copy no longer had the SHA-256 the server had already
  // published. Seen red against `new Date().toISOString()`.
  const committed = new Date(execFileSync("git", ["log", "-1", "--format=%cI"], { cwd: ROOT, encoding: "utf8" }).trim()).toISOString();
  assert.strictEqual(m.generated_at, committed, "the manifest carries the time it was made, so making it twice gives two different files");
  assert.ok(fs.statSync(out).size < 1.6 * 1024 * 1024, `the manifest is ${fs.statSync(out).size} bytes, larger than a phone should fetch with each update`);
  fs.rmSync(path.dirname(out), { recursive: true, force: true });
});
