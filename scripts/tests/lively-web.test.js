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
const { held, nextMark, thatFit } = require('../../web/shared/lively.js');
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
  assert.ok(!/animation:/.test(css), 'and nothing moves by itself');
});
