// Finds the pose (and, for MHR, the body-shape values) at which our body lies best on the source.
'use strict';
const X = require('./pose.js'), { Surface } = require('./surface.js');
const { T, NB, PARAM, J } = X;
const DOM = T.weights.map((w) => J[w[0][0]]);
const part = (i) => {
  const b = DOM[i];
  return /finger|metacarpal/.test(b) ? 0 : /head|jaw|eye/.test(b) ? 0.15 : /wrist/.test(b) ? 0.3 : /toe|foot/.test(b) ? 0.3 : 1;
};
// (Each four-sided face split as the game splits it: along the shorter way across on MakeHuman's raw figure.)
const RAW = T.raw,
  across = (a, b) => Math.hypot(RAW[a * 3] - RAW[b * 3], RAW[a * 3 + 1] - RAW[b * 3 + 1], RAW[a * 3 + 2] - RAW[b * 3 + 2]);
const TRI = [];
for (const q of T.quads) {
  const [a, b, c, d] = q;
  if (q.length < 4)
    TRI.push([a, b, c]);
  else if (across(a, c) <= across(b, d)) TRI.push([a, b, c], [a, c, d]); else TRI.push([a, b, d], [b, c, d]);
}
function norms(P) {
  const N = new Float64Array(P.length);
  for (const [a, b, c] of TRI) {
    const u = [0, 1, 2].map((k) => P[b * 3 + k] - P[a * 3 + k]),
      w = [0, 1, 2].map((k) => P[c * 3 + k] - P[a * 3 + k]),
      n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
    for (const v of [a, b, c]) for (let k = 0; k < 3; k++) N[v * 3 + k] += n[k];
  }
  for (let i = 0; i < N.length; i += 3) { const l = Math.hypot(N[i], N[i + 1], N[i + 2]) || 1; for (let k = 0; k < 3; k++) N[i + k] /= l; }
  return N;
}
const ALL = Array.from({ length: NB }, (_, i) => i);
/** `src`: { at(beta) -> {P, N, surface}, K, S } ; K = how many shape values, S(i,k) -> movement of source point i by value k */
function fit(gender, src, start, say) {
  const body = T.bodies[gender], n = PARAM.length, K = src.K || 0;
  const v = new Array(n).fill(0);
  for (const [b, k, x] of start) {
    const i = PARAM.findIndex((p) => p[0] === b && p[1] === k);
    if (i < 0) throw b;
    v[i] = x;
  }
  let beta = new Array(K).fill(0), cur = src.at(beta);
  let top = 0;
  for (let i = 1; i < cur.P.length; i += 3) top = Math.max(top, cur.P[i]);
  v[0] = Math.log(top / body.height);
  const ids = ALL.filter((i) => part(i) > 0 && i % 2 === 0);
  const prior = PARAM.map((p) => p[0] === 's' ? 0.2 : p[1] === 't' ? 0.3 : p[1] === 'l' ? 0.3 : /^r/.test(p[1] || '') ? 0.05 : 0.01),
    v0 = v.slice();
  for (let it = 0; it < 26; it++) {
    const B = X.bones(body.joints, v), full = X.pose(body.P, B, ALL), N = norms(full), reach = it < 6 ? 0.09 : it < 14 ? 0.05 : 0.03;
    const H = Array.from({ length: n + K }, () => new Float64Array(n + K)), g = new Float64Array(n + K);
    const rows = [];
    let sum = 0, cnt = 0;
    for (const i of ids) {
      const p = [full[i * 3], full[i * 3 + 1], full[i * 3 + 2]],
        m = [N[i * 3], N[i * 3 + 1], N[i * 3 + 2]],
        c = cur.surface.near(p, m, reach, 0.03);
      if (c < 0) continue;
      const q = [cur.N[c * 3], cur.N[c * 3 + 1], cur.N[c * 3 + 2]], r = [0, 1, 2].reduce((a, k) => a + q[k] * (p[k] - cur.P[c * 3 + k]), 0);
      rows.push([i, c, q, r, p]);
      sum += Math.abs(r);
      cnt++;
    }
    const pick = rows.map((r) => r[0]), Jm = [];
    const e = 1e-4;
    for (let a = 0; a < n; a++) {
      const w = v.slice();
      w[a] += e;
      const moved = X.pose(body.P, X.bones(body.joints, w), pick);
      Jm.push(rows.map(([, , q, , p], k) => (q[0] * (moved[k * 3] - p[0]) + q[1] * (moved[k * 3 + 1] - p[1]) + q[2] * (moved[k * 3 + 2] - p[2])) / e));
    }
    for (let k = 0; k < K; k++)
      Jm.push(rows.map(([, c, q]) => { const d = src.S(c, k); return -(q[0] * d[0] + q[1] * d[1] + q[2] * d[2]); }));
    const scale = 0.01;
    rows.forEach(([i, , , r], k) => {
      const w = part(i) / (1 + (r / scale) ** 2);
      for (let a = 0; a < n + K; a++) {
        const ja = Jm[a][k] * w;
        if (!ja) continue;
        g[a] += ja * r;
        const Ha = H[a];
        for (let b = 0; b <= a; b++) Ha[b] += ja * Jm[b][k];
      }
    });
    const A = Array.from({ length: n + K }, (_, a) => Array.from({ length: n + K }, (_, b) => (a >= b ? H[a][b] : H[b][a]))),
      b = Array.from(g, (x) => -x);
    const m = rows.length;
    for (let a = 0; a < n; a++) {
      const w = prior[a] * m * 6e-5;
      A[a][a] += w + 1e-9;
      b[a] -= w * (v[a] - v0[a]);
    }
    for (let k = 0; k < K; k++) { const w = m * 3e-7; A[n + k][n + k] += w; b[n + k] -= w * beta[k]; }
    const d = X.solve(A, b, n + K);
    const step = it < 4 ? 0.6 : 1;
    for (let a = 0; a < n; a++) v[a] += Math.max(-0.2, Math.min(0.2, d[a])) * step;
    if (K) { beta = beta.map((x, k) => Math.max(-3, Math.min(3, x + d[n + k] * step))); cur = src.at(beta); }
    if (it % 5 === 0 || it === 25) say(`  ${it}: ${cnt} of ${ids.length} points, ${(sum / cnt * 1000).toFixed(2)} mm apart`);
  }
  return { v, beta, cur };
}
module.exports = { fit, norms, TRI, DOM, part, ALL };
