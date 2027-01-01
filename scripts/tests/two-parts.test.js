// The operator's own copy in two parts (scripts/lib/two-parts.js, which archive-build.js uses): telling such a file from
// a plain program, and the first one put over a plain program, which stays as the version to go back to. That the
// small program goes back to it: scripts/first-program-check.js.
//
//   node --test scripts/tests/two-parts.test.js

'use strict';

const test = require('node:test');
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const { join } = require('../join-program.js');
const { inTwoParts, changeOver, stackAsked, sameStack } = require('../lib/two-parts.js');

const ROOT = path.resolve(__dirname, '..', '..');

/** A folder with the plain program `HumanityOS.exe` and `new.exe`, in two parts. */
function folder(run) {
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'two-parts-'));
  try {
    const [exe, file] = [path.join(dir, 'HumanityOS.exe'), path.join(dir, 'new.exe')];
    fs.writeFileSync(exe, 'MZ the copy until now');
    fs.writeFileSync(file, join({ small: Buffer.from('MZ small'), big: Buffer.from('MZ big'), version: '0.1600.0', level: 3 }));
    run({ dir, exe, file });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

test('a file in two parts is told from a plain program, and from one cut short', () => folder(({ exe, file, dir }) => {
  assert.strictEqual(inTwoParts(file), true);
  assert.strictEqual(inTwoParts(exe), false);
  const cut = path.join(dir, 'cut.exe');
  fs.writeFileSync(cut, fs.readFileSync(file).subarray(0, -1));
  assert.strictEqual(inTwoParts(cut), false);
  fs.writeFileSync(cut, '');
  assert.strictEqual(inTwoParts(cut), false);
}));

test('the first one in two parts keeps the plain program it replaces, and writes down which it was', () => folder(({ dir, exe, file }) => {
  fs.writeFileSync(`${exe}.old`, 'one from long ago');
  changeOver(exe, file, { version: '0.1600.0', before: '0.1599.0' });
  assert.ok(fs.readFileSync(exe).equals(fs.readFileSync(file)));
  assert.strictEqual(fs.readFileSync(`${exe}.old`, 'utf8'), 'MZ the copy until now');
  assert.deepStrictEqual(JSON.parse(fs.readFileSync(`${exe}.last-update.json`, 'utf8')), { version: '0.1600.0', before: '0.1599.0' });
  assert.deepStrictEqual(fs.readdirSync(dir).sort(), ['HumanityOS.exe', 'HumanityOS.exe.last-update.json', 'HumanityOS.exe.old', 'new.exe']);
}));

test('no version before is named when it is not known, or is the same number', () => {
  for (const before of [null, '0.1600.0']) {
    folder(({ exe, file }) => {
      changeOver(exe, file, { version: '0.1600.0', before });
      assert.deepStrictEqual(JSON.parse(fs.readFileSync(`${exe}.last-update.json`, 'utf8')), { version: '0.1600.0', before: '' });
    });
  }
});

test('a new file that cannot be read leaves the copy as it is', () => folder(({ exe, file, dir }) => {
  fs.rmSync(file);
  assert.throws(() => changeOver(exe, file, { version: '0.1600.0', before: '0.1599.0' }));
  assert.strictEqual(fs.readFileSync(exe, 'utf8'), 'MZ the copy until now');
  assert.deepStrictEqual(fs.readdirSync(dir), ['HumanityOS.exe']);
}));

test('the one function the small program calls has the same name on both sides', () => {
  const read = (...at) => fs.readFileSync(path.join(ROOT, 'crates', ...at), 'utf8');
  const called = /GetProcAddress\(library, c"(\w+)"/.exec(read('humanity-first', 'src', 'first.rs'))[1];
  assert.match(read('humanity-big-part', 'src', 'lib.rs'), new RegExp(`#\\[no_mangle\\]\\r?\\npub extern "C" fn ${called}\\(\\) -> i32`));
});

/** A Windows program's header that asks for `stack` bytes. */
function header(stack) {
  const b = Buffer.alloc(4096);
  b.write('MZ', 0, 'latin1');
  b.writeUInt32LE(0x80, 0x3c);
  b.write('PE\0\0', 0x80, 'latin1');
  b.writeBigUInt64LE(BigInt(stack), 0x80 + 24 + 72);
  return b;
}

test('a small program with less stack than the whole one is refused: the game runs on its first thread (BUG-852)', () => {
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'two-parts-stack-'));
  try {
    const [small, whole] = [path.join(dir, 'HumanityFirst.exe'), path.join(dir, 'HumanityOS.exe')];
    fs.writeFileSync(whole, header(8 << 20));
    fs.writeFileSync(small, header(1 << 20));
    assert.strictEqual(stackAsked(small), 1 << 20);
    assert.throws(() => sameStack(small, whole), /BUG-852/);
    fs.writeFileSync(small, header(8 << 20));
    sameStack(small, whole);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('both build scripts ask for the same stack, so a release made on GitHub has it too (BUG-852)', () => {
  const asks = (file) => (fs.readFileSync(path.join(ROOT, file), 'utf8').match(/rustc-link-arg-bins=\/STACK:(\d+)/) || [])[1];
  assert.ok(Number(asks('build.rs')) >= 8 << 20);
  assert.strictEqual(asks('crates/humanity-first/build.rs'), asks('build.rs'));
});
