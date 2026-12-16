// `just local-work` and the ONLY HERE line of `just brief` (scripts/lib/local-work.js,
// scripts/local-work.js), on throwaway repositories in the OS temp folder (prefix hum_localwork_),
// with a bare repository standing in for GitHub. Never this checkout.
//
// The scenario has one of each kind of branch: pushed (GitHub has it), behind (an ancestor of
// GitHub's main), park/idea (named, two commits only here), worktree-agent-landed (squash-merged
// and in the ledger), worktree-agent-open (not landed), plus one unpushed main commit and a stash.
//
// RED FIRST (2026-12-16): each guard was broken in turn and the named tests failed:
// - the "only here" filter dropped (every branch counted): "the scenario" (pushed, behind listed).
// - the ledger ignored: "the scenario" (worktree-agent-landed listed as not proven landed).
// - the AGENT pattern matching nothing: "the scenario" (agent branches counted as named).
// - mainAhead compared the wrong way (main..origin/main): "the scenario".
// - summaryLine's empty case removed: "a checkout GitHub has all of".
const { test, after } = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawnSync } = require('child_process');
const ROOT = path.join(__dirname, '..');
const L = require(path.join(ROOT, 'lib', 'landed.js'));
const W = require(path.join(ROOT, 'lib', 'local-work.js'));

const temps = [];
after(() => { for (const d of temps) fs.rmSync(d, { recursive: true, force: true }); });

function setup() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hum_localwork_test_'));
  temps.push(dir);
  const hooks = path.join(dir, '.nohooks');
  fs.mkdirSync(hooks);
  const g = (cwd, ...args) => {
    const r = spawnSync('git', args, { cwd, encoding: 'utf8', env: L.cleanEnv() });
    if (r.status !== 0) throw new Error(`git ${args.join(' ')}: ${r.stderr}`);
    return r.stdout.trim();
  };
  const origin = path.join(dir, 'origin.git');
  const repo = path.join(dir, 'repo');
  fs.mkdirSync(repo);
  g(dir, 'init', '-q', '--bare', '-b', 'main', origin);
  g(repo, 'init', '-q', '-b', 'main');
  for (const [k, v] of [['user.name', 'test'], ['user.email', 'test@example.invalid'], ['commit.gpgsign', 'false'], ['core.hooksPath', hooks], ['core.autocrlf', 'false']]) g(repo, 'config', k, v);
  g(repo, 'remote', 'add', 'origin', origin);
  const commit = (msg, file, text) => {
    fs.writeFileSync(path.join(repo, file), text);
    g(repo, 'add', '--', file);
    g(repo, 'commit', '-q', '--no-verify', '-m', msg);
    return g(repo, 'rev-parse', 'HEAD');
  };
  const ledger = path.join(dir, 'ledger.jsonl');
  return { dir, repo, g, commit, ledger };
}

test('the scenario: only the work GitHub lacks and the ledger does not prove landed', () => {
  const { repo, g, commit, ledger } = setup();
  commit('base', 'a.txt', 'a\n');
  g(repo, 'branch', 'behind');
  g(repo, 'push', '-q', 'origin', 'main');

  g(repo, 'checkout', '-q', '-b', 'pushed');
  commit('pushed work', 'p.txt', 'p\n');
  g(repo, 'push', '-q', 'origin', 'pushed');

  g(repo, 'checkout', '-q', '-b', 'park/idea', 'main');
  commit('idea one', 'i.txt', 'one\n');
  commit('idea two', 'i.txt', 'one\ntwo\n');

  g(repo, 'checkout', '-q', '-b', 'worktree-agent-landed', 'main');
  const landedTip = commit('landed work', 'l.txt', 'l\n');
  g(repo, 'checkout', '-q', '-b', 'worktree-agent-open', 'main');
  commit('open work', 'o.txt', 'o\n');

  // The merge-agent skill's squash, recorded in the ledger as `just record-merge` would.
  g(repo, 'checkout', '-q', 'main');
  g(repo, 'merge', '--squash', 'worktree-agent-landed');
  g(repo, 'commit', '-q', '--no-verify', '-m', 'landed work (squash)');
  const squash = g(repo, 'rev-parse', 'HEAD');
  L.appendLedger(ledger, { branch: 'worktree-agent-landed', head: landedTip, squash, how: 'merge-step', content: 'full' });
  g(repo, 'push', '-q', 'origin', 'main');

  commit('not pushed yet', 'a.txt', 'a\nb\n');
  fs.writeFileSync(path.join(repo, 'a.txt'), 'a\nb\nstashed\n');
  g(repo, 'stash', '-q');

  const s = W.snapshot(repo, { ledgerFile: ledger });
  assert.deepStrictEqual(s.named.map((b) => [b.branch, b.commits]), [['park/idea', 2]]);
  assert.deepStrictEqual(s.agents.map((b) => b.branch), ['worktree-agent-open']);
  assert.strictEqual(s.mainAhead, 1);
  assert.strictEqual(s.stashes, 1);
  assert.strictEqual(W.isEmpty(s), false);
  assert.strictEqual(
    W.summaryLine(s),
    '1 named branch GitHub lacks (park/idea +2); 1 agent branch not proven landed; main 1 commit ahead of GitHub; 1 stash -- just local-work',
  );
});

test('a checkout GitHub has all of says so', () => {
  const { repo, g, commit, ledger } = setup();
  commit('base', 'a.txt', 'a\n');
  g(repo, 'push', '-q', 'origin', 'main');
  const s = W.snapshot(repo, { ledgerFile: ledger });
  assert.strictEqual(W.isEmpty(s), true);
  assert.match(W.summaryLine(s), /^nothing: GitHub \(origin\) has every branch/);
});

test('the AGENT pattern: Claude Code\'s worktree branches, and nothing a person names', () => {
  for (const b of ['worktree-agent-a06ff8f5fe23eed4f', 'worktree-wf_5825babb-4ba-1', 'claude/affectionate-mcclintock-c31ba1']) assert.ok(W.AGENT.test(b), b);
  for (const b of ['park/org-rung-6a', 'home-data-model', 'merge-rung3ac', 'worktrees-notes']) assert.ok(!W.AGENT.test(b), b);
});
