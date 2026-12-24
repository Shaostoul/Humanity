#!/usr/bin/env node
// verify-start-folder: HumanityOS reads all its data files whoever starts it, from whatever folder
// (`just verify-start-folder`; BUG-725, src/start_folder.rs, docs/design/config-and-data-folders.md).
//
// Every other rig starts the game in the game's own folder, which is the one start that always worked: on
// 2026-12-23 the operator's v0.1598.0, started from the tray, ran without many of its data files and saved
// 1K clothes over his choice of 2K. This one starts the real exe three times, into the world each time, in
// sandboxes of its own outside any source tree (inside the checkout it would read the checkout's data):
//   1. on its own (`--play`), in an EMPTY folder;
//   2. as the base service (`--background`, as the start at sign-in does) in an empty folder, whose tray's
//      Play then starts the game (`--tray play`, the handler a click runs);
//   3. in the exe's own folder, as a double-click does, with the data in the person's own folder
//      (%APPDATA%\HumanityOS\data), as it is for whoever downloads the exe alone.
// scripts/lib/start-folder-judge.js judges game.log and base.log (no data file unread, each says it works
// beside its data) and the settings (every choice as it was).
//
// ONE GPU: waits (up to 60 min, --wait-min N; --no-wait to refuse at once) while any HumanityOS game runs.
//
// Usage:
//   node scripts/verify-start-folder.js [--exe PATH] [--no-wait] [--wait-min N] [--allow-other-build "<why>"]
//   node scripts/verify-start-folder.js --dry-verdict <manifest.json>   re-judge, nothing booted
// Exit 0 = every check held. 1 = refused (nothing booted). 2 = a check failed.

"use strict";

const fs = require("fs");
const os = require("os");
const path = require("path");
const { spawnSync } = require("child_process");
const PLAT = require("./lib/platform.js");
const MG = require("./lib/machine-guard.js");
const RN = require("./lib/rig-needs.js");
const DXC = require("./lib/dxc-dlls.js");
const { copyExeIntoRig } = require("./lib/rig-exe-copy.js");
const { runFreshGate, requireBootCopy, bootRecord, otherBuildNotice } = require("./lib/src-fingerprint.js");
const GL = require("./lib/game-launch.js");
const WR = require("./lib/write-request.js");
const J = require("./lib/start-folder-judge.js");

const RIG_NAME = "verify-start-folder";
const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => (args.includes(name) && args[args.indexOf(name) + 1] ? args[args.indexOf(name) + 1] : def);
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const WAIT_MIN = Number(opt("--wait-min", String(MG.WAIT_MIN_DEFAULT)));
const DRY = opt("--dry-verdict", null);
const RIG = path.join(process.env.LOCALAPPDATA || os.tmpdir(), "HumanityOS-start-folder-rig");
/** The two sandboxes: the exe, the folder its data, settings and logs are in, and the folder a start begins in. */
const PORTABLE = { exe: path.join(RIG, "portable", PLAT.EXE_NAME), app: path.join(RIG, "portable"), from: path.join(RIG, "started-here"), env: {} };
const [ROAMING, UNDER] = PLAT.IS_WINDOWS ? ["APPDATA", []] : ["HOME", [".local", "share"]];
const INSTALLED = { exe: path.join(RIG, "program", PLAT.EXE_NAME), app: path.join(RIG, "person", ...UNDER, "HumanityOS"), from: path.join(RIG, "program"), env: { [ROAMING]: path.join(RIG, "person") } };
const RUNS = path.join(REPO, ".probe-rig", "start-folder");

/** Choices that are none of them the default, each a level of a list file. */
const CHOSEN = {
  garment_textures: "2k",
  furniture_detail: "simple",
  bounced_light_detail: "low",
  mirror_reflections: "low",
  local_shadows: "simplified",
};

const log = (m) => console.log(`[start-folder] ${m}`);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const read = (p) => (fs.existsSync(p) ? fs.readFileSync(p, "utf8") : "");
function refuse(lines) {
  for (const l of ["", ...lines, ""]) console.error(l);
  process.exit(1);
}
function verdict(run) {
  const result = J.judgeStartFolder(run);
  console.log(`\n${J.verdictLines(result).join("\n")}`);
  return result;
}

if (DRY) {
  if (!fs.existsSync(DRY)) refuse([`--dry-verdict: no such manifest: ${DRY}`]);
  process.exit(verdict(JSON.parse(fs.readFileSync(DRY, "utf8"))).ok ? 0 : 2);
}
if (!(WAIT_MIN > 0)) refuse([`${RIG_NAME}: REFUSED - --wait-min must be a number of minutes above 0. Nothing was booted.`]);
if (!fs.existsSync(EXE)) refuse([`ERROR: exe not found: ${EXE}`, "  build one first: cargo build --features native --release"]);
const FRESH = runFreshGate(EXE, args);
if (FRESH.status !== 0) refuse([`${RIG_NAME}: REFUSED - see the freshness failure above. Nothing was booted.`]);
const BOOT_PLAN = RN.planOrRefuse("verify-start-folder", { log });
if (args.includes("--no-wait") && MG.blockingInstances(BOOT_PLAN.own).length) refuse([`${RIG_NAME}: REFUSED - HumanityOS is already running, and --no-wait. Nothing was booted.`]);
const free = MG.waitForFree({ own: { gameOnly: true, ...BOOT_PLAN.own }, label: RIG_NAME, rig: RIG_NAME, timeoutMs: WAIT_MIN * 60 * 1000, log });
if (!free.free) MG.refuseBusy(free, { rig: RIG_NAME, hint: ["What to do: wait for it, then run again; --wait-min N waits longer."] });

/** The sandboxes' own processes: the games, and every other one (a base service, a launcher). */
function running() {
  const mine = PLAT.listProcesses().filter((p) => [PORTABLE, INSTALLED].some((pc) => String(p.exe || "").toLowerCase() === pc.exe.toLowerCase()));
  return { all: mine, games: mine.filter((p) => /(^|\s)--play(\s|$)/.test(String(p.cmd || ""))) };
}
const killAll = () => [PORTABLE, INSTALLED].forEach((pc) => PLAT.killByExe(pc.exe));
const logOf = (pc, name) => read(path.join(pc.app, "logs", name));
async function until(test, ms) {
  for (const t0 = Date.now(); Date.now() - t0 < ms; await sleep(250)) if (test()) return true;
  return test();
}

function setup(pc) {
  for (const name of ["data", "assets"]) {
    // The links first, and only the links: never what they lead to.
    if (PLAT.isLink(path.join(pc.app, name))) fs.unlinkSync(path.join(pc.app, name));
  }
  for (const d of ["debug", "saves", "logs"]) fs.rmSync(path.join(pc.app, d), { recursive: true, force: true });
  if (pc === PORTABLE) fs.rmSync(pc.from, { recursive: true, force: true });
  for (const d of [path.dirname(pc.exe), pc.from, path.join(pc.app, "logs")]) fs.mkdirSync(d, { recursive: true });
  if (pc === PORTABLE) fs.writeFileSync(path.join(pc.app, "portable.txt"), `${RIG_NAME} rig\n`);
  for (const name of ["data", "assets"]) PLAT.linkDir(path.join(REPO, name), path.join(pc.app, name));
  copyExeIntoRig(EXE, pc.exe, { stop: killAll, log });
  requireBootCopy(pc.exe, FRESH, RIG_NAME);
  DXC.copyDxcDlls({ exe: EXE, repo: REPO, dest: path.dirname(pc.exe), log });
  fs.writeFileSync(path.join(pc.app, "config.json"), JSON.stringify({ ...CHOSEN, notifications: { tray: false, background: false, desktop: false, stay_connected: false } }, null, 2));
}

/** Start `pc`'s copy in its `from` folder: the game, or with `mode` what it names. */
function start(pc, mode) {
  for (const f of ["game.log", "base.log"]) fs.rmSync(path.join(pc.app, "logs", f), { force: true });
  const g = GL.spawnGame(pc.exe, mode ? [mode] : [], {
    fresh: FRESH,
    gameplay: { server_url: null },
    rigName: "verify-start-folder",
    log,
    cwd: pc.from,
    worksIn: pc.app,
    detached: true,
    stdio: "ignore",
    env: { ...process.env, ...pc.env, HUMANITY_DATA_DIR: pc.app, HUMANITY_NOTICE_CLICKS: "" },
    lowImpact: BOOT_PLAN.lowImpact,
  });
  g.child.unref();
}
/** A command of `pc`'s copy to its base service. */
function command(pc, ...words) {
  const env = { ...process.env, ...pc.env, HUMANITY_DATA_DIR: pc.app, HUMANITY_NO_FOCUS: "1", HUMANITY_NO_HANDOFF: "1" };
  return spawnSync(pc.exe, words, { cwd: pc.app, env, encoding: "utf8", timeout: 60000, windowsHide: true });
}

/** What one start did: its first frame, the world, and, once every program of it has ended, both logs and the settings. */
async function follow(name, pc) {
  const gameLog = () => logOf(pc, "game.log");
  const s = { name, app: pc.app, from: pc.from, first_frame: await until(() => /\[Boot\] first frame drawn|PANIC/.test(gameLog()), 240000), world: "no first frame" };
  log(`${name}: first frame ${s.first_frame}`);
  if (s.first_frame) {
    // The request goes where the game works: beside its data, or in the folder it was started in when it
    // stayed there (what this rig is here to catch), so that game is followed into the world too.
    const asked = [pc.app, pc.from].map((d) => path.join(d, "debug"));
    for (const d of asked) {
      fs.mkdirSync(d, { recursive: true });
      fs.rmSync(path.join(d, "autopilot_done.json"), { force: true });
      WR.writeRequest(path.join(d, "autopilot_request.json"), {});
    }
    const done = () => asked.map((d) => path.join(d, "autopilot_done.json")).find((f) => fs.existsSync(f));
    await until(() => done() || /PANIC/.test(gameLog()), 240000);
    await sleep(500);
    s.world = done() ? JSON.parse(read(done())).ok : "no answer in 4 min";
    await sleep(5000); // the first seconds in the world read files too
    log(`${name}: in the world ${s.world}`);
  }
  // Closed as its own close button does, so whatever it saves is saved.
  for (const p of running().games) PLAT.killTree(p.pid, { force: false, tree: false });
  if (!(await until(() => running().games.length === 0, 20000))) log(`${name}: the game did not close by itself in 20 s`);
  command(pc, "--base-stop");
  await until(() => running().all.length === 0, 15000);
  killAll();
  s.logs = { "game.log": gameLog(), "base.log": logOf(pc, "base.log") };
  try {
    const now = JSON.parse(read(path.join(pc.app, "config.json")));
    s.after = Object.fromEntries(Object.keys(CHOSEN).map((k) => [k, now[k]]));
  } catch (e) {
    s.after = {};
    log(`${name}: the settings do not read afterwards: ${e.message}`);
  }
  s.builtin_data = Object.values(s.logs).flatMap((t) => GL.builtinDataLines(t));
  return s;
}

(async () => {
  killAll();
  for (const pc of [PORTABLE, INSTALLED]) setup(pc);
  const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
  const out = path.join(RUNS, stamp);
  fs.mkdirSync(out, { recursive: true });
  const run = { kind: RIG_NAME, stamp, exe: EXE, binary: bootRecord(FRESH, PORTABLE.exe), ...(FRESH.other_build ? { other_build: FRESH.other_build } : {}), starts: [], chosen: CHOSEN };
  try {
    start(PORTABLE);
    run.starts.push(await follow(J.WAYS[0], PORTABLE));
    start(PORTABLE, "--background");
    if (!(await until(() => /\[Base\] ready/.test(logOf(PORTABLE, "base.log")), 30000))) throw new Error("the base service was not ready in 30 s");
    const play = command(PORTABLE, "--tray", "play");
    if (play.status !== 0) throw new Error(`the tray's Play answered ${play.status}: ${(play.stdout || "").trim()}`);
    run.starts.push(await follow(J.WAYS[1], PORTABLE));
    start(INSTALLED);
    run.starts.push(await follow(J.WAYS[2], INSTALLED));
  } catch (e) {
    run.error = e.message;
    killAll();
  }
  fs.writeFileSync(path.join(out, "manifest.json"), JSON.stringify(run, null, 2));
  if (FRESH.other_build) log(otherBuildNotice(FRESH.other_build));
  const builtin = GL.builtinDataRefusal(run.starts.flatMap((s) => s.builtin_data));
  if (builtin) log(builtin);
  const result = verdict(run);
  log(`evidence: ${path.join(out, "manifest.json")}`);
  process.exit(result.ok ? 0 : 2);
})();
