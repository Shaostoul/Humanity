// A page with nothing in it yet (2027-01-01, docs/design/ui-system.md "A page with nothing in it yet"): one
// picture, two sentences and one thing to do, on Market, Votes, Watch and Music of the website
// (web/shared/empty-page.js; the app's src/gui/widgets/empty_page.rs draws the same).
//
// Run: node --test scripts/tests/empty-page-web.test.js
//
//  1. Each of the four shows it, with its picture drawn, its words and a button a person can press; it is inside
//     a phone's width; and no control of Music's first page does nothing.
//  2. Pressing it does the thing: Votes opens the form, the others lead to the app.
//  3. It goes when there is something to show: an open proposal takes its place, a closed one does not.
//  4. Under the button stand the things the page is for and one example, in a broken line and marked as one
//     (data/gui/empty_pages.json); every icon is drawn and every word is there, in both apps the same.
//
// Seen red 2027-01-01: with the picture's file name misspelled ("market: its picture is drawn"), with the old gray
// line back on Votes ("votes: one picture"), with a closed proposal counted as something to vote on ("nothing open"), with the
// word Example left off, and with an icon's name misspelled (4).
//
// In a headless browser; skips, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
const word = (key) => key.split('.').reduce((o, k) => o[k], EN);

const MORE = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'empty_pages.json'), 'utf8')).pages;

const PAGES = [
  { page: 'market', words: 'market.empty_words', button: 'market.empty_app', href: '/download' },
  { page: 'votes', words: 'votes.empty_words', button: 'votes.new_proposal', href: null },
  { page: 'watch', words: 'watch.empty_words', button: 'watch.get_app', href: '/download' },
  { page: 'music', words: 'music_page.web_empty_words', button: 'music_page.web_listen_app', href: '/download' },
];

let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** `page` at `width`, on a server that holds nothing but `proposals`. */
async function open(page, width, proposals = []) {
  const answers = [['/tally', null], ['/api/v2/proposals', proposals], ['/api/v2/objects', { objects: [] }], ['/api/live', { streams: [] }]];
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch, answers = ${JSON.stringify(answers)};
    window.fetch = (u, i) => { const a = answers.find((x) => String(u && u.url || u).includes(x[0]));
      return a ? Promise.resolve(new Response(JSON.stringify(a[1]), { status: 200, headers: { 'content-type': 'application/json' } })) : real(u, i); }; })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/${page}` }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  await run(async () => {
    const shown = () => [...document.querySelectorAll('.hos-empty img, .hos-fold[data-pid]')].some((e) => e.offsetParent && (e.tagName !== 'IMG' || (e.complete && e.parentElement.querySelector('.hos-empty-example'))));
    // By the clock: a tab behind another counts its tenths of a second as whole ones.
    for (const end = Date.now() + 20000; Date.now() < end && !shown();) await new Promise((r) => setTimeout(r, 100));
  });
  return run;
}

const look = () => {
  const seen = [...document.querySelectorAll('.hos-empty')].filter((e) => e.offsetParent);
  const box = seen[0], img = box && box.querySelector('img'), b = box && box.querySelector('.hos-button');
  const r = box && box.getBoundingClientRect();
  const said = (e) => [!!e.querySelector(':scope > svg, :scope > .hos-icon'), ...[...e.querySelectorAll('strong, span, small')].filter((x) => !x.closest('.hos-icon')).map((x) => x.textContent)];
  return { boxes: seen.length, pictures: box ? box.querySelectorAll('img').length : 0, drawn: !!img && img.naturalWidth > 0 && img.getBoundingClientRect().width > 200,
    words: box && box.querySelector('p').textContent, button: b && b.textContent, href: b && b.getAttribute('href'), hint: !!(b && b.dataset.tipDesc),
    title: box && (box.querySelector('h2') || {}).textContent, could: box ? [...box.querySelectorAll('.hos-empty-could .hos-empty-thing')].map(said) : [], example: box && box.querySelector('.hos-empty-example') ? [...box.querySelectorAll('.hos-empty-example')].map((e) => [getComputedStyle(e).borderTopStyle, e.querySelector('.status-badge').textContent, ...said(e.querySelector('.hos-empty-thing'))]) : [],
    wide: box ? [...box.querySelectorAll('*')].filter((e) => e.getBoundingClientRect().right > innerWidth + 1).length : 0,
    left: r && r.left, right: r && r.right, dead: [...document.querySelectorAll('main button:disabled, main button[disabled]')].filter((e) => e.offsetParent).length };
};

test('each page says what it will be good for, in a picture, two sentences and a button', { skip }, async () => {
  server = server || await PW.serve();
  browser = browser || await PW.openBrowser();
  // All are looked at before one is judged, so a failure leaves no page half open.
  const seen = await Promise.all(PAGES.flatMap((p) => [1280, 412].map(async (width) => [p, width, await (await open(p.page, width))(look)])));
  for (const [p, width, d] of seen) {
    const at = p.page + ' at ' + width;
    assert.deepEqual([d.boxes, d.pictures], [1, 1], p.page + ': one picture');
    assert.ok(d.drawn, at + ': its picture is drawn');
    assert.equal(d.words, word(p.words), at);
    assert.equal(d.words.split(/[.!?](?:\s|$)/).filter(Boolean).length, 2, at + ': two sentences');
    assert.deepEqual([d.button, d.href, d.hint], [word(p.button), p.href, true], at);
    assert.ok(d.left >= 0 && d.right <= width, at + ': inside the window: ' + d.left + ' to ' + d.right);
    const more = MORE['page_' + p.page], says = (x) => [true, ...[x.name, x.line, x.foot].filter(Boolean).map(word)];
    assert.deepEqual([d.title, d.could], [more.title && word(more.title), (more.could || []).map(says)], at + ': what it is for');
    assert.deepEqual(d.example, [['dashed', word('empty_page.example'), ...says(more.example)]], at + ': one example, marked as one');
    assert.equal(d.wide, 0, at + ': nothing past the edge');
    if (p.page === 'music') assert.equal(d.dead, 0, 'no control that does nothing');
  }
});

test('its button does the thing, and it goes once there is something', { skip }, async () => {
  server = server || await PW.serve();
  browser = browser || await PW.openBrowser();
  const row = (id, closes_at) => ({ proposal_object_id: id, proposer_did: 'did:hum:a', proposal_type: 'local_rule', scope: 'local', opens_at: 1, closes_at });
  const votes = await open('votes', 1280, [row('old', 2)]);
  assert.equal((await votes(look)).boxes, 1, 'nothing open: a closed one is nothing to vote on');
  const form = await votes(() => { const f = document.getElementById('propose-form'), was = f.hidden; document.querySelector('.hos-empty .hos-button').click(); return [was, f.hidden]; });
  assert.deepEqual(form, [true, false], 'the button opens the form');
  const open1 = await open('votes', 1280, [row('now', Date.now() + 864e5)]);
  assert.equal((await open1(look)).boxes, 0, 'an open proposal takes its place');
});
