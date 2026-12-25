// The on/off check (scripts/lib/off-check.js) on made-up pictures. Pure node, no game: runs in
// `just rig-tests`. The cases are the ways such a check goes wrong: passing a feature that changes
// nothing, one that changes the picture the wrong way round, scattered flicker, a change outside the
// place it looks at, and a vantage written so that it could never fail.

const test = require("node:test");
const assert = require("node:assert");
const { back, change, misconfigured, judge } = require("../lib/off-check.js");

/** A 100 x 100 picture of one grey with `blobs` ([x, y, w, h, grey]) painted on. */
function image(grey, blobs = []) {
  const rgba = new Uint8Array(100 * 100 * 4);
  for (let i = 0; i < 100 * 100; i++) rgba.set([grey, grey, grey, 255], i * 4);
  for (const [bx, by, bw, bh, g] of blobs) {
    for (let y = by; y < by + bh; y++) for (let x = bx; x < bx + bw; x++) rgba.set([g, g, g, 255], (y * 100 + x) * 4);
  }
  return { width: 100, height: 100, rgba };
}

const SHADOWS = { off: { local_shadows: "0" }, without: "lighter", min_frac: 0.02 };
// A lit floor with a chair's shadow on it, 20 x 20 of 100 x 100: 4% of the picture.
const withShadow = image(120, [[40, 60, 20, 20, 60]]);
const without = image(120);

test("a shadow that goes when shadows are off passes; one that was never there fails", () => {
  const v = judge(withShadow, without, SHADOWS);
  assert.ok(v.ok, JSON.stringify(v));
  assert.ok(Math.abs(v.change.lighter - 0.04) < 0.003, `${v.change.lighter}`);
  assert.strictEqual(v.change.darker, 0);
  assert.ok(!judge(without, without, SHADOWS).ok, "the same picture twice has no shadow in it");
});

test("a change the wrong way round fails", () => {
  assert.ok(!judge(without, withShadow, SHADOWS).ok);
  assert.ok(judge(without, withShadow, { ...SHADOWS, without: "darker" }).ok);
  const both = image(120, [[0, 0, 30, 30, 60]]);
  assert.ok(!judge(withShadow, both, { ...SHADOWS, max_other_frac: 0.01 }).ok, "a corner that went dark is something else");
});

test("scattered flicker is no shadow, and only the box counts", () => {
  const flicker = image(120, Array.from({ length: 600 }, (_, i) => [(i * 37) % 100, (i * 61) % 100, 1, 1, 90]));
  assert.ok(change(flicker, without).lighter < 0.001, `${change(flicker, without).lighter}`);
  assert.ok(judge(withShadow, without, { ...SHADOWS, box: [0, 0.5, 1, 1] }).ok);
  assert.ok(!judge(withShadow, without, { ...SHADOWS, box: [0, 0, 1, 0.5] }).ok);
});

test("a check that could not fail is refused", () => {
  assert.strictEqual(misconfigured(SHADOWS), null);
  for (const bad of [{ min_frac: 0 }, { without: "different" }, { off: { no_such_pin: "0" } }, { box: [0.5, 0, 0.5, 1] }, { off: undefined }]) {
    assert.ok(misconfigured({ ...SHADOWS, ...bad }), JSON.stringify(bad));
    assert.ok(judge(withShadow, without, { ...SHADOWS, ...bad }).misconfigured);
  }
});

test("what was turned off goes back to the place's own pin, or to its release value", () => {
  assert.deepStrictEqual(back(SHADOWS), { local_shadows: "auto" });
  assert.deepStrictEqual(back(SHADOWS, { local_shadows: "high", fov: "20" }), { local_shadows: "high" });
});

test("every place that carries the check carries one that can fail", () => {
  const { vantages } = JSON.parse(require("fs").readFileSync(require("path").join(__dirname, "../../tests/visual/vantages.json"), "utf8"));
  const with_it = vantages.filter((v) => v.off_probe);
  assert.ok(with_it.length > 0, "at least one place checks the lamps' shadows");
  for (const v of with_it) assert.strictEqual(misconfigured(v.off_probe), null, v.id);
});
