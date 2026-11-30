// A name that cannot be used just now (`name_held`, 2026-11-29, the fifth critic's review): the
// website shows the server's words on the sign-in screen, KEEPS its saved name and does not redial by
// itself, so the person chooses; `name_taken` (a name someone else holds) still forgets the name.
// The relay's half (which reason sends which frame) is src/relay/handlers/name_held_tests.rs; the
// desktop's, src/engine/frame_ws_poll.rs name_held_tests.
//
// Run: node --test scripts/tests/name-held-web.test.js   (in `just rig-tests`)
//
// Seen red 2026-11-29 against app.js without a name_held case: "app.js handles name_held" failed.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');
const app = fs.readFileSync(path.join(WEB, 'chat', 'app.js'), 'utf8').replace(/\r\n/g, '\n');

/** The body of `case '<type>': {` up to its `break;`. */
function caseBody(type) {
  const at = app.indexOf("case '" + type + "': {");
  if (at < 0) return null;
  return app.slice(at, app.indexOf('break;', at));
}

test('name_held keeps the saved name and waits for the person; name_taken forgets it', () => {
  const held = caseBody('name_held');
  assert.ok(held, 'app.js handles name_held');
  assert.ok(!held.includes("removeItem('humanity_name')"), 'the saved name is kept');
  assert.ok(held.includes('clearTimeout(reconnectTimer)') && held.includes('ws.onclose = null'), 'nothing redials by itself');
  assert.ok(held.includes('msg.message') && held.includes("getElementById('login-error')"), "the server's words on the sign-in screen");
  assert.ok(held.includes("i18n.t('chat.name_held_status')"), 'the status line by key');
  assert.ok(caseBody('name_taken').includes("removeItem('humanity_name')"), 'name_taken still forgets the name');
});

// ── Behaviour (2026-11-29, the sixth review): the pages on /shared/relay-session.js and the Tasks
// board knew only name_taken and system while signing in, so name_held left them at "Signing in…"
// until the identify deadline and then retried all day; and a database fault (retry_later) must be
// tried again with the backoff, not taken for a refusal.
// Seen red 2026-11-29 against relay-session.js and tasks-app.js without the two cases: "the session
// takes name_held as a refusal, with the server's words" and "the Tasks board takes name_held as a
// refusal" failed (still "connecting", no refusal).

/** A fake WebSocket that records what it is sent and lets a test fire its events. */
function fakeSockets() {
  const made = [];
  function FakeWS(url) {
    const handlers = {};
    const s = {
      url, readyState: 1, sent: [],
      addEventListener(t, fn) { (handlers[t] = handlers[t] || []).push(fn); },
      send(m) { this.sent.push(JSON.parse(m)); },
      close() { if (this.readyState === 3) return; this.readyState = 3; (handlers.close || []).forEach((f) => f({})); },
      fire(t, ev) { (handlers[t] || []).forEach((f) => f(ev || {})); },
    };
    made.push(s);
    return s;
  }
  FakeWS.OPEN = 1; FakeWS.CONNECTING = 0; FakeWS.CLOSED = 3;
  return { FakeWS, made };
}

async function session(timers) {
  const RS = require(path.join(WEB, 'shared', 'relay-session.js'));
  const create = RS.createRelaySession || RS;
  const { FakeWS, made } = fakeSockets();
  const s = create({
    getIdentity: async () => ({ dilithiumPublicHex: 'ab'.repeat(16), dilithiumSecret: new Uint8Array(4) }),
    signBytes: async () => new Uint8Array([1]),
    WebSocket: FakeWS,
    location: { protocol: 'https:', host: 'x.test' },
    storage: { getItem: () => 'Mia' },
    setTimeout: (fn, ms) => { timers.push({ fn, ms }); return timers.length; },
    clearTimeout: () => {},
  });
  await s.start();
  const sock = made[made.length - 1];
  sock.fire('open');
  return { s, sock, made };
}

test('the session takes name_held as a refusal with the server\'s words, and retries a passing fault', async () => {
  const timers = [];
  const { s, sock } = await session(timers);
  const words = "An admin of this server released the name 'Mia' from this identity.";
  sock.fire('message', { data: JSON.stringify({ type: 'name_held', message: words }) });
  assert.strictEqual(s.state.status, 'refused', 'the session takes name_held as a refusal, with the server\'s words');
  assert.strictEqual(s.state.refusal, words);
  assert.strictEqual(sock.readyState, 3, 'the refused socket is closed');
  assert.strictEqual(timers.length, 0, 'and nothing redials by itself: Try again is the person\'s');

  const later = [];
  const second = await session(later);
  second.sock.fire('message', { data: JSON.stringify({ type: 'retry_later', message: 'The server could not check your name just now.' }) });
  assert.notStrictEqual(second.s.state.status, 'refused', 'a passing fault is not a refusal');
  second.sock.close(); // the relay closes the socket after retry_later
  assert.strictEqual(second.s.state.status, 'closed');
  assert.strictEqual(later.length, 1, 'and the session tries again, with its backoff');
  assert.ok(later[0].ms > 0);
});

/** The Tasks board, as tasks.html loads it, with a fake DOM and socket (as erase-sign-up-again.test.js). */
function tasksPage(timers) {
  const anything = () => new Proxy(function () {}, {
    get(_t, prop) {
      if (prop === Symbol.toPrimitive) return () => '';
      if (prop === Symbol.iterator) return function* () {};
      if (prop === 'then') return undefined;
      if (prop === 'length') return 0;
      return anything();
    },
    set: () => true, has: () => true, apply: () => anything(), construct: () => anything(),
  });
  const els = new Map();
  const element = () => new Proxy({ value: '', textContent: '', style: {}, dataset: {}, disabled: false }, { get: (t, p) => (p in t ? t[p] : anything()), set: (t, p, v) => { t[p] = v; return true; } });
  const document = new Proxy({}, { get: (_t, prop) => (prop === 'getElementById' ? (id) => { if (!els.has(id)) els.set(id, element()); return els.get(id); } : anything()) });
  const store = new Map();
  const { FakeWS, made } = fakeSockets();
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document, navigator: anything(),
    location: { hash: '', host: 'localhost', protocol: 'https:', pathname: '/tasks', search: '' },
    localStorage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
    fetch: () => Promise.reject(new Error('no network in tests')),
    setTimeout: (fn) => { timers.push(fn); return timers.length; },
    clearTimeout: () => {},
    WebSocket: FakeWS,
    TextEncoder,
    btoa: (x) => Buffer.from(x, 'binary').toString('base64'),
    crypto: { getRandomValues: (a) => globalThis.crypto.getRandomValues(a) },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const rel of ['shared/safe-markup.js', 'shared/i18n-en.js', 'shared/i18n.js', 'pages/tasks-app.js']) {
    vm.runInContext(fs.readFileSync(path.join(WEB, rel), 'utf8'), ctx, { filename: rel });
  }
  vm.runInContext("loadTaskIdentity = async () => ({ dilithiumPublicHex: 'ab12cd34' })", ctx);
  return { ctx, made };
}

test('the Tasks board takes name_held as a refusal, and tries a passing fault again', async () => {
  const timers = [];
  const { ctx, made } = tasksPage(timers);
  assert.strictEqual(await vm.runInContext('ensureTaskWs', ctx)(), true);
  let sock = made[made.length - 1];
  sock.fire('open');
  const before = timers.length;
  sock.fire('message', { data: JSON.stringify({ type: 'name_held', message: "An admin of this server released the name 'Mia' from this identity." }) });
  assert.match(vm.runInContext('taskWsRefusal', ctx), /released the name 'Mia'/, 'the Tasks board takes name_held as a refusal');
  assert.strictEqual(timers.length, before, 'and waits for the next click');

  const again = [];
  const page = tasksPage(again);
  assert.strictEqual(await vm.runInContext('ensureTaskWs', page.ctx)(), true);
  sock = page.made[page.made.length - 1];
  sock.fire('open');
  const was = again.length;
  sock.fire('message', { data: JSON.stringify({ type: 'retry_later', message: 'The server could not check your name just now.' }) });
  assert.strictEqual(vm.runInContext('taskWsRefusal', page.ctx), '', 'a passing fault is not a refusal');
  sock.close();
  assert.ok(again.length > was, 'the board tries again after the socket closes');
});

// The words under Unfollow and Block (BUG-437): this account's other devices, named, or nothing.
// Seen red 2026-11-29 with other-devices.js counting this device too: "this device is not one of
// the others" failed.
test('the other devices are named under Unfollow and Block, and only when there are some', () => {
  const D = require(path.join(WEB, 'shared', 'other-devices.js'));
  const t = (key, vars) => key + ':' + (vars && vars.devices);
  const list = [
    { public_key: 'aaaaaaaaaaaaaaaa', label: 'Laptop', is_current: true },
    { public_key: 'bbbbbbbbbbbbbbbb', label: ' Phone ', is_current: false },
    { public_key: 'cccccccccccccccc', label: null, is_current: false },
  ];
  assert.deepStrictEqual(D.others(list), ['Phone', 'cccccccc'], 'this device is not one of the others');
  assert.strictEqual(D.note(list, t), 'person.other_devices_note:Phone, cccccccc');
  assert.strictEqual(D.note([list[0]], t), '', 'no other device: no words');
  assert.strictEqual(D.note(undefined, t), '', 'no list yet: no words');
  const en = JSON.parse(fs.readFileSync(path.join(__dirname, '..', '..', 'data', 'i18n', 'en.json'), 'utf8'));
  assert.ok(en.person.other_devices_note.includes('{{devices}}') && en.person.other_devices_hint, 'the words are by key, with a hint');
  // Said after an Unfollow and a Block, wherever pressed (both end in these two functions).
  const social = fs.readFileSync(path.join(WEB, 'chat', 'chat-social.js'), 'utf8');
  const privacy = fs.readFileSync(path.join(WEB, 'chat', 'chat-privacy.js'), 'utf8');
  assert.ok(social.includes('sayOtherDevicesKeepPasses()') && privacy.includes('sayOtherDevicesKeepPasses();'), 'Unfollow and Block say it');
});

