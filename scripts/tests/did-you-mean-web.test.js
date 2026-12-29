// The page for an address that is not here offers the page that was meant (2026-12-28, web/pages/404.html and
// not-found-app.js; the operator: "Like one that pops up if a page was misspelled and possibly offer correct
// alternatives?").
//
// Run: node --test scripts/tests/did-you-mean-web.test.js
//
// What it proves:
//  1. The same page but for capitals, a slash at the end, ".html" or "/pages/" in front opens at once, with its ?part and
//     #part, and never the address it is already at.
//  2. A letter missing, doubled, swapped or wrong finds the page, at most three of them, and its name in the reader's own
//     language does too. An address like nothing here finds nothing.
//  3. The address is a stranger's text: every suggestion and jump is one of our own addresses, and what is shown is short,
//     with no spaces or hidden letters.
//  4. In a browser: the big button, its name, icon and hint; a hostile address drawn as text; the jump; and the page as it
//     was, with the way to the search, where nothing is close. (It skips, saying so, where there is no browser.)
//  5. web/shared/site-pages.js is what scripts/gen-page-meta.js writes, with no page for the server's operators.
//
// Seen red 2026-12-28: 4 on the page before it ("null" for the big button); and with one rule of not-found-app.js broken at
// a time: 1 without the guard for its own address ("/start goes round for ever"), 2 without the swapped letters ("/laws from
// /lwas") and without the pages' names ("/home from /home-plan"), 1, 3 and 4 with the ?part written before the page ("goes
// outside our list"), and 4 with the address written as markup, with the big button's words kept on one line ("nowrap", off a phone's
// side at 200%), and in Spanish while the words could arrive before the page was there ("Something went wrong").

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
const PAGES = require(path.join(WEB, 'shared', 'site-pages.js'));
const NF = require(path.join(WEB, 'pages', 'not-found-app.js'));
const words = (lang) => JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', lang + '.json'), 'utf8'));
const en = words('en');
const word = (table, key) => key.split('.').reduce((o, p) => (o == null ? o : o[p]), table);
const named = (lang) => { const w = words(lang); return (p) => word(w, p.name) || word(en, p.name); };
const near = (at, lang = 'en') => NF.near(at, named(lang)).map((p) => p.path);
const at = (pathname, search = '', hash = '') => ({ pathname, search, hash });

test('the same page written another way opens at once, with its ?part and #part', () => {
  for (const [asked, page] of [['/Library', '/library'], ['/library/', '/library'], ['/library.html', '/library'], ['/pages/library.html', '/library'],
    ['/PAGES/How-To.HTML', '/how-to'], ['/SETTINGS//', '/settings'], ['/Chat/Read/', '/chat/read'], ['/Index.html', '/'], ['/Start', '/start']]) {
    assert.strictEqual(NF.sameButFor(at(asked, '?q=soap', '#top')), page + '?q=soap#top', asked);
  }
  for (const p of PAGES) assert.strictEqual(NF.sameButFor(at(p.path)), null, p.path + ' goes round for ever');
  for (const asked of ['/donat', '/howto', '/nothing-like-it', '/library/soap']) assert.strictEqual(NF.sameButFor(at(asked)), null, asked + ' is a guess, so no jump');
});

test('a typing mistake finds the page that was meant, in the reader\'s language too', () => {
  for (const [asked, page] of [['/donat', '/donate'], ['/libary', '/library'], ['/setings', '/settings'], ['/coloney', '/colony'], ['/lwas', '/laws'],
    ['/calandar', '/calendar'], ['/roadmpa', '/roadmap'], ['/howto', '/how-to'], ['/how_to', '/how-to'], ['/goverance', '/governance'], ['/musicc', '/music'],
    ['/chta', '/chat'], ['/donwload', '/download'], ['/libary/soap', '/library'], ['/Setings.html', '/settings'], ['/home-plan', '/home']]) {
    assert.strictEqual(near(asked)[0], page, page + ' from ' + asked + ': ' + near(asked));
  }
  assert.strictEqual(near('/biblioteca', 'es')[0], '/library', '/biblioteca in Spanish');
  assert.strictEqual(near('/bibloteca', 'es')[0], '/library', '/bibloteca in Spanish');
  assert.strictEqual(near('/configuracion', 'es')[0], '/settings', 'without its accent');
  assert.strictEqual(near('/' + encodeURIComponent('图书馆'), 'zh')[0], '/library', 'in Chinese');
  assert.deepStrictEqual(near('/aps').slice(0, 2), ['/apps', '/maps'], 'the same first letter goes first');
  for (const p of PAGES) assert.ok(near(p.path + 'x').length <= 3, 'three at the most');
  for (const asked of ['/', '/x', '/qqqq', '/wp-login.php', '/zebra-crossing', '/.env', '/a/b/c']) assert.deepStrictEqual(near(asked), [], asked);
});

test('nobody can use it to send people elsewhere, or to write on the page', () => {
  const ours = new Set(PAGES.map((p) => p.path));
  for (const p of ours) assert.match(p, /^\/(?:[a-z][a-z/-]*)?$/, p);
  for (const asked of ['//evil.example', '/\\evil.example', '/%2F%2Fevil.example', '/%2F%2F', '/%5C%5Cevil.example/library', 'javascript:alert(1)', '/javascript:alert(1)',
    '/https://evil.example/donate', '//evil.example/%2e%2e/donat', '/%', '/%E0%A4%A', '/<img src=x onerror=alert(1)>', '/library%00', '/__proto__', '/' + 'a'.repeat(5000)]) {
    for (const to of near(asked)) assert.ok(ours.has(to), asked + ' offers ' + to);
    const to = NF.sameButFor(at(asked, '?next=//evil.example', '#//evil.example'));
    assert.ok(to === null || ours.has(to.split('?')[0]), asked + ' goes outside our list: ' + to);
    assert.ok(Array.from(NF.shown(asked)).length <= 61, 'cut short');
  }
  assert.strictEqual(NF.shown('/call%20this%20number%E2%80%AE%0Anow'), '/call%20this%20number%20now', 'no sentence, no letters that turn the line round');
  assert.strictEqual(NF.shown('/configuraci%C3%B3n'), '/configuración', 'a reader\'s own letters are readable');
});

test('the page in a browser: the guess on top, a hostile address as text, and the way to the search', { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser();
  try {
    // The page is ready once its frame is up, the reader's language is on, and it has said which address was asked for,
    // the last thing it writes. Before 2026-12-29 only the frame was waited for, and on a slow machine the test read the
    // page too early: "in Spanish" found no guess, or the address was still empty.
    // The frame can be up while the rest of the page is still being read, with no `nf-asked` in it yet, so the document
    // must be complete too.
    const ready = () => {
      const asked = document.getElementById('nf-asked');
      return location.protocol === 'http:' && document.readyState === 'complete' && !!document.querySelector('.hub-nav') && !!document.getElementById('hos-rich-tooltip')
        && window.i18n.getLanguage() === window.wantedLanguage && (!asked || !!asked.textContent);
    };
    const look = async (address, fn, lang = 'en') => {
      // A profile of its own: the page before it, still closing, wrote its language over this one's.
      const { browserContextId } = await browser.cdp('Target.createBrowserContext');
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      await browser.cdp('Page.enable', {}, sessionId);
      // The reader's language.
      await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `window.wantedLanguage = '${lang}'; localStorage.setItem('humanity_language', '${lang}');` }, sessionId);
      await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${address}` }, sessionId);
      for (let i = 0; i < 100; i++) {
        try { if (await PW.run(browser.cdp, sessionId, ready)) break; } catch (e) { /* on its way */ }
        await new Promise((r) => setTimeout(r, 100));
      }
      const seen = await PW.run(browser.cdp, sessionId, fn);
      await browser.cdp('Target.disposeBrowserContext', { browserContextId });
      return seen;
    };
    const page = () => {
      const best = document.querySelector('.nf-best'), box = document.getElementById('nf-near');
      return { best: best && { words: best.textContent, href: best.getAttribute('href'), icon: !!best.querySelector('svg'), hint: best.dataset.tipDesc, tall: best.offsetHeight >= 44, above: best.getBoundingClientRect().top < document.querySelector('[data-i18n="not_found.lede"]').getBoundingClientRect().top },
        offered: box ? box.querySelectorAll('a').length : 0, door: document.querySelector('.nf-ways a').className, search: !!document.querySelector('.nf-ways a[href="/start"]'), asked: (document.getElementById('nf-asked') || {}).textContent, images: document.querySelectorAll('main img, main script').length, wraps: best && getComputedStyle(best).whiteSpace,
        broke: (document.getElementById('hos-error-banner') || {}).textContent };
    };
    const guess = await look('/donat', page);
    assert.deepStrictEqual(guess.best, { words: en.not_found.did_you_mean.replace('{{name}}', en.nav.donate), href: '/donate', icon: true, hint: en.page_meta.donate, tall: true, above: true });
    assert.strictEqual(guess.asked, en.not_found.asked.replace('{{address}}', '/donat'));
    assert.match(guess.door, /secondary/, 'one button stands out');
    assert.strictEqual(guess.wraps, 'normal', 'its words go on a second line on a phone with large text');
    assert.strictEqual(guess.broke, undefined, 'nothing failed on the page');
    const spanish = await look('/bibloteca', page, 'es');
    assert.deepStrictEqual([spanish.best && spanish.best.href, spanish.broke], ['/library', undefined], 'in Spanish, where the page said: ' + spanish.asked);
    const hostile = await look('/%3Cimg%20src=x%20onerror=alert(1)%3E', page);
    assert.strictEqual(hostile.images, 0, 'the address is text');
    assert.match(hostile.asked, /<img%20src=x%20onerror=alert\(1\)>$/);
    assert.deepStrictEqual([hostile.best, hostile.offered, hostile.search], [null, 0, true], 'nothing close: the page as it is, and the search');
    assert.match(hostile.door, /primary/);
    assert.strictEqual(await look('/Rules/?q=soap#a', () => location.pathname + location.search + location.hash), '/rules?q=soap#a');
  } finally { await browser.close(); server.close(); }
});

test('the list of pages is the one the generator writes, without the operators\' pages', () => {
  const list = require(path.join(ROOT, 'scripts', 'gen-page-meta.js')).planList();
  assert.deepStrictEqual(list.problems, []);
  assert.strictEqual(list.have, list.want, 'run node scripts/gen-page-meta.js');
  for (const p of ['/404', '/hi', '/ops', '/dev', '/server-settings', '/widgets']) assert.ok(!PAGES.some((x) => x.path === p), p + ' is not offered');
});
