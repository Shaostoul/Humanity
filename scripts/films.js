#!/usr/bin/env node
// films: the ship's flights, filmed in the game (2026-12-26). scripts/films.json holds each flight as a few numbers,
// scripts/lib/film-path.js makes its camera points, the engine's movie mode (src/engine/movie.rs) films them. A
// new part of the ship gets the same flights again, so that one sees it grow.
//
//   node scripts/films.js [--only id,id] [--try] [--exe PATH --allow-other-build "<why>"] [--data DIR] [--out DIR] [--stay]
//
//   --try    four pictures a second and a sheet of one still a second, to judge the way before a film is made
//   --stay   keep the game open and do what .probe-rig/films/ask.json says next ({"only":"id","try":true}), the numbers
//            read afresh each time; {"stop":true}, or ten minutes without a word, ends it
//   --data   the data folder that belongs to the exe (this tree's own if left out). It is COPIED into the rig, because
//            two lines of data/stations/home.ron are changed there and nowhere else:
//              yaw_deg 90       the ship flies bow first, so Earth lies beside it and the Sun can shine on its bow
//              reach_radii 1    the camera is let go of the ship's own turning frame at 5 km, not at 730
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
const { runFreshGate, requireBootCopy } = require("./lib/src-fingerprint.js");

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
  for (const [from, to] of [[/^(\s*)yaw_deg: 0\.0,/m, "$1yaw_deg: 90.0,"], [/^(\s*)reach_radii: [\d.]+,/m, "$1reach_radii: 1.0,"], [/^(\s*)min_reach_m: [\d.]+,/m, "$1min_reach_m: 0.0,"]]) {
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
  for (const f of fs.readdirSync(DEBUG)) if (/\.(png|mp4|json)$/.test(f)) fs.unlinkSync(path.join(DEBUG, f));
  if (fs.existsSync(LOG)) fs.truncateSync(LOG, 0);
  const his = G.readConfig(G.operatorConfigPath()), cfg = G.rigConfigPath(RIG), own = G.readConfig(cfg);
  if (his.ok) {
    fs.mkdirSync(path.dirname(cfg), { recursive: true });
    fs.writeFileSync(cfg, JSON.stringify({ ...G.mirrorOperatorGraphics(own.ok ? own.cfg : {}, his.cfg).next, sky_constellations: false }, null, 2));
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

/** The angle of the ship's place round Earth in the world's axes. Far off the ship, a look along its axis is handed over
 *  in those axes: read it back. */
async function radialNow() {
  const d = await ask("camera", { station: "home", pose: `-60000,2321,27.5,${Math.PI / 2},0` }, 60000);
  if (d.station_ride !== false) throw new Error(`the camera still rides with the ship: ${JSON.stringify(d).slice(0, 300)}`);
  const [yaw, pitch] = d.yaw_pitch;
  if (Math.abs(pitch) > 0.02) throw new Error(`the ship's axis is not level in the world (pitch ${pitch})`);
  log(`off the ship at ${d.position.map((v) => Math.round(v)).join(", ")}, the axis looks along yaw ${yaw.toFixed(4)}`);
  return Math.PI - yaw;
}

async function film(f, tryOut) {
  delete require.cache[require.resolve("./lib/film-path.js")];
  const FP = require("./lib/film-path.js"), away = f.kind === "golden_spiral";
  log(`${f.id}: ${f.title}`);
  req("showcase", { wind: "auto", anim_clock: "auto", time_scale: "0", clouds: "1", cloud_cover: "0.35", weather: "clear", hud: "0", fov: String(f.fov), ...(f.showcase || {}) });
  await ask("camera", { station: "home", pose: "17,20,20,1.5708,-0.4", time: (((f.hour + 8.15) % 24) + 24) % 24 }, 60000);
  await sleep(6000);
  const radial = away ? await radialNow() : 0;
  const keys = FP.points(f, { radial });
  if (!away) { await ask("camera", { station: "home", pose: keys[0].slice(1).join(",") }, 60000); await sleep(8000); }
  const fps = tryOut ? 4 : 60, file = `debug/${f.id}${tryOut ? "-try" : ""}.mp4`;
  if (!tryOut) req("showcase", { time_scale: f.time_scale || "0" });
  fs.rmSync(path.join(DEBUG, "record_done.json"), { force: true });
  req("record", { fps, seconds: f.seconds, warmup_s: tryOut ? 6 : 2.5, out: file, hide_hud: true, anim_speed: 1, path: keys });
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
    ff(["-i", src, "-vf", `select='not(mod(n,4))',${shape},scale=480:270:flags=lanczos,tile=4x6`, "-frames:v", "1", "-q:v", "3", path.join(OUT, `${f.id}-try.jpg`)]);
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
  const kill = () => { if (!game) return; game.expectExit(); if (!game.exited() && game.pid) spawnSync("taskkill", ["/PID", String(game.pid), "/T", "/F"], { stdio: "ignore" }); PLAT.killByExe(exe); game = null; };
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
  kill();
  log("the game is closed");
  process.exit(failed ? 2 : 0);
}
main();
