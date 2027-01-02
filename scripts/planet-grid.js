#!/usr/bin/env node
// The planets' grids (data/planets/earth_heightmap.bin and the four *_albedo.bin), packed without loss.
// 131 MB of raw numbers fit in 57 MB this way; a zip of the raw files is 97 MB (measured 2027-01-01). The
// app unpacks them as it loads them (crates/humanity-terrain/src/packed_grid.rs: keep the two in step).
//
//   node scripts/planet-grid.js pack data/planets/earth_heightmap.bin      (in place, and read back)
//   node scripts/planet-grid.js unpack <packed.bin> <raw.bin>
//
// A raw grid is "HOSHGT1" (heights, u16) or "HOSALB1" (colours, three bytes), both little-endian; the
// format of each stands at the top of planet_heightmap.rs and planet_albedo.rs. The app reads a raw file
// too: packing only makes it smaller.
//
// Packed, "HOSPAK1":
//   bytes 0..7   magic b"HOSPAK1"
//   then         the raw grid's own header, as it is: 23 bytes of a HOSHGT1, 15 of a HOSALB1
//   then         one zlib stream with what is left of every number once its neighbours have foretold it
//
// Foretold: the number to the left and the one above, whichever is nearer to what the slope says (the
// "median" way of JPEG-LS). The first row knows only its left, the first column only what is above. What is
// left over is a small number up or down, written 0, -1, 1, -2, 2 as 0, 1, 2, 3, 4.
//   Heights: the low byte of each, all of them in the grid's order, then the high byte of each.
//   Colours: red less green, green, blue less green (each wraps at 256), one whole colour after another.
// Seen red: scripts/tests/planet-grid.test.js.
'use strict';

const fs = require('fs');
const zlib = require('zlib');

const PACKED = 'HOSPAK1';
/** Each kind of raw grid: how long its header is. */
const HEADER = { HOSHGT1: 23, HOSALB1: 15 };

/** What the neighbours say number `i` of a grid `w` wide will be. */
function foretold(v, w, x, y, i) {
  const left = x ? v[i - 1] : y ? v[i - w] : 0;
  const above = y ? v[i - w] : left;
  const corner = x && y ? v[i - w - 1] : above;
  const lo = left < above ? left : above;
  const hi = left < above ? above : left;
  return corner >= hi ? lo : corner <= lo ? hi : left + above - corner;
}

/** The raw grid's parts: its kind, size, header and numbers. */
function parts(raw, file) {
  const kind = raw.toString('latin1', 0, 7);
  const head = HEADER[kind];
  if (!head) throw new Error(`${file}: neither a HOSHGT1 nor a HOSALB1 grid`);
  const w = raw.readUInt32LE(7);
  const h = raw.readUInt32LE(11);
  const body = raw.subarray(head);
  const each = kind === 'HOSHGT1' ? 2 : 3;
  if (body.length !== w * h * each) throw new Error(`${file}: ${body.length} bytes of numbers, ${w}x${h} needs ${w * h * each}`);
  return { kind, head, w, h, n: w * h, body };
}

/** A raw grid, packed. */
function pack(raw, file = 'the grid') {
  const { kind, head, w, h, n, body } = parts(raw, file);
  let left;
  if (kind === 'HOSHGT1') {
    const v = new Uint16Array(n);
    for (let i = 0; i < n; i++) v[i] = body.readUInt16LE(2 * i);
    left = Buffer.alloc(2 * n);
    for (let y = 0, i = 0; y < h; y++) {
      for (let x = 0; x < w; x++, i++) {
        const d = ((v[i] - foretold(v, w, x, y, i)) << 16) >> 16;
        const z = ((d << 1) ^ (d >> 15)) & 0xffff;
        left[i] = z & 0xff;
        left[n + i] = z >> 8;
      }
    }
  } else {
    left = Buffer.alloc(3 * n);
    const less = [(i) => body[3 * i] - body[3 * i + 1], (i) => body[3 * i + 1], (i) => body[3 * i + 2] - body[3 * i + 1]];
    for (let c = 0; c < 3; c++) {
      const v = new Uint8Array(n);
      for (let i = 0; i < n; i++) v[i] = less[c](i);
      for (let y = 0, i = 0; y < h; y++) {
        for (let x = 0; x < w; x++, i++) {
          const d = ((v[i] - foretold(v, w, x, y, i)) << 24) >> 24;
          left[c * n + i] = (d << 1) ^ (d >> 7);
        }
      }
    }
  }
  // The same numbers, written the three ways zlib knows that could win here; the smallest is kept.
  const ways = [zlib.constants.Z_DEFAULT_STRATEGY, zlib.constants.Z_FILTERED, zlib.constants.Z_HUFFMAN_ONLY];
  const streams = ways.map((strategy) => zlib.deflateSync(left, { level: 9, memLevel: 9, strategy }));
  const smallest = streams.sort((a, b) => a.length - b.length)[0];
  return Buffer.concat([Buffer.from(PACKED, 'latin1'), raw.subarray(0, head), smallest]);
}

/** The raw grid out of a file's bytes; one that is not packed comes back as it is. */
function unpack(bytes, file = 'the grid') {
  if (bytes.toString('latin1', 0, 7) !== PACKED) return bytes;
  const kind = bytes.toString('latin1', 7, 14);
  const head = HEADER[kind];
  if (!head) throw new Error(`${file}: packs neither a HOSHGT1 nor a HOSALB1 grid`);
  const header = bytes.subarray(7, 7 + head);
  const w = header.readUInt32LE(7);
  const h = header.readUInt32LE(11);
  const n = w * h;
  const left = zlib.inflateSync(bytes.subarray(7 + head));
  const body = Buffer.alloc(left.length);
  if (kind === 'HOSHGT1') {
    if (left.length !== 2 * n) throw new Error(`${file}: ${left.length} bytes unpacked, ${w}x${h} needs ${2 * n}`);
    const v = new Uint16Array(n);
    for (let y = 0, i = 0; y < h; y++) {
      for (let x = 0; x < w; x++, i++) {
        const z = left[i] | (left[n + i] << 8);
        v[i] = foretold(v, w, x, y, i) + ((z >> 1) ^ -(z & 1));
        body.writeUInt16LE(v[i], 2 * i);
      }
    }
  } else {
    if (left.length !== 3 * n) throw new Error(`${file}: ${left.length} bytes unpacked, ${w}x${h} needs ${3 * n}`);
    const colours = [0, 1, 2].map((c) => {
      const v = new Uint8Array(n);
      for (let y = 0, i = 0; y < h; y++) {
        for (let x = 0; x < w; x++, i++) {
          const z = left[c * n + i];
          v[i] = foretold(v, w, x, y, i) + ((z >> 1) ^ -(z & 1));
        }
      }
      return v;
    });
    for (let i = 0; i < n; i++) {
      body[3 * i] = colours[0][i] + colours[1][i];
      body[3 * i + 1] = colours[1][i];
      body[3 * i + 2] = colours[2][i] + colours[1][i];
    }
  }
  return Buffer.concat([header, body]);
}

/** The raw grid a file holds, packed or not. */
const read = (file) => unpack(fs.readFileSync(file), file);

/** Writes a raw grid as the packed file the app ships. */
function write(file, raw) {
  const packed = pack(raw, file);
  if (!unpack(packed, file).equals(raw)) throw new Error(`${file}: the packed grid does not read back the same`);
  fs.writeFileSync(file, packed);
  return packed.length;
}

module.exports = { pack, unpack, read, write };

if (require.main === module) {
  const [verb, file, out] = process.argv.slice(2);
  if (verb === 'pack' && file) {
    const before = fs.statSync(file).size;
    console.log(`${file}: ${(before / 1e6).toFixed(1)} -> ${(write(file, read(file)) / 1e6).toFixed(1)} MB`);
  } else if (verb === 'unpack' && file && out) {
    fs.writeFileSync(out, read(file));
  } else {
    console.error('usage: node scripts/planet-grid.js pack <grid.bin> | unpack <packed.bin> <raw.bin>');
    process.exit(2);
  }
}
