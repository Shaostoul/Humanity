// A8: org-keep.js `scope` is BLAKE3("hum/orgs-web/v1|scope|" + did), unkeyed, and a did:hum is public (signed
// profiles, directories, every note's sender). Anyone holding a copied `humanity_orgs` database and a list of
// dids confirms which identity keeps organisations in that browser, how many objects it holds (one record per
// object) and each record's size (an entry's size: a vote, a question with a long body, an invitation). The
// test "nothing in the database names the identity" (org-keep-web.test.js 3) only searches for the did's
// LETTERS, so it cannot see this. (The desktop's file name, BLAKE3("orgs\n" + identity hex), unkeyed, is the
// rung-1 twin.)
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { webcrypto } from 'node:crypto';
import { mods, world, keyOf, MIN, DAY } from './h7.mjs';
const REPO = process.env.REPO || 'C:/Humanity/.claude/worktrees/agent-a767f697d305a0043';
if (!globalThis.crypto) globalThis.crypto = webcrypto;
const keep = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-keep.js')).href);
const m = await mods();
const { org, blake3 } = m;
// A minimal stand-in IndexedDB (as the repo's test does).
function fakeIDB() {
  const dbs = new Map();
  const makeDb = () => { const stores = new Map(); return { stores, objectStoreNames: { contains: (n) => stores.has(n) }, createObjectStore: (n, o) => stores.set(n, { kp: o.keyPath, rows: new Map() }), transaction(n) { const st = stores.get(n); let pending = 0, ended = false; const tx = {}; const fin = () => setImmediate(() => { if (!ended && pending === 0) { ended = true; tx.oncomplete && tx.oncomplete(); } }); const req = (wk) => { const r = {}; pending++; setImmediate(() => { r.result = wk(); pending--; r.onsuccess && r.onsuccess(); fin(); }); return r; }; tx.objectStore = () => ({ get: (k) => req(() => structuredClone(st.rows.get(k))), put: (v) => { const c = structuredClone(v); return req(() => st.rows.set(c[st.kp], c)); }, delete: (k) => req(() => st.rows.delete(k)), getAll: () => req(() => [...st.rows.values()].map((x) => structuredClone(x))) }); fin(); return tx; } }; };
  return { dbs, open(name, v) { const r = {}; setImmediate(() => { let db = dbs.get(name); const fresh = !db; if (fresh) { db = makeDb(); dbs.set(name, db); } r.result = db; if (fresh && r.onupgradeneeded) r.onupgradeneeded(); r.onsuccess && r.onsuccess(); }); return r; } };
}
const raw = await webcrypto.subtle.importKey('raw', webcrypto.getRandomValues(new Uint8Array(32)), 'HKDF', false, ['deriveKey']);
const key = await webcrypto.subtle.deriveKey({ name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(0), info: new TextEncoder().encode('hum/orgs-web/v1') }, raw, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
const w = await world(m, {});
await w.enrol(0, 1, 'admin'); await w.enrol(0, 3); await w.enrol(0, 4);
await w.sign('Q', 0, { act: 'propose', motion: { kind: 'everyday', title: 'Sell the land to the developer?', body: 'x'.repeat(4000), closesAt: w.clock + DAY } });
const victimDid = org.didFor(keyOf(3), blake3);
const idb = fakeIDB();
const k = keep.openKeep(idb, victimDid, key, blake3);
await k.save({ outbox: [], parked: [] }, { [w.orgId]: w.subsOf(w.all()) });
// Another identity on the same browser.
const k2 = keep.openKeep(idb, org.didFor(keyOf(7), blake3), key, blake3);
await k2.save({}, {});
// The attacker: a copied database and a list of public dids.
const rows = [...idb.dbs.get(keep.DB_NAME).stores.get('records').rows.values()];
const candidates = [0, 1, 2, 3, 4, 5, 6, 7].map((n) => org.didFor(keyOf(n), blake3));
const scopeOf = (did) => [...blake3(new TextEncoder().encode('hum/orgs-web/v1|scope|' + did))].map((b) => b.toString(16).padStart(2, '0')).join('');
for (const did of candidates) {
  const mine = rows.filter((r) => r.scope === scopeOf(did));
  if (mine.length) console.log('identity', did, 'keeps', mine.length - 1, 'objects here; record sizes', mine.filter((r) => r.id[0] === 'o').map((r) => r.ct.length).sort((a, b) => b - a).join(','));
}
console.log('the victim was', victimDid);
