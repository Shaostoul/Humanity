#!/usr/bin/env node
// measure-footprint: what today's single program costs the computer in four states, so the
// base-service split (docs/design/base-service.md, section 8, prep D) is a before-and-after, not a
// guess: memory, processor and video memory at the Title screen, hidden in the tray from the Title
// screen, in the world, and hidden in the tray from the world (`just measure-footprint`).
//
// ONE BOOT of the release binary in its own portable rig (.probe-rig/footprint: background, never
// focused, silent, no server, HUMANITY_TRAY=1 so closing can hide it, never HUMANITY_TRAY_CLICKS).
// The states are reached the way a person reaches them, through the same code paths the rigs use:
// the first frame (pages first: no world until Play), debug/tray_request.json (`setting` closing
// into the tray on and desktop notices off, `close`, `icon`, the menu's Quit) and the dev
// autopilot's world entry. Each state settles, then is SAMPLED over a window:
//   - memory: the process's working set (what it holds in RAM now) and private bytes (what it has
//     asked the system for, paged or not);
//   - processor: the process's processor time over the window, as a share of ONE core;
//   - video memory: the GPU's dedicated and shared memory the process holds, and its busiest
//     engine's use, from Windows' own GPU counters (Task Manager reads the same ones). Windows
//     only: on another system these are left out and the run says so.
// Only the main process is measured (the game starts no helper process in these states). The OS
// is asked through scripts/lib/platform.js sampleProcess (Windows, Linux and macOS each its own way).
//
// A TIMING rig (scripts/lib/rig-needs.js): beside one of the operator's GPU-heavy programs it waits
// for that program to close, and it never runs in low impact (the numbers would be low impact's).
// One booted HumanityOS at a time, through the machine guard every rig shares.
//
// THE BASE SERVICE (--base, 2026-12-15: docs/design/base-service.md, rung 0, "the skeleton, measured").
// Instead of the app, the same rig boots `HumanityOS --background` and measures it in three states:
// no window open, with the Chat tool window open, and after that window closed (does the memory come
// back?), plus the pipe: N pings and N pipe checks, each one signed round trip with the person's key
// (here a throwaway identity seeded into the rig's own sandbox, never the person's), verified by the
// asking program (`--base-check`, which prints one JSON line). The window is opened and closed over
// the pipe the way a second launch does (`--open chat`, `--close chat`), and hidden from the screen
// (the rig's HUMANITY_NO_FOCUS). The base service writes logs/base.log, kept with the evidence.
//
// THE LAUNCH (--launch, 2026-12-15: docs/design/base-service.md, rung 1 piece 1a, "one launch, two
// programs"). A plain launch of the rig's copy, as a double-click makes one (quiet, the rig's
// HUMANITY_NO_FOCUS): it must end within seconds, leaving one base service (`--background
// --for-game`) and one game (`--play`) that connected back to it (game.log's `[BaseLine] connected`).
// The game boots to its first frame. The game then changes a setting (the tray's `setting`), and the
// base service, the one writer of config.json since piece 1b, must write it: base.log says so, the
// file holds it and still holds a key no version knows (a whole-file write would drop it), and the
// game wrote no config.json of its own. Then the unlock rules (piece 1c): `--lock` wipes the key and
// the pipe check answers Locked, `--unlock` opens it again with the same identity, and a one-minute
// lock-after time chosen in the game locks the base service by itself a minute after that unlock. The base service and the game are sampled side by side; a
// SECOND plain launch must end too and start no second game (the base service brings the running
// one forward instead); then the game is closed the way a person closes it (a close, not a kill),
// and the base service, started for it, must end by itself. Times each step. The game runs on the
// rig's throwaway identity, like --base.
//
// THE CONNECTIONS (--connections, 2026-12-15: docs/design/base-service.md, rung 1 piece 1d, step 5).
// A throwaway relay on loopback (scripts/lib/throwaway-relay.js) is the rig's chosen server, with
// Stay connected on. The base service, started alone as a script starts it, must sign in to it by
// itself (base.log's "[Base] signed in to"); its processor time is read while it sits connected;
// a scripted second person (scripts/second-player.js) mentions it in the room and then sends it a
// contact request (a sealed direct message), and the base service must log a notice for each (a
// script's start shows and plays nothing). A plain launch then starts
// the game: the base service must close its connections, and say how many times they ran (woken by
// what arrives, so a handful a minute, never a tick); once the game is closed, the base service, kept
// running by Stay connected, must connect and sign in again. Stay connected goes back off at the end.
//
// Usage:
//   node scripts/measure-footprint.js [--base | --launch | --connections] [--exe PATH] [--settle-s N] [--sample-s N] [--no-wait]
//                                     [--wait-min N] [--allow-other-build "<reason>"]
// Writes .probe-rig/footprint/runs/<stamp>/manifest.json and prints a table.
// Exit 0 = every state measured. 1 = refused (nothing booted). 2 = a state could not be reached.
"use strict";
const fs = require("fs");
const path = require("path");
const os = require("os");
const PLAT = require("./lib/platform.js");
const MG = require("./lib/machine-guard.js");
const RN = require("./lib/rig-needs.js");
const DXC = require("./lib/dxc-dlls.js");
const { runFreshGate, requireBootCopy, bootRecord, otherBuildNotice } = require("./lib/src-fingerprint.js");
const GL = require("./lib/game-launch.js");
const WR = require("./lib/write-request.js");
const TR = require("./lib/throwaway-relay.js");

const RIG_NAME = "measure-footprint";
const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const NO_WAIT = args.includes("--no-wait");
const WAIT_MIN = Number(opt("--wait-min", String(MG.WAIT_MIN_DEFAULT)));
// How long each state is left alone before it is sampled, and how long the sample runs.
const SETTLE_MS = Number(opt("--settle-s", "20")) * 1000;
const SAMPLE_S = Number(opt("--sample-s", "10"));
const RIG = path.join(REPO, ".probe-rig", "footprint");
const RUNS = path.join(RIG, "runs");
const DEBUG = path.join(RIG, "debug");
const LOG = path.join(RIG, "logs", "game.log");
const BASE = args.includes("--base");
const BASE_LOG = path.join(RIG, "logs", "base.log");
const LAUNCH = args.includes("--launch");
const CONNECTIONS = args.includes("--connections");
// How many pings and pipe checks the base mode times.
const ROUNDS = 50;
const TIMEOUT_MS = 15 * 60 * 1000;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (m) => console.log(`[footprint] ${m}`);
function refuse(lines) {
  for (const l of lines) console.error(l);
  process.exit(1);
}

if (!fs.existsSync(EXE)) refuse([`ERROR: exe not found: ${EXE}`, "  build one first: cargo build --features native --release"]);
const FRESH = runFreshGate(EXE, args, { cwd: REPO });
if (FRESH.status !== 0) refuse([`${RIG_NAME}: REFUSED - see the freshness failure above. Nothing was booted.`]);
const OTHER_BUILD = FRESH.other_build;
const BOOT_PLAN = RN.planOrRefuse("measure-footprint", { log });
{
  const running = MG.blockingInstances(BOOT_PLAN.own);
  if (running.length && NO_WAIT) {
    refuse([`REFUSED: HumanityOS is already running (pid ${running.map((p) => p.pid).join(", ")}), and --no-wait. One GPU, one instance (CLAUDE.md).`]);
  }
  const w = MG.waitForFree({ own: { gameOnly: true, ...BOOT_PLAN.own }, label: RIG_NAME, rig: RIG_NAME, timeoutMs: WAIT_MIN * 60 * 1000, log });
  if (!w.free) MG.refuseBusy(w, { rig: RIG_NAME, hint: ["What to do: wait for it, then run again; --wait-min N waits longer."] });
}

// ── the rig folder ──────────────────────────────────────────────────────────────────────────────
function ensureJunction(link, target) {
  try {
    const st = fs.lstatSync(link);
    if (st.isSymbolicLink() || st.isDirectory()) {
      try {
        if (fs.realpathSync(link).toLowerCase() === fs.realpathSync(target).toLowerCase()) return;
      } catch {}
      fs.rmSync(link, { recursive: true, force: true });
    }
  } catch {}
  fs.symlinkSync(target, link, "junction");
}
function setupRig() {
  fs.mkdirSync(DEBUG, { recursive: true });
  fs.mkdirSync(path.join(RIG, "logs"), { recursive: true });
  fs.writeFileSync(path.join(RIG, "portable.txt"), "measure-footprint rig\n");
  fs.writeFileSync(path.join(RIG, "no_focus.txt"), "engine marker: boot background, never steal focus.\n");
  ensureJunction(path.join(RIG, "data"), path.join(REPO, "data"));
  ensureJunction(path.join(RIG, "assets"), path.join(REPO, "assets"));
  for (const d of ["saves", "backups"]) fs.rmSync(path.join(RIG, d), { recursive: true, force: true });
  fs.copyFileSync(EXE, path.join(RIG, PLAT.EXE_NAME));
  requireBootCopy(path.join(RIG, PLAT.EXE_NAME), FRESH, RIG_NAME);
  DXC.copyDxcDlls({ exe: EXE, repo: REPO, dest: RIG, log });
  for (const f of fs.readdirSync(DEBUG)) {
    if (/_done\.json$/.test(f) || WR.isRequestLeftover(f)) fs.unlinkSync(path.join(DEBUG, f));
  }
  if (fs.existsSync(LOG)) fs.truncateSync(LOG, 0);
}
const logText = () => (fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "");
async function waitFile(name, timeoutMs) {
  const p = path.join(DEBUG, name);
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (fs.existsSync(p)) {
      try {
        return JSON.parse(fs.readFileSync(p, "utf8"));
      } catch {}
    }
    await sleep(100);
  }
  return null;
}
/** One tray request, answered in tray_done.json (the hidden window's tick answers it too). */
async function tray(body) {
  const done = path.join(DEBUG, "tray_done.json");
  if (fs.existsSync(done)) fs.unlinkSync(done);
  WR.writeRequest(path.join(DEBUG, "tray_request.json"), body);
  const d = await waitFile("tray_done.json", 20000);
  if (!d) throw new Error(`no answer to ${JSON.stringify(body)} in 20 s`);
  if (d.error) throw new Error(`${JSON.stringify(body)}: ${d.error}`);
  return d;
}
async function waitBoot(game, timeoutMs) {
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (/PANIC/.test(logText())) throw new Error("PANIC during boot (see game.log)");
    if (/\[Boot\] first frame drawn/.test(logText())) return;
    if (game.exited()) throw new Error(`before it finished booting, ${game.describe()}`);
    await sleep(1000);
  }
  throw new Error("the exe did not finish booting in time");
}
async function waitExit(game, timeoutMs) {
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (game.exited()) return true;
    await sleep(200);
  }
  return false;
}

// ── measuring one state ─────────────────────────────────────────────────────────────────────────
async function sample(pid, label) {
  // The OS is asked through scripts/lib/platform.js, the one place dev scripts ask it.
  const s = await PLAT.sampleProcess(pid, SAMPLE_S);
  const row = {
    state: label,
    working_set_mb: Math.round(s.working_set / 1048576),
    private_mb: s.private_bytes == null ? null : Math.round(s.private_bytes / 1048576),
    cpu_pct_of_one_core: Math.round((s.cpu_ms / (SAMPLE_S * 1000)) * 1000) / 10,
    gpu_dedicated_mb: s.gpu_dedicated == null ? null : Math.round(s.gpu_dedicated / 1048576),
    gpu_shared_mb: s.gpu_shared == null ? null : Math.round(s.gpu_shared / 1048576),
    gpu_busiest_pct: s.gpu_busiest_pct == null ? null : Math.round(s.gpu_busiest_pct * 10) / 10,
    gpu_busiest: s.gpu_busiest || null,
  };
  log(`${label}: RAM ${row.working_set_mb} MB held (${row.private_mb} MB private), processor ${row.cpu_pct_of_one_core}% of one core, video memory ${row.gpu_dedicated_mb ?? "-"} MB (+${row.gpu_shared_mb ?? "-"} MB shared), GPU ${row.gpu_busiest_pct ?? "-"}% (busiest engine: ${row.gpu_busiest ?? "none"})`);
  return row;
}

function start() {
  const game = GL.spawnGame(path.join(RIG, PLAT.EXE_NAME), [], {
    fresh: FRESH,
    gameplay: { server_url: rigRelay },
    rigName: "measure-footprint",
    log,
    cwd: RIG,
    detached: true,
    stdio: "ignore",
    // The tray, so closing can hide the window; clicks on notices NOT (HUMANITY_TRAY_CLICKS unset).
    env: { ...process.env, HUMANITY_NO_FOCUS: "1", HUMANITY_TRAY: "1", HUMANITY_TRAY_CLICKS: "" },
    lowImpact: BOOT_PLAN.lowImpact,
  });
  game.child.unref();
  return game;
}
function forceKill(game) {
  game.expectExit();
  try {
    PLAT.killTree(game.child.pid, { force: true });
  } catch {}
}

async function main() {
  setupRig();
  const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
  const OUT = path.join(RUNS, stamp);
  fs.mkdirSync(OUT, { recursive: true });
  const run = {
    kind: RIG_NAME,
    stamp,
    exe: EXE,
    binary: bootRecord(FRESH, path.join(RIG, PLAT.EXE_NAME)),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    machine: { platform: process.platform, cores: os.cpus().length, cpu: os.cpus()[0] && os.cpus()[0].model, ram_mb: Math.round(os.totalmem() / 1048576) },
    settle_s: SETTLE_MS / 1000,
    sample_s: SAMPLE_S,
    states: [],
    builtin_data: [],
    error: null,
  };
  const save = () => fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(run, null, 2));
  let game = null;
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min`);
    run.error = "timeout";
    save();
    if (game) forceKill(game);
    process.exit(2);
  }, TIMEOUT_MS);
  try {
    game = start();
    const pid = game.child.pid;
    await waitBoot(game, 240000);
    // Title: the pages only, no world yet (pages first).
    await sleep(SETTLE_MS);
    run.states.push(await sample(pid, "title"));
    // Hidden from the Title screen: closing into the tray.
    await tray({ action: "setting", close_to_tray: true, desktop: false });
    const hid = await tray({ action: "close" });
    if (hid.hidden !== true) throw new Error(`closing did not hide the window: ${JSON.stringify(hid)}`);
    await sleep(SETTLE_MS);
    run.states.push(await sample(pid, "title, hidden in the tray"));
    await tray({ action: "icon" });
    await sleep(3000);
    // The world, entered by the dev autopilot (its answer comes once the world has loaded).
    const apDone = path.join(DEBUG, "autopilot_done.json");
    if (fs.existsSync(apDone)) fs.unlinkSync(apDone);
    WR.writeRequest(path.join(DEBUG, "autopilot_request.json"), {});
    const ap = await waitFile("autopilot_done.json", 300000);
    if (!ap || ap.ok !== true) throw new Error(`world entry failed: ${JSON.stringify(ap)}`);
    await sleep(SETTLE_MS);
    run.states.push(await sample(pid, "world"));
    // Hidden from the world.
    const hid2 = await tray({ action: "close" });
    if (hid2.hidden !== true) throw new Error(`closing did not hide the window: ${JSON.stringify(hid2)}`);
    await sleep(SETTLE_MS);
    run.states.push(await sample(pid, "world, hidden in the tray"));
    // Quit from the tray's menu (it saves); forced only if it is still up 20 s later.
    WR.writeRequest(path.join(DEBUG, "tray_request.json"), { action: "menu", id: "quit" });
    const exited = await waitExit(game, 20000);
    if (!exited) {
      log("still running 20 s after Quit: forcing it");
      forceKill(game);
    }
  } catch (e) {
    log(`ERROR: ${e.message}`);
    run.error = e.message;
    if (game && !game.exited()) forceKill(game);
  }
  clearTimeout(watchdog);
  if (fs.existsSync(LOG)) fs.copyFileSync(LOG, path.join(OUT, "game.log"));
  // A data file served from the copy built into the exe is not this tree's data: the run fails.
  run.builtin_data = GL.builtinDataLines(logText());
  save();
  if (OTHER_BUILD) log(otherBuildNotice(OTHER_BUILD));
  const builtin = GL.builtinDataRefusal(run.builtin_data);
  if (builtin) for (const l of builtin) log(l);
  console.log("");
  console.log("| State | RAM held (MB) | Private (MB) | Processor (% of one core) | Video memory (MB) | Shared GPU memory (MB) | GPU, busiest engine (%) |");
  console.log("|---|---|---|---|---|---|---|");
  for (const s of run.states) {
    console.log(`| ${s.state} | ${s.working_set_mb} | ${s.private_mb} | ${s.cpu_pct_of_one_core} | ${s.gpu_dedicated_mb ?? "-"} | ${s.gpu_shared_mb ?? "-"} | ${s.gpu_busiest_pct ?? "-"}${s.gpu_busiest ? " (" + s.gpu_busiest + ")" : ""} |`);
  }
  if (!PLAT.IS_WINDOWS) log("video memory and the GPU's use are read from Windows' GPU counters; not measured on this system");
  log(`evidence: ${path.relative(REPO, OUT)} (manifest.json, game.log)`);
  process.exit(run.error || builtin || run.states.length < 4 ? 2 : 0);
}

// ── the base service (--base) ───────────────────────────────────────────────────────────────────
/** A throwaway identity for the sandbox, so the base service has a key to sign the pipe checks with:
 *  32 random bytes as the plaintext key the app loads without asking (AppConfig's needs_key_migration
 *  path), in the rig's own config.json. Any identity file a run of the app left in the sandbox goes,
 *  or its encrypted key would win and the base service would start locked. */
const KEPT_KEY = "measure_footprint_kept";
/** The rig's throwaway key, seeded as a key from before passphrases (which opens without asking, as
 *  "Remember on this device" does); --launch puts it back after the game's first save took it out. */
let SANDBOX_KEY = null;
/** The rig's throwaway relay while --connections runs one, named as the server in every launch
 *  (rig-gameplay.test.js holds a rig that runs a relay to that); null pins the launch helper's dead
 *  address, as the other modes want. */
let rigRelay = null;
function seedSandboxIdentity() {
  const cfgPath = path.join(RIG, "config.json");
  let cfg = {};
  try {
    cfg = JSON.parse(fs.readFileSync(cfgPath, "utf8"));
  } catch {}
  cfg.private_key_hex = SANDBOX_KEY = require("crypto").randomBytes(32).toString("hex");
  delete cfg.public_key_hex;
  // A key no version of the app knows, which only a write that patches the file keeps (--launch).
  cfg[KEPT_KEY] = new Date().toISOString();
  // Stay connected off, its default, so a base service started for the game ends with it as --launch
  // expects, even after a --connections run that stopped before turning it back off.
  if (cfg.notifications) cfg.notifications.stay_connected = false;
  // No lock-after time, its default (until sign-out), so a base service keeps its key for the whole
  // run: --launch sets one minute for its own check, and a run that stopped before the end left it.
  cfg.lock_after_minutes = 0;
  fs.writeFileSync(cfgPath, JSON.stringify(cfg, null, 2));
  for (const f of fs.readdirSync(RIG)) {
    if (/^identity(\.kept-\d+)?\.json$/.test(f)) fs.rmSync(path.join(RIG, f), { force: true });
  }
}
const baseLogText = () => (fs.existsSync(BASE_LOG) ? fs.readFileSync(BASE_LOG, "utf8") : "");
/** One short command of the rig's copy of the exe (a second launch): its exit code and what it printed.
 *  It gets the sandbox data folder spawnGame gives the base service (the exe's own folder), so both
 *  name the same pipe and neither can reach the person's own base service or data. */
function cli(cmdArgs) {
  const res = require("child_process").spawnSync(path.join(RIG, PLAT.EXE_NAME), cmdArgs, {
    cwd: RIG,
    env: { ...process.env, HUMANITY_DATA_DIR: RIG, HUMANITY_NO_FOCUS: "1", HUMANITY_NO_HANDOFF: "1" },
    encoding: "utf8",
    timeout: 90000,
    windowsHide: true,
  });
  return { status: res.status, out: (res.stdout || "").trim(), err: res.error ? res.error.message : null };
}
async function mainBase() {
  setupRig();
  seedSandboxIdentity();
  if (fs.existsSync(BASE_LOG)) fs.truncateSync(BASE_LOG, 0);
  const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
  const OUT = path.join(RUNS, `base-${stamp}`);
  fs.mkdirSync(OUT, { recursive: true });
  const run = {
    kind: `${RIG_NAME} --base`,
    stamp,
    exe: EXE,
    exe_mb: Math.round(fs.statSync(EXE).size / 1048576),
    binary: bootRecord(FRESH, path.join(RIG, PLAT.EXE_NAME)),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    machine: { platform: process.platform, cores: os.cpus().length, cpu: os.cpus()[0] && os.cpus()[0].model, ram_mb: Math.round(os.totalmem() / 1048576) },
    settle_s: SETTLE_MS / 1000,
    sample_s: SAMPLE_S,
    states: [],
    pipe: null,
    window_open_ms: null,
    error: null,
  };
  const save = () => fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(run, null, 2));
  let base = null;
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min`);
    run.error = "timeout";
    save();
    if (base) forceKill(base);
    process.exit(2);
  }, TIMEOUT_MS);
  try {
    base = GL.spawnGame(path.join(RIG, PLAT.EXE_NAME), ["--background"], {
      fresh: FRESH,
      gameplay: { server_url: rigRelay },
      rigName: "measure-footprint",
      log,
      cwd: RIG,
      detached: true,
      stdio: "ignore",
      env: { ...process.env, HUMANITY_NO_FOCUS: "1" },
      lowImpact: BOOT_PLAN.lowImpact,
    });
    base.child.unref();
    const pid = base.child.pid;
    const t0 = Date.now();
    while (!/\[Base\] ready/.test(baseLogText())) {
      if (/PANIC/.test(baseLogText())) throw new Error("PANIC in the base service (see base.log)");
      if (base.exited()) throw new Error(`the base service ended before it was ready: ${base.describe()}`);
      if (Date.now() - t0 > 60000) throw new Error("the base service was not ready in 60 s");
      await sleep(200);
    }
    log(`the base service is ready after ${Date.now() - t0} ms (process ${pid})`);
    await sleep(SETTLE_MS);
    run.states.push(await sample(pid, "base service, no window"));

    // The pipe: pings and signed round trips, measured by the asking program.
    const check = cli(["--base-check", String(ROUNDS)]);
    try {
      run.pipe = JSON.parse(check.out.split(/\r?\n/).pop());
    } catch {
      throw new Error(`--base-check printed no JSON (exit ${check.status}): ${check.out} ${check.err || ""}`);
    }
    if (check.status !== 0) throw new Error(`--base-check exited ${check.status}: ${check.out}`);
    log(`pipe: ping median ${run.pipe.ping_ms.median} ms, signed round trip median ${run.pipe.signed_round_trip_ms.median} ms (max ${run.pipe.signed_round_trip_ms.max}), verify median ${run.pipe.verify_ms.median} ms, ${ROUNDS} each`);

    // The Chat tool window, opened over the pipe as a second launch would.
    const tOpen = Date.now();
    const opened = cli(["--open", "chat"]);
    run.window_open_ms = Date.now() - tOpen;
    if (opened.status !== 0) throw new Error(`--open chat exited ${opened.status}: ${opened.out}`);
    log(`${opened.out} (${run.window_open_ms} ms, the launch included)`);
    await sleep(SETTLE_MS);
    run.states.push(await sample(pid, "base service + the Chat window"));

    const closed = cli(["--close", "chat"]);
    if (closed.status !== 0) throw new Error(`--close chat exited ${closed.status}: ${closed.out}`);
    await sleep(SETTLE_MS);
    run.states.push(await sample(pid, "base service, after the window closed"));

    const stopped = cli(["--base-stop"]);
    if (stopped.status !== 0) log(`--base-stop exited ${stopped.status}: ${stopped.out}`);
    base.expectExit();
    if (!(await waitExit(base, 20000))) {
      log("still running 20 s after the stop: forcing it");
      forceKill(base);
    }
  } catch (e) {
    log(`ERROR: ${e.message}`);
    run.error = e.message;
    if (base && !base.exited()) forceKill(base);
  }
  clearTimeout(watchdog);
  if (fs.existsSync(BASE_LOG)) fs.copyFileSync(BASE_LOG, path.join(OUT, "base.log"));
  save();
  if (OTHER_BUILD) log(otherBuildNotice(OTHER_BUILD));
  console.log("");
  console.log("| State | RAM held (MB) | Private (MB) | Processor (% of one core) | Video memory (MB) | Shared GPU memory (MB) | GPU, busiest engine (%) |");
  console.log("|---|---|---|---|---|---|---|");
  for (const s of run.states) {
    console.log(`| ${s.state} | ${s.working_set_mb} | ${s.private_mb} | ${s.cpu_pct_of_one_core} | ${s.gpu_dedicated_mb ?? "-"} | ${s.gpu_shared_mb ?? "-"} | ${s.gpu_busiest_pct ?? "-"}${s.gpu_busiest ? " (" + s.gpu_busiest + ")" : ""} |`);
  }
  if (run.pipe && run.pipe.ok) console.log(`\npipe (${ROUNDS} each): connect ${run.pipe.connect_ms.toFixed(2)} ms; ping ${JSON.stringify(run.pipe.ping_ms)}; signed round trip ${JSON.stringify(run.pipe.signed_round_trip_ms)}; verify ${JSON.stringify(run.pipe.verify_ms)}`);
  log(`evidence: ${path.relative(REPO, OUT)} (manifest.json, base.log)`);
  process.exit(run.error || run.states.length < 3 ? 2 : 0);
}

/** The rig copy's processes now, by role (a plain launch's two programs): the base service, the
 *  game, and the plain launches still running. Matched by the exe's path and the command line. */
function rigProcesses() {
  const exe = path.join(RIG, PLAT.EXE_NAME).toLowerCase();
  const mine = PLAT.listProcesses().filter((p) => String(p.exe || "").toLowerCase() === exe);
  const has = (p, flag) => new RegExp(`(^|\\s)${flag}(\\s|$)`).test(String(p.cmd || ""));
  return {
    base: mine.filter((p) => has(p, "--background")),
    game: mine.filter((p) => has(p, "--play")),
    launch: mine.filter((p) => !has(p, "--background") && !has(p, "--play")),
  };
}
/** Wait until `test` holds (checked every 200 ms) or `ms` pass; true when it held. */
async function until(test, ms) {
  const t0 = Date.now();
  while (Date.now() - t0 < ms) {
    if (test()) return true;
    await sleep(200);
  }
  return test();
}
/** One plain launch of the rig's copy (spawnGame, so the boot lock, the sandbox and the ledger apply),
 *  waited for: its exit code and how long it ran. */
/** A plain launch, as a double-click makes one, pointed at the rig's relay when one runs. */
async function plainLaunch() {
  const t0 = Date.now();
  const l = GL.spawnGame(path.join(RIG, PLAT.EXE_NAME), [], {
    fresh: FRESH,
    gameplay: { server_url: rigRelay },
    rigName: "measure-footprint",
    log,
    cwd: RIG,
    detached: true,
    stdio: "ignore",
    // The game inherits this through its base service. Its tray, so the tray request that changes a
    // setting (`setting`) is answered; clicks on notices NOT (HUMANITY_TRAY_CLICKS unset).
    env: { ...process.env, HUMANITY_NO_FOCUS: "1", HUMANITY_TRAY: "1", HUMANITY_TRAY_CLICKS: "" },
    lowImpact: BOOT_PLAN.lowImpact,
    plainLaunch: true,
  });
  l.expectExit(); // a plain launch ends by design: no hand-off hunt
  l.child.unref();
  if (!(await until(() => !!l.exited(), 30000))) throw new Error("a plain launch was still running after 30 s (it should hand the game over and end)");
  return { code: l.code, ms: Date.now() - t0 };
}
async function mainLaunch() {
  setupRig();
  seedSandboxIdentity();
  if (fs.existsSync(BASE_LOG)) fs.truncateSync(BASE_LOG, 0);
  const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
  const OUT = path.join(RUNS, `launch-${stamp}`);
  fs.mkdirSync(OUT, { recursive: true });
  const run = {
    kind: `${RIG_NAME} --launch`,
    stamp,
    exe: EXE,
    binary: bootRecord(FRESH, path.join(RIG, PLAT.EXE_NAME)),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    machine: { platform: process.platform, cores: os.cpus().length, cpu: os.cpus()[0] && os.cpus()[0].model, ram_mb: Math.round(os.totalmem() / 1048576) },
    steps: {},
    states: [],
    error: null,
  };
  const save = () => fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(run, null, 2));
  const step = (name, value) => {
    run.steps[name] = value;
    log(`${name}: ${JSON.stringify(value)}`);
  };
  const killAll = () => {
    const now = rigProcesses();
    for (const p of [...now.game, ...now.base, ...now.launch]) PLAT.killTree(p.pid, { force: true });
  };
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min`);
    run.error = "timeout";
    save();
    killAll();
    process.exit(2);
  }, TIMEOUT_MS);
  try {
    if (rigProcesses().game.length || rigProcesses().base.length) throw new Error("the rig's copy is already running (a previous run left it): close it first");
    // 1. The plain launch: it ends, leaving a base service and a game.
    const first = await plainLaunch();
    step("first launch", { exit_code: first.code, ran_ms: first.ms });
    if (first.code !== 0) throw new Error(`the plain launch exited ${first.code} (0 means the base service took the game; see game.log for "[Launch]")`);
    if (!(await until(() => rigProcesses().base.length === 1 && rigProcesses().game.length === 1, 30000))) {
      const p = rigProcesses();
      throw new Error(`after the launch: ${p.base.length} base service(s) and ${p.game.length} game(s), expected one of each`);
    }
    const { base: [base], game: [game] } = rigProcesses();
    step("programs", { base: { pid: base.pid, cmd: base.cmd.replace(/^.*?HumanityOS(\.exe)?"?\s*/i, "") }, game: { pid: game.pid, cmd: game.cmd.replace(/^.*?HumanityOS(\.exe)?"?\s*/i, "") } });
    if (!/--for-game/.test(base.cmd)) throw new Error("the base service a plain launch started lacks --for-game (it would outlive the game)");
    // 2. The game boots, and connects back to the base service.
    const t0 = Date.now();
    if (!(await until(() => /\[Boot\] first frame drawn/.test(logText()) || /PANIC/.test(logText()), 300000))) throw new Error("the game drew no first frame in 5 min");
    if (/PANIC/.test(logText())) throw new Error("PANIC in the game (see game.log)");
    step("game first frame after", { ms: Date.now() - t0 });
    if (!/\[BaseLine\] connected to the base service/.test(logText())) throw new Error("the game did not connect back to its base service (no [BaseLine] connected in game.log)");
    if (!/Play: started the game/.test(baseLogText())) throw new Error("base.log does not say it started the game");
    // 2b. The one writer of config.json (piece 1b): the game changes a setting as the tray's own
    // choice does (`setting`, saved at once), and the base service writes it. The file keeps a key no
    // version knows (a whole-file write by the game would drop it), and the game itself writes no
    // config.json after it connected.
    const cfgPath = path.join(RIG, "config.json");
    const readCfg = () => JSON.parse(fs.readFileSync(cfgPath, "utf8"));
    const keptBefore = readCfg()[KEPT_KEY];
    const desktop = !(readCfg().notifications && readCfg().notifications.desktop === true);
    const tSetting = Date.now();
    await tray({ action: "setting", desktop });
    const wrote = new RegExp(`settings: wrote a change from process ${game.pid} \\(notifications\\)`);
    if (!(await until(() => wrote.test(baseLogText()), 15000))) throw new Error(`base.log does not say it wrote the game's settings change (looked for "${wrote.source}")`);
    const after1b = readCfg();
    const gameWrote = logText().split("[BaseLine] connected to the base service")[1] || "";
    step("setting written by the base service after", { ms: Date.now() - tSetting, desktop: after1b.notifications && after1b.notifications.desktop, kept: after1b[KEPT_KEY] === keptBefore });
    if (!after1b.notifications || after1b.notifications.desktop !== desktop) throw new Error(`config.json's notifications.desktop is ${JSON.stringify(after1b.notifications && after1b.notifications.desktop)}, expected ${desktop}`);
    if (keptBefore === undefined || after1b[KEPT_KEY] !== keptBefore) throw new Error(`config.json lost "${KEPT_KEY}": a whole-file write replaced the base service's patch`);
    if (/Saved config to/.test(gameWrote)) throw new Error("the game wrote config.json itself after it connected to the base service (game.log: Saved config to)");
    // 2c. The unlock rules (piece 1c). The base service opened the rig's key at its start (a key from
    // before passphrases opens without asking, as "Remember on this device" does). --lock wipes it and
    // the pipe check then answers Locked; --unlock opens it again from the file as it is now (the rig
    // puts the key back, as an old file would hold it: the game's first save took it out), signing with
    // the same identity; and a lock-after time chosen in the game reaches the base service as a settings
    // change, which then locks by itself one minute after that unlock.
    const checkOnce = () => {
      const r = cli(["--base-check", "1"]);
      let json = null;
      try {
        json = JSON.parse(r.out.split(/\r?\n/).pop());
      } catch {}
      return { status: r.status, json, out: r.out };
    };
    const signed = checkOnce();
    if (signed.status !== 0 || !signed.json || !signed.json.ok) throw new Error(`before the lock the pipe check was not signed (exit ${signed.status}): ${signed.out}`);
    const tLock = Date.now();
    const locked = cli(["--lock"]);
    const lockMs = Date.now() - tLock;
    if (locked.status !== 0) throw new Error(`--lock exited ${locked.status}: ${locked.out}`);
    const whileLocked = checkOnce();
    if (whileLocked.status !== 4 || !whileLocked.json || !whileLocked.json.locked) throw new Error(`after --lock the pipe check was not refused as locked (exit ${whileLocked.status}): ${whileLocked.out}`);
    if (!/the identity is locked \(asked over the pipe\): the key is wiped from memory/.test(baseLogText())) throw new Error("base.log does not say the lock wiped the key");
    const withKey = readCfg();
    withKey.private_key_hex = SANDBOX_KEY;
    fs.writeFileSync(cfgPath, JSON.stringify(withKey, null, 2));
    const tUnlock = Date.now();
    const unlocked = cli(["--unlock"]);
    const unlockMs = Date.now() - tUnlock;
    if (unlocked.status !== 0 || !/is unlocked/.test(unlocked.out)) throw new Error(`--unlock did not unlock (exit ${unlocked.status}): ${unlocked.out}`);
    const again = checkOnce();
    if (again.status !== 0 || !again.json || again.json.public_key_prefix !== signed.json.public_key_prefix) throw new Error(`after --unlock the pipe check was not signed by the same identity (exit ${again.status}): ${again.out}`);
    step("lock and unlock", { lock_ms: lockMs, unlock_ms: unlockMs, same_identity: true });
    const tAfter = Date.now();
    await tray({ action: "setting", lock_after_minutes: 1 });
    if (!(await until(() => /the lock-after time is now 1 minute\b/.test(baseLogText()), 15000))) throw new Error("the base service did not take the lock-after time the game saved");
    if (!(await until(() => /the identity is locked \(the lock-after time the person chose has passed\)/.test(baseLogText()), 100000))) throw new Error("the base service did not lock by itself within 100 s of a one-minute lock-after time");
    const lockedAfter = (Date.now() - tUnlock) / 1000;
    const afterTime = checkOnce();
    if (afterTime.status !== 4) throw new Error(`after the lock-after time the pipe check was not refused as locked (exit ${afterTime.status}): ${afterTime.out}`);
    step("locked by itself after the unlock", { s: Number(lockedAfter.toFixed(1)), set_after_s: Number(((tAfter - tUnlock) / 1000).toFixed(1)) });
    if (lockedAfter < 59 || lockedAfter > 75) throw new Error(`a one-minute lock-after time locked ${lockedAfter.toFixed(1)} s after the unlock`);
    await sleep(SETTLE_MS);
    run.states.push(await sample(base.pid, "base service, the game running"));
    run.states.push(await sample(game.pid, "the game, Title screen"));
    // 3. A second plain launch: it ends, and no second game starts.
    const second = await plainLaunch();
    step("second launch", { exit_code: second.code, ran_ms: second.ms });
    if (second.code !== 0) throw new Error(`the second launch exited ${second.code}`);
    await sleep(3000);
    const after = rigProcesses();
    step("after the second launch", { bases: after.base.length, games: after.game.length });
    if (after.game.length !== 1 || after.game[0].pid !== game.pid) throw new Error(`a second launch changed the games: ${after.game.map((p) => p.pid).join(", ")} (expected only ${game.pid})`);
    if (after.base.length !== 1) throw new Error(`a second launch left ${after.base.length} base services`);
    if (!/Play: the game \(process \d+\) runs already/.test(baseLogText())) throw new Error("base.log does not say the second Play found the game running");
    // 4. Close the game as a person does (a close, not a kill): the base service ends by itself.
    const tClose = Date.now();
    PLAT.killTree(game.pid, { force: false, tree: false });
    if (!(await until(() => rigProcesses().game.length === 0, 30000))) throw new Error("the game did not close within 30 s of a close");
    step("game closed after", { ms: Date.now() - tClose });
    const tEnd = Date.now();
    if (!(await until(() => rigProcesses().base.length === 0, 15000))) throw new Error("the base service, started for the game, was still running 15 s after the game closed");
    step("base service ended after the game", { ms: Date.now() - tEnd });
    if (!/started for the game, ends/.test(baseLogText())) throw new Error("base.log does not say why it ended");
  } catch (e) {
    log(`ERROR: ${e.message}`);
    run.error = e.message;
    killAll();
  }
  clearTimeout(watchdog);
  for (const [from, to] of [[BASE_LOG, "base.log"], [LOG, "game.log"]]) if (fs.existsSync(from)) fs.copyFileSync(from, path.join(OUT, to));
  save();
  if (OTHER_BUILD) log(otherBuildNotice(OTHER_BUILD));
  console.log("");
  console.log("| State | RAM held (MB) | Private (MB) | Processor (% of one core) | Video memory (MB) | Shared GPU memory (MB) |");
  console.log("|---|---|---|---|---|---|");
  for (const s of run.states) console.log(`| ${s.state} | ${s.working_set_mb} | ${s.private_mb} | ${s.cpu_pct_of_one_core} | ${s.gpu_dedicated_mb ?? "-"} | ${s.gpu_shared_mb ?? "-"} |`);
  log(`${run.error ? "FAILED: " + run.error : "every step passed"}; evidence: ${path.relative(REPO, OUT)} (manifest.json, base.log, game.log)`);
  process.exit(run.error ? 2 : 0);
}

// ── the base service's connections (--connections) ──────────────────────────────────────────────
/** The name the rig's base service signs in under, and the scripted second person who mentions it. */
const CONN_NAME = "FootprintRig";
const MENTIONER_NAME = "TestBotMentioner"; // the TestBot prefix keeps it off the member list
const MENTIONER_SEED = "measure-footprint-mentioner";
async function mainConnections() {
  setupRig();
  seedSandboxIdentity();
  if (fs.existsSync(BASE_LOG)) fs.truncateSync(BASE_LOG, 0);
  const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
  const OUT = path.join(RUNS, `connections-${stamp}`);
  fs.mkdirSync(OUT, { recursive: true });
  const run = {
    kind: `${RIG_NAME} --connections`,
    stamp,
    exe: EXE,
    binary: bootRecord(FRESH, path.join(RIG, PLAT.EXE_NAME)),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    machine: { platform: process.platform, cores: os.cpus().length, cpu: os.cpus()[0] && os.cpus()[0].model, ram_mb: Math.round(os.totalmem() / 1048576) },
    steps: {},
    states: [],
    error: null,
  };
  const save = () => fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(run, null, 2));
  const step = (name, value) => {
    run.steps[name] = value;
    log(`${name}: ${JSON.stringify(value)}`);
  };
  const killAll = () => {
    const now = rigProcesses();
    for (const p of [...now.game, ...now.base, ...now.launch]) PLAT.killTree(p.pid, { force: true });
  };
  let relay = null;
  const watchdog = setTimeout(() => {
    log(`TIMEOUT after ${TIMEOUT_MS / 60000} min`);
    run.error = "timeout";
    save();
    killAll();
    if (relay) relay.stop();
    process.exit(2);
  }, TIMEOUT_MS);
  const count = (re) => (baseLogText().match(new RegExp(re.source, "g")) || []).length;
  try {
    if (rigProcesses().game.length || rigProcesses().base.length) throw new Error("the rig's copy is already running (a previous run left it): close it first");
    // 1. A throwaway relay on loopback, chosen as the rig's server, with Stay connected on.
    relay = await TR.startRelay({
      sourceExe: EXE,
      expectSha256: FRESH.result && FRESH.result.exe_sha256,
      prefix: "measure-footprint-relay-",
      config: { server_name: "measure-footprint relay" },
    });
    if (!relay.health) throw new Error(`the throwaway relay never answered /health: ${relay.logText().slice(-400)}`);
    step("relay", { url: relay.httpUrl, pid: relay.pid });
    rigRelay = relay.httpUrl;
    const cfgPath = path.join(RIG, "config.json");
    const cfg = JSON.parse(fs.readFileSync(cfgPath, "utf8"));
    cfg.server_url = relay.httpUrl;
    cfg.user_name = CONN_NAME;
    cfg.completed_onboarding = true;
    cfg.saved_servers = []; // the one relay, no background links to dial
    cfg.notifications = { ...(cfg.notifications || {}), stay_connected: true };
    fs.writeFileSync(cfgPath, JSON.stringify(cfg, null, 2));
    // 2. The base service alone (a script's start: it shows and plays nothing, and logs its notices).
    const base = GL.spawnGame(path.join(RIG, PLAT.EXE_NAME), ["--background"], {
      fresh: FRESH,
      rigName: "measure-footprint",
      log,
      cwd: RIG,
      detached: true,
      stdio: "ignore",
      env: { ...process.env, HUMANITY_NO_FOCUS: "1" },
      lowImpact: BOOT_PLAN.lowImpact,
      // The rig's own server (the launch helper pins its dead address otherwise).
      gameplay: { server_url: rigRelay },
    });
    base.child.unref();
    const t0 = Date.now();
    if (!(await until(() => /\[Base\] signed in to /.test(baseLogText()) || /PANIC/.test(baseLogText()) || base.exited(), 60000))) throw new Error("the base service did not sign in to the relay within 60 s (base.log: looked for \"[Base] signed in to\")");
    if (/PANIC/.test(baseLogText())) throw new Error("PANIC in the base service (see base.log)");
    if (base.exited()) throw new Error(`the base service ended: ${base.describe()}`);
    step("signed in after", { ms: Date.now() - t0 });
    // 3. A second person (scripts/second-player.js) joins the room and says a line naming it. A
    // brand-new name waits a minute before it may post in public, so it starts now and the idle
    // sample runs meanwhile; it then takes one more line on its input, the contact request.
    const mentioner = require("child_process").spawn(process.execPath, [path.join(__dirname, "second-player.js"), "--server", relay.url, "--name", MENTIONER_NAME, "--seed", MENTIONER_SEED, "--path", "still", "--seconds", "240", "--chat", `@${CONN_NAME} are you there?`], { cwd: REPO, stdio: ["pipe", "pipe", "pipe"], windowsHide: true });
    run.mentioner = [];
    for (const s of [mentioner.stdout, mentioner.stderr]) {
      s.setEncoding("utf8");
      s.on("data", (d) => run.mentioner.push(...String(d).split(/\r?\n/).filter(Boolean)));
    }
    const said = (re) => run.mentioner.some((l) => re.test(l));
    try {
      // Connected and left alone: the processor time it takes (woken by what arrives, not a tick).
      await sleep(5000);
      run.states.push(await sample(base.child.pid, `base service, connected, idle (${SAMPLE_S} s)`));
      // 4. The mention: the base service's notice, logged (a script's start shows and plays nothing).
      if (!(await until(() => said(/said in #/) || mentioner.exitCode !== null, 120000))) throw new Error("the second person said nothing in the room within 2 min");
      if (!said(/said in #/)) throw new Error(`the second person ended before it spoke: ${run.mentioner.slice(-5).join(" | ")}`);
      const tMention = Date.now();
      if (!(await until(() => /\[Base\] a mention notice/.test(baseLogText()), 30000))) throw new Error("the base service logged no mention notice within 30 s of the mention (base.log: looked for \"[Base] a mention notice\")");
      step("mention noticed after", { ms: Date.now() - tMention });
      // 5. A direct message: a contact request, sealed to the base service's key card as the apps
      // seal one, raises its notice (the sealed path: the mailbox opens it, the reach rule lists it).
      // Named by its display name from the member lists the second person was sent: the relay's
      // directory lists only people who chose to be listed, and the rig's fresh identity is not.
      mentioner.stdin.write(`befriend @${CONN_NAME}\n`);
      const tDm = Date.now();
      if (!(await until(() => said(/sent contact request to|command refused/), 20000)) || said(/command refused/)) throw new Error(`the second person could not send a contact request: ${run.mentioner.slice(-3).join(" | ")}`);
      if (!(await until(() => /\[Base\] a contact_request notice/.test(baseLogText()), 30000))) throw new Error("the base service logged no contact_request notice within 30 s of the contact request (base.log: looked for \"[Base] a contact_request notice\")");
      step("direct message noticed after", { ms: Date.now() - tDm });
    } finally {
      try {
        mentioner.stdin.write("stop\n");
      } catch {}
      if (!(await until(() => mentioner.exitCode !== null, 10000))) mentioner.kill();
    }
    // 6. The game starts (a plain launch through this base service): the connections close; the game
    // closes: they open again.
    const opensBefore = count(/\[Base\] the connections open/);
    const launch = await plainLaunch();
    if (launch.code !== 0) throw new Error(`the plain launch exited ${launch.code}`);
    if (!(await until(() => rigProcesses().game.length === 1, 30000))) throw new Error("no game started from the plain launch");
    const [game] = rigProcesses().game;
    if (!(await until(() => /\[Base\] the connections closed: the game is starting/.test(baseLogText()), 15000))) throw new Error("the base service did not close its connections when it started the game");
    const closeLine = baseLogText().match(/\[Base\] the connections close \((\d+) open\): they ran (\d+) times in ([\d.]+) s/);
    if (!closeLine) throw new Error("base.log does not say how many times the connections ran");
    const runs = Number(closeLine[2]);
    const secs = Number(closeLine[3]);
    step("connections closed for the game", { ran: runs, in_s: secs, per_minute: Number(((runs * 60) / secs).toFixed(1)) });
    // Woken by what arrives (the sign-in's frames, the mention, the request, the second person's
    // comings and goings) and at most one look every 15 s. A 5 ms tick would be thousands.
    if ((runs * 60) / secs > 60) throw new Error(`the connections ran ${runs} times in ${secs} s: more than once a second on average, so something ticks`);
    if (!(await until(() => /\[Boot\] first frame drawn/.test(logText()) || /PANIC/.test(logText()), 300000))) throw new Error("the game drew no first frame in 5 min");
    PLAT.killTree(game.pid, { force: false, tree: false });
    if (!(await until(() => rigProcesses().game.length === 0, 30000))) throw new Error("the game did not close within 30 s of a close");
    if (!(await until(() => count(/\[Base\] the connections open/) > opensBefore && count(/\[Base\] signed in to /) >= 2, 60000))) throw new Error("the base service did not connect and sign in again within 60 s of the game's end");
    step("connected again after the game", { base_still_running: rigProcesses().base.length === 1 });
    // 7. Stop the base service.
    const stopped = cli(["--base-stop"]);
    if (stopped.status !== 0) log(`--base-stop exited ${stopped.status}: ${stopped.out}`);
    base.expectExit();
    if (!(await until(() => rigProcesses().base.length === 0, 20000))) {
      log("still running 20 s after the stop: forcing it");
      killAll();
    }
  } catch (e) {
    log(`ERROR: ${e.message}`);
    run.error = e.message;
    killAll();
  }
  clearTimeout(watchdog);
  if (relay) await relay.stop();
  // Back to the default, so the other modes' base service ends with its game as they expect.
  try {
    const cfgPath = path.join(RIG, "config.json");
    const cfg = JSON.parse(fs.readFileSync(cfgPath, "utf8"));
    if (cfg.notifications) cfg.notifications.stay_connected = false;
    fs.writeFileSync(cfgPath, JSON.stringify(cfg, null, 2));
  } catch {}
  for (const [from, to] of [[BASE_LOG, "base.log"], [LOG, "game.log"]]) if (fs.existsSync(from)) fs.copyFileSync(from, path.join(OUT, to));
  save();
  if (OTHER_BUILD) log(otherBuildNotice(OTHER_BUILD));
  console.log("");
  console.log("| State | RAM held (MB) | Private (MB) | Processor (% of one core) |");
  console.log("|---|---|---|---|");
  for (const s of run.states) console.log(`| ${s.state} | ${s.working_set_mb} | ${s.private_mb} | ${s.cpu_pct_of_one_core} |`);
  log(`${run.error ? "FAILED: " + run.error : "every step passed"}; evidence: ${path.relative(REPO, OUT)} (manifest.json, base.log, game.log)`);
  process.exit(run.error ? 2 : 0);
}

if (BASE) mainBase();
else if (LAUNCH) mainLaunch();
else if (CONNECTIONS) mainConnections();
else main();
