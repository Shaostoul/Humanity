// Tabs of one browser for the website's organisation engine (web/shared/org-engine.js), shared by
// scripts/tests/org-engine-web.test.js (rung 3w) and calendar-orgs-web.test.js (rung 3d): one
// IndexedDB, one Web Locks lock with one holder at a time, one BroadcastChannel, a relay session per
// tab, people made from seeds, and an organisation's log signed as a member's app signs it.
// Not a test itself (no .test.js): the tests require it.

const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
// The engine from HOS_WEB_DIR's copy of web/ when it is set (used to see a test red), its modules
// from this checkout.
const ENGINE = fs.readFileSync(path.join(process.env.HOS_WEB_DIR || path.join(REPO, 'web'), 'shared', 'org-engine.js'), 'utf8');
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
    waiting: () => waiting.length,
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

/** An organisation's log, signed as members' apps sign it: `found(by, name)` starts one, `signAs(by,
 *  act, at)` adds an entry against the fold so far (its id). `subs` is the log. */
async function orgLog(x, by, name, at) {
  const roles = x.org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8'))).roles;
  const f = await x.org.buildFounding({ name, about: '', directory: 'members', roles }, { authorPublicKey: by.pub, sign: by.sign, blake3: x.blake3, createdAt: at });
  const orgId = f.objectId;
  const subs = [f.submission];
  const signAs = async (signer, act, when) => {
    const st = (await x.org.foldInvitation(orgId, subs, Date.now(), { blake3: x.blake3, pqVerify: async (p, m, s) => !!x.noble.ml_dsa65.verify(s, m, p) })).state;
    const e = await x.org.buildEntry(orgId, act, { authorPublicKey: signer.pub, sign: signer.sign, blake3: x.blake3, createdAt: when, prev: st.heads });
    subs.push(e.submission);
    return e.objectId;
  };
  return { orgId, subs, signAs };
}

/** The notes a tab's session sent that carry entry `id`: [recipient]. Sealing is stood in for by
 *  base64 (the tabs' `pqDmSeal`). */
function notesOf(x, session, id) {
  return session.sent.filter((fr) => fr.type === 'dm_put').filter((fr) => {
    const inner = JSON.parse(Buffer.from(JSON.parse(fr.content).ct_b64, 'base64').toString('utf8'));
    const note = x.mail.parseNote(inner.text);
    return note && note.objects.some((s) => x.org.objectIdOf(s, x.blake3) === id);
  }).map((fr) => fr.to);
}

module.exports = { REPO, ENGINE, hex, importer, deps, who, loadEngine, KR, sharedIdb, sharedLocks, sharedChannels, relaySession, until, settle, orgLog, notesOf };
