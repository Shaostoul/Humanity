// scripts/check-doc-paths.js, proven red (2026-12-16): a doc that names a repo file that is not there
// fails, and each thing the check is meant to let through passes.
//
// Run: node --test scripts/tests/check-doc-paths.test.js
//
// Each test builds a small checkout in a temporary folder (git init, a .gitignore, a file or two, a
// and a doc) and runs the script against it through HOS_ROOT.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync, execFileSync } = require('node:child_process');

const SCRIPT = path.join(__dirname, '..', 'check-doc-paths.js');

function checkout(doc) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'doc-paths-'));
  execFileSync('git', ['init', '-q'], { cwd: root });
  for (const d of ['docs/user', 'docs/history', 'docs/crates', 'src/gui', 'crates/humanity-x/src', 'scripts']) {
    fs.mkdirSync(path.join(root, d), { recursive: true });
  }
  fs.writeFileSync(path.join(root, '.gitignore'), 'data/relay.db\ndata/held/\n');
  fs.writeFileSync(path.join(root, 'src/gui/mod.rs'), '');
  fs.writeFileSync(path.join(root, 'crates/humanity-x/src/lib.rs'), '');
  fs.writeFileSync(path.join(root, 'docs/user/guide.md'), doc);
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

// 2026-12-17: this PC said 0 missing paths where Linux CI found two. A Windows checkout writes
// .gitignore with CRLF (core.autocrlf), git reads each "\r\n" blank line as an empty pattern, and
// an empty pattern matches every path that ends in a slash, so asking the folder form `x/` called
// every missing path ignored. The CRLF file is written here by hand, so the test fails the old
// script on Linux as well as on Windows.
test('a CRLF .gitignore with blank lines still lets a missing path fail, and an ignored folder pass', () => {
  const root = checkout('See `tools/list` and `scripts/gone.sh`; the relay keeps `data/held`.\n');
  fs.writeFileSync(path.join(root, '.gitignore'), '# run-time files\r\n\r\ndata/relay.db\r\n\r\ndata/held/\r\n');
  const r = run(root);
  assert.strictEqual(r.code, 1, r.out);
  assert.match(r.out, /docs\/user\/guide\.md: 2 paths/);
  assert.match(r.out, /line 1: tools\/list\n/);
  assert.match(r.out, /line 1: scripts\/gone\.sh/);
});

// Windows and macOS find `src/Gui/mod.rs` when the file is `src/gui/mod.rs`, and their git ignores
// case; Linux does neither, so the path has to fail everywhere.
test('a path whose case differs from the file fails, as it does on Linux', () => {
  const r = run(checkout('See `src/Gui/mod.rs` and `data/Relay.db`.\n'));
  assert.strictEqual(r.code, 1, r.out);
  assert.match(r.out, /2 paths/);
  assert.match(r.out, /src\/Gui\/mod\.rs/);
  assert.match(r.out, /data\/Relay\.db/);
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

test('a planned-files list lets its paths through, and fails once one of them is built', () => {
  const doc = '<!-- planned files: data/plan.ron src/gui/new_page.rs -->\nIt reads `data/plan.ron`, drawn by `src/gui/new_page.rs`.\n';
  const root = checkout(doc);
  assert.strictEqual(run(root).code, 0, run(root).out);
  fs.writeFileSync(path.join(root, 'src/gui/new_page.rs'), '');
  const built = run(root);
  assert.strictEqual(built.code, 1);
  assert.match(built.out, /planned files exist now[^]*src\/gui\/new_page\.rs/);
});

test('a path after "old ", "then " or "formerly ", or marked (moved), passes', () => {
  const r = run(checkout('The old `src/a.rs` is now `src/gui/mod.rs`; then `src/b.rs`; `src/c.rs` (moved).\n'));
  assert.strictEqual(r.code, 0, r.out);
});

test('"no ", "upstream ", (never made), (inside the APK), line lists and placeholders pass', () => {
  const r = run(checkout('There is no `src/a.rs`; upstream `src/b.rs:4`; `data/c.csv` (never made); `assets/m.json` (inside the APK); `src/gui/mod.rs:75,93-98`; `data/media/x.webm`; `docs/reference/findings/2026-..-topic.md`.\n'));
  assert.strictEqual(r.code, 0, r.out);
});
