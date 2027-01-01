// THE SHAPE OF A LAB COAT (docs/design/bodies-from-bones.md, "A lab coat"): trunk and sleeves cut from MakeHuman's base mesh, let out and
// evened until they hang as loose cloth does; below the waist a skirt to the middle of the thigh over MakeHuman's own hidden skirt points,
// which follow every body; a collar that stands. Used by scripts/gen-coat.js; lengths in metres, on the raw base mesh.
'use strict';
const S = require('./suit-shape.js');
const P = require('./pack-shape.js');
const { sub, add, mul, dot, len, norm, cross } = S;
const { clamp, smooth, lerp } = P;

/** The waist, where the trunk ends and the skirt begins; the skirt's hem; the line both go round, ahead of the spine. */
const WAIST = 1.000, HEM = 0.575, AXIS = 0.035;
/** How far it stands off the body at the least: the trunk, a sleeve. */
const EASE = { trunk: 0.014, sleeve: 0.0115 };
/** How many points on, each way, a point of the trunk takes its hold from (half a step to its neighbours each time). */
const GOES_WITH = 6;
const SKIRT_ROWS = 20, COLLAR_ROWS = [[0.000, 0.0042], [0.010, 0.0048], [0.021, 0.0056], [0.031, 0.0064], [0.0335, 0.0054], [0.0325, 0.0042], [0.020, 0.0034]];
/** MakeHuman's "helper-skirt" in its base.obj: a skirt nobody sees, from the waist to the ankles. */
const SKIRT = [18002, 18721];

const turnOf = (p) => Math.atan2(p[0], p[2] - AXIS);
const wide = (p) => Math.hypot(p[0], p[2] - AXIS);

/** How a garment is cut: how far down it goes and in how many rows, how far off the body it hangs, its collar, its folds, and how long a
 * ribbed band draws it in at the hem and the cuffs (none on a coat). Its sleeve: to the wrist, or so much of the way from the shoulder to
 * the elbow. Its neckline: how wide round the neck, and how much lower in front. How fast it may draw in from the chest down to the
 * waist, metres of width a metre, and widen below it, metres a row. And how many rows of the skirt, from the hem up, have a lining (one sees inside a wide skirt from below). */
const COAT = { hem: HEM, rows: SKIRT_ROWS, ease: EASE, collar: COLLAR_ROWS, flutes: 0.0075, folds: 0.0032, narrows: 0.90, band: 0, sleeve: null, neckline: [0.071, 0.30], draws_in: 0.11, widens: 0.012, lining: 0 };

/** The coat: `points` ({ p, w: Map of base vertex to share }), its faces by part, and the loops its edges are. */
function make(src, cut_given = COAT) {
  const { X, faces, region, joint } = src, cut_as = { ...COAT, ...cut_given };
  // ── Trunk and sleeves: the body's faces inside the edges, cut along them ──
  const neck = add(joint('neck01'), [0, -0.004, 0.012]), cut = [];
  for (const [s, side] of [['L', 1], ['R', -1]]) {
    const wrist = joint(`wrist.${s}`), elbow = joint(`lowerarm01.${s}`), shoulder = joint(`upperarm01.${s}`);
    if (cut_as.sleeve) { cut.push({ side, at: add(mul(shoulder, 1 - cut_as.sleeve), mul(elbow, cut_as.sleeve)), n: norm(sub(shoulder, elbow)) }); continue; }
    const up = norm(sub(elbow, wrist)); cut.push({ side, at: add(wrist, mul(up, 0.004)), n: up });
  }
  const inside = X.map((p, v) => {
    const r = region(v);
    if (!r || ['head', 'scalp', 'feet', 'shins'].includes(r)) return -1;
    if (cut_as.sleeve && ['hands', 'forearms'].includes(r)) return -1;
    if (r === 'hands') { const c = cut[p[0] > 0 ? 0 : 1]; return Math.max(-1, Math.min(dot(sub(p, c.at), c.n), 1)); }
    let d = Math.min(1, p[1] - WAIST);
    // (The neck's edge: a ring that is lower in front.)
    d = Math.min(d, Math.hypot((p[0] - neck[0]) * 1.06, (p[1] - neck[1]) * 1.0 + cut_as.neckline[1] * (p[2] - neck[2]), (p[2] - neck[2]) * 0.98) - cut_as.neckline[0]);
    if (r === 'neck' && p[1] > neck[1] + 0.02) return -1;
    if (r === 'forearms' || (cut_as.sleeve && r === 'upper_arms')) { const c = cut[p[0] > 0 ? 0 : 1]; d = Math.min(d, dot(sub(p, c.at), c.n)); }
    return d;
  });
  const points = [], key = new Map(), tris = [];
  const put = (w) => { const k = [...w].map(([v, x]) => `${v}:${x.toFixed(5)}`).join(); if (!key.has(k)) { key.set(k, points.length); points.push({ w, p: [...w].reduce((s, [v, x]) => add(s, mul(X[v], x)), [0, 0, 0]) }); } return key.get(k); };
  for (const quad of faces) for (let i = 2; i < quad.length; i++) {
    const t = [quad[0][0], quad[i - 1][0], quad[i][0]];
    if (t.every((v) => inside[v] <= 0)) continue;
    const poly = [];
    t.forEach((v, k) => {
      const q = t[(k + 1) % 3];
      if (inside[v] > 0) poly.push(put(new Map([[v, 1]])));
      if ((inside[v] > 0) !== (inside[q] > 0)) { const [a, b] = v < q ? [v, q] : [q, v], x = clamp(inside[a] / (inside[a] - inside[b]), 0.02, 0.98); poly.push(put(new Map([[a, 1 - x], [b, x]]))); }
    });
    const arm = t.filter((v) => ['upper_arms', 'forearms', 'hands'].includes(region(v))).length >= 2;
    for (let k = 2; k < poly.length; k++) tris.push({ t: [poly[0], poly[k - 1], poly[k]], part: arm ? (X[t[0]][0] > 0 ? 'left' : 'right') : 'trunk' });
  }
  const skin = points.map((q) => q.p), near = points.map(() => new Set()), count = new Map();
  for (const { t } of tris) for (let k = 0; k < 3; k++) { const a = t[k], b = t[(k + 1) % 3]; near[a].add(b); near[b].add(a); const e = a < b ? `${a},${b}` : `${b},${a}`; count.set(e, (count.get(e) || 0) + 1); }
  // Its edges, each a loop in the order its faces go round.
  const next = new Map();
  for (const { t } of tris) for (let k = 0; k < 3; k++) { const a = t[k], b = t[(k + 1) % 3]; if (count.get(a < b ? `${a},${b}` : `${b},${a}`) === 1) next.set(a, b); }
  const loops = [];
  for (const seen = new Set(); ;) { const from = [...next.keys()].find((v) => !seen.has(v)); if (from === undefined) break; const l = []; for (let v = from; !seen.has(v); v = next.get(v)) { seen.add(v); l.push(v); } loops.push(l); }
  const middle = (l) => mul(l.reduce((s, v) => add(s, skin[v]), [0, 0, 0]), 1 / l.length);
  const named = {};
  for (const l of loops) { const m = middle(l); named[Math.abs(m[0]) > 0.15 ? (m[0] > 0 ? 'left' : 'right') : m[1] > 1.3 ? 'neck' : 'waist'] = l; }
  const on_cuff = new Set([...named.left, ...named.right]), beside = new Map();
  for (const l of loops) l.forEach((v, i) => beside.set(v, [l.at(i - 1), l[(i + 1) % l.length]]));

  // ── Let out, and hung: no narrower than what is above it, less a little ──
  const hull = P.torso({ X, faces, region }), arms = P.skinOf({ X, faces, region }, ['upper_arms', 'forearms', 'hands']), all = hull.concat(arms);
  const sleeve = points.map(() => 0), counted = points.map(() => 0);
  for (const { t, part } of tris) for (const v of t) { counted[v]++; if (part !== 'trunk') sleeve[v]++; }
  const armish = sleeve.map((n, v) => n / counted[v]);
  const cuffs = points.map((q, v) => (cut_as.band && armish[v] > 0.5 ? smooth((dot(sub(q.p, cut[q.p[0] > 0 ? 0 : 1].at), cut[q.p[0] > 0 ? 0 : 1].n) - cut_as.band * 0.7) / (cut_as.band * 0.6)) : 1));
  const ease = (v) => lerp(cut_as.ease.trunk, cut_as.ease.sleeve, armish[v]) * lerp(0.45, 1, cuffs[v]);
  let at = points.map((q, v) => add(q.p, mul(P.over(all, q.p).n, ease(v) + 0.002)));
  const TURNS = 72, UP = 24, hang = Array.from({ length: UP + 1 }, () => new Float64Array(TURNS)), top = 1.27;
  for (const b of hull) if (b.p[1] > 0.84 && b.p[1] < top + 0.02) { const r = clamp(Math.floor((b.p[1] - 0.84) / (top - 0.84) * UP), 0, UP), c = Math.floor((turnOf(b.p) / (2 * Math.PI) + 1) % 1 * TURNS); for (const d of [-1, 0, 1]) hang[r][(c + d + TURNS) % TURNS] = Math.max(hang[r][(c + d + TURNS) % TURNS], wide(b.p) + cut_as.ease.trunk); }
  for (let pass = 0; pass < 8; pass++) for (let r = 0; r <= UP; r++) hang[r] = hang[r].map((x, c) => (x + hang[r][(c + 1) % TURNS] + hang[r][(c + TURNS - 1) % TURNS]) / 3);
  for (let r = UP - 1; r >= 0; r--) hang[r] = hang[r].map((x, c) => Math.max(x, hang[r + 1][c] - cut_as.draws_in * (top - 0.84) / UP));
  const hangs = (p) => { const y = clamp((p[1] - 0.84) / (top - 0.84)) * UP, c = ((turnOf(p) / (2 * Math.PI) + 1) % 1) * TURNS, r0 = Math.min(Math.floor(y), UP - 1), c0 = Math.floor(c) % TURNS, k = y - r0, m = c - Math.floor(c), get = (r) => lerp(hang[r][c0], hang[r][(c0 + 1) % TURNS], m); return lerp(get(r0), get(r0 + 1), k); };
  for (let pass = 0; pass < 26; pass++) {
    at = at.map((p, v) => {
      const o = beside.get(v), ring = o || [...near[v]], m = mul(ring.reduce((s, k) => add(s, at[k]), [0, 0, 0]), 1 / ring.length);
      let q = add(mul(p, 0.5), mul(m, 0.5));
      if (armish[v] < 0.01 && q[1] < top) { const r = hangs(q), k = wide(q); if (k < r) q = [q[0] * r / k, q[1], AXIS + (q[2] - AXIS) * r / k]; }
      const high = P.over(all, q);
      if (high.high < ease(v)) q = add(q, mul(high.n, ease(v) - high.high));
      if (named.waist.includes(v)) q[1] = WAIST;
      // (A cuff ends in one plane.)
      if (on_cuff.has(v)) { const c = cut[q[0] > 0 ? 0 : 1]; q = sub(q, mul(c.n, dot(sub(q, c.at), c.n))); }
      return q;
    });
  }
  // Folds: across the inside of the elbow, and from the armpits down.
  const elbow = ['L', 'R'].map((s) => joint(`lowerarm01.${s}`));
  at = at.map((p, v) => {
    if (beside.has(v)) return p;
    const e = elbow[p[0] > 0 ? 0 : 1], along = norm(sub(joint(`wrist.${p[0] > 0 ? 'L' : 'R'}`), e)), t = dot(sub(p, e), along), fold = armish[v] * Math.exp(-((t / 0.055) ** 2)) * cut_as.folds * Math.sin(t * 2 * Math.PI / 0.034 + 3 * P.wave(p[2] * 3, p[1]));
    return fold ? add(p, mul(P.over(arms, p).n, fold)) : p;
  });
  at.forEach((p, v) => { points[v].p = p; });
  // Each point of the trunk goes with the body round it, some centimetres across, and not with the one point under it: every figure sets
  // those a little otherwise, and the base mesh's own small shape stayed in the cloth, as a fold under a man's chest and a ring at its
  // tips (5 mm off a smooth curve, seen 2027-01-01). The neck's edge, the waist's and the sleeves keep their own.
  let rows = points.map((q) => q.w);
  for (let pass = 0; pass < GOES_WITH; pass++) rows = rows.map((w, v) => {
    const k = beside.has(v) ? 0 : 0.5 * (1 - armish[v]);
    return k ? S.combine([[{ w, d: [0, 0, 0] }, 1 - k], ...[...near[v]].map((o) => [{ w: rows[o], d: [0, 0, 0] }, k / near[v].size])]).w : w;
  });
  rows.forEach((w, v) => {
    const kept = [...w].filter(([, x]) => x > 0.004), all = kept.reduce((t, [, x]) => t + x, 0);
    points[v].w = new Map(kept.map(([b, x]) => [b, x / all]));
  });

  // ── The skirt: row under row from the waist's loop, over MakeHuman's own ──
  const hidden = []; for (let v = SKIRT[0]; v <= SKIRT[1]; v++) hidden.push({ v, p: X[v], n: [0, 1, 0] });
  const waist = named.waist, reach = (turn, y) => { let low = null; for (const b of hidden) { const d = Math.abs(((turnOf(b.p) - turn + 3 * Math.PI) % (2 * Math.PI)) - Math.PI) * 0.17, e = Math.abs(b.p[1] - y), k = Math.exp(-((d / 0.022) ** 2) - ((e / 0.022) ** 2)); if (k > 1e-4) { low = low || [0, 0]; low[0] += k * wide(b.p); low[1] += k; } } return low ? low[0] / low[1] : 0; };
  const flute = (turn, k) => cut_as.flutes * k ** 1.5 * (Math.sin(turn * 7 + 0.8) + 0.5 * Math.sin(turn * 11 + 2.6) + 0.35 * Math.sin(turn * 17));
  const skirt = [waist];
  let last = waist.map((v) => wide(points[v].p));
  for (let r = 1; r <= cut_as.rows; r++) {
    const y = lerp(WAIST, cut_as.hem, r / cut_as.rows), k = r / cut_as.rows, banded = cut_as.band ? 1 - smooth((y - cut_as.hem - cut_as.band * 0.7) / (cut_as.band * 0.6)) : 0;
    let radius = waist.map((v, i) => Math.max(reach(turnOf(points[v].p), y) * lerp(1, cut_as.narrows, smooth((k - 0.25) / 0.75)) + lerp(0.016, 0.012, banded), last[i] - lerp(0.0035, 0.010, banded)));
    for (let pass = 0; pass < 3; pass++) radius = radius.map((x, i) => (x * 2 + radius.at(i - 1) + radius[(i + 1) % radius.length]) / 4);
    // Cloth spans what it goes round: no hollow between two places that carry it.
    const turns = waist.map((v) => turnOf(points[v].p));
    radius = spanning(turns, radius);
    radius = radius.map((x, i) => Math.min(x, last[i] + cut_as.widens));
    last = radius;
    skirt.push(waist.map((v, i) => {
      const turn = turnOf(points[v].p), x = radius[i] + flute(turn, k), p = [Math.sin(turn) * x, y, AXIS + Math.cos(turn) * x];
      points.push({ p, w: shares(hidden, p, 6, 0.030) });
      return points.length - 1;
    }));
  }
  // (So that it does not change its hold all at once: the first rows go over from the trunk's own places to the skirt's.)
  for (let r = 1; r <= Math.min(6, cut_as.rows); r++) skirt[r].forEach((q, i) => { points[q].w = S_mix(points[waist[i]].w, points[q].w, smooth(r / 7)); });

  // ── The collar: the neck's loop goes up the neck, over and a little down inside ──
  const nape = P.skinOf({ X, faces, region }, ['neck', 'torso', 'head']), ring = named.neck, turnsOf = ring.map((v) => Math.atan2(points[v].p[0] - neck[0], points[v].p[2] - neck[2]));
  const collar = [ring];
  const foot = ring.map((v) => points[v].p);
  for (const [up, off] of cut_as.collar.slice(1)) collar.push(ring.map((v, i) => {
    // (Open a finger's width in front, so that it has two corners.)
    const way = norm([foot[i][0] - neck[0], 0, foot[i][2] - neck[2]]);
    let p = add(add(foot[i], [0, up * 0.95, 0]), mul(way, -up * 0.32));
    for (let pass = 0; pass < 3; pass++) { const o = P.over(nape, p); if (o.high < off) p = add(p, mul(norm([o.n[0], o.n[1] * 0.2, o.n[2]]), off - o.high)); }
    points.push({ p, w: shares(nape, p, 6, 0.018) });
    return points.length - 1;
  }));
  // Each edge turned in: a step inwards and back up inside.
  const lip = (loop, way, deep) => [0.35, 1].map((k) => loop.map((v) => { const p = add(points[v].p, add(mul(way(v), deep * k), mul(inward(v), 0.0022))); points.push({ p, w: points[v].w }); return points.length - 1; }));
  const inward = (v) => { const p = points[v].p, arm = on_cuff.has(v); if (!arm) return norm([-p[0], 0, AXIS - p[2]]); const c = middleOf(named[p[0] > 0 ? 'left' : 'right'], points); return norm(sub(c, p)); };
  const lips = { waist: lip(skirt.at(-1), () => [0, 1, 0], 0.014) };
  for (const [side, c] of [['left', cut[0]], ['right', cut[1]]]) lips[side] = lip(named[side], () => c.n, 0.016);
  // The lining: the skirt's own rows again, a few millimetres inside, from the turned hem up.
  const lining = [lips.waist.at(-1)];
  for (let r = cut_as.rows - 1; r >= cut_as.rows - cut_as.lining; r--) if (points[skirt[r][0]].p[1] > points[lining.at(-1)[0]].p[1] + 0.004) lining.push(skirt[r].map((v) => { points.push({ p: add(points[v].p, mul(inward(v), 0.0035)), w: points[v].w }); return points.length - 1; }));
  return { points, tris, skirt, lining, collar, lips, loops: named, neck, turnsOf, cut, hem: cut_as.hem };
}
/** Lay a coat's trunk, its skirt, its sleeves and their turned edges on a picture: the trunk once round from behind and from `high` down, a
 * sleeve once round from below and `arm` metres down it. */
function lay(src, coat, { bound, draw, faces }, uvOf, { high, arm }) {
  const { joint } = src, at = (v) => coat.points[v].p;
  const known = new Map();
  const corner = (v, uv) => { const k = `${v}:${uv[0].toFixed(4)}:${uv[1].toFixed(4)}`; if (!known.has(k)) known.set(k, draw(bound[v], uv)); return known.get(k); };
  const round = (p) => turnOf(p) / (2 * Math.PI) + 0.5;
  const arms = ['L', 'R'].map((s) => ({ a: joint(`upperarm01.${s}`), b: joint(`lowerarm01.${s}`), c: joint(`wrist.${s}`) }));
  /** A place on a sleeve: once round it from below (both arms alike), and metres down it. */
  const down = (p) => {
    const m = arms[p[0] > 0 ? 0 : 1], first = norm(sub(m.b, m.a)), second = norm(sub(m.c, m.b)), long = len(sub(m.b, m.a)), t = dot(sub(p, m.b), second);
    const along = norm(add(mul(first, smooth(0.5 - t / 0.08)), mul(second, smooth(0.5 + t / 0.08)))), from = t < 0 ? add(m.a, mul(first, dot(sub(p, m.a), first))) : add(m.b, mul(second, t));
    const r = sub(p, from), up = norm(sub([0, 1, 0], mul(along, along[1]))), ahead = cross(along, up), front = ahead[2] < 0 ? mul(ahead, -1) : ahead;
    return [Math.atan2(dot(r, front), dot(r, up)) / (2 * Math.PI) + 0.5, t < 0 ? dot(sub(p, m.a), first) : long + t];
  };
  const sewn = (t, part) => {
    const uv = t.map((v) => (part === 'body' ? [round(at(v)), (high - at(v)[1]) / (high - coat.hem)] : (([u, m]) => [u, m / arm])(down(at(v)))));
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
  rows(coat.lining, (t) => sewn(t, 'body'));
  for (const side of ['left', 'right']) rows([coat.loops[side], ...coat.lips[side]], (t) => sewn(t, 'sleeve'));
  {
    const n = coat.collar[0].length, d = coat.collar.map((row, r) => Array.from({ length: n + 1 }, (_, i) => draw(bound[row[i % n]], uvOf('collar', i / n, r / (coat.collar.length - 1)))));
    for (let r = 1; r < d.length; r++) for (let i = 0; i < n; i++) faces.push({ part: 'collar', t: [d[r - 1][i + 1], d[r - 1][i], d[r][i]] }, { part: 'collar', t: [d[r - 1][i + 1], d[r][i], d[r][i + 1]] });
    rows(coat.collar.slice(0, 5), (t) => solid.push(t));
  }
  return { solid, down };
}
/** A PLEATED SKIRT: a band round the waist, and from it rows of points over MakeHuman's own hidden skirt to `hem`, in `pleats` folds that
 * deepen downward. `rows`: rings of points ({ p, w }) from the band's upper edge down; `tall`: how high the band is. */
function pleated(src, { top, tall, hem, pleats, each, rows, flare, deep }) {
  const { X, faces, region } = src, body = P.skinOf({ X, faces, region }, ['torso', 'hips', 'thighs', 'shins']), hidden = [];
  for (let v = SKIRT[0]; v <= SKIRT[1]; v++) hidden.push({ v, p: X[v], n: [0, 1, 0] });
  const n = pleats * each, turns = Array.from({ length: n }, (_, i) => (i / n) * 2 * Math.PI - Math.PI), apart = (a, b) => Math.abs(((a - b + 3 * Math.PI) % (2 * Math.PI)) - Math.PI);
  const far = (from, turn, y, high) => { let s = 0, all = 0; for (const b of from) { const k = Math.exp(-((apart(turnOf(b.p), turn) * 0.17 / 0.022) ** 2) - (((b.p[1] - y) / high) ** 2)); if (k > 1e-4) { s += k * wide(b.p); all += k; } } return all ? s / all : 0; };
  const even = (r, times) => { for (let pass = 0; pass < times; pass++) r = r.map((x, i) => (x * 2 + r.at(i - 1) + r[(i + 1) % n]) / 4); return r; };
  // (The furthest place of the body near a turn and a height: what cloth goes over.)
  const most = (turn, y, high) => body.reduce((m, b) => (Math.abs(b.p[1] - y) < high && apart(turnOf(b.p), turn) < 0.11 ? Math.max(m, wide(b.p) * Math.cos(apart(turnOf(b.p), turn))) : m), 0);
  const on = (y) => spanning(turns, even(turns.map((t) => most(t, y, 0.016)), 6)).map((x) => x + 0.0055);
  const ring = (radius, y, hold) => radius.map((x, i) => { const p = [Math.sin(turns[i]) * x, y, AXIS + Math.cos(turns[i]) * x]; return { p, w: hold(p) }; });
  const trunk = (p) => shares(body, p, 6, 0.018), cloth = (p) => shares(hidden, p, 6, 0.030), list = [];
  // (The band: turned in above, flat outside, and a little over the folds below it.)
  for (const [y, more] of [[-0.010, -0.0026], [-0.001, -0.0020], [0, -0.0008], [-0.0016, 0.0008], [-tall * 0.5, 0.0010], [-tall + 0.0014, 0.0008], [-tall, -0.0004]]) list.push(ring(on(top + Math.min(y, 0)).map((x) => x + more), top + y, trunk));
  const banded = list.length;
  let last = on(top - tall).map((x) => x - 0.0015);
  for (let r = 0; r <= rows; r++) {
    const k = r / rows, y = lerp(top - tall + 0.003, hem, k), fall = (top - tall - hem) / rows;
    // (Round the hips it goes over them, and from there on it falls wider and wider.)
    let radius = spanning(turns, even(turns.map((t, i) => Math.max(most(t, y, 0.024) + lerp(0.0060, 0.0105, smooth((k - 0.12) * 5)) + deep * 0.55 * smooth((k - 0.10) * 2.2), last[i] + (r ? flare * fall * smooth((k - 0.12) * 3) : 0))), 3));
    last = radius;
    // (Down to the widest of the hips it goes with the skin it lies on, and only from there on with both legs: with half of it on the legs at
    // the small of the back, the hips came 11 mm out of it standing still, measured 2027-01-01.)
    // A fold: its face lies out, and its edge goes back in under the next one's.
    const fold = (i) => { const u = (i % each) / each; return u < 0.72 ? u / 0.72 : 1 - (u - 0.72) / 0.28; };
    list.push(ring(radius.map((x, i) => x + deep * smooth((k - 0.10) * 2.2) * (0.35 + 0.65 * k) * (fold(i) - 0.55)), y, (p) => S_mix(trunk(p), cloth(p), smooth((k - 0.20) / 0.40))));
  }
  const inner = list.at(-1).map((q) => ({ p: [q.p[0] * 0.988, hem + 0.010, AXIS + (q.p[2] - AXIS) * 0.988], w: q.w }));
  list.push(inner);
  return { rows: list, banded, turns };
}

/** The outline that a string drawn round some places takes: how far out it is at each of their turns. */
function spanning(turns, radius) {
  const at = turns.map((t, i) => [Math.sin(t) * radius[i], Math.cos(t) * radius[i]]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (list) => { const h = []; for (const p of list) { while (h.length > 1 && (h.at(-1)[0] - h.at(-2)[0]) * (p[1] - h.at(-2)[1]) - (h.at(-1)[1] - h.at(-2)[1]) * (p[0] - h.at(-2)[0]) <= 0) h.pop(); h.push(p); } return h.slice(0, -1); };
  const hull = [...half(at), ...half([...at].reverse())];
  return turns.map((t, i) => {
    const d = [Math.sin(t), Math.cos(t)];
    let far = radius[i];
    hull.forEach((a, k) => { const b = hull[(k + 1) % hull.length], e = [b[0] - a[0], b[1] - a[1]], det = d[0] * e[1] - d[1] * e[0]; if (Math.abs(det) < 1e-12) return; const r = (a[0] * e[1] - a[1] * e[0]) / det, s = (a[0] * d[1] - a[1] * d[0]) / det; if (r > 0 && s >= -1e-6 && s <= 1 + 1e-6) far = Math.max(far, r); });
    return far;
  });
}
const middleOf = (l, points) => mul(l.reduce((s, v) => add(s, points[v].p), [0, 0, 0]), 1 / l.length);
/** A place as shares of the nearest of some base vertices. */
function shares(from, p, n, reach) { const near = P.nearest(from, p, n), w = near.map(([d]) => Math.exp(-(((d - near[0][0]) / reach) ** 2)) / (d + 0.004)), all = w.reduce((a, b) => a + b, 0); return new Map(near.map(([, b], i) => [b.v, w[i] / all])); }
const S_mix = (a, b, k) => { const m = new Map(); for (const [v, x] of a) m.set(v, x * (1 - k)); for (const [v, x] of b) m.set(v, (m.get(v) || 0) + x * k); return m; };

module.exports = { WAIST, HEM, AXIS, EASE, SKIRT, COLLAR_ROWS, COAT, make, lay, pleated, turnOf, wide, shares, mix: S_mix };
