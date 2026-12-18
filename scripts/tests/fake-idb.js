// An in-memory IndexedDB with in-line keys (keyPath), enough for the stores the website keeps its sealed
// records in (web/shared/notes-store.js). Shared by scripts/tests/notes-web.test.js and
// scripts/tests/p2p-sync-own-devices.test.js (2026-12-18), so one browser's records can be copied to
// another's the way a backup file or your other device carries them.
//
// `dbs` is the databases by name, each a Map of store name to a Map of key to record, for a test to read
// what was really stored.

'use strict';

function fakeIdb() {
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
          createObjectStore: (s, opts) => { const m = new Map(); m.keyPath = opts && opts.keyPath; data.set(s, m); },
          // A transaction says it committed (oncomplete) once every request made in it has run.
          transaction: (s) => {
            const tx = {};
            let pending = 0;
            tx.objectStore = () => {
              const store = data.get(s);
              const op = (f) => {
                const r = {};
                pending++;
                later(() => {
                  r.result = f();
                  if (r.onsuccess) r.onsuccess();
                  if (--pending === 0) later(() => { if (tx.oncomplete) tx.oncomplete(); });
                });
                return r;
              };
              return {
                get: (k) => op(() => (store.has(k) ? structuredClone(store.get(k)) : undefined)),
                getAll: () => op(() => [...store.values()].map((v) => structuredClone(v))),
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

module.exports = { fakeIdb };
