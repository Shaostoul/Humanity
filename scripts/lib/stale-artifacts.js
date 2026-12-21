// Old builds of OUR crates inside a cargo target folder (2026-10-23, the build-speed review; the
// new cargo layout, 2026-12-20).
//
// Cargo gives every build of a unit a 16-hex hash that covers the package version, the features,
// the profile and the toolchain, and this project bumps its version several times a day. So every
// release, every feature set and every toolchain leaves one more full set behind, and cargo never
// deletes one: on 2026-10-22 the main checkout's target\debug held about 146 GB of them, and on
// 2026-12-20 the main checkout and the lanes' worktrees held 608 GB in 18,318 folders.
//
// WHERE THE BYTES ARE. Two layouts, both scanned:
//   - THE NEW LAYOUT (cargo 1.100, everything built since): each build of a unit is one folder,
//     target/<profile>/build/<package>/<16 hex>/, holding out/ (the rlib, the test program of 300+
//     MB, its PDB of 650 MB) and fingerprint/ (cargo's record of the build, rewritten each time it
//     builds that unit). A GROUP is one such folder. deps/ is no longer written.
//   - THE OLD LAYOUT (before cargo 1.100; still in folders built back then): a GROUP is one crate's
//     files sharing one hash in deps/ (humanity_engine-<hash>.exe and .pdb, libhumanity_engine-
//     <hash>.rlib). The old layout's build/<crate>-<hash>/ folders are build-script output, and
//     this rule leaves them alone (they sit beside the new layout's build/<package>/ folders; the
//     hash on the end of the name tells them apart). In a profile folder that also holds the new
//     layout, the guard's step 0b deletes the whole old layout, dependencies' files and those
//     folders included, once nothing wrote it for 7 days: "THE OLD LAYOUT'S LEFTOVERS" below.
// Incremental folders (incremental/<crate>-<id>/, the same in both layouts) are groups too, each
// judged by its newest session.
//
// THE RULE. Only the workspace's own crates are touched (the library, the program, the crates/
// members, the integration tests, examples and build scripts), never a dependency: a dependency's
// old copy is small, and its "newest" may legitimately be weeks old. A group is STALE when nothing
// in it was written for `staleHours` AND it is not among the newest `keep` (6) of its SERIES, which
// stay whatever their age (one unit has several live builds at once: check and test and build,
// native and relay), so a target folder nobody built in for a month keeps them.
//
// A SERIES is one unit's builds: in the new layout the package and the unit (the library, its test
// program, each integration test, the game's program, the build script and its run, named by the
// fingerprint file cargo writes for it: lib-humanity_core, test-lib-humanity_engine,
// test-integration-test-emdash_lint, bin-HumanityOS); in deps/ the crate name, as before. Not the
// package alone: humanity-engine holds over a hundred units (each lint is an integration test),
// and six slots for all of them would delete a lane's current 1 GB test program after 12 hours
// while keeping six one-file lints.
//
// WHY 12 HOURS (2026-12-20; it was 3 days). A build writes only the units it is building, so a
// group nothing wrote for hours is one no running build is writing; cargo would rebuild it if it
// were needed, and a stale group a running build is READING (rustc names every --extern it links)
// is kept by the guard's in-use check. 3 days was set when our crate rebuilt a few times a day;
// seven lanes now make dozens of 1 to 3 GB groups a day per worktree, so three days of them is
// hundreds of GB (C: went from 55% to 84% in two days). The one-off prune of 2026-12-20 used 12
// hours over 18,318 folders and broke no build.
//
// planPrune is pure (a list of entries in, a list of deletions out), so the rule is tested on
// made-up folders; scanProfile reads a real one; referencedPaths and lockHeld say what a running
// build is using (scripts/pc-disk-guard.js).

"use strict";

const fs = require("fs");
const path = require("path");

const HOUR = 3600 * 1000;
const DAY = 24 * HOUR;

/** `libhumanity_engine-0123456789abcdef.rlib` -> { crate: "humanity_engine", hash } (null when not an artifact). */
function parseDepName(file) {
  const m = String(file).match(/^(?:lib)?([A-Za-z0-9_]+)-([0-9a-f]{16})(?:\.[A-Za-z0-9.]+)?$/);
  return m ? { crate: m[1], hash: m[2] } : null;
}
/** The old layout's `build/humanity-engine-0123456789abcdef` (or `.fingerprint/`) -> { crate: "humanity_engine", hash }. */
function parseUnitDir(name) {
  const m = String(name).match(/^([A-Za-z0-9_-]+)-([0-9a-f]{16})$/);
  return m ? { crate: m[1].replace(/-/g, "_"), hash: m[2] } : null;
}
/** `incremental/humanity_engine-1abc2def3gh4i` -> { crate } (the id is not the deps hash). */
function parseIncrementalDir(name) {
  const m = String(name).match(/^([A-Za-z0-9_]+)-([0-9a-z]+)$/);
  return m ? { crate: m[1], id: m[2] } : null;
}
/** The new layout's hash folder name: build/<package>/<16 hex>. */
const isGroupHash = (name) => /^[0-9a-f]{16}$/.test(String(name));

/**
 * Which unit a new-layout group holds: the name of the fingerprint file cargo writes for it
 * (`lib-humanity_core`, `test-lib-humanity_engine`, `test-integration-test-emdash_lint`,
 * `bin-HumanityOS`, `build-script-build-script-repo_root`, `run-build-script-build-script-repo_root`).
 * A build that never finished has no such file yet: then its output's crate name (`out:<crate>`),
 * or `unnamed` for an empty folder.
 */
function unitName(groupDir) {
  let fp = [];
  try {
    fp = fs.readdirSync(path.join(groupDir, "fingerprint"));
  } catch {}
  const named = fp.find((f) => !/^(dep-|output-)/.test(f) && f !== "invoked.timestamp" && !f.endsWith(".json"));
  if (named) return named;
  let out = [];
  try {
    out = fs.readdirSync(path.join(groupDir, "out"));
  } catch {}
  for (const f of out) {
    const p = parseDepName(f);
    if (p) return "out:" + p.crate;
  }
  return "unnamed";
}

/**
 * Plan what to delete. Pure.
 *   entries   [{ kind: "build"|"deps"|"incremental", path, crate, unit?, key, mtimeMs, bytes, dir? }]
 *             kind "build" is a new-layout group (crate: its package, unit: unitName);
 *             key: the hash, or the incremental folder's id
 *   crates    the workspace's crate names (the only ones touched)
 *   now, staleHours, keep
 * Returns { remove: [entries], groups: [{ family, series, crate, key, newest, bytes, stale, entries }] }.
 */
function planPrune(entries, { crates, now = Date.now(), staleHours = 12, keep = 6 }) {
  const ours = new Set(crates);
  const groups = new Map(); // "family:series:key" -> group
  for (const e of entries) {
    if (!ours.has(e.crate)) continue;
    const family = e.kind === "incremental" || e.kind === "build" ? e.kind : "deps";
    const series = family === "build" ? `${e.crate}/${e.unit || "unnamed"}` : e.crate;
    const id = `${family}:${series}:${e.key}`;
    let g = groups.get(id);
    if (!g) groups.set(id, (g = { family, series, crate: e.crate, key: e.key, newest: 0, bytes: 0, entries: [] }));
    g.newest = Math.max(g.newest, e.mtimeMs);
    g.bytes += e.bytes || 0;
    g.entries.push(e);
  }
  const bySeries = new Map();
  for (const g of groups.values()) {
    const k = `${g.family}:${g.series}`;
    if (!bySeries.has(k)) bySeries.set(k, []);
    bySeries.get(k).push(g);
  }
  const remove = [];
  for (const list of bySeries.values()) {
    list.sort((a, b) => b.newest - a.newest);
    list.forEach((g, i) => {
      g.stale = i >= keep && now - g.newest > staleHours * HOUR;
      if (g.stale) remove.push(...g.entries);
    });
  }
  return { remove, groups: [...groups.values()] };
}

function statOr(p) {
  try {
    return fs.statSync(p);
  } catch {
    return null;
  }
}
/**
 * Newest write and total size of a folder: the folder itself, its entries and, `depth` levels
 * down, theirs (a group's out/ and fingerprint/ and their files need depth 1 or more).
 */
function dirStats(dir, depth = 2) {
  let newest = 0;
  let bytes = 0;
  const walk = (d, left) => {
    let list = [];
    try {
      list = fs.readdirSync(d, { withFileTypes: true });
    } catch {
      return;
    }
    for (const e of list) {
      const p = path.join(d, e.name);
      const st = statOr(p);
      if (!st) continue;
      newest = Math.max(newest, st.mtimeMs);
      if (e.isDirectory()) {
        if (left > 0) walk(p, left - 1);
      } else bytes += st.size;
    }
  };
  const st = statOr(dir);
  if (st) newest = st.mtimeMs;
  walk(dir, depth);
  return { newest, bytes };
}

/**
 * Every entry planPrune needs from one profile folder (target/debug, target/release).
 * opts.crates: when given, a dependency's new-layout folders are not even read.
 */
function scanProfile(profileDir, opts = {}) {
  const ours = opts.crates ? new Set(opts.crates) : null;
  const out = [];
  // The new layout: build/<package>/<16 hex>/, each one group. A name ending in -<16 hex> is the
  // old layout's build-script folder: left alone.
  const build = path.join(profileDir, "build");
  let pkgs = [];
  try {
    pkgs = fs.readdirSync(build);
  } catch {}
  for (const pkg of pkgs) {
    if (parseUnitDir(pkg)) continue;
    const crate = pkg.replace(/-/g, "_");
    if (ours && !ours.has(crate)) continue;
    let hashes = [];
    try {
      hashes = fs.readdirSync(path.join(build, pkg));
    } catch {
      continue;
    }
    for (const h of hashes) {
      if (!isGroupHash(h)) continue;
      const full = path.join(build, pkg, h);
      // Depth 4: out/ and fingerprint/ and their files, and a build script's generated folders.
      const s = dirStats(full, 4);
      out.push({ kind: "build", path: full, crate, unit: unitName(full), key: h, mtimeMs: s.newest, bytes: s.bytes, dir: true });
    }
  }
  // The old layout: deps/<crate>-<hash>.*, files sharing a hash being one group.
  const deps = path.join(profileDir, "deps");
  let files = [];
  try {
    files = fs.readdirSync(deps);
  } catch {}
  for (const f of files) {
    const p = parseDepName(f);
    if (!p) continue;
    const st = statOr(path.join(deps, f));
    if (st && st.isFile()) out.push({ kind: "deps", path: path.join(deps, f), crate: p.crate, key: p.hash, mtimeMs: st.mtimeMs, bytes: st.size });
  }
  let inc = [];
  try {
    inc = fs.readdirSync(path.join(profileDir, "incremental"));
  } catch {}
  for (const d of inc) {
    const p = parseIncrementalDir(d);
    if (!p) continue;
    const full = path.join(profileDir, "incremental", d);
    const s = dirStats(full, 2);
    out.push({ kind: "incremental", path: full, crate: p.crate, key: p.id, mtimeMs: s.newest, bytes: s.bytes, dir: true });
  }
  return out;
}

/**
 * The workspace's crate names in a checkout: the package's lib and bin, the crates/ members, its
 * tests/ and examples/, and the build scripts Cargo.toml names (`build = "../repo_root.rs"` builds
 * build_script_repo_root, whose incremental folders are ours like the rest).
 */
function workspaceCrates(root) {
  const names = new Set(["humanity_engine", "HumanityOS", "build_script_build"]);
  const manifests = [path.join(root, "Cargo.toml")];
  // The workspace's crates (the crate split's rung 1, 2026-11-01): crates/humanity-core builds
  // humanity_core-<hash> artifacts, which carry the version in their hash like the engine's.
  try {
    for (const e of fs.readdirSync(path.join(root, "crates"), { withFileTypes: true })) {
      if (!e.isDirectory()) continue;
      names.add(e.name.replace(/-/g, "_"));
      manifests.push(path.join(root, "crates", e.name, "Cargo.toml"));
    }
  } catch {}
  for (const m of manifests) {
    let text = "";
    try {
      text = fs.readFileSync(m, "utf8");
    } catch {
      continue;
    }
    for (const b of text.matchAll(/^\s*build\s*=\s*"([^"]+)\.rs"/gm)) names.add("build_script_" + path.basename(b[1]).replace(/-/g, "_"));
  }
  for (const sub of ["tests", "examples"]) {
    let list = [];
    try {
      list = fs.readdirSync(path.join(root, sub));
    } catch {}
    for (const f of list) if (f.endsWith(".rs")) names.add(f.slice(0, -3));
  }
  return [...names];
}

// ---- THE OLD LAYOUT'S LEFTOVERS (2026-12-20, BUG-582) ----
//
// A profile folder built in before cargo 1.100 and since holds both layouts, and cargo 1.100 reads
// nothing of the old one: not deps/ (every crate's files there, dependencies' included), not the
// build-script folders build/<name>-<16 hex>/, not .fingerprint/. Seen 2026-12-20:
//   - on the machine: the main checkout's target\release got a new HumanityOS.exe that day, built
//     by cargo 1.100.1, while the newest file in its deps/ was 30 days old; no cargo 1.100 build
//     wrote deps/ anywhere in those 30 days, and a profile cargo 1.100 built from nothing has no
//     deps/ or .fingerprint/ at all;
//   - every rustc command line cargo 1.100.1 runs names its inputs there and nowhere else: in a
//     `cargo check -v` of the whole workspace (69 compiles), every --extern and all 22,577
//     -L dependency= folders were build/<package>/<hash>/out/, and none named deps/;
//   - on a scratch project built by cargo 1.99.1 and then 1.100.1 in one target folder (the
//     machine's history), deleting deps/, .fingerprint/ and every build/<name>-<16 hex>/ left
//     cargo 1.100.1 calling every unit "Fresh" for `cargo build` and `cargo test`, rebuilding only
//     our crate after an edit, and never writing deps/ again.
// The guard deletes it (step 0b) in a profile that holds the new layout, once nothing wrote it for
// 7 days (PC_DISK_GUARD_OLD_LAYOUT_DAYS) and nothing is using it; a profile holding only the old
// layout is one an older cargo still builds in, and is left alone. The profile folder's own files
// (HumanityOS.exe, its .pdb, libhumanity_engine.rlib) are the new layout's outputs too and are never
// leftovers: scripts/archive-build.js and scripts/check-delivery.js read target\release\HumanityOS.exe.
// On 2026-12-20 the leftovers were about 105 GB, none written for 30 days.

/** Whether a profile folder holds cargo 1.100's layout: some build/<package>/<16 hex>/ folder. */
function usesNewLayout(profileDir) {
  const build = path.join(profileDir, "build");
  let pkgs = [];
  try {
    pkgs = fs.readdirSync(build, { withFileTypes: true });
  } catch {
    return false;
  }
  for (const p of pkgs) {
    // Every name in an old-layout build/ ends in -<16 hex>; a package folder's does not.
    if (!p.isDirectory() || parseUnitDir(p.name)) continue;
    let hashes = [];
    try {
      hashes = fs.readdirSync(path.join(build, p.name));
    } catch {
      continue;
    }
    if (hashes.some(isGroupHash)) return true;
  }
  return false;
}

/**
 * The old layout's leftovers in one profile folder, or [] when it does not also hold the new layout:
 * each entry of deps/ (a file, or a folder a test program left beside itself there), each
 * build/<name>-<16 hex>/ folder and each entry of .fingerprint/, every crate's. A folder is as new as
 * the newest write anywhere in it. Bytes are what deleting it frees: a file with another name (the
 * profile's HumanityOS.exe is a hard link of deps\HumanityOS.exe) frees nothing.
 *   [{ kind: "deps"|"build"|"fingerprint", path, mtimeMs, bytes, dir }]
 */
function scanOldLayout(profileDir) {
  if (!usesNewLayout(profileDir)) return [];
  const out = [];
  const list = (d) => {
    try {
      return fs.readdirSync(d);
    } catch {
      return [];
    }
  };
  const add = (kind, p) => {
    let st = null;
    try {
      st = fs.lstatSync(p);
    } catch {
      return;
    }
    if (st.isDirectory()) {
      const s = dirStats(p, Infinity);
      out.push({ kind, path: p, mtimeMs: s.newest, bytes: s.bytes, dir: true });
    } else {
      out.push({ kind, path: p, mtimeMs: st.mtimeMs, bytes: st.nlink > 1 ? 0 : st.size, dir: false });
    }
  };
  const deps = path.join(profileDir, "deps");
  for (const name of list(deps)) add("deps", path.join(deps, name));
  const build = path.join(profileDir, "build");
  for (const name of list(build)) if (parseUnitDir(name)) add("build", path.join(build, name));
  const fp = path.join(profileDir, ".fingerprint");
  for (const name of list(fp)) add("fingerprint", path.join(fp, name));
  return out;
}

/** The leftovers nothing wrote for `staleDays`. Pure. */
function planOldLayout(entries, { now = Date.now(), staleDays = 7 } = {}) {
  return entries.filter((e) => now - e.mtimeMs > staleDays * DAY);
}

// ---- What a running build is using (the guard deletes none of it) ----

/** A path as compared here: forward slashes, no trailing slash, lower case on Windows. */
function normPath(p, windows = process.platform === "win32") {
  let s = String(p).replace(/\\/g, "/").replace(/\/+$/, "");
  return windows ? s.toLowerCase() : s;
}

/** An argument file's text (cargo's `@cargo-argfile.XXXX`), or "" when it cannot be read. */
function readArgFile(file) {
  try {
    const st = fs.statSync(file);
    return st.isFile() && st.size <= 4 * 1024 * 1024 ? fs.readFileSync(file, "utf8") : "";
  } catch {
    return "";
  }
}

/**
 * Every folder a running program names, as a Map of normalized path -> "name (pid N)".
 * processes in ([{ pid, name, exe, cmd }], platform.js listProcesses). Each absolute path in a
 * program's own file name and command line counts with every folder above it, so a group is in
 * use when rustc names its --out-dir, an --extern rlib or a -L folder inside it, and a target
 * folder is in use when anything inside it is named or running.
 *
 * An `@<file>` argument is read too: cargo hands rustc a long command line in an argument file,
 * one argument a line, and humanity_engine's compiles are always long (about 80 KB, every
 * --extern in it; seen 2026-12-20, when their command lines showed nothing but the @ path).
 * opts.readArgFile replaces the reader (tests); the rest is pure.
 */
function referencedPaths(processes, { windows = process.platform === "win32", readArgFile: readArg = readArgFile } = {}) {
  const refs = new Map();
  const absolute = windows ? /[a-z]:\/[^\s"'=,;|<>*?]+/g : /\/[^\s"'=,;|<>*?]+/g;
  for (const p of processes || []) {
    const who = `${p.name || "?"} (pid ${p.pid})`;
    let raw = `${p.exe || ""} ${p.cmd || ""}`;
    for (const m of String(p.cmd || "").matchAll(/(?:^|\s)"?@([^"\s]+)"?/g)) raw += "\n" + readArg(m[1]);
    const text = normPath(raw, windows);
    for (const m of text.matchAll(absolute)) {
      const parts = m[0].replace(/\/+$/, "").split("/");
      for (let i = parts.length; i > 1; i--) {
        const prefix = parts.slice(0, i).join("/");
        if (refs.has(prefix)) break; // its parents are in already
        refs.set(prefix, who);
      }
    }
  }
  return refs;
}

/**
 * Whether cargo holds a profile folder's build lock right now: the name of the held lock file, or
 * null. On Windows cargo's lock is a byte-range lock (LockFileEx) and reading the file fails with
 * EBUSY while it is held (seen on 2026-12-20 on every folder a lane was compiling in). Elsewhere
 * the lock is advisory and reading never fails, so this says null and the command-line check is
 * what sees a build there.
 */
function lockHeld(profileDir) {
  for (const f of [".cargo-build-lock", ".cargo-artifact-lock", ".cargo-lock"]) {
    try {
      fs.readFileSync(path.join(profileDir, f));
    } catch (e) {
      if (e.code !== "ENOENT" && e.code !== "EISDIR") return f;
    }
  }
  return null;
}

module.exports = {
  parseDepName,
  parseUnitDir,
  parseIncrementalDir,
  isGroupHash,
  unitName,
  planPrune,
  dirStats,
  scanProfile,
  workspaceCrates,
  usesNewLayout,
  scanOldLayout,
  planOldLayout,
  normPath,
  referencedPaths,
  lockHeld,
  HOUR,
  DAY,
};
