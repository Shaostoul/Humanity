// What giving goes to, on the website's Donate page (2027-01-01, docs/design/funding.md): the sums of
// web/shared/giving.js, and the parts web/pages/donate-giving.js draws from the shipped lists and a server's.
//
// Run: node --test scripts/tests/giving-web.test.js
//
//  1. The sums are the app's (scripts/tests/fixtures/giving-v1.json, read by humanity-protocol's tests too).
//  2. A step says about what it comes to, and what it will be when that is known to change; its costs open
//     under the whole row, and add up. What comes in is said only where the server's books say it.
//  3. A list the server's owner changed stands in place of the shipped one, as text: markup in it is words.
//  4. A server near you: the smaller computers, or the strongest, which say that the estimate is one.
//
// 2 to 4 run in a headless browser and skip, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { pathToFileURL } = require('url');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const json = (...p) => JSON.parse(fs.readFileSync(path.join(ROOT, ...p), 'utf8'));
const FIXTURE = json('scripts', 'tests', 'fixtures', 'giving-v1.json');
const EN = json('data', 'i18n', 'en.json').donate_goal;
const DAY = (s) => Date.parse(s + 'T00:00:00Z') / 86400000;

/** giving.js imports server-books.js beside it, which node reads as it is. */
const sums = () => import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'giving.js')));

// Seen red 2027-01-01 with each yearly line rounded by itself: "yearly figures are rounded once, at the end".
test('the sums of the steps are the same as the app makes', async () => {
  const g = await sums();
  for (const c of FIXTURE.cases) {
    const day = DAY(c.day);
    const got = g.amounts(c.steps, day).map((a) => [a.own, a.total, a.next && a.next[0], a.next && a.next[1]]);
    assert.deepEqual(got, c.amounts, c.name);
  }
  for (const [cents, dollars] of FIXTURE.about) assert.equal(g.about(cents), dollars, String(cents));
  assert.deepEqual(g.months([{ as_of: '2027-01' }, { as_of: '2026-08' }, {}]), ['2026-08', '2027-01']);
  assert.equal(g.months([]), null);
});

test('the shipped steps come to what the page was asked to say', async () => {
  const g = await sums();
  const now = g.amounts(json('data', 'donate', 'steps.json').steps, DAY('2027-01-01'));
  assert.deepEqual(now.map((a) => [g.about(a.total), g.about(a.next[1])]), [[400, 440], [5010, 5050]]);
});

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The Donate page at `width`, with `own` as the server's lists and `books` as what its books say comes in. */
async function open(width, own) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const source = `(() => { const real = window.fetch, own = ${JSON.stringify(own)};
    window.fetch = (u, i) => (new URL(u, location.href).pathname === '/api/giving'
      ? Promise.resolve(new Response(JSON.stringify(own), { status: 200, headers: { 'content-type': 'application/json' } })) : real(u, i)); })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/donate` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  await run(async () => {
    for (let i = 0; i < 1200 && !document.querySelector('.giving-server'); i++) await new Promise((r) => setTimeout(r, 100));
    if (!document.querySelector('.giving-server')) throw new Error('never drawn: ' + document.querySelector('#page-app').innerText.slice(0, 600));
  });
  return run;
}
const fill = (words, vars) => words.replace(/\{\{(\w+)\}\}/g, (_, k) => vars[k]);

// Seen red 2027-01-01 with the words' places written {amount}: "1280: no word of the page has an empty place";
// with no estimate said of the strongest: "only the strongest have an estimate, and it says so"; with a bar
// drawn without books: "closed, and no bar without books"; and with the grid not dense: "1280: opening the
// first moves no card"; and with the month under each line: "1280: one month for them all is said once, on the card".
test('the shipped lists: steps whose costs open, a wishlist, and a server near you', { skip }, async () => {
  for (const width of [1280, 412]) {
    const run = await open(width, { steps: null, wishes: null });
    const d = await run(async () => {
      // The sums on a fixed day, whatever today is: the page's own functions, on the page's own lists.
      const g = await import('/pages/donate-giving.js');
      const lists = await g.load();
      const day = Date.parse('2027-01-01T00:00:00Z') / 86400000;
      const box = document.getElementById('giving-steps');
      g.drawSteps(box, lists, 0, day);
      const closed = { text: box.innerText, gauge: !!box.querySelector('.gauge') };
      const cards = [...box.querySelectorAll('.giving-step')], tops = cards.map((c) => Math.round(c.getBoundingClientRect().top));
      const wide = cards.map((c) => Math.round(c.getBoundingClientRect().width));
      const [first, button] = box.querySelectorAll('.giving-open');
      first.click();
      const moved = cards.map((c) => Math.round(c.getBoundingClientRect().top));
      first.click();
      button.click();
      const panel = document.getElementById(button.getAttribute('aria-controls')), r = panel.getBoundingClientRect();
      const opened = {
        text: panel.innerText, said: button.getAttribute('aria-expanded'), wide: Math.round(r.width), grid: Math.round(panel.parentElement.getBoundingClientRect().width),
        under: cards.every((c) => r.top >= c.getBoundingClientRect().bottom), same: cards.map((c) => Math.round(c.getBoundingClientRect().width)), link: panel.querySelector('a').href,
      };
      g.drawSteps(document.createElement('div'), lists, 12345, day);
      const other = document.createElement('div');
      g.drawSteps(other, lists, 12345, day);
      const servers = () => [...document.querySelectorAll('.giving-server')].map((e) => e.innerText);
      const today = servers();
      const pick = document.querySelectorAll('.giving-pick button');
      pick[1].click();
      return {
        closed, tops, wide, moved, opened, withBooks: [other.querySelectorAll('.gauge').length, other.textContent.split('$120 a month').length - 1],
        wishes: [...document.querySelectorAll('.giving-wish')].map((e) => e.innerText), hints: [...document.querySelectorAll('#giving-steps button, #giving-servers button, #giving-servers a')].every((b) => b.dataset.tipDesc || b.dataset.i18nTip),
        today, strong: servers(), pressed: [...pick].map((b) => b.getAttribute('aria-pressed')), widest: document.documentElement.scrollWidth, left: document.querySelector('#page-app').innerText.match(/\{+\w+\}+/g),
      };
    });
    assert.equal(d.left, null, width + ': no word of the page has an empty place');
    for (const words of ['About $400 a month', 'About $440 from April 2027', 'About $5,010 a month', 'Figures from August 2026 to January 2027.']) assert.ok(d.closed.text.includes(words), width + ': ' + words + ' in ' + d.closed.text);
    assert.ok(!d.closed.text.includes('$19,057') && !d.closed.gauge, 'closed, and no bar without books');
    for (const words of ['$19,057 a year', '$4,609.58 a month', '$5,010.58 a month', 'a university', 'Living wage data sourced from the Living Wage Institute']) assert.ok(d.opened.text.includes(words), width + ': ' + words + ' in ' + d.opened.text);
    assert.ok(!d.opened.text.includes('From February 2026.'), width + ': one month for them all is said once, on the card');
    assert.deepEqual([d.opened.said, d.opened.under, d.opened.link], ['true', true, 'https://livingwage.mit.edu/states/53'], width + ': under the cards, with its source');
    assert.deepEqual([d.opened.wide, d.opened.same], [d.opened.grid, d.wide], width + ': it takes the whole row, and no card changes its width');
    if (width > 700) assert.deepEqual(d.moved, d.tops, width + ': opening the first moves no card');
    assert.equal(d.tops[0] === d.tops[1], width > 700, width + ': side by side where there is room');
    assert.deepEqual(d.withBooks, [2, 2], 'what comes in, once on each step');
    const WISHES = json('data', 'donate', 'wishlist.json').wishes;
    assert.equal(d.wishes.length, WISHES.length);
    // A wish of several things costs what they add up to (wish-parts.test.js); the others have no price yet.
    WISHES.forEach((w, i) => assert.ok(d.wishes[i].includes(EN[w.kind]) && d.wishes[i].includes(EN.price_unknown) === !w.parts, 'no price is made up: ' + d.wishes[i]));
    assert.equal(d.today.length, 9, 'nine parts of the world');
    assert.ok(d.today.some((s) => s.includes('$941 a month') && s.includes('67 cents a person')), 'Japan: ' + JSON.stringify(d.today));
    assert.ok(!d.today.join().includes('Our estimate') && d.strong.length === 8 && d.strong.every((s) => s.includes('Our estimate')), 'only the strongest have an estimate, and it says so');
    assert.deepEqual([d.pressed, d.hints], [['false', 'true'], true]);
    assert.ok(d.widest <= width, width + ': nothing past the edge: ' + d.widest);
  }
});

// Seen red 2027-01-01 with a step's name written as markup: "The  billsAbout $13 a month", its tag gone.
test("a server's own lists stand in place of the shipped ones, as words", { skip }, async () => {
  const run = await open(1280, {
    steps: [{ id: 's', name: 'The <img src=x onerror="window.ran=1"> bills', lines: [{ id: 'a', what: 'A <b>thing</b>', usd: '12.50', every: 'month', as_of: '2027-02' }], link: 'javascript:alert(1)' }],
    wishes: [
      { id: 'a', name: 'An old phone', kind: 'need', got: '2027-02-03', thanks: 'Thank you!' },
      { id: 'b', name: 'A second screen', kind: 'want', usd: '180', usd_read: '2027-01-31', link: 'https://example.org/screen' },
    ],
  });
  const d = await run(() => ({
    steps: document.querySelector('#giving-steps').textContent, tags: document.querySelectorAll('#giving-steps img, #giving-steps b').length, ran: !!window.ran,
    links: [...document.querySelectorAll('#giving-steps a, #giving-wishes a')].map((a) => a.href), wishes: [...document.querySelectorAll('.giving-wish')].map((e) => e.innerText),
  }));
  assert.ok(d.steps.includes('The <img src=x') && d.steps.includes('About $13 a month') && !d.tags && !d.ran, JSON.stringify(d));
  assert.deepEqual(d.links, ['https://example.org/screen'], 'only an https page is ever opened');
  assert.ok(d.wishes[0].startsWith('Want') && d.wishes[0].includes(fill(EN.price, { amount: '$180', day: '31 January 2027' })), d.wishes[0]);
  assert.ok(d.wishes[1].includes(fill(EN.got, { day: '3 February 2027' })) && d.wishes[1].includes('Thank you!'), 'what came stands last: ' + d.wishes[1]);
});
