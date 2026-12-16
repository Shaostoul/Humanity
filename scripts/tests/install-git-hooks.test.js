// The git hooks `just install-hooks` writes (scripts/install-git-hooks.js), generated into a temp
// folder (GIT_HOOKS_DIR) and read, never installed into this checkout.
//
// The failure it closes (found 2026-12-11, fixed 2026-12-16): the pre-commit hook's dead-path check
// listed crates/, which since the crate split (2026-11-01) holds the workspace members, so every
// commit touching a crate was refused. The laptop's setup script installs these hooks.
// RED FIRST (2026-12-16): with crates/ back in the pattern, "crates/ is live" fails.
const { test, after } = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawnSync } = require('child_process');

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hum_githooks_test_'));
after(() => fs.rmSync(dir, { recursive: true, force: true }));
const r = spawnSync(process.execPath, [path.join(__dirname, '..', 'install-git-hooks.js')], { env: { ...process.env, GIT_HOOKS_DIR: dir }, encoding: 'utf8' });
const preCommit = fs.readFileSync(path.join(dir, 'pre-commit'), 'utf8');
// The dead-path check's grep -E pattern, read out of the hook itself.
const pattern = new RegExp((preCommit.match(/grep -qE '([^']+)'/) || [])[1]);

test('the installer writes both hooks', () => {
  assert.strictEqual(r.status, 0, r.stderr);
  assert.ok(fs.existsSync(path.join(dir, 'pre-push')));
  assert.ok(String(pattern) !== '/(?:)/', 'the dead-path pattern was not found in the hook');
});

test('crates/ is live: a commit touching a crate is not refused', () => {
  for (const f of ['crates/humanity-core/src/lib.rs', 'crates/humanity-protocol/Cargo.toml']) assert.ok(!pattern.test(f), f);
});

test('the folders that really are gone are still refused', () => {
  for (const f of ['native/src/main.rs', 'server/src/relay.rs']) assert.ok(pattern.test(f), f);
  for (const f of ['src/lib.rs', 'scripts/doctor.js']) assert.ok(!pattern.test(f), f);
});

test('the refusal never tells an agent to run the orchestrator-only cleanup', () => {
  assert.ok(!preCommit.includes('just clean-worktrees'));
});
