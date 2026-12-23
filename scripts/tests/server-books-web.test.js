#!/usr/bin/env node
// A server's books, the web half (docs/design/money-page.md, 2026-12-22): web/shared/server-books.js
// against scripts/tests/fixtures/server-books-v1.json, which the Rust half
// (crates/humanity-protocol/src/server_books_tests.rs) is held to as well.
//
// Run: node scripts/tests/server-books-web.test.js
'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
// HOS_WEB_DIR reads another copy of web/, to see a rule switched off.
const load = (top, ...p) => import(pathToFileURL(top === 'web' && process.env.HOS_WEB_DIR ? path.join(process.env.HOS_WEB_DIR, ...p) : path.join(REPO, top, ...p)).href);
const FIX = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'server-books-v1.json'), 'utf8'));
const hex = (u8) => Buffer.from(u8).toString('hex');
const bytes = (h) => Uint8Array.from(Buffer.from(h, 'hex'));

/** The sample with one row of the fixture's changes made to it. */
function changed(books, change) {
  const out = JSON.parse(JSON.stringify(books));
  for (const c of change) {
    if (c.add) { out[c.list].push(c.add); continue; }
    const at = out[c.list].findIndex((l) => l.id === c.id);
    assert.ok(at >= 0, `the fixture names ${c.id}`);
    if (c.remove) out[c.list].splice(at, 1); else Object.assign(out[c.list][at], c.set);
  }
  return out;
}

let done = 0;
async function check(name, fn) {
  await fn();
  done += 1;
  console.log(`  ok  ${name}`);
}

(async () => {
  const B = await load('web', 'shared', 'server-books.js');
  const today = B.parseDate(FIX.today);
  const wasDay = B.parseDate(FIX.was_day);
  const sample = B.whole(FIX.books);

  await check('the sample is written as the same bytes and read back the same', () => {
    assert.equal(hex(B.encode(sample)), FIX.payload_hex);
    const read = B.decode(bytes(FIX.payload_hex), today);
    assert.equal(read.problem, undefined);
    assert.deepEqual(read.books, sample);
    assert.deepEqual(B.written(read.books), FIX.books);
  });

  await check('the editor changes unseen lines freely, and published ones only by marking them', async () => {
    const E = await load('web', 'shared', 'server-books-edit.js');
    const { blake3 } = await load('web', 'shared', 'vendor', 'noble-pq.bundle.js');
    const steps = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'server-books-edit-v1.json'), 'utf8')).steps;
    let b = sample;
    for (const s of steps) {
      let after;
      try {
        after = E.apply(b, sample, s.edit, s.new_id, today);
      } catch (e) {
        if (!(e instanceof E.Refused)) throw e;
        assert.deepEqual(e.problem, s.refusal, s.why);
        continue;
      }
      assert.equal(s.refusal, undefined, `${s.why}: it is refused`);
      const w = B.written(after);
      for (const [list, ids] of Object.entries(s.lines)) {
        for (const [id, want] of Object.entries(ids)) {
          const got = w[list].find((l) => l.id === id);
          assert.equal(got === undefined, want === null, `${s.why}: ${id}`);
          for (const [field, v] of Object.entries(want || {})) assert.deepEqual(got[field] ?? null, v, `${s.why}: ${id}.${field}`);
        }
      }
      assert.equal(hex(blake3(B.encode(after))), s.payload_blake3, `${s.why}: the whole of the books`);
      assert.equal(B.refusalAfter(sample, wasDay, after, today), null, `${s.why}: the server takes it`);
      b = after;
    }
    assert.ok(steps.length > 25 && steps.some((s) => s.refusal), 'the steps were walked');
    // Every line right and no list over its limit, and still more than one version holds.
    const big = B.whole(FIX.books);
    for (let n = 0; n < 1200; n++) big.entries.push({ ...sample.entries[5], id: `x${n}`, note: 'x'.repeat(200) });
    assert.throws(() => E.apply(big, B.empty(), { do: 'move_book', id: big.books[0].id, up: false }, '', today), (e) => e.problem.code === 'too_big');
  });

  await check('every line that is not right is refused, by its reason and its id', () => {
    for (const r of FIX.refused) {
      const b = B.whole(changed(FIX.books, r.change));
      assert.deepEqual(B.problem(b, today), { code: r.code, list: r.list, id: r.id }, r.why);
      assert.deepEqual(B.decode(B.encode(b), today).problem, { code: r.code, list: r.list, id: r.id }, `${r.why}, read from bytes`);
    }
    for (const a of FIX.allowed) assert.equal(B.problem(B.whole(changed(FIX.books, a.change)), today), null, a.why);
  });

  await check('bytes that are not the one form are refused', () => {
    for (const b of FIX.bytes) {
      const read = B.decode(bytes(b.hex), today);
      assert.equal(read.problem ? read.problem.code : null, b.code, b.why);
    }
    assert.equal(B.decode(new Uint8Array(B.PAYLOAD_MAX + 1), today).problem.code, 'too_big');
  });

  await check('more lines than the limits are refused, however small each one is', () => {
    const many = (list, n, line) => ({ ...sample, [list]: Array.from({ length: n }, (_, i) => ({ ...line, id: `x${i}` })) });
    const entry = { ...sample.entries[5] };
    assert.equal(B.problem(many('entries', B.ENTRIES_MAX, entry), today), null);
    assert.equal(B.problem(many('entries', B.ENTRIES_MAX + 1, entry), today).code, 'too_many');
    assert.equal(B.problem(many('holdings', B.HOLDINGS_MAX + 1, sample.holdings[0]), today).code, 'too_many');
    assert.equal(B.problem({ ...B.empty(), items: many('items', B.ITEMS_MAX + 1, sample.items[0]).items, books: sample.books }, today).code, 'too_many');
    assert.equal(B.problem({ ...B.empty(), books: many('books', B.BOOKS_MAX + 1, sample.books[0]).books }, today).code, 'too_many');
  });

  await check('a published line stays as it was: only a dated mark may be added', () => {
    for (const a of FIX.after) {
      const now = B.whole(changed(FIX.books, a.change));
      assert.deepEqual(B.refusalAfter(sample, wasDay, now, today), a.refusal, a.why);
      if (!a.refusal) assert.equal(B.problem(now, today), null, `${a.why}: right in itself too`);
    }
  });

  await check('a draft brought onto what is published never breaks that rule, and keeps what it adds', () => {
    for (const a of FIX.after) {
      const draft = B.whole(changed(FIX.books, a.change));
      const out = B.ontoPublished(sample, draft);
      const p = B.refusalAfter(sample, wasDay, out, today);
      // A mark with an impossible day is the draft's own and is refused, not hidden.
      if (a.why.includes('dated before')) assert.equal(p.code, 'mark', a.why); else assert.equal(p, null, a.why);
      if (!a.refusal) for (const list of ['items', 'entries', 'holdings', 'books']) assert.deepEqual(out[list], draft[list], `${a.why}: ${list}`);
    }
    // A draft made before another computer published: the lines it never saw are kept.
    const old = B.whole(changed(FIX.books, [{ list: 'entries', id: 'e-9', remove: true }, { list: 'holdings', id: 'h-1', remove: true }, { list: 'holdings', id: 'h-2', remove: true }, { list: 'books', id: 'prints', remove: true }]));
    const out = B.ontoPublished(sample, old);
    assert.equal(B.refusalAfter(sample, wasDay, out, today), null);
    assert.ok(out.books.some((b) => b.id === 'prints') && out.entries.some((e) => e.id === 'e-9'));
  });

  await check("a coin's book is never the server's money, and its sums stay in their own currencies", () => {
    const kept = (l) => l.book !== 'coin';
    const without = { ...sample, books: sample.books.filter((k) => !k.coin), entries: sample.entries.filter(kept), holdings: sample.holdings.filter(kept) };
    assert.deepEqual(B.ordinaryMonth(sample), B.ordinaryMonth(without));
    for (const way of ['in', 'out']) assert.equal(B.group(sample, 'running', way, today).total, B.group(without, 'running', way, today).total);
    const bars = B.coinBars(sample, 'coin');
    assert.deepEqual(bars, FIX.coin_bars);
    // In plain numbers: 0.2 SOL and 30 dollars for two promotions; the line with a zero too many is in neither.
    const paid = bars.find((x) => x.kind === 'promotions');
    assert.deepEqual([paid.count, paid.sums, paid.entries.length], [2, [['SOL', '0.2'], ['USD', '30']], 3]);
    const coin = sample.books.find((k) => k.coin);
    assert.notEqual(B.noteFor(coin, 'zh'), coin.note);
    assert.equal(B.noteFor(coin, 'fr'), coin.note, 'never nothing');
  });

  await check("a coin's commission and the server's own never mix, though the word is the same", () => {
    // The operator, 2026-12-23: the coin's fee is a commission, and a shop's may be one of the server's.
    const line = sample.items.find((i) => i.id === 'i-tips');
    const own = { ...sample, items: [...sample.items, { ...line, id: 'x', paid_to_or_by: 'Sample Store', kind: 'commission', amount: '2.50' }] };
    assert.equal(B.problem(own, today), null, "a shop's commission needs no new code");
    assert.equal(B.ordinaryMonth(own).in, B.ordinaryMonth(sample).in + 250);
    const income = (b) => B.group(b, 'running', 'in', today);
    assert.deepEqual(income(own).bars.find((x) => x.who === 'Sample Store').kinds, ['commission']);
    // Ten thousand times the coin's fee, and the server's figures are the same to the cent.
    const rich = { ...own, entries: own.entries.map((e) => (e.book === 'coin' && e.kind === 'commission' ? { ...e, amount: '12500', usd_then: '999999' } : e)) };
    assert.equal(B.problem(rich, today), null);
    assert.notDeepEqual(B.coinBars(rich, 'coin'), B.coinBars(own, 'coin'));
    assert.deepEqual([B.ordinaryMonth(rich), income(rich)], [B.ordinaryMonth(own), income(own)]);
  });

  await check('the kinds of income under a name: of the lines that stand, or of all when none does', () => {
    for (const k of FIX.kinds) {
      const b = B.whole(changed(FIX.books, k.change));
      const bars = k.book === 'coin' ? B.coinBars(b, k.book) : ['in', 'out'].flatMap((way) => B.group(b, k.book, way, today).bars);
      assert.deepEqual(bars.find((x) => x.who === k.who).kinds, k.kinds, k.why);
    }
  });

  await check('what is held: a trade says it too, and only the newest known of a thing can be old', () => {
    for (const id of ['coin', 'prints']) assert.deepEqual(B.held(sample, id, today), FIX.held[id], id);
    const b = { ...sample, holdings: sample.holdings.filter((h) => h.id !== 'h-3') };
    const h = B.held(b, 'coin', today);
    assert.deepEqual([h[0].as_of, h[0].stale, h[1].stale], ['2026-11-20', true, false], '32 days after the sale that left it');
    assert.equal(B.held(b, 'coin', today - 1)[0].stale, false);
  });

  await check('an ordinary month: a yearly bill is one twelfth, and only the books that count are in it', () => {
    assert.deepEqual(B.ordinaryMonth(sample), FIX.ordinary_month);
    // Said again in plain numbers, so the fixture is not its own judge: 43.21 a year, then 3.50, 22.31
    // and 8 a month go out; 11.40 and 4.02 come in. The other two books' money is not in it.
    assert.equal(FIX.ordinary_month.out, Math.round(4321 / 12 + 350 + 2231 + 800));
    assert.equal(FIX.ordinary_month.in, 1140 + 402);
    const noCount = B.whole(changed(FIX.books, [{ list: 'books', id: 'running', set: { counts_for_server: false } }]));
    assert.deepEqual(B.ordinaryMonth(noCount), { in: 0, out: 0 });
  });

  await check('the bars: one for each name on each side, their sums, shares and order', () => {
    for (const g of FIX.groups) {
      const got = B.group(sample, g.book, g.way, today);
      assert.deepEqual({ month: got.month, total: got.total, by_total: got.byTotal, bars: got.bars }, { month: g.month, total: g.total, by_total: g.by_total, bars: g.bars }, `${g.book} ${g.way}`);
    }
    const out = B.group(sample, 'running', 'out', today);
    const video = (g) => g.bars.filter((b) => b.who === 'Sample Video').length;
    assert.equal(video(out) + video(B.group(sample, 'running', 'in', today)), 2, 'a cost and an income of one name are two bars');
    // The whole of a yearly bill is in the history once, and the line with a zero too many is not in it.
    assert.equal(out.bars.find((b) => b.who === 'Sample Names').total, 4321);
    assert.equal(out.bars.find((b) => b.who === 'Sample Hosting').total, 1700 + 1700 + 2260);
    assert.equal(out.total, 4321 + 5660 + 6107);
    assert.deepEqual(B.byMonth(sample, out.bars.find((b) => b.who === 'Sample Hosting').entries), FIX.by_month);
  });

  await check('a share of a very large sum is still exact', () => {
    const line = (id, who, amount) => ({ ...sample.entries[5], id, paid_to_or_by: who, amount });
    const entries = [];
    for (let i = 0; i < 999; i++) entries.push(line(`a${i}`, 'Large', '10000000'));
    entries.push(line('b', 'Small', '10000000'));
    const g = B.group({ ...B.empty(), books: sample.books, entries }, 'running', 'out', today);
    assert.deepEqual(g.bars.map((b) => [b.who, b.share]), [['Large', 9990], ['Small', 10]]);
  });

  await check('the day something is next due, the amounts and their words', () => {
    for (const d of FIX.due) {
      const day = B.dueFrom({ ended: '', next_due: d.next_due, every: d.every }, today);
      assert.equal(day === null ? '' : B.dateString(day), d.due, `${d.next_due} every ${d.every}`);
    }
    for (const a of FIX.amounts) assert.equal(B.cents(a.text), a.cents, JSON.stringify(a.text));
    for (const d of FIX.dollars) assert.equal(B.dollars(d.cents), d.text);
    assert.equal(B.amountWords('1234567.5', 'EUR'), '1,234,567.5 EUR');
  });

  await check('"Paid" offers a payment and moves the next day on, and writes nothing itself', () => {
    const mail = sample.items.find((i) => i.id === 'i-mail');
    const before = JSON.stringify(sample);
    const e = B.paidEntry(mail, 'new', today);
    assert.deepEqual([e.date, e.amount, e.paid_to_or_by, e.regular_item], ['2026-11-30', '3.5', 'Sample Names', 'i-mail'], 'the day it was due, when that has passed');
    assert.equal(B.paidEntry(sample.items[0], 'new', today).date, FIX.today, 'today when it is paid early');
    assert.equal(B.dueAfterPaid(mail), '2026-12-30');
    assert.equal(B.dueAfterPaid(sample.items[0]), '2028-03-09');
    const tips = B.paidEntry(sample.items.find((i) => i.id === 'i-tips'), 'new-2', today);
    assert.equal(tips.kind, 'tips', 'money received is the kind its regular line is');
    assert.equal(JSON.stringify(sample), before);
    assert.equal(B.problem({ ...sample, entries: [...sample.entries, e, tips] }, today), null);
  });

  await check('a signed version is read only when its signature checks', async () => {
    const noble = await load('web', 'shared', 'vendor', 'noble-pq.bundle.js');
    const deps = { blake3: noble.blake3, pqVerify: async (pub, msg, sig) => noble.ml_dsa65.verify(sig, msg, pub) };
    const pair = noble.ml_dsa65.keygen(new Uint8Array(32).fill(7));
    const signer = { authorPublicKey: pair.publicKey, blake3: noble.blake3, sign: async (msg) => noble.ml_dsa65.sign(msg, pair.secretKey) };
    const at = today * 86400000 + 1000;
    const sub = await B.signedSubmission(sample, at, signer);
    const read = await B.readSubmission(sub, deps);
    assert.deepEqual(read.books, sample);
    assert.deepEqual([read.day, read.at, read.author], [today, at, hex(pair.publicKey)]);
    const other = await B.signedSubmission(B.whole(changed(FIX.books, [{ list: 'entries', id: 'e-6', set: { amount: '1' } }])), at, signer);
    assert.equal((await B.readSubmission({ ...sub, payload_b64: other.payload_b64 }, deps)).problem.code, 'signature', 'other numbers under the same signature');
    assert.equal((await B.readSubmission({ ...sub, created_at: at + 1 }, deps)).problem.code, 'signature', 'another day');
    assert.equal((await B.readSubmission(null, deps)).problem.code, 'signature');
    // Signed as it should be, and still not books: they belong to no space, channel or other object.
    const { buildSignedObject } = await load('web', 'shared', 'pq-object.js');
    for (const more of [{ spaceId: 'a' }, { channelId: 'a' }, { references: ['ab'.repeat(32)] }, { objectType: 'server_books_v2' }]) {
      const { submission } = await buildSignedObject({ objectType: B.OBJECT_TYPE, payload: B.encode(sample), createdAt: at, ...signer, ...more });
      assert.equal((await B.readSubmission(submission, deps)).problem.code, 'shape', JSON.stringify(more));
    }
    assert.equal((await B.readSubmission({ ...sub, payload_b64: 'A'.repeat(B.PAYLOAD_MAX * 2) }, deps)).problem.code, 'too_big');
  });

  console.log(`server-books-web: ${done} checks passed`);
})().catch((e) => { console.error(e); process.exit(1); });
