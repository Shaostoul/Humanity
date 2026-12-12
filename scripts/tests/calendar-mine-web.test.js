// My own events kept in this browser (docs/design/organisations.md section 8c.6, rung 3a, 2026-12-10).
//
// Run: node --test scripts/tests/calendar-mine-web.test.js   (in `just rig-tests`)
//
// web/shared/calendar-mine.js is the website's twin of src/gui/calendar_mine.rs: my events, live
// and deleted, sealed in one record of the Tasks store (IndexedDB `humanity_dms`, store `meta`).
// This proves:
//  1. The sealed text is the desktop's, byte for byte: the fixture's records seal as its `body`
//     (scripts/tests/fixtures/calendar-event-v1.json; calendar_mine_tests.rs holds the desktop to it).
//  2. An event survives the page opening again, and the stored bytes hold no word of it nor the
//     identity.
//  3. A record that does not open (another seed's, or damaged) is copied aside whole and never
//     written over; a read the browser refused keeps the page from saving at all.
//  4. Changes: stamped after what they change, a deleted event stays deleted, two open tabs lose
//     nothing of each other's (each save takes in what won in the record first).
//  5. The key: HKDF-SHA-256 of the seed, info `hum/calendar-mine-web/v1`, the label the
//     cryptography table names.
//  6. The Calendar page (web/pages/calendar.html, calendar-app.js) on that store: locked, it says my
//     events open with the identity and adds nothing; open, an event is added from the form (Place,
//     Repeat until and Remind me included), comes back when the page opens again, is edited from
//     its chip and deleted after the hold-to-confirm; the new controls carry hints; the old
//     localStorage store is read nowhere on the page or in Settings.
// HOS_WEB_DIR points it at another copy of web/ (used to see it red).
//
// Red first, 2026-12-10, each by a deliberate break of a scratch copy of calendar-mine.js or
// calendar-app.js (through HOS_WEB_DIR), the real file untouched: written at each test.

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const M = require(path.join(WEB, 'shared', 'calendar-mine.js'));
const F = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'calendar-event-v1.json'), 'utf8'));

/** An in-memory IndexedDB with in-line keys, enough for the store; `refuse(key)` fails that read. */
function fakeIdb({ refuse } = {}) {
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
                put: (v) => op(() => { store.set(v[store.keyPath], structuredClone(v)); return v[store.keyPath]; }),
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

const seed = (b) => new Uint8Array(32).fill(b);
const meta = (idb) => idb.dbs.get('humanity_dms').get('meta');

async function opened(idb, seedByte, me = 'ab12cd34') {
  const s = await M.openStore(me, await M.keyFromSeed(seed(seedByte)), idb);
  await s.load();
  return s;
}

async function plainOf(idb, seedByte) {
  const [row] = [...meta(idb).values()].filter((r) => !r.kept_from);
  const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: new Uint8Array(row.iv) }, await M.keyFromSeed(seed(seedByte)), new Uint8Array(row.ct));
  return new TextDecoder().decode(plain);
}

const event = (id, title, extra) => Object.assign({ id: id.repeat(32), title, day: '2026-06-21' }, extra || {});

/** Seen red with the body written events first ({events, v}): the body differed. */
test('the sealed text is the desktop\'s: the fixture\'s records seal as its body', async () => {
  assert.equal(M.bodyText(F.records), F.body);
  const idb = fakeIdb();
  const s = await opened(idb, 7);
  assert.equal(s.apply(F.records), true);
  assert.equal(await s.save(), true);
  assert.equal(await plainOf(idb, 7), F.body, 'the plain text inside the sealed record, byte for byte');
  assert.deepEqual(M.recordsOf(JSON.parse(F.body)), F.records, 'and it reads back whole');
  assert.equal(M.recordsOf({ v: 2, events: [] }), null, 'another version is not a body');
});

/** Seen red with load() ignoring what it read: the reopened page held nothing. */
test('an event survives the page opening again, and nothing of it is stored in plain sight', async () => {
  const idb = fakeIdb();
  const a = await opened(idb, 7);
  assert.equal(a.problem(), null);
  assert.equal(a.saveEvent(event('a', 'Harvest lettuce', { place: 'Tower B', remind: 60 }), 1000), true);
  assert.equal(await a.save(), true);
  const raw = JSON.stringify([...meta(idb).entries()].map(([k, r]) => [k, { ...r, iv: Array.from(r.iv), ct: Array.from(r.ct) }]));
  assert.ok(!/Harvest|Tower|ab12cd34/.test(raw), 'encrypted, and the record is not named by the identity');
  const b = await opened(idb, 7);
  assert.deepEqual(b.events(), [{ id: 'a'.repeat(32), title: 'Harvest lettuce', day: '2026-06-21', place: 'Tower B', remind: 60, updated_at: 1000 }]);
  const other = await opened(idb, 7, 'ef56');
  assert.deepEqual(other.events(), [], 'another identity has its own record');
});

/** Seen red with a record that does not open taken as an empty start (keepAside skipped): no
 * problem said, and the next save wrote over the other seed's record. */
test('a record that does not open is copied aside whole and never written over', async () => {
  const idb = fakeIdb();
  const mine = await opened(idb, 1);
  mine.saveEvent(event('a', 'Mine'), 5);
  await mine.save();
  const [scope] = [...meta(idb).keys()];
  const before = structuredClone(meta(idb).get(scope));
  const other = await opened(idb, 2);
  const p = other.problem();
  assert.equal(p && p.kind, 'kept');
  assert.deepEqual(Array.from(meta(idb).get(p.key).ct), Array.from(before.ct), 'kept as it was');
  assert.equal(meta(idb).has(scope), false, 'nothing left where a save would write over it');
  assert.deepEqual(other.events(), [], 'the list starts empty');
  other.saveEvent(event('b', 'New start'), 6);
  assert.equal(await other.save(), true);
  assert.deepEqual(Array.from(meta(idb).get(p.key).ct), Array.from(before.ct), 'the copy is untouched by the next save');
});

/** Seen red with a refused read taken as an empty start: the save wrote over the record. */
test('a read the browser refused keeps the page from saving at all', async () => {
  const idb = fakeIdb();
  const mine = await opened(idb, 1);
  mine.saveEvent(event('a', 'Mine'), 5);
  await mine.save();
  const [scope] = [...meta(idb).keys()];
  const before = structuredClone(meta(idb).get(scope));
  // The same database, with every read of the record refused.
  const blocked = fakeIdb({ refuse: (k) => k === scope });
  blocked.dbs.set('humanity_dms', idb.dbs.get('humanity_dms'));
  const s = await opened(blocked, 1);
  assert.equal(s.problem() && s.problem().kind, 'unreadable');
  s.saveEvent(event('b', 'Typed anyway'), 6);
  assert.equal(await s.save(), false, 'nothing written');
  assert.deepEqual(Array.from(meta(idb).get(scope).ct), Array.from(before.ct), 'the record is as it was');
});

/** Seen red with remove() deleting the record outright (no marker): no deletion's time, and the
 * other tab's save brought the event back. */
test('changes are stamped, a deletion holds, and two open tabs lose nothing', async () => {
  const idb = fakeIdb();
  const a = await opened(idb, 3);
  const b = await opened(idb, 3);
  const id = 'a'.repeat(32);
  assert.equal(a.saveEvent(event('a', 'Seeds'), 100), true);
  assert.equal(a.saveEvent(event('a', 'Seeds and soil'), 50), true, 'a slow clock');
  assert.equal(a.get(id).updated_at, 101, 'stamped just after what it changed');
  assert.equal(a.saveEvent(event('a', 'x'.repeat(121)), 200), false, 'a title too long is refused');
  assert.equal(a.get(id).title, 'Seeds and soil', 'nothing changed');
  assert.equal(await a.save(), true);
  b.saveEvent(event('b', 'Volunteer'), 150);
  assert.equal(await b.save(), true);
  assert.deepEqual(b.events().map((e) => e.title).sort(), ['Seeds and soil', 'Volunteer'], 'B took in what A wrote');
  assert.equal(a.remove(id, 10), true);
  assert.equal(a.records[0].updated_at, 102, 'the deletion is stamped after the version it deletes');
  assert.equal(await a.save(), true);
  // B still holds Seeds unchanged and saves something else: Seeds stays deleted.
  b.saveEvent(event('c', 'Market'), 300);
  assert.equal(await b.save(), true);
  const c = await opened(idb, 3);
  assert.deepEqual(c.events().map((e) => e.title).sort(), ['Market', 'Volunteer']);
  assert.equal(c.saveEvent(event('a', 'Back?'), 400), false, 'a deleted event is not brought back by an edit');
});

/** Seen red with the label changed to v2. */
test('the key is HKDF-SHA-256 of the seed under the label the cryptography table names', async () => {
  assert.equal(M.KEY_INFO, 'hum/calendar-mine-web/v1');
  const table = fs.readFileSync(path.join(ROOT, 'docs', 'reference', 'cryptography.md'), 'utf8');
  assert.ok(table.includes('hum/calendar-mine-web/v1') && table.includes('hum/calendar-mine/v1'), 'both labels are in docs/reference/cryptography.md');
  const src = fs.readFileSync(path.join(WEB, 'shared', 'calendar-mine.js'), 'utf8');
  assert.match(src, /`\$\{me\}\\ncalendar-mine`/, 'the record is scoped by SHA-256 of <identity>\\ncalendar-mine');
  assert.match(src, /idb\.open\('humanity_dms', 1\)/, 'in the Tasks store');
  const rs = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'calendar_mine.rs'), 'utf8');
  assert.ok(rs.includes('const FILE_KEY_DOMAIN: &str = "hum/calendar-mine/v1";'), 'the desktop\'s label');
});

// ── The Calendar page on the store ──────────────────────────────────────────────────────────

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
  };
  Object.defineProperty(el, 'textContent', { get: () => text, set: (v) => { text = String(v); el.children = []; } });
  return el;
}

/** The Calendar page run in a fresh context on `idb`; `identity` false runs it locked. */
async function calendarPage(idb, { identity = true, confirm = true } = {}) {
  const els = new Map();
  const byId = (id) => { if (!els.has(id)) els.set(id, element(id)); return els.get(id); };
  const store = new Map();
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
    i18n: { t: (k) => k, tn: (k, n) => `${k}:${n}`, getLanguage: () => 'en' },
    hosOn: { attr: () => '' }, hosArg: (v) => JSON.stringify(v), hosNum: (n) => String(n),
    holdConfirm: async () => confirm,
    getPqIdentity: async () => (identity ? { dilithiumPublicHex: 'ab12cd34' } : null),
    getPqRecoverySeed: async () => (identity ? seed(9) : null),
  };
  sandbox.window = sandbox;
  const ctx = vm.createContext(sandbox);
  for (const f of ['shared/calendar-event.js', 'shared/calendar-mine.js', 'pages/calendar-app.js']) {
    vm.runInContext(fs.readFileSync(path.join(WEB, f), 'utf8'), ctx, { filename: f });
  }
  const run = (code) => vm.runInContext(code, ctx);
  for (let i = 0; i < 200 && run('mineState') === 'opening'; i++) await new Promise((r) => setTimeout(r, 5));
  return { run, el: byId, sandbox };
}

/** Wait for the page's save (a few turns of the IndexedDB stand-in). */
const settle = () => new Promise((r) => setTimeout(r, 60));

/** Fill the open form as a person would. */
function fill(page, fields) {
  for (const [id, v] of Object.entries(fields)) page.el(id).value = v;
}

/** Seen red with openMine() setting the state but never showing the `#cal-locked` notice or turning
 * Add Event off. */
test('locked, the Calendar says my events open with the identity and adds nothing', async () => {
  const page = await calendarPage(fakeIdb(), { identity: false });
  assert.equal(page.run('mineState'), 'locked');
  assert.equal(page.el('cal-locked').hidden, false, 'the notice shows');
  assert.equal(page.el('add-event-btn').disabled, true, 'Add Event is off');
  page.run("openAddEvent('2026-06-21')");
  assert.equal(page.el('ev-backdrop').classList.contains('open'), false, 'no form opens');
});

/** Seen red with saveEvent() dropping the Place and Remind me fields (the record held neither),
 * and with the time read as UTC (Date.UTC): the start was the zone's offset off. */
test('an event is added from the form and comes back when the page opens again', async () => {
  const idb = fakeIdb();
  const page = await calendarPage(idb);
  assert.equal(page.run('mineState'), 'open');
  assert.equal(page.el('cal-locked').hidden, true);
  page.run("openAddEvent('2026-06-21')");
  assert.ok(page.el('ev-backdrop').classList.contains('open'));
  assert.deepEqual(page.el('ef-remind').children.map((o) => o.value), ['', '0', '10', '30', '60', '1440', '10080'], 'No reminder, then the form file\'s choices');
  page.run('saveEvent()');
  assert.equal(page.el('ef-error').textContent, 'calendar.bad_title', 'a form without a title says what to fix');
  assert.equal(page.run('store.events().length'), 0);
  fill(page, {
    'ef-title': 'Harvest lettuce', 'ef-place': 'Tower B', 'ef-notes': 'Bring the crates', 'ef-allday': '0',
    'ef-start': '09:00', 'ef-end': '10:30', 'ef-recur': 'weekly', 'ef-recur-until': '2026-07-31', 'ef-remind': '60',
  });
  page.run('saveEvent()');
  await settle();
  const [e] = JSON.parse(page.run('JSON.stringify(store.events())'));
  assert.equal(e.title, 'Harvest lettuce');
  assert.equal(e.place, 'Tower B');
  assert.equal(e.details, 'Bring the crates');
  assert.equal(e.at, new Date(2026, 5, 21, 9, 0).getTime(), 'the start on this browser\'s clock');
  assert.equal(e.until, new Date(2026, 5, 21, 10, 30).getTime());
  assert.equal(e.repeat, 'weekly');
  assert.equal(e.repeat_until, '2026-07-31');
  assert.equal(e.remind, 60);
  assert.equal(e.color, JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'calendar', 'event_form.json'), 'utf8')).default_color);
  assert.equal(page.el('ev-backdrop').classList.contains('open'), false, 'the form closes');
  assert.equal(page.run("eventsOn('2026-06-28').filter((v) => !v._quest).length"), 1, 'the repeat shows a week later');
  assert.equal(page.run("eventsOn('2026-08-02').filter((v) => !v._quest).length"), 0, 'and not after it stops');
  const again = await calendarPage(idb);
  assert.deepEqual(JSON.parse(again.run('JSON.stringify(store.events())')), [e], 'the same event after the page opens again');
});

/** Seen red with openEditEvent() leaving the form empty (it filled only the title), and with
 * deleteEvent() not removing (the event stayed after the hold). */
test('an event is edited from its chip, then deleted after the hold', async () => {
  const idb = fakeIdb();
  const page = await calendarPage(idb);
  page.run("openAddEvent('2026-06-21')");
  fill(page, { 'ef-title': 'Seed swap', 'ef-place': 'Hall', 'ef-allday': '0', 'ef-start': '18:00', 'ef-end': '19:00', 'ef-recur': 'monthly', 'ef-remind': '1440' });
  page.run('saveEvent()');
  await settle();
  const id = page.run('store.events()[0].id');
  const first = page.run('store.events()[0].updated_at');
  page.run('closeModal()');
  // A fresh form: what the edit shows comes from the record, not from what was typed before.
  for (const f of ['ef-title', 'ef-date', 'ef-allday', 'ef-start', 'ef-end', 'ef-place', 'ef-recur', 'ef-remind']) page.el(f).value = '';
  page.run(`openEditEvent(${JSON.stringify(id)})`);
  assert.equal(page.el('ef-title').value, 'Seed swap');
  assert.equal(page.el('ef-date').value, '2026-06-21');
  assert.equal(page.el('ef-allday').value, '0');
  assert.equal(page.el('ef-start').value, '18:00');
  assert.equal(page.el('ef-end').value, '19:00');
  assert.equal(page.el('ef-place').value, 'Hall');
  assert.equal(page.el('ef-recur').value, 'monthly');
  assert.equal(page.el('ef-remind').value, '1440');
  assert.equal(page.el('ev-delete-btn').style.display, '', 'Delete shows when editing');
  fill(page, { 'ef-title': 'Seed and plant swap', 'ef-allday': '1' });
  page.run('saveEvent()');
  await settle();
  const edited = JSON.parse(page.run('JSON.stringify(store.events())'));
  assert.equal(edited.length, 1, 'the same event, not a second one');
  assert.equal(edited[0].id, id);
  assert.equal(edited[0].title, 'Seed and plant swap');
  assert.equal(edited[0].day, '2026-06-21', 'now all day');
  assert.equal(edited[0].at, undefined);
  assert.equal(edited[0].place, 'Hall', 'what was not changed stays');
  assert.ok(edited[0].updated_at > first, 'stamped after the version it changes');
  page.run(`openEditEvent(${JSON.stringify(id)})`);
  await page.run('deleteEvent()');
  await settle();
  assert.equal(page.run('store.events().length'), 0, 'gone');
  assert.equal(page.run('store.records[0].deleted'), true, 'a deletion is kept, so another tab cannot bring it back');
  const again = await calendarPage(idb);
  assert.equal(again.run('store.events().length'), 0, 'and still gone after the page opens again');
});

/** Seen red with deleteEvent() skipping holdConfirm: the event went without the hold. */
test('the hold not finished, nothing is deleted', async () => {
  const page = await calendarPage(fakeIdb(), { confirm: false });
  page.run("openAddEvent('2026-06-21')");
  fill(page, { 'ef-title': 'Market' });
  page.run('saveEvent()');
  await settle();
  page.run(`openEditEvent(${JSON.stringify(page.run('store.events()[0].id'))})`);
  await page.run('deleteEvent()');
  assert.equal(page.run('store.events().length'), 1);
});

/** Seen red with the Place field's hint removed, and with the store's script tag removed. */
test('the page\'s markup: the new controls carry hints, the scripts load in order, the old store is read nowhere', () => {
  const html = fs.readFileSync(path.join(WEB, 'pages', 'calendar.html'), 'utf8');
  for (const [id, hint] of [['ef-place', 'calendar.place_hint'], ['ef-recur-until', 'calendar.repeat_until_hint'], ['ef-remind', 'calendar.remind_hint']]) {
    assert.match(html, new RegExp(`id="${id}"[^>]*data-i18n-tip="${hint}"`), `${id} carries its hint`);
  }
  assert.match(html, /id="cal-locked"[^>]*hidden[^>]*data-i18n="calendar\.locked_web"/, 'the locked notice, hidden until needed');
  const order = ['/chat/pq.js?v=', '/shared/pq-relay-auth.js?v=', '/shared/calendar-event.js?v=', '/shared/calendar-mine.js?v=', '/pages/calendar-app.js?v='].map((s) => html.indexOf(s));
  assert.ok(order.every((i) => i > 0), 'every script is loaded, versioned');
  assert.deepEqual([...order].sort((a, b) => a - b), order, 'in that order');
  for (const f of ['pages/calendar-app.js', 'pages/calendar.html', 'pages/settings-app.js', 'pages/settings.html']) {
    assert.ok(!fs.readFileSync(path.join(WEB, f), 'utf8').includes('hos_calendar_v1'), `${f} no longer reads or lists hos_calendar_v1`);
  }
});
