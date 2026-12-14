// ── calendar-mine.js ──────────────────────────────────────────────────────
// My own events on the Calendar (docs/design/organisations.md section 8c.6,
// rung 3a, 2026-12-10): the website's twin of the desktop app's
// src/gui/calendar_mine.rs. The record and its rules are calendar-event.js
// (window.HosCalendarEvent), the twin of humanity_protocol::calendar.
//
// - Kept in this browser only, never sent: a record in the Tasks store
//   (IndexedDB `humanity_dms`, its `meta` object store, as web/shared/
//   mine-tasks.js and web/chat/chat-dm-store.js open it) whose scope is SHA-256
//   of `<identity>\ncalendar-mine`, its body AES-256-GCM (a fresh random 96-bit
//   IV per save) under HKDF-SHA-256 of the seed, empty salt, info
//   `hum/calendar-mine-web/v1` (keyFromSeed below; docs/reference/
//   cryptography.md, "My own events"). Inside, `{"v":1,"events":[...]}`, the
//   desktop's text byte for byte (scripts/tests/fixtures/calendar-event-v1.json).
//   Until this rung the events lived in localStorage `hos_calendar_v1` in plain
//   sight; that is no longer read (no migration before v1.0).
// - Live events and deletions both kept, each with its updated_at, so two open
//   pages merge by the record's own rule (calendar-event.js wins): save() reads
//   the record again and takes in whatever won there before it writes.
// - A RECORD THAT DOES NOT OPEN IS NEVER WRITTEN OVER: it is copied, as it is,
//   to `<scope>:unreadable-<unix seconds>` and removed from its place in ONE
//   transaction, and the list starts empty; a read or copy the browser refused
//   keeps the page from saving at all. problem() says which: null,
//   {kind: 'kept', key} or {kind: 'unreadable'}.
// - WHICH CALENDARS SHOW (rung 3d, 2026-12-10): the ticks above the month
//   (Mine, then each organisation I belong to) are kept in the same sealed
//   text as `"hidden"`, the calendars ticked off, left out while none is
//   (so the fixture's body is unchanged); sealed because organisations' ids
//   would tell anyone reading the browser's storage which ones I belong to. A
//   page takes in another page's ticks unless it changed its own since it last
//   saved.
// - REMINDERS (rung 3f, 2026-12-14): two more lists in the same sealed text,
//   each left out while empty, written after the ticks: `"org_remind"`, the
//   reminder chosen in this browser for each organisation's event, and
//   `"rang"`, the occurrences whose reminder rang here (the chat tab,
//   web/chat/chat-reminders.js), so each rings once. Read strictly by
//   calendar-remind.js, the twin of humanity_protocol::calendar_remind. A page
//   takes in another page's choices unless it changed its own since it last
//   saved (as the ticks); what rang is the union of both. Not a cache: what
//   this browser did and what the person chose.
//
// A classic script in the browser (its names land on window.HosCalendarMine),
// a CommonJS module under Node (scripts/tests/calendar-mine-web.test.js).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const node = typeof module === 'object' && module && module.exports;
  const C = node ? require('./calendar-event.js') : root.HosCalendarEvent;
  const R = node ? require('./calendar-remind.js') : root.HosCalendarRemind;
  const VERSION = 1;
  const KEY_INFO = 'hum/calendar-mine-web/v1';
  // My own calendar among the ticks (an organisation's is its id: 64 lowercase hex).
  const MINE = 'mine';
  const HIDDEN_MAX = 1000;
  const isCalendarId = (id) => id === MINE || (typeof id === 'string' && /^[0-9a-f]{64}$/.test(id));

  function hex(u8) {
    return Array.from(u8, (b) => b.toString(16).padStart(2, '0')).join('');
  }

  /** The body as sealed: the desktop's text for these records, the calendars ticked off, the
   * organisations' events' reminder choices and what rang (the last two from calendar-remind.js). */
  function bodyText(records, hidden, orgRemind, rang) {
    const body = { v: VERSION, events: records.map((r) => C.normalize(r) || r) };
    if (hidden && hidden.length) body.hidden = hidden;
    if (orgRemind && orgRemind.length) body.org_remind = orgRemind.map((c) => ({ cal: c.cal, event: c.event, remind: c.remind }));
    if (rang && rang.length) body.rang = rang.map((r) => ({ cal: r.cal, event: r.event, n: r.n, start: r.start }));
    return JSON.stringify(body);
  }

  /** The calendars a body has ticked off, kept to the rules, sorted (as the desktop keeps them). */
  function hiddenOf(b) {
    const h = b && Array.isArray(b.hidden) ? b.hidden.filter(isCalendarId) : [];
    return [...new Set(h)].sort().slice(0, HIDDEN_MAX);
  }

  /** The records a body holds, each that keeps the rules; null when it is not a body of this version. */
  function recordsOf(b) {
    if (!b || typeof b !== 'object' || b.v !== VERSION) return null;
    if (b.events === undefined) return [];
    if (!Array.isArray(b.events)) return null;
    return b.events.map(C.normalize).filter(Boolean);
  }

  /** The key my events are kept under: AES-256-GCM, non-extractable, from the 32-byte seed. */
  async function keyFromSeed(seed) {
    const base = await root.crypto.subtle.importKey('raw', seed, 'HKDF', false, ['deriveKey']);
    return root.crypto.subtle.deriveKey(
      { name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(0), info: new TextEncoder().encode(KEY_INFO) },
      base, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  }

  // ── The list, as the desktop's Keep holds it ─────────────────────────────

  /**
   * A list of records (live events and deletions) with the desktop's changes:
   * saveEvent, remove, apply. Each change made here is stamped with now, or just
   * after the version it changes.
   */
  function list(records) {
    const l = {
      records: (records || []).map(C.normalize).filter(Boolean),
      hidden: [],
      // Ticks changed here since the last save (a read then keeps them rather than the record's).
      hiddenChanged: false,
      // Rung 3f: the reminder chosen here for each organisation's event, and what rang here.
      orgRemind: [],
      orgRemindChanged: false,
      rang: [],
      /** The reminder kept for an organisation's event: minutes, null (none), or undefined (none
       * kept: the default applies). */
      orgRemindOf(cal, event) { return R.choiceOf(l.orgRemind, cal, event); },
      /** Keep `minutes` (or null: no reminder) for an organisation's event. False when nothing changed. */
      setOrgRemind(cal, event, minutes) {
        const next = R.setChoice(l.orgRemind, cal, event, minutes);
        if (!next) return false;
        l.orgRemind = next;
        l.orgRemindChanged = true;
        return true;
      },
      /** Has this occurrence (calendar-remind.js rangOf) rung in this browser? */
      hasRung(r) { return R.hasRung(l.rang, r); },
      /** This occurrence's reminder rang: remembered, so it never rings again. */
      noteRang(r) { if (!R.hasRung(l.rang, r)) l.rang = [...l.rang, r]; },
      /** Forget what rang more than a day before `now`. True when anything went. */
      forgetOldRang(now) {
        const next = R.prune(l.rang, now);
        const changed = next.length !== l.rang.length;
        l.rang = next;
        return changed;
      },
      events() { return l.records.filter((r) => !r.deleted); },
      /** Whether the calendar `id` (MINE or an organisation's) is ticked to show. */
      shows(id) { return !l.hidden.includes(id); },
      /** Tick the calendar `id` on or off. */
      setShown(id, on) {
        const has = l.hidden.includes(id);
        if (on && has) l.hidden = l.hidden.filter((h) => h !== id);
        else if (!on && !has && isCalendarId(id) && l.hidden.length < HIDDEN_MAX) l.hidden = [...l.hidden, id].sort();
        else return;
        l.hiddenChanged = true;
      },
      get(id) { return l.events().find((e) => e.id === id) || null; },
      stamp(id, now) {
        const held = l.records.find((r) => r.id === id);
        return Math.max(now, (held ? held.updated_at || 0 : 0) + 1);
      },
      put(record) {
        const i = l.records.findIndex((r) => r.id === record.id);
        if (i >= 0) l.records[i] = record; else l.records.push(record);
      },
      /** Keep a new or changed event made here at `now` (ms): true, or false when it breaks a rule
       * (or its id was deleted), nothing changed. */
      saveEvent(event, now) {
        if (l.records.some((r) => r.id === event.id && r.deleted)) return false;
        const kept = C.normalize(Object.assign({}, event, { deleted: false, updated_at: l.stamp(event.id, now) }));
        if (!kept) return false;
        l.put(kept);
        return true;
      },
      /** Delete the live event `id` at `now`: a deletion marker takes its place. */
      remove(id, now) {
        if (!l.get(id)) return false;
        l.put(C.gone(id, l.stamp(id, now)));
        return true;
      },
      /** Take in records from elsewhere: each replaces what is held when it wins. True when anything changed. */
      apply(records2) {
        let changed = false;
        for (const r of records2.map(C.normalize).filter(Boolean)) {
          const held = l.records.find((h) => h.id === r.id);
          if (!held || C.wins(r, held)) { l.put(r); changed = true; }
        }
        return changed;
      },
    };
    return l;
  }

  // ── The browser half: the encrypted record ───────────────────────────────

  function idbReq(req) {
    return new Promise((resolve, reject) => {
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  /** A transaction's end: resolves when it COMMITTED, rejects when it failed or was rolled back. */
  function txDone(tx) {
    return new Promise((resolve, reject) => {
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error || new Error('the browser refused the write'));
      tx.onabort = () => reject(tx.error || new Error('the browser rolled the write back'));
    });
  }

  /** The chat's own database, opened exactly as web/chat/chat-dm-store.js opens it. */
  function openDb(idb) {
    return new Promise((resolve, reject) => {
      const req = idb.open('humanity_dms', 1);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (!db.objectStoreNames.contains('msgs')) {
          const msgs = db.createObjectStore('msgs', { keyPath: 'k' });
          msgs.createIndex('scope', 'scope', { unique: false });
        }
        if (!db.objectStoreNames.contains('meta')) db.createObjectStore('meta', { keyPath: 'scope' });
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  /**
   * My events' encrypted record for identity `me`: a list (above) plus load(), refresh(), save(),
   * problem(), failed(). `key` is the AES-GCM CryptoKey (keyFromSeed). save() reads the record
   * again and takes in whatever won there before it writes, so two open pages lose nothing, and
   * resolves true when the write committed; refresh() takes in what other pages wrote.
   */
  async function openStore(me, key, idb) {
    const digest = await root.crypto.subtle.digest('SHA-256', new TextEncoder().encode(`${me}\ncalendar-mine`));
    const scope = hex(new Uint8Array(digest));
    const db = await openDb(idb);
    const meta = (mode) => db.transaction('meta', mode).objectStore('meta');
    let problem = null;
    let failed = null;
    let saving = Promise.resolve(true);

    // The record as it is: {state: 'none'}, {state: 'ok', records}, {state: 'damaged', row} or {state: 'error'}.
    const read = async () => {
      let row;
      try { row = await idbReq(meta('readonly').get(scope)); } catch { return { state: 'error' }; }
      if (row === undefined || row === null) return { state: 'none' };
      try {
        const plain = await root.crypto.subtle.decrypt({ name: 'AES-GCM', iv: new Uint8Array(row.iv) }, key, new Uint8Array(row.ct));
        const body = JSON.parse(new TextDecoder().decode(plain));
        const records = recordsOf(body);
        if (records) return { state: 'ok', records, hidden: hiddenOf(body), orgRemind: R.readChoices(body.org_remind), rang: R.readRang(body.rang) };
      } catch { /* damaged, below */ }
      return { state: 'damaged', row };
    };
    // Copy a record that does not open aside and clear its place, in one transaction. False when refused.
    const keepAside = async (row) => {
      try {
        const name = `${scope}:unreadable-${Math.floor(Date.now() / 1000)}`;
        let k = name;
        for (let n = 1; await idbReq(meta('readonly').get(k)); n++) k = `${name}-${n}`;
        const tx = db.transaction('meta', 'readwrite');
        const done = txDone(tx);
        tx.objectStore('meta').put(Object.assign({}, row, { scope: k, kept_from: scope, kept_at: Date.now() }));
        tx.objectStore('meta').delete(scope);
        await done;
        problem = { kind: 'kept', key: k };
        return true;
      } catch {
        problem = { kind: 'unreadable' };
        return false;
      }
    };
    // What a read found, taken into the list: false when nothing may be written.
    const take = async (r) => {
      if (r.state === 'error') { problem = { kind: 'unreadable' }; return false; }
      if (r.state === 'damaged') return keepAside(r.row);
      if (r.state === 'ok') {
        store.apply(r.records);
        if (!store.hiddenChanged) store.hidden = r.hidden;
        if (!store.orgRemindChanged) store.orgRemind = r.orgRemind;
        store.rang = R.union(r.rang, store.rang);
      }
      return true;
    };

    const store = Object.assign(list([]), {
      problem: () => problem,
      failed: () => failed,
      async load() { await take(await read()); },
      refresh() {
        // In the save queue, so it never runs between a save's read and its write.
        saving = saving.then(async () => {
          if (problem && problem.kind === 'unreadable') return false;
          return take(await read());
        });
        return saving;
      },
      save() {
        // Each save waits for the one before, and one that fails never stops the next.
        saving = saving.then(async () => {
          if (problem && problem.kind === 'unreadable') return false;
          try {
            if (!await take(await read())) throw new Error('the browser would not read your events back first');
            const iv = root.crypto.getRandomValues(new Uint8Array(12));
            const plain = new TextEncoder().encode(bodyText(store.records, store.hidden, store.orgRemind, store.rang));
            const ct = new Uint8Array(await root.crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, plain));
            const tx = db.transaction('meta', 'readwrite');
            const done = txDone(tx);
            tx.objectStore('meta').put({ scope, v: VERSION, iv, ct });
            await done;
            failed = null;
            store.hiddenChanged = false;
            store.orgRemindChanged = false;
            return true;
          } catch (e) {
            failed = String((e && e.message) || e);
            console.warn('[calendar] my events were not saved:', failed);
            return false;
          }
        });
        return saving;
      },
    });
    return store;
  }

  const api = { VERSION, KEY_INFO, MINE, isCalendarId, bodyText, recordsOf, hiddenOf, keyFromSeed, list, openStore };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosCalendarMine = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
