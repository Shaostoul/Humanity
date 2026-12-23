// The website's People page looks like the app's (2026-12-21, docs/design/web-native-parity.md, rung 4).
// The app's (src/gui/pages/people.rs, people/look_up.rs): five cards in a column of 860 points at the
// left, each headed at the heading size, the small words of egui's own labels, nothing bold, and a
// notice in the warning colour when the server does not answer. The website had a middle column, bold
// headings, buttons and boxes of its own, and the same grey words for an answer and for none.
//
// Run: node --test scripts/tests/people-look-web.test.js
//
// What it proves:
//  1. The frame, the cards, the buttons, the boxes and the notice are the shared ones, with no bold
//     and no colour of its own.
//  2. The counts, the names, their roles and Look up are drawn at the app's sizes and colours, and
//     every control has a hint.
//  3. A server that does not answer is a notice in the warning colour, and "nothing listed" is not.
//  4. A phone holds every part: the box and its button on one line, nothing past the screen's edge.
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
const HTML = read(WEB, 'pages', 'people.html'), APP = read(WEB, 'pages', 'people-app.js');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const RUST = read(ROOT, 'src', 'gui', 'pages', 'people.rs');

test("the frame, the cards and the controls are the shared ones, and nothing is bold", () => {
  assert.match(HTML, /<main id="page-app" class="hos-page dense">/, 'the shared page frame');
  assert.match(HTML, /<h1 class="hos-section-header" /, "the title is the app's section_header");
  const column = /const COLUMN: f32 = ([\d.]+);/.exec(RUST);
  assert.ok(column && CSS.includes(`#page-app > * { max-width: ${parseInt(column[1], 10)}px; }`), "the column is the app's");
  assert.equal((HTML.match(/<section class="hos-card pp-card"/g) || []).length, 5, 'five cards');
  assert.equal((HTML.match(/<h2 class="hos-card-title"/g) || []).length, 5, 'each with its heading');
  for (const m of (HTML + APP).matchAll(/<(button|a) [^>]*>/g)) if (!/data-term/.test(m[0])) assert.match(m[0], /class="hos-button (primary|secondary)( sm)?"/, m[0].slice(0, 90));
  for (const m of HTML.matchAll(/<input [^>]*>/g)) assert.match(m[0], /class="hos-text"/, m[0].slice(0, 90));
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  assert.doesNotMatch(CSS, /#[0-9a-fA-F]{6}\b|rgba?\(/, 'theme tokens only');
  assert.match(APP, /'hos-alert warning'/, 'a failure is the shared notice');
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The page with a stand-in server's answers; `down`: one that answers nothing. */
async function open(width, down) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch, down = ${!!down};
    const J = (v, s) => Promise.resolve(new Response(JSON.stringify(v), { status: s || 200 })), M = (name, role, k) => ({ name, role, public_key: k.repeat(64), joined_at: '2026-11-02 10:00:00' });
    window.fetch = (u, i) => { u = String(u);
      if (/api\\/server-info/.test(u)) return down ? J({}, 500) : J({ member_count: 12, users_online: 5, game_players: 2 });
      if (/api\\/server-operator/.test(u)) return J({ operator: { responsible: 'River Co-op' } });
      if (/api\\/members\\?staff/.test(u)) return J({ members: [] });
      if (/api\\/members/.test(u)) return down ? J({}, 500) : J({ total: 60, members: [M('Ann', 'admin', 'ab'), M('Cat', 'member', 'ef')] });
      return real(u, i); }; })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1200, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/people` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 60 && !document.querySelector('.pp-name, #people-directory .hos-alert'); i++) await new Promise((r) => setTimeout(r, 100)); });
  return (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
}
const skip = Browser ? false : 'no browser found here';

test("the counts and the names are drawn at the app's sizes and colours", { skip }, async () => {
  const run = await open(1280);
  const d = await run(async () => {
    const box = document.createElement('div'); document.body.append(box);
    const token = (p, v) => { box.style.cssText = p + ':var(' + v + ')'; return getComputedStyle(box)[p === 'color' ? 'color' : 'fontSize']; };
    const css = (q) => { const e = getComputedStyle(document.querySelector(q)); return [e.fontSize, e.color, e.fontWeight]; };
    const want = { title: token('font-size', '--text-3xl'), heading: token('font-size', '--text-xl'), small: token('font-size', '--text-sm'), accent: token('color', '--accent'), secondary: token('color', '--text-secondary') };
    const bare = [...document.querySelectorAll('#page-app button, #page-app a, #page-app input')].filter((e) => !e.dataset.term && !e.dataset.tipDesc && !e.dataset.i18nTip && !e.title).map((e) => e.outerHTML.slice(0, 80));
    const r = { want, h1: css('#page-app h1'), h2: css('#page-app h2'), tile: css('.pp-tile-value'), name: css('.pp-name'), role: css('.pp-role'), left: document.querySelector('.pp-card').getBoundingClientRect().left - document.querySelector('.hos-col').getBoundingClientRect().right, wide: document.querySelector('.pp-card').offsetWidth, tiles: document.querySelectorAll('.pp-tile').length, look: document.querySelectorAll('.pp-row button.hos-button.sm').length, bare };
    box.remove(); return r;
  });
  assert.deepEqual([d.h1[0], d.h1[2]], [d.want.heading, '400'], "the page's name: widgets::section_header, the heading size");
  assert.deepEqual([d.h2[0], d.h2[2]], [d.want.heading, '400'], "a card's heading");
  assert.deepEqual(d.tile, [d.want.title, d.want.accent, '400'], 'a count');
  assert.deepEqual(d.name, [d.want.small, d.want.accent, '400'], 'a name');
  assert.deepEqual(d.role, [d.want.small, d.want.secondary, '400'], 'a role');
  assert.ok(d.left < 10 && d.wide === 860, 'the column starts at the left, by the corners\' icons: ' + d.left + ', ' + d.wide);
  assert.deepEqual([d.tiles, d.look], [3, 2], 'three counts, and Look up on each row');
  assert.deepEqual(d.bare, [], 'every control says what it does');
});

test('a server that does not answer is a notice, and an empty list is not', { skip }, async () => {
  const run = await open(1280, true);
  const d = await run(async () => {
    const box = document.createElement('div'); box.style.color = 'var(--warning)'; document.body.append(box);
    const warning = getComputedStyle(box).color, alerts = (id) => [...document.querySelectorAll('#' + id + ' .hos-alert.warning')].map((e) => getComputedStyle(e).borderTopColor);
    document.getElementById('people-did').value = 'nonsense'; document.getElementById('people-look-up-form').requestSubmit(); await new Promise((r) => setTimeout(r, 100));
    return { warning, counts: alerts('people-counts'), directory: alerts('people-directory'), staff: alerts('people-staff'), found: alerts('people-found') };
  });
  assert.deepEqual(d.counts, [d.warning], 'the counts');
  assert.deepEqual(d.directory, [d.warning], 'the directory');
  assert.deepEqual(d.found, [d.warning], 'what was typed is no DID');
  assert.deepEqual(d.staff, [], 'nobody listed is an answer');
});

test('a phone holds every part', { skip }, async () => {
  const run = await open(412);
  const d = await run(async () => {
    const mid = (q) => { const r = document.querySelector(q).getBoundingClientRect(); return Math.round((r.top + r.bottom) / 2); };
    // 412 and not innerWidth: a phone's page grows to hold what runs past the screen.
    return { past: [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > 413).map((e) => e.tagName + '.' + e.className),
      search: mid('#people-search') - mid('#people-search-form button'), did: mid('#people-did') - mid('#people-look-up-form button') };
  });
  assert.deepEqual(d.past, [], 'nothing past the edge');
  assert.ok(Math.abs(d.search) <= 1 && Math.abs(d.did) <= 1, 'the box and its button on one line');
});
