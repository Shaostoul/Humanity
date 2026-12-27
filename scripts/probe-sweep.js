#!/usr/bin/env node
// Probe sweep: boot the release exe headless-ish in a portable rig, drive it
// through the canonical vantages in tests/visual/vantages.json, and capture
// one screenshot + the live fps at each. Foundation for BOTH the perf sweep
// (deterministic, `just perf-sweep`) and the visual-regression workflow
// (.claude/workflows/visual-sweep.md, which judges the screenshots).
//
// Everything the loop learned the hard way is baked in: kill ONLY by the pid
// we spawned, portable.txt so autopilot won't refuse (it guards the real
// identity), autopilot BEFORE any camera request (else "3D world not loaded"),
// clear done-files before each request, read the monotonic screenshot path
// back out of screenshot_done.json, and stage the DXC dlls for a ~5 s boot.
//
// Usage:
//   node scripts/probe-sweep.js [--rig DIR] [--exe PATH] [--out DIR]
//                               [--only id1,id2] [--keep-open] [--no-refresh]
//                               [--width PX] [--shipped-assets] [--wait-builds]
//                               [--wait-min N]
//                               [--operator-config [--operator-config-path F]]
//                               [--allow-other-build "<reason>"] [--vantages FILE]
//
// THE BINARY (BUG-133): before anything else, the exe goes through the
//   freshness gate (scripts/check-fresh-exe.js, via runFreshGate): it must be
//   this tree's build, by the source stamp compiled into it. An archive
//   (v*_HumanityOS.exe) or another worktree's exe is refused unless
//   --allow-other-build "<why>" says the run is about that other build on
//   purpose (an A/B, a red check, an environment control); the gate says so
//   loudly and the manifest records it as other_build. After the exe is copied
//   into the rig, the copy must be byte-identical to what the gate judged
//   (requireBootCopy), and the game is started through lib/game-launch.js
//   spawnGame, which checks that copy again right before it spawns, sets
//   HUMANITY_NO_HANDOFF=1 so it cannot hand itself to a newer
//   v*_HumanityOS.exe (src/program.rs), and, should an older build do it anyway,
//   stops the handed-off process and reports it. When the pre-boot machine wait
//   actually waited, the gate runs again after it: what we waited for may have
//   been a build of this very exe, which would otherwise fail the copy check.
//   A run whose game.log says a data file was served from the copy built into
//   the exe (a tree file missing or not parsing) is refused: BUILT-IN DATA.
//
// Before booting the sweep waits for other HumanityOS instances (the one-GPU
//   rule), the operator's own programs, another rig's boot lock and free
//   physical memory (lib/machine-guard.js, 2026-10-23), NOT for builds: in a
//   shared checkout somebody is nearly always compiling, and what a boot needs
//   from a build is memory. Captures beside a build are still marked
//   contaminated, so no timing from such a run is ever graded as a reading.
// --wait-builds: wait for builds to finish too. For a sweep whose numbers are
//   the point (`just perf-sweep` passes it): a frame time measures the whole
//   machine. (Until 2026-10-23 that was the default and --game-only turned it
//   off.)
// --wait-min N (default 60, lib/machine-guard.js WAIT_MIN_DEFAULT): how long
//   that pre-boot wait lasts. It ends by taking the machine-wide boot lock
//   (lib/boot-lock.js: another rig's held lock counts as a busy machine, so
//   rigs woken by the same build ending never boot together). If the machine
//   never goes quiet the sweep REFUSES, exit 1, "REFUSED: the machine never
//   went quiet in N min; nothing was booted" (it used to boot anyway, beside
//   whatever was still up).
// Defaults: rig = .probe-rig, exe = target/release/HumanityOS.exe,
//           out = .probe-rig/sweeps/<timestamp>/, width = 2560
// Writes <out>/manifest.json  [{id, desc, screenshot, fps, frame_ms, expect,
//   regressions, perf_floor_fps, capture_w, capture_h, ok, error}]  and copies
//   each PNG into <out>.
//
// --operator-config: mirror the operator's LIVE graphics settings into the rig
//   before boot (%APPDATA%\HumanityOS\config.json - the same file
//   AppConfig::config_path() resolves for their install). Only visual settings
//   are copied: never identity, vault, keys, server, window/focus, or frame
//   caps, so the rig stays a portable autopilot sandbox. Fails loudly if that
//   config is missing or predates the graphics settings - it never silently
//   falls back to rig defaults while claiming to be the operator.
//
//   Every sweep records what it ran at, mirrored or not: manifest.graphics is
//   the settings the run actually used, manifest.graphics_source says where
//   they came from, and a default (non-mirrored) run also records
//   manifest.graphics_vs_operator plus prints the gap. This exists because on
//   2026-08-02 an SSAO A/B on the rig returned "nothing here, +-3% noise" for a
//   bug that separates by 6.6-9.5% at the operator's settings: the rig differed
//   on ssao_strength, veg_density, fog_density, render_distance,
//   tree_model_distance and godray_intensity, and nothing in the output said
//   so. See scripts/rig-graphics.js.
//
// --width PX (default 2560): the capture width this sweep is ALLOWED to
//   produce. Any vantage whose PNG comes back at another width is marked
//   ok:false with a loud line, because a resolution-dependent gate read at the
//   wrong width is not a baseline, it is a number that looks like one. Pass
//   --width 0 to disable the check (e.g. deliberately sweeping a small window).
//
// --shipped-assets: run against what a RELEASE BUNDLE actually contains.
//   .github/workflows/build-desktop.yml copies data/ + assets/icons/ +
//   assets/shaders/ and nothing else, so assets/models/ (62 photoscans) and
//   assets/textures/ never reach a player. The normal rig junctions the whole
//   repo assets/, so no ordinary sweep can see a shipped build's vegetation at
//   all. See setupRig() for why this rig must live OUTSIDE the repo.
//
// Exit 0 if every vantage captured at the expected width; exit 2 if any
// vantage failed to capture, came back at the wrong width, or (in
// --shipped-assets mode) the log proves the run was not actually testing a
// shipped build. The visual/perf layers still read the manifest either way.
// Exit 1 = refused before booting (the freshness gate, a machine that never
// went quiet, a rig that could not start the game): nothing was judged.

const fs = require("fs");
const path = require("path");
const PLAT = require("./lib/platform.js");
const { spawn, execSync } = require("child_process");
const G = require("./rig-graphics.js");
// ONE MACHINE, for the whole sweep. See scripts/lib/machine-guard.js: the
// launch-only check let another builder's instance arrive mid-sweep and inflate
// one gpu.celestial reading by 9 ms, and it never looked at builds at all - a
// concurrent cargo/rustc read 6.6 fps at the limb against a 15 ms GPU sum
// (both 2026-09-18). Neither failure looked like a failure; both produced a
// number.
const MG = require("./lib/machine-guard.js");
// What this rig needs from the machine (2026-10-22, lib/rig-needs.js). A sweep judges the picture
// and times frames: while one of the operator's GPU-heavy programs runs it WAITS for it, and it
// refuses low impact (--low-impact, or an inherited HUMANITY_LOW_IMPACT). --boot-check is the one
// exception: verify-runtime runs the sweep as a boot-and-enter check, whose verdict is behaviour
// (captures taken, none compared), under verify-runtime's own entry: beside his program it boots in
// low impact and does not wait.
const RN = require("./lib/rig-needs.js");
// The one shared lookup for the DXC shader compiler dlls (see setupRig).
const DXC = require("./lib/dxc-dlls.js");
const { copyExeIntoRig } = require("./lib/rig-exe-copy.js");
// Did a {"station":"home",...} park land where it asked, in the home's own
// coordinates (BUG-132)? Before this check a station vantage was "ok"
// whatever it captured, including empty space.
const SP = require("./lib/station-park-check.js");
// The play journal (docs/design/play-journal.md, rung 4): each vantage's mark, and what the game
// recorded since it when the vantage fails.
const PJ = require("./lib/play-journal.js");
// The sticky showcase pins released before every vantage (shared with probe-hot-ab.js).
const { DIAG_RESETS, holdsStickyPin, stickyResets } = require("./lib/showcase-pins.js");
// The freshness gate and the boot-copy check (BUG-133), through their one
// runner so --allow-other-build reaches the gate and comes back as a record.
const { runFreshGate, requireBootCopy, bootRecord, otherBuildNotice } = require("./lib/src-fingerprint.js");
// Starting the game, and what a game.log must not say (BUG-133).
const GL = require("./lib/game-launch.js");
const BL = require("./lib/boot-ledger.js");
const WSt = require("./lib/window-state.js");
/** What the game's window reported once the world was up (filled after world entry; the manifest's `window`). */
const windowCheck = {};
// The rig's gameplay settings (the Dev mode, the default home every launch): spawnGame pins
// them; the sweep pins them first too, so its settings record says what the game runs with.
const RG = require("./lib/rig-gameplay.js");

const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, def) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const flag = (name) => args.includes(name);

// --shipped-assets MUST run from a rig OUTSIDE the repo. Measured 2026-08-02:
// two attempts at .probe-rig-ship* inside C:\Humanity, each with an assets/
// holding only icons+shaders junctions, STILL loaded all 62 photoscans.
// find_data_dir (src/lib.rs:194) walks up six parents from the exe, so it finds
// C:\Humanity\data, and that candidate wins the "repo data dir" first
// preference (its parent holds Cargo.toml). AssetManager::resolve_model_path
// (src/assets/mod.rs:149) then falls back to the data dir's PARENT -- the repo
// root -- and assets/models/ is silently re-attached. Outside the repo the
// walk-up finds nothing, so the rig's own data/ wins and the models genuinely
// go missing. %LOCALAPPDATA% is used because it is guaranteed writable, on the
// same volume as the repo (so the per-entry hard links below work), and has no
// data/ directory anywhere up its parent chain.
const SHIPPED_ASSETS = flag("--shipped-assets");
// --wait-min N: how long the pre-boot wait for the machine lasts before the
// sweep refuses (lib/machine-guard.js WAIT_MIN_DEFAULT, 60). verify-runtime
// passes its own.
const WAIT_MIN = Number(opt("--wait-min", String(MG.WAIT_MIN_DEFAULT)));
if (!(WAIT_MIN > 0)) {
  console.error(`probe-sweep: REFUSED - --wait-min must be a number of minutes above 0, got "${opt("--wait-min", "")}". Nothing was booted.`);
  process.exit(1);
}
const WAIT_MS = WAIT_MIN * 60 * 1000;
const DEFAULT_RIG = SHIPPED_ASSETS
  ? path.join(process.env.LOCALAPPDATA || require("os").tmpdir(), "HumanityOS-probe-rig-shipped")
  : path.join(REPO, ".probe-rig");
const RIG = path.resolve(opt("--rig", DEFAULT_RIG));
const EXE_SRC = path.resolve(opt("--exe", PLAT.builtExe(REPO)));
const ONLY = opt("--only", "").split(",").map((s) => s.trim()).filter(Boolean);
// --vantages FILE: read the vantage list from another file of the same shape
// ({"vantages": [...]}) instead of tests/visual/vantages.json. For one-off
// experiments (BUG-156's long-settle and walk-in variants) that should not
// become canonical vantages.
const VANTAGES_FILE = path.resolve(opt("--vantages", path.join(REPO, "tests", "visual", "vantages.json")));
// The ground_probe vantage check (BUG-156): where the near trees and the eye
// stand against the ground drawn under them, judged from the game's readout.
const TG = require("./lib/tree-ground-check.js");
// The shore_probe vantage check (whole-Earth maps rung 1): the drawn ground along a transect
// across a coast, judged against the coastline data and the raw land layer.
const SP2 = require("./lib/shore-probe-check.js");
// The bed_probe vantage check (whole-Earth maps, the rung between 2 and 3): a road's cross-section
// or a building's footing, judged against the mesher's own rules.
const BP2 = require("./lib/bed-probe-check.js");
// The tree card gate (BUG-301): a vantage with `min_tree_cards` must draw its card stage, read from
// the counter every screenshot's done file carries (`tree_cards`).
const TC = require("./lib/tree-cards-check.js");
// The ring clock gate (BUG-782): a vantage with `ring_clock` must find the ship's ring lit at the ship's
// own hour, from its side of the glass, read from every screenshot's done file (`ring_light`).
const RC = require("./lib/ring-clock-check.js");
// The foot_probe vantage check (character animation rung 2a): every near body's drawn feet against
// the ground under them.
const FP2 = require("./lib/foot-probe-check.js");
// The anchor_probe vantage check (character animation rung 2b): every near person in an interaction
// measured from the drawn mesh against what they touch.
const AP2 = require("./lib/anchor-probe-check.js");
// The Maps "ship centred" check (Maps increment 1): the vantage's `map_centre`.
const MC = require("./lib/map-centre-check.js");
// The mirror check (2026-11-21, docs/design/mirrors.md): the vantage's `mirror_probe`.
const MP = require("./lib/mirror-check.js");
// The on/off check (2026-12-23): the vantage's `off_probe`, does a feature show in the picture.
const OC = require("./lib/off-check.js");
// The Maps overview check (Maps increment 2): the vantage's `map_overview`.
const MO = require("./lib/map-overview-check.js");
// The Maps ship check (Maps increment 3): the vantage's `map_ship`.
const MS = require("./lib/map-ship-check.js");
// Vantages staged in places the world no longer has: left out, saying why (2026-12-18).
const PV = require("./lib/parked-vantages.js");
const WR = require("./lib/write-request.js");
const { freshCostFile, keepCosts } = require("./lib/cost-file.js");
// Where the game writes its frame costs, and when this sweep's game was started: an older file is another look's.
const COSTS = path.join(RIG, "debug", "frame_costs.json");
let gameStartedAt = Infinity;
// The DESCENT LADDER (environment program increment 1): instead of the
// vantage list, fly one fixed surface column down a rung list from orbit
// to ground, capturing a PAIR at every rung. Score with
// scripts/ladder-score.mjs: adjacent rungs bracketing a known altitude
// boundary must not differ more than the same-rung pair noise allows.
// The rungs/boundaries/column live in tests/visual/vantages.json under
// "ladder" (data, not code).
const LADDER = flag("--ladder");
// Achieved camera altitude (km) from the per-capture reference dump - the
// park DONE file only echoes the request; this is the truth (Wave D
// instrument fix: return-parks were measured landing ~15% high).
function achievedAltKm(rig) {
  try {
    const d = JSON.parse(fs.readFileSync(path.join(rig, "debug", "cloud_ref_dump.json"), "utf8"));
    const c = d.shell.center;
    const p = d.cam_pos;
    const dist = Math.hypot(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
    return (dist - d.shell.visual_scale) / 1000;
  } catch (e) {
    return null;
  }
}
const KEEP_OPEN = flag("--keep-open");
// --boot-check: this sweep is verify-runtime's boot-and-enter check (see RN above).
const BOOT_CHECK = flag("--boot-check");
// Expected capture width. See the header block: a resolution-dependent gate
// judged at the wrong width is worse than no reading at all, because it looks
// like a baseline. 2560 is the operator's own client width (2560x1440 monitor,
// 2560x1410 work area, 23 px caption -> 2560x1387 client).
const EXPECT_W = parseInt(opt("--width", "2560"), 10) || 0;
// --reload-shaders: after world entry, bump the mtime of the rig's OWN copy of
// the pbr shader parts so the engine's hot-reload picks them up. The initial
// compile uses the include_str! embedded sources, so a shader edit made BEFORE
// launch is silently ignored - which is why rig-only shader diagnostics
// (LOD tints, coverage masks) appeared to do nothing, and why the only way
// they had ever worked was editing the REPO copy, which hot-reloads straight
// into the operator's running game. With this flag the rig can test a tinted
// shader entirely inside .probe-rig/assets.
const RELOAD_SHADERS = flag("--reload-shaders");
const NO_REFRESH = flag("--no-refresh");
// --operator-config: run at the operator's live graphics settings instead of
// whatever the rig's config.json happens to hold. See prepareGraphics().
const OPERATOR_CONFIG = flag("--operator-config");
const OPERATOR_CONFIG_PATH = opt("--operator-config-path", null);

const stamp = new Date()
  .toISOString()
  .replace(/[-:]/g, "")
  .replace(/\..+/, "")
  .replace("T", "-");
const OUT = path.resolve(opt("--out", path.join(RIG, "sweeps", stamp)));

const DEBUG = path.join(RIG, "debug");
const LOG = path.join(RIG, "logs", "game.log");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// The freshness gate's result (set first thing in main(), before the rig is
// touched) and, when --allow-other-build let another build through, its record.
let FRESH = null;
// How this sweep boots (lib/rig-needs.js planBoot), set before the machine wait in main().
let BOOT_PLAN = null;
let OTHER_BUILD = null;

function log(msg) {
  console.log(`[sweep] ${msg}`);
}

// ── Rig setup: a portable, self-contained copy that reads the repo's data +
// assets via NTFS junctions, so a sweep always exercises the CURRENT tree. ──
function ensureJunction(link, target) {
  if (fs.existsSync(link)) {
    // SELF-HEAL (2026-08-18): a July-29 shipped-assets attempt left
    // .probe-rig/assets as a REAL directory full of hard links, and this
    // early-return kept it forever - every sweep since silently exercised
    // 3-week-old shader/asset copies (write-new+rename repo edits break
    // hard links). A junction is the whole point of the normal rig; if the
    // path exists but is NOT a reparse point, delete it and re-link.
    // A link (a junction on Windows, a symlink elsewhere: lib/platform.js) is live, nothing to do.
    if (PLAT.isLink(link)) return;
    log(`  HEAL: ${link} was a REAL directory (stale copies) - replacing with a link`);
    fs.rmSync(link, { recursive: true, force: true });
  }
  PLAT.linkDir(target, link); // a junction on Windows (as mklink /J made), a directory symlink elsewhere
}

// A REAL directory at `link` -- never a junction. If a previous ordinary sweep
// left a whole-tree junction here, replace it: a junctioned assets/ is exactly
// the thing --shipped-assets exists to avoid.
function ensureRealDir(dir) {
  if (fs.existsSync(dir)) {
    const st = fs.lstatSync(dir);
    if (st.isSymbolicLink()) {
      fs.unlinkSync(dir); // removes the link only, never the target's contents
    } else {
      return;
    }
  }
  fs.mkdirSync(dir, { recursive: true });
}

// Mirror `src` INTO the real directory `dst`, one entry at a time: directories
// become junctions (live, free) and files become hard links (live, free, same
// volume). The point of going per-entry instead of junctioning the parent is
// that `dst` stays a real path whose PARENT is the rig, so resolve_model_path's
// data-dir-parent fallback lands in the rig and not in the repo.
function mirrorEntries(src, dst, { only = null } = {}) {
  ensureRealDir(dst);
  for (const e of fs.readdirSync(src, { withFileTypes: true })) {
    if (only && !only.includes(e.name)) continue;
    const from = path.join(src, e.name);
    const to = path.join(dst, e.name);
    if (fs.existsSync(to)) {
      // Refresh links every run: a repo file replaced by write-new+rename
      // leaves a stale hard link pointing at the old content.
      try { fs.unlinkSync(to); } catch { continue; }
    }
    try {
      if (e.isDirectory()) fs.symlinkSync(from, to, "junction");
      else fs.linkSync(from, to);
    } catch (err) {
      log(`  WARN could not link ${e.name}: ${err.message}`);
    }
  }
}

function setupRig() {
  fs.mkdirSync(RIG, { recursive: true });
  fs.mkdirSync(DEBUG, { recursive: true });
  fs.mkdirSync(path.join(RIG, "logs"), { recursive: true });
  // portable.txt: keeps identity/config/saves inside the rig and lets the dev
  // autopilot run (it refuses against a real installed identity).
  fs.writeFileSync(path.join(RIG, "portable.txt"), "probe sweep rig\n");
  // no_focus.txt: the ENGINE reads this marker beside its exe and boots
  // background (visible-inactive, no cursor grab) even when the spawner
  // forgot HUMANITY_NO_FOCUS. Agents hand-roll boots and copy this rig
  // pattern, so the marker travels with the copies (v0.1079, after the env
  // var alone failed to stop focus steals for the third time).
  fs.writeFileSync(
    path.join(RIG, "no_focus.txt"),
    "engine marker: boot background, never steal focus. delete only if you want this exe to take focus.\n"
  );
  if (SHIPPED_ASSETS) {
    if (!path.relative(REPO, RIG).startsWith("..")) {
      console.error(
        `ERROR: --shipped-assets rig must live OUTSIDE the repo, got ${RIG}.\n` +
        `  find_data_dir walks up six parents and would resolve ${path.join(REPO, "data")},\n` +
        `  whose parent re-attaches assets/models/ -- the run would silently test a dev build.`
      );
      process.exit(1);
    }
    // data/: every entry, so the rig's data/ is a real directory.
    mirrorEntries(path.join(REPO, "data"), path.join(RIG, "data"));
    // assets/: ONLY what .github/workflows/build-desktop.yml ships.
    mirrorEntries(path.join(REPO, "assets"), path.join(RIG, "assets"), {
      only: ["icons", "shaders"],
    });
    // Anything a previous non-shipped run left behind (models/, textures/) has
    // to go, or the run is testing a dev build wearing a shipped-build label.
    for (const stray of fs.readdirSync(path.join(RIG, "assets"))) {
      if (stray === "icons" || stray === "shaders") continue;
      const p = path.join(RIG, "assets", stray);
      if (fs.lstatSync(p).isSymbolicLink() || fs.lstatSync(p).isFile()) fs.unlinkSync(p);
      else fs.rmSync(p, { recursive: true, force: true });
      log(`  removed non-shipped asset ${stray} from the rig`);
    }
    log(`shipped-assets rig at ${RIG} (data/ per-entry, assets/ = icons + shaders only)`);
  } else {
    ensureJunction(path.join(RIG, "data"), path.join(REPO, "data"));
    ensureJunction(path.join(RIG, "assets"), path.join(REPO, "assets"));
  }
  // Offline autopilot seed the game expects to exist for zero-click entry.
  const ap = path.join(DEBUG, "autopilot_request.json");
  if (fs.existsSync(ap)) fs.unlinkSync(ap);
  if (!fs.existsSync(EXE_SRC)) {
    console.error(`ERROR: exe not found: ${EXE_SRC}\n  build one first: cargo build --features native --release`);
    process.exit(1);
  }
  if (!NO_REFRESH) {
    // A stale rig instance from a crashed prior sweep holds the exe locked
    // (EBUSY at this exact copy). Anything running FROM the rig copy is a
    // leftover of ours, never the operator's game: clear it, then copy.
    // The file lock can outlive the kill by several seconds; the shared copy
    // (scripts/lib/rig-exe-copy.js) waits it out for up to a minute.
    copyExeIntoRig(EXE_SRC, path.join(RIG, PLAT.EXE_NAME), { stop: killRigProcesses, log });
    // The DXC shader compiler dlls drop boot from ~25 s (FXC) to ~5 s. They
    // come from beside the exe or else the repo root (target/release, the
    // default exe's folder, holds none), through the one shared lookup,
    // scripts/lib/dxc-dlls.js, which logs which folder it used or that it
    // found neither. This lookup used to check only beside the exe, so a
    // sweep from target/release booted on FXC whenever the rig folder held
    // no pair left from an earlier copy.
    DXC.copyDxcDlls({ exe: EXE_SRC, repo: REPO, dest: RIG, log });
  } else {
    log("--no-refresh: booting the rig's existing exe, which must still be the exact file the gate judged");
  }
  // The copy is what boots, so the copy is what must match (BUG-133): the gate
  // judged EXE_SRC moments ago, and a build finishing since would have put
  // different bytes here.
  requireBootCopy(path.join(RIG, PLAT.EXE_NAME), FRESH, "probe-sweep");
}

// Kill every process whose executable IS the rig's exe copy. Safe by
// construction: only sweeps launch from .probe-rig, so the operator's own
// game (repo root / installed path) can never match.
function killRigProcesses() {
  // Through lib/platform.js (2026-11-20): PowerShell's Get-Process on Windows, the process list elsewhere.
  PLAT.killByExe(path.join(RIG, PLAT.EXE_NAME));
}

// ── IPC helpers: write a request json, poll for its done json. ──
function clearDone(...names) {
  for (const n of names) {
    const p = path.join(DEBUG, n);
    if (fs.existsSync(p)) fs.unlinkSync(p);
  }
}
async function waitFile(name, timeoutMs, pollMs = 400) {
  const p = path.join(DEBUG, name);
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (fs.existsSync(p)) {
      try {
        return JSON.parse(fs.readFileSync(p, "utf8"));
      } catch {
        // half-written; retry
      }
    }
    await sleep(pollMs);
  }
  return null;
}
// Written whole, through the one shared writer (scripts/lib/write-request.js): a side file
// renamed into place. A plain write can be read EMPTY by the game's next frame, which deletes
// it, and the request is lost with no error (verify-falls lost one so on 2026-10-20).
function req(name, body) {
  WR.writeRequest(path.join(DEBUG, name), body);
}

// Judge a vantage's camera_done against its station request (BUG-132; the
// judgement itself is scripts/lib/station-park-check.js). Records the miss
// on the vantage record and in `misses`; the vantage loop FAILS the vantage
// with those messages once its picture is saved (so a missed park can still
// be looked at). A planet park is not judged here and costs nothing.
function checkStationPark(v, done, rec, label, misses) {
  const verdict = SP.judgeStationPark(v.camera, done);
  if (!verdict.judged) {
    if (v.camera && v.camera.station !== undefined) log(`  ${label}: not checked (${verdict.message})`);
    return;
  }
  rec.station_park_error_m = rec.station_park_error_m || {};
  rec.station_park_error_m[label] = verdict.error_m;
  log(`  ${label}: ${verdict.message}`);
  if (!verdict.ok) misses.push(`${label}: ${verdict.message}`);
}

// Wait until the game is in the world: its own answer to the autopilot's request. The world's shaders take 10 to 30 s on a
// quiet PC and minutes on a busy one (2026-12-25: none after 180 s, while its pages were drawn all along), so a game that
// still runs has ten minutes. A game that ended is said at once, and a start that failed leaves its logs in
// .probe-rig/failed-starts/, since the next start overwrites them.
async function waitWorld(game) {
  const t0 = Date.now();
  let told = false;
  let why = "not in the world after 10 minutes, though the game still runs";
  while (Date.now() - t0 < 600000) {
    const ap = await waitFile("autopilot_done.json", 5000);
    if (ap && ap.ok === true) return ap;
    if (ap) { why = JSON.stringify(ap); break; }
    if (game && game.exited()) { why = game.describe(); break; }
    if (!told && Date.now() - t0 > 180000) {
      told = true;
      log("  the world is not open after 3 minutes, which is what a very busy PC does; the game still runs, so waiting up to 10");
    }
  }
  const keep = path.join(RIG, "failed-starts", new Date().toISOString().replace(/[:.]/g, "-"));
  fs.mkdirSync(keep, { recursive: true });
  for (const f of fs.readdirSync(path.join(RIG, "logs"))) fs.copyFileSync(path.join(RIG, "logs", f), path.join(keep, f));
  throw new Error(`autopilot failed: ${why} (its logs are kept in ${keep})`);
}
async function waitBoot(timeoutMs, game = null) {
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    if (fs.existsSync(LOG)) {
      const txt = fs.readFileSync(LOG, "utf8");
      if (/PANIC/.test(txt)) throw new Error("probe PANIC during boot (see game.log)");
      // The first frame (2026-11-20): a pages-first start bakes the clouds only once the world is
      // entered, which the autopilot below does; its answer waits for the world itself to load.
      if (/Cloud noise volumes generated|\[Boot\] first frame drawn/.test(txt)) return true;
    }
    // An exit before boot finishes is reported as one (naming a hand-off when
    // the game made one: lib/game-launch.js), not as a three-minute timeout.
    if (game && game.exited()) throw new Error(`before it finished booting, ${game.describe()}`);
    await sleep(1000);
  }
  throw new Error("probe did not finish booting in time");
}

// The two cloud PSOs compile on a background thread since 2026-10-18 and the
// frame draws NO clouds until they land (`[Pipelines] clouds ready after`).
// A capture before that would show a cloudless sky and judge it as the
// renderer's, so captures wait for the line. Only a build that announced the
// background compile is waited for: an older exe (an A arm) builds the
// clouds before its first frame and never prints either line.
async function waitCloudsReady(timeoutMs) {
  const t0 = Date.now();
  const txt0 = fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "";
  if (!/cloud PSOs .* still\s+compiling in the background/.test(txt0)) return { waited_s: 0, deferred: false };
  while (Date.now() - t0 < timeoutMs) {
    const txt = fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "";
    const m = txt.match(/\[Pipelines\] clouds ready after ([\d.]+) s/);
    if (m) return { waited_s: (Date.now() - t0) / 1000, deferred: true, ready_after_s: Number(m[1]) };
    if (/PANIC/.test(txt)) throw new Error("probe PANIC while the cloud PSOs compiled (see game.log)");
    await sleep(500);
  }
  return { waited_s: (Date.now() - t0) / 1000, deferred: true, timed_out: true };
}

// What every view's pins go back to. On settings copied from the operator's, those (prepareGraphics).
let PIN_RESETS = stickyResets(null);

// ── Graphics provenance ───────────────────────────────────────────────────
// Runs once, before boot. Two jobs, and the first one is not optional:
//   1. RECORD what this run will actually render at, into the manifest.
//   2. With --operator-config, make that the operator's live visual settings.
// A sweep with no record of its settings produced a real wrong answer on
// 2026-08-02 (see the header). Everything here is loud on purpose.
function prepareGraphics() {
  const rigCfgPath = G.rigConfigPath(RIG);
  const rec = {
    graphics: null,
    graphics_source: null,
    graphics_config_path: rigCfgPath,
    graphics_missing_keys: [],
    graphics_operator_config: null,
    graphics_mirrored: null,
    graphics_not_mirrored: null,
    graphics_vs_operator: null,
  };

  const dataDirOverride = (process.env.HUMANITY_DATA_DIR || "").trim();
  if (dataDirOverride) {
    log(`NOTE: HUMANITY_DATA_DIR=${dataDirOverride} is set, so the rig's config.json is`);
    log(`      ${rigCfgPath}, NOT ${path.join(RIG, "config.json")}.`);
  }

  let rigRead = G.readConfig(rigCfgPath);

  if (OPERATOR_CONFIG) {
    const opPath = OPERATOR_CONFIG_PATH ? path.resolve(OPERATOR_CONFIG_PATH) : G.operatorConfigPath();
    const opRead = G.readConfig(opPath);
    if (!opRead.ok) {
      console.error(
        `ERROR: --operator-config asked for the operator's live graphics settings, but\n` +
        `  ${opPath}\n` +
        `  could not be read (${opRead.error}).\n` +
        `  That file is written by the app itself. Launch HumanityOS once (just play) and exit,\n` +
        `  or pass --operator-config-path <file> if their config lives elsewhere.\n` +
        `  Refusing to sweep: a run at rig defaults labelled "operator settings" is exactly the\n` +
        `  mistake this flag exists to prevent.`
      );
      process.exit(1);
    }
    const opSnap = G.snapshotGraphics(opRead.cfg);
    if (opSnap.missing.length) {
      console.error(
        `ERROR: ${opPath} is not a live HumanityOS config: it has no ${opSnap.missing.join(", ")}.\n` +
        `  (${Object.keys(opRead.cfg).length} keys, last written ${opRead.mtime})\n` +
        `  That is almost always a stale leftover from an older build. Find the config the operator\n` +
        `  actually plays with (AppConfig::config_path in src/config.rs) and pass it with\n` +
        `  --operator-config-path, or launch the app once to write a current one.`
      );
      process.exit(1);
    }
    const m = G.mirrorOperatorGraphics(rigRead.cfg, opRead.cfg);
    fs.mkdirSync(path.dirname(rigCfgPath), { recursive: true }); // HUMANITY_DATA_DIR may not exist yet
    fs.writeFileSync(rigCfgPath, JSON.stringify(m.next, null, 2));
    log("=".repeat(72));
    log(`MIRRORING OPERATOR GRAPHICS from ${opPath} (written ${opRead.mtime})`);
    if (!rigRead.ok) {
      log(`  the rig had no config.json (${rigRead.error}); wrote one with the visual settings only.`);
      log(`  Everything else in this rig comes from the engine's built-in defaults.`);
    }
    const copiedKeys = Object.keys(m.copied);
    if (!copiedKeys.length) log("  (rig already matched the operator on every visual setting)");
    for (const k of copiedKeys) {
      log(`  ${k.padEnd(26)} ${G.fmt(m.copied[k].rig_was)} -> ${G.fmt(m.copied[k].operator)}`);
    }
    const skippedKeys = Object.keys(m.skipped);
    if (skippedKeys.length) {
      log(`  NOT mirrored (still differs from the operator, on purpose):`);
      for (const k of skippedKeys) log(`    ${k.padEnd(26)} ${m.skipped[k]}`);
    }
    if (m.unknown.length) {
      log(`  !! NEW CONFIG KEY(S) mirrored by the default-visual rule: ${m.unknown.join(", ")}`);
      log(`  !! If any of those are not graphics settings, classify them in scripts/rig-graphics.js`);
      log(`  !! (NOT_VISUAL / RECORD_ONLY / PRIVATE_KEYS) so no rig ever copies them again.`);
    }
    log("=".repeat(72));
    rigRead = G.readConfig(rigCfgPath);
    PIN_RESETS = stickyResets(rigRead.cfg);
    rec.graphics_source = "operator-mirrored";
    rec.graphics_operator_config = { path: opRead.path, mtime: opRead.mtime };
    rec.graphics_mirrored = m.copied;
    rec.graphics_not_mirrored = m.skipped;
  } else {
    // Default run: change nothing, but make the difference impossible to miss.
    const opRead = G.readConfig(OPERATOR_CONFIG_PATH ? path.resolve(OPERATOR_CONFIG_PATH) : G.operatorConfigPath());
    const diff = G.diffAgainstOperator(rigRead.cfg, opRead);
    // "Rig defaults" is a claim, so only make it when it is true: a rig can
    // already hold the operator's values from an earlier --operator-config run,
    // and mislabelling that would poison the warning people need to trust.
    const mirrorableDiffs = diff.ok ? Object.keys(diff.diffs).filter((k) => diff.diffs[k].mirrorable) : [];
    const matchesOperator = rigRead.ok && diff.ok && mirrorableDiffs.length === 0;
    rec.graphics_source = !rigRead.ok
      ? "unknown (rig has no config.json yet)"
      : !diff.ok
        ? "rig-defaults (operator config unreadable)"
        : matchesOperator
          ? "rig-config-matches-operator"
          : "rig-defaults";
    rec.graphics_vs_operator = diff.ok
      ? { operator_config: diff.path, operator_config_mtime: diff.mtime, differs: diff.diffs }
      : { operator_config: diff.path, unreadable: diff.reason };
    log("=".repeat(72));
    if (matchesOperator) {
      log("NOTE: not mirrored this run, but the rig config already matches the operator");
      log("      on every mirrorable visual setting. Values this sweep will render at:");
    } else {
      log("NOTE: rig graphics defaults in effect (NOT operator settings).");
    }
    for (const k of G.REQUIRED_KEYS) {
      const rigVal = rigRead.ok ? rigRead.cfg[k] : undefined;
      const opVal = diff.ok ? opRead.cfg[k] : undefined;
      const opCol = diff.ok ? `   operator ${G.fmt(opVal)}` : "";
      log(`  ${k.padEnd(22)} rig ${G.fmt(rigVal).padEnd(10)}${opCol}`);
    }
    if (diff.ok) {
      const extra = Object.keys(diff.diffs).filter((k) => !G.REQUIRED_KEYS.includes(k));
      const extraVisual = extra.filter((k) => diff.diffs[k].mirrorable);
      const extraFixed = extra.filter((k) => !diff.diffs[k].mirrorable);
      if (extraVisual.length) {
        log(`  +${extraVisual.length} more visual setting(s) differ: ${extraVisual.slice(0, 8).join(", ")}${extraVisual.length > 8 ? ", ..." : ""}`);
      }
      if (extraFixed.length) {
        log(`  ${extraFixed.length} non-visual setting(s) also differ and are never mirrored: ${extraFixed.join(", ")}`);
      }
      if (extra.length) log(`  full list in manifest.graphics_vs_operator`);
    } else {
      log(`  (could not read the operator's config to compare: ${diff.reason} at ${diff.path})`);
    }
    log("Any visual verdict from this sweep is a verdict about THOSE values.");
    if (!matchesOperator) {
      log("On 2026-08-02 an SSAO A/B read +-3% \"nothing here\" on the rig while the same");
      log("bug separates 6.6-9.5% at the operator's settings.");
    }
    log("Pass --operator-config to mirror the operator's live graphics before booting");
    log("(a match today is incidental: nothing keeps this rig in step with them).");
    log("=".repeat(72));
  }

  const snap = G.snapshotGraphics(rigRead.cfg);
  rec.graphics = rigRead.ok ? snap.values : null;
  rec.graphics_missing_keys = rigRead.ok ? snap.missing : G.REQUIRED_KEYS.slice();
  if (rec.graphics_missing_keys.length) {
    log(`  !! NO SETTINGS RECORD for ${rec.graphics_missing_keys.join(", ")}.`);
    log(`  !! ${rigRead.ok ? `${rigCfgPath} has no such key(s)` : `${rigCfgPath}: ${rigRead.error}`}.`);
    log(`  !! This sweep's manifest cannot say what it rendered at. If those settings were`);
    log(`  !! renamed in src/config.rs, update REQUIRED_KEYS in scripts/rig-graphics.js.`);
  }
  return rec;
}

async function main() {
  const spec = JSON.parse(fs.readFileSync(VANTAGES_FILE, "utf8"));
  let vantages = spec.vantages;
  if (LADDER) {
    if (!spec.ladder) {
      console.error("--ladder set but vantages.json has no ladder spec");
      process.exit(1);
    }
    vantages = []; // the ladder replaces the vantage loop entirely
  } else if (ONLY.length) {
    vantages = vantages.filter((v) => ONLY.includes(v.id));
  }
  // PARKED vantages (2026-12-18, lib/parked-vantages.js): staged in a place the world no longer
  // has, so they are left out, each with the sentence saying what re-staging it needs; --only
  // naming one leaves it out too.
  if (!LADDER) {
    const { kept, parked } = PV.splitParked(vantages);
    if (parked.length) {
      log(`${parked.length} vantage(s) parked, not photographed:`);
      for (const line of PV.parkedLines(parked)) log(line);
    }
    vantages = kept;
  }
  if (!LADDER && !vantages.length) {
    console.error("no vantages selected");
    process.exit(1);
  }

  // ── THE BINARY, BEFORE ANYTHING IS TOUCHED (BUG-133) ──────────────────────
  // This tree's build, by its source stamp; or another build ON PURPOSE with
  // --allow-other-build "<why>" (an archive for an A/B or a red check, another
  // worktree's exe), which the gate prints loudly and the manifest records as
  // other_build. Before the machine wait and before the rig: a refusal costs
  // nothing and changes nothing.
  FRESH = runFreshGate(EXE_SRC, args);
  if (FRESH.status !== 0) {
    console.error("probe-sweep: REFUSED - see the freshness failure above. Nothing was booted.");
    process.exit(1);
  }
  OTHER_BUILD = FRESH.other_build;

  // ── ONE MACHINE, BEFORE THE BOOT ──────────────────────────────────────────
  // Bounded wait for anyone else's renderer OR build to leave. The rig exe is
  // declared "ours" so a leftover of our own (which setupRig kills a moment
  // later) can never deadlock this. Recorded in the manifest either way: a
  // sweep that sat waiting 150 s ran NEXT TO somebody, which is worth knowing
  // when its numbers are compared with one that did not.
  const rigExePath = path.join(RIG, PLAT.EXE_NAME);
  // How this sweep boots (lib/rig-needs.js): a picture sweep waits for the operator's program and
  // refuses low impact; a --boot-check runs light beside it.
  BOOT_PLAN = BOOT_CHECK ? RN.planOrRefuse("verify-runtime", { log }) : RN.planOrRefuse("probe-sweep", { log });
  // Builds are waited for only with --wait-builds (a timing sweep); every run
  // waits for other games and for free memory (lib/machine-guard.js). Captures
  // beside a build are still marked contaminated below, so no timing is graded.
  // The wait ends by taking the machine-wide boot lock (lib/boot-lock.js), so
  // two rigs that were waiting on the same builds cannot boot in the same poll.
  // A wait that gives up REFUSES (exit 1, nothing booted, 2026-10-21). It used
  // to boot anyway beside whatever was still up, the operator's own game or
  // another rig's included, which broke the one-GPU rule and produced a sweep
  // perf-report refuses to grade anyway.
  const preBoot = MG.waitForFree({
    own: { exe: rigExePath, waitForBuilds: flag("--wait-builds"), ...BOOT_PLAN.own },
    label: "pre-boot",
    rig: "probe-sweep",
    timeoutMs: WAIT_MS,
    log: (m) => console.log(m),
  });
  if (!preBoot.free) {
    MG.refuseBusy(preBoot, {
      rig: "probe-sweep",
      hint: [
        `What to do: wait for those to finish and run again; --wait-min N waits longer (now ${MG.fmtSpan(WAIT_MS)});`,
        "(It waits for builds only with --wait-builds; a short memory clears as compiles finish: just build-slot-status.)",
      ],
    });
  }
  // THE GATE AGAIN, after a real wait (critic review, 2026-10-03). What we
  // waited for may have been a cargo build of this very exe; a rebuild always
  // changes its bytes (BUILD_VERSION carries a timestamp), so the copy check
  // in setupRig would refuse the run we just waited minutes for. Judging the
  // exe as it is NOW boots the new build when it is this tree's, and refuses
  // as usual when it is not. The first gate stays: a refusal before the wait
  // costs nothing.
  // `waited`, not waited_s > 0: waited_s is rounded, and a wait under half a
  // second reads 0 (2026-10-04, the rig-boot test caught it on a fast run).
  if (preBoot.waited) {
    log(`re-checking the binary after the ${preBoot.waited_s} s machine wait`);
    FRESH = runFreshGate(EXE_SRC, args);
    if (FRESH.status !== 0) {
      console.error("probe-sweep: REFUSED after the machine wait - see the freshness failure above. Nothing was booted.");
      process.exit(1);
    }
    OTHER_BUILD = FRESH.other_build;
  }

  setupRig();
  // Fresh session: clear old screenshots + done-files + log so paths + boot
  // detection are unambiguous.
  for (const f of fs.readdirSync(DEBUG)) {
    // And any request a crashed sweep left untaken (or its side file): the new boot's first frame
    // would act on it before this sweep asked for anything.
    if (/^screenshot_\d+\.png$/.test(f) || /_done\.json$/.test(f) || WR.isRequestLeftover(f)) fs.unlinkSync(path.join(DEBUG, f));
  }
  if (fs.existsSync(LOG)) fs.truncateSync(LOG, 0);
  fs.mkdirSync(OUT, { recursive: true });

  // Settings provenance, BEFORE the boot that will use them: mirrors the
  // operator's graphics when asked, and either way records what this run runs
  // at. Must come after setupRig (the rig dir + portable.txt must exist) and
  // before spawn (the engine reads config.json once at startup).
  // The Dev mode and the default home every launch first (lib/rig-gameplay.js; fresh installs
  // are Normal with progress kept since 2026-10-04), so the record below holds what the game
  // runs with. spawnGame pins them again right before the boot, whatever happens in between.
  RG.pinSandboxGameplay(path.join(RIG, PLAT.EXE_NAME), process.env, {}, log, "probe-sweep");
  const gfx = prepareGraphics();

  log(`launching ${path.basename(EXE_SRC)} in ${RIG}`);
  if (OTHER_BUILD) log(`  shaders: the ones compiled into ${path.basename(EXE_SRC)} (another build), not this tree's parts on disk`);
  // spawnGame (lib/game-launch.js): checks the copy against the judged bytes
  // once more, immediately before the spawn; always sets HUMANITY_NO_HANDOFF;
  // and watches for an exit we did not ask for (and the hand-off an older
  // build makes on the way out).
  gameStartedAt = Date.now();
  const game = GL.spawnGame(path.join(RIG, PLAT.EXE_NAME), [], {
    fresh: FRESH,
    rigName: "probe-sweep",
    lowImpact: BOOT_PLAN.lowImpact,
    log,
    cwd: RIG,
    detached: true,
    stdio: "ignore",
    // The boot ledger's line (lib/boot-ledger.js): what this boot was for, and whether it stays up
    // after the sweep (then whoever closes it finishes the line).
    purpose: ONLY.length ? `vantages: ${ONLY.join(",")}` : "every vantage",
    keepOpen: KEEP_OPEN,
    // Never steal the operator's foreground focus (v0.1016): raw-input
    // mouse-look only reaches the FOCUSED window, so a rig launch used to
    // kill the operator's aim mid-game (their "mouse stopped aiming,
    // fixed itself when I tabbed back in" report - WASD kept working off
    // the held-key set, masking it). The engine's HUMANITY_NO_FOCUS
    // window path (v0.828) exists exactly for this; the rig just never
    // set it.
    // HUMANITY_SHADERS_FROM_DISK: build the boot pipelines from the repo's
    // shader parts (reached through the assets junction) rather than the copy
    // compiled into the exe. Hot reload only fires on an mtime change while the
    // app RUNS, and a sweep boots-captures-exits, so without this every sweep
    // renders the shader as it was at the last cargo build - which silently
    // invalidated a full day of cloud measurements before a control caught it.
    // (HUMANITY_NO_HANDOFF is spawnGame's: run THIS exe, the one the gate and
    // the copy check judged, never a newer v*_HumanityOS.exe it would
    // otherwise hand off to; the rig's portable.txt blocks that too.)
    //
    // NOT FOR ANOTHER BUILD (2026-10-21). An --allow-other-build run (an
    // archive for a before/after, a red check) booted with THIS tree's shader
    // parts too: the old Rust drawing the new shaders, which is neither build.
    // Found when the v0.1541.0 "before" Sun vanished everywhere: its type-17
    // material ran the new disc shader, which reads camera pads the old Rust
    // never wrote. Another build now draws with the shaders compiled into it,
    // and the run log says so.
    env: OTHER_BUILD
      ? { ...process.env, HUMANITY_NO_FOCUS: "1" }
      : { ...process.env, HUMANITY_NO_FOCUS: "1", HUMANITY_SHADERS_FROM_DISK: "1" },
  });
  const child = game.child;
  const pid = child.pid;
  // Ownership, handed to the guard around every capture: our spawned pid PLUS
  // the rig exe path (the engine can delegate to a second copy of itself, whose
  // pid we never see - the same reason `kill` uses taskkill /T).
  const OWN = { pids: [pid], exe: rigExePath, ...BOOT_PLAN.own };
  // Guard one capture window: sample competing processes before the shot and
  // again after, and mark on the union. Checking both ends catches one that
  // arrives and exits INSIDE the window, which is the exact shape of the V1
  // contamination (the other rig was gone by the time the sweep ended).
  const guardBegin = () => MG.foreignProcs(OWN);
  const guardEnd = (rec, before) => MG.markCapture(rec, before, MG.foreignProcs(OWN), log);
  fs.writeFileSync(path.join(RIG, "probe_pid.txt"), String(pid));
  child.unref();
  let killed = false;
  const kill = () => {
    if (killed) return;
    killed = true;
    game.expectExit(); // our own stop: not a hand-off to look for
    try {
      // /T kills the process TREE: the exe can delegate to a second copy of
      // itself, and killing only the recorded pid left that copy running,
      // holding the rig exe locked so the NEXT sweep died at copyfile with
      // EBUSY (three zombies in one session, 2026-08-17).
      PLAT.killTree(pid, { force: true });
    } catch {
      /* already gone */
    }
    // Belt and braces: anything still running FROM the rig copy is ours by
    // definition (the operator's game runs from the repo root or an
    // installed path, never from .probe-rig), so sweep it too.
    killRigProcesses();
  };
  process.on("exit", () => { if (!KEEP_OPEN) kill(); });

  const results = [];
  try {
    log("waiting for boot...");
    await waitBoot(180000, game);
    log("entering world (autopilot)...");
    clearDone("autopilot_done.json");
    req("autopilot_request.json", {}); // no server_url: the pinned one stands. An empty one let the game fill in the live server and dial it (2026-10-05, BUG-160)
    const ap = await waitWorld(game);
    log(`in the world ${((ap.waited_for_world_ms || 0) / 1000).toFixed(1)} s after it was asked for`);

    // HIDDEN FROM THE OPERATOR'S SCREEN (2026-11-14, src/engine/rig_window.rs). Asked of the window
    // itself, from outside the game (lib/window-state.js: DWM's cloak read-back, the extended style,
    // the taskbar buttons that name it), once the world is up. A boot of this tree that shows fails
    // the sweep; HUMANITY_RIG_VISIBLE=1 asks for a visible one, and another build (an archive from
    // before the hiding) is only reported.
    windowCheck.want_hidden = BL.meantHidden(process.env);
    Object.assign(windowCheck, WSt.judge(WSt.readWindowState(pid, { taskbar: true })));
    log(`window: ${windowCheck.hidden ? "HIDDEN from the screen" : windowCheck.on_screen ? "ON THE SCREEN" : "not hidden"} (${windowCheck.why})${windowCheck.want_hidden ? "" : " [HUMANITY_RIG_VISIBLE asked for a visible window]"}`);
    if (windowCheck.want_hidden && windowCheck.hidden === false && !OTHER_BUILD) {
      windowCheck.failed = true;
      log("  !! THIS BOOT WAS MEANT TO BE HIDDEN from the operator's screen and is not (src/engine/rig_window.rs): the sweep will exit 2.");
    }

    // Warm-up teleport (v0.930 async sky-sphere builds): the FIRST teleport
    // into a cold scene arrives before the heavy atmosphere shell + terrain
    // finish building on their background threads, so a screenshot then
    // catches a black/undressed frame. Park on Earth's surface and wait for
    // the builds so every real vantage below renders on arrival.
    if (RELOAD_SHADERS) {
      const sdir = path.join(RIG, "assets", "shaders", "pbr");
      const now = new Date();
      for (const f of fs.readdirSync(sdir).filter((f) => f.endsWith(".wgsl"))) {
        fs.utimesSync(path.join(sdir, f), now, now);
      }
      log("touched rig shader parts (hot-reload)");
      await sleep(4000);
    }
    log("warming up (async sky-sphere + terrain build)...");
    req("showcase_request.json", { time: "12.0" });
    await sleep(2000);
    clearDone("camera_done.json");
    req("camera_request.json", { body: "earth", lat: 23.0, lon: 13.0, altitude_km: 0.05, look_offset_deg: 80 });
    await waitFile("camera_done.json", 60000);
    await sleep(18000);
    // No capture before the background cloud PSOs have landed (see
    // waitCloudsReady). They normally land long before this point; the line
    // says so either way, so a cloudless capture is never a silent mystery.
    {
      const cr = await waitCloudsReady(120000);
      if (!cr.deferred) log("clouds: compiled before the first frame (this build does not defer them)");
      else if (cr.timed_out) log(`  !! clouds: NOT ready ${cr.waited_s.toFixed(0)} s after the warm-up; cloud vantages will show no clouds`);
      else log(`clouds: ready ${cr.ready_after_s.toFixed(1)} s after their build began (waited ${cr.waited_s.toFixed(1)} s more here)`);
    }

    // ── THE DESCENT LADDER (environment program increment 1) ──
    // One boot, one fixed surface column, rungs orbit-to-ground. TWO
    // captures per rung: the same-rung pair is the CONTROL (how much two
    // frames differ from temporal noise alone); adjacent rungs that
    // bracket a known altitude boundary are the TEST pair. Scoring is
    // scripts/ladder-score.mjs; the pass rule and the calibration-red
    // requirement live with the ladder spec in vantages.json.
    if (LADDER) {
      const lad = spec.ladder;
      log(`descent ladder: ${lad.rungs_km.length} rungs, pair per rung`);
      req("showcase_request.json", lad.showcase);
      await sleep(3500);
      for (const rung of lad.rungs_km) {
        const id = `ladder-${String(rung).replace(".", "_")}km`;
        log(`rung ${rung} km`);
        const rec = { id, altitude_km: rung, ok: false };
        try {
          clearDone("camera_done.json");
          req("camera_request.json", Object.assign({}, lad.column, { altitude_km: rung }));
          const done = await waitFile("camera_done.json", 60000);
          if (!done || done.ok !== true) throw new Error(`camera: ${JSON.stringify(done)}`);
          await sleep((lad.settle_s ?? 8) * 1000);
          // Same capture guard as the vantage loop: a rung's pair/cross
          // captures are compared per pixel and per ms, so a second renderer
          // anywhere in this window makes the rung unscoreable.
          const rungPre = guardBegin();
          for (const half of ["a", "b"]) {
            if (half === "b") await sleep((lad.pair_gap_s ?? 3) * 1000);
            clearDone("screenshot_done.json");
            req("screenshot_request.json", {});
            const shot = await waitFile("screenshot_done.json", 60000);
            if (!shot || shot.ok !== true) throw new Error(`screenshot ${half}: ${JSON.stringify(shot)}`);
            fs.copyFileSync(path.join(RIG, shot.path), path.join(OUT, `${id}${half}.png`));
            rec[`alt_${half}`] = achievedAltKm(RIG);
            if (half === "a" && typeof shot.frame_ms_avg === "number") {
              rec.frame_ms = Math.round(shot.frame_ms_avg * 10) / 10;
            }
          }
          // CROSS-AND-RETURN capture (Wave D instrument fix, 2026-08-21):
          // when this rung is the LOW side of a declared boundary, cross to
          // the boundary's HIGH altitude and come back, then capture "c" at
          // the SAME altitude as a/b. MAD(b, c) then measures exactly what
          // the acceptance criterion asks - "crossing the boundary may not
          // change the image more than waiting does" - with no projection-
          // scale mismatch and only seconds of advection (which the scorer
          // shift-registers away). The old across-rung comparison conflated
          // scale + parallax + minutes of cloud drift, and once the big
          // pops died those confounds DOMINATED its numbers.
          const bd = (lad.boundaries || []).find((b) => b.lo_km === rung);
          if (bd) {
            const tCrossStart = Date.now();
            // NO "time" on the crossing parks: a camera_request that
            // carries the local hour RESETS the game clock, snapping the
            // sun and the planet spin back - a state jump the d/e null
            // pair never experiences, which contaminated every b-vs-c
            // comparison. The rung's initial park set the hour; the
            // crossing must ride the same running clock.
            const crossCol = Object.assign({}, lad.column);
            delete crossCol.time;
            clearDone("camera_done.json");
            req("camera_request.json", Object.assign({}, crossCol, { altitude_km: bd.hi_km }));
            const up = await waitFile("camera_done.json", 60000);
            if (!up || up.ok !== true) throw new Error(`cross-up: ${JSON.stringify(up)}`);
            await sleep(3000);
            clearDone("camera_done.json");
            req("camera_request.json", Object.assign({}, crossCol, { altitude_km: rung }));
            const back = await waitFile("camera_done.json", 60000);
            if (!back || back.ok !== true) throw new Error(`cross-back: ${JSON.stringify(back)}`);
            await sleep((lad.settle_s ?? 8) * 1000);
            clearDone("screenshot_done.json");
            req("screenshot_request.json", {});
            const shot = await waitFile("screenshot_done.json", 60000);
            if (!shot || shot.ok !== true) throw new Error(`screenshot c: ${JSON.stringify(shot)}`);
            fs.copyFileSync(path.join(RIG, shot.path), path.join(OUT, `${id}c.png`));
            rec.alt_c = achievedAltKm(RIG);
            rec.cross_return_s = Math.round((Date.now() - tCrossStart) / 100) / 10;
            // DT-MATCHED CONTROL (the shear-honest null model): the field
            // is ALIVE - wind shear slides cloud tops over bases, so any
            // two frames separated by the cross-return duration differ by
            // real evolution no registration can remove. The only fair
            // null for "did crossing change the image" is a second pair
            // at the SAME time separation with no crossing. Capture d now
            // and e after the same interval.
            clearDone("screenshot_done.json");
            req("screenshot_request.json", {});
            const shotD = await waitFile("screenshot_done.json", 60000);
            if (!shotD || shotD.ok !== true) throw new Error(`screenshot d: ${JSON.stringify(shotD)}`);
            fs.copyFileSync(path.join(RIG, shotD.path), path.join(OUT, `${id}d.png`));
            await sleep(Math.max(3000, Date.now() - tCrossStart));
            clearDone("screenshot_done.json");
            req("screenshot_request.json", {});
            const shotE = await waitFile("screenshot_done.json", 60000);
            if (!shotE || shotE.ok !== true) throw new Error(`screenshot e: ${JSON.stringify(shotE)}`);
            fs.copyFileSync(path.join(RIG, shotE.path), path.join(OUT, `${id}e.png`));
          }
          // Per-rung GPU pass costs for the budget gates (present when the
          // sweep env carries HUMANITY_FRAME_COSTS=1).
          keepCosts({ file: COSTS, since: gameStartedAt, dest: path.join(OUT, `${id}-costs.json`), what: id, log });
          guardEnd(rec, rungPre);
          rec.ok = true;
        } catch (e) {
          log(`  rung FAILED: ${e.message}`);
          rec.error = String(e.message);
        }
        results.push(rec);
      }
    }

    // DISCARDED FIRST PASS (2026-09-05): the first captured vantage of a boot
    // renders in a different state from every later one - four repeats of one
    // deck-top camera read 146 at the nadir on the first capture and 192 on
    // captures two to four, and the first-capture frame was bit-identical
    // across three boots (deterministic, not noise). The fixed 50 m warm-up
    // above does not clear it; running the first vantage own protocol
    // (showcase pins, camera, settle) once without capturing does. Costs one
    // settle per sweep. Cause not yet found (the first application of the
    // sticky showcase pins against the temporal history is the suspect).
    if (vantages.length > 0) {
      const v0 = vantages[0];
      log(`discarded first pass: ${v0.id}`);
      try {
        if (v0.showcase) {
          req("showcase_request.json", Object.assign({}, DIAG_RESETS, PIN_RESETS, v0.showcase)); // diag channels + the determinism pins are sticky across cells: reset unless the cell pins one
          await sleep(3500);
        }
        clearDone("camera_done.json");
        req("camera_request.json", v0.camera);
        const d0 = await waitFile("camera_done.json", 60000);
        // Logged, never fatal: nothing is captured on this pass, and the
        // vantage's own parks below are judged (and fail it) on a miss.
        const p0 = SP.judgeStationPark(v0.camera, d0);
        if (p0.judged) log(`  discarded-pass park: ${p0.message}`);
        req("showcase_request.json", { time_scale: "0" });
        await sleep((v0.settle_s ?? 8) * 1000);
      } catch (e) {
        log(`  discarded pass failed (${e.message}); continuing`);
      }
    }

    // Is a wind / anim_clock determinism pin currently held? Showcase pins are
    // sticky across cells, and these two are the ones that can silently make a
    // LATER vantage's gate unfalsifiable (a frozen canopy passes every "does it
    // move" test by standing still).
    let pinsActive = false;
    for (const v of vantages) {
      log(`vantage ${v.id}`);
      const rec = {
        id: v.id,
        desc: v.desc,
        expect: v.expect,
        regressions: v.regressions || [],
        perf_floor_fps: v.perf_floor_fps ?? null,
        ok: false,
      };
      // The re-park's camera_done, kept for the capture-time station check
      // (it carries the engine's own `requested` position for a station park
      // with no pose of its own).
      let stationParkDone = null;
      // Station park misses (park, re-park, capture time). Any one fails the
      // vantage, after its picture is saved.
      const stationMisses = [];
      // The play journal (rung 4): a mark named for this vantage, so a failure points at its
      // moment and at what the game recorded since. No picture (the vantage takes its own) and no
      // note on screen. A game without the "mark" action answers with an error, which is ignored.
      const markSentAt = Date.now();
      clearDone("ui_request_done.json");
      req("ui_request.json", { action: "mark", label: v.id, picture: false });
      await waitFile("ui_request_done.json", 8000);
      try {
        if (v.showcase) {
          req("showcase_request.json", Object.assign({}, DIAG_RESETS, PIN_RESETS, v.showcase)); // diag channels + the determinism pins are sticky across cells: reset unless the cell pins one
          await sleep(3500);
          // The aurora switch is a pin too: an aurora-OFF twin must never leave
          // the next vantage dark (2026-09-27, scripts/aurora-gate.js).
          pinsActive = holdsStickyPin(v.showcase);
        } else if (pinsActive) {
          // The 8 vantages with NO showcase block would otherwise INHERIT a
          // previous cell's wind / anim_clock pin, which is how a frozen
          // canopy or a frozen sky ends up in a frame nobody asked to freeze.
          // Only sent when a pin is actually live, so an ordinary sweep pays
          // nothing for it.
          req("showcase_request.json", PIN_RESETS);
          await sleep(1500);
          pinsActive = false;
          log(`  released the previous vantage's sticky pins (wind, anim_clock, aurora, fov, pipe_marking, ...)`);
        }
        clearDone("camera_done.json");
        req("camera_request.json", v.camera);
        const cam = await waitFile("camera_done.json", 60000);
        if (!cam || cam.ok !== true) throw new Error(`camera: ${JSON.stringify(cam)}`);
        // STATION PARK CHECK (BUG-132): a station park must land on its
        // requested home-frame pose. A miss here is the engine putting the
        // camera somewhere else (once, tens of thousands of km out in space),
        // and the capture used to be "ok" anyway, so it fails the vantage.
        checkStationPark(v, cam, rec, "park", stationMisses);
        // Where the engine says the camera went (a station park's position
        // and look, an "aim":"sun" park's chosen look), so a later run with
        // another exe can repeat the exact pose.
        rec.camera_done = cam;
        // CLOCK FREEZE (2026-09-05): the 20-minute day turns the planet 0.3
        // degrees per second under a world-fixed camera, so two captures of
        // one vantage came out rotated about the nadir. Hold the clock still
        // from the park to the capture (the hour was just set by the park).
        req("showcase_request.json", { time_scale: "0" });
        await sleep((v.settle_s ?? 8) * 1000);
        // POST-PARK SHOWCASE (2026-09-27): a request that needs the camera
        // parked and the ground streamed in first. The dev build verb stands
        // pieces on the drawn terrain at a lat/lon (planet-built-shelter),
        // which read before the park would sample coarse, tile-less ground
        // and float or bury them. Sent after the settle, before the re-park.
        if (v.post_showcase) {
          req("showcase_request.json", v.post_showcase);
          await sleep((v.post_settle_s ?? 3) * 1000);
          log(`  post-park showcase sent: ${JSON.stringify(v.post_showcase)}`);
        }
        // RE-PARK, now UNCONDITIONAL (2026-08-21; was hold_altitude-only,
        // v0.1049 - that original reason still applies: gravity sinks a
        // low park during the settle). The new reason it runs for EVERY
        // vantage: the FIRST camera_request of a boot that pins "time"
        // lands with the clock/park inconsistent (~8 h early, dark
        // captures - the deterministic per-vantage darkness that burned
        // three sweeps on 2026-08-21), while a REPEATED identical request
        // lands lit at the pinned hour every time. hold_altitude vantages
        // never showed the bug precisely because they always re-parked.
        // Until the engine-side ordering is fixed (see the chip task on
        // the clock/park race), the double-send is the reliable protocol.
        {
          clearDone("camera_done.json");
          req("camera_request.json", v.camera);
          const rehold = await waitFile("camera_done.json", 60000);
          if (!rehold || rehold.ok !== true) throw new Error(`re-park: ${JSON.stringify(rehold)}`);
          checkStationPark(v, rehold, rec, "re-park", stationMisses);
          stationParkDone = rehold;
          // 6 s for plain vantages: if the FIRST park was displaced (the
          // clock/park race), the re-park is a big jump and the temporal
          // cloud map needs a few seconds to re-converge before the shot.
          await sleep(v.hold_altitude ? 900 : 6000);
        }
        // FINAL SHOWCASE (2026-09-27): a request that must land AFTER the
        // re-park, because the re-park would undo it: the dev "stand" verb
        // puts the eye inside a hut the post_showcase built
        // (planet-built-inside), which no camera park can do (a park sits
        // tens of metres over the ground).
        // A LIST is sent one request at a time, each followed by the settle
        // (Maps increment 1: open the map, THEN move the clock, so the map
        // has framed the ship before the ship moves).
        if (v.final_showcase) {
          for (const step of Array.isArray(v.final_showcase) ? v.final_showcase : [v.final_showcase]) {
            req("showcase_request.json", step);
            await sleep((v.final_settle_s ?? 4) * 1000);
            log(`  final showcase sent: ${JSON.stringify(step)}`);
          }
        }
        // PROBE AFTER (2026-11-21, game-setting-and-intro.md rung 2): a vantage with
        // `probe_after: true` records what the game reports right before its picture (the probe
        // the co-presence rig reads, debug/remote_players_request.json): where the camera ended
        // and the `wake` block (where the last respawn woke, the floor stood on, the room the HUD
        // names). scripts/verify-respawn.js judges it. A game without the probe answers nothing,
        // and the record says so.
        if (v.probe_after) {
          clearDone("remote_players_done.json");
          req("remote_players_request.json", { seconds: 0 });
          const pj = await waitFile("remote_players_done.json", 15000);
          // `household`: the live save's household (the probe's home_session), which the showcase
          // `household` verb changes (2026-11-21, verify-respawn's one-person homestead vantage).
          rec.probe = pj ? { camera_end: pj.camera_end ?? null, wake: pj.wake ?? null, household: (pj.home_session && pj.home_session.household) ?? null } : { error: "the game answered no probe" };
          log(`  probe: ${JSON.stringify(rec.probe).slice(0, 300)}`);
        }
        // Capture window opens: anyone else on this GPU from here to the last
        // shot below invalidates this vantage's timing numbers.
        const guardPre = guardBegin();
        clearDone("screenshot_done.json");
        req("screenshot_request.json", {});
        const shot = await waitFile("screenshot_done.json", 60000);
        if (!shot || shot.ok !== true) throw new Error(`screenshot: ${JSON.stringify(shot)}`);
        const srcPng = path.join(RIG, shot.path);
        const destName = `${v.id}.png`;
        fs.copyFileSync(srcPng, path.join(OUT, destName));
        rec.screenshot = destName;
        // CAPTURE-TIME STATION CHECK: the park checks above read the camera
        // a frame or two after it was placed; this one reads it at the moment
        // the picture was taken (screenshot_done's camera_home), so a camera
        // that drifted or let go of the station during the settle fails too.
        // The PNG is copied first so a failed vantage can still be looked at;
        // this is also where the park misses recorded above fail it.
        {
          // A final_showcase may move the eye on purpose (the "stand" verb),
          // so the capture-time camera is only judged without one.
          const cap = v.final_showcase
            ? { judged: false, ok: true, message: "final_showcase may move the camera on purpose" }
            : SP.judgeStationCapture(v.camera, stationParkDone, shot);
          if (cap.judged) {
            rec.station_capture_error_m = cap.error_m;
            log(`  capture: ${cap.message}`);
            if (!cap.ok) stationMisses.push(`capture: ${cap.message}`);
          } else if (v.camera && v.camera.station !== undefined) {
            log(`  capture: not checked (${cap.message})`);
          }
          if (stationMisses.length) {
            log(`  !! ${v.id}: STATION PARK MISSED; ${destName} is saved for inspection but is not the requested view.`);
            throw new Error(stationMisses.join(" | "));
          }
        }
        // TREE CARDS (BUG-301, 2026-11-14): the card counter at the capture rides in the manifest
        // for every vantage, and a vantage with `min_tree_cards` is judged on it (the verdict below).
        // No forest vantage looked at whether the card stage drew anything, so five days of bare
        // slopes behind the near models passed verify-runtime.
        {
          const tcv = TC.judgeTreeCards(v, shot);
          rec.tree_cards = { judged: tcv.judged, ok: tcv.ok, message: tcv.message, reading: shot.tree_cards === undefined ? null : shot.tree_cards };
          if (tcv.judged) log(`  tree cards: ${tcv.message}`);
        }
        // THE RING'S CLOCK (BUG-782): the hour the ship's ring is lit at, judged below.
        {
          const rcv = RC.judgeRingClock(v, shot);
          rec.ring_clock = rcv;
          if (rcv.judged) log(`  ring clock: ${rcv.message}`);
        }
        // PAIRED capture (environment program increment 2): a vantage
        // with `captures: 2` shoots again after `pair_gap_s`, producing
        // <id>-b.png. Stills cannot prove a temporal property, but a
        // PAIR bounds it: the static/boil gates compare the two frames
        // (same camera, seconds apart) and fail on churn the eye would
        // see as static. Named -b so every existing consumer of
        // <id>.png is untouched.
        if (v.captures === 2) {
          await sleep((v.pair_gap_s ?? 3) * 1000);
          clearDone("screenshot_done.json");
          req("screenshot_request.json", {});
          const shot2 = await waitFile("screenshot_done.json", 60000);
          if (!shot2 || shot2.ok !== true) throw new Error(`screenshot b: ${JSON.stringify(shot2)}`);
          fs.copyFileSync(path.join(RIG, shot2.path), path.join(OUT, `${v.id}-b.png`));
          rec.screenshot_b = `${v.id}-b.png`;
        }
        // MAP CENTRE (Maps increment 1, 2026-10-21): a vantage with
        // `map_centre` asks the game where the Maps canvas is
        // (debug/map_done.json), captures the map again with the ship left out
        // of its world layer ({"map_ship":"0"}), and judges the pixels that
        // changed (scripts/lib/map-centre-check.js): they are the ship, and
        // they must sit in the middle. `map_centre.expect: "fail"` marks a
        // control, which passes only by failing the check.
        if (v.map_centre) {
          // The costs as they stood at the capture, before the ship-less
          // renders below fold into them (the map at rest, for the cost table).
          keepCosts({ file: COSTS, since: gameStartedAt, dest: path.join(OUT, `${v.id}-costs-at-capture.json`), what: `${v.id} at its capture`, log });
          clearDone("map_done.json");
          req("showcase_request.json", { map: "report" });
          const withShip = await waitFile("map_done.json", 20000);
          if (!withShip) throw new Error("map centre: the game wrote no debug/map_done.json");
          clearDone("map_done.json");
          req("showcase_request.json", { map_ship: "0", map_report: "1" });
          const withoutShip = await waitFile("map_done.json", 20000);
          // With the world layer drawn, it must have re-rendered without the ship;
          // with none (the camera too far from the ship, as in the 2-hour control)
          // the second capture is the map as it is, and that is the comparison.
          if (!withoutShip || !withoutShip.world || (withoutShip.world.want === "Draw" && withoutShip.world.ship_drawn !== false)) {
            throw new Error(`map centre: the map did not render without the ship: ${JSON.stringify(withoutShip)}`);
          }
          await sleep(600);
          clearDone("screenshot_done.json");
          req("screenshot_request.json", {});
          const shotN = await waitFile("screenshot_done.json", 60000);
          if (!shotN || shotN.ok !== true) throw new Error(`map centre screenshot: ${JSON.stringify(shotN)}`);
          const noShip = `${v.id}-noship.png`;
          fs.copyFileSync(path.join(RIG, shotN.path), path.join(OUT, noShip));
          req("showcase_request.json", { map_ship: "1" });
          await sleep(1000); // read before the next vantage writes its own request
          fs.writeFileSync(path.join(OUT, `${v.id}-map.json`), JSON.stringify({ with_ship: withShip, without_ship: withoutShip }, null, 2));
          const check = MC.judgeFiles(path.join(OUT, destName), path.join(OUT, noShip), withShip.canvas_px, v.map_centre);
          const expect = v.map_centre.expect || "pass";
          const verdict = MC.vantageVerdict(check, expect);
          rec.map_centre = { ok: verdict.ok, expect, check_ok: check.ok, message: verdict.message, offset_frac: check.offset_frac ?? null, frac: check.frac ?? null };
          log(`  map centre: ${verdict.ok ? "ok" : "FAILED"}: ${verdict.message}`);
        }
        // MAP OVERVIEW (Maps increment 2, 2026-10-21): a vantage with
        // `map_overview` asks the game what the Solar System view drew
        // (debug/map_done.json: the star-sky world layer, belt points, orbits,
        // bodies, names, the symbols' own time) and judges it with the frame
        // costs captured with the picture (cpu.maps_symbology under 1 ms), in
        // scripts/lib/map-overview-check.js. `expect: "fail"` marks a control.
        if (v.map_overview) {
          clearDone("map_done.json");
          req("showcase_request.json", { map: "report" });
          const rep = await waitFile("map_done.json", 20000);
          if (!rep) throw new Error("map overview: the game wrote no debug/map_done.json");
          fs.writeFileSync(path.join(OUT, `${v.id}-map.json`), JSON.stringify(rep, null, 2));
          const costFile = freshCostFile(COSTS, gameStartedAt);
          const costs = costFile ? JSON.parse(fs.readFileSync(costFile, "utf8")) : null;
          const check = MO.judgeOverview(rep, v.map_overview, costs);
          const expect = v.map_overview.expect || "pass";
          const verdict = MO.vantageVerdict(check, expect);
          rec.map_overview = { ok: verdict.ok, expect, check_ok: check.ok, message: verdict.message };
          log(`  map overview: ${verdict.ok ? "ok" : "FAILED"}: ${verdict.message}`);
        }
        // MAP SHIP (Maps increment 3, 2026-10-22): a vantage with `map_ship`
        // asks the game what the ship view drew (debug/map_done.json's `ship`
        // block: the level shown, the rooms named, your dot, the plan's tiles)
        // and judges it (scripts/lib/map-ship-check.js). With `map_ship.edit`
        // (a build-editor console line and its footprint, ship metres) it then
        // makes that edit through the `console` verb, judges that the plan
        // dropped exactly the tiles under it, and captures the plan again once
        // they are baked again. `expect: "fail"` marks a control.
        if (v.map_ship) {
          clearDone("map_done.json");
          req("showcase_request.json", { map: "report" });
          const rep = await waitFile("map_done.json", 20000);
          if (!rep) throw new Error("map ship: the game wrote no debug/map_done.json");
          const expect = v.map_ship.expect || "pass";
          const check = MS.judgeShip(rep, v.map_ship);
          let verdict = MS.vantageVerdict(check, expect);
          const record = { report: rep };
          if (v.map_ship.edit && verdict.ok) {
            const before = (rep.ship && rep.ship.tiles && rep.ship.tiles.have) || [];
            req("showcase_request.json", { console: v.map_ship.edit.console });
            await sleep(1500);
            clearDone("map_done.json");
            req("showcase_request.json", { map: "report" });
            const after = await waitFile("map_done.json", 20000);
            record.after_edit = after;
            const edit = MS.judgeEdit(before, after && after.ship, v.map_ship.edit.footprint);
            verdict = edit.ok ? { ok: true, message: `${verdict.message}; edit: ${edit.message}` } : { ok: false, message: `EDIT: ${edit.message}` };
            log(`  map ship edit: ${edit.ok ? "ok" : "FAILED"}: ${edit.message}`);
            await sleep(2500); // the tiles under the edit, baked again (one a frame)
            clearDone("screenshot_done.json");
            req("screenshot_request.json", {});
            const shotE = await waitFile("screenshot_done.json", 60000);
            if (shotE && shotE.ok === true) {
              fs.copyFileSync(path.join(RIG, shotE.path), path.join(OUT, `${v.id}-after-edit.png`));
              rec.screenshot_after_edit = `${v.id}-after-edit.png`;
            }
          }
          fs.writeFileSync(path.join(OUT, `${v.id}-map.json`), JSON.stringify(record, null, 2));
          rec.map_ship = { ok: verdict.ok, expect, check_ok: check.ok, message: verdict.message };
          log(`  map ship: ${verdict.ok ? "ok" : "FAILED"}: ${verdict.message}`);
        }
        // PROFILE ATLAS DUMP (the far rung, perf increment 4): a vantage
        // with `dump_cloud_profile: true` asks the engine, after the
        // capture(s), to write every slice of the cloud PROFILE atlas as
        // raw RGBA8 PNGs (debug/cloud_profile_*.png: 54 window slices, 3
        // global slices, the calibration table; ipc.rs
        // poll_cloud_profile_dump_request). They are MOVED into
        // <out>/<id>-profile/ with the engine's dump.json (knob, ground
        // cell, flags) so scripts/cloud-profile-compare.js can diff the
        // reference bake (knob 9) against the analytic one (G1/G4). Moved,
        // not copied: the next dump cell must never pick up a stale slice.
        if (v.dump_cloud_profile) {
          clearDone("cloud_profile_done.json");
          req("cloud_profile_dump_request.json", {});
          const dd = await waitFile("cloud_profile_done.json", 120000);
          if (!dd || dd.ok !== true) throw new Error(`profile dump: ${JSON.stringify(dd)}`);
          const pdir = path.join(OUT, `${v.id}-profile`);
          fs.mkdirSync(pdir, { recursive: true });
          let moved = 0;
          for (const f of fs.readdirSync(DEBUG)) {
            if (/^cloud_profile_.*\.png$/.test(f)) {
              fs.renameSync(path.join(DEBUG, f), path.join(pdir, f));
              moved++;
            }
          }
          fs.writeFileSync(path.join(pdir, "dump.json"), JSON.stringify(dd, null, 2));
          rec.profile_dump = { dir: `${v.id}-profile`, files: moved, knob: dd.knob, flags: dd.flags };
          if (moved !== dd.files) log(`  !! profile dump: engine wrote ${dd.files} files, ${moved} moved`);
          log(`  profile atlas dumped: ${moved} files -> ${v.id}-profile/ (knob ${dd.knob}, flags ${dd.flags})`);
        }
        // GROUND PROBE (BUG-156, 2026-10-05): a vantage with `ground_probe`
        // asks the game, right after the capture, where every near tree's
        // base and the eye stand against the ground drawn under them
        // (src/engine/tree_ground.rs), keeps the readout beside the PNG as
        // <id>-tree-ground.json, and judges it (scripts/lib/tree-ground-check.js):
        // a tree floating over the drawn ground, or an eye not standing on it,
        // fails the vantage once its picture is saved.
        if (v.ground_probe) {
          const tgPath = path.join(DEBUG, "tree_ground.json");
          if (fs.existsSync(tgPath)) fs.unlinkSync(tgPath);
          req("showcase_request.json", { tree_ground: "1" });
          const tg = await waitFile("tree_ground.json", 30000);
          if (!tg) throw new Error("ground probe: the game wrote no debug/tree_ground.json");
          fs.writeFileSync(path.join(OUT, `${v.id}-tree-ground.json`), JSON.stringify(tg, null, 2));
          const verdict = TG.judgeTreeGround(tg, v.ground_probe);
          rec.ground_probe = { ok: verdict.ok, failures: verdict.failures, ...verdict.summary };
          log(`  ground probe: ${verdict.ok ? "ok" : "FAILED"} ${JSON.stringify(verdict.summary)}`);
          for (const f of verdict.failures) log(`  !! ground probe: ${f}`);
        }
        // SHORE PROBE (whole-Earth maps rung 1, 2026-11-09, docs/design/whole-earth-maps.md 5.5):
        // a vantage with `shore_probe` asks the game for the ground along its transect (the walk
        // oracle, the drawn patch, the raw land layer and the coastline data's class every 2.5 m;
        // src/engine/shore_probe.rs), keeps the readout beside the PNG as <id>-shore.json, and
        // judges it (scripts/lib/shore-probe-check.js): a wall, a dry harbour, a lost cliff, a
        // steep beach or a seam fails the vantage once its picture is saved; ends on the wrong
        // side of the coast fail it as MISCONFIGURED.
        if (v.shore_probe) {
          const spPath = path.join(DEBUG, "shore_probe.json");
          if (fs.existsSync(spPath)) fs.unlinkSync(spPath);
          const sp = v.shore_probe;
          const ends = Array.isArray(sp.along_water) ? sp.along_water : [sp.land, sp.water];
          req("showcase_request.json", { shore_probe: ends.map((e) => e.join(",")).join(";"), shore_step_m: String(sp.step_m || 2.5) });
          const readout = await waitFile("shore_probe.json", 30000);
          if (!readout) throw new Error("shore probe: the game wrote no debug/shore_probe.json");
          fs.writeFileSync(path.join(OUT, `${v.id}-shore.json`), JSON.stringify(readout, null, 2));
          const verdict = SP2.judgeShore(readout, sp);
          rec.shore_probe = { ok: verdict.ok, misconfigured: verdict.misconfigured, failures: verdict.failures, notes: verdict.notes, rules: verdict.rules, coast: verdict.coast };
          log(`  shore probe: ${SP2.summarize(verdict)}`);
          for (const f of verdict.failures) log(`  !! shore probe: ${f}`);
          for (const n of verdict.notes) log(`  .. shore probe: ${n}`);
        }
        // FOOT PROBE (character animation rung 2a, 2026-11-09, character-animation.md section 4): a
        // vantage with `foot_probe` asks the game to watch every near body's DRAWN feet against the
        // ground for `secs` (src/engine/foot_probe.rs), keeps the readout beside the PNG as
        // <id>-feet.json, and judges it (scripts/lib/foot-probe-check.js): a planted foot in a tread
        // or hovering over the ground fails the vantage; flat ground under a stair vantage fails it
        // as MISCONFIGURED.
        if (v.foot_probe) {
          const fp = v.foot_probe;
          const fpPath = path.join(DEBUG, "foot_probe.json");
          if (fs.existsSync(fpPath)) fs.unlinkSync(fpPath);
          const secs = typeof fp.secs === "number" ? fp.secs : 1.5;
          req("showcase_request.json", { foot_probe: String(secs) });
          const readout = await waitFile("foot_probe.json", 30000 + secs * 1000);
          if (!readout) throw new Error("foot probe: the game wrote no debug/foot_probe.json");
          fs.writeFileSync(path.join(OUT, `${v.id}-feet.json`), JSON.stringify(readout, null, 2));
          const verdict = FP2.judgeFeet(readout, fp);
          rec.foot_probe = { ok: verdict.ok, misconfigured: verdict.misconfigured, failures: verdict.failures, notes: verdict.notes, rules: verdict.rules };
          log(`  foot probe: ${FP2.summarize(verdict)}`);
          for (const f of verdict.failures) log(`  !! foot probe: ${f}`);
          for (const n of verdict.notes) log(`  .. foot probe: ${n}`);
        }
        // ANCHOR PROBE (character animation rung 2b, 2026-11-10, character-animation.md section 17):
        // a vantage with `anchor_probe` asks the game to watch every near person in an interaction
        // (and the first-person eye) for `secs` (src/engine/anchor_probe.rs), keeps the readout beside
        // the PNG as <id>-anchors.json, and judges it (scripts/lib/anchor-probe-check.js): hips off
        // THIS seat, a hand off its rung or the work surface, the first-person head drawn round the eye
        // fail the vantage. `armed: true` means the vantage's own final showcase already asked for the
        // probe (a moment that passes, a door swinging open), so this only waits for the file.
        if (v.anchor_probe) {
          const ap = v.anchor_probe;
          const apPath = path.join(DEBUG, "anchor_probe.json");
          const secs = typeof ap.secs === "number" ? ap.secs : 1.5;
          if (!ap.armed) {
            if (fs.existsSync(apPath)) fs.unlinkSync(apPath);
            req("showcase_request.json", { anchor_probe: String(secs) });
          }
          const readout = await waitFile("anchor_probe.json", 30000 + secs * 1000);
          if (!readout) throw new Error("anchor probe: the game wrote no debug/anchor_probe.json");
          fs.writeFileSync(path.join(OUT, `${v.id}-anchors.json`), JSON.stringify(readout, null, 2));
          const verdict = AP2.judgeAnchors(readout, ap);
          rec.anchor_probe = { ok: verdict.ok, misconfigured: verdict.misconfigured, failures: verdict.failures, notes: verdict.notes, rules: verdict.rules };
          log(`  anchor probe: ${AP2.summarize(verdict)}`);
          for (const f of verdict.failures) log(`  !! anchor probe: ${f}`);
          for (const n of verdict.notes) log(`  .. anchor probe: ${n}`);
        }
        // MIRROR PROBE (2026-11-21, docs/design/mirrors.md): a vantage with `mirror_probe` asks the
        // game to count, for `secs`, the reflection passes the renderer draws and the frames (the
        // showcase `mirror_probe`, src/engine/mirrors.rs), keeps the readout beside the PNG as
        // <id>-mirror.json, and judges it (scripts/lib/mirror-check.js): `expect: "reflects"` wants a
        // pass on (nearly) every frame, `expect: "none"` not one. With `figure: true` it then
        // photographs the view again with the player left out of the reflection ({"mirror_me":"0"},
        // <id>-mirror-hidden.png) and judges the pixels that changed inside the glass's box (the
        // body) against those outside it (nothing else may change): the copresence judge's
        // shown/hidden method.
        if (v.mirror_probe) {
          const mp = v.mirror_probe;
          const mpPath = path.join(DEBUG, "mirror_probe.json");
          if (fs.existsSync(mpPath)) fs.unlinkSync(mpPath);
          const secs = typeof mp.secs === "number" ? mp.secs : 1.0;
          req("showcase_request.json", { mirror_probe: String(secs) });
          const probe = await waitFile("mirror_probe.json", 30000 + secs * 1000);
          if (!probe) throw new Error("mirror probe: the game wrote no debug/mirror_probe.json");
          fs.writeFileSync(path.join(OUT, `${v.id}-mirror.json`), JSON.stringify(probe, null, 2));
          let hiddenName = null;
          if (mp.figure) {
            req("showcase_request.json", { mirror_me: "0" });
            await sleep((mp.hidden_settle_s ?? 1.5) * 1000);
            clearDone("screenshot_done.json");
            req("screenshot_request.json", {});
            const shotH = await waitFile("screenshot_done.json", 60000);
            if (!shotH || shotH.ok !== true) throw new Error(`mirror hidden screenshot: ${JSON.stringify(shotH)}`);
            hiddenName = `${v.id}-mirror-hidden.png`;
            fs.copyFileSync(path.join(RIG, shotH.path), path.join(OUT, hiddenName));
            req("showcase_request.json", { mirror_me: "1" });
            await sleep(1000); // read before the next vantage writes its own request
          }
          const verdict = MP.judgeMirror({ probe, opts: mp, shownPath: hiddenName ? path.join(OUT, destName) : null, hiddenPath: hiddenName ? path.join(OUT, hiddenName) : null });
          rec.mirror_probe = { ok: verdict.ok, misconfigured: verdict.misconfigured, failures: verdict.failures, notes: verdict.notes, change: verdict.change, passes: probe.passes, frames: probe.frames };
          log(`  mirror probe: ${MP.summarize(verdict)}`);
        }
        // ON/OFF PROBE (2026-12-23): a vantage with `off_probe` is photographed again with one feature
        // off (<id>-off.png), and the pixels that changed the way that feature must change them are
        // counted (scripts/lib/off-check.js): lamp shadows, bounced light, a light you carry.
        if (v.off_probe) {
          const op = v.off_probe;
          const wrong = OC.misconfigured(op);
          if (wrong) throw new Error(`off probe (MISCONFIGURED): ${wrong}`);
          req("showcase_request.json", op.off);
          await sleep((op.settle_s ?? 3) * 1000);
          clearDone("screenshot_done.json");
          req("screenshot_request.json", {});
          const shotOff = await waitFile("screenshot_done.json", 60000);
          if (!shotOff || shotOff.ok !== true) throw new Error(`off probe screenshot: ${JSON.stringify(shotOff)}`);
          const offName = `${v.id}-off.png`;
          fs.copyFileSync(path.join(RIG, shotOff.path), path.join(OUT, offName));
          req("showcase_request.json", OC.back(op, v.showcase));
          await sleep(1000); // read before the next vantage writes its own request
          rec.off_probe = OC.judgeFiles(path.join(OUT, destName), path.join(OUT, offName), op);
          log(`  on/off probe: ${OC.summarize(rec.off_probe)}`);
        }
        // BED PROBE (whole-Earth maps, the rung between 2 and 3, 2026-11-09, whole-earth-maps.md
        // 6.1 and 6.2): a vantage with `bed_probe` asks the game for a road's cross-section or a
        // building's footing (src/engine/bed_probe.rs), keeps it beside the PNG as <id>-bed.json,
        // and judges it (scripts/lib/bed-probe-check.js): a ribbon buried or floating on a side
        // slope, a house sunk into a hill or standing on a buried skirt fails the vantage; a flat
        // street or lot fails it as MISCONFIGURED.
        if (v.bed_probe) {
          const bpPath = path.join(DEBUG, "bed_probe.json");
          if (fs.existsSync(bpPath)) fs.unlinkSync(bpPath);
          const bp = v.bed_probe;
          const at = bp.road || bp.building;
          req("showcase_request.json", { bed_probe: `${bp.road ? "road" : "building"};${at.join(",")}` });
          const readout = await waitFile("bed_probe.json", 30000);
          if (!readout) throw new Error("bed probe: the game wrote no debug/bed_probe.json");
          fs.writeFileSync(path.join(OUT, `${v.id}-bed.json`), JSON.stringify(readout, null, 2));
          const verdict = BP2.judgeBeds(readout, bp);
          rec.bed_probe = { ok: verdict.ok, misconfigured: verdict.misconfigured, failures: verdict.failures, notes: verdict.notes, rules: verdict.rules };
          log(`  bed probe: ${BP2.summarize(verdict)}`);
          for (const f of verdict.failures) log(`  !! bed probe: ${f}`);
          for (const n of verdict.notes) log(`  .. bed probe: ${n}`);
        }
        // Capture window closes. Marks rec.contaminated when a foreign
        // instance was up at either end.
        guardEnd(rec, guardPre);
        rec.fps = typeof shot.fps === "number" ? Math.round(shot.fps * 10) / 10 : null;
        rec.frame_ms = typeof shot.frame_ms_avg === "number" ? Math.round(shot.frame_ms_avg * 10) / 10 : null;
        // Capture WIDTH x HEIGHT from the PNG IHDR (bytes 16-23). Several
        // vantage gates are resolution dependent (the backlit-canopy gate
        // reads 0.448/22.8% at 2560x1387 and 0.211/35.3% at 1280x720 on the
        // SAME build), so a manifest without the width makes those readings
        // unjudgeable after the fact.
        //
        // ROOT CAUSE OF THE 1280x720 CAPTURES, corrected 2026-08-02: it was
        // never "a second rig running concurrently". Every launch asks for
        // with_maximized(true), but winit can only apply MAXIMIZED through
        // ShowWindow, and since v0.1081 a background launch is created hidden
        // and shown by launch_focus::show_window_behind (SW_SHOWNOACTIVATE),
        // which never carried the maximize -- so the window opened at the
        // with_inner_size fallback of 1280x720 while `just play` opened
        // maximized at 2560x1387. It was deterministic, not a race: EVERY
        // background sweep captured 1280x720. Fixed in v0.1095 by sizing the
        // window to the monitor work area with SWP_NOACTIVATE.
        try {
          const hdr = Buffer.alloc(24);
          const fd = fs.openSync(srcPng, "r");
          fs.readSync(fd, hdr, 0, 24, 0);
          fs.closeSync(fd);
          rec.capture_w = hdr.readUInt32BE(16);
          rec.capture_h = hdr.readUInt32BE(20);
        } catch { /* dimensions stay absent rather than wrong */ }
        // A low-impact boot check (--boot-check beside the operator's program) captures at the
        // small window the game confirmed it opened (lib/game-launch.js), not the full one.
        const lowWin = game.low_impact && game.low_impact.confirmed && Array.isArray(game.low_impact.confirmed.window) ? game.low_impact.confirmed.window : null;
        const expectW = lowWin ? lowWin[0] : EXPECT_W;
        rec.expect_w = expectW || null;
        // A blind sweep must not be mistakable for a baseline.
        if (expectW && rec.capture_w !== expectW) {
          rec.ok = false;
          rec.error = `WRONG CAPTURE WIDTH: ${rec.capture_w}x${rec.capture_h}, expected ${expectW} wide`;
          log(`  !! ${rec.id}: WRONG CAPTURE WIDTH ${rec.capture_w}x${rec.capture_h} (expected ${expectW} wide).`);
          log(`  !! Resolution-dependent gates (backlit canopy, crown gap, canopy overdraw) CANNOT be`);
          log(`  !! baselined from this capture. Check that the window maximized: game.log should carry`);
          log(`  !! "focus: ... maximized-without-activating to the work area". Pass --width ${rec.capture_w} to accept it.`);
        } else {
          rec.ok = true;
          log(`  captured ${destName}  (${rec.fps} fps / ${rec.frame_ms} ms, ${rec.capture_w}x${rec.capture_h})`);
          // Per-vantage GPU pass costs (present when the sweep env carries
          // HUMANITY_FRAME_COSTS=1): the perf arc gates read gpu.cloud_screen
          // from these, not the manifest fps (2026-09-05, perf day 0).
          keepCosts({ file: COSTS, since: gameStartedAt, dest: path.join(OUT, `${v.id}-costs.json`), what: v.id, log });
        }
        // A low-impact boot (verify-runtime beside the operator's GPU-heavy program) draws fewer
        // trees on purpose, so the card floor is a picture judgment it cannot meet: report it, do
        // not fail on it (2026-12-02: 783 of 1000 failed v0.1584.0's boot check twice beside his game).
        if (rec.ok && rec.tree_cards && rec.tree_cards.judged && !rec.tree_cards.ok) {
          if (BOOT_PLAN && BOOT_PLAN.lowImpact) {
            log(`  note (low impact, not judged): TREE CARDS: ${rec.tree_cards.message}`);
          } else {
            rec.ok = false;
            rec.error = `TREE CARDS: ${rec.tree_cards.message}`;
          }
        }
        if (rec.ok && rec.ring_clock && !rec.ring_clock.ok) {
          rec.ok = false;
          rec.error = `RING CLOCK: ${rec.ring_clock.message}`;
        }
        if (rec.ok && rec.ground_probe && !rec.ground_probe.ok) {
          rec.ok = false;
          rec.error = `GROUND PROBE: ${rec.ground_probe.failures.join(" | ")}`;
        }
        if (rec.ok && rec.shore_probe && !rec.shore_probe.ok) {
          rec.ok = false;
          rec.error = `SHORE PROBE: ${rec.shore_probe.failures.join(" | ")}`;
        }
        if (rec.ok && rec.foot_probe && !rec.foot_probe.ok) {
          rec.ok = false;
          rec.error = `FOOT PROBE: ${rec.foot_probe.failures.join(" | ")}`;
        }
        if (rec.ok && rec.anchor_probe && !rec.anchor_probe.ok) {
          rec.ok = false;
          rec.error = `ANCHOR PROBE: ${rec.anchor_probe.failures.join(" | ")}`;
        }
        if (rec.ok && rec.mirror_probe && !rec.mirror_probe.ok) {
          rec.ok = false;
          rec.error = `MIRROR PROBE: ${rec.mirror_probe.failures.join(" | ")}`;
        }
        if (rec.ok && rec.off_probe && !rec.off_probe.ok) {
          rec.ok = false;
          rec.error = `ON/OFF PROBE: ${rec.off_probe.failures.join(" | ")}`;
        }
        if (rec.ok && rec.bed_probe && !rec.bed_probe.ok) {
          rec.ok = false;
          rec.error = `BED PROBE: ${rec.bed_probe.failures.join(" | ")}`;
        }
        if (rec.ok && rec.map_centre && !rec.map_centre.ok) {
          rec.ok = false;
          rec.error = `MAP CENTRE: ${rec.map_centre.message}`;
        }
        if (rec.ok && rec.map_overview && !rec.map_overview.ok) {
          rec.ok = false;
          rec.error = `MAP OVERVIEW: ${rec.map_overview.message}`;
        }
        if (rec.ok && rec.map_ship && !rec.map_ship.ok) {
          rec.ok = false;
          rec.error = `MAP SHIP: ${rec.map_ship.message}`;
        }
        // A page a final_showcase opened stays open into the next vantage,
        // which would then capture the page instead of the world (and the
        // Maps page carried its dev turn into the next map vantage,
        // 2026-10-21). Close it once this vantage's captures, gates and costs
        // file are done.
        const steps = v.final_showcase ? (Array.isArray(v.final_showcase) ? v.final_showcase : [v.final_showcase]) : [];
        const pagesOpened = steps.map((s) => s.page).filter(Boolean);
        if (pagesOpened.length && pagesOpened[pagesOpened.length - 1] !== "none") {
          req("showcase_request.json", { page: "none" });
          await sleep(1000);
        }
      } catch (e) {
        rec.error = String(e.message || e);
        log(`  FAILED: ${rec.error}`);
      }
      // The journal: this vantage's mark always, and when it failed, what the game recorded since
      // (warnings and errors, panics, hitches, the world, the connection), into the manifest and the
      // log, so the failure arrives with its context (dev_play_journal reads the same folder).
      const journalDir = path.join(RIG, "journal");
      const mark = PJ.markFor(journalDir, v.id, markSentAt - 5000);
      if (mark) {
        rec.journal_mark = mark.n;
        if (!rec.ok) {
          const events = PJ.eventsBetween(journalDir, mark.t, Infinity, ["log", "panic", "frame", "world", "net"]).slice(-40);
          rec.journal = events.map(PJ.eventLine);
          log(`  journal since mark ${mark.n} (${journalDir}): ${events.length} event(s)`);
          for (const line of rec.journal.slice(-12)) log(`    ${line}`);
        }
      }
      results.push(rec);
    }
  } finally {
    if (!KEEP_OPEN) kill();
  }

  const logText = fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "";
  const panics = (logText.match(/PANIC/g) || []).length;
  // BUILT-IN DATA (BUG-133): a data file the loader could not use from the
  // tree (missing, or it does not parse) was served from the exe's own copy.
  // The run is then not about this tree, whatever it captured.
  const builtinData = GL.builtinDataLines(logText);

  // --shipped-assets is only meaningful if the engine actually resolved the
  // rig's data dir AND actually fell back to procedural geometry for the
  // photoscan species. Two prior attempts LOOKED like shipped runs and were
  // silently loading all 62 photoscans out of the repo, so this is asserted,
  // not assumed.
  let shipped_ok = null;
  if (SHIPPED_ASSETS) {
    const wantDataDir = path.join(RIG, "data").toLowerCase().replace(/\//g, "\\");
    const dataLine = (logText.match(/AssetManager: data directory = (.+)/) || [])[1];
    const dataDirOk =
      !!dataLine && dataLine.trim().toLowerCase().replace(/\//g, "\\") === wantDataDir;
    const fallbacks = (logText.match(/procedural fallback built \(shipped-build path\)/g) || []).length;
    shipped_ok = dataDirOk && fallbacks > 0;
    if (!dataDirOk) {
      log(`  !! NOT A SHIPPED BUILD: AssetManager resolved "${dataLine || "(no line in log)"}"`);
      log(`  !! expected "${path.join(RIG, "data")}" -- the repo's assets/models/ is still attached.`);
    }
    if (fallbacks === 0) {
      log(`  !! NOT A SHIPPED BUILD: zero "[NearTree] ... procedural fallback built (shipped-build path)" lines.`);
      log(`  !! The photoscan species loaded their glTF, so this run measured a dev build.`);
    }
    if (shipped_ok) log(`shipped-assets confirmed: rig data dir + ${fallbacks} procedural fallback lines`);
  }

  // Did the RUN change any setting it started from? The engine rewrites
  // config.json whenever a setting is applied, and any key GuiState does not
  // round-trip would quietly revert to its default mid-sweep - which would make
  // the pre-boot record a lie. Cheap to check, so check it.
  const postRun = G.readConfig(G.rigConfigPath(RIG));
  const postSnap = G.snapshotGraphics(postRun.cfg);
  let graphicsChanged = null;
  if (gfx.graphics && postRun.ok) {
    const changed = {};
    for (const [k, before] of Object.entries(gfx.graphics)) {
      if (k in postSnap.values && postSnap.values[k] !== before) {
        changed[k] = { before, after: postSnap.values[k] };
      }
    }
    if (Object.keys(changed).length) {
      graphicsChanged = changed;
      log(`  !! THE RUN CHANGED ITS OWN GRAPHICS SETTINGS mid-sweep:`);
      for (const [k, d] of Object.entries(changed)) {
        log(`  !!   ${k.padEnd(24)} ${G.fmt(d.before)} -> ${G.fmt(d.after)}`);
      }
      log(`  !! manifest.graphics records the values this sweep STARTED at; captures taken`);
      log(`  !! after the change did not use them. Check ${gfx.graphics_config_path}.`);
    }
  }

  const manifest = {
    stamp,
    exe: EXE_SRC,
    rig: RIG,
    // WHICH BINARY (BUG-133): what the freshness gate judged, the copy that
    // booted (byte-identical, checked), and, for a deliberate other-build run,
    // the --allow-other-build record. verify-runtime reads other_build from here.
    binary: bootRecord(FRESH, path.join(RIG, PLAT.EXE_NAME)),
    ...(OTHER_BUILD ? { other_build: OTHER_BUILD } : {}),
    shipped_assets: SHIPPED_ASSETS,
    shipped_ok,
    expect_w: EXPECT_W || null,
    // LOW IMPACT (2026-10-22, lib/rig-needs.js): set only for a --boot-check beside the operator's
    // program. perf-report.js refuses to grade such a sweep: its frame times are not the game's.
    boot_check: BOOT_CHECK,
    low_impact: RN.recordFromRig(BOOT_PLAN, RIG),
    panics,
    // Lines of game.log where a loader served the copy built into the exe
    // instead of the tree's data file; any at all fails the sweep.
    builtin_data: builtinData,
    // DXC or FXC, by the game's own test (the pair beside the rig's exe;
    // lib/game-launch.js). FXC's pipeline build takes minutes: every boot time
    // and frame time in a sweep on it is FXC's before it is the build's.
    shader_compiler: game.shader_compiler,
    // Whether the game's window was hidden from the operator's screen, as the window itself reports
    // (lib/window-state.js; src/engine/rig_window.rs). failed: meant hidden and not.
    window: windowCheck,
    captured: results.filter((r) => r.ok).length,
    total: results.length,
    // ONE-MACHINE provenance for this run. `contaminated` counts vantages whose
    // capture window overlapped another renderer or a build; perf-report.js
    // refuses to grade those. `pre_boot_wait_s` is how long the pre-boot wait
    // held: nonzero means somebody else had this machine minutes ago.
    contaminated: results.filter((r) => r.contaminated).length,
    machine_guard: {
      own_pid: pid,
      watched: MG.WATCHED,
      pre_boot_wait_s: preBoot.waited_s,
      pre_boot_free: preBoot.free,
      pre_boot_blockers: preBoot.blockers.map((p) => ({ pid: p.pid, name: p.name, exe: p.exe })),
    },
    ...gfx,
    graphics_changed_during_run: graphicsChanged,
    // The ladder spec rides along so ladder-score.mjs can score a sweep
    // dir with no other inputs (and so an archived sweep stays scoreable
    // after the spec evolves).
    ladder: LADDER ? spec.ladder : undefined,
    vantages: results,
  };
  fs.writeFileSync(path.join(OUT, "manifest.json"), JSON.stringify(manifest, null, 2));
  log(`manifest -> ${path.join(OUT, "manifest.json")}`);
  log(`captured ${manifest.captured}/${manifest.total}, panics=${panics}, built-in data=${builtinData.length}`);
  if (OTHER_BUILD) log(otherBuildNotice(OTHER_BUILD));
  if (builtinData.length) log(GL.builtinDataRefusal(builtinData));
  // Loud at the END too: the tail of the log is what an agent or a tired
  // operator actually reads before writing a number down.
  if (manifest.contaminated) {
    log(`!! ${manifest.contaminated} of ${manifest.total} vantage(s) CONTAMINATED - another renderer or a`);
    log(`!! build shared this machine during their capture windows. Their fps / frame_ms / cpu.* / gpu.*`);
    log(`!! figures are NOT readings of this build; perf-report.js will refuse to grade them. Re-run when`);
    log(`!! the machine is free (the guard now waits for you before booting):`);
    log(`!!   ${PLAT.listCommand("humanityos")}`);
    log(`!!   ${PLAT.listCommand("cargo")}   &&  ${PLAT.listCommand("rustc")}`);
  } else if (preBoot.waited_s > 0) {
    log(`machine guard: waited ${preBoot.waited_s} s before boot, clean capture windows after that.`);
  }
  // Repeat the provenance at the END too: the tail of the log is what an agent
  // or a tired operator actually reads before writing down a verdict.
  const gfxCount = Object.keys(manifest.graphics || {}).length;
  if (manifest.graphics_source === "operator-mirrored") {
    log(`graphics: OPERATOR-MIRRORED (${gfxCount} settings recorded in manifest.graphics)`);
  } else if (manifest.graphics_source === "rig-config-matches-operator") {
    log(`graphics: rig config, already equal to the operator's visual settings`);
    log(`          (${gfxCount} settings recorded in manifest.graphics)`);
  } else {
    log(`graphics: RIG DEFAULTS, not the operator's settings (${gfxCount} settings recorded in`);
    log(`          manifest.graphics). Re-run with --operator-config before calling any visual`);
    log(`          effect absent, weak, or fixed.`);
  }
  // Stable pointer to the newest sweep for the workflow + perf report.
  fs.writeFileSync(path.join(RIG, "latest-sweep.txt"), OUT);
  const clean =
    manifest.captured === manifest.total &&
    panics === 0 &&
    builtinData.length === 0 &&
    !windowCheck.failed &&
    (shipped_ok === null || shipped_ok);
  process.exit(clean ? 0 : 2);
}

main().catch((e) => {
  console.error(`[sweep] fatal: ${e.stack || e}`);
  process.exit(1);
});
