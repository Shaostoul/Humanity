// The shapes of the sealed suit's gloves and boots (docs/design/bodies-from-bones.md, "Gloves and boots"), worked out on the left
// hand and foot of MakeHuman's base mesh and mirrored to the right. Each is a soft part that follows the skin (the glove's cloth is the
// hand's own faces, so every finger stands alone; the boot's upper is a sock of cross-sections, the toes together in it), hard white
// plates laid on it, a metal ring where it locks onto the suit, and a cowl of cloth from the ring over the suit's hem.
// A piece is { part, rows, cap, uv, capUv, stiff, out }: closed rings of places sewn row to row, a last place that closes them, where
// each lies in the picture, the joint it hangs on where it is hard, and which way is out. Lengths in metres.
'use strict';

const suit = require('./suit-shape.js');
const { smooth, clamp } = require('./helmet-shape.js');
const { sub, add, mul, dot, len, norm, cross } = suit;
const lerp = (a, b, t) => add(mul(a, 1 - t), mul(b, t));
const TAU = Math.PI * 2;

/** How far the glove's cloth stands off the skin, and the boot's upper (over the suit's leg and a sock's worth of padding). */
const CLOTH = 0.0015, UPPER = 0.0045;
/** Heights along the limb from the wrist or ankle: the glove's cloth ends under its ring; the ring's middle; the cowl's hem. */
const WRIST = { cloth: 0.021, ring: 0.022, hem: 0.080, skin: 0.060 };
const ANKLE = { ring: 0.103, hem: 0.160, skin: 0.140 };
/** A lock ring's outline: how far off the limb, how far along it from its middle. */
const RING = [[0.0015, -0.0066], [0.0046, -0.0066], [0.0058, -0.0054], [0.0058, -0.0008], [0.0050, -0.0003], [0.0050, 0.0005], [0.0058, 0.0010], [0.0058, 0.0048], [0.0048, 0.0060], [0.0020, 0.0062]];
/** A plate from its edge inward: how far in, how far off what it lies on. */
const PLATE = [[0, -0.0006], [0, 0.0012], [0.0007, 0.0018], [0.0018, 0.0020]];
/** A sole from its rim down: how far outside the upper's outline, how high over the foot's underside. */
const SOLE = [[-0.0035, 0.0088], [0.0018, 0.0088], [0.0028, 0.0077], [0.0029, 0.0010], [0.0034, -0.0020], [0.0034, -0.0052], [0.0024, -0.0058], [0.0024, -0.0072], [0.0038, -0.0078], [0.0038, -0.0165], [0.0022, -0.0185]];

/** Solves a small set of equations; `m` is square with its right side as the last column. */
function solved(m) {
  const n = m.length;
  for (let i = 0; i < n; i++) {
    const p = m.reduce((b, r, k) => (k >= i && Math.abs(r[i]) > Math.abs(m[b][i]) ? k : b), i);
    [m[i], m[p]] = [m[p], m[i]];
    for (let k = 0; k < n; k++) if (k !== i) { const f = m[k][i] / m[i][i]; for (let j = i; j <= n; j++) m[k][j] -= f * m[i][j]; }
  }
  return m.map((r, i) => r[n] / r[i]);
}
/** The smooth surface nearest to measured heights, raised until (almost) none of them stands through it. */
function smoothed(samples, basis) {
  const rows = samples.map(([a, b, h]) => [basis(a, b), h]), n = rows[0][0].length;
  const m = Array.from({ length: n }, (_, i) => [...Array.from({ length: n }, (_, j) => rows.reduce((s, [f]) => s + f[i] * f[j], 0) + (i === j ? 1e-12 : 0)), rows.reduce((s, [f, h]) => s + f[i] * h, 0)]);
  const c = solved(m), of = (a, b) => basis(a, b).reduce((s, f, i) => s + f * c[i], 0);
  const over = samples.map(([a, b, h]) => h - of(a, b)).sort((a, b) => a - b), up = Math.max(0, over[Math.floor(over.length * 0.9)]);
  return (a, b) => of(a, b) + up;
}
/** A hull's outline round flat points, counter-clockwise. */
function hull(points) {
  const s = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]), turn = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (l) => { const h = []; for (const p of l) { while (h.length > 1 && turn(h.at(-2), h.at(-1), p) <= 0) h.pop(); h.push(p); } h.pop(); return h; };
  return [...half(s), ...half(s.reverse())];
}
const middleOf = (h) => { let a = 0, x = 0, y = 0; h.forEach((p, i) => { const q = h[(i + 1) % h.length], c = p[0] * q[1] - q[0] * p[1]; a += c; x += (p[0] + q[0]) * c; y += (p[1] + q[1]) * c; }); return [x / (3 * a), y / (3 * a)]; };
/** How far a hull's edge is from a place in it, that way. */
function reach(h, [cx, cy], t) {
  const d = [Math.cos(t), Math.sin(t)]; let best = 0;
  h.forEach((p, i) => {
    const q = h[(i + 1) % h.length], e = [q[0] - p[0], q[1] - p[1]], w = [p[0] - cx, p[1] - cy], det = d[1] * e[0] - d[0] * e[1];
    if (Math.abs(det) < 1e-12) return;
    const r = (w[1] * e[0] - w[0] * e[1]) / det, k = (d[0] * w[1] - d[1] * w[0]) / det;
    if (k >= -1e-6 && k <= 1 + 1e-6 && r > best) best = r;
  });
  return best;
}

/** What the shapes ask of the body: the left side's triangles, its vertices' outward ways and strongest joints. */
function limb(src) {
  const { X, shared, faces } = src, N = X.map(() => [0, 0, 0]), names = [...shared.jointIndex.keys()];
  for (const f of faces) { const v = f.map((c) => c[0]), n = cross(sub(X[v[2]], X[v[0]]), sub(X[v[3] ?? v[2]], X[v[1]])); for (const i of v) N[i] = add(N[i], n); }
  N.forEach((n, i) => { N[i] = norm(n); });
  const byIndex = []; for (const n of names) byIndex[shared.jointIndex.get(n)] = n;
  const bone = (v) => { const l = shared.perVertex.get(v); return l ? byIndex[[...l].reduce((b, x) => (x[1] > b[1] ? x : b))[0]] : ''; };
  const quads = (regions, side) => faces.filter((f) => f.every(([v]) => regions.includes(src.region(v)) && X[v][0] * side > 0));
  const tris = (list) => list.flatMap((f) => f.slice(2).map((_, i) => [f[0][0], f[i + 1][0], f[i + 2][0]]));
  return { X, N, bone, quads, tris, joint: (n) => src.joint(`${n}.L`) };
}
/** The first place of `tris` a ray meets, as a length along it. */
function meets(X, tris, o, d) {
  let best = Infinity;
  for (const [a, b, c] of tris) {
    const e = sub(X[b], X[a]), f = sub(X[c], X[a]), h = cross(d, f), det = dot(e, h);
    if (Math.abs(det) < 1e-14) continue;
    const s = sub(o, X[a]), u = dot(s, h) / det, q = cross(s, e), v = dot(d, q) / det, t = dot(f, q) / det;
    if (u >= -1e-6 && v >= -1e-6 && u + v <= 1 + 1e-6 && t > 1e-6 && t < best) best = t;
  }
  return best;
}
/** The outline a plane cuts from triangles whose corners stand `lift` off the skin, as a hull in the plane's own (e1, e2). */
function cut(L, tris, o, n, e1, e2, lift) {
  const flat = [], place = (v) => add(L.X[v], mul(L.N[v], lift));
  for (const t of tris) { const p = t.map(place), d = p.map((q) => dot(sub(q, o), n)); for (let i = 0; i < 3; i++) { const j = (i + 1) % 3; if (d[i] < 0 !== d[j] < 0) { const q = sub(lerp(p[i], p[j], d[i] / (d[i] - d[j])), o); flat.push([dot(q, e1), dot(q, e2)]); } } }
  return hull(flat);
}

/** A plate: a rounded four-sided piece round (0, 0) in its own measure (-1 to 1 both ways), laid on `surf(x, y)` = { p, n }. `half` is
 *  its half length and width in metres. */
function plate(surf, half, { part, round = 28, corner = 4.5, fractions = [0.66, 0.33], stiff, rows = PLATE }) {
  // (Its rim's points stand equally far from one another.)
  const fine = Array.from({ length: 2000 }, (_, k) => { const t = (k / 2000) * TAU, c = Math.cos(t), s = Math.sin(t), p = 2 / corner; return [Math.sign(c) * Math.abs(c) ** p, Math.sign(s) * Math.abs(s) ** p]; });
  const far = [0]; fine.forEach((p, k) => { const q = fine[(k + 1) % 2000]; far.push(far[k] + Math.hypot((q[0] - p[0]) * half[0], (q[1] - p[1]) * half[1])); });
  const rim = Array.from({ length: round }, (_, k) => fine[Math.max(far.findIndex((x) => x >= ((k + 0.5) / round) * far[2000]) - 1, 0)]);
  const at = ([x, y], k, lift) => { const s = surf(x * k, y * k); return add(s.p, mul(s.n, lift)); };
  const inner = ([x, y], inset) => 1 - inset / Math.hypot(x * half[0], y * half[1]);
  const steps = [...rows.map(([inset, lift]) => rim.map((q) => [inner(q, inset), lift])), ...fractions.map((f) => rim.map((q) => [inner(q, rows.at(-1)[0]) * f, rows.at(-1)[1] + 0.0003 * (1 - f)]))];
  const mid = surf(0, 0);
  return {
    part, half, stiff, out: () => mid.n, rows: steps.map((r) => r.map(([k, lift], i) => at(rim[i], k, lift))), cap: at([0, 0], 1, rows.at(-1)[1] + 0.0003),
    uv: (r, k) => rim[k % round].map((x) => x * steps[r][k % round][0]), capUv: [0, 0],
  };
}
/** The lock ring and the cowl over the suit's hem, round a limb at `o` that runs up along `n`. */
function cuff(L, tris, o, n, front, { ring, hem }, round, off) {
  const e1 = norm(sub(front, mul(n, dot(front, n)))), e2 = cross(n, e1);
  const outline = (h) => { const at = add(o, mul(n, h)), l = cut(L, tris, at, n, e1, e2, 0), c = middleOf(l); return { at, c, r: Array.from({ length: round }, (_, k) => reach(l, c, (k / round) * TAU)) }; };
  const row = (w, h, lift) => w.r.map((r, k) => { const t = (k / round) * TAU, x = w.c[0] + Math.cos(t) * (r + lift), y = w.c[1] + Math.sin(t) * (r + lift); return add(add(o, mul(n, h)), add(mul(e1, x), mul(e2, y))); });
  const hoop = outline(ring), axis = add(hoop.at, add(mul(e1, hoop.c[0]), mul(e2, hoop.c[1])));
  // (Rounder than the limb: half way to a circle of its own mean.)
  const mean = hoop.r.reduce((s, x) => s + x, 0) / round; hoop.r = hoop.r.map((x) => Math.max(x, x + (mean - x) * 0.35));
  const out = (p) => { const q = sub(p, axis); return sub(q, mul(n, dot(q, n))); };
  const cowl = [[hem, 0.0022], [hem - 0.0015, 0.0042], [hem - 0.010, 0.0052], [hem - 0.022, 0.0054], [(hem + ring) / 2, 0.0054]].map(([h, lift]) => row(outline(h), h, lift));
  cowl.push(row(outline(ring + 0.013), ring + 0.013, 0.0050), row(hoop, ring + 0.0060, off - 0.0008));
  return [
    { part: 'ring', rows: RING.map(([lift, h]) => row(hoop, ring + h, lift + off - 0.0050)), stiff: { near: axis }, out, uv: (r, k) => [k / round, r / (RING.length - 1)] },
    { part: 'cowl', rows: cowl, out, uv: (r, k) => [k / round, r / (cowl.length - 1)] },
  ];
}

// ── The glove ───────────────────────────────────────────────────────
function glove(src) {
  const L = limb(src), { X, N, joint } = L, wrist = joint('wrist'), up = src.hems.find((h) => h.id === 'wrist' && h.side > 0).n;
  const high = (v, s) => dot(sub([X[v][0] * s, X[v][1], X[v][2]], wrist), up);
  const all = L.tris(L.quads(['hands', 'forearms'], 1)), hand = L.tris(L.quads(['hands'], 1));
  const K = [1, 2, 3, 4, 5].map((f) => [1, 2, 3].map((k) => joint(`finger${f}-${k}`)));
  const along = norm(sub(K[2][0], wrist)), curls = (f) => sub(norm(sub(K[f][2], K[f][1])), norm(sub(K[f][1], K[f][0])));
  let back = norm(cross(sub(K[1][0], K[4][0]), along)); if (dot(back, curls(2)) > 0) back = mul(back, -1);
  const across = norm(cross(back, along)), pieces = [];
  // The back of the hand: one plate from the ring to the knuckles, whose line its front edge follows.
  const flat = (p) => { const q = sub(p, wrist); return [dot(q, along), dot(q, across)]; }, [k2, k5] = [flat(K[1][0]), flat(K[4][0])];
  const from = 0.019, front = (b) => k5[0] + ((b - k5[1]) / (k2[1] - k5[1])) * (k2[0] - k5[0]) - 0.0125;
  const height = (a, b) => { const o = add(add(wrist, add(mul(along, a), mul(across, b))), mul(back, 0.07)); return 0.07 - meets(X, hand, o, mul(back, -1)); };
  const spot = (x, y) => { const b = (k2[1] + k5[1]) / 2 * (0.55 + 0.45 * (x + 1) / 2) + y * (0.0265 + 0.0045 * x); return [from + ((x + 1) / 2) * (front(b) - from), b]; };
  const samples = []; for (let i = -6; i <= 6; i++) for (let j = -6; j <= 6; j++) { const [a, b] = spot(i / 6, j / 6), h = height(a, b); if (Number.isFinite(h)) samples.push([a, b, h]); }
  const dome = smoothed(samples, (a, b) => [1, a * 10, b * 10, a * a * 100, a * b * 100, b * b * 100, b * b * b * 1000, a * b * b * 1000]);
  const onBack = (x, y) => { const [a, b] = spot(x, y), at = (a, b) => add(add(wrist, add(mul(along, a), mul(across, b))), mul(back, dome(a, b))), p = at(a, b); let n = norm(cross(sub(at(a + 1e-3, b), p), sub(at(a, b + 1e-3), p))); if (dot(n, back) < 0) n = mul(n, -1); return { p, n }; };
  const raised = PLATE.map(([i, l]) => [i * 1.4, l + CLOTH + (l > 0 ? 0.0006 : 0)]);
  pieces.push(plate(onBack, [(front(0) - from) / 2, 0.0265], { part: 'back', round: 56, corner: 5, fractions: [0.8, 0.6, 0.4, 0.2], stiff: { joint: 'wrist' }, rows: raised }));
  // The fingers: a plate on each of the first two bones, one on the thumb's.
  for (const [f, k] of [[0, 1], [1, 0], [1, 1], [2, 0], [2, 1], [3, 0], [3, 1], [4, 0], [4, 1]]) {
    const [a, b] = [K[f][k], K[f][k + 1]], axis = norm(sub(b, a)), long = len(sub(b, a)), dorsal = f ? back : mul(curls(0), -1);
    const u = norm(sub(dorsal, mul(axis, dot(dorsal, axis)))), w = cross(axis, u), own = all.filter((t) => t.every((v) => L.bone(v).startsWith(`finger${f + 1}-`) || L.bone(v).startsWith('wrist')));
    const ray = (x, t) => [add(a, mul(axis, x)), add(mul(u, Math.cos(t)), mul(w, Math.sin(t)))];
    const [lo, hi, wide] = [long * (k || !f ? 0.24 : 0.34), long * 0.90, 0.95], got = [];
    for (let i = 0; i <= 6; i++) for (let j = -5; j <= 5; j++) { const x = lo + ((hi - lo) * i) / 6, t = (wide * j) / 5, [o, d] = ray(x, t), r = meets(X, own, o, d); if (r < 0.016) got.push([x, t, r]); }
    const r = smoothed(got, (x, t) => [1, x * 50, x * x * 2500, Math.sin(t), Math.cos(t), Math.cos(2 * t)]);
    const surf = (x, y) => { const s = (lo + hi) / 2 + (x * (hi - lo)) / 2, t = y * wide * (1 - 0.06 * x), [o, d] = ray(s, t); return { p: add(o, mul(d, r(s, t))), n: d }; };
    pieces.push(plate(surf, [(hi - lo) / 2, wide * r((lo + hi) / 2, 0)], { part: 'finger', round: 28, corner: 3.6, stiff: { joint: `finger${f + 1}-${k + 1}` }, rows: PLATE.map(([i, l]) => [i * 0.8, l * 0.85 + CLOTH]) }));
  }
  pieces.push(...cuff(L, all, wrist, up, back, WRIST, 48, 0.0050));
  // The cloth: the hand's own faces, up to under the ring.
  const cloth = (side) => L.quads(['hands', 'forearms'], side).filter((f) => f.every(([v]) => high(v, side) < WRIST.cloth + 0.014) && f.some(([v]) => high(v, side) < WRIST.cloth - 0.003));
  const hidden = X.map((_, i) => i).filter((i) => ['hands', 'forearms'].includes(src.region(i)) && (src.region(i) === 'hands' || high(i, Math.sign(X[i][0])) < WRIST.skin));
  /** What the paint asks about a place on the left glove: the finger's bone nearest to it, how far along, how much of its back. */
  const about = (p, n) => {
    let best = { d: 9, f: -1 };
    K.forEach((j, f) => [[j[0], j[1]], [j[1], j[2]], [j[2], add(j[2], mul(norm(sub(j[2], j[1])), 0.022))]].forEach(([a, b], k) => { const e = sub(b, a), t = clamp(dot(sub(p, a), e) / dot(e, e)), q = sub(p, lerp(a, b, t)), d = len(q); if (d < best.d) best = { d, f, k, t, long: len(e), side: dot(norm(q), f ? back : norm(mul(curls(0), -1))) }; }));
    return { ...best, back: dot(n, back), high: dot(sub(p, wrist), up) };
  };
  return { pieces, cloth, hidden, X, N, about, knots: K.flat() };
}

// ── The boot ────────────────────────────────────────────────────────
function boot(src) {
  const L = limb(src), { X, joint } = L, ankle = joint('foot'), toe = joint('toe3-1'), up = src.hems.find((h) => h.id === 'ankle' && h.side > 0).n;
  const all = L.tris(L.quads(['feet', 'shins'], 1)), feet = [...new Set(L.tris(L.quads(['feet'], 1)).flat())];
  const ahead = norm([toe[0] - ankle[0], 0, toe[2] - ankle[2]]), wide = norm(cross(ahead, [0, 1, 0])), on = (p) => dot(sub(p, ankle), ahead);
  const ground = Math.min(...feet.map((v) => X[v][1])), ROUND = 56;
  // The upper: planes down the shin, a fan of them round the instep, then across the foot to the toes' tip.
  const pivot = add(add(ankle, mul(up, 0.052)), mul(ahead, 0.078)), stations = [];
  for (const h of [ANKLE.ring + 0.002, 0.092, 0.080, 0.068, 0.058]) stations.push({ o: add(ankle, mul(up, h)), n: mul(up, -1) });
  for (let k = 0; k <= 11; k++) { const t = (k / 11) * (Math.PI / 2); stations.push({ o: pivot, n: norm(add(mul(mul(up, -1), Math.cos(t)), mul(ahead, Math.sin(t)))) }); }
  const puffed = feet.filter((v) => on(X[v]) > 0.045).map((v) => add(X[v], mul(L.N[v], UPPER))), outer = new Set();
  for (let i = 0; i < 500; i++) { const y = 1 - (2 * i + 1) / 500, t = i * 2.39996, r = Math.sqrt(1 - y * y), d = [r * Math.cos(t), y, r * Math.sin(t)]; outer.add(puffed.reduce((b, p) => (dot(p, d) > dot(b, d) ? p : b))); }
  // (Room over the toes: a boot's box is higher and blunter than they are.)
  const shell = [...outer].flatMap((p) => { const high = 0.011 * smooth((on(p) - 0.105) / 0.04); return high > 0.002 ? [p, add(p, [0, high, 0])] : [p]; }), tip = Math.max(...shell.map(on)), start = on(pivot);
  for (let k = 1; k <= 14; k++) stations.push({ o: add(ankle, mul(ahead, start + (tip - 0.0012 - start) * Math.sin((k / 14) * (Math.PI / 2)))), n: ahead, toes: true });
  const lift = (s) => UPPER + 0.0005 * smooth((dot(sub(s.o, ankle), up) - 0.05) / 0.03);
  const loft = stations.map((s) => {
    const e2 = wide, e1 = norm(cross(e2, s.n)), flat = [], out = dot(e1, add(ahead, [0, 1, 0])) > 0 ? e1 : mul(e1, -1);
    let l;
    if (s.toes) { for (let i = 0; i < shell.length; i++) for (let j = 0; j < i; j++) { const [a, b] = [shell[i], shell[j]], [da, db] = [a, b].map((p) => dot(sub(p, s.o), s.n)); if (da < 0 !== db < 0) { const q = sub(lerp(a, b, da / (da - db)), s.o); flat.push([dot(q, out), dot(q, e2)]); } } l = hull(flat); } else l = cut(L, all, s.o, s.n, out, e2, lift(s));
    const c = middleOf(l);
    return Array.from({ length: ROUND }, (_, k) => { const t = (k / ROUND) * TAU, r = reach(l, c, t); return add(s.o, add(mul(out, c[0] + Math.cos(t) * r), mul(e2, c[1] + Math.sin(t) * r))); });
  });
  // (Evened along and around, so that no section's own corners show; the toes' box more.)
  const evened = (loft, from) => loft.map((r, s) => s < from ? r : r.map((p, k) => { const o = [r[(k + 1) % ROUND], r[(k + ROUND - 1) % ROUND], loft[Math.max(s - 1, 0)][k], loft[Math.min(s + 1, loft.length - 1)][k]]; return s === 0 || s === loft.length - 1 ? p : lerp(p, mul(o.reduce(add), 0.25), 0.45); }));
  const even = [0, 17, 17, 17, 17].reduce(evened, loft);
  const S = even.length - 1, wrap = (k) => ((k % ROUND) + ROUND) % ROUND;
  const place = (s, k) => { const i = clamp(Math.floor(s), 0, S - 1), j = Math.floor(k), a = clamp(s - i), b = k - j; return lerp(lerp(even[i][wrap(j)], even[i][wrap(j + 1)], b), lerp(even[i + 1][wrap(j)], even[i + 1][wrap(j + 1)], b), a); };
  const core = even.map((r) => mul(r.reduce(add), 1 / ROUND)), coreAt = (s) => { const i = clamp(Math.floor(s), 0, S - 1); return lerp(core[i], core[i + 1], clamp(s - i)); };
  const way = (s, k) => { const p = place(s, k), d = sub(place(Math.min(s + 0.5, S), k), place(Math.max(s - 0.5, 0), k)), n = norm(cross(d, sub(place(s, k + 0.7), place(s, k - 0.7)))); return dot(n, sub(p, coreAt(s))) < 0 ? mul(n, -1) : n; };
  const out = (p) => sub(p, core.reduce((b, c) => (len(sub(p, c)) < len(sub(p, b)) ? c : b)));
  const nose = add(core[S], mul(ahead, 0.0012)), forward = (f) => { for (let s = 5 + 11; s < S; s++) if (on(core[s + 1]) >= f) return s + (f - on(core[s])) / (on(core[s + 1]) - on(core[s])); return S; };
  const pieces = [{ part: 'upper', rows: even, cap: nose, out, uv: (r, k) => [k / ROUND, r / S], capUv: [0.5, 1] }];
  // The toe cap, its edge bowed back at the sides; the heel's cup; a plate over the instep.
  const edge = (k) => forward(0.158) - 1.5 * (1 - Math.cos((k / ROUND) * TAU)), cap = [];
  for (const [inset, l] of PLATE) cap.push(Array.from({ length: ROUND }, (_, k) => { const s = edge(k) + inset / Math.max(len(sub(place(edge(k) + 1, k), place(edge(k), k))), 1e-3); return add(place(s, k), mul(way(s, k), l)); }));
  for (let j = 1; j <= 9; j++) cap.push(Array.from({ length: ROUND }, (_, k) => { const s = edge(k) + 0.4 + (S - edge(k) - 0.4) * (j / 9); return add(place(s, k), mul(j === 9 ? norm(add(way(s, k), ahead)) : way(s, k), 0.0020)); }));
  pieces.push({ part: 'toe', rows: cap, cap: add(nose, mul(ahead, 0.0020)), out, stiff: { joint: 'toe3-1' }, uv: (r, k) => [k / ROUND, r / (cap.length - 1)], capUv: [0.5, 1] });
  const patch = (s0, s1, k0, half, part, more) => plate((x, y) => { const s = s0 + ((x + 1) / 2) * (s1 - s0), k = k0 + y * half * (more.taper ? 1 + more.taper * x : 1); return { p: place(s, k), n: way(s, k) }; }, [len(sub(place(s1, k0), place(s0, k0))) / 2, len(sub(place((s0 + s1) / 2, k0 + half), place((s0 + s1) / 2, k0 - half))) / 2], { part, round: 48, fractions: [0.8, 0.6, 0.4, 0.2], stiff: { joint: 'foot' }, ...more });
  // (The cup is laid on by rays straight out from the heel's middle, level by level, further forward the lower they are.)
  const flesh = even.flat(), skin = even.slice(1).flatMap((_, r) => Array.from({ length: ROUND }, (_, k) => [r * ROUND + k, r * ROUND + wrap(k + 1), (r + 1) * ROUND + wrap(k + 1), (r + 1) * ROUND + k]).flatMap(([a, b, c, d]) => [[a, b, c], [a, c, d]]));
  const level = [ground + 0.004, ground + 0.104], round2 = (x) => 1.98 - 0.98 * smooth((x + 0.75) / 1.6);
  const from = (x, y) => { const h = level[0] + ((x + 1) / 2) * (level[1] - level[0]), t = y * round2(x); return [[ankle[0], h, ankle[2]], add(mul(ahead, -Math.cos(t)), mul(wide, Math.sin(t))), t]; }, seen = [];
  for (let i = -8; i <= 8; i++) for (let j = -10; j <= 10; j++) { const [o, d, t] = from((i / 8) * 1.04, (j / 10) * 1.04), r = meets(flesh, skin, o, d); if (r < 0.09) seen.push([i / 8 * 1.04, t, r]); }
  const wideAt = smoothed(seen, (x, t) => [1, x, x * x, x ** 3, x ** 4].flatMap((a) => [1, Math.cos(t), Math.cos(2 * t), Math.cos(3 * t), Math.sin(t), Math.sin(2 * t)].map((b) => a * b)));
  const behind = (x, y) => { const [o, d, t] = from(x, y); return add(o, mul(d, wideAt(x, t))); };
  const cup = (x, y) => { const e = 0.03, p = behind(x, y), n = norm(cross(sub(behind(x + e, y), behind(x - e, y)), sub(behind(x, y + e), behind(x, y - e)))), o = sub(p, [ankle[0], p[1], ankle[2]]); return { p, n: dot(n, o) < 0 ? mul(n, -1) : n }; };
  pieces.push(plate(cup, [0.050, 0.062], { part: 'heel', round: 84, corner: 4, fractions: [0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1], stiff: { joint: 'foot' }, rows: PLATE.map(([i, l]) => [i, l > 0 ? l + 0.0012 : l]) }));
  pieces.push(patch(forward(0.082), forward(0.134), 0, 8.2, 'instep', { corner: 3.6, taper: 0.14 }));
  // The sole: the upper's outline from above, drawn in at the arch, down to a tread that lifts at the arch and the toes.
  const low = hull([...even.flat().filter((p) => p[1] < ground + 0.036)].map((p) => [on(p), dot(sub(p, ankle), wide)])), round = 72;
  const edges = low.map((p, i) => { const q = low[(i + 1) % low.length]; return Math.hypot(q[0] - p[0], q[1] - p[1]); }), whole = edges.reduce((s, x) => s + x, 0);
  const rim = Array.from({ length: round }, (_, k) => { let d = (k / round) * whole, i = 0; while (d > edges[i]) d -= edges[i++]; const [p, q] = [low[i], low[(i + 1) % low.length]]; return [p[0] + ((q[0] - p[0]) * d) / edges[i], p[1] + ((q[1] - p[1]) * d) / edges[i]]; });
  for (let pass = 0; pass < 2; pass++) rim.splice(0, round, ...rim.map((p, k) => [0, 1].map((c) => p[c] * 0.5 + (rim[(k + 1) % round][c] + rim[(k + round - 1) % round][c]) * 0.25)));
  const centre = middleOf(rim), outward = rim.map((_, k) => { const [a, b] = [rim[(k + round - 1) % round], rim[(k + 1) % round]], l = Math.hypot(b[0] - a[0], b[1] - a[1]); return [(b[1] - a[1]) / l, -(b[0] - a[0]) / l]; });
  const arch = (f) => smooth((f - 0.000) / 0.03) * smooth((0.098 - f) / 0.03);
  const waist = rim.map((p, k) => [p[0], p[1] - Math.sign(p[1] - centre[1]) * 0.0042 * arch(p[0])]);
  const down = ([f, w], y) => { const deep = smooth((-y - 0.002) / 0.012); return add(add(ankle, add(mul(ahead, f), mul(wide, w))), [0, ground - ankle[1] + y + deep * (0.0045 * arch(f) + 0.0075 * smooth((f - 0.150) / 0.055)), 0]); };
  const sides = SOLE.map(([o, y]) => rim.map((_, k) => { const w = smooth((0.004 - y) / 0.008), p = [0, 1].map((c) => rim[k][c] + (waist[k][c] - rim[k][c]) * w); return down([p[0] + outward[k][0] * o, p[1] + outward[k][1] * o], y); }));
  const under = [1, 0.7, 0.35].map((f) => waist.map((p) => down([0, 1].map((c) => centre[c] + (p[c] + outward[0][c] * 0 - centre[c]) * f), SOLE.at(-1)[1])));
  const body = down(centre, 0.012), solid = (p) => sub(p, add(body, mul(ahead, clamp(on(p) - centre[0], -0.09, 0.09))));
  pieces.push({ part: 'sole', rows: sides, out: solid, bends: true, uv: (r, k) => [k / round, r / (SOLE.length - 1)] });
  const span = [Math.max(...waist.map((p) => Math.abs(p[0] - centre[0]))), Math.max(...waist.map((p) => Math.abs(p[1] - centre[1])))];
  pieces.push({ part: 'tread', rows: [sides.at(-1), ...under.slice(1)], cap: down(centre, SOLE.at(-1)[1]), out: () => [0, -1, 0], bends: true, half: span, capUv: [0, 0], uv: (r, k) => [0, 1].map((c) => ((waist[k % round][c] - centre[c]) / span[c]) * [1, 0.7, 0.35][r]) });
  pieces.push(...cuff(L, all, ankle, up, ahead, ANKLE, 56, 0.0062));
  const hidden = X.map((_, i) => i).filter((i) => src.region(i) === 'feet' || (src.region(i) === 'shins' && dot(sub([Math.abs(X[i][0]), X[i][1], X[i][2]], ankle), up) < ANKLE.skin));
  /** How much of a place on the left boot bends with the toes; undefined on the shaft, which hangs on what is under it. */
  const bends = (p) => (on(p) > 0.07 ? smooth((on(p) - 0.122) / 0.034) : undefined);
  return { pieces, hidden, X, N: L.N, bends, on, stations: S, upper: { place, way, forward, ankle, up, round: ROUND } };
}

/** A leather work glove: the suit's glove without its plates, its ring a strap round the wrist and its sleeve a cuff. */
function work_glove(src) {
  const g = glove(src);
  return { ...g, pieces: g.pieces.filter((p) => !['back', 'finger'].includes(p.part)) };
}

// ── A work boot ─────────────────────────────────────────────────────
/** A laced leather boot: the suit's boot without its ring, its sleeve and the plate on its instep, with a padded collar and laces. */
function work_boot(src) {
  const b = boot(src), { place, way, forward, ankle, up, round } = b.upper, X = src.X;
  const pieces = b.pieces.filter((p) => !['ring', 'cowl', 'instep'].includes(p.part));
  // The collar: a soft roll round the opening, from inside the shaft over its edge and down the outside.
  const aside = Array.from({ length: round }, (_, k) => { const w = way(0, k); return norm(sub(w, mul(up, dot(w, up)))); });
  const roll = (o, h) => aside.map((a, k) => add(place(0, k), add(mul(a, o), mul(up, h))));
  const rolled = [[-0.0032, -0.010], [-0.0032, 0.003], [-0.0006, 0.0058], [0.0019, 0.0032], [0.0028, -0.0060], [0.0024, -0.0190], [0.0002, -0.0235]].map(([o, h]) => roll(o, h)), core = roll(0.0006, -0.004);
  pieces.push({ part: 'collar', rows: rolled, out: (p) => sub(p, core.reduce((c, q) => (len(sub(p, q)) < len(sub(p, c)) ? q : c))), uv: (r, k) => [k / round, r / (rolled.length - 1)] });
  // The laces cross from eyelet to eyelet, evenly down the front; one of each pair lies over the other.
  const ROWS = 6, HALF = 3.9, from = 0.9, to = forward(0.108), far = [0], fine = 120, s = (i) => from + ((to - from) * i) / fine;
  for (let i = 1; i <= fine; i++) far.push(far[i - 1] + len(sub(place(s(i), 0), place(s(i - 1), 0))));
  const row = (j) => s(far.findIndex((x) => x >= (j / ROWS) * far[fine] - 1e-9)), eyelets = [];
  for (let j = 0; j <= ROWS; j++) for (const side of [1, -1]) {
    const k = side * HALF, y = row(j), wide = len(sub(place(y, k + 0.5), place(y, k - 0.5))) * round, tall = len(sub(place(y + 0.5, k), place(y - 0.5, k))) * b.stations;
    eyelets.push({ x: k / round, y: y / b.stations, wide, tall });
  }
  const LACE = [[-0.0023, 0.0001], [-0.0014, 0.0017], [0.0014, 0.0017], [0.0023, 0.0001], [0, -0.0008]];
  const lace = (a, c, over) => {
    const at = (t) => [a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t], on = (t) => place(...at(t)), steps = 4;
    const rows = Array.from({ length: steps }, (_, i) => {
      const t = i / (steps - 1), n = way(...at(t)), ahead = norm(sub(on(Math.min(t + 0.05, 1)), on(Math.max(t - 0.05, 0)))), across = norm(cross(n, ahead)), high = 0.0006 + (over ? 0.0017 * Math.sin(Math.PI * t) : 0);
      return LACE.map(([x, y]) => add(on(t), add(mul(across, x), mul(n, y + high))));
    });
    const mid = rows.map((r) => mul(r.reduce(add), 1 / r.length));
    pieces.push({ part: 'lace', rows, out: (p) => sub(p, mid.reduce((m, q) => (len(sub(p, q)) < len(sub(p, m)) ? q : m))), uv: (r, k) => [r / (steps - 1), k / LACE.length] });
  };
  lace([row(0), -HALF], [row(0), HALF], false);
  for (let j = 0; j < ROWS; j++) for (const side of [1, -1]) lace([row(j), side * HALF], [row(j + 1), -side * HALF], side > 0);
  // (Nothing of the leg above the collar is hidden: with shorts it is seen.)
  const hidden = X.map((_, i) => i).filter((i) => src.region(i) === 'feet' || (src.region(i) === 'shins' && dot(sub([Math.abs(X[i][0]), X[i][1], X[i][2]], ankle), up) < 0.080));
  return { ...b, pieces, hidden, eyelets, laced: to / b.stations, toes: [0.100, 0.140].map((f) => forward(f) / b.stations) };
}

module.exports = { glove, boot, work_glove, work_boot, limb, CLOTH, UPPER, PLATE, RING, SOLE, WRIST, ANKLE };
