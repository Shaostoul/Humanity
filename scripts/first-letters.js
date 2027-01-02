#!/usr/bin/env node
// Writes data/fonts/noto-cjk-first/NotoSansCJK-First.otf: the Chinese and Japanese letters that are in
// the app from the first second.
//
//   node scripts/first-letters.js           write the file
//   node scripts/first-letters.js --check   say which letters of our own texts it lacks; fails above 10
//
// WHY. The whole collection (data/fonts/noto-cjk/, 19 MB) comes after a computer's small first download
// (scripts/lib/release-files.js, LETTERS). Until it is there the computer's own letters are used. Windows
// and a Mac always have some; a Linux may have none, and without the internet none come. There these are
// drawn (src/gui/fonts/bundled.rs, `FirstLetters`), so that the list of languages and every page of the app
// in Chinese and Japanese never show empty boxes.
//
// WHICH. Every letter our own Chinese and Japanese texts are written with (data/i18n/zh*, ja*), all kana,
// and the 3,755 most used Chinese characters (level 1 of GB 2312, as Node's own decoder knows them), so a
// new sentence rarely needs this to run again. All in the collection's simplified Chinese design: one small
// file, and a Japanese reader without letters of their own reads Chinese shapes until the rest has come.
//
// HOW. A letter's drawing is copied stroke for stroke out of the collection (its CFF table, Adobe Technical
// Notes 5176 and 5177). A drawing there calls pieces shared with other letters; here the pieces are written
// out in their place, so that nothing else has to come along. The Rust test
// `first_letters_are_the_collections_own` compares every outline with the collection's.
//
// Noto Sans CJK is under the SIL Open Font License 1.1, which allows a changed copy under the same licence;
// its text stands beside the file, and no reserved font name is declared
// (docs/reference/findings/2026-12-13-noto-sans-cjk.md).
'use strict';

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const FROM = path.join(ROOT, 'data', 'fonts', 'noto-cjk');
const TO = path.join(ROOT, 'data', 'fonts', 'noto-cjk-first');
const FILE = 'NotoSansCJK-First.otf';
/** The collection's simplified Chinese face (data/fonts/scripts.json, zh-Hans). */
const FACE = 2;
const ALLOWED_MISSING = 10;

const isLetter = (n) => (n >= 0x2e80 && n <= 0xffef && !(n >= 0xac00 && n <= 0xdfff) && !(n >= 0xe000 && n <= 0xf8ff) && !(n >= 0xfe00 && n <= 0xfe0f)) || (n >= 0x20000 && n <= 0x3ffff);

/** The letters our own Chinese and Japanese texts are written with. */
function ourLetters() {
  const out = new Set();
  const read = (p) => { for (const c of fs.readFileSync(p, 'utf8')) if (isLetter(c.codePointAt(0))) out.add(c.codePointAt(0)); };
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) walk(p); else if (/\.(json|md)$/.test(e.name)) read(p);
    }
  };
  for (const l of ['zh', 'ja']) {
    read(path.join(ROOT, 'data', 'i18n', `${l}.json`));
    const folder = path.join(ROOT, 'data', 'i18n', l);
    if (fs.existsSync(folder)) walk(folder);
  }
  return out;
}

/** Our own, all kana with their marks, and the most used Chinese characters. */
function wantedLetters() {
  const out = ourLetters();
  for (let n = 0x3001; n <= 0x30ff; n++) out.add(n);
  const gb = new TextDecoder('gb2312');
  for (let row = 0xb0; row <= 0xd7; row++) {
    for (let at = 0xa1; at <= 0xfe; at++) {
      const c = gb.decode(Uint8Array.of(row, at));
      if ([...c].length === 1 && c !== '\ufffd') out.add(c.codePointAt(0));
    }
  }
  return out;
}

/** A font's tables by name, for face `face` of a collection or a font alone. */
function tablesOf(buf, face) {
  const at = buf.toString('latin1', 0, 4) === 'ttcf' ? buf.readUInt32BE(12 + 4 * face) : 0;
  const out = {};
  for (let i = 0; i < buf.readUInt16BE(at + 4); i++) {
    const r = at + 12 + 16 * i, from = buf.readUInt32BE(r + 8);
    out[buf.toString('latin1', r, r + 4)] = buf.subarray(from, from + buf.readUInt32BE(r + 12));
  }
  return out;
}

/** Code point -> glyph number, from the map's format 12 part. */
function letterMap(cmap) {
  for (let i = 0; i < cmap.readUInt16BE(2); i++) {
    const at = cmap.readUInt32BE(4 + 8 * i + 4);
    if (cmap.readUInt16BE(at) !== 12) continue;
    const out = new Map();
    for (let g = 0; g < cmap.readUInt32BE(at + 12); g++) {
      const r = at + 16 + 12 * g, first = cmap.readUInt32BE(r), last = cmap.readUInt32BE(r + 4), glyph = cmap.readUInt32BE(r + 8);
      for (let n = first; n <= last; n++) out.set(n, glyph + n - first);
    }
    return out;
  }
  throw new Error('the font has no map of format 12');
}

// ---- CFF: lists (INDEX) and dictionaries (DICT) ----

/** The entries of the list at `at`, and where it ends. */
function readIndex(b, at) {
  const count = b.readUInt16BE(at);
  if (!count) return { items: [], end: at + 2 };
  const size = b[at + 2], base = at + 3 + (count + 1) * size - 1;
  const off = (i) => b.readUIntBE(at + 3 + i * size, size);
  const items = [];
  for (let i = 0; i < count; i++) items.push(b.subarray(base + off(i), base + off(i + 1)));
  return { items, end: base + off(count) };
}

function writeIndex(items) {
  if (!items.length) return Buffer.from([0, 0]);
  const total = items.reduce((n, i) => n + i.length, 1);
  const size = total < 0x100 ? 1 : total < 0x10000 ? 2 : total < 0x1000000 ? 3 : 4;
  const head = Buffer.alloc(3 + (items.length + 1) * size);
  head.writeUInt16BE(items.length, 0);
  head[2] = size;
  let off = 1;
  items.forEach((it, i) => { head.writeUIntBE(off, 3 + i * size, size); off += it.length; });
  head.writeUIntBE(off, 3 + items.length * size, size);
  return Buffer.concat([head, ...items]);
}

/** A dictionary as [operator, its numbers, the bytes the numbers were written with], in order. */
function readDict(b) {
  const out = [];
  let nums = [], from = 0, i = 0;
  while (i < b.length) {
    const c = b[i];
    if (c <= 21) {
      const op = c === 12 ? 1200 + b[i + 1] : c;
      out.push([op, nums, b.subarray(from, i)]);
      i += c === 12 ? 2 : 1;
      nums = []; from = i;
    } else if (c === 28) { nums.push(b.readInt16BE(i + 1)); i += 3; }
    else if (c === 29) { nums.push(b.readInt32BE(i + 1)); i += 5; }
    else if (c === 30) { i++; while ((b[i] & 15) !== 15 && b[i] >> 4 !== 15) i++; i++; nums.push(NaN); }
    else if (c <= 246) { nums.push(c - 139); i++; }
    else if (c <= 250) { nums.push((c - 247) * 256 + b[i + 1] + 108); i += 2; }
    else { nums.push(-(c - 251) * 256 - b[i + 1] - 108); i += 2; }
  }
  return out;
}

const five = (n) => { const b = Buffer.alloc(5); b[0] = 29; b.writeInt32BE(n, 1); return b; };
const operator = (op) => Buffer.from(op >= 1200 ? [12, op - 1200] : [op]);
/** A dictionary written again, with `set` (operator -> numbers) in place of what stood there. */
const writeDict = (rows, set) => Buffer.concat(rows.flatMap(([op, , raw]) => [set[op] ? Buffer.concat(set[op].map(five)) : raw, operator(op)]));

/** One letter's drawing with every shared piece written out in its place. */
function wholeDrawing(drawing, own, shared) {
  const bias = (list) => (list.length < 1240 ? 107 : list.length < 33900 ? 1131 : 32768);
  const out = [];
  // Each number waiting for its operator: [its value, where it begins in `out`].
  let stack = [], stems = 0, done = false;
  const run = (b) => {
    let i = 0;
    const number = (value, bytes) => { stack.push([value, out.length]); for (let k = 0; k < bytes; k++) out.push(b[i + k]); i += bytes; };
    while (i < b.length && !done) {
      const c = b[i];
      if (c === 28) number(b.readInt16BE(i + 1), 3);
      else if (c === 255) number(b.readInt32BE(i + 1) / 65536, 5);
      else if (c >= 251) number(-(c - 251) * 256 - b[i + 1] - 108, 2);
      else if (c >= 247) number((c - 247) * 256 + b[i + 1] + 108, 2);
      else if (c >= 32) number(c - 139, 1);
      else if (c === 10 || c === 29) {
        const list = c === 10 ? own : shared, [n, at] = stack.pop();
        out.length = at;
        run(list[n + bias(list)]);
        i++;
      } else if (c === 11) return;
      else {
        if (c === 1 || c === 3 || c === 18 || c === 23 || c === 19 || c === 20) stems += stack.length >> 1;
        let bytes = 1;
        if (c === 12) { if (b[i + 1] < 34 || b[i + 1] > 37) throw new Error(`an operator this does not know: 12 ${b[i + 1]}`); bytes = 2; }
        if (c === 19 || c === 20) bytes += (stems + 7) >> 3;
        for (let k = 0; k < bytes; k++) out.push(b[i + k]);
        i += bytes;
        stack = [];
        if (c === 14) done = true;
      }
    }
  };
  run(drawing);
  return Buffer.from(out);
}

/** A CFF table with only `glyphs`, numbered in that order. */
function smallCff(b, glyphs) {
  const names = readIndex(b, b[2]), tops = readIndex(b, names.end), strings = readIndex(b, tops.end), shared = readIndex(b, strings.end).items;
  const top = readDict(tops.items[0]);
  const of = (op) => top.find((r) => r[0] === op)[1][0];
  const drawings = readIndex(b, of(17)).items;
  const styles = readIndex(b, of(1236)).items.map((it) => {
    const dict = readDict(it), [size, at] = dict.find((r) => r[0] === 18)[1], priv = readDict(b.subarray(at, at + size)), subrs = priv.find((r) => r[0] === 19);
    return { dict, priv: priv.filter((r) => r[0] !== 19), own: subrs ? readIndex(b, at + subrs[1][0]).items : [] };
  });
  const sel = of(1237);
  const styleOf = new Uint8Array(drawings.length);
  if (b[sel] === 0) b.copy(styleOf, 0, sel + 1, sel + 1 + drawings.length);
  else if (b[sel] === 3) {
    for (let i = 0; i < b.readUInt16BE(sel + 1); i++) { const r = sel + 3 + 3 * i; styleOf.fill(b[r + 2], b.readUInt16BE(r), b.readUInt16BE(r + 3)); }
  } else throw new Error(`styles in a form this does not know: ${b[sel]}`);

  const n = glyphs.length;
  const range = Buffer.from([2, 0, 1, 0, 0]); // the letters' own numbers: 1, 2, 3 ...
  range.writeUInt16BE(n - 2, 3);
  const select = Buffer.from([0, ...glyphs.map((g) => styleOf[g])]);
  const drawn = writeIndex(glyphs.map((g) => wholeDrawing(drawings[g], styles[styleOf[g]].own, shared)));
  const privs = styles.map((s) => writeDict(s.priv, {}));
  const array = (at) => { let p = at; return writeIndex(styles.map((s, i) => { const d = writeDict(s.dict, { 18: [privs[i].length, p] }); p += privs[i].length; return d; })); };
  const write = (set) => Buffer.concat([b.subarray(0, names.end), writeIndex([writeDict(top, set)]), b.subarray(tops.end, strings.end), writeIndex([])]);
  // Every number that is a place is written in five bytes, so the lengths are known before the places are.
  const head = write({ 15: [0], 17: [0], 1234: [0], 1236: [0], 1237: [0] }).length;
  const at = { charset: head, select: head + range.length };
  at.drawn = at.select + select.length;
  at.array = at.drawn + drawn.length;
  const list = array(at.array + array(0).length);
  return Buffer.concat([write({ 15: [at.charset], 17: [at.drawn], 1234: [n], 1236: [at.array], 1237: [at.select] }), range, select, drawn, list, ...privs]);
}

/** A font file of `tables`, its check sums in place. */
function fontFile(tables) {
  const sum = (b) => { let s = 0; const p = Buffer.concat([b, Buffer.alloc((4 - (b.length % 4)) % 4)]); for (let i = 0; i < p.length; i += 4) s = (s + p.readUInt32BE(i)) >>> 0; return s; };
  const names = Object.keys(tables).sort(), n = names.length, top = 2 ** Math.floor(Math.log2(n));
  const head = Buffer.alloc(12 + 16 * n);
  head.write('OTTO', 0, 'latin1');
  [n, top * 16, Math.log2(top), (n - top) * 16].forEach((v, i) => head.writeUInt16BE(v, 4 + 2 * i));
  let at = head.length, headAt = 0;
  const parts = [head];
  names.forEach((name, i) => {
    const t = tables[name], r = 12 + 16 * i;
    if (name === 'head') headAt = at;
    head.write(name, r, 'latin1');
    [sum(t), at, t.length].forEach((v, k) => head.writeUInt32BE(v, r + 4 + 4 * k));
    parts.push(t, Buffer.alloc((4 - (t.length % 4)) % 4));
    at += t.length + ((4 - (t.length % 4)) % 4);
  });
  const out = Buffer.concat(parts);
  out.writeUInt32BE((0xb1b0afba - sum(out)) >>> 0, headAt + 8);
  return out;
}

function build() {
  const from = tablesOf(fs.readFileSync(path.join(FROM, 'NotoSansCJK-Regular.ttc')), FACE);
  const map = letterMap(from.cmap);
  const letters = [...wantedLetters()].filter((n) => map.has(n)).sort((a, b) => a - b);
  const glyphs = [0, ...new Set(letters.map((n) => map.get(n)))];
  const number = new Map(glyphs.map((g, i) => [g, i]));

  // The map: runs of letters whose numbers follow each other.
  const runs = [];
  for (const n of letters) {
    const g = number.get(map.get(n)), last = runs[runs.length - 1];
    if (last && n === last[1] + 1 && g === last[2] + n - last[0]) last[1] = n; else runs.push([n, n, g]);
  }
  const cmap = Buffer.alloc(12 + 16 + 12 * runs.length);
  cmap.writeUInt16BE(1, 2); cmap.writeUInt16BE(3, 4); cmap.writeUInt16BE(10, 6); cmap.writeUInt32BE(12, 8);
  cmap.writeUInt16BE(12, 12); cmap.writeUInt32BE(16 + 12 * runs.length, 16); cmap.writeUInt32BE(runs.length, 24);
  runs.forEach((r, i) => r.forEach((v, k) => cmap.writeUInt32BE(v, 28 + 12 * i + 4 * k)));

  // Each letter's width and left edge.
  const wide = from.hhea.readUInt16BE(34), hmtx = Buffer.alloc(4 * glyphs.length);
  glyphs.forEach((g, i) => {
    hmtx.writeUInt16BE(from.hmtx.readUInt16BE(4 * Math.min(g, wide - 1)), 4 * i);
    hmtx.writeInt16BE(from.hmtx.readInt16BE(g < wide ? 4 * g + 2 : 4 * wide + 2 * (g - wide)), 4 * i + 2);
  });
  const hhea = Buffer.from(from.hhea), maxp = Buffer.from(from.maxp), head = Buffer.from(from.head), post = Buffer.from(from.post.subarray(0, 32));
  hhea.writeUInt16BE(glyphs.length, 34);
  maxp.writeUInt16BE(glyphs.length, 4);
  head.writeUInt32BE(0, 8);
  post.writeUInt32BE(0x00030000, 0);
  return fontFile({ 'CFF ': smallCff(from['CFF '], glyphs), 'OS/2': from['OS/2'], cmap, head, hhea, hmtx, maxp, name: from.name, post });
}

function main() {
  const file = path.join(TO, FILE);
  if (process.argv.includes('--check')) {
    const has = letterMap(tablesOf(fs.readFileSync(file), 0).cmap), whole = letterMap(tablesOf(fs.readFileSync(path.join(FROM, 'NotoSansCJK-Regular.ttc')), FACE).cmap);
    const missing = [...ourLetters()].filter((n) => whole.has(n) && !has.has(n));
    if (missing.length) console.log(`first-letters: ${missing.length} letters of our own texts are not in ${FILE}: ${String.fromCodePoint(...missing.slice(0, 40))}`);
    if (missing.length > ALLOWED_MISSING) { console.error('Run: node scripts/first-letters.js'); process.exit(1); }
    console.log(`first-letters: ok (${has.size} letters)`);
    return;
  }
  const out = build();
  fs.mkdirSync(TO, { recursive: true });
  fs.writeFileSync(file, out);
  fs.copyFileSync(path.join(FROM, 'OFL.txt'), path.join(TO, 'OFL.txt'));
  console.log(`first-letters: wrote ${path.relative(ROOT, file)} (${(out.length / 1024).toFixed(0)} KB, ${letterMap(tablesOf(out, 0).cmap).size} letters)`);
}

module.exports = { build, ourLetters, wholeDrawing };
if (require.main === module) main();
