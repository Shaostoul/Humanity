// The shapes of a cap, a hard hat and a wool hat (docs/design/bodies-from-bones.md, "Hats of our own"). Numbers of our own, metres, on the base mesh
// both bodies share. scripts/gen-hats.js binds them to that mesh and paints them.
//
// A hat stands off a smooth dome that goes round the head's top: a fit of few waves through the head as it is, so no ear, brow or
// bump shows through it. Each is made of closed rings of points, `rows`, sewn one to the next:
//   cap       band (inside), crown (six panels), peak, button
//   hard_hat  inside, brim and shell in one, and the band that carries it
//   wool_hat  inside, a brim turned up, crown, and a ball of wool on top
'use strict';

const { sub, add, mul, dot, len, norm, cross } = require('./suit-shape.js');

/** The dome's middle, between the ears. */
const MIDDLE = [0, 1.585, 0.05];
const clamp = (x, a = 0, b = 1) => Math.min(Math.max(x, a), b);
const smooth = (x) => { const t = clamp(x); return t * t * (3 - 2 * t); };
const mixed = (a, b, t) => a.map((x, k) => x + (b[k] - x) * t);
/** The way out at a turn (0 ahead, a quarter to the wearer's left, +x) and a height (radians over level). */
const way = (turn, high) => [Math.sin(turn) * Math.cos(high), Math.sin(high), Math.cos(turn) * Math.cos(high)];

/** The head's distance from the middle every way, as a dome of few waves. `lift`: how far it is raised so that no place of the head is over it. */
function dome(src) {
  const { X } = src;
  const tris = src.faces.map((f) => f.map((c) => c[0])).filter((f) => f.every((v) => ['scalp', 'head'].includes(src.region(v)) && Math.abs(X[v][0]) < 0.0775 && X[v][1] > 1.53))
    .flatMap((f) => f.slice(2).map((_, i) => [f[0], f[i + 1], f[i + 2]].map((v) => sub(X[v], MIDDLE))));
  const meets = (d) => {
    let far = 0;
    for (const [a, b, c] of tris) {
      const e = sub(b, a), g = sub(c, a), h = cross(d, g), det = dot(e, h);
      if (Math.abs(det) < 1e-12) continue;
      const s = mul(a, -1), u = dot(s, h) / det;
      if (u < 0 || u > 1) continue;
      const q = cross(s, e), v = dot(d, q) / det, t = dot(g, q) / det;
      if (v >= 0 && u + v <= 1 && t > 0) far = Math.max(far, t);
    }
    return far;
  };
  // Waves the same on both sides of the head.
  const waves = (turn, high) => { const [, y, z] = way(turn, high), x2 = (Math.sin(turn) * Math.cos(high)) ** 2; return [1, y, z, y * y, y * z, z * z, x2 * y, x2 * z, z * z * z, y * y * z, x2 * x2, z ** 4]; };
  const all = [];
  for (let i = 0; i <= 24; i++) for (let j = 0; j <= 14; j++) {
    const turn = (i / 24) * Math.PI, high = -0.12 + (j / 14) * (Math.PI / 2 + 0.12), r = meets(way(turn, high));
    if (r > 0) all.push([waves(turn, high), r, Math.cos(high) + 0.05]);
  }
  const n = all[0][0].length, M = Array.from({ length: n }, () => new Array(n + 1).fill(0));
  for (const [w, r, k] of all) for (let i = 0; i < n; i++) { for (let j = 0; j < n; j++) M[i][j] += k * w[i] * w[j]; M[i][n] += k * w[i] * r; }
  for (let i = 0; i < n; i++) M[i][i] += 1e-7;
  for (let i = 0; i < n; i++) {
    let p = i; for (let r = i + 1; r < n; r++) if (Math.abs(M[r][i]) > Math.abs(M[p][i])) p = r;
    [M[i], M[p]] = [M[p], M[i]];
    for (let r = 0; r < n; r++) if (r !== i) { const f = M[r][i] / M[i][i]; for (let c = i; c <= n; c++) M[r][c] -= f * M[i][c]; }
  }
  const k = M.map((row, i) => row[n] / row[i]), fit = (turn, high) => waves(turn, high).reduce((s, w, i) => s + w * k[i], 0);
  const over = all.map(([w, r]) => r - w.reduce((s, x, i) => s + x * k[i], 0));
  const lift = Math.max(...over, 0);
  return { far: (turn, high) => fit(turn, high) + lift, lift, off: Math.sqrt(over.reduce((s, x) => s + x * x, 0) / over.length) };
}

/** How high over level a hat's edge lies at a turn whose place is `at(turn, high)`, for it to be at a height of the base body. */
function level(at, turn, y) {
  let [lo, hi] = [-0.6, 1.4];
  for (let i = 0; i < 40; i++) { const m = (lo + hi) / 2; if (at(turn, m)[1] < y) lo = m; else hi = m; }
  return (lo + hi) / 2;
}

const turnsOf = (n) => Array.from({ length: n }, (_, k) => (k / n) * 2 * Math.PI);

/** A CAP: six panels sewn to a button, a band inside, and a peak that is bent like a tile. */
function cap(src) {
  const ROUND = 60, PANELS = 6, D = dome(src), turns = turnsOf(ROUND);
  // The two panels in front stand up straighter, as stiffened ones do; every seam lies a hair deeper than the cloth between.
  const off = (turn, high) => {
    const up = Math.sin(clamp(high, 0, Math.PI / 2)), seam = Math.abs(((turn / (2 * Math.PI)) * PANELS + 0.5) % 1 - 0.5) * 2;
    return 0.0085 + 0.0075 * smooth(Math.cos(turn) * 1.3) * Math.sin(2 * clamp(high, 0, Math.PI / 2)) + 0.007 * up - 0.0011 * (1 - smooth(seam / 0.22)) * smooth(high * 3);
  };
  const at = (turn, high, more = 0) => add(MIDDLE, mul(way(turn, high), D.far(turn, high) + off(turn, high) + more));
  const edge = (turn) => { const c = Math.cos(turn), back = smooth(-c); return 1.586 + 0.007 * smooth(c) - 0.032 * back * back; };
  const lowest = turns.map((t) => level(at, t, edge(t)));
  const ROWS = 15, top = Math.PI / 2;
  const line = (k) => lowest.map((low, i) => at(turns[i], low + (top - low) * k));
  const inside = [[0.26, -0.0026], [0.13, -0.0024], [0.012, -0.0022]].map(([k, more]) => lowest.map((low, i) => at(turns[i], low + (top - low) * k, more)));
  const hem = [lowest.map((low, i) => add(at(turns[i], low, -0.0011), [0, -0.0009, 0]))];
  const crown = Array.from({ length: ROWS }, (_, r) => line((r / ROWS) ** 0.94));
  const pole = at(0, top);
  // The peak: round the front of the edge, out and down, its sides bent lower than its middle.
  const SIDE = 1.02, ACROSS = 20, LONG = 0.070, OUT = [0, 0.10, 0.30, 0.52, 0.74, 0.90, 0.97, 1];
  const peakAt = (s, v, under) => {
    const turn = s * SIDE, from = at(turn, level(at, turn, edge(turn) + 0.0012), -0.0012), long = LONG * Math.max(1 - Math.abs(s) ** 2.5, 0) ** 0.62;
    const q = add(from, mul(norm([0.10 * Math.sin(turn), -0.20, 1]), long * v));
    q[1] -= 3.4 * q[0] * q[0] * smooth((long * v) / (LONG * 0.8)) + under;
    return q;
  };
  const peak = OUT.map((v, r) => {
    const thick = r === OUT.length - 1 ? 0.0002 : r === OUT.length - 2 ? 0.0018 : 0.0026, sink = (0.0026 - thick) / 2;
    const up = Array.from({ length: ACROSS + 1 }, (_, k) => peakAt((k / ACROSS) * 2 - 1, v, sink)), down = Array.from({ length: ACROSS + 1 }, (_, k) => peakAt(1 - (k / ACROSS) * 2, v, sink + thick));
    return [...up, ...down];
  });
  const button = [[0.0078, -0.0006], [0.0076, 0.0014], [0.0056, 0.0032], [0.0030, 0.0040]].map(([r, h]) => turnsOf(12).map((t) => add(pole, [Math.sin(t) * r, h, Math.cos(t) * r])));
  return { D, at, edge, lowest, turns, inside, hem, crown, pole, peak, across: ACROSS, outs: OUT, long: LONG, button, panels: PANELS };
}

/** A HARD HAT: a shell that stands off the head on a band, three ribs over its top, a brim all round and a short peak. */
function hard_hat(src) {
  const ROUND = 80, D = dome(src), turns = turnsOf(ROUND);
  const plain = (turn, high) => { const up = Math.sin(clamp(high, 0, Math.PI / 2)); return 0.021 + 0.013 * up * up + 0.004 * Math.sin(2 * clamp(high, 0, Math.PI / 2)); };
  const at = (turn, high, more = 0) => {
    const d = way(turn, high), p = add(MIDDLE, mul(d, D.far(turn, high) + plain(turn, high) + more));
    const rib = [0, 0.034, -0.034].reduce((s, x) => Math.max(s, 1 - smooth((Math.abs(p[0] - x) - 0.0030) / 0.0105)), 0) * smooth((p[1] - 1.660) / 0.022);
    return add(p, mul(d, 0.0042 * rib * (more < 0 ? 0 : 1)));
  };
  const edge = (turn) => 1.603 + 0.006 * smooth(Math.cos(turn)) - 0.026 * smooth(-Math.cos(turn));
  const lowest = turns.map((t) => level(at, t, edge(t))), top = Math.PI / 2;
  // The brim reaches out from the shell's edge, and furthest ahead.
  const reach = (turn) => 0.0095 + 0.040 * smooth((Math.cos(turn) - 0.30) / 0.70) ** 1.25;
  const brim = (k, drop) => lowest.map((low, i) => { const t = turns[i], far = reach(t) * k; return add(at(t, low, 0), [Math.sin(t) * far, -drop - 0.24 * far, Math.cos(t) * far]); });
  const ROWS = 26;
  const inside = [0.62, 0.40, 0.20, 0.06].map((k) => lowest.map((low, i) => at(turns[i], low + (top - low) * k, -0.0030)));
  const rim = [brim(0.02, 0.0030), brim(0.45, 0.0030), brim(0.93, 0.0036), brim(1, 0.0040), brim(1.01, 0.0014), brim(0.94, -0.0002), brim(0.50, 0), brim(0.14, -0.0012)];
  const shell = Array.from({ length: ROWS }, (_, r) => lowest.map((low, i) => at(turns[i], low + (top - low) * (0.035 + 0.965 * (r / ROWS)))));
  // The band: 26 mm high, close round the head.
  const bandAt = (turn, y, more) => { const on = (t, h) => add(MIDDLE, mul(way(t, h), D.far(t, h) + more)); return on(turn, level(on, turn, y)); };
  const band = [[0.024, 0.0052], [0.0005, 0.0052], [0, 0.0040], [0.0005, 0.0028], [0.024, 0.0028]].map(([h, more]) => turns.map((t) => bandAt(t, edge(t) - 0.004 + h, more)));
  return { D, at, edge, lowest, turns, inside, rim, shell, pole: at(0, top), band, reach };
}

/** A WOOL HAT: knitted, its brim turned up once, a ball of wool on its top. It sits above the ears, as the cap does. */
function wool_hat(src) {
  const ROUND = 72, D = dome(src), turns = turnsOf(ROUND), top = Math.PI / 2, ROWS = 16, CUFF = 0.046;
  // (It stands up a little over the crown, as wool does that is not pulled down all the way.)
  const off = (turn, high) => 0.0090 + 0.0030 * smooth(Math.cos(turn) * 1.4) + 0.0140 * Math.sin(clamp(high, 0, top)) ** 3;
  const at = (turn, high, more = 0) => add(MIDDLE, mul(way(turn, high), D.far(turn, high) + off(turn, high) + more));
  const edge = (turn) => { const c = Math.cos(turn), back = smooth(-c); return 1.575 + 0.010 * smooth(c) - 0.028 * back * back; };
  const lowest = turns.map((t) => level(at, t, edge(t)));
  const row = (k, more) => lowest.map((low, i) => at(turns[i], low + (top - low) * k, more));
  const inside = [[0.34, -0.0024], [0.16, -0.0022], [0.02, -0.0020]].map(([k, more]) => row(k, more));
  // The brim: from its fold at the edge up the outside, and in over its upper end.
  const high = lowest.map((low, i) => level(at, turns[i], edge(turns[i]) + CUFF) - low), cuffed = (k, more) => lowest.map((low, i) => at(turns[i], low + high[i] * k, more + 0.0007 * Math.cos(turns[i] * 3) * k));
  const fold = lowest.map((low, i) => add(at(turns[i], low, 0.0018), [0, -0.0026, 0]));
  const cuff = [[0.02, 0.0052], [0.10, 0.0068], [0.30, 0.0074], [0.55, 0.0076], [0.80, 0.0074], [0.94, 0.0066], [1.00, 0.0048], [0.985, 0.0016], [0.90, 0.0002], [0.78, -0.0012]].map(([k, more]) => cuffed(k, more));
  const from = (i) => high[i] * 0.74 / (top - lowest[i]);
  const crown = Array.from({ length: ROWS }, (_, r) => lowest.map((low, i) => at(turns[i], low + (top - low) * (from(i) + (1 - from(i)) * (r / ROWS) ** 0.94))));
  const pole = at(0, top);
  // The ball: yarn ends that stand out every way, so its skin is uneven.
  const BALL = 0.0235, around = turnsOf(22), middle = add(pole, [0, BALL * 0.80, 0]);
  const rough = (a, b) => 1 + 0.045 * Math.sin(a * 5 + b * 9) + 0.04 * Math.sin(a * 11 - b * 7 + 1.3) + 0.03 * Math.sin(a * 8 + b * 17 + 4);
  const ball = Array.from({ length: 11 }, (_, r) => { const b = -1.25 + (r / 11) * (top + 1.25); return around.map((a) => add(middle, mul(way(a, b), BALL * rough(a, b)))); });
  return { D, at, edge, lowest, turns, inside, fold, cuff, crown, from, pole, ball, tip: add(middle, [0, BALL * 1.01, 0]), high: CUFF };
}

module.exports = { MIDDLE, dome, cap, hard_hat, wool_hat, way, smooth, clamp, mixed, len };
