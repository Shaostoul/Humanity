#!/usr/bin/env node
// Writes data/fonts/scripts.json, the table that says which bundled Noto file draws each writing
// system (docs/design/typography.md, "Every writing system"; the plan in
// docs/reference/research/2026-12-06-all-scripts/README.md, section 4.5).
//
// WHY A GENERATOR: the table is data (a new script is a row, docs/design/infinite-of-x.md), and a
// person can edit it by hand. This writes the first version, and the next one when the Noto files
// in data/fonts/noto/ change, from the files themselves: it reads each font's character map and
// sorts its characters into Unicode scripts with Node's own Unicode tables (\p{Script=...}), so it
// fetches nothing. The app never runs it; `just test-lib bundled_scripts` checks the table against
// the files it names.
//
// HOW A SCRIPT'S ROWS ARE CHOSEN: the family named after the script comes first (NotoSans<X>, then
// NotoSerif<X> when there is no sans design), unless PRIMARY below names the design that suits an
// interface better (Arabic: the Naskh UI design Android uses for its compact text). Every other
// file that has characters of the script that the rows before it lack follows, in order, so nothing
// a bundled file can draw is left as a box. A file that adds nothing for any script is kept as a
// "style" row (a serif, a looped or an unjoined design): shipped, listed, not used for fallback.
//
// Run: node scripts/fonts-script-table.js [--check]   (--check: exit 1 if the file would change)

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const FONT_DIR = path.join(ROOT, 'data', 'fonts', 'noto');
const OUT = path.join(ROOT, 'data', 'fonts', 'scripts.json');

// Scripts the bundle never answers for: Noto Sans (the main face) draws Latin, Cyrillic and Greek,
// and Chinese, Japanese and Korean come from the computer's own fonts (the plan's section 4.5).
const LEFT_TO_MAIN_FACE = new Set(['Latn', 'Cyrl', 'Grek']);
const SYSTEM_SCRIPTS = ['Hani', 'Hira', 'Kana', 'Hang', 'Bopo'];
// Rows for these scripts are kept to the code points named (the bundle has the rare historic kana,
// hentaigana, that system fonts lack; every other kana comes from the system).
const RANGES = { 'NotoSerifHentaigana-Regular.ttf': ['1B000-1B16F'] };
// The interface design first where the script's own family is not it.
const PRIMARY = {
  Arab: ['NotoNaskhArabicUI-Regular.ttf', 'NotoNaskhArabic-Regular.ttf', 'NotoSansArabic-Regular.ttf'],
  Kits: ['NotoSerifKhitanSmallScript-Regular.ttf'],
  Nshu: ['NotoSansNushu-Regular.ttf'],
};
// Files whose characters are mostly shared symbols (script Common): asked for a symbol no other
// face has, in this order.
const SYMBOL_FILES = [
  'NotoSansSymbols-Regular.ttf',
  'NotoSansSymbols2-Regular.ttf',
  'NotoSansMath-Regular.ttf',
  'NotoMusic-Regular.ttf',
  'NotoZnamennyMusicalNotation-Regular.ttf',
  'NotoSansMayanNumerals-Regular.ttf',
  'NotoSansIndicSiyaqNumbers-Regular.ttf',
  'NotoSerifOttomanSiyaq-Regular.ttf',
];

function cmapCodepoints(buf) {
  const numTables = buf.readUInt16BE(4);
  let cmapOff = -1;
  for (let i = 0; i < numTables; i++) {
    const rec = 12 + i * 16;
    if (buf.toString('latin1', rec, rec + 4) === 'cmap') cmapOff = buf.readUInt32BE(rec + 8);
  }
  const cps = new Set();
  if (cmapOff < 0) return cps;
  const n = buf.readUInt16BE(cmapOff + 2);
  for (let i = 0; i < n; i++) {
    const off = cmapOff + buf.readUInt32BE(cmapOff + 4 + i * 8 + 4);
    const fmt = buf.readUInt16BE(off);
    if (fmt === 12) {
      const groups = buf.readUInt32BE(off + 12);
      for (let g = 0; g < groups; g++) {
        const p = off + 16 + g * 12;
        for (let c = buf.readUInt32BE(p); c <= buf.readUInt32BE(p + 4); c++) cps.add(c);
      }
    } else if (fmt === 4) {
      const segX2 = buf.readUInt16BE(off + 6);
      const ends = off + 14, starts = ends + segX2 + 2, deltas = starts + segX2, ranges = deltas + segX2;
      for (let s = 0; s < segX2 / 2; s++) {
        const end = buf.readUInt16BE(ends + s * 2), start = buf.readUInt16BE(starts + s * 2);
        const delta = buf.readInt16BE(deltas + s * 2), ro = buf.readUInt16BE(ranges + s * 2);
        for (let c = start; c <= end && c !== 0xffff; c++) {
          let gid = ro === 0 ? (c + delta) & 0xffff : buf.readUInt16BE(ranges + s * 2 + ro + (c - start) * 2);
          if (ro !== 0 && gid) gid = (gid + delta) & 0xffff;
          if (gid) cps.add(c);
        }
      }
    }
  }
  return cps;
}

// Every four-letter script code the engine accepts in \p{Script=...}.
function scriptCodes() {
  const A = 'abcdefghijklmnopqrstuvwxyz', out = [];
  for (const a of A.toUpperCase()) for (const b of A) for (const c of A) for (const d of A) {
    const code = a + b + c + d;
    try { new RegExp(`\\p{Script=${code}}`, 'u'); out.push(code); } catch { /* not a script */ }
  }
  // Qaac and Qaai are other names of Copt and Zinh, and Miao the long name of Plrd (the only long
  // name four letters long that is not its own code); Zzzz is "unknown".
  return out.filter(c => !['Qaac', 'Qaai', 'Miao', 'Zzzz'].includes(c));
}

function main() {
  const check = process.argv.includes('--check');
  const codes = scriptCodes();
  const tests = codes.map(code => [code, new RegExp(`^\\p{Script=${code}}$`, 'u')]);
  const scriptOf = cp => {
    const ch = String.fromCodePoint(cp);
    for (const [code, re] of tests) if (re.test(ch)) return code;
    return 'Zzzz';
  };
  const files = fs.readdirSync(FONT_DIR).filter(f => f.endsWith('.ttf')).sort();
  // file -> script -> Set of code points
  const cover = {};
  for (const f of files) {
    const by = {};
    for (const cp of cmapCodepoints(fs.readFileSync(path.join(FONT_DIR, f)))) {
      const s = scriptOf(cp);
      (by[s] = by[s] || new Set()).add(cp);
    }
    cover[f] = by;
  }
  const inRanges = (f, cp) => !RANGES[f] || RANGES[f].some(r => {
    const [a, b] = r.split('-').map(h => parseInt(h, 16));
    return cp >= a && cp <= b;
  });
  const nameOf = f => f.replace(/-Regular\.ttf$/, '');
  // Rank of a file for a script: the plain family first, then the serif, then everything else.
  const rank = (f, s) => {
    const p = PRIMARY[s];
    if (p && p.includes(f)) return p.indexOf(f) - 100;
    const n = nameOf(f);
    if (/^NotoSans[A-Z][A-Za-z]*$/.test(n) && !/(UI|Unjoined|Looped|Eastern|Western|Supplement|Mono)$/.test(n)) return 0;
    if (/^NotoSerif[A-Z][A-Za-z]*$/.test(n) && !/(Display)$/.test(n)) return 1;
    return 2;
  };
  const rows = new Map(files.map(f => [f, { file: f, scripts: [], place: Infinity }]));
  const scripts = [...new Set(files.flatMap(f => Object.keys(cover[f])))]
    .filter(s => !['Zyyy', 'Zinh', 'Zzzz'].includes(s) && !LEFT_TO_MAIN_FACE.has(s)).sort();
  for (const s of scripts) {
    const system = SYSTEM_SCRIPTS.includes(s);
    const candidates = files
      .filter(f => cover[f][s] && (!system || RANGES[f]))
      .sort((a, b) => rank(a, s) - rank(b, s) || cover[b][s].size - cover[a][s].size || a.localeCompare(b));
    const have = new Set();
    for (const f of candidates) {
      const adds = [...cover[f][s]].filter(cp => !have.has(cp) && inRanges(f, cp));
      // A file joins a script's rows when it adds a real share of the script (or is the first);
      // a stray letter or two in another script's font (shared digits, a borrowed sign) does not.
      if (have.size === 0 ? adds.length > 0 : adds.length >= 1 && (rank(f, s) <= 1 || adds.length >= 8 || PRIMARY[s])) {
        const row = rows.get(f);
        // A row's place is its earliest position in any script's list: every script's rows are
        // then written in that script's order.
        const index = [...rows.values()].filter(r => r.scripts.includes(s)).length;
        row.place = Math.min(row.place, index);
        row.scripts.push(s);
        adds.forEach(cp => have.add(cp));
      }
    }
  }
  for (const f of SYMBOL_FILES) if (rows.has(f)) rows.get(f).scripts.push('Zyyy');
  const out = [...rows.values()].map(r => {
    const row = { file: r.file, scripts: r.scripts, use: r.scripts.length ? 'fallback' : 'style' };
    if (RANGES[r.file]) row.ranges = RANGES[r.file];
    if (!r.scripts.length) {
      row.scripts = Object.entries(cover[r.file]).filter(([s]) => !['Zyyy', 'Zinh', 'Zzzz'].includes(s))
        .sort((a, b) => b[1].size - a[1].size).slice(0, 1).map(([s]) => s);
    }
    return row;
  });
  // Each script's first row before its second, its second before its third (a row's place), then the
  // symbol files in their own order, then the style rows.
  const place = f => rows.get(f).place;
  const ordered = [
    ...out.filter(r => r.use === 'fallback' && !r.scripts.includes('Zyyy'))
      .sort((a, b) => place(a.file) - place(b.file) || a.file.localeCompare(b.file)),
    ...SYMBOL_FILES.map(f => out.find(r => r.file === f)).filter(Boolean),
    ...out.filter(r => r.use === 'style'),
  ];
  const seen = new Set();
  const final = ordered.filter(r => !seen.has(r.file) && seen.add(r.file));
  const lines = final.map(r => '    ' + JSON.stringify(r));
  const text = [
    '{',
    '  "about": "Which bundled font draws each writing system. Rows are asked in order: for a character no configured face has, the first fallback row listing its Unicode script (ISO 15924 code; Zyyy = shared symbols) whose file has the character draws it. A style row is shipped and listed but not used for fallback. Scripts in system_scripts come from the computer\'s own fonts unless a row with ranges covers the character. Written by scripts/fonts-script-table.js from the files in data/fonts/noto/; checked by the bundled_scripts tests in src/gui/fonts/bundled.rs. docs/design/typography.md.",',
    '  "folder": "noto",',
    `  "system_scripts": ${JSON.stringify(SYSTEM_SCRIPTS)},`,
    '  "fonts": [',
    lines.join(',\n'),
    '  ]',
    '}',
    '',
  ].join('\n');
  const old = fs.existsSync(OUT) ? fs.readFileSync(OUT, 'utf8').replace(/\r\n/g, '\n') : '';
  if (check) {
    if (old !== text) { console.error('data/fonts/scripts.json is out of date: node scripts/fonts-script-table.js'); process.exit(1); }
    console.log('data/fonts/scripts.json is current');
    return;
  }
  fs.writeFileSync(OUT, text);
  const fallback = final.filter(r => r.use === 'fallback');
  const covered = new Set(fallback.flatMap(r => r.scripts));
  const missing = codes.filter(c => !covered.has(c) && !LEFT_TO_MAIN_FACE.has(c) && !SYSTEM_SCRIPTS.includes(c) && c !== 'Zinh' && c !== 'Zyyy');
  console.log(`${final.length} rows (${fallback.length} fallback, ${final.length - fallback.length} style), ${covered.size} scripts`);
  console.log('scripts this engine knows that no bundled file draws:', missing.join(' ') || 'none');
}

main();
