#!/usr/bin/env node
// doctor: is this computer ready to develop HumanityOS? (2026-12-16). Read-only.
//
//   just doctor           one line per check, with the fix under each one that needs it
//   just doctor --json    the same as JSON
//
// Exits 1 when anything is MISSING (development here is broken or unsafe without it), else 0.
// It installs, signs in to and changes nothing. Why it exists and what each check means:
// scripts/lib/doctor-checks.js. Run it on a new computer (the Linux laptop first:
// docs/ai/linux-dev-box.md) and whenever something about the machine seems off.
'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawnSync } = require('child_process');
const L = require('./lib/landed');
const W = require('./lib/local-work');
const D = require('./lib/doctor-checks');

const ROOT = path.join(__dirname, '..');

function realSys() {
  return {
    platform: process.platform,
    repo: ROOT,
    home: os.homedir(),
    env: process.env,
    nodeVersion: process.version,
    totalmem: os.totalmem(),
    now: () => Date.now(),
    run(cmd, args, { cwd = ROOT, timeout = 15000 } = {}) {
      const r = spawnSync(cmd, args, { cwd, encoding: 'utf8', timeout, windowsHide: true, env: L.cleanEnv() });
      return { status: r.error ? null : r.status, stdout: r.stdout || '', stderr: r.stderr || (r.error ? r.error.message : '') };
    },
    read(p) {
      try {
        return fs.readFileSync(p, 'utf8');
      } catch (_) {
        return null;
      }
    },
    exists: (p) => fs.existsSync(p),
    listDir(p) {
      try {
        return fs.readdirSync(p);
      } catch (_) {
        return [];
      }
    },
    mtime: (p) => fs.statSync(p).mtimeMs,
    statfs: (p) => fs.statfsSync(p),
    localWork: () => W.snapshot(ROOT),
  };
}

const LABEL = { ok: 'ok', missing: 'MISSING', warn: 'warn', info: 'note' };

function print(results, sys, log = console.log) {
  log(`just doctor: is this computer ready to develop HumanityOS?  (${sys.platform}, ${sys.repo})`);
  log('');
  const w = Math.max(...results.map((r) => r.name.length));
  for (const r of results) {
    log(`  ${LABEL[r.level].padEnd(7)}  ${r.name.padEnd(w)}  ${r.detail}`);
    if (r.level !== 'ok' && r.fix) log(`  ${''.padEnd(7)}  ${''.padEnd(w)}  fix: ${r.fix}`);
  }
  const n = (lvl) => results.filter((r) => r.level === lvl).length;
  log('');
  log(n('missing') ? `${n('missing')} missing, ${n('warn')} to look at, ${n('info')} notes.` : `Ready: nothing missing (${n('warn')} to look at, ${n('info')} notes).`);
}

function main(argv = process.argv.slice(2)) {
  const unknown = argv.filter((a) => a !== '--json');
  if (unknown.length) {
    console.error(`doctor: unknown argument(s) ${unknown.join(' ')}\nUsage: node scripts/doctor.js [--json]`);
    return 2;
  }
  const sys = realSys();
  const results = D.runAll(sys);
  if (argv.includes('--json')) console.log(JSON.stringify(results, null, 2));
  else print(results, sys);
  return results.some((r) => r.level === 'missing') ? 1 : 0;
}

if (require.main === module) process.exitCode = main();

module.exports = { main, print, realSys };
