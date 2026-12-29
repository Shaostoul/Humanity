// The website's four corners in their three shades (docs/design/navigation-redesign.md 13.26, the
// operator, 2026-12-22: "The corner triangle with the main icon is the brightest, then the date area is
// darker, then the vertical area is darker. That way it's not just black?"). The desktop's side:
// src/gui/theme/realm_shades_tests.rs and corners_tests.rs `each_corner_is_painted_in_its_shades`.
//
//  1. web/shared/theme.css holds each corner's three shades from data/gui/theme.ron, brightest first,
//     each darker than the one before, in the light theme as in the dark one; every ink on them reads:
//     words, and icons and names at rest, at 4.5 to 1 (WCAG's).
//  2. Whatever colours a person puts in theme.ron, the order holds and the inks read.
//  3. shell.js paints the triangle bright, the piece beside it (the clock, Download, the chat button) in
//     the corner's own colour, the word's section deep, and the column of icons a step darker than the word
//     (13.30, 2026-12-23: "Just different from the life button"), in the app as here; the open page's
//     button is filled in the corner's colour with a bright bar, so it is not told by colour alone.
//  4. Along the top bar they fade to the right (13.29, 2026-12-23: "We should have this fade with red like the
//     yellow of the top right corner"): the same steps in shell.js, theme-values.js and the app's
//     realm_shades.rs, each darker than the one before, and the arrows and the tabs' names read on them.
//
// Run: node --test scripts/tests/corner-shades-web.test.js

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const S = require(path.join(ROOT, 'web', 'shared', 'theme-values.js')).shades;
const GEN = require(path.join(ROOT, 'scripts', 'gen-theme-css.js'));
const { loadShell } = require('./wip-shell-harness.js');

const CORNERS = ['life', 'system', 'play', 'society'];
const WHITE = [255, 255, 255];
const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

/** Along the top bar for one to eight tabs: darker at each, an arrow and a name read wherever they stand. */
function fades(who, s) {
  const reads = (ink, ground, what) => assert.ok(S.contrast(ink, ground) >= 4.5, `${who}: ${what} is ${S.contrast(ink, ground).toFixed(2)} to 1 on ${ground}`);
  reads(s.onBack, s.back, 'Back');
  reads(s.onForward, s.forward, 'Forward');
  for (let n = 1; n <= 8; n++) {
    const tabs = Array.from({ length: n }, (_, k) => S.faded(s.middle, S.tab(k, n))), run = [s.middle, s.back, s.forward, ...tabs];
    for (let k = 1; k < run.length; k++) assert.ok(S.luminance(run[k - 1]) > S.luminance(run[k]), `${who}, ${n} tabs: step ${k} is darker: ${JSON.stringify(run)}`);
    for (const ground of tabs) { reads(s.onForward, ground, 'the open page\'s name'); reads(s.quietForward, ground, 'a name at rest'); }
  }
}

/** The darkening steps, and everything written on the three. */
function holds(who, s) {
  for (const [a, b, what] of [[s.bright, s.middle, 'the corner over the piece beside it'], [s.middle, s.deep, 'the piece beside it over the word']]) {
    assert.ok(S.luminance(a) > S.luminance(b), `${who}: ${what} is the brighter`);
    assert.ok(S.contrast(a, b) >= S.STEP, `${who}: ${what} is ${S.contrast(a, b).toFixed(2)} to 1`);
  }
  assert.ok(S.luminance(s.column) < S.luminance(s.deep) || S.luminance(s.deep) === 0, `${who}: the column of icons is darker than the word`);
  assert.ok(S.contrast(s.bright, s.column) >= 3, `${who}: the open page's bar stands out on the column`);
  fades(who, s);
  for (const [ink, ground, what] of [[s.onBright, s.bright, 'the main icon'], [s.on, s.middle, 'the piece beside it, and the open page\'s button'], [s.onDeep, s.deep, 'the word'], [s.quiet, s.deep, 'the word at rest'], [s.quietColumn, s.column, 'an icon at rest'], [s.onUnder, s.under, 'a button under the pointer']]) {
    assert.ok(S.contrast(ink, ground) >= 4.5, `${who}: ${what} is ${S.contrast(ink, ground).toFixed(2)} to 1`);
  }
}

test('theme.css holds each corner\'s three shades, in order, and what is written on them reads', () => {
  const css = fs.readFileSync(path.join(WEB, 'shared', 'theme.css'), 'utf8');
  const tokens = GEN.parseTheme(fs.readFileSync(GEN.RON_PATH, 'utf8'));
  const value = (name) => {
    // Written once, so a light page's corners are the dark one's.
    const all = [...css.matchAll(new RegExp(`\\n\\s*--${name}: (#[0-9a-f]{6});`, 'g'))];
    assert.strictEqual(all.length, 1, `--${name} is in theme.css, once`);
    return rgb(all[0][1]);
  };
  for (const r of CORNERS) {
    const s = { bright: value(`realm-${r}-bright`), middle: value(`realm-${r}`), deep: value(`realm-${r}-deep`), on: value(`realm-${r}-on`), onBright: value(`realm-${r}-on-bright`), onDeep: value(`realm-${r}-on-deep`), quiet: value(`realm-${r}-quiet`), under: value(`realm-${r}-under`), onUnder: value(`realm-${r}-on-under`), column: value(`realm-${r}-column`), quietColumn: value(`realm-${r}-quiet-column`),
      back: value(`realm-${r}-back`), onBack: value(`realm-${r}-on-back`), forward: value(`realm-${r}-forward`), onForward: value(`realm-${r}-on-forward`), quietForward: value(`realm-${r}-quiet-forward`) };
    holds(r, s);
    // The file's own colours, not moved, and the darkest still a colour.
    const ron = (k) => ['r', 'g', 'b'].map((c) => Math.round(tokens[k][c] * 255));
    assert.deepStrictEqual([s.bright, s.middle, s.deep], [ron(`realm_${r}_bright`), ron(`realm_${r}`), ron(`realm_${r}_deep`)], `${r}: theme.ron's own values`);
    assert.ok(S.contrast(s.deep, s.column) >= 1.3 && S.contrast(s.column, [0, 0, 0]) >= 1.3, `${r}: its icons stand off its word, and off a black page`);
    assert.ok(S.contrast(s.under, s.deep) >= 1.5 && S.contrast(s.middle, s.under) >= 1.5, `${r}: a button under the pointer is plainly lit, and below the open page's`);
    assert.ok(S.contrast(s.deep, [0, 0, 0]) >= 1.5, `${r}: its darkest shade is not black`);
  }
});

test('whatever a person picks, the order holds and the words read', () => {
  const RED = [187, 85, 102];
  const BLACK = [0, 0, 0];
  const picks = {
    'all one red': [RED, RED, RED, WHITE],
    'upside down': [[51, 13, 26], RED, [255, 170, 187], WHITE],
    'all black': [BLACK, BLACK, BLACK, WHITE],
    'all white': [WHITE, WHITE, WHITE, WHITE],
    'a grey ink': [[255, 170, 187], RED, [94, 43, 51], [128, 128, 128]],
    'a black ink': [[255, 170, 187], RED, [94, 43, 51], BLACK],
  };
  for (const [who, [bright, middle, deep, ink]] of Object.entries(picks)) {
    const s = S.inOrder({ bright, middle, deep });
    const [back, forward, column] = [S.faded(s.middle, S.BACK), S.faded(s.middle, S.FORWARD), S.faded(s.deep, S.COLUMN)];
    holds(who, { ...s, column, quietColumn: S.quietOn(column, ink), back, onBack: S.inkOn(back, ink), forward, onForward: S.inkOn(forward, ink), quietForward: S.quietOn(forward, ink), on: S.inkOn(s.middle, ink), onBright: S.inkOn(s.bright, ink), onDeep: S.inkOn(s.deep, ink), quiet: S.quietOn(s.deep, ink), under: S.under(s), onUnder: S.inkOn(S.under(s), ink) });
  }
});

test('each part of a corner is painted in its own shade', () => {
  const shell = loadShell({ icons: true, local: { humanity_settings: { nav_top_bar: 'Corners' } } });
  const realmOf = (e) => (e.style && (e.style.props ? e.style.props['--realm'] : e.style['--realm'])) || null;
  const made = (cls) => shell.appended.filter((e) => String(e.className || '').split(/\s+/).includes(cls));
  const at = { top_left: 'life', top_right: 'system', bottom_left: 'play', bottom_right: 'society' };
  for (const cls of ['hos-sec', 'hos-corner', 'hos-col']) {
    const all = made(cls);
    assert.strictEqual(all.length, 4, `four .${cls}`);
    for (const e of all) {
      const corner = e.attrs['data-corner'].replace('-', '_');
      assert.strictEqual(realmOf(e), `var(--realm-${at[corner]})`, `.${cls} at the ${corner} takes its corner's colours`);
    }
  }
  for (const [cls, realm] of [['hos-band-clock', 'life'], ['hos-band-back', 'life'], ['hos-band-forward', 'life'], ['hos-band-download', 'play'], ['hos-band-chat', 'society']]) {
    assert.strictEqual(realmOf(made(cls)[0]), `var(--realm-${realm})`, `.${cls} takes ${realm}'s colours`);
  }
  const css = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  const rule = (sel) => {
    const i = css.indexOf(`\n    ${sel} {`);
    assert.ok(i > 0, `a rule for ${sel}`);
    return css.slice(i, css.indexOf('}', i));
  };
  assert.match(rule('.hos-corner-tri'), /background: var\(--realm-bright\);/, 'the triangle, the brightest');
  assert.match(rule('.hos-corner-tri'), /color: var\(--realm-on-bright\);/, 'its icon in an ink that reads there');
  assert.match(rule('.hos-band-clock, .hos-band-download, .hos-band-chat'), /--hos-band: var\(--realm\); color: var\(--realm-on\);/, 'the piece beside it, the corner\'s own colour');
  assert.match(rule('.hos-band-back'), /--hos-band: var\(--realm-back\); color: var\(--realm-on-back\);/, 'Back a step darker than the clock');
  assert.match(rule('.hos-band-forward'), /--hos-band: var\(--realm-forward\); color: var\(--realm-on-forward\);/, 'Forward another');
  assert.match(rule('.hos-sec::before'), /background: var\(--realm-deep\);/, 'the word\'s ground, the deepest of the three');
  assert.match(rule('.hos-col::before'), /background: var\(--realm-column\);/, 'the icons\' ground, a step darker');
  // Under the question mark (13.33) the app's step again (realm_shades.rs `end`: COLUMN of the way to black).
  const step = Number(/COLUMN: f32 = ([\d.]+)/.exec(fs.readFileSync(path.join(ROOT, 'src', 'gui', 'theme', 'realm_shades.rs'), 'utf8'))[1]);
  assert.ok(rule('.hos-col-names').includes('color-mix(in srgb, var(--realm-column) ' + Math.round((1 - step) * 100) + '%, black)'), 'the question mark\'s ground, a step darker again');
  assert.match(rule('.hos-corner-page'), /color: var\(--realm-quiet-column\);/, 'and an icon at rest in an ink that reads there');
  const open = rule('.hos-corner-page[aria-current], .hos-corner-page[aria-pressed="true"]');
  assert.match(open, /background: var\(--realm\); box-shadow: inset 4px 0 0 var\(--realm-bright\); color: var\(--realm-on\);/, 'the open page: filled, with a bright bar at the window\'s side');
  assert.match(rule('.hos-band-wip'), /--hos-band: var\(--warning\);/, 'the WIP badge stays yellow');
  assert.match(rule('.hos-band-size'), /--hos-band: var\(--warning-gold\); color: var\(--warning-gold-on\);/, 'the size a gold');
  assert.match(rule('.hos-band-lang'), /--hos-band: var\(--warning-dark\); color: var\(--warning-dark-on\);/, 'the language button a darker yellow');
  assert.match(rule('.hos-band-bell'), /--hos-band: var\(--bg\);/, 'the bell black while nothing waits');
  assert.match(rule('.hos-band-bell:not(:hover):not(:focus-visible):not([aria-expanded="true"])'), /background: var\(--warning-deep\);/, 'inside a line of a darker one still');
  assert.match(rule('.hos-band-bell.hos-chat-waiting'), /--hos-band: var\(--warning-low\); color: var\(--warning-low-on\);/, 'and the darkest while a notice does');
});

test('the fade along the top bar is the same in the app, theme-values.js and shell.js', () => {
  const rust = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'theme', 'realm_shades.rs'), 'utf8');
  for (const name of ['BACK', 'COLUMN', 'FORWARD', 'LAST', 'STEP']) {
    const m = new RegExp(`pub const ${name}: f32 = ([\\d.]+);`).exec(rust);
    assert.ok(m, name + ' is in realm_shades.rs');
    assert.strictEqual(S[name], Number(m[1]), name + ' as the app has it');
  }
  const shell = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  const said = /function navTabFade\(k, n\) (\{.*\})/.exec(shell);
  assert.ok(said, 'shell.js says how far each tab fades');
  const fade = new Function('k', 'n', said[1]);
  for (let n = 1; n <= 9; n++) for (let k = 0; k < n; k++) assert.ok(Math.abs(parseFloat(fade(k, n)) / 100 - S.tab(k, n)) < 1e-4, `tab ${k} of ${n}: ${fade(k, n)}`);
});

// The app's realm_shades.rs `warning_steps` and `number_on` and their test, the_darker_yellows_step_down_from_the_badges.
// Seen red 2026-12-25 with the corners' own colors for the numbers (2.5 to 1 for Life's) and with the size as light as WIP.
test('the darker yellows step down from the badge\'s, each with an ink that reads, and the bell\'s numbers read on both its grounds', () => {
  const T = require(path.join(WEB, 'shared', 'theme-values.js'));
  const { STEP, contrast, luminance } = T.shades;
  const shipped = GEN.themeValues(GEN.parseTheme(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'theme.ron'), 'utf8')));
  for (const warning of ['#f0c020', '#8a6100', '#ffffff', '#3355cc', '#8c6b00']) {
    const v = T.css({ warning }, (name) => shipped[name]);
    const [w, gold, dark, deep, low] = [warning, v['--warning-gold'], v['--warning-dark'], v['--warning-deep'], v['--warning-low']].map((c) => T.parts(c).slice(0, 3));
    // A yellow already near black has nowhere to go: the last steps may both be black.
    for (const [a, b] of [[w, gold], [gold, dark], [dark, deep], [deep, low]]) assert.ok(luminance(a) > luminance(b) || luminance(a) === 0, warning + ': darker each time');
    assert.ok(contrast(w, gold) >= Math.sqrt(STEP), warning + ': the size stands off the badge');
    assert.ok(contrast(w, dark) >= STEP, warning + ': the language button a whole step');
    for (const r of ['life', 'play', 'system', 'society']) {
      const n = T.parts(v[`--realm-${r}-number`]).slice(0, 3);
      for (const [on, ground] of [['the bell with something new', low], ['the bell with nothing new', T.parts(shipped.bg_primary).slice(0, 3)]]) assert.ok(contrast(n, ground) >= 4.5, `${warning} ${r}: its number reads on ${on}: ${contrast(n, ground)}`);
    }
    for (const part of ['gold', 'dark', 'deep', 'low']) {
      const ground = T.parts(v['--warning-' + part]).slice(0, 3), ink = T.parts(v[`--warning-${part}-on`]).slice(0, 3);
      assert.ok(contrast(ink, ground) >= 4.5, warning + ' ' + part + ': its icon reads: ' + contrast(ink, ground));
    }
  }
});
