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
//  6. THEY ARE IN THE SETTINGS BACKUP AGAIN, STILL SEALED (2026-12-18): BUG-534 took them out of
//     the backup with their old plain keys, so a cleared browser lost them. A backup carries every
//     identity's sealed record as it is, and an import merges the open identity's into its own and
//     keeps another's sealed; the Settings page's export and import do that. Seen red 2026-12-18
//     against the tree before (HOS_WEB_DIR at it): "exportAllSealed is not a function", and the
//     Settings backup held no notes.
//  7. A NOTE LOCKED WITH A PASSPHRASE SHOWS A LOCK AND PLAIN WORDS IN THE LIST (2026-12-20, BUG-588,
//     GitHub #55): the lock icon's markup went through esc(), so its SVG showed as text.

'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const N = require(path.join(WEB, 'shared', 'notes-store.js'));
const { fakeIdb } = require('./fake-idb.js');
const vm = require('vm');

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
  assert.match(app, /HosSignIn\.show\(document\.getElementById\('notes-locked'\)/, 'and the way to open them while they are locked (sign-in-web.test.js)');
  assert.match(html, /id="notes-problem"/, 'and when the record did not open or save');
  assert.match(app, /getPqNotesKey/, 'the record opens under the notes key');
});

// ── 6. In the Settings backup, still sealed (2026-12-18) ──

/** A browser holding `notes` for identity `me` under `key`. */
async function browserWith(idb, me, key, notes) {
  const s = await N.openStore(me, key, idb);
  await s.load();
  s.notes.push(...notes);
  assert.equal(await s.save(), true);
  return s;
}

async function notesOf(idb, me, key) {
  const s = await N.openStore(me, key, idb);
  await s.load();
  return s.notes.map((n) => n.title).sort();
}

test('a backup carries every identity\'s sealed record, and an import merges the open one\'s and keeps another\'s', async () => {
  const [k1, k2] = [await notesKey(21), await notesKey(22)];
  const old = fakeIdb();
  await browserWith(old, 'abc123', k1, [note('n1', 'Seeds', 'Order tomato seed by March.', 1000)]);
  await browserWith(old, 'def456', k2, [note('n9', 'Rent', 'Due the first.', 1000)]);
  const sealed = await N.exportAllSealed(old);
  assert.equal(sealed.length, 2, 'both identities\' records, with no identity open');
  assert.ok(!/tomato|Seeds|Rent|abc123|def456/.test(JSON.stringify(sealed)), 'the backup holds no word of them, nor whose they are');

  // A cleared browser, abc123 restored and a note already written there.
  const fresh = fakeIdb();
  await browserWith(fresh, 'abc123', k1, [note('n2', 'Water', '', 2000)]);
  const results = [];
  for (const s of sealed) results.push(await N.importSealed('abc123', k1, fresh, s));
  assert.deepEqual(results.sort(), ['kept', 'merged']);
  assert.deepEqual(await notesOf(fresh, 'abc123', k1), ['Seeds', 'Water'], 'merged into the open identity\'s own');
  assert.deepEqual(await notesOf(fresh, 'def456', k2), ['Rent'], 'another identity\'s kept sealed, and it opens with its key');

  // Again: abc123's merges again (nothing doubled); def456's is not opened over what is there.
  const again = [];
  for (const s of sealed) again.push(await N.importSealed('abc123', k1, fresh, s));
  assert.deepEqual(again.sort(), ['closed', 'merged']);
  assert.deepEqual(await notesOf(fresh, 'abc123', k1), ['Seeds', 'Water']);
});

test('a backup\'s notes change nothing they cannot be opened into', async () => {
  const k1 = await notesKey(23);
  const old = fakeIdb();
  await browserWith(old, 'abc123', k1, [note('n1', 'Seeds', '', 1000)]);
  const [mine] = await N.exportAllSealed(old);
  const fresh = fakeIdb();
  await browserWith(fresh, 'abc123', k1, [note('n2', 'Water', '', 2000)]);
  assert.equal(await N.importSealed(null, null, fresh, mine), 'closed', 'no identity open, and its record is here: not opened, not written over');
  assert.equal(await N.importSealed('abc123', await notesKey(24), fresh, mine), 'closed', 'a key that does not open it');
  assert.deepEqual(await notesOf(fresh, 'abc123', k1), ['Water'], 'nothing changed');
  assert.equal(await N.importSealed('abc123', k1, fresh, { ...mine, ct: 'not base64!' }), 'bad');
  assert.equal(await N.importSealed('abc123', k1, fresh, { ...mine, scope: 'abc' }), 'bad');
  // A cleared browser with no identity open yet: kept as it came, opened once the identity is.
  const cleared = fakeIdb();
  assert.equal(await N.importSealed(null, null, cleared, mine), 'kept');
  assert.deepEqual(await notesOf(cleared, 'abc123', k1), ['Seeds']);
});

test('the Settings backup exports the sealed notes, and its import takes them in, never into localStorage', async () => {
  const settings = fs.readFileSync(path.join(WEB, 'pages', 'settings-app.js'), 'utf8');
  const k1 = await notesKey(25);
  const old = fakeIdb();
  await browserWith(old, 'abc123', k1, [note('n1', 'Seeds', 'Order tomato seed by March.', 1000)]);
  const storage = () => { const m = new Map(); return { m, getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) }; };

  // Export: the whole backup function, as the page runs it.
  const from = settings.indexOf('function exportData()');
  const end = from + settings.slice(from).search(/\r?\n\}\r?\n/);
  const exportCode = settings.slice(settings.lastIndexOf('\n', from), end) + '\n}\n';
  let file = null;
  const ectx = vm.createContext({
    localStorage: storage(), JSON, console, Date,
    window: { HosNotes: N, indexedDB: old },
    Blob: class { constructor(parts) { file = parts.join(''); } },
    URL: { createObjectURL: () => 'blob:x' },
    document: { createElement: () => ({ click() {} }) },
    NOTES_BACKUP_KEY: 'hos_notes_sealed',
  });
  await vm.runInContext(exportCode + '\n;exportData();', ectx);
  const backup = JSON.parse(file);
  assert.equal(Array.isArray(backup.hos_notes_sealed) && backup.hos_notes_sealed.length, 1, 'the backup holds the sealed notes');
  assert.ok(!/tomato|Seeds/.test(file), 'and no word of them');

  // Import into a cleared browser with the identity restored.
  const fresh = fakeIdb();
  const ls = storage();
  const said = [];
  const start = settings.indexOf('const IMPORT_NEVER_KEYS');
  assert.ok(settings.indexOf('const NOTES_BACKUP_KEY', start) > start, 'settings-app.js names the backup\'s notes key, after the keys an import never writes');
  const importCode = settings.slice(start, settings.indexOf('// ── Keyboard Shortcuts', start));
  const ictx = vm.createContext({
    localStorage: ls, JSON, console, holdConfirm: async () => true, hosNotice: (w) => said.push(w), loadPrefs() {}, applyPrefs() {},
    notifT: (k) => k, i18n: { t: (k) => k },
    window: { HosNotes: { ...N, here: async () => ({ me: 'abc123', key: k1 }) }, indexedDB: fresh },
    FileReader: class { readAsText(f) { this.onload({ target: { result: f.text } }); } },
  });
  vm.runInContext(importCode + '\n;this.importData = importData;', ictx);
  ictx.importData({ target: { files: [{ text: file }] } });
  for (let i = 0; i < 50 && !said.length; i++) await new Promise((r) => setTimeout(r, 5));
  assert.deepEqual(await notesOf(fresh, 'abc123', k1), ['Seeds'], 'the notes are back, in their sealed store');
  assert.equal(ls.getItem('hos_notes_sealed'), null, 'never in localStorage');
  assert.ok(said[0] && said[0].includes('settings.backup.notes_merged'), 'the person is told: ' + said[0]);
});


// ── 7. A locked note's line in the list: a lock and plain words (2026-12-20, BUG-588, GitHub #55) ──
//
// A QA pass found the list's preview of a note locked with a passphrase showing raw SVG markup:
// the page put the lock icon's markup and the word "encrypted" through esc() together, so the
// icon came out as text. The page script runs here as in the browser (node:vm), with the real
// icons.js and words, a stand-in DOM, and a store holding one locked note and one plain one.
//
// Seen red 2026-12-20 against the page as it was (HOS_WEB_DIR at a copy): "the lock is drawn, not
// printed as text: &lt;svg viewBox=".

/** Boot notes-app.js with a store holding `notes`; the list's markup once it has drawn. */
async function notesListWith(notes) {
  const en = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
  const t = (k) => { const v = k.split('.').reduce((o, p) => (o && typeof o === 'object' ? o[p] : undefined), en); return typeof v === 'string' ? v : k; };
  const els = {};
  const el = (id) => els[id] || (els[id] = {
    id, value: '', hidden: false, textContent: '', innerHTML: '', disabled: false, checked: false,
    style: {}, dataset: {}, classList: { add() {}, remove() {}, toggle() {}, contains: () => false },
    addEventListener() {}, setAttribute() {}, getAttribute: () => null, querySelector: () => null, querySelectorAll: () => [], focus() {}, appendChild() {},
  });
  const doc = { getElementById: el, querySelector: () => null, querySelectorAll: () => [], addEventListener() {}, activeElement: null, documentElement: { style: { setProperty() {} } }, createElement: () => el('_made') };
  const store = { notes, log: [], load: async () => {}, problem: () => null, failed: () => null, refresh: async () => {}, save: async () => true };
  const ctx = {
    document: doc, console: { log() {}, info() {}, warn() {}, error() {} },
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    // tn as i18n.js has it: key.one or key.other with {{n}} (the list's count, notes-look-web.test.js).
    i18n: { t, tn: (k, n) => t(k + (n === 1 ? '.one' : '.other')).split('{{n}}').join(String(n)) }, setTimeout: () => 0, clearTimeout() {}, crypto: globalThis.crypto,
    HosNotes: { openStore: async () => store },
    getPqIdentity: async () => ({ dilithiumPublicHex: 'abc123' }),
    getPqNotesKey: async () => ({}),
    indexedDB: {},
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const f of ['shared/safe-markup.js', 'shared/icons.js', 'pages/notes-app.js']) {
    vm.runInContext(fs.readFileSync(path.join(WEB, f), 'utf8'), ctx, { filename: f });
  }
  for (let i = 0; i < 10; i++) await new Promise((r) => setImmediate(r));
  return { html: el('note-list').innerHTML, t };
}

test('a locked note\'s line in the list shows a lock and plain words, never markup as text', async () => {
  const sealed = { v: 2, salt: 'c2FsdA==', iv: 'aXY=', ct: 'Y3Q=' };
  const { html, t } = await notesListWith([
    { ...note('n1', 'Bank', '', 3000), content: sealed, encrypted: true },
    note('n2', 'Seeds', 'Order <b>tomato</b> seed by March.', 2000),
  ]);
  assert.ok(/Bank/.test(html) && /Seeds/.test(html), 'both notes are listed: ' + html.slice(0, 200));
  assert.ok(!/&lt;svg/.test(html), 'the lock is drawn, not printed as text: ' + (html.match(/&lt;svg[^&]{0,40}/) || [''])[0]);
  assert.match(html, /<svg [^>]*data-icon="lock" viewBox="0 0 48 48"/, 'the lock is drawn');
  assert.notEqual(t('notes.locked_preview'), 'notes.locked_preview', 'the words are in en.json');
  assert.ok(html.includes(t('notes.locked_preview')), 'with plain words by key');
  assert.ok(!/c2FsdA|Y3Q=/.test(html), 'and nothing of the sealed bundle');
  assert.ok(html.includes('Order &lt;b&gt;tomato&lt;/b&gt;'), 'a plain note\'s words are still escaped');
});
