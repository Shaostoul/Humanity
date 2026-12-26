'use strict';
/** The solver that makes the splashes (scripts/water/solver.js, docs/design/water-effects.md, section 5), in boxes small enough to run at
 *  every push. */
const test = require('node:test');
const assert = require('node:assert');
const { Water } = require('../water/solver.js');

const G = 9.80665;

/** Seen red 2026-12-24 with the pressure left out of `step`: "it stands at 0.000 m". */
test('water at rest stays at rest', () => {
  const w = new Water({ size: [0.1, 0.1, 0.1], dx: 0.01, tension: 7.28e-5 });
  w.fill((x, y) => y < 0.05);
  const n = w.count;
  w.run(0.3);
  assert.strictEqual(w.count, n, 'none is lost');
  let top = 0;
  for (let i = 0; i < w.count; i++) top = Math.max(top, w.y[i]);
  assert.ok(Math.abs(top - 0.0475) < 0.006, `it stands at ${top.toFixed(3)} m`);
  assert.ok(w.fastest() < 0.12, `and is calm: ${w.fastest().toFixed(3)} m/s`);
});

/** Seen red 2026-12-24 with steps as long as the slow start allowed, and the whole pull before each: "fell 0.3398 m, not 0.1961". */
test('a lump in the air falls as a stone does and keeps its shape', () => {
  const w = new Water({ size: [0.12, 0.4, 0.12], dx: 0.01 });
  const c = [0.06, 0.34, 0.06];
  w.fill((x, y, z) => Math.hypot(x - c[0], y - c[1], z - c[2]) < 0.03, () => [0.05, 0, 0]);
  const middle = () => { let x = 0, y = 0; for (let i = 0; i < w.count; i++) { x += w.x[i]; y += w.y[i]; } return [x / w.count, y / w.count]; };
  const a = middle();
  const t = 0.2;
  w.run(t);
  const b = middle();
  assert.ok(Math.abs(a[1] - b[1] - 0.5 * G * t * t) < 0.004, `fell ${(a[1] - b[1]).toFixed(4)} m, not ${(0.5 * G * t * t).toFixed(4)}`);
  assert.ok(Math.abs(b[0] - a[0] - 0.05 * t) < 0.002, `went aside ${(b[0] - a[0]).toFixed(4)} m`);
  let far = 0;
  for (let i = 0; i < w.count; i++) far = Math.max(far, Math.hypot(w.x[i] - b[0], w.y[i] - b[1], w.z[i] - 0.06));
  assert.ok(far < 0.038, `still a lump: ${far.toFixed(3)} m across half`);
});

test('the same seed makes the same splash, another seed another', () => {
  const splash = (seed) => {
    const w = new Water({ size: [0.12, 0.12, 0.12], dx: 0.01, seed });
    w.fill((x, y, z) => y < 0.03 || Math.hypot(x - 0.06, y - 0.06, z - 0.06) < 0.02, (x, y) => (y < 0.03 ? [0, 0, 0] : [0, -3, 0]));
    w.run(0.03);
    return Array.from(w.y.subarray(0, 200));
  };
  assert.deepStrictEqual(splash(1), splash(1));
  assert.notDeepStrictEqual(splash(1), splash(2));
});
