// The small file of Chinese and Japanese letters has what our own texts are written with, and is a font
// (scripts/first-letters.js). The drawings themselves are compared with the collection's by the Rust test
// first_letters_are_the_collections_own. Run: node --test scripts/tests/first-letters.test.js
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const ROOT = path.join(__dirname, '..', '..');
const { build, wholeDrawing } = require('../first-letters.js');

test('our own Chinese and Japanese texts are in it, but for a handful of letters', () => {
  const r = spawnSync(process.execPath, [path.join(ROOT, 'scripts', 'first-letters.js'), '--check'], { encoding: 'utf8' });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

test('it is made the same twice, and every table adds up', () => {
  const a = build();
  assert.ok(a.equals(build()), 'the same bytes');
  let sum = 0;
  for (let i = 0; i < a.length; i += 4) sum = (sum + a.readUInt32BE(i)) >>> 0;
  assert.equal(sum, 0xb1b0afba, "a font's whole sum, by the OpenType rule");
  assert.ok(fs.existsSync(path.join(ROOT, 'data', 'fonts', 'noto-cjk-first', 'OFL.txt')), 'its licence stands beside it');
});

test('shared pieces are written out in their place, with the hints counted across them', () => {
  // 139 is the number 0. The letter calls its own piece 0 (number -107) and the shared piece 0.
  const own = [Buffer.from([139, 140, 141, 142, 18, 11])]; // 0 1 2 3 hstemhm, return: two stems
  const shared = [Buffer.from([19, 0b11000000, 139, 140, 21, 11])]; // hintmask with one byte, 0 1 rmoveto, return
  const letter = Buffer.from([32, 10, 32, 29, 141, 142, 5, 14]); // call, call, 2 3 rlineto, endchar
  assert.deepEqual([...wholeDrawing(letter, own, shared)], [139, 140, 141, 142, 18, 19, 0b11000000, 139, 140, 21, 141, 142, 5, 14]);
});
