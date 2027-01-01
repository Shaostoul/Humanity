// What the hard parts of the sealed suit share (docs/design/bodies-from-bones.md, "The helmet", "Gloves and boots"): points bound
// to MakeHuman's base mesh and sewn into bands, the paint they have in common, their picture's two halves, and the file a garment is.
// Used by scripts/gen-helmet.js and scripts/gen-gloves-boots.js; lengths in metres, on the raw base mesh.
'use strict';

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const body = require('../gen-makehuman-body.js');
const texture = require('./garment-texture.js');
const H = require('./helmet-shape.js');
const { sub, add, mul, dot, len, norm, cross } = require('./suit-shape.js');

const ROOT = path.join(__dirname, '..', '..');
// MakeHuman's own three pairs of base vertices that its clothes are scaled by (x, y, z).
const SCALE = [[5399, 11998], [791, 881], [962, 5320]];
const at = (rel) => path.join(ROOT, rel);
const sha256 = (b) => crypto.createHash('sha256').update(b).digest('hex');

/** A point's shares of base vertices, all together one. */
const blend = (parts) => { const m = new Map(); for (const [shares, k] of parts) for (const [v, x] of shares) m.set(v, (m.get(v) || 0) + x * k); return [...m]; };

/** The joints and weights a point has that hangs on these shares. */
function jointsOf(shared, shares) {
  const m = new Map();
  for (const [v, w] of shares) for (const [j, x] of shared.perVertex.get(v)) m.set(j, (m.get(j) || 0) + x * w);
  return body.unorm16([...m].filter(([, w]) => w > 0).sort((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, 4));
}

/** Points, what is drawn of them, and faces, sewn row by row. A point's `stiff` is the joints it hangs on, where not its shares' own. */
function sewing(X) {
  const points = [], drawn = [], faces = [];
  const point = (p, shares, stiff) => { points.push({ p, shares, stiff, d: sub(p, shares.reduce((s, [v, x]) => add(s, mul(X[v], x)), [0, 0, 0])) }); return points.length - 1; };
  const draw = (b, uv) => { drawn.push([b, uv]); return drawn.length - 1; };
  /** Rows of points, each a closed ring of the same number, sewn into bands; `uv(row, k)` with k up to and with the number. */
  const sew = (rows, uv, part, turned) => {
    const n = rows[0].length;
    const d = rows.map((row, r) => Array.from({ length: n + 1 }, (_, k) => draw(row[k % n], uv(r, k, n))));
    for (let r = 1; r < rows.length; r++) for (let k = 0; k < n; k++) {
      const q = [d[r - 1][k], d[r - 1][k + 1], d[r][k + 1], d[r][k]];
      if (turned) q.reverse();
      faces.push({ part, t: [q[0], q[1], q[2]] }, { part, t: [q[0], q[2], q[3]] });
    }
    return d;
  };
  return { points, drawn, faces, point, draw, sew };
}

// ── The picture ─────────────────────────────────────────────────────
const noise = (() => { const h = (x, y) => { const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s); }; return (x, y) => { const [i, j] = [Math.floor(x), Math.floor(y)], [a, b] = [x - i, y - j].map(H.smooth); return (h(i, j) * (1 - a) + h(i + 1, j) * a) * (1 - b) + (h(i, j + 1) * (1 - a) + h(i + 1, j + 1) * a) * b; }; })();
const PAINT = {
  shell: { c: [0.78, 0.79, 0.80], coat: 1, rough: 0.10, back: 0.04 },
  dark: { c: [0.030, 0.032, 0.036], coat: 1, rough: 0.28, back: 0.04 },
  line: { c: [0.83, 0.27, 0.025], coat: 1, rough: 0.14, back: 0.04 },
  gap: { c: [0.012, 0.012, 0.013], coat: 0.4, rough: 0.6, back: 0.03 },
  metal: { c: [0.10, 0.10, 0.105], coat: 1, rough: 0.24, back: 0.52 },
  cloth: { c: [0.040, 0.042, 0.047], coat: 0.15, rough: 0.7, back: 0.04 },
  visor: { c: [0.0025, 0.0025, 0.003], coat: 1, rough: 0.03, back: 0.38 },
};
const mix = (a, b, k) => ({ c: a.c.map((x, i) => x + (b.c[i] - x) * k), coat: a.coat + (b.coat - a.coat) * k, rough: a.rough + (b.rough - a.rough) * k, back: a.back + (b.back - a.back) * k });
/** 1 within `half` of `x`, softened over `soft`. */
const near = (x, half, soft) => 1 - H.smooth((Math.abs(x) - half) / soft);
const tone = (m, k) => ({ ...m, c: m.c.map((x) => Math.max(x * k, 0)) });

/** The two halves of a picture from what `paint(u, v)` says of each place. */
function picture(paint, size) {
  const colour = new Uint8Array(size * size * 4), coat = new Uint8Array(size * size * 4), byte = (x) => texture.toSrgb(H.clamp(x));
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const m = paint((x + 0.5) / size, (y + 0.5) / size), i = (y * size + x) * 4;
    colour.set([...m.c.map(byte), 255], i);
    coat.set([byte(1 - m.coat), byte(m.rough), byte(m.back), 255], i);
  }
  return { colour, coat };
}

/** The picture's mean colour over what is drawn of it, by area: what somebody wears until the picture is there. */
function meanColour({ points, drawn, faces }, colour, SIZE) {
  const sum = [0, 0, 0]; let all = 0;
  for (const { t } of faces) {
    const [a, b, c] = t.map((k) => points[drawn[k][0]].p), area = len(cross(sub(b, a), sub(c, a)));
    const uv = [0, 1].map((k) => t.reduce((s, d) => s + drawn[d][1][k] / 3, 0));
    const i = (Math.min(Math.floor(uv[1] * SIZE), SIZE - 1) * SIZE + Math.min(Math.floor(uv[0] * SIZE), SIZE - 1)) * 4;
    for (let k = 0; k < 3; k++) sum[k] += area * texture.TO_LINEAR[colour[i + k]];
    all += area;
  }
  return sum.map((x) => x / all);
}

// ── The files ───────────────────────────────────────────────────────
function bin({ src: { X, shared }, points, drawn, faces, hidden, under }) {
  const b = new body.Bin(), indices = faces.flatMap((f) => f.t);
  b.tag('HOSMHG01');
  for (const n of [points.length, drawn.length, indices.length, hidden.length]) b.u32(n);
  SCALE.forEach(([p, q], k) => { b.u32(p); b.u32(q); b.f32s([Math.abs(X[p][k] - X[q][k])]); });
  // Up to three base vertices bind a point; what hangs on more is a span, at the end.
  for (const { shares, d } of points) { const s = shares.length > 3 ? [] : shares; for (const k of [0, 1, 2]) b.u32(s[k] ? s[k][0] : 0); b.f32s([0, 1, 2].map((k) => (s[k] ? s[k][1] : 0))); b.f32s(d); }
  b.f32s(points.flatMap((x) => x.p));
  for (const x of points) {
    const { joints, weights } = x.stiff || jointsOf(shared, x.shares), s = Buffer.alloc(12);
    for (let k = 0; k < 4; k++) { s[k] = joints[k]; s.writeUInt16LE(weights[k], 4 + k * 2); }
    b.parts.push(s);
  }
  for (const [v, uv] of drawn) { b.u32(v); b.f32s(uv); }
  for (const i of [...indices, ...hidden]) b.u32(i);
  b.u32(indices.length);
  const spans = points.map((x, i) => [i, x]).filter(([, x]) => x.shares.length > 3);
  b.u32(spans.length);
  for (const [i, x] of spans) { b.u32(i); b.f32s(x.d); b.u32(x.shares.length); for (const [v, s] of x.shares) { b.u32(v); b.f32s([s]); } }
  // Swimwear: where the skin under it ends.
  if (under) { b.u32(under.length); for (const [v, d] of under) { b.u32(v); b.f32s([d]); } }
  return b.bytes();
}


/** One garment's row. */
const row = ({ id, kind, dir, size, colour, covers, tags = ['suit'], both = false }) => `        (
            id: "${id}", kind: ${kind}, file: "${dir}/${id}.bin",
            texture: "${dir}/${id}.dds", texture_px: ${size}, art_px: ${size}, normal_map: false, luma: ${(0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]).toFixed(3)},
            colour: (${colour.map((x) => x.toFixed(3)).join(', ')}), roughness: 0.5, alpha: false, two_sided: ${both},
            covers: [${covers.map((c) => `"${c}"`).join(', ')}], tags: [${tags.map((t) => `"${t}"`).join(', ')}],
        ),
`;

const committed = (rel) => { if (!fs.existsSync(at(rel))) return null; const b = fs.readFileSync(at(rel)); return /\.(ron|md)$/.test(rel) ? Buffer.from(b.toString().replace(/\r\n/g, '\n')) : b; };


/** Writes what `makeAll` makes, or with --check says what differs from it. */
function main(script, what, noteAt, makeAll) {
  const check = process.argv.includes('--check');
  if (check && !fs.existsSync(body.DEFAULT_SRC)) {
    const want = [...(committed(noteAt) || '').toString().matchAll(/^- `([^`]+)` `([0-9a-f]{64})`$/gm)];
    const bad = want.filter(([, r, h]) => { const b = committed(r); return !b || sha256(b) !== h; });
    for (const [, r] of bad) console.error(`${r} is not the file ${noteAt} records`);
    if (bad.length || !want.length) process.exit(1);
    console.log(`the MakeHuman sources are not on this machine: checked ${want.length} files against SOURCE.md's hashes only`);
    return;
  }
  const { files, made } = makeAll();
  if (check) {
    const bad = files.filter(([r, b]) => { const have = committed(r); return !have || !have.equals(b); });
    for (const [r] of bad) console.error(`${r} differs from what ${script} makes`);
    if (bad.length) process.exit(1);
    console.log(`${what} match their converter (${files.length} files)`);
    return;
  }
  for (const [r, b] of files) { fs.mkdirSync(path.dirname(at(r)), { recursive: true }); fs.writeFileSync(at(r), b); }
  console.log(`wrote ${files.map(([r, b]) => `${r} (${(b.length / 1024).toFixed(0)} KB)`).join(', ')}\n${JSON.stringify(made)}`);
}

module.exports = { SCALE, sha256, blend, jointsOf, sewing, noise, PAINT, mix, near, tone, picture, meanColour, bin, row, main };
