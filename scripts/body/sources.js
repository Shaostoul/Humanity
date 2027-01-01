// The figures a body can be fitted to, as dense surfaces with normals: `blender` (the two realistic ones of Blender's human base meshes,
// their sculpted detail worked out) and `mhr` (Meta's Momentum Human Rig: its base shape and its first 20 numbers for a body's build).
'use strict';
const L = require('./source-files.js'),
  { Surface } = require('./surface.js'),
  { sculpt, subdivide, limit, normals } = require('./sculpt.js');
function thin(P, N, cell) {
  const seen = new Set(), keep = [];
  for (let i = 0; i < P.length / 3; i++) {
    const k = [0, 1, 2].map((a) => Math.round(P[i * 3 + a] / cell)).join();
    if (!seen.has(k)) { seen.add(k); keep.push(i); }
  }
  const a = new Float64Array(keep.length * 3), b = new Float64Array(keep.length * 3);
  keep.forEach((i, k) => { for (let c = 0; c < 3; c++) { a[k * 3 + c] = P[i * 3 + c]; b[k * 3 + c] = N[i * 3 + c]; } });
  return { P: a, N: b };
}
exports.blender = (gender, cell = 0.004) => {
  const m = sculpt(gender);
  const s = cell ? thin(m.P, m.N, cell) : { P: m.P, N: m.N };
  s.surface = new Surface(s.P, s.N);
  return { K: 0, at: () => s, full: m };
};
exports.mhr = (gender, fine = false) => {
  const m = L.npz(L.MHR, ['base_shape', 'faces', 'shape_vectors']), n = m.base_shape.a.length / 3, KS = 20, F = [];
  for (let i = 0; i < m.faces.a.length; i += 3) F.push([m.faces.a[i], m.faces.a[i + 1], m.faces.a[i + 2]]);
  const V = m.shape_vectors.a;
  let last;
  return {
    K: KS,
    S: (i, k) => { const o = (k * n + i) * 3; return [V[o] / 100, V[o + 1] / 100, V[o + 2] / 100]; },
    at: (beta) => {
      const P = Float64Array.from(m.base_shape.a, (x) => x / 100);
      beta.forEach((b, k) => { if (b) for (let i = 0; i < n * 3; i++) P[i] += V[k * n * 3 + i] * b / 100; });
      if (!fine) { const N = normals(P, F); return (last = { P, N, F, surface: new Surface(P, N, 0.015) }); }
      let q = { P, F };
      q = subdivide(q);
      q = subdivide(q);
      const at = limit(q), N = normals(at, q.F);
      return { P: at, N, F: q.F, surface: new Surface(at, N) };
    } };
};
