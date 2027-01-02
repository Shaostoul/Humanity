// The website's Home plans page looks like the app's (2026-12-22, docs/design/web-native-parity.md, rung
// 4). It draws the group "A home that makes what it needs" of the app's Home plans page
// (src/gui/pages/home_loops.rs) from the same file, data/home_outline.json: a card per loop, its pill, its
// parts, its demand, and the working out behind two folds. The website had a page called Home under a bold
// title of its own size, the group's title in the accent, boxes round the notes, bold pills with more room
// in them than the app's, and the game's inner names for the parts.
//
// Run: node --test scripts/tests/home-plans-look-web.test.js
//
// What it proves:
//  1. The page is called what its button calls it, in the shared page frame, with nothing bold on it or in
//     the lists it shares with the Library.
//  2. On the screen the title, the group and a card have the app's sizes and colours, and every loop of the
//     file has its card, its pill and its count of parts.
//  3. A fold opens under its card's row in a panel edged in the accent, and the table shows the same loops.
//  4. A phone holds the page, its cards and its table.
//
// 2 to 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read(WEB, 'pages', 'home.html');
const CSS = ((HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1] + read(WEB, 'shared', 'list-views.css')).replace(/\/\*[\s\S]*?\*\//g, '');
const WORDS = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json'));
const LOOPS = JSON.parse(read(ROOT, 'data', 'home_outline.json')).loops;

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test('the page is called what its button calls it, in the shared frame, with nothing bold', () => {
  assert.match(HTML, /<main id="page-app" class="hos-page">/, 'the shared page frame');
  assert.match(HTML, /<h1 data-i18n="realm.home_plans">/, "its button's words");
  assert.ok(WORDS.page_titles.home.startsWith(WORDS.realm.home_plans), "and the tab's");
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
async function open(width) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/home` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 1200 && !document.querySelector('#o-loops .card-cell, #o-loops .data-table'); i++) await new Promise((r) => setTimeout(r, 100)); document.getElementById('o-worksheet').open = true; }); // behind a press since 2027-01-01
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-22 with the pills at their old size: "a pill small".
test("the title, the group and a card have the app's sizes and colours, every loop its card", { skip }, async () => {
  const d = await (await open(1280))(() => {
    document.querySelector('.view-cards').click(); // the view is remembered from one page to the next
    const token = (css) => { const p = document.createElement('p'); p.style.cssText = css; document.body.append(p); const s = getComputedStyle(p), out = [s.fontSize, s.color]; p.remove(); return out; };
    const at = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return [s.fontSize, s.fontWeight]; }, hue = (sel) => getComputedStyle(document.querySelector(sel)).color;
    return {
      size: Object.fromEntries(['sm', 'base', 'xl', '3xl'].map((n) => [n, token(`font-size:var(--text-${n})`)[0]])),
      hues: ['text', 'warning', 'success'].map((n) => token(`color:var(--${n})`)[1]),
      title: at('h1'), group: at('#o-title'), name: at('#o-loops .card-name'), pill: at('.status-badge'), demand: at('.labelled .clamp-3'),
      group_hue: hue('#o-title'), cannot: hue('#o-cannot h2'), closes: hue('.status-badge.tone-success'),
      cards: [...document.querySelectorAll('#o-loops .card-cell')].map((c) => [c.querySelector('.card-name').textContent, c.querySelector('.status-badge').textContent, parseInt(c.querySelector('.card-meta').textContent, 10)]),
      ids: document.querySelectorAll('.gid').length,
    };
  });
  const of = (n) => [d.size[n], '400'];
  assert.deepEqual([d.title, d.group], [of('3xl'), of('xl')], 'the title and the group title');
  assert.deepEqual(d.name, of('base'), "a loop's name at the body size");
  assert.deepEqual([d.pill, d.demand], [of('sm'), of('sm')], 'a pill small, its words small');
  assert.deepEqual([d.group_hue, d.cannot, d.closes], d.hues, 'the group in the text colour, what one home cannot close in the warning one');
  assert.deepEqual(d.cards, LOOPS.map((l) => [l.name, l.closes ? WORDS.home.outline_closes : WORDS.home.outline_open, l.requirements.length]), 'every loop of the file');
  assert.equal(d.ids, 0, "the game's inner names are not on the page");
});

// Seen red 2026-12-22 with the panel edged as a card: "edged in the accent".
test('a fold opens under its row, edged in the accent, and the table has the same loops', { skip }, async () => {
  const d = await (await open(1280))(() => {
    const token = (css) => { const p = document.createElement('p'); p.style.cssText = css; document.body.append(p); const c = getComputedStyle(p).color; p.remove(); return c; };
    const fold = document.querySelector('.fold-btn'), panel = document.getElementById(fold.getAttribute('aria-controls')), shut = panel.hidden;
    fold.click();
    const cell = fold.closest('.card-cell').getBoundingClientRect(), box = panel.getBoundingClientRect(), wrap = document.getElementById('o-loops').getBoundingClientRect();
    const out = { shut, open: !panel.hidden, under: box.top >= cell.bottom, wide: Math.round(box.width) === Math.round(wrap.width), edge: getComputedStyle(panel).borderTopColor, accent: token('color:var(--accent)'), says: panel.textContent };
    document.querySelector('.view-table').click();
    out.rows = [...document.querySelectorAll('.data-table tbody tr')].map((r) => r.cells[0].textContent);
    out.bold = [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && parseInt(getComputedStyle(e).fontWeight, 10) > 400).map((e) => e.tagName);
    return out;
  });
  assert.deepEqual([d.shut, d.open, d.under, d.wide], [true, true, true, true], 'shut, then open, under the row, as wide as the grid');
  assert.equal(d.edge, d.accent, 'edged in the accent');
  assert.ok(d.says.includes(LOOPS[0].balance[0]) && d.says.includes(LOOPS[0].assumptions[0]), 'the arithmetic and what it assumes');
  assert.deepEqual(d.rows, LOOPS.map((l) => l.name), 'the table has the same loops');
  assert.deepEqual(d.bold, [], 'nothing on the page is bold, the table too');
});

// Seen red 2026-12-22 with a card at least 480 across: "within the phone: 496".
test('a phone holds the page, its cards and its table', { skip }, async () => {
  const d = await (await open(412))(() => {
    const wide = () => Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && !e.closest('.data-table')).map((e) => Math.ceil(e.getBoundingClientRect().right)));
    const out = {}; // the table is wider than a phone and slides in its own box
    document.querySelector('.view-table').click(); out.table = wide();
    document.querySelector('.view-cards').click(); document.querySelectorAll('.fold-btn')[1].click(); out.cards = wide();
    return out;
  });
  assert.ok(d.cards <= 413, 'within the phone: ' + d.cards);
  assert.ok(d.table <= 413, 'and with its table: ' + d.table);
});
