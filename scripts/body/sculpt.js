// The Blender Studio body with its sculpted detail: three Catmull-Clark steps, the limit surface, then each corner's 5 x 5 grid of
// displacements laid on it in the surface's own directions. Gives points, quads and normals of level 3, and the plain limit to compare.
'use strict';
const { read } = require('./blend-mesh.js');
function subdivide(m) { // m: {P, F (quads or others), patches: [[...]] of (k+1)^2 indices}
  const nv = m.P.length / 3, E = new Map(), edges = [];
  const eid = (a, b, f) => {
    const k = a < b ? a * 4194304 + b : b * 4194304 + a;
    let e = E.get(k);
    if (e === undefined) { e = edges.length; E.set(k, e); edges.push([a, b, []]); }
    edges[e][2].push(f);
    return e;
  };
  const fe = m.F.map((f, i) => f.map((a, k) => eid(a, f[(k + 1) % f.length], i)));
  const nf = m.F.length, ne = edges.length, Q = new Float64Array((nv + ne + nf) * 3);
  const FP = new Float64Array(nf * 3);
  m.F.forEach((f, i) => {
    for (const a of f) for (let k = 0; k < 3; k++) FP[i * 3 + k] += m.P[a * 3 + k] / f.length;
    for (let k = 0; k < 3; k++) Q[(nv + ne + i) * 3 + k] = FP[i * 3 + k];
  });
  const val = new Int32Array(nv),
    sumF = new Float64Array(nv * 3),
    sumE = new Float64Array(nv * 3),
    nfv = new Int32Array(nv),
    bnd = new Uint8Array(nv),
    sumB = new Float64Array(nv * 3);
  edges.forEach(([a, b, fs], i) => {
    const edge = fs.length !== 2;
    for (let k = 0; k < 3; k++) {
      const mid = (m.P[a * 3 + k] + m.P[b * 3 + k]) / 2;
      Q[(nv + i) * 3 + k] = edge ? mid : (mid * 2 + FP[fs[0] * 3 + k] + FP[fs[1] * 3 + k]) / 4;
      sumE[a * 3 + k] += mid;
      sumE[b * 3 + k] += mid;
      if (edge) { sumB[a * 3 + k] += mid; sumB[b * 3 + k] += mid; }
    }
    val[a]++;
    val[b]++;
    if (edge) bnd[a] = bnd[b] = 1;
  });
  m.F.forEach((f, i) => {
    for (const a of f) { nfv[a]++; for (let k = 0; k < 3; k++) sumF[a * 3 + k] += FP[i * 3 + k]; }
  });
  for (let v = 0; v < nv; v++) {
    const n = val[v];
    for (let k = 0; k < 3; k++)
      Q[v * 3 + k] = bnd[v]
        ? (sumB[v * 3 + k] / 2 + m.P[v * 3 + k]) / 2
        : (sumF[v * 3 + k] / nfv[v] + 2 * sumE[v * 3 + k] / n + (n - 3) * m.P[v * 3 + k]) / n;
  }
  const F = [], first = [];
  m.F.forEach((f, i) => {
    first.push(F.length);
    const L = f.length;
    for (let k = 0; k < L; k++) F.push([f[k], nv + fe[i][k], nv + ne + i, nv + fe[i][(k + L - 1) % L]]);
  });
  let patches;
  if (!m.patches) { patches = F.map(([v, next, c, prev]) => [c, next, prev, v]); } // row by row from the face's middle: x toward the next edge, y toward the one before
  else {
    const side = Math.round(Math.sqrt(m.patches[0].length)), N = side * 2 - 1;
    const faceOf = new Map();
    m.F.forEach((f, i) => faceOf.set([...f].sort((a, b) => a - b).join(), i));
    const ek = (a, b) => nv + E.get(a < b ? a * 4194304 + b : b * 4194304 + a);
    patches = m.patches.map((A) => {
      const R = new Array(N * N);
      for (let y = 0; y < N; y++)
        for (let x = 0; x < N; x++) {
          const x0 = x >> 1, y0 = y >> 1, a = A[y0 * side + x0];
          if (!(x & 1) && !(y & 1))
            R[y * N + x] = a;
          else if (!(y & 1))
            R[y * N + x] = ek(a, A[y0 * side + x0 + 1]);
          else if (!(x & 1))
            R[y * N + x] = ek(a, A[(y0 + 1) * side + x0]);
          else R[y * N + x] = nv + ne + faceOf.get([a, A[y0 * side + x0 + 1], A[(y0 + 1) * side + x0], A[(y0 + 1) * side + x0 + 1]].sort((p, q) => p - q).join());
        }
      return R;
    });
  }
  return { P: Q, F, patches };
}
function limit(m) { // the limit place of every point of a quad mesh
  const nv = m.P.length / 3, n = new Int32Array(nv), e = new Float64Array(nv * 3), f = new Float64Array(nv * 3);
  for (const q of m.F)
    for (let k = 0; k < 4; k++) {
      const a = q[k], b = q[(k + 1) & 3], c = q[(k + 2) & 3], d = q[(k + 3) & 3];
      n[a]++;
      for (let j = 0; j < 3; j++) { e[a * 3 + j] += (m.P[b * 3 + j] + m.P[d * 3 + j]) / 2; f[a * 3 + j] += m.P[c * 3 + j]; }
    }
  const Q = new Float64Array(nv * 3);
  for (let v = 0; v < nv; v++) {
    const N = n[v];
    for (let j = 0; j < 3; j++) Q[v * 3 + j] = (N * N * m.P[v * 3 + j] + 4 * e[v * 3 + j] + f[v * 3 + j]) / (N * (N + 5));
  }
  return Q;
}
function normals(P, F) {
  const N = new Float64Array(P.length);
  for (const q of F) {
    const [a, b, c, d] = q.length === 4 ? q : [q[0], q[1], q[2], q[0]];
    const u = [0, 1, 2].map((k) => P[c * 3 + k] - P[a * 3 + k]),
      w = [0, 1, 2].map((k) => P[(q.length === 4 ? d : c) * 3 + k] - P[b * 3 + k]);
    const x = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
    for (const v of q) for (let k = 0; k < 3; k++) N[v * 3 + k] += x[k];
  }
  for (let i = 0; i < N.length; i += 3) {
    const l = Math.hypot(N[i], N[i + 1], N[i + 2]) || 1;
    N[i] /= l;
    N[i + 1] /= l;
    N[i + 2] /= l;
  }
  return N;
}
function sculpt(gender) {
  const b = read(`GEO-body_${gender}_realistic`);
  let m = { P: b.P, F: b.F };
  for (let s = 0; s < 3; s++) m = subdivide(m);
  const base = limit(m),
    D = new Float64Array(base.length),
    hits = new Int32Array(base.length / 3),
    first = new Float64Array(base.length),
    seam = [],
    up = [],
    off = [];
  m.patches.forEach((A, c) => {
    const g = b.disps(c);
    if (!g.at) return;
    for (let y = 0; y < 5; y++)
      for (let x = 0; x < 5; x++) {
        const v = A[y * 5 + x], q = g.at + (y * 5 + x) * 12, d = [b.buf.readFloatLE(q), b.buf.readFloatLE(q + 4), b.buf.readFloatLE(q + 8)];
        const pt = (yy, xx, k) => base[A[yy * 5 + xx] * 3 + k];
        const tx = [0, 1, 2].map((k) => pt(y, Math.min(4, x + 1), k) - pt(y, Math.max(0, x - 1), k)),
          ty = [0, 1, 2].map((k) => pt(Math.min(4, y + 1), x, k) - pt(Math.max(0, y - 1), x, k));
        const lx = Math.hypot(...tx), ly = Math.hypot(...ty);
        const z = [ty[1] * tx[2] - ty[2] * tx[1], ty[2] * tx[0] - ty[0] * tx[2], ty[0] * tx[1] - ty[1] * tx[0]], lz = Math.hypot(...z);
        const w = [0, 1, 2].map((k) => tx[k] / lx * d[0] + ty[k] / ly * d[1] + z[k] / lz * d[2]);
        up.push(Math.abs(d[2]));
        off.push(Math.hypot(d[0], d[1]));
        if (hits[v])
          seam.push(Math.hypot(...w.map((a, k) => a - first[v * 3 + k])));
        else for (let k = 0; k < 3; k++) first[v * 3 + k] = w[k];
        hits[v]++;
        for (let k = 0; k < 3; k++) D[v * 3 + k] += w[k];
      }
  });
  const P = base.map((x, i) => x + D[i] / Math.max(1, hits[(i / 3) | 0]));
  return { gender, P, F: m.F, N: normals(P, m.F), plain: base, cage: b, seam, up, off };
}
module.exports = { sculpt, subdivide, limit, normals };
if (require.main === module)
  for (const s of ['female', 'male']) {
    const t = Date.now(), m = sculpt(s);
    const q = (a, f) => {
      const b = Float64Array.from(a).sort();
      return (b[Math.floor((b.length - 1) * f)] * 1000).toFixed(2);
    };
    console.log(s, m.P.length / 3, 'points', m.F.length, 'quads', Date.now() - t, 'ms | out of the surface mm: half', q(m.up, 0.5), '99%', q(m.up, 0.99), 'most', q(m.up, 1), '| along it: half', q(m.off, 0.5), '99%', q(m.off, 0.99), '| seams apart: half', q(m.seam, 0.5), '99%', q(m.seam, 0.99), 'most', q(m.seam, 1));
    let vol = 0;
    for (const f of m.F)
      for (const [a, b, c] of [[0, 1, 2], [0, 2, 3]].map((t) => t.map((k) => f[k] * 3))) {
        const p = m.P;
        vol += (p[a] * (p[b + 1] * p[c + 2] - p[b + 2] * p[c + 1]) + p[a + 1] * (p[b + 2] * p[c] - p[b] * p[c + 2]) + p[a + 2] * (p[b] * p[c + 1] - p[b + 1] * p[c])) / 6;
      }
    console.log('   litres inside', (vol * 1000).toFixed(1));
  }
