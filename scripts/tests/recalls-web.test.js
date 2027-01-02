// Was one of your things recalled? The website's half (web/shared/recalls.js, web/pages/stuff-app.js) against the same
// cases as the app's (crates/humanity-protocol/src/recalls_tests.rs, src/gui/pages/stuff_recalls_tests.rs), and the
// Market's "I own one" (web/pages/real-products.js). docs/design/real-products.md, rung 2.
//
// Run: node --test scripts/tests/recalls-web.test.js
//
// What the page does is tried in a headless browser, with a stand-in for the server's list. The real one is never asked.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { pathToFileURL } = require('url');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const json = (file) => JSON.parse(fs.readFileSync(path.join(ROOT, file), 'utf8'));
const SAVED = json('scripts/tests/fixtures/recalls-v1.json');
const EN = json('data/i18n/en.json');
const SAYS = EN.stuff.recall;
const fill = (text, vars) => text.replace(/\{\{(\w+)\}\}/g, (_, k) => vars[k]);

// Seen red 2027-01-01 with the dashes left in the number ("aeuc-32089 f25" found nothing).
test('a number finds the recalls that name it, however it is written, and a name finds none', async () => {
  const { listOf, key } = await import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'recalls.js')));
  const list = listOf(SAVED.handed_on);
  for (const c of SAVED.asked) assert.deepEqual(list.naming(c.number).map((r) => r.link), c.finds, c.number);
  assert.equal(key('CC-9011273-WW'), 'CC9011273WW');
});

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** A tab at `address`, with an identity of the test's own. The server's list is `answer`, or refused where that is null. */
async function open(address, answer, width = 1280) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const source = `(() => { const own = (n, v) => Object.defineProperty(window, n, { get: () => v, set() {}, configurable: false });
    own('getPqIdentity', async () => ({ dilithiumPublicHex: 'ab'.repeat(40) }));
    own('getPqStuffKey', () => crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']));
    const real = window.fetch; window.asked = [];
    window.fetch = (u, i) => { if (!String(u).includes('recall')) return real(u, i); window.asked.push([String(u), i || null]);
      return Promise.resolve(new Response(${JSON.stringify(JSON.stringify(answer))}, { status: ${answer ? 200 : 502} })); }; })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${address}` }, sessionId);
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

/** Puts a thing on the list, types its numbers one after another, and tells what the page says at each. */
const TYPES = async ([name, numbers]) => {
  const wait = async (ok) => { for (let i = 0; i < 2400 && !ok(); i++) await new Promise((r) => setTimeout(r, 50)); };
  const $ = (id) => document.getElementById(id), type = (e, v) => { e.value = v; e.dispatchEvent(new Event('input', { bubbles: true })); };
  await wait(() => $('sf-open') && !$('sf-open').hidden);
  type($('sf-new'), name);
  $('sf-add').click();
  const out = [{ asked: window.asked.length }];
  for (const number of numbers) {
    type(document.querySelector('[id^="sf-model-"]'), number);
    await new Promise((r) => setTimeout(r, 150));
    const box = document.querySelector('.recall');
    out.push({
      said: [...box.querySelectorAll('p')].map((p) => p.textContent), links: [...box.querySelectorAll('a')].map((a) => [a.href, a.rel, a.target]),
      tag: (document.querySelector('.tag.recalled') || {}).textContent || '', notice: $('sf-recalls').hidden ? '' : $('sf-recalls').textContent,
      asked: window.asked.slice(), out: document.documentElement.scrollWidth - document.documentElement.clientWidth,
    });
  }
  return out;
};

// Seen red 2027-01-01 with the number put into the question ("/api/recalls?model=...").
test('the page looks the number up at home: what it finds, what it does not, and one question without a number', { skip }, async () => {
  const [plane] = SAVED.handed_on.recalls.filter((r) => r.numbers.includes('4161'));
  for (const width of [1280, 412]) {
    const [before, name, short, none, found] = await (await open('/stuff', SAVED.handed_on, width))(TYPES, ['Model airplane', ['', '41', 'FD-C-DEF7X-01', '4161']]);
    assert.equal(before.asked, 0, 'nobody is asked while no thing has a number');
    assert.deepEqual([name.said, name.asked], [[], []]);
    assert.deepEqual([short.said, short.asked], [[SAYS.short], []]);
    assert.deepEqual(none.said, [fill(SAYS.none, { day: '1 January 2027' })]);
    assert.ok(!none.tag && !none.notice);
    assert.deepEqual(found.said, [SAYS.compare, fill(SAYS.title, { day: '27 March 2007', title: plane.title }), SAYS.credit]);
    assert.deepEqual(found.links, [[plane.link, 'noopener', '_blank']]);
    assert.deepEqual([found.tag, found.notice], [SAYS.tag, fill(SAYS.notice.one, { n: 1 })]);
    assert.deepEqual(found.asked, [['/api/recalls', null]], 'asked once, and nothing about the thing');
    assert.equal(found.out, 0, 'nothing sticks out at ' + width);
  }
});

test('a server that has no list is said to have none', { skip }, async () => {
  const [, d] = await (await open('/stuff', null))(TYPES, ['Model airplane', ['4161']]);
  assert.deepEqual([d.said, d.tag, d.notice], [[SAYS.unread], '', '']);
});

// Seen red 2027-01-01 with the number left behind.
test('"I own one" on the shelf puts the product on the Stuff list, with its number', { skip }, async () => {
  const run = await open('/market#real', SAVED.handed_on);
  const product = json('data/products/fractal_design.json').products[0];
  await run(async (name) => {
    const card = () => [...document.querySelectorAll('.real-card')].find((c) => c.innerText.includes(name));
    for (let i = 0; i < 1200 && !card(); i++) await new Promise((r) => setTimeout(r, 100));
    setTimeout(() => card().querySelector('button').click(), 50);
  }, product.name);
  await new Promise((r) => setTimeout(r, 1500));
  const d = await run(async () => {
    const at = (f) => document.querySelector(`[id^="sf-${f}-"]`);
    for (let i = 0; i < 1200 && !at('model'); i++) await new Promise((r) => setTimeout(r, 100));
    return [location.pathname, at('name').value, at('model').value, sessionStorage.getItem('hos_own')];
  });
  assert.deepEqual(d, ['/stuff', product.name, product.models[0], null]);
});
