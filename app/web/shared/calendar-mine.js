// ── calendar-mine.js ──────────────────────────────────────────────────────
// My own events on the Calendar (docs/design/organisations.md section 8c.6,
// rung 3a, 2026-12-10): the website's twin of the desktop app's
// src/gui/calendar_mine.rs. The record and its rules are calendar-event.js
// (window.HosCalendarEvent), the twin of humanity_protocol::calendar.
//
// - Kept in this browser in a record in the Tasks store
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
// - BETWEEN MY OWN DEVICES (rung 3b, 2026-12-14, docs/design/organisations.md
//   section 8c.6): each change made here goes to my other devices exactly as my
//   own tasks do (docs/design/tasks.md sections 2 to 4, /shared/mine-tasks.js):
//   a note to myself `[[hum:cal:v1]]{"events":[...]}` (noteTexts, as many
//   records as fit 19,000 bytes), signed by me and sealed to my own DM key, in my
//   own mailbox on this page's server; my other devices merge it (parseNote,
//   read strictly, then apply). The driver is notesOn below, started by
//   web/pages/calendar-app.js on its relay session. A change waits in
//   `"unsent"` in the same sealed text (after `"rang"`, left out while empty;
//   the desktop's bytes, scripts/tests/fixtures/calendar-note-v1.json) until its
//   note went, and `"hw"` (this website's only, last) is the mailbox read
//   position per server. A page that never touches them (the chat tab saving
//   what rang) writes them back as it found them: only the ids this page marked
//   or sent are its change. ONLY the events travel, with their deletion
//   markers: the ticks, the reminder choices and what rang stay in this browser.
//
// A classic script in the browser (its names land on window.HosCalendarMine),
// a CommonJS module under Node (scripts/tests/calendar-mine-web.test.js,
// calendar-notes-web.test.js). It needs /shared/strict-json.js and
// /shared/mine-tasks.js loaded first (the notes), and for the notes in the
// browser /chat/pq.js.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const node = typeof module === 'object' && module && module.exports;
  const C = node ? require('./calendar-event.js') : root.HosCalendarEvent;
  const R = node ? require('./calendar-remind.js') : root.HosCalendarRemind;
  // The notes' packing, sealing and opening are my tasks' (rung 3b); looked up when used, so a page
  // that keeps my events without sending them (the chat tab) need not load it.
  const T = () => (node ? require('./mine-tasks.js') : root.HosMineTasks);
  const S = () => (node ? require('./strict-json.js') : root.HosStrictJson);
  // The marker of a note to myself carrying my events: src/net/dm_pq.rs CTL_CAL, web/chat/crypto.js.
  const CTL_CAL = '[[hum:cal:v1]]';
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
   * organisations' events' reminder choices and what rang (the last two from calendar-remind.js),
   * the ids still waiting to go to my other devices, then (this website's only) the mailbox read
   * position per server. `lists`: {hidden, orgRemind, rang, unsent, hw}, each left out while empty. */
  function bodyText(records, lists) {
    const l = lists || {};
    const body = { v: VERSION, events: records.map((r) => C.normalize(r) || r) };
    if (l.hidden && l.hidden.length) body.hidden = l.hidden;
    if (l.orgRemind && l.orgRemind.length) body.org_remind = l.orgRemind.map((c) => ({ cal: c.cal, event: c.event, remind: c.remind }));
    if (l.rang && l.rang.length) body.rang = l.rang.map((r) => ({ cal: r.cal, event: r.event, n: r.n, start: r.start }));
    if (l.unsent && l.unsent.length) body.unsent = l.unsent;
    if (l.hw && Object.keys(l.hw).length) body.hw = l.hw;
    return JSON.stringify(body);
  }

  /** The ids a body says wait to go, each an event's id held in `records`, once, in order. */
  function unsentOf(b, records) {
    const ids = b && Array.isArray(b.unsent) ? b.unsent : [];
    return [...new Set(ids.filter((id) => C.isId(id) && records.some((r) => r.id === id)))];
  }

  /** The mailbox read positions a body holds: server -> a whole number from 0. */
  function hwOf(b) {
    const out = {};
    const h = b && b.hw && typeof b.hw === 'object' && !Array.isArray(b.hw) ? b.hw : {};
    for (const [k, v] of Object.entries(h)) if (Number.isSafeInteger(v) && v >= 0) out[k] = v;
    return out;
  }

  // ── The note to myself that carries my events (rung 3b) ──────────────────

  /** A record's fields in a note: these two always, the rest when not empty (the desktop's
   * calendar_mine.rs NOTE_REQUIRED and NOTE_OPTIONAL). */
  const NOTE_REQUIRED = ['id', 'updated_at'];
  const NOTE_OPTIONAL = ['deleted', 'title', 'day', 'last_day', 'at', 'until', 'repeat', 'repeat_until', 'place', 'details', 'color', 'cancelled', 'remind'];

  /** Does this DM text start with the marker? Such a text is never shown as a message. */
  function isNote(text) {
    return typeof text === 'string' && text.startsWith(CTL_CAL);
  }

  /** The notes that carry `records` (live events and deletion markers), in order, as many in each as
   * fit 19,000 bytes, each record written as the desktop writes it. */
  function noteTexts(records) {
    return T().packNotes(CTL_CAL, 'events', records.map((r) => C.toJson(C.normalize(r) || r)));
  }

  /**
   * The records a note carries, read strictly and alike in both apps (the desktop's parse_note,
   * scripts/tests/fixtures/calendar-note-v1.json): nothing for a text that is not a note, whose
   * JSON does not read by the strict JSON rule, or that holds anything beside "events"; each record
   * exactly the event record's fields with "id" and "updated_at" always there, none written null,
   * then the record's own rules (calendar-event.js normalize), or that record is left out.
   */
  function parseNote(text) {
    if (!isNote(text)) return [];
    const J = S();
    const v = J.tryParse(text.slice(CTL_CAL.length));
    if (!J.exactFields(v, ['events'], []) || !Array.isArray(v.events)) return [];
    return v.events
      .filter((r) => J.exactFields(r, NOTE_REQUIRED, NOTE_OPTIONAL) && Object.values(r).every((x) => x !== null))
      .map(C.normalize)
      .filter(Boolean);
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
      // Ticks changed here since the last save (a read then keeps them rather than the record's), and
      // a count of those changes, so a save clears the flag only when no tick changed while it was
      // being written (save() says why).
      hiddenChanged: false,
      hiddenGen: 0,
      // Rung 3f: the reminder chosen here for each organisation's event, and what rang here.
      orgRemind: [],
      orgRemindChanged: false,
      orgRemindGen: 0,
      rang: [],
      // Rung 3b: the ids whose latest version waits to go to my other devices, oldest first, and
      // what this page did to them since it last saved (a read keeps those changes over the
      // record's): the ids it marked, and the ids it sent with the time of the version that went.
      unsent: [],
      unsentAdded: new Set(),
      unsentSent: new Map(),
      // The mailbox read position per server (this website's only).
      hw: {},
      /** Remember that the latest versions of `ids` have not gone to my other devices yet. */
      markUnsent(ids) {
        for (const id of ids) {
          if (!l.unsent.includes(id)) l.unsent.push(id);
          l.unsentAdded.add(id);
          l.unsentSent.delete(id);
        }
      },
      /** The latest versions of `ids` went to my other devices: they no longer wait. */
      sent(ids) {
        for (const id of ids) {
          const r = l.record(id);
          l.unsentSent.set(id, r ? r.updated_at || 0 : 0);
          l.unsentAdded.delete(id);
        }
        l.unsent = l.unsent.filter((id) => !ids.includes(id));
      },
      /** Take in the ids a read found waiting: theirs, less those this page sent (unless a later
       * version came with the read), with those this page marked. */
      takeUnsent(theirs) {
        const later = (id) => { const r = l.record(id); return r && (r.updated_at || 0) > l.unsentSent.get(id); };
        const kept = theirs.filter((id) => !l.unsentSent.has(id) || later(id));
        l.unsent = [...new Set([...kept, ...l.unsent.filter((id) => l.unsentAdded.has(id))])];
      },
      /** The record held for `id`, a live event or its deletion marker. */
      record(id) { return l.records.find((r) => r.id === id) || null; },
      /** The reminder kept for an organisation's event: minutes, null (none), or undefined (none
       * kept: the default applies). */
      orgRemindOf(cal, event) { return R.choiceOf(l.orgRemind, cal, event); },
      /** Keep `minutes` (or null: no reminder) for an organisation's event. False when nothing changed. */
      setOrgRemind(cal, event, minutes) {
        const next = R.setChoice(l.orgRemind, cal, event, minutes);
        if (!next) return false;
        l.orgRemind = next;
        l.orgRemindChanged = true;
        l.orgRemindGen++;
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
        l.hiddenGen++;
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
        l.markUnsent([kept.id]);
        return true;
      },
      /** Delete the live event `id` at `now`: a deletion marker takes its place, and waits to go to
       * my other devices. */
      remove(id, now) {
        if (!l.get(id)) return false;
        l.put(C.gone(id, l.stamp(id, now)));
        l.markUnsent([id]);
        return true;
      },
      /** Take in records from elsewhere (another page's, or my other devices' notes): each replaces
       * what is held when it wins; nothing taken in is marked unsent. True when anything changed. */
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
        if (records) return { state: 'ok', records, hidden: hiddenOf(body), orgRemind: R.readChoices(body.org_remind), rang: R.readRang(body.rang), unsent: unsentOf(body, records), hw: hwOf(body) };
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
        store.takeUnsent(r.unsent);
        for (const [k, v] of Object.entries(r.hw)) if (v > (store.hw[k] || 0)) store.hw[k] = v;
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
            // What this write carries: the marks made up to here. A change can land while it is being
            // written (a save a note's arrival started, beside a change on the page); its marks are
            // the next save's, so the end below clears only these (2026-12-14: clearing them all lost
            // such a change's "waits to go" and turned a tick made then back on).
            const added = [...store.unsentAdded];
            const sentNow = [...store.unsentSent];
            const hiddenGen = store.hiddenGen;
            const orgRemindGen = store.orgRemindGen;
            const iv = root.crypto.getRandomValues(new Uint8Array(12));
            const plain = new TextEncoder().encode(bodyText(store.records, { hidden: store.hidden, orgRemind: store.orgRemind, rang: store.rang, unsent: store.unsent, hw: store.hw }));
            const ct = new Uint8Array(await root.crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, plain));
            const tx = db.transaction('meta', 'readwrite');
            const done = txDone(tx);
            tx.objectStore('meta').put({ scope, v: VERSION, iv, ct });
            await done;
            failed = null;
            if (store.hiddenGen === hiddenGen) store.hiddenChanged = false;
            if (store.orgRemindGen === orgRemindGen) store.orgRemindChanged = false;
            // A mark made again since is still in the list, and the record just written holds it.
            for (const id of added) store.unsentAdded.delete(id);
            for (const [id, at] of sentNow) if (store.unsentSent.get(id) === at) store.unsentSent.delete(id);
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

  // ── My events between my own devices, on a page's relay session (rung 3b) ──

  /**
   * Send and take my events' notes on `opts.session` (a /shared/relay-session.js session, which the
   * page starts; the organisation engine shares it): the Tasks page's way (web/pages/tasks-app.js
   * mineSignedIn and the rest), the desktop's engine/calendar_notes.rs.
   *
   * - Signed in: what waits goes (sendKept), then my mailbox is read from this page's read position
   *   on this server with a ref of its own; every device of mine receives every page, so only the
   *   page carrying that ref counts. A note from me to me is merged in and saved; any other mail is
   *   left alone (one open each; door mail is the Organisations page's).
   * - Live mail (`dm_new`): a note shows at once. The read position moves only once this page's
   *   own fetch is done and only to the very next number (BUG-466); one past it means mail between
   *   was skipped, so my mailbox is read again from the read position. `resync` reads it again too.
   * - sendKept(): the latest versions of every id waiting, sealed to my own key in my own mailbox;
   *   once they went, the ids are cleared and saved. With the session not signed in they wait for
   *   the next sign-in (kept in the sealed record, so a closed page loses nothing).
   *
   * `opts`: {session, ids: {me, dilithiumSecret, kyberPublicB64, kyberSecret}, host (the read
   * position's key: location.host), onChange() (after what arrived changed my events)}.
   * Returns {sendKept}.
   */
  function notesOn(store, opts) {
    const o = opts || {};
    const session = o.session;
    const ids = o.ids;
    const host = String(o.host || '');
    let bound = false;
    let ref = null;
    let after = 0;
    let queue = Promise.resolve();
    // One thing at a time, in the order it came: a page of mail, live mail, a send.
    const inOrder = (fn) => {
      const next = queue.then(fn, fn);
      queue = next.catch((e) => console.warn('[calendar] my events between my devices:', e && e.message));
      return next;
    };
    const fetchMail = (from) => {
      const bytes = root.crypto.getRandomValues(new Uint8Array(12));
      ref = 'calendar-' + hex(bytes);
      after = Number(from) || 0;
      if (!session.send({ type: 'dm_fetch', after_id: after, ref })) ref = null;
    };
    const changed = () => { if (typeof o.onChange === 'function') o.onChange(); };
    const take = async (content) => {
      const text = await T().openSelfNote(content, ids, isNote);
      return text !== null && store.apply(parseNote(text));
    };
    async function takeBatch(m) {
      if (!ref || m.ref !== ref) return; // another device's page of my mailbox, or another reader's
      const mine = ref;
      let last = after;
      let any = false;
      for (const item of m.messages || []) {
        if (Number.isSafeInteger(item.id) && item.id > last) last = item.id;
        if (!item.content || item.door === 'org') continue;
        if (await take(item.content)) any = true;
      }
      if (last > (store.hw[host] || 0)) store.hw[host] = last;
      await store.save();
      if (any) changed();
      if (ref !== mine) return;
      if (m.done === false) { fetchMail(last); return; }
      ref = null;
    }
    async function takeLive(m) {
      if (!m.content || m.door === 'org') return;
      const any = await take(m.content);
      const hw = store.hw[host] || 0;
      const id = Number(m.id);
      const moved = !ref && id === hw + 1;
      const skipped = !ref && id > hw + 1;
      if (moved) store.hw[host] = id;
      if (any || moved) await store.save();
      if (any) changed();
      if (skipped) fetchMail(hw);
    }
    async function send(list) {
      const records = list.map((id) => store.record(id)).filter(Boolean);
      if (!records.length) return true;
      if (!bound) return false;
      const ts = Date.now();
      for (const text of noteTexts(records)) {
        const put = await T().sealSelfNote(text, ts, ids);
        if (!put || !session.send(put)) return false;
      }
      return true;
    }
    function sendKept() {
      return inOrder(async () => {
        const waiting = store.unsent.slice();
        if (!waiting.length || !bound) return false;
        if (!await send(waiting)) return false;
        store.sent(waiting);
        await store.save();
        return true;
      });
    }
    function onSession(ev, st) {
      const now = !!st && st.status === 'bound';
      if (now && !bound) {
        bound = true;
        sendKept();
        inOrder(() => fetchMail(store.hw[host] || 0));
      }
      if (!now) { bound = false; ref = null; }
      if (ev.type !== 'frame') return;
      const m = ev.msg;
      if (m.type === 'dm_batch') inOrder(() => takeBatch(m));
      else if (m.type === 'dm_new') inOrder(() => takeLive(m));
      else if (m.type === 'resync') inOrder(() => { if (bound) fetchMail(store.hw[host] || 0); });
    }
    session.subscribe(onSession);
    onSession({ type: 'state' }, session.state); // it may be signed in already
    return { sendKept };
  }

  const api = { VERSION, KEY_INFO, MINE, CTL_CAL, isCalendarId, bodyText, recordsOf, hiddenOf, keyFromSeed, list, openStore, isNote, noteTexts, parseNote, notesOn };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosCalendarMine = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
