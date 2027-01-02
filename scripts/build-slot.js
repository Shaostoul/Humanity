#!/usr/bin/env node
// The build slot's installer and health check (2026-10-23). The slot itself is
// scripts/build-slot/hos-build-slot.rs: read its header for what it does and why.
//
//   node scripts/build-slot.js install     just build-slot
//       Builds the wrapper from the MAIN checkout's source with plain rustc (std only, like the
//       lints) into <main checkout>\.cargo\hos-build-slot.exe, and writes
//       <main checkout>\.cargo\config.toml, which turns it on for every cargo command in the
//       main checkout and in every worktree under it (cargo searches up the folders for
//       .cargo\config.toml). Both files are machine-local and gitignored: a checked-in relative
//       path would point every worktree at a wrapper of its own, and Linux CI and the servers
//       have none. Run from a worktree it still installs the main checkout's version, so two
//       checkouts can never take turns replacing each other's wrapper.
//   node scripts/build-slot.js install --sccache | --no-sccache       just build-slot --sccache
//       --sccache also builds scripts/build-slot/hos-sccache.rs into .cargo\hos-sccache.exe and
//       names it as cargo's rustc-wrapper: the DEPENDENCY crates' compiles go through sccache, our
//       own crates never do, and HUMANITY_NO_SCCACHE=1 or HUMANITY_NO_REUSE=1 turns it off for one
//       command (2026-12-20, docs/ai/builds.md "sccache, measured 2026-12-20"). The choice is kept
//       in .cargo\hos-build-slot.json, so a later plain install (or ensure) keeps it; --no-sccache
//       takes the line out again. Never `rustc-wrapper = "sccache"` itself: beside the slot, a cargo
//       1.88 command fails before compiling anything when its probe `sccache hos-build-slot.exe
//       rustc -vV` is the first thing a fresh sccache server sees (sccache takes the slot for a C
//       compiler), and newer cargo gets through only by an accident of sccache's parsing (seen
//       2026-12-20; docs/ai/builds.md).
//   node scripts/build-slot.js sccache-status     just sccache-status
//       Whether sccache is on for this machine, the switches in this shell, and sccache's own stats,
//       saying when no server is running (its counts are then zeros from no server).
//   node scripts/build-slot.js sccache-clear      just sccache-clear
//       Stop the sccache server and delete its cache folder: every dependency compiles from its
//       source on the next build (the off switch leaves sccache out of one command; this empties it).
//   node scripts/build-slot.js check       just build-slot-check
//       Exit 0 when the wrapper is installed and built from the current source; otherwise say
//       exactly what is wrong and the command that fixes it, exit 1. "Not installed" is exit 0
//       with a note (the slot is opt-in per machine).
//   node scripts/build-slot.js ensure      (lib-tests.js and `just verify` run this first)
//       When the slot is installed but its exe is missing or older than its source, rebuild it;
//       otherwise do nothing. Quiet when there is nothing to do.
//   node scripts/build-slot.js status      just build-slot-status
//       Who is compiling, who waits, the memory, the learned peaks (the exe's --status).
//   node scripts/build-slot.js build --out <exe>
//       Build THIS checkout's source to <exe> (a test, or trying a changed wrapper with
//       CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER=<exe> before it is merged).
//   node scripts/build-slot.js uninstall
//       Remove the config this script wrote (the exe stays). Every checkout's next build of our
//       crate is then a full rebuild: cargo hashes the wrapper into our crate's artifacts.
//
// Why a missing wrapper is a real failure: with the config in place cargo runs the wrapper for
// every compile of our crate, and a missing exe stops every build on the machine with "could
// not execute process". So the exe lives in .cargo\, which no cleaner touches (the disk guard
// and `cargo clean` only delete target\), `ensure` rebuilds it from the scripts that build, and
// the config's comment names the fix.

"use strict";

const fs = require("fs");
const path = require("path");
const crypto = require("crypto");
const { spawnSync } = require("child_process");
const { mainCheckoutRoot } = require("./lib/dxc-dlls.js");

const HERE_ROOT = path.resolve(__dirname, "..");
const SRC_REL = path.join("scripts", "build-slot", "hos-build-slot.rs");
const SLOT_EXE = "hos-build-slot.exe";
const SCCACHE_SRC_REL = path.join("scripts", "build-slot", "hos-sccache.rs");
const SCCACHE_EXE = "hos-sccache.exe";
const SCCACHE_LINE = 'rustc-wrapper = ".cargo/hos-sccache.exe"';
const MARKER = "# managed by scripts/build-slot.js";

/** The checkout whose .cargo\ holds the machine's slot: the main one. */
function mainRoot(from = HERE_ROOT) {
  return mainCheckoutRoot(from) || from;
}

function paths(root) {
  const dir = path.join(root, ".cargo");
  return {
    root,
    dir,
    src: path.join(root, SRC_REL),
    exe: path.join(dir, SLOT_EXE),
    info: path.join(dir, "hos-build-slot.json"),
    config: path.join(dir, "config.toml"),
    sccacheSrc: path.join(root, SCCACHE_SRC_REL),
    sccacheExe: path.join(dir, SCCACHE_EXE),
  };
}

/** SHA-256 of the source with CRLF read as LF, so a CRLF checkout and an LF one agree. */
function sourceHash(file) {
  const text = fs.readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  return crypto.createHash("sha256").update(text).digest("hex");
}

/** The config this script writes. `sccache` adds the rustc-wrapper line (off unless chosen). */
function configText({ sccache = false } = {}) {
  const sccacheLines = !sccache
    ? []
    : [
        "# sccache for the DEPENDENCY crates (2026-12-20; docs/ai/builds.md, \"sccache, measured 2026-12-20\"):",
        "# a compiled dependency is read back from sccache's cache instead of compiled again (a fresh",
        "# worktree read 79% of them back when measured; `just sccache-measure` says what it saves now).",
        "# Our own crates never go through it (they are incremental, and",
        "# hos-sccache passes the build slot's compiles straight on). Off for one command:",
        "#   HUMANITY_NO_SCCACHE=1 cargo ...  (or HUMANITY_NO_REUSE=1, which also turns off the app's reuse)",
        "# Empty the cache: just sccache-clear. Off for the machine: node scripts/build-slot.js install --no-sccache",
        SCCACHE_LINE,
      ];
  return [
    `${MARKER} (\`just build-slot\`); it rewrites this file, so change that script, not this.`,
    "# Machine-local, gitignored.",
    "#",
    "# Every cargo command in this checkout and in every worktree under it (they find this file by",
    "# cargo's search up the folders) runs the workspace's own compiles through the build slot: one",
    "# memory budget for the machine, so several sessions' compiles of our 600k-line crate take",
    "# turns instead of paging the 32 GB PC into the ground (scripts/build-slot/hos-build-slot.rs).",
    "# The dependency crates are not gated.",
    "#",
    "#   HUMANITY_BUILD_SLOT=off cargo ...   compile without waiting for memory, this once",
    "#   just build-slot-status              who is compiling, who waits, the memory",
    "#   just build-slot                     rebuild the wrapper (after its source changed)",
    "#",
    "# If cargo says it \"could not execute process\" ...hos-build-slot.exe: the wrapper is missing.",
    "# Run `just build-slot` in the main checkout. Do not delete this file to get around it: the",
    "# wrapper is part of the hash cargo gives our crate, so every checkout would rebuild it whole.",
    "[build]",
    'rustc-workspace-wrapper = ".cargo/hos-build-slot.exe"',
    "# Four compiles at a time per cargo, not one per logical processor (twelve here): the dependency",
    "# crates are not gated by the slot, and on 2026-10-23 eighty cargo and rustc processes left 690 MB",
    "# of 32 GB free. CARGO_BUILD_JOBS overrides it for one command.",
    "jobs = 4",
    ...sccacheLines,
    "",
  ].join("\n");
}

/** Compile `src` to `out` with plain rustc, the source hash compiled in. Throws with rustc's words. */
function compile(src, out, cwd) {
  const sha = sourceHash(src);
  fs.mkdirSync(path.dirname(out), { recursive: true });
  const tmp = `${out}.${process.pid}.tmp.exe`;
  const r = spawnSync("rustc", ["--edition", "2021", "-O", "-A", "warnings", "-C", "debuginfo=0", src, "-o", tmp], {
    cwd,
    env: { ...process.env, HOS_BUILD_SLOT_SRC_SHA256: sha },
    encoding: "utf8",
    windowsHide: true,
  });
  for (const ext of [".pdb"]) fs.rmSync(tmp.replace(/\.exe$/, ext), { force: true });
  if (r.status !== 0) {
    fs.rmSync(tmp, { force: true });
    throw new Error(`rustc could not build ${src}:\n${r.stderr || r.error}`);
  }
  // Replace the exe even while compiles are running it: Windows lets a running exe be
  // RENAMED (not deleted or overwritten), so the old one moves aside and the new one takes
  // its name. Old copies are deleted once nothing runs them.
  if (fs.existsSync(out)) {
    const aside = `${out.replace(/\.exe$/, "")}.old-${Date.now()}.exe`;
    fs.renameSync(out, aside);
  }
  fs.renameSync(tmp, out);
  const stem = path.basename(out).replace(/\.exe$/, "").replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  for (const f of fs.readdirSync(path.dirname(out))) {
    if (new RegExp(`^${stem}\\.old-\\d+\\.exe$`).test(f)) {
      try {
        fs.unlinkSync(path.join(path.dirname(out), f));
      } catch {
        /* still running: next time */
      }
    }
  }
  return sha;
}

function rustcV(cwd) {
  const r = spawnSync("rustc", ["-V"], { cwd, encoding: "utf8", windowsHide: true });
  return (r.stdout || "").trim();
}

/** What is installed and whether it is current. Pure but for reads. */
function inspect(root = mainRoot()) {
  const p = paths(root);
  const has = (f) => fs.existsSync(f);
  const config = has(p.config) ? fs.readFileSync(p.config, "utf8") : null;
  const managed = !!config && config.includes(MARKER);
  const wired = !!config && /rustc-workspace-wrapper\s*=\s*"\.cargo\/hos-build-slot\.exe"/.test(config);
  let info = null;
  try {
    info = JSON.parse(fs.readFileSync(p.info, "utf8"));
  } catch {}
  const srcHash = has(p.src) ? sourceHash(p.src) : null;
  const builtFrom = (exe) => {
    if (!has(exe)) return null;
    const r = spawnSync(exe, ["--source"], { encoding: "utf8", windowsHide: true, timeout: 20000 });
    return r.status === 0 ? (r.stdout || "").trim() : null;
  };
  const exeHash = builtFrom(p.exe);
  // sccache (2026-12-20): wired when the config names hos-sccache.exe as cargo's rustc-wrapper.
  const sccacheWired = !!config && config.includes(SCCACHE_LINE);
  const sccache = {
    wired: sccacheWired,
    exe: has(p.sccacheExe),
    srcHash: has(p.sccacheSrc) ? sourceHash(p.sccacheSrc) : null,
    exeHash: sccacheWired ? builtFrom(p.sccacheExe) : null,
    // Only asked when wired: what the wrapper will find on PATH (it compiles without sccache if none).
    version: sccacheWired ? sccacheVersion() : null,
  };
  return { p, config, managed, wired, info, srcHash, exeHash, exe: has(p.exe), sccache };
}

/** `sccache --version` from PATH (HOS_SCCACHE names another), or null when there is none. */
function sccacheVersion() {
  const r = spawnSync(process.env.HOS_SCCACHE || "sccache", ["--version"], { encoding: "utf8", windowsHide: true, timeout: 20000 });
  return r.status === 0 ? (r.stdout || "").trim() : null;
}

/** The verdict on an inspect() result: { state, lines }. state: ok | not-installed | missing | stale | foreign-config | no-source */
function verdict(s) {
  const fix = `cd "${s.p.root}" && just build-slot`;
  if (!s.config) return { state: "not-installed", lines: [`build slot: not installed on this machine (no ${s.p.config}). Optional; to turn it on: ${fix}`] };
  if (!s.wired) {
    return {
      state: "foreign-config",
      lines: [
        `build slot: ${s.p.config} exists but does not run the slot (it was not written by scripts/build-slot.js).`,
        `Add these two lines to it, or move it aside and run: ${fix}`,
        "  [build]",
        '  rustc-workspace-wrapper = ".cargo/hos-build-slot.exe"',
      ],
    };
  }
  if (!s.srcHash) {
    return { state: "no-source", lines: [`build slot: the config is in place but ${s.p.src} is missing (a checkout from before the slot?). Run: ${fix} once it is there, or uninstall: node scripts/build-slot.js uninstall`] };
  }
  if (!s.exe) {
    return {
      state: "missing",
      lines: [
        `BUILD SLOT MISSING: ${s.p.config} runs every compile of our crate through ${s.p.exe}, and that file is gone,`,
        "so every cargo build on this machine fails with \"could not execute process\". Fix:",
        `  ${fix}`,
      ],
    };
  }
  if (s.exeHash !== s.srcHash) {
    return {
      state: "stale",
      lines: [
        `BUILD SLOT STALE: ${s.p.exe} was built from source ${s.exeHash ? s.exeHash.slice(0, 16) : "(unreadable)"}, the source is now ${s.srcHash.slice(0, 16)}.`,
        "It still works (the old rules); rebuild it so the new ones apply:",
        `  ${fix}`,
      ],
    };
  }
  const sc = s.sccache || { wired: false };
  const off = "node scripts/build-slot.js install --no-sccache";
  if (sc.wired && !sc.exe) {
    return {
      state: "missing",
      lines: [
        `SCCACHE WRAPPER MISSING: ${s.p.config} names ${s.p.sccacheExe} as cargo's rustc-wrapper, and that file is gone,`,
        "so every cargo build on this machine fails with \"could not execute process\". Fix (it rebuilds it):",
        `  ${fix}`,
        `or take sccache out of the config: cd "${s.p.root}" && ${off}`,
      ],
    };
  }
  if (sc.wired && sc.srcHash && sc.exeHash !== sc.srcHash) {
    return {
      state: "stale",
      lines: [
        `SCCACHE WRAPPER STALE: ${s.p.sccacheExe} was built from source ${sc.exeHash ? sc.exeHash.slice(0, 16) : "(unreadable)"}, the source is now ${sc.srcHash.slice(0, 16)}.`,
        "It still works (the old rules); rebuild it so the new ones apply:",
        `  ${fix}`,
      ],
    };
  }
  const lines = [`build slot: installed and current (${s.p.exe}, source ${s.srcHash.slice(0, 16)}${s.info && s.info.rustc ? `, built with ${s.info.rustc}` : ""})`];
  if (!sc.wired) lines.push(`sccache: off for this machine (on: cd "${s.p.root}" && just build-slot --sccache; docs/ai/builds.md)`);
  else if (!sc.version) lines.push("sccache: wired, but no sccache on PATH: every compile runs without it (install it from the repo folder, so the pinned toolchain builds it: cargo install sccache --locked)");
  else lines.push(`sccache: on for the dependency crates (${sc.version}); off for one command: HUMANITY_NO_SCCACHE=1 or HUMANITY_NO_REUSE=1; for the machine: ${off}`);
  return { state: "ok", lines };
}

/** Install the slot (and, when chosen, the sccache wrapper). `sccache`: true or false sets the
 *  machine's choice; undefined keeps the one recorded in hos-build-slot.json (off when none), so
 *  `ensure` rebuilding a stale slot never turns sccache on or off by itself. `compileFn` is for the
 *  tests (a stand-in that copies a cached build instead of compiling twice). */
function install(root = mainRoot(), { quiet = false, sccache, compileFn = compile } = {}) {
  const p = paths(root);
  if (!fs.existsSync(p.src)) throw new Error(`${p.src} does not exist: the main checkout has no build slot source yet (merge it first).`);
  if (fs.existsSync(p.config) && !fs.readFileSync(p.config, "utf8").includes(MARKER)) {
    const v = verdict(inspect(root));
    if (v.state === "foreign-config") {
      for (const l of v.lines) console.error(l);
      throw new Error("refusing to overwrite a .cargo/config.toml this script did not write");
    }
  }
  let recorded = null;
  try {
    recorded = JSON.parse(fs.readFileSync(p.info, "utf8"));
  } catch {}
  const withSccache = sccache === undefined ? !!(recorded && recorded.sccache) : !!sccache;
  if (withSccache && !fs.existsSync(p.sccacheSrc)) {
    throw new Error(`${p.sccacheSrc} does not exist: the main checkout has no sccache wrapper source yet (merge it first), so sccache cannot be turned on.`);
  }
  const sha = compileFn(p.src, p.exe, root);
  // The wrapper is built BEFORE the config names it: a config naming a missing exe stops every build.
  const sccacheSha = withSccache ? compileFn(p.sccacheSrc, p.sccacheExe, root) : null;
  const info = { src_sha256: sha, rustc: rustcV(root), built_at: new Date().toISOString(), source: p.src, sccache: withSccache };
  if (sccacheSha) info.sccache_src_sha256 = sccacheSha;
  fs.writeFileSync(p.info, JSON.stringify(info, null, 2) + "\n");
  const text = configText({ sccache: withSccache });
  if (!fs.existsSync(p.config) || fs.readFileSync(p.config, "utf8") !== text) fs.writeFileSync(p.config, text);
  if (!quiet) {
    console.log(`build slot: built ${p.exe} (source ${sha.slice(0, 16)}) and wrote ${p.config}.`);
    console.log("Every cargo build under this checkout now takes its turn for memory. Status: just build-slot-status");
    if (withSccache) {
      console.log(`sccache: ON. Built ${p.sccacheExe} (source ${sccacheSha.slice(0, 16)}); the dependency crates' compiles go through sccache,`);
      console.log("our own never do. Off for one command: HUMANITY_NO_SCCACHE=1 (or HUMANITY_NO_REUSE=1). Stats: just sccache-status.");
      console.log("Empty its cache: just sccache-clear. Off for the machine: node scripts/build-slot.js install --no-sccache");
      if (!sccacheVersion()) console.log("NOTE: no sccache on PATH, so every compile runs without it until one is installed.");
    } else if (recorded && recorded.sccache) console.log("sccache: OFF for this machine (the config no longer names the wrapper).");
  }
  return sha;
}

/** The port sccache's server listens on: SCCACHE_SERVER_PORT, else sccache's own default, 4226
 *  (DEFAULT_PORT in its commands.rs). */
function sccachePort() {
  const p = Number.parseInt(process.env.SCCACHE_SERVER_PORT || "", 10);
  return p > 0 && p < 65536 ? p : 4226;
}

/** Is an sccache server answering on this port? It listens on 127.0.0.1 only (its net.rs). Null
 *  when that cannot be told: SCCACHE_SERVER_UDS puts it on a Unix socket instead (Linux and macOS).
 *
 *  Why not ask sccache: with no server running, `sccache --show-stats` prints all-zero counts and
 *  exits 0, exactly what a server that saw nothing prints (its commands.rs: "If there is no server,
 *  spawning a new server would start with zero stats anyways"). On 2026-12-21 that made a stopped
 *  server read as "sccache compiled nothing" (BUG-592). A bare connect is no request, so it does not
 *  restart the server's idle clock either. */
function sccacheServerUp(port = sccachePort()) {
  if (process.platform !== "win32" && process.env.SCCACHE_SERVER_UDS) return null;
  const probe = "const s=require('net').connect(+process.argv[1],'127.0.0.1');s.on('connect',()=>{s.destroy();process.exit(0)});s.on('error',()=>process.exit(1))";
  const r = spawnSync(process.execPath, ["-e", probe, String(port)], { windowsHide: true, timeout: 30000 });
  return r.status === 0;
}

/** Wait, at most `ms`, until nothing answers on the server's port. `sccache --stop-server` returns
 *  as soon as the server has replied, which is before it lets go of its port and its files, so a
 *  server started straight after could find the port taken ("Address in use"). True once it has
 *  stopped, false if it still answers at the end, null when it cannot be told. */
function sccacheWaitStopped(port = sccachePort(), ms = 15000) {
  const until = Date.now() + ms;
  for (;;) {
    const up = sccacheServerUp(port);
    if (up !== true) return up === null ? null : true;
    if (Date.now() >= until) return false;
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 200);
  }
}

/** sccache's cache folder, from its own stats: the running server's, or with none running its
 *  config's (`--show-stats` starts no server). */
function sccacheCacheDir() {
  const r = spawnSync(process.env.HOS_SCCACHE || "sccache", ["--show-stats", "--stats-format", "json"], { encoding: "utf8", windowsHide: true, timeout: 60000 });
  if (r.status !== 0) return { error: (r.stderr || r.error || "sccache did not answer").toString().trim() };
  try {
    const j = JSON.parse(r.stdout);
    const m = /^Local disk: "(.*)"$/.exec(j.cache_location || "");
    if (!m) return { error: `not a local disk cache: ${j.cache_location}` };
    return { dir: m[1].replace(/\\\\/g, "\\"), stats: j };
  } catch (e) {
    return { error: `unreadable stats: ${e.message}` };
  }
}

/** Bytes under a folder (0 when it is not there). */
function folderBytes(dir) {
  let n = 0;
  const walk = (d) => {
    let list = [];
    try {
      list = fs.readdirSync(d, { withFileTypes: true });
    } catch {
      return;
    }
    for (const e of list) {
      const f = path.join(d, e.name);
      if (e.isDirectory()) walk(f);
      else {
        try {
          n += fs.statSync(f).size;
        } catch {}
      }
    }
  };
  walk(dir);
  return n;
}

function sccacheStatus() {
  const s = inspect();
  for (const l of verdict(s).lines) console.log(l);
  const sw = ["HUMANITY_NO_REUSE", "HUMANITY_NO_SCCACHE"].filter((k) => process.env[k] === "1");
  console.log(sw.length ? `this shell: ${sw.join(" and ")}=1, so its cargo commands do not use sccache` : "this shell: no off switch set");
  const c = sccacheCacheDir();
  if (c.error) {
    console.log(`sccache: ${c.error}`);
    return s.sccache.wired ? 1 : 0;
  }
  const gb = (b) => (b / 1024 ** 3).toFixed(1);
  console.log(`cache: ${c.dir}, ${gb(folderBytes(c.dir))} GB of ${gb(c.stats.max_cache_size || 0)} GB`);
  // With no server, sccache prints zero counts as if a server had seen nothing (BUG-592): say which.
  if (sccacheServerUp() === false) {
    console.log(`sccache: no server is running on port ${sccachePort()}, so the counts below are zeros from no server, not what any build did.`);
    console.log("  It stops after 10 minutes with nothing to do (SCCACHE_IDLE_TIMEOUT), and the next dependency compile starts it again. To read a build's counts: sccache --zero-stats, the build, then this.");
  }
  return spawnSync(process.env.HOS_SCCACHE || "sccache", ["--show-stats"], { stdio: "inherit" }).status || 0;
}

/** Stop the server, delete the cache folder. Refuses a folder that does not look like sccache's. */
function sccacheClear() {
  const c = sccacheCacheDir();
  if (c.error) {
    console.error(`sccache-clear: ${c.error}`);
    return 1;
  }
  const dir = path.resolve(c.dir);
  const own = process.env.SCCACHE_DIR && path.resolve(process.env.SCCACHE_DIR).toLowerCase() === dir.toLowerCase();
  if (!own && !/[\\/]sccache[\\/]cache$/i.test(dir) && !/[\\/]sccache$/i.test(dir)) {
    console.error(`sccache-clear: refusing to delete ${dir}: it is not sccache's default folder and not SCCACHE_DIR. Delete it by hand if it is.`);
    return 1;
  }
  const before = folderBytes(dir);
  spawnSync(process.env.HOS_SCCACHE || "sccache", ["--stop-server"], { encoding: "utf8", windowsHide: true, timeout: 60000 });
  // --stop-server returns when the server has replied, before it lets go of its port and files: wait
  // for the port to close, so "stopped" is true and a build started next starts a server of its own.
  const stopped = sccacheWaitStopped();
  if (stopped === false) console.error(`sccache-clear: the server still answers on port ${sccachePort()} after 15 s; a file it holds may stay. Run this again in a minute, or: sccache --stop-server`);
  let left = 0;
  for (const e of fs.existsSync(dir) ? fs.readdirSync(dir) : []) {
    try {
      fs.rmSync(path.join(dir, e), { recursive: true, force: true });
    } catch {
      left++;
    }
  }
  const after = folderBytes(dir);
  console.log(`sccache-clear: stopped the server and emptied ${dir}: ${(before / 1024 ** 3).toFixed(2)} GB freed${after ? `, ${(after / 1024 ** 2).toFixed(0)} MB still held (a running build's file; run it again later)` : ""}.`);
  console.log("The next build compiles every dependency from its source and fills it again; a build running now starts a fresh server.");
  return left && after ? 1 : 0;
}

/** `just measuring 10 [who]`, `just measuring off`, or alone to ask: no compile begins on this PC while somebody measures the game
 *  (hos-build-slot.rs, `measuring`). This names the one who asks, by its checkout's folder, and the game that is open. */
function measuring([when, ...name], { exe = paths(mainRoot()).exe, games = require("./lib/machine-guard.js").listInstances } = {}) {
  const ask = (...args) => spawnSync(exe, ["--measuring", ...args], { encoding: "utf8", windowsHide: true, timeout: 90_000 });
  if (!/measuring/.test(ask().stdout || "")) {
    console.error(`build slot: nothing would wait, because ${exe} is missing or older than this command. Run \`just build-slot\` in ${mainRoot()}.`);
    return 1;
  }
  const open = when && when !== "off" ? games().find((p) => !/\s--headless(\s|$)/.test(p.cmd || "")) : null;
  const r = ask(...(when ? [when, name.join(" ") || path.basename(HERE_ROOT), ...(open ? [String(open.pid)] : [])] : []));
  process.stdout.write(r.stdout || "");
  process.stderr.write(r.stderr || "");
  // Alone it only asks, and "nobody" is an answer like the other.
  return when ? r.status : 0;
}

function main() {
  const [cmd, ...rest] = process.argv.slice(2);
  switch (cmd) {
    case "measuring":
      return measuring(rest);
    case "install": {
      const on = rest.includes("--sccache");
      const offFlag = rest.includes("--no-sccache");
      const unknown = rest.filter((a) => a !== "--sccache" && a !== "--no-sccache");
      if ((on && offFlag) || unknown.length) {
        console.error("build-slot: install takes --sccache or --no-sccache (or nothing: keep this machine's choice)");
        return 2;
      }
      install(mainRoot(), { sccache: on ? true : offFlag ? false : undefined });
      return 0;
    }
    case "sccache-status":
      return sccacheStatus();
    case "sccache-clear":
      return sccacheClear();
    case "check": {
      const v = verdict(inspect());
      for (const l of v.lines) (v.state === "ok" || v.state === "not-installed" ? console.log : console.error)(l);
      return v.state === "ok" || v.state === "not-installed" ? 0 : 1;
    }
    case "ensure": {
      const s = inspect();
      const v = verdict(s);
      if (v.state === "missing" || v.state === "stale") {
        console.log(`build slot: ${v.state === "missing" ? "a wrapper was missing" : "a wrapper was older than its source"}; rebuilding ${s.p.exe}${s.sccache.wired ? ` and ${s.p.sccacheExe}` : ""}`);
        install(s.p.root, { quiet: true });
      } else if (v.state === "foreign-config" || v.state === "no-source") {
        for (const l of v.lines) console.error(l);
      }
      return 0;
    }
    case "status": {
      const s = inspect();
      const v = verdict(s);
      for (const l of v.lines) console.log(l);
      if (!s.exe) return v.state === "not-installed" ? 0 : 1;
      return spawnSync(s.p.exe, ["--status"], { stdio: "inherit" }).status || 0;
    }
    case "build": {
      const at = rest.indexOf("--out");
      if (at < 0 || !rest[at + 1]) {
        console.error("build-slot: build needs --out <exe>");
        return 2;
      }
      const out = path.resolve(rest[at + 1]);
      // --sccache builds the sccache wrapper instead (to try it: CARGO_BUILD_RUSTC_WRAPPER=<exe>).
      const src = path.join(HERE_ROOT, rest.includes("--sccache") ? SCCACHE_SRC_REL : SRC_REL);
      const sha = compile(src, out, HERE_ROOT);
      console.log(`build slot: built ${out} from ${src} (source ${sha.slice(0, 16)})`);
      return 0;
    }
    case "uninstall": {
      const p = paths(mainRoot());
      if (fs.existsSync(p.config) && fs.readFileSync(p.config, "utf8").includes(MARKER)) {
        fs.rmSync(p.config);
        console.log(`build slot: removed ${p.config} (the exe stays). Every checkout's next build of our crate is a full rebuild.`);
      } else console.log("build slot: no config of ours to remove.");
      return 0;
    }
    default:
      console.error("usage: node scripts/build-slot.js install [--sccache|--no-sccache] | check | ensure | status | measuring [<minutes> [who] | off] | sccache-status | sccache-clear | build --out <exe> [--sccache] | uninstall");
      return 2;
  }
}

if (require.main === module) {
  try {
    process.exit(main());
  } catch (e) {
    console.error(`build-slot: ${e.message}`);
    process.exit(1);
  }
}

module.exports = { measuring, mainRoot, paths, sourceHash, configText, compile, inspect, verdict, install, sccacheClear, sccachePort, sccacheServerUp, sccacheWaitStopped, MARKER, SCCACHE_LINE };
