// The website's lively controls (web/shared/lively.js) decide as the app's do (src/gui/widgets/marked_slider.rs, whose
// own tests hold the same cases): which mark a knob holds on to, where Page Up goes, which names fit under the rail.
// And each picture the two show ships.
//
// Run: node --test scripts/tests/lively-web.test.js
'use strict';
const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const { held, nextMark, thatFit, angleOf, shareAt, meterNext, ofStar } = require('../../web/shared/lively.js');
const MARKS = [50, 75, 100, 200];

test('the knob holds on to a mark that is near, and to nothing else', () => {
  assert.strictEqual(held(103, 50, 200, 300, MARKS), 100, 'six points past the mark');
  assert.strictEqual(held(106, 50, 200, 300, MARKS), 106, 'twelve points past it');
  assert.strictEqual(held(130, 50, 200, 300, MARKS), 130);
  assert.strictEqual(held(130, 50, 200, 300, []), 130, 'a slider without marks');
});

test('Page Up and Page Down go from mark to mark, and to the ends', () => {
  assert.strictEqual(nextMark(75, 1, 50, 200, 5, MARKS), 100);
  assert.strictEqual(nextMark(130, 1, 50, 200, 5, MARKS), 200);
  assert.strictEqual(nextMark(130, -1, 50, 200, 5, MARKS), 100);
  assert.strictEqual(nextMark(50, -1, 50, 200, 5, MARKS), 50);
});

test('names never lie on each other', () => {
  const spans = [[0, 30], [20, 50], [60, 90], [85, 120], [200, 230]];
  assert.deepStrictEqual(thatFit(spans, 3, 4), [true, false, false, true, true]);
  assert.deepStrictEqual(thatFit(spans, -1, 4), [true, false, true, false, true]);
  assert.deepStrictEqual(thatFit([], -1, 4), []);
});

test('a dial reads back the place a pointer is at, and does not jump over its gap', () => {
  for (const round of [false, true]) for (const s of [0.02, 0.25, 0.5, 0.75, 0.98]) {
    const a = angleOf(s, round);
    assert.ok(Math.abs(shareAt(40 * Math.cos(a), 40 * Math.sin(a), s, round) - s) < 0.001, `${s}, round ${round}`);
  }
  assert.strictEqual(shareAt(0, 40, 0.97, false), 1);
  assert.strictEqual(shareAt(0, 40, 0.03, false), 0);
});

test('a sound level goes up at once and comes down softly', () => {
  let k = meterNext({ shown: 0, top: 0, topAt: 0 }, 0.8, 10, 0.016);
  assert.deepStrictEqual([k.shown, k.top], [0.8, 0.8]);
  k = meterNext(k, 0, 10.1, 0.1);
  assert.ok(k.shown > 0.6 && k.shown < 0.7 && k.top === 0.8);
  for (let i = 0; i < 40; i++) k = meterNext(k, 0, 10.2 + i * 0.1, 0.1);
  assert.deepStrictEqual([k.shown, k.top], [0, 0]);
});

test('the stars behind a heading are spread over it', () => {
  const in_ = [0, 0, 0, 0];
  for (let k = 0; k < 46; k++) in_[(ofStar(k, 1) > 0.5 ? 1 : 0) + (ofStar(k, 2) > 0.5 ? 2 : 0)] += 1;
  for (const n of in_) assert.ok(n >= 5 && n <= 20, String(in_));
});

test('the pictures the pages name are there', () => {
  const html = fs.readFileSync(path.join(ROOT, 'web', 'pages', 'widgets.html'), 'utf8');
  const named = [...html.matchAll(/\/data\/(gui\/pictures\/settings\/[\w/-]+\.webp)/g)].map((m) => m[1]);
  assert.ok(named.length >= 5, 'the page shows them');
  for (const p of named) assert.ok(fs.existsSync(path.join(ROOT, 'data', p)), p);
});

test('nothing of it moves with Reduce motion on', () => {
  const css = fs.readFileSync(path.join(ROOT, 'web', 'shared', 'lively.css'), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
  const still = /\[data-reduced-motion\][\s\S]*transition: none !important/.exec(css);
  assert.ok(still, 'there is such a rule');
  const moving = new Set([...css.slice(0, still.index).matchAll(/(\.hos-[a-z-]+)[^{}]*\{[^{}]*transition:/g)].map((m) => m[1]));
  for (const c of moving) assert.ok(still[0].includes(c), `${c} stands still too`);
  const once = [...css.matchAll(/([^{}]*)\{[^{}]*animation: ([^;]*);/g)].map((m) => [m[1].trim(), m[2]]);
  assert.deepStrictEqual(once, [['.hos-done', 'hos-done 1.1s ease-in-out 1'], ['[data-reduced-motion] .hos-done', 'none']], 'and nothing moves by itself: one light, once');
});
