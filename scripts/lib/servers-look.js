// HOW A SERVER IS, seen from where this runs: from outside as anybody would (its website, its relay's own word, its
// certificate, its names in DNS), and for us over ssh, changing nothing (version, disk, memory, the last backup). Used by
// `just servers` (scripts/servers.js) and by the check every 15 minutes (scripts/check-servers-up.js, uptime.yml).
//
// An answer that did not come is `null` with a sentence in `faults`, never a zero.
'use strict';

const dns = require('dns').promises;
const https = require('https');
const tls = require('tls');
const { namesOf, sshRead } = require('./servers.js');

const WAIT_MS = 8000;
const REPO = '/opt/Humanity';
/** From these on it is a fault: Let's Encrypt renews at 30 days left, and a backup is made every half hour. */
const LIMITS = { certificate_days: 14, disk_percent: 90, memory_percent: 92, backup_hours: 7 };

const why = (e) => String((e && (e.code || e.message)) || e).slice(0, 120);

function get(url) {
  return new Promise((resolve) => {
    const req = https.get(url, { timeout: WAIT_MS, headers: { 'user-agent': 'server-check' } }, (res) => {
      let body = '';
      res.on('data', (d) => { if (body.length < 1e6) body += d; });
      res.on('end', () => resolve({ status: res.statusCode, body }));
    });
    req.on('timeout', () => req.destroy(new Error(`no answer in ${WAIT_MS / 1000} s`)));
    req.on('error', (e) => resolve({ status: 0, why: why(e) }));
  });
}

/** Days left on the certificate this name shows, and whether it is good for the name; `{ why }` when none came. */
function certificate(name) {
  return new Promise((resolve) => {
    const s = tls.connect({ host: name, port: 443, servername: name, rejectUnauthorized: false, timeout: WAIT_MS }, () => {
      const c = s.getPeerCertificate();
      resolve({ days: Math.floor((Date.parse(c.valid_to) - Date.now()) / 86400000), good: s.authorized, why: s.authorized ? '' : why(s.authorizationError) });
      s.end();
    });
    s.on('timeout', () => s.destroy(new Error('no answer')));
    s.on('error', (e) => resolve({ days: null, good: false, why: why(e) }));
  });
}

async function addresses(name) {
  try { return (await dns.resolve4(name)).sort(); } catch (e) { return { why: why(e) }; }
}

/** The fingerprint of the ship a server's shared world stands in; null when it does not say. */
async function shipOf(server) {
  const { body } = await get(`https://${server.name}/api/server-info`);
  try { return JSON.parse(body).ship.hash || null; } catch { return null; }
}

/** What anybody can see. */
async function outside(server) {
  const names = namesOf(server);
  const [site, health, where, certs] = await Promise.all([
    get(`https://${server.name}/`),
    get(`https://${server.name}/health`),
    Promise.all(names.map(addresses)),
    Promise.all(names.map(certificate)),
  ]);
  const faults = [];
  if (site.status !== 200) faults.push(`its website answers ${site.status || site.why}`);
  let said = null;
  try { said = JSON.parse(health.body); } catch { /* said below */ }
  if (!said || said.status !== 'ok') faults.push(`its relay says ${said ? said.status : health.why || health.status}`);
  if (said && said.erase_memory === 'this_run_only') faults.push('data/erased-accounts.key there is damaged, so each restart forgets every remembered erase');
  const home = where[names.indexOf(server.name)];
  names.forEach((n, i) => {
    if (!Array.isArray(where[i])) faults.push(`${n} leads nowhere (${where[i].why})`);
    else if (Array.isArray(home) && where[i].join() !== home.join()) faults.push(`${n} leads to another address than ${server.name}`);
    else if (certs[i].days === null) faults.push(`${n} shows no certificate (${certs[i].why})`);
    else if (!certs[i].good) faults.push(`the certificate at ${n} is not good for it (${certs[i].why})`);
    else if (certs[i].days < LIMITS.certificate_days) faults.push(`the certificate at ${n} ends in ${certs[i].days} days: it is not being renewed`);
  });
  const days = certs.map((c) => c.days).filter((d) => d !== null);
  return {
    up: site.status === 200 && !!said && said.status === 'ok',
    people: said ? said.connected_peers : null,
    up_hours: said ? said.uptime_seconds / 3600 : null,
    certificate_days: days.length ? Math.min(...days) : null,
    names: names.length,
    names_right: names.filter((n, i) => Array.isArray(where[i]) && Array.isArray(home) && where[i].join() === home.join()).length,
    faults,
  };
}

// One question over ssh, read only. The backups' ages, never their names; no setting's value.
const QUESTION = [
  `cd ${REPO}`,
  `echo "VERSION $(git -c safe.directory=${REPO} show HEAD:Cargo.toml 2>/dev/null | grep -m1 '^version' | cut -d'"' -f2)"`,
  `echo "COMMIT $(git -c safe.directory=${REPO} rev-parse --short=10 HEAD 2>/dev/null)"`,
  `echo "DISK $(df --output=pcent,size -B1G / | tail -1)"`,
  `echo "MEMORY $(free -m | awk '/^Mem:/{print $2-$7, $2}')"`,
  `echo "CORES $(nproc) $(cut -d' ' -f1 /proc/loadavg)"`,
  `n=$(ls -t backups/relay-*.db.aes 2>/dev/null | head -1); echo "BACKUP $([ -n "$n" ] && echo $(( $(date +%s) - $(stat -c %Y "$n") )))"`,
  `echo "RELAY $(systemctl is-active humanity-relay)"`,
].join('; ');

function parseInside(text) {
  const line = (k) => ((String(text).match(new RegExp(`^${k} +(.*)$`, 'm')) || [])[1] || '').trim();
  const nums = (k) => (line(k).match(/[\d.]+/g) || []).map(Number);
  const [disk, diskGb] = nums('DISK');
  const [used, total] = nums('MEMORY');
  const [cores, load] = nums('CORES');
  const age = nums('BACKUP')[0];
  const or = (v) => (v === undefined || Number.isNaN(v) ? null : v);
  return {
    version: line('VERSION') || null, commit: line('COMMIT') || null, relay: line('RELAY') || null,
    disk_percent: or(disk), disk_gb: or(diskGb), cores: or(cores), load: or(load),
    memory_percent: total ? Math.round((used / total) * 100) : null, memory_gb: total ? total / 1024 : null,
    backup_hours: age === undefined ? null : age / 3600,
  };
}

/** What only we can see. */
async function inside(server) {
  const r = await sshRead(server, QUESTION, { seconds: 20, done: /^VERSION/m });
  if (!r.ok) return { faults: [`not reached over ssh (${r.err.trim().split('\n').pop().slice(0, 120)})`] };
  const said = parseInside(r.out);
  return { ...said, faults: judgeInside(said) };
}

function judgeInside(r) {
  const faults = [];
  if (r.relay !== 'active') faults.push(`its relay is ${r.relay || 'not there'}`);
  if (r.disk_percent >= LIMITS.disk_percent) faults.push(`its disk is ${r.disk_percent}% full`);
  if (r.memory_percent >= LIMITS.memory_percent) faults.push(`its memory is ${r.memory_percent}% used`);
  if (r.backup_hours === null) faults.push('it has no backup of its database');
  else if (r.backup_hours > LIMITS.backup_hours) faults.push(`its last backup is ${Math.round(r.backup_hours)} hours old`);
  return faults;
}

/** The day a domain is paid until, from its registry, or null: the one thing about its price that anybody may look up. */
async function paidUntil(domain) {
  const end = domain.split('.').pop();
  // IANA lists most registries; the ones of countries (.us) are often missing there and answer under this name.
  const list = await get('https://data.iana.org/rdap/dns.json');
  let base = `https://rdap.nic.${end}/`;
  try { base = JSON.parse(list.body).services.find((x) => x[0].includes(end))[1][0]; } catch { /* the name above */ }
  const r = await get(`${base}domain/${domain}`);
  try {
    return JSON.parse(r.body).events.find((e) => e.eventAction === 'expiration').eventDate.slice(0, 10);
  } catch {
    return null;
  }
}

module.exports = { LIMITS, QUESTION, certificate, inside, judgeInside, outside, paidUntil, parseInside, shipOf };
