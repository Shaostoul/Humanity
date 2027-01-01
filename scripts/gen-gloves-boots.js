#!/usr/bin/env node
// The sealed suit's gloves and boots, and leather work gloves and work boots from the same shapes (docs/design/bodies-from-bones.md,
// "Gloves and boots"): binds scripts/lib/limb-shape.js to
// MakeHuman's base mesh (CC0, the mesh both bodies share), paints them with the helmet's own paint and writes
//   assets/models/characters/limbs/suit_gloves, suit_boots, work_gloves, work_boots (.bin, .dds), SOURCE.md   the garments and their pictures
//   data/characters/gloves_boots.ron                                                        their rows
// The pictures' right halves say how each place shines, as the helmet's does (scripts/gen-helmet.js).
//
//   node scripts/gen-gloves-boots.js            write them (needs the MakeHuman sources)
//   node scripts/gen-gloves-boots.js --check    fail when a file differs from what this makes
'use strict';

const body = require('./gen-makehuman-body.js');
const texture = require('./lib/garment-texture.js');
const suit = require('./lib/suit-shape.js');
const H = require('./lib/helmet-shape.js');
const M = require('./lib/limb-shape.js');
const G = require('./lib/shell-garment.js');
const { collapse, thinned } = require('./lib/thin-mesh.js');
const { noise, PAINT, mix, near, tone } = G;
const { sub, add, mul, dot, len, cross } = suit;

const DIR = 'assets/models/characters/limbs';
const RON = 'data/characters/gloves_boots.ron';
const NOTE = `${DIR}/SOURCE.md`;
const SIZE = 1024;
const GARMENTS = [{ id: 'suit_gloves', kind: 'Gloves', shape: 'glove', covers: ['hands'] }, { id: 'suit_boots', kind: 'Shoes', shape: 'boot', covers: ['feet'] },
  { id: 'work_gloves', kind: 'Gloves', shape: 'work_glove', covers: ['hands'], tags: ['work'] }, { id: 'work_boots', kind: 'Shoes', shape: 'work_boot', covers: ['feet'], tags: ['work'] }];

// ── Where each piece lies in its picture: u from, v from, u to, v to ─
const PLACE = {
  glove: { cloth: [0.004, 0.004, 0.640, 0.640], back: [0.665, 0.01, 0.995, 0.34], finger: [0.665, 0.37, 0.845, 0.55], ring: [0, 0.665, 1, 0.725], cowl: [0, 0.745, 1, 0.835] },
  boot: { upper: [0, 0.005, 1, 0.40], toe: [0, 0.42, 1, 0.53], sole: [0, 0.55, 1, 0.68], ring: [0, 0.70, 1, 0.74], cowl: [0, 0.755, 1, 0.815], heel: [0.01, 0.835, 0.31, 0.995], instep: [0.34, 0.835, 0.54, 0.995], tread: [0.58, 0.835, 0.98, 0.995] },
};
{ const { upper, toe, sole, heel, tread } = PLACE.boot; PLACE.work_boot = { upper, toe, sole, collar: [0, 0.70, 1, 0.76], lace: [0, 0.78, 1, 0.815], heel, tread }; PLACE.work_glove = PLACE.glove; }
/** Plates lie in the picture by their own measure, -1 to 1; a little is left round them. */
const ROOM = 1.05;
/** What is worn of the fine shape the paint is made on: the rows of each piece and every how manieth point round, and the triangles a hand's
 *  cloth may have. (A place is kept for 17 people near in whatever is largest, so every point here is there seventeen times.) */
const WORN = {
  glove: { cloth: 1500, back: [[0, 1, 3, 5, 7], 2], finger: [[0, 1, 3], 2], ring: [[0, 2, 3, 7, 8, 9], 2], cowl: [[0, 1, 4, 6], 2] },
  boot: { upper: [[0, 2, 4, 6, 8, 10, 12, 14, 15, 16, 17, 18, 19, 20, 22, 24, 26, 28, 30], 2], toe: [[0, 1, 3, 5, 7, 9, 11, 12], 2], heel: [[0, 1, 3, 5, 7, 9, 11], 2], instep: [[0, 1, 3, 5, 7], 2], sole: [[0, 1, 2, 4, 5, 7, 8, 10], 2], tread: [[0, 2], 2], ring: [[0, 2, 3, 7, 8, 9], 2], cowl: [[0, 1, 4, 6], 2] },
};
{ const { upper, toe, sole, tread } = WORN.boot; WORN.work_glove = WORN.glove; WORN.work_boot = { upper: [upper[0].filter((r) => r !== 15 && r !== 17), upper[1]], toe, heel: [[0, 1, 3, 6, 9, 11], 2], sole, tread, collar: [[0, 1, 2, 3, 4, 5, 6], 2], lace: [[0, 1, 2, 3], 1] }; }
const PLATES = ['back', 'finger', 'heel', 'instep', 'tread'];

/** The place on a body's skin nearest to `p`, as shares of three base vertices. */
function nearest(X, tris, p) {
  let best = { d: Infinity };
  for (const t of tris) {
    const [a, b, c] = t.map((v) => X[v]);
    if (len(sub(a, p)) - 0.03 > Math.sqrt(best.d)) continue;
    const ab = sub(b, a), ac = sub(c, a), ap = sub(p, a), d1 = dot(ab, ap), d2 = dot(ac, ap), bp = sub(p, b), d3 = dot(ab, bp), d4 = dot(ac, bp), cp = sub(p, c), d5 = dot(ab, cp), d6 = dot(ac, cp);
    const va = d3 * d6 - d5 * d4, vb = d5 * d2 - d1 * d6, vc = d1 * d4 - d3 * d2; let w;
    if (d1 <= 0 && d2 <= 0) w = [1, 0, 0]; else if (d3 >= 0 && d4 <= d3) w = [0, 1, 0]; else if (d6 >= 0 && d5 <= d6) w = [0, 0, 1];
    else if (vc <= 0 && d1 >= 0 && d3 <= 0) { const k = d1 / (d1 - d3); w = [1 - k, k, 0]; } else if (vb <= 0 && d2 >= 0 && d6 <= 0) { const k = d2 / (d2 - d6); w = [1 - k, 0, k]; }
    else if (va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0) { const k = (d4 - d3) / (d4 - d3 + d5 - d6); w = [0, 1 - k, k]; } else { const s = va + vb + vc; w = [va / s, vb / s, vc / s]; }
    const q = add(add(mul(a, w[0]), mul(b, w[1])), mul(c, w[2])), d = dot(sub(q, p), sub(q, p));
    if (d < best.d) best = { d, shares: t.map((v, i) => [v, w[i]]).filter(([, x]) => x > 1e-6) };
  }
  return best.shares;
}

/** What moves with somebody's shape as one smooth thing: a point hangs on many base vertices at once, shares that keep any even change of
 *  the body exactly (a weighted fit of a plane field round it: moving least squares). Hung on the nearest skin alone, each point followed
 *  its own little place, and a hard cap came out crumpled on every body but the plain one (seen in the game, 2026-12-28).
 *  `verts`: the skin it may hang on; `wide`: how far round it looks, in metres. Its shares, and those of the near ones for the joints. */
function smoothly(X, verts, wide) {
  // (Evenly spread ones: the toes have a hundred times the vertices of the shin.)
  const some = [verts[0]], far = new Map(verts.map((v) => [v, Infinity]));
  while (some.length < Math.min(150, verts.length)) { const l = some.at(-1); let b = verts[0]; for (const [v, d] of far) { const e = Math.min(d, len(sub(X[v], X[l]))); far.set(v, e); if (e > far.get(b)) b = v; } some.push(b); }
  return (p) => {
    const g = some.map((v) => [v, sub(X[v], p)]).map(([v, q]) => [v, q.map((x) => x / wide), Math.exp(-dot(q, q) / (2 * wide * wide))]).filter(([, , w]) => w > 0.004);
    // Solve A c = (1, 0, 0, 0), A the sum of w (1, q)(1, q)^T; a share is w (1, q) . c. (A little is added so that a flat patch still has an answer.)
    const A = Array.from({ length: 4 }, (_, i) => [0, 0, 0, 0, i ? 0 : 1]), all = g.reduce((s, [, , w]) => s + w, 0);
    for (const [, q, w] of g) { const b = [1, ...q]; for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) A[i][j] += w * b[i] * b[j]; }
    for (let i = 1; i < 4; i++) A[i][i] += all * 0.004;
    for (let i = 0; i < 4; i++) { let m = i; for (let r = i + 1; r < 4; r++) if (Math.abs(A[r][i]) > Math.abs(A[m][i])) m = r; [A[i], A[m]] = [A[m], A[i]]; for (let r = 0; r < 4; r++) if (r !== i) { const f = A[r][i] / A[i][i]; for (let c = i; c < 5; c++) A[r][c] -= f * A[i][c]; } }
    const c = A.map((r, i) => r[4] / r[i]), s = g.map(([v, q, w]) => [v, w * (c[0] + c[1] * q[0] + c[2] * q[1] + c[3] * q[2])]).filter(([, x]) => Math.abs(x) > 0.002), sum = s.reduce((a, [, x]) => a + x, 0);
    return { shares: s.map(([v, x]) => [v, x / sum]), near: g.map(([v, , w]) => [v, w]) };
  };
}

function make(which) {
  const src = suit.source(), { X, shared, vt } = src, shape = M[which](src), place = PLACE[which], L = M.limb(src);
  const g = G.sewing(X), { points, faces, point, draw, sew } = g, byName = (n, side) => body.unorm16([[shared.jointIndex.get(`${n}.${side > 0 ? 'L' : 'R'}`), 1]]);
  const put = (part, [x, y]) => { const [u0, v0, u1, v1] = place[part], s = PLATES.includes(part) ? [(x / ROOM + 1) / 2, (y / ROOM + 1) / 2] : [x, y]; return [u0 + (u1 - u0) * s[0], v0 + (v1 - v0) * s[1]]; };
  const hand = which.endsWith('glove'), regions = hand ? ['hands', 'forearms'] : ['feet', 'shins'], cloth = [];
  for (const side of [1, -1]) {
    const tris = L.tris(L.quads(regions, side)), turn = (p) => [p[0] * side, p[1], p[2]];
    // (A finger's plates hang on that finger's skin; everything else on the whole foot, or on the hand without its fingers.)
    const skin = [...new Set(tris.flat())].filter((v) => !hand || !L.bone(v).startsWith('finger')), hung = smoothly(X, skin, hand ? 0.018 : 0.030);
    for (const fine of shape.pieces) {
      const piece = thinned(fine, ...WORN[which][fine.part]);
      const held = piece.stiff && (piece.stiff.joint ? byName(piece.stiff.joint, side) : G.jointsOf(shared, nearest(X, tris, turn(piece.stiff.near))));
      const bends = (p) => { const k = shape.bends && !held ? shape.bends(p) : undefined; return k === undefined ? held : body.unorm16([[shared.jointIndex.get(`foot.${side > 0 ? 'L' : 'R'}`), 1 - k], [shared.jointIndex.get(`toe3-1.${side > 0 ? 'L' : 'R'}`), k]].filter(([, w]) => w > 0).sort((a, b) => b[1] - a[1])); };
      const at = (p) => { const q = turn(p); if (fine.part === 'finger') return point(q, nearest(X, tris, q), bends(p)); const h = hung(q), firm = bends(p); return point(q, h.shares, firm || G.jointsOf(shared, ['ring', 'cowl'].includes(fine.part) ? nearest(X, tris, q) : h.near)); }, first = faces.length;
      const d = sew(piece.rows.map((r) => r.map(at)), (r, k) => put(piece.part, piece.uv(r, k)), piece.part);
      if (piece.cap) { const b = at(piece.cap), n = piece.rows[0].length; for (let k = 0; k < n; k++) faces.push({ part: piece.part, t: [d.at(-1)[k], d.at(-1)[k + 1], draw(b, put(piece.part, PLATES.includes(piece.part) ? piece.capUv : [(k + 0.5) / n, piece.capUv[1]]))] }); }
      // Which way the rings run is found from which way is out.
      const own = faces.slice(first), facing = own.reduce((s, { t }) => { const [a, b, c] = t.map((x) => points[g.drawn[x][0]].p), o = turn(piece.out(turn(mul(add(add(a, b), c), 1 / 3)))); return s + dot(cross(sub(b, a), sub(c, a)), mul(o, 1 / (len(o) || 1))); }, 0);
      if (facing < 0) for (const f of own) f.t.reverse();
    }
    if (shape.cloth) {
      const mid = 0.3809, list = shape.cloth(side), fold = (t) => [Math.abs(vt[t][0] - mid), vt[t][1]], bound = new Map(), corner = new Map();
      const uv = list.filter((f) => f.every(([v]) => src.region(v) === 'hands')).flatMap((f) => f.map((c) => fold(c[1]))), box = [0, 1].map((k) => [Math.min(...uv.map((q) => q[k])), Math.max(...uv.map((q) => q[k]))]), wide = Math.max(box[0][1] - box[0][0], box[1][1] - box[1][0]);
      const at = (v) => add(X[v], mul(L.N[v], M.CLOTH)), spot = (t) => put('cloth', fold(t).map((q, k) => H.clamp((q - box[k][0]) / wide)));
      const cut = list.flatMap((f) => f.slice(2).map((_, i) => [f[0], f[i + 1], f[i + 2]]));
      if (side > 0) cloth.push(...cut.map((t) => t.map(([v, c]) => ({ uv: spot(c), p: at(v), n: L.N[v] }))));
      // (The knuckles keep more of their points than the rest: they bend.)
      const knots = shape.knots.map(turn), dear = (v) => 1 + 5 * Math.max(...knots.map((k) => near(len(sub(X[v], k)), 0.009, 0.006)));
      const thin = collapse(cut, at, WORN[which].cloth, dear);
      for (const t of thin) {
        const c = t.map(([v, u]) => { const key = `${v}/${u}`; if (!bound.has(v)) bound.set(v, point(at(v), [[v, 1]])); if (!corner.has(key)) corner.set(key, draw(bound.get(v), spot(u))); return corner.get(key); });
        faces.push({ part: 'cloth', t: c });
      }
    }
  }
  return { src, points, drawn: g.drawn, faces, hidden: shape.hidden, shape, cloth };
}

// ── The picture ─────────────────────────────────────────────────────
const RUBBER = { c: [0.020, 0.021, 0.023], coat: 0.25, rough: 0.5, back: 0.04 };
const THREAD = { c: [0.46, 0.33, 0.16], coat: 0.1, rough: 0.7, back: 0.04 };
const BUCK = { c: [0.300, 0.165, 0.062], coat: 0.10, rough: 0.68, back: 0.04 };
const CANVAS = { c: [0.072, 0.084, 0.100], coat: 0.05, rough: 0.85, back: 0.04 };
const SOFT = { c: [0.034, 0.036, 0.041], coat: 0.30, rough: 0.5, back: 0.04 };

/** Leather at a place of the picture: `hide(m, k)` is `m` with its grain, its clouds and its rubbed places, `sewn(m, d, along)` with a seam
 *  `d` metres off: a line pressed in, and stitches 3.4 mm long in it, `along` metres from where it begins. */
function leatherAt(u, v) {
  const cloud = noise(u * 7, v * 9) * 0.55 + noise(u * 31, v * 37) * 0.45 - 0.5, grain = noise(u * 420, v * 420) * 0.6 + noise(u * 190, v * 230) * 0.4 - 0.5, rub = H.smooth((noise(u * 23 + 5, v * 61) - 0.62) / 0.2);
  const hide = (m, k) => { const n = tone(m, 1 + 0.34 * cloud * k + 0.26 * grain); return { ...n, c: n.c.map((c, i) => c * (1 + 0.22 * rub * k * [1, 0.9, 0.7][i])), rough: H.clamp(m.rough + 0.14 * grain + 0.10 * cloud, 0.05, 1) }; };
  const sewn = (m, d, along) => mix(tone(m, 1 - 0.45 * near(d, 0.0009, 0.0008)), THREAD, 0.9 * near(d, 0.00045, 0.0003) * near((((along / 0.0034) % 1) + 1) % 1 - 0.5, 0.33, 0.08));
  return { hide, sewn, grain, cloud };
}

/** Oiled brown leather with its seams sewn in pale thread, over a black rubber sole. `made.shape` says where the eyelets are. */
function leather(made) {
  const place = PLACE.work_boot, half = Object.fromEntries(made.shape.pieces.filter((p) => p.half).map((p) => [p.part, p.half])), { eyelets, laced, toes } = made.shape;
  const HIDE = { c: [0.150, 0.068, 0.028], coat: 0.30, rough: 0.46, back: 0.04 }, SOFTER = { c: [0.062, 0.032, 0.017], coat: 0.15, rough: 0.62, back: 0.04 };
  const CORD = { c: [0.34, 0.22, 0.075], coat: 0.05, rough: 0.8, back: 0.04 }, BRASS = { c: [0.42, 0.28, 0.10], coat: 1, rough: 0.28, back: 0.5 }, ROUND_M = 0.26;
  return (u, v) => {
    const [part, at] = Object.entries(place).find(([, [a, b, c, d]]) => u >= a - 0.006 && u <= c + 0.006 && v >= b - 0.006 && v <= d + 0.006) || [];
    if (!part) return SOFTER;
    const x = (u - at[0]) / (at[2] - at[0]), y = (v - at[1]) / (at[3] - at[1]);
    const { hide, sewn, grain } = leatherAt(u, v);
    if (part === 'lace') return tone(CORD, (0.72 + 0.28 * Math.sin(x * 62 + y * 12.566) * Math.sin(y * 25.13)) * (1 + 0.3 * grain));
    if (part === 'collar') { const r = y * 6; return sewn(hide(SOFTER, 0.5), (r - 4.75) * 0.013, x * ROUND_M); }
    if (part === 'upper') {
      const off = Math.min(Math.abs(x), Math.abs(1 - x)) * ROUND_M, end = (y - laced) * 0.24, on = Math.hypot(Math.max(off, 0), Math.max(end, 0) * 1.2);
      let m = hide(HIDE, 1);
      // Where the foot bends the leather has folds across it.
      const bend = near(y - (toes[0] + toes[1]) / 2, (toes[1] - toes[0]) * 0.32, 0.05) * near(off, 0.060, 0.03);
      m = tone(m, 1 - 0.34 * bend * H.smooth((Math.sin(y * 300 + 9 * noise(x * 14 + 3, y * 30)) - 0.35) / 0.5));
      // The flaps the eyelets are in, with their edge over the tongue.
      m = sewn(sewn(m, on - 0.0300, y * 0.3 + x * ROUND_M), on - 0.0325, y * 0.3 + x * ROUND_M);
      m = sewn(m, on - 0.0135, y * 0.3);
      m = mix(m, hide(SOFTER, 0.6), H.smooth((0.0105 - on) / 0.0006));
      m = tone(m, 1 - 0.6 * near(on - 0.0103, 0.0006, 0.0010));
      // A seam up each side and one behind.
      const side = Math.abs(Math.min(x, 1 - x) - 0.30) * ROUND_M, low = H.smooth((0.62 - y) / 0.02);
      if (low > 0) m = mix(m, sewn(sewn(m, side - 0.0013, y * 0.3), side + 0.0013, y * 0.3), low);
      for (const e of eyelets) {
        const dx = ((x - e.x) % 1 + 1.5) % 1 - 0.5, d = Math.hypot(dx * e.wide, (y - e.y) * e.tall);
        if (d < 0.008) m = mix(mix(m, BRASS, near(d, 0.0036, 0.0003)), PAINT.gap, near(d, 0.0017, 0.0003));
      }
      return m;
    }
    if (part === 'toe') {
      const r = y * 12, m = mix(hide(HIDE, 1.3), PAINT.gap, 0.8 * H.smooth((1.1 - r) / 0.5));
      return sewn(sewn(m, (r - 3.45) * 0.0062, x * ROUND_M), (r - 3.85) * 0.0062, x * ROUND_M);
    }
    if (part === 'sole') {
      const r = y * 10, welt = tone(HIDE, 0.62 + 0.2 * grain);
      let m = mix(welt, tone(RUBBER, 1.15 + 0.5 * grain), H.smooth((r - 2.75) / 0.12));
      m = mix(m, THREAD, 0.9 * near(r - 0.85, 0.28, 0.1) * near(((x * 150) % 1) - 0.5, 0.33, 0.08));
      m = mix(m, PAINT.gap, 0.8 * near(r - 2.85, 0.10, 0.1));
      return mix(m, PAINT.gap, 0.8 * near(((x * 46) % 1) - 0.5, 0.13, 0.05) * H.smooth((r - 7.3) / 0.2));
    }
    const [a, b] = [(x * 2 - 1) * ROOM, (y * 2 - 1) * ROOM], h = half[part];
    if (part === 'tread') {
      const bar = near((((a * h[0] * 1000) / 11 - Math.abs(b) * 1.1) % 1 + 1) % 1 - 0.5, 0.30, 0.05);
      return tone(RUBBER, 0.45 + 0.75 * bar + 0.3 * grain);
    }
    // The cup round the heel: how far a place of it is from its edge.
    const [ax, by] = [Math.abs(a) ** 4, Math.abs(b) ** 4], edge = (1 - (ax + by) ** 0.25) * ((ax * h[0] + by * h[1]) / (ax + by || 1)), along = Math.atan2(b, a) * 0.055;
    const m = mix(hide(HIDE, 1.2), PAINT.gap, 0.8 * H.smooth((-0.0005 - edge) / 0.0003));
    return sewn(sewn(m, edge - 0.0042, along), edge - 0.0068, along);
  };
}

function painter(which, made) {
  if (which === 'work_boot') return leather(made);
  const place = PLACE[which], half = Object.fromEntries(made.shape.pieces.filter((p) => p.half).map((p) => [p.part, p.half]));
  // What lies at each texel of the glove's cloth: where on the hand it is, for the paint to ask.
  const map = new Array(made.cloth.length ? SIZE * SIZE : 0);
  for (const t of made.cloth) {
    const [a, b, c] = t.map((q) => q.uv.map((x) => x * SIZE)), area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]), lo = [0, 1].map((k) => Math.floor(Math.min(a[k], b[k], c[k]) - 2)), hi = [0, 1].map((k) => Math.ceil(Math.max(a[k], b[k], c[k]) + 2));
    for (let y = lo[1]; y <= hi[1]; y++) for (let x = lo[0]; x <= hi[0]; x++) {
      const p = [x + 0.5, y + 0.5], w1 = ((p[0] - a[0]) * (c[1] - a[1]) - (p[1] - a[1]) * (c[0] - a[0])) / area, w2 = ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / area, w = [1 - w1 - w2, w1, w2], out = -Math.min(...w, 0), i = y * SIZE + x;
      if (!(out < 0.5) || x < 0 || y < 0 || x >= SIZE || y >= SIZE || (map[i] && map[i].out <= out)) continue;
      map[i] = { out, p: t.reduce((s, q, k) => add(s, mul(q.p, w[k])), [0, 0, 0]), n: suit.norm(t.reduce((s, q, k) => add(s, mul(q.n, w[k])), [0, 0, 0])) };
    }
  }
  return (u, v) => {
    const spread = noise(u * 9, v * 9) * 0.5 + noise(u * 37, v * 37) * 0.3 + noise(u * 150, v * 150) * 0.2 - 0.5;
    const worn = (m, k) => ({ ...tone(m, 1 + 0.10 * spread), rough: H.clamp(m.rough * (1 + k * spread), 0.03, 1) });
    const weave = 0.86 + 0.14 * Math.sin(u * SIZE * 1.1) * Math.sin(v * SIZE * 1.1);
    const [part, at] = Object.entries(place).find(([, [a, b, c, d]]) => u >= a - 0.006 && u <= c + 0.006 && v >= b - 0.006 && v <= d + 0.006) || [];
    if (!part) return PAINT.cloth;
    const x = (u - at[0]) / (at[2] - at[0]), y = (v - at[1]) / (at[3] - at[1]);
    if (which === 'work_glove') {
      // A canvas back and cuff; leather on the palm, the thumb, the fingertips and across the knuckles, dark where it is used most.
      const { hide, sewn, grain } = leatherAt(u, v), thread = 0.72 + 0.28 * Math.sin(u * SIZE * 1.1) * Math.sin(v * SIZE * 1.1), canvas = tone(CANVAS, thread * (1 + 0.25 * grain + 0.25 * spread));
      if (part === 'ring') return sewn(sewn(hide(BUCK, 0.6), (y - 0.38) * 0.018, x * 0.2), (y - 0.68) * 0.018, x * 0.2);
      if (part === 'cowl') return sewn(sewn(mix(canvas, hide(BUCK, 0.6), H.smooth((0.17 - y) / 0.01)), (y - 0.13) * 0.055, x * 0.24), (y - 0.10) * 0.055, x * 0.24);
      const t = map[Math.min(Math.floor(v * SIZE), SIZE - 1) * SIZE + Math.min(Math.floor(u * SIZE), SIZE - 1)];
      if (!t) return canvas;
      const a = made.shape.about(t.p, t.n), on = a.d < 0.016 && a.high < -0.02, under = (on ? -a.side : -a.back) + 0.05, along = a.k + a.t;
      // How far inside the leather a place is, metres: under the hand, past a finger's last joint, on the knuckles.
      const inside = a.f === 0 && on ? 0.01 : Math.max(under * 0.010, on ? (along - 1.75) * a.long : -1, a.f > 0 ? 0.011 - Math.abs(a.high + 0.082) : -1);
      const skin = hide(tone(BUCK, 1 - 0.45 * H.smooth((under - 0.25) / 0.3) * (0.35 + 1.1 * noise(u * 19, v * 19))), 1);
      let m = mix(canvas, skin, H.smooth((inside + 0.0003) / 0.0006));
      m = tone(m, 1 - 0.45 * near(inside + 0.0006, 0.0003, 0.0009));
      if (a.f > 0 || !on) m = sewn(m, inside - 0.0024, t.p[0] + t.p[2]);
      return m;
    }
    if (part === 'ring') {
      let m = worn(PAINT.metal, 0.7);
      m = mix(m, PAINT.gap, near(y - 0.5, 0.06, 0.03));
      return mix(m, PAINT.line, near(Math.min(Math.abs(x - 0.5), x, 1 - x), 0.012, 0.0015) * near(y - 0.70, 0.07, 0.02));
    }
    if (part === 'cowl') return tone(worn(PAINT.cloth, 0.3), weave * (1 + 1.8 * near(y - 0.30, 0.02, 0.012) * near(((x * 90) % 1) - 0.5, 0.28, 0.08)));
    if (part === 'cloth') {
      const t = map[Math.min(Math.floor(v * SIZE), SIZE - 1) * SIZE + Math.min(Math.floor(u * SIZE), SIZE - 1)];
      let m = tone(worn(PAINT.cloth, 0.3), weave);
      if (!t) return m;
      const a = made.shape.about(t.p, t.n), on = a.d < 0.016 && a.high < -0.02, joint = Math.min(a.t, 1 - a.t) * a.long;
      // Palm and finger pads: rubber with small raised dots; over the joints the cloth is ribbed, and a seam runs down each finger's side.
      const palm = H.smooth(((on ? -a.side : -a.back) - 0.12) / 0.12), dots = near(Math.hypot(((u * 150) % 1) - 0.5, ((v * 150) % 1) - 0.5), 0.22, 0.14);
      m = mix(m, tone(worn(RUBBER, 0.4), 0.8 + 0.9 * dots), palm * H.smooth((-0.004 - a.high) / 0.002));
      if (on) {
        const along = a.t * a.long * 1000;
        if (a.k < 2 || a.t < 0.4) m = tone(m, 1 + near(joint, 0.0040, 0.001) * H.smooth((a.side - 0.1) / 0.2) * 0.9 * Math.sin(along * 3.9));
        m = tone(m, 1 - 0.5 * near(a.side - 0.02, 0.05, 0.03));
      }
      return m;
    }
    if (part === 'upper') {
      const top = near(Math.min(x, 1 - x), 0.13, 0.05), rib = (a, b) => H.smooth((y - a) / 0.02) * H.smooth((b - y) / 0.02);
      let m = tone(worn(SOFT, 0.4), 0.93 + 0.07 * weave);
      m = tone(m, 1 + 0.55 * top * (rib(0.16, 0.50) + rib(0.72, 0.85)) * Math.sin(y * 460));
      // A seam down each side with its stitches.
      const side = Math.abs(Math.min(x, 1 - x) - 0.27);
      m = tone(m, 1 - 0.55 * near(side, 0.0012, 0.0008));
      return tone(m, 1 + 1.5 * near(side - 0.006, 0.0010, 0.0006) * near(((y * 110) % 1) - 0.5, 0.27, 0.08));
    }
    if (part === 'toe') {
      const r = y * 12;
      let m = mix(worn(PAINT.shell, 0.8), PAINT.gap, H.smooth((1.3 - r) / 0.3));
      return mix(m, worn(PAINT.line, 0.5), near(r - 3.42, 0.13, 0.05));
    }
    if (part === 'sole') {
      const r = y * 10;
      let m = mix(worn(PAINT.shell, 0.8), worn(PAINT.line, 0.5), H.smooth((r - 5.6) / 0.15));
      m = mix(m, worn(RUBBER, 0.4), H.smooth((r - 7.4) / 0.15));
      m = mix(m, PAINT.gap, 0.8 * near(((x * 72) % 1) - 0.5, 0.12, 0.05) * H.smooth((r - 8.5) / 0.2));
      return mix(m, PAINT.gap, 0.7 * near(r - 0.9, 0.12, 0.1));
    }
    const [a, b] = [(x * 2 - 1) * ROOM, (y * 2 - 1) * ROOM], h = half[part];
    if (part === 'tread') {
      const bar = near(((a * h[0] * 1000) / 9 - Math.abs(b) * 1.1) % 1 === 0 ? 0 : ((((a * h[0] * 1000) / 9 - Math.abs(b) * 1.1) % 1) + 1) % 1 - 0.5, 0.30, 0.05);
      return tone(worn(RUBBER, 0.4), 0.45 + 0.75 * bar);
    }
    // A plate: how far a place of it is from its edge.
    const n = { back: 5, finger: 3.6, heel: 4, instep: 3.6 }[part], [ax, by] = [Math.abs(a) ** n, Math.abs(b) ** n], edge = (1 - (ax + by) ** (1 / n)) * ((ax * h[0] + by * h[1]) / (ax + by || 1));
    let m = mix(worn(PAINT.shell, 0.8), PAINT.gap, H.smooth((-0.0005 - edge) / 0.0003));
    if (part === 'finger') return m;
    m = mix(m, worn(PAINT.line, 0.5), near(edge - 0.0036, 0.00055, 0.0002));
    if (part === 'back') {
      // Three slots before the knuckles, two screws at the wrist.
      for (const k of [0.40, 0.52, 0.64]) m = mix(m, PAINT.gap, near((a - k) * h[0], 0.0008, 0.0002) * near(b, 0.42, 0.01));
      const screw = Math.hypot((a + 0.70) * h[0], (Math.abs(b) - 0.60) * h[1]);
      m = mix(mix(m, PAINT.gap, near(screw, 0.0020, 0.0002)), PAINT.metal, near(screw, 0.0014, 0.0002));
    }
    if (part === 'instep') for (const k of [-0.25, 0, 0.25]) m = mix(m, PAINT.gap, near((a - k) * h[0], 0.0007, 0.0002) * near(b, 0.45, 0.01));
    return m;
  };
}

// ── The files ───────────────────────────────────────────────────────
const ron = (rows) => `// GENERATED by scripts/gen-gloves-boots.js: never edit by hand, change the converter and run it again
// (docs/design/bodies-from-bones.md, "Gloves and boots"). The sealed suit's gloves and boots, and leather ones for work, each a garment like those of garments.ron.
(
    garments: [
${rows.join('')}    ],
)
`;
const note = (files, made) => `# The sealed suit's gloves and boots, and work gloves and work boots

GENERATED by \`scripts/gen-gloves-boots.js\` (\`scripts/lib/limb-shape.js\`). Our own shape and paint, bound to MakeHuman's base mesh (CC0).
${made.map((m) => `- ${m.id}: ${m.points} bound points, ${m.drawn} vertices, ${m.triangles} triangles; picture ${SIZE} (colour ${m.psnr.colour} dB, coat ${m.psnr.normal} dB).`).join('\n')}

${files.map(([r, b]) => `- \`${r}\` \`${G.sha256(b)}\``).join('\n')}
`;

function makeAll() {
  const files = [], made = [], rows = [];
  for (const { id, kind, shape, covers, tags } of GARMENTS) {
    const part = make(shape), { colour, coat } = G.picture(painter(shape, part), SIZE), { dds, psnr } = texture.encodeHalves(colour, coat, SIZE, false);
    files.push([`${DIR}/${id}.bin`, G.bin(part)], [`${DIR}/${id}.dds`, dds]);
    rows.push(G.row({ id, kind, dir: DIR, size: SIZE, colour: G.meanColour(part, colour, SIZE), covers, tags }));
    made.push({ id, points: part.points.length, drawn: part.drawn.length, triangles: part.faces.length, hidden: part.hidden.length, psnr });
  }
  files.push([RON, Buffer.from(ron(rows))]);
  files.push([NOTE, Buffer.from(note(files, made))]);
  return { files, made };
}

if (require.main === module) G.main('scripts/gen-gloves-boots.js', "the gloves' and boots' files", NOTE, makeAll);
module.exports = { DIR, RON, NOTE, GARMENTS, SIZE, make, painter };
