#!/usr/bin/env node
// The suit's sealed helmet with its black mirror visor (docs/design/bodies-from-bones.md, "The helmet"): binds
// scripts/lib/helmet-shape.js to MakeHuman's base mesh (CC0, the mesh both bodies share), paints it and writes
//   assets/models/characters/helmet/suit_helmet.bin, .dds, SOURCE.md   the garment and its picture
//   data/characters/helmets.ron                                                  its row
// The picture's left half is its colour; its right half says how each place shines (red: how much of it has NO coat, green:
// how rough the coat is, blue: how much it throws back head on), which the finish "helmet" reads
// (data/materials/surface_finishes.ron, `pictured`). The visor is a black that throws two fifths of all light back: nobody can see in,
// and the head under it is not drawn.
//
//   node scripts/gen-helmet.js            write them (needs the MakeHuman sources)
//   node scripts/gen-helmet.js --check    fail when a file differs from what this makes
'use strict';

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const body = require('./gen-makehuman-body.js');
const texture = require('./lib/garment-texture.js');
const suit = require('./lib/suit-shape.js');
const H = require('./lib/helmet-shape.js');
const { sub, add, mul, dot, len, norm, cross } = suit;

const ROOT = path.join(__dirname, '..');
const ID = 'suit_helmet';
const DIR = 'assets/models/characters/helmet';
const RON = 'data/characters/helmets.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 1024;
// MakeHuman's own three pairs of base vertices that its hats are scaled by (x, y, z).
const SCALE = [[5399, 11998], [791, 881], [962, 5320]];
/** The base vertices the shell hangs on: over both ears, the crown. */
const HEAD = [5399, 11998, 881];
const at = (rel) => path.join(ROOT, rel);
const sha256 = (b) => crypto.createHash('sha256').update(b).digest('hex');

// ── Where each piece lies in the picture (v from, v to) ─────────────
const STRIP = { shell: [0, 0.70], ring: [0.745, 0.79], joint: [0.805, 0.86], cowl: [0.875, 0.94], hub: [0.955, 0.995] };
const VISOR_AT = [0.5, 0.7225];
/** The shell's strip: its first 30 mm from the visor's edge take a quarter of it. */
const NEAR = 0.03, NEAR_V = 0.16;
const shellV = (off, whole) => (off <= NEAR ? (off / NEAR) * NEAR_V : NEAR_V + ((off - NEAR) / (whole - NEAR)) * (STRIP.shell[1] - NEAR_V));

/** A point's shares of base vertices, all together one. */
const blend = (parts) => { const m = new Map(); for (const [shares, k] of parts) for (const [v, x] of shares) m.set(v, (m.get(v) || 0) + x * k); return [...m]; };

function make() {
  const src = suit.source(), { X, shared } = src;
  const neck = src.hems.find((h) => h.id === 'neck').at;
  const nearest = (p) => X.reduce((b, q, i) => (['torso', 'neck'].includes(src.region(i)) && len(sub(q, p)) < b[0] ? [len(sub(q, p)), i] : b), [9, 0])[1];
  const third = (l) => l.map((v) => [v, 1 / l.length]);
  const onHead = third(HEAD), onNeck = third([nearest([0, 1.355, 0.085]), nearest([0.1, 1.378, 0.025]), nearest([-0.1, 1.378, 0.025])]);
  const headJoint = shared.jointIndex.get('head');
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
  const strip = (name, v) => STRIP[name][0] + (STRIP[name][1] - STRIP[name][0]) * v;

  // The shell, the visor in it: round the edge of the visor, from its middle to the back of the head.
  const { lines, middle, back } = H.shell();
  const rows = lines[0].map((_, r) => lines.map((l) => ({ ...l[r], b: point(l[r].p, onHead, headJoint) })));
  const seal = rows.findIndex((r) => r[0].off >= -0.0006);
  const visor = sew(rows.slice(0, seal + 1).map((r) => r.map((x) => x.b)), () => VISOR_AT, 'visor', true);
  const m = draw(point(middle, onHead, headJoint), VISOR_AT);
  for (let k = 0; k < H.ROUND; k++) faces.push({ part: 'visor', t: [m, visor[0][k], visor[0][k + 1]] });
  const outer = rows.slice(seal);
  const whole = sew(outer.map((r) => r.map((x) => x.b)), (r, k, n) => [k / n, shellV(Math.max(outer[r][k % n].off, 0), outer[r][k % n].whole)], 'shell', true);
  const end = point(back, onHead, headJoint);
  for (let k = 0; k < H.ROUND; k++) faces.push({ part: 'shell', t: [whole.at(-1)[k + 1], whole.at(-1)[k], draw(end, [(k + 0.5) / H.ROUND, STRIP.shell[1]])] });
  // The hinges.
  for (const side of [1, -1]) {
    const h = H.hub(side), middleOf = point(h.at(-1)[0].p, onHead, headJoint);
    const d = sew(h.slice(0, -1).map((r) => r.map((x) => point(x.p, onHead, headJoint))), (r, k, n) => [k / n, strip('hub', r / (h.length - 1))], 'hub');
    for (let k = 0; k < h[0].length; k++) faces.push({ part: 'hub', t: [d.at(-1)[k], d.at(-1)[k + 1], draw(middleOf, [(k + 0.5) / h[0].length, STRIP.hub[1]])] });
  }
  // The ring, and the joint from it up into the shell.
  sew(H.RING_OUTLINE.map((o) => H.ringRow(o).map((x) => point(x.p, onNeck, 'ring'))), (r, k, n) => [k / n, strip('ring', r / (H.RING_OUTLINE.length - 1))], 'ring');
  sew(H.JOINT_OUTLINE.map((o) => H.ringRow(o).map((x) => { const t = H.smooth((o[1] - 0.009) / 0.03); return point(x.p, blend([[onNeck, 1 - t], [onHead, t]])); })), (r, k, n) => [k / n, strip('joint', r / (H.JOINT_OUTLINE.length - 1))], 'joint');
  // The cowl: what of the body lies at a distance from the neck's foot, straight out from it, then up to the ring.
  const tris = src.faces.map((f) => f.map((c) => c[0])).filter((f) => f.every((v) => ['neck', 'torso'].includes(src.region(v)))).flatMap((f) => f.slice(2).map((_, i) => [f[0], f[i + 1], f[i + 2]]));
  const lies = (t, far) => {
    const { p } = H.ringAt(t), o = norm([p[0], 0, p[2] - neck[2]]), side = [o[2], 0, -o[0]];
    let best = null;
    for (const tri of tris) {
      const d = tri.map((v) => dot(sub(X[v], neck), side)), cut = [];
      for (let i = 0; i < 3; i++) { const j = (i + 1) % 3; if (d[i] < 0 !== d[j] < 0) { const k = d[i] / (d[i] - d[j]); cut.push([[tri[i], 1 - k], [tri[j], k]]); } }
      if (cut.length !== 2) continue;
      const [a, b] = cut.map((c) => c.reduce((s, [v, x]) => add(s, mul(X[v], x)), [0, 0, 0])), [ra, rb] = [a, b].map((q) => len(sub(q, neck)));
      if ((ra - far) * (rb - far) > 0 || dot(sub(a, neck), o) < 0 || a[1] > neck[1] + 0.03) continue;
      const k = (far - ra) / (rb - ra || 1), p2 = add(mul(a, 1 - k), mul(b, k));
      if (best && best.p[1] <= p2[1]) continue;
      const n = norm(cross(sub(X[tri[1]], X[tri[0]]), sub(X[tri[2]], X[tri[0]])));
      best = { p: p2, n, shares: blend([[cut[0], 1 - k], [cut[1], k]]) };
    }
    if (!best) throw new Error(`the cowl finds no body ${far} m from the neck at ${t}`);
    return best;
  };
  const low = [[0.110, 0.0020], [0.108, 0.0036], [0.098, 0.0050]].map(([far, lift]) => H.turns.map((t) => { const l = lies(t, far); return { p: add(l.p, mul(l.n, lift)), shares: l.shares }; }));
  const high = H.ringRow([-0.002, -0.0075]);
  const rise = [0.3, 0.6, 0.85, 1].map((k) => H.turns.map((_, i) => { const a = low[2][i]; return { p: add(add(mul(a.p, 1 - k), mul(high[i].p, k)), [0, 0.004 * Math.sin(k * Math.PI), 0]), shares: blend([[a.shares, 1 - k], [onNeck, k]]) }; }));
  const cowl = [...low, ...rise];
  sew(cowl.map((r) => r.map((x) => point(x.p, x.shares))), (r, k, n) => [k / n, strip('cowl', r / (cowl.length - 1))], 'cowl');

  // (The eyeballs belong to no cover region.)
  const hidden = X.map((p, i) => i).filter((i) => { const r = src.region(i); return r === undefined ? len(sub(X[i], H.MIDDLE)) < 0.16 : r === 'head' || r === 'scalp' || (r === 'neck' && len(sub(X[i], neck)) < 0.092 + Math.max(0, X[i][1] - neck[1])); });
  return { src, points, drawn, faces, hidden, ringShares: onNeck, headJoint };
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

/** What the picture shows at a place of it; `whole` is how far the shell runs from the visor's edge to the back there. */
function paint(u, v, whole) {
  const spread = noise(u * 9, v * 9) * 0.5 + noise(u * 37, v * 37) * 0.3 + noise(u * 150, v * 150) * 0.2 - 0.5;
  const worn = (m, k) => ({ ...tone(m, 1 + 0.10 * spread), rough: H.clamp(m.rough * (1 + k * spread), 0.03, 1) });
  const inside = ([a, b], pad = 0.004) => v >= a - pad && v <= b + pad;
  if (inside(STRIP.shell, 0.002)) {
    const long = whole(u), off = v <= NEAR_V ? (v / NEAR_V) * NEAR : NEAR + ((v - NEAR_V) / (STRIP.shell[1] - NEAR_V)) * (long - NEAR), left = long - off;
    let m = worn(PAINT.shell, 0.8);
    m = mix(m, worn(PAINT.dark, 0.5), H.smooth((0.0172 - off) / 0.0004));
    m = mix(m, worn(PAINT.line, 0.5), near(off - 0.0186, 0.0011, 0.0003));
    // Eight small screws in the frame; the lip where hands touch it is worn a little lighter.
    const turn = ((u * 8 + 0.5) % 1 - 0.5) / 8 * 0.74, screw = Math.hypot(turn, off - 0.0105);
    m = mix(m, PAINT.gap, near(screw, 0.0021, 0.0003));
    m = mix(m, PAINT.metal, near(screw, 0.0015, 0.0003));
    m = tone(m, 1 + 1.6 * near(off - 0.0040, 0.0003, 0.0005) * H.clamp(noise(u * 210, 3) * 2 - 0.7));
    m = mix(m, PAINT.gap, H.smooth((0.0028 - off) / 0.0003));
    // A joint of the shell's two halves, and the pad of dark at the back with its thin line.
    m = mix(m, PAINT.gap, 0.85 * near(off - 0.082, 0.0004, 0.0004));
    m = mix(m, worn(PAINT.dark, 0.5), H.smooth((0.036 - left) / 0.0006));
    return mix(m, worn(PAINT.line, 0.5), near(left - 0.0385, 0.0009, 0.0004));
  }
  if (inside(STRIP.ring)) {
    const t = (v - STRIP.ring[0]) / (STRIP.ring[1] - STRIP.ring[0]);
    let m = worn(PAINT.metal, 0.7);
    m = mix(m, PAINT.gap, near(t - 0.5, 0.045, 0.02));
    // A thin orange mark in front, where the two halves of the lock meet, and at the back.
    const front = Math.min(Math.abs(u - 0.5), u, 1 - u);
    return mix(m, PAINT.line, near(front, 0.006, 0.0008) * near(t - 0.72, 0.09, 0.02));
  }
  if (inside(STRIP.joint)) return worn(PAINT.cloth, 0.3);
  if (inside(STRIP.cowl)) {
    // A fine weave, and a stitched hem at its foot.
    const t = (v - STRIP.cowl[0]) / (STRIP.cowl[1] - STRIP.cowl[0]);
    const weave = 0.85 + 0.15 * Math.sin(u * SIZE * 1.1) * Math.sin(v * SIZE * 1.1);
    const stitch = near(t - 0.24, 0.02, 0.01) * near(((u * 180) % 1) - 0.5, 0.28, 0.08);
    return tone(worn(PAINT.cloth, 0.3), weave * (1 + 1.8 * stitch));
  }
  if (inside(STRIP.hub, 0.02) && v > STRIP.cowl[1] + 0.005) {
    const t = (v - STRIP.hub[0]) / (STRIP.hub[1] - STRIP.hub[0]) * 9;
    let m = worn(PAINT.dark, 0.5);
    m = mix(m, PAINT.line, near(t - 4.6, 0.25, 0.1));
    return mix(m, worn(PAINT.metal, 0.5), H.smooth((t - 5.8) / 0.2));
  }
  return PAINT.visor;
}

function picture(faces, drawn) {
  const { lines } = H.shell(), longs = lines.map((l) => l[0].whole);
  const whole = (u) => { const x = (((u % 1) + 1) % 1) * longs.length, k = Math.floor(x) % longs.length; return longs[k] + (longs[(k + 1) % longs.length] - longs[k]) * (x - Math.floor(x)); };
  const colour = new Uint8Array(SIZE * SIZE * 4), coat = new Uint8Array(SIZE * SIZE * 4), byte = (x) => texture.toSrgb(H.clamp(x));
  for (let y = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++) {
    const m = paint((x + 0.5) / SIZE, (y + 0.5) / SIZE, whole), i = (y * SIZE + x) * 4;
    colour.set([...m.c.map(byte), 255], i);
    coat.set([byte(1 - m.coat), byte(m.rough), byte(m.back), 255], i);
  }
  return { colour, coat };
}

/** The picture's mean colour over what is drawn of it, by area: what somebody wears until the picture is there. */
function meanColour({ points, drawn, faces }, colour) {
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
function bin({ src: { X, shared }, points, drawn, faces, hidden, ringShares, headJoint }) {
  const jointsOf = (shares) => {
    const m = new Map();
    for (const [v, w] of shares) for (const [j, x] of shared.perVertex.get(v)) m.set(j, (m.get(j) || 0) + x * w);
    return body.unorm16([...m].filter(([, w]) => w > 0).sort((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, 4));
  };
  const b = new body.Bin(), indices = faces.flatMap((f) => f.t);
  b.tag('HOSMHG01');
  for (const n of [points.length, drawn.length, indices.length, hidden.length]) b.u32(n);
  SCALE.forEach(([p, q], k) => { b.u32(p); b.u32(q); b.f32s([Math.abs(X[p][k] - X[q][k])]); });
  // Up to three base vertices bind a point; what hangs on more is a span, at the end.
  for (const { shares, d } of points) { const s = shares.length > 3 ? [] : shares; for (const k of [0, 1, 2]) b.u32(s[k] ? s[k][0] : 0); b.f32s([0, 1, 2].map((k) => (s[k] ? s[k][1] : 0))); b.f32s(d); }
  b.f32s(points.flatMap((x) => x.p));
  const stiff = { ring: jointsOf(ringShares), head: body.unorm16([[headJoint, 1]]) };
  for (const x of points) {
    const { joints, weights } = x.stiff === undefined ? jointsOf(x.shares) : x.stiff === 'ring' ? stiff.ring : stiff.head, s = Buffer.alloc(12);
    for (let k = 0; k < 4; k++) { s[k] = joints[k]; s.writeUInt16LE(weights[k], 4 + k * 2); }
    b.parts.push(s);
  }
  for (const [v, uv] of drawn) { b.u32(v); b.f32s(uv); }
  for (const i of [...indices, ...hidden]) b.u32(i);
  b.u32(indices.length);
  const spans = points.map((x, i) => [i, x]).filter(([, x]) => x.shares.length > 3);
  b.u32(spans.length);
  for (const [i, x] of spans) { b.u32(i); b.f32s(x.d); b.u32(x.shares.length); for (const [v, s] of x.shares) { b.u32(v); b.f32s([s]); } }
  return b.bytes();
}

const ron = (colour, luma) => `// GENERATED by scripts/gen-helmet.js: never edit by hand, change the converter and run it again
// (docs/design/bodies-from-bones.md, "The helmet"). Helmets of our own, each a garment like those of garments.ron.
(
    garments: [
        (
            id: "${ID}", kind: Hat, file: "${DIR}/${ID}.bin",
            texture: "${DIR}/${ID}.dds", texture_px: ${SIZE}, art_px: ${SIZE}, normal_map: false, luma: ${luma.toFixed(3)},
            colour: (${colour.map((x) => x.toFixed(3)).join(', ')}), roughness: 0.5, alpha: false, two_sided: false,
            covers: ["head", "scalp", "neck"], tags: ["suit"],
        ),
    ],
)
`;
const note = (files, made) => `# The suit's helmet

GENERATED by \`scripts/gen-helmet.js\` (\`scripts/lib/helmet-shape.js\`). Our own shape and paint, bound to MakeHuman's base mesh (CC0).
${made.points} bound points, ${made.drawn} vertices, ${made.triangles} triangles; picture ${SIZE} (colour ${made.psnr.colour} dB, coat ${made.psnr.normal} dB).

${files.map(([r, b]) => `- \`${r}\` \`${sha256(b)}\``).join('\n')}
`;

function makeAll() {
  const helmet = make(), { colour, coat } = picture(helmet.faces, helmet.drawn);
  const { dds, psnr } = texture.encodeHalves(colour, coat, SIZE, false), mean = meanColour(helmet, colour);
  const files = [[`${DIR}/${ID}.bin`, bin(helmet)], [`${DIR}/${ID}.dds`, dds], [RON, Buffer.from(ron(mean, 0.2126 * mean[0] + 0.7152 * mean[1] + 0.0722 * mean[2]))]];
  const made = { points: helmet.points.length, drawn: helmet.drawn.length, triangles: helmet.faces.length, hidden: helmet.hidden.length, psnr };
  files.push([NOTE, Buffer.from(note(files, made))]);
  return { files, made };
}

const committed = (rel) => { if (!fs.existsSync(at(rel))) return null; const b = fs.readFileSync(at(rel)); return /\.(ron|md)$/.test(rel) ? Buffer.from(b.toString().replace(/\r\n/g, '\n')) : b; };

function main() {
  const check = process.argv.includes('--check');
  if (check && !fs.existsSync(body.DEFAULT_SRC)) {
    const want = [...(committed(NOTE) || '').toString().matchAll(/^- `([^`]+)` `([0-9a-f]{64})`$/gm)];
    const bad = want.filter(([, r, h]) => { const b = committed(r); return !b || sha256(b) !== h; });
    for (const [, r] of bad) console.error(`${r} is not the file ${NOTE} records`);
    if (bad.length || !want.length) process.exit(1);
    console.log(`the MakeHuman sources are not on this machine: checked ${want.length} files against SOURCE.md's hashes only`);
    return;
  }
  const { files, made } = makeAll();
  if (check) {
    const bad = files.filter(([r, b]) => { const have = committed(r); return !have || !have.equals(b); });
    for (const [r] of bad) console.error(`${r} differs from what scripts/gen-helmet.js makes`);
    if (bad.length) process.exit(1);
    console.log(`the helmet matches its converter (${files.length} files)`);
    return;
  }
  for (const [r, b] of files) { fs.mkdirSync(path.dirname(at(r)), { recursive: true }); fs.writeFileSync(at(r), b); }
  console.log(`wrote ${files.map(([r, b]) => `${r} (${(b.length / 1024).toFixed(0)} KB)`).join(', ')}\n${JSON.stringify(made)}`);
}

if (require.main === module) main();
module.exports = { ID, DIR, RON, NOTE, make, picture, SIZE };
