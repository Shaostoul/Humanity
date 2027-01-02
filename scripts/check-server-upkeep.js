#!/usr/bin/env node
/**
 * check-server-upkeep.js: is each server keeping up with its security updates, and does an open
 * call port there have a name to offer? (`just brief`'s SERVERS row, `just server-upkeep`.)
 *
 * Why: on 2026-11-20 public.guide was found with 55 security updates waiting for months (BUG-321:
 * its automatic updates matched no Debian archive) and with its call port open while its relay
 * told callers to use united-humanity.us's forwarder (BUG-322: no TURN_PUBLIC_HOST in its .env).
 * Nothing anywhere said either. The checks and their thresholds are scripts/lib/server-upkeep.js;
 * the servers are those of data/admin/servers.json.
 *
 * READ ONLY. One ssh call per server (BatchMode, so it never asks for a password, a short connect
 * timeout, and killed after 40 s), which simulates an upgrade and greps the settings files for key
 * NAMES only, never printing a value.
 *
 * Usage: node scripts/check-server-upkeep.js   one line per server; exit 1 if any server has a
 *                                              problem or could not be read.
 */
"use strict";

const { asManifest, load, sshRead } = require("./lib/servers.js");
const { remoteScript, parseRemote, judgeServer } = require("./lib/server-upkeep.js");

async function main() {
  const servers = asManifest(load());
  const script = remoteScript();
  const results = await Promise.all(
    servers.map(async (s) => {
      const r = await sshRead(s.server, script, { done: /^UPKEEP 1$/m });
      if (!r.ok) {
        const why = (r.err.trim().split("\n").pop() || "no answer").slice(0, 120);
        return { ok: false, line: `could not check ${s.name} over ssh ${s.alias} (${why})` };
      }
      return judgeServer(s, parseRemote(r.out));
    }),
  );
  for (const r of results) console.log(r.line);
  process.exit(results.every((r) => r.ok) ? 0 : 1);
}

if (require.main === module) main();
