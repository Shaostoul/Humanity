// What a run writes only while it runs goes into one folder outside the system's temp folder, and is gone when it ends, however it ends
// (scripts/lib/scratch.js). Every case plays a whole run, with a temp folder and a scratch folder of its own.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { spawn, spawnSync } = require('node:child_process');
const { dir, ON, TEMP } = require('../lib/scratch.js');

const LIB = path.join(__dirname, '..', 'lib', 'scratch.js');

/** A computer with nothing in its two folders, and `run(script, more)`: a script run on it. */
function computer(t) {
  const at = fs.mkdtempSync(path.join(dir(), 'scratch-check-'));
  t.after(() => fs.rmSync(at, { recursive: true, force: true }));
  const [temp, scratch] = ['temp', 'scratch'].map((n) => path.join(at, n));
  fs.mkdirSync(temp);
  const env = { ...process.env, HUMANITY_SCRATCH: scratch, ...Object.fromEntries(TEMP.map((n) => [n, temp])) };
  delete env[ON];
  delete env.CI;
  const script = (body) => ['-e', `const S = require(${JSON.stringify(LIB)}); const fs = require('fs'); const path = require('path'); const os = require('os'); ${body}`];
  const run = (body, more = {}) => spawnSync(process.execPath, script(body), { encoding: 'utf8', env: { ...env, ...more } });
  return { temp, scratch, env, script, run, inTemp: () => fs.readdirSync(temp), inScratch: () => fs.readdirSync(scratch) };
}

const WRITES = "fs.writeFileSync(path.join(S.dir(), 'a.db'), 'x'); fs.mkdirSync(path.join(os.tmpdir(), 'deep', 'er'), { recursive: true });";

test('a run that ends well, fails or throws leaves nothing in either folder', (t) => {
  const pc = computer(t);
  for (const [ending, code] of [['', 0], ['process.exit(3)', 3], ["throw new Error('no')", 1]]) {
    const r = pc.run(`${WRITES} if (!os.tmpdir().startsWith(${JSON.stringify(pc.scratch)})) process.exit(9); ${ending}`);
    assert.equal(r.status, code, r.stderr);
    assert.deepEqual([pc.inTemp(), pc.inScratch()], [[], []], ending);
  }
});

test('what a run starts writes into its folder too, and does not end it', (t) => {
  const pc = computer(t);
  const child = "const S = require(process.env.LIB); require('fs').writeFileSync(require('path').join(S.dir(), 'from-the-child'), ''); process.exit(require('os').tmpdir() === process.env.PARENTS ? 0 : 1)";
  const r = pc.run(`const at = S.dir(); const r = require('child_process').spawnSync(process.execPath, ['-e', ${JSON.stringify(child)}], { env: { ...process.env, LIB: ${JSON.stringify(LIB)}, PARENTS: at } }); process.exit(r.status || (fs.existsSync(path.join(at, 'from-the-child')) ? 0 : 2))`);
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual([pc.inTemp(), pc.inScratch()], [[], []]);
});

test('the folder of a run that was killed is deleted by the next one, and one still running keeps its own', async (t) => {
  const pc = computer(t);
  const start = async () => {
    const p = spawn(process.execPath, pc.script(`${WRITES} console.log('ready'); setTimeout(() => {}, 60000)`), { env: pc.env, stdio: ['ignore', 'pipe', 'inherit'] });
    await new Promise((ready) => p.stdout.once('data', ready));
    return p;
  };
  const end = (p) => new Promise((over) => (p.once('exit', over), p.kill('SIGKILL')));
  const [killed, running] = [await start(), await start()];
  try {
    await end(killed);
    assert.equal(pc.inScratch().length, 2, 'nobody could delete it yet');
    fs.mkdirSync(path.join(pc.scratch, 'ship-design'));
    assert.equal(pc.run('S.dir()').status, 0);
    const left = pc.inScratch();
    assert.equal(left.length, 2, left.join(', '));
    assert.ok(left.includes('ship-design'), 'what is not a run is nobody\'s to delete');
    assert.ok(left.some((n) => n.startsWith(`run-${running.pid}-`)), left.join(', '));
  } finally {
    await end(running);
  }
});

test('a run of tests that leaves something in the temp folder fails on GitHub, and says what', (t) => {
  const pc = computer(t);
  const leaves = `S.strict('these tests'); fs.writeFileSync(path.join(${JSON.stringify(pc.temp)}, 'hum_left.db'), '');`;
  const there = pc.run(leaves, { CI: 'true' });
  assert.equal(there.status, 1);
  assert.match(there.stderr, /these tests: 1 left in .*hum_left\.db/);
  const service = pc.run("S.strict('these tests'); fs.mkdirSync(path.join(TEMP_AT, 'systemd-private-e7b7-systemd-timedated.service-0QHEVB'));".replace('TEMP_AT', JSON.stringify(pc.temp)), { CI: 'true' });
  assert.equal(service.status, 0, `a service of the system that started meanwhile is not theirs: ${service.stderr}`);
  const again = pc.run("S.strict('these tests')", { CI: 'true' });
  assert.equal(again.status, 0, `what was there before is not theirs: ${again.stderr}`);
  fs.rmSync(path.join(pc.temp, 'hum_left.db'));
  const here = pc.run(`${leaves} fs.writeFileSync(path.join(${JSON.stringify(pc.temp)}, 'another-program.txt'), '');`);
  assert.equal(here.status, 0);
  assert.match(here.stderr, /these tests: 1 left in .*hum_left\.db$/m);
});

test('a program is run so from the command line, and a program that goes on after the run keeps the system\'s folder', (t) => {
  const pc = computer(t);
  const r = spawnSync(process.execPath, [LIB, process.execPath, '-e', "require('fs').writeFileSync(require('path').join(require('os').tmpdir(), 'hum_x'), ''); process.exit(4)"], { encoding: 'utf8', env: pc.env });
  assert.equal(r.status, 4, r.stderr);
  assert.deepEqual([pc.inTemp(), pc.inScratch()], [[], []]);
  const after = pc.run(`S.dir(); const e = S.without(process.env); process.exit(e.TEMP === ${JSON.stringify(pc.temp)} && !(S.ON in e) ? 0 : 1)`);
  assert.equal(after.status, 0, after.stderr);
});

test('no script names the system\'s temp folder itself', () => {
  const scripts = path.join(__dirname, '..');
  const may = new Set(['lib/scratch.js', 'clean-test-temp.js', 'tests/scratch.test.js']);
  const wrong = fs.readdirSync(scripts, { recursive: true }).map((f) => String(f).replace(/\\/g, '/'))
    .filter((f) => /\.(js|mjs|cjs)$/.test(f) && !may.has(f) && /\btmpdir\s*\(/.test(fs.readFileSync(path.join(scripts, f), 'utf8')));
  assert.deepEqual(wrong, [], 'use require("./lib/scratch.js").dir()');
});
