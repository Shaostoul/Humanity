// ── notes-store.js ────────────────────────────────────────────────────────
// Your notes and your log on the website, kept encrypted in this browser
// (2026-12-17, BUG-534): the website's twin of the desktop's
// src/gui/notes_store.rs. Until then the Notes page kept both in plain text in
// localStorage (`hos_notes_v1`, `hos_logbook_v1`), readable by anything that
// could read this browser's storage, unless a note was locked with a passphrase.
//
// - Kept in this browser, and sent only sealed (below): IndexedDB `humanity_notes`, store
//   `parts`, one record per identity keyed by SHA-256 of `<identity>\nnotes`, its
//   body AES-256-GCM (a fresh random 96-bit IV per save) under HKDF-SHA-256 of
//   the seed with the info `hum/notes-web/v1` (/shared/pq-relay-auth.js
//   getPqNotesKey). docs/reference/cryptography.md, "Your notes". Inside, JSON
//   `{"v": 1, "notes": [...], "log": [...]}`.
// - A note locked with a passphrase stays locked inside it (its content is the
//   passphrase bundle the page makes, opened only with that passphrase).
// - A RECORD THAT DOES NOT OPEN IS NEVER WRITTEN OVER: it is first copied, as it
//   is, to a key of its own (`<scope>:unreadable-<unix seconds>`) and the notes
//   start empty; a read the browser refused keeps the page from saving at all.
//   problem() says which: null, {kind: 'kept', key} or {kind: 'unreadable'}.
// - Two open tabs lose nothing of each other's: every save reads the record
//   again and merges first (merged below), the Stuff page's rule.
// - IN A BACKUP FILE AND BETWEEN YOUR OWN DEVICES, STILL SEALED (2026-12-18):
//   BUG-534 took the notes out of the Settings backup and the own-device sync
//   along with their old plain keys, so a cleared browser lost them. They travel
//   again as the sealed record itself (exportSealed: its bytes as they are,
//   base64, never opened on the way), and where they arrive only the same
//   identity opens them; they are merged into that browser's own record by the
//   store's read-merge-write (importSealed).
//
// The browser half is the Stuff page's (web/shared/stuff-store.js), reviewed
// there; the two are kept alike on purpose.
//
// A classic script in the browser (its names land on window.HosNotes), a
// CommonJS module under Node (scripts/tests/notes-web.test.js).
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  const VERSION = 1;
  /** The longest id kept, in characters (the page makes about 13). */
  const ID_MAX = 64;

  function hex(u8) {
    return Array.from(u8, (b) => b.toString(16).padStart(2, '0')).join('');
  }

  const isId = (id) => typeof id === 'string' && id.length > 0 && id.length <= ID_MAX && /^[0-9a-z_-]+$/i.test(id);
  const str = (v) => (typeof v === 'string' ? v : '');
  const num = (v) => (Number.isFinite(Number(v)) ? Number(v) : 0);

  /** A note's passphrase bundle as the page makes it (notes-app.js aesEncrypt), or null. */
  function bundle(c) {
    if (!c || typeof c !== 'object') return null;
    if (typeof c.salt !== 'string' || typeof c.iv !== 'string' || typeof c.ct !== 'string') return null;
    const out = { salt: c.salt, iv: c.iv, ct: c.ct };
    if (c.v !== undefined) out.v = num(c.v);
    return out;
  }

  /** The note as it may be kept, or null when it is not one. */
  function clampNote(n) {
    if (!n || !isId(n.id)) return null;
    const encrypted = n.encrypted === true;
    let content = str(n.content);
    if (encrypted && typeof n.content === 'object') {
      content = bundle(n.content);
      if (!content) return null;
    }
    return { id: n.id, title: str(n.title), content, encrypted, createdAt: num(n.createdAt), updatedAt: num(n.updatedAt) };
  }

  /** The log entry as it may be kept, or null when it is not one. */
  function clampEntry(e) {
    if (!e || !isId(e.id)) return null;
    const tags = Array.isArray(e.tags) ? e.tags.filter((t) => typeof t === 'string' && t.trim()).map((t) => t.trim()) : [];
    return { id: e.id, title: str(e.title), body: str(e.body), tags, created: str(e.created), updated: str(e.updated) };
  }

  const noteStamp = (n) => num(n.updatedAt);
  const entryStamp = (e) => Date.parse(e.updated) || 0;

  /**
   * Two pages' lists made one (the Stuff page's rule, stuff-store.js merged): `stored` is the
   * record's list as it is now, `mine` this page's, `base` a Map of id to stamp as this page last
   * read or wrote the record. A thing on both sides: the later change, copied INTO this page's object
   * so a field bound to it stays bound. Only on this page: kept when it is new here or changed here
   * since; otherwise another page deleted it. Only in the record: kept when this page never saw it
   * (another page added it); otherwise deleted here. This page's order first, then what other pages
   * added.
   */
  function merged(stored, mine, base, stampOf) {
    const storedById = new Map(stored.map((it) => [it.id, it]));
    const mineIds = new Set(mine.map((it) => it.id));
    const out = [];
    for (const it of mine) {
      const there = storedById.get(it.id);
      if (there) {
        if (stampOf(there) > stampOf(it)) Object.assign(it, there);
        out.push(it);
      } else if (!base.has(it.id) || stampOf(it) > base.get(it.id)) {
        out.push(it);
      }
    }
    for (const it of stored) {
      if (!mineIds.has(it.id) && !base.has(it.id)) out.push(it);
    }
    return out;
  }

  /** The record's body, as sealed. A note's passphrase, kept on the page while it is open, never goes in. */
  function body(notes, log) {
    return { v: VERSION, notes: notes.map(clampNote).filter(Boolean), log: log.map(clampEntry).filter(Boolean) };
  }

  /** The two lists a body holds, each clamped; null when it is not a body of this version. */
  function listsOf(b) {
    if (!b || typeof b !== 'object' || b.v !== VERSION || !Array.isArray(b.notes) || !Array.isArray(b.log)) return null;
    return { notes: b.notes.map(clampNote).filter(Boolean), log: b.log.map(clampEntry).filter(Boolean) };
  }

  // ── The browser half: the encrypted record (stuff-store.js's, kept alike) ──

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

  /** The record's key for identity `me`: SHA-256 of `<identity>\nnotes`, so it is not named by the identity. */
  async function scopeOf(me) {
    const digest = await root.crypto.subtle.digest('SHA-256', new TextEncoder().encode(`${me}\nnotes`));
    return hex(new Uint8Array(digest));
  }

  function openDb(idb) {
    return new Promise((resolve, reject) => {
      const req = idb.open('humanity_notes', 1);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (!db.objectStoreNames.contains('parts')) db.createObjectStore('parts', { keyPath: 'scope' });
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  /**
   * Your notes' encrypted record for identity `me`: { notes, log, load(), refresh(), save(),
   * problem(), failed() }. `key` is the AES-GCM CryptoKey (getPqNotesKey). `notes` and `log` are the
   * lists the page changes. save() reads the record again and merges before it writes, so two open
   * pages lose nothing, and resolves true when the write committed; refresh() takes in what other
   * pages wrote without writing. failed() is why the last save was not (null once one succeeds).
   */
  async function openStore(me, key, idb) {
    const scope = await scopeOf(me);
    const db = await openDb(idb);
    const parts = (mode) => db.transaction('parts', mode).objectStore('parts');
    let problem = null;
    let failed = null;
    let saving = Promise.resolve(true);
    // id -> stamp as this page last read or wrote the record (merged's `base`), per list.
    let baseNotes = new Map();
    let baseLog = new Map();
    const remember = (lists) => {
      baseNotes = new Map(lists.notes.map((n) => [n.id, noteStamp(n)]));
      baseLog = new Map(lists.log.map((e) => [e.id, entryStamp(e)]));
    };
    const none = { notes: [], log: [] };

    // The record as it is: {state: 'none'}, {state: 'ok', lists}, {state: 'damaged', row} or {state: 'error'}.
    const read = async () => {
      let row;
      try { row = await idbReq(parts('readonly').get(scope)); } catch { return { state: 'error' }; }
      if (row === undefined || row === null) return { state: 'none' };
      try {
        const plain = await root.crypto.subtle.decrypt({ name: 'AES-GCM', iv: new Uint8Array(row.iv) }, key, new Uint8Array(row.ct));
        const lists = listsOf(JSON.parse(new TextDecoder().decode(plain)));
        if (lists) return { state: 'ok', lists };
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
    // What a read found, taken into the page's lists: false when nothing may be written.
    const take = async (r) => {
      if (r.state === 'error') { problem = { kind: 'unreadable' }; return false; }
      if (r.state === 'damaged') { if (!await keepAside(r.row)) return false; remember(none); return true; }
      if (r.state === 'ok') {
        store.notes = merged(r.lists.notes, store.notes, baseNotes, noteStamp);
        store.log = merged(r.lists.log, store.log, baseLog, entryStamp);
        remember(r.lists);
        return true;
      }
      remember(none);
      return true;
    };

    const store = {
      notes: [],
      log: [],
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
            if (!await take(await read())) throw new Error('the browser would not read your notes back first');
            const writing = body(store.notes, store.log);
            const iv = root.crypto.getRandomValues(new Uint8Array(12));
            const plain = new TextEncoder().encode(JSON.stringify(writing));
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
            console.warn('[notes] your notes were not saved:', failed);
            return false;
          }
        });
        return saving;
      },
    };
    return store;
  }

  // ── The sealed record as it travels: a backup file, a sync frame (2026-12-18) ──

  function b64(u8) {
    let s = '';
    for (const b of u8) s += String.fromCharCode(b);
    return root.btoa(s);
  }
  const unb64 = (s) => Uint8Array.from(root.atob(s), (c) => c.charCodeAt(0));

  /**
   * Your sealed record for identity `me` as it travels: { scope, v, iv, ct }, the bytes base64 and
   * never opened, or null when this browser keeps none for `me`.
   */
  async function exportSealed(me, idb) {
    if (!me || !idb) return null;
    const scope = await scopeOf(me);
    const db = await openDb(idb);
    return travelling(await idbReq(db.transaction('parts', 'readonly').objectStore('parts').get(scope)));
  }

  /**
   * Every identity's sealed record this browser keeps, as they travel, for the Settings backup: no
   * key is needed to copy them, so a backup made while no identity is open still holds them. A
   * record set aside because it did not open (`<scope>:unreadable-...`) stays here.
   */
  async function exportAllSealed(idb) {
    if (!idb) return [];
    const db = await openDb(idb);
    const rows = await idbReq(db.transaction('parts', 'readonly').objectStore('parts').getAll());
    return (rows || []).filter((r) => /^[0-9a-f]{64}$/.test(String(r && r.scope))).map(travelling).filter(Boolean);
  }

  /** A stored record as it travels, or null. */
  function travelling(row) {
    if (!row || !row.iv || !row.ct) return null;
    return { scope: row.scope, v: VERSION, iv: b64(new Uint8Array(row.iv)), ct: b64(new Uint8Array(row.ct)) };
  }

  /** A travelling record's bytes, or null when it is not one. */
  function sealedRow(s) {
    if (!s || typeof s !== 'object' || s.v !== VERSION || typeof s.scope !== 'string' || !/^[0-9a-f]{64}$/.test(s.scope)) return null;
    if (typeof s.iv !== 'string' || typeof s.ct !== 'string') return null;
    try {
      const iv = unb64(s.iv);
      const ct = unb64(s.ct);
      return iv.length === 12 && ct.length >= 16 ? { scope: s.scope, iv, ct } : null;
    } catch {
      return null;
    }
  }

  /**
   * Another copy's lists taken into an open store's (a backup, your other device): a note or entry
   * on both sides keeps the later change, one only in `lists` is added. The own-device sync's rule
   * before BUG-534 (array_by_id): a note deleted here that the other copy still holds comes back.
   */
  function takeIn(store, lists) {
    const into = (mine, theirs, stampOf) => {
      const byId = new Map(mine.map((it) => [it.id, it]));
      for (const it of theirs) {
        const here = byId.get(it.id);
        if (!here) mine.push(it);
        else if (stampOf(it) > stampOf(here)) Object.assign(here, it);
      }
    };
    into(store.notes, lists.notes, noteStamp);
    into(store.log, lists.log, entryStamp);
  }

  /**
   * A travelling record taken in, for identity `me` under `key` (null when no identity is open
   * here). 'merged': it is this identity's, opened with its key and merged into this browser's own
   * record by the store's read-merge-write save. 'kept': this browser kept no record of its identity,
   * so it is kept as it came, still sealed, and opens when that identity does. 'closed': this
   * browser keeps a record of its identity and the key to open the two is not here (another
   * identity's, or none open), or it does not open with this identity's key: nothing changed.
   * 'bad': not a record. 'failed': the browser refused the write.
   */
  async function importSealed(me, key, idb, sealed) {
    const row = sealedRow(sealed);
    if (!row || !idb) return 'bad';
    const mine = me ? await scopeOf(me) : null;
    if (row.scope === mine && key) {
      let lists = null;
      try {
        const plain = await root.crypto.subtle.decrypt({ name: 'AES-GCM', iv: row.iv }, key, row.ct);
        lists = listsOf(JSON.parse(new TextDecoder().decode(plain)));
      } catch { /* not this key's: below */ }
      if (!lists) return 'closed';
      const store = await openStore(me, key, idb);
      await store.load();
      const problem = store.problem();
      if (problem && problem.kind === 'unreadable') return 'failed';
      takeIn(store, lists);
      return (await store.save()) ? 'merged' : 'failed';
    }
    try {
      const db = await openDb(idb);
      if (await idbReq(db.transaction('parts', 'readonly').objectStore('parts').get(row.scope))) return 'closed';
      const tx = db.transaction('parts', 'readwrite');
      const done = txDone(tx);
      tx.objectStore('parts').put({ scope: row.scope, v: VERSION, iv: row.iv, ct: row.ct });
      await done;
      return 'kept';
    } catch {
      return 'failed';
    }
  }

  /** This browser's identity and notes key (pq-relay-auth.js), or nulls when none is open here. */
  async function here() {
    try {
      const id = typeof root.getPqIdentity === 'function' ? await root.getPqIdentity() : null;
      const key = id && typeof root.getPqNotesKey === 'function' ? await root.getPqNotesKey() : null;
      return { me: (id && id.dilithiumPublicHex) || null, key: key || null };
    } catch {
      return { me: null, key: null };
    }
  }

  const api = { VERSION, isId, clampNote, clampEntry, merged, noteStamp, entryStamp, body, listsOf, openStore, exportSealed, exportAllSealed, importSealed, takeIn, here };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.HosNotes = api;
})(typeof window !== 'undefined' ? window : globalThis);
