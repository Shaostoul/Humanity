// Where the better figures' own files lie on this computer, and how they are read: arrays out of an .npz, and a .blend unpacked. They are
// read as numbers and text, never run. scripts/body/README.md says which files these are and where they come from.
'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const SRC = process.env.HUMANITY_BODY_SRC || 'E:\\HumanityOS\\body-src\\2026-12-31';
const REPO = path.join(__dirname, '..', '..');
/** The arrays called `want` in an .npz (a zip of .npy files): { name: { shape, a } }. */
function npz(file, want) {
  const fd = fs.openSync(file, 'r'), size = fs.fstatSync(fd).size;
  const rd = (at, n) => {
    const b = Buffer.alloc(Math.min(n, size - at));
    fs.readSync(fd, b, 0, b.length, at);
    return b;
  };
  const tail = rd(Math.max(0, size - 70000), 70000), e = tail.lastIndexOf(Buffer.from([0x50, 0x4b, 5, 6]));
  const n = tail.readUInt16LE(e + 10), c = rd(tail.readUInt32LE(e + 16), tail.readUInt32LE(e + 12)), out = {};
  for (let i = 0, p = 0; i < n; i++) {
    const m = c.readUInt16LE(p + 10),
      csize = c.readUInt32LE(p + 20),
      nl = c.readUInt16LE(p + 28),
      xl = c.readUInt16LE(p + 30),
      cl = c.readUInt16LE(p + 32),
      at = c.readUInt32LE(p + 42);
    const name = c.toString('latin1', p + 46, p + 46 + nl).replace('.npy', '');
    p += 46 + nl + xl + cl;
    if (!want.includes(name)) continue;
    const h = rd(at, 30), d = at + 30 + h.readUInt16LE(26) + h.readUInt16LE(28);
    let b = rd(d, csize);
    if (m === 8) b = zlib.inflateRawSync(b);
    const two = b[6] !== 1,
      hl = two ? b.readUInt32LE(8) : b.readUInt16LE(8),
      o = (two ? 12 : 10) + hl,
      t = b.toString('latin1', two ? 12 : 10, o);
    const type = /'descr': '([^']*)'/.exec(t)[1],
      shape = /'shape': \(([^)]*)\)/.exec(t)[1].split(',').map((x) => x.trim()).filter(Boolean).map(Number);
    const count = shape.reduce((a, x) => a * x, 1), raw = Uint8Array.from(b.subarray(o)).buffer;
    out[name] = {
      shape,
      a: type === '<f4' ? new Float32Array(raw, 0, count) : type === '<i4' ? new Int32Array(raw, 0, count) : new BigInt64Array(raw, 0, count) };
  }
  fs.closeSync(fd);
  return out;
}
/** A .blend's bytes, unpacked: many zstd frames and, at the end, a seek table (a frame count, then each frame's packed and unpacked size). */
function unpacked(file) {
  const raw = fs.readFileSync(file);
  if (raw.toString('latin1', 0, 7) === 'BLENDER') return raw;
  const n = raw.readUInt32LE(raw.length - 9), row = raw[raw.length - 5] & 0x80 ? 12 : 8, table = raw.length - 9 - n * row, parts = [];
  let at = 0;
  for (let i = 0; i < n; i++) {
    const packed = raw.readUInt32LE(table + i * row);
    parts.push(zlib.zstdDecompressSync(raw.subarray(at, at + packed)));
    at += packed;
  }
  return Buffer.concat(parts);
}
const MHR = path.join(SRC, 'mhr', 'lod1.npz');
const BLEND = path.join(SRC, 'blender', 'human_base_meshes_bundle.blend');
module.exports = { npz, unpacked, SRC, MHR, BLEND, REPO };
