// The rig's ring clock gate (scripts/lib/ring-clock-check.js), fed made-up done files.
// Pure node, no game: runs in `just rig-tests`.
//
// Run:  node --test scripts/tests/ring-clock-check.test.js
//
// BUG-NEW-3 (2026-12-24): the readings under "the fault" are data/ship/sunline.ron's light at the hours
// v0.1600.0 lit the ring by from outside, when the ship itself had midnight and noon.

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { judgeRingClock } = require("../lib/ring-clock-check.js");

const noon = (inside) => ({ id: "noon", ring_clock: { hour: 12, inside } });
const night = (inside) => ({ id: "night", ring_clock: { hour: 0, inside } });
const lit = (hour, lux, street_lamps, inside) => ({ ring_light: { hour, lux, street_lamps, inside } });

test("a vantage without ring_clock is not judged", () => {
  const v = judgeRingClock({ id: "ocean" }, lit(12, 40000, 0, true));
  assert.deepStrictEqual([v.judged, v.ok], [false, true]);
});

test("the ship's own hour passes from both sides", () => {
  for (const inside of [true, false]) {
    assert.ok(judgeRingClock(noon(inside), lit(12.05, 32000, 0, inside)).ok);
    assert.ok(judgeRingClock(night(inside), lit(23.95, 0.25, 1, inside)).ok, "a little before midnight is near it");
  }
});

test("the fault: longitude 0's clock from outside fails", () => {
  assert.ok(!judgeRingClock(night(false), lit(8.15, 32000, 0, false)).ok, "daylight at the ship's midnight");
  assert.ok(!judgeRingClock(noon(false), lit(20.15, 10, 1, false)).ok, "evening at its noon");
});

test("the right hour with the wrong light, or from the wrong side, fails", () => {
  assert.match(judgeRingClock(noon(false), lit(12, 0, 0, false)).message, /it is day there/);
  assert.match(judgeRingClock(night(false), lit(0, 0, 0, false)).message, /it is night there/);
  assert.match(judgeRingClock(noon(false), lit(12, 40000, 0, true)).message, /meant from outside/);
});

test("no reading fails", () => {
  for (const shot of [undefined, {}, { ring_light: null }]) assert.ok(!judgeRingClock(noon(true), shot).ok);
});

test("the views ask it of both sides, by day and by night", () => {
  const all = JSON.parse(fs.readFileSync(path.join(__dirname, "../../tests/visual/vantages.json"), "utf8")).vantages;
  const asked = all.filter((v) => v.ring_clock).map((v) => v.ring_clock);
  for (const inside of [true, false]) {
    assert.ok(asked.some((c) => c.inside === inside && c.hour === 12), `noon, inside: ${inside}`);
    assert.ok(asked.some((c) => c.inside === inside && (c.hour < 3 || c.hour > 21)), `night, inside: ${inside}`);
  }
});
