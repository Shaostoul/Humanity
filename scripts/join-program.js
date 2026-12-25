#!/usr/bin/env node
/**
 * join-program.js: one file out of HumanityOS's two parts on Windows (docs/design/updater.md, "Two parts on Windows").
 *
 *   node scripts/join-program.js <small program> <big part> <out> [--version 0.1600.0]
 *
 * The small program starts first (crates/humanity-first); the big part is all the rest, built as a library. Windows
 * starts an exe whatever follows it in its file, so the release stays one file under the same name, and every version
 * before this one downloads it and puts it in place as it always did. From the front (crates/humanity-first/src/pack.rs
 * reads it):
 *
 *   the small program | the big part's source stamp, plain | the big part, Zstandard | JSON | its length, 4 bytes | MARK
 *
 * THE STAMP IS THERE PLAIN because check-fresh-exe.js and check-delivery.js read it out of an exe's bytes, and packed
 * they would not find it.
 *
 * Level 19 with a window of 64 MB: 175 MB become 45, in about a minute and a half, and are unpacked once in about
 * three seconds. The window is what the unpacking needs in memory.
 */
'use strict';

const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const { readExeStamp } = require('./lib/src-fingerprint.js');

const MARK = Buffer.from('HumanityOS pack1');

/** The joined file's bytes. `stamp`: the big part's source stamp as text, or ''. */
function join({ small, big, version, stamp = '', level = 19 }) {
  if (!/^\d+(\.\d+)+$/.test(version)) throw new Error(`not a version: ${version}`);
  if (small.subarray(0, 2).toString() !== 'MZ' || big.subarray(0, 2).toString() !== 'MZ') throw new Error('both parts are Windows programs or libraries');
  const packed = zlib.zstdCompressSync(big, {
    params: { [zlib.constants.ZSTD_c_compressionLevel]: level, [zlib.constants.ZSTD_c_windowLog]: 26, [zlib.constants.ZSTD_c_checksumFlag]: 0 },
    pledgedSrcSize: big.length,
  });
  const sha256 = (bytes) => crypto.createHash('sha256').update(bytes).digest('hex');
  const json = Buffer.from(JSON.stringify({ version, size: big.length, sha256: sha256(big), packed: packed.length, packed_sha256: sha256(packed) }));
  const length = Buffer.alloc(4);
  length.writeUInt32LE(json.length);
  return Buffer.concat([small, Buffer.from(stamp), packed, json, length, MARK]);
}

/** `out` made of the two files, with the big part's source stamp; answers a line that says so. */
function joinFiles(small, big, out, { version, level }) {
  const { stamps } = readExeStamp(big);
  if (stamps.length !== 1) throw new Error(`${big} holds ${stamps.length} source stamps, not one: is it HumanityOS built as a library?`);
  const joined = join({ small: fs.readFileSync(small), big: fs.readFileSync(big), version, stamp: stamps[0].text, level });
  fs.mkdirSync(path.dirname(path.resolve(out)), { recursive: true });
  fs.writeFileSync(out, joined);
  // check-delivery.js and check-fresh-exe.js trust an exe that holds one stamp, and no other.
  const held = readExeStamp(out).stamps;
  if (held.length !== 1 || held[0].text !== stamps[0].text) {
    throw new Error(`${out} holds ${held.length} source stamps, not the big part's one: does the small program hold one of its own?`);
  }
  const mb = (n) => (n / 1e6).toFixed(1);
  return `${out}: HumanityOS ${version}, ${mb(joined.length)} MB (the small program ${mb(fs.statSync(small).size)}, the big part ${mb(fs.statSync(big).size)} before packing)`;
}

module.exports = { join, joinFiles, MARK };

if (require.main === module) {
  const args = process.argv.slice(2);
  const at = args.indexOf('--version');
  const version = at >= 0 ? args.splice(at, 2)[1] : /^version = "(.*)"/m.exec(fs.readFileSync(path.join(__dirname, '..', 'Cargo.toml'), 'utf8'))[1];
  const [small, big, out] = args;
  if (!out) {
    console.error('usage: node scripts/join-program.js <small program> <big part> <out> [--version 0.1600.0]');
    process.exit(2);
  }
  try {
    console.log(joinFiles(small, big, out, { version }));
  } catch (e) {
    console.error(`join-program: ${e.message}`);
    process.exit(1);
  }
}
