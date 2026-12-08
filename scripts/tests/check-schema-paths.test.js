// scripts/check-schema-paths.js, run for real in scratch folders and on the repo itself (2026-12-08).
//
// The checker exists so a schema never sends a reader to a file that is not there. After the crate
// split (2026-11-01, docs/design/crate-split.md) it failed on main with 105 hits, every one of them
// a CORRECT path: it still listed `crates/` as a dead prefix from before the v0.90 merge, and it read
// `crates/humanity-systems/src/combat/` as the root-level `src/combat/`. A check that is red on
// correct input is a check people learn to skip, so this test holds both directions: correct paths
// pass, and each kind of wrong path (a missing file, a crate folder the workspace does not list, a
// pre-v0.90 prefix) is named. It builds a small workspace in a scratch folder for that, and last of
// all runs the checker on the repo's own schemas, so a schema that rots fails here too.
//
// Run: node --test scripts/tests/check-schema-paths.test.js (in `just rig-tests`).

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { spawnSync } = require("child_process");

const SCRIPT = path.join(__dirname, "..", "check-schema-paths.js");
const REPO = path.join(__dirname, "..", "..");

// A small workspace: two member crates, one excluded crate, a root `src/`, and a stray crate folder
// on disk that the workspace does not list (the shape a stale worktree leaves behind).
function workspace(schemaText) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "schema-paths-"));
  const put = (rel, text) => {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true });
    fs.writeFileSync(path.join(dir, rel), text);
  };
  put("Cargo.toml", [
    "[package]",
    'name = "app"',
    "",
    "[workspace]",
    'members = [".", "crates/humanity-good", "crates/humanity-other"]',
    'exclude = ["vendor", "crates/humanity-apart"]',
    "",
    "[dependencies]",
    "",
  ].join("\n"));
  put("src/app.rs", "");
  put("src/gui/mod.rs", "");
  put("crates/humanity-good/src/thing.rs", "");
  put("crates/humanity-good/src/combat/mod.rs", "");
  put("crates/humanity-other/src/lib.rs", "");
  put("crates/humanity-apart/src/main.rs", "");
  put("crates/humanity-stale/src/old.rs", "");
  put("schemas/sample.toml", schemaText);
  return dir;
}

function check(dir) {
  const r = spawnSync(process.execPath, [SCRIPT], { cwd: dir, encoding: "utf8" });
  fs.rmSync(dir, { recursive: true, force: true });
  return { code: r.status, out: (r.stdout || "") + (r.stderr || "") };
}

test("correct paths pass: root src/, member crates, an excluded crate, trailing punctuation", () => {
  const r = check(workspace([
    "# Read by src/app.rs and src/gui/mod.rs.",
    "# Combat system -- crates/humanity-good/src/combat/ (crates/humanity-good/src/thing.rs).",
    "# The other crate: crates/humanity-other/src/lib.rs; the engine apart: crates/humanity-apart/src/main.rs.",
    "# A module named without its extension: crates/humanity-good/src/thing",
    "",
  ].join("\n")));
  assert.strictEqual(r.code, 0, r.out);
  assert.match(r.out, /Unresolved: 0/);
});

test("a missing file inside a member crate is named, with its whole path", () => {
  const r = check(workspace("# See crates/humanity-good/src/missing.rs for the loader.\n"));
  assert.strictEqual(r.code, 1, r.out);
  assert.match(r.out, /crates\/humanity-good\/src\/missing\.rs/);
});

test("a crate folder the workspace does not list is named even though it is on disk", () => {
  const r = check(workspace("# Loaded by crates/humanity-stale/src/old.rs.\n"));
  assert.strictEqual(r.code, 1, r.out);
  assert.match(r.out, /crates\/humanity-stale\/src\/old\.rs/);
  assert.match(r.out, /workspace/);
});

test("pre-v0.90 prefixes and a missing root path are named", () => {
  const r = check(workspace("# native/src/gui/old.rs, server/src/main.rs and src/gone.rs.\n"));
  assert.strictEqual(r.code, 1, r.out);
  for (const p of ["native/src/gui/old.rs", "server/src/main.rs", "src/gone.rs"]) {
    assert.ok(r.out.includes(p), `names ${p}\n${r.out}`);
  }
});

test("a path under any other folder is checked whole, not by its src/ tail", () => {
  // vendor/lib/src/app.rs does not exist, although a root-level src/app.rs does.
  const r = check(workspace("# Patched in vendor/lib/src/app.rs.\n"));
  assert.strictEqual(r.code, 1, r.out);
  assert.match(r.out, /vendor\/lib\/src\/app\.rs/);
});

test("the repo's own schemas name no path that is not there", () => {
  const r = spawnSync(process.execPath, [SCRIPT], { cwd: REPO, encoding: "utf8" });
  assert.strictEqual(r.status, 0, r.stdout + r.stderr);
});
