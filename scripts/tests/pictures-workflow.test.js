// The Pictures workflow (.github/workflows/pictures.yml, 2026-12-23) runs what a person types into it, in a
// public repo: held here to being started by hand, to reading only, and to never putting the typed
// names into the shell's own text. Pure node, no network.
//
// Run: node --test scripts/tests/pictures-workflow.test.js
//
// Seen red 2026-12-23, each in a copy: with `push:` beside workflow_dispatch ("started by hand only"),
// with `contents: write` ("it may only read"), with the names written into the run line ("the names
// reach the shell through the environment"), and with a semicolon let through ("refused: x; id").

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const YML = fs.readFileSync(process.env.HOS_PICTURES_YML || path.join(ROOT, '.github', 'workflows', 'pictures.yml'), 'utf8').replace(/\r\n/g, '\n');
/** A top-level part of the file: its lines, comments out. */
const part = (name) => {
  const m = new RegExp(`\\n${name}:\\n((?: +[^\\n]*\\n|\\n)+)`).exec(YML);
  assert.ok(m, `the file has ${name}:`);
  return m[1].split('\n').filter((l) => l.trim() && !l.trim().startsWith('#'));
};

test('it is started by hand, and may only read', () => {
  assert.deepStrictEqual(part('on').filter((l) => /^ {2}\S/.test(l)).map((l) => l.trim()), ['workflow_dispatch:'], 'started by hand only');
  assert.deepStrictEqual(part('permissions').map((l) => l.trim()), ['contents: read'], 'it may only read');
  assert.strictEqual((YML.match(/permissions:/g) || []).length, 1, 'no job asks for more');
  assert.ok(!/secrets\./.test(YML), 'it uses no secret');
});

test('the names typed never become the shell\'s own text, and only plain ones pass', () => {
  const lines = YML.split('\n').filter((l) => /\$\{\{[^}]*(inputs|github\.event)/.test(l));
  // Three lines ask only whether there are any, and no shell reads them: the group and each job's `if`.
  const asks = ["group: pictures-${{ github.ref }}-${{ inputs.web && 'web' || 'app' }}", 'if: ${{ inputs.web }}', 'if: ${{ !inputs.web }}'];
  const given = lines.map((l) => l.trim()).filter((l) => !asks.includes(l));
  assert.deepStrictEqual(given, ['WEB: ${{ inputs.web }}', 'SPEED: ${{ inputs.speed }}', 'NAMES: ${{ inputs.names }}', 'TESTS: ${{ inputs.tests }}'], 'the names reach the shell through the environment');
  const web = /plain='(\^\[A-Za-z0-9_ -\][^']+)'/.exec(YML);
  assert.ok(web && YML.includes('"$WEB" =~ $plain') && YML.indexOf(web[0]) < YML.indexOf('scripts/page-pictures.js --out'), 'the pages are checked before they are used');
  for (const good of ['widgets', 'server-settings widgets']) assert.ok(new RegExp(web[1]).test(good), `taken: ${good}`);
  for (const bad of ['', '  ', 'x; id', '$(id)', '`id`', 'a/b', '../x', "a'b", 'a\nb']) assert.ok(!new RegExp(web[1]).test(bad), `refused: ${bad}`);
  assert.ok(YML.includes('"$NAMES$TESTS" =~ $plain'), 'both are held to it');
  const plain = /plain='(\^\[A-Za-z0-9_ \][^']+)'/.exec(YML);
  assert.ok(plain && YML.indexOf('"$NAMES$TESTS" =~ $plain') < YML.indexOf('scripts/lib-tests.js --crate'), 'they are checked before they are used');
  const ok = new RegExp(plain[1]);
  for (const good of ['corners', 'corners menu_page', ' snapshot_corners_name_life ', 'phone_412']) assert.ok(ok.test(good), `taken: ${good}`);
  for (const bad of ['', '   ', 'x; id', 'x && id', '$(id)', '`id`', 'x|id', '--force', 'a/b', 'a"b', "a'b", 'a\nb', 'a*']) assert.ok(!ok.test(bad), `refused: ${bad}`);
});
