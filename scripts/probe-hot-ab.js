// Same-boot A/B driver through the megashader hot reload.
//
// Precondition: `node scripts/probe-sweep.js --only <v> --keep-open ...` has
// booted the rig exe, entered the world and left it running. Afterwards kill
// that instance by the pid in .probe-rig/probe_pid.txt (taskkill /T /F).
//
//   node scripts/probe-hot-ab.js <plan.json> <outdir>
//
// Why: two boots differ (cloud advection, streaming, the first-capture state),
// so a small shader effect needs both arms in ONE boot. Put a repeat of the
// first arm LAST: its distance from the first is the same-boot floor. And
// make one arm a positive control (tint at the LAST write) before trusting a
// null result. Written 2026-09-27 (the ocean stripe and reg.tint A/Bs).
// The checkout may be CRLF (core.autocrlf); patches are written with "\n"
// and matched against the file's own line endings.
//
// plan = { pins: {showcase pins applied to every vantage},
//          vantages: ["id from tests/visual/vantages.json" | {id, camera, showcase, settle_s, hold_altitude}],
//          arms: [{name, patches: [{file (a shader, or data the game reads again), find, replace, count?}], showcase?: {pins for this arm only}, settle_s?}],
//          shot?: {width, height}, same_park?: true, same_picture?: {looks} }
// An arm's `showcase` is merged LAST, so it wins over the plan and vantage
// pins: it is how an arm flips a runtime switch instead of a shader (such
// as `present_dither`). An arm with no patches
// and a showcase needs no reload. `shot` asks every capture for a hi-res
// off-screen render instead of the window grab.
//
// `same_park: true` parks each vantage ONCE and takes every arm there in
// turn (vantage-major), instead of re-parking per arm. Measured 2026-09-27:
// two re-parked captures of the SAME arm in one boot differed in 18 to 33
// percent of pixels (a re-park never lands exactly where the last one did),
// which drowns a bit-exact claim; consecutive captures of one park differ
// only where the scene itself moves. In this mode an arm's showcase is sent
// on its own, so every arm must set its switch explicitly (it persists),
// and `settle_s` (default 2.5) is how long to wait after it before the
// capture: the frame-cost EMA needs a few seconds of frames at the new
// setting, so a cost A/B asks for about 8.
// `same_picture` (with `same_park`): at each vantage, before the arms, the game draws one moment several ways within one frame
// and holds the pictures against each other itself, one direction a frame (src/engine/same_picture.rs); the answer is
// same__<id>.json. scripts/same-picture.js uses it.
// Every arm starts from the ORIGINAL file text captured at start, applies its
// patches (each `find` must occur exactly `count` (default 1) times, or the
// arm is refused: a patch that silently did not apply is the classic null
// result), writes, waits for a NEW "[HotReload] megashader reassembled" line,
// then runs the rig's vantage protocol and captures <arm>__<id>.png.
// Originals are restored at the end (and on any error).
const fs = require("fs");
const path = require("path");
const { STICKY_PIN_RESETS, DIAG_RESETS } = require("./lib/showcase-pins.js");
const WR = require("./lib/write-request.js");

const REPO = path.resolve(__dirname, "..");
const RIG = path.join(REPO, ".probe-rig");
const DEBUG = path.join(RIG, "debug");
const LOG = path.join(RIG, "logs", "game.log");
const plan = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const OUT = path.resolve(process.argv[3]);
fs.mkdirSync(OUT, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (m) => console.log(`[ab] ${m}`);

const spec = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "visual", "vantages.json"), "utf8"));
const vantages = plan.vantages.map((v) => {
  if (typeof v !== "string") return v;
  const f = spec.vantages.find((x) => x.id === v);
  if (!f) throw new Error(`no vantage ${v}`);
  return f;
});

// Written whole, through the one shared writer (scripts/lib/write-request.js): a side file
// renamed into place. A plain write can be read EMPTY by the game's next frame, which deletes
// it, and the request is lost with no error (verify-falls lost one so on 2026-10-20).
function req(name, body) {
  WR.writeRequest(path.join(DEBUG, name), body);
}
function clearDone(n) {
  const p = path.join(DEBUG, n);
  if (fs.existsSync(p)) fs.unlinkSync(p);
}
async function waitFile(name, ms) {
  const p = path.join(DEBUG, name);
  const t0 = Date.now();
  while (Date.now() - t0 < ms) {
    if (fs.existsSync(p)) {
      try { return JSON.parse(fs.readFileSync(p, "utf8")); } catch { /* half-written */ }
    }
    await sleep(300);
  }
  return null;
}
const logText = () => (fs.existsSync(LOG) ? fs.readFileSync(LOG, "utf8") : "");
const count = (s, re) => (s.match(re) || []).length;

const files = new Set();
for (const a of plan.arms) for (const p of a.patches || []) files.add(p.file);
const originals = {};
for (const f of files) originals[f] = fs.readFileSync(path.join(REPO, f), "utf8");

function armText(arm) {
  const out = Object.assign({}, originals);
  for (const p of arm.patches || []) {
    const want = p.count ?? 1;
    // The checkout may be CRLF (core.autocrlf): match the file's own endings.
    const crlf = out[p.file].includes("\r\n");
    const find = crlf ? p.find.replace(/\r?\n/g, "\r\n") : p.find;
    const repl = crlf ? p.replace.replace(/\r?\n/g, "\r\n") : p.replace;
    const n = out[p.file].split(find).length - 1;
    if (n !== want) throw new Error(`arm ${arm.name}: patch find occurs ${n}x (want ${want}) in ${p.file}: ${p.find.slice(0, 80)}`);
    out[p.file] = out[p.file].split(find).join(repl);
  }
  return out;
}

async function applyAndReload(texts, label) {
  const changed = [...files].filter((f) => fs.readFileSync(path.join(REPO, f), "utf8") !== texts[f]);
  if (!changed.length) { log(`${label}: shader unchanged, no reload needed`); return; }
  // A data file the game reads again when it is saved (data/ship/sunline.ron, data/lighting/) says nothing in the
  // log that is the same for all of them: the arm's settle_s is the wait.
  if (!changed.some((f) => f.endsWith(".wgsl"))) {
    for (const f of changed) fs.writeFileSync(path.join(REPO, f), texts[f]);
    log(`${label}: ${changed.join(", ")} saved`);
    return;
  }
  const before = logText();
  const ok0 = count(before, /\[HotReload\] megashader reassembled/g);
  const bad0 = count(before, /\[HotReload\].*(REJECTED|failed|missing)/g);
  for (const f of files) fs.writeFileSync(path.join(REPO, f), texts[f]);
  const t0 = Date.now();
  while (Date.now() - t0 < 120000) {
    await sleep(500);
    const t = logText();
    if (count(t, /\[HotReload\].*(REJECTED|failed|missing)/g) > bad0) {
      const line = t.split("\n").filter((l) => /\[HotReload\].*(REJECTED|failed|missing)/.test(l)).pop();
      throw new Error(`${label}: hot reload REJECTED: ${line}`);
    }
    if (count(t, /\[HotReload\] megashader reassembled/g) > ok0) {
      const line = t.split("\n").filter((l) => /megashader reassembled/.test(l)).pop();
      log(`${label}: ${line.trim().slice(-110)}`);
      await sleep(1500);
      return;
    }
  }
  throw new Error(`${label}: no [HotReload] reassembled line within 120 s`);
}

async function capture(v, arm, armShowcase) {
  await park(v, armShowcase);
  await shoot(v, arm);
}

async function park(v, armShowcase) {
  const sc = Object.assign(
    // Every sticky pin released (scripts/lib/showcase-pins.js, the list probe-sweep.js sends),
    // then the plan's, the vantage's and the arm's own pins over it.
    {},
    DIAG_RESETS,
    STICKY_PIN_RESETS,
    plan.pins || {},
    v.showcase || {},
    armShowcase || {}
  );
  req("showcase_request.json", sc);
  await sleep(3500);
  clearDone("camera_done.json");
  req("camera_request.json", v.camera);
  const cam = await waitFile("camera_done.json", 60000);
  if (!cam || cam.ok !== true) throw new Error(`camera: ${JSON.stringify(cam)}`);
  req("showcase_request.json", { time_scale: "0" });
  await sleep((v.settle_s ?? 8) * 1000);
  // The vantage's post-park and final showcases, in probe-sweep.js's order
  // (2026-09-27): a planet-built-* vantage builds its hut after the ground
  // streams in and stands the eye inside it after the re-park, and without
  // them this rig photographed empty sand.
  if (v.post_showcase) {
    req("showcase_request.json", v.post_showcase);
    await sleep((v.post_settle_s ?? 3) * 1000);
  }
  clearDone("camera_done.json");
  req("camera_request.json", v.camera);
  const re = await waitFile("camera_done.json", 60000);
  if (!re || re.ok !== true) throw new Error(`re-park: ${JSON.stringify(re)}`);
  await sleep(v.hold_altitude ? 900 : 6000);
  // A list is sent one request at a time, as probe-sweep sends it.
  for (const step of v.final_showcase ? (Array.isArray(v.final_showcase) ? v.final_showcase : [v.final_showcase]) : []) {
    req("showcase_request.json", step);
    await sleep((v.final_settle_s ?? 4) * 1000);
  }
}

/** The game's own check that one moment is the same picture drawn several ways, kept as same__<id>.json. */
async function samePicture(v) {
  clearDone("same_picture_done.json");
  req("same_picture_request.json", plan.same_picture);
  const done = await waitFile("same_picture_done.json", 180000);
  if (!done || done.ok !== true) throw new Error(`same picture: ${JSON.stringify(done)}`);
  for (const p of done.pictures) fs.copyFileSync(path.join(RIG, p), path.join(OUT, `${v.id}__${path.basename(p)}`));
  fs.writeFileSync(path.join(OUT, `same__${v.id}.json`), JSON.stringify(done, null, 1));
  log(`  ${v.id}: ${done.verdict} (${done.looks.length} looks)`);
}

async function shoot(v, arm) {
  clearDone("screenshot_done.json");
  req("screenshot_request.json", plan.shot || {});
  const shot = await waitFile("screenshot_done.json", 60000);
  if (!shot || shot.ok !== true) throw new Error(`screenshot: ${JSON.stringify(shot)}`);
  const dest = `${arm}__${v.id}.png`;
  fs.copyFileSync(path.join(RIG, shot.path), path.join(OUT, dest));
  const fc = path.join(DEBUG, "frame_costs.json");
  if (fs.existsSync(fc)) fs.copyFileSync(fc, path.join(OUT, `${arm}__${v.id}-costs.json`));
  // The done file whole: the game's own readings at the capture (the tree card counter, BUG-301).
  fs.writeFileSync(path.join(OUT, `${arm}__${v.id}-done.json`), JSON.stringify(shot, null, 1));
  const tc = shot.tree_cards;
  const cards = tc ? `, tree cards ${tc.in_window} in window of ${tc.cards}, deepest ${tc.max_drawn_depth}` : "";
  log(`  ${dest}  (${shot.fps ?? "?"} fps${cards})`);
}

(async () => {
  const results = [];
  try {
    const texts = plan.arms.map((a) => armText(a)); // refuse bad patches BEFORE touching anything
    // SAME-PARK mode: park each vantage ONCE and take every arm there, arm
    // after arm, with the arm's shader reload or showcase switch in between.
    if (plan.same_park) {
      for (const v of vantages) {
        log(`vantage ${v.id} (same park)`);
        try {
          await park(v, {});
        } catch (e) {
          log(`  FAILED park ${v.id}: ${e.message}`);
          for (const arm of plan.arms) results.push({ arm: arm.name, id: v.id, ok: false, error: e.message });
          continue;
        }
        if (plan.same_picture) {
          try {
            await samePicture(v);
            results.push({ arm: "same_picture", id: v.id, ok: true });
          } catch (e) {
            log(`  FAILED same picture ${v.id}: ${e.message}`);
            results.push({ arm: "same_picture", id: v.id, ok: false, error: e.message });
          }
        }
        for (let i = 0; i < plan.arms.length; i++) {
          const arm = plan.arms[i];
          try {
            await applyAndReload(texts[i], arm.name);
            if (arm.showcase) req("showcase_request.json", arm.showcase);
            // The switch lands and the frame-cost EMA settles; an arm whose
            // switch rebuilds something asks for longer.
            await sleep((arm.settle_s ?? 2.5) * 1000);
            await shoot(v, arm.name);
            results.push({ arm: arm.name, id: v.id, ok: true });
          } catch (e) {
            log(`  FAILED ${arm.name} ${v.id}: ${e.message}`);
            results.push({ arm: arm.name, id: v.id, ok: false, error: e.message });
          }
        }
      }
      return;
    }
    for (let i = 0; i < plan.arms.length; i++) {
      const arm = plan.arms[i];
      log(`arm ${arm.name}`);
      await applyAndReload(texts[i], arm.name);
      for (const v of vantages) {
        try {
          await capture(v, arm.name, arm.showcase);
          results.push({ arm: arm.name, id: v.id, ok: true });
        } catch (e) {
          log(`  FAILED ${v.id}: ${e.message}`);
          results.push({ arm: arm.name, id: v.id, ok: false, error: e.message });
        }
      }
    }
  } catch (e) {
    log(`ABORT: ${e.message}`);
    results.push({ abort: e.message });
  } finally {
    try { await applyAndReload(originals, "restore"); } catch (e) {
      for (const f of files) fs.writeFileSync(path.join(REPO, f), originals[f]);
      log(`restore reload: ${e.message} (files restored on disk)`);
    }
    const panics = count(logText(), /PANIC/g);
    fs.writeFileSync(path.join(OUT, "ab.json"), JSON.stringify({ results, panics }, null, 1));
    log(`done: panics=${panics}`);
  }
})();
