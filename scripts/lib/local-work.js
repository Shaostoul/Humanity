// WORK THAT EXISTS ONLY ON THIS COMPUTER (2026-12-16)
//
// Why: development is moving to the Linux laptop (docs/ai/linux-dev-box.md), which clones from
// GitHub, so a branch that lives only in this checkout is invisible there. On 2026-12-15, 12 named
// branches held commits GitHub did not have (the parked organisations rung, seven rescued patches),
// and so did 516 agent branches. The operator, asked whether `just brief` should warn about it:
// "Yes, build both" (2026-12-16, with `just doctor`).
//
// What it reports, fast (about 2 s on that checkout):
//   - branches with commits the remote lacks: ONE `git rev-list --branches --not --remotes=origin`
//     lists every commit no remote ref reaches, and a branch has commits only here exactly when its
//     tip is in that list (an ancestor of a remote ref is reachable, and so are its ancestors);
//   - minus those the landed ledger proves are on main (scripts/lib/landed.js `ledgerCovers`: the
//     tip is a merged head, or behind one). Every agent branch is squash-merged, so its own commits
//     never reach GitHub; without the ledger every merged agent branch would look "only here";
//   - main's commits not pushed, and stashes (a stash never leaves the computer).
//
// What it does NOT do: the content proof (main already holds every change of the branch), which
// took 5 to 14 s a branch on 2026-12-16, too slow for a status line. `just merged-branches backfill
// --write` runs it over every branch and records the landed ones in the ledger, after which this
// check stops counting them. So "not proven landed" here means exactly that: maybe landed by a
// squash nobody recorded, maybe real work.
//
// Read-only: every git call goes through landed.js (GIT_OPTIONAL_LOCKS=0, no repository pointers
// inherited from a hook). Tested by scripts/tests/local-work.test.js on throwaway repositories.
'use strict';

const path = require('path');
const L = require('./landed');

/** Agent branches: Claude Code's worktree branches (worktree-agent-*, worktree-wf_*, claude/*).
 *  Every other name was chosen by a person or an orchestrator, usually to keep the work (park/*). */
const AGENT = /^(worktree-|claude\/)/;

/** `git for-each-ref` lines (branch, tip, date, subject separated by tabs), parsed. */
function parseRefs(text) {
  return String(text)
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => {
      const [branch, tip, date, ...subject] = line.split('\t');
      return { branch, tip, date, subject: subject.join('\t') };
    });
}

/**
 * The work in this repository that the remote does not have and the ledger does not prove landed.
 * { remote, named: [{branch, tip, date, subject, commits}], agents: [{branch, tip, date, subject}],
 *   mainAhead (null when the remote has no such branch), stashes }
 */
function snapshot(cwd, { remote = 'origin', mainBranch = 'main', ledgerFile } = {}) {
  const repo = L.mainWorktree(cwd);
  const refsRun = L.git(repo, ['for-each-ref', '--format=%(refname:short)%09%(objectname)%09%(committerdate:short)%09%(subject)', 'refs/heads']);
  if (refsRun.status !== 0) throw new Error(`git for-each-ref failed: ${refsRun.stderr.split('\n')[0]}`);
  const listRun = L.git(repo, ['rev-list', '--branches', '--not', `--remotes=${remote}`]);
  if (listRun.status !== 0) throw new Error(`git rev-list failed: ${listRun.stderr.split('\n')[0]}`);
  const onlyHere = new Set(listRun.stdout.split(/\r?\n/).filter(Boolean));
  const { entries } = L.readLedger(ledgerFile || path.join(repo, L.LEDGER_REL));

  const named = [];
  const agents = [];
  for (const ref of parseRefs(refsRun.stdout)) {
    if (ref.branch === mainBranch || !onlyHere.has(ref.tip)) continue;
    if (L.ledgerCovers(repo, entries, ref.branch, ref.tip)) continue;
    if (AGENT.test(ref.branch)) {
      agents.push(ref);
    } else {
      const n = L.git(repo, ['rev-list', '--count', ref.tip, '--not', `--remotes=${remote}`]);
      named.push({ ...ref, commits: n.status === 0 ? Number(n.stdout.trim()) : null });
    }
  }
  // Newest first: the work someone touched last is the likeliest to matter.
  const newest = (a, b) => (a.date < b.date ? 1 : a.date > b.date ? -1 : a.branch.localeCompare(b.branch));
  named.sort(newest);
  agents.sort(newest);

  let mainAhead = null;
  if (L.revParse(repo, `refs/remotes/${remote}/${mainBranch}`)) {
    const a = L.git(repo, ['rev-list', '--count', `refs/remotes/${remote}/${mainBranch}..refs/heads/${mainBranch}`]);
    if (a.status === 0) mainAhead = Number(a.stdout.trim());
  }
  const st = L.git(repo, ['stash', 'list']);
  const stashes = st.status === 0 ? st.stdout.split(/\r?\n/).filter(Boolean).length : 0;
  return { remote, named, agents, mainAhead, stashes };
}

/** True when nothing would be left behind. */
function isEmpty(s) {
  return !s.named.length && !s.agents.length && !s.mainAhead && !s.stashes;
}

/** The one line `just brief` prints after "ONLY HERE:". */
function summaryLine(s, { show = 4 } = {}) {
  if (isEmpty(s)) return `nothing: GitHub (${s.remote}) has every branch, main is pushed, no stashes`;
  const parts = [];
  if (s.named.length) {
    const few = s.named.slice(0, show).map((b) => `${b.branch}${b.commits ? ' +' + b.commits : ''}`).join(', ');
    const more = s.named.length > show ? ` and ${s.named.length - show} more` : '';
    parts.push(`${s.named.length} named branch${s.named.length === 1 ? '' : 'es'} GitHub lacks (${few}${more})`);
  }
  if (s.agents.length) parts.push(`${s.agents.length} agent branch${s.agents.length === 1 ? '' : 'es'} not proven landed`);
  if (s.mainAhead) parts.push(`main ${s.mainAhead} commit${s.mainAhead === 1 ? '' : 's'} ahead of GitHub`);
  if (s.stashes) parts.push(`${s.stashes} stash${s.stashes === 1 ? '' : 'es'}`);
  return parts.join('; ') + ' -- just local-work';
}

module.exports = { AGENT, isEmpty, parseRefs, snapshot, summaryLine };
