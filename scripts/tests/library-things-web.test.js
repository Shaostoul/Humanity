// The Library's catalog of things on the website (web/pages/library-things.js, 2026-12-08,
// docs/design/library-catalog.md): held to the SAME answer as the desktop app's model
// (src/gui/pages/library/things.rs). Both read tests/fixtures/catalog/ and must match every line of
// its expected.json: the same things in the same order for each query, the same links, reverse
// links, pairs, made-up things, All counts and ranges. Both read the one shipped categories file,
// and a new list there is one row of data.
// Run: node --test scripts/tests/library-things-web.test.js
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const T = require('../../web/pages/library-things.js');

const ROOT = path.resolve(__dirname, '..', '..');
const FIXTURE = path.join(ROOT, 'tests', 'fixtures', 'catalog');
const read = (dir) => (rel) => {
  try { return fs.readFileSync(path.join(dir, rel), 'utf8'); } catch (e) { return null; }
};
const expected = JSON.parse(fs.readFileSync(path.join(FIXTURE, 'expected.json'), 'utf8'));
const nameOf = (things, r) => things.categories[r.cat].id + '/' + T.thing(things, r).key;
const byName = (things, s) => {
  const [c, k] = s.split('/');
  const r = T.find(things, c, k);
  assert.ok(r, 'the fixture has no ' + s);
  return r;
};

test('the fixture reads without a problem', () => {
  const things = T.load(read(FIXTURE));
  assert.deepStrictEqual(things.problems, []);
  assert.deepStrictEqual(things.categories.map((c) => c.id), ['herbs', 'tools', 'uses']);
});

// Red, 2026-12-08, with the Best order's ties broken by list before name: "every real thing, no
// search: by name, a leading The set aside" (herbs/garlic and herbs/onion pulled ahead of the tools).
test('every query gives the expected order, as the app does', () => {
  const things = T.load(read(FIXTURE));
  for (const c of expected.cases) {
    const q = c.query;
    const query = {
      text: q.text,
      category: q.list === null ? null : T.category(things, q.list),
      group: q.kind,
      madeUp: q.made_up,
      sort: q.sort,
      descending: q.descending,
    };
    assert.deepStrictEqual(T.visible(things, query).map((r) => nameOf(things, r)), c.keys, c.what);
  }
  for (const [thing, name] of Object.entries(expected.names)) {
    assert.strictEqual(T.thing(things, byName(things, thing)).name, name, thing + "'s name");
  }
});

// Red, 2026-12-08, with links that never open anything: "herbs/garlic harvest_item" (+ 'garlic_bulb:none',
// - 'tools/garlic_bulb').
test('cross-links resolve as they do in the app', () => {
  const things = T.load(read(FIXTURE));
  for (const [at, want] of Object.entries(expected.links)) {
    const [thing, field] = at.split(' ');
    const r = byName(things, thing);
    const col = T.column(things.categories[r.cat], field);
    const got = T.links(things, r, col).map((l) => (l.to ? nameOf(things, l.to) : l.id + ':none'));
    assert.deepStrictEqual(got, want, at);
  }
  for (const [thing, want] of Object.entries(expected.back)) {
    const r = byName(things, thing);
    const got = T.backLinks(things, r).map((b) => nameOf(things, b.from) + ' ' + things.categories[b.from.cat].columns[b.column].field);
    assert.deepStrictEqual(got, want, 'what names ' + thing);
  }
  for (const [at, want] of Object.entries(expected.pairs)) {
    const [thing, field] = at.split(' ');
    const r = byName(things, thing);
    const got = T.pairs(things, r, T.column(things.categories[r.cat], field)).map((p) => nameOf(things, p));
    assert.deepStrictEqual(got, want, at);
  }
  for (const [thing, want] of Object.entries(expected.same)) {
    assert.deepStrictEqual(T.sameThing(things, byName(things, thing)).map((r) => nameOf(things, r)), want, thing + ' in other lists');
  }
  const madeUp = [];
  things.categories.forEach((c, ci) => c.things.forEach((t, ti) => { if (t.madeUp) madeUp.push(nameOf(things, { cat: ci, thing: ti })); }));
  assert.deepStrictEqual(madeUp, expected.made_up);
  assert.strictEqual(T.countAll(things, false), expected.count_all.real, "All counts each real thing once");
  assert.strictEqual(T.countAll(things, true), expected.count_all.made_up, "and each made-up thing");
  for (const [at, want] of Object.entries(expected.ranges)) {
    const [thing, field] = at.split(' ');
    const g = T.range(things, byName(things, thing), field);
    assert.deepStrictEqual(g ? [g.min, g.max, g.count] : null, want, 'the range of ' + at);
  }
});

// WEB AND NATIVE READ THE SAME CATEGORIES FILE: the website's catalog names the file the app's
// model names (things.rs CATEGORIES_FILE), and reading the shipped data folder through it gives
// every list it names, with no problem.
// Red, 2026-12-08, with the website pointed at a categories file of its own
// (things/web-categories.csv): "the website reads data/things/web-categories.csv; the app reads
// data/things/categories.csv".
test('web and native read the same categories file', () => {
  const rs = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'pages', 'library', 'things.rs'), 'utf8');
  const m = /pub const CATEGORIES_FILE: &str = "([^"]+)";/.exec(rs);
  assert.ok(m, 'things.rs names its categories file');
  assert.strictEqual(T.CATEGORIES_FILE, m[1], 'the website reads data/' + T.CATEGORIES_FILE + '; the app reads data/' + m[1]);
  const c = /pub const COLUMNS_FILE: &str = "([^"]+)";/.exec(rs);
  assert.strictEqual(T.COLUMNS_FILE, c && c[1], 'the columns file too');
  const things = T.load(read(path.join(ROOT, 'data')));
  assert.deepStrictEqual(things.problems, [], 'the shipped catalog reads whole on the website');
  assert.ok(things.categories.length >= 10);
  for (const cat of things.categories) assert.ok(cat.things.length > 0, cat.id + ' gave nothing');
});

// A NEW LIST IS ONE ROW OF DATA, on the website too (the app's twin is a_new_list_is_one_row_of_data
// in things_tests.rs): the shipped categories file with one more row, naming a file no code has
// heard of, gives that list, searchable in All, its column's unit from columns.csv.
// Red, 2026-12-08, with load keeping only the lists an array in the script named: "AssertionError:
// the new list was not read, actual: false, expected: true".
test('a new list is one row of data', () => {
  const shipped = read(path.join(ROOT, 'data'));
  const kites = 'id,name,kind,description,span_m\nbox_kite,Box Kite,cellular,A kite of boxes.,1.2\n' +
    'delta_kite,Delta Kite,flat,A triangle kite.,1.8\nsled_kite,Sled Kite,flat,A kite bowed by the wind.,1.5\n';
  const withKites = (rel) => {
    if (rel === T.CATEGORIES_FILE) return shipped(rel).replace(/\n?$/, '\n') + 'kites,made,test_only/kites.csv,id,name,description,kind,,yes,,,\n';
    if (rel === T.COLUMNS_FILE) return shipped(rel).replace(/\n?$/, '\n') + 'kites,span_m,m,number,,,,y,real,,\n';
    if (rel === 'test_only/kites.csv') return kites;
    return shipped(rel);
  };
  const things = T.load(withKites);
  const ci = T.category(things, 'kites');
  assert.ok(ci >= 0, 'the new list was not read');
  assert.deepStrictEqual(things.problems, []);
  const mine = T.visible(things, { text: '', category: ci, group: null, madeUp: false, sort: 'best', descending: false });
  assert.deepStrictEqual(mine.map((r) => T.thing(things, r).name), ['Box Kite', 'Delta Kite', 'Sled Kite']);
  const found = T.visible(things, { text: 'kite', category: null, group: null, madeUp: false, sort: 'best', descending: false })
    .filter((r) => r.cat === ci).map((r) => T.thing(things, r).key);
  assert.deepStrictEqual(found, ['box_kite', 'delta_kite', 'sled_kite'], "the new list's things are in the search of All");
  assert.strictEqual(T.column(things.categories[ci], 'span_m').unit, 'm');
  assert.ok(T.range(things, T.find(things, 'kites', 'delta_kite'), 'span_m'), 'its numbers have a range among its kind');
});

test('a table reads as the game reads it', () => {
  const t = T.parseCsv('﻿# a note\nid,name,extra\n\nfork, The Fork \nknife,Knife,sharp\n"a, b","say ""hi""",x\n');
  assert.deepStrictEqual(t.headers, ['id', 'name', 'extra']);
  assert.deepStrictEqual(t.rows, [['fork', 'The Fork', ''], ['knife', 'Knife', 'sharp'], ['a, b', 'say "hi"', 'x']]);
});

// The website's three views show the same things in the same order: each draws Catalog's one
// order, read back here from a tiny DOM.
// Red, 2026-12-08, with the table drawing its rows from the end: "the table" (Onion, Garlic, Onion
// Bulb, Garlic Bulb against Garlic Bulb, Onion Bulb, Garlic, Onion).
test('each web view lists the same things in the same order', () => {
  const things = T.load(read(FIXTURE));
  const drawn = (view) => {
    const host = fakeDoc().createElement('div');
    const cat = new T.Catalog(host, {});
    cat.things = things;
    cat.view = view;
    cat.q.text = 'bulb';
    cat.draw();
    const names = [];
    walk(host, (n) => { if (/(^| )(card-name|things-name)( |$)/.test(n.className || '')) names.push(n.textContent); });
    return names;
  };
  const want = ['Garlic Bulb', 'Onion Bulb', 'Garlic', 'Onion'];
  assert.deepStrictEqual(drawn('cards'), want, 'the tiles');
  assert.deepStrictEqual(drawn('list'), want, 'the list');
  assert.deepStrictEqual(drawn('table'), want, 'the table');
});

// A DOM just big enough for the catalog to draw into (createElement, appendChild, textContent).
function fakeDoc() {
  const doc = {
    createElement(tag) {
      return {
        tagName: tag, ownerDocument: doc, children: [], className: '', style: {}, dataset: {}, attrs: {},
        _text: '',
        set textContent(v) { this._text = String(v); this.children = []; },
        get textContent() { return this._text + this.children.map((c) => c.textContent).join(''); },
        appendChild(c) { this.children.push(c); return c; },
        setAttribute(k, v) { this.attrs[k] = v; },
        addEventListener() {},
        querySelector() { return null; },
      };
    },
    createTextNode(t) { return { textContent: t, children: [] }; },
  };
  return doc;
}
function walk(n, f) { f(n); (n.children || []).forEach((c) => walk(c, f)); }
