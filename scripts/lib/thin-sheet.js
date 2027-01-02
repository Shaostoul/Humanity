// Places laid anew as a thin sheet would lie that is held, with its slope, by the body round it (docs/design/bodies-from-bones.md). What goes
// in goes into what comes out evenly: a slider's movements laid so, and a body laid so, are together still a body laid so, at any setting.
//
// PLAIN: the makers' bodies have a small spot at the tip of the chest and a fold or a mound between the legs, which no shape of ours may have
// (the rule: smooth, as a shop's mannequin), and swimwear would show them too, since it lies on the same points.
// NECK: the head is MakeHuman's own on every figure, and a figure's way there goes over into none at the neck: too soon, it stood round the
// neck as a folded collar. There the WAY is laid as a sheet, and MakeHuman's neck keeps its own muscles.
'use strict';

/** The left spot's middle on MakeHuman's body, and how far round it is laid anew, decimetres. */
const SPOT = 8451, ROUND = 0.24;
/** Between the legs: this far to either side, from under the body up to here, its front and its underside back to here, decimetres. */
const FRONT = { wide: 0.40, top: 0.42, low: -0.60, back: -0.22 };
/** The neck: between two planes that lean forward as its foot does (height and a share of the depth, decimetres), no wider than this. */
const NECK = { lean: 0.26, low: 5.50, high: 6.25, wide: 0.75 };

const FIELDS = {
  plain: (raw) => (v) => {
    const [x, y, z] = raw[v], s = raw[SPOT];
    return Math.hypot(Math.abs(x) - s[0], y - s[1], z - s[2]) < ROUND || (Math.abs(x) < FRONT.wide && y < FRONT.top && y > FRONT.low && z > FRONT.back);
  },
  neck: (raw) => (v) => { const [x, y, z] = raw[v], t = y + NECK.lean * z; return t > NECK.low && t < NECK.high && Math.abs(x) < NECK.wide; },
};

/** Solved for many right-hand sides: `A` (square, positive) split into its triangle once (Cholesky). */
function solver(A) {
  const n = A.length;
  for (let j = 0; j < n; j++) {
    for (let k = 0; k < j; k++) { const f = A[j][k]; if (f !== 0) for (let i = j; i < n; i++) A[i][j] -= A[i][k] * f; }
    const d = Math.sqrt(A[j][j]);
    for (let i = j; i < n; i++) A[i][j] /= d;
  }
  return (b) => {
    for (let i = 0; i < n; i++) { for (let k = 0; k < i; k++) b[i] -= A[i][k] * b[k]; b[i] /= A[i][i]; }
    for (let i = n - 1; i >= 0; i--) { for (let k = i + 1; k < n; k++) b[i] -= A[k][i] * b[k]; b[i] /= A[i][i]; }
    return b;
  };
}

/** The sheet over a field of the body: `raw`: MakeHuman's own places, decimetres; `faces`: the skin's, each a list of points. It takes a list
 * of [x, y, z] for the body's points (places or movements, any unit) and gives a new one. It bends as little as it can (the surface's own
 * Laplacian, by its angles and areas, twice): weighed by nearness alone it ran to a point where the mesh is fine. */
function sheet(field, raw, faces) {
  const inside = FIELDS[field](raw), tris = [];
  // Each four-sided face by both of its ways across, half each.
  for (const f of faces) for (const [i, j, k] of f.length === 4 ? [[0, 1, 2], [0, 2, 3], [0, 1, 3], [1, 2, 3]] : [[0, 1, 2]]) tris.push([f[i], f[j], f[k], f.length === 4 ? 0.5 : 1]);
  const side = new Map(), area = new Map(), row = (m, v) => m.get(v) || m.set(v, new Map()).get(v), plus = (m, k, x) => m.set(k, (m.get(k) || 0) + x);
  const free = [...new Set(faces.flat())].filter(inside), ring = (l) => new Set(faces.filter((f) => f.some((v) => l.has(v))).flat());
  const near = ring(new Set(free)), all = ring(near), by = ring(all);
  for (const [a, b, c, part] of tris) {
    if (![a, b, c].every((v) => by.has(v))) continue;
    for (const [i, j, o] of [[a, b, c], [b, c, a], [c, a, b]]) {
      const u = raw[i].map((x, k) => x - raw[o][k]), v = raw[j].map((x, k) => x - raw[o][k]);
      const dot = u.reduce((t, x, k) => t + x * v[k], 0), cross = Math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]);
      const w = (part * dot) / (2 * cross);
      plus(row(side, i), j, w); plus(row(side, j), i, w); plus(area, o, (part * cross) / 6);
    }
  }
  // The Laplacian's row of a point: what it takes from itself and from those beside it.
  const lap = new Map([...near].map((v) => { const l = [...side.get(v)]; return [v, [[v, l.reduce((t, [, w]) => t + w, 0)], ...l.map(([j, w]) => [j, -w])]]; }));
  const slot = new Map(free.map((v, i) => [v, i])), A = free.map(() => new Float64Array(free.length)), held = free.map(() => new Map());
  for (const [v, l] of lap) for (const [i, x] of l) if (slot.has(i)) for (const [j, y] of l) { const t = (x * y) / area.get(v); if (slot.has(j)) A[slot.get(i)][slot.get(j)] += t; else plus(held[slot.get(i)], j, t); }
  const solve = solver(A), from = held.map((m) => [...m]);
  return (P) => {
    const by3 = [0, 1, 2].map((k) => solve(Float64Array.from(from, (l) => -l.reduce((t, [j, x]) => t + x * P[j][k], 0)))), out = P.slice();
    free.forEach((v, i) => { out[v] = [by3[0][i], by3[1][i], by3[2][i]]; });
    return out;
  };
}

module.exports = { sheet };
