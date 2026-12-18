// Your notes on the website, kept encrypted in this browser (2026-12-17, BUG-534).
//
// Run: node --test scripts/tests/notes-web.test.js
//
// Until then the Notes page kept every note and log entry in plain text in localStorage
// (hos_notes_v1, hos_logbook_v1), unless a note was locked with a passphrase. web/shared/
// notes-store.js keeps both in one record per identity in IndexedDB, sealed under the identity's
// key (getPqNotesKey), the Stuff page's way. This proves:
//  1. What is kept comes back when the page opens again, and the stored bytes hold no word of it
//     (seen red 2026-12-17 with the encrypt step skipped: "encrypted").
//  2. A note locked with a passphrase stays locked inside the record, and the passphrase the page
//     holds while it is open never goes in.
//  3. A record sealed under another key is copied aside whole, never written over.
//  4. Two open tabs lose nothing of each other's notes or log entries.
//  5. The page reads and writes no localStorage, loads the store and the key before itself, and
//     says when the notes are locked (seen red 2026-12-17 against the page as it was).

'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const N = require(path.join(WEB, 'shared', 'notes-store.js'));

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

/** The AES-GCM key getPqNotesKey makes, from a seed. */
async function notesKey(seedByte) {
  const seed = new Uint8Array(32).fill(seedByte);
  const base = await crypto.subtle.importKey('raw', seed, 'HKDF', false, ['deriveKey']);
  return crypto.subtle.deriveKey(
    { name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(0), info: new TextEncoder().encode('hum/notes-web/v1') },
    base, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
}

const note = (id, title, content, at) => ({ id, title, content, encrypted: false, createdAt: at, updatedAt: at });
const entry = (id, title, body, at) => ({ id, title, body, tags: ['garden'], created: new Date(at).toISOString(), updated: new Date(at).toISOString() });
// Every stored record with its bytes read AS TEXT, so a word kept in the clear would show (bytes
// turned into numbers could never match a word).
const rows = (idb) => [...idb.dbs.get('humanity_notes').get('parts').values()].map((r) => JSON.stringify({ ...r, ct: new TextDecoder().decode(new Uint8Array(r.ct)) })).join('\n');

test('what is kept comes back, and the stored bytes hold no word of it', async () => {
  const idb = fakeIdb();
  const key = await notesKey(7);
  const a = await N.openStore('abc123', key, idb);
  await a.load();
  assert.equal(a.problem(), null);
  a.notes.push(note('n1', 'Seeds', 'Order tomato seed by March.', 1000));
  a.log.push(entry('l1', 'Tuesday', 'Planted the beans.', 2000));
  assert.equal(await a.save(), true);
  assert.ok(!/tomato|Seeds|beans|Tuesday|garden|abc123/i.test(rows(idb)), 'encrypted, and the record is not named by the identity');
  const b = await N.openStore('abc123', key, idb);
  await b.load();
  assert.deepEqual(b.notes, [note('n1', 'Seeds', 'Order tomato seed by March.', 1000)]);
  assert.deepEqual(b.log, [entry('l1', 'Tuesday', 'Planted the beans.', 2000)]);
});

test('a note locked with a passphrase stays locked, and its passphrase never goes in', async () => {
  const idb = fakeIdb();
  const key = await notesKey(8);
  const a = await N.openStore('abc123', key, idb);
  await a.load();
  const sealed = { v: 2, salt: 'c2FsdA==', iv: 'aXY=', ct: 'Y3Q=' };
  a.notes.push({ ...note('n2', 'Bank', '', 3000), content: sealed, encrypted: true, _unlockPassphrase: 'open sesame' });
  assert.equal(await a.save(), true);
  const b = await N.openStore('abc123', key, idb);
  await b.load();
  assert.deepEqual(b.notes[0].content, sealed, 'the passphrase bundle as it was');
  assert.equal(b.notes[0].encrypted, true);
  assert.equal('_unlockPassphrase' in b.notes[0], false, 'the open note\'s passphrase is not kept');
  assert.equal(JSON.stringify(N.body(a.notes, a.log)).includes('open sesame'), false);
  assert.equal(N.clampNote({ id: 'x', encrypted: true, content: { salt: 1 } }), null, 'a locked note whose bundle is not one is dropped');
  assert.equal(N.clampNote({ id: '', title: 't' }), null, 'a note with no id is dropped');
});

test('a record another seed sealed is copied aside whole, never written over', async () => {
  const idb = fakeIdb();
  const mine = await N.openStore('abc123', await notesKey(1), idb);
  await mine.load();
  mine.notes.push(note('n1', 'Mine', '', 1));
  await mine.save();
  const parts = idb.dbs.get('humanity_notes').get('parts');
  const [scope] = [...parts.keys()];
  const before = structuredClone(parts.get(scope));
  const other = await N.openStore('abc123', await notesKey(2), idb);
  await other.load();
  const p = other.problem();
  assert.equal(p && p.kind, 'kept');
  assert.deepEqual(Array.from(parts.get(p.key).ct), Array.from(before.ct), 'kept as it was');
  assert.equal(parts.has(scope), false, 'nothing left where a save would write over it');
  assert.deepEqual([other.notes, other.log], [[], []], 'the notes start empty');
});

test('two open tabs lose nothing of each other\'s notes or log entries', async () => {
  const idb = fakeIdb();
  const key = await notesKey(3);
  const a = await N.openStore('abc123', key, idb);
  const b = await N.openStore('abc123', key, idb);
  await a.load();
  await b.load();
  a.notes.push(note('na', 'From A', '', 10));
  assert.equal(await a.save(), true);
  b.log.push(entry('lb', 'From B', '', 20));
  assert.equal(await b.save(), true);
  assert.deepEqual(b.notes.map((n) => n.title), ['From A'], 'B took in A\'s note');
  a.notes[0].content = 'changed in A';
  a.notes[0].updatedAt = 30;
  assert.equal(await a.save(), true);
  const c = await N.openStore('abc123', key, idb);
  await c.load();
  assert.deepEqual([c.notes.map((n) => n.content), c.log.map((e) => e.title)], [['changed in A'], ['From B']], 'both kept, and A\'s change');
  // A deletes its note; B, still holding it unchanged, saves: it stays deleted.
  a.notes = a.notes.filter((n) => n.id !== 'na');
  assert.equal(await a.save(), true);
  b.log[0].body = 'more';
  b.log[0].updated = new Date(40).toISOString();
  assert.equal(await b.save(), true);
  const d = await N.openStore('abc123', key, idb);
  await d.load();
  assert.deepEqual([d.notes.length, d.log.map((e) => e.body)], [0, ['more']]);
});

test('the page keeps nothing in localStorage, loads the store and the key first, and says when it is locked', () => {
  const html = fs.readFileSync(path.join(WEB, 'pages', 'notes.html'), 'utf8');
  const app = fs.readFileSync(path.join(WEB, 'pages', 'notes-app.js'), 'utf8');
  const code = app.split('\n').filter((l) => !l.trim().startsWith('//')).join('\n');
  assert.ok(!/localStorage/.test(code), 'the page reads and writes no localStorage');
  const at = (src) => html.indexOf(src);
  for (const src of ['/shared/pq-identity.js', '/shared/pq-relay-auth.js', '/shared/notes-store.js']) {
    assert.ok(at(src) > 0 && at(src) < at('/pages/notes-app.js'), `${src} loads before the page`);
  }
  assert.match(html, /id="notes-locked"[^>]*data-i18n="notes\.locked"/, 'the page says when the notes are locked');
  assert.match(html, /id="notes-problem"/, 'and when the record did not open or save');
  assert.match(app, /getPqNotesKey/, 'the record opens under the notes key');
});
