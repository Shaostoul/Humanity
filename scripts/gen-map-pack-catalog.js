#!/usr/bin/env node
/**
 * gen-map-pack-catalog.js: write data/maps/packs.json, the map packs' catalog (2026-12-09,
 * docs/design/platforms.md S8, docs/design/mobile-pilot.md C2 (b)).
 *
 * WHY. The phone app's first download left out the two map packs (data/maps/packs/*.hmpack, 82.6 MB of
 * the 189.1 MB APK at v0.1589.0, unchanged in nine releases; scripts/lib/release-files.js OPTIONAL), so
 * the app fetches them when the Maps page first needs them (src/map_packs/). It must know, before
 * anything arrives, each pack's name, size and SHA-256, to say how big the download is and to refuse
 * any bytes that are not the pack this version lists. That is this file: a data file like any other,
 * so it reaches a phone the way every data file does (inside the APK at the first install, then
 * checked against the release's data manifest, which the signed release manifest or the update APK's
 * own certificate vouches for: src/updater/data_sync.rs). A fetched pack is checked against it after
 * the download and again each time the Maps page loads it.
 *
 * WHERE A PACK COMES FROM: `sources`, address templates tried in order ({tag} the release whose files
 * the app runs on, {file} the pack's name): the release's own asset first (each release uploads its
 * packs: build-desktop.yml's bundle-data job; scripts/publish-release.js waits for them and
 * scripts/make-release-manifest.js signs them), then GitHub's raw file host at the tag. The hash
 * decides what is kept, so a source is trusted for nothing. Editable with a text editor, like every
 * data file (CLAUDE.md, moddable with a text editor): a test server, a mirror.
 *
 * Only the packs git tracks are listed (release-files.js lists only committed files), so a pack built
 * on a developer's machine and not committed stays that developer's own.
 *
 * Usage:
 *   node scripts/gen-map-pack-catalog.js             write data/maps/packs.json (`just map-packs` runs it)
 *   node scripts/gen-map-pack-catalog.js --check     exit 1 when it does not match the packs (just preflight,
 *                                                    scripts/tests/map-pack-catalog.test.js)
 *   [--root=<dir>]                                   another repo root (a test's)
 */
'use strict';

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const release = require('./lib/release-files');

/** Where the catalog lives, relative to the repo root. */
const CATALOG = 'data/maps/packs.json';

/** The sources a new catalog starts with (an existing catalog keeps its own). */
const DEFAULT_SOURCES = [
  'https://github.com/Shaostoul/Humanity/releases/download/{tag}/{file}',
  'https://raw.githubusercontent.com/Shaostoul/Humanity/{tag}/data/maps/packs/{file}',
];

const ABOUT =
  'The map packs the Maps page draws from (data/maps/packs/*.hmpack). The phone app leaves them out of its first download and fetches them when the Maps page first needs them, each checked against its sha256 here (src/map_packs/, docs/design/platforms.md S8). Written by node scripts/gen-map-pack-catalog.js (just map-packs runs it); sources are tried in order, {tag} the release and {file} the pack.';

function sha256(file) {
  return crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
}

/** The packs as the catalog lists them: every optional file under data/maps/packs, name order. */
function packsOf(root) {
  return release
    .optionalFiles(root)
    .filter((rel) => rel.startsWith('data/maps/packs/'))
    .map((rel) => {
      const full = path.join(root, rel);
      return { file: path.posix.basename(rel), bytes: fs.statSync(full).size, sha256: sha256(full) };
    });
}

/** The catalog file's text for `root`, keeping an existing catalog's sources. */
function catalogText(root) {
  let sources = DEFAULT_SOURCES;
  try {
    const old = JSON.parse(fs.readFileSync(path.join(root, CATALOG), 'utf8'));
    if (Array.isArray(old.sources) && old.sources.length) sources = old.sources;
  } catch {
    /* no catalog yet: the default sources */
  }
  const packs = packsOf(root);
  // One pack a line, readable by a person.
  const head = JSON.stringify({ _about: ABOUT, sources }, null, 2).replace(/\n}$/, '');
  return `${head},\n  "packs": [\n${packs.map((p) => '    ' + JSON.stringify(p)).join(',\n')}\n  ]\n}\n`;
}

/** What `--check` finds: null when the catalog matches the packs, else why not. */
function staleness(root) {
  let have;
  try {
    have = JSON.parse(fs.readFileSync(path.join(root, CATALOG), 'utf8'));
  } catch (e) {
    return `${CATALOG} cannot be read (${e.message})`;
  }
  const want = packsOf(root);
  const got = Array.isArray(have.packs) ? have.packs.map((p) => ({ file: p.file, bytes: p.bytes, sha256: p.sha256 })) : [];
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    const names = (list) => list.map((p) => `${p.file} ${p.bytes} ${String(p.sha256).slice(0, 12)}`).join(', ') || 'none';
    return `${CATALOG} lists ${names(got)}; the packs are ${names(want)}`;
  }
  if (!Array.isArray(have.sources) || !have.sources.length || !have.sources.every((s) => typeof s === 'string' && s.includes('{file}'))) {
    return `${CATALOG} has no sources, or one without {file}`;
  }
  return null;
}

function main(argv) {
  const rootArg = argv.find((a) => a.startsWith('--root='));
  const root = rootArg ? path.resolve(rootArg.slice('--root='.length)) : path.resolve(__dirname, '..');
  if (argv.includes('--check')) {
    const why = staleness(root);
    if (why) {
      console.error(`${why}.\nRun: node scripts/gen-map-pack-catalog.js`);
      return 1;
    }
    console.log(`${CATALOG} matches the map packs.`);
    return 0;
  }
  fs.writeFileSync(path.join(root, CATALOG), catalogText(root));
  console.log(`Wrote ${CATALOG}: ${packsOf(root).length} pack(s).`);
  return 0;
}

module.exports = { CATALOG, DEFAULT_SOURCES, packsOf, catalogText, staleness };

if (require.main === module) process.exitCode = main(process.argv.slice(2));
