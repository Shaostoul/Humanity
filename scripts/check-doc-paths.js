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
 * docs/outreach/applications/, docs/design/kiss-pass.md (the ledger of what was deleted, so it names
 * deleted files by design), and any doc whose file name carries a date (an audit or assessment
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
 * THE SAME ANSWER ON WINDOWS AND LINUX (2026-12-17). Until then this PC said 0 missing paths on a
 * tree where Linux CI found two, for two reasons, both fixed here:
 * - The folder form was asked with a trailing slash (`tools/list/`). A Windows checkout writes
 *   .gitignore with CRLF line endings (core.autocrlf), and git reads each `\r\n` blank line as an
 *   EMPTY pattern, which matches any path whose last part is empty: every `x/` came back ignored,
 *   so every missing path was dropped. A folder is now asked through a name inside it
 *   (`data/held/<probe>`), which git answers by the folder's own rule (`data/held/`), and no path
 *   sent to git ends in a slash.
 * - Windows (and macOS) find a file whatever the case of its name, and git there ignores case too
 *   (core.ignorecase). A path is now there only when every part of it matches a name in its folder
 *   exactly, and git is asked with core.ignorecase=false, as on Linux.
 * scripts/tests/check-doc-paths.test.js holds both, on every system.
 *
 * WHAT TO DO WHEN IT FAILS. Fix the path to the file as it is now. If the doc names a file on
 * purpose that is not there, say so right after the path, in brackets: `` `src/foo.rs` (planned) ``
 * for a file a plan will make, or (removed), (deleted), (renamed), (moved), (gone) for one that went,
 * (never made) for one a header or plan named that was never written, (inside the APK) and the like
 * for a path inside something else; those are never counted, nor is a path right after "not ",
 * "no ", "old ", "then ", "once ", "formerly ", "future ", "upstream ", "removed ", "deleted " or
 * "retired " ("in `crates/x/src/a.rs`, not `src/a.rs`"; "the old `src/a.rs` is now ..."; "rav1d's
 * upstream `src/cdef.rs`"). A design doc that names
 * the files its plan will make, many times over, lists them once instead, in a comment anywhere in
 * the doc: `<!-- planned files: data/a.ron src/b.rs -->` (one or more such comments, paths split by
 * spaces). Those paths are not counted in that doc, and once one of them EXISTS the check fails until
 * it is taken off the list, so the list always says what is still to be made.
 *
 * NO BUDGET. The 504 paths found on 2026-12-16 were all fixed, marked or listed the same day
 * (repointed, marked removed, or put on a design's planned list), so the per-doc budget that held
 * them while that went on was removed (CLAUDE.md, Keep It Stupid Simple): one missing path fails.
 *
 * Usage:
 *   node scripts/check-doc-paths.js                 # fail when any doc names a missing path
 *   node scripts/check-doc-paths.js --list [doc]    # every missing path, by doc
 * HOS_ROOT points it at another checkout (scripts/tests/check-doc-paths.test.js).
 */
'use strict';

const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

const ROOT = process.env.HOS_ROOT || path.resolve(__dirname, '..');
const RECORDS = ['docs/history/', 'docs/reference/research/', 'docs/reference/findings/',
  'docs/outreach/posts/', 'docs/outreach/applications/', 'docs/design/kiss-pass.md'];
const ROOT_DOCS = ['README.md', 'CONTRIBUTING.md', 'CLAUDE.md'];
const TOP = 'src|crates|data|web|scripts|schemas|tests|assets|app|ops|tools|docs|android|mods|examples|vendor';
const PATH_RE = new RegExp('`((?:' + TOP + ')/[^`\\s]*)`( \\((?:planned|removed|deleted|renamed|moved|gone|never|inside)\\b)?', 'g');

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
  // A placeholder segment: NAME, X.html, PAGE-app.js, your_page.rs, x.webm, 2026-..-topic.md.
  return p.split('/').some((s) => /^([A-Z][A-Z_]*)([.-][\w.-]+)?$/.test(s) || /^your[_-]/.test(s)
    || /^x\.\w+$/.test(s) || /(^|-)\.\.(-|$)/.test(s));
}

// Each folder's names, read once in this run (the tree does not change while the check reads it;
// nothing is kept after the run). Reading them again for every path made the check 5x slower.
const NAMES = new Map();
function namesIn(dir) {
  if (!NAMES.has(dir)) {
    let names = null;
    try { names = new Set(fs.readdirSync(dir)); } catch { /* not a folder: nothing inside */ }
    NAMES.set(dir, names);
  }
  return NAMES.get(dir);
}

/** Whether a repo path is there with exactly this case, part by part: fs.existsSync ignores case on
 *  Windows and macOS, where `src/Gui/mod.rs` would pass that Linux CI fails. */
function existsExact(rel) {
  let dir = ROOT;
  for (const part of rel.split('/')) {
    const names = namesIn(dir);
    if (!names || !names.has(part)) return false;
    dir = path.join(dir, part);
  }
  return true;
}

function existsAt(p) {
  const bare = p.replace(/\/$/, '');
  return [bare, bare + '.rs'].some((x) => fs.existsSync(path.join(ROOT, x)) && existsExact(x));
}

const PLANNED_RE = /<!--\s*planned files:([^]*?)-->/g;

/** The files a doc lists as planned, in its `<!-- planned files: ... -->` comments. */
function plannedIn(body) {
  const out = new Set();
  for (const m of body.matchAll(PLANNED_RE)) for (const p of m[1].split(/\s+/)) if (p) out.add(p.replace(/^`|`$/g, ''));
  return out;
}

/** Planned files that exist now, per doc: the list must lose them. */
function builtPlanned() {
  const out = [];
  for (const d of docs()) {
    for (const p of plannedIn(fs.readFileSync(path.join(ROOT, d), 'utf8'))) if (existsAt(p)) out.push(d + ': ' + p);
  }
  return out;
}

/** Missing paths in one doc: [{path, line}], before the git-ignore filter. */
function missingIn(doc) {
  const crate = doc.match(/^docs\/crates\/([a-z0-9-]+)\.md$/);
  const out = [];
  const body = fs.readFileSync(path.join(ROOT, doc), 'utf8');
  const planned = plannedIn(body);
  const lines = body.split(/\r?\n/);
  lines.forEach((text, i) => {
    for (const m of text.matchAll(PATH_RE)) {
      // Marked on purpose, or named as the wrong place ("not `src/ship/`").
      if (m[2] || /\b(?:not|no|old|then|once|formerly|future|upstream|removed|deleted|retired) $/.test(text.slice(0, m.index))) continue;
      // A path may carry a symbol (`file.rs::name`), an anchor or a line number after it.
      const p = m[1].replace(/::.*$/, '').replace(/[.,;:)\]]+$/, '').replace(/#.*$/, '').replace(/:\d+(-\d+)?(,\d+(-\d+)?)*$/, '');
      if (isPattern(p) || existsAt(p) || planned.has(p) || planned.has(p.replace(/\/$/, ''))) continue;
      if (crate && p.startsWith('src/') && existsAt('crates/' + crate[1] + '/' + p)) continue;
      out.push({ path: p, line: i + 1 });
    }
  });
  return out;
}

/** The paths git ignores, of those given: files made at run time. No path may end in a slash (the
 *  CRLF empty pattern matches every one, see the header); case counts, as on Linux. */
function ignored(paths) {
  if (!paths.length) return new Set();
  try {
    const res = execFileSync('git', ['-c', 'core.ignorecase=false', 'check-ignore', '--no-index', '--stdin'], {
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
  // Asked as a file and as a folder, the folder through a name inside it (`data/held` names the
  // ignored folder `data/held/`, which git answers for `data/held/<probe>`), never with a trailing
  // slash: a CRLF .gitignore makes git call every `x/` ignored (the header).
  const all = [...new Set([...found.values()].flat().map((m) => m.path))];
  const forms = (p) => { const bare = p.replace(/\/$/, ''); return [bare, bare + '/check-doc-paths-probe']; };
  const ign = ignored([...new Set(all.flatMap(forms))]);
  for (const [d, miss] of found) {
    const kept = miss.filter((m) => !forms(m.path).some((f) => ign.has(f)));
    if (kept.length) found.set(d, kept);
    else found.delete(d);
  }
  return found;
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
  let total = 0;
  for (const [d, miss] of found) {
    total += miss.length;
    console.error(d + ': ' + miss.length + ' paths that do not exist:');
    for (const m of miss) console.error('  line ' + m.line + ': ' + m.path);
  }
  if (total) {
    console.error('\ncheck-doc-paths: a doc names files that are not there. Point each at the file as it is now;');
    console.error('a file named on purpose gets (planned), (removed), (deleted), (renamed), (moved), (gone) or (never made) right after it,');
    console.error('or goes on the doc\'s `<!-- planned files: ... -->` list.');
  }
  const built = builtPlanned();
  if (built.length) {
    console.error('check-doc-paths: these planned files exist now; take each off its doc\'s `<!-- planned files: -->` list:\n  ' + built.join('\n  '));
  }
  console.log('check-doc-paths: ' + total + ' missing paths, ' + built.length + ' planned files already built');
  process.exit(total || built.length ? 1 : 0);
}

module.exports = { scan, docs, isPattern };
if (require.main === module) main();
