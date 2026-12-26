'use strict';
/**
 * A stored piece of moving water (`data/water/pieces/*.water`), as scripts/bake-water.js writes it and
 * `src/renderer/moving_water/pieces.rs` reads it. Little-endian:
 *   "HWP2", then as 32-bit numbers: how many bits (whole), the recipe's mark (whole), how long it lasts, the size and the speed of
 *   the water that made it, and how long until the next part of the same stream (0: it stands alone).
 *   Then each bit as 14 half-precision numbers: start, life, from x y z, speed x y z, push x y z, the radius of its water as a
 *   ball, how far its neighbours are, and its lag (a jet: how much later than the stretch's middle it left the nozzle, seconds
 *   times the jet's speed, so metres).
 * The bits are in an order drawn by chance, whole flights together: the first tenth of them is the whole splash, coarser.
 */
const fs = require('fs');
const path = require('path');

const HEAD = 28, BIT = 28;
/** No bit is drawn as a larger ball, metres. Where a heap of water moves as one, a single bit stands for all of it: up to a quarter of a
 *  litre, which would be a ball of 8 cm. Water in the air is never that. */
const MOST_BALL_M = 0.012;

/** The nearest half-precision number, as its 16 bits (IEEE 754 binary16). */
function half(v) {
  const f = new Float32Array([v]), b = new Uint32Array(f.buffer)[0], sign = (b >>> 16) & 0x8000, e = ((b >>> 23) & 255) - 112;
  let m = b & 0x7fffff;
  if (e >= 31) return sign | 0x7bff;
  if (e <= 0) {
    if (e < -10) return sign;
    m |= 0x800000;
    const by = 14 - e, q = m >>> by;
    return sign | (q + ((m >>> (by - 1)) & 1));
  }
  return (sign | (e << 10) | (m >>> 13)) + ((m >>> 12) & 1);
}

function whole(h) {
  const s = h & 0x8000 ? -1 : 1, e = (h >>> 10) & 31, m = h & 1023;
  return e === 0 ? s * m * 2 ** -24 : s * (1 + m / 1024) * 2 ** (e - 15);
}

/** A number that changes when anything in the recipe does (FNV-1a). */
function recipe(p) {
  let h = 0x811c9dc5;
  for (const c of JSON.stringify(p)) { h ^= c.charCodeAt(0); h = Math.imul(h, 0x01000193); }
  return h >>> 0;
}

const files = (dir, p) => (p.parts ? Array.from({ length: p.parts }, (_, n) => `${p.name}_${n + 1}`) : [p.name]).map((n) => path.join(dir, n + '.water'));

function write(file, bits, { recipe, size, speed, every }) {
  const out = Buffer.alloc(HEAD + bits.length * BIT);
  out.write('HWP2', 0, 'ascii');
  out.writeUInt32LE(bits.length, 4);
  out.writeUInt32LE(recipe, 8);
  out.writeFloatLE(bits.reduce((m, b) => Math.max(m, b.start + b.life), 0), 12);
  out.writeFloatLE(size, 16); out.writeFloatLE(speed, 20); out.writeFloatLE(every, 24);
  bits.forEach((b, i) => {
    const r = Math.min(Math.cbrt((3 * b.water) / (4 * Math.PI)), MOST_BALL_M);
    [b.start, b.life, ...b.from, ...b.speed, ...b.push, r, b.near, b.lag].forEach((v, k) => out.writeUInt16LE(half(v), HEAD + i * BIT + 2 * k));
  });
  fs.writeFileSync(file, out);
  return out.length;
}

function read(file) {
  const b = fs.readFileSync(file);
  if (b.toString('ascii', 0, 4) !== 'HWP2') throw new Error(`${file} is not a piece of water`);
  const count = b.readUInt32LE(4), bits = [];
  for (let i = 0; i < count; i++) {
    const v = Array.from({ length: 14 }, (_, k) => whole(b.readUInt16LE(HEAD + i * BIT + 2 * k)));
    bits.push({ start: v[0], life: v[1], from: v.slice(2, 5), speed: v.slice(5, 8), push: v.slice(8, 11), water: (4 / 3) * Math.PI * v[11] ** 3, near: v[12], lag: v[13] });
  }
  return { count, recipe: b.readUInt32LE(8), lasts: b.readFloatLE(12), size: b.readFloatLE(16), speed: b.readFloatLE(20), every: b.readFloatLE(24), bits };
}

module.exports = { write, read, recipe, files, half, whole };
