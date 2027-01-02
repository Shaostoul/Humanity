// The website's Settings page looks like the app's (2026-12-20, docs/design/web-native-parity.md,
// rung 4, its second page). The operator: "The app is how the web should look with its widgets,
// styling, elements, etc." The app's Settings (src/gui/pages/settings.rs) wears a colour per section
// (section_accent): each section's name in the list in it, the open one tinted inside an animated
// border, each section a band faintly tinted with it, its groups' titles beside a tick in it over a
// card; a row is its words in a column, its control after them, its description under both; a
// switch is the app's checkbox. The website's drew grey names with icons, uppercase grey group
// titles inside bordered boxes, bold labels with their controls pushed to the right, pill switches,
// browser sliders and buttons of its own, in page colours of its own.
//
// Run: node --test scripts/tests/settings-look-web.test.js
//
// What it proves:
//  1. Every section in the list has its colour, a theme token theme.css defines, on its name and its
//     band, the band tinted and edged as the app mixes them.
//  2. Every group's title is a heading above its card (the shared .hos-card), in settings.html and in
//     the shortcut groups settings-app.js draws.
//  3. Rows are the app's: words in the settings label width at the regular weight, the label's box
//     not drawn, no line between rows.
//  4. Every switch is the shared checkbox, its words a label for it; no pill switch is left.
//  5. The sliders, text boxes and buttons are the shared ones, and the page fills the sliders after
//     setting their values in code.
//
// Since 2026-12-23 the look's own rows are on the Theme page (theme-page-web.test.js), and the rules of
// a page with a list of sections are the two pages' own file, shared/sections.css.
//
// HOS_WEB_DIR points the web checks at another copy of web/ (used to see each one red).
// Red first on main at e356df26c (HOS_WEB_DIR): all five failed.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(p, 'utf8').replace(/\r\n/g, '\n');
const strip = (css) => css.replace(/\/\*[\s\S]*?\*\//g, '');

/** The body of the rule whose selector list is exactly `sel` in `css`. */
function rule(css, sel) {
  const re = /([^{}]+)\{([^{}]*)\}/g;
  let m;
  while ((m = re.exec(css))) if (m[1].trim().replace(/\s+/g, ' ') === sel) return m[2];
  return null;
}

const PAGE = read(path.join(WEB, 'pages', 'settings.html'));
const CSS = strip((/<style>([\s\S]*?)<\/style>/.exec(PAGE) || [, ''])[1] + read(path.join(WEB, 'shared', 'sections.css')));
const APP = read(path.join(WEB, 'pages', 'settings-app.js'));
const THEME = strip(read(path.join(WEB, 'shared', 'theme.css')));

test('every section in the list has its colour, on its name and its band, mixed as the app mixes it', () => {
  const secs = [...PAGE.matchAll(/<button type="button" class="s-nav[^"]*" data-sec="([a-z-]+)"/g)].map((m) => m[1]);
  assert.ok(secs.length >= 10, 'the list of sections');
  for (const id of secs) {
    const body = rule(CSS, '#sec-' + id + ', .s-nav[data-sec="' + id + '"]');
    assert.ok(body, id + ': one rule gives its section and its name their colour');
    const token = /--section:\s*var\((--[a-z-]+)\)/.exec(body);
    assert.ok(token, id + ': its colour is a theme token');
    assert.match(THEME, new RegExp('\\n\\s*' + token[1] + ':\\s*#'), 'theme.css defines ' + token[1]);
  }
  assert.doesNotMatch(PAGE, /class="s-ico"/, 'no icons in the list, as the app');
  const band = rule(CSS, '.settings-section.active') || '';
  assert.match(band, /background:\s*color-mix\(in srgb-linear, var\(--section, var\(--accent\)\) 4\.7%, var\(--bg-panel\)\)/, 'the band: 12 of 255 of its colour, mixed in linear light');
  assert.match(band, /border:\s*1px solid color-mix\(in srgb-linear, var\(--section, var\(--accent\)\) 43\.1%, var\(--bg-panel\)\)/, 'its edge: 110 of 255');
  const open = rule(CSS, '.s-nav.active') || '';
  assert.match(open, /color-mix\(in srgb-linear, var\(--section\) 13\.3%/, 'the open section tinted with its colour (34 of 255)');
  assert.match(open, /animation:\s*channeling/, 'inside the top menu\'s animated border');
});

test("every group's title is a heading above its card", () => {
  assert.doesNotMatch(PAGE, /<div class="settings-group-title"/, 'no title drawn inside a group in settings.html');
  const titles = (PAGE.match(/<h2 class="settings-group-title"[^>]*>[^<]*<\/h2>\s*<div class="settings-group[^"]*hos-card"/g) || []).length;
  assert.ok(titles >= 40, 'each title stands right above its group, the shared card (' + titles + ')');
  assert.match(APP, /<h2 class="settings-group-title">\$\{hosEsc\(keybindGroup\(g\)\)\}<\/h2>\s*<div class="settings-group hos-card">/, 'the shortcut groups settings-app.js draws: the same');
  const tick = rule(CSS, '.settings-group-title::before') || '';
  assert.match(tick, /flex:\s*0 0 4px/, 'a 4 px tick before the title');
  assert.match(tick, /background:\s*var\(--section/, 'in the section colour');
});

test("rows are the app's: words in the settings label width, the label's box not drawn, no line between rows", () => {
  assert.match(rule(CSS, '.setting-label') || '', /display:\s*contents/, "the label's box is not drawn");
  const words = rule(CSS, '.setting-label > strong, .setting-label > label') || '';
  assert.match(words, /flex:\s*0 0 var\(--settings-label-width\)/, 'the words in the settings label width');
  assert.match(words, /font-weight:\s*var\(--text-weight\)/, 'at the regular weight');
  assert.match(words, /color:\s*var\(--text-secondary\)/, 'in the secondary colour');
  assert.doesNotMatch(rule(CSS, '.setting-row') || '', /border/, 'no line between rows');
  assert.match(rule(CSS, '.setting-label > span') || '', /flex:\s*1 0 100%/, 'the description under the words and the control');
});

test('every switch is the shared checkbox, its words a label for it', () => {
  assert.doesNotMatch(PAGE, /toggle-track|class="toggle"/, 'no pill switch is left');
  const boxes = [...PAGE.matchAll(/<input type="checkbox" class="hos-check" id="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(boxes.length >= 20, 'the switches are the shared checkbox (' + boxes.length + ')');
  for (const id of boxes) assert.ok(PAGE.includes('<label for="' + id + '"'), id + ': its words are a label for it');
});

test('the sliders, text boxes and buttons are the shared ones, and the sliders are filled after the page sets them', () => {
  for (const old of ['setting-range', 'setting-input', 'btn-danger', 'tc-reset', 'privacy-apply"', 'btn-reset']) {
    assert.ok(!PAGE.includes('class="' + old.replace(/"$/, '') + '"'), 'no ' + old + ' left');
  }
  // The loudness of everything is a dial (shared/lively.js), drawn round its own slider.
  const sliders = (PAGE.replace(/<div class="hos-dial"[^>]*><input type="range"[^>]*>/g, '').match(/<input type="range"[^>]*>/g) || []);
  assert.ok(sliders.length >= 3 && /class="hos-dial"/.test(PAGE), 'the sliders and the dial');
  for (const s of sliders) assert.match(s, /class="hos-slider"/, 'a shared slider: ' + s.slice(0, 60));
  assert.ok(!/accent-color/.test(PAGE), 'no browser slider coloured by hand');
  const widgets = PAGE.indexOf('src="/shared/widgets.js');
  assert.ok(widgets > 0 && widgets < PAGE.indexOf('src="/pages/settings-app.js'), 'widgets.js loads before settings-app.js');
  assert.match(APP, /\npopulateDeviceLists\(\);\nfillSliders\(\);\n/, 'the sliders are filled once the page has set them');
  assert.ok(!/--set-save-(bg|hover)/.test(PAGE), 'the save button colours of its own are gone');
});
