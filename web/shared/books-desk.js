// books-desk.js: a server's books as a browser holds them (docs/design/money-page.md, 2026-12-22): what
// this server publishes, asked for and checked here, and its owner's own copy with the edits not yet
// published. The twin of src/gui/server_books.rs, whose comments hold the why.
//
// READING. `GET /api/server-books` answers the owner's signed object, or null. Its signature, the limits
// and every line are checked before anything is drawn: an answer that does not pass is one plain line on
// the page, never figures.
//
// THE OWNER'S COPY is kept in this browser only, until they publish: IndexedDB `humanity_books`, store
// `parts`, one record per identity keyed by SHA-256 of `<identity>\nbooks`, its body AES-256-GCM (a fresh
// random 96-bit IV per save) under HKDF-SHA-256 of the seed with the info `hum/server-books-web/v1`
// (/shared/pq-relay-auth.js getPqBooksKey; docs/reference/cryptography.md). Every edit reads the record
// again first, so two open pages build on each other's lines. A record that does not open is never written
// over: it is copied, as it is, to a key of its own, and the copy starts empty.
//
// PUBLISHING signs the whole of the books with the owner's key and posts them to `POST /api/v2/objects`;
// the server takes them from its owner only, and only when every published line is still there.

import { empty, ontoPublished, problem, readSubmission, signedSubmission, whole, written } from './server-books.js';
import { apply, differs, Refused } from './server-books-edit.js';

/** The most of an answer that is read: the largest books as base64, with the key and the signature. */
const ANSWER_MAX = 512 * 1024;
const VERSION = 1;

/** The signature maths, loaded only when there is something to check or sign. */
const maths = () => import('./vendor/noble-pq.bundle.js');

/**
 * What this server publishes: {state: 'nothing'}, {state: 'here', published: {books, at, author}} or
 * {state: 'refused'}; null when there was no answer to read.
 */
export async function askServer(get = (url) => fetch(url, { cache: 'no-store' })) {
  let text;
  try {
    const res = await get('/api/server-books');
    if (res.status === 404) return { state: 'nothing' }; // A server from before the books.
    if (!res.ok) return null;
    text = await res.text();
  } catch {
    return null;
  }
  if (text.length > ANSWER_MAX) return { state: 'refused' };
  let answer;
  try { answer = JSON.parse(text); } catch { return { state: 'refused' }; }
  if (!answer || typeof answer !== 'object' || answer.books === undefined) return { state: 'refused' };
  if (answer.books === null) return { state: 'nothing' };
  try {
    const { ml_dsa65, blake3 } = await maths();
    const pqVerify = async (pub, msg, sig) => ml_dsa65.verify(sig, msg, pub);
    const read = await readSubmission(answer.books, { blake3, pqVerify });
    return read.problem ? { state: 'refused' } : { state: 'here', published: { books: read.books, at: read.at, author: read.author } };
  } catch {
    return { state: 'refused' };
  }
}

// ── The owner's record ───────────────────────────────────────────────────────────────────────────

const done = (req) => new Promise((resolve, reject) => {
  req.onsuccess = () => resolve(req.result);
  req.onerror = () => reject(req.error);
});
/** A transaction's end: resolves when it COMMITTED, rejects when it failed or was rolled back. */
const committed = (tx) => new Promise((resolve, reject) => {
  tx.oncomplete = () => resolve();
  tx.onerror = () => reject(tx.error || new Error('the browser refused the write'));
  tx.onabort = () => reject(tx.error || new Error('the browser rolled the write back'));
});

function openDb(idb) {
  const req = idb.open('humanity_books', 1);
  req.onupgradeneeded = () => {
    const db = req.result;
    if (!db.objectStoreNames.contains('parts')) db.createObjectStore('parts', { keyPath: 'scope' });
  };
  return done(req);
}

const hex = (u8) => Array.from(u8, (b) => b.toString(16).padStart(2, '0')).join('');

/** The copy a record's body holds, or null when it is not one. */
function copyOf(body) {
  if (!body || body.v !== VERSION) return null;
  if (!body.copy) return { copy: null };
  const { books, at, edited } = body.copy;
  if (!books || !['books', 'items', 'entries', 'holdings'].every((list) => Array.isArray(books[list]))) return null;
  return { copy: { books: whole(books), at: Number(at) || 0, edited: edited === true } };
}

/** This identity's record: read() and write(copy), and why it could not be read or kept. */
export async function openRecord(me, key, idb) {
  const scope = hex(new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(`${me}\nbooks`))));
  const db = await openDb(idb);
  const parts = (mode) => db.transaction('parts', mode).objectStore('parts');
  const record = {
    /** null, {kind: 'kept', key} (set aside, unchanged) or {kind: 'unreadable', why} (nothing is written). */
    problem: null,
    async read() {
      let row;
      try { row = await done(parts('readonly').get(scope)); } catch (e) {
        record.problem = { kind: 'unreadable', why: String((e && e.message) || e) };
        return null;
      }
      if (!row) return null;
      try {
        const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: new Uint8Array(row.iv) }, key, new Uint8Array(row.ct));
        const body = copyOf(JSON.parse(new TextDecoder().decode(plain)));
        if (body) return body.copy;
      } catch { /* It did not open: set aside, below. */ }
      try {
        const aside = `${scope}:unreadable-${Math.floor(Date.now() / 1000)}`;
        const tx = db.transaction('parts', 'readwrite');
        const end = committed(tx);
        tx.objectStore('parts').put({ ...row, scope: aside });
        tx.objectStore('parts').delete(scope);
        await end;
        record.problem = { kind: 'kept', key: aside };
      } catch (e) {
        record.problem = { kind: 'unreadable', why: String((e && e.message) || e) };
      }
      return null;
    },
    async write(copy) {
      if (record.problem && record.problem.kind === 'unreadable') throw new Error(record.problem.why);
      const iv = crypto.getRandomValues(new Uint8Array(12));
      const body = { v: VERSION, copy: copy && { books: written(copy.books), at: copy.at, edited: copy.edited } };
      const ct = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, new TextEncoder().encode(JSON.stringify(body))));
      const tx = db.transaction('parts', 'readwrite');
      const end = committed(tx);
      tx.objectStore('parts').put({ scope, v: VERSION, iv, ct });
      await end;
    },
  };
  return record;
}

/** A line's own id: ten hex digits, which among two thousand lines is one of a kind. */
const newId = () => hex(crypto.getRandomValues(new Uint8Array(5)));

/** What the owner's editor works on (server_books.rs `ServerBooks`). */
export class Desk {
  /** `record` as openRecord gives it, `ask` as askServer, `send` posts a submission and gives the Response. */
  constructor(record, ask = askServer, send = post) {
    this.record = record;
    this.ask = ask;
    this.send = send;
    /** askServer's answer; 'waiting' until there is one. */
    this.shown = { state: 'waiting' };
    /** The owner's own copy: {books, at, edited}, or null. */
    this.own = null;
    /** Why the last write failed, or null. */
    this.notSaved = null;
  }

  /** Ask the server and read the copy kept here. */
  async refresh() {
    const [answer, own] = await Promise.all([this.ask(), this.record.read()]);
    if (answer) this.shown = answer;
    if (!this.notSaved) this.own = own;
  }

  published() { return this.shown.state === 'here' ? this.shown.published : { books: empty(), at: 0, author: '' }; }

  /** The books the owner works on: what is published, with what this browser adds. */
  working() {
    const p = this.published();
    return this.own && (this.own.edited || this.own.at > p.at) ? ontoPublished(p.books, this.own.books) : p.books;
  }

  /** Is there something to publish here? */
  unpublished() { return differs(this.working(), this.published().books); }

  async keep(own) {
    this.own = own;
    try {
      await this.record.write(own);
      this.notSaved = null;
    } catch (e) {
      this.notSaved = String((e && e.message) || e);
    }
  }

  /** One change to the owner's copy, made on what any other open page kept. The new line's id, or the
   * problem: {id} or {problem}. */
  async edit(change, today) {
    if (!this.notSaved) this.own = await this.record.read();
    const id = newId();
    const was = this.working();
    try {
      const books = apply(was, this.published().books, change, id, today);
      if (differs(books, was)) await this.keep({ books, at: Math.max(this.published().at, this.own ? this.own.at : 0), edited: true });
      return { id };
    } catch (e) {
      if (e instanceof Refused) return { problem: e.problem };
      throw e;
    }
  }

  /** Let go of every edit: the working copy is what is published again. */
  discard() { return this.keep(null); }

  /**
   * Sign the working books with `identity` (pq-relay-auth.js getPqIdentity) and send them: {ok: true},
   * {problem} when they are not fit to be sent, or {failed: 'not_the_owner' | 'refused' | 'no_answer', why}.
   */
  async publish(identity, now = Date.now()) {
    const books = this.working();
    const at = Math.max(now, this.published().at + 1); // A clock set back does not make it look older.
    const bad = problem(books, Math.floor(at / 86400000));
    if (bad) return { problem: bad };
    const { ml_dsa65, blake3 } = await maths();
    const authorPublicKey = Uint8Array.from(identity.dilithiumPublicHex.match(/../g), (h) => parseInt(h, 16));
    const submission = await signedSubmission(books, at, { authorPublicKey, sign: async (msg) => ml_dsa65.sign(msg, identity.dilithiumSecret), blake3 });
    let res;
    try { res = await this.send(submission); } catch { return { failed: 'no_answer' }; }
    if (!res.ok) {
      let why = String(res.status);
      try { const said = JSON.parse(await res.text()); if (said && typeof said.error === 'string') why = said.error.slice(0, 200); } catch { /* its number says it */ }
      // It may have been refused for a newer version from another of the owner's devices.
      const answer = await this.ask();
      if (answer) this.shown = answer;
      return { failed: res.status === 403 ? 'not_the_owner' : 'refused', why };
    }
    this.shown = { state: 'here', published: { books, at, author: identity.dilithiumPublicHex } };
    await this.keep({ books, at, edited: false });
    return { ok: true };
  }
}

const post = (submission) => fetch('/api/v2/objects', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(submission) });
