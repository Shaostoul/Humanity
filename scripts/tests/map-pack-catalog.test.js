// THE MAP PACK CATALOG MATCHES THE PACKS (scripts/gen-map-pack-catalog.js, 2026-12-09; docs/design/
// platforms.md S8). The phone app fetches the map packs when the Maps page first needs them and keeps a
// pack only when its SHA-256 is the one data/maps/packs.json lists (src/map_packs/), so a catalog that
// does not match the committed packs would make every phone refuse every pack it fetches. Pure node,
// no game: runs in `just rig-tests`.
//
// Run:  node --test scripts/tests/map-pack-catalog.test.js
//
// Seen red 2026-12-09 before data/maps/packs.json was written: "data/maps/packs.json cannot be read
// (ENOENT ...)"; and the stale case below against a staleness() that compared only the file names:
// "a pack whose bytes changed was not caught".

'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const os = require('os');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const cat = require(path.join(ROOT, 'scripts', 'gen-map-pack-catalog.js'));

test('the committed catalog matches the committed map packs', () => {
  assert.strictEqual(cat.staleness(ROOT), null);
  const json = JSON.parse(fs.readFileSync(path.join(ROOT, cat.CATALOG), 'utf8'));
  assert.ok(json.packs.length >= 2, 'the two home packs are listed');
  assert.ok(json.sources.length >= 2 && json.sources.every((s) => s.includes('{file}') && s.includes('{tag}')), 'each source names the release and the pack');
});

test('a pack whose bytes changed, or a pack added, makes the catalog stale (the check can fail)', () => {
  // A root that is not a git work tree: release-files.js walks it whole.
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'hos-map-catalog-'));
  try {
    fs.mkdirSync(path.join(root, 'data', 'maps', 'packs'), { recursive: true });
    fs.writeFileSync(path.join(root, 'data', 'maps', 'packs', 'f01-000000.hmpack'), 'the first pack');
    fs.writeFileSync(path.join(root, cat.CATALOG), cat.catalogText(root));
    assert.strictEqual(cat.staleness(root), null, 'a freshly written catalog is stale');
    fs.writeFileSync(path.join(root, 'data', 'maps', 'packs', 'f01-000000.hmpack'), 'the first pack, rebuilt');
    assert.match(String(cat.staleness(root)), /f01-000000/, 'a pack whose bytes changed was not caught');
    fs.writeFileSync(path.join(root, cat.CATALOG), cat.catalogText(root));
    fs.writeFileSync(path.join(root, 'data', 'maps', 'packs', 'f01-000001.hmpack'), 'a second pack');
    assert.match(String(cat.staleness(root)), /f01-000001/, 'a pack added was not caught');
    // A rewrite keeps the sources a person edited (moddable with a text editor).
    const edited = JSON.parse(fs.readFileSync(path.join(root, cat.CATALOG), 'utf8'));
    edited.sources = ['http://127.0.0.1:8000/{tag}/{file}'];
    fs.writeFileSync(path.join(root, cat.CATALOG), JSON.stringify(edited));
    fs.writeFileSync(path.join(root, cat.CATALOG), cat.catalogText(root));
    assert.deepStrictEqual(JSON.parse(fs.readFileSync(path.join(root, cat.CATALOG), 'utf8')).sources, edited.sources);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});
