// The website's Theme page (2026-12-23, docs/design/theme-page.md). The operator, 2026-12-22: "Maybe we
// should just have a 'Theme' page?", "All icons should be seen here", and "we want to have a link to the
// theme page in settings". The app's twin is src/gui/pages/theme_page/tests.rs.
//
// Run: node --test scripts/tests/theme-page-web.test.js
//
// What it proves:
//  1. The frame and the controls are the shared ones, each with a hint; Settings leads to the page, keeps
//     the text size and Reduce Motion, and holds none of the rows that moved.
//  2. Every icon the website has is there by name, is found by its words, and opens at every size with
//     its file.
//  3. Every choice shows at once, is kept, and is dropped again when it is what the website comes with;
//     it holds on another page, the text size too; a device set to reduce motion is followed.
//  4. Undo goes back to how the page was opened, a part's button leaves the other parts, and Back to the
//     start puts everything back; colours too close to the page are said.
//  5. Every line round and between things is the theme's one line, so its thickness, dashes, fade and glow
//     reach every page; the words take a font, a border, a shadow and room on every page, and Reading
//     Comfort is that same room; the values are the app's own, in the app's ranges.
//  6. What is pointed at glows and a press is shaded, one that is off is as faint as chosen, and the icons of
//     both answer, on every page; the samples show it without a pointer.
//  7. A pattern or a picture lies behind every page, as one piece over its panels; a window stays plain; the
//     boxes are as solid as chosen; and nothing of it is left once it is taken off. A person adds a picture
//     of their own and removes it; what cannot be read, or makes the words hard to read, is said.
//  8. The sets of colours for color-blind eyes are the app's, and the sample shows them as such eyes see them.
//  9. A phone holds every part, and each part has its address.
//
// 2 to 9 run the page in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points at another copy of web/ (used to see each one red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read(WEB, 'pages', 'theme.html');
const SETTINGS = read(WEB, 'pages', 'settings.html');
const PARTS = ['charts', 'colors', 'controls', 'corners', 'icons', 'lines', 'movement', 'panels', 'text', 'themes'];

test('the frame and the controls are the shared ones, and Settings leads there and keeps what helps a person read', () => {
  assert.match(HTML, /<main id="theme-app" class="s-page">/, 'the frame Settings has (shared/sections.css)');
  for (const m of HTML.matchAll(/<(button|input|select) [^>]*>/g)) {
    if (/class="s-nav/.test(m[0])) continue;
    assert.match(m[0], /class="(hos-(button|text|slider|check|hold)|hos-select|setting-color)/, 'a shared control: ' + m[0].slice(0, 90));
    assert.match(m[0], /data-i18n-tip=/, 'with a hint: ' + m[0].slice(0, 90));
  }
  assert.match(SETTINGS, /href="\/theme"/, 'Settings leads to the page');
  assert.match(SETTINGS, /id="pref-sizePercent"/, 'the text size stays in Settings too');
  assert.match(SETTINGS, /id="[^"]*reduced?-motion[^"]*"/, 'and so does Reduce Motion');
  assert.match(SETTINGS, /href="\/theme#charts"/, 'and what is for color-blind eyes is a press away');
  assert.doesNotMatch(SETTINGS, /sec-appearance|type="color"|data-hos-bar-choices/, 'what moved is gone from Settings');
});

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** A page of its own with nothing chosen yet (`stored`: what an earlier visit chose); returns what runs code in it. */
async function open(where, { width = 1280, stored = null, still = false } = {}) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'dark' }, { name: 'prefers-reduced-motion', value: still ? 'reduce' : 'no-preference' }] }, sessionId);
  const goTo = async (at) => {
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
    await PW.run(browser.cdp, sessionId, async () => { const made = () => { const page = document.getElementById('theme-app'); return !page || page.hasAttribute('data-made'); }; for (let i = 0; i < 2400 && !(document.readyState === 'complete' && window.a11y && made()); i++) await new Promise((r) => setTimeout(r, 50)); });
  };
  if (stored) { await goTo('/theme'); await PW.run(browser.cdp, sessionId, (s) => localStorage.setItem('humanity_settings', s), JSON.stringify(stored)); await browser.cdp('Page.navigate', { url: 'about:blank' }, sessionId); }
  await goTo(where);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  run.goTo = goTo;
  /** The pointer onto the middle of what `sel` finds, then held down or let go. */
  run.pointer = async (sel, type = 'mouseMoved') => {
    const [x, y] = await run((sel) => { const e = document.querySelector(sel); e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }, sel);
    await browser.cdp('Input.dispatchMouseEvent', { type, x, y, pointerType: 'mouse', ...(type === 'mouseMoved' ? {} : { button: 'left', clickCount: 1 }) }, sessionId);
  };
  return run;
}

test('every icon is there, found by its name, and opens at every size with its file', { skip }, async () => {
  const run = await open('/theme');
  const d = await run(async () => {
    const tiles = [...document.querySelectorAll('.theme-icon')], shown = () => tiles.filter((b) => b.offsetWidth).map((b) => b.textContent);
    const all = shown(), drawn = tiles.filter((b) => b.querySelector('svg')).length;
    const find = document.getElementById('icon-search');
    find.value = 'muted speaker'; find.dispatchEvent(new Event('input', { bubbles: true }));
    const found = shown(), count = document.getElementById('icon-count').textContent;
    tiles.find((b) => b.textContent === 'speaker-muted').click();
    const card = document.getElementById('icon-one');
    const sizes = [...card.querySelectorAll('.theme-sizes > span')].map((s) => [Number(s.querySelector('small').textContent), Math.round(s.querySelector('svg').getBoundingClientRect().width)]);
    const feet = [...card.querySelectorAll('.theme-sizes small')].map((s) => Math.round(s.getBoundingClientRect().bottom));
    const words = card.textContent, pressed = tiles.filter((b) => b.getAttribute('aria-pressed') === 'true').map((b) => b.textContent);
    tiles.find((b) => b.textContent === 'speaker-muted').click();
    return { all, drawn, names: window.hosIconNames(), found, count, sizes, feet, words, pressed, closed: card.hidden };
  });
  assert.ok(d.names.length > 100, d.names.length + ' icons');
  assert.deepEqual([d.all, d.drawn], [d.names, d.names.length], 'a tile each, by name, with its picture');
  assert.deepEqual(d.found, ['speaker-muted'], 'every word in any order');
  assert.equal(d.count, `1 of ${d.names.length} icons`);
  assert.deepEqual(d.sizes, [14, 18, 24, 32, 48, 64, 96].map((n) => [n, n]), 'at every size');
  assert.equal(new Set(d.feet).size, 1, 'on one line: ' + d.feet);
  assert.ok(d.words.includes('data/gui/icons/speaker-muted.svg'), 'with its file');
  assert.deepEqual([d.pressed, d.closed], [['speaker-muted'], true], 'pressed again, it closes');
});

test('every choice shows at once, is kept, and is dropped when it is what the website comes with', { skip }, async () => {
  // With a pattern behind the pages, so its own rows are there to be tried.
  const run = await open('/theme', { stored: { ground_file: 'dots.svg' } });
  const d = await run(async () => {
    // Every choice is put on <html> or <body>, as an attribute or a value in its style; the icons' look in its own.
    // The lines' fade and glow are in the sheets' own rules: seen on a card.
    const page = () => getComputedStyle(document.getElementById('line-look')).boxShadow + ['hos-icon-looks', 'hos-icon-filters'].map((id) => (document.getElementById(id) || {}).innerHTML || '').join('') + [...document.documentElement.attributes, ...document.body.attributes].map((a) => a.name + '=' + a.value.split(';').map((s) => s.trim()).filter(Boolean).sort().join(';')).sort().join('|');
    const kept = () => JSON.parse(localStorage.getItem('humanity_settings') || '{}');
    const set = (e, v) => { if (e.type === 'checkbox') e.checked = v; else e.value = v; for (const type of ['input', 'change']) e.dispatchEvent(new Event(type, { bubbles: true })); };
    // What a value is seen on, which picking it would start: put there first, so one choice is looked at a time.
    const ON = { text_border_color: 'text_border', text_shadow_color: 'text_shadow_blur', line_fade: 'line_width', line_glow_color: 'line_glow', icon_color: 'icon_one_color', icon_border_fade: 'icon_border', icon_border_color: 'icon_border', icon_glow_color: 'icon_glow', icon_shadow_color: 'icon_shadow_blur', icon_hover_color: 'icon_hover_colored', icon_chosen_color: 'icon_chosen_colored', color_hover_glow_color: 'size_hover_glow' };
    const out = [];
    for (const e of document.querySelectorAll('[data-look]')) {
      const key = e.dataset.look, was = e.type === 'checkbox' ? e.checked : e.value;
      if (key === 'ground_tint' && e.type === 'color') continue; // unseen until it is picked: below
      // What lies behind the pages is drawn once its file is read.
      const drawn = () => new Promise((r) => setTimeout(r, key.startsWith('ground_') ? 60 : 0));
      const on = document.getElementById('look-' + ON[e.dataset.look]);
      const first = on && (on.type === 'checkbox' ? on.checked : on.value);
      if (on) set(on, on.type === 'checkbox' ? true : 3);
      await drawn(); // the boxes over the pattern are see-through again a moment after each change (ground.js put)
      // As it stands, not on its way there from the choice before: the same over two frames.
      const frame = () => new Promise((r) => requestAnimationFrame(() => setTimeout(r)));
      let before = page();
      for (let same = 0; same < 2; ) { await frame(); const now = page(); same = now === before ? same + 1 : 0; before = now; }
      const other = e.type === 'checkbox' ? !was : e.type === 'color' ? '#44cc66' : e.type === 'range' ? (was === e.max ? e.min : e.max) : e.type === 'text' ? 'Another Font' : [...e.options].map((o) => o.value).find((v) => v !== was);
      set(e, other);
      await drawn();
      const as = key.startsWith('color_') ? key.replace('color_', 'color_dark_') : key;
      const there = page() !== before, held = as in kept(), said = (e.parentNode.querySelector('.setting-value') || {}).textContent;
      set(e, was);
      await drawn();
      // The top bar's own height is measured again on the next frame drawn (--hos-nav-h, shared/shell.js), which a busy
      // machine draws late: main's check was red on it, 2026-12-24, "size_nav_primary_height: ... the page is as it was".
      for (let i = 0; i < 6000 && page() !== before; i++) await new Promise((r) => setTimeout(r, 20));
      const back = page() === before;
      if (on) set(on, first);
      out.push({ key, there, held, said, dropped: !(as in kept()), back });
    }
    return out;
  });
  assert.ok(d.length > 150, d.length + ' choices');
  for (const c of d) {
    assert.ok(c.there, c.key + ': the page changes at once');
    assert.ok(c.held, c.key + ': it is kept');
    assert.ok(c.dropped && c.back, c.key + ": the website's own is not kept as a choice, and the page is as it was");
    if (c.said !== undefined) assert.match(c.said, /\d|#/, c.key + ': says what it is: ' + c.said);
  }
  // BUG-711: a chosen text size was gone at the next page, set back by a second script.
  await run(() => { for (const [id, v] of [['look-color_accent', '#44cc66'], ['look-sizePercent', 140]]) { const e = document.getElementById(id); e.value = v; e.dispatchEvent(new Event('input', { bubbles: true })); } });
  await run.goTo('/tasks');
  assert.deepEqual(await run(() => { const s = getComputedStyle(document.documentElement); return [s.getPropertyValue('--accent').trim(), s.fontSize]; }), ['#44cc66', '22.4px'], 'it holds on another page');
});

// The operator, 2026-12-22: "Maybe someone wants a hard black 3px border around sharp white icons. Maybe
// someone else wants a 9px border that smoothly fades in transparency to nothingness."
test('his two icons: a hard black 3 px border round sharp white lines, and 9 px that fade to nothing', { skip }, async () => {
  const run = await open('/theme#icons');
  // One straight line of the menu icon, drawn 48 px wide into pixels by the browser itself: what is across it.
  const across = (name) => run(async (name) => {
    const until = async (is) => { for (let i = 0; i < 2400 && !is(); i++) await new Promise((r) => setTimeout(r, 50)); };
    const button = () => [...document.querySelectorAll('#ready-icons button')].find((b) => b.textContent === name);
    await until(button);
    button().click();
    const icon = document.body.appendChild(document.createElement('div'));
    icon.innerHTML = window.hosIcon('menu', 48);
    const svg = icon.firstChild, css = getComputedStyle(svg), g = getComputedStyle(svg.firstChild);
    const said = { color: css.color, ends: g.strokeLinecap, corners: g.strokeLinejoin, pressed: button().getAttribute('aria-pressed') };
    const filter = document.querySelector(css.filter.match(/#[\w-]+/)[0]).outerHTML;
    svg.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
    const page = '<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96">' + filter + '<g filter="url(#hos-icon-look)" style="color:' + css.color + '"><rect x="24" y="24" width="48" height="48" fill="none"/><path d="M10 48.5h76" stroke="currentColor" stroke-width="3" fill="none"/></g></svg>';
    icon.remove();
    const picture = new Image();
    picture.src = 'data:image/svg+xml,' + encodeURIComponent(page);
    await picture.decode();
    const canvas = document.createElement('canvas'), c = canvas.getContext('2d');
    canvas.width = canvas.height = 96;
    c.drawImage(picture, 0, 0);
    // From the line's middle outward, one pixel at a time: two of the line, then what is round it.
    return { ...said, out: Array.from({ length: 16 }, (_, i) => [...c.getImageData(48, 48 + i, 1, 1).data]) };
  }, name);
  const hard = await across('Hard border');
  assert.deepEqual([hard.color, hard.ends, hard.corners, hard.pressed], ['rgb(255, 255, 255)', 'square', 'miter', 'true'], 'white and sharp');
  assert.deepEqual(hard.out.slice(0, 2).map((p) => p.join()), Array(2).fill('255,255,255,255'), 'the line is white');
  assert.deepEqual(hard.out.slice(2, 5).map((p) => p.join()), Array(3).fill('0,0,0,255'), 'then three pixels of solid black');
  assert.ok(hard.out.slice(5).every((p) => p[3] === 0), 'and nothing after: ' + JSON.stringify(hard.out));
  const soft = await across('Soft border');
  const seen = soft.out.slice(2).map((p) => p[3]);
  assert.ok(seen.every((a, i) => !i || a <= seen[i - 1]), 'it only ever fades: ' + seen);
  assert.ok(seen[0] > 200 && seen[4] > 60 && seen[4] < 200 && seen[10] < 12, 'from the line to nothing at 9 pixels: ' + seen);
  assert.ok(Math.max(...seen.slice(1).map((a, i) => seen[i] - a)) < 60, 'smoothly: ' + seen);
  await run.goTo('/tasks');
  assert.match(await run(() => getComputedStyle(document.querySelector('.hos-icon')).filter), /hos-icon-look/, 'and on every page');
});

test('one icon may have a look of its own, a colour picked starts what it is for, and what cannot be seen is said', { skip }, async () => {
  const run = await open('/theme#icons', { stored: { icon_border: 99, icon_one_color: true, icon_color: 'url(//x)', icon_line: 'thick', icon_looks_own: { 'no-such"]{}': { line: 6 }, bell: { line: 5, border: 3, border_color: '#00ff00;}' } } } });
  const d = await run(async () => {
    const out = {}, css = (name) => { const s = getComputedStyle(document.querySelector('#icon-list [data-icon="' + name + '"]')); return [s.getPropertyValue('--icon-weight') || '3', s.filter]; };
    const looks = () => document.getElementById('hos-icon-looks').textContent + document.getElementById('hos-icon-filters').innerHTML;
    const set = (id, v) => { const e = document.getElementById(id); if (e.type === 'checkbox') e.checked = v; else e.value = v; for (const type of ['input', 'change']) e.dispatchEvent(new Event(type, { bubbles: true })); };
    out.odd = looks(); out.bell = css('bell'); out.home = css('home');
    document.querySelector('[data-start-part="icons"]').click();
    out.plain = [css('bell'), css('home')];
    const tile = (name) => [...document.querySelectorAll('.theme-icon')].find((b) => b.textContent === name);
    const button = (words) => [...document.querySelectorAll('#icon-one button')].find((b) => b.textContent === words);
    tile('home').click();
    button('Give it a look of its own').click();
    set('look-icon_line', 6);
    set('look-icon_glow_color', '#44cc66');
    out.title = document.getElementById('icon-look-title').textContent;
    out.own = [css('home'), css('bell')];
    tile('home').click(); // closed: the rows are every icon's again
    out.all = document.getElementById('look-icon_line').value;
    tile('home').click();
    out.again = document.getElementById('look-icon_line').value;
    button('Same look as the others').click();
    out.dropped = [css('home'), localStorage.getItem('humanity_settings')];
    tile('home').click();
    set('look-icon_color', '#050505');
    out.dark = !document.getElementById('theme-hard-icons').hidden;
    out.lit = document.getElementById('look-icon_one_color').checked;
    set('look-icon_border_color', '#ffffff');
    out.framed = document.getElementById('theme-hard-icons').hidden;
    tile('bell').click();
    button('Give it a look of its own').click();
    document.getElementById('theme-start').click();
    out.start = [css('bell'), localStorage.getItem('humanity_settings')];
    return out;
  });
  assert.doesNotMatch(d.odd, /url\(\/\/x|no-such|00ff00;/, 'nothing kept reaches the page but a number, a colour or a name it knows');
  assert.deepEqual([d.bell[0], d.home[0]], ['5', '3'], 'the odd values are the usual ones, the readable ones are kept');
  assert.deepEqual(d.plain, [['3', 'none'], ['3', 'none']], 'the part\'s way back forgets the icons\' own looks too');
  assert.equal(d.title, 'How home looks, on its own');
  assert.equal(d.own[0][0], '6');
  assert.match(d.own[0][1], /hos-icon-look-home/, 'a glow colour picked with no glow starts one');
  assert.deepEqual(d.own[1], ['3', 'none'], 'the others are as they were');
  assert.deepEqual([d.all, d.again], ['3', '6'], 'the rows are its own while it is open');
  assert.deepEqual(d.dropped, [['3', 'none'], '{}'], 'and nothing is left of it');
  assert.deepEqual([d.dark, d.lit, d.framed], [true, true, true], 'a colour hard to see is said, and a border that shows is enough');
  assert.deepEqual(d.start, [['3', 'none'], '{}'], 'and so does Back to the start');
});

test('a line of the site is the theme\'s one line, and the looks are the app\'s', () => {
  const alone = [];
  (function walk(dir) {
    for (const e of fs.readdirSync(path.join(WEB, dir), { withFileTypes: true })) {
      const at = dir + e.name;
      if (e.isDirectory()) { if (!/^(vendor|fonts)$/.test(e.name)) walk(at + '/'); } else if (/\.(html|js|css)$/.test(e.name) && /1px (solid|dashed|dotted) var\(--(border|text-muted|accent|danger|warning|success|info|alert)\)/.test(fs.readFileSync(path.join(WEB, at), 'utf8'))) alone.push(at);
    }
  })('');
  assert.deepEqual(alone, [], 'use var(--line), or var(--line-edge) var(--line-style) <colour> (shared/theme.css)');
  // The values and their ranges, read from the app's own code and theme.
  const kept = {};
  const settings = read(WEB, 'shared', 'settings.js'), body = settings.slice(settings.indexOf('const LOOKS = {'), settings.indexOf('/** The look the person chose'));
  new Function('out', body + '; out.LOOKS = LOOKS;')(kept);
  const theme = read(ROOT, 'data', 'gui', 'theme.ron');
  const ground = /impl Default for GroundLook \{[\s\S]*?GroundLook \{ ([^}]+) \}/.exec(read(ROOT, 'src', 'gui', 'theme', 'ground_look.rs'))[1];
  const hex8 = (v) => '#' + v.split(',').map((n) => Math.round(Number(n) * 255).toString(16).padStart(2, '0')).join('');
  const starts = Object.fromEntries([...ground.matchAll(/(\w+): (?:\(([^)]*)\)|String::new\(\)|([\d.]+))/g)].map(([, name, color, n]) => [name, color ? hex8(color).replace(/ff$/, '') : n ? Number(n) : '']));
  assert.deepEqual(kept.LOOKS.ground.standard, starts, 'the ground: what it starts as');
  const RANGE = { SIZE: ['size'], STRENGTH: ['strength'], BOXES: ['boxes'], WEIGHT: ['weight'], LETTERS: ['letters'], LINES: ['lines'], BORDER: ['border'], SHADOW: ['shadow_x', 'shadow_y'], BLUR: ['shadow_blur'], WIDTH: ['width'], SHARE: ['fade'], GLOW: ['glow'] };
  for (const [kind, block, file] of [['text', 'text', 'text_look'], ['line', 'lines', 'line_look'], ['ground', 'ground', 'ground_look']]) {
    const hex = (v) => hex8(v.slice(1, -1)).replace(/ff$/, '');
    const ours = {};
    for (const [, name, v] of new RegExp('^    ' + block + ': \\(\\n([\\s\\S]*?)^    \\),', 'm').exec(theme)[1].matchAll(/(\w+): (\([^)]*\)|"[^"]*"|[\w.]+),/g)) ours[name] = v[0] === '(' ? hex(v) : v[0] === '"' ? v.slice(1, -1) : isNaN(v) ? v : Number(v);
    // The app names our galaxy by its file; here it is the website's own sky, there without being chosen (shell.js), so no file is named.
    if (kind === 'ground') { assert.equal(ours.file, 'galaxy.jpg', "the app's own sky"); Object.assign(ours, { file: '', strength: starts.strength }); }
    assert.deepEqual(kept.LOOKS[kind].standard, ours, kind + ': what it starts as');
    const ranges = {};
    for (const [, name, low, high] of read(ROOT, 'src', 'gui', 'theme', file + '.rs').matchAll(/pub const (\w+): RangeInclusive<f32> = ([-\d.]+)\.\.=([\d.]+);/g)) for (const v of RANGE[name]) ranges[v] = [Number(low), Number(high)];
    assert.deepEqual(kept.LOOKS[kind].ranges, ranges, kind + ': how far it goes');
  }
});

test('the lines take a thickness, dashes, a fade and a glow on every page, and no control is lost', { skip }, async () => {
  const run = await open('/theme#lines');
  const look = (values) => run((values) => {
    window.hosSettings.changeAll(Object.fromEntries(Object.entries(values).map(([k, v]) => [k, v === null ? undefined : v])));
    const box = (sel) => { const e = typeof sel === 'string' ? document.querySelector(sel) : sel, s = getComputedStyle(e); return { width: s.borderTopWidth, style: s.borderTopStyle, shadow: s.boxShadow, outline: s.outlineStyle + ' ' + s.outlineWidth }; };
    const second = document.querySelector('.theme-box .hos-button.secondary');
    const out = { card: box('#line-look'), button: box(second), between: box('.theme-box hr'), start: box('#theme-start') };
    second.focus({ focusVisible: true });
    out.focused = box(second).outline;
    second.blur();
    return out;
  }, values);
  const plain = await look({});
  assert.deepEqual([plain.card.width, plain.card.style, plain.card.shadow, plain.between.width], ['1px', 'solid', 'none', '1px']);
  const dashed = await look({ line_width: 3, line_pattern: 'dashed' });
  assert.deepEqual([dashed.card.width, dashed.card.style, dashed.between.width, dashed.between.style], ['3px', 'dashed', '3px', 'dashed']);
  assert.equal(dashed.button.outline, 'dashed 3px', "a button's edge too");
  assert.match(dashed.focused, /^solid/, 'and the ring round what the keyboard is on is still there');
  const none = await look({ line_width: 0, line_pattern: null });
  assert.equal(none.card.width, '0px');
  assert.match(none.button.shadow, /0px 0px 0px 1px inset/, 'a thickness of 0 leaves a button its edge');
  const glow = await look({ line_width: null, line_glow: 8, line_glow_color: '#4aa8ff' });
  assert.match(glow.card.shadow, /^rgb\(74, 168, 255\) 0px 0px 8px 0px$/);
  assert.ok(/74, 168, 255/.test(glow.button.shadow) && /inset/.test(glow.button.shadow), 'the edge and the glow: ' + glow.button.shadow);
  const soft = await look({ line_glow: null, line_glow_color: null, line_width: 6, line_fade: 1 });
  assert.equal(soft.card.width, '0px');
  assert.match(soft.card.shadow, /0px 0px 6px 3px inset$/);
  const others = await run(() => ['.theme-group', '.hos-button.primary', '.s-nav.active', '.hos-slider', '.theme-accent'].map((sel) => sel + ' ' + getComputedStyle(document.querySelector(sel)).boxShadow));
  assert.deepEqual(others.filter((s) => /6px 3px inset/.test(s)), [], 'what has no line of the theme gets none'); // seen red 2026-12-23: a white band round each
  for (const [name, now] of Object.entries({ dashed, none, glow, soft })) assert.deepEqual(now.start, plain.start, name + ': Back to the start is drawn as ever');
  await run.goTo('/tasks');
  const there = await run(() => [...document.querySelectorAll('.hos-card, .hos-popup, [class*="card"]')].map((e) => getComputedStyle(e).boxShadow).filter((s) => /6px 3px inset/.test(s)).length);
  assert.ok(there > 0, 'and on another page');
  await run.goTo('/theme#lines');
  assert.deepEqual(await look({ line_width: null, line_fade: null }), plain, 'and nothing of it is left after');
});

test('the words take a font, room, a border and a shadow on every page, and Reading Comfort is that same room', { skip }, async () => {
  const run = await open('/theme#text');
  const words = () => run(() => {
    const css = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return { font: s.fontFamily.split(',')[0].replace(/"/g, ''), weight: s.fontWeight, size: parseFloat(s.fontSize), letters: parseFloat(s.letterSpacing) || 0, words: parseFloat(s.wordSpacing) || 0, line: parseFloat(s.lineHeight), shadow: s.textShadow, border: s.webkitTextStrokeWidth }; };
    return { said: css('#text-sample p'), title: css('#text-sample h1'), button: css('#text-sample button'), code: css('#text-sample code'), start: css('#theme-start') };
  });
  const plain = await words();
  assert.deepEqual([plain.said.font, plain.said.weight, plain.said.letters, plain.said.shadow, plain.said.border], ['Noto Sans', '400', 0, 'none', '0px']);
  await run(() => window.hosSettings.changeAll({ text_font: 'No Such Font "}', text_weight: 700, text_letters: 0.1, text_lines: 0.5, text_border: 1, text_border_color: '#112233', text_shadow_y: 2, text_shadow_color: '#445566' }));
  const on = await words(), near = (a, b) => Math.abs(a - b) < 0.05;
  for (const [name, w] of [['a text', on.said], ['a title', on.title], ['a button', on.button]]) {
    assert.equal(w.font, 'No Such Font', name + ': the font, and nothing of it that ends the rule');
    assert.ok(near(w.letters, w.size * 0.1) && near(w.words, w.size * 0.1333), name + ': word spacing rises with the letters\': ' + JSON.stringify(w));
    assert.deepEqual([w.weight, w.border, w.shadow], ['700', '2px', 'rgb(68, 85, 102) 0px 2px 0px'], name);
  }
  assert.ok(near(on.said.line, on.said.size * 1.6 * 1.5), 'lines half as far again apart: ' + on.said.line);
  assert.equal(on.code.words, 0, 'codes keep lining up');
  // Seen 2026-12-23: the black words on the orange buttons were lost in a black border.
  const seen = await run(() => ['#text-sample p', '#text-sample .hos-button.primary'].map((sel) => {
    const e = document.querySelector(sel), had = e.style.color, at = (color) => { e.style.color = color; const m = /\/\s*([\d.]+)\)|rgba\([^)]*,\s*([\d.]+)\)/.exec(getComputedStyle(e).webkitTextStrokeColor); e.style.color = had; return m ? Number(m[1] || m[2]) : 1; };
    return [at(had), at('#1a2b3c'), at('#ffffff')];
  }));
  assert.deepEqual(seen, [[1, 0, 1], [0, 0, 1]], 'a border of the words\' own colour is left off');
  const { size, ...start } = on.start, { size: was, ...before } = plain.start;
  assert.deepEqual(start, before, 'Back to the start is drawn as ever');
  assert.equal(await run(() => document.getElementById('font-not-here').hidden), true, 'not looked at again by itself');
  await run(() => { const e = document.getElementById('look-text_font'); e.value = 'No Such Font'; e.dispatchEvent(new Event('change', { bubbles: true })); });
  assert.match(await run(() => { const p = document.getElementById('font-not-here'); return p.hidden ? '' : p.textContent; }), /No Such Font/, 'a font this device lacks is said');
  assert.ok(await run(() => document.getElementById('fonts-here').options.length) > 0, 'and the ones it has are in the list');
  await run.goTo('/settings');
  const comfort = () => run(() => { const e = document.getElementById('reading-comfort'), s = getComputedStyle(document.querySelector('.setting-label span')); return [e.checked, parseFloat(s.letterSpacing) / parseFloat(s.fontSize) || 0]; });
  assert.equal((await comfort())[0], false, '0.1 is short of what the switch asks for');
  await run(() => document.getElementById('reading-comfort').click());
  const opened = await comfort();
  assert.ok(opened[0] && near(opened[1], 0.12), JSON.stringify(opened));
  await run.goTo('/theme#text');
  assert.deepEqual(await run(() => ['letters', 'lines'].map((k) => document.getElementById('look-text_' + k).value)), ['12', '50'], 'the Theme page shows the same, and more room of a person\'s own is kept');
  await run.goTo('/settings');
  await run(() => document.getElementById('reading-comfort').click());
  assert.deepEqual(await comfort(), [false, 0], 'off, the page is as it comes');
});

// BUG-712: the first visit kept "no" as the person's choice, so the device's own was never followed.
test('a device set to reduce motion is followed until the person chooses, and again after Back to the start', { skip }, async () => {
  const run = await open('/theme#movement', { still: true });
  const read = () => [document.documentElement.hasAttribute('data-reduced-motion'), document.getElementById('look-reduce-motion').checked];
  assert.deepEqual(await run(read), [true, true], 'as the device says');
  assert.deepEqual(await run(() => { document.getElementById('look-reduce-motion').click(); return document.documentElement.hasAttribute('data-reduced-motion'); }), false, 'the person says otherwise');
  await run.goTo('/tasks');
  assert.equal(await run(() => document.documentElement.hasAttribute('data-reduced-motion')), false, 'and that holds on another page');
  await run.goTo('/theme#movement');
  assert.deepEqual(await run(read), [false, false], 'and back here');
  await run(() => document.getElementById('theme-start').click());
  assert.deepEqual(await run(read), [true, true], 'Back to the start: the device again');
});

test('each way back goes as far as it says, and colours too close to the page are said', { skip }, async () => {
  const run = await open('/theme#colors', { stored: { color_dark_accent: '#4488ff', color_light_danger: '#aa0000', soundEnabled: false } });
  const d = await run(() => {
    const kept = () => JSON.parse(localStorage.getItem('humanity_settings') || '{}'), out = {};
    const set = (id, v) => { const e = document.getElementById(id); e.value = v; e.dispatchEvent(new Event(e.type === 'select-one' ? 'change' : 'input', { bubbles: true })); };
    const hard = document.getElementById('theme-hard');
    out.fine = hard.hidden;
    set('look-color_accent', '#020202'); out.hard = !hard.hidden;
    set('look-size_border_radius', 12); out.both = kept();
    document.getElementById('theme-undo').click(); out.undone = kept();
    set('look-size_border_radius', 12);
    document.querySelector('[data-start-part="colors"]').click(); out.part = kept();
    set('look-color_accent', '#44cc66');
    document.getElementById('theme-start').click(); out.start = kept();
    return out;
  });
  assert.deepEqual([d.fine, d.hard], [true, true], 'the warning shows only when a chosen colour is hard to see');
  assert.deepEqual(d.both, { color_dark_accent: '#020202', color_dark_accent_hover: '#353535', color_light_danger: '#aa0000', soundEnabled: false, size_border_radius: 12 }, 'an accent brings the shade that goes with it');
  assert.deepEqual(d.undone, { color_dark_accent: '#4488ff', color_light_danger: '#aa0000', soundEnabled: false }, 'Undo: as the page was opened');
  assert.deepEqual(d.part, { soundEnabled: false, size_border_radius: 12 }, "a part's button leaves the other parts, and takes the colours of light pages back too");
  assert.deepEqual(d.start, { soundEnabled: false }, 'Back to the start leaves what is not a look');
});

test('what is pointed at glows, a press is shaded, one that is off is faint, and their icons answer', { skip }, async () => {
  const run = await open('/theme#controls');
  const PLAIN = '#theme-pointed .hos-button.secondary:not(.as-pointed, .as-pressed, :disabled)';
  const look = (sel) => run((sel) => { const c = getComputedStyle(document.querySelector(sel)); return { glow: /rgb\(34, 230, 255\) 0px 0px 10px/.test(c.boxShadow), shade: /inset/.test(c.boxShadow) && /rgba\(0, 0, 0, 0\.2\d+\)/.test(c.boxShadow), outline: c.outlineWidth, opacity: c.opacity, ground: c.backgroundColor, shadow: c.boxShadow }; }, sel);
  const rest = await look(PLAIN);
  assert.deepEqual([rest.glow, rest.shade, (await look('.as-pointed')).glow], [false, false, false], 'the website comes with no glow');
  assert.equal((await look('.as-pressed')).shade, true, 'and with a shade on what is held down');
  assert.equal((await look('#theme-pointed :disabled')).opacity, '0.5');
  await run(() => window.hosSettings.changeAll({ size_hover_glow: 10, color_dark_hover_glow_color: '#22e6ff', size_off_solid: 0.3, size_button_fill: 0 }));
  assert.deepEqual([(await look('.as-pointed')).glow, (await look('.as-pressed')).glow, (await look('#theme-pointed :disabled')).opacity], [true, true, '0.3']);
  assert.match((await look(PLAIN)).ground, /\/ 0\)$|, 0\)$/, 'a plain button without its fill');
  const at = async (sel) => { const l = await look(sel); return [l.glow, l.shade, l.outline]; };
  for (const sel of [PLAIN, '#theme-parts .s-nav']) {
    assert.deepEqual((await at(sel)).slice(0, 2), [false, false], sel + ' at rest');
    await run.pointer(sel);
    assert.deepEqual(await at(sel), [true, false, '2px'], sel + ' pointed at');
    await run.pointer(sel, 'mousePressed');
    assert.deepEqual(await at(sel), [true, true, '2px'], sel + ' held down');
    await run.pointer(sel, 'mouseReleased');
    await run.pointer('#theme-pointed :disabled');
    assert.deepEqual((await at('#theme-pointed :disabled')).slice(0, 2), [false, false], 'one that is off does not answer');
  }
  // Back to the start is drawn as the website comes, whatever is chosen.
  await run.pointer('#theme-start');
  assert.equal((await look('#theme-start')).glow, false);
  // An icon answers with its button, and the chosen one keeps its colour under the pointer.
  await run.goTo('/theme#icons');
  await run(() => window.hosSettings.changeAll({ icon_hover_size: 1.5, icon_hover_colored: true, icon_hover_color: '#ff0000', icon_chosen_colored: true, icon_chosen_color: '#0000ff' }));
  const icon = (n) => run((n) => { const c = getComputedStyle(document.querySelector('.theme-icon:nth-child(' + n + ') svg')); return [c.color, c.scale]; }, n);
  const asIs = await icon(1);
  await run.pointer('.theme-icon:nth-child(1)');
  assert.deepEqual([await icon(1), await icon(2)], [['rgb(255, 0, 0)', '1.5'], asIs], 'the one pointed at alone');
  await run(() => document.querySelector('.theme-icon:nth-child(1)').click());
  await run.pointer('.theme-icon:nth-child(2)');
  assert.equal((await icon(1))[0], 'rgb(0, 0, 255)', 'the chosen one');
  await run.pointer('.theme-icon:nth-child(1)');
  assert.equal((await icon(1))[0], 'rgb(0, 0, 255)', 'also while it is pointed at');
});

test('a pattern or a picture lies behind every page and not behind a window, and nothing is left of it after', { skip }, async () => {
  const run = await open('/theme#panels');
  // A sheet that comes late, with a panel, a box, a window over the page and a box in it.
  // After another page is opened, `comes` is what its ground turns into once the picture is read: a busy computer may need seconds.
  const page = (at, comes) => run(async (at, comes) => {
    const tile = () => document.querySelector('[data-ground-file="' + at + '"]');
    for (let i = 0; at && i < 2400 && !tile(); i++) await new Promise((r) => setTimeout(r, 50));
    if (at) tile().click();
    if (!document.getElementById('late')) {
      const style = Object.assign(document.createElement('style'), { id: 'late', textContent: '.a-panel { background: var(--bg-panel); } .a-tint { background-color: color-mix(in srgb-linear, var(--accent) 5%, var(--bg-panel)); } .a-window { z-index: var(--z-popup); background: var(--bg-panel); }' });
      document.head.appendChild(style);
      document.body.insertAdjacentHTML('beforeend', '<div class="a-panel"><div class="a-box hos-card"></div></div><div class="a-tint"></div><div class="a-window"><div class="hos-card"></div></div><div role="dialog"><div class="a-panel"></div></div>');
    }
    await new Promise((r) => setTimeout(r, 400));
    const css = (sel, pseudo) => getComputedStyle(document.querySelector(sel), pseudo);
    const has = (sel, pseudo) => { const i = css(sel, pseudo).backgroundImage; return /url\("data:image\/svg/.test(i) ? 'pattern' : /url\("blob:/.test(i) ? 'picture' : 'plain'; };
    for (let i = 0; comes && i < 2400 && has('html', '::before') !== comes; i++) await new Promise((r) => setTimeout(r, 50));
    const solid = (sel) => { const m = /(?:\/|rgba\(\d+, \d+, \d+,)\s*([\d.]+)\)/.exec(css(sel).backgroundColor); return m ? Number(m[1]) : 1; };
    return { page: has('html', '::before'), panel: has('.a-panel'), tinted: has('.a-tint'), held: css('.a-panel').backgroundAttachment, window: has('.a-window'), dialog: has('[role="dialog"] .a-panel'), box: solid('.a-box'), windowBox: solid('.a-window .hos-card'), sky: css('#hos-space-bg').display, colour: css('.a-panel').backgroundColor };
  }, at, comes);
  const everything = () => run(() => [...document.querySelectorAll('body, body *')].filter((e) => !e.closest('.theme-ground') && !e.getAnimations().length).map((e) => { const s = getComputedStyle(e); return [s.backgroundImage, s.backgroundColor, s.boxShadow].join(); }).filter((s, i, all) => all.indexOf(s) === i).sort());
  const plain = await page(), was = await everything();
  assert.deepEqual([plain.page, plain.panel, plain.tinted], ['plain', 'plain', 'plain']);
  const on = await page('hexagons.svg', 'pattern');
  assert.deepEqual([on.page, on.panel, on.tinted, on.window, on.dialog, on.sky], ['pattern', 'pattern', 'pattern', 'plain', 'plain', 'none']);
  assert.match(on.held, /fixed, fixed, fixed/, 'held to the window, so it is one piece');
  assert.equal(on.colour, plain.colour, "over the panel's own colour");
  await run(() => window.hosSettings.changeAll({ ground_boxes: 0.5, ground_tint: '#ff000040', line_glow: 4 }));
  const both = await page('galaxy.jpg', 'picture');
  assert.deepEqual([both.page, both.panel, both.window, both.box, both.windowBox], ['picture', 'picture', 'plain', 0.5, 1], 'a box is see-through and a window\'s is not');
  assert.equal(await run(() => window.hosSettings.load().ground_strength), 0.5, 'a picture starts stronger than a pattern');
  for (const at of ['/tasks', '/library', '/settings']) {
    await run.goTo(at);
    const there = await page(null, 'picture');
    assert.deepEqual([there.page, there.panel, there.window, there.box], ['picture', 'picture', 'plain', 0.5], at);
  }
  // High contrast is a palette of its own, on a plain page.
  await run(() => window.a11y.setHighContrast(true));
  await run.goTo('/tasks');
  assert.deepEqual([(await page()).page, (await page()).box], ['plain', 1]);
  await run(() => window.a11y.setHighContrast(false));
  await run.goTo('/theme#panels');
  await page('own');
  await run(() => window.hosSettings.changeAll({ ground_boxes: undefined, ground_tint: undefined, line_glow: undefined, ground_strength: undefined }));
  assert.deepEqual(await page(), plain);
  const left = await everything();
  assert.deepEqual([left.filter((s) => !was.includes(s)), was.filter((s) => !left.includes(s))], [[], []], 'nothing is left of it');
  // Nothing: not even the website's own sky.
  assert.equal((await page('nothing')).sky, 'none');
  assert.deepEqual(await run(() => JSON.parse(localStorage.getItem('humanity_settings'))), { 'space-bg': false });
});

test("a person's own picture is kept here and removed by holding, and what cannot be read is said", { skip }, async () => {
  const run = await open('/theme#panels', { stored: { ground_file: '../../secrets.svg' } });
  const d = await run(async () => {
    const until = async (is) => { for (let i = 0; i < 2400 && !is(); i++) await new Promise((r) => setTimeout(r, 50)); return is(); };
    const tile = (file) => document.querySelector('[data-ground-file="' + file + '"]'), said = () => document.getElementById('ground-said').textContent, on = () => [...document.querySelectorAll('.theme-ground[aria-pressed="true"]')].map((b) => b.dataset.groundFile);
    const rows = () => [...document.querySelectorAll('#part-panels [data-look]')].filter((e) => !e.closest('[hidden]')).map((e) => e.dataset.look.slice(7));
    const out = {};
    await until(() => tile('waves.svg'));
    out.odd = [on(), rows()];
    // The button opens the browser's own list of files: here the answer is given to it.
    const make = document.createElement;
    const give = async (file) => {
      document.createElement = function (name) { const e = make.call(document, name); if (name === 'input') e.click = () => { const all = new DataTransfer(); all.items.add(file); e.files = all.files; e.dispatchEvent(new Event('change')); }; return e; };
      document.getElementById('ground-add').click();
      document.createElement = make;
    };
    await give(new File(['hello'], 'words.svg'));
    await until(said);
    out.no = [said(), on()];
    const canvas = Object.assign(make.call(document, 'canvas'), { width: 4, height: 4 });
    canvas.getContext('2d').fillRect(0, 0, 4, 4);
    await give(new File([await new Promise((r) => canvas.toBlob(r))], 'My cat at home.PNG'));
    await until(() => on()[0] === 'mine-1.png');
    out.mine = [on(), tile('mine-1.png').textContent, said(), rows(), localStorage.getItem('humanity_settings')];
    // A pale tint under pale words.
    const set = (id, v) => { const e = document.getElementById(id); e.value = v; e.dispatchEvent(new Event('input', { bubbles: true })); };
    set('look-ground_tint', '#ffffff');
    out.tint = JSON.parse(localStorage.getItem('humanity_settings')).ground_tint;
    set('look-ground_tint-solid', 70);
    out.hard = await until(() => !document.getElementById('ground-hard').hidden);
    document.querySelector('[data-start-part="panels"]').click();
    out.start = [on(), localStorage.getItem('humanity_settings')];
    tile('mine-1.png').click();
    const hold = document.getElementById('ground-remove');
    hold.dispatchEvent(new PointerEvent('pointerdown', { button: 0, pointerId: 1, bubbles: true }));
    await until(() => !tile('mine-1.png'));
    hold.dispatchEvent(new PointerEvent('pointerup', { button: 0, pointerId: 1, bubbles: true }));
    out.gone = [on(), await window.HosGround.mine(), hold.hidden, localStorage.getItem('humanity_settings').includes('mine')];
    window.hosSettings.change('ground_file', 'mine-1.png');
    window.dispatchEvent(new Event('hashchange'));
    document.getElementById('look-ground_boxes').dispatchEvent(new Event('input', { bubbles: true }));
    await until(said);
    out.missing = said();
    return out;
  });
  assert.deepEqual(d.odd, [['own'], ['tint', 'tint', 'boxes']], 'a name that leads out of the folder is none; what nothing is chosen for is not offered');
  assert.deepEqual(d.no[1], ['own']);
  assert.ok(d.no[0].length > 10, 'a file that is no picture is said: ' + d.no[0]);
  assert.deepEqual(d.mine[0], ['mine-1.png']);
  assert.match(d.mine[1], /1/);
  assert.equal(d.mine[2], '');
  assert.deepEqual(d.mine[3], ['strength', 'tint', 'tint', 'boxes'], 'a picture has no size and no colour of its own');
  assert.doesNotMatch(d.mine[4] + d.mine[1], /cat/, 'its own name is not kept: a theme that is sent names its file');
  assert.equal(d.tint, '#ffffff4d', 'a colour picked is there to be seen');
  assert.equal(d.hard, true);
  assert.deepEqual(d.start, [['own'], '{}']);
  assert.deepEqual(d.gone, [['own'], [], true, false]);
  assert.match(d.missing, /mine-1\.png/);
});

test('the sets for color-blind eyes are the app\'s, and the sample is what such eyes see', { skip }, async () => {
  // The same numbers as the app's (eyes.rs), row by row.
  const rust = read(ROOT, 'src', 'gui', 'theme', 'eyes.rs'), numbers = (s) => s.match(/-?\d+\.\d+/g).map(Number);
  for (const eyes of ['protan', 'deutan', 'tritan']) {
    const theirs = numbers(new RegExp('Eyes::' + eyes[0].toUpperCase() + eyes.slice(1) + ' => (\\[\\[.*)').exec(rust)[1]);
    const ours = new RegExp('id="eyes-' + eyes + '" color-interpolation-filters="linearRGB"><feColorMatrix type="matrix" values="([^"]+)"').exec(HTML)[1].trim().split(/\s+/).map(Number);
    assert.deepEqual([0, 1, 2, 5, 6, 7, 10, 11, 12].map((i) => ours[i]), theirs, eyes);
  }
  const set = JSON.parse(read(ROOT, 'data', 'gui', 'looks', 'charts.json')).sets.find((s) => s.id === 'red_green');
  const run = await open('/theme#charts');
  const d = await run(() => {
    const press = (at, n) => document.querySelectorAll(at + ' button')[n].click(), on = (at) => [...document.querySelectorAll(at + ' button')].findIndex((b) => b.getAttribute('aria-pressed') === 'true');
    const css = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim(), out = {};
    out.first = [on('#color-sets'), on('#seen-by'), css('--success')];
    press('#color-sets', 1); press('#seen-by', 2);
    out.on = [on('#color-sets'), on('#seen-by'), css('--success'), css('--danger'), css('--info')];
    out.filter = getComputedStyle(document.getElementById('eyes-sample')).filter;
    out.pages = getComputedStyle(document.documentElement).filter;
    press('#color-sets', 0); press('#seen-by', 0);
    out.off = [on('#color-sets'), localStorage.getItem('humanity_settings'), getComputedStyle(document.getElementById('eyes-sample')).filter];
    return out;
  });
  assert.deepEqual(d.first.slice(0, 2), [0, 0]);
  assert.deepEqual(d.on, [1, 2, set.dark.success, set.dark.danger, set.dark.info]);
  assert.match(d.filter, /#eyes-deutan/);
  assert.equal(d.pages, 'none', 'the sample alone: the page keeps its colours'); // BUG-722
  assert.deepEqual(d.off, [0, '{}', 'none']);
});

// The app's page has no band round a part and its list is in quiet words (widgets::section_nav); Settings, whose
// sheet this page shares, has both in each section's colour.
test('the page is as plain as the app\'s: quiet names, no coloured band', { skip }, async () => {
  const run = await open('/theme#text');
  const d = await run(() => {
    const of = (sel) => getComputedStyle(document.querySelector(sel)), as = (v) => { const e = document.createElement('i'); e.style.color = 'var(' + v + ')'; document.body.append(e); const c = getComputedStyle(e).color; e.remove(); return c; };
    const part = of('#part-text');
    return { name: of('#theme-parts .s-nav:not(.active)').color, quiet: as('--text-muted'), open: of('#theme-parts .s-nav.active').color, strong: as('--text-strong'), title: of('#part-text h1').color, text: as('--text'), band: [part.backgroundColor, part.borderTopWidth], moves: of('#theme-parts .s-nav.active').animationName };
  });
  assert.deepEqual([d.name, d.open, d.title], [d.quiet, d.strong, d.text]);
  assert.deepEqual(d.band, ['rgba(0, 0, 0, 0)', '0px']);
  assert.equal(d.moves, 'none');
});

// Seen red 2026-12-23: "15.79px", "0.54px", "199.63px", where the app says 16, 0.5 and 200.
test('a size is said as a person would say it', { skip }, async () => {
  const run = await open('/theme#controls');
  const said = await run(() => [...document.querySelectorAll('.setting-value')].map((e) => e.textContent).filter((s) => /px$/.test(s)));
  assert.ok(said.length > 20, said.length + ' sizes');
  assert.deepEqual(said.filter((s) => !/^-?(\d\.\d|\d+)px$/.test(s)), []);
});

test('each part has its address, A to Z, and a phone holds it', { skip }, async () => {
  for (const width of [1280, 412]) {
    for (const part of PARTS) {
      const run = await open('/theme#' + part, { width });
      const d = await run(() => ({
        open: [...document.querySelectorAll('.settings-section')].filter((s) => s.offsetWidth).map((s) => s.id),
        list: [...document.querySelectorAll('#theme-parts .s-nav')].map((b) => b.textContent),
        // The width asked for and not innerWidth: a phone's page grows to hold what runs past the screen.
        wide: [...document.querySelectorAll('#theme-app *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > window.screen.width + 1).map((e) => e.tagName + '.' + e.className),
      }));
      assert.deepEqual(d.open, ['part-' + part]);
      assert.deepEqual(d.list, d.list.slice().sort((a, b) => a.localeCompare(b)), 'A to Z');
      if (width === 412) assert.deepEqual(d.wide, [], part + ' runs past the screen');
    }
  }
});

// The operator, 2026-12-24: "Can we do something to soften the harsh black boxes under text?" Lowering the
// setting used to paint plain black over the sky, so there was nothing to show through.
// Seen red 2026-12-24 with settings.js as it was: "as the person set it".
test('over the website\'s own sky a box is as solid as "How solid boxes are" says, and what floats is solid', { skip }, async () => {
  const run = await open('/mission');
  const look = () => run(async () => {
    await new Promise((r) => setTimeout(r, 400));
    const solid = (e) => { const m = /(?:\/|rgba\(\d+, \d+, \d+,)\s*([\d.]+)\)/.exec(getComputedStyle(e).backgroundColor); return m ? Number(m[1]) : 1; };
    const made = (html) => { document.body.insertAdjacentHTML('beforeend', html); const e = document.body.lastElementChild, s = solid(e.querySelector('.hos-card') || e); e.remove(); return s; };
    const sky = document.getElementById('hos-space-bg');
    return { box: solid(document.querySelector('.hos-card.soft')), fades: getComputedStyle(document.querySelector('.hos-card.soft')).boxShadow !== 'none',
      window: made('<div class="hos-card solid"></div>'), dialog: made('<div role="dialog"><div class="hos-card"></div></div>'),
      sky: !!sky && getComputedStyle(sky).display !== 'none' && getComputedStyle(document.documentElement, '::before').content === 'none' };
  });
  assert.deepEqual(await look(), { box: 0.5, fades: true, window: 1, dialog: 1, sky: true }, 'as it comes');
  await run(() => window.hosSettings.changeAll({ ground_boxes: 0.8 }));
  assert.deepEqual(await look(), { box: 0.8, fades: true, window: 1, dialog: 1, sky: true }, 'as the person set it');
  await run(() => window.hosSettings.changeAll({ ground_boxes: undefined }));
  await run(() => document.documentElement.setAttribute('data-space-bg-off', ''));
  assert.equal((await look()).box, 1, 'solid where there is no sky behind it');
});
