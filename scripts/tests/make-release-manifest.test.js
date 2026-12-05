// A RELEASE'S SIGNED MANIFEST IS NEVER WRITTEN WITHOUT A FILE THE APPS FETCH (scripts/make-release-
// manifest.js, 2026-11-29, the critic's third look at the updater): a desktop whose program the
// manifest does not list refuses that release for good, and a phone installs by asking, so a missing
// file stops the script with an error naming it, instead of a warning and a manifest anyway, the
// phone's update APK included since 2026-12-04 (BUG-460: every release carries it and is published
// only once every file is on it), and --allow-missing names a file a release is known to lack.
//
// Run:  node --test scripts/tests/make-release-manifest.test.js
//
// Seen red 2026-11-29 against the script that warned "skip (missing)" and wrote the manifest: "a
// missing desktop program let the manifest be written (exit 0)"; and 2026-12-04 against the script
// that still took the update APK as optional: "a missing update APK let the manifest be written".

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { spawnSync } = require("child_process");

const SCRIPT = path.resolve(__dirname, "..", "make-release-manifest.js");
const VERSION = "0.0.0";
const FILES = [
  "HumanityOS-windows-x64.exe",
  "HumanityOS-linux-x64",
  "HumanityOS-macos-arm64",
  "HumanityOS-macos-x64",
  "HumanityOS-android-arm64.apk",
  "HumanityOS-android-arm64-update.apk",
  `data-manifest-v${VERSION}.json`,
  "release-notes.md",
];

function run(dir, cwd, ...extra) {
  return spawnSync(process.execPath, [SCRIPT, VERSION, dir, ...extra], { cwd, encoding: "utf8" });
}

test("a missing file the apps fetch stops the manifest, the update APK's too", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "hos-relman-in-"));
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), "hos-relman-out-"));
  for (const name of FILES) fs.writeFileSync(path.join(dir, name), `the bytes of ${name}`);
  const out = path.join(cwd, "release-manifest.json");

  // Every file: written.
  let r = run(dir, cwd);
  assert.strictEqual(r.status, 0, `the full set was refused: ${r.stderr}`);
  const listed = JSON.parse(fs.readFileSync(out, "utf8")).artifacts.map((a) => a.name);
  assert.deepStrictEqual(listed.sort(), [...FILES].sort(), "the manifest does not list exactly the files there");

  // The update APK missing: refused, named, and no manifest written.
  fs.rmSync(out);
  fs.rmSync(path.join(dir, "HumanityOS-android-arm64-update.apk"));
  r = run(dir, cwd);
  assert.strictEqual(r.status, 1, `a missing update APK let the manifest be written (exit ${r.status})`);
  assert.match(r.stderr, /HumanityOS-android-arm64-update\.apk/);
  assert.ok(!fs.existsSync(out));
  fs.writeFileSync(path.join(dir, "HumanityOS-android-arm64-update.apk"), "the update APK");

  // A desktop program missing: refused, named, and no manifest written.
  fs.rmSync(path.join(dir, "HumanityOS-linux-x64"));
  r = run(dir, cwd);
  assert.strictEqual(r.status, 1, `a missing desktop program let the manifest be written (exit ${r.status})`);
  assert.match(r.stderr, /HumanityOS-linux-x64/, "the error does not name the missing file");
  assert.ok(!fs.existsSync(out), "a manifest was written without the missing file");

  // Named as known missing: written, without it.
  r = run(dir, cwd, "--allow-missing=HumanityOS-linux-x64");
  assert.strictEqual(r.status, 0, `--allow-missing did not let it through: ${r.stderr}`);
  assert.ok(!JSON.parse(fs.readFileSync(out, "utf8")).artifacts.some((a) => a.name === "HumanityOS-linux-x64"));
});
