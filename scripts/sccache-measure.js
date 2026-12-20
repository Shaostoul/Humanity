#!/usr/bin/env node
// Measure what sccache does for a fresh worktree's cold build (2026-12-20; docs/ai/builds.md,
// "sccache, measured 2026-12-20"). `just sccache-measure`.
//
//   node scripts/sccache-measure.js [--runs ABC] [--port N] [--keep]
//
// Why a rig: sccache is ready behind `just build-slot --sccache` and NOT on, because measured it did
// not pay yet. It gets turned on after a change that should make it pay (a newer sccache, the C build
// of aws-lc-sys cached), measured the same way again; measured any other way, the number says
// something else. The first try in the real workspace measured only the build slot's queue: its
// four cargo jobs sat behind other sessions' 20 GB lib tests for 26 minutes.
//
// What it builds: a SHADOW of the workspace under target\sccache-measure\, the real root Cargo.toml,
// Cargo.lock, rust-toolchain.toml and vendor\ and every member's real Cargo.toml, with each member's
// source an empty stub. The same dependency graph, features, profiles and lockfile (the ~720 units a
// fresh worktree compiles), and our own crates compile in a second (sccache never sees them anyway:
// hos-sccache passes the build slot's compiles straight on). So nothing waits in the slot, and
// HUMANITY_BUILD_SLOT=off only touches the stubs. One after another, never two at once:
//   A  no sccache, fresh target
//   B  through hos-sccache, an empty private cache, fresh target (what the first build costs)
//   C  through hos-sccache, the warm cache, a SECOND shadow at another path (a fresh worktree's case)
// Each: `cargo test --workspace --features native --lib --no-run --timings`, 4 jobs (the machine's
// config), under the slot's `--measure` (wall, CPU, peak memory). The private server (its own port
// and cache folder, idle timeout 0) is stopped and everything is deleted at the end unless --keep.
//
// Read every number beside the load line printed with it: on this PC other sessions build too.
"use strict";
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const { compile } = require("./build-slot.js");
const { mainCheckoutRoot } = require("./lib/dxc-dlls.js");
const { listProcesses } = require("./lib/platform.js");

const ROOT = path.resolve(__dirname, "..");

/** The workspace members from the root Cargo.toml's `members = [...]`. */
function workspaceMembers(rootToml) {
  const m = /^\s*members\s*=\s*\[([^\]]*)\]/m.exec(rootToml);
  if (!m) throw new Error("sccache-measure: no `members = [...]` in the root Cargo.toml");
  return [...m[1].matchAll(/["']([^"']+)["']/g)].map((x) => x[1]);
}

/** Every `path = "..."` a manifest names for a target (bins, examples, build scripts), so the stub covers it. */
function targetPaths(toml) {
  const out = [];
  for (const m of toml.matchAll(/^\s*(?:path|build)\s*=\s*"([^"]+\.rs)"/gm)) out.push(m[1]);
  return out;
}

/**
 * Make a shadow workspace at `dir` from the checkout at `root`: the real manifests, lockfile, toolchain
 * and vendor\, every member's source a stub. Returns the member list.
 */
function makeShadow(root, dir) {
  const copy = (rel) => {
    const from = path.join(root, rel);
    if (!fs.existsSync(from)) return;
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true });
    fs.cpSync(from, path.join(dir, rel), { recursive: true });
  };
  const stub = (rel, text) => {
    const at = path.join(dir, rel);
    if (fs.existsSync(at)) return;
    fs.mkdirSync(path.dirname(at), { recursive: true });
    fs.writeFileSync(at, text);
  };
  for (const f of ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "vendor"]) copy(f);
  const rootToml = fs.readFileSync(path.join(root, "Cargo.toml"), "utf8");
  const members = workspaceMembers(rootToml);
  for (const m of members) {
    const manifest = path.join(m, "Cargo.toml");
    if (m !== ".") copy(manifest);
    stub(path.join(m, "src", "lib.rs"), "// sccache-measure stub\n");
    // A build script found by its default name: a stub still makes cargo compile its build-dependencies.
    if (fs.existsSync(path.join(root, m, "build.rs"))) stub(path.join(m, "build.rs"), "fn main() {}\n");
    for (const p of targetPaths(fs.readFileSync(path.join(root, manifest), "utf8"))) stub(path.join(m, p), "fn main() {}\n");
    // [[example]] entries without a path: cargo looks in examples\<name>.rs.
    const toml = fs.readFileSync(path.join(root, manifest), "utf8");
    for (const ex of toml.matchAll(/\[\[example\]\][^[]*?name\s*=\s*"([^"]+)"/g)) stub(path.join(m, "examples", `${ex[1]}.rs`), "fn main() {}\n");
  }
  stub(path.join("src", "main.rs"), "fn main() {}\n");
  return members;
}

/** cargo's --timings report: the per-unit list it embeds as UNIT_DATA. */
function readTimings(target) {
  const dir = path.join(target, "cargo-timings");
  if (!fs.existsSync(dir)) return null;
  const f = fs.readdirSync(dir).filter((n) => /^cargo-timing-\d.*\.html$/.test(n)).sort().pop();
  if (!f) return null;
  const m = /const UNIT_DATA = (\[[\s\S]*?\]);\n/.exec(fs.readFileSync(path.join(dir, f), "utf8"));
  return m ? JSON.parse(m[1]) : null;
}

const unitKey = (u) => [u.name, u.version, String(u.target || "").trim(), u.mode || ""].filter(Boolean).join(" ");

/** Summary of a run's units: count, compile seconds summed, when the last ended, the longest. */
function summarize(units) {
  if (!units) return null;
  const deps = units.filter((u) => !/^humanity-/.test(u.name));
  return {
    units: deps.length,
    seconds_summed: Math.round(deps.reduce((s, u) => s + u.duration, 0)),
    last_ends_s: Math.round(Math.max(0, ...units.map((u) => u.start + u.duration))),
  };
}

/** The longest units of the baseline beside the same units in the other runs: where the time went. */
function longest(runs, n = 10) {
  const [base] = runs;
  if (!base || !base.units) return [];
  const maps = runs.map((r) => new Map((r.units || []).map((u) => [unitKey(u), u])));
  return base.units
    .slice()
    .sort((a, b) => b.duration - a.duration)
    .slice(0, n)
    .map((u) => ({
      unit: unitKey(u),
      start_s: Math.round(u.start),
      seconds: maps.map((m) => (m.get(unitKey(u)) ? +m.get(unitKey(u)).duration.toFixed(1) : null)),
    }));
}

function main(argv) {
  const opt = { runs: "ABC", port: "4392", keep: false };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--runs") opt.runs = String(argv[++i] || "").toUpperCase();
    else if (argv[i] === "--port") opt.port = String(argv[++i] || "");
    else if (argv[i] === "--keep") opt.keep = true;
    else {
      console.error("usage: node scripts/sccache-measure.js [--runs ABC] [--port N] [--keep]");
      return 2;
    }
  }
  const slot = path.join(mainCheckoutRoot(ROOT), ".cargo", "hos-build-slot.exe");
  if (!fs.existsSync(slot)) {
    console.error(`sccache-measure: needs the build slot's --measure (${slot} is missing). Install it: just build-slot`);
    return 1;
  }
  if (spawnSync("sccache", ["--version"], { encoding: "utf8" }).status !== 0) {
    console.error("sccache-measure: no sccache on PATH (cargo install sccache --locked, or scoop install sccache).");
    return 1;
  }
  const base = path.join(ROOT, "target", "sccache-measure");
  const cache = path.join(base, "cache");
  const logFile = path.join(base, "measure.log");
  fs.rmSync(base, { recursive: true, force: true });
  fs.mkdirSync(base, { recursive: true });
  const log = (s) => {
    const line = `[${new Date().toISOString()}] ${s}`;
    console.log(line);
    fs.appendFileSync(logFile, line + "\n");
  };
  const sccEnv = { SCCACHE_DIR: cache, SCCACHE_SERVER_PORT: opt.port, SCCACHE_IDLE_TIMEOUT: "0", SCCACHE_CACHE_SIZE: "30G" };
  const sccache = (args) => spawnSync("sccache", args, { env: { ...process.env, ...sccEnv }, encoding: "utf8" });
  const load = () => {
    const mem = (spawnSync(slot, ["--mem"], { encoding: "utf8" }).stdout || "").trim().replace(/\s+/g, " ");
    // The shared process list (platform.js), never a tasklist of our own: platform-sweep.test.js.
    const procs = listProcesses();
    const count = (n) => procs.filter((p) => String(p.name || "").toLowerCase() === n).length;
    return `${mem}; machine-wide rustc ${count("rustc.exe")}, cargo ${count("cargo.exe")}, link ${count("link.exe")}`;
  };
  const stats = () => {
    try {
      const s = JSON.parse(sccache(["--show-stats", "--stats-format", "json"]).stdout).stats;
      const rust = (c) => (c && c.counts && c.counts.Rust) || 0;
      return { hits: rust(s.cache_hits), misses: rust(s.cache_misses), not_cached: s.not_cached };
    } catch (e) {
      return { error: e.message };
    }
  };

  const wrapper = path.join(base, "hos-sccache.exe");
  const results = [];
  let serverUp = false;
  try {
    compile(path.join(ROOT, "scripts", "build-slot", "hos-sccache.rs"), wrapper, ROOT);
    const s1 = path.join(base, "shadow1");
    const s2 = path.join(base, "shadow2");
    makeShadow(ROOT, s1);
    makeShadow(ROOT, s2);
    const build = (name, cwd, target, viaSccache) => {
      const args = ["--measure", "cargo", "test", "--workspace", "--features", "native", "--lib", "--no-run", "--timings", "--target-dir", target];
      if (viaSccache) args.push("--config", `build.rustc-wrapper='${wrapper.replace(/\\/g, "/")}'`);
      log(`${name}: start; load: ${load()}`);
      if (viaSccache) sccache(["--zero-stats"]);
      const t0 = Date.now();
      const env = { ...process.env, HUMANITY_BUILD_SLOT: "off", ...(viaSccache ? sccEnv : {}) };
      delete env.HUMANITY_NO_SCCACHE;
      delete env.HUMANITY_NO_REUSE;
      const r = spawnSync(slot, args, { cwd, env, encoding: "utf8", maxBuffer: 1 << 30 });
      const wall = Math.round((Date.now() - t0) / 1000);
      const out = (r.stdout || "") + (r.stderr || "");
      const measure = (out.match(/\[measure\][^\n]*/) || ["(no measure line)"])[0];
      const units = readTimings(target);
      const res = { name, exit: r.status, wall, measure, units, summary: summarize(units), stats: viaSccache ? stats() : null };
      log(`${name}: exit ${r.status}, wall ${wall} s; ${measure}`);
      log(`${name}: units ${JSON.stringify(res.summary)}${res.stats ? `; sccache ${JSON.stringify(res.stats)}` : ""}`);
      log(`${name}: end load: ${load()}`);
      if (r.status !== 0) log(`${name}: the build failed; its last output:\n${out.slice(-2000)}`);
      results.push(res);
    };
    if (opt.runs.includes("A")) build("A no sccache", s1, path.join(s1, "tA"), false);
    if (/[BC]/.test(opt.runs)) {
      sccache(["--start-server"]);
      serverUp = true;
    }
    if (opt.runs.includes("B")) build("B sccache, empty cache", s1, path.join(s1, "tB"), true);
    if (opt.runs.includes("C")) build("C sccache, warm cache, second path", s2, path.join(s2, "target"), true);
    if (fs.existsSync(cache)) log(`cache on disk: ${(spawnSync("du", ["-sh", cache], { encoding: "utf8" }).stdout || "").trim()}`);
    log("the longest units of the first run, and the same units in each run (seconds):");
    for (const r of longest(results)) log(`  ${r.unit.padEnd(58)} starts ${String(r.start_s).padStart(4)} s: ${r.seconds.map((x) => (x == null ? "-" : x)).join(" / ")}`);
  } finally {
    if (serverUp) sccache(["--stop-server"]);
    if (!opt.keep) {
      const kept = path.join(ROOT, "target", "sccache-measure.log");
      try {
        fs.copyFileSync(logFile, kept);
      } catch {}
      fs.rmSync(base, { recursive: true, force: true });
      console.log(`sccache-measure: deleted ${base}; the log is kept at ${kept}`);
    }
  }
  return results.every((r) => r.exit === 0) ? 0 : 1;
}

if (require.main === module) process.exitCode = main(process.argv.slice(2));

module.exports = { workspaceMembers, targetPaths, makeShadow, readTimings, summarize, longest, unitKey };
