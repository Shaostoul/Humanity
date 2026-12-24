// The website's shared widgets are the app's (2026-12-19, docs/design/web-native-parity.md, rung 3,
// second part). The operator: "The app is how the web should look with its widgets, styling,
// elements, etc." Before this the website had one shared widget class (.hos-button): every page
// drew its own cards, badges, tabs, check boxes, sliders and text boxes, each in its own sizes, and
// the Widget Playground showed a sliding switch the app has never had.
//
// Run: node --test scripts/tests/shared-widgets-web.test.js
//
// What it proves:
//  1. theme.css has one shared class per desktop widget (card, badge, tabs, check box, radio, toggle
//     row, slider, text box, list row, section header), and none of their rules names a colour of
//     its own or a variable theme.css does not define.
//  2. The sizes they take are the app's: each new variable is theme.ron's own value, read through
//     the generator (the check box, the card and badge padding, the slider's track and knob, the
//     label column, the gaps) and the slider track's colour.
//  3. web/shared/widgets.js keeps a slider's accent part at its value, and a chosen tab current.
//  4. The Widget Playground shows every one of them, its buttons and toggle are the shared ones,
//     and it loads widgets.js.
//  5. No shared or chat stylesheet takes a variable that nothing on the website defines. Found
//     while writing 1: theme.css, chat/sidebar.css and shared/over-limit.css took --text-primary
//     (the app's name for it; the website's is --text) 18 times, and chat/modals.css --text-md 3
//     times, so those colours and sizes silently fell back to whatever the parent had.
//  6. The page frame (.hos-page, rung 3's third part): the whole width with the app's 16-point page
//     margin, painting no ground of its own; the playground is one, its cards the shared card.
//
// HOS_WEB_DIR points the web checks at another copy of web/ (used to see each one red).
// Red first on main at 3e0a1bf2f (HOS_WEB_DIR): all five failed (5 named the 21 above): no .hos-card in theme.css, no
// --checkbox-size, no shared/widgets.js, the playground's .wg-btn and slide switch.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(p, 'utf8').replace(/\r\n/g, '\n');
const CSS = read(path.join(WEB, 'shared', 'theme.css'));
const RULES_CSS = CSS.replace(/\/\*[\s\S]*?\*\//g, ''); // its rules without their comments
const GEN = require(path.join(ROOT, 'scripts', 'gen-theme-css.js'));

const CLASSES = ['.hos-page', '.hos-card', '.hos-badge', '.hos-alert', '.hos-fold', '.hos-tabs', '.hos-check', '.hos-radio', '.hos-toggle', '.hos-slider', '.hos-text', '.hos-row', '.hos-section-header', '.hos-section-nav', '.hos-select', '.hos-progress', '.hos-form-row', '.hos-check-row'];

/** Every rule of theme.css whose selector names `cls` (as itself, not a longer class name). */
function rulesOf(cls) {
  const out = [];
  const re = /([^{}]+)\{([^{}]*)\}/g;
  let m;
  const own = new RegExp(cls.replace('.', '\\.') + '(?![\\w-])');
  while ((m = re.exec(RULES_CSS))) if (own.test(m[1])) out.push({ selector: m[1].trim(), body: m[2] });
  return out;
}

const rootVars = new Set();
for (const m of CSS.matchAll(/\n\s*(--[\w-]+)\s*:/g)) rootVars.add(m[1]);

test('theme.css has a shared class for each of the app widgets, in theme colours and theme variables only', () => {
  for (const cls of CLASSES) {
    const rules = rulesOf(cls);
    assert.ok(rules.length > 0, 'theme.css has ' + cls);
    for (const r of rules) {
      const literal = /#[0-9a-fA-F]{3,8}\b|rgba?\(\s*\d|(?<![\w-])(white|black)(?![\w-])/.exec(r.body);
      assert.ok(!literal, r.selector + ' names a colour of its own: ' + (literal && literal[0]));
      for (const v of r.body.matchAll(/var\((--[\w-]+)/g)) {
        if (v[1] === '--p') continue; // the slider's own place, set by widgets.js
        if (v[1] === '--alert') continue; // a notice's kind, set by its own rules from theme colours
        if (v[1] === '--nav-tint') continue; // the side list's group colour, set by its own rules from theme colours
        assert.ok(rootVars.has(v[1]), r.selector + ' takes ' + v[1] + ', which theme.css does not define');
      }
    }
  }
});

test("the widgets' sizes and the slider track's colour are theme.ron's own", () => {
  const t = GEN.parseTheme(fs.readFileSync(GEN.RON_PATH, 'utf8'));
  const px = (name) => {
    const m = new RegExp('\\n\\s*' + name + ':\\s*([\\d.]+)px;').exec(CSS);
    assert.ok(m, 'theme.css defines ' + name);
    return parseFloat(m[1]);
  };
  const pairs = [
    ['--checkbox-size', 'checkbox_size'], ['--card-padding', 'card_padding'],
    ['--badge-pad-x', 'badge_padding_h'], ['--badge-pad-y', 'badge_padding_v'],
    ['--slider-track-h', 'slider_track_height'], ['--slider-thumb-r', 'slider_thumb_radius'],
    ['--settings-label-width', 'settings_label_width'], ['--section-gap', 'section_gap'], ['--row-gap', 'row_gap'],
  ];
  for (const [css, ron] of pairs) {
    assert.ok(t[ron] && t[ron].kind === 'num', 'theme.ron has ' + ron);
    const want = t[ron].value;
    assert.ok(Math.abs(px(css) - want) < 0.01, css + ' is theme.ron ' + ron + ' (' + want + '): ' + px(css));
  }
  const track = /:root \{[\s\S]*?\n\s*--slider-track:\s*(#[0-9a-f]{6});/.exec(CSS);
  assert.ok(track, 'theme.css defines --slider-track');
  const hex = '#' + [t.slider_track.r, t.slider_track.g, t.slider_track.b].map((c) => Math.round(c * 255).toString(16).padStart(2, '0')).join('');
  const near = (a, b) => [1, 3, 5].every((i) => Math.abs(parseInt(a.slice(i, i + 2), 16) - parseInt(b.slice(i, i + 2), 16)) <= 1);
  assert.ok(near(track[1], hex), '--slider-track is theme.ron slider_track (' + hex + '): ' + track[1]);
});

/** A tiny element model: just what widgets.js touches. */
function el(tag, attrs = {}) {
  const props = new Map();
  const e = {
    tagName: tag, attrs: { ...attrs }, children: [], parentElement: null, events: [],
    min: attrs.min, max: attrs.max, value: attrs.value,
    classList: { contains: (c) => (e.attrs.class || '').split(/\s+/).includes(c) },
    style: { setProperty: (k, v) => props.set(k, v), getPropertyValue: (k) => props.get(k) || '' },
    getAttribute: (k) => (k in e.attrs ? e.attrs[k] : null),
    setAttribute: (k, v) => { e.attrs[k] = String(v); },
    append: (...kids) => { for (const k of kids) { k.parentElement = e; e.children.push(k); } },
    querySelectorAll: (sel) => (sel === ':scope > [role="tab"]' ? e.children.filter((c) => c.attrs.role === 'tab') : []),
    closest: (sel) => (sel === '.hos-tabs > [role="tab"]' && e.attrs.role === 'tab' && e.parentElement && e.parentElement.classList.contains('hos-tabs') ? e : null),
    dispatchEvent: (ev) => { e.events.push(ev); return true; },
  };
  return e;
}

test('widgets.js keeps a slider\'s accent part at its value, and makes a chosen tab the current one', () => {
  const listeners = {};
  const sliders = [el('input', { class: 'hos-slider', min: '0', max: '64', value: '16' })];
  const ctx = {
    console,
    CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init && init.detail; } },
    document: {
      readyState: 'complete',
      addEventListener: (t, fn) => { listeners[t] = fn; },
      querySelectorAll: (sel) => (sel === '.hos-slider' ? sliders : []),
    },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(read(path.join(WEB, 'shared', 'widgets.js')), ctx);
  assert.strictEqual(sliders[0].style.getPropertyValue('--p'), '25%', 'a slider on the page is filled to its value when the page loads');
  sliders[0].value = '48';
  listeners.input({ target: sliders[0] });
  assert.strictEqual(sliders[0].style.getPropertyValue('--p'), '75%', 'and follows it as it moves');

  const bar = el('div', { class: 'hos-tabs', role: 'tablist' });
  const tabs = [0, 1, 2].map((i) => el('button', { role: 'tab', 'aria-selected': i === 0 ? 'true' : 'false' }));
  bar.append(...tabs);
  listeners.click({ target: tabs[2] });
  assert.deepStrictEqual(tabs.map((t) => t.getAttribute('aria-selected')), ['false', 'false', 'true'], 'the chosen tab is the current one, the others not');
  assert.strictEqual(bar.events.length, 1);
  assert.strictEqual(bar.events[0].type, 'change');
  assert.strictEqual(bar.events[0].detail, 2, 'the tab bar says which tab');
  listeners.click({ target: tabs[2] });
  assert.strictEqual(bar.events.length, 1, 'choosing the current tab again changes nothing');
});

test('the Widget Playground shows every shared widget, with the shared buttons and the app\'s toggle', () => {
  const page = read(path.join(WEB, 'pages', 'widgets.html'));
  for (const cls of CLASSES) {
    assert.ok(new RegExp('class="[^"]*\\b' + cls.slice(1) + '\\b').test(page), 'the playground shows ' + cls);
  }
  assert.ok(/<script src="\/shared\/widgets\.js\?v=\d+"><\/script>/.test(page), 'it loads shared/widgets.js');
  assert.ok(!/wg-btn|wg-toggle|class="track"/.test(page), 'its own buttons and slide switch are gone (the app has no slide switch)');
  for (const kind of ['primary', 'secondary', 'ghost', 'danger']) {
    assert.ok(page.includes('class="hos-button ' + kind + '" data-i18n="theme_page.controls.bench_' + kind + '"'), 'the ' + kind + " button is the shared one, in the app's bench words");
  }
  assert.ok(/<label class="hos-toggle"><span data-i18n="theme_page\.controls\.bench_sample_toggle">[^<]*<\/span><input type="checkbox" class="hos-check"/.test(page), "the toggle is the app's: its words, then a check box");
});

test('no shared or chat stylesheet takes a variable that nothing on the website defines', () => {
  const files = [];
  (function walk(d) {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) walk(p);
      else if (/\.(css|html|js)$/.test(e.name)) files.push(p);
    }
  })(WEB);
  // Defined: in any rule or style (--x: ...), or set from code (style.setProperty('--x', ...)).
  const defined = new Set();
  for (const f of files) {
    const src = read(f);
    for (const m of src.matchAll(/(--[\w-]+)\s*:/g)) defined.add(m[1]);
    for (const m of src.matchAll(/setProperty\(\s*['"](--[\w-]+)/g)) defined.add(m[1]);
  }
  const problems = [];
  for (const f of files.filter((p) => /[\\/](shared|chat)[\\/][^\\/]+\.css$/.test(p))) {
    const src = read(f).replace(/\/\*[\s\S]*?\*\//g, '');
    // A var() with a fallback says what it does without one; only the bare ones are checked.
    for (const m of src.matchAll(/var\((--[\w-]+)\s*\)/g)) {
      if (!defined.has(m[1])) problems.push(path.relative(WEB, f) + ': ' + m[1]);
    }
  }
  assert.deepStrictEqual(problems, [], 'these take a variable nothing defines (the website names the primary text colour --text):\n' + problems.join('\n'));
});

test("the page frame is the app's: the whole width, its margin, no ground of its own; the playground uses it", () => {
  const page = rulesOf('.hos-page').find((r) => r.selector === '.hos-page');
  assert.ok(page, 'theme.css has .hos-page');
  assert.match(page.body, /width:\s*100%/, 'the whole width');
  assert.match(page.body, /padding:\s*var\(--page-margin\)/, 'the page margin round it');
  assert.doesNotMatch(page.body, /background/, 'no ground of its own: the website keeps its own (the galaxy while it is on)');
  assert.match(CSS, /\n\s*--page-margin:\s*16px;/, "the margin is the app's pages' 16 points");
  const html = read(path.join(WEB, 'pages', 'widgets.html'));
  assert.ok(html.includes('<div id="wg" class="hos-page">'), 'the playground is a page frame');
  assert.ok(!/wg-card|max-width:\s*720px/.test(html), 'its cards are the shared card, and it is not a narrow column');
});

// On a touch screen the check box is a finger's square ITSELF (2026-12-20): it stood in one by a
// margin round its 16 px box, and a margin takes no tap, so the phone check (scripts/phone-web.js)
// measured Settings' 27 switches 16 x 16. Its face stays the app's box size, drawn in the middle.
// Red first on theme.css as it stood: "a touch screen's check box is 44 square".
test("on a touch screen the check box is a finger's square, its face the box's size in the middle", () => {
  const blocks = [...RULES_CSS.matchAll(/@media \(pointer: coarse\) \{([\s\S]*?)\n\}/g)].map((m) => m[1]);
  const own = blocks.filter((b) => /\.hos-check\b/.test(b)).join('\n');
  assert.ok(own, 'theme.css sizes the check box for a touch screen');
  const box = /\.hos-check, \.hos-check:checked \{([^}]*)\}/.exec(own);
  assert.ok(box && /width: var\(--touch-target\);/.test(box[1]) && /height: var\(--touch-target\);/.test(box[1]) && /margin: 0;/.test(box[1]), "a touch screen's check box is 44 square");
  assert.ok(!/\.hos-check \{[^}]*margin: calc/.test(own), 'no margin stands in for the finger\'s square');
  const face = /\.hos-check::after \{([^}]*)\}/.exec(own);
  assert.ok(face && /inset: calc\(\(var\(--touch-target\) - var\(--checkbox-size\)\) \/ 2\);/.test(face[1]), 'its face is the box size, in the middle');
  assert.match(own, /\.hos-check:checked::after \{ background: var\(--accent\); box-shadow: none; \}/, 'checked, the face is the accent');
});
