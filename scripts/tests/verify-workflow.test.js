// Verify started by hand with `tests` (.github/workflows/verify.yml, 2026-12-23) runs only the tests asked
// for, and what a person types there never becomes the shell's own text. On a push it stays whole.
//
// Run: node --test scripts/tests/verify-workflow.test.js
//
// Seen red 2026-12-23, each in a copy (HOS_VERIFY_YML): with one job's `if` left out ("skipped when only
// some tests are asked for: tooling-linux"), and with a semicolon let through ("refused: x; id").

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const YML = fs.readFileSync(process.env.HOS_VERIFY_YML || path.join(__dirname, '..', '..', '.github', 'workflows', 'verify.yml'), 'utf8').replace(/\r\n/g, '\n');

test('with tests named only the test job runs, and nothing else makes a job be left out', () => {
  const jobs = YML.slice(YML.indexOf('\njobs:\n') + 7).split(/\n(?=  [a-z][a-z-]*:\n)/).map((j) => ({ name: /^\s*([a-z-]+):/.exec(j)[1], cond: (/^    if: (.*)$/m.exec(j) || [])[1] }));
  assert.ok(jobs.length >= 5, `it reads the jobs: ${jobs.map((j) => j.name)}`);
  for (const j of jobs) {
    if (j.name === 'native-tests-linux') assert.strictEqual(j.cond, undefined, 'the test job always runs');
    else assert.strictEqual(j.cond, '${{ !inputs.tests }}', `skipped when only some tests are asked for: ${j.name}`);
  }
});

test('the tests typed never become the shell\'s own text, and only plain ones pass', () => {
  const lines = YML.split('\n').filter((l) => /\$\{\{[^}]*(inputs|github\.event)/.test(l) && !/^    if: /.test(l));
  assert.deepStrictEqual(lines.map((l) => l.trim()), ['TESTS: ${{ inputs.tests }}'], 'they reach the shell through the environment');
  const plain = /plain='([^']+)'/.exec(YML);
  assert.ok(plain && YML.indexOf('=~ $plain') < YML.indexOf('node scripts/lib-tests.js'), 'they are checked before they are used');
  const ok = new RegExp(plain[1]);
  for (const good of ['cut_away', 'cut_away gui::pages::hud', ' --crate humanity-ship recipe ', '--crate humanity-ship']) assert.ok(ok.test(good), `taken: ${good}`);
  for (const bad of ['   ', 'x; id', 'x && id', '$(id)', '`id`', 'x|id', '--force', '--crate', 'a/b', 'a"b', "a'b", 'a\nb', 'a*']) assert.ok(!ok.test(bad), `refused: ${bad}`);
});
