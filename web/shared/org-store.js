// Where the Organisations page keeps its copy in this browser (rung 0, 2026-12-09;
// docs/reference/research/2026-12-08-org-round8/design.md, section 6 and D10): IndexedDB, database
// `humanity_orgs`, object store `parts`, one value per `<did>:<part>` ("body": the small changing state,
// the outbox, the pinned key cards and the read positions; "o:<org tag>:<object id>": ONE RECORD PER
// OBJECT, named by its object id, of the organisation whose BLAKE3 tag is <org tag>, sealed and put
// once, when stored, so nothing ever rewrites the whole copy and two tabs never overwrite each other's
// objects (BUG-494, BUG-514; X5 and section 6 of
// docs/reference/research/2026-12-08-org-round8/design.md, v16); "door": the organisation door's
// record, apart so its marks and named tags survive even when the body cannot be opened; "h:<when>:<id>":
// a handoff from a tab that does not keep the organisations, named and read by /shared/org-engine.js,
// rung 3w). Each value is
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

/** The part name of the object whose id is `objectId`, of the organisation whose tag is `tag`. An
 *  object's record is named by its object id, so a put is idempotent and two tabs never overwrite each
 *  other's objects (BUG-514: records named by position, "o:<tag>:<n>", let two tabs each write their
 *  own n-th object under one name, and a reload lost one for good). */
export function recordName(tag, objectId) { return 'o:' + tag + ':' + objectId; }
/** The object id a record's part name carries. */
export function recordId(part) { return part.slice(part.lastIndexOf(':') + 1); }

/** What a save writes (BUG-494, v16 X5): for each organisation of `logs` ({id: [submission]}, which
 *  only grow in a tab), a record {org, sub} for each object past those `saved` holds (a Map of
 *  organisation id to the object ids this tab stored, or found stored, in order), named by its object
 *  id (`idOf(sub)`; the page passes org-log.js objectIdOf), and for each organisation stored and no
 *  longer kept, its records to delete. `tagOf(id)` names an organisation's records. Returns {puts:
 *  [[part, value]], gone: [part], saved: the new Map}. */
export function recordsToSave(saved, logs, tagOf, idOf = (sub) => sub) {
  const puts = [];
  const gone = [];
  const next = new Map(saved);
  for (const id of Object.keys(logs)) {
    const log = logs[id] || [];
    const have = next.get(id) || [];
    if (have.length >= log.length) continue;
    const tag = tagOf(id);
    const ids = have.slice();
    for (let i = have.length; i < log.length; i++) {
      const oid = idOf(log[i]);
      puts.push([recordName(tag, oid), { org: id, sub: log[i] }]);
      ids.push(oid);
    }
    next.set(id, ids);
  }
  for (const [id, ids] of saved) {
    if (id in logs) continue;
    const tag = tagOf(id);
    for (const oid of ids) gone.push(recordName(tag, oid));
    next.delete(id);
  }
  return { puts, gone, saved: next };
}

/** The name of the lock whose holder keeps `did`'s organisations in this browser. */
export function writerLock(did) { return 'orgs:' + did; }

/** Hold the browser's lock `name` (navigator.locks: one holder at a time across every tab of this
 *  site) for as long as this page lives, so ONE tab keeps the organisations (X5, v17: "The state
 *  record has one writer"; BUG-514: two tabs each wrote their own copy and lost each other's objects
 *  and outbox items). `wait` false: only when it is free now; true: as soon as the holder lets it go
 *  (its tab closed). Resolves true once held, false when another tab holds it and `wait` is false.
 *  A browser without locks: true. */
export function holdWriter(nav, name, wait = false) {
  if (!nav || !nav.locks || typeof nav.locks.request !== 'function') return Promise.resolve(true);
  return new Promise((resolve) => {
    nav.locks
      .request(name, wait ? {} : { ifAvailable: true }, (lock) => {
        if (!lock) { resolve(false); return null; }
        resolve(true);
        return new Promise(() => {}); // held until the page closes
      })
      .catch(() => resolve(false));
  });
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
