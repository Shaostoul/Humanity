// The Calendar page (web/pages/calendar.html, calendar-app.js) run in a context of its own, on a
// stand-in IndexedDB and a stand-in page, for scripts/tests/calendar-mine-web.test.js (rung 3a) and
// calendar-orgs-web.test.js (rung 3d). Not a test itself (no .test.js): the tests require it.
// HOS_WEB_DIR points it at another copy of web/ (used to see a test red).

'use strict';

const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const seed = (b) => new Uint8Array(32).fill(b);

/** An in-memory IndexedDB with in-line keys, enough for the store; `refuse(key)` fails that read;
 *  `onPut(value)` is called as a write is asked for, before it lands (a test acts in that moment). */
function fakeIdb({ refuse, onPut } = {}) {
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
          createObjectStore: (s, opts) => { const m = new Map(); m.keyPath = opts && opts.keyPath; data.set(s, m); return { createIndex() {} }; },
          transaction: (s) => {
            const tx = {};
            let pending = 0;
            tx.objectStore = () => {
              const store = data.get(s);
              const op = (f, refused) => {
                const r = {};
                pending++;
                later(() => {
                  if (refused) { r.error = new Error('refused'); if (r.onerror) r.onerror(); } else { r.result = f(); if (r.onsuccess) r.onsuccess(); }
                  if (--pending === 0) later(() => { if (tx.oncomplete) tx.oncomplete(); });
                });
                return r;
              };
              return {
                get: (k) => op(() => (store.has(k) ? structuredClone(store.get(k)) : undefined), refuse && refuse(k)),
                put: (v) => { if (onPut) onPut(v); return op(() => { store.set(v[store.keyPath], structuredClone(v)); return v[store.keyPath]; }); },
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

const vm = require('node:vm');

/** One element of the stand-in page: what calendar-app.js reads and writes, no more. */
function element(id) {
  const classes = new Set();
  let text = '';
  const el = {
    id, value: '', innerHTML: '', hidden: id === 'cal-locked' || id === 'cal-problem', disabled: false, style: {}, children: [],
    classList: {
      add: (c) => classes.add(c), remove: (c) => classes.delete(c), contains: (c) => classes.has(c),
      toggle: (c, on) => { if (on === undefined ? !classes.has(c) : on) classes.add(c); else classes.delete(c); },
    },
    insertAdjacentHTML() {}, focus() {}, setAttribute() {}, getAttribute() { return null; },
    appendChild(c) { el.children.push(c); return c; },
    append(...xs) { el.children.push(...xs); },
    // The listeners a script adds, and `dispatch` to fire them as the browser would.
    listeners: {},
    addEventListener(type, fn) { (el.listeners[type] = el.listeners[type] || []).push(fn); },
    dispatch(type) { for (const fn of el.listeners[type] || []) fn({ target: el }); },
  };
  Object.defineProperty(el, 'textContent', { get: () => text, set: (v) => { text = String(v); el.children = []; } });
  return el;
}

/** The Calendar page run in a fresh context on `idb`; `identity` false runs it locked. Rung 3d:
 *  `me` is the identity's public key hex, `engine` the organisation engine the page finds
 *  (window.HosOrgEngine), `hash` the address's fragment (`replaced` records each replaceState).
 *  Rung 3b (scripts/tests/calendar-notes-web.test.js): `identityObject` is what getPqIdentity
 *  gives (a secret key for the notes), `extra` more of the window (getPqDmKeys, createRelaySession,
 *  __testImport), and `pq` runs the real /chat/pq.js first, its `import(` pointed at
 *  window.__testImport. Without them the page has no DM keys and its events stay in the browser. */
async function calendarPage(idb, { identity = true, confirm = true, me = 'ab12cd34', engine = null, hash = '', identityObject = null, extra = {}, pq = false } = {}) {
  const els = new Map();
  const byId = (id) => { if (!els.has(id)) els.set(id, element(id)); return els.get(id); };
  const store = new Map();
  const replaced = [];
  const formFile = fs.readFileSync(path.join(ROOT, 'data', 'calendar', 'event_form.json'), 'utf8');
  const sandbox = {
    console: { info() {}, log() {}, warn() {}, error: console.error },
    setTimeout, clearTimeout, crypto, TextEncoder, TextDecoder, Uint8Array, structuredClone,
    indexedDB: idb,
    document: {
      getElementById: byId, createElement: () => element(null),
      querySelectorAll: () => [], querySelector: () => null, addEventListener() {}, visibilityState: 'visible',
    },
    localStorage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
    fetch: async (url) => (url === '/data/calendar/event_form.json'
      ? { ok: true, json: async () => JSON.parse(formFile) }
      : { ok: false, status: 404 }),
    i18n: { t: (k) => k, tn: (k, n) => `${k}:${n}`, getLanguage: () => 'en', hint: (el, k) => { el.setAttribute('data-i18n-tip', k); return el; } },
    hosOn: { attr: () => '' }, hosArg: (v) => JSON.stringify(v), hosNum: (n) => String(n),
    holdConfirm: async () => confirm,
    getPqIdentity: async () => (identity ? (identityObject || { dilithiumPublicHex: me }) : null),
    getPqRecoverySeed: async () => (identity ? seed(9) : null),
    location: { hash, pathname: '/calendar', host: 'localhost', protocol: 'https:' },
    btoa, atob, setImmediate,
    history: { replaceState: (_s, _t, url) => replaced.push(url) },
    HosOrgEngine: engine || undefined,
    ...extra,
  };
  sandbox.window = sandbox;
  const ctx = vm.createContext(sandbox);
  // As calendar.html loads them (calendar-remind.js, rung 3f, before calendar-mine.js; strict-json.js
  // its strict reader; mine-tasks.js, rung 3b, the notes' packing, sealing and opening).
  if (pq) vm.runInContext(fs.readFileSync(path.join(WEB, 'chat', 'pq.js'), 'utf8').replace(/\bimport\(/g, '__testImport('), ctx, { filename: 'chat/pq.js' });
  for (const f of ['shared/strict-json.js', 'shared/calendar-event.js', 'shared/calendar-remind.js', 'shared/calendar-mine.js', 'shared/calendar-orgs.js', 'shared/mine-tasks.js', 'pages/calendar-app.js']) {
    vm.runInContext(fs.readFileSync(path.join(WEB, f), 'utf8'), ctx, { filename: f });
  }
  const run = (code) => vm.runInContext(code, ctx);
  for (let i = 0; i < 200 && run('mineState') === 'opening'; i++) await new Promise((r) => setTimeout(r, 5));
  return { run, el: byId, sandbox, replaced };
}

/** Wait for the page's save (a few turns of the IndexedDB stand-in). */
const settle = () => new Promise((r) => setTimeout(r, 60));

/** Fill the open form as a person would. */
function fill(page, fields) {
  for (const [id, v] of Object.entries(fields)) page.el(id).value = v;
}

module.exports = { ROOT, WEB, seed, fakeIdb, element, calendarPage, settle, fill };
