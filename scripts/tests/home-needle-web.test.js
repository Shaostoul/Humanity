// The needle that points home on the website's Maps page (web/shared/home-needle.js; docs/design/home-needle.md, rung 1). The app's
// own is held by src/gui/pages/maps/home_needle_tests.rs.
//
// Run: node --test scripts/tests/home-needle-web.test.js
//
// What it proves: it is there only while the place is out of the picture; it stands on that side and wholly inside the room it is
// given, on a wide screen and on a phone; and it says how far Earth is in the app's words.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const N = require(path.join(WEB, 'shared', 'home-needle.js'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const word = (key, vars) => key.split('.').reduce((o, k) => o[k], EN).replace(/\{\{(\w+)\}\}/g, (_, v) => vars[v]);
const PADS = { left: 12, right: 64, top: 60, bottom: 64 }, HALF = [60, 18];

test('the needle is there only while the place is out of the picture', () => {
  for (const [x, y] of [[0, 0], [800, 600], [400, 300]]) assert.strictEqual(N.place(800, 600, x, y, PADS, HALF), null, `${x}, ${y}`);
  for (const [x, y] of [[-1, 300], [801, 300], [400, -1], [400, 601]]) assert.ok(N.place(800, 600, x, y, PADS, HALF), `${x}, ${y}`);
  assert.strictEqual(N.place(800, 600, NaN, 300, PADS, HALF), null);
});

test('it points at the place from inside its room, all the way round', () => {
  for (const [w, h] of [[1600, 900], [340, 520]]) {
    for (let i = 0; i < 48; i++) {
      const a = (i / 48) * 2 * Math.PI, s = N.place(w, h, w / 2 + 4000 * Math.cos(a), h / 2 + 4000 * Math.sin(a), PADS, HALF);
      const at = `${w} x ${h}, ${i}: ${JSON.stringify(s)}`;
      assert.ok(Math.cos(s.angle - a) > 0.9999, at);
      assert.ok(s.left - HALF[0] >= PADS.left - 0.01 && s.left + HALF[0] <= w - PADS.right + 0.01, at);
      assert.ok(s.top - HALF[1] >= PADS.top - 0.01 && s.top + HALF[1] <= h - PADS.bottom + 0.01, at);
      assert.ok((s.left - (w / 2)) * Math.cos(a) >= -30 && (s.top - h / 2) * Math.sin(a) >= -30, 'on its side: ' + at);
    }
  }
});

test('it says the name, and among the stars how far and how long for light', () => {
  assert.strictEqual(N.words('Earth', null, word), 'Earth');
  assert.strictEqual(N.words('Earth', 2.14, word), 'Earth: 2.1 light years, light takes 2.1 years');
  assert.strictEqual(N.words('Earth', 512.3, word), 'Earth: 512 light years, light takes 512 years');
});

test('the page has it, hidden until it is needed, with the words of its hint', () => {
  const html = fs.readFileSync(path.join(WEB, 'pages', 'maps.html'), 'utf8');
  const button = (html.match(/<button[^>]*id="maps-needle"[^>]*>/) || [''])[0];
  assert.match(button, / hidden /);
  assert.ok(button.includes('data-i18n-tip="maps.needle.hint"') && button.includes(`data-tip-desc="${EN.maps.needle.hint}"`), button);
  assert.ok(html.indexOf('/shared/home-needle.js') > 0 && html.indexOf('/shared/home-needle.js') < html.indexOf('/pages/maps-app.js'));
});
