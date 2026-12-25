// The website's pages that show or write a server's books (docs/design/money-page.md), in a real headless
// browser with a stand-in server: the invented sample of fixtures/server-books-v1.json, signed with a key made
// here, answered at /api/server-books; an owner signed in on /server-settings; what the page publishes kept
// and answered from then on. Used by money-web.test.js, and by whoever wants a picture of the pages.
//
// Every request to a server's API is answered in the page itself, so nothing here reaches a real server.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const FIX = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'server-books-v1.json'), 'utf8'));
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const load = (...p) => import(pathToFileURL(path.join(WEB, ...p)).href);

/** Books signed as a server answers them, published two days before the fixture's day. */
async function signed(books) {
  const B = await load('shared', 'server-books.js');
  const { ml_dsa65, blake3 } = await load('shared', 'vendor', 'noble-pq.bundle.js');
  const key = ml_dsa65.keygen(new Uint8Array(32).fill(7));
  return B.signedSubmission(B.whole(books), Date.parse(FIX.today + 'T12:00:00Z') - 2 * 86400000, { authorPublicKey: key.publicKey, sign: async (m) => ml_dsa65.sign(m, key.secretKey), blake3 });
}

/** Runs before the page's own scripts: the fixture's day, a person with a key, and the server's answers. */
function STANDS_IN({ today, answer, status, role }) {
  const RealDate = Date;
  const off = RealDate.parse(today + 'T12:00:00') - RealDate.now();
  window.Date = class extends RealDate {
    constructor(...a) { if (a.length) super(...a); else super(RealDate.now() + off); }
    static now() { return RealDate.now() + off; }
  };
  const pkcs8 = [0x30, 0x2e, 2, 1, 0, 0x30, 5, 6, 3, 0x2b, 0x65, 0x70, 4, 0x22, 4, 0x20, ...new Array(32).fill(9)];
  try { localStorage.setItem('humanity_key_backup', JSON.stringify({ privateKeyPkcs8: btoa(String.fromCharCode(...pkcs8)) })); } catch { /* about:blank has no storage */ }
  const real = window.fetch;
  const server = window.__server = { books: answer, status, posts: [], refuse: null };
  const say = (v, code) => Promise.resolve(new Response(JSON.stringify(v), { status: code || 200, headers: { 'content-type': 'application/json' } }));
  window.fetch = (u, i) => {
    const at = new URL(String((u && u.url) || u), location.href).pathname;
    if (at === '/api/server-books') return server.status ? say({}, server.status) : say({ books: server.books });
    if (at === '/api/v2/objects') {
      const sent = JSON.parse(i.body);
      server.posts.push(sent);
      if (server.refuse) return say({ error: server.refuse[1] }, server.refuse[0]);
      server.books = sent;
      return say({ ok: true });
    }
    if (at === '/api/admin/stats') return say({ your_role: role, hourly_messages: [], system: {} });
    return real(u, i);
  };
}

let server = null;
let browser = null;
async function close() {
  if (browser) await browser.close();
  if (server) server.close();
  browser = server = null;
}

/** `url` in a window `width` wide. `opts`: `answer` (what /api/server-books holds), `status` (its refusal),
 * `role` (this person's on the server), `lang`. Returns {run, until, shot(file, selector)}. */
async function open(url, width, opts = {}) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  // Each window is a browser of its own, so what one owner keeps (IndexedDB) is never in the next test.
  const { browserContextId } = await browser.cdp('Target.createBrowserContext');
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const own = { today: FIX.today, answer: opts.answer === undefined ? null : opts.answer, status: opts.status || 0, role: opts.role || 'member' };
  const lang = `try { localStorage.setItem('humanity_language', ${JSON.stringify(opts.lang || 'en')}); } catch {}`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(${STANDS_IN.toString()})(${JSON.stringify(own)});${lang}` }, sessionId);
  if (width < 768) await PW.emulate(browser.cdp, sessionId, width, 915);
  else await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${url}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const until = async (what, fn, arg) => {
    for (const end = Date.now() + 20000; ;) {
      const v = await run(fn, arg).catch(() => false);
      if (v) return v;
      if (Date.now() > end) throw new Error('still waiting: ' + what);
      await new Promise((r) => setTimeout(r, 100));
    }
  };
  /** A picture of the element `selector` names, the whole of it: the window is made as tall as the page, so
   * the menus that stand on the window's edges stay clear of it. */
  const shot = async (file, selector) => {
    const tall = await run(() => document.documentElement.scrollHeight);
    const phone = width < 768;
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: Math.max(tall + 200, 1000), deviceScaleFactor: phone ? 2 : 1, mobile: phone }, sessionId);
    await new Promise((r) => setTimeout(r, 500));
    const clip = await run((sel) => { scrollTo(0, 0); const r = document.querySelector(sel).getBoundingClientRect(); return { x: 0, y: Math.max(0, r.top - 12), width: innerWidth, height: r.height + 24, scale: 1 }; }, selector);
    const { data } = await browser.cdp('Page.captureScreenshot', { format: 'png', clip }, sessionId);
    fs.writeFileSync(file, Buffer.from(data, 'base64'));
  };
  return { run, until, shot };
}

const found = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
module.exports = { FIX, signed, open, close, load, skip: found ? false : 'no browser found here' };
