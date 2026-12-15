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
// Usage:
//   node scripts/measure-footprint.js [--exe PATH] [--settle-s N] [--sample-s N] [--no-wait]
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
const LOG = path.join(RIG, "logs", "run.log");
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
    if (/PANIC/.test(logText())) throw new Error("PANIC during boot (see run.log)");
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
  if (fs.existsSync(LOG)) fs.copyFileSync(LOG, path.join(OUT, "run.log"));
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
  log(`evidence: ${path.relative(REPO, OUT)} (manifest.json, run.log)`);
  process.exit(run.error || builtin || run.states.length < 4 ? 2 : 0);
}
main();
