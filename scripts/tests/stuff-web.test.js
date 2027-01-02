// Your stuff on the website (docs/design/stuff.md rung 1, 2026-12-10).
//
// Run: node --test scripts/tests/stuff-web.test.js
//
// web/shared/stuff-store.js is the website's twin of src/gui/stuff_store.rs: the same record, the
// same limits, the same rules, and the list kept encrypted in this browser only. This proves:
//  1. The rules: words clamped as the desktop clamps them, a bad id dropped, the filters, the
//     search, the places and the grouping ("No place yet" last).
//  2. The record is the desktop's shape: fields in the desktop's order, empty ones left out.
//  3. What is kept comes back after the page opens again, and the stored bytes hold no word of it.
//  4. A record sealed under another key (another seed, or damaged) is copied aside whole and never
//     written over; the list starts empty and says so.
//  5. The page's markup: every control has a hint, and the page loads the store and the key.

'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const S = require(path.join(WEB, 'shared', 'stuff-store.js'));
const { merged } = require(path.join(WEB, 'shared', 'sealed-list.js'));

/** An in-memory IndexedDB with in-line keys (keyPath), enough for the store. */
function fakeIdb() {
  const dbs = new Map();
  const later = (f) => setTimeout(f, 0);
  return {
    dbs,
    open(name) {
      const req = {};
      later(() => {
        let data = dbs.get(name);
        const fresh = !data;
        if (fresh) { data = new Map(); dbs.set(name, data); }
        const db = {
          objectStoreNames: { contains: (s) => data.has(s) },
          createObjectStore: (s, opts) => { const m = new Map(); m.keyPath = opts && opts.keyPath; data.set(s, m); },
          // A transaction says it committed (oncomplete) once every request made in it has run.
          transaction: (s) => {
            const tx = {};
            let pending = 0;
            tx.objectStore = () => {
              const store = data.get(s);
              const op = (f) => {
                const r = {};
                pending++;
                later(() => {
                  r.result = f();
                  if (r.onsuccess) r.onsuccess();
                  if (--pending === 0) later(() => { if (tx.oncomplete) tx.oncomplete(); });
                });
                return r;
              };
              return {
                get: (k) => op(() => (store.has(k) ? structuredClone(store.get(k)) : undefined)),
                put: (v) => op(() => { store.set(v[store.keyPath], structuredClone(v)); return v[store.keyPath]; }),
                delete: (k) => op(() => { store.delete(k); }),
              };
            };
            return tx;
          },
        };
        req.result = db;
        if (fresh && req.onupgradeneeded) req.onupgradeneeded();
        if (req.onsuccess) req.onsuccess();
      });
      return req;
    },
  };
}

/** The AES-GCM key getPqStuffKey makes, from a seed. */
async function stuffKey(seedByte) {
  const seed = new Uint8Array(32).fill(seedByte);
  const base = await crypto.subtle.importKey('raw', seed, 'HKDF', false, ['deriveKey']);
  return crypto.subtle.deriveKey(
    { name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(0), info: new TextEncoder().encode('hum/stuff-web/v1') },
    base, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
}

test('words are clamped as the desktop clamps them, and a bad id is dropped', () => {
  const it = S.newItem('x'.repeat(500), 1);
  assert.equal([...it.name].length, S.NAME_MAX);
  assert.match(it.id, /^[0-9a-f]{32}$/);
  const kept = S.clamped({ ...it, place: 'p\u0007lace', count: 9e9, notes: 'one\ntwo', lent_to: 'Ann\u0000' });
  assert.equal(kept.place, 'place', 'control characters go');
  assert.equal(kept.count, S.COUNT_MAX);
  assert.equal(kept.notes, 'one\ntwo', 'notes keep their lines');
  assert.equal(kept.lent_to, 'Ann');
  assert.equal(S.clamped({ ...it, count: undefined }).count, 1, 'no count is one');
  assert.equal(S.clamped({ ...it, id: 'not-an-id' }), null);
});

test('the filters, the search, the places and the grouping', () => {
  const mk = (name, extra) => ({ ...S.newItem(name, 1), ...extra });
  const items = [
    mk('Drill', { place: 'Garage', lent_to: 'Marcus' }),
    mk('Rice', { place: 'Pantry', runs_out: true, count: 12 }),
    mk('Ladder', { place: 'garage' }),
    mk('Lantern', {}),
  ];
  assert.deepEqual(items.filter((i) => S.keeps('lasts', i)).map((i) => i.name), ['Drill', 'Ladder', 'Lantern']);
  assert.deepEqual(items.filter((i) => S.keeps('runs_out', i)).map((i) => i.name), ['Rice']);
  assert.deepEqual(items.filter((i) => S.keeps('lent', i)).map((i) => i.name), ['Drill']);
  assert.deepEqual(items.filter((i) => S.matches(i, 'marc')).map((i) => i.name), ['Drill'], 'the search reads the borrower too');
  assert.deepEqual(S.places(items), ['Garage', 'Pantry'], 'each place once, as first written');
  assert.deepEqual(S.groups(items).map(([p, g]) => [p, g.map((i) => i.name)]), [
    ['Garage', ['Drill', 'Ladder']],
    ['Pantry', ['Rice']],
    ['', ['Lantern']],
  ], '"No place yet" last');
});

test('the record is the desktop shape: its order, empty fields left out', () => {
  const it = { id: 'a'.repeat(32), name: 'Drill', model: '', count: 1, place: '', runs_out: false, lent_to: 'Marcus', notes: '', created_at: 5, updated_at: 6 };
  assert.equal(JSON.stringify(S.body([it])), '{"v":1,"items":[{"id":"' + 'a'.repeat(32) + '","name":"Drill","lent_to":"Marcus","created_at":5,"updated_at":6}]}');
  assert.deepEqual(S.itemsOf(S.body([it])), [it], 'and reads back whole');
  assert.equal(S.itemsOf({ v: 2, items: [] }), null, 'another version is not a body');
});

test('the record is the bytes the desktop writes (scripts/tests/fixtures/stuff-record-v1.json)', () => {
  const fx = JSON.parse(fs.readFileSync(path.join(ROOT, 'scripts', 'tests', 'fixtures', 'stuff-record-v1.json'), 'utf8'));
  assert.equal(JSON.stringify(S.body(fx.items)), fx.written, 'the website writes the fixture\'s bytes');
  assert.deepEqual(S.itemsOf(JSON.parse(fx.written)), fx.items, 'and reads them back whole');
});

test('two pages made one: the later change wins, adds and deletes on either side hold', () => {
  const it = (id, name, at) => ({ ...S.newItem(name, 1), id: id.repeat(32), updated_at: at });
  // This page last saw a@5 and b@5.
  const base = new Map([['a'.repeat(32), 5], ['b'.repeat(32), 5]]);
  const mineA = it('a', 'Drill (mine)', 9);
  const mine = [mineA, it('b', 'Saw', 5), it('c', 'Added here', 7)];
  const stored = [it('a', 'Drill (theirs)', 6), it('d', 'Added there', 8)]; // b deleted there
  const out = merged(stored, mine, base);
  assert.deepEqual(out.map((x) => x.name), ['Drill (mine)', 'Added here', 'Added there'], 'b was deleted there and not changed here');
  assert.equal(out[0], mineA, 'the page keeps its own object, so an open field stays bound');
  const theirsLater = merged([it('a', 'Drill (theirs, later)', 10)], [mineA], base);
  assert.equal(theirsLater[0], mineA, 'still the same object');
  assert.equal(mineA.name, 'Drill (theirs, later)', 'the later change copied in');
  assert.deepEqual(merged([it('b', 'Saw', 5)], [], base), [], 'deleted here: not brought back');
  assert.deepEqual(merged([], [it('b', 'Saw', 6)], base).map((x) => x.name), ['Saw'], 'changed here after it was deleted there: kept');
});

test('two open tabs lose nothing of each other\'s (the review of rung 1)', async () => {
  // Seen red before save() read and merged: tab B's save left only Saw, and tab A's next save
  // wrote Drill back over it.
  const idb = fakeIdb();
  const key = await stuffKey(3);
  const a = await S.openStore('abc123', key, idb);
  const b = await S.openStore('abc123', key, idb);
  await a.load();
  await b.load();
  a.items.push(S.newItem('Drill', 1));
  assert.equal(await a.save(), true);
  b.items.push(S.newItem('Saw', 2));
  assert.equal(await b.save(), true);
  assert.deepEqual(b.items.map((x) => x.name), ['Saw', 'Drill'], 'B took in what A wrote');
  a.items[0].updated_at = 50;
  a.items[0].notes = 'Charged';
  assert.equal(await a.save(), true);
  const c = await S.openStore('abc123', key, idb);
  await c.load();
  assert.deepEqual(c.items.map((x) => [x.name, x.notes]).sort(), [['Drill', 'Charged'], ['Saw', '']], 'both kept, and A\'s change');
  // A deletes Drill; B, still holding it unchanged, saves: it stays deleted.
  a.items = a.items.filter((x) => x.name !== 'Drill');
  assert.equal(await a.save(), true);
  await b.refresh();
  assert.deepEqual(b.items.map((x) => x.name), ['Saw'], 'refresh takes in the delete');
  b.items.push(S.newItem('Hammer', 3));
  assert.equal(await b.save(), true);
  const d = await S.openStore('abc123', key, idb);
  await d.load();
  assert.deepEqual(d.items.map((x) => x.name).sort(), ['Hammer', 'Saw']);
});

test('what is kept comes back, and the stored bytes hold no word of it', async () => {
  const idb = fakeIdb();
  const key = await stuffKey(7);
  const a = await S.openStore('abc123', key, idb);
  await a.load();
  assert.equal(a.problem(), null);
  const drill = { ...S.newItem('Cordless drill', 1), place: 'Garage, shelf 3', lent_to: 'Marcus' };
  a.items.push(drill);
  assert.equal(await a.save(), true);
  // The bytes read AS TEXT, so a word kept in the clear would show (BUG-536: turned into numbers first,
  // as they were, no word could ever match and the check could not fail).
  const raw = [...idb.dbs.get('humanity_stuff').get('parts').values()].map((r) => JSON.stringify({ ...r, ct: new TextDecoder().decode(new Uint8Array(r.ct)) })).join('\n');
  assert.ok(!/drill|Garage|Marcus|abc123/i.test(raw), 'encrypted, and the record is not named by the identity');
  const b = await S.openStore('abc123', key, idb);
  await b.load();
  assert.deepEqual(b.items, [drill]);
});

test('a record another seed sealed is copied aside whole, never written over', async () => {
  const idb = fakeIdb();
  const mine = await S.openStore('abc123', await stuffKey(1), idb);
  await mine.load();
  mine.items.push(S.newItem('Mine', 1));
  await mine.save();
  const parts = idb.dbs.get('humanity_stuff').get('parts');
  const [scope] = [...parts.keys()];
  const before = structuredClone(parts.get(scope));
  const other = await S.openStore('abc123', await stuffKey(2), idb);
  await other.load();
  const p = other.problem();
  assert.equal(p && p.kind, 'kept');
  assert.deepEqual(Array.from(parts.get(p.key).ct), Array.from(before.ct), 'kept as it was');
  assert.equal(parts.has(scope), false, 'nothing left where a save would write over it');
  assert.deepEqual(other.items, [], 'the list starts empty');
});

test('the page: every control has a hint, and it loads the store and the key', () => {
  const html = fs.readFileSync(path.join(WEB, 'pages', 'stuff.html'), 'utf8');
  const app = fs.readFileSync(path.join(WEB, 'pages', 'stuff-app.js'), 'utf8');
  for (const tag of html.match(/<(button|input)\b[^>]*>/g)) {
    assert.match(tag, /data-i18n-tip="stuff\.[a-z_]+_hint"/, `a hint on ${tag.slice(0, 60)}`);
  }
  assert.match(html, /\/shared\/sealed-list\.js[\s\S]*\/shared\/stuff-store\.js/, 'the list first, which the store stands on');
  assert.match(html, /\/shared\/pq-relay-auth\.js/);
  assert.match(app, /getPqStuffKey/);
  assert.ok(!/innerHTML/.test(app), 'built with DOM calls and textContent only');
  const auth = fs.readFileSync(path.join(WEB, 'shared', 'pq-relay-auth.js'), 'utf8');
  assert.match(auth, /getPqStuffKey = \(\) => keptKey\('hum\/stuff-web\/v1'\)/, 'the key domain the cryptography table names');
});
