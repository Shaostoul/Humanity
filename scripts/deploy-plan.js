#!/usr/bin/env node
// WHAT A PUSH NEEDS ON EACH SERVER IT GOES TO (.github/workflows/deploy.yml, the first job).
//
// The servers are those of data/admin/servers.json that follow main. Each is asked, over ssh and changing nothing, what
// it runs: two files beside its program hold the commit that program was built from (HumanityOS.source) and the commit it
// was last started at (HumanityOS.started). From that follows, for each of them on its own:
//   BUILD    does the program have to be built? Only when a file that can change it changed since the running one was built.
//   RESTART  does it have to be started again? When there is a new program, or the data it reads at its start changed.
// A server that says nothing of either (a new one) gets both. One that does not answer is left out and named, so the
// others still get the push, and the run ends red.
//
// Prints what it decided and hands it on in $GITHUB_OUTPUT: `servers` and `builds` (the kinds of machine to build for) as
// lists a job's matrix takes, and `unreachable`.
//
// Until 2027-01-01 this was shell inside deploy.yml, for one server whose address was a secret nobody could read back.
'use strict';

const fs = require('fs');
const { spawnSync } = require('child_process');
const { load } = require('./lib/servers.js');

// What the relay's program is made of, and what it reads at its start. data/ counts whole, except what no relay reads.
const PROGRAM = ['src', 'crates', 'Cargo.toml', 'Cargo.lock', 'build.rs', 'rust-toolchain.toml', '.cargo'];
const DATA = ['data', ':(exclude)data/library', ':(exclude)data/coordination', ':(exclude)data/performance'];
// The same old Ubuntu for both kinds: its glibc is the oldest a self-hoster may run.
const KINDS = {
  'x86_64/64': { arch: 'x64', runner: 'ubuntu-22.04' },
  'aarch64/64': { arch: 'arm64', runner: 'ubuntu-22.04-arm' },
};
const BIN = '/opt/Humanity/target/release/HumanityOS';
const QUESTION = `cat ${BIN}.source 2>/dev/null; echo; cat ${BIN}.started 2>/dev/null; echo; echo "MACHINE $(uname -m)/$(getconf LONG_BIT)"`;

/** What a server answered: the two commits ('' where it has none) and its kind of machine. */
function parseAnswer(text) {
  const lines = String(text).split(/\r?\n/).map((l) => l.trim());
  const commits = lines.map((l) => (/^[0-9a-f]{40}$/.test(l) ? l : ''));
  const machine = (lines.find((l) => l.startsWith('MACHINE ')) || '').slice(8);
  return { builtFrom: commits[0] || '', startedAt: commits.slice(1).find(Boolean) || '', machine };
}

/** `same(commit, paths)`: nothing under `paths` changed from `commit` to this push; false too when the commit is unknown. */
function decide(answer, same) {
  const kind = KINDS[answer.machine];
  if (!kind) throw new Error(`it is a ${answer.machine || 'nameless'} machine: the server is built for 64-bit x86-64 and arm64 systems only`);
  const build = !same(answer.builtFrom, PROGRAM);
  return { ...kind, build, restart: build || !same(answer.startedAt, DATA) };
}

function plan(servers, ask, same, say = console.log) {
  const out = { servers: [], builds: [], unreachable: [] };
  for (const s of servers) {
    const text = ask(s.name);
    if (text === null) {
      say(`::error::${s.name} does not answer over ssh: this push does not reach it`);
      out.unreachable.push(s.name);
      continue;
    }
    const answer = parseAnswer(text);
    const d = decide(answer, same);
    say(`${s.name}: program from ${answer.builtFrom || 'unknown'}, last started at ${answer.startedAt || 'unknown'}, ${answer.machine}: build ${d.build}, restart ${d.restart}`);
    out.servers.push({ name: s.name, arch: d.arch, build: d.build, restart: d.restart });
    if (d.build && !out.builds.some((b) => b.arch === d.arch)) out.builds.push({ arch: d.arch, runner: d.runner });
  }
  return out;
}

module.exports = { DATA, KINDS, PROGRAM, decide, parseAnswer, plan };

if (require.main === module) {
  const key = process.argv[2];
  const head = process.env.GITHUB_SHA || 'HEAD';
  const git = (...args) => spawnSync('git', args, { stdio: 'ignore' }).status === 0;
  const ask = (host) => {
    for (let tries = 0; tries < 3; tries++) {
      const r = spawnSync('ssh', [...(key ? ['-i', key] : []), '-o', 'BatchMode=yes', '-o', 'StrictHostKeyChecking=accept-new', '-o', 'ConnectTimeout=20', `root@${host}`, QUESTION], { encoding: 'utf8' });
      if (r.status === 0) return r.stdout;
      console.log(`${host}: ${(r.stderr || String(r.error || '')).trim().split('\n').pop()}`);
    }
    return null;
  };
  const same = (commit, paths) => !!commit && git('cat-file', '-e', `${commit}^{commit}`) && git('diff', '--quiet', commit, head, '--', ...paths);
  const out = plan(load().filter((s) => s.updates === 'main'), ask, same);
  const lines = `servers=${JSON.stringify(out.servers)}\nbuilds=${JSON.stringify(out.builds)}\nunreachable=${out.unreachable.join(' ')}\n`;
  if (process.env.GITHUB_OUTPUT) fs.appendFileSync(process.env.GITHUB_OUTPUT, lines);
  else console.log(lines);
}
