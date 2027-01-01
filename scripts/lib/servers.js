// EVERY SERVER WE RUN, from data/admin/servers.json, the one place they are written down (operator, 2027-01-01).
// Whatever needs a server's name, its role or its settings asks here: the deploy, the check from outside, `just
// servers`, `just brief`, `just add-server`. The fields are described at the top of that file.
//
// What may not stand in a public repository (what a server costs, when it is paid for, the account, the mail address on
// its certificate) is in `servers-private.json` in the HumanityBackups folder of the home folder, and is only ever read
// here, on the operator's own computer.
'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawn } = require('child_process');

const ROOT = path.join(__dirname, '..', '..');
const LIST = path.join(ROOT, 'data', 'admin', 'servers.json');
const PRIVATE = path.join(os.homedir(), 'HumanityBackups', 'servers-private.json');
/** The key our servers let in (ops/vps/operator-pubkeys.txt), used where a server has no short name in the ssh settings. */
const KEY = path.join(os.homedir(), '.ssh', 'humanity_vps');

/** How a server gets a new version, in the words scripts/server-files.txt uses for the files each kind installs. */
const ROLES = { main: 'main', releases: 'follow' };
const NAME = /^(?=.{4,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,}$/;

/** What is wrong with the list, one sentence each; none when it can be used. */
function faults(list) {
  const out = [];
  const seen = new Set();
  const rows = list && Array.isArray(list.servers) ? list.servers : [];
  if (!rows.length) out.push('there is no server in it');
  for (const s of rows) {
    const who = s.name || '(a server without a name)';
    // Every name goes into a command or a web address, so it may only ever look like one.
    if (!NAME.test(String(s.name || ''))) out.push(`${who}: its name is no domain`);
    if (seen.has(s.name)) out.push(`${who}: stands there twice`);
    seen.add(s.name);
    if (!ROLES[s.updates]) out.push(`${who}: updates is "${s.updates}", and can be ${Object.keys(ROLES).join(' or ')}`);
    if (s.ssh !== undefined && !/^[a-z0-9][a-z0-9-]*$/i.test(s.ssh)) out.push(`${who}: its short name for ssh may hold letters, digits and dashes`);
    for (const field of ['run_by', 'does', 'host']) if (!s[field]) out.push(`${who}: says nothing under ${field}`);
    for (const d of s.domains || []) if (!d.dns) out.push(`${who}: does not say where the DNS of ${d.domain} is kept`);
    const all = namesOf(s);
    for (const n of all) {
      if (!NAME.test(n)) out.push(`${who}: "${n}" is no domain`);
      const other = rows.find((o) => o !== s && namesOf(o).includes(n));
      if (other) out.push(`${n} can only point to one of ${s.name} and ${other.name}`);
    }
    if (!all.includes(s.name)) out.push(`${who}: its own name is under none of its domains`);
    if (s.calls_over_443 && !all.includes(s.calls_over_443)) out.push(`${who}: ${s.calls_over_443} is under none of its domains`);
  }
  for (const job of ['announces']) if (rows.filter((s) => s[job]).length > 1) out.push(`only one server ${job} a release, or people read it twice`);
  return out;
}

/** The servers. Throws with what is wrong when the list cannot be used. */
function load(file = LIST) {
  const list = JSON.parse(fs.readFileSync(file, 'utf8'));
  const wrong = faults(list);
  if (wrong.length) throw new Error(`${path.basename(file)}: ${wrong.join('; ')}`);
  return list.servers;
}

/** Every name that must point to this server. */
function namesOf(server) {
  return (server.domains || []).flatMap((d) => (d.names || []).map((n) => (n ? `${n}.${d.domain}` : d.domain)));
}

const roleOf = (server) => ROLES[server.updates];
/** For the checks that talk about a server by `alias`, `role` and `name`. */
const asManifest = (servers) => servers.map((s) => ({ alias: s.ssh || `root@${s.name}`, role: roleOf(s), name: s.name, server: s }));

/** Where `ssh` goes for this server: its short name, or root at its domain with our key. Never asks anything. */
function sshTarget(server) {
  // Four seconds for an address that does not answer: a name can have more than one, and ssh tries them in turn.
  const quiet = ['-o', 'BatchMode=yes', '-o', 'ConnectTimeout=4'];
  if (server.ssh) return [...quiet, server.ssh];
  return [...quiet, '-o', 'StrictHostKeyChecking=accept-new', ...(fs.existsSync(KEY) ? ['-i', KEY] : []), `root@${server.name}`];
}

/**
 * Runs `script` on a server and answers `{ ok, code, out, err }`; never asks for a password, and is ended after `seconds`.
 * `ok` is a clean end, or, with `done`, that the answer holds this sign: a `grep` that finds nothing ends a script with 1.
 */
function sshRead(server, script, { input = '', seconds = 40, done = null } = {}) {
  return new Promise((resolve) => {
    const p = spawn('ssh', [...sshTarget(server), script], { stdio: ['pipe', 'pipe', 'pipe'] });
    let out = '';
    let err = '';
    const timer = setTimeout(() => p.kill(), seconds * 1000);
    const end = (ok, why, code = null) => { clearTimeout(timer); resolve({ ok, code, out, err: err || why }); };
    p.stdout.on('data', (d) => (out += d));
    p.stderr.on('data', (d) => (err += d));
    p.stdin.on('error', () => {}); // a server that is not reached reads nothing
    p.stdin.end(input);
    p.on('error', (e) => end(false, String(e.message)));
    p.on('close', (code) => end(done ? done.test(out) : code === 0, code === null ? 'timed out' : `exit ${code}`, code));
  });
}

/** The node.env scripts/provision-vps.sh reads on that server. */
function nodeEnv(server, certMail) {
  const lines = [
    `# ${server.name}: written from data/admin/servers.json by \`just add-server\`. Change it there, not here.`,
    `HUMANITY_DOMAIN=${server.name}`,
    `HUMANITY_CERT_MAIL=${certMail}`,
    '# The operator\'s public keys, added to root\'s authorized_keys: the operator\'s PC and the deploy log in with them.',
    'HUMANITY_SSH_KEYS=ops/vps/operator-pubkeys.txt',
  ];
  // The provision script finds the domain's own www and chat names by itself.
  if (server.call_port) lines.push('HUMANITY_OPEN_CALL_PORT=1');
  if (server.calls_over_443) lines.push(`HUMANITY_TURN_TLS_DOMAIN=${server.calls_over_443}`);
  return lines.join('\n') + '\n';
}

/** What only the operator's computer knows: `{ cert_mail, servers: { <name>: { costs, paid_until, account } } }`, or null. */
function privateFacts(file = PRIVATE) {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch (e) {
    if (e.code === 'ENOENT') return null;
    throw new Error(`${file} cannot be read: ${e.message}`);
  }
}

module.exports = { LIST, PRIVATE, ROLES, asManifest, faults, load, namesOf, nodeEnv, privateFacts, roleOf, sshRead, sshTarget };
