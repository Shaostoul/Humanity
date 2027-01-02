// The Market's shelf of real makers' goods (2027-01-01, docs/design/real-products.md): data/products/, web/pages/real-products.js.
//
//  1. Every maker of the list has its file and every file is on the list, from A to Z. A product says whose its picture
//     is, has a size and a maker's page, and carries no price: nobody reads shop pages by program, and none may slip in.
//  2. /market#real opens the shelf: every product with its maker, its name, its size, its facts and a button to the
//     maker's own page, and that it is a real product. A group without products says so. Nothing sticks out on a phone.
//
// Seen red 2027-01-01 with a maker's file left off the list, with a price written into a file, with the words "A real
// product" left off the cards, and with the address's #real not read.
'use strict';
const { test, after } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');
const PW = require('../phone-web.js');

const ROOT = path.join(__dirname, '..', '..');
const json = (...p) => JSON.parse(fs.readFileSync(path.join(ROOT, 'data', ...p), 'utf8'));
const EN = json('i18n', 'en.json').market.real;
const fill = (words, vars) => words.replace(/\{\{(\w+)\}\}/g, (_, k) => vars[k]);
const MAKERS = json('products', 'makers.json').makers;
const FILES = MAKERS.map((id) => [id, json('products', id + '.json')]);

test('every maker has a file, every file is on the list, and no product has a price', () => {
  const onDisk = fs.readdirSync(path.join(ROOT, 'data', 'products')).filter((f) => f.endsWith('.json') && f !== 'makers.json').map((f) => f.slice(0, -5));
  assert.deepEqual([...MAKERS].sort(), onDisk.sort(), 'data/products/makers.json');
  const names = FILES.map(([, f]) => f.maker.toLowerCase());
  assert.deepEqual(names, [...names].sort(), 'from A to Z');
  const groups = json('market', 'categories.json').categories.map((c) => c.id);
  for (const [id, f] of FILES) {
    assert.ok(f.products.length && f.site.startsWith('https://'), id);
    for (const p of f.products) {
      const at = id + '/' + p.id;
      assert.deepEqual(Object.keys(p).filter((k) => !['id', 'name', 'line', 'category', 'picture', 'mm', 'grams', 'facts', 'models', 'link', 'read'].includes(k)), [], at + ': nothing else, and no price');
      assert.ok(p.picture.by && p.picture.license, at + ': whose picture it is');
      assert.ok(fs.existsSync(path.join(ROOT, 'data', 'gui', 'pictures', p.picture.file + '.svg')), at + ': its picture');
      assert.ok(groups.includes(p.category) && p.link.startsWith('https://') && /^\d{4}-\d\d-\d\d$/.test(p.read), at);
      assert.ok(p.mm.length === 3 && p.mm.every((mm) => mm > 1), at + ': its size');
    }
  }
});

const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
let server = null, browser = null;
after(async () => { if (browser) await browser.close(); if (server) server.close(); });

const look = () => {
  const box = document.getElementById('market-section-real');
  return {
    shown: !!box.offsetParent, tab: document.querySelector('.market-tabs [aria-selected="true"]').id,
    title: (box.querySelector('h1') || {}).textContent, line: (box.querySelector('h1 + p') || {}).textContent,
    cards: [...box.querySelectorAll('.real-card')].map((c) => ({ words: [...c.querySelectorAll('p, h2, a')].map((e) => e.textContent), href: c.querySelector('a').href, rel: c.querySelector('a').rel, drawn: c.querySelector('img').naturalWidth > 0 })),
    rest: [...box.children].slice(2).map((e) => e.className + '|' + (e.className === 'real-cards' ? '' : e.textContent)),
    wide: [...box.querySelectorAll('*')].filter((e) => e.getBoundingClientRect().right > innerWidth + 1).length,
  };
};

test('the shelf shows every product and says what it is', { skip }, async () => {
  server = await PW.serve();
  browser = await PW.openBrowser();
  for (const width of [1280, 412]) {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/market#real` }, sessionId);
    const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
    await run(async (n) => {
      const ready = () => { const i = [...document.querySelectorAll('.real-card img')]; return i.length >= n && i.every((x) => x.complete); };
      for (const end = Date.now() + 120000; Date.now() < end && !ready();) await new Promise((r) => setTimeout(r, 100));
    }, FILES.length);
    const d = await run(look);
    assert.deepEqual([d.shown, d.tab, d.title, d.line], [true, 'market-nav-real', EN.title, EN.line], 'at ' + width);
    const all = FILES.flatMap(([, f]) => f.products.map((p) => [f.maker, p]));
    assert.equal(d.cards.length, all.length);
    for (const [i, [maker, p]] of all.entries()) {
      const c = d.cards[i], at = `${p.name} at ${width}`;
      assert.deepEqual(c.words.slice(0, 3), [fill(EN.by, { maker }), p.name, p.line], at);
      for (const f of p.facts) assert.ok(c.words.some((w) => w.startsWith(f.name + ': ') && w.length > f.name.length + 3), at + ': ' + f.name);
      assert.deepEqual([c.words.at(-1), c.href, c.rel, c.drawn], [fill(EN.open, { maker }), p.link, 'noopener', true], at);
    }
    const laptop = d.cards.find((c) => c.words[1] === 'Framework Laptop 13').words;
    assert.ok(laptop.includes('29.7 cm wide, 1.6 cm high, 22.9 cm deep') && laptop.includes('Weighs 1.3 kg'), JSON.stringify(laptop));
    assert.equal(d.wide, 0, 'nothing past the edge at ' + width);
    const food = await run(async () => {
      [...document.querySelectorAll('#market-categories button')].find((b) => b.getAttribute('data-group') === 'Food').click();
      const box = document.getElementById('market-section-real');
      for (const end = Date.now() + 120000; Date.now() < end && box.querySelector('.real-cards');) await new Promise((r) => setTimeout(r, 50));
      return [...box.children].map((e) => e.textContent);
    });
    assert.deepEqual(food, [EN.title, EN.line, EN.none]);
  }
});
