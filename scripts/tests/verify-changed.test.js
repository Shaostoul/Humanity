// scripts/verify-changed.js: the plan it makes from a list of changed paths (no cargo runs here).
//
// What would make it a check that cannot fail: a plan that always runs everything (it would pass
// every "X runs" assertion), or one that never runs the lib tests of a member that DEPENDS on the
// changed one (a crate edit that breaks the engine's tests would pass here and turn GitHub red).
// So every case asserts what runs AND what does not, the dependents are asserted by name, and the
// KAT and Library triggers are read from the real scripts and the real catalog.
//
// Seen red on purpose when written (2026-12-20): with the dependents' closure taken out of
// affectedMembers, "a change in a crate runs that crate's tests and its dependents'" failed (the
// plan ran humanity-ship alone); with Cargo.toml/Cargo.lock dropped from EVERY_MEMBER, "the lock
// file reaches every member" failed; with scriptInputs reading no join(REPO, ...) paths, "a website
// module a KAT loads triggers the KATs" failed.

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { spawnSync } = require("child_process");
const V = require("../verify-changed.js");

const REPO = path.resolve(__dirname, "..", "..");

/** The workspace as `cargo metadata --no-deps` described it on 2026-12-20, in its JSON shape, so
 *  membersFromMetadata (the code that reads the real graph) is what builds the fixture. */
function fakeMetadata(root) {
  const m = (name, dir, deps = [], dev = []) => ({
    id: `path+file:///${name}#0.1.0`,
    name,
    manifest_path: path.join(root, dir, "Cargo.toml"),
    targets: [{ kind: ["lib"] }],
    dependencies: [
      ...deps.map((d) => ({ name: d, path: path.join(root, "crates", d), kind: null })),
      ...dev.map((d) => ({ name: d, path: path.join(root, "crates", d), kind: "dev" })),
      { name: "serde", kind: null }, // a registry dependency: no path, not a member
    ],
  });
  const crates = ["humanity-ai-protocol", "humanity-animation", "humanity-core", "humanity-music", "humanity-protocol", "humanity-ship", "humanity-systems", "humanity-terrain", "humanity-dm"];
  const packages = [
    m("humanity-engine", ".", ["humanity-ai-protocol", "humanity-animation", "humanity-core", "humanity-music", "humanity-protocol", "humanity-ship", "humanity-systems", "humanity-terrain"]),
    m("humanity-ai-protocol", "crates/humanity-ai-protocol"),
    m("humanity-animation", "crates/humanity-animation", ["humanity-core"]),
    m("humanity-core", "crates/humanity-core"),
    m("humanity-music", "crates/humanity-music", [], ["humanity-core"]),
    m("humanity-protocol", "crates/humanity-protocol", [], ["humanity-core"]),
    m("humanity-ship", "crates/humanity-ship", ["humanity-core"]),
    m("humanity-systems", "crates/humanity-systems", ["humanity-core", "humanity-ship", "humanity-terrain"]),
    m("humanity-terrain", "crates/humanity-terrain", ["humanity-core"]),
    m("humanity-dm", "crates/humanity-dm"),
  ];
  assert.strictEqual(packages.length, crates.length + 1);
  return { packages, workspace_members: packages.map((p) => p.id) };
}

const MEMBERS = V.membersFromMetadata(fakeMetadata(REPO), REPO);
const CTX = { ...V.readContext(REPO, { members: MEMBERS }) };
const ids = (p) => p.steps.map((s) => s.id);
const libStep = (p) => p.steps.find((s) => s.id === "lib-tests");
const ALWAYS = ["unreferenced", "doc-paths", "doc-links", "lints", "ratchet-native", "ratchet-relay"];

function assertAlways(p) {
  for (const id of ALWAYS) assert.ok(ids(p).includes(id), `${id} runs on every change`);
}

test("the graph is read from cargo metadata's shape: the root package is '', dev-dependencies count", () => {
  const eng = MEMBERS.find((m) => m.name === "humanity-engine");
  assert.strictEqual(eng.dir, "");
  assert.ok(eng.deps.includes("humanity-ship"));
  assert.deepStrictEqual(MEMBERS.find((m) => m.name === "humanity-music").deps, ["humanity-core"], "a dev-dependency is an edge");
  assert.deepStrictEqual(MEMBERS.find((m) => m.name === "humanity-ship").dir, "crates/humanity-ship");
});

test("a change only in src/gui runs the engine's lib tests alone, and nothing data, web or KAT", () => {
  const p = V.plan(["src/gui/pages/settings.rs"], CTX);
  assertAlways(p);
  const lib = libStep(p);
  assert.ok(lib, "the engine's lib tests run");
  assert.deepStrictEqual(lib.cmd, ["node", "scripts/lib-tests.js", "--crate", "humanity-engine"]);
  for (const id of ["validate-data", "rig-tests", "vote-kat", "mod-kat", "pq-kat", "library-fresh"]) assert.ok(!ids(p).includes(id), `${id} does not run`);
});

test("a change in a crate runs that crate's tests and its dependents', not its dependencies' or strangers'", () => {
  const p = V.plan(["crates/humanity-ship/src/structure.rs"], CTX);
  assertAlways(p);
  const lib = libStep(p);
  const crates = lib.cmd.filter((_, i) => lib.cmd[i - 1] === "--crate");
  assert.deepStrictEqual(crates, ["humanity-engine", "humanity-ship", "humanity-systems"]);
  assert.ok(lib.why.includes("humanity-systems (depends on humanity-ship)"), lib.why.join("; "));
  assert.ok(!crates.includes("humanity-core"), "a dependency of the changed crate is not retested");
  assert.ok(!crates.includes("humanity-dm"));
});

test("a change only in data/ runs validate-data and no lib tests", () => {
  const p = V.plan(["data/gui/theme.ron", "data/i18n/en.json"], CTX);
  assertAlways(p);
  assert.ok(ids(p).includes("validate-data"));
  assert.ok(!libStep(p), "no member's files changed");
  assert.match(p.skipped.find((s) => s.id === "lib-tests").why, /no workspace member/);
});

test("the lock file, the root manifest, the toolchain and vendor/ reach every member: a full run", () => {
  for (const f of ["Cargo.lock", "Cargo.toml", "rust-toolchain.toml", "vendor/egui/src/lib.rs"]) {
    const lib = libStep(V.plan([f], CTX));
    assert.ok(lib, `${f} runs lib tests`);
    assert.deepStrictEqual(lib.cmd, ["node", "scripts/lib-tests.js"], `${f}: a full run (refused on a tree that passed, recorded when it passes)`);
  }
  // A member's own Cargo.toml is that member only.
  const lib = libStep(V.plan(["crates/humanity-dm/Cargo.toml"], CTX));
  assert.deepStrictEqual(lib.cmd, ["node", "scripts/lib-tests.js", "--crate", "humanity-dm"]);
});

test("the core reaches its dependents, dev-dependents included, but not the two crates that never name it", () => {
  const lib = libStep(V.plan(["crates/humanity-core/src/reuse.rs"], CTX));
  const crates = lib.cmd.filter((_, i) => lib.cmd[i - 1] === "--crate");
  assert.ok(crates.includes("humanity-music") && crates.includes("humanity-protocol"), "dev-dependents");
  assert.ok(!crates.includes("humanity-dm") && !crates.includes("humanity-ai-protocol"));
  assert.ok(crates.includes("humanity-engine"));
});

test("the crates' shared build script reaches every crate under crates/ (and so the engine)", () => {
  const lib = libStep(V.plan(["crates/repo_root.rs"], CTX));
  assert.deepStrictEqual(lib.cmd, ["node", "scripts/lib-tests.js"], "every member: a full run");
});

test("tests/ (the std-only lints) and docs/ run only the always checks", () => {
  const p = V.plan(["tests/emdash_lint.rs", "docs/ai/builds.md"], CTX);
  assertAlways(p);
  assert.ok(!libStep(p));
  for (const id of ["validate-data", "rig-tests", "vote-kat", "library-fresh"]) assert.ok(!ids(p).includes(id), `${id} does not run`);
});

test("web/ and scripts/ run the rig tests", () => {
  assert.ok(ids(V.plan(["web/pages/chat.html"], CTX)).includes("rig-tests"));
  assert.ok(ids(V.plan(["scripts/lib-tests.js"], CTX)).includes("rig-tests"));
  assert.ok(!ids(V.plan(["src/lib.rs"], CTX)).includes("rig-tests"));
});

test("a website module a KAT loads triggers the KATs, read from the real KAT scripts", () => {
  const vote = CTX.kats.find((k) => k.id === "vote-kat");
  for (const f of ["web/shared/canonical-cbor.js", "web/shared/pq-object.js", "web/shared/vendor/noble-pq.bundle.js", "crates/humanity-protocol/src/pq_kat_vote_sig.hex", "crates/humanity-protocol/src/object.rs", "scripts/vote-object-kat.mjs"]) {
    assert.ok(vote.inputs.has(f), `the vote KAT reads ${f}: ${[...vote.inputs].join(", ")}`);
  }
  assert.ok(CTX.kats.find((k) => k.id === "pq-kat").inputs.has("web/shared/friend-pass.js"));
  assert.ok(CTX.kats.find((k) => k.id === "mod-kat").inputs.has("crates/humanity-protocol/src/moderation.rs"));
  const p = V.plan(["web/shared/pq-object.js"], CTX);
  for (const id of ["vote-kat", "mod-kat", "pq-kat"]) assert.ok(ids(p).includes(id), `${id} runs`);
  // A Rust golden: the KATs AND the protocol crate's lib tests (and the engine's, which depends on it).
  const q = V.plan(["crates/humanity-protocol/src/moderation.rs"], CTX);
  assert.ok(ids(q).includes("mod-kat"));
  assert.deepStrictEqual(libStep(q).cmd.filter((_, i, a) => a[i - 1] === "--crate"), ["humanity-engine", "humanity-protocol"]);
  // Not every web file is a KAT input.
  assert.ok(!ids(V.plan(["web/pages/chat.html"], CTX)).includes("vote-kat"));
});

test("a Library source document runs the freshness check; another doc does not", () => {
  const src = [...CTX.library][0];
  assert.ok(src && fs.existsSync(path.join(REPO, src)), `the real catalog lists sources (${src})`);
  assert.ok(ids(V.plan([src], CTX)).includes("library-fresh"));
  assert.ok(ids(V.plan(["data/library/catalog.json"], CTX)).includes("library-fresh"));
  assert.ok(!ids(V.plan(["docs/ai/builds.md"], CTX)).includes("library-fresh"), "builds.md is not a Library document");
});

test("node steps come before cargo steps, and the plan block names what triggered each", () => {
  const p = V.plan(["crates/humanity-ship/src/a.rs", "data/x.json"], CTX);
  const firstCargo = p.steps.findIndex((s) => s.cargo);
  assert.ok(p.steps.slice(firstCargo).every((s) => s.cargo), "every cargo step is after every node step");
  const text = V.describe(p, { changed: ["crates/humanity-ship/src/a.rs", "data/x.json"], header: "h" });
  assert.match(text, /lib tests\s+humanity-engine \(depends on humanity-ship\), humanity-ship \(crates\/humanity-ship\/src\/a\.rs\), humanity-systems \(depends on humanity-ship\)/);
  assert.match(text, /just validate-data\s+<- data\/x\.json/);
  assert.match(text, /not run: just rig-tests \(nothing under web\/ or scripts\/\)/);
});

test("the changed paths: commits off main, staged, unstaged, deleted and untracked, against the merge base", () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), "hum_verify_changed_"));
  const g = (...a) => {
    const r = spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", ...a], { cwd: d, encoding: "utf8" });
    assert.strictEqual(r.status, 0, r.stderr);
    return r.stdout;
  };
  try {
    g("init", "-q", "-b", "main");
    for (const f of ["a.txt", "gone.txt", "same.txt", "staged.txt"]) fs.writeFileSync(path.join(d, f), f);
    g("add", ".");
    g("commit", "-q", "-m", "base");
    g("branch", "upstream");
    // main moves on after the branch point: its own change is NOT ours.
    fs.writeFileSync(path.join(d, "same.txt"), "changed on upstream");
    g("checkout", "-q", "upstream");
    g("commit", "-q", "-am", "theirs");
    g("checkout", "-q", "main");
    fs.mkdirSync(path.join(d, "src"));
    fs.writeFileSync(path.join(d, "src", "committed.rs"), "x");
    g("add", ".");
    g("commit", "-q", "-m", "ours");
    fs.writeFileSync(path.join(d, "a.txt"), "unstaged edit");
    fs.writeFileSync(path.join(d, "staged.txt"), "staged edit");
    g("add", "staged.txt");
    fs.rmSync(path.join(d, "gone.txt"));
    fs.writeFileSync(path.join(d, "new.txt"), "untracked");
    const c = V.changedPaths(d, "upstream");
    assert.deepStrictEqual(c.paths, ["a.txt", "gone.txt", "new.txt", "src/committed.rs", "staged.txt"]);
  } finally {
    fs.rmSync(d, { recursive: true, force: true });
  }
});

test("the runner: node steps first and all of them, cargo steps skipped after a cargo failure, exit 1", () => {
  const ran = path.join(os.tmpdir(), `hum_verify_changed_ran_${process.pid}.txt`);
  fs.rmSync(ran, { force: true });
  const step = (id, cargo, code) => ({ id, title: id, cargo, why: "always", cmd: ["node", "-e", `require("fs").appendFileSync(${JSON.stringify(ran)}, "${id}\\n"); process.exit(${code})`] });
  const p = { steps: [step("cargo-a", true, 1), step("node-red", false, 1), step("cargo-b", true, 0), step("node-green", false, 0)], skipped: [] };
  const log = console.log;
  const said = [];
  console.log = (...a) => said.push(a.join(" "));
  let code;
  try {
    code = V.run(p, REPO);
  } finally {
    console.log = log;
  }
  const order = fs.readFileSync(ran, "utf8").trim().split("\n");
  fs.rmSync(ran, { force: true });
  assert.deepStrictEqual(order, ["node-red", "node-green", "cargo-a"], "every node step, then cargo until one fails");
  assert.strictEqual(code, 1);
  const text = said.join("\n");
  assert.match(text, /skipped: cargo-a failed first/);
  assert.match(text, /FAILED: node-red; cargo-a/);
  // All green: exit 0, and the reminder to watch GitHub's Verify.
  const green = { steps: [step("g1", false, 0), step("g2", true, 0)], skipped: [] };
  console.log = () => {};
  try {
    assert.strictEqual(V.run(green, REPO), 0);
  } finally {
    console.log = log;
    fs.rmSync(ran, { force: true });
  }
});
