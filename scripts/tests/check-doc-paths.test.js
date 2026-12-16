// scripts/check-doc-paths.js, proven red (2026-12-16): a doc that names a repo file that is not there
// fails, and each thing the check is meant to let through passes.
//
// Run: node --test scripts/tests/check-doc-paths.test.js
//
// Each test builds a small checkout in a temporary folder (git init, a .gitignore, a file or two, a
// doc and a budget) and runs the script against it through HOS_ROOT.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync, execFileSync } = require('node:child_process');

const SCRIPT = path.join(__dirname, '..', 'check-doc-paths.js');

function checkout(doc, budget = {}) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'doc-paths-'));
  execFileSync('git', ['init', '-q'], { cwd: root });
  for (const d of ['docs/user', 'docs/history', 'docs/crates', 'src/gui', 'crates/humanity-x/src', 'scripts']) {
    fs.mkdirSync(path.join(root, d), { recursive: true });
  }
  fs.writeFileSync(path.join(root, '.gitignore'), 'data/relay.db\ndata/held/\n');
  fs.writeFileSync(path.join(root, 'src/gui/mod.rs'), '');
  fs.writeFileSync(path.join(root, 'crates/humanity-x/src/lib.rs'), '');
  fs.writeFileSync(path.join(root, 'docs/user/guide.md'), doc);
  fs.writeFileSync(path.join(root, 'scripts/doc-paths-budget.json'), JSON.stringify({ docs: budget }));
  return root;
}

function run(root, ...args) {
  const r = spawnSync('node', [SCRIPT, ...args], { env: { ...process.env, HOS_ROOT: root }, encoding: 'utf8' });
  return { code: r.status, out: r.stdout + r.stderr };
}

test('a doc naming a file that is not there fails, naming the line and the path', () => {
  const r = run(checkout('Intro.\nSee `src/gui/gone.rs` for it.\n'));
  assert.strictEqual(r.code, 1);
  assert.match(r.out, /docs\/user\/guide\.md: 1 paths/);
  assert.match(r.out, /line 2: src\/gui\/gone\.rs/);
});

test('real files, modules, symbols, line numbers and patterns pass', () => {
  const r = run(checkout('`src/gui/mod.rs`, `src/gui` and `src/gui/mod.rs::draw`, `src/gui/mod.rs:12`, `src/gui/*.rs`, `src/NAME/mod.rs`, `web/pages/X.html`, `src/gui/your_page.rs`.\n'));
  assert.strictEqual(r.code, 0, r.out);
});

test('files git ignores (made at run time) pass, as written or as a folder', () => {
  const r = run(checkout('The relay writes `data/relay.db` and `data/held` and `data/held/x.bin`.\n'));
  assert.strictEqual(r.code, 0, r.out);
});

test('a file named on purpose passes when marked, or named as the wrong place', () => {
  const r = run(checkout('A `src/gui/next.rs` (planned) page; `src/gui/old.rs` (removed); in `src/gui/mod.rs`, not `src/old/mod.rs`.\n'));
  assert.strictEqual(r.code, 0, r.out);
});

test('a crate card finds a src/ path inside its crate', () => {
  const root = checkout('nothing\n');
  fs.writeFileSync(path.join(root, 'docs/crates/humanity-x.md'), 'Its root is `src/lib.rs`; `src/nope.rs` is not.\n');
  const r = run(root);
  assert.strictEqual(r.code, 1);
  assert.match(r.out, /humanity-x\.md: 1 paths/);
  assert.match(r.out, /src\/nope\.rs/);
});

test('records (docs/history, dated docs) are not read', () => {
  const root = checkout('nothing\n');
  fs.writeFileSync(path.join(root, 'docs/history/old.md'), '`src/gone.rs`\n');
  fs.writeFileSync(path.join(root, 'docs/user/audit-2026-01-01.md'), '`src/gone.rs`\n');
  assert.strictEqual(run(root).code, 0);
});

test('a budget holds a doc at its count, fails above it, and asks to be lowered below it', () => {
  const doc = '`src/a.rs` `src/b.rs`\n';
  assert.strictEqual(run(checkout(doc, { 'docs/user/guide.md': 2 })).code, 0);
  assert.strictEqual(run(checkout(doc, { 'docs/user/guide.md': 1 })).code, 1);
  const lower = run(checkout(doc, { 'docs/user/guide.md': 3 }));
  assert.strictEqual(lower.code, 1);
  assert.match(lower.out, /lower their budgets/);
});

test('--write-budget lowers a budget and refuses to raise one', () => {
  const root = checkout('`src/a.rs`\n', { 'docs/user/guide.md': 3 });
  assert.strictEqual(run(root, '--write-budget').code, 0);
  const b = JSON.parse(fs.readFileSync(path.join(root, 'scripts/doc-paths-budget.json'), 'utf8'));
  assert.deepStrictEqual(b.docs, { 'docs/user/guide.md': 1 });
  const over = checkout('`src/a.rs` `src/b.rs`\n', { 'docs/user/guide.md': 1 });
  assert.strictEqual(run(over, '--write-budget').code, 1);
});
