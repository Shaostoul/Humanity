// Open questions on the website's Votes page (2027-01-01, docs/design/votes-with-choices.md): web/pages/votes-open.js
// with the real votes-app.js, the real builders and a stand-in server that keeps what it is sent.
//
// Run: node --test scripts/tests/votes-open-web.test.js
//
//  1. The shipped ready-made votes go out in order: the one that waits names the first by its object id, and a second
//     press sends only what is missing.
//  2. Only those who run the server see them. One press opens the vote and the one that waits for it: the first with
//     its two pictures and a button for each answer, the second to look at, without buttons.
//  3. A vote, then another one: both are sent, the newest is "Your vote", and every answer can still be chosen.
//  4. It fits a phone, and a picture that is not there leaves no hole.
//
// Seen red (2027-01-01): the waiting question sent with the first one's name instead of its id (1); may_open not asked with the key
// (2); the vote sent with yes, no or abstain only (3); the answers' columns wider than a phone (4).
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
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')).open_votes;
const READY = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'governance', 'first_votes.json'), 'utf8')).votes;

test('the ready-made votes go out in order, and nothing twice', async () => {
  const V = await import(pathToFileURL(path.join(ROOT, 'web', 'pages', 'votes-open.js')).href);
  const sent = [];
  const send = async (q) => { sent.push(q); return String(sent.length).padStart(64, '0'); };
  await V.openAll(V.toSend(READY, 'plain-look', new Map()), new Map(), send);
  assert.deepEqual(sent.map((q) => q.ready_made), ['plain-look', 'which-look']);
  assert.equal(sent[1].opens_after, '1'.padStart(64, '0'), 'it waits for the first, by its id');
  const half = new Map([['plain-look', 'f'.repeat(64)]]);
  await V.openAll(V.toSend(READY, 'plain-look', half), half, send);
  assert.deepEqual([sent.length, sent[2].ready_made, sent[2].opens_after], [3, 'which-look', 'f'.repeat(64)], 'after a press that got half way');
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
const skip = Browser ? false : 'no browser found here';

/** The page with a stand-in server that reads what it is sent as the real one does, for one person who runs it. */
async function open(width) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch;
    const J = (v) => new Response(JSON.stringify(v), { status: 200, headers: { 'content-type': 'application/json' } });
    const objects = window.objects = [];
    const choices = (o) => o.payload.choices || [];
    window.fetch = async (u, i) => { u = String(u && u.url || u); const keyed = /[?&]key=ab/.test(u), m = /proposals\\/(\\w+)\\/tally/.exec(u);
      if (/proposal-types/.test(u)) return J({ version: 1, types: [], may_open: keyed });
      if (m) { const q = objects.find((o) => o.object_id === m[1]), votes = objects.filter((o) => o.object_type === 'vote_v1' && o.references[0] === m[1]), last = votes.at(-1);
        return J({ vote_count: last ? 1 : 0, choices: choices(q).map((c) => ({ id: c.id, people: last && last.payload.choice === c.id ? 1 : 0 })), leader: last ? last.payload.choice : null, led_since: Date.now(), decided: null, decided_at: 0,
          opens_after: q.payload.opens_after || '', opens_on: '', opened_by: 'Ann', yours: keyed && last ? last.payload.choice : '', lead_days: 30, min_voters: 10 }); }
      if (/api\\/v2\\/proposals/.test(u)) return J(objects.filter((o) => o.object_type === 'proposal_v1').map((o) => ({ proposal_object_id: o.object_id, proposer_did: 'did:hum:abc', proposal_type: o.payload.proposal_type, scope: 'local', opens_at: o.payload.opens_after ? 864e13 : 1, closes_at: 864e13 })));
      if (/api\\/v2\\/objects/.test(u) && i && i.method === 'POST') { const o = JSON.parse(i.body), C = await import('/shared/canonical-cbor.js');
        o.payload = C.decodeCanonicalCbor(Uint8Array.from(atob(o.payload_b64), (c) => c.charCodeAt(0))); o.object_id = (objects.length + 1).toString(16).padStart(64, '0'); objects.push(o);
        if (o.payload.opens_after) objects[0].object_id = o.payload.opens_after; // the real id, which the page worked out from what it signed (vote-object-kat.mjs holds it to the server's)
        return J({ object_id: o.object_id }); }
      if (/api\\/v2\\/objects/.test(u)) return J(objects.filter((o) => o.object_type === 'proposal_v1').map((o) => ({ object_id: o.object_id, payload_b64: o.payload_b64 })));
      return real(u, i); }; })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/votes` }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  await run(async () => {
    window.until = async (f, what) => { for (let i = 0; i < 2400; i++) { if (f()) return; await new Promise((r) => setTimeout(r, 50)); } throw new Error('never came: ' + what); };
    await until(() => document.querySelector('#proposal-list > *'), 'the page');
  });
  return run;
}
const signIn = async () => {
  window.getPqIdentity = async () => ({ dilithiumPublicHex: 'ab'.repeat(1952), dilithiumSecret: new Uint8Array(4032) });
  window.pqSignMessage = async () => new Uint8Array(3309).fill(7);
  document.getElementById('gov-refresh').click();
  await until(() => !document.getElementById('gov-ready').hidden, 'the ready votes');
};

test('one press opens the vote and the one that waits; a vote can be changed', { skip }, async () => {
  const run = await open(1280);
  assert.equal(await run(() => document.getElementById('gov-ready').hidden), true, 'nobody else sees them');
  await run(signIn);
  const d = await run(async () => {
    const ready = () => [...document.querySelectorAll('#gov-ready .gov-answer h3')].map((e) => e.textContent), before = ready();
    document.querySelector('#gov-ready .hos-button.primary').click();
    await until(() => document.querySelectorAll('.gov-open').length === 2 && document.querySelector('.gov-choose'), 'both questions');
    const rows = [...document.querySelectorAll('.gov-open')].map((r) => ({ open: r.open, chip: r.querySelector('.gov-chip').textContent, answers: r.querySelectorAll('.gov-answer').length, choose: r.querySelectorAll('.gov-choose').length, looks: r.querySelectorAll('.gov-look').length, said: r.textContent }));
    const sent = objects.map((o) => [o.object_type, o.payload.ready_made, /^[0-9a-f]{64}$/.test(o.payload.opens_after || ''), 'closes_at' in o.payload]);
    const card = (id) => document.querySelector('.gov-open[open] [data-choice="' + id + '"]');
    const mine = () => [...document.querySelectorAll('.gov-open[open] .gov-answer')].filter((c) => c.querySelector('.yours')).map((c) => c.dataset.choice);
    card('paint').querySelector('.gov-choose').click(); await until(() => mine()[0] === 'paint' && card('keep').querySelector('.gov-choose'), 'the vote');
    const first = { mine: mine(), status: document.querySelector('.gov-open .gov-status').textContent, line: card('paint').querySelector('.gov-small').textContent };
    card('keep').querySelector('.gov-choose').click(); await until(() => mine()[0] === 'keep', 'the other vote');
    return { before, after: ready(), rows, sent, first, then: mine(), votes: objects.filter((o) => o.object_type === 'vote_v1').map((o) => o.payload.choice) };
  });
  const second_title = READY.find((v) => v.opens_after).title;
  const alone = READY.filter((v) => !v.opens_after).map((v) => v.title);
  assert.deepEqual(d.before, alone, 'the one that waits is not offered by itself');
  assert.deepEqual(d.after, alone.slice(1), 'an opened one leaves the list');
  assert.deepEqual(d.sent, [['proposal_v1', 'plain-look', false, false], ['proposal_v1', 'which-look', true, false]], 'two questions, with no last day; the second names the first by its id');
  const first = d.rows.find((r) => r.answers === 2), second = d.rows.find((r) => r.answers === 10);
  assert.deepEqual([first.open, first.chip, first.choose, first.looks], [true, 'OPEN', 2, 2]);
  assert.deepEqual([second.open, second.chip, second.choose, second.looks], [false, EN.chip_waits, 0, 10], 'to look at, not to vote on');
  assert.ok(first.said.includes('Written by Claude. Opened by Ann.'), 'who wrote it and who opened it');
  assert.ok(first.said.includes(EN.opens.replace('{{question}}', second_title)), 'what it opens');
  assert.ok(second.said.includes(EN.waits.replace('{{answer}}', 'Paint it').replace('{{question}}', alone[0])), 'what it waits for');
  assert.deepEqual(d.first, { mine: ['paint'], status: EN.voted_ok, line: '1 person \u00b7 ' + EN.in_front_today });
  assert.deepEqual([d.then, d.votes], [['keep'], ['paint', 'keep']], 'the newest counts, both were sent');
});

test('a phone holds it, and a picture that is not there leaves no hole', { skip }, async () => {
  const run = await open(412);
  await run(signIn);
  const d = await run(async () => {
    document.querySelector('#gov-ready .hos-button.primary').click();
    await until(() => document.querySelectorAll('.gov-open').length === 2 && document.querySelector('.gov-choose'), 'both questions');
    document.querySelectorAll('.gov-open').forEach((r) => { r.open = true; });
    const looks = [...document.querySelectorAll('.gov-look')], gone = looks[0].closest('.gov-answer');
    looks[0].src = '/data/governance/pictures/none.jpg';
    await until(() => !gone.querySelector('.gov-look'), 'the missing picture to go');
    return { past: [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > 413).map((e) => e.tagName + '.' + e.className), closer: gone.querySelectorAll('.gov-closer').length };
  });
  assert.deepEqual(d, { past: [], closer: 0 });
});
