'use strict';
/* A page kept behind the account leads to signing in, and back (2027-01-01, docs/design/page-walk-2027-01.md: Notes said
   "Unlock your key" and had nothing to press). web/shared/sign-in.js on Notes, Stuff and Organisations:
    1. Nobody's key in this browser: two large choices. "I am new here" opens the welcome step, "I have an account" the
       chat's restore form, and both remember the page.
    2. A key locked with a passphrase: one button, which asks for the passphrase again after "Not now".
    3. Chat's bar leads back to the page somebody came from, and only ever to a page of this site. */
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const PAGES = { notes: ['notes-locked', 'nav.notes'], stuff: ['sf-locked', 'nav.stuff'], orgs: ['og-signed-out', 'nav.orgs'], earnings: ['ea-locked', 'nav.earnings'] };

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** A page in a browser of its own (nothing kept from another page's), and a way to run something in it. */
async function visit(address, before = '') {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false }, sessionId);
  if (before) await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: before }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${address}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  run.press = async (sel) => {
    const at = await run((s) => { const r = document.querySelector(s).getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; }, sel);
    for (const type of ['mousePressed', 'mouseReleased']) await browser.cdp('Input.dispatchMouseEvent', { type, ...at, button: 'left', clickCount: 1 }, sessionId);
  };
  /** Until `ok` says something other than false or nothing, in whichever page the press led to. */
  run.until = async (ok, arg) => {
    for (let i = 0; i < 150; i++) {
      const got = await run(ok, arg).catch(() => null);
      if (got) return got;
      await new Promise((r) => setTimeout(r, 100));
    }
    return null;
  };
  return run;
}
const cards = (id) => {
  const host = document.getElementById(id);
  if (!host || host.hidden) return null;
  const all = [...host.querySelectorAll('button.hos-picture-card')];
  return all.length && all.every((c) => c.querySelector('img').naturalWidth) ? all.map((c) => c.querySelector('strong').textContent) : null;
};

// Seen red 2027-01-01 on the pages before it (HOS_WEB_DIR): "notes: two choices with pictures" (actual null).
test('1. with no key here, a page shows two large choices, and each leads to signing in', { skip }, async () => {
  for (const [page, [id, name]] of Object.entries(PAGES)) {
    const run = await visit('/' + page);
    assert.deepEqual(await run.until(cards, id), [EN.sign_in.new, EN.sign_in.have], `${page}: two choices with pictures`);
    await run((host) => document.getElementById(host).querySelectorAll('button')[0].click(), id);
    const to = await run.until(() => location.pathname === '/start' && !!document.getElementById('fd-welcome-name') && { search: location.search, back: JSON.parse(sessionStorage.getItem('hos_sign_in_back')) });
    assert.deepEqual(to, { search: '?welcome=1&return=/chat', back: { path: '/' + page, page: name } }, `${page}: a newcomer chooses a name first`);
  }
});

// Seen red 2027-01-01 with index-preflight.js before it: null, the browser having gone to /chat/read#restore, where
// nothing restores (the welcome step's own "Restore from recovery phrase" went there too).
test('1b. "I have an account" opens the restore form, in a browser with no key', { skip }, async () => {
  const run = await visit('/notes');
  await run.until(cards, 'notes-locked');
  await run(() => document.getElementById('notes-locked').querySelectorAll('button')[1].click());
  assert.equal(await run.until(() => !!document.getElementById('login-restore-overlay') && location.pathname), '/chat');
});

test('2. with a key that is locked, one button asks for its passphrase again', { skip }, async () => {
  const locked = `if (!localStorage.getItem('humanity_key_wrapped')) localStorage.setItem('humanity_key_wrapped', JSON.stringify({ salt: '00'.repeat(16), iv: '00'.repeat(12), ct: btoa('x'.repeat(48)) }));`;
  const run = await visit('/notes', locked);
  await run.until(() => !!document.querySelector('.hos-key-window'));
  await run((not) => [...document.querySelectorAll('.hos-key-window button')].find((b) => b.textContent === not).click(), EN.calls.mic_not_now);
  const said = await run.until(() => { const h = document.getElementById('notes-locked'); return !h.hidden && !document.querySelector('.hos-key-window') && [...h.querySelectorAll('button')].map((b) => b.textContent); });
  assert.deepEqual(said, [EN.passphrase.unlock]);
  await run.press('#notes-locked button'); // a real press: the window comes back only for something the person does
  assert.ok(await run.until(() => !!document.querySelector('.hos-key-window')), 'the window that asks for it opens');
});

test('3. the bar leads back to a page of this site, and to nowhere else', { skip }, async () => {
  const run = await visit('/notes');
  await run.until(cards, 'notes-locked');
  const where = await run(() => {
    const ask = (v) => { sessionStorage.setItem('hos_sign_in_back', typeof v === 'string' ? v : JSON.stringify(v)); return HosSignIn.cameFrom(); };
    const out = [{ path: '//evil.example', page: 'nav.notes' }, { path: 'https://evil.example/', page: 'nav.notes' }, { path: '/notes?x=1', page: 'nav.notes' }, { path: '/notes', page: '<b>' }, { path: 'javascript:alert(1)', page: 'nav.notes' }, {}, 'not json', 'null'].map(ask);
    return { out, good: ask({ path: '/orgs', page: 'nav.orgs' }) };
  });
  assert.deepEqual(where.out, Array(8).fill(null));
  assert.deepEqual(where.good, { path: '/orgs', page: 'nav.orgs' });
  const words = await run(() => { HosSignIn.offerBack(); HosSignIn.offerBack(); return [...document.querySelectorAll('#hos-sign-in-back')].map((b) => [...b.children].map((c) => c.textContent)); });
  assert.deepEqual(words, [[EN.sign_in.done, EN.sign_in.back.replace('{{page}}', EN.nav.orgs), EN.sign_in.stay]], 'one bar');
  await run(() => document.querySelector('#hos-sign-in-back button').click());
  assert.equal(await run.until(() => location.pathname === '/orgs' && sessionStorage.getItem('hos_sign_in_back') === null), true, 'back, and the bar is not offered again');
});

// The chat shows the bar once the server knows them, which is when it shows a new account its 24 words.
test('4. Chat loads it and offers the way back', () => {
  const html = fs.readFileSync(path.join(WEB, 'chat', 'index.html'), 'utf8'), app = fs.readFileSync(path.join(WEB, 'chat', 'app.js'), 'utf8');
  assert.ok(html.indexOf('/shared/sign-in.js') > 0 && html.indexOf('/shared/sign-in.js') < html.indexOf('/chat/app.js'));
  const confirmed = app.slice(app.indexOf('function onIdentityConfirmed()'));
  assert.ok(confirmed.indexOf('HosSignIn.offerBack()') > 0 && confirmed.indexOf('HosSignIn.offerBack()') < confirmed.indexOf('drawSaveWords()'));
});
