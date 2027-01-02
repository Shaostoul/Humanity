#!/usr/bin/env node
// A summer dress to the knee (docs/design/bodies-from-bones.md, "A summer dress"): the lab coat's cut (scripts/lib/coat-shape.js) with short
// sleeves, a round neckline and a waist, its skirt wide and lined; small flowers of our own are painted over it. Writes
//   assets/models/characters/dresses/summer_dress.bin, .dds, SOURCE.md   the garment and its picture
//   data/characters/dresses.ron                                          its row
//
//   node scripts/gen-dress.js            write them (needs the MakeHuman sources)
//   node scripts/gen-dress.js --check    fail when a file differs from what this makes
'use strict';

const texture = require('./lib/garment-texture.js');
const suit = require('./lib/suit-shape.js');
const P = require('./lib/pack-shape.js');
const C = require('./lib/coat-shape.js');
const G = require('./lib/shell-garment.js');
const { near, tone, mix, noise } = G;
const { lerp } = P;
const { sub, add, mul, dot, len, norm, cross } = suit;

const DIR = 'assets/models/characters/dresses';
const RON = 'data/characters/dresses.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 1024;
const ID = 'summer_dress';
const COVERS = ['torso', 'upper_arms'];
/** The cut: to the knee, close on the chest and drawn in at the waist, sleeves to the middle of the upper arm, a round neck turned in, wide below. */
const CUT = {
  hem: 0.505, rows: 22, ease: { trunk: 0.009, sleeve: 0.011 }, collar: [[0.000, 0.0046], [0.0012, 0.0054], [0.0008, 0.0042], [-0.006, 0.0030], [-0.014, 0.0030]],
  flutes: 0.017, folds: 0.0024, narrows: 1.06, band: 0, sleeve: 0.50, neckline: [0.088, 0.44], draws_in: 0.42, widens: 0.024, lining: 15,
};

// ── Where each piece lies in the picture: u from, u to, v from, v to ─
// (Room above the sleeve: its top goes some centimetres up over the shoulder.)
const PLACE = { body: [0.03, 0.97, 0.004, 0.756], sleeve: [0.03, 0.60, 0.816, 0.988], collar: [0.66, 0.97, 0.816, 0.850] };
const uvOf = (name, u, v) => { const [a, b, c, d] = PLACE[name]; return [lerp(a, b, u), lerp(c, d, v)]; };
const HIGH = 1.462, ARM = 0.185, CUFF = 0.131;

function make() {
  const src = suit.source(), coat = C.make(src, CUT), { points, drawn, faces, point, draw } = G.sewing(src.X);
  const bound = coat.points.map((q) => point(q.p, [...q.w]));
  C.lay(src, coat, { bound, draw, faces }, uvOf, { high: HIGH, arm: ARM });
  const inner = new Set(coat.tris.flatMap((x) => x.t));
  const hidden = [...new Set(coat.points.flatMap((q, v) => (inner.has(v) && q.w.size === 1 ? [[...q.w.keys()][0]] : [])))].filter((v) => COVERS.includes(src.region(v))).sort((a, b) => a - b);
  // (The lining, which lies on the same places of the picture as the skirt over it.)
  const lining = new Set(coat.lining.flat().map((v) => bound[v]));
  return { src, points, drawn, faces, hidden, lining };
}

// ── The picture ─────────────────────────────────────────────────────
const COTTON = { c: [0.016, 0.088, 0.104], coat: 0.02, rough: 0.86, back: 0.05 }, PETAL = { ...COTTON, c: [0.680, 0.610, 0.470] }, HEART = { ...COTTON, c: [0.700, 0.300, 0.035] }, LEAF = { ...COTTON, c: [0.085, 0.235, 0.120] };
/** How far apart the flowers stand at the least, a leaf from them, and how large a flower is, metres. */
const APART = 0.0265, LEAVES = 0.0165, FLOWER = 0.0092;
const chance = (i, n) => { const s = Math.sin(i * 12.9898 + n * 78.233) * 43758.5453; return s - Math.floor(s); };

/** Where on the cloth each place of the picture lies, and which way it faces there: six numbers a pixel, none where nothing lies. */
function places({ points, drawn, faces }) {
  const map = new Float32Array(SIZE * SIZE * 6), known = new Uint8Array(SIZE * SIZE);
  for (const { t } of faces) {
    const p = t.map((k) => points[drawn[k][0]].p), q = t.map((k) => [drawn[k][1][0] * SIZE - 0.5, drawn[k][1][1] * SIZE - 0.5]), n = norm(cross(sub(p[1], p[0]), sub(p[2], p[0])));
    const area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
    if (Math.abs(area) < 1e-9) continue;
    const from = (k) => Math.max(0, Math.ceil(Math.min(...q.map((x) => x[k])) - 1)), to = (k) => Math.min(SIZE - 1, Math.floor(Math.max(...q.map((x) => x[k])) + 1));
    for (let y = from(1); y <= to(1); y++) for (let x = from(0); x <= to(0); x++) {
      const i = y * SIZE + x, b = ((x - q[0][0]) * (q[2][1] - q[0][1]) - (y - q[0][1]) * (q[2][0] - q[0][0])) / area, c = ((q[1][0] - q[0][0]) * (y - q[0][1]) - (q[1][1] - q[0][1]) * (x - q[0][0])) / area;
      // (The lining lies on the same places of the picture as the skirt, which comes first.)
      if (known[i] || b < -0.001 || c < -0.001 || b + c > 1.001) continue;
      known[i] = 1;
      for (let k = 0; k < 3; k++) { map[i * 6 + k] = p[0][k] * (1 - b - c) + p[1][k] * b + p[2][k] * c; map[i * 6 + 3 + k] = n[k]; }
    }
  }
  // (A little past every edge, as its neighbour there.)
  for (let pass = 0; pass < 8; pass++) {
    const was = known.slice();
    for (let y = 1; y < SIZE - 1; y++) for (let x = 1; x < SIZE - 1; x++) { const i = y * SIZE + x; if (was[i]) continue; const o = [i - 1, i + 1, i - SIZE, i + SIZE].find((k) => was[k]); if (o !== undefined) { known[i] = 1; map.copyWithin(i * 6, o * 6, o * 6 + 6); } }
  }
  return { map, known };
}

/** Flowers and leaves strewn over the cloth itself, by how far apart they are on it: so none is drawn out or cut at a seam, on a shoulder or a hem. */
function strewn({ points, drawn, faces, lining }) {
  const outer = faces.filter((f) => f.part !== 'collar' && !f.t.some((k) => lining.has(drawn[k][0]))).map(({ t }) => t.map((k) => points[drawn[k][0]].p)), all = [0];
  for (const [a, b, c] of outer) all.push(all.at(-1) + len(cross(sub(b, a), sub(c, a))) / 2);
  const cells = new Map(), cell = (p) => p.map((x) => Math.floor(x / APART)), list = [];
  const beside = (p) => { const [i, j, k] = cell(p), l = []; for (let d = 0; d < 27; d++) l.push(...(cells.get(`${i + d % 3 - 1},${j + Math.floor(d / 3) % 3 - 1},${k + Math.floor(d / 9) - 1}`) || [])); return l; };
  const strew = (kind, tries, apart, size) => {
    for (let i = 0; i < tries; i++) {
      const want = chance(i, kind) * all.at(-1); let lo = 0, hi = outer.length - 1;
      while (lo < hi) { const m = (lo + hi + 1) >> 1; if (all[m] <= want) lo = m; else hi = m - 1; }
      const [a, b, c] = outer[lo], r = Math.sqrt(chance(i, kind + 1)), e = chance(i, kind + 2), p = [0, 1, 2].map((k) => a[k] * (1 - r) + b[k] * r * (1 - e) + c[k] * r * e), n = norm(cross(sub(b, a), sub(c, a)));
      if (beside(p).some((o) => len(sub(o.p, p)) < apart)) continue;
      const side = norm(cross(Math.abs(n[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0], n)), turn = chance(i, kind + 3) * 2 * Math.PI, up = cross(n, side);
      const it = { kind, p, n, x: add(mul(side, Math.cos(turn)), mul(up, Math.sin(turn))), y: add(mul(up, Math.cos(turn)), mul(side, -Math.sin(turn))), size: size * (0.80 + 0.35 * chance(i, kind + 4)) }, k = cell(p).join();
      list.push(it); cells.set(k, [...(cells.get(k) || []), it]);
    }
  };
  strew(0, 30000, APART, FLOWER); strew(10, 12000, LEAVES, 0.0062);
  return beside;
}

function painter(part) {
  const { map, known } = places(part), beside = strewn(part), sewn = (d) => 1 - 0.35 * near(d, 0.0006, 0.0012);
  const [, , c, d] = PLACE.sleeve;
  return (u, v) => {
    const i = Math.min(SIZE - 1, Math.floor(v * SIZE)) * SIZE + Math.min(SIZE - 1, Math.floor(u * SIZE));
    let m = tone(COTTON, 1 + 0.10 * (noise(u * 900, v * 260) - 0.5) + 0.10 * (noise(u * 260, v * 900) - 0.5));
    if (!known[i]) return m;
    if (u > PLACE.collar[0] - 0.02 && v > PLACE.collar[2] - 0.011) return tone(m, 0.88);
    const p = [0, 1, 2].map((k) => map[i * 6 + k]), n = [3, 4, 5].map((k) => map[i * 6 + k]);
    for (const o of beside(p)) {
      if (dot(o.n, n) < 0.2) continue;
      const way = sub(p, o.p), x = dot(way, o.x), y = dot(way, o.y), far = Math.hypot(x, y);
      if (Math.abs(dot(way, o.n)) > 0.008 || far > 0.016) continue;
      if (o.kind) { m = mix(m, LEAF, near(Math.hypot(x / o.size, y / (o.size * 0.4)), 0.8, 0.35)); continue; }
      const edge = o.size * (0.56 + 0.44 * Math.abs(Math.cos(Math.atan2(y, x) * 2.5)) ** 0.6);
      m = mix(mix(m, tone(PETAL, 0.80 + 0.25 * far / o.size), near(far, edge - 0.0006, 0.0012)), HEART, near(far, o.size * 0.24, 0.0010));
    }
    // The seams: round the waist, above the hem, above the sleeves' ends.
    const sleeve = v > PLACE.body[3] + 0.006;
    return tone(m, sleeve ? sewn(((v - c) / (d - c)) * ARM - CUFF + 0.012) : sewn(p[1] - C.WAIST) * sewn(p[1] - CUT.hem - 0.016));
  };
}

// ── The files ───────────────────────────────────────────────────────
const ron = (row) => `// GENERATED by scripts/gen-dress.js: never edit by hand, change the converter and run it again
// (docs/design/bodies-from-bones.md, "A summer dress"). Each a garment like those of garments.ron; trousers go under it.
(
    garments: [
${row}    ],
)
`;
const note = (files, m) => `# A summer dress

GENERATED by \`scripts/gen-dress.js\` (\`scripts/lib/coat-shape.js\`). Our own cut and paint, over MakeHuman's base mesh (CC0).
- ${ID}: ${m.points} bound points, ${m.drawn} vertices, ${m.triangles} triangles; picture ${SIZE} (colour ${m.psnr.colour} dB, coat ${m.psnr.normal} dB).

${files.map(([r, b]) => `- \`${r}\` \`${G.sha256(b)}\``).join('\n')}
`;
function makeAll() {
  const part = make(), { colour, coat } = G.picture(painter(part), SIZE), { dds, psnr } = texture.encodeHalves(colour, coat, SIZE, false);
  const files = [[`${DIR}/${ID}.bin`, G.bin(part)], [`${DIR}/${ID}.dds`, dds], [RON, Buffer.from(ron(G.row({ id: ID, kind: 'Clothes', dir: DIR, size: SIZE, colour: G.meanColour(part, colour, SIZE), covers: COVERS, tags: ['over_trousers'] })))]];
  const made = { id: ID, points: part.points.length, drawn: part.drawn.length, triangles: part.faces.length, psnr };
  files.push([NOTE, Buffer.from(note(files, made))]);
  return { files, made: [made] };
}

if (require.main === module) G.main('scripts/gen-dress.js', "the summer dress's files", NOTE, makeAll);
module.exports = { DIR, RON, NOTE, ID, SIZE, CUT, make, painter };
