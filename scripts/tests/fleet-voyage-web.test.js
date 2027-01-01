// The fleet's way on the website's Maps page (web/shared/fleet-voyage.js; docs/design/home-needle.md, rung 2). The app's own is held by
// src/gui/pages/maps/voyage_tests.rs, and both read data/fleet/voyage.json.
//
// Run: node --test scripts/tests/fleet-voyage-web.test.js
//
// What it proves: the file's stars are on the page's map; no jump is longer than the drive reaches; and the words count the jumps and
// the days left from where the fleet is, as the app's do.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const V = require(path.join(WEB, 'shared', 'fleet-voyage.js'));
const FILE = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'fleet', 'voyage.json'), 'utf8'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const word = (key, vars) => key.split('.').reduce((o, k) => o[k], EN).replace(/\{\{(\w+)\}\}/g, (_, v) => vars[v]);
const PLAN = { way: [{ star: 'Sol' }, { star: 'Alpha', also: 'the near one' }, { star: 'Beyond' }], jump_ly: 1, stop_days: 7 };
const find = (s) => ({ Alpha: [3.09, -3.02, -0.05], Beyond: [3.09, -3.02, 2.45] })[s.star];
const at = (jumps) => V.route({ ...PLAN, jumps_made: jumps }, find);

test('every star of the file is on the page, by one of its names', () => {
  // Sol stands in the page; the others come from the file of named stars: [name, x, y, z, type, magnitude, light years, its name in the catalog, ...].
  const stars = JSON.parse(fs.readFileSync(path.join(WEB, '..', 'data', 'stars-named.json'), 'utf8'));
  for (const s of FILE.way.slice(1)) assert.ok(stars.some((r) => r[7] === s.star || r[0] === s.also), s.star);
});

test('no jump is longer than the drive reaches, and the stops are counted from the last star', () => {
  const r = at(0);
  assert.strictEqual(r.places.length, 9, '4.3 light years are five jumps, 2.5 are three');
  for (let i = 1; i < r.places.length; i++) assert.ok(Math.hypot(...r.places[i].at.map((v, k) => v - r.places[i - 1].at[k])) <= 1 + 1e-9, `jump ${i}`);
  assert.deepStrictEqual([1, 4, 6].map((i) => V.stopNumber(r, i)), [1, 4, 1]);
  assert.strictEqual(V.route({ ...PLAN, jumps_made: 0 }, () => undefined), null, 'a star the page does not know: no line');
});

test('it says where the fleet is, and the jumps and days that are left', () => {
  assert.deepStrictEqual(V.words(at(0), word), ['The fleet is at home, at Earth.', 'Next star: Alpha (the near one), 4.3 light years away. Jumps: 5. Days on the way: 28.']);
  assert.deepStrictEqual(V.words(at(2), word), ['The fleet is at stop 2, 2.0 light years from Earth.', 'Next star: Alpha (the near one), 2.3 light years away. Jumps: 3. Days on the way: 21.']);
  assert.deepStrictEqual(V.words(at(5), word)[1], 'Next star: Beyond, 2.5 light years away. Jumps: 3. Days on the way: 14.');
  assert.deepStrictEqual(V.words(at(99), word), ['The fleet is at Beyond, 5.0 light years from Earth.']);
});

test("the scale in the map's corner is the one the stars are drawn with", () => {
  const app = fs.readFileSync(path.join(WEB, 'pages', 'maps-app.js'), 'utf8').replace(/\r\n/g, '\n');
  const source = (start) => app.slice(app.indexOf(start), app.indexOf('\n}', app.indexOf(start)) + 2);
  const line = (start) => app.slice(app.indexOf(start), app.indexOf('\n', app.indexOf(start)));
  const zooms = app.match(/^const ZOOM_\w+ = \d+;/gm).join('\n');
  const text = new Function('state', 'W', 'H', 'HosHomeNeedle',
    `${zooms}\n${line('function stellarScale')}\n${line('function galaxyScale')}\n${source('function getScaleText')}\nreturn getScaleText();`);
  const at = (zoomLevel) => text({ zoomLevel }, 1000, 700, { LY_PER_PC: 3.2616 });
  // Alpha Centauri, 1.3 parsecs away, stands 90 pixels from Sol at zoom 6 (20 times 1.5 cubed a parsec): a pixel is 0.048 light years.
  assert.strictEqual(at(6), '~0.048 ly/px');
  // The whole galaxy, about 100,000 light years, over 700 pixels at zoom 0.
  assert.strictEqual(at(0), '~163 ly/px');
});
