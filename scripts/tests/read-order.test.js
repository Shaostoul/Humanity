// Which files a run reads, and in which order (scripts/read-order.js).
// Run: node --test scripts/tests/read-order.test.js
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { mark, reads, steps, folders } = require('../read-order.js');
const { dir } = require('../lib/scratch.js');

/** A small app folder, its files marked; null where this computer keeps no "last read" times. */
function app(name) {
  const root = path.join(dir(), name);
  for (const [f, size] of [['data/planets/earth.bin', 3000], ['data/words.json', 100], ['assets/models/plants/fir.glb', 2000], ['assets/models/people/one.glb', 500], ['readme.txt', 9]]) {
    fs.mkdirSync(path.dirname(path.join(root, f)), { recursive: true });
    fs.writeFileSync(path.join(root, f), Buffer.alloc(size, 7));
  }
  try {
    assert.equal(mark(root), 4, 'the files of data/ and assets/, nothing else');
  } catch (e) {
    if (/does not keep/.test(e.message)) return null;
    throw e;
  }
  return root;
}

test('what was read comes in its order, the rest as never read, and nothing but that time changed', async (t) => {
  const root = app('read-order');
  if (!root) return t.skip('this computer does not keep when a file was last read');
  const changed = fs.statSync(path.join(root, 'data/words.json')).mtimeMs;
  assert.deepEqual(reads(root).map((f) => f.at), [null, null, null, null], 'nothing read yet, listing them reads none');
  for (const f of ['assets/models/people/one.glb', 'data/words.json']) {
    fs.readFileSync(path.join(root, f));
    await new Promise((r) => setTimeout(r, 60));
  }
  const list = reads(root);
  assert.deepEqual(list.map((f) => f.file), ['assets/models/people/one.glb', 'data/words.json', 'assets/models/plants/fir.glb', 'data/planets/earth.bin']);
  assert.deepEqual(list.map((f) => f.at !== null), [true, true, false, false]);
  assert.equal(fs.statSync(path.join(root, 'data/words.json')).mtimeMs, changed, 'its last change is as it was');
});

test('a run is cut into its steps, and each step says which folders weigh most', () => {
  const list = [['data/words.json', 1e6, 10], ['assets/models/people/one.glb', 5e6, 20], ['assets/models/people/two.glb', 1e6, 25], ['data/planets/earth.bin', 30e6, 31], ['data/stars.csv', 13e6, null]]
    .map(([file, size, at]) => ({ file, size, at }));
  const cut = steps(list, [['look', 20], ['town', 30]]);
  assert.deepEqual(cut.map((s) => [s.name, s.files.length]), [['before', 1], ['look', 2], ['town', 1], ['never read', 1]]);
  assert.deepEqual(folders(cut[1].files), ['assets/models/people 6.0']);
  assert.deepEqual(folders(list), ['data/planets 30.0', 'data/stars.csv 13.0', 'assets/models/people 6.0', 'data/words.json 1.0']);
});
