// scripts/rotate-journal.js: what it moves, and that a question never runs it (2026-12-21: `--help`
// was read as "keep 30" and rotated the journal).
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

/** A scratch repo holding the script and a journal of `n` decisions, newest at the bottom. */
function scratch(t, n) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'rotate-journal-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  fs.mkdirSync(path.join(root, 'scripts'));
  fs.mkdirSync(path.join(root, 'data', 'coordination'), { recursive: true });
  fs.copyFileSync(path.join(__dirname, '..', 'rotate-journal.js'), path.join(root, 'scripts', 'rotate-journal.js'));
  const journal = path.join(root, 'data', 'coordination', 'orchestrator_state.json');
  const recent_decisions = Array.from({ length: n }, (_, i) => ({ date: `2026-12-${String(i + 1).padStart(2, '0')}`, decision: `decision ${i + 1}`, why: 'because' }));
  fs.writeFileSync(journal, JSON.stringify({ recent_decisions }, null, 2) + '\n');
  return {
    run: (...args) => spawnSync(process.execPath, [path.join(root, 'scripts', 'rotate-journal.js'), ...args], { encoding: 'utf8' }),
    text: () => fs.readFileSync(journal, 'utf8'),
    kept: () => JSON.parse(fs.readFileSync(journal, 'utf8')).recent_decisions.map((d) => d.decision),
    archive: () => path.join(root, 'docs', 'history', 'journal-archive-2026-12.md'),
  };
}

test('asking what it does, or an argument it does not know, moves nothing', (t) => {
  const s = scratch(t, 31);
  const before = s.text();
  for (const [args, status] of [[['--help'], 0], [['-h'], 0], [['--keep=5'], 2], [['0'], 2], [['5x'], 2], [['5', '6'], 2]]) {
    const r = s.run(...args);
    assert.strictEqual(r.status, status, args.join(' '));
    assert.match(r.stdout, /usage: .*\n.*Nothing was moved/, args.join(' '));
    assert.strictEqual(s.text(), before, args.join(' '));
    assert.ok(!fs.existsSync(s.archive()), args.join(' '));
  }
});

test('the oldest move to their month and the newest stay, 30 of them unless told', (t) => {
  const s = scratch(t, 31);
  assert.strictEqual(s.run().status, 0);
  assert.strictEqual(s.kept().length, 30);
  assert.strictEqual(s.kept()[0], 'decision 2');
  assert.match(fs.readFileSync(s.archive(), 'utf8'), /decision 1\b/);
  assert.strictEqual(s.run('2').status, 0);
  assert.deepStrictEqual(s.kept(), ['decision 30', 'decision 31']);
  assert.match(fs.readFileSync(s.archive(), 'utf8'), /decision 29\b/);
});
