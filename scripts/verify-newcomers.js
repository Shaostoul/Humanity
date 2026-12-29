#!/usr/bin/env node
// WHAT SOMEBODY BRAND NEW MEETS on a server whose homes are closed (operator, 2026-12-27: "Our main focus is getting
// the mmo test without home claiming up and running"). Every other rig opens the homes on its relay
// (lib/throwaway-relay.js `openHomes`), so nobody had ever tried this one: the real game as a new identity, a
// throwaway relay on this computer with data/server/homes.ron as it ships, and a few scripted people who came first.
// Judged by lib/newcomers-judge.js from what the running game reports: a guest, told why, apart from everybody, told
// nothing of a home they do not have, given first steps they can do. Two pictures to LOOK at: the arrival, Your home.
//
//   node scripts/verify-newcomers.js [--exe PATH] [--allow-other-build "<reason>"] [--people N]
//   node scripts/verify-newcomers.js --dry-verdict <manifest.json>   re-judge without booting
// Exit 0 = every check passed, 1 = refused before booting, 2 = a check failed or the run broke.
// Evidence: .probe-rig/newcomers/runs/<stamp>/. The lib tests hold the same without a boot
// (src/relay/features.rs `newcomers_arrive_apart_while_homes_are_closed`, src/engine/world_hold_tests.rs).

"use strict";

const fs = require("fs");
const path = require("path");
const { spawn } = require("child_process");
const PLAT = require("./lib/platform.js");
const MG = require("./lib/machine-guard.js");
const RN = require("./lib/rig-needs.js");
const DXC = require("./lib/dxc-dlls.js");
const GL = require("./lib/game-launch.js");
const WR = require("./lib/write-request.js");
const RID = require("./lib/rig-identity.js");
const TR = require("./lib/throwaway-relay.js");
const NJ = require("./lib/newcomers-judge.js");
const { copyExeIntoRig } = require("./lib/rig-exe-copy.js");
const { runFreshGate, requireBootCopy } = require("./lib/src-fingerprint.js");

const NAME = "verify-newcomers";
const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const PEOPLE = Math.max(1, Math.min(8, Number(opt("--people", "3")) || 3));
const RIG = path.join(REPO, ".probe-rig", "newcomers");
const RIG_EXE = path.join(RIG, PLAT.EXE_NAME);
const DEBUG = path.join(RIG, "debug");
const LOG = path.join(RIG, "logs", "game.log");
const t0 = Date.now();
const log = (s) => console.log(`[${((Date.now() - t0) / 1000).toFixed(0)}s] ${s}`);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function verdict(run) {
  const checks = NJ.judge(run, NJ.treeData(REPO));
  for (const c of checks) console.log(`  ${c.ok ? "ok  " : "FAIL"} ${c.name}: ${c.detail}`);
  const bad = checks.filter((c) => !c.ok).length;
  console.log(bad ? `${NAME}: ${bad} of ${checks.length} checks FAILED` : `${NAME}: all ${checks.length} checks passed`);
  return bad ? 2 : 0;
}

const DRY = opt("--dry-verdict", null);
if (DRY) {
  console.log("DRY VERDICT (nothing was booted)");
  process.exit(verdict(JSON.parse(fs.readFileSync(DRY, "utf8"))));
}

const refuse = (why) => {
  console.error(`${NAME}: REFUSED - ${why} Nothing was booted.`);
  process.exit(1);
};
const plan = RN.planOrRefuse("verify-newcomers", { log });
if (MG.blockingInstances(plan.own).length) refuse("another HumanityOS is running (one at a time on this computer).");
RN.waitForOperator(plan, { exe: RIG_EXE, log });
const fresh = runFreshGate(EXE, args);
if (fresh.status !== 0) refuse("see the freshness failure above.");

const kids = [];
let relay = null;
let game = null;
async function stopAll() {
  if (game) {
    game.expectExit(); // our own stop
    PLAT.killTree(game.child.pid, { force: true });
    game = null;
  }
  for (const k of kids.splice(0)) k.kill();
  if (relay) await relay.stop();
  relay = null;
}

/// One request to the game's dev door and its answer, or null after `ms`.
async function ask(what, body, ms = 20000) {
  const done = path.join(DEBUG, `${what}_done.json`);
  fs.rmSync(done, { force: true });
  WR.writeRequest(path.join(DEBUG, `${what}_request.json`), body);
  for (const t = Date.now(); Date.now() - t < ms; await sleep(250)) {
    try {
      return JSON.parse(fs.readFileSync(done, "utf8"));
    } catch {}
  }
  return null;
}

function setUpRig() {
  for (const d of [DEBUG, path.dirname(LOG)]) fs.mkdirSync(d, { recursive: true });
  fs.writeFileSync(path.join(RIG, "portable.txt"), `${NAME} rig\n`);
  fs.writeFileSync(path.join(RIG, "no_focus.txt"), "engine marker: boot background, never steal focus.\n");
  for (const d of ["data", "assets"]) {
    if (!fs.existsSync(path.join(RIG, d))) fs.symlinkSync(path.join(REPO, d), path.join(RIG, d), "junction");
  }
  copyExeIntoRig(EXE, RIG_EXE, { stop: () => PLAT.killByExe(RIG_EXE), log });
  requireBootCopy(RIG_EXE, fresh, NAME);
  RID.forgetIdentity(RIG); // somebody brand new
  DXC.copyDxcDlls({ exe: EXE, repo: REPO, dest: RIG, log });
  fs.rmSync(LOG, { force: true });
}

async function run() {
  setUpRig();
  const out = path.join(RIG, "runs", new Date().toISOString().replace(/[:.]/g, "-"));
  fs.mkdirSync(out, { recursive: true });
  relay = await TR.startRelay({
    sourceExe: EXE,
    expectSha256: fresh.result && fresh.result.exe_sha256,
    prefix: "newcomers-relay-",
    config: { server_name: "Newcomers test" },
    homesAsShipped: true,
  });
  const shipped = fs.readFileSync(path.join(relay.dir, "data", "server", "homes.ron"), "utf8");
  const homes = Object.fromEntries(["open", "map"].map((k) => [k, new RegExp(`^\\s*${k}: true`, "m").test(shipped)]));
  for (let k = 1; k <= PEOPLE; k++) {
    const walker = ["--server", relay.url, "--name", `Walker${k}`, "--seed", `newcomers-${k}`, "--path", "still", "--seconds", "900"];
    kids.push(spawn(process.execPath, [path.join(__dirname, "second-player.js"), ...walker], { cwd: REPO, stdio: "ignore" }));
    await sleep(1500);
  }
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.toUpperCase().startsWith("HUMANITY_")));
  game = GL.spawnGame(RIG_EXE, [], { fresh, rigName: "verify-newcomers", lowImpact: plan.lowImpact, log, cwd: RIG, detached: true, stdio: "ignore", env, gameplay: { server_url: relay.httpUrl } });
  const said = () => (fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "");
  for (const t = Date.now(); !/Cloud noise volumes generated|first frame drawn/.test(said()); await sleep(1000)) {
    if (/PANIC/.test(said()) || Date.now() - t > 180000) throw new Error("the game never started (logs/game.log)");
  }
  await ask("autopilot", { server_url: relay.httpUrl, user_name: "Newcomer", character_name: "Newcomer" }, 300000);
  const notices = new Set();
  const look = async (seconds) => {
    const p = await ask("remote_players", { seconds });
    for (const n of (p && p.notices) || []) notices.add(n);
    return p;
  };
  let probe = null;
  for (const t = Date.now(); Date.now() - t < 180000 && !(probe && probe.world_loaded && probe.game_joined && probe.welcomed); await sleep(500)) {
    probe = await look(0);
  }
  log(`welcomed: ${JSON.stringify(probe && { welcome: probe.last_welcome, at: probe.camera_end && probe.camera_end.pos })}`);
  const picture = async (name) => {
    const s = await ask("screenshot", { note: name }, 40000);
    if (s && s.path) fs.copyFileSync(path.resolve(RIG, s.path), path.join(out, `${name}.png`));
  };
  await picture("arrived");
  // What a home says on its own comes within its first half minute: every notice of it is kept.
  for (const t = Date.now(); Date.now() - t < 40000; await sleep(1500)) probe = (await look(0.5)) || probe;
  await ask("showcase", { page: "homes" });
  await sleep(1500);
  await picture("your-home");
  // Data read from the program's built-in copy is not this tree's data: the run judged something else.
  const builtin = [...GL.builtinDataLines(said()), ...GL.builtinDataLines(relay.logText()).map((l) => `relay: ${l}`)];
  if (builtin.length) throw new Error(`built-in data was used: ${builtin.slice(0, 3).join("; ")}`);
  const record = {
    ...(fresh.other_build ? { other_build: fresh.other_build } : {}),
    homes,
    others: PEOPLE,
    notices: [...notices],
    probe: probe && { ...probe, frames: (probe.frames || []).slice(-1) },
    panics: said().split("\n").filter((l) => l.includes("PANIC")),
  };
  fs.writeFileSync(path.join(out, "manifest.json"), JSON.stringify(record, null, 1));
  fs.copyFileSync(LOG, path.join(out, "game.log"));
  fs.writeFileSync(path.join(out, "relay.log"), relay.logText());
  log(`evidence: ${out}`);
  return verdict(record);
}

for (const s of ["SIGINT", "SIGTERM"]) process.on(s, () => stopAll().then(() => process.exit(2)));
run()
  .catch((e) => {
    console.error(`${NAME}: the run broke: ${e.message}`);
    return 2;
  })
  .then((code) => stopAll().then(() => process.exit(code)));
