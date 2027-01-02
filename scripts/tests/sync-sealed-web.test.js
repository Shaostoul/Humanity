// The website's settings sync (notes, to-dos, the garden, settings) leaves the browser only sealed
// with a key from the person's recovery phrase, and only a sealed copy from the server is applied
// (BUG-283, 2026-11-07). Run: node --test scripts/tests/sync-sealed-web.test.js
//
// The sync code is read out of web/chat/app.js (the text between its "User Data Sync" heading and
// "A setting changed on this page") and run with Node's own WebCrypto against stubs for the socket,
// the storage and the notice, so the test checks the page's real code. SYNC_APP=<path> points it
// at another copy (how the red run below was made).
//
// Seen red 2026-11-07 against the code before the fix (git show HEAD:web/chat/app.js): with no key
// the blob went out as plain text ("nothing is sent without a key" failed: one sync_save carrying
// the note), a failed seal sent it plain too, and an unsealed copy from the server was applied.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const FILE = process.env.SYNC_APP || path.join(__dirname, '..', '..', 'web', 'chat', 'app.js');

/** The page's sync code in a sandbox: `seed` is what identitySeed() gives (null: no key). */
function load({ seed, failSeal = false, kept = null } = {}) {
  const src = fs.readFileSync(FILE, 'utf8');
  const start = src.indexOf('// ── User Data Sync ──');
  const end = src.indexOf('// A setting changed on this page');
  assert.ok(start >= 0 && end > start, 'the sync code is where the test expects it');
  const store = new Map([['humanity_settings', JSON.stringify(kept || { place: 'the plan for Tuesday' })]]);
  const sent = [];
  const notices = [];
  const pending = [];
  const subtle = failSeal
    ? Object.assign(Object.create(globalThis.crypto.subtle), {
        importKey: (...a) => globalThis.crypto.subtle.importKey(...a),
        digest: (...a) => globalThis.crypto.subtle.digest(...a),
        encrypt: () => Promise.reject(new Error('sealing broke')),
      })
    : globalThis.crypto.subtle;
  const i18n = { t: (k) => k };
  const ctx = vm.createContext({
    crypto: { subtle, getRandomValues: (a) => globalThis.crypto.getRandomValues(a) },
    TextEncoder, TextDecoder, btoa, atob, Uint8Array, String, JSON, Date, parseInt, console: { warn() {}, log() {} },
    identitySeed: async () => seed,
    pkcs8FromSeed: (s) => new Uint8Array([48, 46, ...s]),
    myKey: 'my-public-key',
    WebSocket: { OPEN: 1 },
    ws: { readyState: 1, send: (m) => sent.push(JSON.parse(m)) },
    localStorage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
    setTimeout: (fn) => { pending.push(Promise.resolve().then(fn)); return pending.length; },
    clearTimeout: () => {},
    addNotice: (text) => notices.push(text),
    window: { i18n },
    i18n,
  });
  vm.runInContext(src.slice(start, end) + '\n;globalThis.__s = { encryptSyncData, decryptSyncData, scheduleSync, handleSyncData, syncKept };', ctx);
  const settle = async () => { while (pending.length) await pending.shift(); };
  return { s: ctx.__s, sent, notices, settle, store };
}

test('nothing is sent without a key, and the page says why, once', async () => {
  const { s, sent, notices, settle } = load({ seed: null });
  await s.handleSyncData('null'); // the server has nothing: push this device's copy
  await settle();
  await s.handleSyncData('null');
  await settle();
  assert.strictEqual(sent.length, 0, `nothing is sent without a key: ${JSON.stringify(sent)}`);
  assert.deepStrictEqual(notices, ['chat.sync_not_sealed'], 'the page says why, once a page load');
});

test('a failed seal sends nothing', async () => {
  const { s, sent, settle } = load({ seed: new Uint8Array(32).fill(5), failSeal: true });
  await s.handleSyncData('null');
  await settle();
  assert.strictEqual(sent.length, 0, `a failed seal sends nothing: ${JSON.stringify(sent)}`);
  assert.strictEqual(await s.encryptSyncData('{"humanity_notes":"x"}'), null);
});

test('with a key the copy goes out sealed, and it opens again', async () => {
  const seed = new Uint8Array(32).fill(5);
  const { s, sent, settle } = load({ seed });
  await s.handleSyncData('null');
  await settle();
  assert.strictEqual(sent.length, 1, 'one save');
  assert.strictEqual(sent[0].type, 'sync_save');
  const blob = JSON.parse(sent[0].data);
  assert.strictEqual(blob.v, 1);
  assert.ok(blob.iv && blob.encrypted, 'sealed');
  assert.ok(!sent[0].data.includes('Tuesday'), 'the words never travel in the clear');
  const opened = await s.decryptSyncData(sent[0].data);
  assert.ok(opened.includes('the plan for Tuesday'), 'and it opens with the same key');
});

test('an unsealed copy from the server is never applied', async () => {
  const { s } = load({ seed: new Uint8Array(32).fill(5) });
  const plain = JSON.stringify({ humanity_settings: '{"theme":"evil"}' });
  assert.strictEqual(await s.decryptSyncData(plain), null, 'plain JSON is not applied');
  assert.strictEqual(await s.decryptSyncData('not json at all'), null, 'nor anything that is not a sealed copy');
  const badSeal = JSON.stringify({ v: 1, key: 'my-public-key', iv: 'AAAAAAAAAAAAAAAA', encrypted: 'AAAAAAAAAAAAAAAAAAAAAA==' });
  assert.strictEqual(await s.decryptSyncData(badSeal), null, 'nor a seal that does not open');
});

// 2027-01-01 (the new Settings page): what somebody sets is never put back by an older copy. Browsers of one account and
// a server that keeps the newest copy, as the relay does (handlers/msg_handlers.rs). Settings are changed as the Settings
// page changes them, a page without the chat's code, so nobody is told.
//
// Seen red on the code before: "the text size belongs to each device" (the TV's 200 % came to the phone), and with that
// left out "what was set here last stands" (the other device's copy lay over it at the next sign-in). On the new code, each
// break alone: the copy counted as carried when it is sent, "a change lost on the way goes again"; a change sent without
// fetching the server's copy first, "two open at once".
const SEED = new Uint8Array(32).fill(5);
const set = (d, change) => d.store.set('humanity_settings', JSON.stringify({ ...has(d), ...change }));
const has = (d) => JSON.parse(d.store.get('humanity_settings') || '{}');
/** A server and its answer to a device: it keeps what it is sent, unless the line is lost first. */
function serverOf() {
  const at = { copy: 'null', saves: 0 };
  at.answer = async (d, { lost = false } = {}) => {
    await d.s.handleSyncData(at.copy);
    await d.settle();
    for (const m of d.sent.splice(0)) {
      if (m.type !== 'sync_save' || lost) continue;
      at.copy = JSON.stringify({ data: m.data, updated_at: ++at.saves });
      d.s.syncKept();
    }
  };
  return at;
}

test('a setting changed on one device is never put back by the copy of another', async () => {
  const server = serverOf();
  const tv = load({ seed: SEED, kept: { theme: 'dark', sizePercent: 200, color_dark_accent: '#ffffff' } }), phone = load({ seed: SEED, kept: {} });
  await server.answer(tv);
  await server.answer(phone);
  assert.strictEqual(has(phone).color_dark_accent, '#ffffff', "the phone has the TV's color");
  assert.strictEqual(has(phone).sizePercent, undefined, 'the text size belongs to each device');
  set(phone, { theme: 'light', sizePercent: 125 });
  await server.answer(tv);
  await server.answer(phone);
  assert.strictEqual(has(phone).theme, 'light', 'what was set here last stands');
  assert.strictEqual(has(phone).sizePercent, 125);
  await server.answer(tv);
  assert.deepStrictEqual([has(tv).theme, has(tv).sizePercent], ['light', 200], 'and the TV has it after its next sign-in, at its own size');
  // Both changed something since: each keeps its own change and gets the other's.
  set(tv, { icon_glow: 1 });
  set(phone, { color_dark_accent: '#00ff00' });
  await server.answer(tv);
  await server.answer(phone);
  await server.answer(tv);
  for (const d of [tv, phone]) assert.deepStrictEqual([has(d).icon_glow, has(d).color_dark_accent, has(d).theme], [1, '#00ff00', 'light']);
  // Put back to how the website comes (the entry goes): that travels too.
  set(tv, { icon_glow: undefined });
  await server.answer(tv);
  await server.answer(phone);
  assert.ok(!('icon_glow' in has(phone)), 'a setting put back to the standard is put back everywhere');
  const saves = server.saves;
  await server.answer(tv);
  await server.answer(phone);
  assert.strictEqual(server.saves, saves, 'nothing changed, nothing is sent');
});

test('two open at once, and a line that breaks: no change is lost', async () => {
  const server = serverOf();
  const tv = load({ seed: SEED, kept: { theme: 'dark' } }), phone = load({ seed: SEED, kept: {} });
  for (const d of [tv, phone]) await server.answer(d);
  // A change a few seconds after the other's: first the server's copy is fetched, then the two are laid together.
  set(tv, { icon_glow: 1 });
  set(phone, { timestampMode: 'full' });
  for (const d of [tv, phone]) {
    d.s.scheduleSync();
    await d.settle();
    assert.deepStrictEqual(d.sent.splice(0), [{ type: 'sync_load' }], 'two open at once: the server is asked first');
    await server.answer(d);
  }
  await server.answer(tv);
  for (const d of [tv, phone]) assert.deepStrictEqual([has(d).icon_glow, has(d).timestampMode], [1, 'full']);
  set(phone, { theme: 'light' });
  await server.answer(phone, { lost: true });
  await server.answer(phone);
  await server.answer(tv);
  for (const d of [tv, phone]) assert.strictEqual(has(d).theme, 'light', 'a change lost on the way goes again');
});
