// A server's books as a browser holds them (docs/design/money-page.md, 2026-12-22): web/shared/books-desk.js,
// which asks the server and checks its answer, keeps the owner's own copy sealed, and publishes it.
//
// Run: node --test scripts/tests/books-desk-web.test.js
//
// What it proves:
//  1. An answer that is not signed as it says, or is too long, is refused and never drawn; "none" is none.
//  2. The owner's copy is kept sealed: nothing they typed is readable where it is stored.
//  3. A copy that does not open is set aside as it is, never written over; a store that fails is said.
//  4. Two pages open at once build on each other's lines.
//  5. Publishing signs the whole of the books, posts them once, and a refusal is told apart: not the owner,
//     refused for a reason, no answer. Nothing is posted that is not fit to be seen.
//
// HOS_WEB_DIR points it at another copy of web/. Seen red there 2026-12-22, each rule switched off in turn:
// any signature accepted, no limit on an answer, the words stored beside the sealed copy, nothing set aside, the
// copy not read again before an edit, no check before posting, the clock as it stands, and one word for every
// refusal.
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { fakeIdb } = require('./fake-idb.js');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');
const load = (...p) => import(pathToFileURL(path.join(WEB, 'shared', ...p)).href);
const FIX = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'server-books-v1.json'), 'utf8'));
const answered = (v, status = 200) => async () => new Response(typeof v === 'string' ? v : JSON.stringify(v), { status });

let made = null;
/** The modules, a key to sign with, and the sample signed by it. */
async function setup() {
  if (made) return made;
  const B = await load('server-books.js');
  const D = await load('books-desk.js');
  const { ml_dsa65, blake3 } = await load('vendor', 'noble-pq.bundle.js');
  const pair = ml_dsa65.keygen(new Uint8Array(32).fill(7));
  const identity = { dilithiumPublicHex: Buffer.from(pair.publicKey).toString('hex'), dilithiumSecret: pair.secretKey };
  const today = B.parseDate(FIX.today);
  const at = today * 86400000;
  const sign = (books, when = at) => B.signedSubmission(B.whole(books), when, { authorPublicKey: pair.publicKey, sign: async (m) => ml_dsa65.sign(m, pair.secretKey), blake3 });
  const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  made = { B, D, identity, today, at, sign, key, signed: await sign(FIX.books) };
  return made;
}
const item = (id, more) => ({ id, book: 'running', name: 'Sample line', paid_to_or_by: 'Sample Firm', in_or_out: 'out', amount: '2', currency: 'USD', usd_about: '', every: 'month', next_due: '', link: '', ended: '', replaced_by: '', ...more });

test('an answer is checked before anything of it is shown', async () => {
  const { D, signed, sign } = await setup();
  const ask = (v, status) => D.askServer(answered(v, status));
  const good = await ask({ books: signed });
  assert.equal(good.state, 'here');
  assert.equal(good.published.books.items.length, FIX.books.items.length);
  assert.deepEqual(await ask({ books: null }), { state: 'nothing' });
  assert.deepEqual(await ask({}, 404), { state: 'nothing' }, 'a server from before the books');
  assert.equal(await ask({}, 500), null, 'no answer to read: asked again later');
  assert.equal(await D.askServer(async () => { throw new Error('offline'); }), null);
  // The same signature under other books, a signature with one byte changed, and what is no object at all.
  const other = await sign({ ...FIX.books, books: FIX.books.books.map((k) => ({ ...k, title: k.title + '!' })) });
  const cut = Buffer.from(signed.signature_b64, 'base64');
  cut[100] ^= 1;
  for (const [what, v] of [['another payload', { ...signed, payload_b64: other.payload_b64 }], ['a changed signature', { ...signed, signature_b64: cut.toString('base64') }], ['a list', []], ['a word', 'books']]) {
    assert.deepEqual(await ask({ books: v }), { state: 'refused' }, what);
  }
  assert.deepEqual(await ask('{"books": '), { state: 'refused' });
  assert.deepEqual(await ask({ books: signed, padding: 'x'.repeat(600000) }), { state: 'refused' }, 'a flood is not read');
});

test("the owner's copy is sealed where it is kept, and comes back", async () => {
  const { D, today, key } = await setup();
  const idb = fakeIdb();
  const desk = new D.Desk(await D.openRecord('owner', key, idb), async () => ({ state: 'nothing' }));
  await desk.refresh();
  const { id } = await desk.edit({ do: 'save_book', line: { id: '', title: 'Zebra ledger', note: '', note_in: {}, counts_for_server: true, coin: '', covers: '', complete_since: '' } }, today);
  assert.match(id, /^[0-9a-f]{10}$/);
  assert.ok(desk.unpublished());
  const rows = [...idb.dbs.get('humanity_books').get('parts').values()];
  assert.equal(rows.length, 1);
  const kept = Buffer.from(rows[0].ct).toString('latin1') + JSON.stringify(rows[0]);
  assert.ok(!kept.includes('Zebra') && !kept.includes('owner'), 'neither the words nor whose they are');
  const again = new D.Desk(await D.openRecord('owner', key, idb), async () => ({ state: 'nothing' }));
  await again.refresh();
  assert.equal(again.working().books[0].title, 'Zebra ledger');
  // Another person in the same browser has a record of their own.
  const them = new D.Desk(await D.openRecord('someone', key, idb), async () => ({ state: 'nothing' }));
  await them.refresh();
  assert.equal(them.working().books.length, 0);
});

test('a copy that does not open is set aside, and a store that fails is said', async () => {
  const { D, today, key } = await setup();
  const idb = fakeIdb();
  const book = { id: '', title: 'First', note: '', note_in: {}, counts_for_server: true, coin: '', covers: '', complete_since: '' };
  const nothing = async () => ({ state: 'nothing' });
  const first = new D.Desk(await D.openRecord('owner', key, idb), nothing);
  await first.refresh();
  await first.edit({ do: 'save_book', line: book }, today);
  const parts = idb.dbs.get('humanity_books').get('parts');
  const before = structuredClone([...parts.values()][0]);
  // Opened with another key, as after a different recovery phrase.
  const otherKey = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  const second = new D.Desk(await D.openRecord('owner', otherKey, idb), nothing);
  await second.refresh();
  assert.equal(second.record.problem.kind, 'kept');
  await second.edit({ do: 'save_book', line: { ...book, title: 'Second' } }, today);
  assert.equal(parts.size, 2);
  assert.deepEqual(Buffer.from(parts.get(second.record.problem.key).ct), Buffer.from(before.ct), 'the old one is there as it was');
  // A store that takes nothing: the line is on the screen and the page says it is not kept.
  const full = new D.Desk({ problem: null, read: async () => null, write: async () => { throw new Error('the disk is full'); } }, nothing);
  await full.refresh();
  await full.edit({ do: 'save_book', line: book }, today);
  assert.equal(full.notSaved, 'the disk is full');
  assert.equal(full.working().books.length, 1);
});

test("two open pages build on each other's lines", async () => {
  const { D, today, key, signed } = await setup();
  const idb = fakeIdb();
  const ask = () => D.askServer(answered({ books: signed }));
  const page = async () => { const d = new D.Desk(await D.openRecord('owner', key, idb), ask); await d.refresh(); return d; };
  const [a, b] = [await page(), await page()];
  const one = await a.edit({ do: 'save_item', line: item('', { name: 'From the first page' }) }, today);
  const two = await b.edit({ do: 'save_item', line: item('', { name: 'From the second page' }) }, today);
  const ids = (await page()).working().items.map((i) => i.id);
  assert.ok(ids.includes(one.id) && ids.includes(two.id), 'both lines are in the copy');
  // Letting go of every edit is what is published again.
  await b.discard();
  assert.equal(b.unpublished(), false);
});

test('publishing signs the whole of it, once, and a refusal says which it was', async () => {
  const { B, D, identity, today, at, key, signed } = await setup();
  const posts = [];
  let reply = answered({ ok: true });
  const desk = new D.Desk(await D.openRecord('owner', key, fakeIdb()), () => D.askServer(answered({ books: signed })), (s) => { posts.push(s); return reply(); });
  await desk.refresh();
  await desk.edit({ do: 'save_item', line: item('') }, today);
  for (const [status, body, failed, why] of [[403, { error: 'Only the owner.' }, 'not_the_owner', 'Only the owner.'], [400, { error: 'A line is missing.' }, 'refused', 'A line is missing.'], [502, 'gateway', 'refused', '502']]) {
    reply = answered(body, status);
    assert.deepEqual(await desk.publish(identity, at + 1000), { failed, why });
    assert.ok(desk.unpublished(), 'a refused line is still the owner\'s');
  }
  reply = async () => { throw new Error('offline'); };
  assert.deepEqual(await desk.publish(identity, at + 1000), { failed: 'no_answer' });
  posts.length = 0;
  reply = answered({ ok: true });
  // A clock set back does not make the new books look older than the published ones.
  assert.deepEqual(await desk.publish(identity, at - 5000), { ok: true });
  assert.equal(posts.length, 1);
  const read = await D.askServer(answered({ books: posts[0] }));
  assert.equal(read.state, 'here');
  assert.ok(read.published.at > at);
  assert.equal(read.published.books.items.length, FIX.books.items.length + 1);
  assert.equal(desk.unpublished(), false);
  // What is not fit to be seen is stopped here: a coin's book without its note.
  posts.length = 0;
  const bad = B.whole(FIX.books);
  bad.books.find((k) => k.coin).note = '';
  await desk.keep({ books: bad, at: at + 10000, edited: true });
  const end = await desk.publish(identity, at + 20000);
  assert.ok(end.problem && end.problem.code, JSON.stringify(end));
  assert.equal(posts.length, 0);
});
