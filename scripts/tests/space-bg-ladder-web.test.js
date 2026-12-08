// The website's space background comes as a ladder of sizes (2026-12-08). The operator, verbatim:
// "Are we able to mipmap the background for the website? So people can start with downloading the
// lowest to highest resolution gradually instead of going to full resolution immediately. That way
// they can see something immediately instead of sitting on a black screen for a long time?"
//
// Run: node --test scripts/tests/space-bg-ladder-web.test.js   (in `just rig-tests`)
//
// Before: every page fetched one 189 KB, 2560-wide baseline JPEG (web/shared/bg/galaxy-core.jpg),
// which paints nothing until the last byte arrives, so a slow connection sat on black, and a phone
// fetched the full desktop size. Now scripts/gen-web-galaxy-bg.js writes a tiny picture INTO
// web/shared/shell.js (it paints with the page, nothing to fetch) and a few progressive JPEG steps;
// shell.js shows the tiny one blurred, fetches the small step, then the step that fits the screen.
//
// What it proves:
//  1. The tiny picture is written into shell.js as a data: address, is a JPEG a few dozen pixels
//     wide, the picture's shape, and is at most 1 KB.
//  2. Every step shell.js can ask for is on disk, a progressive JPEG of the width its name says;
//     the steps grow in width and in bytes, and the first is small (about 640 wide, a few KB).
//     No leftover background picture sits beside them (the old single file, the unused hero crop).
//  3. The pick: the small step always comes first; a phone, upright or sideways, never fetches the
//     largest step; a big screen gets the step that fits it; a screen the small step already fits
//     fetches nothing more.
//  4. A browser that asks to save data stops at the small step.
//  5. Nothing under web/ still asks for the old single picture; the Maps page takes the same steps.
//
// The plan is run from shell.js itself: the lines from `// [space-ladder]` to
// `// [/space-ladder-plan]` are plain arithmetic with no page, run here in a sandbox.
//
// SEEN RED (2026-12-08), run against the tree before the ladder: all five tests failed, the first
// four with "shell.js has the [space-ladder] lines" (there were none) and the fifth naming
// web/pages/maps-app.js and web/shared/shell.js, which still asked for galaxy-core.jpg.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const SHELL = path.join(WEB, 'shared', 'shell.js');
const BG = path.join(WEB, 'shared', 'bg');

/** Run shell.js's ladder lines in a sandbox: { SPACE_LADDER, spaceLadderUrl, spaceLadderPlan }. */
function ladder() {
  const text = fs.readFileSync(SHELL, 'utf8');
  const start = text.indexOf('// [space-ladder]');
  const end = text.indexOf('// [/space-ladder-plan]');
  assert.ok(start >= 0 && end > start, 'shell.js has the [space-ladder] lines');
  const ctx = {};
  vm.createContext(ctx);
  vm.runInContext(text.slice(start, end), ctx, { filename: 'shell.js (space ladder)' });
  for (const name of ['SPACE_LADDER', 'spaceLadderUrl', 'spaceLadderPlan']) {
    assert.ok(ctx[name], 'the ladder lines define ' + name);
  }
  // The sandbox's arrays are another realm's: copy what the plan answers into this one, so
  // deepStrictEqual compares the numbers and not the two Array prototypes.
  const plan = ctx.spaceLadderPlan;
  return { SPACE_LADDER: ctx.SPACE_LADDER, spaceLadderUrl: ctx.spaceLadderUrl, spaceLadderPlan: (...a) => [...plan(...a)] };
}

/** The file (under web/) a width's step is served from, through shell.js's own address builder. */
function stepFile(lad, width) {
  return lad.spaceLadderUrl(width).replace(/^\//, '');
}

/** A JPEG's width, height and whether it is progressive, read from its start-of-frame marker. */
function jpegFrame(bytes) {
  assert.ok(bytes[0] === 0xff && bytes[1] === 0xd8, 'a JPEG starts with FF D8');
  let i = 2;
  while (i + 9 < bytes.length) {
    assert.strictEqual(bytes[i], 0xff, 'a JPEG marker at byte ' + i);
    const marker = bytes[i + 1];
    const length = bytes.readUInt16BE(i + 2);
    // SOF0 (baseline), SOF1 (extended), SOF2 (progressive).
    if (marker === 0xc0 || marker === 0xc1 || marker === 0xc2) {
      return { height: bytes.readUInt16BE(i + 5), width: bytes.readUInt16BE(i + 7), progressive: marker === 0xc2 };
    }
    i += 2 + length;
  }
  assert.fail('no start-of-frame marker found');
}

test('the tiny picture is written into shell.js and is tiny', () => {
  const lad = ladder();
  const { SPACE_LADDER } = lad;
  const prefix = 'data:image/jpeg;base64,';
  assert.ok(typeof SPACE_LADDER.tiny === 'string' && SPACE_LADDER.tiny.startsWith(prefix),
    'the tiny picture is a JPEG data: address, so it paints with the page and fetches nothing');
  const bytes = Buffer.from(SPACE_LADDER.tiny.slice(prefix.length), 'base64');
  assert.ok(bytes.length <= 1024, 'the tiny picture is at most 1 KB, found ' + bytes.length + ' bytes');
  const f = jpegFrame(bytes);
  assert.ok(f.width >= 16 && f.width <= 64, 'the tiny picture is a few dozen pixels wide, found ' + f.width);
  const first = jpegFrame(fs.readFileSync(path.join(WEB, stepFile(lad, SPACE_LADDER.widths[0]))));
  assert.ok(Math.abs(f.width / f.height - first.width / first.height) < 0.1,
    'the tiny picture has the steps\' shape: ' + f.width + 'x' + f.height + ' against ' + first.width + 'x' + first.height);
});

test('every step is on disk, progressive, the width its name says, and the steps grow', () => {
  const lad = ladder();
  const { SPACE_LADDER } = lad;
  const widths = SPACE_LADDER.widths;
  assert.ok(Array.isArray(widths) && widths.length >= 2, 'at least a small step and a larger one');
  let lastBytes = 0;
  widths.forEach((w, i) => {
    const rel = stepFile(lad, w);
    const file = path.join(WEB, rel);
    assert.ok(fs.existsSync(file), 'step ' + w + ' is on disk: web/' + rel);
    const bytes = fs.readFileSync(file);
    const f = jpegFrame(bytes);
    assert.strictEqual(f.width, w, 'web/' + rel + ' is ' + w + ' wide');
    assert.ok(f.progressive, 'web/' + rel + ' is a progressive JPEG (it paints coarse first, then sharper)');
    if (i > 0) assert.ok(w > widths[i - 1], 'the steps grow in width: ' + widths.join(', '));
    assert.ok(bytes.length > lastBytes, 'the steps grow in bytes: web/' + rel + ' is ' + bytes.length);
    lastBytes = bytes.length;
  });
  assert.ok(widths[0] <= 800, 'the first step is small, about 640 wide: ' + widths[0]);
  const firstBytes = fs.statSync(path.join(WEB, stepFile(lad, widths[0]))).size;
  assert.ok(firstBytes <= 20 * 1024, 'the first step is a few KB, so something sharp shows fast: ' + firstBytes);
  // Nothing else in the folder: no leftover from before the ladder.
  const named = new Set(widths.map((w) => path.basename(stepFile(lad, w))));
  const stray = fs.readdirSync(BG).filter((f) => !named.has(f));
  assert.deepStrictEqual(stray, [], 'web/shared/bg/ holds only the ladder\'s steps');
});

test('a phone never fetches the largest step; a big screen gets the step that fits', () => {
  const { SPACE_LADDER, spaceLadderPlan } = ladder();
  const widths = SPACE_LADDER.widths;
  const largest = widths[widths.length - 1];
  // Phones, upright and sideways, in CSS pixels and device pixel ratios as they report them.
  const phones = [[360, 3], [375, 2], [390, 3], [412, 2.625], [412, 3.5], [430, 3], [480, 4],
    [667, 2], [844, 3], [915, 3.5], [932, 3]];
  for (const [w, dpr] of phones) {
    const plan = spaceLadderPlan(w, dpr, false);
    assert.strictEqual(plan[0], widths[0], 'the small step comes first (' + w + '@' + dpr + ')');
    assert.ok(!plan.includes(largest), 'a ' + w + '-wide phone at ' + dpr + 'x does not fetch ' + largest + ': ' + plan.join(', '));
  }
  // Big screens: the smallest step at least as wide as the screen's device pixels, else the largest.
  const fits = (w, dpr) => spaceLadderPlan(w, dpr, false);
  assert.deepStrictEqual(fits(2560, 1), [widths[0], 2560], 'a 2560 monitor gets 2560');
  assert.deepStrictEqual(fits(1920, 1), [widths[0], 1920], 'a 1920 monitor gets 1920');
  assert.deepStrictEqual(fits(1366, 1), [widths[0], 1920], 'a 1366 laptop gets the next size up');
  assert.deepStrictEqual(fits(1440, 2), [widths[0], largest], 'a sharp laptop gets the largest there is');
  assert.deepStrictEqual(fits(3840, 1), [widths[0], largest], 'a 4K monitor gets the largest there is');
  assert.deepStrictEqual(fits(widths[0], 1), [widths[0]], 'a screen the small step fits fetches nothing more');
  assert.deepStrictEqual(fits(0, 0), [widths[0]], 'no size known: the small step only');
});

test('a browser that asks to save data stops at the small step', () => {
  const { SPACE_LADDER, spaceLadderPlan } = ladder();
  for (const [w, dpr] of [[412, 3.5], [1920, 1], [2560, 2]]) {
    assert.deepStrictEqual(spaceLadderPlan(w, dpr, true), [SPACE_LADDER.widths[0]], 'save-data at ' + w + '@' + dpr);
  }
});

test('nothing asks for the old single picture; the Maps page takes the same steps', () => {
  const askers = [];
  (function walk(dir) {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) { if (!['app', 'node_modules', 'vendor'].includes(e.name)) walk(p); }
      else if (/\.(js|html|css)$/.test(e.name) && /galaxy-core(-hero)?\.jpg/.test(fs.readFileSync(p, 'utf8'))) {
        askers.push(path.relative(WEB, p).split(path.sep).join('/'));
      }
    }
  })(WEB);
  assert.deepStrictEqual(askers.sort(), [], 'these still ask for galaxy-core.jpg or galaxy-core-hero.jpg');
  const maps = fs.readFileSync(path.join(WEB, 'pages', 'maps-app.js'), 'utf8');
  assert.ok(maps.includes('hosSpaceSteps'), 'web/pages/maps-app.js takes its sky from shell.js\'s hosSpaceSteps');
  assert.ok(fs.readFileSync(SHELL, 'utf8').includes('window.hosSpaceSteps'), 'shell.js offers hosSpaceSteps');
});
