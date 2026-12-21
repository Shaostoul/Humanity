#!/usr/bin/env node
/**
 * pc-disk-guard: keeps the dev PC's C: drive from filling with build output
 * (2026-09-29). The PC twin of the VPS's scripts/humanity-disk-guard.sh.
 *
 * WHY: cargo never prunes its build folders. On 2026-09-29 the main target/
 * had grown to 1.13 TB (debug/incremental alone 688 GB) and the worktrees'
 * build folders to 102 GB, with C: at 91%; on 2026-09-27 parallel worktree
 * builds filled C: completely overnight. Nobody should have to notice and ask.
 *
 * WHAT IT DELETES: build output only (target/ folders), never source, saves,
 * screenshots, backups or git data. A deleted build folder costs a rebuild,
 * about 10 minutes, and nothing else.
 *
 *   0. OLD BUILDS OF OUR CRATES in every target folder (main and worktrees,
 *      debug and release): per unit, the newest six stay whatever their age,
 *      and the rest that nothing wrote for STALE_HOURS (12) go
 *      (scripts/lib/stale-artifacts.js, which says what a unit and a group
 *      are in cargo 1.100's layout, build/<package>/<16 hex>/, and in the old
 *      deps/ one, and why 12 hours). Cargo puts the version into every build's
 *      hash and never deletes an old one: 608 GB of them on 2026-12-20.
 *  0b. THE OLD LAYOUT'S LEFTOVERS in every profile folder that holds cargo 1.100's
 *      layout (some build/<package>/<16 hex>/ folder): every file and folder in
 *      deps/, every old build-script folder build/<name>-<16 hex>/ and everything
 *      in .fingerprint/ that nothing wrote for OLD_LAYOUT_DAYS (7), every crate's,
 *      dependencies' included (BUG-582). Cargo 1.100 reads none of it (the
 *      evidence is in scripts/lib/stale-artifacts.js, "THE OLD LAYOUT'S
 *      LEFTOVERS"), step 0 never touches a dependency and keeps our crates' newest
 *      six forever, so nothing else would ever delete it: about 108 GB on
 *      2026-12-20, none written for 30 days. Emptied deps/ and .fingerprint/
 *      folders go too. The profile folder's own files (HumanityOS.exe, its .pdb,
 *      libhumanity_engine.rlib: what scripts/archive-build.js and
 *      scripts/check-delivery.js read) are never touched. A profile holding only
 *      the old layout is one an older cargo builds in, and is left alone.
 *   1. The target/ of any worktree nobody has built in for IDLE_HOURS (48 h),
 *      judged by the newest write in that worktree's OWN target folder: its
 *      folders, lock and info files, the new layout's fingerprint files of our
 *      crates (cargo rewrites them on every build of that unit), its
 *      incremental sessions, and the lint cache.
 *   2. C: at WARN_PCT (75%) or more: incremental caches nothing wrote for
 *      STALE_HOURS go in every target folder, even the newest six of a crate.
 *   3. Still at CRIT_PCT (85%) or more: the whole main target/ (cargo clean).
 *
 * BESIDE RUNNING BUILDS (2026-12-20). Every step runs while other builds run;
 * none deletes what a running build is using:
 *   - A target folder (steps 1 and 3) is left alone while cargo holds a build
 *     lock in it (on Windows a held lock is seen by reading the lock file) or
 *     while a running program names a path inside it (rustc names its
 *     --out-dir, every --extern it links and its incremental folder, on its
 *     command line or in the @argument file cargo hands it for a long one; a
 *     test program or the game runs from inside it). Another worktree's cargo
 *     does not block it.
 *   - A group (steps 0 and 2) a running program names is kept; a build writes
 *     only the groups it is building, so one untouched for 12 hours is none
 *     a build is writing, and an incremental cache in use was written when its
 *     compile started.
 *   - The old layout (step 0b) stays whole in a profile folder whose cargo lock
 *     is held (a build of an older cargo would be reading it). A running program
 *     naming any file in deps/ keeps all of deps/ (an old-layout compile finds
 *     its crates through -L dependency=<deps>, every file there); one naming a
 *     build-script or .fingerprint folder keeps that folder.
 *   - A file something holds open is left for the next run.
 * What is left in use is listed ("in use, left for the next run"). Until this
 * change steps 1 to 3 did nothing while cargo, rustc or HumanityOS ran
 * ANYWHERE, so with seven lanes building all day they never ran, and step 1's
 * idle measure (the old layout's .fingerprint/ files, which cargo 1.100 no
 * longer writes) rated a lane compiling at that moment 28 h idle.
 *
 * RUNS hourly and silently from Task Scheduler ("HumanityOS Dev Disk Guard",
 * installed by scripts/install-pc-disk-guard.ps1, `just install-disk-guard`).
 * By hand: `just disk-guard` (add `--dry-run` to only report).
 * Log: %LOCALAPPDATA%\HumanityOS\disk-guard.log; the last run's summary:
 * disk-guard-last.json beside it (`just brief` prints it as the DISK row, the
 * Dev page's Claude tab shows it).
 *
 * Testing flags: --root <dir> (a stand-in repo), --drive <path> (the drive to
 * measure), --dry-run, --no-log. Thresholds from env: PC_DISK_GUARD_WARN_PCT,
 * PC_DISK_GUARD_CRIT_PCT, PC_DISK_GUARD_IDLE_HOURS, PC_DISK_GUARD_STALE_HOURS,
 * PC_DISK_GUARD_OLD_LAYOUT_DAYS. Tests: scripts/tests/stale-artifacts.test.js
 * (step 0, and step 0b's switch) and scripts/tests/pc-disk-guard.test.js
 * (steps 0b to 3).
 */
const fs = require('fs');
const path = require('path');
const PLAT = require('./lib/platform.js');
const SA = require('./lib/stale-artifacts.js');

const args = process.argv.slice(2);
const flag = (name) => args.includes(name);
const opt = (name, dflt) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : dflt;
};
const ROOT = path.resolve(opt('--root', path.join(__dirname, '..')));
const DRIVE = opt('--drive', path.parse(ROOT).root);
const DRY = flag('--dry-run');
const WARN_PCT = Number(process.env.PC_DISK_GUARD_WARN_PCT || 75);
const CRIT_PCT = Number(process.env.PC_DISK_GUARD_CRIT_PCT || 85);
const IDLE_HOURS = Number(process.env.PC_DISK_GUARD_IDLE_HOURS || 48);
// 12 hours, not the 3 days of 2026-10-23: lanes now make dozens of 1 to 3 GB builds a day per
// worktree (scripts/lib/stale-artifacts.js, "WHY 12 HOURS").
const STALE_HOURS = Number(process.env.PC_DISK_GUARD_STALE_HOURS || 12);
// Step 0b: the old layout nothing wrote for this long goes (scripts/lib/stale-artifacts.js, "THE OLD
// LAYOUT'S LEFTOVERS"). Cargo 1.100 never writes it, so any age would do; a week leaves a build of
// an older cargo, which would write it, plenty of room to be seen.
const OLD_LAYOUT_DAYS = Number(process.env.PC_DISK_GUARD_OLD_LAYOUT_DAYS || 7);
const WINDOWS = process.platform === 'win32';

const STATE_DIR = path.join(process.env.LOCALAPPDATA || path.join(require('os').homedir(), 'AppData', 'Local'), 'HumanityOS');
const LOG = path.join(STATE_DIR, 'disk-guard.log');
const LAST = path.join(STATE_DIR, 'disk-guard-last.json');

function usage() {
  const s = fs.statfsSync(DRIVE);
  const total = s.blocks * s.bsize;
  const free = s.bavail * s.bsize;
  return { pct: Math.round((1 - free / total) * 1000) / 10, freeGB: Math.round(free / 1e9) };
}
const rel = (p) => path.relative(ROOT, p) || '.';
const gb = (bytes) => (bytes / 1e9).toFixed(1);

// One look at what is running, for every step: each folder a running program names
// (scripts/lib/stale-artifacts.js referencedPaths). Taken at the first question, which comes after
// the slow part (reading every target folder) and just before the first deletion, so a compile
// that starts meanwhile is seen. If the list cannot be read, nothing counts as named, and the lock
// check and the age rules still hold.
let refs = null;
/** Who names this path or something inside it ("rustc.exe (pid 123)"), or null. */
function namedBy(p) {
  if (!refs) {
    let procs = [];
    try {
      procs = PLAT.listProcesses();
    } catch { /* unreadable: see above */ }
    refs = SA.referencedPaths(procs, { windows: WINDOWS });
  }
  return refs.get(SA.normPath(p, WINDOWS)) || null;
}

/**
 * Why a whole target folder must not be deleted now, or null: a build lock held in a profile
 * folder (target/debug, or one level deeper, such as target/ai-engine/debug, a nested target
 * folder), or a running program naming something inside it.
 */
function targetInUse(target) {
  const dirs = (d) => {
    try {
      return fs.readdirSync(d, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => path.join(d, e.name));
    } catch {
      return [];
    }
  };
  for (const k of dirs(target)) {
    for (const d of [k, ...dirs(k)]) {
      const lock = SA.lockHeld(d);
      if (lock) return `cargo is building in ${path.relative(target, d)} (${lock} is held)`;
    }
  }
  const who = namedBy(target);
  return who ? `${who} is using it` : null;
}

/**
 * When anything was last built in a target folder: the newest write in the folder, its entries
 * and theirs (.rustc_info.json, each profile folder and its build/, incremental/ and lock files,
 * the lint cache's programs), and `groupsNewest`, the newest write in any group of our crates
 * step 0 read there (the new layout's fingerprint files, rewritten each time cargo builds that
 * unit; the old layout's deps/ files; the incremental sessions). A folder's own date is not
 * enough: in the new layout a build changes no folder date above its group's.
 */
function lastBuiltMs(target, groupsNewest) {
  return Math.max(groupsNewest || 0, SA.dirStats(target, 1).newest);
}

const actions = [];
const kept = [];
let deletedSomething = false;

function remove(dir, why) {
  if (!fs.existsSync(dir)) return;
  if (DRY) {
    actions.push('would delete ' + rel(dir) + ' (' + why + ')');
    return;
  }
  try {
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 3 });
    actions.push('deleted ' + rel(dir) + ' (' + why + ')');
    deletedSomething = true;
  } catch (e) {
    // A file something still holds open (an editor's language server, an
    // antivirus scan): log it and let the next run finish the job, rather
    // than stop before the log is written (review of 2026-09-29).
    actions.push('could not finish deleting ' + rel(dir) + ' (' + (e.code || e.message) + '); next run tries again');
  }
}

/** Delete one group's entries. A new-layout group loses its fingerprint/ first, so a half-deleted one is rebuilt, never trusted. */
function deleteGroup(g) {
  let ok = true;
  for (const e of g.entries) {
    try {
      if (e.kind === 'build') fs.rmSync(path.join(e.path, 'fingerprint'), { recursive: true, force: true, maxRetries: 2 });
      if (e.dir) fs.rmSync(e.path, { recursive: true, force: true, maxRetries: 2 });
      else fs.unlinkSync(e.path);
    } catch {
      ok = false; // held open (a running test program): next run
    }
  }
  return ok;
}

/**
 * Delete the stale groups of one plan in one profile folder, keeping any a running program names;
 * one line for the log. Returns { groups, bytes } deleted (dry: that would be).
 */
function pruneGroups(stale, profileDir, what, done) {
  let n = 0;
  let bytes = 0;
  let held = 0;
  let inUse = 0;
  for (const g of stale) {
    if (g.entries.some((e) => namedBy(e.path))) {
      inUse++;
      continue;
    }
    for (const e of g.entries) done.add(e.path);
    if (DRY || deleteGroup(g)) {
      n++;
      bytes += g.bytes;
    } else held++;
  }
  if (n) {
    actions.push(`${DRY ? 'would delete' : 'deleted'} ${n} ${what}, ${gb(bytes)} GB, in ${rel(profileDir)}` + (held ? `; ${held} held open, next run tries again` : ''));
    if (!DRY) deletedSomething = true;
  } else if (held) {
    actions.push(`could not delete ${held} ${what} in ${rel(profileDir)} (held open); next run tries again`);
  }
  if (inUse) kept.push(`${inUse} ${what} in ${rel(profileDir)} (a running program names them)`);
  return { groups: n, bytes };
}

/**
 * Step 0b: delete one profile folder's old-layout leftovers (scanned and aged already), one line
 * for the log. Nothing goes while cargo holds the profile's build lock (a build of an older cargo
 * would be reading them). A running program naming any file in deps/ keeps all of deps/ (an
 * old-layout compile finds its crates through -L dependency=<deps>, every file there); one naming
 * a build-script or .fingerprint folder keeps that folder. Emptied deps/ and .fingerprint/
 * folders go too, so the profile looks as cargo 1.100 makes one. Returns { entries, bytes }.
 */
function pruneOldLayout(stale, profileDir, done) {
  const what = 'file(s) and folder(s) of the old layout';
  const lock = SA.lockHeld(profileDir);
  if (lock) {
    kept.push(`the old layout in ${rel(profileDir)} (cargo is building there: ${lock} is held)`);
    return { entries: 0, bytes: 0 };
  }
  const depsDir = path.join(profileDir, 'deps');
  const depsUser = namedBy(depsDir);
  const by = { deps: 0, build: 0, fingerprint: 0 };
  let bytes = 0;
  let held = 0;
  let inUse = 0;
  for (const e of stale) {
    if ((e.kind === 'deps' && depsUser) || namedBy(e.path)) {
      inUse++;
      continue;
    }
    done.add(e.path);
    if (!DRY) {
      try {
        fs.rmSync(e.path, { recursive: true, force: true, maxRetries: 2 });
      } catch {
        held++; // held open: next run
        continue;
      }
    }
    by[e.kind]++;
    bytes += e.bytes;
  }
  if (!DRY) {
    for (const d of [depsDir, path.join(profileDir, '.fingerprint')]) {
      try {
        fs.rmdirSync(d);
      } catch { /* not empty, or not there */ }
    }
  }
  const n = by.deps + by.build + by.fingerprint;
  if (n) {
    const parts = [by.deps && `${by.deps} in deps`, by.build && `${by.build} build-script folder(s) build/<name>-<hash>`, by.fingerprint && `${by.fingerprint} in .fingerprint`].filter(Boolean);
    actions.push(`${DRY ? 'would delete' : 'deleted'} ${n} ${what} untouched for ${OLD_LAYOUT_DAYS} days (cargo 1.100 reads none of it), ${gb(bytes)} GB, in ${rel(profileDir)}: ${parts.join(', ')}` + (held ? `; ${held} held open, next run tries again` : ''));
    if (!DRY) deletedSomething = true;
  } else if (held) {
    actions.push(`could not delete ${held} ${what} in ${rel(profileDir)} (held open); next run tries again`);
  }
  if (inUse) kept.push(`${inUse} ${what} in ${rel(profileDir)} (a running program names them${depsUser ? `; ${depsUser} names deps` : ''})`);
  return { entries: n, bytes };
}

const before = usage();
const crates = SA.workspaceCrates(ROOT);
const mainTarget = path.join(ROOT, 'target');
const worktreeTargets = [];
{
  let wts = [];
  try { wts = fs.readdirSync(path.join(ROOT, '.claude', 'worktrees')); } catch { /* none */ }
  for (const w of wts) worktreeTargets.push(path.join(ROOT, '.claude', 'worktrees', w, 'target'));
}

// 0. Old builds of our crates, in every target folder (see the header). Every folder is read
// first (the slow part), then the deletions.
const scans = new Map(); // target -> { newest, profiles: [{ dir, entries }] }
for (const t of [mainTarget, ...worktreeTargets]) {
  if (!fs.existsSync(t)) continue;
  const scan = { newest: 0, profiles: [] };
  scans.set(t, scan);
  for (const profile of ['debug', 'release']) {
    const dir = path.join(t, profile);
    if (!fs.existsSync(dir)) continue;
    const entries = SA.scanProfile(dir, { crates });
    for (const e of entries) scan.newest = Math.max(scan.newest, e.mtimeMs);
    scan.profiles.push({ dir, entries, oldLayout: SA.scanOldLayout(dir) });
  }
}
const done = new Set(); // every entry path step 0 deleted (or, dry, would have)
const pruned = { groups: 0, bytes: 0 };
for (const scan of scans.values()) {
  for (const p of scan.profiles) {
    const stale = SA.planPrune(p.entries, { crates, staleHours: STALE_HOURS }).groups.filter((g) => g.stale);
    if (!stale.length) continue;
    const r = pruneGroups(stale, p.dir, 'old build(s) of our crates', done);
    pruned.groups += r.groups;
    pruned.bytes += r.bytes;
  }
}

// 0b. The old layout's leftovers, in every profile folder that holds the new layout (see the
// header). After step 0, so a file step 0 took is not counted twice.
const oldLayout = { entries: 0, bytes: 0 };
for (const scan of scans.values()) {
  for (const p of scan.profiles) {
    const stale = SA.planOldLayout(p.oldLayout, { staleDays: OLD_LAYOUT_DAYS }).filter((e) => !done.has(e.path));
    if (!stale.length) continue;
    const r = pruneOldLayout(stale, p.dir, done);
    oldLayout.entries += r.entries;
    oldLayout.bytes += r.bytes;
  }
}

// 1. Idle worktree build folders, each judged by its own files and its own users.
const goneTargets = new Set();
for (const t of worktreeTargets) {
  if (!fs.existsSync(t)) continue;
  const idle = Date.now() - lastBuiltMs(t, (scans.get(t) || {}).newest);
  if (idle <= IDLE_HOURS * 3600 * 1000) continue;
  const h = Math.round(idle / 3600000);
  const why = targetInUse(t);
  if (why) {
    kept.push(`${rel(t)}, idle ${h} h by its files, but ${why}`);
    continue;
  }
  remove(t, 'worktree idle ' + h + ' h');
  goneTargets.add(t);
}

// 2. The drive is filling: incremental caches nothing wrote for STALE_HOURS, in every target
// folder, even the newest six of a crate. A compile writes a new session into its crate's cache
// when it starts, so a cache in use is never 12 hours old.
if (usage().pct >= WARN_PCT || (DRY && before.pct >= WARN_PCT)) {
  const pct = usage().pct;
  for (const [t, scan] of scans) {
    if (goneTargets.has(t)) continue;
    for (const p of scan.profiles) {
      const inc = p.entries.filter((e) => e.kind === 'incremental' && !done.has(e.path));
      const stale = SA.planPrune(inc, { crates, staleHours: STALE_HOURS, keep: 0 }).groups.filter((g) => g.stale);
      if (stale.length) pruneGroups(stale, p.dir, `incremental cache(s) untouched for ${STALE_HOURS} h (C: at ${pct}%)`, done);
    }
  }
}

// 3. Still filling: the whole main build folder, unless a build is using it.
if (usage().pct >= CRIT_PCT || (DRY && before.pct >= CRIT_PCT)) {
  const why = fs.existsSync(mainTarget) ? targetInUse(mainTarget) : null;
  if (why) kept.push(`${rel(mainTarget)} at C: ${usage().pct}%, but ${why}`);
  else remove(mainTarget, 'C: still at ' + usage().pct + '%');
}
const after = usage();

// `skipped` is what the brief's DISK row and the Dev page show instead of the count: set only
// when this pass deleted nothing and left something because a build was using it.
const skipped = !deletedSomething && !(DRY && actions.length) && kept.length ? 'in use, left for the next run: ' + kept.join('; ') : null;
const summary = {
  at: new Date().toISOString(),
  dry_run: DRY,
  before_pct: before.pct,
  after_pct: after.pct,
  free_gb: after.freeGB,
  actions,
  kept,
  skipped,
  pruned_old_builds: { groups: pruned.groups, gb: Math.round(pruned.bytes / 1e8) / 10 },
  pruned_old_layout: { entries: oldLayout.entries, gb: Math.round(oldLayout.bytes / 1e8) / 10 },
  stale_hours: STALE_HOURS,
  old_layout_days: OLD_LAYOUT_DAYS,
};
const line = `${summary.at} C: ${before.pct}% -> ${after.pct}% (${after.freeGB} GB free)` +
  (actions.length ? ' | ' + actions.join('; ') : '') +
  (kept.length ? ' | in use, left for the next run: ' + kept.join('; ') : actions.length ? '' : ' | nothing to do');
console.log(line);
if (!DRY && !flag('--no-log')) {
  try {
    fs.mkdirSync(STATE_DIR, { recursive: true });
    fs.appendFileSync(LOG, line + '\n');
    // Keep the log small: the last 500 runs.
    const lines = fs.readFileSync(LOG, 'utf8').split('\n').filter(Boolean);
    if (lines.length > 500) fs.writeFileSync(LOG, lines.slice(-500).join('\n') + '\n');
    fs.writeFileSync(LAST, JSON.stringify(summary, null, 2) + '\n');
  } catch (e) {
    console.error('could not write the log: ' + e.message);
  }
}
