// A whole look as a theme, on the website (2026-12-23, docs/design/theme-page.md, step 5): the ready-made
// ones, a person's own, and one from someone else. The app's twin is src/gui/theme/share_tests.rs.
//
// Run: node --test scripts/tests/theme-share-web.test.js
//
// What it proves:
//  1. Every colour and every number a theme may hold is known here, by the app's names: the table
//     (web/shared/theme-values.js) has each colour of theme.ron, ranges.json each number, and what the table
//     says is in theme.css, read back to the same value. The rows left out are the ones no page draws, and no
//     others.
//  2. Each ready-made theme goes on in one press, is the one shown as on, reads (its words and its buttons),
//     and leaves the size of the words, the space between them and what moves alone.
//  3. The look now is kept under a name, comes back whole, is told by its name, and is removed by holding.
//  4. A theme written here is the one the app writes, and the app's go on here; dark pages and light ones
//     keep colours of their own.
//  5. Someone else's file is checked: nothing in it reaches the page but a colour, a number in its range, a
//     pattern, a font's name; the rest is named; one that is no theme is refused and changes nothing.
//
// 2 to 5 run the page in a headless browser and skip, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const H = require(path.join(WEB, 'shared', 'theme-values.js'));
const GEN = require(path.join(ROOT, 'scripts', 'gen-theme-css.js'));
const looks = (name) => JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'looks', name + '.json'), 'utf8'));
const RANGES = looks('ranges'), THEMES = looks('themes').themes;
const TOKENS = GEN.themeValues(GEN.parseTheme(fs.readFileSync(GEN.RON_PATH, 'utf8')));
const COLORS = Object.assign({}, ...Object.values(H.colors));

test('the table has every colour of the theme, theme.css has what it says, and every row changes something', () => {
  // cheats_* and z_* are no part of a look (src/gui/theme/parts.rs).
  const ron = Object.keys(TOKENS).filter((k) => Array.isArray(TOKENS[k]) && !/^cheats_/.test(k));
  assert.deepEqual(Object.keys(COLORS).sort(), ron.sort(), 'every colour of theme.ron, by its name');
  for (const name of Object.keys(H.sizes)) assert.ok(name in RANGES.ranges, name + ' has a range');
  const file = fs.readFileSync(GEN.RON_PATH, 'utf8');
  for (const name of RANGES.own) assert.match(file, new RegExp('^    ' + name + ':', 'm'), name + ' is the theme\'s');
  const css = fs.readFileSync(path.join(WEB, 'shared', 'theme.css'), 'utf8'), blocks = { dark: css.slice(0, css.indexOf(':root[data-theme="light"]')), light: css.slice(css.indexOf(':root[data-theme="light"]')) };
  const said = (ground, v) => (new RegExp('--' + v + ': ([^;]+);').exec(blocks[ground]) || [])[1];
  for (const name of [...Object.keys(COLORS), ...Object.keys(H.sizes)]) for (const v of H.variables(name)) assert.ok(said('dark', v), `--${v} (${name}) is in theme.css`);
  // Read back: a value the page shows is the theme's, so choosing it again is no choice.
  const light = THEMES.find((t) => t.id === 'light').values;
  for (const [name, value] of Object.entries(light)) if (H.variables(name).length) assert.equal(H.read(name, said('light', H.variables(name)[0])), value, name + ' of the light theme');
  assert.equal(H.read('accent', said('dark', 'accent')), '#ed8c24');
  assert.equal(H.accentShade('#4488ff', false), '#69a0ff');
  // What no page asks for has no row, and only that.
  let all = '';
  (function walk(dir) { for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) walk(p); else if (/\.(css|js|html)$/.test(e.name)) all += fs.readFileSync(p, 'utf8') + '\n'; } })(WEB);
  const asked = (v) => new RegExp('var\\(\\s*--' + v + '\\b(?!-)|[\'"]--' + v + '[\'"]').test(all);
  // The corners' shades are asked for by the name of the corner in hand (shell.js), so they are not found so.
  const none = [...Object.keys(COLORS), ...Object.keys(H.sizes)].filter((name) => H.variables(name).length && !/^realm_(life|play|system|society|ink)/.test(name) && !H.variables(name).some(asked));
  assert.deepEqual(none.sort(), [...H.unseen].sort());
});

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The Themes part in a browser of its own, with these choices kept before (`stored`); returns what runs code in it. */
async function open(stored = {}, { light = false } = {}) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 1000, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: light ? 'light' : 'dark' }] }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  run.goTo = async (at) => {
    await browser.cdp('Page.navigate', { url: 'about:blank' }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
    await run(async () => {
      const made = () => { const page = document.getElementById('theme-app'); return !page || (page.hasAttribute('data-made') && document.querySelectorAll('#themes-ready .theme-tile').length); };
      for (let i = 0; i < 2400 && !(document.readyState === 'complete' && window.a11y && made()); i++) await new Promise((r) => setTimeout(r, 50));
      // A hand on the page, for the tests below.
      window.hand = {
        kept: () => JSON.parse(localStorage.getItem('humanity_settings') || '{}'),
        css: (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim(),
        on: () => [...document.querySelectorAll('.theme-tile[aria-pressed="true"]')].map((b) => b.getAttribute('aria-label')),
        press: (name) => [...document.querySelectorAll('.theme-tile')].find((b) => b.getAttribute('aria-label') === name).click(),
        type: (id, words) => { const e = document.getElementById(id); e.value = words; e.dispatchEvent(new Event('input', { bubbles: true })); },
        paste: (words) => { window.hand.type('theme-pasted', words); document.getElementById('theme-use').click(); return document.getElementById('theirs-said').textContent; },
      };
    });
  };
  await run.goTo('/theme#themes');
  if (Object.keys(stored).length) { await run((s) => localStorage.setItem('humanity_settings', s), JSON.stringify(stored)); await run.goTo('/theme#themes'); }
  return run;
}

test('each ready-made theme goes on in one press, reads, and leaves what a person set for themselves alone', { skip }, async () => {
  const mine = { sizePercent: 120, text_letters: 0.12, text_lines: 0.4, text_font: 'Georgia', 'no-rgb': true, contentWidth: 900, soundEnabled: false };
  const run = await open(mine);
  const names = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')).theme_page.themes.names;
  for (const theme of THEMES) {
    const d = await run((name) => {
      const h = window.hand;
      h.press(name);
      const c = (v) => h.css('--' + v);
      return { kept: h.kept(), on: h.on(), light: document.documentElement.getAttribute('data-theme') === 'light', ink: ['text', 'text-secondary'].flatMap((i) => ['bg', 'bg-panel', 'bg-card', 'bg-sidebar'].map((g) => [i, g, c(i), c(g)])).concat([['text-muted', 'bg', c('text-muted'), c('bg')], ['text-on-accent', 'accent', c('text-on-accent'), c('accent')]]), hard: !document.getElementById('theme-hard').hidden };
    }, names[theme.id]);
    assert.deepEqual(d.on, [names[theme.id]], theme.id + ' is the one that is on');
    for (const [k, v] of Object.entries(mine)) assert.equal(d.kept[k], v, `${theme.id} leaves ${k}`);
    assert.equal(d.light, !!theme.values.bg_primary && H.isLight(theme.values.bg_primary), theme.id + ': its ground');
    for (const [ink, on, a, b] of d.ink) assert.ok(H.contrast(H.parts(a).slice(0, 3), H.parts(b).slice(0, 3)) >= 4.5, `${theme.id}: --${ink} on --${on} reads (${a} on ${b})`);
    assert.equal(d.hard, false, theme.id);
  }
  const back = await run((name) => { window.hand.press(name); return window.hand.kept(); }, names.plain);
  // The light page keeps the last light theme's colours, for when it is on again.
  assert.deepEqual(Object.fromEntries(Object.entries(back).filter(([k]) => !k.startsWith('color_light_'))), mine, 'and the plain one leaves nothing of any on the dark page');
});

test('a look is kept under a name, comes back whole, and is removed by holding, with a key too', { skip }, async () => {
  const run = await open({ color_dark_accent: '#44cc66', color_dark_hover_fill: '#22e6ff24', color_light_accent: '#884400', size_border_radius: 9, spacingScale: 150, text_border: 1, text_border_color: '#112233', text_letters: 0.1, line_glow: 4, icon_line: 5, icon_looks_own: { bell: { line: 6 } }, menuIconSize: 30, ground_file: 'waves.svg', ground_strength: 0.3 });
  const d = await run(async () => {
    const h = window.hand, out = {}, keep = document.getElementById('theme-keep');
    out.unnamed = keep.disabled;
    h.type('theme-name', ' Night\u202E garden\n ');
    h.type('theme-by', 'Ada');
    out.first = keep.textContent;
    keep.click();
    out.own = JSON.parse(localStorage.getItem('humanity_themes'));
    out.again = keep.textContent; // one by this name is there now
    out.was = h.kept();
    out.on = h.on();
    h.press('Paper');
    out.away = h.on();
    h.press('Night garden');
    out.back = h.kept();
    out.shown = [h.css('--accent'), h.css('--radius'), h.css('--space-md')];
    return out;
  });
  assert.deepEqual([d.unnamed, d.first, d.again], [true, 'Keep this look', 'Replace']);
  assert.deepEqual(d.own, [{ humanityos_theme: 1, name: 'Night garden', by: 'Ada', values: {
    accent: '#44cc66', border_radius: 9, ground: { file: 'waves.svg', strength: 0.3 }, hover_fill: '#22e6ff24', icons: { line: 5 }, icons_own: { bell: { line: 6 } }, lines: { glow: 4 },
    spacing_lg: 21, spacing_md: 15, spacing_sm: 9, spacing_xl: 27, spacing_xs: 3, text: { border: 1, border_color: '#112233' },
  } }], 'only what a theme holds, by the app\'s names; not the space between letters, nor the colours of the other ground');
  assert.deepEqual([d.on, d.away], [['Night garden'], ['Paper']]);
  assert.equal(d.back.color_dark_accent, '#44cc66');
  assert.deepEqual([d.back.color_light_accent, d.back.text_letters, d.back.menuIconSize], [THEMES.find((t) => t.id === 'paper').values.accent, 0.1, 30], "the light page's colours are Paper's since, and a person's own are left");
  assert.deepEqual([d.shown[0], d.shown[1]], ['#44cc66', '9px']);
  await run.goTo('/tasks');
  assert.deepEqual(await run(() => [window.hand.css('--accent'), window.hand.css('--radius')]), ['#44cc66', '9px'], 'and it holds on every page');
  await run.goTo('/theme#themes');
  const hold = (type, ms) => run(async ([type, ms]) => {
    const b = document.querySelector('#themes-own .hos-hold'), fire = (t) => b.dispatchEvent(t.startsWith('key') ? new KeyboardEvent(t, { key: ' ', bubbles: true }) : new PointerEvent(t, { button: 0, pointerId: 1, bubbles: true }));
    const left = () => document.querySelectorAll('#themes-own .theme-tile').length;
    fire(type + 'down');
    for (const t = Date.now(); Date.now() - t < ms && left();) await new Promise((r) => setTimeout(r, 50));
    fire(type + 'up');
    await new Promise((r) => setTimeout(r, 100));
    return left();
  }, [type, ms]);
  assert.equal(await hold('pointer', 200), 1, 'let go early, it stays');
  assert.equal(await hold('key', 15000), 0, 'held down, it goes');
  assert.equal(await run(() => localStorage.getItem('humanity_themes')), '[]');
});

test("the app's theme goes on here whole, what this site does not draw is carried back, and each ground keeps its colours", { skip }, async () => {
  const run = await open({ theme: 'system', color_dark_accent: '#44cc66' }, { light: true });
  // As the app writes one (share_tests.rs): a light page, a number and a colour the website has no use for.
  const app = { humanityos_theme: 1, name: 'Sand', by: 'Grace', values: { bg_primary: '#f5ecd9', panel_margin: 20, studio_afk: '#aa5500', nav_active_border_animation: 2, lines: { pattern: 'dashed', width: 2 }, text: { font: 'Georgia' }, game: { cross: 'ring', card_round: 9 }, ground: { file: 'grid.svg', tint: '#11223344' } } };
  const d = await run((text) => {
    const h = window.hand, out = { said: h.paste(text) };
    out.kept = h.kept(); out.bg = h.css('--bg'); out.ink = h.css('--text'); out.name = document.getElementById('theme-name').value;
    document.getElementById('theme-keep').click();
    out.own = JSON.parse(localStorage.getItem('humanity_themes'))[0];
    const select = document.getElementById('look-theme');
    select.value = 'dark'; select.dispatchEvent(new Event('change', { bubbles: true }));
    out.dark = [h.css('--accent'), h.css('--bg')];
    return out;
  }, JSON.stringify(app));
  assert.equal(d.said, 'Sand, made by Grace, is on. Keep this look puts it with your own themes.');
  assert.equal(d.kept.theme, 'system', 'one that follows the device still does: it asks for a light page already');
  assert.deepEqual([d.bg, d.ink], ['#f5ecd9', '#1a1a1a'], 'dark words on the pale page');
  assert.deepEqual(d.own, app, 'and it goes back as it came');
  assert.deepEqual(d.dark, ['#44cc66', '#000000'], 'the dark page is as it was left');
});

test('a set of colours for color-blind eyes stays when another theme goes on, and is no part of one that is sent', { skip }, async () => {
  const sets = looks('charts').sets, set = sets.find((s) => s.id === 'red_green'), names = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')).theme_page.themes.names;
  const run = await open();
  const d = await run(([paper, plain]) => {
    const h = window.hand, out = {}, seen = () => ['--success', '--danger', '--info'].map(h.css);
    window.hosSettings.changeAll(window.HosThemeShare.setChoices('red_green'));
    out.dark = seen();
    h.press(paper);
    out.light = seen(); out.on = h.on();
    h.type('theme-name', 'Mine'); document.getElementById('theme-keep').click();
    out.sent = Object.keys(JSON.parse(localStorage.getItem('humanity_themes'))[0].values);
    h.press(plain);
    out.back = seen();
    return out;
  }, [names.paper, names.plain]);
  const of = (g) => [set[g].success, set[g].danger, set[g].info];
  assert.deepEqual([d.dark, d.light, d.back], [of('dark'), of('light'), of('dark')], 'on each ground its own');
  assert.ok(d.on.includes(names.paper), 'and the theme counts as on all the same: ' + d.on);
  assert.deepEqual(d.sent.filter((name) => name in set.light), []);
});

test("someone else's file is checked, and one that is no theme changes nothing", { skip }, async () => {
  const run = await open({ color_dark_accent: '#44cc66' });
  const bad = '#fff;}body{display:none}', file = (values, more) => JSON.stringify({ humanityos_theme: 1, name: '<img src=x onerror=alert(1)>', values, ...more });
  const d = await run((texts) => {
    const h = window.hand, out = { refused: [] };
    for (const text of texts.refused) out.refused.push([h.paste(text), JSON.stringify(h.kept())]);
    out.said = h.paste(texts.odd);
    out.kept = h.kept();
    out.style = document.documentElement.getAttribute('style');
    out.seen = [getComputedStyle(document.body).display, document.querySelectorAll('#theirs-said img, .theme-tile img').length, {}.polluted];
    out.empty = document.getElementById('theme-pasted').value;
    out.theirs = [h.paste(texts.theirs), h.kept().ground_file, h.kept().ground_strength];
    return out;
  }, {
    refused: ['', 'hello', '[]', '{}', '{"humanityos_theme":1}', '{"humanityos_theme":"1","values":{}}', file({}, { humanityos_theme: 2 }), file({}, { name: 5 }), file({ accent: 'x'.repeat(300000) })],
    theirs: file({ ground: { file: 'mine-1.png', strength: 0.4 } }),
    odd: file({ accent: bad, danger: '#ABCDEF', border_radius: 999, avatar_size: '40px', touch_target: 72, font_size_body: 24, animations_enabled: false, no_such: 1, constructor: '#112233', z_modal: 5,
      text: { font: 'A"};b{', border: 99, letters: 0.2, shadow_color: bad }, lines: { pattern: 'url(x)', fade: -4 }, ground: { file: '../x.svg', color: bad, size: 99 }, game: { cross: bad, card_round: '4' }, icons: 'none', icons_own: { 'no"]{}': { line: 6 }, bell: { line: 6, glow_color: bad } } }).replace('"no_such"', '"__proto__":{"polluted":1},"no_such"'),
  });
  const was = '{"color_dark_accent":"#44cc66"}';
  assert.deepEqual(d.refused.map((r) => r[1]), Array(9).fill(was), 'nothing is changed by what is no theme');
  assert.deepEqual(d.refused.map((r) => r[0]).slice(1), [...Array(5).fill('That is not a HumanityOS theme.'), 'That theme was made for a newer version. Update first, then try it again.', 'That is not a HumanityOS theme.', 'That is too large to be a theme.']);
  assert.match(d.said, /^<img src=x onerror=alert\(1\)> is on\. .* It has 19 values this version could not use, so they were left out: accent, avatar_size, touch_target, font_size_body, animations_enabled, __proto__, no_such, constructor\.$/, d.said);
  assert.deepEqual(d.kept, { color_dark_danger: '#abcdef', ground_size: 6, size_border_radius: RANGES.ranges.border_radius[1], text_font: 'A"};b{', text_border: 3, icon_looks_own: { bell: { ...d.kept.icon_looks_own.bell, line: 6 } } });
  assert.doesNotMatch(d.style, /url\(|display|b\{/, 'and nothing of it is read as a rule');
  assert.deepEqual(d.seen.slice(0, 2), ['flex', 0]);
  assert.equal(d.seen[2] ?? null, null);
  assert.equal(d.empty, '', 'the box is empty again');
  assert.match(d.theirs[0], /ground\.file/, "their picture 1 is not this person's");
  assert.deepEqual(d.theirs.slice(1), [null, 0.4]);
});
