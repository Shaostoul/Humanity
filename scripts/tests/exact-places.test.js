// No exact point near a real town stands in the repository unless it is public (2026-12-25).
//
// A latitude and longitude with four decimals names a spot about ten metres across: one house. Tests,
// camera spots and guides had picked theirs near the one town the data describes, some beside homes.
// Three decimals (about a hundred metres) say as much as any of them needs; where an exact point is
// needed, it stands on public ground or water, named in PUBLIC below, or at a landmark somewhere else.
//
// Looked at: every point in a tracked text file within about five kilometres of a place data/locales/
// describes. Not looked at: that folder, whose points are public records (wells, gauges, summits), each
// with its source; and the sky's catalogues, whose columns are not places.
//
// A failure names the file and the line, never the point. Seen red 2026-12-25 on the 81 lines it was
// written for.
//
// Run: node --test scripts/tests/exact-places.test.js

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const LOCALES = fs.readdirSync(path.join(ROOT, 'data', 'locales')).map((id) => {
  const { centre } = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'locales', id, 'locale.json'), 'utf8'));
  return { id, lat: centre.lat, lon: centre.lon };
});

// Exact points that are nobody's home, each with what stands there. A place's own published centre (its
// locale.json, from the national gazetteer) is public already and needs no line here.
const PUBLIC = [
  { lat: 47.645, lon: -122.6925, what: 'open water of Dyes Inlet, 77 m off the shore' },
  { lat: 47.634, lon: -122.6925, what: 'open water of Dyes Inlet' },
  { lat: 47.645, lon: -122.68584, what: 'open water of Dyes Inlet' },
  { lat: 47.6405, lon: -122.695, what: 'open water of Dyes Inlet' },
  { lat: 47.64518, lon: -122.68845, what: 'the state tsunami study\'s model point, in the inlet (the town\'s hazard record)' },
];

const NEAR = { lat: 0.05, lon: 0.07 };
const EXACT = 4;
const SKIP = [/^data\/(locales|maps\/belts\.json|stars\.csv|constellations\.geojson)/, /^data\/maps\/packs\//, /^web\/shared\/vendor\//];
const TEXT = /\.(js|mjs|cjs|ts|rs|wgsl|json|geojson|jsonl|ron|toml|csv|md|txt|html|css|yml|yaml|sh|ps1|py|srt)$|(^|\/)justfile$/;

/** The points near one of `places` that `text` writes with EXACT decimals or more, less the public ones:
    the line of each. A point is a latitude and then a longitude, west with a minus or a W after it. */
function exactPoints(text, places) {
  const found = [];
  const numbers = [...text.matchAll(/(-?)(?<![\d.])(\d{1,3}\.(\d{2,}))(?!\d)(\s*(?:°|degrees)?\s*(?:W|west)\b)?/g)]
    .map((m) => ({ at: m.index, end: m.index + m[0].length, value: Number(m[2]) * (m[1] || m[4] ? -1 : 1), decimals: m[3].length }));
  for (const place of places) {
    for (const [i, lon] of numbers.entries()) {
      const lat = numbers[i - 1];
      if (!lat || lon.at - lat.end > 90 || Math.max(lat.decimals, lon.decimals) < EXACT) continue;
      if (Math.abs(lat.value - place.lat) > NEAR.lat || Math.abs(lon.value - place.lon) > NEAR.lon) continue;
      if ([place, ...PUBLIC].some((p) => p.lat === lat.value && p.lon === lon.value)) continue;
      found.push(text.slice(0, lon.at).split('\n').length);
    }
  }
  return found;
}

test('the check sees an exact point however it is written, and lets a town-wide or a public one be', () => {
  const town = [{ lat: 10.5, lon: -20.5 }];
  for (const bad of ['(10.5012, -20.5034)', '"lat": 10.501,\n      "lon": -20.50341,', '10.5012 N, 20.5034 W', 'lat=10.5012&lon=-20.5034', 'GPS+10.5012-20.5034/', '(10.5010, -20.5030)']) {
    assert.deepEqual(exactPoints(bad, town).length, 1, bad);
  }
  for (const fine of ['(10.501, -20.503)', '(10.5, -20.5)', '(10.5012, 20.5034)', '(48.8584, 2.2945)', '10.5012 and nothing beside it']) {
    assert.deepEqual(exactPoints(fine, town), [], fine);
  }
});

test('no exact point near a town stands in the repository unless it is public ground, water or a landmark', () => {
  const files = execFileSync('git', ['ls-files', '-z'], { cwd: ROOT, maxBuffer: 1 << 28 }).toString().split('\0');
  const looked = files.filter((f) => TEXT.test(f) && !SKIP.some((s) => s.test(f)));
  assert.ok(looked.length > 1000, 'test setup: only ' + looked.length + ' files looked at');
  const bad = looked.filter((f) => fs.existsSync(path.join(ROOT, f)))
    .flatMap((f) => exactPoints(fs.readFileSync(path.join(ROOT, f), 'utf8'), LOCALES).map((line) => f + ':' + line));
  assert.deepEqual(bad, [], 'an exact point can be somebody\'s home: write three decimals or fewer, use a landmark somewhere else, or, for public ground or water, name it in PUBLIC');
});
