// Old builds of our crates in a target folder (scripts/lib/stale-artifacts.js) and the disk
// guard step that deletes them (scripts/pc-disk-guard.js step 0), 2026-10-23; the new cargo layout
// and the 12-hour rule, 2026-12-20. Step 0b, the old layout's leftovers beside the new layout, has
// its cases in pc-disk-guard.test.js; its switch (usesNewLayout) is tested here.
//
// What would make it a check that cannot fail, or worse, a cleaner that eats a live build: a
// rule that never finds anything (so "nothing to do" always passes), or one that deletes the
// build the next compile needs. So: made-up target folders with old and current builds of our
// crates, dependencies and incremental folders; the plan names exactly the old ones; the guard,
// run on that folder for real, deletes them and leaves every current build, every dependency, the
// newest six of each unit however old, and a build a running program is using.
//
// THE FAILURE CLASS (2026-12-20): cargo 1.100 moved each build's programs out of deps/ into
// target/<profile>/build/<package>/<16 hex>/ (out/ and fingerprint/ inside). This file tested only
// deps/, so it stayed green while the guard found nothing in the new folders and C: went from 55% to
// 84% in two days (608 GB of old builds, 18,318 folders, one worktree holding 3,457 of them for
// humanity-engine alone).
//
// Seen red 2026-12-20 against the old code: the scan, "the 8 groups of our library, found 0: []";
// the plan, which kept the 20 h and 40 h test programs (3 days) and deleted six of the integration
// test's newest builds (one series for the whole crate), "exactly the test program's 20 h and 40 h
// builds and the integration test's seventh go"; the guard, whose dry run printed only "busy:
// cargo.exe, rustc.exe running, nothing touched"; the build scripts, "its build script, named
// after the file Cargo.toml's build line gives". And against the new code, with the argument file
// left unread, the guard "would delete 4 old build(s)", the 4th the group a running compile names
// only in its @argfile.

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const { spawn, spawnSync } = require("child_process");
const SA = require("../lib/stale-artifacts.js");

const HOUR = 3600 * 1000;
const DAY = 24 * HOUR;
const now = Date.now();
const GUARD = path.join(__dirname, "..", "pc-disk-guard.js");

/** Set a file's or folder's times to `hours` ago. */
function age(p, hours) {
  const t = new Date(now - hours * HOUR);
  fs.utimesSync(p, t, t);
}

/**
 * One group of the new layout: build/<pkg>/<hash>/ with the fingerprint/ files cargo writes for a
 * unit and one output file, every write `hours` old. Returns the group's folder.
 */
function newGroup(profileDir, pkg, hash, unit, hours, bytes = 1000) {
  const g = path.join(profileDir, "build", pkg, hash);
  const fp = path.join(g, "fingerprint");
  const out = path.join(g, "out");
  fs.mkdirSync(fp, { recursive: true });
  fs.mkdirSync(out, { recursive: true });
  const crate = unit.replace(/^.*-/, "");
  const files = [
    path.join(fp, unit),
    path.join(fp, unit + ".json"),
    path.join(fp, "dep-" + unit),
    path.join(fp, "invoked.timestamp"),
    path.join(out, `${crate}-${hash}.d`),
  ];
  for (const f of files) fs.writeFileSync(f, "x".repeat(bytes));
  for (const p of [...files, fp, out, g]) age(p, hours);
  return g;
}

/** A 16-hex hash from a short tag, so a test can name its groups. */
const hx = (tag) => (tag + "0123456789abcdef").replace(/[^0-9a-f]/g, "0").slice(0, 16);

test("names: artifacts, fingerprint folders, incremental folders", () => {
  assert.deepStrictEqual(SA.parseDepName("libhumanity_engine-0123456789abcdef.rlib"), { crate: "humanity_engine", hash: "0123456789abcdef" });
  assert.deepStrictEqual(SA.parseDepName("humanity_engine-0123456789abcdef.exe"), { crate: "humanity_engine", hash: "0123456789abcdef" });
  assert.deepStrictEqual(SA.parseDepName("HumanityOS-fedcba9876543210.pdb"), { crate: "HumanityOS", hash: "fedcba9876543210" });
  assert.strictEqual(SA.parseDepName("readme.txt"), null);
  assert.strictEqual(SA.parseDepName("humanity_engine-123.rlib"), null, "a hash is 16 hex digits");
  assert.deepStrictEqual(SA.parseIncrementalDir("humanity_engine-1abc2def3gh4i"), { crate: "humanity_engine", id: "1abc2def3gh4i" });
});

test("the plan: old builds of our crate go; current ones, the newest few and dependencies stay", () => {
  const e = (kind, crate, key, ageDays, bytes = 100) => ({ kind, path: `${kind}/${crate}-${key}`, crate, key, mtimeMs: now - ageDays * DAY, bytes });
  const entries = [
    // our crate: 8 builds, the newest today, the oldest 40 days ago
    ...[0, 1, 2, 5, 9, 12, 20, 40].map((d, i) => e("deps", "humanity_engine", `h${i}`, d)),
    // a dependency with eight old copies (more than keep): never touched
    ...[30, 31, 32, 33, 34, 35, 36, 37].map((d, i) => e("deps", "wgpu", `w${i}`, d)),
    // incremental: two old sessions of our crate, one current
    e("incremental", "humanity_engine", "i0", 0),
    ...[10, 11, 12, 13, 14, 15, 16].map((d, i) => e("incremental", "humanity_engine", `i${i + 1}`, d)),
  ];
  const plan = SA.planPrune(entries, { crates: ["humanity_engine", "HumanityOS"], now, staleHours: 72, keep: 6 });
  const removed = plan.remove.map((x) => x.path).sort();
  // deps: the 6 newest kept (0,1,2,5,9,12 days), so only 20 and 40 days go
  assert.deepStrictEqual(removed.filter((p) => p.startsWith("deps/")), ["deps/humanity_engine-h6", "deps/humanity_engine-h7"]);
  // incremental: 8 folders, the 6 newest kept, the two oldest (15 and 16 days) go
  assert.deepStrictEqual(removed.filter((p) => p.startsWith("incremental/")), ["incremental/humanity_engine-i6", "incremental/humanity_engine-i7"]);
  assert.ok(!removed.some((p) => p.includes("wgpu")), "a dependency is never touched");
  // Recent but beyond the newest six: kept, because it is not yet stale.
  const recent = SA.planPrune(
    [0, 0.5, 1, 1.5, 2, 2.5, 2.9].map((d, i) => e("deps", "humanity_engine", `r${i}`, d)),
    { crates: ["humanity_engine"], now, staleHours: 72, keep: 6 }
  );
  assert.deepStrictEqual(recent.remove, [], "nothing written in the last 3 days is deleted");
  // A crate nobody built for a month keeps its newest six.
  const month = SA.planPrune(
    [30, 31, 32, 33, 34, 35, 36].map((d, i) => e("deps", "humanity_engine", `m${i}`, d)),
    { crates: ["humanity_engine"], now, staleHours: 72, keep: 6 }
  );
  assert.deepStrictEqual(month.remove.map((x) => x.key), ["m6"]);
});

test("the new layout's plan: each unit keeps its newest six, and anything else untouched for 12 hours goes", () => {
  // One entry per build/<package>/<hash>/ folder, as scanProfile makes them.
  const g = (crate, unit, key, hours) => ({ kind: "build", path: `build/${crate}/${unit}/${key}`, crate, unit, key, mtimeMs: now - hours * HOUR, bytes: 100, dir: true });
  const entries = [
    // the library's test program: 8 builds; the 6 newest stay, 20 h and 40 h are past 12 h and go
    ...[0, 1, 2, 5, 9, 11, 20, 40].map((h, i) => g("humanity_engine", "test-lib-humanity_engine", `t${i}`, h)),
    // one integration test, 7 builds all a month old: its own newest six stay, only the 7th goes.
    // (Counted with the library's builds, as one "crate", most of these would go.)
    ...[720, 721, 722, 723, 724, 725, 726].map((h, i) => g("humanity_engine", "test-integration-test-emdash_lint", `e${i}`, h)),
    // the game's program: 9 builds in the last 12 hours, so none is stale yet
    ...[0, 1, 2, 3, 4, 5, 6, 8, 11].map((h, i) => g("humanity_engine", "bin-HumanityOS", `b${i}`, h)),
    // a dependency with ten copies three months old: never touched
    ...[2160, 2161, 2162, 2163, 2164, 2165, 2166, 2167, 2168, 2169].map((h, i) => g("wgpu", "lib-wgpu", `w${i}`, h)),
  ];
  const plan = SA.planPrune(entries, { crates: ["humanity_engine", "humanity_core"], now, staleHours: 12, keep: 6 });
  assert.deepStrictEqual(
    plan.remove.map((x) => x.key).sort(),
    ["e6", "t6", "t7"],
    "exactly the test program's 20 h and 40 h builds and the integration test's seventh go"
  );
});

test("the new layout's scan: one build/<package>/<hash>/ folder is one group, judged by its newest write", () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_stale_scan_"));
  try {
    const prof = path.join(root, "debug");
    // our library, 8 builds a month old, but one fingerprint file of the newest rewritten an hour ago
    for (let i = 0; i < 8; i++) newGroup(prof, "humanity-engine", hx("e" + i), "lib-humanity_engine", 720 + i);
    const fresh = path.join(prof, "build", "humanity-engine", hx("e0"), "fingerprint", "invoked.timestamp");
    age(fresh, 1);
    // the old layout's build-script folder (build/<crate>-<hash>/), small: left alone
    const old = path.join(prof, "build", `humanity-engine-${hx("0ld")}`);
    fs.mkdirSync(path.join(old, "out"), { recursive: true });
    fs.writeFileSync(path.join(old, "build_script_build.exe"), "x");
    // a dependency's group: not even read when the crates are given
    newGroup(prof, "wgpu", hx("d1"), "lib-wgpu", 2000);

    const entries = SA.scanProfile(prof, { crates: ["humanity_engine"] }).filter((e) => e.kind === "build");
    assert.strictEqual(entries.length, 8, `the 8 groups of our library, found ${entries.length}: ${JSON.stringify(entries.map((e) => e.path))}`);
    for (const e of entries) {
      assert.strictEqual(e.crate, "humanity_engine", "the package folder's name, as a crate name");
      assert.strictEqual(e.unit, "lib-humanity_engine", "the unit, from the fingerprint file cargo names after it");
      assert.ok(e.dir && e.bytes >= 5000, "a group is a folder, its bytes every file in it");
    }
    const newest = entries.find((e) => e.key === hx("e0"));
    assert.ok(Math.abs(newest.mtimeMs - (now - HOUR)) < 60 * 1000, "a group is as new as the newest file in it (the fingerprint rewritten an hour ago)");
    assert.ok(!entries.some((e) => e.path.includes(`humanity-engine-${hx("0ld")}`)), "the old layout's build-script folder is never an entry");
    assert.ok(!entries.some((e) => e.path.includes("wgpu")), "a dependency's group is never an entry");
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("the new layout is told by a build/<package>/<16 hex>/ folder, never by build/ alone (step 0b's switch)", () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_stale_layout_"));
  try {
    const prof = path.join(root, "debug");
    assert.strictEqual(SA.usesNewLayout(prof), false, "no build/ at all");
    // the old layout: every name in build/ ends in -<16 hex>, even with a 16-hex name inside it
    fs.mkdirSync(path.join(prof, "build", `ring-${hx("1")}`, hx("2")), { recursive: true });
    // a package folder cargo made but never filled
    fs.mkdirSync(path.join(prof, "build", "wgpu", "out"), { recursive: true });
    assert.strictEqual(SA.usesNewLayout(prof), false, "old build-script folders and an empty package folder are not the new layout");
    assert.deepStrictEqual(SA.scanOldLayout(prof), [], "and then nothing is a leftover");
    fs.mkdirSync(path.join(prof, "build", "wgpu", hx("3")));
    assert.strictEqual(SA.usesNewLayout(prof), true, "one build/<package>/<16 hex>/ folder is");
    assert.deepStrictEqual(SA.scanOldLayout(prof).map((e) => [e.kind, path.basename(e.path)]), [["build", `ring-${hx("1")}`]], "then the old build-script folder is a leftover, the package folder is not");
    // the age rule is the folder's newest write anywhere inside it
    const now2 = Date.now();
    const e = { mtimeMs: now2 - 8 * DAY };
    assert.deepStrictEqual(SA.planOldLayout([e, { mtimeMs: now2 - 6 * DAY }], { now: now2, staleDays: 7 }), [e]);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("the workspace's crates include our build scripts (their incremental folders are ours too)", () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_stale_crates_"));
  try {
    fs.mkdirSync(path.join(root, "crates", "humanity-core"), { recursive: true });
    fs.writeFileSync(path.join(root, "crates", "humanity-core", "Cargo.toml"), '[package]\nname = "humanity-core"\nbuild = "../repo_root.rs"\n');
    const names = SA.workspaceCrates(root);
    assert.ok(names.includes("humanity_core"), "the crate");
    assert.ok(names.includes("build_script_repo_root"), "its build script, named after the file Cargo.toml's build line gives");
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

/** A made-up checkout with an old-layout deps folder; returns its paths. */
function fakeCheckout() {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_disk_guard_"));
  const deps = path.join(root, "target", "debug", "deps");
  const inc = path.join(root, "target", "debug", "incremental");
  fs.mkdirSync(deps, { recursive: true });
  fs.mkdirSync(inc, { recursive: true });
  fs.mkdirSync(path.join(root, "tests"));
  fs.writeFileSync(path.join(root, "tests", "emdash_lint.rs"), "");
  const put = (file, ageDays) => {
    fs.writeFileSync(file, "x".repeat(1000));
    const t = new Date(now - ageDays * DAY);
    fs.utimesSync(file, t, t);
  };
  // our crate: 8 builds of the test program (exe + pdb), the oldest 40 days
  const ages = [0, 1, 2, 5, 9, 12, 20, 40];
  ages.forEach((d, i) => {
    const h = String(i).repeat(16);
    put(path.join(deps, `humanity_engine-${h}.exe`), d);
    put(path.join(deps, `humanity_engine-${h}.pdb`), d);
  });
  // an integration test, two builds, both old: the newest six (both) stay
  put(path.join(deps, `emdash_lint-${"a".repeat(16)}.exe`), 50);
  put(path.join(deps, `emdash_lint-${"b".repeat(16)}.exe`), 60);
  // a dependency with eight very old copies (more than the six a crate keeps): all stay
  for (let i = 0; i < 8; i++) put(path.join(deps, `libwgpu-${String.fromCharCode(99 + i).repeat(16)}.rlib`), 90 + i);
  return { root, deps, inc, ages };
}

/** The guard on a made-up checkout, with C: never "filling" (steps 2 and 3 never run). */
function runGuard(root, extra = []) {
  const env = { ...process.env, PC_DISK_GUARD_WARN_PCT: "101", PC_DISK_GUARD_CRIT_PCT: "101" };
  return spawnSync(process.execPath, [GUARD, "--root", root, "--no-log", ...extra], { encoding: "utf8", env });
}

test("the disk guard deletes the old layout's old builds for real, and nothing else", () => {
  const { root, deps } = fakeCheckout();
  try {
    const dry = runGuard(root, ["--dry-run"]);
    assert.match(dry.stdout, /would delete 2 old build\(s\) of our crates/, dry.stdout + dry.stderr);
    assert.strictEqual(fs.readdirSync(deps).length, 26, "a dry run deletes nothing");
    const real = runGuard(root);
    assert.match(real.stdout, /deleted 2 old build\(s\) of our crates/, real.stdout + real.stderr);
    const left = fs.readdirSync(deps).sort();
    assert.ok(!left.includes(`humanity_engine-${"6".repeat(16)}.exe`) && !left.includes(`humanity_engine-${"7".repeat(16)}.pdb`), "the two oldest builds (20 and 40 days) are gone");
    assert.ok(left.includes(`humanity_engine-${"0".repeat(16)}.exe`), "today's build stays");
    assert.ok(left.includes(`humanity_engine-${"5".repeat(16)}.pdb`), "the sixth newest (12 days) stays");
    assert.ok(left.includes(`emdash_lint-${"b".repeat(16)}.exe`), "a crate's newest six stay however old");
    assert.strictEqual(left.filter((f) => f.startsWith("libwgpu-")).length, 8, "a dependency is never touched");
    assert.strictEqual(left.length, 22);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("the disk guard deletes the new layout's old builds for real, beside running builds, and nothing else", () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_disk_guard_new_"));
  const holders = [];
  try {
    fs.mkdirSync(path.join(root, "tests"));
    fs.writeFileSync(path.join(root, "tests", "emdash_lint.rs"), "");
    fs.mkdirSync(path.join(root, "crates", "humanity-core"), { recursive: true });
    const prof = path.join(root, "target", "debug");
    const G = (pkg, unit, tag, hours) => newGroup(prof, pkg, hx(tag), unit, hours);
    // the library's test program: 8 builds, the two past the newest six and past 12 h go
    const testLib = [0, 1, 2, 5, 9, 11, 20, 40].map((h, i) => G("humanity-engine", "test-lib-humanity_engine", "a" + i, h));
    // an integration test with 7 builds a month old: only the 7th goes
    const lint = [720, 721, 722, 723, 724, 725, 726].map((h, i) => G("humanity-engine", "test-integration-test-emdash_lint", "b" + i, h));
    // a crate's library: 9 builds in the last 12 hours, all stay
    const core = [0, 1, 2, 3, 4, 5, 6, 8, 11].map((h, i) => G("humanity-core", "lib-humanity_core", "c" + i, h));
    // the game's program: 8 builds, the 7th and 8th stale, but running programs use them: one names
    // the 7th on its command line, the other names the 8th only inside its argument file
    const bin = [0, 1, 2, 3, 4, 5, 50, 60].map((h, i) => G("humanity-engine", "bin-HumanityOS", "d" + i, h));
    // a dependency: ten copies three months old, all stay
    const dep = Array.from({ length: 10 }, (_, i) => G("wgpu", "lib-wgpu", "e" + i, 2160 + i));
    // the old layout's build-script folder, 40 days old: not one of step 0's groups; step 0b takes it
    // as a leftover of the old layout (pc-disk-guard.test.js has that step's cases)
    const oldBs = path.join(prof, "build", `humanity-engine-${hx("f0")}`);
    fs.mkdirSync(path.join(oldBs, "out"), { recursive: true });
    fs.writeFileSync(path.join(oldBs, "build_script_build.exe"), "x");
    for (const p of [path.join(oldBs, "build_script_build.exe"), path.join(oldBs, "out"), oldBs]) age(p, 960);

    // "A running build": a program whose command line names the stale bin group's out/ folder,
    // the way rustc names its --out-dir and every --extern it reads.
    const keepAlive = "setTimeout(() => {}, 120000)";
    holders.push(spawn(process.execPath, ["-e", keepAlive, path.join(bin[6], "out")], { stdio: "ignore", windowsHide: true }));
    // And one whose command line is only "@<argument file>", the way cargo hands rustc a long one
    // (humanity_engine's compiles: about 80 KB, 1,300 lines, one argument a line, every --extern in
    // it; seen 2026-12-20, when the command-line check alone could not see them).
    const argFile = path.join(root, "cargo-argfile.Ab12Cd");
    fs.writeFileSync(argFile, ["--crate-name", "HumanityOS", "--out-dir", path.join(bin[7], "out"), "-C", "incremental=" + path.join(prof, "incremental")].join("\n"));
    holders.push(spawn(process.execPath, ["-e", keepAlive, "@" + argFile], { stdio: "ignore", windowsHide: true }));

    const dry = runGuard(root, ["--dry-run"]);
    assert.match(dry.stdout, /would delete 3 old build\(s\) of our crates/, dry.stdout + dry.stderr);
    assert.ok(fs.existsSync(testLib[7]), "a dry run deletes nothing");

    const real = runGuard(root);
    const out = real.stdout + real.stderr;
    assert.match(real.stdout, /deleted 3 old build\(s\) of our crates/, out);
    assert.ok(!fs.existsSync(testLib[6]) && !fs.existsSync(testLib[7]), "the test program's 20 h and 40 h builds are gone\n" + out);
    assert.ok(!fs.existsSync(lint[6]), "the integration test's seventh build is gone\n" + out);
    for (const g of testLib.slice(0, 6)) assert.ok(fs.existsSync(g), "the newest six of the test program stay");
    for (const g of lint.slice(0, 6)) assert.ok(fs.existsSync(g), "the newest six of a unit stay however old");
    for (const g of core) assert.ok(fs.existsSync(g), "nothing written in the last 12 hours is deleted");
    assert.ok(fs.existsSync(bin[6]), "a stale build a running program names is left for the next run\n" + out);
    assert.ok(fs.existsSync(bin[7]), "and so is one a running program names only in its @argument file\n" + out);
    assert.match(real.stdout, /in use, left for the next run: 2 old build\(s\)/, "and the guard says it left them in use\n" + out);
    for (const g of dep) assert.ok(fs.existsSync(g), "a dependency's folders are never touched");
    assert.ok(!fs.existsSync(oldBs), "the old layout's build-script folder goes, beside the new layout, untouched for 40 days\n" + out);
    assert.match(real.stdout, /deleted 1 file\(s\) and folder\(s\) of the old layout .*: 1 build-script folder/, "by step 0b, not counted among step 0's 3 old builds\n" + out);
  } finally {
    for (const h of holders) h.kill();
    fs.rmSync(root, { recursive: true, force: true });
  }
});
