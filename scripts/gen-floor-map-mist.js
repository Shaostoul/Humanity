#!/usr/bin/env node
// Draws the mist under the town square's floor map (docs/design/ship-homes-and-logistics.md section 10.4) into
// data/ship/floor_map_mist.png: 512 dots a side, and its edges meet, so it repeats without a seam. Its red and its green are
// two mists, a wide one and a fine one; assets/shaders/pbr/87-floor-map.wgsl slides them over each other and gives them their
// colour. All of it is arithmetic in this file, so the picture is ours (CC0 with the rest of data/). Any other square
// picture that repeats can take its place.
//
// Usage: node scripts/gen-floor-map-mist.js
'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const FILE = path.join(__dirname, '..', 'data', 'ship', 'floor_map_mist.png');
const N = 512;

const hash = (x, y, s) => {
  let h = Math.imul(x, 374761393) + Math.imul(y, 668265263) + Math.imul(s, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const ease = (t) => t * t * t * (t * (t * 6 - 15) + 10);
const mix = (a, b, t) => a + (b - a) * t;
const wrap = (v, n) => ((v % n) + n) % n;
// Noise on a grid of `cells` that closes on itself.
function noise(u, v, cells, s) {
  const [x, y] = [u * cells, v * cells];
  const [xi, yi] = [Math.floor(x), Math.floor(y)];
  const [a, b] = [ease(x - xi), ease(y - yi)];
  const at = (i, j) => hash(wrap(xi + i, cells), wrap(yi + j, cells), s);
  return mix(mix(at(0, 0), at(1, 0), a), mix(at(0, 1), at(1, 1), a), b);
}
function fbm(u, v, cells, octaves, s) {
  let [sum, amp, all] = [0, 1, 0];
  for (let i = 0; i < octaves; i++) {
    sum += amp * noise(u, v, cells << i, s + i * 31);
    all += amp;
    amp *= 0.55;
  }
  return sum / all;
}
// Bent by another noise, so that it draws out into wisps instead of blobs.
function mist(u, v, cells, s) {
  const du = fbm(u, v, cells, 4, s + 500) - 0.5;
  const dv = fbm(u, v, cells, 4, s + 900) - 0.5;
  return fbm(u + du * 0.35, v + dv * 0.35, cells, 6, s);
}

// Rows of red, green and blue, one filter byte (none) before each.
const raw = Buffer.alloc(N * (N * 3 + 1));
for (const [channel, cells, seed] of [[0, 6, 7], [1, 4, 207]]) {
  const d = new Float32Array(N * N);
  let [low, high] = [9, -9];
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const v = mist(x / N, y / N, cells, seed);
    d[y * N + x] = v;
    [low, high] = [Math.min(low, v), Math.max(high, v)];
  }
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    raw[y * (N * 3 + 1) + 1 + x * 3 + channel] = Math.round((d[y * N + x] - low) / (high - low) * 255);
  }
}

const table = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc = (b) => { let c = 0xffffffff; for (const v of b) c = table[(c ^ v) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type), data]);
  const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
  size.writeUInt32BE(data.length);
  sum.writeUInt32BE(crc(body));
  return Buffer.concat([size, body, sum]);
};
const head = Buffer.alloc(13);
head.writeUInt32BE(N, 0);
head.writeUInt32BE(N, 4);
head.set([8, 2, 0, 0, 0], 8);
fs.writeFileSync(FILE, require('./lib/png.js').shrink(Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))])));
console.log(`floor_map_mist.png: ${(fs.statSync(FILE).size / 1024).toFixed(0)} KB`);
