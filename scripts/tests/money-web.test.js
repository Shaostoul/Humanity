// The Money part of the Donate page, its address /money, and the owner's editor (docs/design/money-page.md,
// 2026-12-22), as a person meets them: web/shared/money-view.js, web/pages/donate-app.js,
// web/pages/money-app.js and web/pages/server-settings-books.js in a real headless browser, over the
// invented sample of fixtures/server-books-v1.json. The app's twins: src/gui/pages/money.rs and
// src/gui/pages/server_settings/books.rs, whose own tests hold the same rules.
//
// Run: node --test scripts/tests/money-web.test.js
//
// What it proves:
//  1. /money opens the Donate page at the Money part, clear of the top bar, and /money#<name> at that bar.
//  2. A server that publishes none shows no Money part and no button to it; books whose signature is wrong
//     are one plain line and no figure.
//  3. The page's order and sums: the ordinary month counts only the books that count for the server, every
//     book's note is above its figures, a coin's book is last and never in a total or a share.
//  4. A bar opens in steps, says so to a screen reader, keeps the keyboard, and its share is in words; a
//     corrected payment is struck through and says why; a paid promotion says it is no cost of the server.
//  5. A long history is drawn in pieces, and what an owner typed is text, never markup.
//  6. Only the owner has the editor. What they write stays in this browser until Publish, which is only under
//     the page as others will see it. Nothing can be attached.
//  7. A line that falls due offers its usual amount and writes nothing by itself.
//  8. Words about a coin that read as a promise are pointed out; what is paid around a coin offers its names
//     to no other book.
//  9. Money that came in says what kind of income it is, in the coin's part too, where it still counts in no
//     total; a kind this site has no words for is never its bare id. The owner chooses it from
//     data/donate/income_kinds.json, chosen by nobody beforehand, and a line of income without one is refused.
//
// All but the first half of 8 need a browser, and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points it at another copy of web/. Each test was seen red there 2026-12-22 with its rule switched
// off: the name dropped from the address, a refused answer drawn, the part shown before there is one, the books in
// the order they were written, a coin's note under its figures, every book counted, no line struck through, the
// keyboard let go, a promotion with no word of whose money it is, a history drawn whole, typed words as markup,
// one language for every note, the editor for everybody, Publish beside the lines, a refusal taken for a yes, a due
// line written by itself, no word about promises, and a coin's names offered everywhere.
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const H = require('./money-page-harness.js');

const { FIX, skip } = H;
const EN = JSON.parse(require('node:fs').readFileSync(require('node:path').join(__dirname, '..', '..', 'data', 'i18n', 'en.json'), 'utf8'));
const W = EN.books_admin;
const copy = (v) => JSON.parse(JSON.stringify(v));
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
test.after(H.close);

const drawn = () => !document.getElementById('money').hidden && !!document.querySelector('#money .money-bar');
async function money(url, width, books, opts) {
  const p = await H.open(url, width, { answer: await H.signed(books || FIX.books), ...opts });
  await p.until('the Money part', drawn);
  return p;
}
/** Press the bar or button of the Money part that says `words` in the book called `title`. */
const press = (p, title, words) => p.run(([k, w]) => {
  const card = [...document.querySelectorAll('.money-card')].find((c) => c.querySelector('h3').textContent === k);
  const b = [...card.querySelectorAll('button')].find((x) => x.textContent.includes(w));
  if (!b) throw new Error('no button ' + w + ' in ' + card.textContent);
  b.focus();
  b.click();
}, [title, words]);
const RUNNING = 'Running the example server';
const COIN = "The example owner's sample coin";

test('/money opens the Donate page at the Money part, and at the bar it names', { skip }, async () => {
  for (const width of [1280, 412]) {
    const p = await money('/money', width);
    const at = await p.until('the Money part in the window', () => {
      const r = document.querySelector('.money-title').getBoundingClientRect();
      const top = document.elementFromPoint(r.left + 5, r.top + r.height / 2);
      return r.top >= 0 && r.top < innerHeight / 2 && top && top.closest('.money-title') && { path: location.pathname, hash: location.hash };
    });
    assert.deepEqual(at, { path: '/donate', hash: '#money' });
  }
  const p = await money('/money#Sample%20Hosting', 1280);
  const bar = await p.until('the named bar open', () => {
    const b = document.querySelector('#money .money-bar[aria-expanded="true"]');
    return b && b.getBoundingClientRect().top >= 0 && b.getBoundingClientRect().bottom < innerHeight && b.textContent;
  });
  assert.match(bar, /^Sample Hosting/);
  // The way down from the top of the page, for whoever came another way.
  assert.equal(await p.run(() => { const a = document.getElementById('money-jump'); return a.hidden ? '' : a.getAttribute('href'); }), '#money');
});

test('a server that publishes none shows no Money part, and books that do not check out are never drawn', { skip }, async () => {
  const seen = () => ({ part: document.getElementById('money').hidden, jump: document.getElementById('money-jump').hidden, words: document.getElementById('money').textContent });
  const rest = () => !!document.querySelector('#faq-list > *, .donate-section:not([hidden]) .hos-card');
  for (const opts of [{ answer: null }, { status: 404 }, { status: 500 }]) {
    const p = await H.open('/donate#money', 1280, opts);
    await p.until('the rest of the page', rest);
    await wait(300);
    const s = await p.run(seen);
    assert.deepEqual([s.part, s.jump], [true, true], JSON.stringify(opts));
  }
  const good = await H.signed(FIX.books);
  const other = copy(FIX.books);
  other.entries[0].amount = '1';
  const p = await H.open('/donate', 1280, { answer: { ...good, payload_b64: (await H.signed(other)).payload_b64 } });
  await p.until('the refusal', () => !document.getElementById('money').hidden);
  const s = await p.run(seen);
  assert.equal(s.jump, true);
  assert.doesNotMatch(s.words, /\$|Sample/);
  assert.equal(s.words, EN.books.page_refused);
});

test('the order, the notes above the figures, and what counts', { skip }, async () => {
  // Written down with the coin's book first and the server's own last.
  const books = copy(FIX.books);
  books.books.reverse();
  const p = await money('/donate', 1280, books);
  const cards = await p.run(() => [...document.querySelectorAll('#money .money-card')].map((c) => {
    const first = (sel) => { const e = c.querySelector(sel); return e ? [...c.querySelectorAll('*')].indexOf(e) : -1; };
    return { title: c.querySelector('h3').textContent, note: first('.money-note'), figure: first('.money-bar, .money-small, .money-list'), size: c.querySelector('.money-note') && getComputedStyle(c.querySelector('.money-note')).fontSize, bar: c.querySelector('.money-bar') && getComputedStyle(c.querySelector('.money-bar')).fontSize, text: c.innerText, shares: [...c.querySelectorAll('.money-bar')].map((b) => b.style.getPropertyValue('--share')) };
  }));
  assert.deepEqual(cards.map((c) => c.title), ['In an ordinary month', RUNNING, "The example owner's sample prints", "The example owner's garden stall", COIN]);
  const at = FIX.ordinary_month;
  assert.ok(cards[0].text.includes('$' + at.in / 100) && cards[0].text.includes('$' + at.out / 100), 'only the books that count: ' + cards[0].text);
  for (const c of cards.slice(2)) {
    assert.ok(c.note >= 0 && c.note < c.figure, c.title + ': its note is above every figure');
    assert.equal(c.size, c.bar, c.title + ': and as large as they are');
  }
  const coin = cards[4];
  assert.match(coin.text, /That money is their own[\s\S]*Nothing here counts in what this server costs or receives[\s\S]*Which wallets these figures count: Every wallet the example owner uses[\s\S]*every line since 1 October 2026/);
  // The page's own words are a paragraph of their own, never one more line of the owner's note.
  assert.ok(await p.run(() => { const n = document.querySelector('.money-note + p'); return n.getBoundingClientRect().top - n.previousElementSibling.getBoundingClientRect().bottom; }) > 12);
  assert.deepEqual(coin.shares, ['', '', '', '', ''], 'no share of anything');
  assert.doesNotMatch(coin.text, /ordinary month|%|so far/);
  assert.match(coin.text, /Paid promotions\s+0\.2 SOL and \$30 paid in all\. Promotions: 2/);
  assert.match(coin.text, /Bought SMPL\s+150,000 SMPL for 0\.4 SOL\. Purchases: 1\s+Sold SMPL\s+100,000\.5 SMPL for 0\.3 SOL\. Sales: 1/);
  // Costs and income are two groups; one firm that is both is a bar in each.
  assert.match(cards[1].text, /Costs[\s\S]*Sample Video[\s\S]*Income[\s\S]*Sample Video/);
  // The filled length says what the words say.
  const bars = await p.run(() => [...document.querySelectorAll('#money .money-bar.out, #money .money-bar.in')].map((b) => [parseFloat(b.style.getPropertyValue('--share')), b.innerText]));
  for (const [length, words] of bars) assert.equal(Number(/(\d+)%/.exec(words)[1]), Math.round(length), words);
});

test('a bar opens in steps, and a corrected line and a paid promotion say what they are', { skip }, async () => {
  const p = await money('/donate', 1280);
  const inside = (title) => p.run((k) => { const c = [...document.querySelectorAll('.money-card')].find((x) => x.querySelector('h3').textContent === k); return { text: [...c.querySelectorAll('.money-open')].map((o) => o.innerText).join('\n'), struck: [...c.querySelectorAll('s')].map((s) => s.textContent), focus: document.activeElement.dataset.moneyKey || '', open: [...c.querySelectorAll('.money-bar')].map((b) => b.getAttribute('aria-expanded')) }; }, title);
  assert.equal((await inside(RUNNING)).text, '');
  await press(p, RUNNING, 'Sample Hosting');
  let s = await inside(RUNNING);
  assert.match(s.text, /Coming up[\s\S]*19\.25 EUR a month \(about \$22\.31\)\s+next due 1 January 2027[\s\S]*All payments \(4\)/);
  assert.doesNotMatch(s.text, /June 2026:/, 'the payments are one step further');
  assert.equal(s.open.filter((o) => o === 'true').length, 1);
  assert.match(s.focus, /Sample Hosting$/, 'the keyboard stays on the bar');
  await press(p, RUNNING, 'All payments (4)');
  s = await inside(RUNNING);
  assert.match(s.text, /July 2026: \$22\.60[\s\S]*June 2026: \$17\b[\s\S]*May 2026: \$17\b/, 'newest first, a total a month, the corrected line in none');
  assert.deepEqual(s.struck, ['The server', '$170']);
  assert.match(s.text, /Corrected on 3 June 2026: a newer line took its place, so this one is not counted\./);
  assert.match(s.focus, /#payments$/);
  await press(p, RUNNING, 'Sample Hosting');
  assert.equal((await inside(RUNNING)).text, '', 'and closes');
  await press(p, COIN, 'Paid promotions');
  s = await inside(COIN);
  assert.match(s.text, /own money[\s\S]*not a cost of this server[\s\S]*30 October 2026[\s\S]*Sample Group[\s\S]*has not said that the post itself says[\s\S]*12 October 2026[\s\S]*Sample Channel[\s\S]*Open the post[\s\S]*says the post itself says it was paid for/);
  const link = await p.run(() => { const a = [...document.querySelectorAll('.money-open a')].pop(); return [a.href, a.target, a.rel]; });
  assert.deepEqual(link, ['https://social.example/sample-channel/12', '_blank', 'noopener noreferrer nofollow']);
  // Every control says what it does, and nothing is a trap for the pointer: no button inside another.
  const bad = await p.run(() => [...document.querySelectorAll('#money button, #money a')].filter((b) => !b.dataset.tipDesc || b.dataset.tipDesc === b.dataset.i18nTip || b.parentElement.closest('button, a')).map((b) => b.outerHTML));
  assert.deepEqual(bad, []);
});

test('money that came in says what kind it is, and a coin\'s fee adds to nothing', { skip }, async () => {
  const books = copy(FIX.books);
  books.items.find((i) => i.id === 'i-video-in').kind = 'raffle';
  const p = await money('/donate', 412, books);
  const bars = () => p.run(() => Object.fromEntries([...document.querySelectorAll('.money-bar')].map((b) => [
    (b.className.match(/\b(in|out)\b/) || ['coin'])[0] + ' ' + b.querySelector('.money-name').textContent, [...b.querySelectorAll('.money-line .money-small')].map((s) => s.textContent).join()])));
  const seen = await bars();
  assert.equal(seen['in Sample Tips'], EN.books.kind_tips);
  assert.equal(seen['in Sample Video'], EN.books.kind_unknown, 'an id with no words is not shown as it is');
  assert.equal(seen['out Sample Video'], '', 'a cost has no kind');
  assert.equal(seen['in Sample Gallery'], EN.books.kind_commission + ' and ' + EN.books.kind_other);
  assert.equal(seen['coin Sample Launchpad'], EN.books.kind_commission);
  assert.doesNotMatch(await p.run(() => document.getElementById('money').innerText), /raffle/);

  // Open: the sentence for each kind, and with two of them each line says its own.
  const PRINTS = "The example owner's sample prints";
  const open = (title) => p.run((k) => [...document.querySelectorAll('.money-card')].find((c) => c.querySelector('h3').textContent === k).querySelector('.money-open').innerText, title);
  await press(p, PRINTS, 'Sample Gallery');
  const text = await open(PRINTS);
  assert.ok(text.includes(EN.books.kind_commission_what) && text.includes(EN.books.kind_other_what), text);
  await press(p, PRINTS, 'All payments (2)');
  assert.match(await open(PRINTS), /Its part of a sale\s+Commission\s+\$3\.05[\s\S]*Prints sold\s+Other income\s+2\.345 KWD/);
  await press(p, RUNNING, 'Sample Tips');
  await press(p, RUNNING, 'All payments (2)');
  assert.doesNotMatch(await open(RUNNING), /Monthly supporters\s+Tips/, 'said once, on the bar, when it is one kind');
  await press(p, COIN, 'Sample Launchpad');
  assert.ok((await open(COIN)).includes(EN.books.kind_commission_what));

  // Two kinds of regular income under one name: each of them says its own as well.
  const two = copy(FIX.books);
  two.items.find((i) => i.id === 'i-video-in').paid_to_or_by = 'Sample Tips';
  const r = await money('/donate', 412, two);
  await press(r, RUNNING, 'Sample Tips');
  assert.match(await r.run(() => document.querySelector('.money-open').innerText), /Monthly supporters\s+Tips\s+\$11\.40[\s\S]*Adverts\s+Ad income\s+\$4\.02|Adverts\s+Ad income\s+\$4\.02[\s\S]*Monthly supporters\s+Tips\s+\$11\.40/);

  // The coin's commission taken away changes nothing above its own part.
  const above = () => p.run((k) => [...document.querySelectorAll('.money-card')].map((c) => c.innerText).filter((x) => !x.startsWith(k)), COIN);
  const was = await above();
  assert.equal(was.length, 4);
  books.entries = books.entries.filter((e) => !(e.book === 'coin' && e.kind));
  const q = await money('/donate', 412, books);
  await press(q, PRINTS, 'Sample Gallery');
  await press(q, PRINTS, 'All payments (2)');
  await press(q, RUNNING, 'Sample Tips');
  await press(q, RUNNING, 'All payments (2)');
  assert.deepEqual(await q.run((k) => [...document.querySelectorAll('.money-card')].map((c) => c.innerText).filter((x) => !x.startsWith(k)), COIN), was);
});

test('a long history comes in pieces, and typed words are never markup', { skip }, async () => {
  const books = copy(FIX.books);
  const nasty = '<img src=x onerror="window.__ran=1">';
  books.books[0].title = nasty;
  books.entries = Array.from({ length: 120 }, (_, n) => ({ id: 'n' + n, book: 'running', date: `2026-0${1 + (n % 9)}-1${n % 9}`, name: nasty, paid_to_or_by: 'Sample Firm', in_or_out: 'out', amount: '1', currency: 'USD' }));
  const p = await money('/donate', 412, books);
  await press(p, nasty, 'Sample Firm');
  await press(p, nasty, 'All payments (120)');
  const lines = () => document.querySelectorAll('.money-open .money-line').length;
  assert.equal(await p.run(lines), 50);
  await press(p, nasty, 'Show more');
  assert.equal(await p.run(lines), 100);
  const s = await p.run(() => ({ ran: window.__ran || 0, img: document.querySelectorAll('#money img').length, wide: document.documentElement.scrollWidth, small: [...document.querySelectorAll('#money button')].filter((b) => b.getBoundingClientRect().height < 44).length }));
  assert.deepEqual(s, { ran: 0, img: 0, wide: 412, small: 0 }, 'on a phone: nothing runs off the side, every button is a finger tall');
});

test('a note is read in the reader\'s language, or as it was written', { skip }, async () => {
  const p = await money('/donate', 412, null, { lang: 'zh' });
  const notes = await p.run(() => [...document.querySelectorAll('#money .money-note')].map((n) => n.textContent));
  const coin = FIX.books.books.find((k) => k.coin);
  assert.equal(notes[2], coin.note_in.zh, 'both paragraphs of it');
  assert.equal(notes[0], FIX.books.books[1].note, 'a book with no Chinese note shows the one it has');
});

/** The owner's editor, ready. */
async function editor(width, opts) {
  const p = await H.open('/server-settings', width, { role: 'owner', ...opts });
  await p.until('the editor', () => document.querySelector('#books-admin [data-books-key]'));
  return p;
}
const type = (p, label, words) => p.run(([l, w]) => {
  const f = [...document.querySelectorAll('.books-field')].find((x) => !x.hidden && x.firstChild.textContent === l);
  if (!f) throw new Error('no box ' + l + ' among ' + [...document.querySelectorAll('.books-field')].map((x) => x.firstChild.textContent).join(' | '));
  const box = f.querySelector('input, textarea');
  box.value = w;
  box.dispatchEvent(new Event('input', { bubbles: true }));
}, [label, words]);
/** Press the editor's button that says `words`, and wait until the editor has drawn what came of it. */
const push = (p, words) => p.run(async ([w, publishing]) => {
  const box = document.getElementById('books-admin');
  const all = [...box.querySelectorAll('button')];
  const b = all.find((x) => x.textContent === w);
  if (!b) throw new Error('no button ' + w + ' among ' + all.map((x) => x.textContent).join(' | '));
  let drawn = 0;
  const watch = new MutationObserver(() => { drawn = performance.now(); });
  watch.observe(box, { childList: true, subtree: true });
  b.click();
  // An edit is sealed before it is drawn, and a slow computer takes its time over both.
  for (let i = 0; i < 200 && !(drawn && performance.now() - drawn > 250 && !box.textContent.includes(publishing)); i++) await new Promise((r) => setTimeout(r, 50));
  watch.disconnect();
  if (!drawn) throw new Error('pressing ' + w + ' drew nothing');
}, [words, W.publishing]);
const admin = (p) => p.run(() => document.getElementById('books-admin').innerText);
const posts = (p) => p.run(() => window.__server.posts);
const has = (p, words) => p.run((w) => [...document.querySelectorAll('#books-admin button')].some((b) => b.textContent === w), words);

test('only the owner has the editor', { skip }, async () => {
  for (const role of ['admin', 'mod', 'member', '']) {
    const p = await H.open('/server-settings', 1280, { role, answer: await H.signed(FIX.books) });
    const said = await p.until('what it says', () => document.getElementById('books-admin').innerText);
    assert.match(said, /owner/i, role);
    assert.equal(await p.run(() => document.querySelectorAll('#books-admin button, #books-admin input').length), 0, role);
  }
});

test('the owner writes a book, sees it as others will, and only then publishes it', { skip }, async () => {
  const p = await editor(1280);
  assert.match(await admin(p), /names[\s\S]*order[\s\S]*card/i, 'the warning about what never to put here');
  await push(p, W.add_book);
  assert.equal(await p.run(() => document.querySelector('.books-form input').value), 'Running this server');
  await push(p, W.add);
  await push(p, W.add_cost);
  await push(p, W.add);
  assert.ok(await p.run(() => !!document.querySelector('.books-form .warn')), 'an empty line is not taken, and says why');
  await type(p, W.who_out, 'Sample Firm');
  await type(p, W.what_for, 'The server');
  await type(p, W.amount, '12.5');
  await push(p, W.add);
  assert.match(await admin(p), /Sample Firm: The server[\s\S]*\$12\.50 a month/);
  assert.equal(await has(p, W.publish), false, 'no Publish beside the lines');
  assert.deepEqual(await posts(p), []);
  assert.equal(await p.run(() => document.querySelectorAll('#books-panel input[type=file]').length), 0, 'nothing can be attached');
  const bare = await p.run(() => [...document.querySelectorAll('#books-admin button, #books-admin input, #books-admin textarea')].filter((b) => !b.dataset.tipDesc || b.dataset.tipDesc === b.dataset.i18nTip).map((b) => b.outerHTML));
  assert.deepEqual(bare, [], 'every control has its hint');

  await push(p, W.preview);
  assert.match(await admin(p), /In an ordinary month, \$0 comes in|costs \$12\.50|\$12\.50/);
  assert.equal(await p.run(() => document.querySelectorAll('#books-admin .money-part .money-bar').length), 1);
  await push(p, W.publish);
  await p.until('the answer', () => window.__server.posts.length);
  await wait(300);
  assert.match(await admin(p), /\/money/, 'it says where people find it');
  const B = await H.load('shared', 'server-books.js');
  const { ml_dsa65, blake3 } = await H.load('shared', 'vendor', 'noble-pq.bundle.js');
  const sent = await posts(p);
  assert.equal(sent.length, 1);
  const read = await B.readSubmission(sent[0], { blake3, pqVerify: async (pub, msg, sig) => ml_dsa65.verify(sig, msg, pub) });
  assert.equal(read.problem, undefined);
  assert.deepEqual([read.books.books[0].title, read.books.items[0].amount], ['Running this server', '12.5']);

  // Published now: changing the line keeps the old one, marked.
  await push(p, W.change);
  await type(p, W.amount, '14');
  await push(p, W.save);
  await push(p, W.preview);
  await push(p, W.publish);
  await p.until('the second', () => window.__server.posts.length === 2);
  const later = await B.readSubmission((await posts(p))[1], { blake3, pqVerify: async (pub, msg, sig) => ml_dsa65.verify(sig, msg, pub) });
  assert.deepEqual(later.books.items.map((i) => [i.amount, !!i.ended]), [['12.5', true], ['14', false]]);
});

test('the owner says what kind of income a line is, or it is not taken', { skip }, async () => {
  const p = await editor(412, { answer: await H.signed(FIX.books) });
  const kinds = require(require('node:path').join(__dirname, '..', '..', 'data', 'donate', 'income_kinds.json')).kinds;
  const group = () => p.run((l) => { const g = document.querySelector('.books-form [aria-label="' + l + '"]'); return g && [...g.querySelectorAll('button')].map((b) => [b.textContent, b.getAttribute('aria-pressed'), b.dataset.tipDesc]); }, W.kind);
  const all = (on) => kinds.map((k) => [EN.books['kind_' + k], String(k === on), EN.books['kind_' + k + '_what']]);
  const form = () => p.run(() => document.querySelector('.books-form').innerText);
  await push(p, W.add_cost);
  assert.equal(await group(), null, 'a cost has none');
  await push(p, EN.common.cancel);
  await push(p, W.add_income);
  assert.deepEqual(await group(), all(''), 'every kind of the file, none chosen beforehand, each saying what it means');
  await type(p, W.who_in, 'Sample Shop');
  await type(p, W.what_for, 'Its part of a sale');
  await type(p, W.amount, '1');
  await push(p, W.add);
  assert.ok((await form()).includes(EN.books.problem_kind), await form());
  await push(p, EN.books.kind_commission);
  assert.deepEqual(await group(), all('commission'));
  assert.ok((await form()).includes(EN.books.kind_commission_what));
  assert.equal(await p.run(() => document.documentElement.scrollWidth), 412);
  await push(p, W.add);
  assert.match(await admin(p), /Sample Shop: Its part of a sale\. Money in\. Commission/);

  // A payment of a coin's fee is asked the same; a trade and a promotion are not.
  await push(p, COIN);
  await push(p, W.add_received);
  assert.deepEqual(await group(), all(''));
  await push(p, EN.common.cancel);
  for (const other of [W.add_sold, W.add_promotion, W.add_paid]) {
    await push(p, other);
    assert.equal(await group(), null, other);
    await push(p, EN.common.cancel);
  }
});

test('a line keeps a kind this site\'s list does not have', { skip }, async () => {
  const books = copy(FIX.books);
  books.items.find((i) => i.id === 'i-tips').kind = 'raffle';
  const p = await editor(1280, { answer: await H.signed(books) });
  await p.run(() => { const r = [...document.querySelectorAll('#books-admin .srv-row')].find((x) => x.textContent.includes('Sample Tips: Monthly supporters. Money in.')); [...r.querySelectorAll('button')][0].click(); });
  await p.until('its form', () => document.querySelector('.books-form'));
  const pressed = await p.run(() => [...document.querySelectorAll('.books-form button[aria-pressed="true"]')].map((b) => b.textContent));
  assert.ok(pressed.includes(EN.books.kind_unknown), pressed.join());
});

test('a refused Publish says so, and what was written stays', { skip }, async () => {
  const p = await editor(412);
  await push(p, W.add_book);
  await push(p, W.add);
  await p.run(() => { window.__server.refuse = [403, 'Only the owner of this server can publish its books.']; });
  await push(p, W.preview);
  await push(p, W.publish);
  await p.until('the answer', () => window.__server.posts.length);
  await wait(300);
  assert.equal(await p.run(() => document.querySelector('.books-said').classList.contains('warn')), true);
  assert.ok(await has(p, W.preview), 'still to be published');
  assert.equal(await p.run(() => document.documentElement.scrollWidth), 412);
});

test('a line that falls due offers its usual amount and writes nothing by itself', { skip }, async () => {
  const p = await editor(1280, { answer: await H.signed(FIX.books) });
  const count = () => [...document.querySelectorAll('#books-admin .srv-row')].filter((r) => /not published/i.test(r.textContent)).length;
  const due = await p.run((w) => { const h = [...document.querySelectorAll('#books-admin h3')].find((x) => x.textContent === w); const out = []; for (let n = h.nextElementSibling; n && n.tagName !== 'H3'; n = n.nextElementSibling) if (n.classList.contains('srv-row')) out.push(n.innerText.replace(/\s+/g, ' ')); return out; }, W.due_title);
  assert.deepEqual(due.map((d) => d.split(' ').slice(0, 2).join(' ')), ['Sample Names', 'Sample Video'], due.join('\n'));
  assert.equal(await p.run(count), 0);
  await push(p, W.paid);
  const form = await p.run(() => Object.fromEntries([...document.querySelectorAll('.books-field')].filter((x) => !x.hidden).map((x) => [x.firstChild.textContent, x.querySelector('input, textarea').value])));
  assert.deepEqual([form[W.who_out], form[W.what_for], form[W.amount]], ['Sample Names', 'Email', '3.5']);
  assert.equal(await p.run(count), 0, 'the offer is only an offer until Save');
  await push(p, W.add);
  assert.equal(await p.run(count), 1);
  assert.deepEqual(await posts(p), []);
});

test('words that read as a promise about a coin are pointed out, never stopped', { skip }, async () => {
  const p = await editor(1280, { answer: await H.signed(FIX.books) });
  await push(p, COIN);
  await push(p, W.change_book);
  const warned = () => [...document.querySelectorAll('.books-form p.warn')].filter((x) => !x.hidden).map((x) => x.textContent).join('');
  assert.equal(await p.run(warned), '');
  await type(p, W.book_note, 'It will buy a sample server.');
  assert.match(await p.run(warned), /about the coin: will\./);
  await push(p, W.save);
  assert.equal(await p.run(() => document.querySelectorAll('.books-form').length), 0, 'and it is the owner who decides');
  // A paid promotion: the hint about names stands beside the box, not only under the pointer.
  await push(p, W.add_promotion);
  assert.match(await admin(p), /Use the name of the account or group where it appeared\. Ask a private person before naming them\./);
});

test('names around a coin are offered in no other book, and words are found whole', { skip: false }, async () => {
  // The module's imports are site addresses, so its two plain functions are read out of it here.
  const src = require('node:fs').readFileSync(require('node:path').join(process.env.HOS_WEB_DIR || require('node:path').join(__dirname, '..', '..', 'web'), 'pages', 'server-settings-books.js'), 'utf8').replace(/\r\n/g, '\n');
  const cut = (name) => { const a = src.indexOf('export function ' + name + '('); return src.slice(a + 7, src.indexOf('\n}\n', a) + 2); };
  const B = await H.load('shared', 'server-books.js');
  const { watched, names } = new Function('isTrade', cut('watched') + cut('names') + 'return { watched, names };')(B.isTrade);
  const b = B.whole(FIX.books);
  assert.deepEqual(names(b, 'running', ''), ['Sample Hosting', 'Sample Names', 'Sample Parts', 'Sample Tips', 'Sample Video']);
  assert.deepEqual(names(b, 'running', 'sample h'), ['Sample Hosting']);
  assert.deepEqual(names(b, 'coin', ''), ['Sample Launchpad', 'Sample Studio'], 'a promotion\'s names are never offered');
  assert.deepEqual(watched('To the MOON, soon', 'moon, will'), ['moon']);
  assert.deepEqual(watched('A moonlit willow', 'moon, will'), []);
  assert.deepEqual(watched('它会涨价的', '涨, 保证'), ['涨']);
});
