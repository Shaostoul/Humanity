// The website's Ops and Widget Playground look like the app's pages (2026-12-21,
// docs/design/web-native-parity.md, rung 4). Ops was its own page: capitals and bold, its own button
// colours, "0 online" whatever the server said (BUG-641), and a typed list of commands, three of which
// were gone and two of which opened the live server's database. Its sample buttons are on Widgets now.
//
// Run: node --test scripts/tests/ops-look-web.test.js
//
// What it proves:
//  1. Both pages' frame and controls are the shared ones, with no bold; the admin map says the app's
//     words; every command listed is a recipe of the justfile, and none opens a server's database.
//  2. Ops says how many are online, the server's build and how long it has run, or that it does not
//     answer; the admin map holds every action of the registry.
//  3. Widgets' samples do what they say, and a number past two billion is still that number.
//  4. A phone holds both pages.
//
// 2, 3 and 4 run the pages in a headless browser and skip, saying so, where there is none. CI has one.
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
const REG = JSON.parse(read(ROOT, 'data', 'admin', 'ops_registry.json'));

test("the frame and the controls are the shared ones, and the words are the app's, by key", () => {
  const ops = read(WEB, 'pages', 'ops.html'), app = read(WEB, 'pages', 'ops-app.js'), widgets = read(WEB, 'pages', 'widgets.html');
  for (const [name, html] of [['ops', ops], ['widgets', widgets]]) {
    const css = (html.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '').replace(/\.wg-badge \{[^}]*\}/, '');
    assert.ok(html.includes(name === 'ops' ? 'class="hos-page column"' : 'class="hos-page"'), name + ': the shared page frame');
    assert.doesNotMatch(css, /font-weight:\s*(500|600|700|800|bold)|text-transform/, name + ': no bold, no capitals');
    assert.doesNotMatch(css, /#[0-9a-f]{3,8}\b/i, name + ': no colour of its own');
    for (const m of html.matchAll(/<(button|input|select|textarea) [^>]*>/g)) assert.match(m[0], /data-i18n-tip=/, name + ' has no hint: ' + m[0].slice(0, 90));
    assert.doesNotMatch(html.replace(/<(script|style)[\s\S]*?<\/\1>/g, ''), /<(h1|h2|h3|p|dt|summary)(?![^>]*data-i18n)[^>]*>[^<\s]/, name + ': words by key');
  }
  const rust = read(ROOT, 'src', 'gui', 'pages', 'server_settings.rs');
  for (const key of ['title', 'intro', 'how', 'also', 'planned', 'planned_intro', 'today', 'vps', 'vps_intro']) {
    assert.ok(rust.includes('server_settings.page.map_' + key + '"'), 'the app: ' + key);
    assert.ok(ops.includes('"server_settings.page.map_' + key + '"') || app.includes("MAP('" + key + "'"), 'the website: ' + key);
  }
});

test('every command Ops lists is in the justfile, and none opens a server\'s database', () => {
  const just = read(ROOT, 'Justfile'), list = JSON.parse(read(ROOT, 'data', 'admin', 'dev_commands.json'));
  const all = list.groups.flatMap((g) => g.commands);
  assert.ok(all.length > 10, 'the list was read');
  for (const c of all) {
    const name = /^just ([a-z-]+)/.exec(c.run)[1];
    const recipe = new RegExp('^' + name + '(?: [^\\n]*)?:(?!=)[^\\n]*\\n((?:[ \\t]+[^\\n]*\\n|\\n)*)', 'm').exec(just);
    assert.ok(recipe, c.run + ' is not in the justfile');
    assert.doesNotMatch(recipe[1], /sqlite3/, c.run + ' opens the live database');
    assert.ok(c.what, c.run + ' says what it does');
  }
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
async function open(at, width, up) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch, says = { '/api/stats': { connected_peers: 3, version: 'b14c3e8' }, '/health': { uptime_seconds: 8239 } };
    window.fetch = (u, i) => { const s = says[String(u && u.url || u).replace(location.origin, '')];
      return s ? Promise.resolve(new Response(JSON.stringify(s), { status: ${up ? 200 : 502} })) : real(u, i); }; })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const until = async (fn, arg, what) => {
    for (const end = Date.now() + 120000; ;) {
      const v = await run(fn, arg).catch(() => false);
      if (v) return v;
      if (Date.now() > end) throw new Error('still waiting: ' + what);
      await new Promise((r) => setTimeout(r, 100));
    }
  };
  return { run, until };
}
const skip = Browser ? false : 'no Chromium on this machine';

test('Ops says what the server says, or that it does not answer, and holds the whole admin map', { skip }, async () => {
  const p = await open('/ops', 1280, true);
  await p.until(() => document.querySelector('.hos-badge.success') && document.querySelectorAll('#ops-map details').length === 7 && document.querySelectorAll('#ops-commands dt').length > 10, null, 'the page');
  const got = await p.run(() => ({ facts: Object.fromEntries([...document.querySelectorAll('#ops-facts dt')].map((e) => [e.textContent, e.nextSibling.textContent])),
    folds: [...document.querySelectorAll('#ops-map details')].map((d) => [d.querySelector('summary').textContent, d.querySelectorAll('h3').length]) }));
  assert.strictEqual(got.facts.Connection, 'Connected, 3 online');
  assert.strictEqual(got.facts["Server's build"], 'b14c3e8');
  assert.strictEqual(got.facts['Running for'], '2 hours');
  assert.match(got.facts.Website, /^v\d+\.\d+\.\d+$/, 'the version');
  assert.strictEqual(got.folds.slice(0, 5).reduce((n, f) => n + f[1], 0), REG.actions.length, 'every action is under one place');
  assert.deepStrictEqual(got.folds.slice(5).map((f) => f[1]), [REG.planned.length, REG.vps_only.length]);
  assert.strictEqual(got.folds[0][0], 'In the desktop app (' + got.folds[0][1] + ')');
  const down = await open('/ops', 1280, false);
  await down.until(() => document.querySelector('.hos-badge.danger'), null, 'the refusal');
  assert.strictEqual(await down.run(() => document.querySelector('.hos-badge.danger').textContent), 'The server does not answer');
});

test("Widgets' samples do what they say, and a big number is still that number", { skip }, async () => {
  const p = await open('/widgets', 1280, true);
  await p.until(() => document.querySelector('#cis-dec').textContent, null, 'the page');
  const states = await p.run(() => { const b = document.getElementById('wg-step'), out = []; for (let i = 0; i < 4; i++) { b.click(); out.push(b.className.replace('wg-state ', '')); } return out; });
  assert.deepStrictEqual(states, ['running', 'pressed', 'waiting', 'ready'], 'the next state each time');
  assert.deepStrictEqual(await p.run(() => { const b = document.getElementById('wg-wait'); b.click(); return [b.textContent, b.className]; }), ['5', 'wg-state waiting']);
  const n = await p.run(() => { const i = document.getElementById('cis-input'); i.value = '3000001988'; i.dispatchEvent(new Event('input'));
    return [document.getElementById('cis-dec').textContent.replace(/\s+/g, ' '), document.querySelectorAll('.cis-glyph').length, document.getElementById('cis-parts').textContent.replace(/\s+/g, ' ')]; });
  assert.deepStrictEqual(n, ['Decimal 3,000,001,988', 3, 'thousands 1 hundreds 9 tens 8 units 8']);
  await p.until(() => document.getElementById('wg-wait').className === 'wg-state ready' && document.getElementById('wg-wait').textContent === 'Wait 5 seconds', null, 'the wait to end');
});

test('a phone holds both pages', { skip }, async () => {
  for (const at of ['/ops', '/widgets']) {
    const p = await open(at, 412, true);
    await p.until((x) => x === '/ops' ? document.querySelectorAll('#ops-map details').length === 7 : document.querySelector('#cis-dec').textContent, at, at);
    const over = await p.run(() => { document.querySelectorAll('details').forEach((d) => { d.open = true; });
      return [...document.querySelectorAll('.hos-page *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > 413).map((e) => e.tagName + ' ' + e.className + ' ' + e.textContent.slice(0, 40)).slice(0, 5); });
    assert.deepStrictEqual(over, [], at + ': past the right edge');
  }
});
