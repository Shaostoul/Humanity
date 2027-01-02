// ── stuff-store.js ────────────────────────────────────────────────────────
// Your stuff (docs/design/stuff.md rung 1, 2026-12-10): the website's twin of
// the desktop app's src/gui/stuff_store.rs. The same record, the same limits,
// the same rules.
//
// - Kept in this browser only, never sent: IndexedDB `humanity_stuff`, store
//   `parts`, one record per identity keyed by SHA-256 of `<identity>\nstuff`,
//   its body AES-256-GCM (a fresh random 96-bit IV per save) under HKDF-SHA-256
//   of the seed with the info `hum/stuff-web/v1` (/shared/pq-relay-auth.js
//   getPqStuffKey). docs/reference/cryptography.md, "Your stuff".
// - A RECORD THAT DOES NOT OPEN IS NEVER WRITTEN OVER: it is first copied, as it
//   is, to a key of its own (`<scope>:unreadable-<unix seconds>`) and the list
//   starts empty; a read the browser refused keeps the page from saving at all.
//   problem() says which: null, {kind: 'kept', key} or {kind: 'unreadable'}.
//
// A classic script in the browser (its names land on window.HosStuff), a
// CommonJS module under Node (scripts/tests/stuff-web.test.js).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // The limits (src/gui/stuff_store.rs).
  const NAME_MAX = 120;
  const MODEL_MAX = 60;
  const PLACE_MAX = 120;
  const LENT_MAX = 120;
  const NOTES_MAX = 2000;
  const COUNT_MAX = 1000000;
  const VERSION = 1;

  /** Words kept: no control characters (notes keep line breaks and tabs), at most `max` characters. */
  function clean(text, max, lines) {
    const out = [];
    for (const ch of String(text == null ? '' : text)) {
      const c = ch.codePointAt(0);
      const control = c < 0x20 || (c >= 0x7f && c < 0xa0);
      if (control && !(lines && (ch === '\n' || ch === '\t'))) continue;
      out.push(ch);
      if (out.length >= max) break;
    }
    return out.join('');
  }

  const isId = (id) => typeof id === 'string' && /^[0-9a-f]{32}$/.test(id);

  function hex(u8) {
    return Array.from(u8, (b) => b.toString(16).padStart(2, '0')).join('');
  }

  /** A new id: 128 random bits. */
  function newId() {
    return hex(root.crypto.getRandomValues(new Uint8Array(16)));
  }

  function nowSecs() {
    return Math.floor(Date.now() / 1000);
  }

  /** A new item named `name`, one of it, at `now` (seconds). */
  function newItem(name, now) {
    const at = now == null ? nowSecs() : now;
    return { id: newId(), name: clean(name, NAME_MAX, false), model: '', count: 1, place: '', runs_out: false, lent_to: '', notes: '', created_at: at, updated_at: at };
  }

  /** The item as it may be kept, or null when its id is not one. */
  function clamped(item) {
    if (!item || !isId(item.id)) return null;
    let count = item.count === undefined ? 1 : Math.floor(Number(item.count));
    if (!Number.isFinite(count)) count = 1;
    count = Math.max(0, Math.min(COUNT_MAX, count));
    return {
      id: item.id,
      name: clean(item.name, NAME_MAX, false),
      model: clean(item.model, MODEL_MAX, false),
      count,
      place: clean(item.place, PLACE_MAX, false),
      runs_out: item.runs_out === true,
      lent_to: clean(item.lent_to, LENT_MAX, false),
      notes: clean(item.notes, NOTES_MAX, true),
      created_at: Number(item.created_at) || 0,
      updated_at: Number(item.updated_at) || 0,
    };
  }

  /** The item as the file writes it: the fields in order, empty ones left out (the desktop's bytes). */
  function written(item) {
    const out = { id: item.id, name: item.name };
    if (item.model) out.model = item.model;
    if (item.count !== 1) out.count = item.count;
    if (item.place) out.place = item.place;
    if (item.runs_out) out.runs_out = true;
    if (item.lent_to) out.lent_to = item.lent_to;
    if (item.notes) out.notes = item.notes;
    out.created_at = item.created_at;
    out.updated_at = item.updated_at;
    return out;
  }

  /** Does the item hold `needleLower` in any of its words? */
  function matches(item, needleLower) {
    if (!needleLower) return true;
    return [item.name, item.model, item.place, item.lent_to, item.notes].some((w) => String(w || '').toLowerCase().includes(needleLower));
  }

  /** Does the filter (`all`, `lasts`, `runs_out`, `lent`) keep the item? */
  function keeps(filter, item) {
    if (filter === 'lasts') return !item.runs_out;
    if (filter === 'runs_out') return !!item.runs_out;
    if (filter === 'lent') return String(item.lent_to || '').trim() !== '';
    return true;
  }

  /** Every distinct place, in the order first seen, case ignored; empty ones left out. */
  function places(items) {
    const seen = [];
    for (const it of items) {
      const p = String(it.place || '').trim();
      if (p && !seen.some((s) => s.toLowerCase() === p.toLowerCase())) seen.push(p);
    }
    return seen;
  }

  /** The shown items grouped by place: [[place, [item...]]...], each place in the order first seen, '' last. */
  function groups(items, placeOf) {
    const out = [];
    for (const it of items) {
      const p = String((placeOf ? placeOf(it) : it.place) || '').trim();
      let g = out.find(([q]) => q.toLowerCase() === p.toLowerCase());
      if (!g) { g = [p, []]; out.push(g); }
      g[1].push(it);
    }
    return out.filter(([p]) => p).concat(out.filter(([p]) => !p));
  }

  /**
   * Two pages' lists made one (the review of rung 1: two open tabs each wrote their own list over
   * the other's). `stored` is the record as it is now, `mine` this page's list, `base` a Map of
   * id to updated_at as this page last read or wrote the record. A thing on both sides: the later
   * change, copied INTO this page's object so a field bound to it stays bound. Only on this page:
   * kept when it is new here or changed here since; otherwise another page deleted it. Only in the
   * record: kept when this page never saw it (another page added it); otherwise deleted here.
   * This page's order first, then what other pages added.
   */
  function merged(stored, mine, base) {
    const storedById = new Map(stored.map((it) => [it.id, it]));
    const mineIds = new Set(mine.map((it) => it.id));
    const out = [];
    for (const it of mine) {
      const there = storedById.get(it.id);
      if (there) {
        if ((there.updated_at || 0) > (it.updated_at || 0)) Object.assign(it, there);
        out.push(it);
      } else if (!base.has(it.id) || (it.updated_at || 0) > base.get(it.id)) {
        out.push(it);
      }
    }
    for (const it of stored) {
      if (!mineIds.has(it.id) && !base.has(it.id)) out.push(it);
    }
    return out;
  }

  /** The record's body, as sealed. */
  function body(items) {
    return { v: VERSION, items: items.map(written) };
  }

  /** The items a body holds, each clamped; null when it is not a body of this version. */
  function itemsOf(b) {
    if (!b || typeof b !== 'object' || b.v !== VERSION || !Array.isArray(b.items)) return null;
    return b.items.map(clamped).filter(Boolean);
  }

  // ── The browser half: the encrypted record ───────────────────────────────

  function idbReq(req) {
    return new Promise((resolve, reject) => {
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  /** A transaction's end: resolves when it COMMITTED (a request's success comes before the
   * commit, and a full disk fails the commit), rejects when it failed or was rolled back. */
  function txDone(tx) {
    return new Promise((resolve, reject) => {
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error || new Error('the browser refused the write'));
      tx.onabort = () => reject(tx.error || new Error('the browser rolled the write back'));
    });
  }

  function openDb(idb) {
    return new Promise((resolve, reject) => {
      const req = idb.open('humanity_stuff', 1);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (!db.objectStoreNames.contains('parts')) db.createObjectStore('parts', { keyPath: 'scope' });
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  /**
   * Your stuff's encrypted record for identity `me`: { items, load(), refresh(), save(), problem(),
   * failed() }. `key` is the AES-GCM CryptoKey (getPqStuffKey). `items` is the list the page
   * changes. save() reads the record again and merges (merged above) before it writes, so two open
   * pages lose nothing, and resolves true when the write committed; refresh() takes in what other
   * pages wrote without writing. failed() is why the last save was not (null once one succeeds).
   *
   * A record that does not open is never written over: it is copied, as it is, to
   * `<scope>:unreadable-<unix seconds>` and removed from its place in ONE transaction, so a refused
   * copy also leaves the original where it was; problem() says {kind: 'kept', key}. A read or copy
   * the browser refused says {kind: 'unreadable'} and nothing is written at all.
   */
  async function openStore(me, key, idb) {
    const digest = await root.crypto.subtle.digest('SHA-256', new TextEncoder().encode(`${me}\nstuff`));
    const scope = hex(new Uint8Array(digest));
    const db = await openDb(idb);
    const parts = (mode) => db.transaction('parts', mode).objectStore('parts');
    let problem = null;
    let failed = null;
    let saving = Promise.resolve(true);
    // id -> updated_at as this page last read or wrote the record (merged's `base`).
    let base = new Map();
    const remember = (items) => { base = new Map(items.map((it) => [it.id, it.updated_at || 0])); };

    // The record as it is: {state: 'none'}, {state: 'ok', items}, {state: 'damaged', row} or {state: 'error'}.
    const read = async () => {
      let row;
      try { row = await idbReq(parts('readonly').get(scope)); } catch { return { state: 'error' }; }
      if (row === undefined || row === null) return { state: 'none' };
      try {
        const plain = await root.crypto.subtle.decrypt({ name: 'AES-GCM', iv: new Uint8Array(row.iv) }, key, new Uint8Array(row.ct));
        const items = itemsOf(JSON.parse(new TextDecoder().decode(plain)));
        if (items) return { state: 'ok', items };
      } catch { /* damaged, below */ }
      return { state: 'damaged', row };
    };
    // Copy a record that does not open aside and clear its place, in one transaction. False when refused.
    const keepAside = async (row) => {
      try {
        const name = `${scope}:unreadable-${Math.floor(Date.now() / 1000)}`;
        let k = name;
        for (let n = 1; await idbReq(parts('readonly').get(k)); n++) k = `${name}-${n}`;
        const tx = db.transaction('parts', 'readwrite');
        const done = txDone(tx);
        tx.objectStore('parts').put({ ...row, scope: k, kept_from: scope, kept_at: Date.now() });
        tx.objectStore('parts').delete(scope);
        await done;
        problem = { kind: 'kept', key: k };
        return true;
      } catch {
        problem = { kind: 'unreadable' };
        return false;
      }
    };
    // What a read found, taken into the page's list: false when nothing may be written.
    const take = async (r) => {
      if (r.state === 'error') { problem = { kind: 'unreadable' }; return false; }
      if (r.state === 'damaged') { if (!await keepAside(r.row)) return false; remember([]); return true; }
      if (r.state === 'ok') { store.items = merged(r.items, store.items, base); remember(r.items); return true; }
      remember([]);
      return true;
    };

    const store = {
      items: [],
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
            if (!await take(await read())) throw new Error('the browser would not read your stuff back first');
            const writing = store.items.slice();
            const iv = root.crypto.getRandomValues(new Uint8Array(12));
            const plain = new TextEncoder().encode(JSON.stringify(body(writing)));
            const ct = new Uint8Array(await root.crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, plain));
            const tx = db.transaction('parts', 'readwrite');
            const done = txDone(tx);
            tx.objectStore('parts').put({ scope, v: VERSION, iv, ct });
            await done;
            remember(writing);
            failed = null;
            return true;
          } catch (e) {
            failed = String((e && e.message) || e);
            console.warn('[stuff] your stuff was not saved:', failed);
            return false;
          }
        });
        return saving;
      },
    };
    return store;
  }

  const api = {
    NAME_MAX, MODEL_MAX, PLACE_MAX, LENT_MAX, NOTES_MAX, COUNT_MAX, VERSION,
    clean, isId, newId, newItem, clamped, written, matches, keeps, places, groups, merged, body, itemsOf, openStore,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.HosStuff = api;
})(typeof window !== 'undefined' ? window : globalThis);
