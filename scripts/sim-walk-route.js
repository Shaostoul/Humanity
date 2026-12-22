#!/usr/bin/env node
// sim-walk-route: the route the headless walk walks, as data (the headless sim runner, increment 4,
// 2026-11-15; docs/design/headless-sim-runner.md). `HumanityOS --sim walk --route FILE` walks it
// with no window and no GPU; CI's "Headless walk" step and `just verify` write FILE with this.
//
// Since 2026-12-18 the route is the cell homestead's (scripts/lib/cell-walk.js): the two-storey
// homestead the storeys rig's route was staged in went with the seed ship, and that rig
// (scripts/verify-storeys.js, scripts/lib/storeys-judge.js) is parked until a home with a stair, a
// ladder and an upper floor stands on the ring. This walk covers what the one-person homestead
// has: in at its front door, a hold into a wall, a jump under its roof and one in the open, and the
// home lift called from its landing, ridden 18 m down to the home pod, the pod walked, ridden back.
//
// Each leg: `place` (home metres x, z), `floor` (metres), `yaw` (radians, 0 north, +PI/2 east), or
// none to go on from where the last leg ended; then `steps`, each one of
//   {"do":"walk","to":[[x,z],...]}   the rig's walkRoute: turn toward each point, forward held for
//                                     the distance at the walk's speed, again until within 0.25 m,
//                                     then 1.5 s standing
//   {"do":"hold","keys":"forward","s":1.6,"after":1.0}   keys held s seconds, s + after recorded
//   {"do":"face_mid","a":[x,z],"b":[x,z]}                turn toward the middle of a..b
//   {"do":"guide","to":"zone:commons","s":90}            "Guide me" to the find with that id, heading only
//                                     for the guide's ring until it says you are there, within s seconds
// and `wall` (a, b), the line a held leg must not cross.
//
// Usage: node scripts/sim-walk-route.js [--out FILE]   (default: stdout)

"use strict";
const fs = require("fs");
const path = require("path");
const CW = require("./lib/cell-walk");

const REPO = path.resolve(__dirname, "..");
const args = process.argv.slice(2);
const outAt = args.indexOf("--out");
const out = outAt >= 0 ? args[outAt + 1] : null;

const built = CW.buildCellPlan(CW.readCellTree(REPO));
if (built.problems.length) {
  console.error("sim-walk-route: the homestead no longer has what the route walks:\n  " + built.problems.join("\n  "));
  process.exit(2);
}
const legs = CW.routeLegs(built.plan);
const route = { name: "cell", eye_m: built.plan.eye_m, legs };
const body = JSON.stringify(route, null, 1);
if (out) {
  fs.writeFileSync(out, body);
  console.log(`sim-walk-route: ${legs.length} legs written to ${out}`);
} else {
  process.stdout.write(body + "\n");
}
