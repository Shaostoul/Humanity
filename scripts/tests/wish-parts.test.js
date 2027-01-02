// A wish of the Donate page that opens into its parts (2027-01-01, docs/design/funding.md): data/donate/parts/*.json,
// the pictures scripts/gen-pc-pictures.js draws for it, and web/pages/donate-parts.js. The app's twin of this is
// src/gui/pages/wish_parts_tests.rs.
//
// Run: node --test scripts/tests/wish-parts.test.js
//
//  1. Every wish that names a list has one, and every list is some wish's.
//     A cheaper choice with less memory or room says what share of it one keeps, and the numbers in the names agree.
//  2. The pictures are the ones the list makes today, and every case is large enough for what is drawn in it.
//  3. On the page: the card says what the parts add up to; opened, all of them stand there with a way to say what you
//     would change; /donate#dream-pc opens it at once; nothing sticks out on a phone.
//
// 3 runs in a headless browser and skips, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const DIR = path.join(ROOT, 'data', 'donate', 'parts');
const json = (file) => JSON.parse(fs.readFileSync(file, 'utf8'));
const LISTS = fs.readdirSync(DIR).filter((f) => f.endsWith('.json')).map((f) => [f.slice(0, -5), json(path.join(DIR, f))]);
const EN = json(path.join(ROOT, 'data', 'i18n', 'en.json')).wish_parts;
const fill = (words, vars) => words.replace(/\{\{(\w+)\}\}/g, (_, k) => vars[k]);
const { product } = require('../gen-pc-pictures.js');
// A case is a product of the Market's shelf (data/products/), which holds its name, its size and its picture.
for (const [, list] of LISTS) for (const c of list.cases || []) { const p = product(c.product); Object.assign(c, { ...p, line: c.line, picture: p.picture.file }); }
const PC = Object.fromEntries(LISTS)['dream-pc'];

test('every wish that opens has its list, and every list is some wish\'s', () => {
  const named = json(path.join(ROOT, 'data', 'donate', 'wishlist.json')).wishes.filter((w) => w.parts);
  assert.deepEqual(named.map((w) => w.parts).sort(), LISTS.map(([id]) => id).sort());
  for (const w of named) assert.ok(!w.usd, w.id + ': the page adds the prices, so no sum is typed');
});

/** How many gigabytes a part's name says: "2 TB: 8 sticks of 256 GB", "4 x Samsung 9100 PRO, 8 TB each"; null for none. */
const gigabytes = (name) => {
  const size = /(\d+) (GB|TB)/.exec(name), times = /^(\d+) x .* each$/.exec(name);
  return size && size[1] * (size[2] === 'TB' ? 1024 : 1) * (times ? times[1] : 1);
};
const SHARES = { 'An eighth': 1 / 8, 'A quarter': 1 / 4, 'A third': 1 / 3, Half: 1 / 2, 'Two thirds': 2 / 3, 'Three quarters': 3 / 4 };

// Seen red 2027-01-02 on the lines of issue 301: "RTX PRO 5000 Blackwell, 72 GB keeps 0.75, its line says A quarter".
test('a cheaper choice says what share of the memory or the room one keeps, and it is true', () => {
  let read = 0;
  for (const [, list] of LISTS) for (const part of list.parts) for (const less of part.less) {
    const keeps = gigabytes(less.name) / gigabytes(part.name);
    if (!keeps) continue;
    const said = /^(\w+ \w+|Half) of the (memory|room)\b/.exec(less.loses);
    assert.ok(said && SHARES[said[1]], less.name + ': "' + less.loses + '" begins with the share one keeps');
    assert.ok(Math.abs(SHARES[said[1]] - keeps) < 0.02, less.name + ' keeps ' + keeps + ', its line says ' + said[1]);
    read++;
  }
  assert.ok(read >= 4, 'the card, the memory twice, the drives: ' + read);
});

// Seen red 2027-01-01 with one case's height changed in the list: "pc_case_define is not what the list makes today".
test('the pictures are what the list makes today, and the parts fit in every case', () => {
  for (const [name, text] of Object.entries(require('../gen-pc-pictures.js').all())) {
    const file = path.join(ROOT, 'data', 'gui', 'pictures', name + '.svg');
    assert.ok(fs.existsSync(file) && fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n') === text, name + ' is not what the list makes today: node scripts/gen-pc-pictures.js');
    assert.ok(!/<text|<script|href=/.test(text), name + ' has words or links in it');
  }
  for (const [id, list] of LISTS) {
    for (const p of [list, ...list.parts, ...(list.cases || [])]) assert.ok(fs.existsSync(path.join(ROOT, 'data', 'gui', 'pictures', p.picture + '.svg')), `${id}: ${p.picture}`);
    // The card is 305 mm long, the board 330 high and the radiator 398 long (their makers' pages).
    for (const c of list.cases || []) assert.ok(c.card_mm >= 305 && c.mm[0] >= 398 && c.mm[2] >= 330 + 38 + 25 + 86, `${id}: ${c.name}`);
  }
});

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** `late`: what stands above the wishes comes so many milliseconds later, as on a slow line. */
async function open(width, address, late = 0) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  if (late) await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch;
    window.fetch = (u, i) => (/methods.json|page.json/.test(String(u)) ? new Promise((r) => setTimeout(r, ${late})).then(() => real(u, i)) : real(u, i)); })()` }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${address}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  await run(async () => {
    const end = Date.now() + 120000;
    while (Date.now() < end && !document.querySelector('.giving-server')) await new Promise((r) => setTimeout(r, 50));
    if (!document.querySelector('.giving-server')) throw new Error('never drawn: ' + document.querySelector('#page-app').innerText.slice(0, 600));
  });
  return run;
}

const look = () => {
  const box = document.querySelector('#giving-parts'), card = [...document.querySelectorAll('.giving-wish')].find((c) => c.querySelector('[aria-controls="giving-parts"]'));
  return {
    shut: box.hidden, words: box.innerText, card: card.innerText, at: location.hash,
    pictures: [...box.querySelectorAll('img')].map((i) => i.getAttribute('src').split('/').pop()),
    links: [...box.querySelectorAll('a')].map((a) => [a.getAttribute('href'), a.rel, a.dataset.tipDesc || '']),
    out: [...box.querySelectorAll('*')].filter((e) => e.getBoundingClientRect().right > document.documentElement.clientWidth + 1).length,
    top: box.hidden ? 0 : Math.round(box.getBoundingClientRect().top),
  };
};

// Seen red 2027-01-01 with the drives counted once ("$105,938.24" in the card) with the address's #dream-pc not read, and
// with the lists above the wish coming while the page still moved: the phone came to rest 1,015 points above it.
test('a wish opens into its parts, by its button and by its address', { skip }, async () => {
  const add = (prices) => prices.reduce((sum, p) => sum + Math.round(Number(p.usd) * 100) * (p.count || 1), 0) / 100;
  const dollars = (n) => '$' + n.toLocaleString('en-US', { minimumFractionDigits: n % 1 ? 2 : 0 });
  const take = { top: (p) => p, middle: (p) => (p.less[1] ? p.less[0] : p), least: (p) => p.less.at(-1) };
  const sums = PC.sums.map((s) => dollars(add(PC.parts.map(take[s.take]))));
  assert.equal(new Set(sums).size, 3, 'three sums: ' + sums);
  const run = await open(1280, '/donate');
  const shut = await run(look);
  assert.ok(shut.shut && shut.card.includes(sums[0]) && shut.card.includes(EN.open), shut.card);
  await run(() => document.querySelector('[aria-controls="giving-parts"]').click());
  const d = await run(look);
  assert.ok(!d.shut && d.card.includes(EN.close) && d.at === '#dream-pc', JSON.stringify([d.shut, d.card, d.at]));
  const said = [...PC.sums.map((s, i) => fill(EN.sum, { amount: sums[i], line: s.line })), EN.ask_button, PC.open, EN.real,
    ...PC.parts.flatMap((p) => [fill(EN.real_part, { part: p.part }), p.name, p.why, ...p.less.flatMap((l) => [l.name, l.loses])]), ...PC.cases.map((c) => c.name), ...PC.checks.map((c) => c.line)];
  for (const words of said) assert.ok(d.words.includes(words), words);
  assert.deepEqual(d.pictures, [PC, ...PC.parts, ...PC.cases].map((p) => p.picture + '.svg'));
  for (const [href, rel, hint] of d.links) assert.ok(hint && (href === '/chat' || (/^https:\/\//.test(href) && rel === 'noopener')), href);
  await run(() => [...document.querySelectorAll('#giving-parts button')].pop().click());
  const again = await run(look);
  assert.ok(again.shut && again.at === '' && again.card.includes(EN.open), 'shut by the button under it');

  const there = await open(412, '/donate#dream-pc', 300);
  await there(async () => { // the lists above it and the questions under it are drawn, and the page has come to rest
    const all = () => document.querySelector('#ways-grid > *') && document.querySelector('.faq-item');
    const top = () => document.querySelector('#giving-parts').getBoundingClientRect().top;
    for (let was = NaN, end = Date.now() + 120000; Date.now() < end && !(all() && top() === was);) { was = top(); await new Promise((r) => setTimeout(r, 1000)); }
  });
  const phone = await there(look);
  assert.ok(!phone.shut && phone.top > 0 && phone.top < 200, 'an address that ends in #dream-pc opens it, in sight: ' + phone.top);
  assert.equal(phone.out, 0, 'nothing sticks out on a phone');
});
