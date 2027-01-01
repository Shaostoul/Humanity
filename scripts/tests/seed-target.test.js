// The target seeder (scripts/seed-target.js; 2026-10-23, rewritten for cargo 1.100's layout on
// 2026-12-20, BUG-582), on a made-up warm target folder.
//
// THE FAILURE CLASS (2026-12-20). The seeder still copied the old layout (deps\, build\<name>-<hash>\,
// .fingerprint\), which cargo 1.100 never reads: on the main checkout that was about 44 GB of dead
// files into every new worktree, and no speed-up, while this test, written for the old layout, stayed
// green. What would make it harmful rather than useless: copying files cargo will not reuse (the old
// layout, our crates' builds, a path package's, a build no recent build of ours used), copying into a
// folder that already has builds, copying from a folder another toolchain built or cargo is building
// in, or losing the timestamps cargo compares. Each is checked here with real files. What would make
// it quietly half useful: seeding from a folder nobody built in for days (measured the same day: from
// the main checkout's, last built five days before, a seed covered 417 of the 738 dependency builds a
// first build used, from a lane's all 738), so the default source is checked too.
//
// Seen red 2026-12-20 against the seeder as it was: "a dependency build our crate used is copied
// (serde)" failed (it copied deps\ and nothing of build\<package>\<hash>\), the old-layout source was
// copied instead of refused, and the hex test had no function to call.

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const { spawn, spawnSync } = require("child_process");

const SEED = path.join(__dirname, "..", "seed-target.js");
const windows = process.platform === "win32";
const HOUR = 3600 * 1000;

function rustcRelease() {
  const v = spawnSync("rustc", ["-vV"], { cwd: path.join(__dirname, "..", ".."), encoding: "utf8" }).stdout || "";
  return (v.match(/^release: (.+)$/m) || [])[1];
}

/** The decimal cargo writes in fingerprint JSON for a 16-hex fingerprint file's content (low byte first). */
function decimalOf(hex) {
  let x = 0n;
  for (let i = 7; i >= 0; i--) x = (x << 8n) | BigInt(parseInt(hex.slice(i * 2, i * 2 + 2), 16));
  return x.toString();
}

/** Set every file and folder under dir (dir included) to `hours` ago. */
function ageTree(dir, hours) {
  const t = new Date(Date.now() - hours * HOUR);
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) ageTree(p, hours);
    else fs.utimesSync(p, t, t);
  }
  fs.utimesSync(dir, t, t);
}

/**
 * One new-layout build: build/<pkg>/<hash>/ with fingerprint/<unit> (the fingerprint as 16 hex),
 * fingerprint/<unit>.json naming its dependencies' fingerprints the way cargo writes them (decimal,
 * past 2^53), and out/ (or run/ for a build script's run). Every write `hours` old.
 */
function build(profileDir, pkg, hash, unit, fp, deps, hours, { run = false } = {}) {
  const dir = path.join(profileDir, "build", pkg, hash);
  fs.mkdirSync(path.join(dir, "fingerprint"), { recursive: true });
  fs.writeFileSync(path.join(dir, "fingerprint", unit), fp);
  const depList = deps.map((d, i) => `[${1000 + i},"dep${i}",false,${decimalOf(d)}]`).join(",");
  fs.writeFileSync(path.join(dir, "fingerprint", unit + ".json"), `{"rustc":1,"features":"[]","deps":[${depList}],"local":[{"CheckDepInfo":{"dep_info":"x","fingerprint":"mtime"}}],"rustflags":[],"config":1,"compile_kind":0}`);
  fs.writeFileSync(path.join(dir, "fingerprint", "dep-" + unit), "dep-info");
  fs.writeFileSync(path.join(dir, "fingerprint", "invoked.timestamp"), "This file has an mtime of when this was started.");
  if (run) {
    fs.mkdirSync(path.join(dir, "run"), { recursive: true });
    fs.writeFileSync(path.join(dir, "run", "root-output"), path.join(dir, "out"));
    fs.writeFileSync(path.join(dir, "run", "output"), "cargo:rustc-cfg=x");
  } else {
    fs.mkdirSync(path.join(dir, "out"), { recursive: true });
    fs.writeFileSync(path.join(dir, "out", `lib${pkg.replace(/-/g, "_")}-${hash}.rlib`), "x".repeat(500));
  }
  ageTree(dir, hours);
  return dir;
}

const FP = { serde: "011243674354ac0a", itoa: "1111111111111111", sqlite: "2222222222222222", sqliteRun: "3333333333333333", egui: "4444444444444444", eguiWinit: "5555555555555555", wgpuOld: "6666666666666666" };
const H = (c) => c.repeat(16);

/**
 * A warm target folder as cargo 1.100 leaves one beside the old layout. Our library's 7 builds: the
 * newest names serde (which names itoa), libsqlite3-sys (whose build script's run is a build of its
 * own) and egui-winit (built on egui, a path package); the 7th newest names an old wgpu. Also an
 * unfinished serde build, the old layout's deps\, .fingerprint\ and build\<name>-<hash>\, and
 * incremental\.
 */
function warmTarget(root, release) {
  const t = path.join(root, "warm");
  const d = path.join(t, "debug");
  const b = {
    serde: build(d, "serde", H("a"), "lib-serde", FP.serde, [FP.itoa], 100),
    itoa: build(d, "itoa", H("b"), "lib-itoa", FP.itoa, [], 100),
    sqlite: build(d, "libsqlite3-sys", H("c"), "lib-libsqlite3_sys", FP.sqlite, [FP.sqliteRun], 100),
    sqliteRun: build(d, "libsqlite3-sys", H("d"), "run-build-script-build-script-build", FP.sqliteRun, [], 100, { run: true }),
    egui: build(d, "egui", H("e"), "lib-egui", FP.egui, [], 100),
    eguiWinit: build(d, "egui-winit", H("f"), "lib-egui_winit", FP.eguiWinit, [FP.egui], 100),
    wgpuOld: build(d, "wgpu", "0123456789abcdef", "lib-wgpu", FP.wgpuOld, [], 500),
  };
  // our library: 7 builds; the newest (1 h) names serde, sqlite and egui-winit, the oldest (300 h) the old wgpu
  const ours = [1, 2, 3, 4, 5, 6, 300].map((h, i) =>
    build(d, "humanity-engine", (i + "0123456789abcde").slice(0, 16), "lib-humanity_engine", `9${i}`.repeat(8), i === 0 ? [FP.serde, FP.sqlite, FP.eguiWinit] : i === 6 ? [FP.wgpuOld] : [], h)
  );
  // a serde build that never finished: no unit fingerprint file
  const unfinished = path.join(d, "build", "serde", H("7"));
  fs.mkdirSync(path.join(unfinished, "fingerprint"), { recursive: true });
  fs.writeFileSync(path.join(unfinished, "fingerprint", "invoked.timestamp"), "x");
  // the old layout and incremental
  for (const [rel, body] of [
    ["deps/libserde-0123456789abcdef.rlib", "old"],
    [".fingerprint/serde-0123456789abcdef/lib-serde", "old"],
    ["build/serde-0123456789abcdef/out/x.o", "old"],
    ["incremental/humanity_engine-abc123/s-1/dep-graph.bin", "x"],
  ]) {
    fs.mkdirSync(path.dirname(path.join(d, rel)), { recursive: true });
    fs.writeFileSync(path.join(d, rel), body);
  }
  fs.writeFileSync(path.join(t, ".rustc_info.json"), JSON.stringify({ outputs: { x: { stdout: `rustc 1.99.1\nrelease: ${release}\n` } } }));
  return { t, d, b, ours, unfinished };
}

const seed = (from, to, extra = []) => spawnSync(process.execPath, [SEED, "--from", from, "--to", to, "--path-packages", "egui,humanity-engine", ...extra], { encoding: "utf8" });

// The script is only ever run with --from and --to here, never require()d: the seeder as it was
// had no require.main guard, so loading it ran it with no arguments, and on 2026-12-20 that copied
// the main checkout's target\debug (58 GB, 58 s) into the worktree running this test.

test("this file writes fingerprints the way cargo does (a real pair), so the seeder's reading is tested against cargo's", () => {
  // 2026-12-20, a lane's worktree: humanity-core's lib-humanity_core.json names serde_json by
  // 769082284845502977, and that serde_json build's fingerprint/lib-serde_json holds 011243674354ac0a:
  // the 64-bit number's bytes, low first. FP.serde below is that very fingerprint.
  assert.strictEqual(decimalOf("011243674354ac0a"), "769082284845502977");
  assert.strictEqual(FP.serde, "011243674354ac0a");
});

test("copies the dependency builds our crates' recent builds used, with their timestamps, and nothing else", () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_seed_"));
  try {
    const w = warmTarget(root, rustcRelease());
    const to = path.join(root, "fresh");
    const r = seed(w.t, to);
    const out = r.stdout + r.stderr;
    assert.strictEqual(r.status, 0, out);
    const d = path.join(to, "debug");
    const there = (b) => path.join(d, path.relative(w.d, b));
    for (const k of ["serde", "itoa", "sqlite", "sqliteRun"]) assert.ok(fs.existsSync(path.join(there(w.b[k]), "fingerprint", "invoked.timestamp")), `a dependency build our crate used is copied (${k}), its transitive ones and a build script's run too\n` + out);
    assert.ok(fs.existsSync(path.join(there(w.b.sqliteRun), "run", "root-output")), "a build script's run keeps the OUT_DIR it ran with (cargo rewrites it on reading)");
    assert.ok(!fs.existsSync(there(w.b.egui)), "a path package's build is not copied (its hash is this checkout's own)\n" + out);
    assert.ok(!fs.existsSync(there(w.b.eguiWinit)), "nor a build of a registry crate built on one\n" + out);
    assert.ok(!fs.existsSync(there(w.b.wgpuOld)), "nor a build only our 7th newest build used\n" + out);
    for (const g of w.ours) assert.ok(!fs.existsSync(there(g)), "nor our crate's own builds");
    assert.ok(!fs.existsSync(there(w.unfinished)), "nor a build that never finished");
    for (const old of ["deps", ".fingerprint", "build/serde-0123456789abcdef", "incremental"]) assert.ok(!fs.existsSync(path.join(d, old)), `nor ${old}: cargo 1.100 reads none of the old layout, and incremental is ours\n` + out);
    const src = path.join(w.b.serde, "out", `libserde-${H("a")}.rlib`);
    const m = fs.statSync(path.join(there(w.b.serde), "out", `libserde-${H("a")}.rlib`)).mtimeMs;
    assert.ok(Math.abs(m - fs.statSync(src).mtimeMs) < 2000, "the timestamp is kept (cargo compares them)");
    assert.match(r.stdout, /4 of the 15 builds there are dependency builds/, out);
    // A second seed into the same folder is refused: it holds builds now.
    const again = seed(w.t, to);
    assert.strictEqual(again.status, 1, again.stdout + again.stderr);
    assert.match(again.stderr, /already holds builds/);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("a source cargo 1.100 never built in (the old layout only) is refused, saying why", () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_seed_"));
  try {
    const t = path.join(root, "old");
    for (const rel of ["debug/deps/libwgpu-0123456789abcdef.rlib", "debug/.fingerprint/wgpu-0123456789abcdef/lib-wgpu", "debug/build/libsqlite3-sys-1111111111111111/out/sqlite3.o"]) {
      fs.mkdirSync(path.dirname(path.join(t, rel)), { recursive: true });
      fs.writeFileSync(path.join(t, rel), "x");
    }
    fs.writeFileSync(path.join(t, ".rustc_info.json"), JSON.stringify({ outputs: { x: { stdout: `release: ${rustcRelease()}\n` } } }));
    const r = seed(t, path.join(root, "fresh"));
    assert.strictEqual(r.status, 1, r.stdout + r.stderr);
    assert.match(r.stderr, /Cargo 1\.100 reuses nothing of the old layout/, r.stdout + r.stderr);
    assert.ok(!fs.existsSync(path.join(root, "fresh")), "nothing copied");
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("a folder another toolchain built is refused", () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_seed_"));
  try {
    const { t } = warmTarget(root, "1.0.0");
    const r = seed(t, path.join(root, "fresh"));
    assert.strictEqual(r.status, 1, r.stdout + r.stderr);
    assert.match(r.stderr, /was built by rustc 1\.0\.0; this checkout uses/);
    assert.ok(!fs.existsSync(path.join(root, "fresh", "debug", "build")), "nothing copied");
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("a source cargo is building in is refused (Windows: its lock is a byte-range lock a reader sees)", { skip: !windows && "cargo's lock is advisory off Windows" }, async () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_seed_"));
  let ps = null;
  try {
    const { t, d } = warmTarget(root, rustcRelease());
    const lock = path.join(d, ".cargo-build-lock");
    fs.writeFileSync(lock, "");
    ps = await new Promise((resolve, reject) => {
      const p = spawn("powershell", ["-NoProfile", "-NonInteractive", "-Command", "$f=[System.IO.File]::Open($env:HUM_HOLD_FILE,'Open','ReadWrite','ReadWrite'); $f.Lock(0,[long]::MaxValue); 'locked'; Start-Sleep 120"], { windowsHide: true, env: { ...process.env, HUM_HOLD_FILE: lock } });
      p.stdout.on("data", (x) => String(x).includes("locked") && resolve(p));
      p.on("error", reject);
      p.on("exit", (code) => reject(new Error("the lock holder exited early: " + code)));
    });
    const r = seed(t, path.join(root, "fresh"));
    assert.strictEqual(r.status, 1, r.stdout + r.stderr);
    assert.match(r.stderr, /cargo is building in .* right now/, r.stdout + r.stderr);
    assert.ok(!fs.existsSync(path.join(root, "fresh", "debug", "build")), "nothing copied");
  } finally {
    if (ps) await new Promise((res) => (ps.exitCode !== null ? res() : (ps.once("exit", res), ps.kill())));
    fs.rmSync(root, { recursive: true, force: true });
  }
});

/** Hold a file the way cargo holds its build lock (LockFileEx, whole file). Windows only. */
function holdLock(file) {
  return new Promise((resolve, reject) => {
    const p = spawn("powershell", ["-NoProfile", "-NonInteractive", "-Command", "$f=[System.IO.File]::Open($env:HUM_HOLD_FILE,'Open','ReadWrite','ReadWrite'); $f.Lock(0,[long]::MaxValue); 'locked'; Start-Sleep 120"], { windowsHide: true, env: { ...process.env, HUM_HOLD_FILE: file } });
    p.stdout.on("data", (x) => String(x).includes("locked") && resolve(p));
    p.on("error", reject);
    p.on("exit", (code) => reject(new Error("the lock holder exited early: " + code)));
  });
}

test("with no --from, the source is the repository's target folder that most recently built our crates, passing over one cargo is building in", async () => {
  const root = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_seed_pick_"));
  let ps = null;
  try {
    const repo = path.join(root, "repo");
    const release = rustcRelease();
    // the main checkout's folder: our crates last built 50 hours ago (the disk guard has since
    // deleted the builds that named most of what today's tree uses)
    const main = warmTarget(path.join(root, "m"), release);
    for (const g of main.ours) ageTree(g, 50);
    fs.mkdirSync(repo, { recursive: true });
    fs.renameSync(main.t, path.join(repo, "target"));
    // a lane's worktree: built an hour ago
    const lane = warmTarget(path.join(root, "l"), release);
    fs.mkdirSync(path.join(repo, ".claude", "worktrees", "lane"), { recursive: true });
    fs.renameSync(lane.t, path.join(repo, ".claude", "worktrees", "lane", "target"));
    // a worktree with no build of ours at all
    fs.mkdirSync(path.join(repo, ".claude", "worktrees", "empty", "target", "debug"), { recursive: true });
    const run = (to) => spawnSync(process.execPath, [SEED, "--repo", repo, "--to", to, "--path-packages", "egui,humanity-engine", "--dry-run"], { encoding: "utf8" });

    const r = run(path.join(root, "fresh1"));
    assert.strictEqual(r.status, 0, r.stdout + r.stderr);
    assert.match(r.stdout, new RegExp(`seed-target: .*worktrees.lane.target.debug -> .*the most recently built of 2 target folder\\(s\\)`), "the lane's folder, built an hour ago, not the main checkout's\n" + r.stdout + r.stderr);

    if (windows) {
      fs.writeFileSync(path.join(repo, ".claude", "worktrees", "lane", "target", "debug", ".cargo-build-lock"), "");
      ps = await holdLock(path.join(repo, ".claude", "worktrees", "lane", "target", "debug", ".cargo-build-lock"));
      const busy = run(path.join(root, "fresh2"));
      assert.strictEqual(busy.status, 0, busy.stdout + busy.stderr);
      assert.match(busy.stdout, /passed over .*lane.*cargo is building there/, busy.stdout + busy.stderr);
      assert.match(busy.stdout, new RegExp(`seed-target: ${repo.replace(/\\/g, "\\\\")}.target.debug -> `), "the next newest, the main checkout's\n" + busy.stdout + busy.stderr);
    }
  } finally {
    if (ps) await new Promise((res) => (ps.exitCode !== null ? res() : (ps.once("exit", res), ps.kill())));
    fs.rmSync(root, { recursive: true, force: true });
  }
});
