// The disk guard's steps 1 to 3 (scripts/pc-disk-guard.js), beside running builds (2026-12-20), and
// step 0b, the old layout's leftovers (BUG-582, at the end of this file). Step 0, old builds of our
// crates in every target folder, is tested in stale-artifacts.test.js.
//
// THE FAILURE CLASS (2026-12-20). Steps 1 to 3 did nothing while cargo, rustc or HumanityOS ran
// anywhere on the machine, and with seven lanes building all day something always did: the log
// shows "busy: cargo.exe, rustc.exe running, nothing touched" hourly while C: went from 55% to 84%
// in two days, past the 75% that should have pruned the incremental caches. Behind that switch hid
// a worse fault: step 1 judged a worktree idle by the old layout's .fingerprint/ files, which cargo
// 1.100 no longer writes, so it measured a lane compiling at that moment as 28 hours idle. Had the
// busy switch ever let step 1 run, it would have deleted that lane's target folder mid-build.
//
// So each step now judges each target folder by its own files and its own users: a worktree is
// idle when nothing in its own folder was written for 48 h (the new layout's fingerprints
// included), and no step deletes a target folder whose cargo lock is held or that a running
// program names (rustc names its --out-dir, every --extern and the incremental folder; a test
// program or the game runs from inside it). What would make these checks unable to fail: a fake
// checkout where nothing qualifies (so "nothing to do" passes), or a "running build" the guard
// cannot see. So each case below has both a folder that must go and one that must stay, and the
// running build is a real process whose command line names the folder, the way rustc's does.
//
// Seen red 2026-12-20 against the old code, as the machine runs it (lanes building): every case,
// the guard printing "busy: cargo.exe, rustc.exe running, nothing touched". With its busy switch
// turned off (PC_DISK_GUARD_BUSY=no-such-program.exe), what the old steps would have done:
//   step 1, "a worktree that compiled an hour ago is not idle: its new-layout fingerprint counts"
//     ("deleted .claude\worktrees\b\target (worktree idle 72 h)");
//   step 1, "a target a running program names is left for the next run" (deleted c's target);
//   step 1, the held lock: "could not finish deleting .claude\worktrees\e\target (EPERM)", a
//     target half-deleted under a running cargo;
//   step 2, "the incremental cache compiled minutes ago stays" ("deleted target\debug\incremental");
//   step 3, "a main target a running build names is kept" ("deleted target").
// And against the new code, each check switched off in turn (no process named, no lock seen, the
// old idle rule, step 2 keeping six, step 3 ignoring users) turned its case red.

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { spawn, spawnSync } = require("child_process");

const HOUR = 3600 * 1000;
const now = Date.now();
const GUARD = path.join(__dirname, "..", "pc-disk-guard.js");

/** Set a file's or folder's times to `hours` ago. */
function age(p, hours) {
  const t = new Date(now - hours * HOUR);
  fs.utimesSync(p, t, t);
}

/** Every file and folder under dir, deepest first, aged `hours` (dir itself last). */
function ageTree(dir, hours) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) ageTree(p, hours);
    else age(p, hours);
  }
  age(dir, hours);
}

/**
 * A target folder as cargo 1.100 leaves it: target/.rustc_info.json, debug/ with its lock files, one
 * new-layout group of our crate (build/humanity-core/<hash>/ with fingerprint/ and out/), a
 * dependency's group and one incremental folder. Every write `hours` old. Returns the paths.
 */
function fakeTarget(target, hours) {
  const debug = path.join(target, "debug");
  const g = path.join(debug, "build", "humanity-core", "0123456789abcdef");
  const dep = path.join(debug, "build", "wgpu", "fedcba9876543210");
  const inc = path.join(debug, "incremental", "humanity_core-1abc2def3gh4i", "s-abc-def");
  for (const d of [path.join(g, "fingerprint"), path.join(g, "out"), path.join(dep, "out"), inc]) fs.mkdirSync(d, { recursive: true });
  const files = {
    info: path.join(target, ".rustc_info.json"),
    lock: path.join(debug, ".cargo-build-lock"),
    artifactLock: path.join(debug, ".cargo-artifact-lock"),
    fingerprint: path.join(g, "fingerprint", "invoked.timestamp"),
    unit: path.join(g, "fingerprint", "lib-humanity_core"),
    rlib: path.join(g, "out", "libhumanity_core-0123456789abcdef.rlib"),
    depRlib: path.join(dep, "out", "libwgpu-fedcba9876543210.rlib"),
    session: path.join(inc, "dep-graph.bin"),
  };
  for (const f of Object.values(files)) fs.writeFileSync(f, f.endsWith("lock") ? "" : "x".repeat(100));
  ageTree(target, hours);
  return { target, debug, group: g, ...files };
}

/** A made-up checkout: tests/ and crates/ (the guard reads our crates' names there), no target yet. */
function fakeCheckout(tag) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), `hum_guard_${tag}_`));
  fs.mkdirSync(path.join(root, "tests"));
  fs.writeFileSync(path.join(root, "tests", "emdash_lint.rs"), "");
  fs.mkdirSync(path.join(root, "crates", "humanity-core"), { recursive: true });
  return root;
}
const worktreeTarget = (root, name) => path.join(root, ".claude", "worktrees", name, "target");

/** Run the guard on a checkout. warn/crit: the drive levels steps 2 and 3 start at (101: never). */
function runGuard(root, { warn = 101, crit = 101, dry = false, env: extra = {} } = {}) {
  const env = { ...process.env, PC_DISK_GUARD_WARN_PCT: String(warn), PC_DISK_GUARD_CRIT_PCT: String(crit), PC_DISK_GUARD_IDLE_HOURS: "48", ...extra };
  const r = spawnSync(process.execPath, [GUARD, "--root", root, "--no-log", ...(dry ? ["--dry-run"] : [])], { encoding: "utf8", env });
  return { stdout: r.stdout, all: `exit ${r.status}\n${r.stdout}${r.stderr}` };
}

/** "A running build": a process whose command line names `p`, the way rustc names its folders. */
function holdByCommandLine(p) {
  return spawn(process.execPath, ["-e", "setTimeout(() => {}, 120000)", p], { stdio: "ignore", windowsHide: true });
}

/** End a helper process and wait until it is gone (a held file can be deleted only then). */
function stop(child) {
  return new Promise((resolve) => {
    if (!child || child.exitCode !== null || child.signalCode !== null) return resolve();
    child.once("exit", () => resolve());
    child.kill();
  });
}

/**
 * Hold a file the way cargo holds its build lock (LockFileEx, whole file). Windows only. The path
 * goes in through the environment, not the command line, so only the lock can give the build away
 * (with the path on the command line, the guard's command-line check found it and this test
 * passed with the lock check switched off: seen 2026-12-20).
 */
function holdLock(file) {
  return new Promise((resolve, reject) => {
    const ps = spawn(
      "powershell",
      ["-NoProfile", "-NonInteractive", "-Command", "$f=[System.IO.File]::Open($env:HUM_HOLD_FILE,'Open','ReadWrite','ReadWrite'); $f.Lock(0,[long]::MaxValue); 'locked'; Start-Sleep 120"],
      { windowsHide: true, env: { ...process.env, HUM_HOLD_FILE: file } }
    );
    ps.stdout.on("data", (d) => String(d).includes("locked") && resolve(ps));
    ps.on("error", reject);
    ps.on("exit", (code) => reject(new Error("the lock holder exited early: " + code)));
  });
}

test("step 1: an idle worktree's target goes while builds run elsewhere; one whose only recent write is a new-layout fingerprint stays", () => {
  const root = fakeCheckout("idle");
  try {
    // a: nothing written for 3 days: idle
    const a = fakeTarget(worktreeTarget(root, "a"), 72);
    // b: the same, except cargo rewrote one fingerprint file in build/humanity-core/<hash>/ an
    // hour ago, which is all a lane's compile of our crate changes in the new layout (no
    // .fingerprint/ folder, no deps/, the profile folder's own date untouched)
    const b = fakeTarget(worktreeTarget(root, "b"), 72);
    age(b.fingerprint, 1);

    const r = runGuard(root);
    assert.ok(!fs.existsSync(a.target), "an idle worktree's target is deleted, even while cargo runs elsewhere on the machine\n" + r.all);
    assert.ok(fs.existsSync(b.rlib), "a worktree that compiled an hour ago is not idle: its new-layout fingerprint counts\n" + r.all);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("step 1: a target a running program names is kept, idle or not", async () => {
  const root = fakeCheckout("inuse");
  let holder = null;
  try {
    const c = fakeTarget(worktreeTarget(root, "c"), 72);
    const d = fakeTarget(worktreeTarget(root, "d"), 72);
    holder = holdByCommandLine(path.join(c.group, "out"));
    const r = runGuard(root);
    assert.ok(fs.existsSync(c.rlib), "a target a running program names is left for the next run\n" + r.all);
    assert.match(r.stdout, /in use/, "and the guard says why\n" + r.all);
    assert.ok(!fs.existsSync(d.target), "beside it, an idle target nobody names goes\n" + r.all);
  } finally {
    await stop(holder);
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("step 1: a target whose cargo lock is held is kept (Windows: cargo's lock is a byte-range lock a reader sees)", { skip: process.platform !== "win32" && "cargo's lock is advisory off Windows; the command-line test covers it there" }, async () => {
  const root = fakeCheckout("lock");
  let ps = null;
  try {
    const e = fakeTarget(worktreeTarget(root, "e"), 72);
    ps = await holdLock(e.lock);
    const r = runGuard(root);
    assert.ok(fs.existsSync(e.rlib), "a target cargo is building in (its build lock held) is never deleted\n" + r.all);
    assert.match(r.stdout, /in use/, r.all);
  } finally {
    await stop(ps);
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("step 2: at the warning level, incremental caches untouched for 12 hours go in every target, the fresh ones stay", () => {
  const root = fakeCheckout("warn");
  try {
    const main = fakeTarget(path.join(root, "target"), 0.1);
    const incRoot = path.join(main.debug, "incremental");
    const mk = (base, name, hours) => {
      const d = path.join(base, name, "s-1-2");
      fs.mkdirSync(d, { recursive: true });
      fs.writeFileSync(path.join(d, "dep-graph.bin"), "x".repeat(100));
      ageTree(path.join(base, name), hours);
      return path.join(base, name);
    };
    const fresh = mk(incRoot, "humanity_engine-aaaaaaaaaaaaa", 0.2);
    const old20 = mk(incRoot, "humanity_engine-bbbbbbbbbbbbb", 20);
    const old30 = mk(incRoot, "humanity_core-ccccccccccccc", 30);
    // a worktree compiled an hour ago (so step 1 keeps it), with an incremental cache 20 h old
    const w = fakeTarget(worktreeTarget(root, "f"), 1);
    const wOld = mk(path.join(w.debug, "incremental"), "humanity_engine-ddddddddddddd", 20);

    const dry = runGuard(root, { warn: 0, dry: true });
    assert.ok(fs.existsSync(old20) && fs.existsSync(wOld), "a dry run deletes nothing\n" + dry.all);
    const r = runGuard(root, { warn: 0 });
    assert.ok(fs.existsSync(fresh), "the incremental cache compiled minutes ago stays (a build may be using it)\n" + r.all);
    assert.ok(!fs.existsSync(old20) && !fs.existsSync(old30), "the main target's caches untouched for 12 h go, though they are among their crate's newest six\n" + r.all);
    assert.ok(!fs.existsSync(wOld), "and a worktree's too: the warning level covers every target folder\n" + r.all);
    assert.ok(fs.existsSync(main.rlib) && fs.existsSync(w.rlib), "nothing but incremental caches goes at the warning level\n" + r.all);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("step 3: at the critical level the main target goes, unless a build is using it", async () => {
  const root = fakeCheckout("crit");
  let holder = null;
  try {
    const main = fakeTarget(path.join(root, "target"), 1);
    holder = holdByCommandLine(path.join(main.group, "out"));
    const busy = runGuard(root, { warn: 101, crit: 0 });
    assert.ok(fs.existsSync(main.rlib), "a main target a running build names is kept\n" + busy.all);
    assert.match(busy.stdout, /in use/, busy.all);
    await stop(holder); // gone before the guard looks, so it cannot still be listed
    holder = null;
    const free = runGuard(root, { warn: 101, crit: 0 });
    assert.ok(!fs.existsSync(main.target), "with nobody using it, the critical level deletes the main target, though builds run elsewhere\n" + free.all);
  } finally {
    await stop(holder);
    fs.rmSync(root, { recursive: true, force: true });
  }
});

// ---- Step 0b: the old layout's leftovers (2026-12-20, BUG-582) ----
//
// THE FAILURE CLASS. Cargo 1.100 reads nothing of the old layout, yet every profile folder built
// before and since still held it whole: on 2026-12-20 about 105 GB, none written for 30 days
// (dependencies' files in deps/: 44.1 GB in the main checkout's debug, 13.2 GB in its release,
// 39.4 GB in a lane's worktree; our crates' deps/ files the "newest six" rule keeps forever,
// 8.4 GB; old build-script folders build/<name>-<16 hex>/, about 6 GB). Step 0 never touches a
// dependency and leaves those build-script folders alone, so nothing would ever have deleted them.
// What would make these cases unable to fail: a profile where nothing is old (so "nothing to do"
// passes), or one where the old layout is all there is. So each case has leftovers that must go
// beside ones that must stay, and the profile's own outputs (HumanityOS.exe, which cargo left as a
// hard link of deps\HumanityOS.exe) are checked byte for byte afterwards.

/**
 * A profile folder built in before cargo 1.100 and since, as the main checkout's target\debug was
 * on 2026-12-20. The new layout (only when `newLayout`): one group of our crate and one of a
 * dependency, written an hour ago. The old layout, every write `oldHours` old: deps/ with our
 * crate's files, a dependency's, HumanityOS.exe and a folder a test program left beside itself;
 * two build-script folders build/<name>-<16 hex>/; .fingerprint/. The profile's own outputs:
 * HumanityOS.exe (a hard link of deps\HumanityOS.exe, as the old cargo left it), HumanityOS.pdb
 * and libhumanity_engine.rlib, `oldHours` old too. Returns the paths.
 */
function mixedProfile(profileDir, { oldHours = 720, newLayout = true } = {}) {
  const p = (...parts) => path.join(profileDir, ...parts);
  const old = {
    ourRlib: p("deps", "libhumanity_engine-0123456789abcdef.rlib"),
    ourTest: p("deps", "humanity_engine-0123456789abcdef.exe"),
    depRlib: p("deps", "libwgpu-fedcba9876543210.rlib"),
    depRmeta: p("deps", "libwgpu-fedcba9876543210.rmeta"),
    depsExe: p("deps", "HumanityOS.exe"),
    testLeft: p("deps", "downloads", "textures.zip"),
    buildScript: p("build", "libsqlite3-sys-1111111111111111", "out", "sqlite3.o"),
    ourBuildScript: p("build", "humanity-engine-2222222222222222", "build_script_build.exe"),
    fingerprint: p(".fingerprint", "wgpu-fedcba9876543210", "lib-wgpu"),
  };
  for (const f of Object.values(old)) {
    fs.mkdirSync(path.dirname(f), { recursive: true });
    fs.writeFileSync(f, "x".repeat(1000));
  }
  const top = { exe: p("HumanityOS.exe"), pdb: p("HumanityOS.pdb"), rlib: p("libhumanity_engine.rlib") };
  fs.linkSync(old.depsExe, top.exe);
  fs.writeFileSync(top.pdb, "the profile's own debug file");
  fs.writeFileSync(top.rlib, "the profile's own library");
  fs.writeFileSync(p(".cargo-build-lock"), "");
  ageTree(profileDir, oldHours);
  const fresh = {};
  if (newLayout) {
    fresh.ourGroup = p("build", "humanity-engine", "00112233445566ff", "out", "libhumanity_engine-00112233445566ff.rlib");
    fresh.depGroup = p("build", "wgpu", "ffeeddccbbaa9988", "out", "libwgpu-ffeeddccbbaa9988.rlib");
    for (const f of Object.values(fresh)) {
      fs.mkdirSync(path.dirname(f), { recursive: true });
      fs.writeFileSync(f, "x".repeat(1000));
      fs.mkdirSync(path.join(path.dirname(path.dirname(f)), "fingerprint"), { recursive: true });
      ageTree(path.dirname(path.dirname(f)), 1);
    }
  }
  return { profileDir, old, top, fresh, topBytes: Object.fromEntries(Object.entries(top).map(([k, f]) => [k, fs.readFileSync(f)])) };
}

/** The profile's own outputs are all there, byte for byte. */
function assertTopUntouched(m, out) {
  for (const [k, f] of Object.entries(m.top)) {
    assert.ok(fs.existsSync(f), `the profile's own ${path.basename(f)} is never deleted\n` + out);
    assert.ok(fs.readFileSync(f).equals(m.topBytes[k]), `the profile's own ${path.basename(f)} is unchanged\n` + out);
  }
}

test("step 0b: in a profile that holds the new layout, the old layout's leftovers nothing wrote for 7 days go; recent ones, the profile's own outputs and the new layout stay", () => {
  const root = fakeCheckout("oldlayout");
  try {
    const m = mixedProfile(path.join(root, "target", "debug"));
    // Recent leftovers: a dependency's file in deps/ written 2 days ago, and an old build-script
    // folder with one file inside it written yesterday (a folder is as new as its newest write).
    const recentDep = path.join(m.profileDir, "deps", "libserde-abcdefabcdefabcd.rlib");
    fs.writeFileSync(recentDep, "x".repeat(1000));
    age(recentDep, 48);
    const recentBs = path.join(m.profileDir, "build", "ring-3333333333333333");
    fs.mkdirSync(path.join(recentBs, "out", "deep"), { recursive: true });
    fs.writeFileSync(path.join(recentBs, "out", "deep", "fresh.o"), "x");
    fs.writeFileSync(path.join(recentBs, "output"), "x");
    ageTree(recentBs, 720);
    age(path.join(recentBs, "out", "deep", "fresh.o"), 24);

    const dry = runGuard(root, { dry: true });
    assert.match(dry.stdout, /would delete 9 file\(s\) and folder\(s\) of the old layout/, "the dry run says what it would delete\n" + dry.all);
    for (const f of Object.values(m.old)) assert.ok(fs.existsSync(f), "a dry run deletes nothing\n" + dry.all);

    const r = runGuard(root);
    assert.match(r.stdout, /deleted 9 file\(s\) and folder\(s\) of the old layout/, r.all);
    for (const [k, f] of Object.entries(m.old)) assert.ok(!fs.existsSync(f), `the old layout's ${k} (${path.relative(m.profileDir, f)}), untouched for 30 days, is deleted, a dependency's too\n` + r.all);
    assert.ok(!fs.existsSync(path.join(m.profileDir, ".fingerprint")), "an emptied .fingerprint folder goes with its contents\n" + r.all);
    assert.ok(fs.existsSync(recentDep), "a file in deps/ written 2 days ago stays\n" + r.all);
    assert.ok(fs.existsSync(path.join(recentBs, "output")), "a build-script folder with a file written yesterday stays whole\n" + r.all);
    assertTopUntouched(m, r.all);
    for (const f of Object.values(m.fresh)) assert.ok(fs.existsSync(f), "the new layout's builds are not this step's\n" + r.all);

    // The knob: PC_DISK_GUARD_OLD_LAYOUT_DAYS=1 takes the 2-day-old file and the folder too.
    const one = runGuard(root, { env: { PC_DISK_GUARD_OLD_LAYOUT_DAYS: "0.5" } });
    assert.ok(!fs.existsSync(recentDep) && !fs.existsSync(recentBs), "PC_DISK_GUARD_OLD_LAYOUT_DAYS sets the age\n" + one.all);
    assert.ok(!fs.existsSync(path.join(m.profileDir, "deps")), "an emptied deps folder goes with its contents\n" + one.all);
    assertTopUntouched(m, one.all);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("step 0b: a profile that holds only the old layout is left alone (an older cargo still builds there)", () => {
  const root = fakeCheckout("oldonly");
  try {
    const m = mixedProfile(path.join(root, "target", "release"), { newLayout: false });
    const r = runGuard(root);
    for (const [k, f] of Object.entries(m.old)) assert.ok(fs.existsSync(f), `the old layout's ${k} stays in a profile without the new layout\n` + r.all);
    assert.doesNotMatch(r.stdout, /of the old layout/, r.all);
    assertTopUntouched(m, r.all);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("step 0b: old-layout leftovers a running program names stay: all of deps/ for any file in it, a build-script folder by itself", async () => {
  const root = fakeCheckout("oldinuse");
  const holders = [];
  try {
    const m = mixedProfile(path.join(root, "target", "debug"));
    // An old-layout compile reads every file in deps/ through -L dependency=<deps>, so a program
    // naming one file in it holds the whole folder; the other names one build-script folder.
    holders.push(holdByCommandLine(m.old.depRlib));
    holders.push(holdByCommandLine(path.join(m.profileDir, "build", "libsqlite3-sys-1111111111111111", "out")));
    const r = runGuard(root);
    for (const k of ["ourRlib", "ourTest", "depRlib", "depRmeta", "depsExe", "testLeft"]) assert.ok(fs.existsSync(m.old[k]), `deps/ stays whole while a running program names a file in it (${k})\n` + r.all);
    assert.ok(fs.existsSync(m.old.buildScript), "a build-script folder a running program names stays\n" + r.all);
    assert.ok(!fs.existsSync(m.old.ourBuildScript) && !fs.existsSync(m.old.fingerprint), "beside them, leftovers nobody names go\n" + r.all);
    assert.match(r.stdout, /in use, left for the next run: 7 file\(s\) and folder\(s\) of the old layout/, "and the guard says what it left in use\n" + r.all);
    assertTopUntouched(m, r.all);
  } finally {
    for (const h of holders) await stop(h);
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("step 0b: nothing of the old layout goes from a profile whose cargo lock is held", { skip: process.platform !== "win32" && "cargo's lock is advisory off Windows; the command-line test covers it there" }, async () => {
  const root = fakeCheckout("oldlock");
  let ps = null;
  try {
    const m = mixedProfile(path.join(root, "target", "debug"));
    ps = await holdLock(path.join(m.profileDir, ".cargo-build-lock"));
    const r = runGuard(root);
    for (const [k, f] of Object.entries(m.old)) assert.ok(fs.existsSync(f), `the old layout's ${k} stays while cargo holds the profile's lock\n` + r.all);
    assert.match(r.stdout, /in use, left for the next run: the old layout in target.debug \(cargo is building there/, r.all);
  } finally {
    await stop(ps);
    fs.rmSync(root, { recursive: true, force: true });
  }
});
