// The open house judge (scripts/lib/open-house-judge.js): what `just verify-open-house`
// (verify-copresence.js --open-house, docs/design/who-may-come-in.md) passes and fails.
//
// Run: node --test scripts/tests/open-house-judge.test.js   (in `just rig-tests`)
//
// Pure node: nothing is booted. A made-up run that went right passes every check; then one thing at a time is
// spoiled, each failing its own check and no other. Then the same run in a folder is judged by the rig itself,
// as `--dry-verdict` judges a saved one.

"use strict";

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const OJ = require("../lib/open-house-judge.js");

const REPO = path.resolve(__dirname, "..", "..");
const KEY = "ab12".repeat(80);

/** A run that went right: Ada in r0-32-0, whose gate opens on the street at x 0, the game in r0-30-0. */
function goodRun() {
  return {
    kind: "verify-copresence-open-house",
    ada: { plot: "r0-32-0", key: KEY },
    game: { plot: "r0-30-0", entity: 4 },
    door: { axis: "x", mouth_zone: [-1, 0, 31], mouth_plot: [0, 0, 31], step_zone: [-2, 1.7, 31], step_plot: [1, 1.7, 31] },
    her_box: { min: [0, 0, 0], max: [34, 6, 55] },
    gardens: { there: true, back: true, end: [72, 1.7, 27.5], corrections_before: 1, corrections_after: 1 },
    shut: { target: [31.7, 1.7, 35.3], track: [[-2, 1.7, 31], [12, 1.7, 31], [31.7, 1.7, 32.6]], end: [31.7, 1.7, 32.6], arrived: false, corrections_before: 1, corrections_after: 1, open_homes: [] },
    opened: { answered: "everybody", told_after_s: 0.4 },
    walk_in: {
      at: [31.7, 1.7, 35.3],
      arrived: true,
      corrections_before: 1,
      corrections_after: 1,
      seen_by_ada: [[-2, 1.7, 31], [12, 1.7, 32]],
      near: "r0-32-0",
      open_plots: ["r0-32-0"],
      shown_home: { plot: "r0-32-0", pieces: 88, walls: 40 },
    },
    copied: { plot: "r0-30-0", bytes: 17102, machines: 88, name: "" },
    shut_again: { answered: "nobody", told_after_s: 0.6 },
    put_out: { track: [{ t_s: 2, at: [31.7, 1.7, 35.3] }, { t_s: 58, at: [31.7, 1.7, 35.3] }, { t_s: 62, at: [-1.5, 1.7, 31] }], reason: "visit_over" },
    pictures: { door: "door.png", gate: "gate.png", inside: "inside.png" },
    builtin_data: [],
    panics: 0,
    steps: [],
  };
}
const LOG = "Game: a player joined\nGame: 2 homes are held\n";
const failed = (m, relayLog = LOG) => OJ.judgeOpenHouse(m, { relayLog }).checks.filter((c) => !c.ok).map((c) => c.id);

test("a run that went right passes, and each spoiled thing fails its own check", () => {
  const good = OJ.judgeOpenHouse(goodRun(), { relayLog: LOG });
  assert.deepEqual(good.checks.filter((c) => !c.ok), []);
  assert.equal(good.pass, true);
  for (const [id, spoil] of [
    ["homes", (m) => (m.game.plot = m.copied.plot = "r0-32-0")],
    ["gardens", (m) => Object.assign(m.gardens, { there: false, back: false, end: [33.6, 1.7, 27.5] })],
    ["gardens", (m) => (m.gardens.corrections_after = 2)],
    ["gardens", (m) => (m.gardens = null)],
    ["shut", (m) => Object.assign(m.shut, { arrived: true, end: [31.7, 1.7, 35.3] })],
    // Outside in the end, but in the house first: a door that lets through and thinks better of it.
    ["shut", (m) => m.shut.track.push([31.7, 1.7, 34.6])],
    // Stopped at the gate, which is no line any more, or put back in the garden.
    ["shut", (m) => (m.shut.end = [0.3, 1.7, 31])],
    ["shut", (m) => (m.shut.corrections_after = 2)],
    ["shut", (m) => (m.shut.open_homes = ["r0-32-0"])],
    ["shut", (m) => (m.shut = null)],
    ["told_open", (m) => (m.opened.told_after_s = null)],
    ["told_open", (m) => (m.opened.answered = "friends")],
    ["walked_in", (m) => (m.walk_in.arrived = false)],
    ["walked_in", (m) => (m.walk_in.corrections_after = 2)],
    ["walked_in", (m) => (m.walk_in.seen_by_ada = [[-2, 1.7, 31]])],
    ["opened_near", (m) => (m.walk_in.near = null)],
    ["sent", (m) => (m.copied = { error: "404 Nothing to show of that home." })],
    ["sent", (m) => (m.copied.name = "Somebody's home")],
    ["real_rooms", (m) => (m.walk_in.shown_home = null)],
    ["real_rooms", (m) => (m.walk_in.shown_home.plot = "r0-30-0")],
    ["real_rooms", (m) => (m.walk_in.shown_home.pieces = 3)],
    ["told_shut", (m) => (m.shut_again.told_after_s = 9)],
    // Thrown out at once, never put out, or stopped by something other than the end of the visit.
    ["a_minute", (m) => (m.put_out.track = [{ t_s: 2, at: [31.7, 1.7, 35.3] }, { t_s: 4, at: [-1.5, 1.7, 31] }])],
    ["a_minute", (m) => m.put_out.track.pop()],
    ["a_minute", (m) => (m.put_out.reason = "too_fast")],
    ["pictures", (m) => delete m.pictures.gate],
    ["pictures", (m) => delete m.pictures.door],
    ["clean", (m) => (m.panics = 1)],
    ["abort", (m) => m.steps.push({ id: "abort", ok: false, detail: "the game never reached Ada's gate" })],
  ]) {
    const m = goodRun();
    spoil(m);
    assert.deepEqual(failed(m), [id], String(spoil));
  }
  assert.deepEqual(failed(goodRun(), `Game: permit of ${KEY.slice(0, 16)} for r0-32-0`), ["private"], "the log says who lives where");
  assert.deepEqual(failed(goodRun(), null), ["private"], "without the log nobody can say");
});

test("a gate on the other side of its street, or on the ring's other way, reads the same", () => {
  const door = { axis: "x", mouth_plot: [68, 0, 24], step_zone: [70, 1.7, 24], step_plot: [67, 1.7, 24] };
  assert.ok(Math.abs(OJ.pastGate(door, [66, 1.7, 24]) - 2) < 1e-9);
  assert.ok(OJ.pastGate(door, [69, 1.7, 24]) < 0);
  assert.equal(OJ.pastGate(null, [0, 0, 0]), null);
});

test("the judge's numbers and words are the server's", () => {
  const src = (...p) => fs.readFileSync(path.join(REPO, ...p), "utf8");
  const doors = src("src", "relay", "handlers", "home_doors.rs");
  assert.equal(Number(doors.match(/const EDGE_M: f32 = ([\d.]+);/)[1]), OJ.EDGE_M);
  assert.equal(Number(doors.match(/const LEAVE_S: f64 = ([\d.]+);/)[1]), OJ.LEAVE_S);
  assert.equal(src("src", "relay", "handlers", "move_check.rs").match(/const VISIT_OVER: &str = "([a-z_]+)";/)[1], OJ.VISIT_OVER);
});

test("--dry-verdict judges a saved --open-house run from its folder", () => {
  const dir = fs.mkdtempSync(path.join(require("../lib/scratch.js").dir(), "hum_open-house-judge-"));
  try {
    const judge = (m) => {
      fs.writeFileSync(path.join(dir, "relay.log"), LOG);
      fs.writeFileSync(path.join(dir, "manifest.json"), JSON.stringify(m));
      const out = spawnSync(process.execPath, [path.join(REPO, "scripts", "verify-copresence.js"), "--dry-verdict", path.join(dir, "manifest.json")], { encoding: "utf8", timeout: 60000 });
      return { status: out.status, text: `${out.stdout}\n${out.stderr}` };
    };
    const good = judge(goodRun());
    assert.equal(good.status, 0, good.text);
    assert.match(good.text, /DRY VERDICT \(nothing was booted\): PASS {2}13\/13 open house checks passed/);
    const m = goodRun();
    m.walk_in.arrived = false;
    const bad = judge(m);
    assert.equal(bad.status, 2, bad.text);
    assert.match(bad.text, /failed: walked_in$/m);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// Seen red 2027-01-01: on a run whose walk stopped in the garden, the check said the game was "still inside ... and never put on the street",
// as if the house had kept a guest. A garden is everybody's: nobody is put out of one.
test("a game that never came in is not reported as a guest the house kept", () => {
  const m = goodRun();
  m.walk_in.arrived = false;
  m.walk_in.at = [1, 1.7, 31];
  m.put_out = { track: [{ t_s: 2, at: [1, 1.7, 31] }, { t_s: 84, at: [1, 1.7, 31] }], reason: null };
  const c = OJ.judgeOpenHouse(m, { relayLog: "" }).checks.find((x) => x.id === "a_minute");
  assert.strictEqual(c.ok, false);
  assert.match(c.detail, /never came into her house/);
  assert.doesNotMatch(c.detail, /still inside/);
});
