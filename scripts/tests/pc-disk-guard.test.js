// The disk guard's steps 1 to 3 (scripts/pc-disk-guard.js), beside running builds (2026-12-20).
// Step 0, old builds of our crates in every target folder, is tested in stale-artifacts.test.js.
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
function runGuard(root, { warn = 101, crit = 101, dry = false } = {}) {
  const env = { ...process.env, PC_DISK_GUARD_WARN_PCT: String(warn), PC_DISK_GUARD_CRIT_PCT: String(crit), PC_DISK_GUARD_IDLE_HOURS: "48" };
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
