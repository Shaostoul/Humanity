// THE PROGRAM'S FINGERPRINT (scripts/lib/program-fingerprint.js, 2026-11-28): equal across a release
// that changed only files and bumped the version, different whenever anything the program is made
// from changed (its sources, a compiled-in data file, the phone build, a dependency's version).
//
// Run:  node --test scripts/tests/program-fingerprint.test.js
//
// Seen red 2026-11-28 with the version blanking taken out of normalizeCargoToml and
// normalizeCargoLock: "a version bump alone changed the fingerprint".

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { execFileSync } = require("child_process");
const { programFingerprint } = require("../lib/program-fingerprint.js");

function repo() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "hos-program-fp-"));
  const git = (...args) => execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false", ...args], { cwd: dir });
  const write = (rel, text) => {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true });
    fs.writeFileSync(path.join(dir, rel), text);
  };
  const release = (version, files) => {
    for (const [rel, text] of Object.entries(files)) write(rel, text);
    git("add", "-A", "--", ".");
    git("commit", "-q", "-m", version);
    git("tag", `v${version}`);
    return programFingerprint(dir, `v${version}`).fingerprint;
  };
  git("init", "-q");
  return { dir, release };
}

const cargo = (v) => `[workspace.package]\nversion = "${v}"\n\n[package]\nname = "humanity-engine"\nversion.workspace = true\n`;
const lock = (v, serde) => `[[package]]\nname = "humanity-core"\nversion = "${v}"\n\n[[package]]\nname = "serde"\nversion = "${serde}"\n`;

test("the fingerprint changes with the program and only with it", () => {
  const r = repo();
  const v1 = r.release("0.1.0", {
    "build.rs": 'const FINGERPRINT_INPUTS: &[&str] = &[\n    "src",\n    "Cargo.toml",\n    "Cargo.lock",\n];\n',
    "crates/humanity-core/src/embedded_data.rs": 'pub const EMBEDDED_KEYS: &[&str] = &[\n    // CSV\n    "items.csv",\n];\n',
    "Cargo.toml": cargo("0.1.0"),
    "Cargo.lock": lock("0.1.0", "1.0.0"),
    "src/lib.rs": "fn main() {}\n",
    "data/items.csv": "id,name\n1,bread\n",
    "data/library/guide.md": "# A guide\n",
    "android/AndroidManifest.xml": "<manifest/>\n",
  });
  // The version bumped and a page file changed: the same program.
  const v2 = r.release("0.2.0", { "Cargo.toml": cargo("0.2.0"), "Cargo.lock": lock("0.2.0", "1.0.0"), "data/library/guide.md": "# A guide, longer\n" });
  assert.strictEqual(v2, v1, "a version bump alone changed the fingerprint");
  // A source changed.
  const v3 = r.release("0.3.0", { "Cargo.toml": cargo("0.3.0"), "Cargo.lock": lock("0.3.0", "1.0.0"), "src/lib.rs": "fn main() { println!(); }\n" });
  assert.notStrictEqual(v3, v2, "a changed source did not change the fingerprint");
  // A data file compiled into the program changed.
  const v4 = r.release("0.4.0", { "Cargo.toml": cargo("0.4.0"), "Cargo.lock": lock("0.4.0", "1.0.0"), "data/items.csv": "id,name\n1,bread\n2,water\n" });
  assert.notStrictEqual(v4, v3, "a changed compiled-in data file did not change the fingerprint");
  // The phone build changed.
  const v5 = r.release("0.5.0", { "Cargo.toml": cargo("0.5.0"), "Cargo.lock": lock("0.5.0", "1.0.0"), "android/AndroidManifest.xml": "<manifest a=\"1\"/>\n" });
  assert.notStrictEqual(v5, v4, "a changed phone build did not change the fingerprint");
  // A dependency's version changed.
  const v6 = r.release("0.6.0", { "Cargo.toml": cargo("0.6.0"), "Cargo.lock": lock("0.6.0", "1.0.1") });
  assert.notStrictEqual(v6, v5, "a dependency's new version did not change the fingerprint");
  // Line endings do not count (a checkout's CRLF is the same program).
  const v7 = r.release("0.7.0", { "Cargo.toml": cargo("0.7.0"), "Cargo.lock": lock("0.7.0", "1.0.1"), "src/lib.rs": "fn main() { println!(); }\r\n" });
  assert.strictEqual(v7, v6, "CRLF line endings changed the fingerprint");
  fs.rmSync(r.dir, { recursive: true, force: true });
});
