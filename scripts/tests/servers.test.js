// EVERY SERVER WE RUN STANDS IN ONE FILE, data/admin/servers.json, and whatever needs to know them reads it (operator,
// 2027-01-01). These prove that a third server is one entry: the deploy, the release copies, the check from outside, the
// table and the setup of a new machine all take it from there, with no name of a server written anywhere else.
//
// Run: node --test scripts/tests/servers.test.js (in `just rig-tests`). Nothing here reaches a server.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const { faults, load, namesOf, nodeEnv, roleOf, sshTarget } = require('../lib/servers.js');
const { judgeInside, parseInside } = require('../lib/servers-look.js');
const { check } = require('../check-servers-up.js');
const { parseAnswer, plan } = require('../deploy-plan.js');
const { row, setUp, table } = require('../servers.js');

const third = (more = {}) => ({
  name: 'example.org', run_by: 'us', does: 'a third one', updates: 'main', host: 'Somewhere',
  domains: [{ domain: 'example.org', dns: 'Somewhere', names: ['', 'www', 'chat'] }], size: {}, ...more,
});
const A = 'a'.repeat(40);
const B = 'b'.repeat(40);

test('the list can be used, and a third server fits in', () => {
  const ours = load();
  assert.deepStrictEqual(faults({ servers: [...ours, third()] }), []);
  assert.ok(ours.every((s) => namesOf(s).includes(s.name)));
  // A server without a short name for ssh is reached at its domain, so nothing has to be set up on the PC for it.
  assert.strictEqual(sshTarget(third()).at(-1), 'root@example.org');
});

test('a mistake in the list is named', () => {
  const said = (s) => faults({ servers: [third(), s] }).join('; ');
  const other = { name: 'example.net', domains: [{ domain: 'example.net', dns: 'x', names: [''] }] };
  assert.match(said(third()), /twice/);
  assert.match(said(third({ ...other, name: 'example.net; reboot' })), /no domain/, 'a name goes into commands');
  assert.match(said(third({ ...other, updates: 'sometimes' })), /updates is "sometimes"/);
  assert.match(said(third({ ...other, domains: [{ domain: 'example.net', names: [''] }] })), /where the DNS of example\.net is kept/);
  assert.match(said(third({ ...other, domains: [...other.domains, { domain: 'example.org', dns: 'x', names: ['www'] }] })), /www\.example\.org can only point to one/);
  assert.match(said(third({ ...other, calls_over_443: 'turn.example.net' })), /turn\.example\.net is under none/);
  assert.match(faults({ servers: [third({ announces: true }), third({ ...other, announces: true })] }).join(), /only one server announces/);
});

test('nothing private stands in the list', () => {
  const text = fs.readFileSync(path.join(ROOT, 'data', 'admin', 'servers.json'), 'utf8');
  const { servers } = JSON.parse(text);
  assert.doesNotMatch(text, /[\w.+-]+@[\w-]+\.[a-z]{2,}/i, 'no mail address');
  assert.doesNotMatch(text, /\b\d{1,3}(\.\d{1,3}){3}\b/, 'no address of a machine');
  for (const s of servers) for (const field of ['costs', 'paid_until', 'account', 'cert_mail']) assert.ok(!(field in s), `${s.name}: ${field} belongs in the private file`);
});

test('what a push needs is decided for each server on its own', () => {
  const answers = {
    'same.org': `${A}\n\n${A}\n\nMACHINE x86_64/64\n`,
    'data.org': `${A}\n\n${B}\n\nMACHINE x86_64/64\n`,
    'old.org': `${B}\n\n${B}\n\nMACHINE aarch64/64\n`,
    'new.org': '\n\nMACHINE x86_64/64\n',
    'gone.org': null,
  };
  const said = [];
  const same = (commit) => commit === A;
  const p = plan(Object.keys(answers).map((name) => ({ name })), (n) => answers[n], same, (l) => said.push(l));
  const needs = Object.fromEntries(p.servers.map((s) => [s.name, [s.arch, s.build, s.restart]]));
  assert.deepStrictEqual(needs, { 'same.org': ['x64', false, false], 'data.org': ['x64', false, true], 'old.org': ['arm64', true, true], 'new.org': ['x64', true, true] });
  assert.deepStrictEqual(p.builds, [{ arch: 'arm64', runner: 'ubuntu-22.04-arm' }, { arch: 'x64', runner: 'ubuntu-22.04' }], 'each kind of machine is built for once');
  // It must never quietly count as "needs everything", nor keep the push from the others.
  assert.deepStrictEqual(p.unreachable, ['gone.org']);
  assert.ok(said.some((l) => /^::error::gone\.org/.test(l)));
  assert.throws(() => plan([{ name: 'x' }], () => 'MACHINE armv7l/32', same, () => {}), /64-bit x86-64 and arm64 systems only/);
  assert.deepStrictEqual(parseAnswer(`\n${B}\n\nMACHINE x86_64/64`), { builtFrom: '', startedAt: B, machine: 'x86_64/64' }, 'the second file alone is not taken for the first');
});

test('the workflows take the servers from the list, and name none themselves', () => {
  const dir = path.join(ROOT, '.github', 'workflows');
  const hosts = load().flatMap(namesOf);
  for (const f of fs.readdirSync(dir)) {
    const lines = fs.readFileSync(path.join(dir, f), 'utf8').split(/\r?\n/).filter((l) => !/^\s*#/.test(l));
    for (const l of lines) {
      assert.doesNotMatch(l, /VPS_HOST/, `${f} has a server's address from elsewhere`);
      for (const h of hosts) assert.ok(!l.includes(h), `${f} names ${h}: ${l.trim()}`);
    }
  }
  const yml = fs.readFileSync(path.join(dir, 'deploy.yml'), 'utf8').replace(/\r\n/g, '\n');
  assert.match(yml, /run: \|\n[\s\S]*?node scripts\/deploy-plan\.js ~\/\.ssh\/vps\n/);
  assert.match(yml, /server: \$\{\{ fromJSON\(needs\.plan\.outputs\.servers\) \}\}/);
  assert.match(yml, /^    if: needs\.plan\.outputs\.unreachable != ''$/m, 'a server that did not answer makes the run red');
});

test('one lost answer is no outage, three are', async () => {
  const run = async (bad) => {
    let asked = 0;
    const out = await check([third()], async () => ({ faults: ++asked <= bad ? ['no answer'] : [], names: 3, certificate_days: 60 }), async () => {}, () => {});
    return [asked, out];
  };
  assert.deepStrictEqual(await run(0), [1, []]);
  assert.deepStrictEqual(await run(2), [3, []]);
  assert.deepStrictEqual(await run(3), [3, ['example.org: no answer']]);
});

test('what a server says of itself is read, and what it does not say is no zero', () => {
  const r = parseInside('VERSION 0.1601.0\nCOMMIT 0123456789\nDISK  74%  118\nMEMORY 800 6000\nCORES 4 0.05\nBACKUP 1800\nRELAY active\n');
  assert.deepStrictEqual([r.version, r.disk_percent, r.disk_gb, r.memory_percent, r.cores, r.backup_hours], ['0.1601.0', 74, 118, 13, 4, 0.5]);
  assert.deepStrictEqual(judgeInside(r), []);
  const bare = parseInside('VERSION \nCOMMIT \nDISK 95% 20\nMEMORY \nCORES 1 0\nBACKUP \nRELAY inactive\n');
  assert.deepStrictEqual([bare.version, bare.memory_percent, bare.backup_hours], [null, null, null]);
  assert.deepStrictEqual(judgeInside(bare), ['its relay is inactive', 'its disk is 95% full', 'it has no backup of its database']);
  const shown = table([row(third(), { up: false, people: null, up_hours: null, certificate_days: null, names: 3, names_right: 0 }, { faults: [] }, [null], null)]);
  assert.match(shown, /^up +NO$/m);
  assert.match(shown, /^people in +\?$/m);
  assert.doesNotMatch(shown, /null|undefined|NaN/);
});

// The whole setup, run under bash with the repo in a scratch folder: everything that would touch a machine only says so.
test('a new server is set up from its entry alone', () => {
  const bash = ['C:/Program Files/Git/bin/bash.exe', 'C:/Program Files/Git/usr/bin/bash.exe'].find((p) => fs.existsSync(p)) || 'bash';
  for (const updates of ['main', 'releases']) {
    const s = third({ updates, call_port: true, calls_over_443: 'turn.example.org', domains: [{ domain: 'example.org', dns: 'x', names: ['', 'turn'] }] });
    const scratch = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hos-set-up-'));
    const repo = path.join(scratch, 'repo').replace(/\\/g, '/');
    const stubs = `
git() { echo "git $*"; mkdir -p ${repo}/.git ${repo}/scripts
  echo '. ./node.env; echo "provision $HUMANITY_DOMAIN $HUMANITY_CERT_MAIL $HUMANITY_SSH_KEYS $HUMANITY_OPEN_CALL_PORT $HUMANITY_TURN_TLS_DOMAIN"' > ${repo}/scripts/provision-vps.sh
  echo 'echo "files $2"' > ${repo}/scripts/install-server-files.sh; }
systemctl() { echo "systemctl $*"; }
`;
    const r = spawnSync(bash, ['-s'], { input: stubs + setUp(s, 'ops@example.org').split('/opt/Humanity').join(repo), encoding: 'utf8' });
    assert.strictEqual(r.status, 0, r.stderr);
    assert.match(r.stdout, /git clone -q https:\/\/github\.com\/Shaostoul\/Humanity\.git/);
    assert.match(r.stdout, /^provision example\.org ops@example\.org ops\/vps\/operator-pubkeys\.txt 1 turn\.example\.org$/m);
    assert.match(r.stdout, new RegExp(`^files ${roleOf(s)}$`, 'm'));
    assert.strictEqual(/enable --now humanity-relay-follow\.timer/.test(r.stdout), updates === 'releases', 'only a server that fetches releases gets the timer that does');
    assert.match(r.stdout, /SET-UP-DONE\s*$/);
    assert.ok(nodeEnv(s, 'x').includes('HUMANITY_DOMAIN=example.org\n'));
  }
});

// A game comes into the shared world only with the server's own ship, and a server that follows main changes its ship before the
// next release does (2027-01-01). Seen red with `comesIn` answering true for every ship.
test('a server whose ship is not the released game\'s is named, and one that does not say is no good news', async () => {
  const released = require('../released-ship.js');
  const file = { version: '1.2.3', ship: '0123456789abcdef' };
  const ships = { 'a.example.org': '0123456789abcdef', 'b.example.org': 'fedcba9876543210', 'c.example.org': null };
  const said = await released.askServers({ servers: Object.keys(ships).map((name) => ({ name })), ask: async (s) => ships[s.name], released: file });
  assert.deepStrictEqual(said.map((s) => s.can), [true, false, null]);
  assert.match(said[1].text, /^The ship at b\.example\.org is not the released game's \(v1\.2\.3\)/);
  const now = released.load();
  assert.match(now.version, /^\d+\.\d+\.\d+$/);
  const copy = path.join(fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hos-ship-')), 'released_ship.json');
  fs.copyFileSync(released.FILE, copy);
  released.write('1.2.4', 'fedcba9876543210', copy);
  assert.deepStrictEqual(released.load(copy), { ...now, version: '1.2.4', ship: 'fedcba9876543210' });
  assert.throws(() => released.write('1.2.4', '', copy), /no ship/);
});
