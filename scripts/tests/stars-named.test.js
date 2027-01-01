// The stars with names on the Maps page's Galaxy view stand where the catalog has them (BUG-NEW-17): data/stars-named.json is what
// scripts/build-stars-named.js makes of data/stars.csv today, and the website draws its stars from that file alone.
//
// Seen red 2026-12-31 on the two lists there were before (STARS_NAMED_FILE): on the website's, "Sirius stands at 6.5 light years".
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { build, OUT } = require('../build-stars-named.js');

const ROOT = path.join(__dirname, '..', '..');
const rows = JSON.parse(fs.readFileSync(process.env.STARS_NAMED_FILE || OUT, 'utf8'));
const star = (name) => rows.find((r) => r[0] === name);

test('the file is what the catalog and our notes give', () => {
  assert.ok(fs.readFileSync(OUT, 'utf8').replace(/\r\n/g, '\n') === build(), 'run node scripts/build-stars-named.js');
});

test('known stars stand at their distance and in their direction', () => {
  // Light years, and galactic longitude and latitude in degrees. Round numbers written from general knowledge, not looked up in
  // a source: they are here to catch a wrong unit, a wrong frame or a made-up place, not to measure the catalog.
  for (const [name, ly, l, b] of [['Sirius', 8.6, 227, -9], ['Vega', 25, 67, 19], ['Alpha Centauri A', 4.3, 316, -1]]) {
    const [, x, y, z] = star(name);
    const d = Math.hypot(x, y, z);
    assert.ok(Math.abs(d / ly - 1) < 0.05, `${name} stands at ${d.toFixed(1)} light years`);
    const r = Math.PI / 180;
    const along = (x * Math.cos(b * r) * Math.cos(l * r) + y * Math.cos(b * r) * Math.sin(l * r) + z * Math.sin(b * r)) / d;
    assert.ok(along > Math.cos(2 * r), `${name} is ${(Math.acos(Math.min(1, along)) / r).toFixed(1)} degrees off`);
  }
});

test('a star with words of its own has both of them', () => {
  const body = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')).maps.body;
  const keys = rows.map((r) => r[8]).filter(Boolean);
  assert.ok(keys.length >= 29, `${keys.length} stars have words`);
  for (const k of keys) assert.ok(body[k] && body[k + '_line'], `maps.body.${k}`);
});

test('the website has no star typed in but Sol', () => {
  const app = fs.readFileSync(path.join(ROOT, 'web', 'pages', 'maps-app.js'), 'utf8');
  assert.deepStrictEqual([...app.matchAll(/name: ['"]([^'"]+)['"][^\n]*absMag: /g)].map((m) => m[1]), ['Sol']);
  assert.match(app, /fetch\('\/data\/stars-named\.json'\)/);
});
