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
//
// A data file is code for every test that reads it (2026-12-20, after 06c75e6b4: home_cell.ron
// gained a Food loop and the engine's where_you_live_in_words, which reads it, went red on
// GitHub's Verify, while this plan ran no lib tests for a data/ change). The data cases build a
// small workspace on disk whose sources name data the way the real loaders do, and assert who is
// brought in AND who is not: a rule that brought in every member for every data file would pass
// every "X runs" assertion. Seen red when written (2026-12-20), against the plan before the rule:
// "names it" ran [] for data/homes/kitchen.ron (wanted engine, kitchen), the folder case [] for
// data/music/genres/swing.ron, the 06c75e6b4 case "the engine's lib tests run for
// data/machines/home_cell.ron (ran: none)", and "every script a plan step runs exists" said "step
// play-example runs scripts/gen-play-example.js, which is not there" (renamed to
// gen-game-example.js the same day; every `just verify-changed` failed that step). The cases that
// assert nobody, against the rule broken on purpose: data/library/ not excluded brought in the
// crate that scans it; names matched as substrings brought in plumbing for data/machines/cell.ron
// (it names home_cell.ron); folder words counted in a file that scans nothing brought in pages for
// data/attic/old.ron and data/music/genres/swing.ron; a parent folder's read counted for
// data/music/genres/old/swing.ron. The rig-tests case (data a script reads), against the plan
// before it: "the rig tests run: scripts/tests/help.test.js reads data/help/topics.json"; with
// every data file running them, "data/attic/old.ron: no script names it or reads its folder";
// with path.join(ROOT, 'data', '<folder>') unread, "a script that readdirs data/i18n reads a new
// word file".

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const V = require("../verify-changed.js");

const REPO = path.resolve(__dirname, "..", "..");

/** The workspace as `cargo metadata --no-deps` described it on 2026-12-20, in its JSON shape, so
 *  membersFromMetadata (the code that reads the real graph) is what builds the fixture. */
function fakeMetadata(root) {
  const m = (name, dir, deps = [], dev = [], kind = "lib") => ({
    id: `path+file:///${name}#0.1.0`,
    name,
    manifest_path: path.join(root, dir, "Cargo.toml"),
    targets: [{ kind: [kind] }],
    dependencies: [
      ...deps.map((d) => ({ name: d, path: d === "humanity-engine" ? root : path.join(root, "crates", d), kind: null })),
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
    // The whole program as one file for Windows: it needs the engine and has no tests, and lib-tests.js
    // refuses its name. Every change to the app failed here from 2026-12-24, when it came, to 12-25.
    m("humanity-big-part", "crates/humanity-big-part", ["humanity-engine"], [], "cdylib"),
  ];
  assert.strictEqual(packages.length, crates.length + 2);
  return { packages, workspace_members: packages.map((p) => p.id) };
}

const MEMBERS = V.membersFromMetadata(fakeMetadata(REPO), REPO);
const CTX = { ...V.readContext(REPO, { members: MEMBERS }) };
const ids = (p) => p.steps.map((s) => s.id);
const libStep = (p) => p.steps.find((s) => s.id === "lib-tests");
const ALWAYS = ["unreferenced", "doc-paths", "doc-links", "lints"];
const RATCHETS = ["ratchet-relay"];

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

// Seen red 2026-12-21: against the plan that always ran them, "docs/ai/builds.md adds no warning:
// ratchet-native does not run"; with `gone` left out of ratchetHits, "data/life_support.ron, deleted:
// ratchet-native runs"; with manifests left out, "Cargo.toml: ratchet-native runs".
test("the warnings ratchets run when the change can alter what rustc says, and only then", () => {
  const here = { ...CTX, gone: () => false };
  for (const f of ["src/lib.rs", "crates/humanity-ship/src/gardens.rs", "tests/emdash_lint.rs", "crates/repo_root.rs", "Cargo.toml", "crates/humanity-dm/Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml", "vendor/egui/src/lib.rs", "scripts/warnings-ratchet.js", "scripts/warnings-budget.json"]) {
    for (const id of RATCHETS) assert.ok(ids(V.plan([f], here)).includes(id), `${f}: ${id} runs`);
  }
  for (const f of ["docs/ai/builds.md", "data/life_support.ron", "data/i18n/en.json", "web/pages/chat.html", "scripts/lib-tests.js", "assets/shaders/pbr/90-fragment-main.wgsl", "scripts/build-slot/hos-build-slot.rs"]) {
    const p = V.plan([f], here);
    for (const id of RATCHETS) {
      assert.ok(!ids(p).includes(id), `${f} adds no warning: ${id} does not run`);
      assert.ok(p.skipped.some((s) => s.id === id), `${f}: the plan says ${id} was left out, and why`);
    }
  }
  // An embedded file that is gone stops the build, whatever kind of file it was.
  const p = V.plan(["data/life_support.ron"], { ...CTX, gone: (f) => f === "data/life_support.ron" });
  for (const id of RATCHETS) assert.ok(ids(p).includes(id), `data/life_support.ron, deleted: ${id} runs`);
  // One Rust file among documents is enough.
  for (const id of RATCHETS) assert.ok(ids(V.plan(["docs/ai/builds.md", "src/lib.rs"], here)).includes(id));
});

// 2026-12-22: the app's own count moved to GitHub's Windows machine (operator: "Yeah, let's give that
// a shot"), so it must be there, and in the release's battery, or nothing counts it at all.
test("the app's own warnings count runs on GitHub's Windows and before a release, never before a push", () => {
  const p = V.plan(["src/lib.rs"], { ...CTX, gone: () => false });
  assert.ok(!ids(p).includes("ratchet-native"), "a Rust change does not run it here");
  assert.match(p.skipped.find((s) => s.id === "ratchet-native").why, /GitHub counts it on Windows.*watch your commit's run/, "and the plan says who does");
  const fs = require("fs"), path = require("path");
  const read = (f) => fs.readFileSync(path.join(__dirname, "..", "..", f), "utf8").replace(/\r\n/g, "\n");
  const job = read(".github/workflows/verify.yml").split(/\n(?=  [a-z][a-z-]*:\n)/).find((j) => /^  native-warnings-windows:\n/.test(j));
  assert.ok(job, "verify.yml has the job");
  assert.match(job, /\n    runs-on: windows-latest\n/);
  assert.match(job, /\n        run: node scripts\/warnings-ratchet\.js native\n/);
  const verify = read("Justfile").split(/\n(?=[a-z][a-z-]*[^\n=]*:)/).find((r) => /^verify:\n/.test(r));
  assert.match(verify, /\n    node scripts\/warnings-ratchet\.js native\n/, "just verify runs it before a release");
});

test("the real context knows a path that is gone", () => {
  assert.strictEqual(CTX.gone("Cargo.toml"), false);
  assert.strictEqual(CTX.gone("data/no-such-file-here.ron"), true);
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
  // The data rule left out (its own cases are below; this file names the path it plans, so its
  // search would find it): the order and the block's words are the point here.
  const p = V.plan(["crates/humanity-ship/src/a.rs", "data/named-by-no-source.json"], { ...CTX, dataReaders: () => new Map() });
  const firstCargo = p.steps.findIndex((s) => s.cargo);
  assert.ok(p.steps.slice(firstCargo).every((s) => s.cargo), "every cargo step is after every node step");
  const text = V.describe(p, { changed: ["crates/humanity-ship/src/a.rs", "data/named-by-no-source.json"], header: "h" });
  // The lib tests: one member a line, with what brought it in.
  assert.match(text, /lib tests:\n {4}humanity-engine \(depends on humanity-ship\)\n {4}humanity-ship <- crates\/humanity-ship\/src\/a\.rs\n {4}humanity-systems \(depends on humanity-ship\)\n/);
  assert.match(text, /just validate-data\s+<- data\/named-by-no-source\.json/);
  assert.match(text, /not run: just rig-tests \(nothing under web\/ or scripts\/, and no script names a changed data file or reads its folder\)/);
});

// ── a data file is code for every test that reads it ─────────────────────────────

/** A workspace of its own on disk: an engine at the root depending on three crates, and a fourth
 *  crate nothing depends on. Each source names data the way the real loaders do. */
const FIX = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_verify_changed_data_"));
test.after(() => fs.rmSync(FIX, { recursive: true, force: true }));
function put(rel, text) {
  fs.mkdirSync(path.dirname(path.join(FIX, rel)), { recursive: true });
  fs.writeFileSync(path.join(FIX, rel), text);
}
put("src/lib.rs", "//! The engine: names no data of its own.\npub fn engine() {}\n");
// By its path, in a constant.
put("crates/kitchen/src/lib.rs", 'pub const KITCHEN: &str = "homes/kitchen.ron";\n');
// By its bare name at the end of a join chain, in a test; and names that only contain another.
put(
  "crates/plumbing/src/sink_tests.rs",
  [
    "#[test]",
    "fn sink() {",
    '    let _sink = data.join("machines").join("sink.ron");',
    // (A comment naming the file would name it: comments count, as tests cite their data there.)
    "    // None of these is the cell file the test asks about: each only contains it or goes on past it.",
    '    let _others = ("home_cell.ron", "cell.ron.orig", "my-cell.ron");',
    "}",
    "",
  ].join("\n"),
);
// A folder read whole: no file named, the folder cited and joined in a file that scans.
put(
  "crates/music/src/library.rs",
  '// Every genre is a file in data/music/genres/, read whole.\npub fn genres(data: &Path) -> usize { std::fs::read_dir(data.join("music").join("genres")).map(|d| d.count()).unwrap_or(0) }\n',
);
// The same folder words in a file that scans nothing: it reads one named file in each, not the
// folder; and a Library reader.
put("crates/pages/src/lib.rs", 'pub fn index(data: &Path) -> [PathBuf; 2] { [data.join("genres").join("index.ron"), data.join("attic").join("map.ron")] }\n');
put("crates/pages/src/library_index.rs", 'pub fn docs() { let _ = std::fs::read_dir("data/library"); let _ = "library/guide.md"; }\n');
// The node rig tests read data too: one file by its pieces, one folder whole.
put("scripts/tests/help.test.js", "const HELP = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'help', 'topics.json'), 'utf8'));\n");
put("scripts/tests/words.test.js", "for (const f of fs.readdirSync(path.join(ROOT, 'data', 'i18n'))) check(f);\n");

function fixtureMetadata(root) {
  const m = (name, dir, deps = []) => ({
    id: `path+file:///${name}#0.1.0`,
    name,
    manifest_path: path.join(root, dir, "Cargo.toml"),
    targets: [{ kind: ["lib"] }],
    dependencies: deps.map((d) => ({ name: d, path: path.join(root, "crates", d), kind: null })),
  });
  const packages = [m("engine", ".", ["kitchen", "plumbing", "music"]), m("kitchen", "crates/kitchen"), m("plumbing", "crates/plumbing"), m("music", "crates/music"), m("pages", "crates/pages")];
  return { packages, workspace_members: packages.map((p) => p.id) };
}
const FCTX = V.readContext(FIX, { members: V.membersFromMetadata(fixtureMetadata(FIX), FIX) });
const tested = (p) => {
  const lib = libStep(p);
  return lib ? lib.cmd.filter((_, i, a) => a[i - 1] === "--crate") : [];
};

test("a data file a member's source names brings in that member's lib tests and its dependents', no one else's", () => {
  const p = V.plan(["data/homes/kitchen.ron"], FCTX);
  assert.ok(ids(p).includes("validate-data"), "validate-data still runs");
  assert.deepStrictEqual(tested(p), ["engine", "kitchen"], "the crate whose constant names data/homes/kitchen.ron, and the engine that depends on it");
  assert.ok(libStep(p).why.includes("kitchen <- data/homes/kitchen.ron (named in crates/kitchen/src/lib.rs)"), libStep(p).why.join("; "));
  assert.ok(libStep(p).why.includes("engine (depends on kitchen)"), libStep(p).why.join("; "));
  // By its bare name, the end of .join("machines").join("sink.ron").
  assert.deepStrictEqual(tested(V.plan(["data/machines/sink.ron"], FCTX)), ["engine", "plumbing"], "the bare name in a test names it");
  const text = V.describe(V.plan(["data/machines/sink.ron"], FCTX), { changed: ["data/machines/sink.ron"], header: "h" });
  assert.match(text, /\n {4}plumbing <- data\/machines\/sink\.ron \(named in crates\/plumbing\/src\/sink_tests\.rs\)\n/, text);
});

test("a data file no member names brings in no lib tests, beside names that only contain it", () => {
  for (const f of ["data/attic/old.ron", "data/machines/cell.ron"]) {
    const p = V.plan([f], FCTX);
    assert.ok(ids(p).includes("validate-data"), `${f}: validate-data runs`);
    assert.deepStrictEqual(tested(p), [], `${f}: no member's lib tests (home_cell.ron, cell.ron.orig and my-cell.ron are other names; a file that reads attic/map.ron does not read the attic whole)`);
    assert.match(p.skipped.find((s) => s.id === "lib-tests").why, /no member's source names the changed data files or their folders/);
  }
});

test("a new file in a folder a member reads whole brings in that member, though nothing names the file", () => {
  const p = V.plan(["data/music/genres/swing.ron"], FCTX);
  assert.deepStrictEqual(tested(p), ["engine", "music"], "the crate that read_dirs data/music/genres, not the one that reads genres/index.ron alone");
  assert.ok(libStep(p).why.includes("music <- data/music/genres/swing.ron (its folder, read whole, named in crates/music/src/library.rs)"), libStep(p).why.join("; "));
  // Only the file's own folder: read_dir lists data/music/genres/, not what is inside its folders.
  assert.deepStrictEqual(tested(V.plan(["data/music/genres/old/swing.ron"], FCTX)), [], "a folder inside the folder read is not read");
});

test("a data file a script names, or a folder a script reads whole, runs the rig tests; others do not", () => {
  const p = V.plan(["data/help/topics.json"], FCTX);
  const rig = p.steps.find((s) => s.id === "rig-tests");
  assert.ok(rig, "the rig tests run: scripts/tests/help.test.js reads data/help/topics.json");
  assert.deepStrictEqual(rig.why, ["data/help/topics.json (named in scripts/tests/help.test.js)"]);
  assert.deepStrictEqual(tested(p), [], "and no member's lib tests: no member's source names it");
  assert.ok(ids(V.plan(["data/i18n/fr.json"], FCTX)).includes("rig-tests"), "a script that readdirs data/i18n reads a new word file");
  for (const f of ["data/attic/old.ron", "data/homes/kitchen.ron", "data/help/old/topics.md"]) {
    const q = V.plan([f], FCTX);
    assert.ok(!ids(q).includes("rig-tests"), `${f}: no script names it or reads its folder`);
    assert.match(q.skipped.find((s) => s.id === "rig-tests").why, /no script names a changed data file/);
  }
  // CI's check + lints job runs help-topics.test.js over the real data/help/topics.json.
  assert.ok(ids(V.plan(["data/help/topics.json"], CTX)).includes("rig-tests"), "the real help topics run the rig tests");
});

test("data/library/ stays out of the lib tests: the Library check has it", () => {
  const p = V.plan(["data/library/guide.md"], FCTX);
  assert.ok(ids(p).includes("library-fresh"), "the Library check runs");
  assert.deepStrictEqual(tested(p), [], "no lib tests, though a member scans data/library and names library/guide.md");
});

test("06c75e6b4's data file brings in the engine's lib tests: where_you_live_in_words reads home_cell.ron", () => {
  const p = V.plan(["data/machines/home_cell.ron"], CTX);
  assert.ok(tested(p).includes("humanity-engine"), `the engine's lib tests run for data/machines/home_cell.ron (ran: ${tested(p).join(", ") || "none"})`);
  assert.ok(libStep(p).why.some((w) => /^humanity-engine <- data\/machines\/home_cell\.ron \(named in src\//.test(w)), libStep(p).why.join("; "));
  const byEngine = V.dataIndex(REPO, MEMBERS, ["data/machines/home_cell.ron"]).names.get("home_cell.ron").get("humanity-engine");
  assert.ok(byEngine.includes("src/gui/pages/where_you_live_tests.rs"), `the test that went red names it: ${byEngine.join(", ")}`);
});

test("every script a plan step runs exists (a renamed script turns every run red)", () => {
  const p = V.plan(["src/lib.rs", "web/shared/pq-object.js", "scripts/lib-tests.js", "data/library/catalog.json", "data/machines/home_cell.ron"], CTX);
  for (const s of p.steps) {
    if (s.cmd[0] !== "node") continue;
    assert.ok(fs.existsSync(path.join(REPO, s.cmd[1])), `step ${s.id} runs ${s.cmd[1]}, which is not there`);
  }
});

test("the changed paths: commits off main, staged, unstaged, deleted and untracked, against the merge base", () => {
  const d = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_verify_changed_"));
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

// Seen red 2026-12-25: with the lib tests counted to the data part, "no machine stands idle"; with the steps left to
// others unnamed, "what a part leaves is named: 9 !== 12"; with the node steps in every part, "no step twice".
test("three machines side by side: every step runs in exactly one part, and each part names what it leaves", () => {
  // Every kind of step at once: a website page, a data file, Rust in the engine and a KAT's input.
  const whole = V.plan(["web/shared/shell.js", "data/i18n/en.json", "src/lib.rs", "Cargo.lock"], V.readContext(REPO));
  const ids = (p) => p.steps.map((s) => s.id);
  assert.ok(["lints", "rig-tests", "ratchet-relay", "validate-data", "lib-tests"].every((id) => ids(whole).includes(id)), ids(whole).join(", "));
  const parts = V.PARTS.map((part) => V.onlyPart(whole, part));
  assert.deepStrictEqual(parts.flatMap(ids).sort(), ids(whole).sort(), "the parts together are the whole check, no step twice");
  assert.ok(parts.every((p) => p.steps.length), "no machine stands idle");
  for (const p of parts) assert.strictEqual(p.steps.length + p.skipped.filter((s) => /^left to the part/.test(s.why)).length, whole.steps.length, "what a part leaves is named");
  // The workflow starts one machine for each part, by the tool's own list.
  const yml = fs.readFileSync(path.join(REPO, ".github", "workflows", "changed.yml"), "utf8");
  assert.deepStrictEqual(/part: \[([a-z, ]+)\]/.exec(yml)[1].split(", "), V.PARTS);
  assert.match(yml, /verify-changed\.js --part/);
});

test("the runner: node steps first and all of them, cargo steps skipped after a cargo failure, exit 1", () => {
  const ran = path.join(require("../lib/scratch.js").dir(), `hum_verify_changed_ran_${process.pid}.txt`);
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
