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

// A catalog with no map packs (2026-12-09), for the tests that are not about them: without --catalog
// the script reads the repo's own data/maps/packs.json, whose real packs these folders do not hold.
const EMPTY_CATALOG = path.join(fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-relman-cat-")), "packs.json");
fs.writeFileSync(EMPTY_CATALOG, JSON.stringify({ sources: [], packs: [] }));

function run(dir, cwd, ...extra) {
  const catalog = extra.some((a) => a.startsWith("--catalog=")) ? [] : [`--catalog=${EMPTY_CATALOG}`];
  return spawnSync(process.execPath, [SCRIPT, VERSION, dir, ...catalog, ...extra], { cwd, encoding: "utf8" });
}

test("a missing file the apps fetch stops the manifest, the update APK's too", () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-relman-in-"));
  const cwd = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-relman-out-"));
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

// A RELEASE WHOSE MANIFEST NAMES A MAP PACK THAT IS NOT UPLOADED IS REFUSED (2026-12-09, docs/design/
// platforms.md S8). The phone app fetches the map packs when the Maps page first needs them, from the
// release's own assets, and keeps one only when its SHA-256 is the one data/maps/packs.json lists. So
// every pack the release's catalog names must be on the release, with exactly that hash: a pack
// missing, or one whose bytes are not the catalog's, stops the manifest, named, and none is written.
//
// Seen red 2026-12-09 against make-release-manifest.js before it read the catalog: "a missing map
// pack let the manifest be written (exit 0)".
test("a map pack the catalog names that is missing, or not the catalog's bytes, stops the manifest", () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-relman-in-"));
  const cwd = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hos-relman-out-"));
  for (const name of FILES) fs.writeFileSync(path.join(dir, name), `the bytes of ${name}`);
  const pack = "f00-111111.hmpack";
  const bytes = Buffer.from("the bytes of a map pack");
  const catalog = path.join(cwd, "packs.json");
  const sha = require("crypto").createHash("sha256").update(bytes).digest("hex");
  fs.writeFileSync(catalog, JSON.stringify({ sources: ["x/{tag}/{file}"], packs: [{ file: pack, bytes: bytes.length, sha256: sha }] }));
  const out = path.join(cwd, "release-manifest.json");

  // The pack missing: refused, named, no manifest.
  let r = run(dir, cwd, `--catalog=${catalog}`);
  assert.strictEqual(r.status, 1, `a missing map pack let the manifest be written (exit ${r.status})`);
  assert.match(r.stderr, /f00-111111\.hmpack/, "the error does not name the missing pack");
  assert.ok(!fs.existsSync(out), "a manifest was written without the pack");

  // Other bytes than the catalog's: refused, named, no manifest.
  fs.writeFileSync(path.join(dir, pack), "some other bytes");
  r = run(dir, cwd, `--catalog=${catalog}`);
  assert.strictEqual(r.status, 1, `a pack that is not the catalog's let the manifest be written (exit ${r.status})`);
  assert.match(r.stderr, /f00-111111\.hmpack/);
  assert.ok(!fs.existsSync(out));

  // The catalog's pack: written, and listed with its hash.
  fs.writeFileSync(path.join(dir, pack), bytes);
  r = run(dir, cwd, `--catalog=${catalog}`);
  assert.strictEqual(r.status, 0, `the full set with its pack was refused: ${r.stderr}`);
  const listed = JSON.parse(fs.readFileSync(out, "utf8")).artifacts.find((a) => a.name === pack);
  assert.ok(listed && listed.sha256 === sha && listed.size === bytes.length, "the pack is not listed with its hash and size");
});
