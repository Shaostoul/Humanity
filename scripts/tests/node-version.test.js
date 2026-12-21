// The project runs one Node, pinned in .node-version, and it is a release that exits when asked
// (2026-12-20, BUG-574):
//
//   node --test scripts/tests/node-version.test.js      (in `just rig-tests`)
//
// Node 24 (through 24.24.0) and Node 26 before 26.15.1 can hang forever inside process.exit
// (nodejs/node#64274, why: scripts/lib/node-pin.js). On CI's Linux runners, under the rig tests'
// load, rigs printed their whole refusal, called process.exit(1) and were still running 120 s
// later, so the test stopped them and Verify went red (339e71ef2: photograph-home and verify-tray;
// before that verify-copresence's gate process, which its rig waited on). Our scripts cannot make
// process.exit safe on such a Node; a Node with the fix can.
//
// What it holds:
//  1. .node-version names one exact version, and that version carries the fix.
//  2. Every CI job on Node 22 or newer reads .node-version (no literal version to drift from it).
//     The two jobs still on Node 20 (the check job, advisories.yml) are left alone: Node 20 is not
//     known to deadlock, and moving them off it (past its end of life) is an update of its own.
//  3. scripts/install-linux.sh installs the pinned major.
//  4. `just brief`'s Node words say when this computer runs another Node, and why it matters.
//
// Seen red 2026-12-20, before the pin: test 1 "no .node-version, or not one exact version"; test 2
// "verify.yml:206 names Node 24 itself", with :262 and :300; test 3 "install-linux.sh installs Node
// 24, the pin's major is none".
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const PIN = require('../lib/node-pin');

const ROOT = path.join(__dirname, '..', '..');
const WORKFLOWS = path.join(ROOT, '.github', 'workflows');

/** Each actions/setup-node step in `text`: { line, version, file } from its `with:` block. */
function setupNodeSteps(text) {
  const lines = text.split(/\r?\n/);
  const steps = [];
  lines.forEach((l, i) => {
    const m = l.match(/^(\s*)-\s+uses:\s*actions\/setup-node@/);
    if (!m) return;
    const step = { line: i + 1, version: null, file: null };
    for (let j = i + 1; j < lines.length; j++) {
      const next = lines[j];
      if (next.trim() === '' || /^\s*#/.test(next)) continue;
      if (next.match(/^\s*/)[0].length <= m[1].length) break; // the next step, or the job's end
      const v = next.match(/^\s*node-version:\s*["']?([^"'\s#]+)/);
      if (v) step.version = v[1];
      const f = next.match(/^\s*node-version-file:\s*["']?([^"'\s#]+)/);
      if (f) step.file = f[1];
    }
    steps.push(step);
  });
  return steps;
}

test('.node-version pins one exact Node, a release whose process.exit cannot deadlock', () => {
  const pin = PIN.pinnedNode(ROOT);
  assert.ok(pin, `no ${PIN.PIN_FILE}, or not one exact version (like 26.15.1)`);
  assert.ok(
    PIN.carriesExitFix(pin),
    `${PIN.PIN_FILE} pins ${pin}, which can hang in process.exit (${PIN.ISSUE}); the fix is in ${Object.values(PIN.EXIT_FIX).join(', ')} and later`
  );
});

test('every CI job on Node 22 or newer reads .node-version', () => {
  const bad = [];
  let seen = 0;
  for (const name of fs.readdirSync(WORKFLOWS).filter((n) => /\.ya?ml$/.test(n))) {
    for (const s of setupNodeSteps(fs.readFileSync(path.join(WORKFLOWS, name), 'utf8'))) {
      seen++;
      if (s.file && s.file !== PIN.PIN_FILE) bad.push(`${name}:${s.line} reads ${s.file}, not ${PIN.PIN_FILE}`);
      if (s.version && Number(String(s.version).split('.')[0]) >= 22) bad.push(`${name}:${s.line} names Node ${s.version} itself`);
      if (!s.file && !s.version) bad.push(`${name}:${s.line} names no Node version`);
    }
  }
  assert.ok(seen > 0, 'found no actions/setup-node step: the reader is broken');
  assert.deepStrictEqual(bad, [], `use "node-version-file: ${PIN.PIN_FILE}"`);
});

test('the Linux setup installs the pinned major', () => {
  const sh = fs.readFileSync(path.join(ROOT, 'scripts', 'install-linux.sh'), 'utf8');
  const m = sh.match(/^NODE_MAJOR=(\d+)/m);
  assert.ok(m, 'install-linux.sh sets no NODE_MAJOR');
  const pin = PIN.pinnedNode(ROOT);
  const major = pin ? pin.split('.')[0] : 'none';
  assert.strictEqual(m[1], major, `install-linux.sh installs Node ${m[1]}, the pin's major is ${major}`);
});

test("just brief's Node words name a computer's other Node and its exit hang", () => {
  assert.strictEqual(PIN.nodeNote('26.15.1', '26.15.1'), 'Node 26.15.1 pinned, and this computer runs it');
  const old = PIN.nodeNote('26.15.1', '24.13.1');
  assert.match(old, /^NODE: this computer runs 24\.13\.1, which can hang in process\.exit \(nodejs\/node#64274\), and the project pins 26\.15\.1/);
  // A newer Node than the pin still differs from it, without the warning.
  assert.doesNotMatch(PIN.nodeNote('26.15.1', '27.0.0'), /hang/);
  assert.match(PIN.nodeNote(null, '24.13.1'), /not pinned/);
  // The line boundaries: 26.15.0 lacks the fix, 26.15.1 has it, 24 has none yet.
  assert.deepStrictEqual(['24.24.0', '26.15.0', '26.15.1', '26.16.0', '27.0.0'].map(PIN.carriesExitFix), [false, false, true, true, true]);
});

test('the step reader finds versions and files, and stops at the next step', () => {
  const steps = setupNodeSteps(
    ['    steps:', '      - uses: actions/setup-node@v4', '        with:', '          node-version: 24', '      - uses: actions/setup-node@v4', '        with:', '          # a comment', '          node-version-file: .node-version', '      - name: other', '        run: echo node-version: 99'].join('\n')
  );
  assert.deepStrictEqual(steps, [
    { line: 2, version: '24', file: null },
    { line: 5, version: null, file: '.node-version' },
  ]);
});
