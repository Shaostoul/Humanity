// The website's Find and Directions aboard (Maps increment 4, rungs 1 and 2; web/shared/ship-find.js)
// give the app's answers: the ways, their legs in words and what a search lists are the ones the app
// worked out on the same ship and wrote into data/maps/ship_find.json (`checks`, by
// src/gui/pages/maps/search_tests.rs `web_ship_find`), and the words read as the app's do.
//
// Run: node --test scripts/tests/ship-find-web.test.js
//
// Seen red 2026-12-20, each test with a break in ship-find.js:
// - a door's metres counted to the place left: "zone:commons's places", the Commons missing from
//   the legs;
// - the distance left out of the search's order: '"commons"', the list in another order;
// - no "below" check: "pod:p1", { not: 'maps.find.no_way' } where 'maps.find.below' was expected;
// - kilometres as `(m / 1000).toFixed(1)`: "a half up, though 1.15 is a hair under it in floating
//   point", '1.1 km' where '1.2 km' was expected; and a result without its place: "a machine says
//   where it stands", 'Machine' where 'Machine, The Commons' was expected.
// Rung 2, 2026-12-22: a ride timed as a walk of its metres, "home:p1 to thing:pod_workbench: 10.97 s,
//   the app's 28.97 s"; and a stretch drawn full when only its far end is on the level shown, "the ride
//   itself is on neither level, so it stays faint", 4 !== 3.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const F = require(path.join(ROOT, 'web', 'shared', 'ship-find.js'));
const sf = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'maps', 'ship_find.json'), 'utf8'));
const en = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));

/** en.json's words for `key`, with {{name}} filled from `vars`: the shape web/shared/i18n.js gives. */
function t(key, vars) {
  const words = key.split('.').reduce((o, k) => (o ? o[k] : undefined), en);
  assert.strictEqual(typeof words, 'string', `en.json has ${key}`);
  return words.replace(/\{\{(\w+)\}\}/g, (_, k) => String(vars && vars[k] !== undefined ? vars[k] : `{{${k}}}`));
}

const byId = (id) => {
  const f = sf.finds.find((x) => x.id === id);
  assert.ok(f, `ship_find.json has ${id}`);
  return f;
};

/** A leg's words with their number taken out, and the number: the file's metres are rounded to a
 *  centimetre an edge, so a sum may read a metre away from the app's. */
const parts = (words) => {
  const m = words.match(/^(.*?)([\d.]+) (m|km|s|min)$/);
  assert.ok(m, `a leg ends in its metres or its seconds: ${words}`);
  return [m[1] + m[3], Number(m[2])];
};

test('every way the app worked out is the way the website finds, leg by leg, in the same words', () => {
  assert.ok(sf.checks.routes.length >= 8, 'the app wrote its ways');
  for (const c of sf.checks.routes) {
    const way = F.directions(sf, byId(c.from), byId(c.to));
    const what = `${c.from} to ${c.to}`;
    assert.ok(!way.not, `${what}: ${way.not}`);
    assert.ok(Math.abs(way.length_m - c.length_m) < 0.1, `${what}: ${way.length_m} m, the app's ${c.length_m} m`);
    assert.ok(Math.abs(way.time_s - c.time_s) < 0.1, `${what}: ${way.time_s} s, the app's ${c.time_s} s`);
    const legs = F.legsWords(t, sf, way).map(parts), want = c.legs.map(parts);
    assert.deepStrictEqual(legs.map((l) => l[0]), want.map((l) => l[0]), `${what}'s legs`);
    legs.forEach((l, i) => assert.ok(Math.abs(l[1] - want[i][1]) <= 1, `${what}, ${l[0]}: ${l[1]}, the app's ${want[i][1]}`));
    assert.strictEqual(F.walkWords(t, way), c.words, what);
    assert.ok(way.line.length >= 2, 'a line to draw');
  }
});

test('the way down to your pod rides your lift, and each level shows its own part of it full', () => {
  // The one that ends in the pod: farther ways go down by your lift too, and on along the lowest floor or by tram.
  const bench = sf.checks.routes.find((c) => c.from === sf.home && /^Lift down/.test(c.legs[1] || '') && c.legs.length === 3);
  assert.ok(bench, 'the app wrote a way down in your lift');
  const way = F.directions(sf, byId(sf.home), byId(bench.to));
  assert.deepStrictEqual(way.rides, [F.BY.lift], 'it rides');
  assert.deepStrictEqual([way.line[0][2], way.line[way.line.length - 1][2]], [0, -2], 'from the ground to the lowest level');
  const ground = F.runs(way.line, 0), below = F.runs(way.line, -2);
  assert.deepStrictEqual([ground.map((r) => r[0]), below.map((r) => r[0])], [[true, false], [false, true]], 'full on the level shown, faint on the other');
  const [full, faint] = ground;
  assert.deepStrictEqual(faint[1][0], full[1][full[1].length - 1], 'no gap where the lift goes down');
  assert.strictEqual(below[1][1].length, way.line.filter((p) => p[2] === -2).length, 'the ride itself is on neither level, so it stays faint');
});

// Grok, issue 111 (BUG-740): station to station read "by lift and tram" with no lift among its legs.
// Seen red 2026-12-24 on the file before it.
test('a way names what it rides and nothing it does not', () => {
  const ids = ['zone:town-station', 'zone:fore-station', 'zone:hub-station', 'zone:commons', 'zone:hub-green', sf.home];
  const seen = new Set();
  for (const from of ids) for (const to of ids) {
    const way = F.directions(sf, byId(from), byId(to));
    if (way.not) continue;
    const legs = F.legsWords(t, sf, way), words = F.walkWords(t, way), what = `${from} to ${to}: ${words}`;
    const lift = legs.some((l) => /^Lift /.test(l)), tram = legs.some((l) => /^Tram /.test(l));
    assert.strictEqual(/\blift\b/.test(words), lift, what);
    assert.strictEqual(/\btram\b/.test(words), tram, what);
    seen.add(`${lift} ${tram}`);
  }
  assert.ok(seen.has('false true') && seen.has('true true') && seen.has('false false'), 'a tram alone, a tram and lifts, and a walk: ' + [...seen]);
});

test('every search lists what the app listed, in its order', () => {
  assert.ok(sf.checks.searches.length >= 4, 'the app wrote its searches');
  for (const c of sf.checks.searches) {
    const got = F.search(sf.finds, c.query, byId(c.near).at, sf.most_results).map((f) => f.id);
    assert.deepStrictEqual(got, c.ids, `"${c.query}"`);
  }
  assert.deepStrictEqual(F.search(sf.finds, '   ', null, 8), [], 'an empty query lists nothing');
});

test('accents aside, and no two rows that read the same (GitHub 131 and 118)', () => {
  const rows = (q) => F.search(sf.finds, q, null, 50).map((f) => f.name + ', ' + f.place);
  assert.ok(rows('cafe').length > 0);
  assert.deepStrictEqual(rows('cafe'), rows('Café'));
  for (const q of ['measuring rod', 'lift']) assert.ok(rows(q).length > 0 && new Set(rows(q)).size === rows(q).length, q + ': ' + rows(q).join('; '));
});

test('where no walk reaches, the website says why as the app does', () => {
  const home = byId(sf.home);
  const below = sf.finds.filter((f) => f.kind === 'hangar');
  assert.ok(below.length > 1, 'the hangars are found');
  for (const f of below) assert.deepStrictEqual(F.directions(sf, home, f), { not: 'maps.find.below' }, f.id);
  const commons = byId('zone:commons');
  assert.deepStrictEqual(F.directions(sf, commons, commons), { not: 'maps.find.arrived' });
});

test('distances and minutes read as the app reads them', () => {
  assert.strictEqual(F.distanceWords(t, 42.4), '42 m');
  assert.strictEqual(F.distanceWords(t, 1250), '1.3 km');
  assert.strictEqual(F.distanceWords(t, 1150), '1.2 km', 'a half up, though 1.15 is a hair under it in floating point');
  const walk = (m) => F.walkWords(t, { length_m: m, time_s: m / sf.walk_mps, rides: [] });
  assert.strictEqual(walk(60), '60 m, under a minute on foot');
  assert.strictEqual(walk(250), '250 m, about 3 min on foot');
  assert.strictEqual(F.walkWords(t, { length_m: 30, time_s: 40, rides: [F.BY.lift] }), '30 m on foot and by lift, under a minute');
  assert.strictEqual(F.starts(sf)[0].id, sf.home, 'a walk starts from your home unless you pick another');
  const rack = sf.finds.find((f) => f.name === 'Mushroom rack' && f.place === byId('zone:commons').name);
  assert.strictEqual(F.kindWords(t, rack), 'Machine, ' + rack.place, 'a machine says where it stands');
  assert.strictEqual(F.kindWords(t, byId(sf.home)), 'Home', 'a home says only what it is');
});

// Grok, issue 116 (BUG-745): 22 names stood twice in the From list with nothing to tell them apart. Seen
// red 2026-12-24 on the names alone: "Composter", "First-aid room", "Lift, The Fore Green" and 19 more.
test('no two places to start from read the same', () => {
  const list = F.startNames(t, sf);
  const twice = list.map((f) => f.name).filter((n, i, all) => all.indexOf(n) !== i);
  assert.deepStrictEqual(twice, []);
  assert.strictEqual(list[0].id, sf.home, 'your home first');
  const named = (n) => list.filter((f) => f.name.startsWith(n)).map((f) => f.name);
  assert.deepStrictEqual(named('First-aid room'), ['First-aid room, The Commons', 'First-aid room, The South Commons']);
  // Only a pair of lifts side by side is left out, never a place that stands somewhere else.
  const kept = new Set(list.map((f) => f.id));
  for (const f of F.starts(sf).filter((x) => !kept.has(x.id))) {
    const twin = F.starts(sf).find((x) => x.name === f.name && kept.has(x.id));
    assert.ok(twin && Math.hypot(...f.at.map((v, i) => v - twin.at[i])) < 5, f.id + ' stands beside the one listed');
  }
});
