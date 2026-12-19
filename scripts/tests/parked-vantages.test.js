// scripts/lib/parked-vantages.js (2026-12-18): a vantage staged in a place the world no longer has
// carries `parked`, and the probe sweep leaves it out with that sentence. In `just rig-tests`.
//
// Seen red 2026-12-18: with splitParked keeping a parked vantage as well as listing it, "a parked
// vantage is left out" failed (kept was a, b, c); with probe-sweep.js calling another name, "the
// sweep leaves parked vantages out" failed.
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const PV = require("../lib/parked-vantages.js");

const REPO = path.resolve(__dirname, "..", "..");

test("a parked vantage is left out, with its sentence; the rest are kept in order", () => {
  const { kept, parked } = PV.splitParked([
    { id: "a" },
    { id: "b", parked: "staged in the acre's upstairs, which is gone" },
    { id: "c" },
  ]);
  assert.deepStrictEqual(kept.map((v) => v.id), ["a", "c"]);
  assert.deepStrictEqual(parked, [{ id: "b", why: "staged in the acre's upstairs, which is gone" }]);
  assert.deepStrictEqual(PV.parkedLines(parked), ["  parked: b: staged in the acre's upstairs, which is gone"]);
});

test("an empty or non-text parked value does not park", () => {
  const { kept, parked } = PV.splitParked([{ id: "a", parked: "" }, { id: "b", parked: "   " }, { id: "c", parked: true }]);
  assert.deepStrictEqual(kept.map((v) => v.id), ["a", "b", "c"]);
  assert.deepStrictEqual(parked, []);
});

test("the sweep leaves parked vantages out before it selects anything to boot", () => {
  const src = fs.readFileSync(path.join(REPO, "scripts", "probe-sweep.js"), "utf8");
  assert.match(src, /require\("\.\/lib\/parked-vantages\.js"\)/, "probe-sweep.js loads the parked list");
  assert.match(src, /PV\.splitParked\(vantages\)/, "probe-sweep.js splits the selected vantages");
});

test("every parked vantage in the shipped list says why, in a sentence", () => {
  const spec = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "visual", "vantages.json"), "utf8"));
  const { parked } = PV.splitParked(spec.vantages);
  for (const p of parked) {
    assert.ok(p.why.length >= 40, `${p.id}: its parked sentence is too short to say what re-staging needs: ${JSON.stringify(p.why)}`);
  }
});
