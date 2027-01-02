#!/usr/bin/env node
// ALL OUR SERVERS IN ONE TABLE, within seconds (`just servers`), and setting up another (`just add-server <name>`).
// The list is data/admin/servers.json; what is asked of each, and what counts as a fault, is lib/servers-look.js.
//
//   node scripts/servers.js               the table; exit 1 when something is wrong with a server
//   node scripts/servers.js --json        the same as data
//   node scripts/servers.js env <name>    the node.env that server is set up with, without the mail address
//   node scripts/servers.js add <name>    set that server up; it has to be in the list, with its names pointed to it
//       --check                           only say what is ready and what is missing
//       --again                           also when a relay already runs there (its settings are written anew)
//   node scripts/servers.js with <field>  the names of the servers that have it, one a line (for the workflows)
'use strict';

const { spawnSync } = require('child_process');
const look = require('./lib/servers-look.js');
const released = require('./released-ship.js');
const { PRIVATE, load, namesOf, nodeEnv, privateFacts, roleOf, sshTarget } = require('./lib/servers.js');

const REPO = '/opt/Humanity';
const GITHUB = 'https://github.com/Shaostoul/Humanity.git';

const say = (v, unit = '') => (v === null || v === undefined ? '?' : `${v}${unit}`);
const age = (hours) => (hours === null || hours === undefined ? '?' : hours < 1 ? `${Math.round(hours * 60)} min` : hours < 48 ? `${Math.round(hours)} h` : `${Math.round(hours / 24)} days`);

function row(s, o, i, until, kept, ship) {
  const mine = ((kept && kept.servers) || {})[s.name] || {};
  return {
    server: s.name,
    up: o.up ? `yes, ${age(o.up_hours)}` : 'NO',
    'people in': say(o.people),
    version: i.version ? `v${i.version.replace(/\.0$/, '')} (${i.commit})` : '?',
    updates: s.updates === 'main' ? 'every push' : 'each release',
    'released game': { true: 'can come in', false: "CAN'T come in", null: '?' }[released.comesIn(ship)],
    disk: i.disk_gb ? `${i.disk_percent}% of ${i.disk_gb} GB` : '?',
    memory: i.memory_gb ? `${i.memory_percent}% of ${Math.round(i.memory_gb)} GB` : '?',
    cores: say(i.cores),
    certificate: say(o.certificate_days, ' days'),
    names: `${o.names_right} of ${o.names}`,
    backup: i.backup_hours === null || i.backup_hours === undefined ? '?' : `${age(i.backup_hours)} ago`,
    host: s.host,
    costs: mine.costs || '-',
    'paid until': mine.paid_until || '-',
    domains: s.domains.map((d, n) => `${d.domain}: DNS at ${d.dns}, paid until ${until[n] || '?'}`).join('; '),
  };
}

/** A table, turned on its side: one column a server, one line a fact, so a third server makes it wider and no line longer. */
function table(rows) {
  const keys = Object.keys(rows[0]);
  const first = Math.max(...keys.map((k) => k.length));
  const wide = rows.map((r) => Math.max(...keys.map((k) => String(r[k]).length)));
  return keys.map((k) => `${k.padEnd(first)}  ${rows.map((r, n) => String(r[k]).padEnd(wide[n])).join('  ')}`.trimEnd()).join('\n');
}

async function show(json) {
  const servers = load();
  const kept = privateFacts();
  const seen = await Promise.all(servers.map(async (s) => {
    const [o, i, until, ship] = await Promise.all([look.outside(s), look.inside(s), Promise.all(s.domains.map((d) => look.paidUntil(d.domain))), look.shipOf(s)]);
    return { s, o, i, until, ship };
  }));
  const wrong = seen.flatMap(({ s, o, i }) => [...o.faults, ...i.faults].map((f) => `${s.name}: ${f}`));
  if (json) {
    console.log(JSON.stringify(seen.map(({ s, o, i, until, ship }) => ({ name: s.name, outside: o, inside: i, domain_paid_until: until, released_game_can_come_in: released.comesIn(ship) })), null, 1));
  } else {
    console.log(table(seen.map(({ s, o, i, until, ship }) => row(s, o, i, until, kept, ship))));
    console.log(wrong.length ? `\nWRONG:\n  ${wrong.join('\n  ')}` : '\nNothing is wrong with any of them.');
    // No fault of the server: a game to come, or a file to write (scripts/released-ship.js).
    for (const { s, ship } of seen) if (released.comesIn(ship) === false) console.log(released.words(s.name));
    const newest = spawnSync('git', ['-C', __dirname, 'describe', '--tags', '--abbrev=0', '--match', 'v[0-9]*'], { encoding: 'utf8' }).stdout.trim();
    if (newest && newest !== `v${released.load().version}`) console.log(`The ship of ${newest} is not written down yet: node scripts/released-ship.js, then commit data/server/released_ship.json.`);
    const silent = servers.filter((s) => !(((kept && kept.servers) || {})[s.name] || {}).costs).map((s) => s.name);
    if (silent.length) console.log(`What ${silent.join(' and ')} cost${silent.length > 1 ? '' : 's'} and when that is paid next is not written down: ${PRIVATE} (never in the repository).`);
  }
  return wrong.length ? 1 : 0;
}

/** What a new server runs, as root. Every step can be run again. */
function setUp(server, mail) {
  const env = nodeEnv(server, mail);
  return [
    'set -e',
    'command -v git >/dev/null || { apt-get update -q && apt-get install -yq git; }',
    `[ -d ${REPO}/.git ] || git clone -q ${GITHUB} ${REPO}`,
    `cd ${REPO}`,
    'umask 077',
    `cat > node.env <<'NODE_ENV'\n${env}NODE_ENV`,
    'bash scripts/provision-vps.sh',
    `bash scripts/install-server-files.sh ${REPO} ${roleOf(server)}`,
    'systemctl daemon-reload',
    ...(roleOf(server) === 'follow' ? ['systemctl enable --now humanity-relay-follow.timer'] : []),
    'echo SET-UP-DONE',
  ].join('\n');
}

async function add(name, flags) {
  const server = load().find((s) => s.name === name);
  if (!server) { console.error(`${name} is not in data/admin/servers.json: write its entry there first`); return 1; }
  const kept = privateFacts();
  const mail = (kept || {}).cert_mail || '';
  const [o, i] = await Promise.all([look.outside(server), look.inside(server)]);
  const missing = [];
  if (!/^[^\s@'"$`]+@[^\s@'"$`]+$/.test(mail)) missing.push(`the mail address for its certificate: "cert_mail" in ${PRIVATE}`);
  if (o.names_right !== o.names) missing.push(`its names in DNS: ${o.names_right} of ${o.names} lead to one address (${namesOf(server).join(', ')})`);
  // A machine without HumanityOS answers ssh and knows no version, which is what a new one should do.
  const probe = spawnSync('ssh', [...sshTarget(server), 'id -u'], { encoding: 'utf8', timeout: 30000 });
  if (probe.stdout.trim() !== '0') missing.push(`a login as root over ssh (${(probe.stderr || '').trim().split('\n').pop() || 'no answer'}): add ops/vps/operator-pubkeys.txt at the host when renting the machine`);
  if (i.relay === 'active' && !flags.includes('--again')) missing.push('nothing: a relay already runs there. --again writes its settings and sets it up anew');
  if (missing.length) { console.error(`${name} is not ready. Missing:\n  ${missing.join('\n  ')}`); return 1; }
  console.log(`${name} is ready to be set up.`);
  if (flags.includes('--check')) return 0;
  const r = spawnSync('ssh', [...sshTarget(server), 'bash -s'], { input: setUp(server, mail), stdio: ['pipe', 'inherit', 'inherit'] });
  if (r.status !== 0) { console.error(`${name}: the setup stopped (the last lines say where); the same command goes on from there`); return 1; }
  return show(false);
}

module.exports = { age, row, setUp, table };

if (require.main === module) {
  const [what, name, ...flags] = process.argv.slice(2);
  (async () => {
    if (!what || what === '--json') return show(what === '--json');
    if (what === 'with') { console.log(load().filter((s) => s[name]).map((s) => s.name).join('\n')); return 0; }
    if (what === 'env' && name) { process.stdout.write(nodeEnv(load().find((s) => s.name === name), '<address>')); return 0; }
    if (what === 'add' && name) return add(name, flags);
    console.error('usage: node scripts/servers.js [--json | env <name> | add <name> [--check] [--again] | with <field>]');
    return 2;
  })().then((code) => { process.exitCode = code; }, (e) => { console.error(String(e.message || e)); process.exitCode = 1; });
}
