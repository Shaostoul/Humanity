#!/usr/bin/env node
// The Keep It Stupid Simple ratchet (docs/design/kiss-pass.md, 2026-11-29): no NEW pub item that
// nothing names.
//
// WHY: rustc's dead_code lint never fires for a `pub` item in a library crate (it might be used by
// another crate), and every crate of ours is a library, so a pub function, type or constant can sit
// unused for months. The first KISS pass found 155 of them (an empty FarmAutomation stub reading a
// config file that never existed, eleven stub modules, a renderer orrery path nothing had called
// since v0.262), all invisible to `just verify`.
//
// WHAT IT COUNTS: every `pub` (or pub(crate)/pub(super)) fn, struct, enum, trait, type, const or
// static under src/ and crates/*/src/ whose NAME appears exactly once in the code (its own
// definition): the Rust, the web's JavaScript and HTML, the shaders, the scripts and the tests are
// all searched, so a name used anywhere, even in a string, counts as used. It cannot see a name used
// only through a macro that builds it, and a common name (`new`, `get`) used elsewhere hides a dead
// one; it is a floor, not a census.
//
// THE KEEP LIST (scripts/unreferenced-keep.json): the unreferenced items kept on purpose, each with
// its reason (dev tooling, a decision listed in kiss-pass.md, a reserved data word). A new
// unreferenced item FAILS until it is used, removed, or added there with a reason. An entry that is
// used or gone again is reported so the list can shrink; it does not fail.
//
// Run: node scripts/check-unreferenced.js   (in `just lints`; about a second, no compile)
//      node scripts/check-unreferenced.js --list   (every unreferenced item, kept or not)
// Its tests: scripts/tests/check-unreferenced.test.js.

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const KEEP_FILE = path.join(__dirname, 'unreferenced-keep.json');
// Where names may be USED (searched), and where pub items are DEFINED (judged).
const SEARCHED = ['src', 'crates', 'tests', 'examples', 'tools', 'web', 'scripts', 'build.rs', 'assets/shaders', 'android'];
const SKIP_DIRS = new Set(['target', 'node_modules', '.git', 'vendor', 'build', '.gradle']);
const CODE_EXT = /\.(rs|js|mjs|cjs|html|wgsl|ts|java|kt)$/;
const ITEM = /^\s*pub(?:\((?:crate|super|in [^)]*)\))?\s+(?:async\s+)?(?:unsafe\s+)?(?:const\s+)?(?:extern\s+"C"\s+)?(fn|struct|enum|trait|type|const|static|union)\s+([A-Za-z_][A-Za-z0-9_]*)/;

function walk(dir, out) {
  let entries;
  try { entries = fs.readdirSync(dir, { withFileTypes: true }); } catch { return out; }
  for (const e of entries) {
    if (SKIP_DIRS.has(e.name)) continue;
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p, out);
    else if (CODE_EXT.test(e.name) && !/\.min\.js$/.test(e.name)) out.push(p);
  }
  return out;
}

/// Every code file under `root`'s searched folders, as { rel, text }.
function readTree(root) {
  const files = [];
  for (const d of SEARCHED) {
    const p = path.join(root, d);
    if (!fs.existsSync(p)) continue;
    if (fs.statSync(p).isFile()) files.push(p); else walk(p, files);
  }
  return files.map(f => ({ rel: path.relative(root, f).replace(/\\/g, '/'), text: fs.readFileSync(f, 'utf8') }));
}

/// The unreferenced pub items of a tree: [{ key: "path::name", rel, line, kind, name }].
function unreferenced(files) {
  const counts = new Map();
  for (const { text } of files) {
    for (const m of text.matchAll(/[A-Za-z_][A-Za-z0-9_]*/g)) counts.set(m[0], (counts.get(m[0]) || 0) + 1);
  }
  const out = [];
  for (const { rel, text } of files) {
    if (!rel.endsWith('.rs') || !(rel.startsWith('src/') || /^crates\/[^/]+\/src\//.test(rel))) continue;
    text.split(/\r?\n/).forEach((l, i) => {
      const m = l.match(ITEM);
      if (!m) return;
      const [, kind, name] = m;
      if (name.startsWith('Java_')) return; // called by the phone app's Java through JNI, by symbol
      if ((counts.get(name) || 0) <= 1) out.push({ key: `${rel}::${name}`, rel, line: i + 1, kind, name });
    });
  }
  return out;
}

/// Compare what was found with the keep list: `fresh` fails, `stale` is only reported.
function judge(foundKeys, keep) {
  const found = new Set(foundKeys);
  return {
    fresh: foundKeys.filter(k => !(k in keep)),
    stale: Object.keys(keep).filter(k => !k.startsWith('_') && !found.has(k)),
  };
}

function main() {
  const keepDoc = JSON.parse(fs.readFileSync(KEEP_FILE, 'utf8'));
  const keep = keepDoc.keep || {};
  const found = unreferenced(readTree(ROOT));
  if (process.argv.includes('--list')) {
    // Every unreferenced item, kept or not: the survey a KISS pass starts from.
    for (const f of found) console.log(`${f.key}${f.key in keep ? '' : '   (NOT KEPT)'}`);
    return;
  }
  const { fresh, stale } = judge(found.map(f => f.key), keep);
  if (stale.length) {
    console.log(`note: ${stale.length} entr${stale.length === 1 ? 'y' : 'ies'} in scripts/unreferenced-keep.json ${stale.length === 1 ? 'is' : 'are'} used or gone now; take ${stale.length === 1 ? 'it' : 'them'} out:`);
    for (const k of stale) console.log(`  ${k}`);
  }
  if (fresh.length) {
    console.log(`FAILED: ${fresh.length} pub item(s) that nothing in the code names (docs/design/kiss-pass.md):`);
    for (const k of fresh) {
      const f = found.find(x => x.key === k);
      console.log(`  ${f.rel}:${f.line}: ${f.kind} ${f.name}`);
    }
    console.log('Use it, remove it, or (only if it is kept on purpose) add "path::name": "why" to scripts/unreferenced-keep.json.');
    process.exit(1);
  }
  console.log(`>> lint ok: check-unreferenced (${found.length} unreferenced pub items, all on the keep list)`);
}

if (require.main === module) main();
module.exports = { unreferenced, judge, ITEM };
