// The website's Websites page looks like the app's and says the same words (2026-12-22,
// docs/design/web-native-parity.md, rung 4). The app's (src/gui/pages/websites.rs): the title, a line,
// the topics as buttons, then each topic's cards under its title in the topic's colour, nothing bold. The
// website had a hint bar, a note in a box, round letters in made-up colours for icons, pills, a round +
// over the page and a window over it for adding; and both had their words in the code.
//
// Run: node --test scripts/tests/websites-look-web.test.js
//
// What it proves:
//  1. The frame, boxes and buttons are the shared ones, nothing is bold, and every word is by key, the
//     app's too.
//  2. On the screen the title, a topic's title and a card have the app's sizes, a topic's title its
//     colour, every website of the file has a card, and a card is a link that opens a new window.
//  3. A topic's button and the search narrow the list, and the keyboard stays on the button pressed.
//  4. Add a website asks for what is missing, keeps one with https:// put before its address, shows it
//     as text (never as markup or a script link), and Remove takes it off; other topics' sites stay.
//  5. A phone holds the page with the form open.
//
// 2 to 5 run the page in a headless browser and skip, saying so, where there is none. CI has one.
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
const HTML = read(WEB, 'pages', 'websites.html'), APP = read(WEB, 'pages', 'websites-app.js');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const WORDS = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).websites_page;
const FILE = JSON.parse(read(ROOT, 'data', 'web', 'sites.json'));
const RS = read(ROOT, 'src', 'gui', 'pages', 'websites.rs');

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test('the frame, boxes and buttons are the shared ones, nothing is bold, every word is by key', () => {
  assert.match(HTML, /<main id="page-app" class="hos-page">/, 'the shared page frame');
  assert.doesNotMatch(HTML, /page-hint|eli5|modal|fab/, "one line under the title, and no window over the page");
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  for (const m of HTML.matchAll(/<button [^>]*>/g)) assert.match(m[0], /hos-button (primary|secondary|ghost)/, m[0].slice(0, 80));
  for (const m of APP.matchAll(/make\('button', '([^']*)'/g)) assert.match(m[1], /hos-button (primary|secondary|ghost)/, m[0]);
  for (const m of APP.matchAll(/say\('(\w+)'/g)) assert.ok(WORDS[m[1]], 'the word file has ' + m[1]);
  const native = [...RS.matchAll(/"websites_page\.(\w+)"/g)].map((m) => m[1]);
  assert.ok(native.length > 10, 'the app asks for its words by key');
  for (const k of native) assert.ok(WORDS[k], 'the word file has ' + k);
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
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/websites` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  assert.ok(await PW.until(() => run(() => !!document.querySelector('.site-card') && document.querySelectorAll('#topics button').length > 1)), 'the page never drew its websites');
  return run;
}

// Seen red 2026-12-22 with every topic in the accent: "each topic in the file's order, in its colour".
test("the title, a topic and a card have the app's sizes, a topic its colour, and every website its card", { skip }, async () => {
  const d = await (await open(1280))(() => {
    const token = (name) => { const p = document.createElement('p'); p.style.cssText = name; document.body.append(p); const s = getComputedStyle(p), out = [s.fontSize, s.color]; p.remove(); return out; };
    const at = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return [s.fontSize, s.fontWeight]; };
    const card = document.querySelector('.site-card');
    return {
      size: Object.fromEntries(['sm', 'base', 'xl', '3xl'].map((n) => [n, token(`font-size:var(--text-${n})`)[0]])),
      title: at('h1'), topic: at('.sites-title'), name: at('.site-name'), desc: at('.site-desc'), tall: card.offsetHeight,
      colours: [...document.querySelectorAll('.sites-title')].map((h) => [h.textContent, getComputedStyle(h).color]),
      tokens: Object.fromEntries(['accent', 'info', 'success', 'warning', 'danger'].map((n) => [n, token(`color:var(--${n})`)[1]])),
      cards: [...document.querySelectorAll('.site-card')].map((a) => [a.querySelector('.site-name').textContent, a.querySelector('.site-icon').textContent, a.getAttribute('href'), a.target, a.rel]),
      tip: card.title || card.getAttribute('data-native-title') || '',
    };
  });
  const of = (n) => [d.size[n], '400'];
  assert.deepEqual(d.title, of('3xl'), 'the title size');
  assert.deepEqual(d.topic, of('xl'), "a topic's title at the heading size");
  assert.deepEqual(d.name, of('base'), "a website's name at the body size");
  assert.deepEqual(d.desc, of('sm'), 'its words small');
  assert.ok(d.tall >= 130, "a card as tall as the app's: " + d.tall);
  assert.deepEqual(d.colours, FILE.categories.map((c) => [c.name, d.tokens[c.color]]), "each topic in the file's order, in its colour");
  const byTopic = FILE.categories.flatMap((c) => FILE.sites.filter((s) => s.category === c.id));
  assert.deepEqual(d.cards, byTopic.map((s) => [s.name, s.icon, s.url, '_blank', 'noopener']), 'every website of the file');
});

// Seen red 2026-12-22 without the focus put back: "the keyboard stays on the button".
test("a topic's button and the search narrow the list, and the keyboard stays", { skip }, async () => {
  const d = await (await open(1280))(() => {
    const shown = () => [...document.querySelectorAll('.sites-title')].map((h) => h.textContent), names = () => [...document.querySelectorAll('.site-name')].map((h) => h.textContent);
    const type = (w) => { const s = document.getElementById('site-search'); s.value = w; s.dispatchEvent(new Event('input')); };
    const button = [...document.querySelectorAll('#topics button')].find((b) => b.textContent === 'Games');
    button.focus(); button.click();
    const out = { one: shown(), on: document.activeElement.textContent, pressed: [...document.querySelectorAll('#topics [aria-pressed=true]')].map((b) => b.textContent) };
    document.querySelector('#topics button').click();
    type('wikipedia'); out.found = names();
    type('games'); out.topic = shown();
    type('zzzz'); out.none = document.getElementById('site-list').textContent;
    return out;
  });
  assert.deepEqual(d.one, ['Games'], 'one topic');
  assert.equal(d.on, 'Games', 'the keyboard stays on the button');
  assert.deepEqual(d.pressed, ['Games']);
  assert.ok(d.found.includes('Wikipedia') && d.found.length < 5, 'the search: ' + d.found);
  assert.ok(d.topic.includes('Games'), 'a topic is searched too');
  assert.equal(d.none, WORDS.no_match);
});

// Seen red 2026-12-22 with the empty form accepted: "it says what it needs, and keeps nothing"; and with
// no https:// put before an address: "kept, under its topic, as text".
test('a website of your own is asked for, kept, shown as text, and removed', { skip }, async () => {
  const d = await (await open(1280))(() => {
    const at = (id) => document.getElementById(id), save = () => at('add-site').requestSubmit(), out = {};
    const mine = () => [...document.querySelectorAll('.sites > li')].filter((li) => li.querySelector('.site-remove')).map((li) => { const a = li.querySelector('a'); return [a.querySelector('.site-name').textContent, a.getAttribute('href'), li.closest('section').querySelector('h2').textContent]; });
    const kept = () => JSON.parse(localStorage.getItem('hos_bookmarks_v1') || '[]').length;
    at('add-open').click();
    out.opened = [!at('add-site').hidden, document.activeElement.id];
    save(); out.missing = [at('add-says').textContent, at('add-says').hidden, kept()];
    at('add-name').value = '<b>Mine</b>'; at('add-address').value = 'example.com/a'; save();
    at('add-open').click(); at('add-name').value = 'A script'; at('add-address').value = 'javascript:alert(1)'; at('add-topic').value = 'games'; save();
    out.closed = [at('add-site').hidden, document.activeElement.id];
    out.mine = mine(); out.kept = kept(); out.markup = document.querySelectorAll('.site-name b').length;
    out.script = [...document.querySelectorAll('.site-card')].filter((a) => a.protocol === 'javascript:').length;
    document.querySelectorAll('.site-remove').forEach(() => document.querySelector('.site-remove').click());
    out.after = [mine().length, kept(), document.querySelectorAll('.site-card').length];
    return out;
  });
  assert.deepEqual(d.opened, [true, 'add-name'], 'the form opens on its first box');
  assert.deepEqual(d.missing, [WORDS.add_needs, false, 0], 'it says what it needs, and keeps nothing');
  assert.deepEqual(d.closed, [true, 'add-open'], 'and closes on the button that opened it');
  assert.deepEqual(d.mine, [['A script', 'https://javascript:alert(1)', 'Games'], ['<b>Mine</b>', 'https://example.com/a', WORDS.yours]], 'kept, under its topic, as text');
  assert.equal(d.kept, 2);
  assert.equal(d.markup + d.script, 0, 'never markup, never a script link');
  assert.deepEqual(d.after, [0, 0, FILE.sites.length], 'removed, the rest left');
});

// Seen red 2026-12-22 with the form 480 across: "within the phone: 496".
test('a phone holds the page with the form open', { skip }, async () => {
  const wide = await (await open(412))(() => {
    document.getElementById('add-open').click();
    return Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth).map((e) => Math.ceil(e.getBoundingClientRect().right)));
  });
  assert.ok(wide <= 413, 'within the phone: ' + wide);
});
