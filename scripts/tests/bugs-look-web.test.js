// The website's Bugs page looks and works like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4). The app's (src/gui/pages/bugs.rs): the page's name with Show who sent and Refresh, a form
// (title, description, severity, category) in a card, and what this server holds in cards. The website
// had its own form in bold and capitals, three boxes (steps, expected, actual) no list ever showed, and
// a report that never carried the version, name or key it said it did (BUG-640).
//
// Run: node --test scripts/tests/bugs-look-web.test.js
//
// What it proves:
//  1. The frame and the controls are the shared ones, with no bold; the app's words are the website's.
//  2. The list says what the app's says for each report; choices narrow it; a refusal says why; a vote
//     with no key on this device says what to do.
//  3. A report carries the version, this person's name and key, and is cleared only once saved; one
//     holding this person's recovery phrase is not sent; a report missing its words is not sent.
//  4. A phone holds the page.
//
// 2, 3 and 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read(WEB, 'pages', 'bugs.html'), APP = read(WEB, 'pages', 'bugs-app.js');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const RUST = read(ROOT, 'src', 'gui', 'pages', 'bugs.rs');

test("the frame and the controls are the shared ones, and the words are the app's, by key", () => {
  assert.match(HTML, /<main id="page-app" class="hos-page column">/, 'the shared page frame');
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  for (const m of HTML.matchAll(/<(button|input|select|textarea) [^>]*>/g)) assert.match(m[0], /class="(hos-button \w+|hos-text|hos-select)".*data-i18n-tip=/, m[0].slice(0, 90));
  for (const key of ['report_a_bug', 'version', 'title_label', 'title_placeholder', 'title_required', 'description', 'description_placeholder', 'description_required', 'severity_label', 'category_label',
    'screenshot_note', 'submit', 'sending_to_server', 'saved', 'on_this_server', 'loading', 'none_yet', 'load_failed', 'show_details', 'votes']) {
    assert.ok(RUST.includes('"bugs.' + key + '"'), 'the app: ' + key);
    assert.ok(HTML.includes('"bugs.' + key + '"') || APP.includes("'" + key + "'") || APP.includes("'bugs." + key + "'"), 'the website: ' + key);
  }
});

const DAY = 864e5;
const BUGS = [{ id: 12, title: 'The map does not open', description: 'Tapped Maps.\nGot a blank page.', severity: 'high', category: 'maps', version: '0.1595.0', status: 'open', votes: 3, created_at: Date.now() - 3 * DAY },
  { id: 11, title: 'Buttons <b>overlap</b>', description: '', severity: 'cosmetic', category: 'ui', version: '', status: 'wont_fix', votes: 0, created_at: Date.now() - 45 * DAY }];

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The page with two reports; `key` puts this person's key (a seed of zeros) and name on the device. */
async function open(width, query, key) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch, bugs = ${JSON.stringify(BUGS)}, J = (v, s) => Promise.resolve(new Response(typeof v === 'string' ? v : JSON.stringify(v), { status: s || 200 }));
    window.__sent = [];
    try { localStorage.clear(); if (${!!key}) { localStorage.setItem('humanity_name', 'ann'); localStorage.setItem('humanity_key_backup', JSON.stringify({ privateKeyPkcs8: btoa(String.fromCharCode(...new Uint8Array(48))) })); } } catch (e) {}
    window.fetch = (u, i) => { u = new URL(String(u && u.url || u), location.href);
      if (u.pathname === '/api/bugs/details') { __sent.push(u.pathname); return J('staff only', 403); }
      if (!/^\\/api\\/bugs/.test(u.pathname)) return real(u.href, i);
      if (i && i.method === 'POST') { __sent.push(JSON.parse(i.body)); return location.search === '?refuse' ? J('Too many reports.', 429) : J({ id: 13 }); }
      if (location.search === '?down') return J('the database is away', 503);
      return J({ bugs: bugs.filter((b) => ['status', 'severity', 'category'].every((k) => !u.searchParams.get(k) || u.searchParams.get(k) === b[k])) }); }; })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/bugs${query || ''}` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => {
    window.__until = async (what) => { for (let i = 0; i < 1200 && !what(); i++) await new Promise((r) => setTimeout(r, 100)); };
    window.__type = (id, words) => { document.getElementById(id).value = words; };
    window.__said = (id) => { const e = document.getElementById(id); return e.hidden ? '' : e.textContent; };
    await __until(() => document.querySelector('#bug-list > :not(.bug-small)') && document.querySelectorAll('#bug-severity option').length);
  });
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}
const skip = Browser ? false : 'no browser found here';
const cards = () => [...document.querySelectorAll('.bug-card')].map((c) => [c.querySelector('.bug-title').textContent, [...c.querySelectorAll('.hos-badge')].map((b) => b.textContent), c.querySelector('.bug-small').textContent, (c.querySelector('.bug-words') || {}).textContent || '']);

test('the list says what the app says, narrows, and a refusal says why', { skip }, async () => {
  const run = await open(1280);
  assert.deepEqual(await run(cards), [['The map does not open', ['High', 'Open'], 'Maps | v0.1595.0 | 3d ago | 3 votes', 'Tapped Maps.\nGot a blank page.'],
    ['Buttons <b>overlap</b>', ['Cosmetic', "Won't Fix"], 'UI | 1mo ago', '']]);
  const d = await run(async () => {
    const pick = async (id, v) => { const s = document.getElementById(id); s.value = v; s.dispatchEvent(new Event('change')); await new Promise((r) => setTimeout(r, 300)); return document.getElementById('bug-list').textContent; };
    const fixed = await pick('filter-status', 'fixed');
    await pick('filter-status', '');
    document.querySelector('.bug-card .hos-button').click(); await __until(() => __said('bug-said'));
    const vote = __said('bug-said');
    document.getElementById('btn-details').click(); await new Promise((r) => setTimeout(r, 600));
    return { fixed, vote, details: __said('bug-said'), still: document.querySelectorAll('.bug-card').length };
  });
  assert.deepEqual(d, { fixed: 'No report matches these choices.', vote: 'Open Chat once on this device to sign in, then vote.', details: 'Open Chat once on this device to sign in, then try again.', still: 2 });
  assert.equal(await (await open(1280, '?down'))(() => document.getElementById('bug-list').textContent), 'Could not load reports: the database is away');
});

test('a report carries the version, the name and the key, and never the recovery phrase', { skip }, async () => {
  const send = async ([title, words]) => {
    __type('bug-title', title); __type('bug-description', words); window.__sent = [];
    document.getElementById('btn-submit').click();
    await __until(() => !document.getElementById('btn-submit').disabled);
    return { said: __said('form-status'), sent: __sent, left: document.getElementById('bug-title').value };
  };
  const run = await open(1280, '', true);
  const ok = await run(send, ['A title', 'What happened']), one = ok.sent[0] || {};
  assert.deepEqual([ok.said, ok.left, ok.sent.length, one.title, one.description, one.severity, one.category, one.reporter_name], ['Report saved on the server (#13). Thank you.', '', 1, 'A title', 'What happened', 'medium', 'other', 'ann']);
  assert.match(one.version, /^\d+\.\d+\.\d+$/, 'the version the page shows');
  assert.equal(one.reporter_key.length, 3904, 'the key the server knows this person by');
  assert.deepEqual(await run(send, ['My words', 'they are abandon abandon abandon abandon abandon']), { said: 'This is your recovery phrase. Anyone who has it owns your identity and everything in it. Nobody legitimate will ever ask for it. Remove it to send the rest.', sent: [], left: 'My words' });
  assert.deepEqual(await run(send, ['Only a title', ' ']), { said: 'Description is required.', sent: [], left: 'Only a title' });
  const visitor = await open(1280, '?refuse'), refused = await visitor(send, ['A title', 'What happened']);
  assert.deepEqual([refused.said, refused.left, refused.sent[0].reporter_key, refused.sent[0].reporter_name], ['Submit failed (429): Too many reports.', 'A title', '', ''], 'a visitor with no key can still report, and a refused report stays typed');
});

test('a phone holds the page', { skip }, async () => {
  const run = await open(412);
  // 412 and not innerWidth: a phone's page grows to hold what runs past the screen.
  assert.deepEqual(await run(() => [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > 413).map((e) => e.tagName + '.' + e.className)), []);
});
