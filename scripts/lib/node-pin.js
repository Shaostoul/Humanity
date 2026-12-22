// The project's one Node version, pinned in .node-version (2026-12-20, BUG-574), the way
// rust-toolchain.toml pins Rust: CI's jobs on Node 22 or newer read it (setup-node's
// node-version-file), scripts/install-linux.sh installs its major, and `just brief`
// (scripts/check-updates.js) says when this computer runs another.
//
// WHY THIS VERSION. Node 24 (every release through 24.24.0) and Node 26 before 26.15.1 can hang
// forever inside process.exit: V8's background compile jobs (concurrent Sparkplug and Maglev) that
// run out of heap park until the main thread collects garbage, and process.exit joins those
// threads without collecting (nodejs/node#64274; fixed by nodejs/node#66171, released in 26.15.1 on
// 2026-12-17; no 24.x carries it yet). On CI's two-core runners, under the rig tests' load, rigs
// printed their whole refusal, called process.exit(1), and were still running 120 s later with
// nothing open but stdout and stderr (Verify on 339e71ef2). A newer Node is the fix; nothing in our
// scripts can make process.exit safe on an older one.
//
// Used by scripts/check-updates.js, scripts/lib/doctor-checks.js and scripts/tests/node-version.test.js.
'use strict';

const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const PIN_FILE = '.node-version';
/** The first release of each line with Node's process.exit fix (nodejs/node#66171). */
const EXIT_FIX = { 26: '26.15.1' };
const ISSUE = 'nodejs/node#64274';

/** The pinned version ("26.15.1"), or null when the file is missing or not one exact version. */
function pinnedNode(root = ROOT) {
  try {
    const v = fs.readFileSync(path.join(root, PIN_FILE), 'utf8').trim().replace(/^v/, '');
    return /^\d+\.\d+\.\d+$/.test(v) ? v : null;
  } catch {
    return null;
  }
}

/** a - b over "major.minor.patch" (negative, zero or positive). */
function compare(a, b) {
  const pa = a.split('.').map(Number);
  const pb = b.split('.').map(Number);
  for (let i = 0; i < 3; i++) if ((pa[i] || 0) !== (pb[i] || 0)) return (pa[i] || 0) - (pb[i] || 0);
  return 0;
}

/** Whether Node `v` carries the process.exit fix: 26.15.1 or newer in 26, any later major. */
function carriesExitFix(v) {
  const major = Number(v.split('.')[0]);
  if (major > 26) return true;
  return EXIT_FIX[major] ? compare(v, EXIT_FIX[major]) >= 0 : false;
}

/** `just brief`'s words for the Node this computer runs (`running`, e.g. "24.13.1") against `pin`. */
function nodeNote(pin, running) {
  if (!pin) return `Node is not pinned (no ${PIN_FILE})`;
  if (running === pin) return `Node ${pin} pinned, and this computer runs it`;
  const risk = carriesExitFix(running) ? '' : `, which can hang in process.exit (${ISSUE})`;
  return `NODE: this computer runs ${running}${risk}, and the project pins ${pin} (${PIN_FILE}): install it (docs/SOP.md "Keeping components up to date")`;
}

module.exports = { PIN_FILE, EXIT_FIX, ISSUE, pinnedNode, compare, carriesExitFix, nodeNote };
