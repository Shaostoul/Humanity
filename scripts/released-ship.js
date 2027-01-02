#!/usr/bin/env node
// CAN THE RELEASED GAME COME IN? (2027-01-01) A game joins a server's shared world only when both have the same ship
// (src/relay/handlers/game_state.rs `join_refusal`). A server that follows main gets a changed ship with the next push, the
// game people download only with the next release: in between, nobody who downloaded it can come in. This says so, in
// `just servers`, in the deploy's summary and in Server Settings (src/relay/released_ship.rs); it stops nothing.
//
//   node scripts/released-ship.js            write down the ship of this tree's release build (`just tag` runs it)
//   node scripts/released-ship.js --servers  ask every server; its words go into the deploy's summary too; always exit 0
//
// The released game's ship is in data/server/released_ship.json.
'use strict';

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const FILE = path.join(ROOT, 'data', 'server', 'released_ship.json');

const load = (file = FILE) => JSON.parse(fs.readFileSync(file, 'utf8'));

/** Whether the released game can come in where the ship is `hash`: true, false, or null when the server did not say. */
const comesIn = (hash, released = load()) => (hash ? hash === released.ship : null);

/** What is said of a server the released game cannot come into. */
const words = (name, released = load()) =>
  `The ship at ${name} is not the released game's (v${released.version}): whoever downloads the game can't come in until the next release.`;

/** Writes `ship` down as the ship of the released `version`. */
function write(version, ship, file = FILE) {
  if (!/^[0-9a-f]{16}$/.test(ship)) throw new Error(`"${ship}" is no ship's fingerprint`);
  fs.writeFileSync(file, `${JSON.stringify({ '//': load(file)['//'], version, ship }, null, 2)}\n`);
}

/** The ship of the release build in this tree, as its own relay says it: a throwaway one on this computer only. */
async function shipOfBuild() {
  const { runFreshGate } = require('./lib/src-fingerprint.js');
  const { startRelay } = require('./lib/throwaway-relay.js');
  const exe = path.join(ROOT, 'target', 'release', process.platform === 'win32' ? 'HumanityOS.exe' : 'HumanityOS');
  const gate = runFreshGate(exe, []);
  const relay = await startRelay({ sourceExe: exe, expectSha256: gate.result && gate.result.exe_sha256, prefix: 'released-ship-' });
  try {
    return (await require('./second-player.js').fetchShip(relay.url)).hash;
  } finally {
    await relay.stop();
  }
}

/** What each server answers, as lines for a person. */
async function askServers({ servers = require('./lib/servers.js').load(), ask = require('./lib/servers-look.js').shipOf, released = load() } = {}) {
  const out = [];
  for (const s of servers) {
    const can = comesIn(await ask(s), released);
    out.push({ name: s.name, can, text: can === null ? `${s.name} did not say which ship it has.` : can ? `The released game (v${released.version}) can come in at ${s.name}.` : words(s.name, released) });
  }
  return out;
}

async function main(argv) {
  if (argv.includes('--servers')) {
    const said = await askServers();
    for (const { can, text } of said) console.log(can === false ? `::error title=The released game can't come in::${text}` : text);
    if (process.env.GITHUB_STEP_SUMMARY) {
      fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, said.map(({ can, text }) => `${can === null ? '⚪' : can ? '🟢' : '🔴'} ${text}\n\n`).join(''));
    }
    return 0;
  }
  const version = /^version\s*=\s*"([^"]+)"/m.exec(fs.readFileSync(path.join(ROOT, 'Cargo.toml'), 'utf8'))[1];
  const ship = await shipOfBuild();
  write(version, ship);
  console.log(`v${version}'s ship is ${ship}: written to data/server/released_ship.json. Commit it.`);
  return 0;
}

module.exports = { FILE, askServers, comesIn, load, words, write };

if (require.main === module) {
  main(process.argv.slice(2)).then((code) => process.exit(code), (e) => { console.error(`released-ship: ${e.message}`); process.exit(1); });
}
