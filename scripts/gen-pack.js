#!/usr/bin/env node
// A canvas backpack (docs/design/bodies-from-bones.md, "A backpack"): binds the shape of scripts/lib/pack-shape.js to MakeHuman's base
// mesh (CC0, the mesh both bodies share), paints it and writes
//   assets/models/characters/packs/backpack.bin, .dds, SOURCE.md   the garment and its picture
//   data/characters/packs.ron                                       its row
// A picture's left half is its colour, its right half how each place shines, which the finish "helmet" reads (scripts/gen-helmet.js).
//
//   node scripts/gen-pack.js            write them (needs the MakeHuman sources)
//   node scripts/gen-pack.js --check    fail when a file differs from what this makes
'use strict';

const body = require('./gen-makehuman-body.js');
const texture = require('./lib/garment-texture.js');
const suit = require('./lib/suit-shape.js');
const P = require('./lib/pack-shape.js');
const G = require('./lib/shell-garment.js');
const { noise, mix, near, tone } = G;
const { sub, add, mul, dot, len, norm, cross } = suit;
const { clamp, smooth, lerp } = P;

const DIR = 'assets/models/characters/packs';
const RON = 'data/characters/packs.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 1024;
const ID = 'backpack';
/** Places on the back whose nearest base vertices carry the sack, and the joints it goes with, all of it as one. */
const ON_THE_BACK = [[0.06, 1.30, -0.06], [-0.06, 1.30, -0.06], [0.06, 1.18, -0.035], [-0.06, 1.18, -0.035], [0, 1.24, -0.042]];
const GOES_WITH = [['spine01', 0.75], ['spine03', 0.25]];

// ── Where each piece lies in the picture: u from, u to, v from, v to ─
const PLACE = {
  sack: [0, 1, 0.004, 0.400], lid: [0, 1, 0.412, 0.592], pocket: [0.004, 0.496, 0.604, 0.800], strap: [0.508, 0.996, 0.604, 0.716],
  web: [0.508, 0.996, 0.728, 0.760], band: [0.508, 0.996, 0.772, 0.804], metal: [0.004, 0.496, 0.812, 0.850], loop: [0.508, 0.996, 0.816, 0.848],
};
const uvOf = (name) => { const [a, b, c, d] = PLACE[name]; return (u, v) => [lerp(a, b, u), lerp(c, d, v)]; };
const AROUND = 64, WALL = 26;

function make() {
  const src = suit.source(), { X, shared } = src, { points, drawn, faces, point, draw, sew } = G.sewing(X), torso = P.torso(src);
  const joint = (name) => shared.jointIndex.get(name), arms = new Set([...shared.jointIndex].filter(([name]) => /^(upper|lower)arm/.test(name)).map((x) => x[1])), stiffly = GOES_WITH.map(([j, w]) => [joint(j), w]);
  const back = ON_THE_BACK.map((p) => [P.nearest(torso, p, 1)[0][1].v, 1 / ON_THE_BACK.length]);
  const onSack = (p) => point(p, back, body.unorm16(stiffly));
  const shape = { straps: [], bands: [] };

  // The sack, closed below and above, and the lid over its top with a lip that turns in to it.
  const t = Array.from({ length: WALL + 1 }, (_, i) => 0.012 + 0.976 * i / WALL), n = AROUND;
  const ring = (rows, name, v) => { const at = uvOf(name); return sew(rows.map((r) => r.map(onSack)), (r, k, m) => at(k / m, v(r)), name); };
  const close = (d, tip, uv, up) => { const end = onSack(tip), last = d; for (let k = 0; k < n; k++) { const c = draw(end, uv((k + 0.5) / n)); faces.push({ part: 'end', t: up ? [last[k], last[k + 1], c] : [last[k + 1], last[k], c] }); } };
  const sack = ring(t.map((s) => Array.from({ length: n }, (_, k) => P.sack(k / n, s))), 'sack', (r) => t[r]), on = uvOf('sack');
  close(sack[0], P.sack(0, 0), (u) => on(u, 0), false);
  close(sack.at(-1), P.sack(0, 1), (u) => on(u, 1), true);
  const lid = uvOf('lid'), steps = [0, 0, 0.012, 0.03, 0.08, 0.16, 0.26, 0.37, 0.48, 0.59, 0.70, 0.80, 0.89, 0.96], off = [0.0008, 0.0045, 0.0062];
  const rows = steps.map((s, i) => Array.from({ length: n }, (_, k) => P.sack(k / n, lerp(P.lidEdge(k / n), 1, s), off[Math.min(i, 2)])));
  const top = ring(rows, 'lid', (r) => 0.02 + 0.98 * steps[r] + (r ? 0 : -0.02));
  close(top.at(-1), P.sack(0, 1, 0.0062), (u) => lid(u, 1), true);

  // The pocket: a pillow, closer rows where its flap ends.
  const us = Array.from({ length: 21 }, (_, i) => { const k = i / 10 - 1; return Math.sign(k) * (1 - (1 - Math.abs(k)) ** 1.5); });
  const vs = [-1, -0.97, -0.9, -0.78, -0.6, -0.38, -0.14, 0.08, 0.22, 0.285, 0.30, 0.315, 0.38, 0.52, 0.68, 0.82, 0.92, 0.975, 1], pad = uvOf('pocket');
  // (Its picture is laid out by the cloth's own length, up its walls too.)
  const run = (line) => { const far = [0]; for (let i = 1; i < line.length; i++) far.push(far[i - 1] + len(sub(line[i], line[i - 1]))); return far; };
  const wide = run(us.map((u) => P.pocket(u, 0))), high = run(vs.map((v) => P.pocket(0, v)));
  shape.pocket = [wide.at(-1), high.at(-1), high[vs.indexOf(0.30)]];
  const grid = vs.map((v, r) => us.map((u, k) => draw(onSack(P.pocket(u, v)), pad(wide[k] / wide.at(-1), high[r] / high.at(-1)))));
  for (let r = 1; r < grid.length; r++) for (let k = 1; k < us.length; k++) { const q = [grid[r - 1][k], grid[r - 1][k - 1], grid[r][k - 1], grid[r][k]]; faces.push({ part: 'pocket', t: [q[0], q[1], q[2]] }, { part: 'pocket', t: [q[0], q[2], q[3]] }); }

  // A strip along a line, its ends closed: the two leather bands, their buckles, the loop.
  const strip = (line, name, round, bind, power) => {
    const at = uvOf(name), far = [0];
    for (let i = 1; i < line.length; i++) far.push(far[i - 1] + len(sub(line[i].p, line[i - 1].p)));
    const d = sew(line.map((l, i) => P.section(l, round, power).map((p) => bind(p, i))), (r, k, m) => at(far[r] / far.at(-1), k / m), name);
    for (const [row, l, turned, i] of [[d[0], line[0], false, 0], [d.at(-1), line.at(-1), true, line.length - 1]]) {
      const tip = draw(bind(add(l.p, mul(l.out, l.thick / 2)), i), drawn[row[0]][1]);
      for (let k = 0; k < round; k++) faces.push({ part: 'end', t: turned ? [row[k], row[k + 1], tip] : [row[k + 1], row[k], tip] });
    }
    return far.at(-1);
  };
  const fixed = (p) => onSack(p);
  for (const x of [0.056, -0.056]) {
    const line = P.band(x, 1.318, 1.108).map((l) => ({ ...l, half: 0.0115, thick: 0.0026 }));
    shape.bands.push(strip(line, 'band', 10, fixed));
    // A buckle: a bent wire round the band, and the tongue across it.
    const c = line[Math.round(line.length * 0.52)], across = cross(c.along, c.out);
    const wire = Array.from({ length: 21 }, (_, i) => { const a = i / 20 * 2 * Math.PI, q = (v) => Math.sign(v) * Math.abs(v) ** 0.45; return add(add(add(c.p, mul(across, 0.0165 * q(Math.cos(a)))), mul(c.along, 0.0125 * q(Math.sin(a)))), mul(c.out, 0.0034)); });
    const bent = wire.map((p, i) => { const along = norm(sub(wire[i === 20 ? 1 : i + 1], wire[i === 0 ? 19 : i - 1])); return { p, along, out: c.out, half: 0.0013, thick: 0.0026 }; });
    strip(bent, 'metal', 6, fixed, 2);
    strip([-1, 1].map((s) => ({ p: add(add(c.p, mul(c.along, 0.0125 * s)), mul(c.out, 0.0042)), along: c.along, out: c.out, half: 0.0010, thick: 0.0018 })), 'metal', 6, fixed, 2);
  }
  const loop = Array.from({ length: 13 }, (_, i) => { const a = i / 12 * Math.PI; return [0.036 * Math.cos(a), 1.376 + 0.030 * Math.sin(a) ** 0.8, P.PANEL - 0.020]; });
  strip(loop.map((p, i) => { const along = norm(sub(loop[Math.min(i + 1, 12)], loop[Math.max(i - 1, 0)])); return { p, along, out: norm(cross(along, [0, 0, 1])), half: 0.0085, thick: 0.003 }; }), 'loop', 8, fixed);

  // The shoulder straps: each place of one goes with the skin under it as a whole, and at its two ends with the sack.
  for (const side of [1, -1]) {
    const line = P.strap(torso, side), last = line.length - 1;
    const hangs = line.map((l, i) => {
      const under = P.nearest(torso, add(l.p, mul(l.out, -P.CLEAR)), 10), w = under.map(([d]) => Math.exp(-((d / 0.03) ** 2)) + 1e-3), all = w.reduce((a, b) => a + b, 0);
      const k = Math.max(1 - smooth(i / 7), smooth((i - last + 12) / 12)), m = new Map();
      under.forEach(([, b], j) => m.set(b.v, (m.get(b.v) || 0) + w[j] / all * (1 - k)));
      back.forEach(([v, x]) => m.set(v, (m.get(v) || 0) + x * k));
      const shares = [...m].filter(([, x]) => x > 1e-4), joints = new Map();
      // (Never with an arm: it lies on the trunk, and the arm swings beside it.)
      for (const [v, x] of shares) for (const [j, y] of shared.perVertex.get(v)) if (!arms.has(j)) joints.set(j, (joints.get(j) || 0) + x * y * (1 - k));
      stiffly.forEach(([j, x]) => joints.set(j, (joints.get(j) || 0) + x * k));
      const four = [...joints].sort((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, 4), sum = four.reduce((s, x) => s + x[1], 0), total = shares.reduce((s, x) => s + x[1], 0);
      return { shares: shares.map(([v, x]) => [v, x / total]), stiff: body.unorm16(four.map(([j, x]) => [j, x / sum])) };
    });
    const bind = (from) => (p, i) => point(p, hangs[i + from].shares, hangs[i + from].stiff);
    const cut = line.findIndex((l) => l.thin >= 1);
    shape.straps.push(strip(line.slice(0, cut + 1), 'strap', 14, bind(0), 3));
    strip(line.slice(cut), 'web', 8, bind(cut));
    // (The slide the webbing runs through.)
    const c = line[cut + 1], i = cut + 1, hang = (p) => point(p, hangs[i].shares, hangs[i].stiff);
    strip([-0.011, 0.011].map((s) => ({ p: add(add(c.p, mul(c.along, s)), mul(c.out, -0.0014)), along: c.along, out: c.out, half: 0.0165, thick: 0.0062 })), 'metal', 8, hang);
  }
  return { src, points, drawn, faces, hidden: [], shape };
}

// ── The picture ─────────────────────────────────────────────────────
const CANVAS = { c: [0.073, 0.088, 0.046], coat: 0.06, rough: 0.86, back: 0.04 };
const THREAD = { c: [0.230, 0.205, 0.130], coat: 0.1, rough: 0.75, back: 0.04 };
const LEATHER = { c: [0.150, 0.066, 0.026], coat: 0.55, rough: 0.48, back: 0.04 };
const MESH = { c: [0.028, 0.030, 0.027], coat: 0.05, rough: 0.9, back: 0.035 };
const WEB = { c: [0.040, 0.046, 0.030], coat: 0.1, rough: 0.72, back: 0.04 };
const BRASS = { c: [0.300, 0.205, 0.085], coat: 1, rough: 0.30, back: 0.50 };

function painter({ shape }) {
  const cloudy = (x, y) => noise(x * 34, y * 34) * 0.5 + noise(x * 120, y * 120) * 0.3 + noise(x * 420, y * 420) * 0.2 - 0.5;
  // Canvas: thick and thin threads across each other, washed out a little where it is rubbed.
  const canvas = (x, y, worn = 0) => {
    const warp = Math.sin(x * 2 * Math.PI / 0.0021), weft = Math.sin(y * 2 * Math.PI / 0.0021), uneven = noise(x * 900, y * 40) + noise(x * 40, y * 900) - 1;
    const m = tone(CANVAS, 1 + 0.07 * warp * weft + 0.10 * uneven + 0.30 * cloudy(x, y));
    return mix(m, { ...CANVAS, c: [0.150, 0.165, 0.100] }, clamp(worn) * (0.45 + 0.4 * noise(x * 260, y * 260)));
  };
  const leather = (x, y, worn = 0) => {
    const grain = noise(x * 1500, y * 1500) * 0.5 + noise(x * 620, y * 620) * 0.5 - 0.5, m = tone(LEATHER, 1 + 0.30 * grain + 0.45 * cloudy(x + 3, y));
    return mix({ ...m, rough: clamp(LEATHER.rough + 0.25 * grain + 0.1 * cloudy(y, x)) }, { ...LEATHER, c: [0.300, 0.165, 0.080], rough: 0.6 }, clamp(worn) * 0.6);
  };
  // A seam: a dark line, and a row of stitches beside it. `off` metres from it, `along` it.
  const stitched = (m, off, along, side = 0.0035) => mix(tone(m, 1 - 0.55 * near(off, 0.0002, 0.0008)), THREAD, near(Math.abs(off) - side, 0.00035, 0.0003) * (Math.abs(along / 0.0042 - Math.floor(along / 0.0042) - 0.5) < 0.33 ? 1 : 0));
  const WIDE = 0.86, TALL = 0.66;
  const paint = {
    sack(u, v) {
      const a = u, x = u * WIDE, y = v * TALL, [ax, az] = P.AROUND(a), rim = smooth((Math.abs(ax) + Math.abs(az) - 1.72) / 0.2);
      // (Where the side that faces the back meets the sides, and round the bottom.)
      const corner = Math.min(Math.abs(u - 0.125), Math.abs(u - 0.875)) * WIDE, facing = u < 0.125 || u > 0.875, low = (v - 0.245) * TALL;
      if (facing) {
        // Netting over a soft pad in three parts, for air.
        const gap = Math.min(Math.abs(v - 0.42), Math.abs(v - 0.58)) * TALL, hole = Math.sin(x * 2 * Math.PI / 0.0042) * Math.sin((y + (Math.round(x / 0.0042) % 2) * 0.0021) * 2 * Math.PI / 0.0042);
        const m = tone(MESH, (1 + 0.5 * hole + 0.3 * cloudy(x, y)) * (1 - 0.5 * near(gap, 0.001, 0.005)));
        return stitched(mix(m, canvas(x, y), smooth((0.012 - corner) / 0.002)), corner - 0.012, y);
      }
      let m = canvas(x, y, 0.7 * rim * smooth((cloudy(x * 2, y * 2) + 0.25) / 0.3));
      // Leather round the bottom, scuffed where it is put down.
      if (low < 0) m = leather(x, y, smooth((cloudy(x * 3, y * 3) + 0.15) / 0.3) * smooth((0.17 - v) / 0.08) + 0.5 * rim);
      m = stitched(m, low, x);
      return stitched(m, corner, y);
    },
    lid(u, v) {
      const x = u * WIDE, y = v * 0.20, rim = smooth((v - 0.28) / 0.15) * smooth((0.75 - v) / 0.2);
      // Its edge is bound with a strip of leather.
      let m = v < 0.075 ? leather(x, y, 0.5 * smooth((cloudy(x * 4, y) + 0.1) / 0.3)) : canvas(x, y, 0.5 * rim);
      // A leather patch with two slots behind, to tie things to.
      const px = Math.abs(u - 0.5) * WIDE, py = (v - 0.43) * 0.20, patch = 0.026 - Math.max(px, Math.abs(py)) * 0.72 - Math.min(px, Math.abs(py)) * 0.55;
      if (patch > -0.002) { m = mix(m, leather(x + 9, y), smooth(patch / 0.0006)); m = tone(stitched(m, patch - 0.0042, px - py, 0.0006), 1 - 0.5 * near(patch, 0.0002, 0.0012)); m = mix(m, { ...LEATHER, c: [0.008, 0.005, 0.004] }, near(Math.abs(py) < 0.0075 ? px - 0.005 : 1, 0.0011, 0.0004)); }
      m = mix(tone(m, 1 - 0.4 * near(y - 0.015, 0.0002, 0.0009)), THREAD, near(y - 0.0118, 0.0004, 0.0003) * (Math.abs(x / 0.0042 - Math.floor(x / 0.0042) - 0.5) < 0.33 ? 1 : 0));
      return m;
    },
    pocket(u, v) {
      const [wide, high, at] = shape.pocket, x = (u - 0.5) * wide, y = (v - 0.5) * high, flap = v * high - at, rim = 0.034, edge = Math.min(wide / 2 - Math.abs(x), high / 2 - Math.abs(y)) - rim;
      let m = canvas(x + 2, y, 0.5 * smooth((0.030 - edge) / 0.012) * smooth((edge - 0.010) / 0.01));
      if (flap > 0) m = stitched(m, flap - 0.004, x, 0.0022); else m = tone(m, 1 - 0.55 * smooth((flap + 0.006) / 0.006));
      return tone(stitched(m, edge - 0.004, wide / 2 - Math.abs(x) < high / 2 - Math.abs(y) ? y : x), 1 - 0.35 * smooth((0.010 - edge - rim) / 0.010));
    },
    strap(u, v) {
      // (Once round: the outer face in the middle of its ends, its inner face in the middle.)
      const along = u * (shape.straps[0] || 0.4), y = (v < 0.5 ? v : v - 1) * 0.140, inner = Math.abs(v - 0.5) < 0.22;
      if (inner) { const hole = Math.sin(along * 2 * Math.PI / 0.0042) * Math.sin(y * 2 * Math.PI / 0.0042); return tone(MESH, 1 + 0.5 * hole + 0.3 * cloudy(along, y)); }
      const m = canvas(along + 5, y, 0.35 * smooth((Math.abs(y) - 0.018) / 0.01));
      return stitched(m, Math.abs(y) - 0.0235, along, 0.0030);
    },
    web(u, v) { const along = u * 0.25, rib = Math.sin(v * 2 * Math.PI * 9), step = Math.sin(along * 2 * Math.PI / 0.0016 + Math.sign(rib) * 1.2); return tone(WEB, 1 + 0.22 * rib + 0.15 * step); },
    loop(u, v) { return paint.web(u * 0.5, v); },
    band(u, v) {
      const along = u * (shape.bands[0] || 0.2), y = (v < 0.5 ? v : v - 1) * 0.050, m = leather(along, y + 7, 0.25 * smooth((Math.abs(y) - 0.0095) / 0.002));
      // Holes below the buckle, and stitches down both sides.
      const hole = along > 0.115 && along < 0.175 ? Math.hypot(y, ((along - 0.115) % 0.015) - 0.0075) : 1;
      return mix(stitched(m, Math.abs(y) - 0.0095, along, 0.0008), { ...LEATHER, c: [0.01, 0.006, 0.004] }, near(hole, 0.0014, 0.0004));
    },
    metal(u, v) { return { ...tone(BRASS, 1 + 0.25 * cloudy(u, v)), rough: clamp(0.28 + 0.25 * noise(u * 90, v * 30)) }; },
  };
  return (u, v) => {
    const name = Object.keys(PLACE).find((n) => { const [a, b, c, d] = PLACE[n]; return u >= a - 0.006 && u <= b + 0.006 && v >= c - 0.006 && v <= d + 0.006; }) || 'sack';
    const [a, b, c, d] = PLACE[name];
    return paint[name](clamp((u - a) / (b - a)), clamp((v - c) / (d - c)));
  };
}

// ── The files ───────────────────────────────────────────────────────
const ron = (row) => `// GENERATED by scripts/gen-pack.js: never edit by hand, change the converter and run it again
// (docs/design/bodies-from-bones.md, "A backpack"). Each a garment like those of garments.ron, worn over the clothes.
(
    garments: [
${row}    ],
)
`;
const note = (files, m) => `# A backpack

GENERATED by \`scripts/gen-pack.js\` (\`scripts/lib/pack-shape.js\`). Our own shape and paint, bound to MakeHuman's base mesh (CC0).
- ${ID}: ${m.points} bound points, ${m.drawn} vertices, ${m.triangles} triangles; picture ${SIZE} (colour ${m.psnr.colour} dB, coat ${m.psnr.normal} dB).

${files.map(([r, b]) => `- \`${r}\` \`${G.sha256(b)}\``).join('\n')}
`;
function makeAll() {
  const part = make(), { colour, coat } = G.picture(painter(part), SIZE), { dds, psnr } = texture.encodeHalves(colour, coat, SIZE, false);
  const files = [[`${DIR}/${ID}.bin`, G.bin(part)], [`${DIR}/${ID}.dds`, dds], [RON, Buffer.from(ron(G.row({ id: ID, kind: 'Pack', dir: DIR, size: SIZE, colour: G.meanColour(part, colour, SIZE), covers: [], tags: [] })))]];
  const made = { id: ID, points: part.points.length, drawn: part.drawn.length, triangles: part.faces.length, psnr };
  files.push([NOTE, Buffer.from(note(files, made))]);
  return { files, made: [made] };
}

if (require.main === module) G.main('scripts/gen-pack.js', "the backpack's files", NOTE, makeAll);
module.exports = { DIR, RON, NOTE, ID, SIZE, make, painter };
