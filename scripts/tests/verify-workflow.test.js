// Verify (.github/workflows/verify.yml) makes every check `just lints` makes. Started by hand with `tests`
// (2026-12-23) it runs only the tests asked for, and what a person types there never becomes the shell's own
// text. On a push it stays whole.
//
// Run: node --test scripts/tests/verify-workflow.test.js
//
// Seen red 2026-12-23, each in a copy (HOS_VERIFY_YML): with one job's `if` left out ("skipped when only
// some tests are asked for: tooling-linux"), and with a semicolon let through ("refused: x; id"). Seen red
// 2026-12-24 on the workflow as it was, which ran 11 of the 52 lints: "in `just lints` and not in GitHub's
// check + lints job: scripts/run-lints.js --all, scripts/build-how-to.js --check, scripts/crate-cards.js
// --check, scripts/check-unreferenced.js".

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const YML = fs.readFileSync(process.env.HOS_VERIFY_YML || path.join(__dirname, '..', '..', '.github', 'workflows', 'verify.yml'), 'utf8').replace(/\r\n/g, '\n');

test('GitHub makes every check `just lints` makes', () => {
  const just = fs.readFileSync(path.join(__dirname, '..', '..', 'Justfile'), 'utf8').replace(/\r\n/g, '\n');
  const recipe = /\nlints:\n((?:[ \t].*\n)+)/.exec(just)[1].split('\n').filter((l) => !/^\s*#/.test(l));
  const made = recipe.map((l) => (/node (scripts\/[\w-]+\.js(?: --[a-z]+)*)/.exec(l) || [])[1]).filter(Boolean);
  assert.ok(made.length >= 8 && made[0] === 'scripts/run-lints.js --all', `it reads the recipe: ${made}`);
  const from = YML.indexOf('\n  verify:\n');
  const job = YML.slice(from, YML.indexOf('\n  native-linux:\n', from)).split('\n').filter((l) => !/^\s*#/.test(l)).join('\n');
  assert.ok(from > 0 && job.includes('name: check + lints'), 'it reads the job');
  const left = made.filter((c) => !job.includes('node ' + c));
  assert.deepStrictEqual(left, [], "in `just lints` and not in GitHub's check + lints job: " + left.join(', '));
});

test('with tests named only the test job runs, and nothing else makes a job be left out', () => {
  const jobs = YML.slice(YML.indexOf('\njobs:\n') + 7).split(/\n(?=  [a-z][a-z-]*:\n)/).map((j) => ({ name: /^\s*([a-z-]+):/.exec(j)[1], cond: (/^    if: (.*)$/m.exec(j) || [])[1] }));
  assert.ok(jobs.length >= 5, `it reads the jobs: ${jobs.map((j) => j.name)}`);
  for (const j of jobs) {
    if (j.name === 'native-tests-linux') assert.strictEqual(j.cond, undefined, 'the test job always runs');
    else assert.strictEqual(j.cond, '${{ !inputs.tests }}', `skipped when only some tests are asked for: ${j.name}`);
  }
});

test('the tests typed never become the shell\'s own text, and only plain ones pass', () => {
  // Asking only whether any were typed, for one of two values written here, carries nothing of them.
  const whether = /\$\{\{ inputs\.(?:tests|write) && '[a-z0-9-]+' \|\| '[a-z0-9-]+' \}\}/g;
  assert.match('A: ${{ inputs.tests }}'.replace(whether, ''), /inputs/, 'the text itself is not let through');
  const lines = YML.replace(whether, '').split('\n').filter((l) => /\$\{\{[^}]*(inputs|github\.event)/.test(l) && !/^\s*if: /.test(l));
  assert.deepStrictEqual(lines.map((l) => l.trim()), ['TESTS: ${{ inputs.tests }}'], 'they reach the shell through the environment');
  const plain = /plain='([^']+)'/.exec(YML);
  assert.ok(plain && YML.indexOf('=~ $plain') < YML.indexOf('node scripts/lib-tests.js'), 'they are checked before they are used');
  const ok = new RegExp(plain[1]);
  for (const good of ['cut_away', 'cut_away gui::pages::hud', ' --crate humanity-ship recipe ', '--crate humanity-ship']) assert.ok(ok.test(good), `taken: ${good}`);
  for (const bad of ['   ', 'x; id', 'x && id', '$(id)', '`id`', 'x|id', '--force', '--crate', 'a/b', 'a"b', "a'b", 'a\nb', 'a*']) assert.ok(!ok.test(bad), `refused: ${bad}`);
});

// Seen red 2027-01-01 in a copy whose step no longer fails: "red while a file of the branch is another".
test('asked to, the tests write their files anew and hand them over, and the run is red until they are in the branch', () => {
  const job = YML.slice(YML.indexOf('\n  native-tests-linux:\n'));
  for (const what of ['SHIP_PLAN', 'RIG_FIXTURE', 'SPEC_SHEETS', 'LOUDNESS', 'NAME_LOOKS']) {
    assert.ok(job.includes(`HUMANITY_WRITE_${what}: \${{ inputs.write && '1' || '0' }}`), `written only when asked for: ${what}`);
  }
  assert.ok(!/HUMANITY_WRITE_GOLDEN:/.test(YML), "the garden's golden state is never written here");
  const step = /      - name: The files the tests wrote anew[\s\S]*?(?=\n\n)/.exec(job)[0];
  assert.strictEqual(step.split('if: ${{ !cancelled() && inputs.write }}').length - 1, 2, 'both steps only then');
  assert.ok(/if \[ -s written\.txt \]; then .*exit 1; fi/.test(step), 'red while a file of the branch is another');
  // Seen red 2027-01-02: a whole run in which one test needed a second try was red for the line that says so, and nothing else.
  assert.ok(/git diff --name-only -- .*':!data\/coordination\/flaky-tests\.jsonl'/.test(step), 'the note of a test that needed a second try is no file to take in');
  assert.ok(/name: written\n\s+path: written\n/.test(step), 'and they can be downloaded');
});

// 2026-12-25: a fetch of the code hung for an hour, until the job's own limit, and main's app tests stood in line behind it.
// Seen red that day with one step's limit left out: "deploy.yml: 1 of 2 fetches have no limit of their own".
test('a fetch of the code that hangs gives up its place in minutes', () => {
  for (const f of ['verify.yml', 'deploy.yml', 'changed.yml']) {
    const steps = fs.readFileSync(path.join(__dirname, '..', '..', '.github', 'workflows', f), 'utf8').replace(/\r\n/g, '\n').split(/\n(?=      - )/).filter((s) => s.startsWith('      - uses: actions/checkout@'));
    const open = steps.filter((s) => !/^        timeout-minutes: 5$/m.test(s));
    assert.ok(steps.length, `it reads the steps: ${f}`);
    assert.strictEqual(open.length, 0, `${f}: ${open.length} of ${steps.length} fetches have no limit of their own`);
  }
});

test('a run of a few tests also compiles the app: code only the tests have is gone there', () => {
  const at = YML.indexOf('cargo check --features native --locked');
  assert.ok(at > YML.indexOf('node scripts/lib-tests.js'), 'the app is compiled in the test job, after the tests');
  assert.ok(YML.slice(at - 120, at).includes('if: ${{ !cancelled() && inputs.tests }}'), 'and only then: a whole run has its two build jobs');
});

// For two months every test that draws passed on GitHub without a graphics card, so without testing anything (2027-01-01).
test('the tests that draw have a card on GitHub, and one that finds none fails', () => {
  const pictures = fs.readFileSync(path.join(__dirname, '..', '..', '.github', 'workflows', 'pictures.yml'), 'utf8');
  for (const [name, yml] of [['verify', YML], ['pictures', pictures]]) {
    const run = yml.lastIndexOf('node scripts/lib-tests.js');
    const card = yml.lastIndexOf('mesa-vulkan-drivers', run);
    assert.ok(card > 0 && yml.slice(card, run).includes("HUMANITY_TEST_GPU_REQUIRED: '1'"), `${name}.yml installs the card, then asks for one`);
  }
});

// The tools' tests run in two jobs since 2027-01-02. Seen red in a copy with the second one left out: "every half has its job".
test('the two halves of the node tests are all of them, each once', () => {
  const job = /\n  tooling-linux:\n[\s\S]*?(?=\n  [a-z][a-z-]*:\n|$)/.exec(YML)[0];
  const halves = /\n {8}half: \[([\d, ]+)\]\n/.exec(job)[1].split(',').map(Number), of = Number(/run: node scripts\/rig-tests\.js --test-shard=\$\{\{ matrix\.half \}\}\/(\d+)\n/.exec(job + '\n')[1]);
  assert.deepStrictEqual(halves, Array.from({ length: of }, (_, i) => i + 1), 'every half has its job');
  assert.ok(/\n {6}fail-fast: false\n/.test(job), 'one that fails does not stop the other');
  // What node makes of it: seven files, each says its name.
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hum-halves-'));
  try {
    const files = ['a', 'b', 'c', 'd', 'e', 'f', 'g'].map((n) => { const f = path.join(dir, n + '.test.js'); fs.writeFileSync(f, `require('node:test')('file ${n}', () => {});`); return f; });
    const env = { ...process.env };
    delete env.NODE_TEST_CONTEXT; // else node takes itself for a file of this run
    const ran = halves.map((h) => [...require('node:child_process').spawnSync(process.execPath, ['--test', '--test-reporter=tap', `--test-shard=${h}/${of}`, ...files], { encoding: 'utf8', env, windowsHide: true }).stdout.matchAll(/^ok \d+ - file (\w)/gm)].map((m) => m[1]));
    assert.strictEqual(ran.flat().sort().join(''), 'abcdefg', `they ran ${ran.map((r) => r.join('')).join(' and ')}`);
    assert.ok(ran.every((r) => r.length >= 3), 'about as many in each');
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});
