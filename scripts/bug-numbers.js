#!/usr/bin/env node
// bug-numbers: a new bug gets its BUG number when its work lands on main, not when the work starts.
//
//   node scripts/bug-numbers.js             number the placeholders in the commits about to be pushed
//   node scripts/bug-numbers.js --dry-run   say what it would assign, change nothing
//   node scripts/bug-numbers.js --check     the guard: main holds no placeholder, and docs/BUGS.md
//                                           heads no two entries with one number (`just lints`, and
//                                           the check job of .github/workflows/verify.yml)
//   options: --remote <name> (origin), --branch <name> (main), --ref <ref> (--check: the tree to judge)
//
// THE FAILURE IT CLOSES (2026-12-20). Seven sessions worked in parallel, in worktrees and in the
// shared checkout C:\Humanity. Each took "the next free BUG number" from main when it STARTED a fix
// and landed hours later: in one afternoon BUG-570 was claimed twice, 571 three times and 578
// twice, and the orchestrator had to hand numbers out by message. The operator: "What can we do to
// prevent this from happening?" A number is now taken at the one moment nobody else can take it:
// right before the push, from main as it is then.
//
// THE PLACEHOLDER. While working, a session writes BUG-NEW for its first new bug and BUG-NEW-2,
// BUG-NEW-3 for more in the same change, everywhere the number goes: the `## BUG-NEW: <what broke>`
// heading in docs/BUGS.md, comments, test doc strings, other docs, the commit message. In names it
// is BUG_NEW (a constant: BUG_NEW_ROUTE) or bug_new (a function or a fixture string:
// fn bug_new_holds_its_line); each form keeps its own shape (BUG-582, BUG_582, bug_582). The same
// suffix is the same bug in every form. File NAMES may not carry it (a rename is not a text edit).
// Each placeholder must head exactly one entry in docs/BUGS.md, so a number never goes out that the
// list does not record, and two changes that each wrote BUG-NEW cannot be numbered as one.
//
// WHAT A RUN DOES. It fetches main, reads the highest `## BUG-N` (or `### BUG-N`) heading in main's
// docs/BUGS.md and in HEAD's, and gives the placeholders the next numbers: BUG-NEW first, then
// BUG-NEW-2 and so on by suffix (not by where each first appears, which would depend on file names;
// by suffix, a session knows its numbers' order before the run). It rewrites only the commits about
// to be pushed (origin/main..HEAD, along HEAD's first parents), only in the files those commits
// change, and their messages; author, committer and dates are kept. A number main took meanwhile (a
// rerun after a rejected push and a rebase that kept both entries) is moved too: a heading the
// session added whose number main's list also heads gets the next free number, on the lines the
// session added only, so main's entry and every line main had stay as they were. A numbered entry
// already on main is never renumbered: one whose heading the session changed (OPEN to FIXED) is the
// same bug, so only a heading more than the push started from counts as added (2026-12-22).
//
// THE SHARED CHECKOUT. C:\Humanity holds other sessions' uncommitted and staged edits, sometimes in
// the very file being numbered (their own BUG-NEW entry under yours). So the working tree and the
// index are never rewritten from the new commit: the difference between the old commit and the new
// one is applied to them as a patch (git apply, which keeps CRLF working files CRLF), touching only
// the lines that changed. If another session's uncommitted edit sits on one of those lines, nothing
// at all is changed and the run says which file.
//
// MERGES. Each commit on HEAD's first-parent line is rewritten with its other parents kept, so a
// pull request merged with --no-ff stays a merge of the request's own commits; those commits' own
// messages keep their placeholder (they are history; the merge and the tree carry the numbers). A
// merge that brings placeholders in must be the only commit in the run that brings any: two pull
// requests merged before numbering each wrote BUG-NEW for a different bug, and one number for both
// would be wrong, so that is refused (number each merge before the next).
//
// EXPLANATIONS. A passage that explains the placeholder (docs/BUGS.md's top, docs/ai/builds.md)
// sits between two comment lines, the first starting with bug-numbers:off and the second with
// bug-numbers:on (`<!-- bug-numbers:off -->` in Markdown, `# bug-numbers:on` in the Justfile, `//`
// in code). Lines from the first through the second are neither numbered nor flagged; one never
// closed is refused, since it would hide every placeholder after it. Prose that merely names a
// marker toggles nothing. This file and its test are exempt by name: they are made of placeholders.
//
// Tested by scripts/tests/bug-numbers.test.js (in `just rig-tests`) on throwaway repositories.
// bug-numbers:off (exempt by name too, below; the marker makes a reader of this file see it)
'use strict';

const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const BUGS = 'docs/BUGS.md';
// The bytes each version of a web script means (scripts/record-script-versions.js): kept true when
// the numbering changes a versioned script (`rerecordVersions`).
const VERSIONS = 'scripts/tests/fixtures/script-versions.json';
// Made of placeholders: never numbered, never flagged.
const EXEMPT_FILES = new Set(['scripts/bug-numbers.js', 'scripts/tests/bug-numbers.test.js']);

// The three forms. A prose placeholder is not part of a longer word; a name's form may follow or
// precede an underscore (ROUTE_BEFORE_BUG_NEW, bug_new_holds), as names do.
const TOKEN_SRC =
  String.raw`(?<![A-Za-z0-9_])BUG-NEW(?:-(\d+))?(?![A-Za-z0-9_])` +
  String.raw`|(?<![A-Za-z0-9])BUG_NEW(?:_(\d+))?(?![A-Za-z0-9])` +
  String.raw`|(?<![A-Za-z0-9])bug_new(?:_(\d+))?(?![A-Za-z0-9])`;
const tokenRe = () => new RegExp(TOKEN_SRC, 'g');
// A number in the same three forms, for moving a number main took meanwhile.
const NUMBER_SRC = String.raw`(?:(?<![A-Za-z0-9_])BUG-|(?<![A-Za-z0-9])BUG_|(?<![A-Za-z0-9])bug_)(\d+)(?![0-9])`;
// A marker is a comment line that STARTS with it (<!-- bug-numbers:off -->, # or // bug-numbers:on),
// so prose that names a marker, as the explanations do, never opens or closes one.
const MARK_RE = /^\s*(?:<!--|#+|\/\/+|\/\*+|\*|--|;+)\s*bug-numbers:(off|on)\b/g;
const HEADING_NUM = /^#{2,3}[ \t]+BUG-(\d+)(?![0-9])/;
const HEADING_NEW = /^#{2,3}[ \t]+BUG-NEW(?:-(\d+))?(?![A-Za-z0-9_])/;

// --- text --------------------------------------------------------------------------------------

/** The lines of a text, which are exempt (inside an explanation), and an unclosed one's line. */
function exemptLines(text) {
  const lines = text.split('\n');
  const exempt = new Set();
  let off = false;
  let openedAt = 0;
  lines.forEach((l, i) => {
    const marks = [...l.matchAll(MARK_RE)];
    if (off || marks.length) exempt.add(i);
    for (const m of marks) {
      if (m[1] === 'off') {
        if (!off) openedAt = i + 1;
        off = true;
      } else off = false;
    }
  });
  return { lines, exempt, unclosed: off ? openedAt : null };
}

function formOf(token) {
  return token.startsWith('BUG-') ? 'prose' : token.startsWith('BUG_') ? 'const' : 'snake';
}
function keyOf(m) {
  return parseInt(m[1] || m[2] || m[3] || '1', 10);
}
function inForm(form, n) {
  return form === 'prose' ? `BUG-${n}` : form === 'const' ? `BUG_${n}` : `bug_${n}`;
}
function placeholderName(key) {
  return key === 1 ? 'BUG-NEW' : `BUG-NEW-${key}`;
}

/** Every placeholder outside an explanation: { key, line (1-based), text (the line) }. */
function findPlaceholders(text) {
  const { lines, exempt } = exemptLines(text);
  const out = [];
  lines.forEach((l, i) => {
    if (exempt.has(i)) return;
    for (const m of l.matchAll(tokenRe())) out.push({ key: keyOf(m), line: i + 1, text: l.replace(/\r$/, '') });
  });
  return out;
}

/** Replace each placeholder (outside explanations) by its number from `map` (key -> number). */
function replacePlaceholders(text, map) {
  const { lines, exempt } = exemptLines(text);
  return lines
    .map((l, i) =>
      exempt.has(i)
        ? l
        : l.replace(tokenRe(), (tok, k1, k2, k3) => {
            const n = map.get(parseInt(k1 || k2 || k3 || '1', 10));
            return n === undefined ? tok : inForm(formOf(tok), n);
          })
    )
    .join('\n');
}

/** Move the numbers in `renum` (old -> new), on the given lines only (a Set of 1-based numbers, or
 *  null for every line), outside explanations. One pass, so 580->581 and 581->582 never chain. */
function renumber(text, renum, onLines) {
  if (!renum.size) return text;
  const { lines, exempt } = exemptLines(text);
  return lines
    .map((l, i) => {
      if (exempt.has(i) || (onLines && !onLines.has(i + 1))) return l;
      return l.replace(new RegExp(NUMBER_SRC, 'g'), (tok, num) => {
        const to = renum.get(parseInt(num, 10));
        return to === undefined ? tok : tok.slice(0, tok.length - num.length) + to;
      });
    })
    .join('\n');
}

/** The entry headings of a BUGS.md text: numbered ({n, line}) and placeholders ({key, line}). */
function headings(text) {
  const { lines, exempt } = exemptLines(text);
  const nums = [];
  const news = [];
  lines.forEach((raw, i) => {
    if (exempt.has(i)) return;
    const l = raw.replace(/\r$/, '');
    let m = HEADING_NUM.exec(l);
    if (m) nums.push({ n: parseInt(m[1], 10), line: i + 1, text: l });
    else if ((m = HEADING_NEW.exec(l))) news.push({ key: parseInt(m[1] || '1', 10), line: i + 1, text: l });
  });
  return { nums, news };
}

/** Every number that heads more than one entry: [{ n, lines }]. */
function duplicateHeadings(text) {
  const by = new Map();
  for (const h of headings(text).nums) {
    if (!by.has(h.n)) by.set(h.n, []);
    by.get(h.n).push(h.line);
  }
  return [...by].filter(([, ls]) => ls.length > 1).map(([n, ls]) => ({ n, lines: ls }));
}

const maxNumber = (text) => headings(text).nums.reduce((a, h) => Math.max(a, h.n), 0);

// --- git ---------------------------------------------------------------------------------------

// A hook or a parent git process may have set these; this script names its repository by cwd.
const REPO_POINTERS = ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_INDEX_FILE', 'GIT_COMMON_DIR', 'GIT_OBJECT_DIRECTORY', 'GIT_ALTERNATE_OBJECT_DIRECTORIES', 'GIT_PREFIX'];
function gitEnv(extra) {
  const env = { ...process.env };
  for (const k of Object.keys(env)) if (REPO_POINTERS.includes(k.toUpperCase())) delete env[k];
  return { ...env, GIT_OPTIONAL_LOCKS: '0', ...(extra || {}) };
}

class Refusal extends Error {}

function makeGit(cwd) {
  const raw = (args, { input, env, buffer = false, ok = true } = {}) => {
    const r = spawnSync('git', ['--literal-pathspecs', ...args], {
      cwd,
      input,
      env: gitEnv(env),
      encoding: buffer ? null : 'utf8',
      maxBuffer: 1024 * 1024 * 1024,
      windowsHide: true,
    });
    if (r.error) throw new Error(`could not run git: ${r.error.message}`);
    if (ok && r.status !== 0) {
      const err = buffer ? String(r.stderr || '') : r.stderr || '';
      throw new Error(`git ${args.join(' ')} failed: ${err.trim() || 'exit ' + r.status}`);
    }
    return r;
  };
  const git = (args, o) => raw(args, o).stdout;
  git.raw = raw;
  git.try = (args, o) => raw(args, { ...o, ok: false });
  /** Many objects at once ("<sha>" or "<rev>:<path>"): Map spec -> Buffer, or null if missing. */
  git.cat = (specs) => {
    const out = new Map();
    if (!specs.length) return out;
    const buf = raw(['cat-file', '--batch'], { input: specs.join('\n') + '\n', buffer: true }).stdout;
    let at = 0;
    for (const spec of specs) {
      const nl = buf.indexOf(10, at);
      const header = buf.slice(at, nl).toString('utf8');
      at = nl + 1;
      if (/ missing$| ambiguous$/.test(header)) {
        out.set(spec, null);
        continue;
      }
      const size = parseInt(header.split(' ')[2], 10);
      out.set(spec, buf.slice(at, at + size));
      at += size + 1;
    }
    return out;
  };
  return git;
}

/** A blob as text, byte for byte: latin1 maps each byte to one char, and every token is ASCII. */
const asText = (buf) => (buf && !buf.slice(0, 8000).includes(0) ? buf.toString('latin1') : null);
const show = (s) => Buffer.from(s, 'latin1').toString('utf8'); // for printing only

/** A script's hash as record-script-versions.js `hashOf` takes it: SHA-256 of its bytes, CRLF read as LF. */
const scriptHash = (text) => crypto.createHash('sha256').update(Buffer.from(text.replace(/\r\n/g, '\n'), 'latin1')).digest('hex');

/**
 * The version table `tableText` (one commit's) with the versions of web script `key` (as the
 * table names it: `chat/app.js`) that meant `oldHash` now meaning `newHash`, the script's bytes
 * once numbered. Only versions main (`upTable`) does not hold: those were never served (only main is
 * deployed), and a version main holds is never rewritten. Written as record-script-versions.js
 * `writeTable` writes it, line endings kept. 2026-12-20: the push that numbered BUG-590 changed
 * three chat scripts after their new version was recorded, so main's table named bytes that never
 * shipped and scripts/tests/script-versions-web.test.js failed on main.
 */
function rerecordVersions(tableText, upTable, key, oldHash, newHash) {
  let table;
  try {
    table = JSON.parse(tableText);
  } catch {
    return tableText; // not this script's to repair: record-script-versions.js --check says what is wrong
  }
  const versions = table[key];
  if (!versions || oldHash === newHash) return tableText;
  let changed = false;
  for (const v of Object.keys(versions)) {
    if (versions[v] !== oldHash) continue;
    if (upTable && upTable[key] && Object.prototype.hasOwnProperty.call(upTable[key], v)) continue;
    versions[v] = newHash;
    changed = true;
  }
  if (!changed) return tableText;
  const out = JSON.stringify(table, null, 2) + '\n';
  return tableText.includes('\r\n') ? out.replace(/\n/g, '\r\n') : out;
}

function parseCommit(buf) {
  const s = buf.toString('latin1');
  const split = s.indexOf('\n\n');
  const head = split < 0 ? s : s.slice(0, split);
  const message = split < 0 ? '' : s.slice(split + 2);
  const c = { tree: null, parents: [], author: null, committer: null, message };
  for (const line of head.split('\n')) {
    if (line.startsWith('tree ')) c.tree = line.slice(5);
    else if (line.startsWith('parent ')) c.parents.push(line.slice(7));
    else if (line.startsWith('author ')) c.author = line.slice(7);
    else if (line.startsWith('committer ')) c.committer = line.slice(10);
  }
  return c;
}

function identityEnv(prefix, line) {
  const m = /^(.*) <([^>]*)> (\d+ [+-]\d{4})$/.exec(line || '');
  if (!m) throw new Error(`cannot read the ${prefix.toLowerCase()} line "${line}"`);
  return { [`GIT_${prefix}_NAME`]: show(m[1]), [`GIT_${prefix}_EMAIL`]: show(m[2]), [`GIT_${prefix}_DATE`]: m[3] };
}

/** path -> {mode, sha} for the given paths in a commit (blobs only). */
function lsTree(git, commit, paths) {
  const out = new Map();
  for (let i = 0; i < paths.length; i += 200) {
    const chunk = paths.slice(i, i + 200);
    const text = git(['ls-tree', '-r', '-z', commit, '--', ...chunk]);
    for (const rec of text.split('\0')) {
      if (!rec) continue;
      const tab = rec.indexOf('\t');
      const [mode, type, sha] = rec.slice(0, tab).split(' ');
      if (type === 'blob' && mode !== '120000') out.set(rec.slice(tab + 1), { mode, sha });
    }
  }
  return out;
}

/** The 1-based line numbers `to` adds to `file` over `from` (what that side wrote). */
function addedLines(git, from, to, file) {
  const diff = git(['diff', '-U0', '--no-color', '--no-renames', '--no-ext-diff', '--no-textconv', from, to, '--', file]);
  const lines = new Set();
  for (const m of diff.matchAll(/^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@/gm)) {
    const start = parseInt(m[1], 10);
    const count = m[2] === undefined ? 1 : parseInt(m[2], 10);
    for (let i = 0; i < count; i++) lines.add(start + i);
  }
  return lines;
}

function hashBlob(git, text) {
  return git(['hash-object', '-w', '--no-filters', '--stdin'], { input: Buffer.from(text, 'latin1') }).trim();
}

/** A tree: `base` with each path in `changes` (path -> {mode, sha}) replaced. */
function writeTree(git, base, changes) {
  const idx = path.join(require('./lib/scratch.js').dir(), `hum_bugnum_index_${process.pid}_${Date.now()}_${Math.random().toString(16).slice(2)}`);
  try {
    git(['read-tree', base], { env: { GIT_INDEX_FILE: idx } });
    const info = [...changes].map(([p, e]) => `${e.mode} ${e.sha}\t${p}\0`).join('');
    git(['update-index', '-z', '--index-info'], { input: info, env: { GIT_INDEX_FILE: idx } });
    return git(['write-tree'], { env: { GIT_INDEX_FILE: idx } }).trim();
  } finally {
    fs.rmSync(idx, { force: true });
  }
}

// --- numbering ---------------------------------------------------------------------------------

function parseArgs(argv) {
  const o = { check: false, dryRun: false, fetch: true, remote: 'origin', branch: 'main', ref: null };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--check') o.check = true;
    else if (a === '--dry-run') o.dryRun = true;
    else if (a === '--no-fetch') o.fetch = false;
    else if (a === '--remote') o.remote = argv[++i];
    else if (a === '--branch') o.branch = argv[++i];
    else if (a === '--ref') o.ref = argv[++i];
    else if (a === '-h' || a === '--help') o.help = true;
    else throw new Refusal(`unknown option ${a} (node scripts/bug-numbers.js --help)`);
  }
  return o;
}

const THEN = 'Fix that and amend your commit (git commit --amend), then run `just bug-numbers` again before you push.';

function number(o, log) {
  const top = makeGit(process.cwd())(['rev-parse', '--show-toplevel']).trim();
  const git = makeGit(top);
  const upstream = `refs/remotes/${o.remote}/${o.branch}`;
  const shortUp = `${o.remote}/${o.branch}`;

  const STATES = ['MERGE_HEAD', 'CHERRY_PICK_HEAD', 'REVERT_HEAD', 'rebase-merge', 'rebase-apply'];
  const statePaths = git(['rev-parse', ...STATES.flatMap((p) => ['--git-path', p])]).split('\n').filter(Boolean);
  statePaths.forEach((at, i) => {
    if (fs.existsSync(path.resolve(top, at))) {
      throw new Refusal(`a merge, rebase, cherry-pick or revert is in progress (${STATES[i]}). Finish it or abort it, then run this again.`);
    }
  });
  if (o.fetch) {
    const f = git.try(['fetch', '-q', o.remote, o.branch]);
    if (f.status !== 0) {
      throw new Refusal(
        `could not fetch ${shortUp} (${(f.stderr || '').trim()}). Numbering from an old copy of main could take a number ` +
          `that already landed. Try again when ${o.remote} answers (--no-fetch numbers from the last fetched copy, and then ` +
          `run this again after a fetch before you push).`
      );
    }
  }
  if (git.try(['rev-parse', '-q', '--verify', `${upstream}^{commit}`]).status !== 0) {
    throw new Refusal(`there is no ${shortUp} to number from (git fetch ${o.remote} ${o.branch}).`);
  }
  const head = git(['rev-parse', 'HEAD']).trim();
  const chain = git(['rev-list', '--first-parent', '--reverse', `${upstream}..HEAD`]).split('\n').filter(Boolean);
  if (!chain.length) {
    log(`bug-numbers: nothing waits to be pushed (HEAD is on ${shortUp}); nothing to number.`);
    return 0;
  }
  const all = git(['rev-list', `${upstream}..HEAD`]).split('\n').filter(Boolean);
  const viaMerge = all.filter((c) => !chain.includes(c));
  const base = git(['merge-base', upstream, 'HEAD']).trim();

  // The files the push changes on main, as the session wrote them.
  const changed = git(['diff', '--name-only', '-z', '--no-renames', base, 'HEAD']).split('\0').filter(Boolean);
  const named = changed.filter((p) => tokenRe().test(p));
  if (named.length) {
    throw new Refusal(`a file NAME holds the placeholder: ${named.join(', ')}. Name the file without it (a rename is not a text edit). ${THEN}`);
  }
  const files = changed.filter((p) => !EXEMPT_FILES.has(p));

  // Every commit on the chain: its parsed object and its versions of the files.
  const commits = chain.map((sha) => ({ sha, ...parseCommit(git.cat([sha]).get(sha)) }));
  const trees = new Map();
  for (const c of commits) {
    trees.set(c.sha, lsTree(git, c.sha, files));
    if (c.parents[0] && !trees.has(c.parents[0])) trees.set(c.parents[0], lsTree(git, c.parents[0], files));
  }
  const blobShas = [...new Set([...trees.values()].flatMap((t) => [...t.values()].map((e) => e.sha)))];
  const blobs = git.cat(blobShas);
  const textAt = (commit, file) => {
    const e = trees.get(commit) && trees.get(commit).get(file);
    return e ? asText(blobs.get(e.sha)) : null;
  };

  // An explanation never closed hides every placeholder after it.
  for (const f of files) {
    const t = textAt(head, f);
    if (t === null) continue;
    const u = exemptLines(t).unclosed;
    if (u !== null) throw new Refusal(`${f}:${u} opens bug-numbers:off and nothing closes it; every placeholder after it would go out unnumbered. Where the explanation ends, add a comment line that starts with bug-numbers:on (<!-- bug-numbers:on --> in Markdown, # or // in code). ${THEN}`);
  }

  // Which commits bring placeholders in (more of them than in their first parent).
  const counts = (text) => (text === null ? 0 : findPlaceholders(text).length);
  const bringsIn = (c) =>
    files.some((f) => counts(textAt(c.sha, f)) > counts(c.parents[0] ? textAt(c.parents[0], f) : null)) ||
    findPlaceholders(c.message).length > 0;
  const merges = commits.filter((c) => c.parents.length > 1 && bringsIn(c));
  if (merges.length && commits.filter((c) => bringsIn(c)).length > 1) {
    const m = merges[0];
    throw new Refusal(
      `${m.sha.slice(0, 9)} ("${show(m.message.split('\n')[0])}") is a merge that brings placeholders in, and other commits about ` +
        'to be pushed bring their own. Two changes that each wrote BUG-NEW mean two bugs, and one run would give them one ' +
        'number. So number each merge before the next lands: undo the merges (git reset --keep ' +
        `${m.parents[0].slice(0, 9)}, the commit before the first, only if nothing of yours sits above it; --keep leaves uncommitted work alone), then merge one, ` +
        'run this, merge the next, run this again (scripts in the merge flow, such as the cloud project\'s merge script, do it per merge).'
    );
  }

  // The placeholders used, and the entry each heads in HEAD's docs/BUGS.md.
  const keys = new Set();
  for (const c of commits) {
    for (const f of files) {
      const t = textAt(c.sha, f);
      if (t !== null) for (const p of findPlaceholders(t)) keys.add(p.key);
    }
    for (const p of findPlaceholders(c.message)) keys.add(p.key);
  }
  const headBugsBuf = git.cat([`${head}:${BUGS}`]).get(`${head}:${BUGS}`);
  const headBugs = asText(headBugsBuf) || '';
  const upBugs = asText(git.cat([`${upstream}:${BUGS}`]).get(`${upstream}:${BUGS}`)) || '';
  let upTable = null;
  try {
    upTable = JSON.parse(asText(git.cat([`${upstream}:${VERSIONS}`]).get(`${upstream}:${VERSIONS}`)) || 'null');
  } catch {
    upTable = null;
  }
  const heads = headings(headBugs);
  for (const k of [...keys].sort((a, b) => a - b)) {
    if (k < 1) throw new Refusal(`BUG-NEW-${k} is not a placeholder (the suffixes count from 2). ${THEN}`);
    const n = heads.news.filter((h) => h.key === k);
    if (n.length === 0) {
      throw new Refusal(`${placeholderName(k)} heads no entry in ${BUGS}. Every new bug gets its entry (## ${placeholderName(k)}: <what broke>) in the same change, so the number it takes is recorded where the next session looks. ${THEN}`);
    }
    if (n.length > 1) {
      throw new Refusal(`${placeholderName(k)} heads ${n.length} entries in ${BUGS} (lines ${n.map((h) => h.line).join(', ')}): two changes each used it for a different bug. Give the second its own suffix (${placeholderName(k + 1)} if free), or number the first change before the second lands. ${THEN}`);
    }
  }

  // Numbers main took meanwhile: a heading the session added whose number main also heads.
  const upNums = new Set(headings(upBugs).nums.map((h) => h.n));
  const addedInBugs = addedLines(git, base, head, BUGS);
  // Changing an entry's heading (OPEN to FIXED) puts its line among the added ones too, and that is no
  // new bug, so the push must head the number more often than the commit it started from did.
  const baseNums = headings(asText(git.cat([`${base}:${BUGS}`]).get(`${base}:${BUGS}`)) || '').nums;
  const taken = [];
  for (const n of new Set(heads.nums.filter((h) => addedInBugs.has(h.line) && upNums.has(h.n)).map((h) => h.n))) {
    const here = heads.nums.filter((h) => h.n === n);
    const more = here.length - baseNums.filter((h) => h.n === n).length;
    if (more <= 0) continue;
    const lines = here.filter((h) => addedInBugs.has(h.line)).map((h) => h.line);
    if (lines.length > more) {
      throw new Refusal(`${BUGS} heads BUG-${n} on lines ${lines.join(', ')}, and one of them is main's own entry with its heading changed, so this script cannot tell which is the new bug. Write ${placeholderName(1)} in the new one, and wherever its number stands. ${THEN}`);
    }
    taken.push(n);
  }
  taken.sort((a, b) => a - b);

  // The numbers: after the highest main or this push already heads.
  let next = Math.max(maxNumber(upBugs), maxNumber(headBugs)) + 1;
  const firstFree = next;
  const renum = new Map();
  for (const n of taken) renum.set(n, next++);
  const map = new Map();
  for (const k of [...keys].sort((a, b) => a - b)) map.set(k, next++);

  if (!renum.size && !map.size) {
    log(`bug-numbers: no placeholders in the ${chain.length} commit${chain.length === 1 ? '' : 's'} waiting to be pushed; nothing to number.`);
    return 0;
  }
  log(`bug-numbers: the highest BUG number on ${shortUp} or in this push is ${firstFree - 1}; numbering from ${firstFree}.`);
  for (const [from, to] of renum) {
    const theirs = headings(upBugs).nums.find((h) => h.n === from);
    log(`  BUG-${from} -> BUG-${to}   (${shortUp} took BUG-${from} meanwhile: "${show(theirs.text)}")`);
  }
  for (const [k, n] of map) log(`  ${placeholderName(k)} -> BUG-${n}`);
  // Which commits these are: in the shared checkout a commit waiting under HEAD may be another
  // session's, and the push would send it too (`lanes.js --check-push`, which `just ship` runs first).
  log(`  in the ${chain.length} commit${chain.length === 1 ? '' : 's'} waiting to be pushed:`);
  for (const c of commits) log(`    ${c.sha.slice(0, 9)} ${show(c.message.split('\n')[0]).slice(0, 100)}`);
  if (o.dryRun) {
    log('bug-numbers: dry run; nothing changed.');
    return 0;
  }

  // Rewrite the chain, oldest first.
  const rewritten = new Map(); // old sha -> new sha
  const touched = new Set();
  // Which lines are the session's is a `git diff`, so it is asked only for a text that holds a number
  // being moved, and once per version of a file: asking for every file that names any bug, in every
  // commit, took 18 minutes for 43 commits (2026-12-22).
  const holdsMoved = (t) => {
    for (const m of t.matchAll(new RegExp(NUMBER_SRC, 'g'))) if (renum.has(parseInt(m[1], 10))) return true;
    return false;
  };
  const wrote = new Map(); // file + its version -> the lines the session wrote
  const linesWritten = (commit, file, sha) => {
    const key = sha + ' ' + file;
    if (!wrote.has(key)) wrote.set(key, addedLines(git, base, commit, file));
    return wrote.get(key);
  };
  for (const c of commits) {
    const tree = trees.get(c.sha);
    const changes = new Map();
    const texts = new Map(); // file -> [its text, its text numbered], for the version table below
    for (const [f, e] of tree) {
      const t = asText(blobs.get(e.sha));
      if (t === null) continue;
      let u = t;
      if (renum.size && holdsMoved(t)) u = renumber(u, renum, linesWritten(c.sha, f, e.sha));
      u = replacePlaceholders(u, map);
      if (u !== t) {
        changes.set(f, { mode: e.mode, sha: hashBlob(git, u) });
        texts.set(f, [t, u]);
        touched.add(f);
      }
    }
    // A versioned web script numbered here: the version this push recorded for it takes the
    // numbered bytes, in the same commit (rerecordVersions says why).
    const tableEntry = tree.get(VERSIONS);
    if (tableEntry) {
      const was = texts.has(VERSIONS) ? texts.get(VERSIONS)[1] : asText(blobs.get(tableEntry.sha));
      let now = was;
      for (const [f, [t, u]] of texts) {
        const m = /^web\/(.+\.js)$/.exec(f);
        if (m && now !== null) now = rerecordVersions(now, upTable, m[1], scriptHash(t), scriptHash(u));
      }
      if (now !== null && now !== was) {
        changes.set(VERSIONS, { mode: tableEntry.mode, sha: hashBlob(git, now) });
        touched.add(VERSIONS);
      }
    }
    const newTree = changes.size ? writeTree(git, c.tree, changes) : c.tree;
    const message = replacePlaceholders(renumber(c.message, renum, null), map);
    const parents = c.parents.map((p) => rewritten.get(p) || p);
    if (newTree === c.tree && message === c.message && parents.every((p, i) => p === c.parents[i])) continue;
    const mf = path.join(require('./lib/scratch.js').dir(), `hum_bugnum_msg_${process.pid}_${Date.now()}_${Math.random().toString(16).slice(2)}`);
    fs.writeFileSync(mf, Buffer.from(message, 'latin1'));
    try {
      const args = ['commit-tree', newTree, ...parents.flatMap((p) => ['-p', p]), '-F', mf];
      const env = { ...identityEnv('AUTHOR', c.author), ...identityEnv('COMMITTER', c.committer) };
      rewritten.set(c.sha, git(args, { env }).trim());
    } finally {
      fs.rmSync(mf, { force: true });
    }
  }
  const newHead = rewritten.get(head) || head;

  // Nothing left behind: a placeholder still in the new tip's files or messages is this script's bug.
  for (const f of touched) {
    const t = asText(git.cat([`${newHead}:${f}`]).get(`${newHead}:${f}`));
    if (t && findPlaceholders(t).length) throw new Error(`internal: ${f} still holds a placeholder after numbering; nothing was changed`);
  }

  // The index and the working tree follow, as a patch: only the lines that changed.
  const paths = git(['diff', '--name-only', '-z', '--no-renames', head, newHead]).split('\0').filter(Boolean);
  if (paths.length) {
    const patchFor = (ctx) =>
      git(['diff', '--binary', '--no-color', '--no-renames', '--no-ext-diff', '--no-textconv', '--src-prefix=a/', '--dst-prefix=b/', `-U${ctx}`, head, newHead, '--', ...paths], { buffer: true });
    // Three lines of context first; fewer when another session's edit sits right beside a numbered
    // line (its entry appended under yours); zero context still has git find the line by its text.
    // Zero context finds a line by its line number and its text, so it could land on another
    // session's identical line nearer that number: it is used only where each line it numbers
    // occurs once in the file it patches.
    const oldNew = git.cat(paths.flatMap((p) => [`${head}:${p}`, `${newHead}:${p}`]));
    const numberedLines = (p) => {
      const a = (asText(oldNew.get(`${head}:${p}`)) || '').split('\n');
      const b = (asText(oldNew.get(`${newHead}:${p}`)) || '').split('\n');
      return a.filter((l, i) => l !== b[i]);
    };
    const eachOnce = (read) =>
      paths.every((p) => {
        const t = read(p);
        if (t === null) return false;
        const lines = t.replace(/\r\n/g, '\n').split('\n');
        return numberedLines(p).every((l) => lines.filter((x) => x === l).length === 1);
      });
    const readIndex = (p) => asText(git.cat([`:${p}`]).get(`:${p}`));
    const readWorking = (p) => (fs.existsSync(path.join(top, p)) ? fs.readFileSync(path.join(top, p), 'latin1') : null);
    let idx = null;
    let wt = null;
    for (const ctx of [3, 1, 0]) {
      if (idx && wt) break;
      const patch = patchFor(ctx);
      const zero = ctx === 0 ? ['--unidiff-zero'] : [];
      if (!idx && git.try(['apply', '--check', '--cached', ...zero, '-'], { input: patch }).status === 0 && (ctx > 0 || eachOnce(readIndex))) {
        idx = { patch, args: ['apply', '--cached', ...zero, '-'] };
      }
      if (!wt && git.try(['apply', '--check', ...zero, '-'], { input: patch }).status === 0 && (ctx > 0 || eachOnce(readWorking))) {
        wt = { patch, args: ['apply', ...zero, '-'] };
      }
    }
    if (!idx || !wt) {
      throw new Refusal(
        `${idx ? 'the working tree' : 'the index'} holds uncommitted edits on the very lines to be numbered, in: ${paths.join(', ')}. ` +
          'Nothing was changed. If those edits are yours, commit them or set them aside first; if another session made them, ' +
          'wait for it to commit, then run this again.'
      );
    }
    // Index, working tree, then the ref: a step that fails puts back the ones before it (another
    // session's git holding index.lock for a moment is the likely cause), so a run lands whole or not at all.
    const undo = [];
    const step = (args, patch, what) => {
      const r = git.try(args, { input: patch });
      if (r.status !== 0) {
        for (const u of undo.reverse()) git.try(u.args, { input: u.patch });
        throw new Refusal(`could not apply the numbers to ${what} (${(r.stderr || '').toString().trim()}); ${undo.length ? 'what was applied was put back; ' : ''}nothing was changed. Run this again.`);
      }
      undo.push({ args: ['apply', '-R', ...args.slice(1)], patch });
    };
    step(idx.args, idx.patch, 'the index');
    step(wt.args, wt.patch, 'the working tree');
    const sym = git.try(['symbolic-ref', '-q', 'HEAD']);
    const upd = sym.status === 0
      ? git.try(['update-ref', '-m', 'bug-numbers', sym.stdout.trim(), newHead, head])
      : git.try(['update-ref', '--no-deref', '-m', 'bug-numbers', 'HEAD', newHead, head]);
    if (upd.status !== 0) {
      for (const u of undo.reverse()) git.try(u.args, { input: u.patch });
      throw new Refusal(`HEAD moved while numbering (${(upd.stderr || '').trim()}); the index and the working tree were put back. Run this again.`);
    }
  } else {
    const sym = git.try(['symbolic-ref', '-q', 'HEAD']);
    if (sym.status === 0) git(['update-ref', '-m', 'bug-numbers', sym.stdout.trim(), newHead, head]);
    else git(['update-ref', '--no-deref', '-m', 'bug-numbers', 'HEAD', newHead, head]);
  }

  log(`bug-numbers: rewrote ${rewritten.size} of the ${chain.length} commit${chain.length === 1 ? '' : 's'} waiting to be pushed (HEAD ${head.slice(0, 9)} -> ${newHead.slice(0, 9)}; the old one stays reachable through git reflog).`);
  if (touched.size) log(`  files numbered: ${[...touched].sort().join(', ')}`);
  const oldMsgs = viaMerge.filter((c) => findPlaceholders(parseCommit(git.cat([c]).get(c)).message).length);
  if (oldMsgs.length) {
    log(`  ${oldMsgs.length} commit${oldMsgs.length === 1 ? '' : 's'} came in through a merge and keep${oldMsgs.length === 1 ? 's' : ''} the placeholder in ${oldMsgs.length === 1 ? 'its' : 'their'} message (history: the merge and the files carry the numbers).`);
  }
  return 0;
}

// --- the guard ---------------------------------------------------------------------------------

function check(o, log) {
  const top = makeGit(process.cwd())(['rev-parse', '--show-toplevel']).trim();
  const git = makeGit(top);
  const problems = [];
  const notes = [];

  // 1. The list as it stands in this checkout (and on main, below): one number, one entry.
  const bugsFile = path.join(top, BUGS);
  const seenDup = new Set(); // "n:lines", so a duplicate in this checkout and on main reads once
  const listProblems = (where, text) => {
    for (const d of duplicateHeadings(text)) {
      const key = `${d.n}:${d.lines.join(',')}`;
      if (seenDup.has(key)) continue;
      seenDup.add(key);
      problems.push(
        `BUG-${d.n} heads ${d.lines.length} entries in ${BUGS} (lines ${d.lines.join(' and ')})${where}. One number names one bug: ` +
          'a link, a commit message or a test that cites it now points at two. Keep the number on the entry that landed first ' +
          `(git log -S"## BUG-${d.n}:" -- ${BUGS}). If the other is in a commit you have not pushed, \`just bug-numbers\` moves it to ` +
          'the next free number; if it is already on main, give it that number by hand in every file that cites it.'
      );
    }
  };
  if (fs.existsSync(bugsFile)) {
    const text = fs.readFileSync(bugsFile, 'latin1');
    listProblems('', text);
    const u = exemptLines(text).unclosed;
    if (u !== null) problems.push(`${BUGS}:${u} opens bug-numbers:off and nothing closes it; every placeholder after it is hidden. Where the explanation ends, add a comment line that starts with bug-numbers:on (<!-- bug-numbers:on --> in Markdown, # or // in code).`);
  }

  // 2. Main's tree: no placeholder. A pull request may carry them, and so may a branch whose whole
  // Verify somebody starts by hand before it lands (2026-12-23): the merge numbers them.
  let ref = o.ref;
  if (!ref) {
    const { GITHUB_EVENT_NAME: event, GITHUB_REF_NAME: on } = process.env;
    const by_hand = event === 'workflow_dispatch' && on && on !== o.branch;
    if (event === 'pull_request' || by_hand) {
      notes.push((by_hand ? 'a branch checked by hand' : 'a pull request') + ' may carry BUG placeholders (the orchestrator\'s merge numbers them), so only the list was checked');
    } else if (process.env.GITHUB_ACTIONS === 'true') ref = 'HEAD';
    else ref = `${o.remote}/${o.branch}`;
  }
  if (ref) {
    if (git.try(['rev-parse', '-q', '--verify', `${ref}^{commit}`]).status !== 0) {
      problems.push(`cannot read ${ref} to check it (git fetch ${o.remote} ${o.branch}, or name a tree with --ref).`);
    } else {
      const grep = git.try(['grep', '-l', '-z', '-I', '-F', '-e', 'BUG-NEW', '-e', 'BUG_NEW', '-e', 'bug_new', ref, '--']);
      if (grep.status > 1) problems.push(`git grep failed on ${ref}: ${(grep.stderr || '').trim()}`);
      const hitFiles = (grep.stdout || '').split('\0').filter(Boolean).map((s) => s.slice(ref.length + 1));
      const found = [];
      const texts = git.cat(hitFiles.filter((f) => !EXEMPT_FILES.has(f)).map((f) => `${ref}:${f}`));
      for (const [spec, buf] of texts) {
        const f = spec.slice(ref.length + 1);
        const t = asText(buf);
        if (t === null) continue;
        const u = exemptLines(t).unclosed;
        if (u !== null) problems.push(`${f}:${u} opens bug-numbers:off and nothing closes it (on ${ref}); every placeholder after it is hidden. Where the explanation ends, add a comment line that starts with bug-numbers:on (<!-- bug-numbers:on --> in Markdown, # or // in code).`);
        const lines = new Set();
        for (const p of findPlaceholders(t)) {
          if (lines.has(p.line)) continue;
          lines.add(p.line);
          found.push(`    ${f}:${p.line}: ${show(p.text).trim().slice(0, 140)}`);
        }
      }
      const names = git(['ls-tree', '-r', '-z', '--name-only', ref]).split('\0').filter((p) => p && tokenRe().test(p));
      for (const p of names) found.push(`    ${p} (the placeholder is in the file's name)`);
      const refBugs = asText(git.cat([`${ref}:${BUGS}`]).get(`${ref}:${BUGS}`)) || '';
      listProblems(` on ${ref}`, refBugs);
      if (found.length) {
        // The next free number counts main as last fetched and this checkout's list too: a branch
        // checked with --ref HEAD may be older than main, and its own list would offer a taken number.
        const upRef = `${o.remote}/${o.branch}`;
        const upBugs =
          upRef !== ref && git.try(['rev-parse', '-q', '--verify', `${upRef}^{commit}`]).status === 0
            ? asText(git.cat([`${upRef}:${BUGS}`]).get(`${upRef}:${BUGS}`)) || ''
            : '';
        const workBugs = fs.existsSync(bugsFile) ? fs.readFileSync(bugsFile, 'latin1') : '';
        const nextFree = Math.max(maxNumber(refBugs), maxNumber(upBugs), maxNumber(workBugs)) + 1;
        problems.push(
          `${ref} holds a BUG placeholder, so a bug reached main without its number:\n${found.join('\n')}\n` +
            '  Why it matters: the next session also writes BUG-NEW for its own bug, and two bugs end up named alike.\n' +
            `  Fix: the next free number is BUG-${nextFree} (as of the last fetch; git fetch first). Replace each placeholder with its number by hand (the ` +
            'same number for the same placeholder, BUG_N and bug_N in names), then commit and push only those files ' +
            '(just mine <files>; just ship "..."). It got there because a push skipped the numbering: `just ship` runs it; ' +
            'by hand it is `just bug-numbers` before `git push`.'
        );
      }
    }
  }

  if (problems.length) {
    log('LINT FAILED: bug-numbers --check');
    for (const p of problems) log('  ' + p);
    return 1;
  }
  log(`>> lint ok: bug-numbers --check (${ref ? `${ref} holds no BUG placeholder; ` : ''}${BUGS} gives each number one entry)${notes.length ? '; ' + notes.join('; ') : ''}`);
  return 0;
}

// --- main --------------------------------------------------------------------------------------

const HELP = `node scripts/bug-numbers.js [--dry-run] [--no-fetch] [--remote origin] [--branch main]
node scripts/bug-numbers.js --check [--ref <ref>]
While you work, a new bug is BUG-NEW (then BUG-NEW-2, BUG-NEW-3; BUG_NEW and bug_new in names), with
its entry headed "## BUG-NEW: <what broke>" in docs/BUGS.md. Right before a push this numbers them
in the commits about to be pushed, from main as it is then. \`just ship\` runs it; \`just bug-numbers\`.`;

function main(argv) {
  let o;
  try {
    o = parseArgs(argv);
    if (o.help) {
      console.log(HELP);
      return 0;
    }
    return o.check ? check(o, console.log) : number(o, console.log);
  } catch (e) {
    if (e instanceof Refusal) {
      console.error(`bug-numbers: REFUSED: ${e.message}`);
      return 1;
    }
    console.error(`bug-numbers: FAILED: ${e.message}`);
    return 2;
  }
}

if (require.main === module) process.exit(main(process.argv.slice(2)));

module.exports = { exemptLines, findPlaceholders, replacePlaceholders, renumber, headings, duplicateHeadings, maxNumber, TOKEN_SRC };
// bug-numbers:on
