// The search inside private conversations on the website, in this browser only (2026-12-08, gap
// C12 of docs/design/mobile-pilot.md): web/chat/chat-local-search.js, the twin of the app's
// src/gui/pages/chat/local_search.rs (whose tests prove the same things there).
//  1. Every private conversation, every writing system, newest first; This conversation keeps to
//     the one open; accents ignored unless asked.
//  2. A blocked person's words, a file's address and key, and a control message are never found;
//     a file is found by its name.
//  3. The results are kept only while their question, the store's version and the group's lines
//     hold, and never with reuse off.
//  4. NOTHING LEAVES THE BROWSER: the search runs with every way out (fetch, WebSocket,
//     XMLHttpRequest, sendBeacon, EventSource) made to throw, and the file names none of them; in
//     chat-ui.js the server is asked only behind the room-and-chosen guard, never as you type.
//  5. 50,000 messages are searched a slice at a time, each slice within its budget (printed).
//  6. Every word the file shows is a key in data/i18n/en.json.
//
// Run: node --test scripts/tests/local-search-web.test.js   (in `just rig-tests`)
//
// Red first, 2026-12-08, each by breaking the code and watching the test fail: 1, with "This
// conversation" searching every place, and again with new hits put last (oldest first); 2, with
// the blocked check taken out of `lookAt` (Dan's message was found); 3, with `searchDue` ignoring
// `reuse`; 4, with a `fetch('/x')` line added to `start`; 5, with the slice's clock check taken out
// of `run`; 6, with a key the file uses renamed to one en.json lacks.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const SRC = path.join(ROOT, 'web', 'chat', 'chat-local-search.js');
const LS = require(SRC);
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));

/** A stand-in message store, shaped as hosDmStore. */
function store(me) {
  const conversations = new Map();
  const s = {
    version: 1,
    scratch: [],
    insert(from, to, ts, text) {
      const peer = from === me ? to : from;
      if (!conversations.has(peer)) conversations.set(peer, []);
      conversations.get(peer).push({ from, to, ts, text });
      conversations.get(peer).sort((a, b) => a.ts - b.ts);
      s.version += 1;
    },
    conversation: (peer) => conversations.get(peer) || [],
    summaries() {
      return [...conversations].map(([peer, msgs]) => ({ peer, lastTs: msgs[msgs.length - 1].ts })).sort((a, b) => b.lastTs - a.lastTs);
    },
    scratchNotes: () => s.scratch.slice(),
  };
  return s;
}

function env(opts) {
  return {
    atob: (b) => Buffer.from(b, 'base64').toString('utf8'),
    me: () => opts.me,
    myName: () => 'Me',
    nameOf: (k) => 'name of ' + k,
    store: () => opts.store,
    channel: () => opts.channel,
    openLines: () => opts.lines || [],
    listVersion: () => opts.listVersion || 0,
    isBlocked: (k) => (opts.blocked || []).includes(k),
    hidesPicturesFrom: (k) => (opts.hidden || []).includes(k),
    parseInvite: () => null,
    invitePreview: () => '',
    nowMs: () => performance.now(),
  };
}

function search(e, words, scope, keepAccents) {
  const job = LS.start(e, LS.tagOf(e, words, keepAccents, scope), false);
  if (!job) return { hits: [], total: 0 };
  while (!LS.run(job, e, LS.SLICE_MS)) { /* a slice at a time */ }
  return job;
}

const found = (job) => job.hits.map((h) => [h.channel, h.snippet.marks.map(([a, b]) => h.snippet.text.slice(a, b))]);

test('every private conversation is searched in every writing system, newest first', () => {
  const s = store('me');
  s.insert('ben', 'me', 1000, 'ภาษาไทยไม่มีช่องว่าง');
  s.insert('me', 'ben', 2000, 'Meet at the Café tomorrow?');
  s.insert('cai', 'me', 3000, '我喜欢熊猫');
  s.insert('cai', 'me', 4000, '東京で会いましょう');
  s.insert('me', 'cai', 5000, 'the cafe on 5th');
  s.scratch.push({ content: 'café list: buy beans', timestamp: 6000 });
  const e = env({ me: 'me', store: s, channel: 'dm:ben' });
  assert.deepStrictEqual(found(search(e, 'cafe', 'private')), [
    ['scratchpad', ['café']], ['dm:cai', ['cafe']], ['dm:ben', ['Café']],
  ]);
  assert.strictEqual(search(e, 'café', 'private', true).hits.length, 2, 'accents kept: only the written café');
  assert.deepStrictEqual(found(search(e, 'ไทย', 'private')), [['dm:ben', ['ไทย']]]);
  assert.deepStrictEqual(found(search(e, '熊猫', 'private')), [['dm:cai', ['熊猫']]]);
  const jp = search(e, '会い', 'private');
  assert.strictEqual(jp.hits.length, 1);
  assert.deepStrictEqual([jp.hits[0].from, jp.hits[0].ts], ['cai', 4000], 'who wrote it and when');
  assert.deepStrictEqual(found(search(e, 'cafe', 'here')), [['dm:ben', ['Café']]], 'This conversation: only Ben\'s');
});

test('a blocked person\'s words and a file\'s key are never found', () => {
  const s = store('me');
  const file = { url: '/uploads/zq9.bin', k: 'SECRETKEYWORDS', n: 'noncexyz', name: 'holiday plans.pdf', mime: 'application/pdf', size: 12 };
  s.insert('dan', 'me', 1000, 'the plans for the garden');
  s.insert('me', 'dan', 2000, 'my plans are fine');
  s.insert('eve', 'me', 3000, LS.FILE_MARKER + Buffer.from(JSON.stringify(file)).toString('base64'));
  s.insert('eve', 'me', 4000, '[[hum:follow]]');
  s.insert('zed', 'me', 4500, 'plans at https://example.com/plans.png');
  const e = env({ me: 'me', store: s, channel: 'dm:dan', blocked: ['dan'], hidden: ['zed'] });
  const job = search(e, 'plans', 'private');
  assert.deepStrictEqual(job.hits.map((h) => [h.ts, h.snippet.text]), [
    [4500, 'plans at'], [3000, 'holiday plans.pdf'], [2000, 'my plans are fine'],
  ], 'Dan\'s words are not found; the file by its name; a withheld sender\'s link is not searched');
  for (const words of ['SECRETKEYWORDS', 'zq9', 'noncexyz', 'follow', 'hum', 'example']) {
    assert.strictEqual(search(e, words, 'private').total, 0, words + ' is never found');
  }
});

test('results are kept only while their question and the store hold', () => {
  const tag = (words, st) => ({ words, keepAccents: false, scope: 'private', channel: 'dm:x', store: st, list: null });
  const have = { tag: tag('well', 7), at: 1000 };
  assert.ok(LS.searchDue(null, tag('well', 7), false, 1000, true), 'nothing found yet');
  assert.ok(!LS.searchDue(have, tag('well', 7), false, 1000, true), 'the same question and store: keep');
  assert.ok(LS.searchDue(have, tag('wells', 7), false, 1000, true), 'other words');
  assert.ok(LS.searchDue(have, tag('well', 8), false, 1000, true), 'the store moved');
  assert.ok(LS.searchDue(have, tag('well', 7), false, 1000, false), 'reuse off');
  assert.ok(!LS.searchDue(have, tag('well', 7), true, 2000, true), 'a room, a second later: keep');
  assert.ok(LS.searchDue(have, tag('well', 7), true, 1000 + LS.RERUN_MS, true), 'a room, its schedule up');
  const s = store('me');
  s.insert('gus', 'me', 1000, 'the well is dry');
  const e = env({ me: 'me', store: s, channel: 'dm:gus' });
  const before = LS.tagOf(e, 'well', false, 'private');
  s.insert('gus', 'me', 2000, 'the well is full again');
  assert.ok(!LS.sameTag(before, LS.tagOf(e, 'well', false, 'private')), 'a new message moves the version');
});

test('nothing leaves the browser: no way out is used or named', () => {
  const ways = ['fetch', 'WebSocket', 'XMLHttpRequest', 'EventSource'];
  const saved = {};
  for (const w of ways) { saved[w] = globalThis[w]; globalThis[w] = function () { throw new Error(w + ' is not allowed here'); }; }
  const savedNav = Object.getOwnPropertyDescriptor(globalThis, 'navigator');
  Object.defineProperty(globalThis, 'navigator', { value: { sendBeacon() { throw new Error('sendBeacon is not allowed here'); } }, configurable: true });
  try {
    const s = store('me');
    s.insert('fay', 'me', 1000, 'a private word: lighthouse');
    const e = env({ me: 'me', store: s, channel: 'dm:fay' });
    assert.strictEqual(search(e, 'lighthouse', 'here').total, 1);
    assert.strictEqual(search(e, 'lighthouse', 'private').total, 1);
  } finally {
    for (const w of ways) globalThis[w] = saved[w];
    if (savedNav) Object.defineProperty(globalThis, 'navigator', savedNav);
  }
  const code = fs.readFileSync(SRC, 'utf8').split(/\r?\n/).filter((l) => !/^\s*\/\//.test(l)).join('\n');
  for (const name of ['fetch(', 'WebSocket', 'XMLHttpRequest', 'sendBeacon', 'EventSource', '.send(', 'ws.', 'setItem', 'indexedDB', 'postMessage', 'doSearch']) {
    assert.ok(!code.includes(name), 'chat-local-search.js names ' + name);
  }
  // chat-ui.js: the server is asked only behind the guard, and typing never asks it.
  const ui = fs.readFileSync(path.join(ROOT, 'web', 'chat', 'chat-ui.js'), 'utf8');
  const ds = ui.indexOf('async function doSearch() {');
  assert.ok(ds > 0 && /^\s*if \(!asksServer\(\)\) return;/.test(ui.slice(ds + 'async function doSearch() {'.length)), 'doSearch starts with the room-and-chosen guard');
  const typing = ui.slice(ui.indexOf("getElementById('search-input').addEventListener('input'"));
  assert.ok(!typing.slice(0, typing.indexOf('});')).includes('doSearch'), 'typing never asks the server');
  assert.ok(/asksServer = \(\) => [^\n]*scope\(\) === 'server' && localSearch\(\)\.inRoom\(\)/.test(ui), 'the guard is a room and the server chosen');
});

test('50,000 messages are searched a slice at a time', () => {
  const WORDS = ['hello', 'garden', 'tomorrow', 'café', 'naïve', 'ภาษา', 'ไทย', '熊猫', '我们', '東京', 'ありがとう', '한국어', 'Привет', 'مرحبا', 'नमस्ते', '😀', 'well', 'water', 'seed', 'rice', 'salamat', 'kumusta'];
  let x = 0x2545F491;
  const next = () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x; };
  const s = store('me');
  for (let c = 0; c < 50; c++) {
    const peer = 'p' + c;
    const list = [];
    for (let m = 0; m < 1000; m++) {
      const n = 6 + (next() % 20);
      let text = '';
      for (let i = 0; i < n; i++) text += WORDS[next() % WORDS.length] + ' ';
      if (m === 500) text += 'garden lighthouse';
      list.push(m % 2 ? { from: 'me', to: peer, ts: c * 1e6 + m, text } : { from: peer, to: 'me', ts: c * 1e6 + m, text });
    }
    s.insert(list[0].from, list[0].to, list[0].ts, list[0].text);
    s.conversation(peer).splice(0, 1, ...list);
  }
  const e = env({ me: 'me', store: s, channel: 'dm:p0' });
  let t0 = performance.now();
  const rare = LS.start(e, LS.tagOf(e, 'lighthouse', false, 'private'), false);
  LS.run(rare, e, 1e9);
  const rareMs = performance.now() - t0;
  assert.strictEqual(rare.total, 50, 'every planted word found');
  t0 = performance.now();
  const common = LS.start(e, LS.tagOf(e, '熊猫 ไทย', false, 'private'), false);
  LS.run(common, e, 1e9);
  const commonMs = performance.now() - t0;
  assert.strictEqual(common.hits.length, LS.MAX_HITS);
  const job = LS.start(e, LS.tagOf(e, 'garden lighthouse', false, 'private'), false);
  let longest = 0;
  let frames = 0;
  for (;;) {
    const a = process.cpuUsage();
    const done = LS.run(job, e, LS.SLICE_MS);
    const used = process.cpuUsage(a);
    longest = Math.max(longest, (used.user + used.system) / 1000);
    frames += 1;
    if (done) break;
  }
  assert.strictEqual(job.total, 50);
  console.log(`50,000 messages (Node): a rare word ${rareMs.toFixed(1)} ms; two common words ${commonMs.toFixed(1)} ms (${common.total} found, ${LS.MAX_HITS} kept); in slices of ${LS.SLICE_MS} ms: ${frames} slices, longest ${longest.toFixed(2)} ms`);
  // Measured in processor time, not on the clock (2026-12-22): on a PC busy with other builds the same
  // code gave slices of 131 to 415 ms by the clock, all of it waiting its turn, and failed. The bound
  // stays loose because Windows counts processor time in steps of about 16 ms. Without the slice's
  // clock check one slice reads all 50,000 messages, a second or more, so the bound still catches it;
  // the printed line is the measurement.
  assert.ok(longest < LS.SLICE_MS + 100, 'no slice freezes the page: ' + longest.toFixed(2) + ' ms');
  assert.ok(frames > 1, 'spread over slices');
});

test('every word the search shows is a key in en.json', () => {
  const src = fs.readFileSync(SRC, 'utf8');
  const keys = [...src.matchAll(/\bTN?\('([a-z_.]+)'/g)].map((m) => m[1]);
  assert.ok(keys.length >= 10, 'the keys were read');
  const has = (k, forms) => {
    const v = k.split('.').reduce((o, p) => (o && typeof o === 'object' ? o[p] : undefined), EN);
    return forms ? v && typeof v.one === 'string' && typeof v.other === 'string' : typeof v === 'string';
  };
  for (const m of src.matchAll(/\b(TN?)\('([a-z_.]+)'/g)) {
    assert.ok(has(m[2], m[1] === 'TN'), m[2] + ' is in en.json');
  }
});
