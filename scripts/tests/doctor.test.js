// `just doctor` (scripts/doctor.js, scripts/lib/doctor-checks.js), on a fake computer: every
// command answer, file and clock is canned, so nothing here touches the real machine, the network
// or a sign-in.
//
// RED FIRST (2026-12-16): each guard below was broken in turn and the named tests failed:
// - the gh sign-in check reduced to "installed": "not signed in to GitHub is MISSING".
// - the Pascal rule dropped: "a GTX 10 card on the 590 driver is MISSING".
// - the share guard's freshness ignored (installed = ok): "the share guard counts only when it is
//   running".
// - the auth output printed in the detail: "no token, email or key ever reaches the report".
// - runAll without its try/catch: "one broken check does not hide the others".
// - the crontab line not required: "the disk guard must be scheduled".
const { test } = require('node:test');
const assert = require('node:assert');
const path = require('path');
const D = require(path.join(__dirname, '..', 'lib', 'doctor-checks.js'));

const NOW = Date.parse('2026-12-16T12:00:00Z');
// Paths compare with forward slashes and no drive letter, so the same test reads alike on Windows.
const norm = (p) => String(p).replace(/^[A-Za-z]:/, '').replace(/\\/g, '/');

/** A computer where everything is ready; `over` changes what a test needs. */
function fakeSys(over = {}) {
  const answers = {
    'git config user.name': { status: 0, stdout: 'Someone\n' },
    'git config user.email': { status: 0, stdout: 'someone@example.invalid\n' },
    'git ls-remote --exit-code origin HEAD': { status: 0, stdout: 'abc\tHEAD\n' },
    'git rev-parse --git-path hooks': { status: 0, stdout: '/r/.git/hooks\n' },
    'rustc -V': { status: 0, stdout: 'rustc 1.100.1 (20ddd0171 2026-11-25)\n' },
    'just --version': { status: 0, stdout: 'just 1.46.0\n' },
    'gh --version': { status: 0, stdout: 'gh version 2.80.0\n' },
    'gh auth status': { status: 0, stdout: 'Logged in to github.com account someone (keyring)\n  - Token: gho_NEVERPRINTME\n' },
    'claude --version': { status: 0, stdout: '2.5.0 (Claude Code)\n' },
    'build-slot.js status': { status: 0, stdout: 'build slot: installed and current (/r/.cargo/hos-build-slot)\n' },
    'crontab -l': { status: 0, stdout: '17 * * * * cd "/r" && node scripts/pc-disk-guard.js --drive "/r"\n' },
    'schtasks /query /tn HumanityOS Dev Disk Guard': { status: 0, stdout: '' },
    'schtasks /query /tn HumanityOS PC Share Guard': { status: 0, stdout: '' },
    'nvidia-smi --query-gpu=name,driver_version --format=csv,noheader': { status: 0, stdout: 'NVIDIA GeForce GTX 1080, 580.95\n' },
    ...(over.answers || {}),
  };
  const files = {
    '/r/rust-toolchain.toml': '[toolchain]\nchannel = "1.100.1"\n',
    '/r/.node-version': '26.15.1\n',
    '/r/.git/hooks/pre-commit': '# Auto-installed by: node scripts/install-git-hooks.js\n',
    '/h/AppData/Local/HumanityOS/disk-guard-last.json': JSON.stringify({ at: new Date(NOW - 3600000).toISOString(), actions: [] }),
    '/r/data/stars-athyg.bin': 'x',
    '/r/data/stars-gaia25m.bin': 'x',
    '/r/data/galaxy_glow_ultra.png': 'x',
    '/h/.claude/projects/-r/memory/MEMORY.md': '# memory\n',
    '/h/.ssh/config': 'Host humanity-vps\n  HostName example.invalid\nHost humanity-laptop\n  HostName 192.0.2.1\n',
    ...(over.files || {}),
  };
  const dirs = { '/r/data/models/packs': ['a'], '/r/data/characters/packs': ['b'], '/r/data/music/packs': ['c'], ...(over.dirs || {}) };
  const mtimes = { '/h/AppData/Local/HumanityOS/share-guard.json': NOW - 60000, ...(over.mtimes || {}) };
  const calls = [];
  const sys = {
    platform: 'linux',
    repo: '/r',
    home: '/h',
    env: {},
    nodeVersion: 'v26.15.1',
    totalmem: 32 * 1073741824,
    now: () => NOW,
    run(cmd, args) {
      const key = [path.basename(cmd).replace(/\.exe$/i, ''), ...args].join(' ');
      calls.push(key);
      for (const [k, v] of Object.entries(answers)) if (key === k || key.endsWith(k)) return { stdout: '', stderr: '', ...v };
      return { status: null, stdout: '', stderr: `spawn ${cmd} ENOENT` };
    },
    read: (p) => (norm(p) in files ? files[norm(p)] : null),
    exists: (p) => norm(p) in files,
    listDir: (p) => dirs[norm(p)] || [],
    mtime(p) {
      if (!(norm(p) in mtimes)) throw new Error('ENOENT');
      return mtimes[norm(p)];
    },
    statfs: () => ({ bavail: 400e9 / 4096, bsize: 4096 }),
    localWork: () => ({ remote: 'origin', named: [], agents: [], mainAhead: 0, stashes: 0 }),
    calls,
    ...(over.sys || {}),
  };
  return sys;
}

const byName = (results, name) => results.find((r) => r.name === name);
const levelOf = (sys, name) => byName(D.runAll(sys), name).level;

test('a ready Linux laptop has nothing missing', () => {
  const r = D.runAll(fakeSys());
  assert.deepStrictEqual(r.filter((x) => x.level === 'missing').map((x) => x.name), []);
  assert.strictEqual(byName(r, 'Graphics').detail, 'NVIDIA GeForce GTX 1080, driver 580.95');
  assert.strictEqual(byName(r, 'Share guard').level, 'info', 'a dedicated box needs no share guard');
  assert.ok(!r.some((x) => x.name === 'Laptop alias'), 'the laptop alias is a Windows PC question');
});

test('Node older than .node-version is a warning naming the pinned version; the pin or newer is ok', () => {
  const at = (nodeVersion) => byName(D.runAll(fakeSys({ sys: { nodeVersion } })), 'Node.js');
  for (const v of ['v24.13.1', 'v26.14.0']) {
    assert.strictEqual(at(v).level, 'warn', v);
    assert.match(at(v).detail, /26\.15\.1.*can hang/, v);
    assert.match(at(v).fix, /26\.15\.1/, v);
  }
  for (const v of ['v26.15.1', 'v26.16.0', 'v28.0.0']) assert.strictEqual(at(v).level, 'ok', v);
});

test('not signed in to GitHub is MISSING, and gh not installed too', () => {
  assert.strictEqual(levelOf(fakeSys({ answers: { 'gh auth status': { status: 1, stdout: '' } } }), 'GitHub CLI'), 'missing');
  assert.strictEqual(levelOf(fakeSys({ answers: { 'gh --version': { status: null } } }), 'GitHub CLI'), 'missing');
});

test('no token, email or key ever reaches the report', () => {
  const text = JSON.stringify(D.runAll(fakeSys()));
  assert.ok(!text.includes('gho_NEVERPRINTME'), 'the gh token was printed');
  assert.ok(!text.includes('someone@example.invalid'), 'the git email was printed');
  assert.ok(!text.includes('192.0.2.1') && !text.includes('example.invalid'), 'an ssh host address was printed');
});

test('a rustc other than the pinned one is a warning', () => {
  const sys = fakeSys({ answers: { 'rustc -V': { status: 0, stdout: 'rustc 1.97.1 (x 2026-01-01)\n' } } });
  const r = byName(D.runAll(sys), 'Rust');
  assert.strictEqual(r.level, 'warn');
  assert.match(r.detail, /1\.97\.1.*pins 1\.100\.1/);
});

test('a GTX 10 card on the 590 driver is MISSING; the same driver number on Windows is not judged', () => {
  const pascal590 = { 'nvidia-smi --query-gpu=name,driver_version --format=csv,noheader': { status: 0, stdout: 'NVIDIA GeForce GTX 1080, 590.12\n' } };
  assert.strictEqual(levelOf(fakeSys({ answers: pascal590 }), 'Graphics'), 'missing');
  assert.strictEqual(levelOf(fakeSys({ answers: pascal590, sys: { platform: 'win32' } }), 'Graphics'), 'ok');
  assert.strictEqual(levelOf(fakeSys({ answers: { 'nvidia-smi --query-gpu=name,driver_version --format=csv,noheader': { status: null } } }), 'Graphics'), 'warn');
});

test('the disk guard must be scheduled, and must have run lately', () => {
  assert.strictEqual(levelOf(fakeSys({ answers: { 'crontab -l': { status: 0, stdout: '0 * * * * echo other\n' } } }), 'Disk guard'), 'missing');
  assert.strictEqual(levelOf(fakeSys({ answers: { 'crontab -l': { status: 1, stdout: '' } } }), 'Disk guard'), 'missing');
  const old = { '/h/AppData/Local/HumanityOS/disk-guard-last.json': JSON.stringify({ at: new Date(NOW - 10 * 3600000).toISOString() }) };
  assert.strictEqual(levelOf(fakeSys({ files: old }), 'Disk guard'), 'warn');
  // On Windows the scheduled task is what counts.
  assert.strictEqual(levelOf(fakeSys({ sys: { platform: 'win32' }, answers: { 'schtasks /query /tn HumanityOS Dev Disk Guard': { status: 1 } } }), 'Disk guard'), 'missing');
  assert.strictEqual(levelOf(fakeSys({ sys: { platform: 'win32' } }), 'Disk guard'), 'ok');
});

test('the share guard counts only when it is running (the PC on 2026-12-16)', () => {
  const win = { platform: 'win32' };
  assert.strictEqual(levelOf(fakeSys({ sys: win }), 'Share guard'), 'ok');
  // Installed, but its status file is weeks old: not protecting anything.
  const stale = { '/h/AppData/Local/HumanityOS/share-guard.json': Date.parse('2026-10-25T03:35:00Z') };
  const r = byName(D.runAll(fakeSys({ sys: win, mtimes: stale })), 'Share guard');
  assert.strictEqual(r.level, 'missing');
  assert.match(r.detail, /installed but not running; it last ran 2026-10-25/);
  const none = fakeSys({ sys: { ...win, mtime: () => { throw new Error('ENOENT'); } }, answers: { 'schtasks /query /tn HumanityOS PC Share Guard': { status: 1 } } });
  assert.match(byName(D.runAll(none), 'Share guard').detail, /not installed; it has never run here/);
});

test("Claude's memory folder is named the way Claude Code names it", () => {
  const seg = (home, repo) => path.basename(path.dirname(D.claudeMemoryDir(home, repo)));
  assert.strictEqual(seg('C:\\Users\\x', 'C:\\Humanity'), 'C--Humanity');
  assert.strictEqual(seg('/home/u', '/home/u/Humanity'), '-home-u-Humanity');
  assert.strictEqual(levelOf(fakeSys(), 'Claude memory'), 'ok');
  const sys = fakeSys();
  sys.exists = (p) => !norm(p).includes('/.claude/');
  assert.strictEqual(levelOf(sys, 'Claude memory'), 'warn');
});

// AI is optional, never required (CLAUDE.md): a contributor's Linux computer without Claude Code is
// not "to look at", only noted, and so is the memory folder it has no use for (2026-12-16).
test('no Claude Code on Linux is a note, and so is its memory folder', () => {
  const sys = fakeSys({ answers: { 'claude --version': { status: null, stderr: 'spawn claude ENOENT' } } });
  sys.exists = (p) => !norm(p).includes('/.claude/');
  assert.strictEqual(levelOf(sys, 'Claude Code'), 'info');
  assert.strictEqual(levelOf(sys, 'Claude memory'), 'info');
});

test('missing game downloads are named, as a note', () => {
  const r = byName(D.runAll(fakeSys({ dirs: { '/r/data/models/packs': [] } })), 'Game downloads');
  assert.strictEqual(r.level, 'info');
  assert.match(r.detail, /furniture models/);
});

test('work only here: named branches warn, agent branches alone are a note, nothing is ok', () => {
  const lw = (s) => fakeSys({ sys: { localWork: () => ({ remote: 'origin', named: [], agents: [], mainAhead: 0, stashes: 0, ...s }) } });
  assert.strictEqual(levelOf(lw({}), 'Work only here'), 'ok');
  assert.strictEqual(levelOf(lw({ named: [{ branch: 'park/x', commits: 2 }] }), 'Work only here'), 'warn');
  assert.strictEqual(levelOf(lw({ agents: [{ branch: 'worktree-agent-a' }] }), 'Work only here'), 'info');
  assert.strictEqual(levelOf(lw({ stashes: 1 }), 'Work only here'), 'warn');
});

test('the server alias is a note when missing, never MISSING (the key is the operator\'s to give)', () => {
  const r = D.runAll(fakeSys({ files: { '/h/.ssh/config': 'Host other\n' } }));
  assert.strictEqual(byName(r, 'Server access').level, 'info');
});

test('one broken check does not hide the others', () => {
  const boom = () => { throw new Error('probe exploded'); };
  const r = D.runAll(fakeSys(), [D.checks.gitIdentity, boom, D.checks.just]);
  assert.deepStrictEqual(r.map((x) => x.level), ['ok', 'warn', 'ok']);
  assert.match(r[1].detail, /probe exploded/);
});
