// Where the Organisations page keeps its copy in this browser (rung 0, 2026-12-09;
// docs/reference/research/2026-12-08-org-round8/design.md, section 6 and D10): IndexedDB, database
// `humanity_orgs`, object store `parts`, one value per `<did>:<part>` ("body": the small changing state,
// the outbox, the pinned key cards and the read positions; "o:<org tag>:<n>": ONE RECORD PER OBJECT,
// the n-th object stored of the organisation whose BLAKE3 tag is <org tag>, sealed and put once, when
// stored, so nothing ever rewrites the whole copy (BUG-494; X5 and section 6 of
// docs/reference/research/2026-12-08-org-round8/design.md, v16); "door": the organisation door's
// record, apart so its marks and named tags survive even when the body cannot be opened). Each value is
// {v: 1, iv, ct}: AES-256-GCM under window.getPqOrgsKey (HKDF-SHA-256 of the seed, info
// hum/orgs-web/v1), the iv and the ciphertext kept as BYTES (Uint8Array), never arrays of numbers
// (an array of numbers takes about three times the room: web/chat/chat-dm-store.js:186's
// `Array.from(ct)`, 23,520 bytes an entry against 8,549). IndexedDB holds far more than
// localStorage's 5 to 10 MB, which an organisation's copy outgrows. The page asks
// navigator.storage.persist() when it first saves, so the browser does not clear the copy under
// storage pressure, and says what the browser answered. Nothing is carried over from the earlier
// localStorage copy (no compatibility code before v1.0). scripts/tests/org-door-web.test.js.

export const DB_NAME = 'humanity_orgs';
export const STORE = 'parts';
export const DB_VERSION = 1;

const enc = new TextEncoder();
const dec = new TextDecoder();

export function partKey(did, part) { return did + ':' + part; }

/** Open (and on first use create) the database. `idb` is window.indexedDB. */
export function openDb(idb) {
  return new Promise((resolve, reject) => {
    const req = idb.open(DB_NAME, DB_VERSION);
    req.onupgradeneeded = () => { const db = req.result; if (!db.objectStoreNames.contains(STORE)) db.createObjectStore(STORE); };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

function inTx(db, mode, fn) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, mode);
    const req = fn(tx.objectStore(STORE));
    let out;
    if (req) req.onsuccess = () => { out = req.result; };
    tx.oncomplete = () => resolve(out);
    tx.onerror = () => reject(tx.error);
    tx.onabort = () => reject(tx.error);
  });
}

/** The stored value of `<did>:<part>`, or null. */
export async function getPart(db, did, part) { return (await inTx(db, 'readonly', (s) => s.get(partKey(did, part)))) || null; }
/** Store `box` as `<did>:<part>`. */
export function putPart(db, did, part, box) { return inTx(db, 'readwrite', (s) => s.put(box, partKey(did, part))); }
/** Store each [part, box] of `puts` and delete each part of `gone`, all in ONE transaction (the
 *  Organisations page's batch, BUG-494: the objects stored since the last write, each once, and the
 *  small state record). */
export function putParts(db, did, puts, gone = []) {
  return inTx(db, 'readwrite', (s) => {
    for (const [part, box] of puts) s.put(box, partKey(did, part));
    for (const part of gone) s.delete(partKey(did, part));
    return null;
  });
}

/** Every [part, value] of `<did>:<prefix>...`, in key order (IndexedDB orders keys as strings). `KR`
 *  is IDBKeyRange (a test passes its own). */
export function getRange(db, did, prefix, KR = globalThis.IDBKeyRange) {
  const lo = partKey(did, prefix);
  const range = KR.bound(lo, lo + '\uffff');
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, 'readonly');
    const s = tx.objectStore(STORE);
    const keys = s.getAllKeys(range);
    const vals = s.getAll(range);
    tx.oncomplete = () => resolve(keys.result.map((k, i) => [String(k).slice(did.length + 1), vals.result[i]]));
    tx.onerror = () => reject(tx.error);
    tx.onabort = () => reject(tx.error);
  });
}

/** The part name of the `n`-th object stored of the organisation whose tag is `tag` (zero-padded, so
 *  key order is the order stored). */
export function recordName(tag, n) { return 'o:' + tag + ':' + String(n).padStart(9, '0'); }

/** What a save writes (BUG-494, v16 X5): for each organisation of `logs` ({id: [submission]}, which
 *  only grow), a record {org, sub} for each object past `saved` (a Map of id to how many are stored),
 *  and for each organisation stored and no longer kept, its records to delete. `tagOf(id)` names an
 *  organisation's records. Returns {puts: [[part, value]], gone: [part], saved: the new Map}. */
export function recordsToSave(saved, logs, tagOf) {
  const puts = [];
  const gone = [];
  const next = new Map(saved);
  for (const id of Object.keys(logs)) {
    const log = logs[id] || [];
    const have = Math.min(next.get(id) || 0, log.length);
    if (have === log.length) continue;
    const tag = tagOf(id);
    for (let i = have; i < log.length; i++) puts.push([recordName(tag, i), { org: id, sub: log[i] }]);
    next.set(id, log.length);
  }
  for (const [id, n] of saved) {
    if (id in logs) continue;
    const tag = tagOf(id);
    for (let i = 0; i < n; i++) gone.push(recordName(tag, i));
    next.delete(id);
  }
  return { puts, gone, saved: next };
}

/** Seal `value` (JSON) under the AES-256-GCM `key`: {v: 1, iv, ct}, both Uint8Array. */
export async function seal(key, value, subtle = crypto.subtle) {
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const ct = new Uint8Array(await subtle.encrypt({ name: 'AES-GCM', iv }, key, enc.encode(JSON.stringify(value))));
  return { v: 1, iv, ct };
}
/** Open a sealed part; throws when it is not one or does not open under `key`. */
export async function unseal(key, box, subtle = crypto.subtle) {
  if (!box || box.v !== 1 || !(box.iv instanceof Uint8Array) || !(box.ct instanceof Uint8Array)) throw new Error('not_a_part');
  return JSON.parse(dec.decode(await subtle.decrypt({ name: 'AES-GCM', iv: box.iv }, key, box.ct)));
}

/** Ask the browser to keep this site's storage under pressure: 'granted', 'denied' or 'unavailable'. */
export async function askPersist(nav) {
  try {
    if (!nav || !nav.storage || typeof nav.storage.persist !== 'function') return 'unavailable';
    if (typeof nav.storage.persisted === 'function' && (await nav.storage.persisted())) return 'granted';
    return (await nav.storage.persist()) ? 'granted' : 'denied';
  } catch (_e) {
    return 'unavailable';
  }
}
