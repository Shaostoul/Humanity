// THE SHAPE OF A CANVAS BACKPACK (docs/design/bodies-from-bones.md, "A backpack"): a sack with rounded corners that is fuller below,
// a lid over its top, a pocket, two leather straps with buckles, a loop to carry it by, and two padded straps that lie over the
// shoulders like a string drawn taut round the body. Used by scripts/gen-pack.js; lengths in metres, on the raw base mesh.
'use strict';
const { sub, add, mul, dot, len, norm, cross } = require('./suit-shape.js');

const clamp = (x, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, x));
const smooth = (x) => { const t = clamp(x); return t * t * (3 - 2 * t); };
const lerp = (a, b, k) => a + (b - a) * k;
/** A wavering number, about -1 to 1, that goes round with `a`. */
const wave = (a, y) => 0.5 * Math.sin(a * 2 * Math.PI * 3 + y * 31) + 0.3 * Math.sin(a * 2 * Math.PI * 7 - y * 47 + 1.3) + 0.2 * Math.sin(a * 2 * Math.PI * 11 + y * 83 + 4.1);

/** Folds that hang from the lid and rise from the bottom, where the cloth is gathered: sharp in, round out. */
const crease = (a, y) => { const k = (1 - Math.abs(Math.sin(a * 2 * Math.PI * 9 + 2.2 * Math.sin(y * 17 + a * 40)))) ** 3, far = Math.min(Math.abs(y - 1.27), Math.abs(y - 0.99)); return -k * smooth((0.085 - far) / 0.07); };

// ── The sack ────────────────────────────────────────────────────────
/** Its middle height and half its height, and the plane its flat side lies in, a thumb behind the shoulder blades. */
const MIDDLE = 1.165, HIGH = 0.215, PANEL = -0.083;
/** A rounded square's outline, walked evenly: [along the first axis, along the second] for 0 to 1 once round from (0, 1). */
function outline(power) {
  const N = 2048, at = (i) => { const a = (i / N) * 2 * Math.PI, r = (x) => Math.sign(x) * Math.abs(x) ** (2 / power); return [r(Math.sin(a)), r(Math.cos(a))]; };
  const far = [0];
  for (let i = 1; i <= N; i++) { const [a, b] = [at(i - 1), at(i)]; far.push(far[i - 1] + Math.hypot(a[0] - b[0], a[1] - b[1])); }
  return (s) => { const want = (s - Math.floor(s)) * far[N]; let lo = 0, hi = N; while (hi - lo > 1) { const m = (lo + hi) >> 1; if (far[m] <= want) lo = m; else hi = m; } const k = (want - far[lo]) / (far[hi] - far[lo] || 1), [a, b] = [at(lo), at(hi)]; return [lerp(a[0], b[0], k), lerp(a[1], b[1], k)]; };
}
const AROUND = outline(4.2), PROFILE = outline(4.6);
const half = (y) => { const t = clamp((y - MIDDLE) / HIGH * 0.5 + 0.5); return [0.150 - 0.024 * smooth((t - 0.45) / 0.55) - 0.008 * smooth((0.25 - t) / 0.25), 0.082 - 0.024 * smooth((t - 0.35) / 0.65) - 0.006 * smooth((0.2 - t) / 0.2)]; };

/** A place on the sack `off` outside its cloth: `a` once round from the middle of the side that faces the person, `t` from the middle of its underside (0) to the middle of its top (1). */
function sack(a, t, off = 0) {
  const [r, h] = PROFILE(0.5 - t * 0.5), [x, z] = AROUND(a), y = MIDDLE + HIGH * h, [w, d] = half(y);
  // Cloth is never quite even: it sags between its corners, most at the sides and behind, and not where it lies on a back.
  const free = smooth((0.55 - z) / 0.6) * clamp(r) ** 2, sag = (0.0030 * wave(a, y) + 0.0022 * crease(a, y) - 0.004 * smooth(1 - Math.abs(h) * 1.25) * smooth(1 - Math.abs(Math.abs(x) - 1) * 8)) * free;
  const k = off + sag;
  return [x * (w * r + k * Math.min(r * 4, 1)), y + (off + 0) * h, PANEL - d + z * (d * r + k * Math.min(r * 4, 1))];
}
/** How far down the lid comes at a place round the sack, as `sack`'s `t`: a hand behind, a little at the sides, hardly on the back. */
const lidEdge = (a) => { const z = AROUND(a)[1]; return 0.775 - 0.075 * smooth((0.75 - z) / 0.6) - 0.092 * smooth((-z - 0.35) / 0.62); };

/** Rows of `n` places round from `t` of `from(a)` up to (not with) the top. */
const rings = (n, steps, from, to, off) => steps.map((k) => Array.from({ length: n }, (_, i) => { const a = i / n; return sack(a, lerp(from(a), to, k), off(k)); }));

// ── What lies on it behind ──────────────────────────────────────────
/** Where the sack's far side is at a place across (x) and up (y), by halving. */
function behind(x, y, off = 0) {
  let t = clamp((y - MIDDLE) / HIGH * 0.45 + 0.5);
  for (let i = 0; i < 30; i++) t = clamp(t + (y - sack(0.5, t, off)[1]) * 0.9, 0.05, 0.95);
  let lo = 0.25, hi = 0.75;
  for (let i = 0; i < 30; i++) { const m = (lo + hi) / 2; if (sack(m, t, off)[0] > x) lo = m; else hi = m; }
  const p = sack((lo + hi) / 2, t, off);
  return p[2];
}
const POCKET = { at: 1.072, wide: 0.101, high: 0.082, deep: 0.040, flap: 0.30 };
/** The pocket, a pillow on the sack's far side: for -1 to 1 across and up. Its own flap is a step of 3 mm in it. */
function pocket(u, v) {
  const y = POCKET.at + POCKET.high * v * (1 - 0.09 * u ** 6), x = POCKET.wide * u * (1 - 0.06 * v) * (1 - 0.09 * v ** 6);
  const rise = (1 - Math.abs(u) ** 7) ** 0.42 * (1 - Math.abs(v) ** 7) ** 0.42, full = 1 - 0.28 * smooth((v + 0.2) / 1.2);
  const step = 0.0032 * smooth((v - POCKET.flap + 0.012) / 0.024);
  return [x, y, behind(x, y) + 0.002 - (POCKET.deep * full + step + 0.0015 * wave(u * 0.2, y)) * rise];
}

/** The furthest thing behind at a place: the lid, the pocket or the sack. */
function outermost(x, y) {
  let z = behind(x, y);
  const u = x / POCKET.wide, v = (y - POCKET.at) / POCKET.high;
  if (Math.abs(u) < 1 && Math.abs(v) < 1) z = Math.min(z, pocket(u / (1 - 0.06 * v), v)[2]);
  // (The lid: everything above its edge.)
  const edge = sack(0.5, lidEdge(0.5), 0.0055)[1];
  if (y > edge - 0.002) z = Math.min(z, behind(x, Math.min(y, MIDDLE + HIGH * 0.9), 0.0062));
  return z;
}

/** A band of leather down the far side at `x`, drawn taut from `top` to `low`: its middle line with the way out of it. */
function band(x, top, low, n = 26) {
  const y = Array.from({ length: n + 1 }, (_, i) => lerp(top, low, i / n)), z = y.map((h) => outermost(x, h));
  // Taut: nowhere further in than a line between two places that carry it.
  const taut = z.map((v, i) => { let m = v; for (let a = 0; a < i; a++) for (let b = i + 1; b <= n; b++) m = Math.min(m, lerp(z[a], z[b], (i - a) / (b - a))); return m; });
  return y.map((h, i) => { const a = Math.max(i - 1, 0), b = Math.min(i + 1, n), d = norm([0, y[a] - y[b], taut[a] - taut[b]]); return { p: [x, h, taut[i]], out: [0, d[2], -d[1]], along: mul(d, -1) }; });
}

// ── The shoulder straps ─────────────────────────────────────────────
/** The skin's points in some regions, with the way out of each. */
function skinOf({ X, faces, region }, regions) {
  const N = new Map();
  for (const f of faces) for (let i = 2; i < f.length; i++) {
    const t = [f[0][0], f[i - 1][0], f[i][0]], n = cross(sub(X[t[1]], X[t[0]]), sub(X[t[2]], X[t[0]]));
    for (const v of t) N.set(v, add(N.get(v) || [0, 0, 0], n));
  }
  return [...N].filter(([v]) => regions.includes(region(v))).map(([v, n]) => ({ v, p: X[v], n: norm(n) }));
}
const torso = (src) => skinOf(src, ['torso', 'neck', 'hips']);
/** The `n` nearest of the body's points to a place, each with how far off it is. */
function nearest(body, p, n) {
  const best = [];
  for (const b of body) {
    const d = (b.p[0] - p[0]) ** 2 + (b.p[1] - p[1]) ** 2 + (b.p[2] - p[2]) ** 2;
    if (best.length === n && d >= best[n - 1][0]) continue;
    let i = best.length === n ? n - 1 : best.length;
    for (; i && best[i - 1][0] > d; i--) best[i] = best[i - 1];
    best[i] = [d, b];
  }
  return best.map(([d, b]) => [Math.sqrt(d), b]);
}
/** How high a place is over the body and the way out there, from its nearest points. */
function over(body, p) {
  const near = nearest(body, p, 6), w = near.map(([d]) => 1 / (d * d + 1e-5)), all = w.reduce((a, b) => a + b, 0);
  const n = norm(near.reduce((s, [, b], i) => add(s, mul(b.n, w[i] / all)), [0, 0, 0]));
  return { high: near.reduce((s, [, b], i) => s + dot(sub(p, b.p), b.n) * w[i] / all, 0), n, near };
}
/** The strap's inner face over the skin: most shirts lie under it as it is, and near by it is laid over what is worn. */
const CLEAR = 0.013;
const VIA = [[0.062, 1.335, PANEL + 0.004], [0.074, 1.392, -0.045], [0.088, 1.43, 0.015], [0.104, 1.395, 0.075], [0.118, 1.32, 0.115], [0.134, 1.24, 0.125], [0.150, 1.165, 0.085], [0.148, 1.085, 0.02], [0.134, 1.020, -0.055], [0.118, 0.995, PANEL - 0.030]];
/** One strap (`side` 1 or -1): places along it with the way out of the body and along it, and how wide and thick it is there. */
function strap(body, side, n = 52) {
  const via = VIA.map(([x, y, z]) => [x * side, y, z]), far = [0];
  for (let i = 1; i < via.length; i++) far.push(far[i - 1] + len(sub(via[i], via[i - 1])));
  const at = (s) => { const d = s * far.at(-1); let i = 1; while (i < via.length - 1 && far[i] < d) i++; const k = (d - far[i - 1]) / (far[i] - far[i - 1]); return via[i - 1].map((v, c) => lerp(v, via[i][c], k)); };
  let line = Array.from({ length: n + 1 }, (_, i) => at(i / n));
  const first = line.map((p) => p[0]);
  for (let pass = 0; pass < 160; pass++) {
    line = line.map((p, i) => {
      if (!i || i === n) return p;
      const q = mul(add(line[i - 1], line[i + 1]), 0.5), r = add(mul(p, 0.4), mul(q, 0.6));
      r[0] = lerp(r[0], first[i], 0.15);
      const o = over(body, r), ends = smooth(Math.min(i, n - i) / 5);
      return o.high < CLEAR && ends > 0 ? add(r, mul(o.n, (CLEAR - o.high) * ends)) : r;
    });
  }
  const along = line.map((_, i) => norm(sub(line[Math.min(i + 1, n)], line[Math.max(i - 1, 0)])));
  let out = line.map((p, i) => { const o = over(body, p).n; return norm(sub(o, mul(along[i], dot(o, along[i])))); });
  for (let pass = 0; pass < 6; pass++) out = out.map((o, i) => { const m = add(add(out[Math.max(i - 1, 0)], out[Math.min(i + 1, n)]), mul(o, 2)); return norm(sub(m, mul(along[i], dot(m, along[i])))); });
  return line.map((p, i) => { const s = i / n, thin = smooth((s - 0.56) / 0.05); return { p, out: out[i], along: along[i], s, half: lerp(0.030 - 0.007 * smooth((0.14 - s) / 0.14), 0.0125, thin), thick: lerp(0.011, 0.0028, thin), thin }; });
}

/** A rounded strip's section round a place of a line: `n` points, the first at the middle of its outer face, its inner face on the line. */
function section({ p, out, along, half: w, thick }, n, power = 4) {
  const across = cross(along, out), o = outline(power);
  return Array.from({ length: n }, (_, k) => { const [x, z] = o(k / n); return add(add(p, mul(across, x * w)), mul(out, (z * 0.5 + 0.5) * thick)); });
}

module.exports = { MIDDLE, HIGH, PANEL, POCKET, CLEAR, AROUND, sack, lidEdge, rings, behind, pocket, outermost, band, skinOf, torso, nearest, over, strap, section, clamp, smooth, lerp, wave };
