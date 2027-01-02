// The website's Dev page looks like the app's pages and shows what is really there (2026-12-21,
// docs/design/web-native-parity.md, rung 4). It had its own tabs, buttons, badges and headings in
// bold and capitals, no hint and hardly a word by key; its Assets tab read names the server never
// sent, so it always said "Is the server running?" (BUG-638); its colours and the list of what
// Settings changes were typed in by hand and lagged the style sheet.
//
// Run: node --test scripts/tests/dev-look-web.test.js
//
// What it proves:
//  1. The frame and the controls are the shared ones, with no bold and no capitals; every control has
//     a hint; every kind of file the server lists (src/relay/api.rs ASSET_DIRS) has a word.
//  2. Files shows the server's own answer (its fields are read from api.rs, so the stand-in cannot
//     drift): every file, its picture at an address that opens, narrowed by kind and by name, and one
//     opened with its facts; a refused list says why.
//  3. The colours and sizes are every name theme.css gives a value, and the ones a person can
//     change are marked from settings.js and theme-values.js themselves; each tab has its own address.
//  4. A phone holds every tab.
//
// 2, 3 and 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.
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
const HTML = read(WEB, 'pages', 'dev.html');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).dev_page;
const API = read(ROOT, 'src', 'relay', 'api.rs');

test('the frame and the controls are the shared ones, each with a hint, and every kind has a word', () => {
  assert.match(HTML, /<main id="page-app" class="hos-page">\s*<h1 data-i18n="nav\.dev"/, 'the shared page frame');
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  for (const m of HTML.matchAll(/<(button|input|select) [^>]*>/g)) assert.match(m[0], /class="(hos-(button|text|slider)|hos-select).*data-i18n-tip=/, m[0].slice(0, 90));
  const dirs = API.slice(API.indexOf('const ASSET_DIRS'), API.indexOf('];', API.indexOf('const ASSET_DIRS')));
  const kinds = [...dirs.matchAll(/\("[^"]+",\s*"([^"]+)"/g)].map((m) => m[1]);
  assert.ok(kinds.length >= 9, 'read ' + kinds.length + ' kinds');
  for (const kind of kinds) assert.ok(EN.kinds[kind], 'a word for the kind ' + kind);
});

/** The server's answer: its fields as api.rs names them. */
const FIELDS = [...API.slice(API.indexOf('struct AssetEntry {'), API.indexOf('}', API.indexOf('struct AssetEntry {'))).matchAll(/^\s+(\w+):/gm)].map((m) => m[1]);
const file = (at, category, size_bytes) => {
  const all = { path: at, filename: at.split('/').pop(), extension: at.split('.').pop(), category, size_bytes, modified: 1786467816 };
  assert.deepEqual(Object.keys(all).sort(), FIELDS.slice().sort(), 'the stand-in has the fields api.rs sends');
  return all;
};
const ASSETS = [file('/web/shared/icons/icon-192.png', 'app-icons', 2207), file('/web/shared/icons/icon-192.svg', 'app-icons', 264), file('/assets/shaders/a.wgsl', 'shaders', 20480), file('/assets/audio/alarm.ogg', 'audio', 3145728)];

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The page at one of its tabs, the server listing ASSETS (or refusing, with `?down`). */
async function open(width, where) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch, list = ${JSON.stringify({ assets: ASSETS, categories: { 'app-icons': 2, shaders: 1, audio: 1 }, total: 4 })};
    window.fetch = (u, i) => /asset-manifest/.test(String(u)) ? Promise.resolve(new Response(JSON.stringify(list), { status: location.search === '?down' ? 503 : 200 })) : real(u, i); })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/dev${where}` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 1200 && !document.querySelector('#file-grid > *'); i++) await new Promise((r) => setTimeout(r, 100)); await new Promise((r) => setTimeout(r, 500)); });
  return (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
}
const skip = Browser ? false : 'no browser found here';

test("Files shows the server's own list", { skip }, async () => {
  const run = await open(1280, '#files');
  const d = await run(async () => {
    const wait = (ms) => new Promise((r) => setTimeout(r, ms)), names = () => [...document.querySelectorAll('.dev-file > span:nth-of-type(1)')].map((e) => e.textContent);
    const all = names(), stats = document.getElementById('file-stats').textContent, picture = document.querySelector('.dev-file img');
    for (let i = 0; i < 1200 && !picture.naturalWidth; i++) await wait(100); // it arrives after the page
    [...document.querySelectorAll('#file-kinds button')].find((b) => /Shaders/.test(b.textContent)).click();
    const shaders = names();
    document.querySelector('#file-kinds button').click();
    const box = document.getElementById('file-search'); box.value = '.svg'; box.dispatchEvent(new Event('input', { bubbles: true }));
    const found = names();
    document.querySelector('.dev-file').click(); await wait(200);
    const facts = [...document.querySelectorAll('#file-shade dd')].slice(0, 3).map((e) => e.textContent), link = document.querySelector('#file-shade a').getAttribute('href');
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    return { all, stats, drawn: picture.naturalWidth, shaders, found, facts, link, closed: document.getElementById('file-shade').hidden };
  });
  assert.deepEqual(d, { all: ['icon-192.png', 'icon-192.svg', 'a.wgsl', 'alarm.ogg'], stats: '4 files, 3.0 MB', drawn: 192, shaders: ['a.wgsl'], found: ['icon-192.svg'],
    facts: ['/shared/icons/icon-192.svg', "The website's own icon", '264 B'], link: '/shared/icons/icon-192.svg', closed: true });
  const down = await (await open(1280, '?down#files'))(() => document.getElementById('file-grid').textContent);
  assert.equal(down, "The list of files could not be read. The server's answer: 503");
});

test('the colours, the sizes and the icons are the ones in use, and each tab has its address', { skip }, async () => {
  const run = await open(1280, '#colours');
  const d = await run(async () => {
    await new Promise((r) => setTimeout(r, 500));
    const rows = Object.fromEntries([...document.querySelectorAll('#vars tr')].map((r) => [r.children[0].textContent, [r.children[1].textContent, r.children[2].textContent]]));
    const swatches = document.querySelectorAll('#swatches > div').length;
    document.querySelector('#tab-bar [data-tab="icons"]').click(); await new Promise((r) => setTimeout(r, 200));
    return { rows, swatches, hash: location.hash, open: [...document.querySelectorAll('.dev-panel')].filter((p) => !p.hidden).map((p) => p.id), icons: document.querySelectorAll('.dev-icon svg').length, of: window.hosIconNames().length };
  });
  const css = read(ROOT, 'web', 'shared', 'theme.css').replace(/\/\*[\s\S]*?\*\//g, '');
  const names = new Set([...css.matchAll(/(?:^|\})\s*:root\s*\{([^}]*)\}/g)].flatMap((m) => [...m[1].matchAll(/(--[\w-]+)\s*:/g)].map((n) => n[1])));
  assert.ok(names.size > 100, 'read ' + names.size + ' names from theme.css');
  assert.deepEqual([...names].filter((n) => !d.rows[n]), [], 'every name the style sheet gives a value');
  assert.ok(d.swatches > 40, d.swatches + ' colours');
  assert.deepEqual(['--accent', '--space-md', '--bg', '--room', '--line-height', '--touch-target'].map((n) => d.rows[n][1]), ['Yes', 'Yes', 'Yes', 'Yes', 'No', 'No'], 'what the Theme page changes');
  assert.deepEqual([d.hash, d.open, d.icons], ['#icons', ['tab-icons'], d.of]);
});

test('a phone holds every tab', { skip }, async () => {
  for (const tab of ['icons', 'files', 'pieces', 'colours', 'claude']) {
    const run = await open(412, '#' + tab);
    // 412 and not innerWidth: a phone's page grows to hold what runs past the screen.
    assert.deepEqual(await run(() => [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > 413).map((e) => e.tagName + '.' + e.className)), [], tab);
  }
});
