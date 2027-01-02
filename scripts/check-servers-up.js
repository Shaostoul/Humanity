#!/usr/bin/env node
// ARE ALL OUR SERVERS UP, seen from outside (.github/workflows/uptime.yml, every 15 minutes)? The servers are those of
// data/admin/servers.json; what is looked at, and what counts as a fault, is scripts/lib/servers-look.js: the website,
// the relay's own word with real data in it, every name in DNS, and every certificate (renewal broke once without anybody
// seeing it, and would only have shown on the day the site went dark).
//
// A server with a fault is asked twice more, 20 seconds apart, before it counts: one lost packet is no outage.
// Exit 1, with one line for each fault, when one is left.
'use strict';

const { load } = require('./lib/servers.js');
const { outside } = require('./lib/servers-look.js');

async function check(servers, ask, pause, say = console.log) {
  let left = servers;
  let seen = [];
  for (let round = 1; left.length && round <= 3; round++) {
    if (round > 1) await pause();
    seen = await Promise.all(left.map(async (s) => ({ s, o: await ask(s) })));
    for (const { s, o } of seen) {
      say(o.faults.length ? `${s.name}, try ${round}: ${o.faults.join('; ')}` : `${s.name}: up, ${o.names} names right, certificate for ${o.certificate_days} days more`);
    }
    left = seen.filter((x) => x.o.faults.length).map((x) => x.s);
  }
  return seen.flatMap(({ s, o }) => o.faults.map((f) => `${s.name}: ${f}`));
}

module.exports = { check };

if (require.main === module) {
  check(load(), outside, () => new Promise((r) => setTimeout(r, 20000))).then((faults) => {
    for (const f of faults) console.log(`::error::${f}`);
    process.exitCode = faults.length ? 1 : 0;
  });
}
