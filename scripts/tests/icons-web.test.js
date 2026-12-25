// The website's icons are the files of data/gui/icons (2026-12-22: one drawing of each for both apps,
// the operator having seen the app's own beside the website's clearer ones). scripts/gen-icons.js writes
// them into web/shared/icons.js; the app draws the same files (src/gui/widgets/icons/pictures.rs).
//
//  1. web/shared/icons.js is what the generator writes from the files.
//  2. hosIcon gives each file's drawing, at the size asked for.
//  3. Each shape says what the Theme page may do to it, and the look they come with is theme.ron's.
//  4. A file that is more than plain shapes is refused: these go into every page as markup.
//
// Run: node --test scripts/tests/icons-web.test.js

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const GEN = require(path.join(ROOT, 'scripts', 'gen-icons.js'));
const JS = fs.readFileSync(path.join(WEB, 'shared', 'icons.js'), 'utf8');

test('web/shared/icons.js holds the files\' drawings', () => {
  const files = GEN.icons();
  assert.ok(files.length >= 100, `data/gui/icons holds the icons: ${files.length}`);
  assert.ok(GEN.written(JS, files) === JS, 'web/shared/icons.js is behind data/gui/icons: run node scripts/gen-icons.js');
  const ctx = { console, localStorage: { getItem: () => null }, document: { documentElement: { style: { setProperty() {} } } } };
  ctx.window = ctx;
  vm.runInNewContext(JS, ctx);
  for (const [name, shapes] of files) {
    const svg = ctx.hosIcon(name, 20);
    assert.ok(svg.includes(shapes), `${name}: the file's own shapes`);
    assert.match(svg, /width="20" height="20"/, `${name}: the size asked for`);
  }
});

test('a shape says what a look may do to it, and the look they come with is the theme file\'s', () => {
  const shape = (inner) => GEN.shapes('ok', `${GEN.OPEN}${inner}</svg>`);
  for (const [what, inner, says] of [
    ['an outline that closes may be filled', '<path d="M4 4h40v40z"/>', 'f'],
    ['an open line may not', '<path d="M4 4h40"/>', ''],
    ['a shape with a fill of its own keeps it', '<circle cx="24" cy="24" r="4" fill="#ff0000"/>', ''],
    ['a softened corner may be made square too', '<rect x="4" y="4" width="40" height="40" rx="4"/>', 'f c'],
    ['a round end may not: it is the shape', '<rect x="4" y="4" width="40" height="40" rx="12"/>', 'f'],
  ]) {
    assert.strictEqual((shape(inner).match(/ class="([^"]*)"/) || [, ''])[1], says, what);
  }
  assert.strictEqual(GEN.standard('(\n    icons: (\n        line: 3.0,\n        sharp: false,\n        border_color: (1.0, 0.5, 0.0, 1.0),\n    ),\n)'), "  var STANDARD = { line: 3, sharp: false, border_color: '#ff8000' };");
  assert.throws(() => GEN.standard('()'), /theme\.ron has no `icons`/);
});

test('a file that is more than plain shapes is refused', () => {
  const file = (inner) => `${GEN.OPEN}${inner}</svg>`;
  assert.strictEqual(GEN.shapes('ok', file('\n  <path d="M4 4h40"/>\n  <circle cx="24" cy="24" r="4" fill="#ff0000"/>\n')), '<path d="M4 4h40"/><circle cx="24" cy="24" r="4" fill="#ff0000"/>');
  for (const [what, bad] of [
    ['a script', '<script>alert(1)</script>'],
    ['an event handler', '<path d="M4 4h40" onload="alert(1)"/>'],
    ['a link', '<a href="https://example.com"><path d="M4 4"/></a>'],
    ['another file', '<image href="x.png"/>'],
    ['a style', '<path style="fill:url(x)" d="M4 4"/>'],
    ['a fill from elsewhere', '<path fill="url(#a)" d="M4 4"/>'],
    ['words', 'hello'],
    ['nothing', ''],
  ]) {
    assert.throws(() => GEN.shapes('bad', file(bad)), /data\/gui\/icons\/bad\.svg/, `${what} is refused`);
  }
  assert.throws(() => GEN.shapes('bad', '<svg viewBox="0 0 24 24"><path d="M4 4"/></svg>'), /its first line must be/, 'another grid is refused');
});
