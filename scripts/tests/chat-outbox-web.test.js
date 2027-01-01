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
  'chat.line_sends_in': 'Sends by itself in {{seconds}} s',
  'chat.line_not_sent': 'Not sent.',
  'chat.line_not_sent_dm_reach': 'Not sent: this person takes messages only from people they chose.',
  'chat.line_not_sent_dm_rate': 'Not sent: too many.',
  'chat.line_not_sent_dm_size': 'Not sent: too big.',
  'chat.line_not_sent_dm_blocked': 'Not sent: you blocked them.',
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
function page(tab) {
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
    document, console, Map, Set, Array, Object, JSON, String, Number, Uint8Array, Promise, TextEncoder,
    i18n: { t: (k, v) => (WORDS[k] || k).replace('{{seconds}}', v && v.seconds) },
    sessionStorage: { kept: new Map(Object.entries(tab || {})), getItem(k) { return this.kept.has(k) ? this.kept.get(k) : null; }, setItem(k, v) { this.kept.set(k, v); }, removeItem(k) { this.kept.delete(k); } },
    channelList: [{ id: 'general', read_level: 'anyone' }, { id: 'crew', read_level: 'members' }],
    HosChatAccess: require(path.join(WEB, 'shared', 'chat-access.js')),
    crypto: require('crypto').webcrypto,
    myKey: 'ann',
    ws: { readyState: 1, _identityAccepted: true, send: (f) => sent.push(JSON.parse(f)) },
    pendingLines: new Map(),
    persisted: 0,
  };
  ctx.window = ctx;
  ctx.globalThis = ctx;
  vm.createContext(ctx);
  for (const file of ['blake3.js', 'block.js']) vm.runInContext(fs.readFileSync(path.join(WEB, 'shared', file), 'utf8'), ctx);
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
// once (6 puts), then one every two seconds; pressing Send does not skip the pace (2026-11-30
// review, finding 4: it used to send the rest at once, past the relay's burst).
// Seen red 2026-11-30 with flush ignoring the pace: "three at once" failed (all five went); and
// against the outbox as merged (b81e0e848): "Send pressed: still at the pace" failed (m5 went).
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
  assert.deepStrictEqual(words(), ['m1', 'm2', 'm3', 'm4'], 'Send pressed: still at the pace');
  p.out.flush(undefined, { now: 4000 });
  assert.deepStrictEqual(words(), ['m1', 'm2', 'm3', 'm4', 'm5'], 'then the last, in order');
});

// SEND PRESSED BEFORE SIGN-IN SENDS NOTHING (2026-11-30 review, finding 2). The socket is open, but
// the relay has not accepted its identify (no first peer_list yet), so it drops every other frame.
// A DM and a room line wait; Send is pressed: nothing is sent, each still reads "Waiting to send",
// and nothing is counted as on its way. Once signed in, both go, once.
// Seen red 2026-11-30 against the outbox as merged (b81e0e848): "nothing goes before sign-in"
// failed (the DM's two puts and the room line went into the socket).
test('send pressed before sign-in sends nothing until signed in', async () => {
  const p = page();
  p.ctx.ws.readyState = 3;
  const r = p.row(5000);
  const l = p.row(5100);
  assert.ok(await p.out.keepDm('ben', built(5000, 'written offline')));
  p.out.showDm('ben', 5000);
  p.out.keepLine('general', 5100, { type: 'chat', from: 'ann', content: 'a room line', timestamp: 5100, channel: 'general' });
  p.ctx.ws.readyState = 1;
  p.ctx.ws._identityAccepted = false;
  p.out.flush(undefined, { pressed: true, now: 10000 });
  p.out.flush(undefined, { now: 20000 });
  assert.strictEqual(p.sent.length, 0, 'nothing goes before sign-in');
  assert.strictEqual(status(r), WORDS['chat.line_waiting']);
  assert.strictEqual(status(l), WORDS['chat.line_waiting']);
  assert.strictEqual(p.out.went.length, 0, 'nothing counted as on its way');
  p.ctx.ws._identityAccepted = true;
  p.out.flush(undefined, { now: 30000 });
  assert.deepStrictEqual(p.sent.map((f) => f.type + ':' + (f.to || f.channel)), ['chat:general', 'dm_put:ann', 'dm_put:ben'], 'signed in: each once');
});

// THE RELAY'S OWN LIMITS, read from its source so they cannot drift: the channel limiter
// (src/relay/handlers/chat_rate.rs `take`: whole seconds, the Fibonacci steps, 5 s for an account
// under ten minutes) and the DM limiter (src/relay/handlers/dm_rate.rs: a burst of 8 puts to
// others, refilled one a second, one per 5 s for a new account; self-copies are not counted).
const ROOT = path.join(__dirname, '..', '..');
const RELAY = fs.readFileSync(path.join(ROOT, 'src', 'relay', 'relay.rs'), 'utf8');
const DM_RATE = fs.readFileSync(path.join(ROOT, 'src', 'relay', 'handlers', 'dm_rate.rs'), 'utf8');
const FIB = JSON.parse(RELAY.match(/pub const FIB_DELAYS: \[u64; \d+\] = (\[[^\]]*\]);/)[1]);
const NEW_DELAY = Number(RELAY.match(/pub const NEW_ACCOUNT_DELAY_SECS: u64 = (\d+);/)[1]);
const NEW_WINDOW = Number(RELAY.match(/pub const NEW_ACCOUNT_WINDOW_SECS: u64 = (\d+);/)[1]);
const DM_BURST = Number(DM_RATE.match(/pub const DM_BURST: u32 = (\d+);/)[1]);
const DM_REFILL = Number(DM_RATE.match(/const DM_REFILL_SECS: u64 = (\d+);/)[1]);

function roomLimiter(ageSecs, t0) {
  const s = { newUntil: ageSecs < NEW_WINDOW ? t0 + (NEW_WINDOW - ageSecs) * 1000 : null, last: null, fib: 0 };
  return (now) => {
    const elapsed = s.last === null ? Infinity : Math.floor((now - s.last) / 1000);
    const required = Math.max(FIB[s.fib], s.newUntil !== null && now < s.newUntil ? NEW_DELAY : 0);
    if (elapsed < required) return false;
    s.fib = elapsed > required ? 0 : Math.min(s.fib + 1, FIB.length - 1);
    s.last = now;
    return true;
  };
}

function dmLimiter(ageSecs) {
  let s = null;
  return (now) => {
    if (!s) s = { tokens: DM_BURST, last: now, newUntil: ageSecs < NEW_WINDOW ? now + (NEW_WINDOW - ageSecs) * 1000 : null };
    const period = s.newUntil !== null && now < s.newUntil ? NEW_DELAY : DM_REFILL;
    s.tokens = Math.min(DM_BURST, s.tokens + Math.max(0, now - s.last) / 1000 / period);
    s.last = Math.max(s.last, now);
    if (s.tokens >= 1) { s.tokens -= 1; return true; }
    return false;
  };
}

// A BURST OF ROOM LINES WRITTEN OFFLINE ALL POST, AT THE RELAY'S PACE (2026-11-30 review, finding
// 1). Five lines wait; the connection returns and a minute of flushes (100 ms apart) runs against
// the relay's channel limiter, for an established account and one under ten minutes old (which
// the page learns from the relay's one `too_fast` answer). Every line posts once, in order, none
// "Not sent", never two within a second.
// Seen red 2026-11-30 against the outbox as merged (b81e0e848): "every line posted" failed with
// only 'line 1' posted (all five went in one flush; the rest were refused "too fast").
test('a burst of room lines written offline all post at the relay\'s pace', () => {
  for (const [age, refusalsAllowed] of [[3600, 0], [120, 1]]) {
    const p = page();
    p.ctx.ws.readyState = 3;
    const words = [1, 2, 3, 4, 5].map((i) => 'line ' + i);
    const rows = words.map((w, i) => p.row(6000 + i));
    words.forEach((w, i) => p.out.keepLine('general', 6000 + i, { type: 'chat', from: 'ann', content: w, timestamp: 6000 + i, channel: 'general' }));
    p.ctx.ws.readyState = 1;
    const relay = roomLimiter(age, 0);
    const posted = [];
    const times = [];
    let refused = 0;
    let taken = 0;
    for (let now = 0; now <= 60000; now += 100) {
      p.out.flush(undefined, { now });
      for (const f of p.sent.slice(taken).filter((x) => x.type === 'chat')) {
        times.push(now);
        if (relay(now)) {
          posted.push(f.content);
          if (typeof p.out.lineAnswered === 'function') p.out.lineAnswered(f.timestamp, now);
          rows[f.timestamp - 6000].classList.remove('line-sending');
        } else {
          refused++;
          const again = typeof p.out.lineRefused === 'function' && p.out.lineRefused(f.timestamp, 'too_fast', 5, now);
          if (!again) rows[f.timestamp - 6000].classList.add('line-not-sent');
        }
      }
      taken = p.sent.length;
    }
    assert.deepStrictEqual(posted, words, `account ${age} s old: every line posted, once, in order`);
    assert.ok(rows.every((r) => !r.classList.contains('line-not-sent')), `account ${age} s old: none "Not sent"`);
    assert.ok(times.every((t, i) => i === 0 || t - times[i - 1] >= 1000), `account ${age} s old: never two within a second`);
    assert.ok(refused <= refusalsAllowed, `account ${age} s old: ${refused} refused`);
  }
});

// A NEWCOMER'S FIRST WORDS WAIT OUT THE SECONDS THE SERVER NAMED AND GO BY THEMSELVES (BUG-NEW; the
// desktop's twin is a_newcomers_first_words_wait_out_the_seconds_named_and_go_by_themselves). They
// went at once; the answer says 42 s. The same signed line goes again 43 s later, once, the line
// written meanwhile after it, and the only word under them is when.
// Seen red 2027-01-01 on the whole chat page as it was, in a browser against a stand-in server that
// names its seconds: "never seen: the seconds under the line" (it stood there "Not sent", in red).
test("a newcomer's first words wait out the seconds named and go by themselves", () => {
  const p = page();
  const line = (ts, content, channel) => ({ type: 'chat', from: 'ann', content, timestamp: ts, channel: channel || 'general', pq_signature: 'sig' + ts });
  const said = (r) => { const s = r.querySelector(':scope > .line-status'); return s ? s.textContent : ''; };
  const first = p.row(7000);
  p.out.lineWent('general', 7000, line(7000, 'Hello, I am new here'), 7000);
  first.classList.add('line-sending');
  assert.ok(p.out.lineRefused(7000, 'new_account_wait', 42, 7100), 'kept, not given up');
  assert.strictEqual(said(first), 'Sends by itself in 43 s');
  assert.ok(!p.out.lineMayGoNow(8000), 'what is written meanwhile waits behind it');
  const second = p.row(8000);
  p.out.keepLine('general', 8000, line(8000, 'And this'));
  p.out.sayWhen(20100);
  assert.deepStrictEqual([said(first), said(second)], ['Sends by itself in 30 s', 'Sends by itself in 33 s']);
  p.out.flush(undefined, { now: 50000 });
  assert.strictEqual(p.sent.length, 0, 'not before its time');
  p.out.flush(undefined, { now: 50100 });
  assert.deepStrictEqual(p.sent, [line(7000, 'Hello, I am new here')], 'the same signed line');
  p.out.lineAnswered(7000, 50200);
  first.classList.remove('line-sending');
  p.out.flush(undefined, { now: 52300 });
  assert.deepStrictEqual(p.sent.map((f) => f.content), ['Hello, I am new here', 'And this']);
  // Without seconds the answer is for good: it is not kept, and the page says "Not sent".
  const third = p.row(9000);
  p.out.lineWent('general', 9000, line(9000, 'x'), 90000);
  third.classList.add('line-sending');
  assert.ok(!p.out.lineRefused(9000, 'post_level', undefined, 90100));
  assert.ok(p.out.lineMayGoNow(99000), 'and holds nothing up');
});

// A RELOAD DOES NOT LOSE THEM, and the tab's storage never holds words that were not for everybody.
test('a waiting line outlives a reload only where anyone reads the room', () => {
  const now = Date.now();
  const line = (ts, content, channel) => ({ type: 'chat', from: 'ann', content, timestamp: ts, channel });
  const p = page();
  const keep = (ts, words, channel) => { p.row(ts); p.out.keepLine(channel, ts, line(ts, words, channel)); };
  p.out.lineWent('general', now, line(now, 'for all', 'general'), now);
  p.row(now).classList.add('line-sending');
  p.out.lineRefused(now, 'new_account_wait', 42, now);
  keep(now + 1, 'for the crew', 'crew');
  const tab = Object.fromEntries(p.ctx.sessionStorage.kept);
  assert.ok(JSON.stringify(tab).includes('for all'));
  assert.ok(!JSON.stringify(tab).includes('for the crew'), 'a line not everybody may read is never stored');
  const again = page(tab);
  again.row(now);
  again.out.flush(undefined, { now: now + 5000 });
  assert.strictEqual(again.sent.length, 0, 'it still waits its time');
  assert.deepStrictEqual(JSON.parse(JSON.stringify(again.out.waitingIn('general'))), [{ ts: now, msg: line(now, 'for all', 'general'), late: false }]);
  again.out.flush(undefined, { now: now + 43000 });
  assert.deepStrictEqual(again.sent.map((f) => f.content), ['for all']);
  assert.strictEqual(again.ctx.sessionStorage.kept.size, 0, 'gone from the tab once it went');
  // Opened again much later, it does not go by itself; another account's line is nobody's here.
  const late = page(tab);
  late.out.flush(undefined, { now: now + 3600 * 1000 });
  assert.strictEqual(late.sent.length, 0);
  assert.deepStrictEqual(Array.from(late.out.waitingIn('general'), (l) => l.late), [true], 'shown once, to send again');
  const other = page(tab);
  other.ctx.myKey = 'ben';
  other.out.flush(undefined, { now: now + 43000 });
  assert.strictEqual(other.sent.length, 0);
});

// A BURST OF DIRECT MESSAGES WRITTEN OFFLINE ALL ARRIVE, AT THE RELAY'S PACE (2026-11-30 review,
// finding 4). Twelve wait; the connection returns, and two seconds in Send is pressed on a
// thirteenth. Two minutes of flushes run against the relay's DM limiter, each answer through
// answer(); every message reaches Ben once, in order, none "Not sent" (a `rate` answer means wait
// and go again).
// Seen red 2026-11-30 against the outbox as merged (b81e0e848): the press sent every waiting
// message at once and "every message arrives" failed (m11, m12 and the pressed m13, over the
// burst, were refused and kept as "Not sent: too many").
test('a burst of DMs written offline all arrive at the relay\'s pace', async () => {
  for (const age of [3600, 120]) {
    const p = page();
    p.ctx.ws.readyState = 3;
    const words = [];
    for (let i = 1; i <= 12; i++) {
      words.push('m' + i);
      p.row(i * 1000);
      assert.ok(await p.out.keepDm('ben', built(i * 1000, 'm' + i)));
    }
    p.ctx.ws.readyState = 1;
    const relay = dmLimiter(age);
    const arrived = [];
    let taken = 0;
    for (let now = 0; now <= 120000; now += 100) {
      p.out.flush(undefined, { now });
      if (now === 2000) {
        words.push('m13, pressed');
        p.row(13000);
        assert.ok(await p.out.keepDm('ben', built(13000, 'm13, pressed')));
        p.out.flush(undefined, { now, pressed: true });
      }
      for (const f of p.sent.slice(taken).filter((x) => x.type === 'dm_put' && x.to === 'ben')) {
        if (relay(now)) {
          arrived.push(Buffer.from(f.content.split(':')[1], 'base64').toString());
          assert.ok(p.out.answer({ type: 'dm_put_ok', ref: f.ref }));
        } else {
          assert.ok(p.out.answer({ type: 'dm_put_refused', ref: f.ref, reason: 'rate' }));
        }
      }
      taken = p.sent.length;
    }
    assert.deepStrictEqual(arrived, words, `account ${age} s old: every message arrives, once, in order`);
    for (let i = 1; i <= 13; i++) assert.strictEqual(p.out.state('ben', i * 1000), 'sent', `account ${age} s old: m${i} sent, not "Not sent"`);
    assert.strictEqual(p.store.outbox.length, 0, 'nothing left waiting');
  }
});

// NOTHING THAT WAITED GOES TO SOMEBODY I BLOCKED (BUG-437's fourth review, 2026-12-24; the desktop's
// nothing_that_waited_goes_to_somebody_i_blocked), not even once I unblock them: it reads "Not sent: you
// blocked them". What I write after the Unblock goes. One that was on its way when I blocked them, and
// whose answer never came, does not go again.
test('nothing that waited goes to somebody I blocked', async () => {
  const p = page();
  const BEN = '1b'.repeat(1952); // the list takes only a key
  const { set, idOf } = p.ctx.HosBlockList;
  // The marks are made by a clock that runs ahead, as another device's may.
  const soon = Date.now() + 60000;
  const mark = (on, at) => assert.ok(p.store.changeBlocks((marks) => set(marks, idOf(BEN), on, '', at)));
  const words = () => p.sent.splice(0).filter((m) => m.to === 'ben').map((m) => Buffer.from(m.content.split(':')[1], 'base64').toString());
  p.ctx.ws.readyState = 3; // closed
  const before = p.row(1000);
  await p.out.keepDm(BEN, built(1000, 'written before'));
  mark(true, soon);
  p.flush();
  assert.strictEqual(status(before), 'Not sent: you blocked them.', 'said at once, with no connection');
  mark(false, soon + 1);
  const after = p.row(4000);
  await p.out.keepDm(BEN, built(4000, 'written after'));
  p.ctx.ws.readyState = 1;
  p.flush();
  assert.deepStrictEqual(words(), ['written after']);

  mark(true, soon + 5000);
  p.flush();
  assert.strictEqual(status(after), 'Sending...', 'it went before the block');
  mark(false, soon + 6000);
  p.out.socketGone();
  p.flush();
  assert.deepStrictEqual(words(), [], 'and does not go again');
  assert.strictEqual(status(after), 'Not sent: you blocked them.');
  assert.deepStrictEqual([p.store.outbox.length, p.out.state(BEN, 4000).notSent], [0, 'blocked']);
});
