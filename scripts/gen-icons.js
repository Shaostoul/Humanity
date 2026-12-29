#!/usr/bin/env node
/**
 * gen-icons.js: the website's icons from data/gui/icons/<name>.svg (2026-12-22), the one source both
 * apps draw from (the desktop reads the files themselves, src/gui/widgets/icons/pictures.rs).
 *
 *   node scripts/gen-icons.js            write the icons into web/shared/icons.js
 *   node scripts/gen-icons.js --check    exit 1 when web/shared/icons.js is behind the files
 *
 * It also writes the look the icons come with (data/gui/theme.ron `icons`), so both apps start from one.
 *
 * The website puts these drawings into its pages as markup, so a file may hold only plain shapes
 * (SHAPES, ATTRIBUTES below): a script, a link or an event handler in one is refused.
 */
'use strict';
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..');
const DIR = path.join(ROOT, 'data', 'gui', 'icons');
const OUT = path.join(ROOT, 'web', 'shared', 'icons.js');
const BEGIN = '    // BEGIN GENERATED ICONS (node scripts/gen-icons.js, from data/gui/icons/<name>.svg)';
const END = '    // END GENERATED ICONS';
const THEME = path.join(ROOT, 'data', 'gui', 'theme.ron');
const LOOK_BEGIN = '  // BEGIN GENERATED LOOK (node scripts/gen-icons.js, from data/gui/theme.ron `icons`)';
const LOOK_END = '  // END GENERATED LOOK';

/** Every file's first element: the grid, the round 3-wide line, and the colour left to the page. */
const OPEN = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">';
const SHAPES = new Set(['path', 'rect', 'circle', 'ellipse', 'line', 'polyline', 'polygon', 'g']);
const ATTRIBUTES = new Set(['d', 'x', 'y', 'x1', 'y1', 'x2', 'y2', 'cx', 'cy', 'r', 'rx', 'ry', 'width', 'height', 'points',
  'fill', 'stroke', 'stroke-width', 'transform', 'opacity']);

/** The largest rounding of a rectangle that is only a softened corner (widgets/icons/look.rs SOFT_CORNER). */
const SOFT_CORNER = 4.5;
/** What a look may do to a shape, as its class: `f`, a closed shape with no fill of its own, may be filled;
 *  `c`, a rectangle with softened corners, may be made square (the same rules as look.rs `shape`). */
function classes(tag, attributes) {
  const at = Object.fromEntries(attributes.map(([, k, v]) => [k, v]));
  const closed = ['rect', 'circle', 'ellipse', 'polygon'].includes(tag) || (tag === 'path' && /z/i.test(at.d || ''));
  const all = [closed && (!at.fill || at.fill === 'none') && 'f', tag === 'rect' && at.rx && parseFloat(at.rx) <= SOFT_CORNER && 'c'].filter(Boolean);
  return all.length ? ` class="${all.join(' ')}"` : '';
}

/** One file's shapes on one line, checked; throws naming the file and what is wrong. */
function shapes(name, text) {
  const no = (why) => new Error(`data/gui/icons/${name}.svg: ${why}`);
  const body = text.replace(/<!--[\s\S]*?-->/g, '').trim();
  if (!body.startsWith(OPEN)) throw no(`its first line must be\n  ${OPEN}`);
  if (!body.endsWith('</svg>')) throw no('it does not end in </svg>');
  const inner = body.slice(OPEN.length, -'</svg>'.length);
  let out = '';
  let rest = inner.trim();
  while (rest) {
    const m = rest.match(/^<(\/?)([a-zA-Z]+)((?:\s+[a-zA-Z][a-zA-Z0-9:-]*\s*=\s*"[^"<>]*")*)\s*(\/?)>\s*/);
    if (!m) throw no(`not a plain shape: ${rest.slice(0, 60)}`);
    const [all, close, tag, attrs, self] = m;
    if (!SHAPES.has(tag)) throw no(`<${tag}> is not one of ${[...SHAPES].join(', ')}`);
    const list = [...attrs.matchAll(/([a-zA-Z][a-zA-Z0-9:-]*)\s*=\s*"([^"]*)"/g)];
    for (const [, k, v] of list) {
      if (!ATTRIBUTES.has(k)) throw no(`${k}="..." is not allowed`);
      if (/url\(|javascript:|&/i.test(v)) throw no(`${k}="${v}" is not a plain value`);
      if (v.includes("'") || v.includes('\\')) throw no(`${k}="${v}" holds a quote or a backslash`);
    }
    out += `<${close}${tag}${close ? '' : classes(tag, list)}${list.map(([, k, v]) => ` ${k}="${v}"`).join('')}${self}>`;
    rest = rest.slice(all.length);
  }
  if (!out) throw no('it draws nothing');
  return out;
}

/** What a picture for an icon may be, the first there is taken (widgets/icons/pictures.rs PICTURES). */
const PICTURES = ['.webp', '.png'];
/** A picture shown as an icon: its middle square, cut round, in its own colours. The page fetches the file itself. */
const picture = (f) => `<image href="/data/gui/icons/${f}" width="48" height="48" preserveAspectRatio="xMidYMid slice" clip-path="circle(24px at 24px 24px)"/>`;

/** Every icon of `dir`, A to Z: [name, shapes]. A picture goes before a drawing of the same name. */
function icons(dir = DIR) {
  const files = fs.readdirSync(dir);
  const pictures = new Map([...PICTURES].reverse().flatMap((end) => files.filter((f) => f.endsWith(end)).map((f) => [f.slice(0, -end.length), f])));
  const names = new Set([...pictures.keys(), ...files.filter((f) => f.endsWith('.svg')).map((f) => f.slice(0, -4))]);
  // In the files' own order, where "bell-off.svg" comes before "bell.svg".
  return [...names].sort((a, b) => (`${a}.` < `${b}.` ? -1 : 1)).map((n) => pictures.get(n) || `${n}.svg`).map((f) => {
    const name = f.slice(0, f.lastIndexOf('.'));
    if (!/^[a-z][a-z0-9-]*$/.test(name)) throw new Error(`data/gui/icons/${f}: a name is small letters, digits and hyphens`);
    if (!f.endsWith('.svg')) return [name, picture(f)];
    return [name, shapes(name, fs.readFileSync(path.join(dir, f), 'utf8').replace(/\r\n/g, '\n'))];
  });
}

/** The look the icons come with, as a line of script: theme.ron's own names, a colour as #rrggbb. */
function standard(ron = fs.readFileSync(THEME, 'utf8')) {
  const m = ron.match(/^ {4}icons: \(\r?\n([\s\S]*?)^ {4}\),/m);
  if (!m) throw new Error('data/gui/theme.ron has no `icons`');
  const hex = (v) => '#' + v.split(',').slice(0, 3).map((p) => Math.round(parseFloat(p) * 255).toString(16).padStart(2, '0')).join('');
  const values = [...m[1].matchAll(/^\s+(\w+): (?:\(([^)]*)\)|([^,]+)),/gm)].map(([, k, color, plain]) => `${k}: ${color ? `'${hex(color)}'` : JSON.parse(plain)}`);
  return `  var STANDARD = { ${values.join(', ')} };`;
}

/** `js` with the lines between the markers written afresh from `list` and the standard look. */
function written(js, list, look = standard()) {
  const c = js.indexOf(LOOK_BEGIN), d = js.indexOf(LOOK_END);
  if (c < 0 || d < c) throw new Error('web/shared/icons.js has lost its GENERATED LOOK markers');
  js = js.slice(0, c) + [LOOK_BEGIN, look, ''].join(js.includes('\r\n') ? '\r\n' : '\n') + js.slice(d);
  const nl = js.includes('\r\n') ? '\r\n' : '\n';
  const a = js.indexOf(BEGIN);
  const b = js.indexOf(END);
  if (a < 0 || b < a) throw new Error('web/shared/icons.js has lost its GENERATED ICONS markers');
  const lines = list.map(([n, s]) => `    ${/^[a-z0-9]+$/.test(n) ? n : `'${n}'`}: '${s}',`);
  return js.slice(0, a) + [BEGIN, ...lines, ''].join(nl) + js.slice(b);
}

if (require.main === module) {
  const now = fs.readFileSync(OUT, 'utf8');
  const list = icons();
  const next = written(now, list);
  if (process.argv.includes('--check')) {
    if (next !== now) {
      console.error('gen-icons: web/shared/icons.js is behind data/gui/icons; run `node scripts/gen-icons.js`');
      process.exit(1);
    }
    console.log(`gen-icons: ${list.length} icons, web/shared/icons.js holds them all`);
  } else {
    fs.writeFileSync(OUT, next);
    console.log(`gen-icons: wrote ${list.length} icons into web/shared/icons.js`);
  }
}

module.exports = { icons, shapes, standard, written, OPEN };
