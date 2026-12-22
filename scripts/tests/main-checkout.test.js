// Tests for scripts/hooks/main-checkout.js: a session another session launched never works in the
// shared checkout (2026-12-21). Run: node scripts/tests/main-checkout.test.js
'use strict';
const assert = require('assert');
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const hook = path.join(__dirname, '..', 'hooks', 'main-checkout.js');
const { review, startWords, launched, sharedCheckout } = require(hook);
const { shell } = require('../hooks/tool-guard.js');

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'main-checkout-'));
process.on('exit', () => fs.rmSync(tmp, { recursive: true, force: true }));
const write = (name, text) => {
  const f = path.join(tmp, name);
  fs.mkdirSync(path.dirname(f), { recursive: true });
  fs.writeFileSync(f, text);
  return f;
};

// A shared checkout with one worktree, laid out as git lays them out.
const MAIN = path.join(tmp, 'repo');
const WT = path.join(MAIN, '.claude', 'worktrees', 'lane');
fs.mkdirSync(path.join(MAIN, '.git', 'worktrees', 'lane'), { recursive: true });
write('repo/.claude/worktrees/lane/.git', `gitdir: ${path.join(MAIN, '.git', 'worktrees', 'lane').replace(/\\/g, '/')}\n`);

const ID = '11111111-2222-3333-4444-555555555555';
const first = (via) => JSON.stringify({ type: 'derived-from', v: 1, sessionId: ID, sessions: [{ type: 'claude_code_session', id: 'x', via }] });
const LAUNCHED = write('launched.jsonl', first('launch') + '\n{"type":"user"}\n');
const OPENED = write('opened.jsonl', '{"type":"api-request-route","provider":"anthropic"}\n');
const list = write('let-in.txt', '');
const opts = { main: MAIN, env: {}, list };

const call = (tool_name, tool_input, cwd = MAIN, transcript_path = LAUNCHED, o = opts) =>
  review({ tool_name, tool_input, cwd, transcript_path, session_id: ID }, shell, o).length > 0;
const bash = (command, cwd, transcript) => call('Bash', { command }, cwd, transcript);
const m = MAIN.replace(/\\/g, '/');

const cases = [
  // [description, refused?, expected]
  ['writing a file of the shared checkout', call('Write', { file_path: path.join(MAIN, 'docs', 'a.md') }), true],
  ['editing one', call('Edit', { file_path: path.join(MAIN, 'data', 'i18n', 'en.json') }), true],
  ['editing one from a worktree', call('Edit', { file_path: path.join(MAIN, 'src', 'lib.rs') }, WT), true],
  ['editing a notebook there', call('NotebookEdit', { notebook_path: path.join(MAIN, 'x.ipynb') }), true],
  ['writing in its worktree', call('Write', { file_path: path.join(WT, 'docs', 'a.md') }, WT), false],
  ['writing in its worktree before moving there', call('Write', { file_path: path.join(WT, 'docs', 'a.md') }), false],
  ['writing outside the repo (scratch, memory)', call('Write', { file_path: path.join(tmp, 'scratch', 'a.md') }), false],
  ['a folder whose name only starts the same', call('Write', { file_path: MAIN + '-other/a.md' }), false],

  ['a commit in the shared checkout', bash('git commit -F msg.txt'), true],
  ['a push from the shared checkout', bash('git push origin main'), true],
  ['a branch switch there', bash('git checkout -b mine'), true],
  ['a commit there from a worktree, by -C', bash(`git -C "${m}" commit -F msg.txt`, WT), true],
  ['a commit there from a worktree, by cd', bash(`cd "${m}" && git commit -F msg.txt`, WT), true],
  ['a build there', bash('cargo build --release'), true],
  ['a recipe there', bash('just ship "x"'), true],
  ['a script there', bash('node scripts/build-library.js'), true],
  ['a redirect into a file there', bash('echo hi > docs/a.md'), true],
  ['an append hidden after a read', bash('cat a.md >> b.md'), true],
  ['sed -i there', bash('sed -i s/a/b/ docs/a.md'), true],
  ['find -delete there', bash('find . -name "*.tmp" -delete'), true],
  ['a command inside $( )', bash('echo $(rm -rf docs)'), true],
  ['a write after a read', bash('ls && rm docs/a.md'), true],
  ['a PowerShell write there', call('PowerShell', { command: 'Remove-Item docs\\a.md' }), true],

  ['reading there', bash('git status --short && sed -n 1,40p CLAUDE.md | head -20'), false],
  ['searching there, errors thrown away', bash('grep -rn "a > b" docs 2>/dev/null | wc -l'), false],
  ['a loop that reads', bash('for f in a b; do cat "$f"; done'), false],
  ['the log', bash('git log --oneline -5 | cat'), false],
  ['a PowerShell read there', call('PowerShell', { command: 'Get-ChildItem docs | Select-Object -First 5' }), false],
  ['making its worktree', bash('git fetch origin && git worktree add -b mine .claude/worktrees/lane origin/main'), false],
  ['working in the worktree by cd', bash(`cd "${m}/.claude/worktrees/lane" && node scripts/x.js && git commit -F m.txt`), false],
  ['committing in its worktree', bash('git add a.md && git commit -F m.txt && git push', WT), false],
  ['building in its worktree', bash('cargo build --release', WT), false],
  ['a tool with neither a file nor a command', call('EnterWorktree', { name: 'lane' }), false],

  ['a session the operator opened, writing', call('Write', { file_path: path.join(MAIN, 'a.md') }, MAIN, OPENED), false],
  ['a session the operator opened, committing', bash('git commit -F m.txt', MAIN, OPENED), false],
  ['no transcript to read', bash('git commit -F m.txt', MAIN, path.join(tmp, 'none.jsonl')), false],
  ['a first line that is not JSON', bash('git commit -F m.txt', MAIN, write('odd.jsonl', 'not json\n')), false],
  ['a fork the operator made', bash('git commit -F m.txt', MAIN, write('fork.jsonl', first('fork') + '\n')), false],
  ['a cloud session', call('Bash', { command: 'git commit -F m.txt' }, MAIN, LAUNCHED, { ...opts, env: { CLAUDE_CODE_REMOTE: 'true' } }), false],
  ['a session let in by name', call('Bash', { command: 'git commit -F m.txt' }, MAIN, LAUNCHED, { ...opts, list: write('in.txt', ID + '\n') }), false],
  ['another session let in, not this one', call('Bash', { command: 'git commit -F m.txt' }, MAIN, LAUNCHED, { ...opts, list: write('in2.txt', ID.replace(/1/g, '9') + '\n') }), true],
];
if (process.platform === 'win32') {
  const bashed = m.replace(/^([a-zA-Z]):/, (_, d) => '/' + d.toLowerCase());
  cases.push(['a commit there named the Git Bash way', bash(`cd ${bashed} && git commit -F m.txt`, WT), true]);
  cases.push(['a file named in another case', call('Write', { file_path: MAIN.toUpperCase() + '\\A.MD' }), true]);
}

let failed = 0;
for (const [name, got, want] of cases) {
  const ok = got === want;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}`);
}

const check = (name, fn) => {
  try {
    fn();
    console.log(`ok   ${name}`);
  } catch (e) {
    failed++;
    console.log(`FAIL ${name}: ${e.message}`);
  }
};
check('the shared checkout is found from itself and from a worktree', () => {
  assert.strictEqual(path.resolve(sharedCheckout(MAIN)), path.resolve(MAIN));
  assert.strictEqual(path.resolve(sharedCheckout(WT)), path.resolve(MAIN));
  assert.strictEqual(sharedCheckout(tmp), null);
});
check('a launched session starting there is told; one in a worktree, or opened by hand, is not', () => {
  const at = (cwd, transcript_path) => startWords({ cwd, transcript_path, session_id: ID }, opts);
  assert.match(at(MAIN, LAUNCHED), /EnterWorktree/);
  assert.strictEqual(at(WT, LAUNCHED), '');
  assert.strictEqual(at(MAIN, OPENED), '');
});
check('the hook itself is quiet and passes on nonsense', () => {
  const r = spawnSync(process.execPath, [hook], { input: 'nonsense', encoding: 'utf8' });
  assert.strictEqual(r.status, 0);
  assert.strictEqual(r.stdout, '');
});
check('`allow` lets one session in, and refuses anything that is not a session id', () => {
  const env = { ...process.env, LOCALAPPDATA: tmp, HOME: tmp, USERPROFILE: tmp };
  assert.strictEqual(spawnSync(process.execPath, [hook, 'allow', 'x'], { env }).status, 2);
  const r = spawnSync(process.execPath, [hook, 'allow', ID], { env, encoding: 'utf8' });
  assert.strictEqual(r.status, 0, r.stderr);
  const kept = r.stdout.match(/\((.+)\)/)[1];
  assert.ok(path.resolve(kept).startsWith(path.resolve(tmp)), kept);
  assert.strictEqual(launched({ transcript_path: LAUNCHED, session_id: ID }, { env: {}, list: kept }), false);
});
check('the settings run it at the start and on every tool that writes', () => {
  const s = JSON.parse(fs.readFileSync(path.join(__dirname, '..', '..', '.claude', 'settings.json'), 'utf8'));
  const runs = (groups, script) => groups.filter((g) => g.hooks.some((h) => h.command.includes(script)));
  assert.strictEqual(runs(s.hooks.SessionStart, 'main-checkout.js').length, 1);
  const guard = runs(s.hooks.PreToolUse, 'tool-guard.js');
  for (const tool of ['Bash', 'PowerShell', 'Write', 'Edit', 'NotebookEdit']) {
    assert.ok(guard.some((g) => new RegExp(`^(?:${g.matcher})$`).test(tool)), tool);
  }
});

console.log(failed ? `${failed} FAILED` : `all ${cases.length + 5} passed`);
process.exit(failed ? 1 : 0);
