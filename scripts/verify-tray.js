#!/usr/bin/env node
// verify-tray: proves in the RUNNING programs the base service's tray and what closing the game does
// (base service rung 1 piece 1e, 2026-12-15: `just verify-tray`; docs/design/base-service.md and
// docs/design/notifications.md, "The tray"). Rewritten that day from the hidden-window chain of
// notifications rung 2 part 2 (2026-10-31), when the game stopped hiding in the tray: its close button
// quits, and the icon beside the clock is the base service's.
//
// TWO PLAIN LAUNCHES of the release binary's copy in its own portable rig (.probe-rig/tray:
// background, never focused, silent, no server), as a double-click makes one: each leaves a base
// service (`--background --for-game`) and a game (`--play`). HUMANITY_TRAY=1, so the script's base
// service makes its icon (a script's has none otherwise); HUMANITY_NOTICE_CLICKS is NOT set, so the
// game never serves clicks on the operator's notices (docs/ai/game-boots.md). The rig's sandbox holds
// a throwaway identity, desktop notices off. The tray is driven with `HumanityOS --tray <line>` (one
// JSON line back: the icon, whether it shows, the tooltip and the menu's line ids), through the same
// handler a click runs; the game through its dev door (debug/notice_request.json, `close` is the
// window's close button) and the dev autopilot:
//   launch 1  "Keep HumanityOS running in the background" on. The tray read, Mute everything for an
//             hour and Unmute from its menu; world entry; the game's close button: the game must
//             exit by itself with the world saved, and the base service must stay; the tray's Play
//             starts the game again (its first frame). Then the game stops unexpectedly, by a panic
//             made up for it (`{"stop_badly":"panic"}` in the showcase request): the base service must
//             stay, open the window that says why (docs/design/crash-window.md; hidden) and offer
//             Start again and the crash log; started again and stopped once more, by a lost graphics
//             card pretended in the world, which must save first, it must also offer the simplest
//             settings and Report this crash, which opens the Bugs window (hidden); Start with the
//             simplest settings starts the game with --simplest, the lowest graphics laid over that
//             run. An exit code nobody planned: the window says that it does not know why. Ended
//             outright, as the Task Manager does it: no window. The tray's Quit: both must end, the
//             game saved first. Open the crash log is never clicked: it opens Notepad on the
//             operator's screen.
//   launch 2  running in the background off: `taskkill /PID` without /F on the game (another
//             program's close): it must close by itself, saved, never forced, and the base service
//             must end with it.
// scripts/lib/tray-judge.js judges it (scripts/tests/tray-judge.test.js holds the judge, one broken
// link at a time).
//
// ONE GPU (CLAUDE.md): waits (up to 60 min, --wait-min N; --no-wait to refuse at once) while any
// HumanityOS game runs, through the machine guard every rig shares; a behaviour rig (scripts/lib/
// rig-needs.js), so beside one of the operator's GPU-heavy programs it boots in low impact.
//
// Usage:
//   node scripts/verify-tray.js [--exe PATH] [--timeout-min N] [--no-wait] [--wait-min N]
//                               [--allow-other-build "<reason>"]
//   node scripts/verify-tray.js --dry-verdict <manifest.json>   re-judge, nothing booted
// Exit 0 = every link held. 1 = refused (nothing booted). 2 = a link broke, or a panic.

"use strict";

const fs = require("fs");
const path = require("path");
const PLAT = require("./lib/platform.js");
const MG = require("./lib/machine-guard.js");
const RN = require("./lib/rig-needs.js");
const DXC = require("./lib/dxc-dlls.js");
const { runFreshGate, requireBootCopy, bootRecord, otherBuildNotice } = require("./lib/src-fingerprint.js");
const GL = require("./lib/game-launch.js");
const TJ = require("./lib/tray-judge.js");
const WR = require("./lib/write-request.js");

const RIG_NAME = "verify-tray";
const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const NO_WAIT = args.includes("--no-wait");
const WAIT_MIN = Number(opt("--wait-min", String(MG.WAIT_MIN_DEFAULT)));
const DRY = opt("--dry-verdict", null);
const TIMEOUT_MS = Number(opt("--timeout-min", "25")) * 60 * 1000;
const RIG = path.join(REPO, ".probe-rig", "tray");
const RUNS = path.join(RIG, "runs");
const DEBUG = path.join(RIG, "debug");
const LOG = path.join(RIG, "logs", "game.log");
const BASE_LOG = path.join(RIG, "logs", "base.log");
/// How long the rig watches the base service after the game closed before it calls it staying.
const STAY_WATCH_MS = 5000;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (m) => console.log(`[tray] ${m}`);
function refuse(lines) {
  console.error("");
  for (const l of lines) console.error(l);
  console.error("");
  process.exit(1);
}
function printVerdict(run, prefix) {
  const result = TJ.judgeTray(run);
  const lines = TJ.verdictLines(result);
  lines[lines.length - 1] = prefix + lines[lines.length - 1];
  console.log("");
  console.log("-".repeat(100));
  for (const l of lines) console.log(l);
  console.log("-".repeat(100));
  return result;
}

if (DRY) {
  const p = path.resolve(DRY);
  if (!fs.existsSync(p)) refuse([`--dry-verdict: no such manifest: ${p}`]);
  const run = JSON.parse(fs.readFileSync(p, "utf8"));
  const result = printVerdict(run, "DRY VERDICT (nothing was booted): ");
  process.exit(result.ok ? 0 : 2);
}

if (!(WAIT_MIN > 0)) refuse([`${RIG_NAME}: REFUSED - --wait-min must be a number of minutes above 0. Nothing was booted.`]);
if (!fs.existsSync(EXE)) refuse([`ERROR: exe not found: ${EXE}`, "  build one first: cargo build --features native --release"]);
const FRESH = runFreshGate(EXE, args);
if (FRESH.status !== 0) refuse([`${RIG_NAME}: REFUSED - see the freshness failure above. Nothing was booted.`]);
const OTHER_BUILD = FRESH.other_build;
const BOOT_PLAN = RN.planOrRefuse("verify-tray", { log });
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
  fs.writeFileSync(path.join(RIG, "portable.txt"), "verify-tray rig\n");
  fs.writeFileSync(path.join(RIG, "no_focus.txt"), "engine marker: boot background, never steal focus.\n");
  ensureJunction(path.join(RIG, "data"), path.join(REPO, "data"));
  ensureJunction(path.join(RIG, "assets"), path.join(REPO, "assets"));
  for (const d of ["saves", "backups"]) fs.rmSync(path.join(RIG, d), { recursive: true, force: true });
  fs.copyFileSync(EXE, path.join(RIG, PLAT.EXE_NAME));
  requireBootCopy(path.join(RIG, PLAT.EXE_NAME), FRESH, RIG_NAME);
  DXC.copyDxcDlls({ exe: EXE, repo: REPO, dest: RIG, log });
}
/** The rig's settings before a launch (no program of the rig runs then, so the file is the rig's to
 *  write): a throwaway identity, so the base service has a key and its menu offers Lock (a key from
 *  before passphrases, which opens without asking); the tray on, desktop notices off, and running in
 *  the background as `background` says. */
function seedSettings(background) {
  const cfgPath = path.join(RIG, "config.json");
  let cfg = {};
  try {
    cfg = JSON.parse(fs.readFileSync(cfgPath, "utf8"));
  } catch {}
  cfg.private_key_hex = require("crypto").randomBytes(32).toString("hex");
  delete cfg.public_key_hex;
  cfg.lock_after_minutes = 0;
  cfg.notifications = { ...(cfg.notifications || {}), tray: true, background, desktop: false, stay_connected: false, mutes: {} };
  fs.writeFileSync(cfgPath, JSON.stringify(cfg, null, 2));
  for (const f of fs.readdirSync(RIG)) {
    if (/^identity(\.kept-\d+)?\.json$/.test(f)) fs.rmSync(path.join(RIG, f), { force: true });
  }
}
function clearDebug() {
  for (const f of fs.readdirSync(DEBUG)) {
    if (/_done\.json$/.test(f) || WR.isRequestLeftover(f)) fs.unlinkSync(path.join(DEBUG, f));
  }
  for (const l of [LOG, BASE_LOG]) if (fs.existsSync(l)) fs.truncateSync(l, 0);
}
const read = (p) => (fs.existsSync(p) ? fs.readFileSync(p, "utf8") : "");
const logText = () => read(LOG);
const baseLogText = () => read(BASE_LOG);
const panics = (text) => (text.match(/PANIC/g) || []).length;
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
/** Wait until `test` holds (checked every 200 ms) or `ms` pass; true when it held. */
async function until(test, ms) {
  const t0 = Date.now();
  while (Date.now() - t0 < ms) {
    if (test()) return true;
    await sleep(200);
  }
  return test();
}
/** The rig copy's processes now, by role: the base service, the game, and plain launches still
 *  running. Matched by the exe's path and the command line. */
function rigProcesses() {
  const exe = path.join(RIG, PLAT.EXE_NAME).toLowerCase();
  const mine = PLAT.listProcesses().filter((p) => String(p.exe || "").toLowerCase() === exe);
  const flag = (p, f) => new RegExp(`(^|\\s)${f}(\\s|$)`).test(String(p.cmd || ""));
  return {
    base: mine.filter((p) => flag(p, "--background")),
    game: mine.filter((p) => flag(p, "--play")),
    launch: mine.filter((p) => !flag(p, "--background") && !flag(p, "--play")),
  };
}
function killAll() {
  const now = rigProcesses();
  for (const p of [...now.game, ...now.base, ...now.launch]) {
    try {
      PLAT.killTree(p.pid, { force: true });
    } catch {}
  }
}
/** One plain launch of the rig's copy, as a double-click makes one (spawnGame, so the boot lock, the
 *  sandbox and the ledger apply), waited for: it hands the game to a base service and ends. */
async function plainLaunch() {
  const l = GL.spawnGame(path.join(RIG, PLAT.EXE_NAME), [], {
    fresh: FRESH,
    gameplay: { server_url: null },
    rigName: "verify-tray",
    log,
    cwd: RIG,
    detached: true,
    stdio: "ignore",
    // The base service's tray, asked for (both programs inherit this); clicks on notices NOT.
    env: { ...process.env, HUMANITY_NO_FOCUS: "1", HUMANITY_TRAY: "1", HUMANITY_NOTICE_CLICKS: "" },
    lowImpact: BOOT_PLAN.lowImpact,
    plainLaunch: true,
  });
  l.expectExit(); // a plain launch ends by design: no hand-off hunt
  l.child.unref();
  if (!(await until(() => !!l.exited(), 30000))) throw new Error("a plain launch was still running after 30 s (it should hand the game over and end)");
  if (l.code !== 0) throw new Error(`the plain launch exited ${l.code} (0 means the base service took the game; see game.log for "[Launch]")`);
  if (!(await until(() => rigProcesses().base.length === 1 && rigProcesses().game.length === 1, 30000))) {
    const p = rigProcesses();
    throw new Error(`after the launch: ${p.base.length} base service(s) and ${p.game.length} game(s), expected one of each`);
  }
  return rigProcesses();
}
async function waitFirstFrame(timeoutMs) {
  const ok = await until(() => /\[Boot\] first frame drawn/.test(logText()) || /PANIC/.test(logText()), timeoutMs);
  if (/PANIC/.test(logText())) throw new Error("PANIC in the game (see game.log)");
  return ok;
}
/** `HumanityOS --tray <line>` of the rig's copy, in the rig's sandbox: the base service's answer. */
function trayLine(line) {
  const res = require("child_process").spawnSync(path.join(RIG, PLAT.EXE_NAME), ["--tray", line], {
    cwd: RIG,
    env: { ...process.env, HUMANITY_DATA_DIR: RIG, HUMANITY_NO_FOCUS: "1", HUMANITY_NO_HANDOFF: "1" },
    encoding: "utf8",
    timeout: 60000,
    windowsHide: true,
  });
  const out = (res.stdout || "").trim();
  let json = null;
  try {
    json = JSON.parse(out.split(/\r?\n/).pop());
  } catch {}
  if (res.status !== 0 || !json) throw new Error(`--tray ${line} exited ${res.status}: ${out || (res.error && res.error.message)}`);
  log(`--tray ${line}: icon ${json.icon}, seen ${json.seen}, menu ${JSON.stringify(json.menu)}`);
  return json;
}
const gone = (pid) => !PLAT.listProcesses().some((p) => p.pid === pid);

async function main() {
  setupRig();
  const stamp = new Date().toISOString().replace(/[-:]/g, "").replace(/\..+/, "").replace("T", "-");
  const OUT = path.join(RUNS, stamp);
  fs.mkdirSync(OUT, { recursive: true });
  const run = { kind: RIG_NAME, stamp, exe: EXE, binary: bootRecord(FRESH, path.join(RIG, PLAT.EXE_NAME)), ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}), panics: 0, builtin_data: [], error: null };
  const save = () => fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(run, null, 2));
  /** Keep a log as evidence, and count its panics and built-in data lines. */
  const keep = (from, name, meant = 0) => {
    const text = read(from);
    run.panics += Math.max(0, panics(text) - meant);
    if (from === LOG) run.builtin_data.push(...GL.builtinDataLines(text));
    fs.writeFileSync(path.join(OUT, name), text);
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
    // ── launch 1: running in the background on ──
    log("launch 1: running in the background on");
    seedSettings(true);
    clearDebug();
    let { game: [game], base: [base] } = await plainLaunch();
    if (!(await waitFirstFrame(300000))) throw new Error("the game drew no first frame in 5 min");
    run.first = trayLine("state");
    run.muted = trayLine("mute:1h");
    run.unmuted = trayLine("unmute");
    const enterWorld = async () => {
      const apDone = path.join(DEBUG, "autopilot_done.json");
      if (fs.existsSync(apDone)) fs.unlinkSync(apDone);
      WR.writeRequest(path.join(DEBUG, "autopilot_request.json"), {});
      const ap = await waitFile("autopilot_done.json", 300000);
      if (!ap || ap.ok !== true) throw new Error(`world entry failed: ${JSON.stringify(ap)}`);
      await sleep(3000);
    };
    await enterWorld();
    // The game's close button.
    const closeFrom = logText().length;
    const baseFrom = baseLogText().length;
    WR.writeRequest(path.join(DEBUG, "notice_request.json"), { action: "close" });
    const closed = await until(() => gone(game.pid), 30000);
    run.close = { exited: closed, log: logText().slice(closeFrom) };
    log(`close button: ${closed ? "the game exited by itself" : "STILL RUNNING after 30 s"}`);
    keep(LOG, "game-1.log");
    if (!closed) throw new Error("the game's close button did not end it within 30 s");
    // Emptied now the game has ended: the next game moves game.log aside as it starts, and until then
    // this run's "first frame drawn" would read as the next one's.
    fs.truncateSync(LOG, 0);
    await sleep(STAY_WATCH_MS);
    run.stayed = { base_running: !gone(base.pid), base_log: baseLogText().slice(baseFrom) };
    log(`after the close: the base service ${run.stayed.base_running ? "stayed" : "ENDED"}`);
    if (!run.stayed.base_running) throw new Error("the base service ended although running in the background is on");
    run.after_close = trayLine("state");
    // The tray's Play: the game again.
    const playFrom = baseLogText().length;
    const answer = trayLine("play");
    const started = await until(() => rigProcesses().game.length === 1, 30000);
    game = started ? rigProcesses().game[0] : null;
    const frame = started && (await waitFirstFrame(300000));
    run.play = { answer, game_started: started, first_frame: !!frame, base_log: baseLogText().slice(playFrom) };
    log(`Play: ${started ? `a game started (process ${game.pid})` : "NO GAME STARTED"}, first frame ${!!frame}`);
    if (!started || !frame) throw new Error("the tray's Play did not bring a game to its first frame");
    await sleep(2000);
    // ── The game stops unexpectedly (piece 1e, step 4; the window that says why, 2026-12-31), four ways ──
    // `how` is what the showcase request asks for, or "forced": only this rig's own game, by its process
    // id, which gives exit code 1. The tray's Open the crash log is never clicked here: it would open
    // Notepad on the operator's screen.
    const crash = async (n, how) => {
      const from = baseLogText().length;
      const gameFrom = logText().length;
      try {
        if (how === "forced") PLAT.killTree(game.pid, { force: true, tree: false });
        else WR.writeRequest(path.join(DEBUG, "showcase_request.json"), { stop_badly: how });
      } catch {}
      const exited = await until(() => gone(game.pid), 30000);
      const game_log = logText().slice(gameFrom);
      // A panic that was asked for is no panic of the run's.
      keep(LOG, `game-crash-${n}.log`, how === "panic" ? panics(game_log) : 0);
      // The base service reads this log to say why, so it is emptied only after that.
      await sleep(STAY_WATCH_MS);
      fs.truncateSync(LOG, 0);
      const result = { how, exited, base_running: !gone(base.pid), tray: trayLine("state"), game_log, base_log: baseLogText().slice(from) };
      log(`crash ${n} (${how}): the game ${exited ? "ended" : "STILL RUNNING"}, the base service ${result.base_running ? "stayed" : "ENDED"}`);
      if (!exited || !result.base_running) throw new Error(`after crash ${n} the game ${exited ? "ended" : "still ran"} and the base service ${result.base_running ? "stayed" : "ended"}`);
      return result;
    };
    const startFromTray = async (line) => {
      const from = baseLogText().length;
      const answer = trayLine(line);
      const ok = await until(() => rigProcesses().game.length === 1, 30000);
      game = ok ? rigProcesses().game[0] : null;
      const drawn = ok && (await waitFirstFrame(300000));
      log(`${line}: ${ok ? `a game started (process ${game.pid})` : "NO GAME STARTED"}, first frame ${!!drawn}`);
      if (!ok || !drawn) throw new Error(`the tray's ${line} did not bring a game to its first frame`);
      await sleep(2000);
      return { answer, game_started: ok, first_frame: !!drawn, cmd: String(game.cmd || ""), game_log: logText(), base_log: baseLogText().slice(from) };
    };
    run.crash1 = await crash(1, "panic");
    run.again = await startFromTray("play");
    await enterWorld();
    run.crash2 = await crash(2, "card");
    // Report this crash: the window that says why it stopped, with its Send feedback (hidden: a script's base service).
    const reportFrom = baseLogText().length;
    run.report = { answer: trayLine("crash:report") };
    run.report.opened = await until(() => /why the game stopped: /.test(baseLogText().slice(reportFrom)), 30000);
    run.report.base_log = baseLogText().slice(reportFrom);
    log(`Report this crash: the window that says why ${run.report.opened ? "opened" : "DID NOT OPEN"}`);
    // Start with the simplest settings: the game again, the lowest graphics laid over for this run.
    run.simplest = await startFromTray("play:simplest");
    run.crash3 = await crash(3, "77");
    run.again3 = await startFromTray("play");
    run.crash4 = await crash(4, "forced");
    run.again4 = await startFromTray("play");
    // The tray's Quit: both end, the game saved first.
    const quitGameFrom = logText().length;
    const quitBaseFrom = baseLogText().length;
    try {
      trayLine("quit");
    } catch (e) {
      log(`--tray quit's answer: ${e.message} (the base service may end before it is read)`);
    }
    const gameExited = await until(() => gone(game.pid), 30000);
    const baseExited = await until(() => gone(base.pid), 15000);
    run.quit = { game_exited: gameExited, base_exited: baseExited, game_log: logText().slice(quitGameFrom), base_log: baseLogText().slice(quitBaseFrom) };
    log(`Quit: the game ${gameExited ? "exited" : "STILL RUNNING"}, the base service ${baseExited ? "exited" : "STILL RUNNING"}`);
    keep(LOG, "game-2.log");
    keep(BASE_LOG, "base-1.log");
    save();
    if (!gameExited || !baseExited) killAll();

    // ── launch 2: running in the background off ──
    log("launch 2: running in the background off, then taskkill without /F on the game");
    seedSettings(false);
    clearDebug();
    ({ game: [game], base: [base] } = await plainLaunch());
    if (!(await waitFirstFrame(300000))) throw new Error("the second launch's game drew no first frame in 5 min");
    await sleep(2000);
    const tkFrom = logText().length;
    try {
      PLAT.killTree(game.pid, { force: false, tree: false });
    } catch {}
    const graceful = await until(() => gone(game.pid), 15000);
    run.taskkill = { exited_gracefully: graceful, log: logText().slice(tkFrom) };
    log(`taskkill: ${graceful ? "the game closed by itself" : "it had to be FORCED"}`);
    const ended = await until(() => gone(base.pid), 15000);
    run.ended = { base_exited: ended, base_log: baseLogText() };
    log(`the base service ${ended ? "ended with the game" : "is STILL RUNNING 15 s after the game"}`);
    keep(LOG, "game-3.log");
    keep(BASE_LOG, "base-2.log");
    if (!graceful || !ended) killAll();
  } catch (e) {
    log(`ERROR: ${e.message}`);
    run.error = e.message;
    if (fs.existsSync(LOG)) keep(LOG, "game-at-error.log");
    if (fs.existsSync(BASE_LOG)) keep(BASE_LOG, "base-at-error.log");
    killAll();
  }
  clearTimeout(watchdog);
  save();
  if (OTHER_BUILD) log(otherBuildNotice(OTHER_BUILD));
  // A data file served from the copy built into the exe is not this tree's data: the run fails.
  const builtin = GL.builtinDataRefusal(run.builtin_data);
  if (builtin) for (const l of builtin) log(l);
  const result = printVerdict(run, run.error ? `(the run stopped early: ${run.error}) ` : "");
  log(`evidence: ${path.relative(REPO, OUT)} (manifest.json, the game.log and base.log of each launch)`);
  process.exit(result.ok && !run.error && !builtin ? 0 : 2);
}

main();
