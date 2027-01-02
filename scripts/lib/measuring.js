// Somebody measures the game on this PC (`just measuring 10`, 2027-01-01): what else would load the processor waits.
//
// A compile waits by itself: the build slot looks at the mark before each one (scripts/build-slot/hos-build-slot.rs, "somebody measures
// the game"). Whole lint runs and test batches are no compile, so they ask here before they begin. The mark ends at its time, with the
// game, or by `just measuring off`, and the slot believes none for longer than 20 minutes; so nothing here needs a limit of its own.
// Where no slot is installed (GitHub, another computer) nobody measures.

"use strict";
const { spawnSync } = require("child_process");
const BS = require("../build-slot.js");

const slotExe = () => BS.paths(BS.mainRoot()).exe;

/** "light-next is measuring the game until 16:52:10; …", or null when nobody does. */
function who(slot = slotExe()) {
  const r = spawnSync(slot, ["--measuring"], { encoding: "utf8", windowsHide: true, timeout: 90_000 });
  return r.status === 0 && /is measuring/.test(r.stdout) ? r.stdout.split(/\r?\n/)[0] : null;
}

/** Waits until nobody measures, and says once whom `what` waits for. */
function wait(what, { slot = slotExe(), everyMs = 5000, say = console.log } = {}) {
  for (let said = false, line; (line = who(slot)); said = true) {
    if (!said) say(`${what}: waiting, ${line}`);
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, everyMs);
  }
}

module.exports = { who, wait };
