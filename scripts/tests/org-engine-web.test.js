// The website's organisation engine (rung 3w, 2026-12-10; docs/design/organisations.md section 8c.8):
// web/shared/org-engine.js, the store, delivery and door code the Organisations page ran, shared so
// the Organisations, Calendar and Chat pages keep, sign and send through one engine.
//
// Run: node --test scripts/tests/org-engine-web.test.js
//
// What it proves:
//  1. The engine touches no document and no page element at load (a page that is not the
//     Organisations page can load it), and names no element of the Organisations page anywhere.
//  2. ONE KEEPING TAB, ANY TAB SIGNS: two engines (two tabs) share one IndexedDB, one Web Locks lock
//     and a BroadcastChannel. Only the lock holder sends and writes the state record; a change signed
//     in the other tab is sent exactly once (one note to my own mailbox, one to the other member),
//     and not again after a further take, a further pump, or a third tab keeping the organisations
//     once the first is closed.
//
// Each test was seen failing once on purpose; the red message is at the test.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
const ENGINE = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
const enc = new TextEncoder();
const hex = (u8) => Buffer.from(u8).toString('hex');

/** The engine's own ES modules, as it loads them (`importer`), from this checkout. */
const importer = (p) => import(pathToFileURL(path.join(REPO, 'web', ...p.split('/').filter(Boolean))).href);

async function deps() {
  const [noble, org, mail] = await Promise.all([importer('/shared/vendor/noble-pq.bundle.js'), importer('/shared/org-log.js'), importer('/shared/org-mail.js')]);
  const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
  return { noble, org, mail, blake3 };
}

/** A person from a 32-byte seed (the Dilithium3 key as /chat/pq.js derives it). */
function who(x, n) {
  const seed = new Uint8Array(32).fill(n);
  const dil = x.noble.blake3.create({ context: enc.encode('hum/dilithium3/v1'), dkLen: 32 }).update(seed).digest();
  const kp = x.noble.ml_dsa65.keygen(dil);
  return { pub: kp.publicKey, secret: kp.secretKey, hex: hex(kp.publicKey), sign: (b) => x.noble.ml_dsa65.sign(b, kp.secretKey) };
}

/** Load the engine as a page loads it, into a tab of its own: `window`, `document`, `navigator`,
 *  `location` and `setInterval` are that tab's (the engine's once-a-minute timer is left out). */
function loadEngine(win, doc, nav, loc) {
  new Function('window', 'document', 'navigator', 'location', 'setInterval', ENGINE)(win, doc, nav, loc, () => 0);
  return win.HosOrgEngine;
}

// 1. NOTHING OF THE PAGE AT LOAD. Seen red 2026-12-10 with the page's visibilitychange listener moved
// across as orgs-app.js had it (registered at load): "document touched at load: addEventListener".
test('org-engine.js touches no document or page element at load', () => {
  const touched = [];
  const trap = (name) => new Proxy({}, {
    get: (_t, k) => { touched.push(name + '.' + String(k)); throw new Error(name + ' touched at load: ' + String(k)); },
    set: (_t, k) => { touched.push(name + '.' + String(k)); throw new Error(name + ' written at load: ' + String(k)); },
    has: (_t, k) => { touched.push(name + '.' + String(k)); return false; },
  });
  const target = {};
  const win = new Proxy(target, {
    get: (t, k) => { if (k === 'document') throw new Error('window.document touched at load'); touched.push('window.' + String(k)); return t[k]; },
    set: (t, k, v) => { t[k] = v; return true; },
  });
  loadEngine(win, trap('document'), trap('navigator'), trap('location'));
  const E = target.HosOrgEngine; // read past the trap: the test's own read is not the engine's
  assert.deepEqual(touched.filter((k) => k !== 'window.HosOrgEngine'), [], 'nothing of the page, the browser or the window read at load');
  assert.ok(E, 'it puts its interface on window.HosOrgEngine');
  for (const k of ['start', 'subscribe', 'me', 'deps', 'keepsHere', 'moveHere', 'logs', 'stateOf', 'viewFor', 'sign', 'found', 'open', 'forget', 'sendPassAgain', 'setSwitch', 'pump', 'waiting', 'unreachable', 'unreadable', 'persist', 'hexToBytes']) {
    assert.equal(typeof E[k], 'function', 'window.HosOrgEngine.' + k + ' is the interface');
  }
  assert.equal(typeof E.door, 'object', 'and the door\'s state');
  assert.equal(typeof E.writer, 'object', 'and the lock\'s');
  assert.doesNotMatch(ENGINE, /getElementById|querySelector|createElement|innerHTML|textContent|['"]og-/, 'no element of the Organisations page anywhere in it');
});

// ── Two tabs of one browser: one IndexedDB (each write labelled with the tab that made it), one
// navigator.locks with one holder at a time, one BroadcastChannel, a relay session per tab. ──

const KR = { bound: (lo, hi) => ({ lo, hi }) };
const later = (f) => setTimeout(f, 0);

/** One IndexedDB shared by every tab (the shape /shared/org-store.js uses); `log` records each
 *  write as [tab, 'put' | 'delete', key]. */
function sharedIdb() {
  const dbs = new Map();
  const log = [];
  const forTab = (tab) => ({
    open(name) {
      const req = {};
      later(() => {
        let data = dbs.get(name);
        const fresh = !data;
        if (fresh) { data = new Map(); dbs.set(name, data); }
        const db = {
          objectStoreNames: { contains: (s) => data.has(s) },
          createObjectStore: (s) => { data.set(s, new Map()); },
          transaction: (s) => {
            const tx = {};
            const store = data.get(s);
            let open = 0;
            const done = () => { if (--open === 0) later(() => tx.oncomplete && tx.oncomplete()); };
            const op = (f) => { const r = {}; open++; later(() => { r.result = f(); if (r.onsuccess) r.onsuccess(); done(); }); return r; };
            const within = (r) => [...store.keys()].filter((k) => k >= r.lo && k <= r.hi).sort();
            tx.objectStore = () => ({
              get: (k) => op(() => (store.has(k) ? structuredClone(store.get(k)) : undefined)),
              put: (v, k) => op(() => { store.set(k, structuredClone(v)); log.push([tab, 'put', k]); return k; }),
              delete: (k) => op(() => { store.delete(k); log.push([tab, 'delete', k]); }),
              getAllKeys: (r) => op(() => within(r)),
              getAll: (r) => op(() => within(r).map((k) => structuredClone(store.get(k)))),
            });
            return tx;
          },
        };
        req.result = db;
        if (fresh && req.onupgradeneeded) req.onupgradeneeded();
        if (req.onsuccess) req.onsuccess();
      });
      return req;
    },
  });
  const keys = () => [...((dbs.get('humanity_orgs') || new Map()).get('parts') || new Map()).keys()];
  return { forTab, log, keys };
}

/** navigator.locks with one holder at a time across tabs, as the browser's; `release` is a tab closing. */
function sharedLocks() {
  const held = new Set();
  const waiting = [];
  return {
    request: async (name, opts, fn) => {
      if (held.has(name)) {
        if (opts.ifAvailable) return fn(null);
        await new Promise((r) => waiting.push(r));
      }
      held.add(name);
      return fn({ name });
    },
    release: (name) => { held.delete(name); const w = waiting.shift(); if (w) w(); },
  };
}

/** BroadcastChannel across tabs: a message reaches every other open channel of the same name. */
function sharedChannels() {
  const all = new Set();
  const classFor = (tab) => class FakeChannel {
    constructor(name) { this.name = name; this.tab = tab; this.onmessage = null; all.add(this); }
    postMessage(data) {
      for (const c of all) if (c !== this && c.name === this.name) later(() => { if (all.has(c) && c.onmessage) c.onmessage({ data: structuredClone(data) }); });
    }
    close() { all.delete(this); }
  };
  const closeTab = (tab) => { for (const c of [...all]) if (c.tab === tab) all.delete(c); };
  return { classFor, closeTab };
}

/** A tab's signed-in relay session (relay-session.js's shape): every frame recorded; a mailbox fetch
 *  answered with an empty page, a put with its OK. `close()` is the tab closing. */
function relaySession() {
  const listeners = new Set();
  const s = {
    state: { status: 'bound' },
    sent: [],
    closed: false,
    start() {},
    subscribe(fn) { listeners.add(fn); return () => listeners.delete(fn); },
    send(f) {
      if (s.closed) return false;
      s.sent.push(f);
      const reply = (msg) => later(() => { if (!s.closed) for (const fn of [...listeners]) fn({ type: 'frame', msg }, s.state); });
      if (f.type === 'dm_fetch') reply({ type: 'dm_batch', ref: f.ref, done: true, messages: [] });
      if (f.type === 'dm_put' && f.ref) reply({ type: 'dm_put_ok', ref: f.ref });
      return true;
    },
    close() { s.closed = true; listeners.clear(); },
  };
  return s;
}

/** Wait until `cond()` holds (true), or `ms` pass (false). */
async function until(cond, ms = 4000) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (cond()) return true;
    await new Promise((r) => setTimeout(r, 5));
  }
  return cond();
}
const settle = (ms = 150) => new Promise((r) => setTimeout(r, ms));

// 2. ONE KEEPING TAB, ANY TAB SIGNS (8c.8; X5, BUG-514). Seen red 2026-12-10 with the engine as the
// Organisations page had it (a tab that does not hold the lock reads and writes nothing, so its
// change was signed against nothing and kept nowhere): "a change signed in the other tab is sent
// exactly once, to my own mailbox and to Bo" (actual 0 notes).
test('two tabs: only the lock holder sends and writes the state record; a change signed in the other tab is sent exactly once', async (t) => {
  const x = await deps();
  const [me, bo] = [who(x, 1), who(x, 2)];
  // An organisation of two: founded by me, Bo invited and accepted.
  const T0 = Date.now() - 3_600_000;
  const roles = x.org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8'))).roles;
  const f = await x.org.buildFounding({ name: 'Cart crew', about: '', directory: 'members', roles }, { authorPublicKey: me.pub, sign: me.sign, blake3: x.blake3, createdAt: T0 });
  const orgId = f.objectId;
  const subs = [f.submission];
  const signAs = async (by, act, at) => {
    const st = (await x.org.foldInvitation(orgId, subs, Date.now(), { blake3: x.blake3, pqVerify: async (p, m, s) => !!x.noble.ml_dsa65.verify(s, m, p) })).state;
    const e = await x.org.buildEntry(orgId, act, { authorPublicKey: by.pub, sign: by.sign, blake3: x.blake3, createdAt: at, prev: st.heads });
    subs.push(e.submission);
    return e.objectId;
  };
  const inv = await signAs(me, { act: 'invite', who: bo.pub, role: x.org.MEMBER, until: Date.now() + 86_400_000 }, T0 + 1000);
  await signAs(bo, { act: 'accept', invite: inv }, T0 + 2000);

  const savedKR = globalThis.IDBKeyRange;
  globalThis.IDBKeyRange = KR; // /shared/org-store.js getRange's default
  t.after(() => { globalThis.IDBKeyRange = savedKR; });
  const idb = sharedIdb();
  const locks = sharedLocks();
  const nav = { locks };
  const chans = sharedChannels();
  const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);

  /** A tab of this browser: its window (the identity Chat saved, the sealing stand-ins), its engine. */
  const tab = (name) => {
    const fired = {};
    const win = {
      indexedDB: idb.forTab(name),
      navigator: nav,
      location: { host: 'chat.example', protocol: 'https:' },
      BroadcastChannel: chans.classFor(name),
      addEventListener: (type, fn) => { (fired[type] = fired[type] || []).push(fn); },
      getPqIdentity: async () => ({ dilithiumPublicHex: me.hex, dilithiumSecret: me.secret }),
      pqSignMessage: async (sk, bytes) => x.noble.ml_dsa65.sign(bytes, sk),
      getPqOrgsKey: async () => key,
      getPqDmKeys: async () => ({ kyberPublicB64: 'my-kyber-key', kyberSecret: null }),
      // Sealing stood in for by base64 (this test counts notes; dm-padding-web and BUG-491 seal for real).
      pqDmSeal: async (pub, plaintext) => ({ ek_ct_b64: pub, nonce_b64: 'n', ct_b64: Buffer.from(plaintext).toString('base64') }),
      HosKeyCard: { sealingKey: (_pins, to) => (to === bo.hex ? 'bo-kyber-key' : null) },
    };
    const session = relaySession();
    const engine = loadEngine(win, undefined, nav, win.location);
    return { name, win, session, engine, fire: (type) => (fired[type] || []).forEach((fn) => fn()) };
  };
  /** The notes a tab sent that carry entry `id`: [recipient]. */
  const notesOf = (tb, id) => tb.session.sent.filter((fr) => fr.type === 'dm_put').filter((fr) => {
    const inner = JSON.parse(Buffer.from(JSON.parse(fr.content).ct_b64, 'base64').toString('utf8'));
    const note = x.mail.parseNote(inner.text);
    return note && note.objects.some((s) => x.org.objectIdOf(s, x.blake3) === id);
  }).map((fr) => fr.to);

  // Tab A opens first: it holds the lock, keeps the organisations and delivers.
  const A = tab('A');
  await A.engine.start({ session: A.session, importer });
  assert.ok(await until(() => A.session.sent.some((fr) => fr.type === 'dm_fetch')), 'tab A reads its mailbox');
  await settle();
  assert.equal(await A.engine.open(orgId, subs), subs.length, 'tab A keeps the organisation');
  // Tab B opens second: the lock is held, so it keeps nothing and sends nothing.
  const B = tab('B');
  await B.engine.start({ session: B.session, importer });
  assert.equal(B.engine.writer.held, false, 'tab B does not hold the lock');
  const before = idb.log.length;

  // Tab B signs a change.
  const r = await B.engine.sign(orgId, { act: 'settings', name: 'Cart crew (renamed)', about: null, directory: null });
  const id = r.built.objectId;
  await until(() => notesOf(A, id).length >= 2);
  await settle();
  assert.deepEqual(notesOf(A, id).sort(), [bo.hex, me.hex].sort(), 'a change signed in the other tab is sent exactly once, to my own mailbox and to Bo');
  assert.ok(!r.refused, 'it was signed against the copy the keeping tab wrote, and applies');
  assert.deepEqual(B.session.sent, [], 'tab B sent nothing at all');
  const writes = idb.log.slice(before);
  const part = (k) => k.slice(k.indexOf(':', 'did:hum:'.length) + 1);
  const byB = writes.filter(([tb]) => tb === 'B').map(([, op, k]) => op + ' ' + part(k).split(':')[0]);
  assert.deepEqual([...new Set(byB)].sort(), ['put h', 'put o'], 'tab B wrote only its entry\'s record and the handoff');
  assert.ok(writes.some(([tb, op, k]) => tb === 'A' && op === 'put' && part(k) === 'body'), 'tab A wrote the state record');
  assert.ok(writes.some(([tb, op, k]) => tb === 'A' && op === 'delete' && part(k).startsWith('h:')), 'and deleted the handoff');
  assert.ok(!idb.keys().some((k) => part(k).startsWith('h:')), 'no handoff is left in the store');
  const st = await A.engine.stateOf(await A.engine.logs((await A.engine.me()).did), orgId);
  assert.equal(st.name, 'Cart crew (renamed)', 'the keeping tab\'s copy has the change');

  // A further take and a further pump send nothing more.
  new (chans.classFor('X'))('orgs:' + (await A.engine.me()).did).postMessage({ type: 'handoff' });
  await settle();
  await A.engine.pump();
  await settle();
  assert.equal(notesOf(A, id).length, 2, 'a further take and pump send it no more');

  // Tab A closes (it writes what waits, its lock is let go); tab C opens and keeps the organisations.
  A.fire('pagehide');
  await settle();
  A.session.close();
  chans.closeTab('A');
  locks.release('orgs:' + (await A.engine.me()).did);
  const C = tab('C');
  await C.engine.start({ session: C.session, importer });
  assert.equal(C.engine.writer.held, true, 'tab C keeps them once tab A is closed');
  assert.ok(await until(() => C.session.sent.some((fr) => fr.type === 'dm_fetch')), 'tab C reads the mailbox');
  await settle(300);
  await C.engine.pump();
  await settle();
  assert.deepEqual(notesOf(C, id), [], 'tab C does not send it again');
  assert.equal(C.engine.waiting(orgId), 0, 'nothing of it waits');
  assert.deepEqual(B.session.sent, [], 'and tab B never sent anything');
  const stateWriters = new Set(idb.log.filter(([, op, k]) => op === 'put' && ['body', 'door'].includes(part(k))).map(([tb]) => tb));
  assert.ok(!stateWriters.has('B'), 'only a tab holding the lock ever wrote the state record');
});
