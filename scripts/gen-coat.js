#!/usr/bin/env node
// A white lab coat (docs/design/bodies-from-bones.md, "A lab coat"): takes the shape of scripts/lib/coat-shape.js, puts a button strip,
// pockets, a pen and a half belt on it, paints it and writes
//   assets/models/characters/coats/lab_coat.bin, .dds, SOURCE.md   the garment and its picture
//   data/characters/coats.ron                                       its row
// A picture's left half is its colour, its right half how each place shines, which the finish "helmet" reads (scripts/gen-helmet.js).
//
//   node scripts/gen-coat.js            write them (needs the MakeHuman sources)
//   node scripts/gen-coat.js --check    fail when a file differs from what this makes
'use strict';

const texture = require('./lib/garment-texture.js');
const suit = require('./lib/suit-shape.js');
const P = require('./lib/pack-shape.js');
const C = require('./lib/coat-shape.js');
const G = require('./lib/shell-garment.js');
const { noise, mix, near, tone } = G;
const { sub, add, mul, dot, len, norm, cross } = suit;
const { clamp, smooth, lerp } = P;

const DIR = 'assets/models/characters/coats';
const RON = 'data/characters/coats.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 1024;
const ID = 'lab_coat';
const COVERS = ['torso', 'upper_arms', 'forearms'];

// ── Where each piece lies in the picture: u from, u to, v from, v to ─
const PLACE = {
  body: [0.03, 0.97, 0.004, 0.640], sleeve: [0.03, 0.47, 0.664, 0.994], collar: [0.53, 0.97, 0.664, 0.716], strip: [0.53, 0.97, 0.730, 0.752],
  belt: [0.53, 0.97, 0.762, 0.786], pocket: [0.53, 0.745, 0.800, 0.994], breast: [0.765, 0.97, 0.800, 0.915], button: [0.765, 0.825, 0.930, 0.990], pen: [0.845, 0.97, 0.930, 0.990],
};
const uvOf = (name, u, v) => { const [a, b, c, d] = PLACE[name]; return [lerp(a, b, u), lerp(c, d, v)]; };
const HIGH = 1.462, ARM = 0.46;
const BUTTONS = [1.335, 1.235, 1.135, 1.035, 0.935, 0.835];

function make() {
  const src = suit.source(), { X, joint } = src, coat = C.make(src), { points, drawn, faces, point, draw } = G.sewing(X);
  const bound = coat.points.map((q) => point(q.p, [...q.w])), at = (v) => coat.points[v].p;

  // ── The cloth ──
  const known = new Map();
  const corner = (v, uv) => { const k = `${v}:${uv[0].toFixed(4)}:${uv[1].toFixed(4)}`; if (!known.has(k)) known.set(k, draw(bound[v], uv)); return known.get(k); };
  const turn = (p) => C.turnOf(p) / (2 * Math.PI) + 0.5;
  const arm = ['L', 'R'].map((s) => ({ a: joint(`upperarm01.${s}`), b: joint(`lowerarm01.${s}`), c: joint(`wrist.${s}`) }));
  /** A place on a sleeve: once round it from below (both arms alike), and metres down it. */
  const down = (p) => {
    const m = arm[p[0] > 0 ? 0 : 1], first = norm(sub(m.b, m.a)), second = norm(sub(m.c, m.b)), long = len(sub(m.b, m.a)), t = dot(sub(p, m.b), second);
    const along = norm(add(mul(first, smooth(0.5 - t / 0.08)), mul(second, smooth(0.5 + t / 0.08)))), from = t < 0 ? add(m.a, mul(first, dot(sub(p, m.a), first))) : add(m.b, mul(second, t));
    const r = sub(p, from), up = norm(sub([0, 1, 0], mul(along, along[1]))), ahead = cross(along, up), front = ahead[2] < 0 ? mul(ahead, -1) : ahead;
    return [Math.atan2(dot(r, front), dot(r, up)) / (2 * Math.PI) + 0.5, t < 0 ? dot(sub(p, m.a), first) : long + t];
  };
  const sewn = (t, part) => {
    const uv = t.map((v) => (part === 'body' ? [turn(at(v)), (HIGH - at(v)[1]) / (HIGH - C.HEM)] : (([u, m]) => [u, m / ARM])(down(at(v)))));
    // (Round the back of it, or under the arm, the picture begins again: it is painted a little past both ends.)
    const most = Math.max(...uv.map((x) => x[0]));
    for (const x of uv) if (most - x[0] > 0.5) x[0] += 1;
    if (Math.max(...uv.map((x) => x[0])) > 1.031) for (const x of uv) x[0] = Math.min(x[0], 1.031);
    faces.push({ part, t: t.map((v, i) => corner(v, uvOf(part, uv[i][0], uv[i][1]))) });
  };
  for (const { t, part } of coat.tris) sewn(t, part === 'trunk' ? 'body' : 'sleeve');
  const rows = (list, each) => { for (let r = 1; r < list.length; r++) for (let i = 0, n = list[0].length; i < n; i++) { const a = list[r - 1][i], b = list[r - 1][(i + 1) % n], c = list[r][i], d = list[r][(i + 1) % n]; each([b, a, c], r); each([b, c, d], r); } };
  const solid = coat.tris.map((x) => x.t);
  rows(coat.skirt, (t) => { sewn(t, 'body'); solid.push(t); });
  rows([coat.skirt.at(-1), ...coat.lips.waist], (t) => sewn(t, 'body'));
  for (const side of ['left', 'right']) rows([coat.loops[side], ...coat.lips[side]], (t) => sewn(t, 'sleeve'));
  {
    const n = coat.collar[0].length, d = coat.collar.map((row, r) => Array.from({ length: n + 1 }, (_, i) => draw(bound[row[i % n]], uvOf('collar', i / n, r / (coat.collar.length - 1)))));
    for (let r = 1; r < d.length; r++) for (let i = 0; i < n; i++) faces.push({ part: 'collar', t: [d[r - 1][i + 1], d[r - 1][i], d[r][i]] }, { part: 'collar', t: [d[r - 1][i + 1], d[r][i], d[r][i + 1]] });
    rows(coat.collar.slice(0, 5), (t) => solid.push(t));
  }

  // ── What is sewn on it ──
  const way = at(0).map(() => 0) && coat.points.map(() => [0, 0, 0]);
  for (const t of solid) { const n = cross(sub(at(t[1]), at(t[0])), sub(at(t[2]), at(t[0]))); for (const v of t) way[v] = add(way[v], n); }
  /** Where a line from outside first meets the coat: the place, the way out, the corners and their shares. */
  const meet = (from, along) => {
    let best = null;
    for (const t of solid) {
      const [a, b, c] = t.map(at), e = sub(b, a), f = sub(c, a), h = cross(along, f), det = dot(e, h);
      if (Math.abs(det) < 1e-12) continue;
      const s = sub(from, a), u = dot(s, h) / det, q = cross(s, e), v = dot(along, q) / det, k = dot(f, q) / det;
      if (u < -1e-6 || v < -1e-6 || u + v > 1 + 1e-6 || k < 0 || (best && k >= best.k)) continue;
      best = { k, t, w: [1 - u - v, u, v] };
    }
    if (!best) throw new Error(`nothing of the coat at ${from} along ${along}`);
    const p = add(from, mul(along, best.k)), out = norm(best.t.reduce((s2, v, i) => add(s2, mul(norm(way[v]), best.w[i])), [0, 0, 0])), w = new Map();
    best.t.forEach((v, i) => { for (const [b, x] of coat.points[v].w) w.set(b, (w.get(b) || 0) + x * best.w[i]); });
    return { p, out, shares: [...w], by: bound[best.t[0]] };
  };
  const ahead = (x, y) => meet([x, y, 0.6], [0, 0, -1]), round = (a, y) => meet([Math.sin(a) * 0.6, y, C.AXIS + Math.cos(a) * 0.6], [-Math.sin(a), 0, -Math.cos(a)]);
  // (One face under each piece holds it to the cloth: they are one piece then, and what moves the coat moves them.)
  const hold = (by, a, b) => faces.push({ part: 'hold', t: [draw(by, uvOf('strip', 0, 0)), draw(a, uvOf('strip', 0, 0)), draw(b, uvOf('strip', 0.01, 0))] });
  // (A line drawn even, and never under the cloth it lies on.)
  const even = (line, times) => { const was = line.map((l) => ({ p: l.p, out: l.out })); for (let pass = 0; pass < times; pass++) line.forEach((l, i) => { if (i && i < line.length - 1) { l.out = norm(add(mul(l.out, 2), add(line[i - 1].out, line[i + 1].out))); l.p = add(mul(l.p, 0.5), mul(add(line[i - 1].p, line[i + 1].p), 0.25)); } const deep = dot(sub(was[i].p, l.p), was[i].out); if (deep > 0) l.p = add(l.p, mul(was[i].out, deep)); }); line.forEach((l, i) => { l.along = norm(sub(line[Math.min(i + 1, line.length - 1)].p, line[Math.max(i - 1, 0)].p)); l.out = norm(sub(l.out, mul(l.along, dot(l.out, l.along)))); }); return line; };
  const band = (line, name, half, thick, n, power) => {
    const far = [0]; for (let i = 1; i < line.length; i++) far.push(far[i - 1] + len(sub(line[i].p, line[i - 1].p)));
    const b = line.map((l) => P.section({ ...l, p: add(l.p, mul(l.out, -0.0006)), half, thick }, n, power).map((p) => point(p, l.shares)));
    const d = b.map((r, i) => Array.from({ length: n + 1 }, (_, k) => draw(r[k % n], uvOf(name, far[i] / far.at(-1), k / n))));
    for (let r = 1; r < d.length; r++) for (let k = 0; k < n; k++) faces.push({ part: name, t: [d[r - 1][k], d[r - 1][k + 1], d[r][k + 1]] }, { part: name, t: [d[r - 1][k], d[r][k + 1], d[r][k]] });
    for (const [i, turned] of [[0, false], [line.length - 1, true]]) { const l = line[i], tip = draw(point(add(l.p, mul(l.out, thick / 2)), l.shares), uvOf(name, far[i] / far.at(-1), 0)); for (let k = 0; k < n; k++) faces.push({ part: name, t: turned ? [d[i][k], d[i][k + 1], tip] : [d[i][k + 1], d[i][k], tip] }); }
    hold(line[1].by, b[1][Math.floor(n / 2)], b[2][Math.floor(n / 2)]);
    return far.at(-1);
  };
  /** Of some places side by side the middle one, as far out as the furthest: a stiff strip lies on that. */
  const furthest = (list) => { const m = list[(list.length - 1) / 2]; return { ...m, p: add(m.p, mul(m.out, Math.max(0, ...list.map((q) => dot(sub(q.p, m.p), m.out))))) }; };
  const button = (l, size = 0.0062) => {
    const a = norm(cross(l.out, [0, 1, 0])), b = cross(l.out, a), n = 12, ring = [[1, -0.0004], [1, 0.0012], [0.86, 0.0020], [0.60, 0.0015]];
    const r = ring.map(([k, h]) => Array.from({ length: n }, (_, i) => { const t = i / n * 2 * Math.PI; return [point(add(add(l.p, mul(l.out, h + 0.0012)), add(mul(a, Math.sin(t) * size * k), mul(b, Math.cos(t) * size * k))), l.shares), uvOf('button', 0.5 + Math.sin(t) * 0.5 * k, 0.5 + Math.cos(t) * 0.5 * k)]; }));
    const d = r.map((x) => x.map(([p, uv]) => draw(p, uv))), tip = draw(point(add(l.p, mul(l.out, 0.0026)), l.shares), uvOf('button', 0.5, 0.5));
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; for (let q = 1; q < d.length; q++) faces.push({ part: 'button', t: [d[q - 1][j], d[q - 1][i], d[q][i]] }, { part: 'button', t: [d[q - 1][j], d[q][i], d[q][j]] }); faces.push({ part: 'button', t: [d.at(-1)[j], d.at(-1)[i], tip] }); }
    hold(l.by, r[0][0][0], r[0][1][0]);
  };
  const shape = {};
  const top = Math.max(...coat.collar[4].map((v) => (at(v)[2] > C.AXIS && Math.abs(at(v)[0]) < 0.02 ? at(v)[1] : 0)));
  const front = even(Array.from({ length: 56 }, (_, i) => furthest([-0.0175, 0, 0.0175].map((x) => ahead(x, lerp(top - 0.004, C.HEM + 0.001, i / 55))))), 3);
  shape.strip = band(front, 'strip', 0.0175, 0.0017, 8, 5);
  shape.buttons = BUTTONS.map((y) => {
    const i = front.reduce((m, q, k) => (Math.abs(q.p[1] - y) < Math.abs(front[m].p[1] - y) ? k : m), 0);
    button(front[i]);
    return front.slice(1, i + 1).reduce((s, q, k) => s + len(sub(q.p, front[k].p)), 0);
  });
  // A half belt across the back, a button at each end.
  const back = even(Array.from({ length: 30 }, (_, i) => furthest([1.040, 1.060, 1.080].map((y) => round(Math.PI + lerp(-0.92, 0.92, i / 29), y)))), 4);
  shape.belt = band(back, 'belt', 0.0205, 0.0016, 8, 5);
  button(back[2], 0.0068); button(back.at(-3), 0.0068);
  // Pockets: a piece of cloth that stands off a little, most at its open top, whose edge turns in.
  const pocket = (name, place, n, m) => {
    const grid = Array.from({ length: m + 1 }, (_, r) => Array.from({ length: n + 1 }, (_, c) => {
      const u = c / n, v = Math.min(r / (m - 1), 1), l = place(u, v), side = Math.min(u, 1 - u), edge = Math.min(smooth(side / 0.09), smooth((1 - v + 0.0001) / 0.07) + (r >= m - 2 ? 0 : 0));
      // (v 0 is its top: the last row but one from there is its rim, the row past it goes down inside.)
      const lift = -0.0005 + 0.0022 * Math.min(smooth(side / 0.09), smooth(v === 0 ? 1 : (1 - v) / 0.07)) + 0.0034 * (1 - v) ** 3 * smooth(side / 0.35);
      void edge;
      return { p: add(l.p, mul(l.out, lift)), shares: l.shares, by: l.by };
    }));
    const rim = grid[0].map((q, c) => ({ p: add(add(q.p, [0, -0.010, 0]), mul(place(c / n, 0).out, -0.0016)), shares: q.shares }));
    const all = [rim, ...grid.slice(0, m)], b = all.map((r) => r.map((q) => point(q.p, q.shares)));
    const d = b.map((r, i) => r.map((p, c) => draw(p, uvOf(name, c / n, Math.max(i - 1, 0) / (m - 1) * 0.94 + (i ? 0.06 : 0)))));
    for (let r = 1; r < d.length; r++) for (let c = 1; c <= n; c++) faces.push({ part: name, t: [d[r - 1][c - 1], d[r][c - 1], d[r][c]] }, { part: name, t: [d[r - 1][c - 1], d[r][c], d[r - 1][c]] });
    hold(grid[m - 1][1].by, b.at(-1)[1], b.at(-1)[2]);
  };
  for (const s of [1, -1]) pocket('pocket', (u, v) => round(s * lerp(0.40, 1.10, s > 0 ? u : 1 - u), lerp(0.945, 0.780, v)), 10, 11);
  pocket('breast', (u, v) => ahead(lerp(0.052, 0.128, u), lerp(1.262, 1.172, v)), 8, 9);
  // A pen in the one on the chest.
  const pen = [1.235, 1.250, 1.265, 1.280, 1.290].map((y) => { const l = ahead(0.112, y); return { ...l, p: add(l.p, mul(l.out, 0.0006)) }; });
  band(even(pen, 1), 'pen', 0.0036, 0.0072, 8, 2);
  const clip = [1.242, 1.255, 1.270, 1.284].map((y) => { const l = ahead(0.112, y); return { ...l, p: add(l.p, mul(l.out, 0.0084)) }; });
  band(even(clip, 1), 'pen', 0.0013, 0.0010, 6, 3);
  const inner = new Set(coat.tris.flatMap((x) => x.t));
  const hidden = [...new Set(coat.points.slice(0, 1e9).flatMap((q, v) => (inner.has(v) && q.w.size === 1 ? [[...q.w.keys()][0]] : [])))].filter((v) => COVERS.includes(src.region(v))).sort((a, b) => a - b);
  return { src, points, drawn, faces, hidden, shape };
}

// ── The picture ─────────────────────────────────────────────────────
const WHITE = { c: [0.700, 0.712, 0.730], coat: 0.05, rough: 0.82, back: 0.04 };
const THREAD = { c: [0.560, 0.575, 0.600], coat: 0.05, rough: 0.8, back: 0.04 };
const PEARL = { c: [0.640, 0.640, 0.620], coat: 1, rough: 0.22, back: 0.05 };
const INK = { c: [0.012, 0.030, 0.110], coat: 1, rough: 0.20, back: 0.05 };
const STEEL = { c: [0.300, 0.300, 0.310], coat: 1, rough: 0.25, back: 0.50 };

function painter({ shape }) {
  const cloudy = (x, y) => noise(x * 22, y * 22) * 0.5 + noise(x * 90, y * 90) * 0.3 + noise(x * 380, y * 380) * 0.2 - 0.5;
  // White cotton drill: fine slanting ribs, hardly seen, and the soft unevenness of cloth that has been washed and ironed.
  const cloth = (x, y) => tone(WHITE, 1 + 0.018 * Math.sin((x + y) * 2 * Math.PI / 0.0026) + 0.055 * cloudy(x, y));
  const seam = (m, off) => tone(m, 1 - 0.24 * near(off, 0.0002, 0.0010) + 0.05 * near(off - 0.0020, 0.0004, 0.0012));
  const row = (m, off, along) => mix(m, THREAD, near(off, 0.0003, 0.0003) * (Math.abs(along / 0.0032 - Math.floor(along / 0.0032) - 0.5) < 0.34 ? 0.9 : 0.15));
  const paint = {
    body(u, v) {
      const k = ((u % 1) + 1) % 1, x = k * 1.05, high = HIGH - v * (HIGH - C.HEM), low = high - C.HEM;
      let m = cloth(x, high);
      // Seams down both sides and the back, and the slit in the back of its skirt.
      for (const s of [0.25, 0.75]) m = row(seam(m, (k - s) * 1.05), (k - s) * 1.05 - 0.005, high);
      const b = Math.min(k, 1 - k) * 1.05;
      m = high > 0.80 ? seam(m, b) : tone(m, 1 - 0.55 * near(b, 0.0005, 0.0012));
      m = row(m, b - 0.006, high);
      if (high < 0.80 && b < 0.012) m = row(m, high - 0.797, x);
      return row(seam(m, low - 0.022), low - 0.020, x);
    },
    sleeve(u, v) {
      const k = ((u % 1) + 1) % 1, x = k * 0.36, y = v * ARM;
      // (The cuff is turned over and sewn twice.)
      const cuff = 0.400 - y;
      let m = row(seam(cloth(x + 4, y), Math.min(k, 1 - k) * 0.36), y - 0.062, x);
      m = row(row(seam(m, cuff - 0.026), cuff - 0.023, x), cuff - 0.004, x);
      return m;
    },
    collar(u, v) { const x = u * 0.45, y = v * 0.06; return row(row(tone(cloth(x + 8, y), 1 - 0.25 * smooth((v - 0.72) / 0.15)), y - 0.0040, x), y - 0.0260, x); },
    strip(u, v) {
      const along = u * shape.strip, y = (v < 0.5 ? v : v - 1) * 0.074, m = row(cloth(along, y + 9), Math.abs(y) - 0.0145, along);
      // Buttonholes, upright, where the buttons are.
      const hole = Math.min(...shape.buttons.map((b) => Math.abs(along - b)));
      return mix(m, THREAD, near(y, 0.0008, 0.0004) * near(hole, 0.0095, 0.0006) * 0.9);
    },
    belt(u, v) { const along = u * shape.belt, y = (v < 0.5 ? v : v - 1) * 0.086; return row(row(cloth(along, y + 11), Math.abs(y) - 0.0165, along), Math.min(along, shape.belt - along) - 0.004, y); },
    pocket(u, v) { const x = (u - 0.5) * 0.150, y = v * 0.170; let m = cloth(x + 13, y); m = row(m, 0.0715 - Math.abs(x), y); m = row(seam(row(m, y - 0.030, x), y - 0.034), 0.1665 - y, x); return m; },
    breast(u, v) { const x = (u - 0.5) * 0.082, y = v * 0.094; let m = cloth(x + 15, y); m = row(m, 0.0385 - Math.abs(x), y); return row(seam(row(m, y - 0.019, x), y - 0.022), 0.0915 - y, x); },
    button(u, v) {
      const x = (u - 0.5) * 0.0124, y = (v - 0.5) * 0.0124, hole = Math.min(...[[1, 1], [1, -1], [-1, 1], [-1, -1]].map(([a, b]) => Math.hypot(x - a * 0.0011, y - b * 0.0011)));
      return mix(tone(PEARL, 1 - 0.18 * near(Math.hypot(x, y) - 0.0040, 0.0003, 0.0005)), { ...THREAD, c: [0.35, 0.36, 0.38] }, near(hole, 0.0005, 0.0003));
    },
    pen(u, v) { return u > 0.93 || Math.abs(u - 0.62) < 0.04 ? STEEL : INK; },
  };
  return (u, v) => {
    const name = Object.keys(PLACE).find((n) => { const [a, b, c, d] = PLACE[n], e = n === 'body' || n === 'sleeve' ? 0.029 : 0.007; return u >= a - e && u <= b + e && v >= c - 0.007 && v <= d + 0.007; }) || 'body';
    const [a, b, c, d] = PLACE[name], x = (u - a) / (b - a), y = clamp((v - c) / (d - c));
    return paint[name](name === 'body' || name === 'sleeve' ? x : clamp(x), y);
  };
}

// ── The files ───────────────────────────────────────────────────────
const ron = (row) => `// GENERATED by scripts/gen-coat.js: never edit by hand, change the converter and run it again
// (docs/design/bodies-from-bones.md, "A lab coat"). Each a garment like those of garments.ron; trousers go under it.
(
    garments: [
${row}    ],
)
`;
const note = (files, m) => `# A lab coat

GENERATED by \`scripts/gen-coat.js\` (\`scripts/lib/coat-shape.js\`). Our own cut and paint, over MakeHuman's base mesh (CC0).
- ${ID}: ${m.points} bound points, ${m.drawn} vertices, ${m.triangles} triangles; picture ${SIZE} (colour ${m.psnr.colour} dB, coat ${m.psnr.normal} dB).

${files.map(([r, b]) => `- \`${r}\` \`${G.sha256(b)}\``).join('\n')}
`;
function makeAll() {
  const part = make(), { colour, coat } = G.picture(painter(part), SIZE), { dds, psnr } = texture.encodeHalves(colour, coat, SIZE, false);
  const files = [[`${DIR}/${ID}.bin`, G.bin(part)], [`${DIR}/${ID}.dds`, dds], [RON, Buffer.from(ron(G.row({ id: ID, kind: 'Clothes', dir: DIR, size: SIZE, colour: G.meanColour(part, colour, SIZE), covers: COVERS, tags: [] })))]];
  const made = { id: ID, points: part.points.length, drawn: part.drawn.length, triangles: part.faces.length, psnr };
  files.push([NOTE, Buffer.from(note(files, made))]);
  return { files, made: [made] };
}

if (require.main === module) G.main('scripts/gen-coat.js', "the lab coat's files", NOTE, makeAll);
module.exports = { DIR, RON, NOTE, ID, SIZE, make, painter };
