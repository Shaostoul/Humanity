// exact-path.js: whether a path inside the repo is there with exactly this case (2026-12-17,
// BUG-530).
//
// WHY. Windows and macOS find `src/Gui/mod.rs` when the file is `src/gui/mod.rs`; Linux, CI and
// GitHub's pages do not. A check that tests a path with fs.existsSync alone passed on the
// operator's PC what Linux CI failed (scripts/check-doc-paths.js), and a doc link with the wrong
// case passed check-doc-links.js here while it was broken on GitHub. Every path check that runs on
// both systems asks this instead, so it gives one answer on both.
//
// HOW. The path must exist, and each of its parts must be a name its folder lists exactly. Each
// folder's names are read once per run of the check (the tree does not change while a check reads
// it, and nothing is kept after the run): reading them again for every path made check-doc-paths
// five times slower.
//
// Used by scripts/check-doc-paths.js, scripts/check-doc-links.js and scripts/check-schema-paths.js;
// held by scripts/tests/exact-path.test.js.
'use strict';

const fs = require('fs');
const path = require('path');

const NAMES = new Map();

/** The names in folder `dir`, or null when it is not a folder that can be read. */
function namesIn(dir) {
  if (!NAMES.has(dir)) {
    let names = null;
    try { names = new Set(fs.readdirSync(dir)); } catch { /* not a folder: nothing inside */ }
    NAMES.set(dir, names);
  }
  return NAMES.get(dir);
}

/**
 * Whether `target` (absolute, or relative to the working folder) is there with exactly this case
 * below `root`. A path outside `root` is only asked whether it exists: its case is not ours to judge.
 */
function existsExact(root, target) {
  const abs = path.resolve(target);
  if (!fs.existsSync(abs)) return false;
  const rel = path.relative(path.resolve(root), abs);
  if (rel === '') return true;
  if (rel.startsWith('..') || path.isAbsolute(rel)) return true;
  let dir = path.resolve(root);
  for (const part of rel.split(path.sep)) {
    const names = namesIn(dir);
    if (!names || !names.has(part)) return false;
    dir = path.join(dir, part);
  }
  return true;
}

module.exports = { existsExact };
