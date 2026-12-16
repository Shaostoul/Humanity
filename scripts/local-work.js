#!/usr/bin/env node
// local-work: what in this checkout GitHub does not have (2026-12-16). Read-only.
//
//   just local-work               the full list: named branches, agent branches, main, stashes,
//                                 and the main checkout's uncommitted files
//   just local-work --worktrees   also every worktree with uncommitted changes (git status in
//                                 each: about a minute with 250 worktrees)
//   just local-work --quick       the one line `just brief` prints (ONLY HERE)
//   just local-work --json        the same facts as JSON
//
// Why: development moves to the Linux laptop, which clones from GitHub; a branch that exists only
// here never reaches it (docs/ai/linux-dev-box.md, "Before the switch"). How the facts are found,
// and why the content proof is left to `just merged-branches backfill --write`:
// scripts/lib/local-work.js. Tested by scripts/tests/local-work.test.js.
'use strict';

const L = require('./lib/landed');
const W = require('./lib/local-work');

const HELP = `Usage: node scripts/local-work.js [--quick | --json] [--worktrees] [--remote <name>]
  --quick       one line, as \`just brief\` prints it
  --json        the facts as JSON
  --worktrees   also list every worktree with uncommitted changes (slow with many worktrees)
  --remote <n>  the remote to compare with (default origin)`;

function parse(argv) {
  const o = { quick: false, json: false, worktrees: false, remote: 'origin' };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--quick') o.quick = true;
    else if (a === '--json') o.json = true;
    else if (a === '--worktrees') o.worktrees = true;
    else if (a === '--remote' && argv[i + 1]) o.remote = argv[++i];
    else if (a === '-h' || a === '--help') o.help = true;
    else throw new Error(`unknown argument ${JSON.stringify(a)}\n${HELP}`);
  }
  return o;
}

/** Worktrees (the main checkout first) with uncommitted changes beyond the allowed settings file. */
function dirtyWorktrees(cwd, { all = true } = {}) {
  const wts = L.listWorktrees(cwd).filter((w) => !w.bare && !w.prunable);
  const out = [];
  for (const w of all ? wts : wts.slice(0, 1)) {
    const u = L.uncommitted(w.path);
    if (!u.ok) out.push({ path: w.path, branch: w.branch, files: null, error: u.error.split('\n')[0] });
    else if (u.real.length) out.push({ path: w.path, branch: w.branch, files: u.real.length });
  }
  return out;
}

function pad(s, n) {
  s = String(s);
  return s.length >= n ? s : s + ' '.repeat(n - s.length);
}

function print(s, dirty, o, log = console.log) {
  log(`Work in this checkout that GitHub (${s.remote}) does not have:`);
  log('');
  if (s.named.length) {
    log(`Named branches (${s.named.length}), newest first:`);
    const w = Math.max(...s.named.map((b) => b.branch.length));
    for (const b of s.named) log(`  ${pad(b.branch, w)}  ${pad(b.commits == null ? '?' : '+' + b.commits, 4)}  ${b.date}  ${b.subject}`);
    log(`  Push one with: git push ${s.remote} <branch>`);
    log('  (every workflow starts only on main or a v tag, so pushing another branch deploys nothing)');
  } else {
    log('Named branches: none GitHub lacks.');
  }
  log('');
  if (s.agents.length) {
    const show = s.agents.slice(0, 5);
    log(`Agent branches not proven landed (${s.agents.length}), the newest ${show.length}:`);
    const w = Math.max(...show.map((b) => b.branch.length));
    for (const b of show) log(`  ${pad(b.branch, w)}  ${b.date}  ${b.subject}`);
    // 5 to 14 s a branch, measured 2026-12-16 (scripts/lib/local-work.js).
    const minutes = Math.max(1, Math.round((s.agents.length * 8) / 60));
    log('  Most were squash-merged without a ledger line. Prove those by content and record them');
    log(`  (slow: about 8 s a branch, so roughly ${minutes} minutes here), then run this again:`);
    log('    just merged-branches backfill --write');
    log('  What is still listed after that is real work or abandoned work.');
  } else {
    log('Agent branches: none GitHub lacks that the ledger does not prove landed.');
  }
  log('');
  log(`main: ${s.mainAhead == null ? `no ${s.remote}/main to compare with` : `${s.mainAhead} commit${s.mainAhead === 1 ? '' : 's'} ahead of GitHub`}. Stashes: ${s.stashes}.`);
  if (dirty) {
    log('');
    const label = o.worktrees ? 'Checkouts with uncommitted changes' : 'The main checkout';
    if (!dirty.length) log(`${label}: nothing uncommitted.`);
    else {
      log(`${label}${o.worktrees ? ` (${dirty.length})` : ''}:`);
      for (const d of dirty) log(`  ${d.path}${d.branch ? ` [${d.branch}]` : ''}: ${d.files == null ? 'git could not read it (' + d.error + ')' : d.files + ' changed or new file' + (d.files === 1 ? '' : 's')}`);
      log('  In a shared checkout these may be another session\'s work in progress: commit or park');
      log('  your own; never someone else\'s.');
    }
    if (!o.worktrees) log('  (--worktrees checks every worktree too)');
  }
}

function main(argv = process.argv.slice(2)) {
  let o;
  try {
    o = parse(argv);
  } catch (e) {
    console.error(e.message);
    return 2;
  }
  if (o.help) {
    console.log(HELP);
    return 0;
  }
  const s = W.snapshot(process.cwd(), { remote: o.remote });
  if (o.quick) {
    console.log(W.summaryLine(s));
    return 0;
  }
  const dirty = dirtyWorktrees(process.cwd(), { all: o.worktrees });
  if (o.json) {
    console.log(JSON.stringify({ ...s, dirty }, null, 2));
    return 0;
  }
  print(s, dirty, o);
  return 0;
}

if (require.main === module) process.exitCode = main();

module.exports = { dirtyWorktrees, main, parse, print };
