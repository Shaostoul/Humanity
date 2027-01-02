// The line for the shared world on the website's Game page (web/shared/world-line.js, 2026-12-23,
// docs/design/flood-defense.md section 15), as a person meets it, in a real headless browser with the server's
// answers made up: take a place, watch it move, be told it is your turn, miss it, leave.
//
// Run: node --test scripts/tests/world-line-web.test.js   (in `just rig-tests`)
//
// The first test needs no browser: the same places and times as the app's own (src/gui/world_line.rs `mod tests`),
// so the two say the same. HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')).line;

const fill = (words, vars) => words.replace(/\{\{(\w+)\}\}/g, (_, k) => String(vars[k]));
const i18n = {
  t: (key, vars) => fill(EN[key.slice('line.'.length)], vars || {}),
  tn: (key, n) => fill(EN[key.slice('line.'.length)][n === 1 ? 'one' : 'other'], { n }),
};

test("a place and a time are said as the desktop app says them", () => {
  const window = {};
  new Function('window', fs.readFileSync(path.join(WEB, 'shared', 'world-line.js'), 'utf8'))(window);
  const L = window.HosWorldLine;
  const p = L.read({ place: 1356, of: 4210, again_s: 60, minutes: [25, 25], why: 'full', ticket: 'ab' });
  assert.deepEqual(p, { kind: 'line', place: 1356, of: 4210, minutes: [25, 25], address: false, friend: null, again: 60 });
  assert.equal(L.placeWords(i18n, p), 'You are number 1,356 of 4,210 in line');
  for (const [m, says] of [[[25, 25], 'About 25 minutes'], [[1, 1], 'About 1 minute'], [[20, 45], '20 to 45 minutes'], [[90, 150], '90 to 150 minutes'], [[100, 300], '2 to 5 hours'], [[180, 180], 'About 3 hours'], [null, EN.time_unknown]]) {
    assert.equal(L.timeWords(i18n, m), says);
  }
  assert.equal(L.read({ place: 2, of: 3, minutes: null, why: 'address' }).address, true);
  assert.deepEqual(L.read({ next: true, seconds: 3600, again_s: 60, ticket: 'ab' }), { kind: 'next', seconds: 3600, again: 60 });
  assert.deepEqual(L.read({ turn: true, seconds: 120 }), { kind: 'turn', seconds: 120, again: 11 });
  assert.deepEqual(L.read({ closed: true, until: '2027-01-01' }), { kind: 'closed', until: '2027-01-01' });
  assert.deepEqual(L.read({ verified_only: true, owner: 'Olive', asked: false, days: 30, message: '...' }), { kind: 'verified', owner: 'Olive', asked: false, days: 30 });
  assert.deepEqual(L.read({ let_in: true }), { kind: 'let_in' });
  assert.deepEqual(L.read({ verified_only: false, visitor: true, asked: true }), { kind: 'let_in' });
  assert.deepEqual([L.read({ shut: true }), L.read({ sent_out: true, minutes: 42 })], [{ kind: 'shut' }, { kind: 'sent_out', minutes: 42 }]);
  assert.equal(L.read({ something: 'new' }), null);
});

// What the made-up server answers, in order; `asked` is every request the page made of it. While `held`, a look at one's place gets its answer
// later: on a busy computer two seconds pass before the test has read what the card says.
const MOCK = `(() => {
  // (Most of these people said long ago that they are old enough.)
  try { if (window.info && window.info.never_said) localStorage.removeItem('humanity_old_enough'); else localStorage.setItem('humanity_old_enough', '99'); } catch (e) { /* about:blank */ }
  window.asked = []; window.answers = []; window.signed = true; window.rang = 0; window.held = false; window.allowed = 0;
  if (window.Notification) Notification.requestPermission = () => { window.allowed += 1; return Promise.resolve('default'); };
  const real = window.fetch.bind(window);
  Object.defineProperty(window, 'getPqSignedAuth', { get: () => async (purpose) => (window.signed ? { key: 'k', timestamp: 1, sig: 's ' + purpose } : null), set() {} });
  window.Audio = function () { this.play = () => { window.rang += 1; return Promise.resolve(); }; };
  window.fetch = async (u, i) => {
    const at = String(u && u.url || u).replace(location.origin, '');
    if (at === '/api/server-info') return Promise.resolve(new Response(JSON.stringify(window.info), { status: window.info ? 200 : 503 }));
    if (window.info && window.info.no_levels && at === '/data/gameplay/levels.json') return new Promise(() => {});
    if (!at.startsWith('/api/world-line')) return real(u, i);
    window.asked.push(((i && i.method) || 'GET') + ' ' + at + (i && i.body ? ' ' + JSON.parse(i.body).sig + (JSON.parse(i.body).getting_app ? ' getting the app' : '') : ''));
    while (window.held && !(i && i.method)) await new Promise((r) => setTimeout(r, 50));
    const [status, v] = window.answers.shift() || [500, {}];
    return new Response(status === 204 ? null : JSON.stringify(v), { status });
  };
})()`;

const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no Chromium on this machine';
let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page at `at` in a tab of its own, with what the Game page's card says and a way to press what is on it. `info`: what the server says
 *  of itself, null when it does not answer. */
async function pageAt(at, info) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: 'window.info = ' + JSON.stringify(info) + ';' + MOCK }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const card = () => run(() => { const c = document.getElementById('world-line'); return c ? c.innerText : ''; });
  const until = async (words) => {
    for (const end = Date.now() + 120000; ;) {
      const said = await card().catch(() => '');
      if (said.includes(words)) return said;
      if (Date.now() > end) throw new Error('still waiting for "' + words + '", the card says "' + said + '"');
      await new Promise((r) => setTimeout(r, 100));
    }
  };
  /** Press the card's button `words`, with what the server will answer from then on. */
  const press = (words, answers, signed) => run(([w, a, s]) => {
    window.answers = a;
    window.signed = s;
    [...document.querySelectorAll('#world-line button')].find((b) => b.textContent === w).click();
  }, [words, answers, signed !== false]);
  return { run, card, until, press };
}

// GitHub #285 (2027-01-02). Seen red 2027-01-02 without the question: still waiting for "Are you 18 or older?".
test('whoever has an account and never said that they are old enough is asked once, before the line', { skip }, async () => {
  const age = { age: JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'rules', 'age.json'), 'utf8')).to_join };
  const { run, card, until, press } = await pageAt('/game', { name: 'Ours', never_said: true });
  await until(EN.stand);
  await press(EN.stand, []);
  const said = await until(fill(EN.age_title, age));
  assert.ok(said.includes(fill(EN.age_body, age)), said);
  await press(EN.age_no, []);
  await until(fill(EN.out_age, age));
  assert.deepEqual(await run(() => [window.asked, localStorage.getItem('humanity_old_enough')]), [[], null], 'No sends nothing and keeps nothing');

  await press(EN.stand, []);
  await until(fill(EN.age_title, age));
  await press(fill(EN.age_yes, age), [[200, { place: 3, of: 4, again_s: 60, minutes: null, why: 'full', ticket: 'ab'.repeat(16) }], [204, {}]]);
  await until('You are number 3 of 4 in line');
  assert.equal(await run(() => localStorage.getItem('humanity_old_enough')), String(age.age), 'the yes is kept in this browser');
  await press(EN.leave, [[204, {}]]);
  await until(EN.out_left);
  // Not a second time.
  await press(EN.stand, [[200, { full: true }]]);
  await until(EN.out_full);
  assert.ok(!(await card()).includes(fill(EN.age_title, age)));
});

test('a place is taken, moves, and becomes a turn; a missed turn and leaving are said', { skip }, async () => {
  const { run, card, until, press } = await pageAt('/game', { name: 'Ours' });
  await until(EN.stand);
  await press(EN.stand, [], false);
  await until(EN.web_no_account);
  assert.deepEqual(await run(() => window.asked), [], 'nothing is asked without an account');

  const id = 'ab'.repeat(16);
  await run(() => { window.held = true; });
  await press(EN.stand, [[200, { place: 12, of: 40, again_s: 2, minutes: null, why: 'full', ticket: id }], [200, { turn: true, seconds: 90, ticket: id }], [404, {}]]);
  await until('You are number 12 of 40 in line');
  assert.ok((await card()).includes(EN.time_unknown));
  await run(() => { window.held = false; });
  await until(EN.turn_title);
  assert.equal(await run(() => window.rang), 1, 'one sound for a turn');
  assert.deepEqual(await run(() => window.asked), ['POST /api/world-line s world_line getting the app', 'GET /api/world-line?ticket=' + id]);
  await until(EN.out_missed);

  await press(EN.stand, [[200, { place: 3, of: 4, again_s: 60, minutes: [20, 45], why: 'address', friend: false, ticket: id }], [204, {}]]);
  const said = await until('You are number 3 of 4 in line');
  assert.ok(said.includes('20 to 45 minutes') && said.includes(EN.address) && said.includes(EN.friend_may), said);
  await press(EN.leave, [[204, {}]]);
  await until(EN.out_left);
  assert.equal(await run(() => window.asked.at(-1)), 'DELETE /api/world-line?ticket=' + id);

  // The month's traffic is nearly used up (src/relay/traffic.rs): nobody new, and until when.
  await press(EN.stand, [[200, { closed: true, until: '2027-01-01', message: '...' }]]);
  await until(fill(EN.out_closed, { date: '1 January 2027' }));
});

// Whoever still downloads the app is next, and told for how long (BUG-950, src/relay/world_line.rs `getting_app`).
test('whoever still downloads the app keeps their place at the front', { skip }, async () => {
  const { run, until, press } = await pageAt('/game', { name: 'Ours' });
  const id = 'cd'.repeat(16);
  await until(EN.stand);
  await press(EN.stand, [[200, { next: true, seconds: 3600, again_s: 5, ticket: id }], [404, {}]]);
  const said = await until(EN.next_title);
  assert.ok(said.includes(EN.next_body) && said.includes(fill(EN.next_kept.other, { n: 60 })) && said.includes(EN.leave), said);
  assert.equal(await run(() => window.rang), 1, 'one sound');
  await until(EN.next_over);
});

// For verified people only: somebody says where they found the server, and reads first who will see that and for how long. What they wrote
// is what is signed, and stays when the server does not take it.
test('whoever is not verified asks to be let in', { skip }, async () => {
  const { run, until, press } = await pageAt('/game', { name: 'Ours', world_for: 'verified' });
  const locked = { verified_only: true, owner: 'Olive', asked: false, days: 30, message: '...' };
  const write = (words) => run((w) => {
    const f = document.querySelector('#world-line input');
    f.value = w;
    f.dispatchEvent(new Event('input', { bubbles: true }));
  }, words);
  const send = () => run((w) => [...document.querySelectorAll('#world-line button')].find((b) => b.textContent === w).disabled, EN.ask);

  // The card says how before anything is pressed, with the way to Chat, where a name is chosen; the line is not offered.
  const first = await until(EN.ask_begin_body);
  assert.ok(!first.includes(EN.stand) && !first.includes(EN.web_intro), first);
  assert.equal(await run(() => document.querySelector('#world-line a').getAttribute('href')), '/chat');
  await press(EN.ask_begin, [], false);
  await until(EN.web_no_account);
  await press(EN.ask_begin, [[200, locked]]);
  const card = await until(fill(EN.ask_who, { owner: 'Olive', days: 30 }));
  assert.equal(await run(() => window.allowed), 0, 'nobody is asked to allow notices for a line they are not in');
  assert.ok(card.includes(EN.verified_only) && card.includes(EN.ask_found), card);
  assert.equal(await send(), true, 'nothing written, nothing to send');
  await write('  Reddit, r/Futurology ');
  assert.equal(await send(), false);
  await press(EN.ask, [[409, {}]]);
  await until(EN.ask_name_first);
  assert.equal(await run(() => document.querySelector('#world-line input').value), '  Reddit, r/Futurology ', 'what they wrote is gone');
  await press(EN.ask, [[200, { ...locked, asked: true }]]);
  const after = await until(EN.asked);
  assert.ok(!after.includes(EN.ask_found), after);
  assert.equal(await run(() => window.asked.at(-1)), 'POST /api/world-line/ask-in s world_line_ask_in\nReddit, r/Futurology');
  await press(EN.try_again, [[200, { place: 1, of: 1, again_s: 60, minutes: null, why: 'full', ticket: 'ab'.repeat(16) }]]);
  await until('You are number 1 of 1 in line');
});

// 2027-01-01: somebody found out only after 750 MB and "Take a place in line" that the shared world lets in verified people only. Now
// the front page, the Download page and the Game page say it first, in the same words, above their way to the download, with one way
// to ask, which leads to the Game page's card. Since visitors may come in where the owner says so, the server says who may (`world_for`),
// and the words follow it; where everybody may, and where there is no shared world, only the first sentence is left.
const PAGES = [['/', 'a[href="/download"].hos-button'], ['/download', '#dl-this .dl-get'], ['/game', '.game-get']];
const words = () => {
  const on = (sel) => { const e = document.querySelector(sel); return !!e && e.getClientRects().length > 0; };
  const way = document.querySelectorAll('[data-i18n="line.how_to_ask"]');
  return { first: on('[data-i18n="line.right_away"]'), ways: way.length, goes: way[0] && new URL(way[0].href).pathname + new URL(way[0].href).hash,
    says: ['right_away', 'small_group', 'as_a_visitor', 'world_shut'].filter((k) => on('[data-i18n="line.' + k + '"]')).join(' '), way: on('[data-i18n="line.how_to_ask"]') };
};

test('what anybody can do right away, and what not yet, is said before the download on all three pages', () => {
  for (const [at] of PAGES) {
    const html = fs.readFileSync(path.join(WEB, 'pages', (at.slice(1) || 'index') + '.html'), 'utf8').replace(/<!--[\s\S]*?-->/g, '');
    // In the page itself: read without any script, and in the word list's own words.
    for (const k of ['right_away', 'small_group', 'how_to_ask', 'as_a_visitor', 'world_shut']) assert.ok(html.includes('data-i18n="line.' + k + '"') && html.includes('>' + EN[k] + '<'), at + ': ' + k);
  }
});

for (const [at, get] of PAGES) {
  test('the words on ' + at + ' stand above the download, and are those for whom the server lets in', { skip }, async () => {
    const settled = async (info, says) => {
      const { run } = await pageAt(at, info);
      for (const end = Date.now() + 120000; ;) {
        const now = await run(words).catch(() => null);
        if (now && now.first && now.says === says && await run((sel) => !!document.querySelector(sel), get)) return { run, now };
        if (Date.now() > end) throw new Error(at + ': ' + JSON.stringify(now));
        await new Promise((r) => setTimeout(r, 100));
      }
    };
    const { run, now } = await settled({ name: 'Ours', world_for: 'verified' }, 'right_away small_group');
    assert.deepEqual([now.way, now.ways, now.goes], [true, 1, '/game#world-line-card']);
    assert.ok(await run((sel) => document.querySelector('[data-i18n="line.how_to_ask"]').getBoundingClientRect().bottom <= document.querySelector(sel).getBoundingClientRect().top, get), 'above the download');
    for (const [who, says] of [['visitors', 'right_away as_a_visitor'], ['nobody', 'right_away world_shut'], ['everybody', 'right_away'], [undefined, 'right_away']]) {
      const { now } = await settled({ name: 'Ours', world_for: who }, says);
      assert.equal(now.way, false, 'the way to ask: ' + who);
    }
    await settled(null, 'right_away small_group'); // no answer: the words stay
  });
}

// The card with the line, by the same word: while the world is closed it only says so, and a visitor stands in line like anybody else. It waits
// for nothing but the server's own answer: the file with the rules' levels never comes here (2027-01-01: on a slow line it offered a place first).
test('the card offers no line while the shared world is closed', { skip }, async () => {
  const closed = await pageAt('/game', { name: 'Ours', world_for: 'nobody', no_levels: true });
  const said = await closed.until(EN.out_shut);
  assert.ok(!said.includes(EN.stand) && !said.includes(EN.ask_begin), said);
  const open = await pageAt('/game', { name: 'Ours', world_for: 'visitors' });
  assert.ok(!(await open.until(EN.stand)).includes(EN.out_shut));
});
