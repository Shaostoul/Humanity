#!/usr/bin/env node
/**
 * HOW LONG A PAGE KEEPS A SLOW PHONE WAITING (docs/design/words-i18n.md section 13): each page opened for the first time over a slow
 * connection, on a processor slowed down, and the moments a person notices:
 *
 *   seen    the first words or pictures stand on the screen
 *   works   the page's own scripts have run and its words are there, so its buttons do what they say
 *   loaded  everything the page asked for at the start has come
 *   KB      what came over the line, packed as the live server packs it
 *
 * The pages come from this folder on 127.0.0.1, over HTTP/2 as the live server sends them (all files of a page at once, where the older way
 * hands out six at a time: the chat has 169), and every /api request answers 404, so two runs compare the website and nothing else.
 * A computer that is busy with something else makes every number larger, so a change is measured beside what was there before:
 * --against opens the page from both, in turn, and says the middle of the runs of each. Scripts and styles come as the servers send them,
 * without our comments (scripts/bare-web.js), where the scripts/ beside that web/ can make them.
 *
 *   node scripts/web-speed.js [--against <an older copy of web/>] [--pages front,chat,game,donate] [--langs en,es] [--runs 3]
 *                             [--kbs 400] [--wait 150] [--slow 4] [--large]
 *   node scripts/web-speed.js --site https://united-humanity.us     the same on a live server, which is only read
 */
'use strict';
const http = require('node:http'), http2 = require('node:http2'), zlib = require('node:zlib'), fs = require('node:fs'), path = require('node:path');
const { spawnSync } = require('node:child_process');
const PW = require('./phone-web.js'), BARE = require('./bare-web.js');

const ROOT = path.resolve(__dirname, '..');
const arg = (name, other) => { const i = process.argv.indexOf('--' + name); return i < 0 ? other : process.argv[i + 1]; };
const PAGES = arg('pages', 'front,chat,game,donate').split(','), LANGS = arg('langs', 'en,es').split(',');
const RUNS = Number(arg('runs', 3)), KBS = Number(arg('kbs', 400)), WAIT = Number(arg('wait', 150)), SLOW = Number(arg('slow', 4));

/** In front of the pages' own server: what is text goes out packed, as nginx does it. Each answer is made once and kept, so what this
 *  computer needs to make it is in no number but the first. HTTP/2 wants a certificate: one for this run alone, which the browser is told to
 *  take. */
function packed(inner) {
  const kept = new Map(), dir = fs.mkdtempSync(path.join(require('./lib/scratch.js').dir(), 'hum-web-speed-'));
  const made = spawnSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '1', '-subj', '/CN=localhost', '-keyout', 'key.pem', '-out', 'cert.pem'], { cwd: dir, encoding: 'utf8', env: { ...process.env, MSYS_NO_PATHCONV: '1' } });
  if (made.status !== 0) throw new Error('openssl made no certificate: ' + (made.stderr || made.error));
  const own = { key: fs.readFileSync(path.join(dir, 'key.pem')), cert: fs.readFileSync(path.join(dir, 'cert.pem')) };
  fs.rmSync(dir, { recursive: true, force: true });
  return http2.createSecureServer({ ...own, allowHTTP1: true }, (req, res) => {
    const had = kept.get(req.url);
    if (had) { res.writeHead(had[0], had[1]); res.end(had[2]); return; }
    http.get({ host: '127.0.0.1', port: inner.address().port, path: req.url }, (from) => {
      const parts = [];
      from.on('data', (d) => parts.push(d)).on('end', () => {
        let body = Buffer.concat(parts);
        const head = { 'content-type': from.headers['content-type'] || 'application/octet-stream', 'cache-control': 'no-cache, must-revalidate' };
        if (/text|javascript|json|svg/.test(head['content-type'])) { body = zlib.gzipSync(body, { level: 6 }); head['content-encoding'] = 'gzip'; }
        kept.set(req.url, [from.statusCode, head, body]);
        res.writeHead(from.statusCode, head);
        res.end(body);
      });
    }).on('error', () => { res.writeHead(502); res.end(); });
  });
}

/** The pages whose address is not their name. Without a key /chat leads to the reading page, so the chat itself is opened as by somebody who
 *  just joined. */
const ADDRESS = { front: '/', chat: '/chat#joined', chat_read: '/chat/read' };

/** In the page, before anything of it: writes down when it works: every script of its own has run, those marked `defer` too. */
const WATCH = `(() => { let all = false; document.addEventListener('DOMContentLoaded', () => { all = true; }); const t = setInterval(() => {
  if (!all || !window.i18n || !window.hosNavItems && !document.querySelector('nav, header')) return;
  if (i18n.t('common.close') === 'common.close' || i18n.getLanguage() !== (localStorage.getItem('humanity_language') || 'en')) return;
  window.__works = performance.now(); clearInterval(t);
}, 10); })();`;

async function once(browser, origin, page, lang) {
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  const say = (method, params) => browser.cdp(method, params || {}, sessionId);
  await PW.emulate(browser.cdp, sessionId, 412, 915);
  await say('Page.enable');
  await say('Security.setIgnoreCertificateErrors', { ignore: origin.startsWith('https://127.0.0.1') });
  await say('Network.enable');
  // The language chosen, and the computer's own fonts opened: a browser started a moment ago spends more than a second of a
  // slowed processor on opening Windows' font files (traced 2027-01-02), which a phone in use has done long before.
  await say('Page.navigate', { url: origin + '/shared/manifest.json' });
  await PW.run(browser.cdp, sessionId, async (code) => {
    for (let n = 0; n < 50 && location.protocol === 'about:'; n++) await new Promise((r) => setTimeout(r, 20));
    localStorage.setItem('humanity_language', code);
    for (const face of ['sans-serif', 'monospace', '"Segoe UI"', 'Arial']) for (const weight of [400, 600, 700]) {
      const p = document.body.appendChild(document.createElement('p'));
      p.style.cssText = 'font:' + weight + ' 16px ' + face;
      p.textContent = 'Words 123 ▾ ☰ ✓ → 🌍 中文 हिन्दी ไทย';
    }
    return document.body.offsetHeight;
  }, lang);
  await say('Network.clearBrowserCache');
  await say('Page.addScriptToEvaluateOnNewDocument', { source: WATCH });
  await say('Network.emulateNetworkConditions', { offline: false, latency: WAIT, downloadThroughput: KBS * 1024, uploadThroughput: KBS * 256 });
  await say('Emulation.setCPUThrottlingRate', { rate: SLOW });
  await say('Page.navigate', { url: origin + (ADDRESS[page] || '/' + page) });
  const look = async () => {
    const until = async (is) => { for (let n = 0; n < 900 && !is(); n++) await new Promise((r) => setTimeout(r, 50)); };
    await until(() => window.__works && performance.getEntriesByType('navigation')[0].loadEventEnd);
    const nav = performance.getEntriesByType('navigation')[0], all = performance.getEntriesByType('resource').filter((e) => e.startTime < nav.loadEventEnd);
    const seen = performance.getEntriesByName('first-contentful-paint')[0];
    const large = all.sort((a, b) => b.transferSize - a.transferSize).slice(0, 5).map((e) => Math.round(e.transferSize / 1024) + ' ' + new URL(e.name).pathname);
    return { seen: seen ? seen.startTime : 0, works: window.__works || 0, loaded: nav.loadEventEnd, kb: (nav.transferSize + all.reduce((n, e) => n + e.transferSize, 0)) / 1024, files: all.length + 1, large };
  };
  // A page that goes on to another address while it is looked at (the chat does) is looked at again there.
  let got = null;
  for (let n = 0; n < 5 && !got; n++) got = await PW.run(browser.cdp, sessionId, look).catch((e) => { if (!/navigated|context|closed/i.test(e.message)) throw e; return null; });
  if (!got) throw new Error(page + ' did not stay open');
  await browser.cdp('Target.disposeBrowserContext', { browserContextId });
  return got;
}

async function main() {
  const sites = [], live = arg('site', '').replace(/\/+$/, '');
  if (live) sites.push({ name: 'live', origin: live });
  else for (const web of [arg('against', ''), '']) {
    if (!web && sites.length === 1 && !arg('against', '')) break;
    if (web) process.env.HOS_WEB_DIR = web; else delete process.env.HOS_WEB_DIR;
    const root = web ? path.dirname(path.resolve(web)) : ROOT, light = fs.mkdtempSync(path.join(require('./lib/scratch.js').dir(), 'hum-web-speed-light-'));
    process.env.HOS_WEB_SENT = fs.existsSync(path.join(root, 'scripts', 'bare-web.js')) && BARE.make(light, root) ? light : '';
    const inner = await PW.serve(), front = packed(inner);
    await new Promise((r) => front.listen(0, '127.0.0.1', r));
    sites.push({ name: web ? 'before' : arg('against', '') ? 'now' : '', origin: `https://127.0.0.1:${front.address().port}`, inner, front });
  }
  const browser = await PW.openBrowser();
  const middle = (list) => list.sort((a, b) => a - b)[Math.floor(list.length / 2)];
  console.log(`first visit at ${KBS} KB a second, ${WAIT} ms to the server and back, a processor ${SLOW} times slower; ${RUNS} run(s), the middle one`);
  for (const lang of LANGS) for (const page of PAGES) {
    for (const site of sites) { site.runs = []; await once(browser, site.origin, page, lang); }
    for (let n = 0; n < RUNS; n++) for (const site of sites) site.runs.push(await once(browser, site.origin, page, lang));
    for (const { name, runs } of sites) {
      const s = (key) => (middle(runs.map((r) => r[key])) / 1000).toFixed(1) + ' s';
      console.log(`${lang} ${page.padEnd(8)} ${name.padEnd(6)} seen ${s('seen').padStart(6)}  works ${s('works').padStart(6)}  loaded ${s('loaded').padStart(6)}  ${Math.round(runs[0].kb).toString().padStart(5)} KB in ${runs[0].files} files`);
      if (process.argv.includes('--large')) console.log('     ' + runs[0].large.join(', '));
    }
  }
  await browser.close();
  for (const { front, inner } of sites.filter((s) => s.front)) { front.close(); inner.close(); }
}
if (require.main === module) main().then(() => process.exit(0), (e) => { console.error(e); process.exit(1); });
module.exports = { packed, once };
