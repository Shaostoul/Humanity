// The website's Votes looks and works like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4). The app's (src/gui/pages/votes.rs): the two tab rows with New proposal and Refresh at
// the right, then each proposal as a row that opens, saying how long it has left, how many voted and
// whether it is passing. The website had big cards with a closing date, no word of the quorum or of who
// is ahead, vote buttons for a browser with no key to vote with, a form with controls of its own, and
// it asked the server again at each press of a tab.
//
// Run: node --test scripts/tests/votes-look-web.test.js
//
// What it proves:
//  1. The frame, the tabs, the buttons, the boxes and the slider are the shared ones, with no bold and
//     no colour of its own.
//  2. A row says what the app's row says, opens to its text, its three weights and its quorum, and the
//     tabs choose among the rows without asking the server again.
//  3. A browser with no key is told so in place of the vote buttons, and Submit stays off; with a key,
//     a vote is sent once and the row then says what was voted, after a refresh too.
//  4. A phone holds the page, the form open and a row open.
//
// 2, 3 and 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { pathToFileURL } = require('url');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read(WEB, 'pages', 'votes.html'), APP = read(WEB, 'pages', 'votes-app.js');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).votes;

test('the frame and the controls are the shared ones, and nothing is bold', () => {
  assert.match(HTML, /<main id="page-app" class="hos-page dense column">\s*<h1 class="hos-section-header" /, "the shared page frame and the app's section_header");
  assert.equal((HTML.match(/class="hos-tabs"/g) || []).length, 2, 'two tab rows');
  for (const m of HTML.matchAll(/<button [^>]*>/g)) assert.match(m[0], /class="hos-button (primary|secondary|ghost)"/, m[0].slice(0, 90));
  for (const m of HTML.matchAll(/<(input|textarea) [^>]*>/g)) assert.match(m[0], /class="hos-(text|slider)"/, m[0].slice(0, 90));
  assert.match(APP, /el\('details', 'hos-fold'\)/, 'a proposal is a row that opens');
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  assert.doesNotMatch(CSS, /#[0-9a-fA-F]{6}\b|rgba?\(/, 'theme tokens only');
  for (const m of (HTML + APP).matchAll(/'votes\.(\w+)'|"votes\.(\w+)"/g)) if (!/_$/.test(m[1] || m[2])) assert.ok(EN[m[1] || m[2]], 'the words are in the word file: ' + (m[1] || m[2]));
});

const DAY = 864e5, NOW = Date.now();
const PROPOSALS = [
  { id: 'p1', scope: 'local', type: 'local_rule', opens: NOW - DAY, closes: NOW + 4.5 * DAY, title: 'Quiet hours', body: 'From ten at night.', tally: { yes_weight: 1.9, no_weight: 0.6, abstain_weight: 0, total_weight: 2.5, vote_count: 5, quorum_fraction: 0.1, electorate: 30, quorum_met: true, passing: true } },
  { id: 'p2', scope: 'civilization', type: 'accord_amendment', opens: NOW - 9 * DAY, closes: NOW - DAY, title: 'A larger cap', body: 'Larger pictures.', tally: { yes_weight: 1, no_weight: 0, abstain_weight: 0, total_weight: 1, vote_count: 1, quorum_fraction: 0.5, electorate: 30, quorum_met: false, passing: true } },
];
let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The page with a stand-in server's proposals; every ask is kept in window.asked. */
async function open(width, rows) {
  const C = await import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'canonical-cbor.js')).href);
  const payload = (p) => Buffer.from(C.cborMap([['title', p.title], ['body', p.body]].map((e) => e.map(C.cborText)))).toString('base64');
  const served = { rows: rows || PROPOSALS.map((p) => ({ proposal_object_id: p.id, proposer_did: 'did:hum:abc', proposal_type: p.type, scope: p.scope, opens_at: p.opens, closes_at: p.closes })),
    objs: PROPOSALS.map((p) => ({ object_id: p.id, payload_b64: payload(p) })), tallies: Object.fromEntries(PROPOSALS.map((p) => [p.id, p.tally])),
    kinds: { version: 1, types: [{ id: 'local_rule', scope: 'local', default_duration_ms: 7 * DAY }] } };
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch, d = ${JSON.stringify(served)};
    const J = (v) => Promise.resolve(new Response(JSON.stringify(v), { status: 200, headers: { 'content-type': 'application/json' } }));
    window.asked = [];
    window.fetch = (u, i) => { u = String(u && u.url || u); const m = /proposals\\/(\\w+)\\/tally/.exec(u); if (/api\\/v2\\//.test(u)) window.asked.push((i && i.method || 'GET') + ' ' + u);
      if (m) return J(d.tallies[m[1]]); if (/proposal-types/.test(u)) return J(d.kinds);
      if (/api\\/v2\\/proposals/.test(u)) return J(d.rows); if (/api\\/v2\\/objects/.test(u)) return J(d.objs); return real(u, i); }; })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/votes` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 1200 && !document.querySelector('.hos-fold, #gov-status.err'); i++) await new Promise((r) => setTimeout(r, 100)); });
  return (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
}
const skip = Browser ? false : 'no browser found here';

test("a row says what the app's row says, and the tabs choose without asking again", { skip }, async () => {
  const run = await open(1280);
  const d = await run(async () => {
    const wait = (ms) => new Promise((r) => setTimeout(r, ms)), rows = () => [...document.querySelectorAll('.hos-fold > summary')].map((s) => [...s.children].map((c) => c.textContent));
    const first = rows(), asked = window.asked.length;
    document.querySelectorAll('#gov-filters button')[1].click(); const all = rows();
    document.querySelectorAll('#gov-scopes button')[2].click(); const civilization = rows();
    document.querySelectorAll('#gov-scopes button')[1].click();
    const row = document.querySelector('.hos-fold'), shut = row.offsetHeight;
    row.querySelector('summary').click(); await wait(100);
    return { first, all, civilization, again: window.asked.length - asked, shut, open: row.offsetHeight, body: row.querySelector('.gov-body').textContent,
      by: row.querySelector('.gov-by').textContent, bars: [...row.querySelectorAll('.gov-meter')].map((m) => [m.textContent, m.querySelector('i').style.width]), said: [...row.querySelectorAll('.gov-tally-wrap .gov-small')].map((e) => e.textContent) };
  });
  const quiet = ['OPEN', 'This server', 'Quiet hours', 'closes in 4d · 5 votes · enough votes · passing'], cap = ['CLOSED', 'Every server', 'A larger cap', 'closed · 1 vote · too few votes'];
  assert.deepEqual(d.first, [quiet], 'the open ones first');
  assert.deepEqual(d.all, [quiet, cap], 'Closed too shows the closed one as well');
  assert.deepEqual(d.civilization, [cap], 'Every server');
  assert.equal(d.again, 0, 'no new question to the server');
  assert.ok(d.shut < 40 && d.open > d.shut + 60, 'it opens: ' + d.shut + ', ' + d.open);
  assert.equal(d.body, 'From ten at night.');
  assert.equal(d.by, 'Kind: Local rule   From: did:hum:abc');
  assert.deepEqual(d.bars, [['1.90', '76%'], ['0.60', '24%'], ['0.00', '0%']], 'the three weights');
  assert.deepEqual(d.said, ['5 votes, worth 2.50 together', '3 of 30 members must vote (5 voted)']);
});

// Seen red 2026-12-31: the page said "Could not load proposals: (got[0] || []).map is not a function".
test('a server that does not send its list is told in plain words', { skip }, async () => {
  const on = await open(1280, { error: 'not found' });
  assert.equal(await on(() => document.getElementById('gov-status').textContent), EN.load_failed.replace('{{error}}', EN.no_list));
});

test('no key: words where the vote buttons go; a key: one vote, said on its row', { skip }, async () => {
  const run = await open(1280);
  const d = await run(async () => {
    // Each step waits for what it waits for, not for a time: a busy machine is slower than any number here.
    const until = async (f, what) => { for (let i = 0; i < 2400; i++) { if (f()) return; await new Promise((r) => setTimeout(r, 50)); } throw new Error('never came: ' + what); };
    const votes = () => document.querySelector('.gov-votes'), submit = document.getElementById('prop-submit'), note = document.getElementById('propose-identity-note'), checking = window.i18n.t('votes.checking_identity');
    const refresh = async (what, f) => { const old = votes(); document.getElementById('gov-refresh').click(); await until(() => votes() && votes() !== old && f(), what); };
    await until(() => votes() && votes().textContent, 'the row');
    const none = { buttons: votes().querySelectorAll('button').length, words: votes().textContent };
    document.getElementById('toggle-propose').click(); await until(() => note.textContent && note.textContent !== checking, 'the words with no key');
    document.getElementById('prop-title').value = 'T'; document.getElementById('prop-body').value = 'B'; document.getElementById('prop-body').dispatchEvent(new Event('input', { bubbles: true }));
    none.submit = submit.disabled; none.note = note.textContent;
    // A look that began before the key was here and answers after it: closing and opening the form again
    // asks anew, and the late "no key" changes nothing (BUG-639).
    let late; window.getPqIdentity = () => new Promise((r) => { late = () => r(null); });
    document.getElementById('toggle-propose').click(); document.getElementById('toggle-propose').click();
    window.getPqIdentity = async () => ({ dilithiumPublicHex: 'ab'.repeat(1952), dilithiumSecret: new Uint8Array(4032) });
    window.pqSignMessage = async () => new Uint8Array(3309).fill(7);
    document.getElementById('toggle-propose').click(); document.getElementById('toggle-propose').click(); late();
    await until(() => !submit.disabled, 'Submit, with a key, a title and a body');
    const ready = !submit.disabled;
    await refresh('the vote buttons', () => votes().querySelector('button'));
    const buttons = [...votes().querySelectorAll('button')].map((b) => [b.textContent, !!b.dataset.tipDesc]);
    votes().querySelector('button').click(); await until(() => votes() && !votes().querySelector('button') && document.querySelector('.hos-fold .gov-status').textContent, 'the vote, said');
    const after = votes().textContent, sent = window.asked.filter((a) => a.startsWith('POST')).length, status = document.querySelector('.hos-fold .gov-status').textContent;
    await refresh('the vote after a refresh', () => votes().textContent);
    return { none, ready, buttons, after, sent, status, later: votes().textContent };
  });
  assert.deepEqual(d.none, { buttons: 0, words: EN.web_sign_in_vote, submit: true, note: EN.web_sign_in_propose }, 'no key');
  assert.ok(d.ready, 'a key, a title and a body: Submit is on');
  assert.deepEqual(d.buttons, [[EN.vote_yes, true], [EN.vote_no, true], [EN.abstain, true]], 'the three, each saying what it does');
  assert.equal(d.sent, 1, 'one vote');
  assert.equal(d.after, 'Your vote: yes (votes are final)');
  assert.equal(d.status, EN.vote_submitted);
  assert.equal(d.later, d.after, 'after a refresh too');
});

test('a phone holds the page', { skip }, async () => {
  const run = await open(412);
  const d = await run(async () => {
    document.getElementById('toggle-propose').click(); document.querySelector('.hos-fold > summary').click(); await new Promise((r) => setTimeout(r, 400));
    // 412 and not innerWidth: a phone's page grows to hold what runs past the screen.
    return { past: [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > 413).map((e) => e.tagName + '.' + e.className),
      low: [...document.querySelectorAll('#page-app button, #page-app .hos-text, #page-app select, .hos-fold > summary')].filter((e) => e.offsetWidth && e.offsetHeight < 40).map((e) => e.tagName + '.' + e.className) };
  });
  assert.deepEqual(d.past, [], 'nothing past the edge');
  if (await run(() => matchMedia('(pointer: coarse)').matches)) assert.deepEqual(d.low, [], 'a finger high');
});
