// "Choose a picture" on the website's Profile page (2027-01-02, web/pages/profile-picture.js): a picture on this device goes
// to the server small and under no name of its own, its address stands in the box and on the card, and a server that will
// not keep it says why where it was asked for. The app's twin: src/gui/pages/profile_picture_tests.rs.
//
// Run: node --test scripts/tests/profile-picture-web.test.js
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const PW = require('../phone-web.js');

const Browser = require('../browser-webrtc.js').findBrowser();
let server = null, browser = null;
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page, its identity and its connection stood in for, and what the server answers an upload with. */
async function open(status, body) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const source = `(() => { const own = (n, v) => Object.defineProperty(window, n, { get: () => v, set() {}, configurable: false });
    window.sent = []; window.signedIn = 0;
    own('getPqIdentity', async () => ({ dilithiumPublicHex: 'ab'.repeat(40) }));
    own('createRelaySession', () => { const state = { status: 'idle' }; return { state, start() { window.signedIn++; setTimeout(() => Object.assign(state, { status: 'bound', uploadToken: 'tok en' }), 50); } }; });
    const real = window.fetch.bind(window);
    window.fetch = async (at, how) => {
      if (!String(at).startsWith('/api/upload')) return real(at, how);
      const file = how.body.get('file'), picture = await createImageBitmap(file);
      window.sent.push({ at, name: file.name, type: file.type, size: [picture.width, picture.height] });
      return new Response(${JSON.stringify(body)}, { status: ${status} });
    }; })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 1000, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/profile` }, sessionId);
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

/** In the page: choose a `w` by `h` picture (or a letter) for the box `id`, and wait for what it says. */
const choose = async ({ id, w, h }) => {
  const wait = async (ok) => { for (let i = 0; i < 1200 && !ok(); i++) await new Promise((r) => setTimeout(r, 100)); };
  await wait(() => window.HosProfilePicture && window.HosProfileCard);
  const before = window.signedIn;
  let file = new File(['Dear Ann'], 'Letter to Ann.png', { type: 'image/png' });
  if (w) {
    const c = document.createElement('canvas'); c.width = w; c.height = h; c.getContext('2d').fillRect(0, 0, w, h);
    file = new File([await new Promise((r) => c.toBlob(r, 'image/png'))], 'Our holiday.png', { type: 'image/png' });
  }
  // The file window cannot be opened from a test: the picker's answer is given to the same input.
  const click = HTMLInputElement.prototype.click; let input = null;
  HTMLInputElement.prototype.click = function () { input = this; };
  const button = document.querySelector(`[data-choose-picture="${id}"]`);
  button.click(); HTMLInputElement.prototype.click = click;
  const held = new DataTransfer(); held.items.add(file); input.files = held.files;
  input.dispatchEvent(new Event('change'));
  const said = document.getElementById(id + '-said');
  await wait(() => /good|warn/.test(said.className));
  return { before, sent: window.sent, signedIn: window.signedIn, box: document.getElementById('f-' + id).value, said: said.textContent, how: said.className,
    origin: location.origin, again: !button.disabled, words: window.i18n.t('profile.picture_unreadable') };
};

test('a picture from this device goes small, without its name, and its address stands in the box', { skip }, async () => {
  const d = await (await open(200, JSON.stringify({ url: '/uploads/9_picture.webp' })))(choose, { id: 'avatar-url', w: 1600, h: 800 });
  assert.equal(d.before, 0, 'the page signs in only once somebody chooses a picture');
  assert.equal(d.sent.length, 1);
  assert.deepEqual(d.sent[0].size, [512, 256], 'at most 512 across, its shape kept');
  assert.match(d.sent[0].name, /^picture\.(webp|jpg)$/, 'under no name of its own');
  assert.equal(d.sent[0].at, '/api/upload?token=tok%20en', 'an ordinary upload: in no public list');
  assert.equal(d.box, d.origin + '/uploads/9_picture.webp');
  assert.match(d.how, /good/);
  assert.ok(d.again, 'another can be chosen');
});

test('a server that will not keep it says why, and a letter is no picture', { skip }, async () => {
  const run = await open(403, 'Upload denied: only verified users can upload files. Ask an admin to verify you.');
  const d = await run(choose, { id: 'banner-url', w: 3000, h: 1000 });
  assert.deepEqual(d.sent[0].size, [1500, 500]);
  assert.equal(d.said, 'Upload denied: only verified users can upload files. Ask an admin to verify you.');
  assert.equal(d.box, '');
  const letter = await run(choose, { id: 'avatar-url' });
  assert.equal(letter.said, letter.words);
  assert.equal(letter.sent.length, 1, 'the letter never left');
});
