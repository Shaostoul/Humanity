// scripts/lib/exact-path.js and the two checks beside check-doc-paths that use it (2026-12-17,
// BUG-530): a path whose case differs from the file is missing on every computer, as it is on Linux,
// CI and GitHub's pages, though Windows and macOS find the file.
//
// Seen red 2026-12-17 on Windows with each check back on fs.existsSync: the helper's wrong-case
// path read as there, check-doc-links passed `./Guide.md` with Broken: 0, and check-schema-paths
// passed `src/Gui/mod.rs` with Unresolved: 0.
//
// Run: node --test scripts/tests/exact-path.test.js (in `just rig-tests`).

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { existsExact } = require('../lib/exact-path');

const SCRIPTS = path.join(__dirname, '..');

function tree(files) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'exact-path-'));
  for (const [rel, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
    fs.writeFileSync(path.join(root, rel), text);
  }
  return root;
}

test('a path is there only with exactly its case', () => {
  const root = tree({ 'src/gui/mod.rs': '' });
  assert.strictEqual(existsExact(root, path.join(root, 'src/gui/mod.rs')), true, 'the file as it is');
  assert.strictEqual(existsExact(root, path.join(root, 'src/gui')), true, 'its folder');
  assert.strictEqual(existsExact(root, root), true, 'the root itself');
  assert.strictEqual(existsExact(root, path.join(root, 'src/Gui/mod.rs')), false, 'a folder in the wrong case');
  assert.strictEqual(existsExact(root, path.join(root, 'src/gui/Mod.rs')), false, 'a file in the wrong case');
  assert.strictEqual(existsExact(root, path.join(root, 'src/gui/gone.rs')), false, 'a file that is not there');
  assert.strictEqual(existsExact(root, path.join(root, 'src/gui/mod.rs/x')), false, 'a path through a file');
});

test('check-doc-links fails a link whose case differs from the file', () => {
  const root = tree({ 'docs/guide.md': '# Guide\n', 'docs/index.md': 'See [the guide](./guide.md).\n' });
  const run = () => spawnSync(process.execPath, [path.join(SCRIPTS, 'check-doc-links.js')], { env: { ...process.env, HOS_ROOT: root }, encoding: 'utf8' });
  const good = run();
  assert.strictEqual(good.status, 0, good.stdout + good.stderr);
  fs.writeFileSync(path.join(root, 'docs/index.md'), 'See [the guide](./Guide.md).\n');
  const bad = run();
  assert.strictEqual(bad.status, 1, bad.stdout + bad.stderr);
  assert.match(bad.stdout, /docs[\\/]index\.md\s+->\s+\.\/Guide\.md/);
  assert.match(bad.stdout, /Broken: 1/);
});

test('check-schema-paths fails a source path whose case differs from the file', () => {
  const root = tree({
    'Cargo.toml': '[package]\nname = "app"\n\n[workspace]\nmembers = ["."]\n',
    'src/gui/mod.rs': '',
    'schemas/sample.toml': '# Read by src/Gui/mod.rs.\n',
  });
  const r = spawnSync(process.execPath, [path.join(SCRIPTS, 'check-schema-paths.js')], { cwd: root, encoding: 'utf8' });
  assert.strictEqual(r.status, 1, r.stdout + r.stderr);
  assert.match(r.stdout, /src\/Gui\/mod\.rs/);
});
