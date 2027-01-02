#!/usr/bin/env node
/**
 * `just brief` -- one-shot orientation for a fresh session (AI or human).
 *
 * Surfaces in ONE screen the things the START-HERE checklist reads one file at a
 * time: version drift vs the latest release, the last CI deploy result, the
 * release-signing state (the desktop auto-update gate), and the newest journal
 * decision + current focus. Every external (`gh`) call degrades gracefully so this
 * works offline.
 *
 * Why this exists: the version-sync ritual, the "is CI red?" check, and the
 * "what was the last session doing?" read are the three things most likely to be
 * stale-or-surprising at session start, and nothing surfaced them together.
 */
const fs = require('fs');
const path = require('path');
const { execSync } = require('child_process');
const ourServers = require('./lib/servers.js');

const root = path.join(__dirname, '..');

function sh(cmd) {
  try {
    return execSync(cmd, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  } catch (e) {
    // Some helpers (check-release-signing) exit non-zero by design but still print
    // useful stdout; surface it rather than dropping the whole line.
    const out = (e && e.stdout ? String(e.stdout).trim() : '');
    return out || null;
  }
}

function semver(v) {
  return String(v || '').replace(/^v/, '').split('.').map((n) => parseInt(n, 10) || 0);
}
function cmpVer(a, b) {
  const x = semver(a), y = semver(b);
  for (let i = 0; i < 3; i++) {
    if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) - (y[i] || 0);
  }
  return 0;
}

// ── 1. Version drift (local Cargo.toml vs the latest GitHub release) ──
const cargo = fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8');
const localV = (cargo.match(/^version\s*=\s*"(.+?)"/m) || [])[1] || '?';

const relLine = sh('gh release list --repo Shaostoul/Humanity --limit 1');
let latestRel = null;
if (relLine) {
  // Tab/space separated columns vary by gh version; pull the first vX.Y.Z token.
  const m = relLine.match(/v?\d+\.\d+\.\d+/);
  if (m) latestRel = m[0].replace(/^v?/, 'v');
}

let versionLine;
if (!latestRel) {
  versionLine = `local ${localV}  (could not read GitHub releases -- offline?)`;
} else {
  const c = cmpVer(localV, latestRel);
  if (c > 0) versionLine = `LOCAL AHEAD: local ${localV} > release ${latestRel}  -- push + tag + release per the SOP`;
  else if (c < 0) versionLine = `LOCAL BEHIND: local ${localV} < release ${latestRel}  -- investigate (local should never trail)`;
  else versionLine = `in sync at ${localV}`;
}

// ── 2. Last CI deploy ──
const ci = sh('gh run list --repo Shaostoul/Humanity --workflow "Deploy to VPS" --limit 1');

// ── 3. Release signing (the desktop auto-update gate) ──
// Ask for a wider window than we print: the check writes its VERDICT last, and
// the brief used to print the FIRST three lines, which is the table header plus
// two rows, so the conclusion was the one line reliably cut off. Select the
// lines that matter instead of the first N.
const signingRaw = sh(`node "${path.join(__dirname, 'check-release-signing.js')}" 12`);
let signing = null;
if (signingRaw) {
  const lines = signingRaw.split('\n').map((l) => l.trimEnd()).filter(Boolean);
  // Both the alarm lines (">>", only when NO signed release exists) and the
  // ordinary status lines, because the common case is not an alarm: an unsigned
  // newest release leaves auto-update working but behind, and reporting that as
  // a failure is what made a working update path look broken.
  const verdict = lines.filter((l) => l.trim().startsWith('>>') || /auto-update is/i.test(l));
  const latestRow = lines.find((l) => l.includes('(LATEST'));
  const unsigned = lines.filter((l) => l.includes('UNSIGNED') && !l.trim().startsWith('>>')).length;
  const picked = [];
  if (latestRow) picked.push(latestRow.trim());
  if (unsigned > 1) picked.push(`${unsigned} of the last 12 releases are unsigned.`);
  for (const v of verdict) picked.push(v.trim());
  signing = picked.length ? picked.join('\n          ') : lines.slice(0, 3).join('\n          ');
}

// ── 4. Journal: current focus + newest decision ──
let focus = null, lastDecision = null;
try {
  const j = JSON.parse(fs.readFileSync(path.join(root, 'data', 'coordination', 'orchestrator_state.json'), 'utf8'));
  if (j.current_focus) focus = j.current_focus;
  const rd = j.recent_decisions;
  if (Array.isArray(rd) && rd.length) {
    const last = rd[rd.length - 1];
    lastDecision = `${last.at || last.date || '?'}: ${String(last.decision || '').slice(0, 360)}${(last.decision || '').length > 360 ? '...' : ''}`;
  }
} catch { /* journal unreadable */ }

// ── Render ──
const L = [];
L.push('===================  HumanityOS brief  ===================');
L.push('');
L.push('VERSION:  ' + versionLine);
// The VERSION row above compares the repo to GitHub, which is not what the
// operator experiences. He experiences the exe on his taskbar, and those two
// can disagree for days: in September 2026 this brief printed 'in sync at
// v0.1331' for five straight releases while he was launching v0.1326 and
// reporting bugs that were already fixed. So print the binary too.
L.push('DELIVERY: ' + (sh('node "' + path.join(root, 'scripts', 'check-delivery.js') + '" --quiet') || '(check unavailable)'));
// The self-hosted mirror (git.united-humanity.us). Since 2026-09-29 it is a
// PULL mirror of GitHub: Forgejo fetches every 8 h by itself, nothing pushes
// to it. Its own API says when it last synced; more than a missed sync late,
// or unreachable, is worth a look (it was once gone for eight weeks unseen).
{
  const raw = sh('curl -s --max-time 6 https://git.united-humanity.us/api/v1/repos/shaostoul/Humanity');
  let row;
  try {
    const r = JSON.parse(raw);
    const hours = Math.round((Date.now() - Date.parse(r.mirror_updated)) / 3600000);
    const every = parseInt(String(r.mirror_interval), 10) || 8;
    row = !r.mirror
      ? 'git.united-humanity.us is no longer set as a mirror of GitHub (docs/admin/forgejo-setup.md)'
      : hours > every + 2
        ? `LATE: git.united-humanity.us last synced from GitHub ${hours} h ago (every ${every} h) -- check Forgejo (docs/admin/forgejo-setup.md)`
        : `git.united-humanity.us synced from GitHub ${hours} h ago (every ${every} h)`;
  } catch {
    row = 'UNREACHABLE: git.united-humanity.us did not answer (offline here, or Forgejo is down: docs/admin/forgejo-setup.md)';
  }
  L.push('MIRROR:   ' + row);
}
// The live relay's /health. Its `erase_memory` says whether the secret erased accounts are
// remembered under (data/erased-accounts.key) is kept across restarts; "this_run_only" means
// the file is damaged and every restart forgets every remembered erase (BUG-135 option 2,
// review finding 7). A relay older than that field says nothing about it.
// Every server of data/admin/servers.json, from OUTSIDE (2026-11-20; the whole table: `just servers`): public.guide was unreachable for six hours after a
// reboot started a firewall that allowed only SSH, while its relay and nginx ran fine, and
// nothing here said so. An answer from outside is the only check that sees a closed port.
for (const { name: host, alias: ssh } of ourServers.asManifest(ourServers.load())) {
  const raw = sh(`curl -s --max-time 6 https://${host}/health`);
  let row;
  try {
    const h = JSON.parse(raw);
    const up = Math.round((h.uptime_seconds || 0) / 3600);
    row = h.erase_memory === 'this_run_only'
      ? `${host}: PROBLEM: up ${up} h, but data/erased-accounts.key there is damaged, so each restart forgets every remembered erase (fix or remove it, then restart: docs/admin/SELF-HOSTING.md)`
      : `${host}: up ${up} h, ${h.connected_peers} connected` + (h.erase_memory === 'kept' ? '; erased accounts kept across restarts' : '');
  } catch {
    row = `UNREACHABLE: ${host}/health did not answer (offline here, the relay or nginx is down, or its firewall closed ports 80/443: ssh ${ssh} "ufw status; systemctl is-active nginx humanity-relay")`;
  }
  L.push('RELAY:    ' + row);
}
// The files each server runs from OUTSIDE its checkout (scripts/server-files.txt: the backup script
// in /usr/local/bin, the timers' units, the follower), against the repo's copies, read over ssh and
// changing nothing (BUG-252, 2026-11-06: public.guide restarted every 30 minutes for two days on a
// stale hand-installed backup script, and nothing anywhere said so). One line per server.
try {
  const r = require('child_process').spawnSync(process.execPath, [path.join(__dirname, 'check-server-files.js')], { encoding: 'utf8', timeout: 45000 });
  const rows = String(r.stdout || '').trim().split('\n').filter(Boolean);
  L.push('SCRIPTS:  ' + (rows.length ? rows.join('\n          ') : 'could not check (run: just server-files)'));
} catch {
  L.push('SCRIPTS:  could not check (run: just server-files)');
}
// Each server's upkeep, read over ssh and changing nothing (scripts/check-server-upkeep.js,
// 2026-11-20): more than 5 waiting security updates (BUG-321: public.guide sat on 55 for months)
// or package lists gone stale, and an open call port whose .env names no TURN_PUBLIC_HOST
// (BUG-322: its relay then offers no call forwarder). One line per server.
try {
  const r = require('child_process').spawnSync(process.execPath, [path.join(__dirname, 'check-server-upkeep.js')], { encoding: 'utf8', timeout: 60000 });
  const rows = String(r.stdout || '').trim().split('\n').filter(Boolean);
  L.push('SERVERS:  ' + (rows.length ? rows.join('\n          ') : 'could not check (run: just server-upkeep)'));
} catch {
  L.push('SERVERS:  could not check (run: just server-upkeep)');
}
// C: and the hourly build-output guard (scripts/pc-disk-guard.js, 2026-09-29).
try {
  const s = fs.statfsSync(path.parse(root).root);
  const pct = Math.round((1 - s.bavail / s.blocks) * 100);
  // Where the guard schedules from: Task Scheduler on Windows, the laptop's crontab elsewhere
  // (scripts/install-linux.sh --develop, step 7). The summary's folder is the guard's own
  // (pc-disk-guard.js STATE_DIR): with no LOCALAPPDATA, ~/AppData/Local, the scripts' convention.
  // Until 2026-12-15 this fell back to '' and so never found the summary off Windows.
  const install = process.platform === 'win32' ? 'just install-disk-guard' : 'bash scripts/install-linux.sh --develop (step 7)';
  let guard = `guard never ran here: ${install}`;
  const last = path.join(process.env.LOCALAPPDATA || path.join(require('os').homedir(), 'AppData', 'Local'), 'HumanityOS', 'disk-guard-last.json');
  if (fs.existsSync(last)) {
    const g = JSON.parse(fs.readFileSync(last, 'utf8'));
    const hours = Math.round((Date.now() - Date.parse(g.at)) / 3600000);
    guard = `guard ran ${hours} h ago` + (g.skipped ? ` (${g.skipped})` : g.actions.length ? ` (${g.actions.length} cleared)` : ' (nothing to do)') +
      (hours > 3 ? ` -- is it scheduled? ${install}` : '');
  }
  L.push(`DISK:     ${process.platform === 'win32' ? 'C:' : 'disk'} ${pct}% used, ${Math.round(s.bavail * s.bsize / 1e9)} GB free; ${guard}`);
} catch { /* statfs unavailable */ }
// Work only in this checkout (scripts/lib/local-work.js, 2026-12-16): branches GitHub lacks that
// the landed ledger does not prove merged, unpushed main commits, stashes. Another computer cloning
// from GitHub (the Linux laptop) would not have them. About 2 s; the slow content proof is
// `just merged-branches backfill --write`, which `just local-work` explains.
try {
  const W = require('./lib/local-work');
  L.push('ONLY HERE: ' + W.summaryLine(W.snapshot(root)));
} catch {
  L.push('ONLY HERE: could not check (run: just local-work)');
}
// Newer Rust, rustup or crates than we build with (scripts/check-updates.js, 2026-10-23). It only
// reports; the session reads the release notes and decides (docs/SOP.md "Keeping components up to date").
try {
  const r = require('child_process').spawnSync(process.execPath, [path.join(__dirname, 'check-updates.js')], { encoding: 'utf8', timeout: 240000 });
  L.push('UPDATES:  ' + (r.status === 0 ? String(r.stdout).trim() : 'could not check (run: node scripts/check-updates.js)'));
} catch {
  L.push('UPDATES:  could not check (run: node scripts/check-updates.js)');
}
// The code map (docs/ai/code-map.md): one line per source file, refreshed here so a session never
// reads one more than a session old (2026-10-18). Its Folders section is a 5 KB overview.
try {
  const r = require('child_process').spawnSync(process.execPath, [require('path').join(__dirname, 'code-map.js')], { encoding: 'utf8' });
  L.push('CODE MAP: ' + (r.status === 0 ? 'docs/ai/code-map.md refreshed (read its Folders section first; grep it before the source)' : 'could not refresh: ' + String(r.stderr || '').trim().split('\n')[0]));
} catch {
  L.push('CODE MAP: could not refresh (run: just code-map)');
}
// The crate cards (docs/crates/, 2026-10-31): one page per planned crate; their generated blocks are
// refreshed here with the code map, and the line says which crates have requests waiting.
try {
  const r = require('child_process').spawnSync(process.execPath, [require('path').join(__dirname, 'crate-cards.js')], { encoding: 'utf8' });
  const last = String(r.stdout || '').trim().split('\n').pop() || '';
  L.push('CRATES:   ' + (r.status === 0 ? last.replace(/^crate cards: /, '') + ' (work inside one crate: read its card first)' : 'could not refresh the cards: ' + (String(r.stdout || '').trim().split('\n')[0] || String(r.stderr || '').trim().split('\n')[0])));
} catch {
  L.push('CRATES:   could not refresh the cards (run: just code-map)');
}
L.push('');
L.push('CI DEPLOY (latest):');
L.push(ci ? '  ' + ci.split('\n')[0] : '  (unavailable -- offline? check: just ci)');
L.push('');
// Orientation only. CLAUDE.md standing rule: never tell the operator a release
// needs signing -- he signs on his own schedule. This row explains to the SESSION
// why the updater may be offering nothing; it is not something to relay.
L.push('SIGNING:  (yours to read, never to raise with the operator)');
L.push('          ' + (signing || '(check unavailable -- run: just check-signing)'));
L.push('');
if (focus) {
  L.push('FOCUS (orchestrator_state.json):');
  L.push('  ' + focus.replace(/\s+/g, ' ').slice(0, 600));
  L.push('');
}
if (lastDecision) {
  L.push('LAST DECISION:');
  L.push('  ' + lastDecision.replace(/\s+/g, ' '));
  L.push('');
}
L.push('NEXT: docs/PRIORITIES.md (top of TIER 0) is the next action.');
L.push('      `node scripts/agent-status.js` for per-scope status (now flags stale rows).');
L.push('==========================================================');
console.log(L.join('\n'));
