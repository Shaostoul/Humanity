#!/usr/bin/env node
/**
 * EVERY PAGE OF THE WEBSITE, drawn in one go for somebody who walks through them all (docs/design/page-walk-2027-01.md): in the window
 * of a common laptop (1366 x 768, as the app's pages are drawn by src/gui/page_walk_tests.rs) and on a phone (412 x 915). Beside each
 * picture two numbers: the words on the first screen without the menus, and how many screens long the page is.
 *
 * The pages come from this folder, served on 127.0.0.1. With --server the public answers (GET /api/...) are read from that server, so the
 * pages show what a visitor sees there; nothing is ever sent to it: every other request answers 404 here.
 *
 *   node scripts/walk-web.js <folder> [--server https://united-humanity.us] [--pages tasks,maps]
 */
'use strict';
const fs = require('node:fs'), http = require('node:http'), path = require('node:path');
const PW = require('./phone-web.js');

const arg = (name) => { const i = process.argv.indexOf(name); return i < 0 ? '' : process.argv[i + 1] || ''; };
const out = process.argv[2], from = arg('--server').replace(/\/+$/, ''), only = arg('--pages').split(',').filter(Boolean);
const SIZES = [['', 1366, 768], ['_phone', 412, 915]];

/** Every page with an address of its own: the files in web/pages, the front page as `front`, and the chat. */
function pages() {
  const files = fs.readdirSync(path.join(__dirname, '..', 'web', 'pages')).filter((f) => f.endsWith('.html')).map((f) => f.slice(0, -5));
  const all = files.map((f) => (f === 'index' ? ['front', '/'] : [f, '/' + f])).concat([['chat', '/chat'], ['chat_read', '/chat/read']]);
  return only.length ? all.filter(([id]) => only.includes(id)) : all;
}

/** In front of the pages' own server: the public answers of `from`, each asked for once. */
async function withAnswers(inner) {
  const kept = new Map();
  const answer = async (url) => {
    const r = await fetch(from + url, { headers: { accept: 'application/json' }, signal: AbortSignal.timeout(15000) });
    return { status: r.status, type: r.headers.get('content-type') || 'application/json', body: Buffer.from(await r.arrayBuffer()) };
  };
  const server = http.createServer(async (req, res) => {
    if (from && req.method === 'GET' && (req.url.startsWith('/api/') || req.url.startsWith('/releases/'))) {
      if (!kept.has(req.url)) kept.set(req.url, answer(req.url).catch(() => ({ status: 502, type: 'text/plain', body: Buffer.from('') })));
      const a = await kept.get(req.url);
      res.writeHead(a.status, { 'content-type': a.type });
      res.end(a.body);
      return;
    }
    http.get({ host: '127.0.0.1', port: inner.address().port, path: req.url }, (r) => { res.writeHead(r.statusCode, r.headers); r.pipe(res); }).on('error', () => res.end());
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', done));
  return server;
}

/** In the page: the words in sight without the menus and strips, which stand still, and the length in screens. */
const MEASURE = () => {
  const still = (e) => { for (; e && e !== document.body; e = e.parentElement) if (getComputedStyle(e).position === 'fixed') return true; return false; };
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  let words = 0;
  for (let n; (n = walk.nextNode());) {
    const e = n.parentElement;
    if (!n.data.trim() || !e || /^(SCRIPT|STYLE|NOSCRIPT)$/.test(e.tagName) || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) || still(e)) continue;
    const range = document.createRange();
    range.selectNodeContents(n);
    const r = range.getBoundingClientRect();
    if (r.bottom > 0 && r.top < innerHeight && r.right > 0 && r.left < innerWidth && r.width > 1) words += n.data.trim().split(/\s+/).length;
  }
  let long = document.documentElement.scrollHeight / innerHeight;
  for (const e of document.querySelectorAll('body *')) if (e.clientHeight > innerHeight * 0.4 && /auto|scroll/.test(getComputedStyle(e).overflowY) && !still(e)) long = Math.max(long, e.scrollHeight / e.clientHeight);
  return { words, screens: Math.round(long * 10) / 10, wide: document.documentElement.scrollWidth - innerWidth };
};

(async () => {
  if (!out) { console.error('usage: node scripts/walk-web.js <folder> [--server <address>] [--pages a,b]'); process.exit(1); }
  fs.mkdirSync(out, { recursive: true });
  const inner = await PW.serve(), server = await withAnswers(inner), browser = await PW.openBrowser();
  if (!browser) { console.error('no Chromium on this computer'); process.exit(2); }
  const told = {};
  for (const [id, at] of pages()) {
    for (const [tail, width, height] of SIZES) {
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      await browser.cdp('Page.enable', {}, sessionId);
      if (width < 768) await PW.emulate(browser.cdp, sessionId, width, height);
      else await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
      await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
      await new Promise((r) => setTimeout(r, 4500));
      try {
        const seen = await PW.run(browser.cdp, sessionId, MEASURE);
        const { data } = await browser.cdp('Page.captureScreenshot', { format: 'png' }, sessionId);
        fs.writeFileSync(path.join(out, 'web_' + id + tail + '.png'), Buffer.from(data, 'base64'));
        told[id + tail] = seen;
        console.log(`${id}${tail}: ${seen.words} words, ${seen.screens} screens${seen.wide > 0 ? ', ' + seen.wide + ' px too wide' : ''}`);
      } catch (e) { console.log(`${id}${tail}: no picture (${e.message})`); }
      await browser.cdp('Target.closeTarget', { targetId });
    }
  }
  fs.writeFileSync(path.join(out, 'web.json'), JSON.stringify(told, null, 1));
  await browser.close();
  server.close();
  inner.close();
  process.exit(0);
})();
