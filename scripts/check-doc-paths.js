#!/usr/bin/env node
/**
 * check-doc-paths.js: a doc may not name a repo file that does not exist (2026-12-16).
 *
 * WHY. Docs are where people and agents learn where code lives, and they act on a path without
 * checking it. On 2026-12-16 a docs audit found 504 backticked repo
 * paths in 161 live docs that resolve to nothing: files renamed (the Media page became Files and
 * FEATURES.md kept the old names), files from before the move to Rust, crates split out, and files
 * a design names but nobody has made yet. The operator, the same day: "a check that fails when a
 * doc names a file that no longer exists or hasn't been made yet".
 *
 * WHAT IT READS. Every `.md` under docs/ and the root README.md, CONTRIBUTING.md and CLAUDE.md,
 * except the records, which say what was true when they were written and are never rewritten:
 * docs/history/, docs/reference/research/, docs/reference/findings/, docs/outreach/posts/ and
 * docs/outreach/applications/, and any doc whose file name carries a date (an audit or assessment
 * of that day). In each, every backticked path that starts with one of the repo's
 * top folders (src/, crates/, data/, web/, scripts/, schemas/, tests/, assets/, app/, ops/, tools/,
 * docs/, android/, mods/, examples/, vendor/).
 *
 * WHAT COUNTS AS THERE. The path itself, or the path with `.rs` (a Rust module is a file or a
 * folder). In a crate's card (docs/crates/<crate>.md) a `src/...` path is also looked for inside
 * that crate. A path git ignores (`git check-ignore`) is a file made at run time on a server or a
 * person's computer (data/relay.db, the keys, the uploads): never flagged. A pattern is never
 * flagged: a path holding `*`, `{`, `<`, `...` or a placeholder segment (NAME, X.html, PAGE-app.js,
 * your_page.rs). A symbol after the path (`file.rs::name`), an anchor or a line number is cut off.
 *
 * WHAT TO DO WHEN IT FAILS. Fix the path to the file as it is now. If the doc names a file on
 * purpose that is not there, say so right after the path, in brackets: `` `src/foo.rs` (planned) ``
 * for a file a plan will make, or (removed), (deleted), (renamed), (gone) for one that went; those
 * are never counted, nor is a path right after "not " ("in `crates/x/src/a.rs`, not `src/a.rs`"). Budgets (scripts/doc-paths-budget.json) hold the docs that already named
 * missing paths on 2026-12-16 at what they had: a doc may only go DOWN, and the check tells you to
 * lower its budget when it does (`--write-budget` writes the counts as they are now, which may only
 * be used when every count went down or stayed).
 *
 * Usage:
 *   node scripts/check-doc-paths.js                 # fail when a doc is over its budget
 *   node scripts/check-doc-paths.js --list [doc]    # every missing path, by doc
 *   node scripts/check-doc-paths.js --write-budget  # lower the budgets to the counts now
 * HOS_ROOT points it at another checkout (scripts/tests/check-doc-paths.test.js).
 */
'use strict';

const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

const ROOT = process.env.HOS_ROOT || path.resolve(__dirname, '..');
const BUDGET_PATH = path.join(ROOT, 'scripts', 'doc-paths-budget.json');
const RECORDS = ['docs/history/', 'docs/reference/research/', 'docs/reference/findings/',
  'docs/outreach/posts/', 'docs/outreach/applications/'];
const ROOT_DOCS = ['README.md', 'CONTRIBUTING.md', 'CLAUDE.md'];
const TOP = 'src|crates|data|web|scripts|schemas|tests|assets|app|ops|tools|docs|android|mods|examples|vendor';
const PATH_RE = new RegExp('`((?:' + TOP + ')/[^`\\s]*)`( \\((?:planned|removed|deleted|renamed|gone)\\b)?', 'g');

function walk(dir, out) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p, out);
    else if (e.name.endsWith('.md')) out.push(p);
  }
  return out;
}

function docs() {
  const all = walk(path.join(ROOT, 'docs'), []).map((p) => path.relative(ROOT, p).split(path.sep).join('/'));
  for (const f of ROOT_DOCS) if (fs.existsSync(path.join(ROOT, f))) all.push(f);
  // A doc whose name carries its date (an audit, a findings note, an assessment) is a record too.
  return all.filter((f) => !RECORDS.some((r) => f.startsWith(r)) && !/\d{4}-\d{2}-\d{2}/.test(path.basename(f))).sort();
}

function isPattern(p) {
  if (/[*{}<>\u2026]|\.\.\./.test(p)) return true;
  // A placeholder segment: NAME, X.html, PAGE-app.js, your_page.rs.
  return p.split('/').some((s) => /^([A-Z][A-Z_]*)([.-][\w.-]+)?$/.test(s) || /^your[_-]/.test(s));
}

function existsAt(p) {
  const bare = p.replace(/\/$/, '');
  return [bare, bare + '.rs'].some((x) => fs.existsSync(path.join(ROOT, x)));
}

/** Missing paths in one doc: [{path, line}], before the git-ignore filter. */
function missingIn(doc) {
  const crate = doc.match(/^docs\/crates\/([a-z0-9-]+)\.md$/);
  const out = [];
  const lines = fs.readFileSync(path.join(ROOT, doc), 'utf8').split(/\r?\n/);
  lines.forEach((text, i) => {
    for (const m of text.matchAll(PATH_RE)) {
      // Marked on purpose, or named as the wrong place ("not `src/ship/`").
      if (m[2] || /\bnot $/.test(text.slice(0, m.index))) continue;
      // A path may carry a symbol (`file.rs::name`), an anchor or a line number after it.
      const p = m[1].replace(/::.*$/, '').replace(/[.,;:)\]]+$/, '').replace(/#.*$/, '').replace(/:\d+(-\d+)?$/, '');
      if (isPattern(p) || existsAt(p)) continue;
      if (crate && p.startsWith('src/') && existsAt('crates/' + crate[1] + '/' + p)) continue;
      out.push({ path: p, line: i + 1 });
    }
  });
  return out;
}

/** The paths git ignores, of those given: files made at run time. */
function ignored(paths) {
  if (!paths.length) return new Set();
  try {
    const res = execFileSync('git', ['check-ignore', '--no-index', '--stdin'], {
      cwd: ROOT, input: paths.join('\n') + '\n', encoding: 'utf8', stdio: ['pipe', 'pipe', 'ignore'],
    });
    return new Set(res.split('\n').filter(Boolean));
  } catch (e) {
    // Exit 1 means none of them is ignored.
    return new Set(e.stdout ? e.stdout.split('\n').filter(Boolean) : []);
  }
}

function scan() {
  const found = new Map();
  for (const d of docs()) {
    const miss = missingIn(d);
    if (miss.length) found.set(d, miss);
  }
  // Asked as written and as a folder (`data/held` names the ignored folder `data/held/`).
  const all = [...new Set([...found.values()].flat().map((m) => m.path))];
  const forms = (p) => [p, p.replace(/\/$/, ''), p.replace(/\/$/, '') + '/'];
  const ign = ignored([...new Set(all.flatMap(forms))]);
  for (const [d, miss] of found) {
    const kept = miss.filter((m) => !forms(m.path).some((f) => ign.has(f)));
    if (kept.length) found.set(d, kept);
    else found.delete(d);
  }
  return found;
}

function readBudget() {
  if (!fs.existsSync(BUDGET_PATH)) return { _comment: '', docs: {} };
  return JSON.parse(fs.readFileSync(BUDGET_PATH, 'utf8'));
}

function main() {
  const args = process.argv.slice(2);
  const found = scan();
  if (args[0] === '--list') {
    for (const [d, miss] of found) {
      if (args[1] && d !== args[1]) continue;
      console.log(d + ' (' + miss.length + ')');
      for (const m of miss) console.log('  ' + m.line + ': ' + m.path);
    }
    return;
  }
  const budget = readBudget();
  if (args[0] === '--write-budget') {
    const next = {};
    for (const [d, miss] of found) {
      const was = budget.docs[d] || 0;
      if (miss.length > was) {
        console.error('check-doc-paths: ' + d + ' has ' + miss.length + ' missing paths, over its budget of ' + was + '; fix them, never raise a budget');
        process.exit(1);
      }
      next[d] = miss.length;
    }
    budget.docs = Object.fromEntries(Object.entries(next).sort(([a], [b]) => a.localeCompare(b)));
    fs.writeFileSync(BUDGET_PATH, JSON.stringify(budget, null, 2) + '\n');
    console.log('check-doc-paths: budgets written, ' + Object.values(next).reduce((a, b) => a + b, 0) + ' missing paths in ' + found.size + ' docs');
    return;
  }
  const over = [];
  const lower = [];
  let total = 0;
  for (const [d, miss] of found) {
    total += miss.length;
    const allowed = budget.docs[d] || 0;
    if (miss.length > allowed) over.push([d, miss, allowed]);
  }
  for (const [d, allowed] of Object.entries(budget.docs)) {
    const now = (found.get(d) || []).length;
    if (now < allowed) lower.push(d + ' ' + allowed + ' -> ' + now);
  }
  for (const [d, miss, allowed] of over) {
    console.error(d + ': ' + miss.length + ' paths that do not exist (budget ' + allowed + '):');
    for (const m of miss) console.error('  line ' + m.line + ': ' + m.path);
  }
  if (over.length) {
    console.error('\ncheck-doc-paths: a doc names files that are not there. Point each at the file as it is now;');
    console.error('a file named on purpose gets (planned), (removed), (deleted), (renamed) or (gone) right after it.');
  }
  if (lower.length) {
    console.error('check-doc-paths: these docs went down, lower their budgets with `node scripts/check-doc-paths.js --write-budget`:\n  ' + lower.join('\n  '));
  }
  console.log('check-doc-paths: ' + total + ' missing paths in ' + found.size + ' docs (budgeted), ' + over.length + ' over budget');
  process.exit(over.length || lower.length ? 1 : 0);
}

module.exports = { scan, docs, isPattern };
if (require.main === module) main();
