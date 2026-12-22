// The website's Apps looks like the app's (2026-12-22, docs/design/web-native-parity.md, rung 4). The
// app's (src/gui/pages/apps.rs and apps/): the title at the title size with "How this page works" beside
// it, one line, then the parts, each under its band, nothing bold. The website had a hint bar over a
// bold title, bold bands, and buttons and a search box of its own. What the page holds and does is
// apps-web.test.js's.
//
// Run: node --test scripts/tests/apps-look-web.test.js
//
// What it proves:
//  1. The frame, the search box and the buttons are the shared ones, no bold, every word by key.
//  2. On the screen the title, a band, a tile's button and a tool's Open have the app's sizes, and a
//     program's Website and Download page are the app's secondary buttons.
//  3. A phone holds the page, the fold and a tool's details open.
//
// 2 and 3 run the page in a headless browser and skip, saying so, where there is none. CI has one.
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
const HTML = read(WEB, 'pages', 'apps.html'), APP = read(WEB, 'pages', 'apps-app.js'), HOW = read(WEB, 'shared', 'how-it-works.css');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).apps_page;

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test('the frame, the box and the buttons are the shared ones, nothing is bold, every word is by key', () => {
  assert.match(HTML, /<main id="page-app" class="hos-page dense">/, 'the shared page frame');
  assert.doesNotMatch(HTML, /page-hint/, "one line under the title, as the app's");
  assert.doesNotMatch(CSS + HOW, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  assert.match(APP, /class: 'apps-search hos-text'/, 'the shared box');
  for (const m of APP.matchAll(/class: '(app-(?:btn|close)[^']*)'/g)) assert.match(m[1], /hos-button (primary|secondary|ghost)/, m[1]);
  for (const m of APP.matchAll(/\bt\('(\w+)\.(\w+)'/g)) assert.ok(EN[m[1]] && EN[m[1]][m[2]], 'the word file has ' + m[1] + '.' + m[2]);
  for (const list of ['WORDS', 'LINES']) for (const m of APP.match(new RegExp(`const ${list} = said\\('(\\w+)', \\[([^\\]]*)\\]`)).slice(2)[0].matchAll(/'(\w+)'/g)) {
    assert.ok(EN[list === 'WORDS' ? 'word' : 'line'][m[1].replace(/([a-z])([A-Z])/g, '$1_$2').toLowerCase()], 'the word file has ' + m[1]);
  }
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
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/apps` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 80 && !document.querySelector('[data-part=programs] .app-open'); i++) await new Promise((r) => setTimeout(r, 100)); });
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-22 with the tile's button left at the body size: "a tile's button is small".
test("the title, a band and the buttons have the app's sizes", { skip }, async () => {
  const d = await (await open(1280))(() => {
    const token = (name) => { const p = document.createElement('p'); p.style.fontSize = `var(--text-${name})`; document.body.append(p); const s = getComputedStyle(p).fontSize; p.remove(); return s; };
    const at = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return [s.fontSize, s.fontWeight]; };
    const out = { size: Object.fromEntries(['sm', 'base', 'xl', '3xl'].map((n) => [n, token(n)])), title: at('h1'), band: at('.apps-band-name'), tile: at('.app-tile .app-btn'), name: at('.app-tile .app-cover-band') };
    document.querySelector('[data-part=tools] .app-open').click(); out.open = at('.apps-details .app-btn'); out.banner = at('.apps-details h2');
    document.querySelector('[data-part=programs] .app-open').click();
    out.links = [...document.querySelectorAll('.apps-details .app-links a')].map((a) => [a.textContent, a.classList.contains('secondary'), getComputedStyle(a).fontSize]);
    return out;
  });
  const of = (n) => [d.size[n], '400'];
  assert.deepEqual(d.title, of('3xl'), 'the title size');
  assert.deepEqual(d.band, of('xl'), 'a band at the heading size');
  assert.deepEqual(d.tile, of('sm'), "a tile's button is small");
  assert.deepEqual(d.name, of('base'), "a tile's name at the body size");
  assert.deepEqual(d.open, of('xl'), "a tool's Open is the large one");
  assert.deepEqual(d.banner, of('3xl'), "the details' name at the title size");
  assert.deepEqual(d.links, [['Website', true, d.size.base], ['Download page', true, d.size.base]], "a program's links");
});

// Seen red 2026-12-22 with a tool's details 480 across on a phone: "within the phone: 486".
test('a phone holds the page, the fold and the details open', { skip }, async () => {
  const d = await (await open(412))(() => {
    document.querySelector('.how-toggle').click(); document.querySelector('[data-part=tools] .app-open').click();
    return { wide: Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && !e.closest('.apps-table-wrap, .sr-only')).map((e) => Math.ceil(e.getBoundingClientRect().right))), details: document.querySelector('.apps-details').offsetWidth };
  });
  assert.ok(d.details > 300, 'the details are open');
  assert.ok(d.wide <= 413, 'within the phone: ' + d.wide);
});
