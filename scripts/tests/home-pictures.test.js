// Home plans opens with the houses as pictures, and the sums are behind a press (2027-01-01).
//
// Run: node --test scripts/tests/home-pictures.test.js
//
// What it proves:
//  1. Each picture of data/gui/pictures/home_<design>.svg is what scripts/gen-home-pictures.js draws from the house and
//     garden files of today: a house that changes cannot keep an old picture.
//  2. The website's page shows a house large first, with its words and its four tanks as full as the figures say, and every
//     other house of data/homes/plans.json with a press on its small picture, on a computer (all on one screen) and on a
//     phone. "Build it for real" lists the Library's books; the worksheet under them is shut, and opens with a press.
//
// 2 runs the page in a headless browser and skips, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const { picture } = require(path.join(ROOT, 'scripts', 'gen-home-pictures.js'));
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8').replace(/\r\n/g, '\n');
const { plans: PLANS, build: BUILD } = JSON.parse(read('data', 'homes', 'plans.json'));
const FIGURES = JSON.parse(read('data', 'homes', 'figures.json'));
const EN = JSON.parse(read('data', 'i18n', 'en.json'));
const words = (key) => key.split('.').reduce((at, k) => at && at[k], EN);

// Seen red 2027-01-01 with one bed more in data/homes/gardens/orchard.ron: "homestead_long is out of date".
test('each picture is what the house and garden files of today give', () => {
  assert.ok(PLANS.length >= 5);
  for (const p of PLANS) {
    assert.ok(picture(p) === read('data', 'gui', 'pictures', `home_${p.design}.svg`), `${p.design} is out of date: run node scripts/gen-home-pictures.js`);
    assert.ok(words(p.name) && words(p.line), `${p.design} has its words`);
  }
});

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

test('a house with its tanks comes first, every other is a press away, and the sums are behind one', { skip }, async () => {
  server = await PW.serve();
  browser = await PW.openBrowser();
  for (const width of [1280, 412]) {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 720, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/home` }, sessionId);
    const d = await PW.run(browser.cdp, sessionId, async (many) => {
      const wait = async (is) => { for (const end = Date.now() + 120000; Date.now() < end && !is();) await new Promise((r) => setTimeout(r, 100)); };
      const at = (id) => document.getElementById(id), picks = () => [...(at('h-list')?.children || [])], text = (id) => at(id).textContent;
      const ready = (img) => img.complete && img.naturalWidth > 0;
      await wait(() => picks().length === many && picks().every((b) => ready(b.querySelector('img'))) && document.querySelector('#o-loops .card-cell, #o-loops .data-table'));
      const inside = (e) => { const b = e.getBoundingClientRect(); return b.width > 0 && b.left >= 0 && b.right <= innerWidth + 0.5; };
      const sheet = at('o-worksheet'), sums = at('o-loops');
      const seen = () => sums.getClientRects().length > 0 && sums.checkVisibility();
      const shown = [];
      for (const b of picks()) {
        b.click();
        await wait(() => ready(at('h-picture')));
        shown.push({
          name: text('h-name'), line: text('h-line'), people: text('h-people'), pressed: b.getAttribute('aria-pressed'), drawn: ready(at('h-picture')), inside: [b, at('h-picture'), at('h-tanks')].every(inside),
          tanks: [...document.querySelectorAll('.plan-tank')].map((t) => [t.querySelector('.tank i').getBoundingClientRect().height / t.querySelector('.tank').clientHeight, t.querySelector('.much').textContent]),
        });
      }
      const out = { shown, line: document.querySelector('.plans-line').textContent, foot: picks()[0].getBoundingClientRect().bottom + scrollY, first: at('h-plans').getBoundingClientRect().top < sheet.getBoundingClientRect().top, shut: !seen() };
      at('h-real').click();
      await wait(() => at('h-book-list').children.length > 0);
      out.books = [...at('h-book-list').querySelectorAll('a')].map((l) => [l.getAttribute('href'), l.textContent]);
      sheet.querySelector('summary').click();
      await new Promise((r) => setTimeout(r, 50));
      return { ...out, opened: seen() };
    }, PLANS.length);
    PLANS.forEach((p, i) => {
      const c = d.shown[i], day = FIGURES[p.design];
      assert.deepEqual([c.name, c.line, c.people, c.pressed], [words(p.name), words(p.line), EN.home_plans.people.one, 'true'], `${p.design} at ${width}: its words`);
      assert.ok(c.drawn, `${p.design} at ${width}: its picture is drawn`);
      assert.ok(c.inside, `${p.design} at ${width}: inside the screen`);
      ['food', 'water', 'power', 'air'].forEach((id, t) => {
        const full = Math.min(1, day[id].makes / day[id].needs);
        assert.ok(Math.abs(c.tanks[t][0] - full) < 0.03, `${p.design}'s ${id} at ${width}: ${c.tanks[t]} for ${full}`);
      });
    });
    assert.equal(d.line, EN.home_plans.line, 'what the pictures show');
    assert.ok(d.first, 'the houses come first');
    if (width > 768) assert.ok(d.foot <= 720, `one screen holds them all, to the small pictures' names: ${d.foot}`);
    assert.deepEqual(d.books.map(([to]) => to), BUILD.map((slug) => '/library#' + slug), 'every book, in its order');
    assert.ok(d.books.every(([, name]) => name), 'by its name');
    assert.ok(d.shut, 'the sums are behind a press');
    assert.ok(d.opened, 'and open with it');
  }
});
