// The website's Calculator and the app's give the same answer to the same sum (BUG-655, 2026-12-22):
// tests/fixtures/calculator_sums.txt has the sums, the ones that cannot be worked out and runs of keys,
// and the app's test (src/gui/pages/calculator/sums.rs) reads the same file. Until then the app worked
// from the left (2 + 3 * 4 was 20) and the website typed 23.14159 for 2 then pi, answered 1.2.3 and wrote
// sin 180 as 1.224647e-16: 23 of the file's 86 sums, seen red on web/pages/calculator-app.js at 7b0e87740.
// It takes over calculator-degrees-web.test.js (degrees, 2026-10-24; never a string run as code, 2026-11-20).
//
// Run: node --test scripts/tests/calculator-sums-web.test.js   (SUMS=<path> tests another copy)
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..', '..');
const LINES = fs.readFileSync(path.join(ROOT, 'tests', 'fixtures', 'calculator_sums.txt'), 'utf8').split(/\r?\n/)
  .filter((l) => l && l[0] !== '#').map((l) => l.split('|').map((f) => f.trim()));

// In a page that refuses to run a string as code, as a browser does under the site's Content-Security-Policy.
const page = vm.createContext({}, { codeGeneration: { strings: false } });
vm.runInContext(fs.readFileSync(process.env.SUMS || path.join(ROOT, 'web', 'shared', 'sums.js'), 'utf8'), page);
const Sums = page.Sums;
const said = (r) => (r.fault ? (r.fault === Sums.DIVIDE_BY_ZERO ? 'ZERO' : 'ERROR') : r.text);

test('every shared sum has its answer', () => {
  const wrong = [];
  for (const [kind, sum, answer] of LINES) {
    if (kind === 'keys') continue;
    const r = Sums.workOut(sum), got = r.fault ? said(r) : Sums.shown(r.answer), want = kind === 'sum' ? answer : kind === 'zero' ? 'ZERO' : 'ERROR';
    if (got !== want) wrong.push(`${sum}: ${got}, not ${want}`);
  }
  assert.deepEqual(wrong, []);
  assert.ok(LINES.length > 100, 'the whole file is read');
});

test('every shared run of keys ends as it says', () => {
  const wrong = [];
  for (const [kind, keys, small, big] of LINES) {
    if (kind !== 'keys') continue;
    const pad = Sums.createPad();
    keys.split(' ').filter(Boolean).forEach(pad.press);
    if (pad.small() !== small || said(pad.big()) !== big) wrong.push(`${keys}: ${pad.small()} ${said(pad.big())}, not ${small} ${big}`);
  }
  assert.deepEqual(wrong, []);
});

test('the history keeps twenty, none that failed, and puts one back; a sum has a length', () => {
  const pad = Sums.createPad();
  for (let n = 1; n <= 23; n++) [...String(n), '*', '2', '=', 'C'].forEach(pad.press);
  ['2', '+', '='].forEach(pad.press);
  assert.deepEqual([pad.history.length, pad.history[0].sum, pad.history[19].sum], [20, '23*2', '4*2']);
  pad.putBack(19);
  assert.deepEqual([pad.small(), pad.big().text], ['4*2 =', '8']);
  pad.press('+');
  assert.equal(pad.big().text, '8+');
  pad.press('C');
  for (let n = 0; n < 5000; n++) pad.press('(');
  assert.equal(pad.big().text.length, 200);
  pad.press('=');
  assert.equal(pad.big().fault, Sums.UNREADABLE);
});
