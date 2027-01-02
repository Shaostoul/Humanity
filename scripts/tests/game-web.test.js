// The website's Game page (web/pages/game.html, game-app.js, 2026-12-31; docs/design/top-menu-and-game-pages.md section 12) in a
// real headless browser with the server's answers made up: what a server says of its world, a server that stops answering, and
// a phone's width.
//
// Run: node --test scripts/tests/game-web.test.js   (in `just rig-tests`)
// HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));

test('its pictures are the ones the app shows for the same places (data/gui/game_page.ron)', () => {
  const ron = fs.readFileSync(path.join(ROOT, 'data', 'gui', 'game_page.ron'), 'utf8');
  const html = fs.readFileSync(path.join(process.env.HOS_WEB_DIR || path.join(ROOT, 'web'), 'pages', 'game.html'), 'utf8');
  const drawn = [...html.matchAll(/src="\/data\/gui\/pictures\/([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(drawn, ['here', 'own', 'server'].map((k) => new RegExp(`\\b${k}: "([^"]+)"`).exec(ron)[1]));
});

const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no Chromium on this machine';
let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

// The page asks again at once when the test says so, not half a minute later.
const MOCK = `(() => {
  window.info = { name: 'Ridge', description: 'A small server by the river.', game_players: 1, users_online: 4, rules: { preset: 'forgiving', levels: { harm: 'combat' } } };
  const real = window.fetch.bind(window);
  window.fetch = (u, i) => (String(u && u.url || u).endsWith('/api/server-info')
    ? (window.asks = (window.asks || 0) + 1, Promise.resolve(new Response(JSON.stringify(window.info || {}), { status: window.info ? 200 : 502 }))) : real(u, i));
  const every = window.setInterval.bind(window);
  window.setInterval = (f, ms) => { if (ms === 30000) window.again = f; return every(f, ms); };
})()`;

test("the server's own answer stands large, and a silent server says so", { skip }, async () => {
  server = await PW.serve();
  browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 412, height: 915, deviceScaleFactor: 1, mobile: true }, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: MOCK }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/game` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const until = async (words) => {
    for (const end = Date.now() + 120000; ;) {
      const said = await run(() => { const c = document.querySelector('.gp-large'); return c ? c.innerText : ''; }).catch(() => '');
      if (said.includes(words)) return said;
      if (Date.now() > end) assert.fail(`never said ${JSON.stringify(words)}: ${said}`);
      await new Promise((r) => setTimeout(r, 100));
    }
  };
  await until('1 person in its world, 4 online');
  // The rules' sentence follows once their file is there: the server's answer does not wait for it.
  const said = await until(EN.gameplay.harm_combat_brief);
  for (const words of ['Ridge', 'A small server by the river.', '1 person in its world, 4 online']) assert.ok(said.includes(words), `${words}: ${said}`);
  const wide = await run(() => [document.documentElement.scrollWidth, innerWidth]);
  assert.ok(wide[0] <= wide[1], `nothing runs off a phone: ${wide}`);
  await run(() => { window.info = null; window.again(); return true; });
  const silent = await until(EN.game.silent);
  assert.ok(!silent.includes(EN.gameplay.harm_combat_brief), `its rules may have changed: ${silent}`);
  // Behind another tab it asks nothing, and at once when somebody comes back to it, not up to half a minute later
  // (seen red 2027-01-02 with only the clock: "0 asked on coming back").
  const asked = await run(() => {
    window.info = { name: 'Ridge', game_players: 3, users_online: 5 };
    const turn = (hidden) => {
      const before = window.asks;
      Object.defineProperty(document, 'hidden', { configurable: true, get: () => hidden });
      document.dispatchEvent(new Event('visibilitychange'));
      return window.asks - before;
    };
    return [turn(true), turn(false)];
  });
  assert.deepEqual(asked, [0, 1], `${asked[0]} asked in the background, ${asked[1]} asked on coming back`);
  await until('3 people in its world, 5 online');
});
