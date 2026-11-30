// The website's outbox and sent mark (2026-11-30, docs/design/chat-data-saving.md; the desktop
// app's twin is src/gui/pages/chat/outbox_tests.rs): web/chat/chat-outbox.js over the REAL
// web/chat/chat-dm-store.js outbox methods (its IndexedDB stood in: `ready` is set and the meta box
// is "persisted" by counting), with a page stand-in that keeps each row's status line and mark.
// Run: node --test scripts/tests/chat-outbox-web.test.js   (in `just rig-tests`)
// HOS_WEB_DIR points the test at another copy of web/ (used to see each test red).
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');

const WORDS = {
  'chat.line_waiting': 'Waiting to send. It goes when you are connected again.',
  'chat.line_sending': 'Sending...',
  'chat.line_not_sent': 'Not sent.',
  'chat.line_not_sent_dm_reach': 'Not sent: this person takes messages only from people they chose.',
  'chat.line_not_sent_dm_rate': 'Not sent: too many.',
  'chat.line_not_sent_dm_size': 'Not sent: too big.',
  'chat.sent_mark': 'Sent: the server has this message.',
  'chat.sent_mark_hint': 'The server has your message.',
};

function makeEl(tag) {
  const el = {
    tagName: tag, children: [], dataset: {}, className: '', textContent: '', attrs: {}, style: {},
    classList: {
      _s: new Set(),
      add(...c) { c.forEach((x) => this._s.add(x)); }, remove(...c) { c.forEach((x) => this._s.delete(x)); }, contains(c) { return this._s.has(c); },
    },
    appendChild(c) { c.parent = el; el.children.push(c); return c; },
    remove() { if (el.parent) el.parent.children = el.parent.children.filter((x) => x !== el); },
    querySelector(sel) {
      const m = /^:scope > \.([\w-]+)$/.exec(sel);
      return m ? el.children.find((c) => c.className === m[1]) || null : null;
    },
    setAttribute(k, v) { el.attrs[k] = String(v); },
  };
  return el;
}

/** One page: the real store and outbox, rows for my messages, a socket that records. */
function page() {
  const rows = [];
  const document = {
    createElement: makeEl,
    querySelector(sel) {
      const m = sel.match(/data-from="([^"]*)"\]\[data-timestamp="([^"]*)"/);
      return m ? rows.find((e) => e.dataset.from === m[1] && String(e.dataset.timestamp) === m[2]) || null : null;
    },
  };
  const sent = [];
  const ctx = {
    document, console, Map, Set, Array, Object, JSON, String, Number, Uint8Array, Promise,
    i18n: { t: (k) => WORDS[k] || k },
    crypto: require('crypto').webcrypto,
    myKey: 'ann',
    ws: { readyState: 1, send: (f) => sent.push(JSON.parse(f)) },
    pendingLines: new Map(),
    persisted: 0,
  };
  ctx.window = ctx;
  ctx.globalThis = ctx;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, 'chat', 'chat-dm-store.js'), 'utf8'), ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, 'chat', 'chat-outbox.js'), 'utf8'), ctx);
  // The store, ready, its IndexedDB stood in.
  vm.runInContext(`
    hosDmStore._db = {}; hosDmStore._key = {}; hosDmStore.scope = 's'; hosDmStore.me = 'ann';
    hosDmStore._persistMeta = async function () { persisted++; };
    hosDmStore.insert = async function (inner) { (this.kept = this.kept || []).push(inner); return true; };
    hosDmStore.markRead = function () {};
  `, ctx);
  const row = (ts) => { const e = makeEl('div'); e.dataset.from = 'ann'; e.dataset.timestamp = ts; rows.push(e); return e; };
  // Each flush ten seconds after the last, so the pace's budget has refilled (its own test below).
  let clock = 0;
  const flush = () => ctx.hosOutbox.flush(undefined, { now: (clock += 10000) });
  return { ctx, sent, row, flush, out: ctx.hosOutbox, store: ctx.hosDmStore };
}

const status = (el) => { const s = el.children.find((c) => c.className === 'line-status'); return s ? s.textContent : null; };
const marked = (el) => el.children.some((c) => c.className === 'sent-mark');

/** A sealed DM as pqBuildDmPuts gives it: the two puts (their content stands for the seal). */
function built(ts, words) {
  return {
    recipientPut: { type: 'dm_put', to: 'ben', content: 'sealed-for-ben:' + Buffer.from(words).toString('base64') },
    selfPut: { type: 'dm_put', to: 'ann', content: 'sealed-for-ann:' + Buffer.from(words).toString('base64') },
    inner: { from: 'ann', to: 'ben', ts, text: words },
  };
}

// A DM WRITTEN OFFLINE WAITS, AND GOES ONCE WHEN THE CONNECTION RETURNS, IN ORDER. Two kept while
// the socket is closed: "Waiting to send" on each, nothing sent, only the sealed puts in the
// outbox (persisted). The next connection sends each once, in order (my copy first, then theirs
// with its ref); flushing again sends nothing. A connection that closes before the answers sends
// them again, once, on the next one. The server takes them: the mark, the outbox empty, and a
// later flush sends nothing.
// Seen red 2026-11-30 with flush's "on its way on this connection" check taken out: "once on this
// connection" failed (4 more puts).
test('a DM written offline waits, and goes once when the connection returns, in order', async () => {
  const p = page();
  p.ctx.ws.readyState = 3; // closed
  const r1 = p.row(1000);
  const r2 = p.row(2000);
  assert.ok(await p.out.keepDm('ben', built(1000, 'one: meet at the well at noon')));
  assert.ok(await p.out.keepDm('ben', built(2000, 'two')));
  p.out.showDm('ben', 1000);
  p.out.showDm('ben', 2000);
  assert.strictEqual(status(r2), WORDS['chat.line_waiting']);
  assert.strictEqual(p.sent.length, 0, 'nothing sent while offline');
  assert.strictEqual(p.store.outbox.length, 2);
  for (const e of p.store.outbox) assert.ok(!e.toThem.includes('well at noon') && !e.toMe.includes('well at noon'), 'only the sealed form waits');
  assert.ok(p.ctx.persisted >= 2, 'kept in the encrypted store');
  p.flush(); // still closed: nothing
  assert.strictEqual(p.sent.length, 0);
  p.ctx.ws.readyState = 1;
  p.flush();
  const toBen = p.sent.filter((f) => f.to === 'ben');
  assert.deepStrictEqual(toBen.map((f) => Buffer.from(f.content.split(':')[1], 'base64').toString()), ['one: meet at the well at noon', 'two'], 'each once, in order');
  assert.strictEqual(p.sent.filter((f) => f.to === 'ann').length, 2, 'my own copy of each');
  assert.ok(toBen.every((f) => typeof f.ref === 'string' && f.ref.length > 0 && f.ref.length <= 64), 'each carries a ref');
  assert.strictEqual(status(r1), WORDS['chat.line_sending']);
  p.flush();
  p.flush();
  assert.strictEqual(p.sent.length, 4, 'once on this connection');
  // The connection closes before the answers; the next one sends them again, once.
  p.out.socketGone();
  assert.strictEqual(status(r1), WORDS['chat.line_waiting']);
  p.flush();
  p.flush();
  assert.strictEqual(p.sent.filter((f) => f.to === 'ben').length, 4, 'again on the next connection, once');
  for (const f of toBen) assert.ok(p.out.answer({ type: 'dm_put_ok', ref: f.ref }));
  assert.ok(marked(r1) && marked(r2), 'the server has them: the mark');
  assert.strictEqual(status(r2), null);
  const m = r2.children.find((c) => c.className === 'sent-mark');
  assert.strictEqual(m.attrs['aria-label'], WORDS['chat.sent_mark'], 'words for a screen reader');
  assert.strictEqual(m.attrs['data-i18n-tip'], 'chat.sent_mark_hint', 'its hint by key');
  assert.strictEqual(p.store.outbox.length, 0);
  const before = p.sent.length;
  p.out.socketGone();
  p.flush();
  assert.strictEqual(p.sent.length, before, 'a reconnect sends nothing the server already has');
});

// A MESSAGE THE SERVER REFUSES SAYS "NOT SENT" AND WHY, and still does when the conversation is
// drawn again (the reason is kept in the store); nothing of it waits to go again.
// Seen red 2026-11-30 with answer() taking a refusal as taken: the row did not say why (it read as
// sent, with the mark).
test('a message the server refuses says not sent and why', async () => {
  const p = page();
  const r = p.row(3000);
  assert.ok(await p.out.keepDm('ben', built(3000, 'hello stranger')));
  p.flush();
  const put = p.sent.find((f) => f.to === 'ben');
  assert.ok(p.out.answer({ type: 'dm_put_refused', ref: put.ref, reason: 'reach' }));
  assert.strictEqual(status(r), WORDS['chat.line_not_sent_dm_reach']);
  assert.ok(!marked(r), 'no mark on a refused message');
  assert.deepStrictEqual(JSON.parse(JSON.stringify(p.out.state('ben', 3000))), { notSent: 'reach' }, 'kept for when it is drawn again');
  assert.strictEqual(p.store.outbox.length, 0, 'nothing waits to go again');
  assert.strictEqual(p.out.answer({ type: 'dm_put_ok', ref: 'not-ours' }), false, 'an answer for something else is not ours');
});

// A ROOM LINE WRITTEN OFFLINE WAITS WHILE THE PAGE IS OPEN, AND GOES ONCE, with the time it was
// written; nothing of it is put in the store.
// Seen red 2026-11-30 with flush not emptying `lines`: "once" failed (the line went twice).
test('a room line written offline waits in memory and goes once', () => {
  const p = page();
  p.ctx.ws.readyState = 3;
  const r = p.row(4000);
  p.out.keepLine('general', 4000, { type: 'chat', from: 'ann', content: 'hello room', timestamp: 4000, channel: 'general' });
  assert.strictEqual(status(r), WORDS['chat.line_waiting']);
  assert.strictEqual(p.store.outbox.length, 0, 'a room line is never put in storage');
  p.ctx.ws.readyState = 1;
  p.flush();
  p.flush();
  const lines = p.sent.filter((f) => f.type === 'chat');
  assert.strictEqual(lines.length, 1, 'once');
  assert.strictEqual(lines[0].timestamp, 4000);
  assert.strictEqual(status(r), WORDS['chat.line_sending']);
  assert.strictEqual(p.ctx.pendingLines.get('4000'), 'hello room', 'its words kept for Edit and send again');
});

// MESSAGES THAT WAITED GO AT THE SERVER'S PACE, in order: the relay refuses (and does not deliver) a
// put over its burst of 8 that refills at one a second, so five messages that waited go three at
// once (6 puts), then one every two seconds; one the person sends now takes the rest at once.
// Seen red 2026-11-30 with flush ignoring the pace: "three at once" failed (all five went).
test('messages that waited go at the pace the server allows, in order', async () => {
  const p = page();
  p.ctx.ws.readyState = 3;
  for (let i = 1; i <= 5; i++) assert.ok(await p.out.keepDm('ben', built(i * 1000, 'm' + i)));
  p.ctx.ws.readyState = 1;
  const words = () => p.sent.filter((f) => f.to === 'ben').map((f) => Buffer.from(f.content.split(':')[1], 'base64').toString());
  p.out.flush(undefined, { now: 0 });
  assert.deepStrictEqual(words(), ['m1', 'm2', 'm3'], 'three at once');
  p.out.flush(undefined, { now: 1000 });
  assert.strictEqual(words().length, 3, 'a second later: not yet');
  p.out.flush(undefined, { now: 2000 });
  assert.deepStrictEqual(words(), ['m1', 'm2', 'm3', 'm4'], 'two seconds later: the next, in order');
  p.out.flush(undefined, { now: 2100, pressed: true });
  assert.deepStrictEqual(words(), ['m1', 'm2', 'm3', 'm4', 'm5'], 'Send pressed: the rest at once');
});
