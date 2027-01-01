#!/usr/bin/env node
// SAME PICTURE? (2026-12-25, docs/design/concurrency-roadmap.md) Boots the game once, stands in a dozen
// places, and proves that drawing only what is in view, and handing the frame's work to other cores,
// change nothing a person can see, while saying what they save at each place.
//
//   node scripts/same-picture.js [--exe PATH] [--only id,id] [--looks N] [--settle S] [--out DIR]
//                                [--allow-other-build "<reason>"]
//   node scripts/same-picture.js --judge DIR      read a finished run again, with no game
//
// Two checks at each place:
//   1. INSIDE ONE FRAME (src/engine/same_picture.rs): the same moment drawn with each switch, in N
//      directions, one a frame, held against each other dot for dot. Nothing moves within a frame, so one
//      dot of difference is a fault. It also draws with two faults put in on purpose, which must be found.
//   2. THE WINDOW'S OWN PICTURE, seconds apart: as played, each switch, as played again. This one sees the
//      mirrors, the screens and everything else drawn before the scene, but the world moves between the
//      pictures, so a switch is judged by whether it differs more than the two pictures as played do. That
//      is a hint to look at the pictures, not a proof. Its frame costs are the before and after.
// The places are tests/visual/vantages.json's; about 75 s each. Exit 0: every place the same. 2: a place
// differs, holds still nowhere, or could not be checked. 1: refused, nothing booted (probe-sweep's rules).

const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const PNG = require("./lib/png.js");
const PLAT = require("./lib/platform.js");
const GW = require("./lib/give-way.js");
const { usualCosts } = require("./lib/usual-costs.js");

const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const opt = (name, usual) => {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] ? args[i + 1] : usual;
};

// Where to stand, and why there.
const PLACES = {
  "home-garden-noon": "plants in the wind, the neighbours' homes at the picture's edge",
  "home-mirror": "a mirror, and the player's own body in it",
  "home-command-center": "wall screens drawn by cameras of their own",
  "home-berth-noon": "a street of homes and a parked car",
  "town-square-noon": "trees, and forty people walking among them",
  "tram-platform": "a tram and its doors",
  "tram-ride": "inside a tram on its way",
  "mall-arcade-noon": "a long hall of shops",
  "front-promenade": "the ship's whole ring, things four kilometres long",
  "roof-floor-up": "the roof, straight up",
  "fuji-forest-ground": "a forest on Earth, leaves in the wind",
  "snow-close": "snow close to the eye",
  "silverdale-osm-ground": "a town from 250 m up",
};
const CROWD = { "town-square-noon": { crowd: "40,14,1.4,0,9" } };
const ARMS = [
  { name: "played", showcase: { draw_unseen: "0", one_core: "0" } },
  { name: "one_core", showcase: { draw_unseen: "0", one_core: "1" } },
  { name: "all_drawn", showcase: { draw_unseen: "1", one_core: "0" } },
  // As it all was before: everything drawn, on one core.
  { name: "before", showcase: { draw_unseen: "1", one_core: "1" } },
  { name: "again", showcase: { draw_unseen: "0", one_core: "0" } },
];

const read = (f) => JSON.parse(fs.readFileSync(f, "utf8"));
const ms = (costs, id) => (costs && costs.cpu_ms ? costs.cpu_ms[id] : null);

/** What a finished run says of one place. */
function judge(dir, id) {
  const out = { id, ok: false, why: "", window: {}, costs: {} };
  const inside = path.join(dir, `same__${id}.json`);
  if (!fs.existsSync(inside)) return { ...out, why: "no answer from the game" };
  const same = read(inside);
  out.looks = same.looks.length;
  out.sent = Math.round(same.looks.reduce((s, l) => s + l.sent, 0) / Math.max(1, out.looks));
  out.of = same.looks[0] ? same.looks[0].of : 0;
  out.why = same.verdict;
  out.ok = same.same === true;
  const picture = (arm) => {
    const f = path.join(dir, `${arm}__${id}.png`);
    return fs.existsSync(f) ? PNG.decode(fs.readFileSync(f)) : null;
  };
  const played = picture("played");
  for (const arm of ARMS) {
    const costs = path.join(dir, `${arm.name}__${id}-costs.json`);
    if (fs.existsSync(costs)) out.costs[arm.name] = usualCosts(read(costs));
    const p = arm.name === "played" ? null : picture(arm.name);
    if (played && p) out.window[arm.name] = PNG.diffPixels(played, p).differing / (played.width * played.height);
  }
  return out;
}

function report(dir, ids) {
  const rows = ids.map((id) => judge(dir, id));
  const pct = (x) => (x === undefined ? "?" : `${(x * 100).toFixed(2)}%`);
  console.log("\nINSIDE ONE FRAME, dot for dot");
  for (const r of rows) console.log(`  ${r.ok ? "same     " : "NOT SHOWN"}  ${r.id}: ${r.why}${r.looks ? ` (${r.looks} looks, ${r.sent} of ${r.of} things sent)` : ""}`);
  console.log("\nTHE WINDOW, seconds apart: dots that differ from the first picture");
  for (const r of rows) console.log(`  ${r.id}: as played again ${pct(r.window.again)}, one core ${pct(r.window.one_core)}, all drawn ${pct(r.window.all_drawn)}, before ${pct(r.window.before)}`);
  console.log("\nWHAT IT COSTS, milliseconds a frame (whole frame, the main thread at the scene, the graphics card at the scene)");
  for (const r of rows) {
    const cell = (arm) => {
      const c = r.costs[arm];
      const f = (x) => (x === null || x === undefined ? "?" : x.toFixed(2));
      return `${arm} ${f(c && c.frame_ms)} / ${f(ms(c, "cpu.scene"))} / ${f(c && c.gpu_ms ? c.gpu_ms["gpu.scene"] : null)}`;
    };
    console.log(`  ${r.id}: ${ARMS.map((a) => cell(a.name)).join("; ")}`);
  }
  fs.writeFileSync(path.join(dir, "same-picture.json"), JSON.stringify(rows.map(({ costs, ...r }) => r), null, 1));
  return rows.every((r) => r.ok);
}

function main() {
  const again = opt("--judge", null);
  if (again) {
    const ids = fs.readdirSync(again).map((f) => (f.match(/^same__(.+)\.json$/) || [])[1]).filter(Boolean);
    process.exit(report(path.resolve(again), ids) ? 0 : 2);
  }
  const ids = opt("--only", Object.keys(PLACES).join(",")).split(",").map((s) => s.trim());
  const dir = path.resolve(opt("--out", path.join(REPO, ".probe-rig", "same-picture")));
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  const vantages = read(path.join(REPO, "tests", "visual", "vantages.json")).vantages;
  const plan = {
    // The clock on the wall and the wind stand still, so the window's pictures can be held together.
    pins: { anim_clock: "120", wind: "9" },
    vantages: ids.map((id) => {
      const v = vantages.find((x) => x.id === id);
      if (!v) throw new Error(`no vantage ${id}`);
      return { ...v, showcase: { ...(v.showcase || {}), ...(CROWD[id] || {}) } };
    }),
    arms: ARMS.map((a) => ({ ...a, settle_s: Number(opt("--settle", "7")) })),
    same_park: true,
    same_picture: { looks: Number(opt("--looks", "48")) },
  };
  const planFile = path.join(dir, "plan.json");
  fs.writeFileSync(planFile, JSON.stringify(plan, null, 1));
  const passed = ["--exe", "--allow-other-build"].flatMap((n) => (opt(n, null) ? [n, opt(n, null)] : []));
  const run = (script, more, env = {}) =>
    spawnSync(process.execPath, [path.join(__dirname, script), ...more], { cwd: REPO, stdio: "inherit", env: { ...process.env, ...env } }).status;
  const pidFile = path.join(REPO, ".probe-rig", "probe_pid.txt");
  fs.rmSync(pidFile, { force: true });
  try {
    // probe-sweep boots the game by every rule there is (one game, his programs first, the right exe).
    const booted = run("probe-sweep.js", ["--only", ids[0], "--keep-open", ...passed], { HUMANITY_FRAME_COSTS: "1" });
    if (booted === GW.GAVE_WAY_EXIT) process.exit(booted);
    if (!fs.existsSync(pidFile)) process.exit(1);
    if (booted !== 0) console.log(`[same] the sweep ended with ${booted}; going on with the game it left open`);
    run("probe-hot-ab.js", [planFile, dir]);
    const gave = GW.gaveWay(path.dirname(pidFile));
    if (gave) {
      console.log(GW.words(gave, "same-picture"));
      process.exit(GW.GAVE_WAY_EXIT);
    }
  } finally {
    // The game this run started, and no other.
    if (fs.existsSync(pidFile)) PLAT.killTree(Number(fs.readFileSync(pidFile, "utf8")), { force: true });
  }
  process.exit(report(dir, ids) ? 0 : 2);
}

if (require.main === module) main();
module.exports = { judge, PLACES, ARMS };
