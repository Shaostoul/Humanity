// The scripts the server runs name files of this repo by their place on the server (/opt/Humanity/...).
// Each one that says it is code has to exist here, or the script stops on a path from an older layout.
//
// Seen red 2026-12-22: "scripts/humanity-smoke-check.sh: crates/humanity-relay/src/relay.rs" (BUG-658),
// a path gone since v0.90, so that check could only fail.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.resolve(__dirname, '..', '..');

test('every code file a server script names is in this repo', () => {
  let seen = 0;
  const gone = [];
  for (const f of fs.readdirSync(path.join(ROOT, 'scripts')).filter((n) => n.endsWith('.sh'))) {
    const lines = fs.readFileSync(path.join(ROOT, 'scripts', f), 'utf8').split('\n').filter((l) => !/^\s*#/.test(l));
    for (const m of lines.join('\n').matchAll(/\/opt\/Humanity\/((?:src|crates|scripts|web|data)\/[\w./-]+\.(?:rs|js|sh|html|json|ron))/g)) {
      seen++;
      if (!fs.existsSync(path.join(ROOT, m[1]))) gone.push(`scripts/${f}: ${m[1]}`);
    }
  }
  assert.ok(seen > 0, 'no server script names a file, so this checks nothing');
  assert.deepEqual(gone, []);
});
