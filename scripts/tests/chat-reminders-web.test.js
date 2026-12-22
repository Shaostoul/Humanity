// The Calendar's reminders on the website (organisations rung 3f, 2026-12-14, docs/design/
// organisations.md section 8c.4): web/chat/chat-reminders.js, the desktop's src/engine/reminders.rs
// mirrored in the Chat tab, ringing through the chat's own notices (chat-notify.js onReminder: THE
// rule, kind event_reminder, scope device) and remembering what rang in my events' sealed record
// (calendar-mine.js, on a stand-in IndexedDB).
//
// Run: node --test scripts/tests/chat-reminders-web.test.js   (in `just rig-tests`)
//
// With the real notify-rules.js, events.js and chat-notify.js run in node:vm over a stand-in page
// (the notify-rung3 harness's shape), and the real calendar-event.js, calendar-remind.js,
// calendar-mine.js and chat-reminders.js under Node:
//  1. A ten-minute reminder rings once at its time, with its sound and the browser's notice, and
//     not again when the tab opens again.
//  2. An organisation's event rings only after Going or Maybe; a time picked on its card counts.
//  3. Quiet hours hold a reminder back, and it rings once they end, while it is still due.
//  4. No frame to any server carries a reminder or its time.
//  5. A click on a reminder's notice opens the Calendar on its day, in the address's fragment.
// HOS_WEB_DIR points it at another copy of web/ (used to see it red).
//
// Red first, 2026-12-14, each by a deliberate break of a scratch copy of web/ (HOS_WEB_DIR), the
// real files untouched: written at each test.

'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(path.join(WEB, p), 'utf8').replace(/\r\n/g, '\n');
const notificationsFile = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'notifications', 'notifications.json'), 'utf8'));
const en = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const M = require(path.join(WEB, 'shared', 'calendar-mine.js'));
const CR = require(path.join(WEB, 'chat', 'chat-reminders.js'));
const { fakeIdb } = require('./calendar-page-harness.js');

/** 2026-12-19 18:00 UTC, when the events below start. */
const T = 1797703200000;
const MIN = 60000;
const utc = () => 0;
const ORG = '1'.repeat(64);

function storage(initial) {
  const m = new Map(Object.entries(initial || {}));
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
}

// English words with their placeholders filled, as the website's i18n.t gives them.
function t(key, vars) {
  let v = key.split('.').reduce((o, k) => (o ? o[k] : undefined), en);
  if (typeof v !== 'string') return key;
  for (const [k, x] of Object.entries(vars || {})) v = v.split('{{' + k + '}}').join(String(x));
  return v.replace(/\[\[([^\]|]+)(\|[^\]]*)?\]\]/g, '$1');
}

/** The chat's notices over a stand-in page: what was sent, shown and played. */
function chatPage() {
  const sent = [];
  const shown = [];
  const played = [];
  const ctx = {
    console, JSON, Math, Date, Object, Array, String, Number, Promise, Map, Set,
    setTimeout: () => 0, setInterval: () => 0, clearInterval: () => {},
    location: { origin: 'https://example.test', href: '' },
    localStorage: storage({}),
    fetch: () => { sent.push('fetch'); return new Promise(() => {}); },
    document: { readyState: 'complete', getElementById: () => null, addEventListener: () => {}, removeEventListener: () => {} },
    addEventListener: () => {}, focus: () => {},
    i18n: { t, hint: () => {} },
    ws: { readyState: 1, send: (s) => sent.push(s) },
    myKey: 'me', soundEnabled: true,
    playNotificationChime: () => played.push('chime'),
  };
  ctx.Audio = function (src) { this.play = () => { played.push(src); return Promise.resolve(); }; };
  ctx.Notification = function (title, opts) { this.title = title; this.body = opts.body; this.close = () => {}; shown.push(this); };
  ctx.window = ctx;
  ctx.globalThis = ctx;
  vm.createContext(ctx);
  vm.runInContext(read('shared/events.js'), ctx, { filename: 'events.js' });
  vm.runInContext(read('shared/names.js'), ctx, { filename: 'names.js' });
  vm.runInContext(read('shared/notify-rules.js'), ctx, { filename: 'notify-rules.js' });
  ctx.HosNotifyRules.use(notificationsFile);
  vm.runInContext(read('chat/chat-notify.js'), ctx, { filename: 'chat-notify.js' });
  sent.length = 0; // the data file's fetch at load
  const N = ctx.HosChatNotify;
  N.prefsData({ type: 'notification_prefs_data', dm: true, mentions: true, tasks: true, dnd_start: null, dnd_end: null });
  return { ctx, N, sent, shown, played, ring: (c) => N.onReminder(c, false, true) };
}

async function opened(idb) {
  const s = await M.openStore('ab12cd34', await M.keyFromSeed(new Uint8Array(32).fill(7)), idb);
  await s.load();
  return s;
}

const mineAtT = (id, title, remind) => ({ id: id.repeat(32), title, at: T, until: T + 120 * MIN, remind });
const orgAtT = (id, title) => ({ id: id.repeat(32), title, at: T, until: T + 120 * MIN, cancelled: false });

/** Seen red with look() remembering nothing it rang (noteRang left out): "nothing left due",
 *  actual [ { c: [Object], rang: [Object] } ], expected [] (the rule's own too_soon held the two
 *  looks before it back, a minute apart on the page's clock but not on the test's). */
test('1. a ten-minute reminder rings once at its time, and not again when the tab opens again', async () => {
  const idb = fakeIdb();
  const page = chatPage();
  const s = await opened(idb);
  assert.ok(s.saveEvent(mineAtT('a', 'Cart day', 10), 1000));
  assert.ok(s.saveEvent(mineAtT('b', 'No reminder'), 1001));
  assert.deepStrictEqual(await CR.look(s, [], T - 10 * MIN - 1, utc, null, t, page.ring), [], 'not a millisecond early');
  assert.deepStrictEqual(await CR.look(s, [], T - 10 * MIN, utc, null, t, page.ring), ['cal:mine/2026-12-19/' + 'a'.repeat(32) + '/0'], 'at its time');
  assert.strictEqual(page.shown.length, 1, 'the browser\'s notice');
  assert.strictEqual(page.shown[0].title, 'Coming up in your calendar');
  assert.strictEqual(page.shown[0].body, t('notifications.body_hidden_see'), 'what it is shows only when the person chose that');
  assert.strictEqual(page.played.length, 1, 'its sound');
  assert.deepStrictEqual(await CR.look(s, [], T - 9 * MIN, utc, null, t, page.ring), [], 'once');
  const again = await opened(idb);
  assert.deepStrictEqual(await CR.look(again, [], T - 9 * MIN, utc, null, t, page.ring), [], 'not again when the tab opens again');
  const d = CR.dueNow(again, [], T - 9 * MIN, utc, null, t);
  assert.deepStrictEqual(d, [], 'nothing left due');
  const words = CR.dueNow(await opened(fakeIdb()), [], 0, utc, null, t);
  assert.deepStrictEqual(words, []);
});

/** Seen red with dueNow ringing every answer (the Going-or-Maybe check left out): "not before I
 *  answer", actual ['cal:1111...1111/2026-12-19/cccc...cccc/0', 'cal:1111.../dddd...'], expected []. */
test('2. an organisation\'s event rings only after Going or Maybe', async () => {
  const page = chatPage();
  const s = await opened(fakeIdb());
  const answers = new Map();
  const choir = { id: ORG, name: 'Choir', events: [orgAtT('c', 'Rehearsal'), orgAtT('d', 'Concert'), orgAtT('e', 'Social')], answer: (event, n) => answers.get(event + '/' + n) || null };
  const look = (now) => CR.look(s, [choir], now, utc, 60, t, page.ring);
  assert.deepStrictEqual(await look(T - 60 * MIN), [], 'not before I answer');
  answers.set('c'.repeat(32) + '/0', 'no');
  assert.deepStrictEqual(await look(T - 60 * MIN), [], 'not for Can\'t go');
  answers.set('c'.repeat(32) + '/0', 'maybe');
  assert.deepStrictEqual(await look(T - 60 * MIN), ['cal:' + ORG + '/2026-12-19/' + 'c'.repeat(32) + '/0'], 'Maybe: the default hour before');
  assert.strictEqual(page.shown[0].title, 'Coming up in Choir', 'the notice names the organisation');
  answers.set('d'.repeat(32) + '/0', 'yes');
  answers.set('e'.repeat(32) + '/0', 'yes');
  assert.ok(s.setOrgRemind(ORG, 'd'.repeat(32), 10));
  assert.ok(s.setOrgRemind(ORG, 'e'.repeat(32), null));
  assert.deepStrictEqual(await look(T - 30 * MIN), [], 'the concert waits for its ten minutes; the social has none');
  assert.deepStrictEqual(await look(T - 10 * MIN), ['cal:' + ORG + '/2026-12-19/' + 'd'.repeat(32) + '/0'], 'Going, ten minutes before');
});

/** Seen red with look() remembering a reminder the rule held back (noteRang before the answer was
 *  read): "rings once they end", actual 0, expected 1. */
test('3. quiet hours hold a reminder back, and it rings once they end', async () => {
  const page = chatPage();
  const s = await opened(fakeIdb());
  assert.ok(s.saveEvent(mineAtT('a', 'Cart day', 60), 1000));
  page.N.prefsData({ type: 'notification_prefs_data', dm: true, mentions: true, tasks: true, dnd_start: '00:00', dnd_end: '23:59', quiet_friends: true, quiet_mentions: true });
  assert.deepStrictEqual(await CR.look(s, [], T - 60 * MIN, utc, null, t, page.ring), [], 'held in quiet hours');
  assert.strictEqual(page.shown.length + page.played.length, 0, 'no notice, no sound');
  page.N.prefsData({ type: 'notification_prefs_data', dm: true, mentions: true, tasks: true, dnd_start: null, dnd_end: null });
  assert.strictEqual((await CR.look(s, [], T - 30 * MIN, utc, null, t, page.ring)).length, 1, 'rings once they end');
});

/** Seen red with look() sending each rung reminder's start on the page's socket: "nothing sent or
 *  fetched", actual [ '{"type":"remind","at":1797703200000}', ... ], expected []. */
test('4. no frame to any server carries a reminder or its time', async () => {
  const page = chatPage();
  const s = await opened(fakeIdb());
  assert.ok(s.saveEvent(mineAtT('a', 'Cart day', 60), 1000));
  const choir = { id: ORG, name: 'Choir', events: [orgAtT('c', 'Rehearsal')], answer: () => 'yes' };
  // The page's socket and fetch, where chat-reminders.js (run under Node) would reach them.
  const realFetch = global.fetch;
  const fetched = [];
  global.fetch = (u) => { fetched.push(String(u)); return new Promise(() => {}); };
  global.ws = { readyState: 1, send: (x) => fetched.push(x) };
  try {
    assert.strictEqual((await CR.look(s, [choir], T - 60 * MIN, utc, 60, t, page.ring)).length, 2, 'both ring');
  } finally {
    global.fetch = realFetch;
    delete global.ws;
  }
  assert.deepStrictEqual(page.sent, [], 'nothing sent on the chat\'s socket');
  assert.deepStrictEqual(fetched, [], 'nothing sent or fetched');
});

/** Seen red with openEntry's cal: branch left out: "my own: that day", actual '', expected
 *  '/calendar#day=2026-12-19'. */
test('5. a click on a reminder\'s notice opens the Calendar on its day, in the fragment', async () => {
  const page = chatPage();
  const s = await opened(fakeIdb());
  assert.ok(s.saveEvent(mineAtT('a', 'Cart day', 60), 1000));
  const choir = { id: ORG, name: 'Choir', events: [orgAtT('c', 'Rehearsal')], answer: () => 'yes' };
  await CR.look(s, [choir], T - 60 * MIN, utc, 60, t, page.ring);
  assert.strictEqual(page.shown.length, 2);
  page.shown[0].onclick();
  assert.strictEqual(page.ctx.location.href, '/calendar#day=2026-12-19', 'my own: that day');
  page.shown[1].onclick();
  assert.strictEqual(page.ctx.location.href, '/calendar#org=' + ORG + '&day=2026-12-19', 'an organisation\'s: that day, ticked to show');
});
