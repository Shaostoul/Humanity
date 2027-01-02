// The website's Library looks like the app's (2026-12-21, docs/design/web-native-parity.md, rung 4).
// The app's (src/gui/pages/library.rs): the whole width, the tag filter over a tree of shelves and
// the document, nothing bold, one of the two at a time on a phone, Define words over a document, and
// the dictionary's subjects as chips. The website had a narrow middle column, headings in capitals
// and bold, the whole tree above a document on a phone, and neither Define words nor the subjects.
//
// Run: node --test scripts/tests/library-look-web.test.js
//
// What it proves:
//  1. The page's frame, sizes and columns are the shared ones, with no bold and no colour of its own
//     but the open document's cycle.
//  2. The words the app writes on this page are the website's, by key, and every control has a hint.
//  3. A phone shows the shelves or the reading; opening something goes to the reading.
//  4. Define words underlines the document's words the dictionary knows, and only those.
//  5. The dictionary's subjects, count and Clear are there, and a subject shows only its words.
//
// 3, 4 and 5 run the page in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 and 2 at another copy of web/ (used to see them red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read(WEB, 'pages', 'library.html'), APP = read(WEB, 'pages', 'library-app.js');
const DOC = read(WEB, 'shared', 'document.css'); // how a document is drawn, here, in Files and on Privacy
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).library;
const { withWords } = require(path.join(ROOT, 'scripts', 'lib', 'app-words.js')); // the app's code with its words in place of their keys
const RUST = withWords(['library.rs', 'library/front.rs', 'library/reader_head.rs'].map((f) => read(ROOT, 'src', 'gui', 'pages', ...f.split('/'))).join('\n'));

test("the frame, the sizes and the columns are the app's, and nothing is bold", () => {
  assert.match(HTML, /<div id="page-app" class="hos-page" data-pane="reading">\s*<div class="lib-head">\s*<h1 /, "the shared page frame, its title at the top left");
  assert.doesNotMatch(HTML, /page-hint/, 'one lead, as the app');
  assert.doesNotMatch(CSS, /#page-app \{[^}]*max-width/, 'the whole width');
  assert.doesNotMatch(CSS + APP, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  const rule = (sel, css = CSS) => (css.split('\n').find((l) => l.trim().startsWith(sel + ' {')) || '').trim();
  assert.match(rule('.md-viewer', DOC), /font-size:var\(--text-sm\)/, "a document's text: font_size_small");
  assert.match(rule('.md-viewer h1', DOC), /font-size:var\(--text-3xl\)/, 'font_size_title');
  assert.match(rule('.md-viewer h2', DOC), /font-size:var\(--text-xl\)/, 'font_size_heading');
  assert.match(rule('.md-viewer h3', DOC), /font-size:var\(--text-base\).*color:var\(--accent\)/, 'font_size_body, in the accent');
  assert.match(rule('.lib-section'), /font-size:var\(--text-base\); color:var\(--text\)/, 'a section: the body size');
  assert.match(CSS, /\.lib-sec-body, \.lib-cat-docs \{[^}]*border-left:var\(--line\)/, "the line down what a shelf holds");
  const own = CSS.replace(/--lib-cycle-[a-z]+: #[0-9a-f]{6};/g, '');
  assert.doesNotMatch(own, /#[0-9a-fA-F]{6}\b|rgba?\(/, 'theme tokens only, but for the cycle');
});

test("the app's words on this page are the website's, and every control says what it does", () => {
  for (const [key, words] of Object.entries({
    title: 'Library', search: 'Search all documents  (press /)', order: 'Order', order_az: 'A to Z', order_suggested: 'Suggested',
    define: 'Define words', define_note: 'Underlined words are in the dictionary.', dict_search: 'Search words and definitions',
    filter: 'Filter', front: 'Pick a shelf', show_all: 'show all', teaches: 'Teaches', last_on_shelf: 'That is the last one on this shelf.', tag_none: 'No documents carry that tag yet.',
    cur_all: 'Everything', cur_written: 'Written', cur_absent: 'Not yet written', cur_lethal: 'Can kill you if taught wrong', cur_locale: 'Depends where you are',
  })) {
    assert.equal(EN[key], words, 'the website: ' + key);
    assert.ok(RUST.includes('"' + words + '"'), 'the app: ' + words);
    assert.ok(HTML.includes('library.' + key + '"') || APP.includes("'" + key + "'"), 'the page says it by its key: ' + key);
  }
  assert.ok(RUST.includes(EN.lead + ' ' + EN.lead_apps), "the page's lead is the app's");
  const drawn = [...(HTML + APP).matchAll(/<(button|summary|input)\b[^>]*?(?=>)[\s\S]{0,160}/g)].map((m) => m[0]);
  assert.ok(drawn.length >= 14, 'controls: ' + drawn.length);
  for (const d of drawn) assert.match(d, /data-i18n-tip=|data-tip-desc=/, 'a hint: ' + d.slice(0, 90));
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
async function open(width, hash) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/library${hash || ''}` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 1200 && !(document.querySelector('.lib-doc.active') && document.querySelector('.md-viewer, .dict-term') && window.glossary); i++) await new Promise((r) => setTimeout(r, 100)); });
  return (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
}
const skip = Browser ? false : 'no browser found here';

test('a phone shows the shelves or the reading, and opening a document reads it', { skip }, async () => {
  const run = await open(412);
  const at = () => run(async () => { const on = (q) => document.querySelector(q).offsetHeight > 0; return { shelves: on('#lib-rail-wrap'), filter: on('#lib-filter'), reading: on('#lib-content'), panes: on('.lib-panes'), wide: document.documentElement.scrollWidth <= innerWidth }; });
  assert.deepEqual(await at(), { shelves: false, filter: false, reading: true, panes: true, wide: true }, 'it opens on the reading');
  await run(async () => { document.querySelector('[data-lib-pane="shelves"]').click(); });
  assert.deepEqual(await at(), { shelves: true, filter: true, reading: false, panes: true, wide: true }, 'the shelves, with their filter');
  await run(async () => { [...document.querySelectorAll('.lib-doc[data-ci]')].find((b) => b.offsetHeight && !b.classList.contains('active')).click(); });
  assert.deepEqual(await at(), { shelves: false, filter: false, reading: true, panes: true, wide: true }, 'a document opens to read');
  const wide = await open(1280);
  assert.deepEqual(await wide(async () => ['#lib-rail-wrap', '#lib-filter', '#lib-content', '.lib-panes'].map((q) => document.querySelector(q).offsetHeight > 0)), [true, true, true, false], 'a wide screen shows both');
});

test("Define words underlines the document's words the dictionary knows, and only those", { skip }, async () => {
  const run = await open(1280);
  const marks = await run(async () => {
    const wait = (ms) => new Promise((r) => setTimeout(r, ms)), all = () => [...document.querySelectorAll('.md-viewer [data-term]')];
    const before = all().length, text = document.querySelector('.md-viewer').textContent;
    document.querySelector('[data-define]').click(); await wait(600);
    const on = all().map((e) => ({ word: e.textContent, known: !!window.glossary.getEntry(e.dataset.term), inLink: !!e.parentElement.closest('a, code, h1, h2') })), same = document.querySelector('.md-viewer').textContent === text;
    const pressed = document.querySelector('[data-define]').getAttribute('aria-pressed');
    all()[0].click(); await wait(300);
    const card = !!document.querySelector('.glossary-tooltip');
    document.querySelector('[data-define]').click(); await wait(300);
    return { before, on, same, pressed, card, after: all().length };
  });
  assert.equal(marks.before, 0, 'off at first');
  assert.ok(marks.on.length > 5, 'words: ' + marks.on.length);
  assert.ok(marks.on.every((m) => m.known && !m.inLink), 'each is in the dictionary, and links and headings stay whole');
  assert.ok(marks.same, 'not a letter of the document changes');
  assert.equal(marks.pressed, 'true');
  assert.ok(marks.card, 'a press shows what it means');
  assert.equal(marks.after, 0, 'off again');
});

test("the dictionary has its subjects, its count and Clear", { skip }, async () => {
  const run = await open(1280, '#dictionary');
  const d = await run(async () => {
    const wait = (ms) => new Promise((r) => setTimeout(r, ms)), shown = () => document.querySelectorAll('.dict-term').length;
    for (let i = 0; i < 1200 && !shown(); i++) await wait(100);
    const all = shown(), count = document.querySelector('.dict-bar').textContent, chips = [...document.querySelectorAll('[data-dictcat]')].map((b) => b.textContent);
    document.querySelectorAll('[data-dictcat]')[1].click(); await wait(100);
    const one = [...new Set([...document.querySelectorAll('.dict-cat')].map((e) => e.textContent))], some = shown();
    document.querySelector('[data-dictcat=""]').click();
    const box = document.getElementById('dict-search'); box.value = 'zzqx'; box.dispatchEvent(new Event('input', { bubbles: true })); await wait(100);
    const none = document.querySelector('.dict-list').textContent; document.querySelector('[data-dictclear]').click(); await wait(100);
    return { all, count, chips, one, some, none, again: shown() };
  });
  assert.match(d.count, new RegExp(d.all + ' terms'));
  assert.equal(d.chips[0], 'All');
  assert.deepEqual(d.chips.slice(1), [...d.chips.slice(1)].sort((a, b) => a.localeCompare(b)), 'by name');
  assert.deepEqual(d.one, [d.chips[1]], 'only its words');
  assert.ok(d.some > 0 && d.some < d.all);
  assert.equal(d.none, EN.dict_none);
  assert.equal(d.again, d.all, 'Clear shows them all');
});

// The front (2027-01-01, docs/design/page-walk-2027-01.md). Seen red that day on the page before it (HOS_WEB_DIR): "a card for
// each shelf to learn from and the three other faces" (0).
test('the Library opens on its shelves as pictures, and the filters wait behind one button', { skip }, async () => {
  const run = await open(1366);
  const shelves = JSON.parse(read(ROOT, 'data', 'library', 'index.json')).categories.filter((c) => c.picture);
  assert.ok(shelves.filter((c) => c.section === 'Learn').length >= 7, 'every shelf of Learn has a picture');
  const first = await run(async () => {
    const pics = [...document.querySelectorAll('.lib-front .hos-picture-card img')];
    await Promise.all(pics.map((i) => i.decode().catch(() => {})));
    return { cards: pics.length, drawn: pics.filter((i) => i.naturalWidth > 0).length, filters: document.getElementById('lib-tags').offsetHeight, open: location.hash };
  });
  assert.equal(first.cards, shelves.length + 3, 'a card for each shelf to learn from and the three other faces');
  assert.deepEqual([first.drawn, first.filters, first.open], [first.cards, 0, '#overview'], 'each with its drawing, no filter in the way, over the document the catalog names');
  const filter = (what) => run((w) => {
    if (w) (w === 'button' ? document.getElementById('lib-filter') : document.querySelector(w)).click();
    return { rows: document.getElementById('lib-tags').offsetHeight > 0, button: document.getElementById('lib-filter').textContent, note: (document.querySelector('.lib-filter-note') || {}).textContent || '' };
  }, what);
  assert.equal((await filter('button')).rows, true, 'one press opens them');
  const on = await filter('#lib-tags [data-tag="safety"]');
  assert.deepEqual([on.rows, on.button], [false, 'Filter: Safety critical'], 'choosing one closes them, and the button names it');
  assert.match(on.note, /^Showing only Safety critical/, 'and so does the list');
  assert.equal((await filter('.lib-filter-clear')).button, 'Filter', 'taken off where the list says it');
  const water = JSON.parse(read(ROOT, 'data', 'library', 'index.json')).categories.find((c) => c.name === 'Water').docs[0];
  const press = (r) => r(async () => {
    [...document.querySelectorAll('.lib-front .hos-picture-card')].find((b) => b.textContent === 'Water').click();
    await new Promise((x) => setTimeout(x, 300));
    const row = document.querySelector('.lib-doc.active');
    return { open: row.textContent, seen: row.getBoundingClientRect().top > 0 && row.getBoundingClientRect().bottom < innerHeight, pane: document.getElementById('page-app').dataset.pane, front: !!document.querySelector('.lib-front') };
  });
  assert.deepEqual(await press(run), { open: water.title, seen: true, pane: 'shelves', front: false }, 'a card opens its shelf at its first guide');
  const phone = await open(412);
  assert.deepEqual(await press(phone), { open: water.title, seen: true, pane: 'shelves', front: false }, 'a phone shows the shelf');
});
