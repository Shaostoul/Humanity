#!/usr/bin/env node
// films: the ship's camera flights, filmed in the game (2026-12-26). The flights themselves are data/cinema/, flown by the
// engine (src/engine/flights.rs); scripts/films.json says which are filmed here and in what light. A new part of the ship gets
// the same flights again, so that one sees it grow. The Dev page's "Films of the ship" does the same with a click.
//
//   node scripts/films.js [--only id,id] [--try] [--exe PATH --allow-other-build "<why>"] [--data DIR] [--out DIR] [--stay]
//
//   --try    four pictures a second and a sheet of one still a second, to judge the way before a film is made
//   --stay   keep the game open and do what .probe-rig/films/ask.json says next ({"only":"id","try":true}), the numbers
//            read afresh each time; {"stop":true}, or ten minutes without a word, ends it
//   --data   the data folder that belongs to the exe (this tree's own if left out). It is COPIED into the rig, because one
//            line of data/stations/home.ron is changed there and nowhere else: yaw_deg 90, so that the ship flies bow first,
//            the Earth lies beside it and the Sun can shine on its bow
//
// ONE GPU (CLAUDE.md): refuses while a game runs. The game starts in the background, silent, in its own sandbox, and
// cannot outlive this script (make-clips.js launchGame's reasons: not detached, and killed on every way out).

const fs = require("fs");
const path = require("path");
const os = require("os");
const { spawnSync } = require("child_process");
const PLAT = require("./lib/platform.js");
const MG = require("./lib/machine-guard.js");
const RN = require("./lib/rig-needs.js");
const DXC = require("./lib/dxc-dlls.js");
const GL = require("./lib/game-launch.js");
const WR = require("./lib/write-request.js");
const G = require("./rig-graphics.js");
const MC = require("./make-clips.js");
const { runFreshGate, requireBootCopy, otherBuildNotice } = require("./lib/src-fingerprint.js");

const REPO = path.resolve(__dirname, "..");
const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 && argv[i + 1] ? argv[i + 1] : d; };
const EXE = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const DATA = path.resolve(opt("--data", path.join(REPO, "data")));
const ASSETS = path.join(path.dirname(DATA), "assets");
const OUT = path.resolve(opt("--out", path.join(os.homedir(), "Videos", "HumanityOS films")));
const RIG = path.join(REPO, ".probe-rig", "films"), DEBUG = path.join(RIG, "debug"), LOG = path.join(RIG, "logs", "game.log"), ASK = path.join(RIG, "ask.json");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const t00 = Date.now(), log = (m) => console.log(`[films ${((Date.now() - t00) / 1000).toFixed(0)} s] ${m}`);
const die = (m) => { console.error(`REFUSED: ${m}`); process.exit(1); };
let FFMPEG = null, game = null;

// ---- the sandbox
function setup(fresh) {
  for (const d of [DEBUG, path.dirname(LOG)]) fs.mkdirSync(d, { recursive: true });
  fs.writeFileSync(path.join(RIG, "portable.txt"), "films rig\n");
  fs.writeFileSync(path.join(RIG, "no_focus.txt"), "engine marker: boot in the background\n");
  if (process.platform === "win32") {
    const r = spawnSync("robocopy", [DATA, path.join(RIG, "data"), "/MIR", "/NFL", "/NDL", "/NJH", "/NJS", "/NP"], { stdio: "ignore" });
    if (r.status >= 8) die(`the data folder could not be copied (robocopy ${r.status})`);
  } else fs.cpSync(DATA, path.join(RIG, "data"), { recursive: true });
  const at = path.join(RIG, "data", "stations", "home.ron");
  let v = fs.readFileSync(at, "utf8");
  for (const [from, to] of [[/^(\s*)yaw_deg: 0\.0,/m, "$1yaw_deg: 90.0,"]]) {
    if (!from.test(v)) die(`data/stations/home.ron no longer has ${from}`);
    v = v.replace(from, to);
  }
  fs.writeFileSync(at, v);
  const link = path.join(RIG, "assets");
  if (!fs.existsSync(link) || fs.realpathSync(link).toLowerCase() !== fs.realpathSync(ASSETS).toLowerCase()) {
    try { fs.unlinkSync(link); } catch {}
    fs.symlinkSync(ASSETS, link, "junction");
  }
  // The game prefers a data folder with a Cargo.toml beside it (src/lib.rs find_data_dir), which is this checkout's own
  // and not the copy made above. An exe from another tree could not read it and stood in the menu for ever.
  fs.writeFileSync(path.join(RIG, "Cargo.toml"), "# Only a mark: the data folder beside it is the one to read (scripts/films.js).\n");
  const exe = path.join(RIG, PLAT.EXE_NAME);
  PLAT.killByExe(exe);
  fs.copyFileSync(EXE, exe);
  requireBootCopy(exe, fresh, "films");
  DXC.copyDxcDlls({ exe: EXE, repo: REPO, dest: RIG, log });
  for (const f of fs.readdirSync(DEBUG)) if (/\.(png|mp4|json)$/.test(f) || WR.isRequestLeftover(f)) fs.unlinkSync(path.join(DEBUG, f));
  if (fs.existsSync(LOG)) fs.truncateSync(LOG, 0);
  const his = G.readConfig(G.operatorConfigPath()), cfg = G.rigConfigPath(RIG), own = G.readConfig(cfg);
  if (his.ok) {
    fs.mkdirSync(path.dirname(cfg), { recursive: true });
    fs.writeFileSync(cfg, JSON.stringify({ ...G.mirrorOperatorGraphics(own.ok ? own.cfg : {}, his.cfg).next, sky_constellations: false, sky_orbit_mode: "off", graphics_best: true }, null, 2)); // films are shot on "Everything at its best" (operator, 2026-12-27)
  }
  return exe;
}

// ---- talking to the game
const req = (n, b) => WR.writeRequest(path.join(DEBUG, `${n}_request.json`), b);
const text = () => (fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "");
function alive() {
  if (/PANIC/.test(text())) throw new Error(`the game panicked, see ${LOG}`);
  if (game && game.exited()) throw new Error(`${game.describe()}, see ${LOG}`);
}
async function until(what, ms, f) {
  for (const t0 = Date.now(); Date.now() - t0 < ms; await sleep(250)) { alive(); const v = f(); if (v) return v; }
  throw new Error(`${what}: no answer in ${Math.round(ms / 1000)} s`);
}
const answer = (n, ms) => until(n, ms, () => { try { return JSON.parse(fs.readFileSync(path.join(DEBUG, `${n}_done.json`), "utf8")); } catch { return null; } });
async function ask(n, body, ms) {
  fs.rmSync(path.join(DEBUG, `${n}_done.json`), { force: true });
  req(n, body);
  const d = await answer(n, ms);
  if (d.ok === false) throw new Error(`${n}: ${JSON.stringify(d)}`);
  return d;
}

async function film(f, tryOut) {
  log(f.id);
  req("showcase", { wind: "auto", anim_clock: "auto", time_scale: "0", clouds: "1", cloud_quality: "ultra", cloud_res: "1", cloud_cover: "0.35", weather: "clear", hud: "0", ...(f.showcase || {}) });
  await ask("camera", { station: "home", pose: "17,20,20,1.5708,-0.4", time: (((f.hour + 8.15) % 24) + 24) % 24 }, 60000);
  await sleep(6000);
  const fps = tryOut ? 4 : 60, file = `debug/${f.id}${tryOut ? "-try" : ""}.mp4`;
  if (!tryOut) req("showcase", { time_scale: f.time_scale || "0" });
  fs.rmSync(path.join(DEBUG, "record_done.json"), { force: true });
  // The first picture's place is where the warm-up waits, so what streams in there is there.
  req("record", { fps, warmup_s: 8, out: file, hide_hud: true, anim_speed: 1, flight: f.id });
  const d = await answer("record", 1500000);
  if (d.ok !== true) throw new Error(`${f.id}: ${JSON.stringify(d)}`);
  log(`${f.id}: ${d.frames} pictures of ${d.size.join(" x ")} in ${Math.round(d.wall_s)} s`);
  fs.mkdirSync(OUT, { recursive: true });
  const src = path.join(RIG, file), ff = (a) => { const r = spawnSync(FFMPEG, ["-hide_banner", "-loglevel", "error", "-y", ...a], { encoding: "utf8" }); if (r.status) throw new Error(r.stderr); };
  const shape = "crop='trunc(min(iw,ih*16/9)/2)*2':'trunc(min(ih,iw*9/16)/2)*2'";
  if (tryOut) {
    const out = path.join(OUT, `${f.id}-try`);
    fs.rmSync(out, { recursive: true, force: true });
    fs.mkdirSync(out, { recursive: true });
    ff(["-i", src, "-vf", `select='not(mod(n,4))',${shape},scale=960:540:flags=lanczos`, "-fps_mode", "vfr", "-q:v", "3", path.join(out, "%02d.jpg")]);
    ff(["-i", src, "-vf", `select='not(mod(n,4))',${shape},scale=480:270:flags=lanczos,tile=4x8`, "-frames:v", "1", "-q:v", "3", path.join(OUT, `${f.id}-try.jpg`)]);
  } else {
    const tags = MC.BT709_TAGS, stamp = "setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv";
    ff(["-i", src, "-vf", `${shape},scale=1920:1080:flags=lanczos:in_color_matrix=bt709:out_color_matrix=bt709,format=yuv420p,${stamp}`, "-c:v", "libx264", "-preset", "slow", "-crf", "17", ...tags, "-movflags", "+faststart", "-an", path.join(OUT, `${f.id}.mp4`)]);
  }
  log(`${f.id}: written to ${OUT}`);
}

async function main() {
  const running = MG.listInstances();
  if (running.length) die(`a game is running (pid ${running.map((p) => p.pid).join(", ")}). One at a time.`);
  const plan = RN.planOrRefuse("films");
  RN.waitForOperator(plan, { exe: path.join(RIG, PLAT.EXE_NAME) });
  if (!fs.existsSync(EXE)) die(`no exe at ${EXE}`);
  const fresh = runFreshGate(EXE, argv);
  if (fresh.status !== 0) die("the exe is not this tree's build (say why with --allow-other-build)");
  FFMPEG = MC.findFfmpeg();
  if (!FFMPEG) die("no ffmpeg");
  const exe = setup(fresh);
  if (argv.includes("--setup-only")) return log("the sandbox is ready; nothing was started");
  game = GL.spawnGame(exe, [], { fresh, rigName: "films", log, cwd: RIG, stdio: "ignore", env: { ...process.env, HUMANITY_NO_FOCUS: "1" } });
  const kill = () => { if (!game) return; game.expectExit(); if (!game.exited() && game.pid) PLAT.killTree(game.pid); PLAT.killByExe(exe); game = null; };
  for (const s of ["SIGINT", "SIGBREAK", "SIGHUP", "SIGTERM"]) process.on(s, () => { kill(); process.exit(130); });
  let failed = 0;
  try {
    await until("the start", 240000, () => /Cloud noise volumes generated|\[Boot\] first frame drawn/.test(text()));
    log("in the menu");
    await ask("autopilot", {}, 240000);
    log("in the world");
    // The notices of the first minute (hungry crops, first steps) are drawn over a film too: `hide_hud` does not hide them.
    await sleep(45000);
    const run = async (only, tryOut) => {
      const list = JSON.parse(fs.readFileSync(path.join(__dirname, "films.json"), "utf8")).films.filter((f) => !only || only.split(",").includes(f.id));
      for (const f of list) try { await film(f, tryOut); } catch (e) { failed++; log(`FAILED ${f.id}: ${e.message}`); alive(); }
      log("DONE");
    };
    await run(opt("--only", null), argv.includes("--try"));
    fs.rmSync(ASK, { force: true });
    for (let t0 = Date.now(); argv.includes("--stay") && Date.now() - t0 < 600000; await sleep(500)) {
      alive();
      if (!fs.existsSync(ASK)) continue;
      const a = JSON.parse(fs.readFileSync(ASK, "utf8"));
      fs.rmSync(ASK, { force: true });
      if (a.stop) break;
      if (a.request) { try { log(JSON.stringify(await ask(a.request, a.body || {}, 60000)).slice(0, 1500)); } catch (e) { log(e.message); } } else await run(a.only, !!a.try);
      t0 = Date.now();
    }
  } catch (e) { failed++; log(`ERROR: ${e.message}`); }
  // A data file served from the copy built into the exe is not this tree's data: such a film is not of this tree.
  const builtin = GL.builtinDataRefusal(GL.builtinDataLines(text()));
  if (builtin) { failed++; log(builtin); }
  if (fresh.other_build) log(otherBuildNotice(fresh.other_build));
  kill();
  log("the game is closed");
  process.exit(failed ? 2 : 0);
}
main();
