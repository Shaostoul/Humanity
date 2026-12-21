#!/usr/bin/env node
// Seed a fresh worktree's build folder with the dependency builds cargo will reuse (2026-10-23, the
// build-speed review; rewritten for cargo 1.100's layout on 2026-12-20, BUG-582).
//
//   node scripts/seed-target.js [--from <target folder>] [--to <target folder>] [--profile debug|release]
//                               [--repo <checkout>] [--force] [--dry-run]
//
// A new worktree's first build compiles every dependency (738 dependency units for the native
// `cargo check` of the workspace, measured 2026-12-20) before it reaches ours. The other target
// folders of this repository hold those builds already, made by the same toolchain
// (rust-toolchain.toml) from the same Cargo.lock.
//
// THE SOURCE: --from, or else the target folder, of the main checkout's and its worktrees', that
// most recently finished a build of our crates and that no cargo is building in (pickSource says
// why the newest and not the main checkout's).
//
// WHAT CARGO 1.100 REUSES, AND SO WHAT THIS COPIES. Cargo 1.100 keeps each build of a unit in its own
// folder, target/<profile>/build/<package>/<16 hex>/ (out/ with the library, fingerprint/ with
// cargo's record of the build, run/ for a build script's run), and reads nothing of the old layout
// (deps\, build\<name>-<hash>\, .fingerprint\; scripts/lib/stale-artifacts.js, "THE OLD LAYOUT'S
// LEFTOVERS"). A dependency's hash is the same in every checkout of this repository: on 2026-12-20
// the hashes of cfg-if, itoa, libc, serde_json and wgpu in two lanes' worktrees and the main
// checkout were the same folders. So this copies, from the source profile folder:
//   - the dependency builds the source's own recent builds of our crates used: each of our units'
//     newest six builds (the disk guard keeps those) names its dependencies in its fingerprint
//     record (fingerprint/<unit>.json, "deps": the fingerprint of each), every dependency build's
//     fingerprint file holds its own (cargo writes the 64-bit number as 16 hex digits, low byte
//     first), and the chain is followed down to the leaves. The main checkout's debug folder held
//     4,485 dependency builds on 2026-12-20 (17 GB, wgpu alone 51 of them, 1,360 of them made by
//     the toolchain before); a lane's folder named about 1,700 (5.4 GB) from its own builds;
//   - not our crates' own builds, nor a path package's (the vendor\ crates, egui and the rest) or
//     anything built on one: cargo puts a path package's location into its hash and the hash of
//     everything that depends on it, so a worktree never reuses those (cargo metadata names the path
//     packages);
//   - not incremental\ (only path packages are built incrementally), not the old layout.
//
// Why it is safe: cargo decides freshness from the fingerprints, not from where a file came from. A
// copied build whose fingerprint does not match this checkout (another feature set, another
// Cargo.lock entry) is simply rebuilt beside it; the worst a stale copy can cost is the normal build.
// A build script's run records the OUT_DIR it ran with (run/root-output), and cargo rewrites that
// path to the new folder when it reads the output back. Timestamps are kept: cargo compares a
// unit's files with its sources' and its dependencies'.
//
// When to use it: right after creating a worktree, before its first build. It refuses a destination
// that already holds builds (--force adds to one, never overwriting a build already there), a source
// built only in the old layout, a source another toolchain built, and a source cargo is building in.
//
// Measured 2026-12-20: docs/ai/builds.md, "Seeding a fresh worktree".

"use strict";

const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const SA = require("./lib/stale-artifacts.js");

/** Cargo's to_hex of a 64-bit number written in decimal (fingerprint JSON): its 8 bytes, low first. */
function fingerprintHex(decimal) {
  let x = BigInt(decimal);
  let s = "";
  for (let i = 0; i < 8; i++) {
    s += (x & 0xffn).toString(16).padStart(2, "0");
    x >>= 8n;
  }
  return s;
}

/**
 * Every new-layout build in a profile folder: [{ pkg, dir, units: [{ unit, hex, deps: [hex] }], newest }].
 * A build that never finished (no unit fingerprint file yet) has no units and is never copied.
 * The deps are read from the JSON text, not JSON.parse: the numbers pass 2^53.
 */
function readBuilds(profileDir) {
  const out = [];
  const build = path.join(profileDir, "build");
  let pkgs = [];
  try {
    pkgs = fs.readdirSync(build);
  } catch {}
  for (const pkg of pkgs) {
    if (SA.parseUnitDir(pkg)) continue; // the old layout's build-script folders
    let hashes = [];
    try {
      hashes = fs.readdirSync(path.join(build, pkg));
    } catch {
      continue;
    }
    for (const h of hashes) {
      if (!SA.isGroupHash(h)) continue;
      const dir = path.join(build, pkg, h);
      const fpDir = path.join(dir, "fingerprint");
      let files = [];
      try {
        files = fs.readdirSync(fpDir);
      } catch {}
      const b = { pkg, dir, units: [], newest: 0 };
      for (const unit of files.filter((f) => !/^(dep-|output-)/.test(f) && f !== "invoked.timestamp" && !f.endsWith(".json"))) {
        let hex = "";
        let json = "";
        try {
          hex = fs.readFileSync(path.join(fpDir, unit), "utf8").trim();
          json = fs.readFileSync(path.join(fpDir, unit + ".json"), "utf8");
          b.newest = Math.max(b.newest, fs.statSync(path.join(fpDir, unit)).mtimeMs);
        } catch {
          continue;
        }
        const m = json.match(/"deps":\[(.*?)\],"local"/);
        const deps = m ? [...m[1].matchAll(/\[\d+,"[^"]*",(?:true|false),(\d+)\]/g)].map((d) => fingerprintHex(d[1])) : [];
        b.units.push({ unit, hex, deps });
      }
      out.push(b);
    }
  }
  return out;
}

/**
 * What to copy. Pure.
 *   builds        readBuilds' list
 *   ours          our crates' names (underscores: humanity_engine), the roots
 *   pathPackages  package names cargo builds from a path (ours and vendor\'s): never copied, nor
 *                 anything built on one
 *   keep          how many of each of our units' newest builds are roots (6, the guard's number)
 * Returns { copy: [build], roots, tainted, unresolved }: unresolved counts dependency fingerprints
 * the source no longer holds (the guard deleted an old build of ours, say).
 */
function planSeed(builds, { ours, pathPackages, keep = 6 }) {
  const oursSet = new Set(ours);
  const isOurs = (b) => oursSet.has(b.pkg.replace(/-/g, "_"));
  const byHex = new Map();
  for (const b of builds) for (const u of b.units) if (u.hex) byHex.set(u.hex, b);
  // The roots: each of our units' newest `keep` builds.
  const series = new Map();
  for (const b of builds) {
    if (!isOurs(b)) continue;
    for (const u of b.units) {
      const k = `${b.pkg}/${u.unit}`;
      if (!series.has(k)) series.set(k, []);
      series.get(k).push(b);
    }
  }
  const roots = new Set();
  for (const list of series.values()) {
    list.sort((a, b) => b.newest - a.newest);
    for (const b of list.slice(0, keep)) roots.add(b);
  }
  // Every build the roots reach.
  const reached = new Set();
  let unresolved = 0;
  const stack = [...roots];
  while (stack.length) {
    const b = stack.pop();
    if (reached.has(b)) continue;
    reached.add(b);
    for (const u of b.units) {
      for (const d of u.deps) {
        const t = byHex.get(d);
        if (t) stack.push(t);
        else unresolved++;
      }
    }
  }
  // A path package, or anything built on one, has a hash of this checkout's own.
  const paths = new Set(pathPackages);
  const taint = new Map();
  const tainted = (b) => {
    if (taint.has(b)) return taint.get(b);
    taint.set(b, paths.has(b.pkg)); // a cycle guard; cargo's graph has none
    let t = paths.has(b.pkg);
    for (const u of b.units) {
      for (const d of u.deps) {
        const x = byHex.get(d);
        if (x && tainted(x)) t = true;
      }
    }
    taint.set(b, t);
    return t;
  };
  const copy = [];
  let taintedCount = 0;
  for (const b of reached) {
    if (isOurs(b)) continue;
    if (tainted(b)) taintedCount++;
    else copy.push(b);
  }
  return { copy, roots: roots.size, tainted: taintedCount, unresolved };
}

/** The packages cargo builds from a path in this checkout (cargo metadata), or null when it cannot say. */
function pathPackagesOf(root) {
  const r = spawnSync("cargo", ["metadata", "--format-version", "1", "--offline"], { cwd: root, encoding: "utf8", windowsHide: true, maxBuffer: 1 << 28 });
  if (r.status !== 0) return null;
  try {
    return JSON.parse(r.stdout).packages.filter((p) => p.source === null).map((p) => p.name);
  } catch {
    return null;
  }
}

/** When cargo last finished a build of one of our crates in a profile folder (its newest unit fingerprint file), or 0. */
function lastOurBuild(profileDir, ours) {
  const oursSet = new Set(ours);
  const list = (d) => {
    try {
      return fs.readdirSync(d);
    } catch {
      return [];
    }
  };
  let newest = 0;
  const build = path.join(profileDir, "build");
  for (const pkg of list(build)) {
    if (!oursSet.has(pkg.replace(/-/g, "_"))) continue;
    for (const h of list(path.join(build, pkg))) {
      if (!SA.isGroupHash(h)) continue;
      const fp = path.join(build, pkg, h, "fingerprint");
      for (const f of list(fp)) {
        if (/^(dep-|output-)/.test(f) || f === "invoked.timestamp" || f.endsWith(".json")) continue;
        try {
          newest = Math.max(newest, fs.statSync(path.join(fp, f)).mtimeMs);
        } catch {}
      }
    }
  }
  return newest;
}

/**
 * The source when --from is not given. Of the main checkout's target folder and each worktree's
 * (<repo>/.claude/worktrees/<name>/target), the profile folder that most recently finished a build
 * of our crates, with cargo 1.100's layout, no cargo building in it, and not the destination.
 * Why the newest and not the main checkout's: a dependency build is copied only when a build of
 * ours there used it, and the disk guard deletes our older builds after 12 hours, so a folder nobody
 * built in for days reaches only part of what today's tree uses. On 2026-12-20 the main checkout's
 * folder, last built five days before, held all 738 dependency builds a first build used, but every
 * build of ours left there named only 417 of them, and the build after its seed compiled the other
 * 321 (rechecked that evening: lifting the newest-six window reached none more); a lane's folder,
 * built that day, named all 738.
 * Returns { dir, considered, passed: ["<folder>: why"] }; dir null when none qualifies.
 */
function pickSource(repo, profile, { ours, exclude }) {
  const targets = [path.join(repo, "target")];
  try {
    for (const w of fs.readdirSync(path.join(repo, ".claude", "worktrees"))) targets.push(path.join(repo, ".claude", "worktrees", w, "target"));
  } catch {}
  const same = (a, b) => path.resolve(a).toLowerCase() === path.resolve(b).toLowerCase();
  const found = [];
  const passed = [];
  for (const t of targets) {
    const dir = path.join(t, profile);
    if (!fs.existsSync(dir) || same(dir, exclude) || !SA.usesNewLayout(dir)) continue;
    const at = lastOurBuild(dir, ours);
    if (at) found.push({ dir, at });
  }
  found.sort((a, b) => b.at - a.at);
  for (const f of found) {
    const lock = SA.lockHeld(f.dir);
    if (!lock) return { dir: f.dir, considered: found.length, passed };
    passed.push(`${f.dir}: cargo is building there (${lock} is held)`);
  }
  return { dir: null, considered: found.length, passed };
}

function main() {
  const { mainCheckoutRoot } = require("./lib/dxc-dlls.js");
  const ROOT = path.resolve(__dirname, "..");
  const args = process.argv.slice(2);
  const opt = (name, def) => {
    const i = args.indexOf(name);
    return i >= 0 && args[i + 1] ? args[i + 1] : def;
  };
  const DRY = args.includes("--dry-run");
  const FORCE = args.includes("--force");
  const PROFILE = opt("--profile", "debug");
  // --to <target folder>: another destination (a measurement); default this checkout's target.
  const TO = path.resolve(opt("--to", path.join(ROOT, "target")), PROFILE);
  const ours = SA.workspaceCrates(ROOT);

  const fail = (lines) => {
    for (const l of lines) console.error(l);
    process.exit(1);
  };

  // --from <target folder>, or the most recently built target folder of the repository: the main
  // checkout's and its worktrees' (--repo <checkout> names another repository to look in).
  let FROM;
  let picked = "";
  if (opt("--from", null)) {
    FROM = path.resolve(opt("--from"), PROFILE);
  } else {
    const repo = path.resolve(opt("--repo", mainCheckoutRoot(ROOT) || ROOT));
    const pick = pickSource(repo, PROFILE, { ours, exclude: TO });
    for (const p of pick.passed) console.log(`  passed over ${p}`);
    if (!pick.dir) {
      fail([
        `seed-target: no target folder of ${repo} (its own or a worktree's) can seed this one: ${pick.considered ? "cargo is building in every one that holds a build of our crates" : "none holds a finished build of our crates in cargo 1.100's layout"}.`,
        "Build normally, or give --from <target folder>.",
      ]);
    }
    FROM = pick.dir;
    picked = ` (the most recently built of ${pick.considered} target folder(s) holding builds of ours; --from picks another)`;
  }
  if (path.resolve(FROM).toLowerCase() === path.resolve(TO).toLowerCase()) fail(["seed-target: the source and the destination are the same folder."]);
  if (!SA.usesNewLayout(FROM)) {
    fail([
      `seed-target: ${FROM} holds no build\\<package>\\<hash>\\ folders, so cargo 1.100 never built there.`,
      "Cargo 1.100 reuses nothing of the old layout (deps\\, build\\<name>-<hash>\\, .fingerprint\\): copying it would only fill the disk. Not copying.",
    ]);
  }
  const lock = SA.lockHeld(FROM);
  if (lock) fail([`seed-target: cargo is building in ${FROM} right now (${lock} is held), so its builds may be half written. Seed after it finishes, or give --from another target folder.`]);
  if (SA.usesNewLayout(TO) && !FORCE) {
    fail([
      `seed-target: ${TO} already holds builds. Seeding is for a fresh checkout's first build;`,
      "--force adds the missing ones to it anyway (never overwriting a build already there).",
    ]);
  }

  // The same toolchain? Cargo writes the rustc it used into .rustc_info.json beside the profiles.
  const rustcHere = (spawnSync("rustc", ["-vV"], { cwd: ROOT, encoding: "utf8", windowsHide: true }).stdout || "").match(/^release: (.+)$/m);
  let rustcThere = null;
  try {
    const info = JSON.parse(fs.readFileSync(path.join(path.dirname(FROM), ".rustc_info.json"), "utf8"));
    for (const o of Object.values(info.outputs || {})) {
      const m = String(o.stdout || "").match(/^release: (.+)$/m);
      if (m) rustcThere = m[1];
    }
  } catch {}
  if (rustcHere && rustcThere && rustcHere[1] !== rustcThere) {
    fail([`seed-target: ${FROM} was built by rustc ${rustcThere}; this checkout uses ${rustcHere[1]} (rust-toolchain.toml). Its dependencies would all be rebuilt: not copying.`]);
  }

  // --path-packages a,b: the path packages, given (the tests' made-up checkouts have no Cargo.toml).
  const given = opt("--path-packages", null);
  const pathPackages = given !== null ? given.split(",").filter(Boolean) : pathPackagesOf(ROOT);
  if (!pathPackages) fail(["seed-target: `cargo metadata --offline` failed here, so which packages are built from a path (and never reusable) is unknown. Not copying."]);

  const t0 = Date.now();
  const builds = readBuilds(FROM);
  const plan = planSeed(builds, { ours, pathPackages });
  const todo = plan.copy.filter((b) => !fs.existsSync(path.join(TO, "build", b.pkg, path.basename(b.dir))));
  let bytes = 0;
  for (const b of todo) bytes += SA.dirStats(b.dir, 8).bytes;
  console.log(`seed-target: ${FROM} -> ${TO}${picked}`);
  console.log(
    `  ${plan.copy.length} of the ${builds.length} builds there are dependency builds that ${plan.roots} recent build(s) of our crates used` +
      (plan.copy.length - todo.length ? ` (${plan.copy.length - todo.length} already here)` : "") +
      `; ${todo.length} to copy, ${(bytes / 1e9).toFixed(2)} GB. Left out: our crates, ${plan.tainted} build(s) of path packages or built on one (never reusable), and the rest` +
      ` (read in ${((Date.now() - t0) / 1000).toFixed(0)} s)`
  );
  if (!todo.length) {
    console.log("  nothing to copy");
    process.exit(0);
  }
  if (DRY) {
    console.log("  (dry run: nothing copied)");
    process.exit(0);
  }

  const t1 = Date.now();
  let failed = 0;
  for (const b of todo) {
    const dest = path.join(TO, "build", b.pkg, path.basename(b.dir));
    try {
      fs.cpSync(b.dir, dest, { recursive: true, preserveTimestamps: true, errorOnExist: false, force: false });
    } catch (e) {
      failed++;
      // A half-copied build would carry its fingerprint without all of its files: remove it, so cargo
      // builds it instead of trusting it.
      fs.rmSync(dest, { recursive: true, force: true });
      console.error(`seed-target: could not copy ${b.dir}: ${e.code || e.message}`);
    }
  }
  // The toolchain record, so cargo does not run its probes again.
  try {
    fs.copyFileSync(path.join(path.dirname(FROM), ".rustc_info.json"), path.join(path.dirname(TO), ".rustc_info.json"));
  } catch {}
  console.log(
    `seed-target: ${failed ? `copied ${todo.length - failed}, ${failed} FAILED,` : `copied ${todo.length}`} in ${((Date.now() - t1) / 1000).toFixed(0)} s. ` +
      "The next build compiles our crates, the path packages and whatever this checkout's Cargo.lock or features change."
  );
  process.exit(failed ? 1 : 0);
}

if (require.main === module) main();

module.exports = { fingerprintHex, readBuilds, planSeed, lastOurBuild, pickSource };
