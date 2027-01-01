// The chest without a point at its tip (the rule: no such detail in any shape; docs/design/bodies-from-bones.md). MakeHuman's mesh has a
// small raised spot there, and its size sliders carry it along: a body that is smooth there got it back with the slider. Here the smooth
// shape of the ring round the spot (a polynomial over the mesh as MakeHuman made it) is carried on through its middle, for a slider's
// movements. Not for a figure's own places where they are smooth already: there it makes them worse (measured 2026-12-31).
'use strict';

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => { const l = Math.hypot(...a) || 1; return a.map((x) => x / l); };

/** The left spot's middle on MakeHuman's body, and how far round it is made even, goes over, and is read, metres. */
const MIDDLE = 8451;
const SLIDERS = { inner: 0.006, over: 0.012, read: 0.030 };
/** The same for MakeHuman's own figure, whose whole spot goes and not a slider's share of it: its middle stood 2 mm out
 * of the curve round it up and down and 4 mm across, and 0.1 mm now (rays at the surface 6 and 15 mm from it, 2027-01-01). */
const FIGURE = { inner: 0.014, over: 0.024, read: 0.045 };
const DEGREE = 2;

/** Least squares for a few unknowns: `rows` of [terms, values], the answer per value. */
function fit(rows, n) {
  const A = Array.from({ length: n }, () => new Array(n + 3).fill(0));
  for (const [t, y, w] of rows) for (let i = 0; i < n; i++) { for (let j = 0; j < n; j++) A[i][j] += w * t[i] * t[j]; for (let k = 0; k < 3; k++) A[i][n + k] += w * t[i] * y[k]; }
  for (let i = 0; i < n; i++) {
    let best = i; for (let r = i + 1; r < n; r++) if (Math.abs(A[r][i]) > Math.abs(A[best][i])) best = r;
    [A[i], A[best]] = [A[best], A[i]];
    for (let r = 0; r < n; r++) if (r !== i) { const f = A[r][i] / A[i][i]; for (let c = i; c < n + 3; c++) A[r][c] -= f * A[i][c]; }
  }
  return A.map((r, i) => [0, 1, 2].map((k) => r[n + k] / r[i]));
}

/** The places round the spot on both sides, each with where it lies there (`raw`: MakeHuman's points, metres; `skin`: which are skin). */
function patches(raw, skin, { inner, over, read } = SLIDERS) {
  const spot = raw[MIDDLE];
  return [1, -1].map((side) => {
    const c = [spot[0] * side, spot[1], spot[2]], all = skin.filter((v) => Math.hypot(...sub(raw[v], c)) < read);
    // Which way it faces: across its ring, as a flat piece of it would.
    const ring = all.filter((v) => Math.hypot(...sub(raw[v], c)) > over), m = [0, 1, 2].map((k) => ring.reduce((s, v) => s + raw[v][k], 0) / ring.length), n = unit(sub(c, m));
    const a = unit(cross([0, 1, 0], n)), b = cross(n, a);
    return Object.assign(all.map((v) => { const p = sub(raw[v], c), x = dot(p, a) / read, y = dot(p, b) / read, far = Math.hypot(...p), t = []; for (let i = 0; i <= DEGREE; i++) for (let j = 0; i + j <= DEGREE; j++) t.push(x ** i * y ** j); return { v, t, far }; }), { inner, over });
  });
}

/** What `at(v)` ([x, y, z]: a place or a movement) is to be at each place round the spot: [[v, value], …]. */
function evened(patch, at) {
  const ring = patch.filter((p) => p.far > patch.over - 0.004).map((p) => [p.t, at(p.v), 1 / (0.01 + p.far)]), k = fit(ring, patch[0].t.length);
  return patch.filter((p) => p.far < patch.over).map((p) => {
    const s = Math.min(1, Math.max(0, (patch.over - p.far) / (patch.over - patch.inner))), w = s * s * (3 - 2 * s), was = at(p.v), now = [0, 1, 2].map((c) => p.t.reduce((q, t, i) => q + t * k[i][c], 0));
    return [p.v, was.map((x, c) => x + (now[c] - x) * w)];
  });
}

module.exports = { patches, evened, FIGURE };
