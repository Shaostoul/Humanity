// A reader that says "the built-in <file> reads" stops the whole program when there is no built-in copy
// and the file beside the program is missing or has a typing mistake in it. So each file such a reader
// names is in the table of built-in copies (crates/humanity-core/src/embedded_data.rs). Found
// 2026-12-23: near_shade.ron, ground_cover.ron and sea_waves.ron were not, so a typo in one of them
// closed the game.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { execSync } = require('child_process');

const ROOT = path.join(__dirname, '..', '..');
const TABLE = 'crates/humanity-core/src/embedded_data.rs';

/// The data files `source` reads with a built-in copy behind them: a path written in the call, or a
/// constant of the same file.
function filesRead(source) {
  const named = {};
  for (const m of source.matchAll(/const (\w+)\s*:\s*&(?:'static )?str\s*=\s*"([^"]+)"/g)) named[m[1]] = m[2];
  const out = [];
  for (const m of source.matchAll(/load_data_or_embedded\(\s*&?[^,]*?,\s*(?:"([^"]+)"|([A-Z_]+))\s*,/g)) {
    const file = m[1] || named[m[2]];
    if (file) out.push(file);
  }
  return out;
}

const missing = (source, table) => /\.expect\("the built-in/.test(source) ? filesRead(source).filter(f => !table.includes(`"${f}" => Some(`)) : [];

test('a file missing from the table is seen', () => {
  const source = 'const FILE: &str = "a/b.ron"; load_data_or_embedded(&dir(), FILE, |b| x(b)).expect("the built-in a/b.ron reads")';
  assert.deepEqual(missing(source, ''), ['a/b.ron']);
  assert.deepEqual(missing(source, '"a/b.ron" => Some(A_B_RON),'), []);
});

test('every reader that counts on a built-in copy has one', () => {
  const table = fs.readFileSync(path.join(ROOT, TABLE), 'utf8');
  const sources = execSync('git ls-files src crates', { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 26 }).split('\n').filter(f => f.endsWith('.rs') && f !== TABLE); // its own tests read made-up files
  let read = 0;
  const gone = [];
  for (const f of sources) {
    const at = path.join(ROOT, f);
    if (!fs.existsSync(at)) continue;
    const source = fs.readFileSync(at, 'utf8');
    if (source.includes('.expect("the built-in')) read += filesRead(source).length;
    for (const file of missing(source, table)) gone.push(`${f} reads ${file}`);
  }
  assert.ok(read > 20, `only ${read} readers found: the search no longer sees them`);
  assert.deepEqual(gone, [], 'no built-in copy: add it to embedded_data.rs');
});
