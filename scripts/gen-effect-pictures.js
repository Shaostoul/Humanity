#!/usr/bin/env node
// Draws the pictures the effects' particles wear (docs/design/visual-effects.md, block 2) into
// data/effects/pictures/<name>.png. All of it is arithmetic in this file, so the pictures are ours
// (CC0 with the rest of data/). A person can put any PNG of their own in that folder instead: a row
// of square pages, played in order over a particle's life, white where the effect's own colour
// should show and see-through where there is nothing.
//
// Usage: node scripts/gen-effect-pictures.js [name...]     (all of them without a name)
'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const OUT = path.join(__dirname, '..', 'data', 'effects', 'pictures');
const N = 256;

// ---- noise: value noise on a hashed grid, smoothed, in three dimensions (the third is time) ----
const hash = (x, y, z) => {
  let h = Math.imul(x, 374761393) + Math.imul(y, 668265263) + Math.imul(z, 2147483647 ^ 0x5bd1e995);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const ease = (t) => t * t * t * (t * (t * 6 - 15) + 10);
const mix = (a, b, t) => a + (b - a) * t;
function noise(x, y, z) {
  const [xi, yi, zi] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  const [u, v, w] = [ease(x - xi), ease(y - yi), ease(z - zi)];
  const at = (a, b, c) => hash(xi + a, yi + b, zi + c);
  const plane = (c) => mix(mix(at(0, 0, c), at(1, 0, c), u), mix(at(0, 1, c), at(1, 1, c), u), v);
  return mix(plane(0), plane(1), w);
}
function fbm(x, y, z, octaves) {
  let [sum, amp, all] = [0, 1, 0];
  for (let i = 0; i < octaves; i++) {
    sum += amp * noise(x + i * 17.3, y - i * 9.1, z);
    all += amp;
    amp *= 0.5;
    x *= 2.03;
    y *= 2.03;
    z *= 1.7;
  }
  return sum / all;
}
const clamp = (v) => Math.min(1, Math.max(0, v));
const step = (a, b, v) => { const t = clamp((v - a) / (b - a)); return t * t * (3 - 2 * t); };

// ---- the pictures: (x, y) from -1 to 1 with y up, t from 0 at the first page to 1 at the last ----
// Each answers [red, green, blue, how solid].
const white = (a, light = 1) => [light, light, light, a];
const PICTURES = {
  // A puff of smoke that thins into wisps: uneven, never with holes punched in it, or a few of them read as
  // rings. Lit from above, so a column of them has a shape. It is gone well before the picture's edge: one that
  // drifts off alone would show the edge as a flat side.
  puff: { pages: 8, at: (x, y, t) => {
    const r = Math.hypot(x, y);
    const wobble = fbm(x * 1.6 + 5, y * 1.6, 1 + t * 1.2, 4) - 0.5;
    const body = 1 - step(0.05 - 0.2 * t, 0.86 - 0.06 * t, r + wobble * 0.7);
    const holes = fbm(x * 2.6 + 40, y * 2.6 + 9, 3 + t * 1.6, 5);
    const a = body * mix(1, step(0.2, 0.75, holes), 0.35 + 0.5 * t) * (1 - step(0.55, 0.98, r));
    return white(clamp(a * 1.25), 0.72 + 0.28 * clamp(0.5 + 0.5 * y + (holes - 0.5)));
  } },
  // A lick of flame: wide below, torn above, white hot in the middle and red at its edge.
  flame: { pages: 8, at: (x, y, t) => {
    const up = (y + 1) / 2;
    const lean = (fbm(up * 2.2, 3, t * 2.4 + 2, 3) - 0.5) * 1.1 * up;
    const width = (0.62 * Math.pow(1 - up, 0.55) + 0.05) * step(-0.02, 0.2, up) * (1 - 0.35 * t);
    const tear = fbm(x * 2.6 + 11, y * 2.0 - t * 5.5, 7 + t * 2, 4) - 0.5;
    const d = 1 - Math.abs(x - lean) / Math.max(width, 0.02) + tear * (0.6 + 1.5 * up + 0.8 * t);
    const heat = clamp(d) * (1 - step(0.8, 1, up)) * step(0, 0.1, up);
    const a = step(0.02, 0.45, heat);
    return [1, mix(0.32, 1, step(0.15, 0.75, heat)), mix(0.05, 0.9, step(0.45, 1, heat)), a * (1 - 0.35 * t)];
  } },
  // A wide, even glow with no edge.
  glow: { pages: 1, at: (x, y) => { const r = Math.hypot(x, y); return white(Math.pow(clamp(1 - r), 2.2)); } },
  // A hot grain with a little glow round it.
  spark: { pages: 1, at: (x, y) => {
    const r = Math.hypot(x, y);
    return white(clamp(step(0.34, 0.16, r) + 0.35 * Math.pow(clamp(1 - r), 3)));
  } },
  // A four-pointed glint.
  star: { pages: 1, at: (x, y) => {
    const arm = (a, b) => Math.exp(-Math.abs(a) * 26) * Math.pow(clamp(1 - Math.abs(b)), 2.2);
    const r = Math.hypot(x, y);
    return white(clamp(arm(x, y) + arm(y, x) + Math.exp(-r * r * 60) + 0.12 * Math.pow(clamp(1 - r), 3)));
  } },
  // A thin ring, softer inside than out.
  ring: { pages: 1, at: (x, y) => { const r = Math.hypot(x, y); return white(step(0.6, 0.9, r) * (1 - step(0.92, 0.99, r))); } },
  // A bubble: a bright rim, a clear middle and the light it catches at the top.
  bubble: { pages: 1, at: (x, y) => {
    const r = Math.hypot(x, y);
    const rim = Math.pow(clamp(r / 0.9), 6) * (1 - step(0.88, 0.95, r));
    const glint = Math.exp(-(Math.pow(x + 0.34, 2) + Math.pow(y - 0.42, 2)) * 60);
    return white(clamp(0.8 * rim + 0.95 * glint + 0.07 * (1 - step(0.86, 0.93, r))));
  } },
  // A six-armed flake with side branches, thinner toward its tips.
  flake: { pages: 1, at: (x, y) => {
    const r = Math.hypot(x, y);
    const sixth = Math.PI / 3;
    let a = Math.atan2(y, x) % sixth;
    if (a < 0) a += sixth;
    a = Math.abs(a - sixth / 2);
    const [px, py] = [r * Math.cos(a), r * Math.sin(a)];
    const line = (d, w) => 1 - step(w * 0.55, w, d);
    let v = line(py, 0.05) * (1 - step(0.86, 0.94, px));
    for (const [at, len] of [[0.3, 0.2], [0.52, 0.24], [0.72, 0.15]]) {
      const [bx, by] = [px - at, py];
      const along = bx * 0.5 + by * 0.866;
      if (along > 0 && along < len) v = Math.max(v, line(Math.abs(bx * 0.866 - by * 0.5), 0.04));
    }
    return white(clamp(Math.max(v, 1 - step(0.07, 0.12, r)) + 0.08 * clamp(1 - r)));
  } },
  // A leaf with its middle rib, turning over as it falls: narrow, wide, narrow.
  leaf: { pages: 8, at: (x, y, t) => {
    const over = 0.25 + 0.75 * Math.abs(Math.cos(t * Math.PI * 2));
    const u = x / over;
    const along = y * 1.14;
    const half = 0.42 * Math.sqrt(clamp(1 - along * along)) * (1 - 0.45 * along);
    const inside = 1 - step(0.92, 1, Math.abs(u) / Math.max(half, 1e-3));
    const rib = 1 - step(0.012, 0.035, Math.abs(u));
    const veins = 0.5 + 0.5 * Math.cos((along * 9 - Math.abs(u) * 7) * 2.2);
    const stem = Math.abs(u) < 0.022 && y < -0.8 ? 1 : 0;
    return white(clamp((Math.abs(along) < 1 ? inside : 0) + stem), 0.7 + 0.2 * veins + 0.25 * rib);
  } },
  // A long drop, for streaks: solid along its middle and nothing at its ends.
  streak: { pages: 1, at: (x, y) => white(Math.exp(-x * x * 14) * step(0, 0.5, 1 - Math.abs(y))) },
  // A square chip with a lit edge: masonry, splinters, a pixel world's dust.
  shard: { pages: 1, at: (x, y) => {
    const d = Math.max(Math.abs(x + 0.18 * y), Math.abs(y - 0.12 * x), Math.abs(x - y) * 0.78);
    return white(1 - step(0.6, 0.64, d), 0.65 + 0.35 * step(-0.4, 0.6, y - x));
  } },
};

// ---- a PNG by hand: colour with alpha, eight bits, no filter but the one that packs best ----
function crc(buf) {
  let c = ~0;
  for (const b of buf) { c ^= b; for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1)); }
  return ~c >>> 0;
}
function chunk(type, data) {
  const body = Buffer.concat([Buffer.from(type), data]);
  const out = Buffer.alloc(body.length + 8);
  out.writeUInt32BE(data.length, 0);
  body.copy(out, 4);
  out.writeUInt32BE(crc(body), body.length + 4);
  return out;
}
function png(w, h, rgba) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 4 + 1)] = 1; // each byte less the one four before it
    for (let x = 0; x < w * 4; x++) raw[y * (w * 4 + 1) + 1 + x] = (rgba[y * w * 4 + x] - (x >= 4 ? rgba[y * w * 4 + x - 4] : 0)) & 255;
  }
  const head = Buffer.alloc(13);
  head.writeUInt32BE(w, 0);
  head.writeUInt32BE(h, 4);
  head.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

const names = process.argv.slice(2);
for (const name of names) if (!PICTURES[name]) { console.error(`no picture called ${name}: ${Object.keys(PICTURES).join(', ')}`); process.exit(1); }
fs.mkdirSync(OUT, { recursive: true });
for (const [name, { pages, at }] of Object.entries(PICTURES)) {
  if (names.length && !names.includes(name)) continue;
  const w = N * pages;
  const rgba = Buffer.alloc(w * N * 4);
  for (let p = 0; p < pages; p++) {
    const t = pages > 1 ? p / (pages - 1) : 0;
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
      const [cx, cy] = [(x + 0.5) / N * 2 - 1, 1 - (y + 0.5) / N * 2];
      // Nothing reaches the page's border, or the next page would show as a line beside it.
      const edge = 1 - step(0.93, 0.995, Math.max(Math.abs(cx), Math.abs(cy)));
      const [r, g, b, a] = at(cx, cy, t);
      rgba.set([r, g, b, a * edge].map((v) => Math.round(clamp(v) * 255)), (y * w + p * N + x) * 4);
    }
  }
  const file = path.join(OUT, `${name}.png`);
  fs.writeFileSync(file, png(w, N, rgba));
  console.log(`${name}: ${pages} page${pages > 1 ? 's' : ''}, ${(fs.statSync(file).size / 1024).toFixed(0)} KB`);
}
