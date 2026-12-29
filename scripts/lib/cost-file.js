// The game's frame costs file (debug/frame_costs.json), but only one the game of THIS look wrote.
//
// THE FAILURE CLASS (2026-12-27). The engine writes that file once a second, and only when the sweep's
// environment carries HUMANITY_FRAME_COSTS=1. Without it nothing writes the file, but the one of an
// earlier look still lies in the rig: the sweep copied it beside every new picture. Five views of 27
// December each got the same numbers of 24 December, and nothing on screen or in the log said so.
// Now a file older than the game's start is no measurement: nothing is copied, and the log says it.
"use strict";
const fs = require("node:fs");

/** `file` when it was written at or after `since` (milliseconds), else null: an old file, or none. */
function freshCostFile(file, since) {
  try {
    return fs.statSync(file).mtimeMs >= since ? file : null;
  } catch {
    return null;
  }
}

/**
 * Copies the costs of this look to `dest` and answers true. When there are none it copies nothing, tells
 * `log` "not measured" and why, and answers false. `what` names the picture the costs belong to.
 */
function keepCosts({ file, since, dest, what, log }) {
  const fresh = freshCostFile(file, since);
  if (fresh) {
    fs.copyFileSync(fresh, dest);
    return true;
  }
  const why = fs.existsSync(file) ? "the only cost file here is from an earlier game" : "the game wrote no cost file";
  log(`  ${what}: frame costs not measured (${why}; start the sweep with HUMANITY_FRAME_COSTS=1 to measure them)`);
  return false;
}

module.exports = { freshCostFile, keepCosts };
