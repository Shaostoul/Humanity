#!/usr/bin/env node
// Every source path named in schemas/ must exist.
//
// WHY THIS EXISTS
// schemas/ is what an agent or a contributor reads to learn what a row IS, and
// most of the files explain themselves by pointing at the code that consumes
// them ("Combat system -- crates/humanity-systems/src/combat/ ..."). On 2026-09-15, SIXTEEN of
// the thirty schema files still pointed at `native/src/`, `server/src/` or
// `crates/`, none of which existed then (gone since the unified-binary merge in
// v0.90.0; `crates/` came back with the crate split, below).
//
// CLAUDE.md carries a standing warning about exactly this: an agent that reads
// a stale path writes its edits to a dead location, and it has happened. A
// schema is a high-traffic document for precisely the readers most likely to
// act on a path without checking it.
//
// Four paths survived the mechanical rewrite because the modules themselves had
// moved: `systems/economy.rs` and `systems/inventory.rs` became directories,
// client-side `systems/trading.rs` never existed (trading is relay-side), and
// there is no `construction/csg.rs`. Those were repointed by hand at what is
// actually on disk, which is the part a blind substitution would have got wrong.
//
// THE CRATE SPLIT (2026-11-01, docs/design/crate-split.md) made `crates/` live
// again: the workspace members listed in the root Cargo.toml. Until 2026-12-08
// this script still listed `crates/` as a dead prefix and matched only the
// `src/...` tail of a path, looking for `crates/humanity-systems/src/combat/` at
// the root as `src/combat/`, so `just preflight` failed on 105 CORRECT paths. Now
// each path is read WHOLE and resolved from the repo root, and a `crates/<name>/`
// path must also name a crate the workspace lists (`members` or `exclude`): CLAUDE.md
// says a report of edits in a crate folder the workspace does not list came from
// a stale worktree, so a schema must not send anyone there either.
//
// PROVEN RED: scripts/tests/check-schema-paths.test.js builds a small workspace
// and shows each kind of wrong path named (a missing file, an unlisted crate, a
// pre-v0.90 prefix, a path judged by its tail) and correct paths passing.
//
//   node scripts/check-schema-paths.js
//   node scripts/check-schema-paths.js --docs   # also REPORT on docs/, never fail

const fs = require('fs');
const path = require('path');
const { existsExact } = require('./lib/exact-path');

const DEAD_PREFIXES = ['native/src/', 'server/src/'];
const ALSO_DOCS = process.argv.includes('--docs');

// The crate folders the workspace knows: every `crates/<name>` in the root
// Cargo.toml's [workspace] `members` and `exclude` lists (an excluded crate,
// like the AI engine, is ours too, built on its own).
function workspaceCrates() {
  const toml = fs.readFileSync('Cargo.toml', 'utf8');
  const ws = toml.slice(toml.indexOf('[workspace]'));
  const crates = new Set();
  for (const key of ['members', 'exclude']) {
    const list = ws.match(new RegExp('^' + key + '\\s*=\\s*\\[([^\\]]*)\\]', 'm'));
    for (const m of (list ? list[1] : '').matchAll(/"crates\/([^"\/]+)"/g)) crates.add(m[1]);
  }
  return crates;
}

// Every path in the text that runs through a `src/` folder, taken WHOLE: a run
// of path characters with `src/` at its start or after a `/`. A run that starts
// with `/` is a URL's tail or an absolute path, never one of ours.
function sourcePaths(text) {
  const out = [];
  for (const m of text.match(/[A-Za-z0-9_.\/-]+/g) || []) {
    if (m.startsWith('/')) continue;
    if (!(m.startsWith('src/') || m.includes('/src/'))) continue;
    out.push(m.replace(/[.,;:)\]]+$/, ''));
  }
  return out;
}

// A path in prose may name a file, a directory, or a module whose file and
// directory forms are interchangeable. Resolve generously; the point is to
// catch paths that resolve to NOTHING.
// With exactly this case (scripts/lib/exact-path.js, BUG-530): Windows finds `src/Gui/` for
// `src/gui/`, and Linux CI does not.
function exists(p) {
  return [p, p + '.rs', p.replace(/\/$/, '') + '.rs', p.replace(/\/$/, '')]
    .some(x => existsExact(process.cwd(), x));
}

function scan(file, crates) {
  const out = [];
  const paths = sourcePaths(fs.readFileSync(file, 'utf8'));
  for (const p of paths) {
    const dead = DEAD_PREFIXES.find(d => p.startsWith(d));
    const crate = p.match(/^crates\/([^\/]+)\//);
    if (dead) {
      out.push({ file, path: p, why: dead + ' has not existed since the unified-binary merge (v0.90.0)' });
    } else if (crate && !crates.has(crate[1])) {
      out.push({ file, path: p, why: 'crates/' + crate[1] + ' is not a crate the workspace lists (root Cargo.toml)' });
    } else if (!exists(p)) {
      out.push({ file, path: p, why: 'resolves to nothing on disk' });
    }
  }
  return { out, count: paths.length };
}

function filesIn(dir, filter) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) { out.push(...filesIn(p, filter)); continue; }
    if (filter(p)) out.push(p);
  }
  return out;
}

const crates = workspaceCrates();
const problems = [];
let checked = 0, paths = 0;

for (const f of filesIn('schemas', () => true)) {
  checked++;
  const { out, count } = scan(f, crates);
  paths += count;
  problems.push(...out);
}

if (problems.length) {
  console.log('');
  console.log('Schema files naming a source path that does not exist:');
  for (const p of problems) console.log('  ' + p.file + ': ' + p.path + '  (' + p.why + ')');
  console.log('');
  console.log('  A schema is what somebody reads to learn what a row is. A stale');
  console.log('  path there sends them to edit a file that is not there.');
  console.log('');
}

console.log('Checked ' + paths + ' source paths across ' + checked +
  ' schema files. Unresolved: ' + problems.length);

// docs/ is a different problem and must NOT fail the build, because a doc that
// MENTIONS a dead path is usually doing the right thing: STATUS.md saying those
// directories "no longer exist", 02-ARCHITECTURE.md warning you about agents
// that reference them, SOP.md recording the migration. All 17 live docs that
// matched were read by hand on 2026-09-15 and every one was correct.
//
// So this lists mentions of the pre-v0.90 prefixes and says what they usually
// are. (`crates/` left this list with the crate split: it is live again.)
if (ALSO_DOCS) {
  const docFiles = filesIn('docs', p => p.endsWith('.md') && !p.includes('history'));
  const byFile = new Map();
  for (const f of docFiles) {
    const text = fs.readFileSync(f, 'utf8');
    let n = 0;
    for (const line of text.split(/\r?\n/)) {
      if (DEAD_PREFIXES.some(d => line.includes(d))) n++;
    }
    if (n) byFile.set(f, n);
  }
  console.log('');
  console.log('docs/ mentions of a pre-v0.90 path (listed, never fails; history/ skipped):');
  if (!byFile.size) {
    console.log('  none');
  } else {
    for (const [f, n] of [...byFile].sort((a, b) => b[1] - a[1])) {
      console.log('  ' + String(n).padStart(3) + '  ' + f);
    }
    console.log('');
    console.log('  A mention here is usually CORRECT: a doc recording that those');
    console.log('  directories are gone, or warning you about agents that still');
    console.log('  reference them. Read the line before treating it as rot. Every');
    console.log('  one of these was hand-checked on 2026-09-15 and was correct.');
  }
}

process.exit(problems.length ? 1 : 0);
