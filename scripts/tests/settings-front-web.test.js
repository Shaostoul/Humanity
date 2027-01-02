// The website's Settings page as it opens (2027-01-01, docs/design/settings-page.md, section 7): a few pictures instead of a
// list of sixteen sections (web/pages/settings-front.js), and one line a setting with its words behind a small ?
// (web/shared/shell.js, `.s-more`), as the app's (src/gui/pages/settings/front.rs, src/gui/widgets/setting_more.rs).
//
// Run: node --test scripts/tests/settings-front-web.test.js   (HOS_WEB_DIR points it at another copy of web/)
//
//  1. Every section of the page stands under exactly one picture, and the data file names real sections and real words.
//  2. The page opens on the pictures; each opens its part, with its sections in a row and no other section in sight; every
//     section is reached by two presses. The browser's Back goes back to the pictures, and "All settings" too.
//  3. An address opens its section, or a group's first one; a word that is neither, the pictures.
//  4. The pictures say how things are set now.
//  5. Without the data file every section is still in the row at the top.
//  6. A setting's words are behind its ?: pressed, they open under it and close again; with "Always" they are there from
//     the start, with "Off" nowhere. The ? is a button that says what it is for. What says how something stands never hides.
//  8. No section says the same sentence twice in what stands open on it (not behind a ?), and the microphone's meter is seen before anybody speaks.
// 2 to 8 run the page in a headless browser and skip, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const FILE = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'settings_groups.json'), 'utf8'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const words = (key) => key.split('.').reduce((o, k) => o && o[k], EN);
const PAGE = fs.readFileSync(path.join(WEB, 'pages', 'settings.html'), 'utf8');
const SECTIONS = [...PAGE.matchAll(/<section class="settings-section[^"]*" id="sec-([a-z-]+)"/g)].map((m) => m[1]);
const GROUPS = FILE.groups.filter((g) => g.web.length);

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page at `at`, with `kept` in this browser's storage; returns what runs code in it, once the groups are read. */
async function open(at = '/settings', { kept = {}, width = 1280, noFile = false } = {}) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  const cdp = (m, p) => browser.cdp(m, p, sessionId);
  await cdp('Page.enable', {});
  await cdp('Emulation.setDeviceMetricsOverride', { width, height: 800, deviceScaleFactor: 1, mobile: width < 768 });
  await cdp('Page.addScriptToEvaluateOnNewDocument', { source: `for (const [k, v] of Object.entries(${JSON.stringify(kept)})) localStorage.setItem(k, v);
    window.__errors = []; addEventListener('error', (e) => __errors.push(e.message));` +
    (noFile ? `const read = window.fetch; window.fetch = (u, o) => (String(u).includes('settings_groups') ? Promise.resolve(new Response('', { status: 404 })) : read(u, o));` : '') });
  await cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` });
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  await PW.until(() => run(() => document.readyState === 'complete' && ['front', 'back', 'sections'].some((id) => !document.getElementById('settings-' + id).hidden)));
  await run(() => {
    window.now = () => ({
      title: document.getElementById('settings-title').textContent,
      cards: [...document.querySelectorAll('#settings-front > button')].filter((b) => b.offsetHeight).map((b) => b.dataset.group),
      row: [...document.querySelectorAll('#settings-sections > .s-nav')].filter((b) => b.offsetHeight).map((b) => b.dataset.sec),
      lit: [...document.querySelectorAll('#settings-sections > .active')].map((b) => b.dataset.sec),
      open: [...document.querySelectorAll('.settings-section')].filter((s) => s.offsetHeight).map((s) => s.id.slice(4)),
      at: location.hash, errors: window.__errors,
    });
  });
  return run;
}

test('1. every section stands under one picture, and the file names what there is', () => {
  const under = GROUPS.flatMap((g) => g.web);
  assert.ok(SECTIONS.length > 10, `the sections: ${SECTIONS}`);
  assert.deepEqual([...under].sort(), [...SECTIONS].sort(), 'each once, and no other');
  for (const g of FILE.groups) assert.ok(words(g.name), g.name);
  const listed = [...PAGE.matchAll(/<button type="button" class="s-nav" data-sec="([a-z-]+)"/g)].map((m) => m[1]);
  assert.deepEqual([...listed].sort(), [...SECTIONS].sort(), 'each has its button in the row');
});

// Seen red 2027-01-01, each break made in a copy of web/ (HOS_WEB_DIR): see the end of the file.
test('2. the pictures, and a press on one', { skip }, async () => {
  const run = await open();
  const d = await run(async () => {
    const out = { first: window.now(), parts: {} };
    for (const id of out.first.cards) {
      document.querySelector('#settings-front > [data-group="' + id + '"]').click();
      const part = window.now();
      part.all = part.open.slice();
      for (const sec of part.row) { document.querySelector('#settings-sections > [data-sec="' + sec + '"]').click(); part.all.push(...window.now().open); }
      out.parts[id] = part;
      document.getElementById('settings-back').click();
      if (!window.now().cards.length) out.stuck = id;
    }
    document.querySelector('#settings-front > [data-group="privacy"]').click();
    history.back();
    for (let i = 0; i < 2400 && !window.now().cards.length; i++) await new Promise((r) => setTimeout(r, 50));
    out.back = window.now();
    return out;
  });
  assert.deepEqual(d.first, { title: words('nav.settings'), cards: GROUPS.map((g) => g.id), row: [], lit: [], open: [], at: '', errors: [] });
  for (const g of GROUPS) {
    const p = d.parts[g.id];
    assert.deepEqual([p.title, p.cards, p.open, p.lit, p.at], [words(g.name), [], [g.web[0]], [g.web[0]], '#' + g.web[0]], g.id);
    assert.deepEqual(p.row, g.web.length > 1 ? g.web : [], `${g.id}: its sections in a row`);
    assert.deepEqual([...new Set(p.all)], g.web, `${g.id}: each opens, one at a time`);
  }
  assert.equal(d.stuck, undefined, '"All settings" goes back to the pictures');
  assert.equal(d.back.cards.length, GROUPS.length, "the browser's Back does too");
});

test('3. an address opens what it names', { skip }, async () => {
  for (const [at, section] of [['#storage', 'storage'], ['#sound', GROUPS.find((g) => g.id === 'sound').web[0]], ['#nothing-here', null]]) {
    const d = await (await open('/settings' + at))(() => window.now());
    assert.deepEqual([d.open, d.cards.length > 0], [section ? [section] : [], !section], at);
  }
});

test('4. the pictures say how things are set', { skip }, async () => {
  const kept = { humanity_settings: JSON.stringify({ 'speaker-vol': '40', sizePercent: 130 }), humanity_name: 'Maria-9', hos_dnd_start: '22:00', hos_dnd_end: '07:00' };
  const notes = (run) => run(() => Object.fromEntries([...document.querySelectorAll('#settings-front > button')].map((b) => [b.dataset.group, b.querySelector('small').textContent])));
  const d = await notes(await open('/settings', { kept }));
  assert.equal(d.sound, words('settings.front.loud').replace('{{percent}}', 40));
  assert.equal(d.look, words('settings.front.size').replace('{{percent}}', 130).replace('{{language}}', 'English'));
  assert.equal(d.notifications, words('settings.front.quiet').replace('{{from}}', '22:00').replace('{{to}}', '07:00'));
  assert.equal(d.account, 'Maria-9');
  const parts = GROUPS.find((g) => g.id === 'computer').web; // nothing to tell of: the names of what is behind it
  assert.deepEqual([d.computer.split(', ').length, d.computer.split(', ')[parts.indexOf('ai')]], [parts.length, words('settings.sections.ai')]);
  const none = await notes(await open());
  assert.deepEqual([none.account, none.notifications], [words('settings.front.no_name'), words('settings.front.never_quiet')]);
});

test('5. without the data file every section is in the row', { skip }, async () => {
  const d = await (await open('/settings', { noFile: true }))(() => window.now());
  assert.deepEqual([d.row.slice().sort(), d.open.length, d.errors], [SECTIONS.slice().sort(), 1, []]);
});

test("6. a setting is one line, and its ? opens its words", { skip }, async () => {
  const look = async () => {
    const pause = () => new Promise((done) => setTimeout(done, 50));
    const row = document.getElementById('pref-sizePercent').closest('.setting-row'), says = row.querySelector('.setting-label > span'), more = row.querySelector(':scope > .s-more');
    const words = () => (says.offsetHeight > 0);
    const out = { start: words(), mark: more.offsetHeight > 0, tag: more.tagName, state: [more.getAttribute('aria-expanded')] };
    const named = (id) => document.getElementById(id).getAttribute('aria-label') || document.getElementById(id).textContent;
    out.said = more.getAttribute('aria-labelledby').split(' ').map(named).join(' ');
    more.click(); out.pressed = words(); out.state.push(more.getAttribute('aria-expanded'));
    more.click(); out.again = words(); out.state.push(more.getAttribute('aria-expanded'));
    // Every setting with words of its own has one; a row a script has just written has it a moment later (shell.js watchRows).
    const bare = () => [...document.querySelectorAll('#settings-main .setting-row')].filter((r) => { const own = r.querySelector('.setting-label > :is(strong, label) ~ span:not([role="status"])'); return own && own.textContent.trim() && !r.querySelector(':scope > .s-more'); }).map((r) => r.querySelector('.setting-label').textContent.trim().slice(0, 60));
    for (let n = 0; n < 2400 && bare().length; n++) await pause();
    out.without = bare();
    const line = document.getElementById('account-name-said');
    window.showSection('account'); line.textContent = 'said'; out.status = line.offsetHeight > 0;
    return out;
  };
  const at = (mode) => open('/settings#basics', { kept: mode ? { humanity_settings: JSON.stringify({ hint_display: mode }) } : {} });
  const asked = await (await at())(look);
  assert.deepEqual(asked, { start: false, mark: true, tag: 'BUTTON', state: ['false', 'true', 'false'], said: words('settings.more.about_this') + ' ' + words('settings.font_size'), pressed: true, again: false, without: [], status: true });
  const always = await (await at('always'))(look);
  assert.deepEqual([always.start, always.mark, always.status], [true, false, true], 'Always');
  const off = await (await at('off'))(look);
  assert.deepEqual([off.start, off.mark, off.status], [false, false, true], 'Off');
});

test('7. the microphone and the camera chosen are the ones a call asks for; the dial and the size say what is kept', { skip }, async () => {
  const d = await (await open('/settings#sound', { kept: { 'humanity-preferred-mic': 'mic-b', humanity_settings: JSON.stringify({ 'speaker-vol': '40', sizePercent: 125, 'speaker-device': 'spk-1' }) } }))(async () => {
    const mic = document.getElementById('pref-mic-device'), cam = document.getElementById('pref-camera-device');
    const offer = (list, ids) => { for (const id of ids) list.add(new Option(id, id)); };
    offer(mic, ['mic-a', 'mic-b']); offer(cam, ['cam-a']);
    const choose = (list, id) => { list.value = id; list.dispatchEvent(new Event('change', { bubbles: true })); };
    const was = keptDevice(mic), opened = [document.getElementById('size-sample').hidden, JSON.parse(localStorage.getItem('humanity_settings'))['speaker-device']];
    choose(mic, 'mic-a'); choose(cam, 'cam-a');
    const kept = [localStorage.getItem('humanity-preferred-mic'), localStorage.getItem('humanity-preferred-camera')];
    choose(mic, '');
    return { was, opened, kept, none: localStorage.getItem('humanity-preferred-mic'), loud: document.querySelector('.hos-dial output').textContent.replace(/\s/g, ''), size: document.getElementById('pref-sizePercent').getAttribute('aria-valuetext').replace(/\s/g, ''),
      again: (prefs['speaker-vol'] = '70', applyPrefs(), document.querySelector('.hos-dial output').textContent.replace(/\s/g, '')) };
  });
  assert.deepEqual(d, { was: 'mic-b', opened: [true, 'spk-1'], kept: ['mic-a', 'cam-a'], none: null, loud: '40%', size: '125%', again: '70%' });
});

// Seen red 2027-01-02 with Security under Privacy and safety: under Account the 24 words were only in the red part, beside replacing it.
test('9. the 24 words are behind Account, in a part of their own, as in the app', { skip }, async () => {
  const d = await (await open('/settings'))(() => {
    document.querySelector('#settings-front > [data-group="account"]').click();
    window.showSection('security');
    const shows = document.querySelector('#sec-security [data-on-click="settingsOpenSeed()"]');
    return { title: window.now().title, row: window.now().row, there: shows.offsetHeight > 0 };
  });
  assert.deepEqual(d, { title: words('settings.sections.account'), row: ['account', 'security', 'vault'], there: true });
});

// Seen red 2027-01-02: the window grew taller than the screen, its heading above the top edge where no scroll reached it.
test('10. the help window of the longest topic fits the screen: its name, its button, and the words scroll between', { skip }, async () => {
  const run = await open('/settings');
  await PW.until(() => run(() => !!(window.hosHelp && window.hosHelp.get('your-home'))));
  const d = await run(() => {
    window.hosHelp.show('your-home');
    const box = s => document.querySelector(s).getBoundingClientRect();
    const words = document.querySelector('.hos-help-body');
    const at = { name: box('.hos-help-modal h3').top, button: innerHeight - box('.hos-help-close').bottom, scrolls: words.scrollHeight > words.clientHeight && getComputedStyle(words).overflowY };
    const press = key => { document.dispatchEvent(new KeyboardEvent('keydown', { key })); return words.scrollTop; };
    at.keys = [press('PageDown'), press('ArrowDown'), press('Home')];
    document.querySelector('.hos-help-close').click();
    return at;
  });
  assert.ok(d.name > 0 && d.button > 0, JSON.stringify(d));
  assert.equal(d.scrolls, 'auto');
  assert.ok(d.keys[0] > 0 && d.keys[1] > d.keys[0] && d.keys[2] === 0, 'the keys move the words: ' + d.keys);
});

test('8. nothing is said twice, and the meter stands there at rest', { skip }, async () => {
  const run = await open('/settings#sound');
  const drawn = await PW.until(() => run(() => {
    const canvas = document.getElementById('mic-level');
    return canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data.some((v, i) => i % 4 === 3 && v > 0);
  }));
  const twice = await run(() => {
    const twice = [];
    for (const sec of document.querySelectorAll('.settings-section')) {
      const seen = new Set();
      for (const p of sec.querySelectorAll('p')) for (const said of p.textContent.split(/(?<=[.!?])\s+/).map((x) => x.trim().replace(/\s+/g, ' ').toLowerCase())) {
        // "A direct message" and "Any direct message" say the same.
        const words = said.replace(/^(a|an|any|the) /, '');
        if (words.split(' ').length < 6) continue;
        if (seen.has(words)) twice.push(sec.id + ': ' + said);
        seen.add(words);
      }
    }
    return twice;
  });
  assert.deepEqual({ drawn, twice }, { drawn: true, twice: [] });
});

// Seen red 2027-01-01, each break alone in a copy of web/:
//  2: the pictures left standing beside an open part; a press that replaced the step of the browser's history.
//  3: a group's name not read from the address.
//  4: the loudness always 100.
//  5: nothing done without the data file.
//  6: the words never hidden; a status line hidden with them; no ? on the rows a script writes later.
//  7: the microphone kept among the page's own settings; the dial not told when the settings are brought back or put back.
//  8: the page as it was: no bar drawn until Start was pressed, and the sentence about the signature twice on Privacy.
