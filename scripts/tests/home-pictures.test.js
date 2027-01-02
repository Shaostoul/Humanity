// Home plans opens with the houses as pictures, and the sums are behind a press (2027-01-01).
//
// Run: node --test scripts/tests/home-pictures.test.js
//
// What it proves:
//  1. Each picture of data/gui/pictures/home_<design>.svg is what scripts/gen-home-pictures.js draws from the house and
//     garden files of today: a house that changes cannot keep an old picture.
//  2. The website's page shows every plan of data/homes/plans.json first, its picture drawn and its words under it, on a
//     computer and on a phone; the worksheet under them is shut, and opens with a press.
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
const PLANS = JSON.parse(read('data', 'homes', 'plans.json')).plans;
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

// Seen red 2027-01-01 with the worksheet open in the markup: "the sums are behind a press", and with a plan's picture
// misspelled: "homestead at 1280: its picture is drawn".
test('the houses come first, and the sums are behind a press', { skip }, async () => {
  server = await PW.serve();
  browser = await PW.openBrowser();
  for (const width of [1280, 412]) {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/home` }, sessionId);
    const d = await PW.run(browser.cdp, sessionId, async (many) => {
      const cards = () => [...document.querySelectorAll('#h-list .card-cell')];
      const there = () => cards().length === many && cards().every((c) => c.querySelector('img').complete) && document.querySelector('#o-loops .card-cell, #o-loops .data-table');
      for (const end = Date.now() + 120000; Date.now() < end && !there();) await new Promise((r) => setTimeout(r, 100));
      const sheet = document.getElementById('o-worksheet'), sums = document.getElementById('o-loops');
      const seen = () => sums.getClientRects().length > 0 && sums.checkVisibility();
      const out = {
        cards: cards().map((c) => { const i = c.querySelector('img'), b = i.getBoundingClientRect(); return { name: c.querySelector('.card-name').textContent, line: c.querySelector('.words').textContent, drawn: i.naturalWidth > 0, inside: b.left >= 0 && b.right <= innerWidth && b.width > 200 }; }),
        line: document.querySelector('.plans-line').textContent,
        first: cards().length > 0 && cards()[0].getBoundingClientRect().top < sheet.getBoundingClientRect().top,
        shut: !seen(),
      };
      sheet.querySelector('summary').click();
      await new Promise((r) => setTimeout(r, 50));
      return { ...out, opened: seen() };
    }, PLANS.length);
    assert.equal(d.cards.length, PLANS.length, `every plan at ${width}`);
    PLANS.forEach((p, i) => {
      const c = d.cards[i];
      assert.ok(c.drawn, `${p.design} at ${width}: its picture is drawn`);
      assert.ok(c.inside, `${p.design} at ${width}: inside the screen`);
      assert.deepEqual([c.name, c.line], [words(p.name), words(p.line)], `${p.design} at ${width}: its words`);
    });
    assert.equal(d.line, EN.home_plans.line, 'what the pictures show');
    assert.ok(d.first, 'the houses come first');
    assert.ok(d.shut, 'the sums are behind a press');
    assert.ok(d.opened, 'and open with it');
  }
});
