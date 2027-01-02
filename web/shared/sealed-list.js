// ── sealed-list.js ────────────────────────────────────────────────────────
// A list that is the person's own, kept encrypted in this browser and never sent: the half that Your
// stuff (/shared/stuff-store.js, 2026-12-10) and Your earnings (/shared/earnings.js, 2027-01-01) share.
//
// - One record per identity, keyed by SHA-256 of `<identity>\n<name>`, in the store `parts` of the
//   list's own IndexedDB; its body AES-256-GCM, a fresh random 96-bit IV per save
//   (docs/reference/cryptography.md, "Your stuff" and "Your earnings").
// - A RECORD THAT DOES NOT OPEN IS NEVER WRITTEN OVER: it is first copied, as it is, to a key of its own
//   (`<scope>:unreadable-<unix seconds>`) and the list starts empty; a read the browser refused keeps the
//   page from saving at all. problem() says which: null, {kind: 'kept', key} or {kind: 'unreadable'}.
//
// A classic script in the browser (its names land on window.HosSealedList), a CommonJS module under Node.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  function hex(u8) {
    return Array.from(u8, (b) => b.toString(16).padStart(2, '0')).join('');
  }

  /** A new id: 128 random bits. */
  const newId = () => hex(root.crypto.getRandomValues(new Uint8Array(16)));

  /**
   * Two pages' lists made one (the review of Stuff's rung 1: two open tabs each wrote their own list over
   * the other's). `stored` is the record as it is now, `mine` this page's list, `base` a Map of
   * id to updated_at as this page last read or wrote the record. An item on both sides: the later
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

  function openDb(idb, name) {
    return new Promise((resolve, reject) => {
      const req = idb.open(name, 1);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (!db.objectStoreNames.contains('parts')) db.createObjectStore('parts', { keyPath: 'scope' });
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  /**
   * The encrypted list `name` of identity `me` in the database `db`: { items, load(), refresh(), save(),
   * problem(), failed(), keepFile(), openFile(), dropFiles() }. `key` is the AES-GCM CryptoKey (pq-relay-auth.js has one for each list); `body`
   * makes what is sealed of the items, and `itemsOf` reads it back, null when it is no such record. Each item
   * has an `id` and an `updated_at`. `items` is the list the page changes. save() reads the record again and merges (merged above) before it writes, so two open
   * pages lose nothing, and resolves true when the write committed; refresh() takes in what other
   * pages wrote without writing. failed() is why the last save was not (null once one succeeds).
   *
   * A record that does not open is never written over: it is copied, as it is, to
   * `<scope>:unreadable-<unix seconds>` and removed from its place in ONE transaction, so a refused
   * copy also leaves the original where it was; problem() says {kind: 'kept', key}. A read or copy
   * the browser refused says {kind: 'unreadable'} and nothing is written at all.
   */
  async function openList({ db: dbName, name, me, key, idb, body, itemsOf }) {
    const digest = await root.crypto.subtle.digest('SHA-256', new TextEncoder().encode(`${me}\n${name}`));
    const scope = hex(new Uint8Array(digest));
    const db = await openDb(idb, dbName);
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

    // A file kept with an item, sealed like the list and beside it, under `<scope>:file-<id>`. The id is bound into
    // the seal, so that no kept file can be put in another's place.
    const fileScope = (id) => `${scope}:file-${id}`;
    const fileSeal = (id, iv) => ({ name: 'AES-GCM', iv, additionalData: new TextEncoder().encode(id) });

    const store = {
      items: [],
      /** Keep `bytes` as the file `id`; rejects when the browser refused. */
      async keepFile(id, bytes) {
        const iv = root.crypto.getRandomValues(new Uint8Array(12));
        const ct = new Uint8Array(await root.crypto.subtle.encrypt(fileSeal(id, iv), key, bytes));
        const tx = db.transaction('parts', 'readwrite');
        const done = txDone(tx);
        tx.objectStore('parts').put({ scope: fileScope(id), v: 1, iv, ct });
        await done;
      },
      /** What is in the kept file `id`; null when it is not here or does not open. */
      async openFile(id) {
        try {
          const row = await idbReq(parts('readonly').get(fileScope(id)));
          return new Uint8Array(await root.crypto.subtle.decrypt(fileSeal(id, new Uint8Array(row.iv)), key, new Uint8Array(row.ct)));
        } catch { return null; }
      },
      /** Delete kept files. Call it only once the list was saved without them. */
      async dropFiles(ids) {
        for (const id of ids) await idbReq(parts('readwrite').delete(fileScope(id)));
      },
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
            if (!await take(await read())) throw new Error('the browser would not read the list back first');
            const writing = store.items.slice();
            const iv = root.crypto.getRandomValues(new Uint8Array(12));
            const plain = new TextEncoder().encode(JSON.stringify(body(writing)));
            const ct = new Uint8Array(await root.crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, plain));
            const tx = db.transaction('parts', 'readwrite');
            const done = txDone(tx);
            tx.objectStore('parts').put({ scope, v: 1, iv, ct });
            await done;
            remember(writing);
            failed = null;
            return true;
          } catch (e) {
            failed = String((e && e.message) || e);
            console.warn(`[${name}] the list was not saved:`, failed);
            return false;
          }
        });
        return saving;
      },
    };
    return store;
  }

  const api = { newId, merged, openList };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.HosSealedList = api;
})(typeof window !== 'undefined' ? window : globalThis);
