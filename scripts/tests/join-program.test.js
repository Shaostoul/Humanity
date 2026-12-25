// The one file made of HumanityOS's two parts on Windows (scripts/join-program.js), read back as the small program reads it
// (crates/humanity-first/src/pack.rs): what stands where, that nothing of the big part is lost, and that the scripts
// that read a program's source stamp out of its bytes still find exactly one.
//
//   node --test scripts/tests/join-program.test.js

'use strict';

const test = require('node:test');
const assert = require('assert');
const crypto = require('crypto');
const fs = require('fs');
const os = require('os');
const path = require('path');
const zlib = require('zlib');
const { spawnSync } = require('child_process');
const { join, MARK } = require('../join-program.js');
const FP = require('../lib/src-fingerprint.js');

const ROOT = path.resolve(__dirname, '..', '..');
const small = Buffer.from('MZ the small program');
const big = Buffer.concat([Buffer.from('MZ the big part '), Buffer.alloc(300000, 'what it holds, '), crypto.randomBytes(5000)]);

const sha256 = (bytes) => crypto.createHash('sha256').update(bytes).digest('hex');

/** As pack.rs `of` and `unpack`: from the end of the file to the front. */
function read(file) {
  assert.ok(file.subarray(-16).equals(MARK));
  const length = file.readUInt32LE(file.length - 20);
  const about = JSON.parse(file.subarray(file.length - 20 - length, file.length - 20).toString());
  const at = file.length - 20 - length - about.packed;
  return { about, at, big: zlib.zstdDecompressSync(file.subarray(at, at + about.packed)) };
}

test('the small program comes first, and the big part comes out as it went in', () => {
  const file = join({ small, big, version: '0.1600.0', stamp: 'a stamp', level: 3 });
  assert.ok(file.subarray(0, small.length).equals(small));
  assert.strictEqual(file.subarray(small.length, small.length + 7).toString(), 'a stamp');
  const got = read(file);
  assert.strictEqual(got.at, small.length + 7);
  assert.ok(got.big.equals(big));
  const { packed } = got.about;
  assert.deepStrictEqual(got.about, { version: '0.1600.0', size: big.length, sha256: sha256(big), packed, packed_sha256: sha256(file.subarray(got.at, got.at + packed)) });
});

test('the mark is the one the small program looks for', () => {
  const rust = fs.readFileSync(path.join(ROOT, 'crates', 'humanity-first', 'src', 'pack.rs'), 'utf8');
  assert.strictEqual(/MARK: &\[u8; 16\] = b"([^"]*)"/.exec(rust)[1], MARK.toString());
});

test('something that is no Windows program, or no version, is refused', () => {
  assert.throws(() => join({ small: Buffer.from('ELF'), big, version: '0.1600.0' }), /Windows/);
  assert.throws(() => join({ small, big: Buffer.from('ELF'), version: '0.1600.0' }), /Windows/);
  assert.throws(() => join({ small, big, version: 'v0.1600' }), /not a version/);
});

test('the command: one stamp in the joined file, as in a plain exe; a big part without one is refused', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'join-program-'));
  try {
    const at = (name) => path.join(dir, name);
    // A stamp as build.rs writes one, of a tree of one file.
    const files = `${FP.MANIFEST_HEADER}${'a'.repeat(64)} src/lib.rs\n`;
    const stamp = `${FP.STAMP_BEGIN}1\nfingerprint ${sha256(files)}\nfiles 1\nprofile release\nfeatures native\n${files}${FP.STAMP_END}`;
    fs.writeFileSync(at('small.exe'), small);
    fs.writeFileSync(at('big.dll'), Buffer.concat([big, Buffer.from(stamp), big]));
    fs.writeFileSync(at('unstamped.dll'), big);
    const run = (dll) => spawnSync(process.execPath, [path.join(ROOT, 'scripts', 'join-program.js'), at('small.exe'), at(dll), at('out.exe'), '--version', '0.1600.0'], { encoding: 'utf8' });
    const refused = run('unstamped.dll');
    assert.strictEqual(refused.status, 1);
    assert.match(refused.stderr, /0 source stamps/);
    assert.ok(!fs.existsSync(at('out.exe')));
    const made = run('big.dll');
    assert.strictEqual(made.status, 0, made.stderr);
    const [one, other] = [FP.readExeStamp(at('out.exe')), FP.readExeStamp(at('big.dll'))];
    assert.strictEqual(other.stamps.length, 1, JSON.stringify(other));
    assert.deepStrictEqual(one.stamps, other.stamps);
    fs.writeFileSync(at('small.exe'), Buffer.concat([small, Buffer.from(stamp)]));
    const two = run('big.dll');
    assert.strictEqual(two.status, 1, 'a small program with a stamp of its own');
    assert.match(two.stderr, /2 source stamps/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
