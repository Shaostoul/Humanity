// Run: node --test scripts/tests/thin-sheet.test.js
// The sheet that lays a field of the body anew (scripts/lib/thin-sheet.js), on a small even net standing where the neck is.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const { sheet } = require('../lib/thin-sheet.js');

// A net of 23 by 25 points, 1 cm apart, as a neck's front stands: across x, up y (decimetres).
const W = 23, H = 25, at = (i, j) => j * W + i;
const raw = [], faces = [];
for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) raw.push([(i - 11) * 0.1, 4.8 + j * 0.1, 0]);
for (let j = 0; j + 1 < H; j++) for (let i = 0; i + 1 < W; i++) faces.push([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
const neck = sheet('neck', raw, faces);
const far = (a, b) => Math.max(...a.map((p, v) => Math.hypot(...p.map((x, k) => x - b[v][k]))));

test('what lies even stays as it is', () => {
  const plane = raw.map(([x, y]) => [x * 2 + 1, y - x, 0.3 * x + 0.5 * y]);
  assert.ok(far(neck(plane), plane) < 1e-6);
});

test('a fold goes, and the body round the field stays', () => {
  const fold = raw.map(([x, y]) => [x, y, Math.abs(y - 5.9) < 0.05 ? 0.1 : 0]), laid = neck(fold);
  const mid = at(11, 11);
  assert.ok(fold[mid][2] === 0.1 && Math.abs(laid[mid][2]) < 0.01, `${laid[mid][2]}`);
  raw.forEach(([, y], v) => { if (y < 5.45 || y > 6.3) assert.deepStrictEqual(laid[v], fold[v]); });
});

test('two sliders together are laid as each alone', () => {
  const a = raw.map(([x, y]) => [Math.sin(9 * x), 0, Math.cos(7 * y)]), b = raw.map(([x, y]) => [0, x * y, Math.sin(11 * y)]);
  const sum = (p, q) => p.map((v, i) => v.map((x, k) => x + q[i][k]));
  assert.ok(far(neck(sum(a, b)), sum(neck(a), neck(b))) < 1e-9);
});
