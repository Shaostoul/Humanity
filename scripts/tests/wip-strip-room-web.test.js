// Nothing on the website hides under the unfinished-software warning (2026-10-30, the seams
// review of the warning strip, docs/design/app-bottom-strip.md).
//
// The strip (web/shared/shell.js, .hos-wip-strip) is fixed to the bottom of every page, and it
// sets --hos-wip-h to its measured height. Every OTHER element fixed or sticky at the bottom of
// the window has to stand on it, `bottom: var(--hos-wip-h, 0px)` (or a calc() holding it), or it
// is covered: Settings' Save bar, the chat's phone drawers and the Tasks drawer were, half under
// the strip or hidden when it wrapped. The one other answer allowed is a layer that covers the
// whole window ABOVE the strip (a dialog's backdrop, a full-screen viewer: inset or top and
// bottom 0, z-index over the strip's), which hides the warning for as long as it is open, the
// way the menus and help do.
//
// Run: node --test scripts/tests/wip-strip-room-web.test.js   (listed in `just rig-tests`)
// HOS_WEB_DIR points it at another copy of web/.
//
// HOW IT FINDS THEM, in every .css, .html and .js file under web/ (generated and vendored files
// aside): CSS rules (in a stylesheet, a <style>, or a stylesheet a script writes), style="..."
// attributes, and `.style.cssText = ...` strings. A rule counts when it says position: fixed or
// sticky, or sets bottom or inset for a selector a rule in the same file makes fixed or sticky.
// It is anchored at the bottom when its bottom (from `bottom`, or the bottom part of `inset`) is
// set and not auto, or when it is fixed and as tall as the window (`height: 100vh`, the chat's
// thread panel), so its own bottom is the window's.
//
// Red first, 2026-10-30, on the website as it stood after the strip merged: 33 rules, Settings'
// #settings-action-bar, the chat's #sidebar and #right-sidebar and the Tasks .detail-overlay among
// them, every dialog backdrop under the strip's z-index, and the toasts; then, once the scan also
// read window-tall fixed panels, the chat's #thread-panel. The "the scan still finds the footer"
// control passed throughout (the footer already stood on the strip).
//
// AND UNDER THE OPEN FOOTER (2026-12-20). The footer stands on the strip and, opened, it is a band of
// its own (151 px at a phone's 412 wide): the page kept room for the strip only, so the open footer
// lay over the end of the Menu and Settings pages, every window-tall page box and everything standing
// on the strip. Since then the room is --hos-bottom-h, the strip's (or the corners' bar's) height and
// the open footer's (--hos-foot-h, 0px folded), and that is what every rule here must keep clear;
// only the footer itself, and what stands over it on purpose, stand on --hos-wip-h (ON_THE_STRIP).
// Red first that day, on the website as it stood: every bottom-anchored rule and window-tall box
// above (each said --hos-wip-h), and scripts/phone-web.js's COVER at 412 px on Menu and Settings.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
// The layer scale (theme.css --z-*, navigation rung 3): a z-index is read through it.
const { scale, resolve } = require('./z-scale.js');
const SCALE = scale(WEB);
const zOf = (v) => { const r = v === undefined ? null : resolve(v, SCALE); return r ? r.value : 0; };

/** The strip's own z-index (shell.js), read rather than copied, so the rule follows it. */
const STRIP_Z = (() => {
  const shell = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  const at = shell.indexOf('.hos-wip-strip {');
  const m = /z-index:\s*([^;]+);/.exec(shell.slice(at, shell.indexOf('}', at)));
  assert.ok(at >= 0 && m && resolve(m[1], SCALE), 'shell.js styles .hos-wip-strip with a z-index on the scale');
  return resolve(m[1], SCALE).value;
})();

/** Rules that are not page furniture standing at the bottom, each with its reason. */
const EXEMPT = {
  '.hos-wip-strip': 'the strip itself',
  '#hos-space-bg': 'the starfield painted behind every page (z-index -1)',
  ':root[data-ground]::before': 'the pattern or picture painted behind every page (z-index -1; the Theme page)',
  '.files-edit-foot': 'sticky to the foot of the Files page\'s own scrolling pane, not the window; the pane is page content, which the strip\'s spacer clears',
  '.contents-list .contents-head': 'the Apps page\'s headings, sticky to the foot of its list\'s own scrolling pane, not the window (on a phone, where the page scrolls, their own rule clears the strip)',
  // The four corners (2026-12-17): with them the strip is hidden and the WIP badge on System's
  // corner says it, the bottom bar stands where the strip stood (--hos-wip-h is its height then, so
  // the footer and the page's end stand on it), and the bars' ground and the tint are paint under
  // the page's furniture that no pointer reaches.
  '.hos-corners-bottom': 'the four corners\' bottom bar, in the strip\'s place while the strip is hidden',
  '.hos-corners-ground, .hos-corners-tint': 'paint-only layers of the four corners (no pointer events), under the page\'s furniture',
};

/** The rules that stand on the strip itself, not on the room above the open footer, each with why. */
const ON_THE_STRIP = {
  '.site-footer': 'the footer itself: it stands on the strip, and its open height is the rest of the room',
  '.hos-chat-box': 'the chat box, over the page and the open footer on purpose (the footer\'s layer and one), standing on the strip as chat_box.rs places it',
};

const SKIP_DIRS = new Set(['dist', 'node_modules', 'vendor']);
function files(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) { if (!SKIP_DIRS.has(e.name)) files(p, out); }
    else if (/\.(css|html|js)$/.test(e.name) && !/\.min\.js$/.test(e.name) && e.name !== 'i18n-en.js') out.push(p);
  }
  return out;
}

/** `prop: value` pairs of a declaration list, lower-cased names, comments and !important dropped. */
function decls(body) {
  const out = {};
  for (const part of body.replace(/\/\*[\s\S]*?\*\//g, '').split(';')) {
    const i = part.indexOf(':');
    if (i < 0) continue;
    const name = part.slice(0, i).trim().toLowerCase();
    if (!/^-?[a-z][a-z-]*$/.test(name)) continue;
    out[name] = part.slice(i + 1).replace(/!important/i, '').trim();
  }
  return out;
}

/** The bottom part of an `inset` shorthand. */
function insetBottom(v) {
  const parts = v.trim().split(/\s+(?![^(]*\))/);
  return parts.length === 1 ? parts[0] : parts.length === 2 ? parts[0] : parts[2];
}
function insetTop(v) {
  return v.trim().split(/\s+(?![^(]*\))/)[0];
}

const isZero = (v) => v !== undefined && /^0(px|rem|em|%)?$/.test(v.trim());

/** Every rule-like piece of `src`: {selector, body, line}. */
function pieces(src) {
  const out = [];
  const starts = [0];
  for (let i = src.indexOf('\n'); i >= 0; i = src.indexOf('\n', i + 1)) starts.push(i + 1);
  const lineOf = (at) => {
    let lo = 0, hi = starts.length - 1;
    while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (starts[mid] <= at) lo = mid; else hi = mid - 1; }
    return lo + 1;
  };
  // CSS rules: a brace pair with no brace inside, its selector the text back to the previous
  // brace, semicolon, quote or line. Bodies that read as script (an `=`, a statement) are not CSS.
  const re = /\{([^{}]*)\}/g;
  let m;
  while ((m = re.exec(src))) {
    const body = m[1];
    if (/[=]/.test(body) || /\breturn\b|\bfunction\b/.test(body)) continue;
    const before = src.slice(Math.max(0, m.index - 300), m.index).replace(/\/\*[\s\S]*?\*\//g, '');
    const sel = before.split(/[{};\n'"`+]/).pop().trim();
    out.push({ selector: sel, body, line: lineOf(m.index) });
  }
  // style="..." attributes, in markup and in markup a script writes.
  const re2 = /style\s*=\s*(\\?["'])([\s\S]*?)\1/g;
  while ((m = re2.exec(src))) out.push({ selector: 'style="..."', body: m[2], line: lineOf(m.index) });
  // el.style.cssText = '...' (or "..." or `...`).
  const re3 = /cssText\s*\+?=\s*(['"`])([\s\S]*?)\1/g;
  while ((m = re3.exec(src))) out.push({ selector: 'cssText', body: m[2], line: lineOf(m.index) });
  return out;
}

/** Every bottom-anchored fixed or sticky rule under web/, with what it says (scanned once). */
let scanned = null;
function scan() {
  if (scanned) return scanned;
  const found = [];
  for (const file of files(WEB)) {
    const src = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n');
    const all = pieces(src);
    const fixedSelectors = new Set(all.filter((p) => /^(fixed|sticky)$/.test(decls(p.body).position || '')).map((p) => p.selector));
    for (const p of all) {
      const d = decls(p.body);
      const fixed = /^(fixed|sticky)$/.test(d.position || '');
      if (!fixed && !(fixedSelectors.has(p.selector) && (d.bottom || d.inset) && !d.position)) continue;
      let bottom = d.bottom !== undefined ? d.bottom : d.inset !== undefined ? insetBottom(d.inset) : undefined;
      const top = d.top !== undefined ? d.top : d.inset !== undefined ? insetTop(d.inset) : undefined;
      // A fixed panel as tall as the window reaches its bottom too (the chat's thread panel).
      const fullHeight = fixed && bottom === undefined && d.height !== undefined && /\b100[dsl]?vh\b/.test(d.height);
      if (fullHeight) bottom = 'auto; height: ' + d.height;
      if (bottom === undefined || bottom === 'auto') continue;
      found.push({
        where: path.relative(WEB, file).replace(/\\/g, '/') + ':' + p.line,
        selector: p.selector,
        bottom,
        z: zOf(d['z-index']),
        covers: isZero(top) && (fullHeight ? /^100[dsl]?vh$/.test(d.height.trim()) : isZero(bottom)),
      });
    }
  }
  scanned = found;
  return found;
}

test('every element fixed at the bottom of the window stands above the warning and the open footer, or covers them on purpose', () => {
  const found = scan();
  assert.ok(found.length >= 20, 'the scan found only ' + found.length + ' bottom-anchored rules: is it still reading web/?');
  const wrong = found.filter((r) => {
    if (EXEMPT[r.selector]) return false;
    if (r.bottom.includes('--hos-bottom-h')) return false;
    if (ON_THE_STRIP[r.selector] && r.bottom.includes('--hos-wip-h')) return false;
    if (r.covers && r.z > STRIP_Z) return false; // a layer over the whole window, the strip included
    return true;
  });
  assert.deepStrictEqual(
    wrong.map((r) => `${r.where} ${r.selector} { bottom: ${r.bottom}; z-index: ${r.z} }`),
    [],
    'these sit under the unfinished-software warning or the open footer: give each `bottom: var(--hos-bottom-h, 0px)` (or calc(<its offset> + var(--hos-bottom-h, 0px))), or make a full-window layer stand above the strip (z-index over ' + STRIP_Z + ')'
  );
});

// A page box sized to the window (`height: calc(100vh - <the menu>)`, the full-height app pages)
// must leave the strip its room too: the strip's spacer goes after it in the page, so a box as tall
// as the window less the menu makes the whole window scroll by the strip's height, a second
// scrollbar over the page's own. Red first, 2026-10-31: Accord, Calendar, Inventory (2), Maps,
// Notes (2), Profile and the Files item window's panes; Settings had been fixed in the seams pass.
test('every page box as tall as the window leaves the warning and the open footer their room', () => {
  const wrong = [];
  let seen = 0;
  for (const file of files(WEB)) {
    const src = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n');
    for (const p of pieces(src)) {
      const d = decls(p.body);
      if (/^(fixed|sticky|absolute)$/.test(d.position || '')) continue; // the scan above, or inside its own box
      const h = d.height;
      if (h === undefined || !/\b100[dsl]?vh\s*-/.test(h)) continue;
      seen++;
      if (!h.includes('--hos-bottom-h')) wrong.push(`${path.relative(WEB, file).replace(/\\/g, '/')}:${p.line} ${p.selector} { height: ${h} }`);
    }
  }
  assert.ok(seen >= 5, 'the scan found only ' + seen + ' window-tall page boxes: is it still reading web/?');
  assert.deepStrictEqual(wrong, [], 'these run on under the warning or the open footer: subtract var(--hos-bottom-h, 0px) in the calc()');
});

// Muted (2026-11-02, the mute: scripts/tests/wip-mute-web.test.js), the strip is hidden, and the
// height every rule above stands on must go to 0px with it: a rule left on the strip's old height
// would float over a gap where the strip was. Every rule found above reads --hos-wip-h (the first
// test), so this holds them all: the shell sets it to 0px while muted, at load and the moment a
// mute is chosen, and back to the strip's height when it shows again. Red first, 2026-11-02, with
// syncHeight measuring the hidden strip as before: "--hos-wip-h stayed at 27px".
test('muted, the strip gives every rule standing on it no height, and takes it back when it shows', () => {
  const H = require('./wip-shell-harness.js');
  const NOW = 1800000000;
  const atLoad = H.loadShell({ nowSecs: NOW, local: { hos_wip_mute: { until: NOW + 86400, version: '0.1547.0' } } });
  assert.strictEqual(atLoad.strip.hidden, true, 'a day\'s mute hides the strip');
  assert.strictEqual(atLoad.rootStyle['--hos-wip-h'], '0px', '--hos-wip-h stayed at the hidden strip\'s height at load');
  const live = H.loadShell({ nowSecs: NOW });
  assert.strictEqual(live.rootStyle['--hos-wip-h'], '27px', 'shown, the rules stand on the strip');
  live.ctx.hosWipMute.choose({ id: 'week', seconds: 604800 });
  assert.strictEqual(live.strip.hidden, true);
  assert.strictEqual(live.rootStyle['--hos-wip-h'], '0px', '--hos-wip-h stayed at 27px when a mute was chosen');
  live.ctx.hosWipMute.showAgain();
  assert.strictEqual(live.rootStyle['--hos-wip-h'], '27px', 'shown again, the rules stand on it again');
  // The spacer at the end of the page is one of them: its height is the room, the strip's in it, so
  // that part is 0 too.
  const shell = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  assert.match(shell, /\.hos-bottom-spacer \{[^}]*height: var\(--hos-bottom-h, 0px\);/);
  assert.match(shell, /--hos-bottom-h: calc\(var\(--hos-wip-h, 0px\) \+ var\(--hos-foot-h, 0px\)\)/);
});

test('the scan still finds the footer, which stands on the strip', () => {
  // The control: a rule known to be bottom-anchored is found and passes for the right reason.
  const footer = scan().filter((r) => r.selector === '.site-footer');
  assert.ok(footer.length >= 1, 'the scan no longer sees shell.js\'s .site-footer');
  assert.ok(footer.every((r) => r.bottom.includes('--hos-wip-h')), JSON.stringify(footer));
  // And the exempt rules are still there to be exempt (a stale entry would hide nothing, but lie).
  for (const sel of Object.keys(EXEMPT)) assert.ok(scan().some((r) => r.selector === sel), sel + ' is no longer on the website: drop it from EXEMPT');
  for (const sel of Object.keys(ON_THE_STRIP)) assert.ok(scan().some((r) => r.selector === sel), sel + ' is no longer on the website: drop it from ON_THE_STRIP');
});

// The room is the strip's and the open footer's, and nothing else: one variable the shell defines, the
// strip's part measured by the strip (or the corners' bar's, or none inside the chat box) and the
// footer's by the footer (scripts/tests/site-footer-web.test.js presses it open and folded).
test('the room at the bottom is the strip\'s and the open footer\'s', () => {
  const shell = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  const defs = shell.match(/--hos-bottom-h:[^;\n]*;/g) || []; // a declaration, not a comment's mention
  assert.deepStrictEqual(defs, ['--hos-bottom-h: calc(var(--hos-wip-h, 0px) + var(--hos-foot-h, 0px));'], 'shell.js defines --hos-bottom-h once, from the strip and the footer');
  for (const file of files(WEB)) {
    if (file.endsWith(path.join('shared', 'shell.js'))) continue;
    assert.ok(!/--hos-bottom-h\s*:/.test(fs.readFileSync(file, 'utf8')), path.relative(WEB, file) + ' sets --hos-bottom-h: only the shell does');
  }
  // Inside the chat box the shell's parts are hidden, the footer too: no room for either.
  assert.match(shell, /:root\[data-in-chat-box\] \{ --hos-wip-h: 0px !important; --hos-foot-h: 0px !important;/);
});
